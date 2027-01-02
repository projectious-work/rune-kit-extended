#!/usr/bin/env python3
"""The evidence of a release (release-evidence@v1). Needs Python 3.11, git, cargo and cargo-cyclonedx.

  release-evidence.py trace
      For every item of roadmap.yaml with a contract: how many requirements it has, how they are
      proven and where. Fails if a requirement has no proof.
  release-evidence.py bundle vX.Y.Z [--out FOLDER] [--trial]
      The files beside a release: a software bill of materials (CycloneDX) for each package, what it
      was built from (release.json) and SHA256SUMS. With --trial it accepts a state that is no
      release yet, and says so in the files.
"""
import argparse
import hashlib
import json
import os
import pathlib
import re
import subprocess
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent
REPOSITORY = "https://github.com/projectious-work/rune-kit-extended"
# Where a test, or a check that stands for one, may name a requirement.
SOURCES = ("tests", "src", "crates", "xtask", "trial", "upstream")
DEFINED = re.compile(r"\*\*([A-Z]{3}-\d{3})\*\*")
# `CPA-024` in a comment, or cpa024_ and cpa_024_ in the name of a test.
NAMED = re.compile(r"(?<![A-Za-z0-9])([A-Z]{3}|[a-z]{3})[-_]?(\d{3})(?!\d)")
RANGE = re.compile(r"([A-Z]{3})-(\d{3})`?\s+to\s+`?\1-(\d{3})")


def fail(message):
    sys.exit(f"release-evidence: {message}")


def run(*command, **more):
    try:
        done = subprocess.run(command, cwd=ROOT, text=True, capture_output=True, **more)
    except FileNotFoundError:
        fail(f"{command[0]} is missing")
    if done.returncode:
        fail(f"{' '.join(command)} failed\n{done.stderr.strip()}")
    return done.stdout.strip()


def toml(path):
    with open(ROOT / path, "rb") as file:
        return tomllib.load(file)


# --- trace ------------------------------------------------------------------------------------


def roadmap():
    """(id, title, specs) of every feature with a contract. The file has one key on each line; its
    form is checked by `standards.py check`, so a full reader of YAML is not needed."""
    items, item = [], None
    for line in (ROOT / "roadmap.yaml").read_text(encoding="utf-8").splitlines():
        if found := re.fullmatch(r"\s+- id: (\S+)", line):
            item = {"id": found[1], "specs": [], "kind": "feature"}
            items.append(item)
        elif item and (found := re.fullmatch(r"\s+(title|kind|specs): (.+)", line)):
            key, value = found.groups()
            item[key] = re.findall(r"[a-z0-9-]+@v\d+", value) if key == "specs" else value.strip('"')
    return [i for i in items if i["specs"] and i["kind"] == "feature"]


def expand(text):
    """The requirements that `text` names, with those inside `A-001` to `A-009`."""
    found = {f"{a.upper()}-{n}" for a, n in NAMED.findall(text)}
    for prefix, first, last in RANGE.findall(text):
        found |= {f"{prefix}-{n:03}" for n in range(int(first), int(last) + 1)}
    return found


def named_in_sources():
    """Requirement to the files that name it."""
    where = {}
    for folder in SOURCES:
        for path in sorted((ROOT / folder).rglob("*.rs")):
            name = path.relative_to(ROOT).as_posix()
            if "/target/" in name or "/fixtures/" in name:
                continue
            text = path.read_text(encoding="utf-8")
            # A comment at the code says what the code is for; it proves nothing.
            if name.startswith(("src/", "crates/")) and "/tests/" not in name and "#[test]" not in text:
                continue
            for id in expand(text):
                where.setdefault(id, []).append(name)
    return where


def trace_contract(contract, sources):
    """Requirements, those named in a file of SOURCES, those assigned by the contract only, those
    without a proof, and files that the contract names as a proof and that are gone."""
    slug, version = contract.split("@")
    folder = ROOT / "docs/specs" / slug / version
    if not folder.is_dir():
        fail(f"{contract}: no such contract")
    needed = sorted(set(DEFINED.findall((folder / "requirements.md").read_text(encoding="utf-8"))))
    if not needed:
        fail(f"{contract}: no requirements found")
    journeys = (folder / "journeys.md").read_text(encoding="utf-8")
    assigned = expand(journeys)
    # A requirement keeps its number in later versions (SPL-028), and so its proof.
    for later in folder.parent.glob("v[0-9]*"):
        if int(later.name[1:]) > int(version[1:]):
            assigned |= expand((later / "journeys.md").read_text(encoding="utf-8"))
    named = [r for r in needed if r in sources]
    by_contract = [r for r in needed if r not in sources and r in assigned]
    missing = [r for r in needed if r not in sources and r not in assigned]
    files = set(re.findall(r"`((?:tests|src|crates|xtask)/[\w/.-]+\.rs)`", journeys))
    # A contract of another package names its files from there.
    gone = sorted(f for f in files if not (ROOT / f).exists() and not any(ROOT.glob(f"crates/*/{f}")))
    return needed, named, by_contract, missing, gone


