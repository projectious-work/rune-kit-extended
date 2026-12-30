#!/usr/bin/env bash
# Put the notices of third parties beside a built browser gallery, so that whoever serves or passes
# on the folder passes them on too.
#
#   scripts/gallery-notices.sh <folder> <cargo features>
#
# Writes <folder>/THIRD_PARTY_NOTICES.txt: this repository's own list, then every crate in the build
# with its license texts. <folder>/RUST_LIBRARY_NOTICES.html is the Rust project's file for its
# standard library. A crate without any license text fails the run.
set -euo pipefail

root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
[[ $# -eq 2 && -d "$1" ]] || {
  echo "usage: scripts/gallery-notices.sh <folder> <cargo features>" >&2
  exit 2
}
out=$(cd -- "$1" && pwd)
features=$2
cd -- "$root"

library="$(rustc --print sysroot)/share/doc/rust/COPYRIGHT-library.html"
[[ -s "$library" ]] || {
  echo "gallery-notices: $library is missing" >&2
  echo "  Install: rustup toolchain install (reinstalls the toolchain of rust-toolchain.toml)" >&2
  exit 1
}

work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
cargo tree --quiet --locked --package rune-kit-extended --edges normal,dev \
  --target wasm32-unknown-unknown --features "$features" \
  --prefix none --format '{p}|{l}' >"$work/tree"
cargo metadata --quiet --locked --all-features --format-version 1 >"$work/metadata"

python3 - "$work" "$out/THIRD_PARTY_NOTICES.txt" "$features" <<'PY'
import json, pathlib, re, sys

work, target = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
NAMED = re.compile(r"(licen[cs]e|copying|unlicense|notice|third_party|.*-(licen[cs]e|ofl)|ofl)([-_.].*)?", re.I)
RULE = "=" * 78

metadata = json.loads((work / "metadata").read_text(encoding="utf-8"))
folders = {
    (p["name"], p["version"]): pathlib.Path(p["manifest_path"]).parent for p in metadata["packages"]
}
own = {p["name"] for p in metadata["packages"] if p["source"] is None}


def read(path):
    text = path.read_text(encoding="utf-8", errors="replace").replace("\r\n", "\n")
    return "\n".join(line.rstrip() for line in text.strip("\n").split("\n"))


def headers(folder):
    """Licenses that stand only at the head of a source file, such as those of generated tables."""
    for path in sorted(folder.rglob("*.rs")):
        lines = []
        for line in path.read_text(encoding="utf-8", errors="replace").splitlines():
            if not line.startswith("//"):
                break
            lines.append(line.lstrip("/!").removeprefix(" ").rstrip())
        head = "\n".join(lines).strip()
        if "SPDX-License-Identifier" in head and "copyright" in head.lower():
            yield head


def texts(folder):
    """The texts in the folder of a crate, and those of the repository that it comes from."""
    named = [p for p in sorted(folder.rglob("*")) if p.is_file() and NAMED.fullmatch(p.name)]
    found = [read(p) for p in named if p.suffix not in {".rs", ".toml", ".json"}]
    parent = folder.parent
    while (parent / "Cargo.toml").is_file() or parent.name == "crates":
        found += [read(p) for p in sorted(parent.iterdir()) if p.is_file() and NAMED.fullmatch(p.name)]
        parent = parent.parent
    return found + list(headers(folder))


crates = {}
for line in (work / "tree").read_text(encoding="utf-8").splitlines():
    package, _, license = line.removesuffix(" (*)").partition("|")
    if package:
        name, version = package.split()[:2]
        crates[name, version.removeprefix("v")] = license

# The crates of RaTeX hold no license text; THIRD_PARTY_FORMULAS.md has it.
users, missing = {}, []
for (name, version), license in sorted(crates.items()):
    if name in own:
        continue
    found = [text for text in texts(folders[name, version]) if text]
    if not found and not name.startswith("ratex-"):
        missing.append(f"{name} {version} ({license or 'no license named'})")
    for text in found:
        users.setdefault(text, []).append(f"{name} {version}")
if missing:
    sys.exit("gallery-notices: no license text found for " + ", ".join(missing))

parts = [
    "Notices for the browser build of the rune-kit-extended gallery",
    "The gallery and rune-kit-extended:\n\n" + read(pathlib.Path("LICENSE")),
    read(pathlib.Path("THIRD_PARTY_NOTICES.md")),
    "Crates in this build and the licenses that they declare\n\n"
    + "\n".join(f"{n} {v}: {l}" for (n, v), l in sorted(crates.items()) if n not in own),
]
# The color themes are data of this crate, so no crate of their own names them.
if "themes" in sys.argv[3].split(","):
    parts.insert(3, read(pathlib.Path("THIRD_PARTY_THEMES.md")))
if "math" in sys.argv[3].split(","):
    parts.insert(3, read(pathlib.Path("THIRD_PARTY_FORMULAS.md")))
for text, names in users.items():
    parts.append("Used by: " + ", ".join(dict.fromkeys(names)) + "\n\n" + text)
target.write_text(f"\n\n{RULE}\n".join(parts) + "\n", encoding="utf-8")
print(f"notices ok: {target}, {len(crates) - len(own & {n for n, _ in crates})} crates, {len(users)} texts")
PY
cp -- "$library" "$out/RUST_LIBRARY_NOTICES.html"