def trace():
    sources = named_in_sources()
    bad = []
    seen = {}
    print("| Item | Contract | Requirements | Named in code | By the contract |")
    print("|---|---|---|---|---|")
    for item in roadmap():
        for contract in item["specs"]:
            if contract not in seen:
                seen[contract] = trace_contract(contract, sources)
            needed, named, by_contract, _, _ = seen[contract]
            print(f"| {item['id']} {item['title']} | `{contract}` | {len(needed)} | {len(named)} | {len(by_contract)} |")
    for contract, (_, _, _, missing, gone) in seen.items():
        bad += [f"{contract}: {r} has no proof" for r in missing]
        bad += [f"{contract}: {f} does not exist" for f in gone]
    total = [sum(len(c[i]) for c in seen.values()) for i in range(3)]
    print(f"\n{len(seen)} contracts, {total[0]} requirements: {total[1]} named in code, {total[2]} by the contract")
    if bad:
        fail("\n".join(bad))


# --- bundle -----------------------------------------------------------------------------------


def packages():
    """(name, version, folder) of what the repository offers: every package but the checks."""
    data = json.loads(run("cargo", "metadata", "--format-version", "1", "--locked", "--no-deps"))
    found = [(p["name"], p["version"], pathlib.Path(p["manifest_path"]).parent) for p in data["packages"]]
    return sorted(p for p in found if p[0] != "xtask")


def parts_of(package):
    """(name, version) of every crate that an application gets with `package`. Its features are all on, and
    those that only its tests or another package of the repository turn on are not."""
    tree = run("cargo", "tree", "--locked", "--package", package, "--all-features", "--target", "all",
               "--edges", "normal,build", "--prefix", "none", "--format", "{p}")
    return {(line.split()[0], line.split()[1][1:]) for line in tree.splitlines() if line}


def only(bill, kept, name):
    """`bill` without the parts outside of `kept`: cargo-cyclonedx turns on what any package of the
    repository asks for."""
    bill["components"] = [c for c in bill["components"] if (c["name"], c["version"]) in kept]
    found = {(c["name"], c["version"]) for c in bill["components"]}
    own = (bill["metadata"]["component"]["name"], bill["metadata"]["component"]["version"])
    if missing := kept - found - {own}:
        fail(f"{name}: the bill lacks {', '.join(sorted(' '.join(m) for m in missing))}")
    refs = {c["bom-ref"] for c in bill["components"]} | {bill["metadata"]["component"]["bom-ref"]}
    edges = [e for e in bill["dependencies"] if e["ref"] in refs]
    bill["dependencies"] = [
        e | {"dependsOn": [d for d in e["dependsOn"] if d in refs]} if "dependsOn" in e else e for e in edges]


def published(value, ref, source, owners):
    """`value` of a bill with the address of the repository instead of folders of this computer."""
    if isinstance(value, dict):
        return {k: published(v, ref, source, owners) for k, v in value.items()}
    if isinstance(value, list):
        return [published(v, ref, source, owners) for v in value]
    if isinstance(value, str) and "file://" in value:
        for folder in owners:
            value = re.sub(rf"path\+file://{re.escape(str(folder))}(?=[#?]|$)", lambda _: f"git+{source}", value)
        # As cargo-cyclonedx writes the address of every other package from Git.
        value = re.sub(r"download_url=file://[^#]*", lambda _: f"vcs_url=git%2B{REPOSITORY}%40{ref}", value)
    return value


def bills(out, ref, source, commit, toolchain, epoch):
    """One bill for each package. cargo-cyclonedx writes beside each manifest; the files move to `out`."""
    everything = packages()
    written = [folder / f"{name}.cdx.json" for name, _, folder in everything]
    members = json.loads(run("cargo", "metadata", "--format-version", "1", "--locked", "--no-deps"))["packages"]
    made = [pathlib.Path(p["manifest_path"]).parent / f"{p['name']}.cdx.json" for p in members]
    if taken := [str(p.relative_to(ROOT)) for p in made if p.exists()]:
        fail(f"these files are in the way: {', '.join(taken)}")
    try:
        # The same time in every run, so that a second run gives the same bytes.
        run("cargo", "cyclonedx", "--format", "json", "--all-features", "--target", "all", "--describe", "crate",
            env=os.environ | {"SOURCE_DATE_EPOCH": str(epoch)})
        folders = sorted((folder for _, _, folder in everything), key=lambda p: -len(str(p)))
        names = []
        for (name, version, _), path in zip(everything, written):
            bill = published(json.loads(path.read_text(encoding="utf-8")), ref, source, folders)
            only(bill, parts_of(name), name)
            bill["metadata"].setdefault("properties", []).extend(
                [{"name": "source:commit", "value": commit}, {"name": "toolchain", "value": f"rust {toolchain}"}])
            text = json.dumps(bill, indent=2, ensure_ascii=False) + "\n"
            if "file://" in text or str(ROOT) in text:
                fail(f"{name}: the bill names a folder of this computer")
            target = out / f"{name}-v{version}.cdx.json"
            target.write_text(text, encoding="utf-8")
            names.append({"package": name, "version": version, "file": target.name, "components": len(bill["components"])})
        return names
    finally:
        for path in made:
            path.unlink(missing_ok=True)


def bundle(tag, out, trial):
    if not re.fullmatch(r"v\d+\.\d+\.\d+(-[a-z]+\.\d+)?", tag):
        fail(f"{tag} is no version like v1.0.0")
    record = toml("compatibility.toml")
    crate = toml("Cargo.toml")["package"]["version"]
    faults = []
    if run("git", "status", "--porcelain"):
        faults.append("the working copy has changes")
    at = subprocess.run(["git", "rev-parse", "--verify", "--quiet", f"refs/tags/{tag}^{{commit}}"],
                        cwd=ROOT, text=True, capture_output=True).stdout.strip()
    if not at:
        faults.append(f"there is no tag {tag}")
    elif at != run("git", "rev-parse", "HEAD"):
        faults.append(f"the tag {tag} is another commit")
    if f"v{crate}" != tag:
        faults.append(f"Cargo.toml has the version {crate}")
    if record["version"] != tag[1:]:
        faults.append(f"compatibility.toml has the version {record['version']}")
    old = sorted({p["version"] for p in record["platform"]} - {tag[1:]})
    if old:
        faults.append(f"results of platforms are of {', '.join(old)}")
    if "theme" in record and not record["theme"].get("tag"):
        faults.append("compatibility.toml names no tag of the theme")
    if faults and not trial:
        fail("\n  ".join([f"no evidence for {tag}:", *faults]))
    out.mkdir(parents=True, exist_ok=True)
    if any(out.iterdir()):
        fail(f"{out} is not empty")
    commit = run("git", "rev-parse", "HEAD")
    source = f"{REPOSITORY}?" + (f"rev={commit}" if trial else f"tag={tag}")
    epoch = int(run("git", "show", "--no-patch", "--format=%ct", "HEAD"))
    found = bills(out, commit if trial else tag, source, commit, record["toolchain"], epoch)
    about = {
        "schema": 1,
        "release": tag,
        "trial": trial,
        "source": {"git": REPOSITORY, "commit": commit, "tree": run("git", "rev-parse", "HEAD^{tree}")},
        "toolchain": {"rust": record["toolchain"], "msrv": record["msrv"]},
        "tools": {"rustc": run("rustc", "--version"), "cargo-cyclonedx": run("cargo", "cyclonedx", "--version").split()[-1]},
        "rune": {k: record["rune"][k] for k in ("git", "rev")},
        "theme": record.get("theme"),
        "packages": found,
        "contracts": sorted({c for item in roadmap() for c in item["specs"]}),
        "platforms": [{k: str(v) if k == "date" else v for k, v in p.items()} for p in record["platform"]],
    }
    if trial:
        about["faults"] = faults
    (out / "release.json").write_text(json.dumps(about, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    sums = [f"{hashlib.sha256(p.read_bytes()).hexdigest()}  {p.name}\n" for p in sorted(out.iterdir())]
    (out / "SHA256SUMS").write_text("".join(sums), encoding="utf-8")
    for fault in faults:
        print(f"trial: {fault}")
    print(f"{len(found)} packages, {len(sums) + 1} files in {out}")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("trace")
    make = commands.add_parser("bundle")
    make.add_argument("tag")
    make.add_argument("--out", type=pathlib.Path)
    make.add_argument("--trial", action="store_true")
    given = parser.parse_args()
    if given.command == "trace":
        trace()
    else:
        bundle(given.tag, (given.out or ROOT / "target/release-evidence" / given.tag).resolve(), given.trial)


if __name__ == "__main__":
    main()
