//! `release-evidence@v1`: the proofs of the contracts and the files of a release.

#![allow(clippy::disallowed_methods)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

use crate::repository::{Copy, Ran, at, root};

fn run(program: &str, folder: &Path, args: &[&str]) -> Ran {
    let mut command = Command::new(program);
    command.current_dir(folder).args(args);
    command
        .output()
        .unwrap_or_else(|e| panic!("{program}: {e}"))
        .into()
}

fn script(copy: &Copy, args: &[&str]) -> Ran {
    let script = copy.path.join("scripts/release-evidence.py");
    let mut all = vec![script.to_str().unwrap()];
    all.extend(args);
    run("python3", &copy.path, &all)
}

/// The contracts that features of the roadmap name in `specs`.
fn contracts(copy: &Copy) -> BTreeSet<String> {
    let roadmap = copy.read("roadmap.yaml");
    let lists = roadmap.split("specs: [").skip(1);
    lists
        .flat_map(|rest| rest.split(']').next().unwrap().split(','))
        .map(|name| name.trim().trim_matches('"').to_owned())
        .filter(|name| !name.is_empty())
        .collect()
}

fn folder(contract: &str) -> String {
    format!("docs/specs/{}", contract.replace('@', "/"))
}

/// The requirements of a contract: each begins a point of the list with its number in bold.
fn requirements(copy: &Copy, contract: &str) -> BTreeSet<String> {
    let document = copy.read(&format!("{}/requirements.md", folder(contract)));
    let points = document
        .lines()
        .filter_map(|line| line.strip_prefix("- **"));
    points
        .filter_map(|rest| rest.split_once("**"))
        .map(|(id, _)| id.to_owned())
        .collect()
}

/// The numbers in a line, without the signs between thousands.
fn numbers(line: &str) -> Vec<usize> {
    let words = line.split(|c: char| !(c.is_alphanumeric() || "@-._,".contains(c)));
    let plain = words.map(|word| word.trim_matches([',', '.']).replace(',', ""));
    plain.filter_map(|word| word.parse().ok()).collect()
}

/// `RLE-001`, J1.1: the table has every contract of the roadmap with the number of its requirements,
/// and every one of them has a proof.
#[test]
fn rle001_trace_counts_the_proofs_of_every_contract() {
    let copy = Copy::new("evidence-trace");
    let ran = script(&copy, &["trace"]);
    assert_eq!(ran.code, 0, "{}", ran.err);
    assert_eq!(ran.err, "");
    let head = ran
        .out
        .lines()
        .find(|line| line.contains("Contract"))
        .unwrap();
    let mut from = 0;
    for column in [
        "Item",
        "Contract",
        "Requirements",
        "Named in code",
        "By the contract",
    ] {
        from += head[from..]
            .find(column)
            .unwrap_or_else(|| panic!("{column}: {head}"));
    }
    let all = contracts(&copy);
    assert!(!all.is_empty());
    for contract in &all {
        let wanted = requirements(&copy, contract).len();
        let is_named = |line: &&str| {
            let mut words = line.split(|c: char| !(c.is_alphanumeric() || "@-".contains(c)));
            words.any(|word| word == contract)
        };
        let lines: Vec<&str> = ran.out.lines().filter(is_named).collect();
        assert!(!lines.is_empty(), "{contract}");
        for line in lines {
            let after = &line[line.find(contract.as_str()).unwrap() + contract.len()..];
            let found = numbers(after);
            assert_eq!(found.len(), 3, "{line}");
            assert_eq!(found[0], wanted, "{line}");
            // Named in code, or only by the contract: together all.
            assert_eq!(found[1] + found[2], wanted, "{line}");
        }
    }
}

/// `RLE-002`, J1.2: a requirement that nobody tests, and a test file that is not there, are named.
#[test]
fn rle002_trace_names_what_has_no_proof() {
    let copy = Copy::new("evidence-gap");
    let contract = folder("release-evidence@v1");
    // The number is put together here, because its text in this file would be a proof.
    let id = format!("RLE-{}", 900 + 77);
    let file = format!("{contract}/requirements.md");
    let before = copy.read(&file);
    let line = format!("- **{id}** The command SHALL do more.");
    let more = before.replacen("\n- **RLE-002**", &format!("\n{line}\n- **RLE-002**"), 1);
    assert_ne!(more, before);
    copy.write(&file, &more);
    let ran = script(&copy, &["trace"]);
    assert_eq!(ran.code, 1);
    let named: Vec<&str> = ran.err.lines().filter(|line| line.contains(&id)).collect();
    assert_eq!(named.len(), 1, "{}", ran.err);
    assert_eq!(ran.err.lines().count(), 1, "{}", ran.err);
    copy.write(&file, &before);

    let file = format!("{contract}/journeys.md");
    let journeys = copy.read(&file);
    let gone = "xtask/tests/no_such_proof.rs";
    let more = journeys.replace("xtask/tests/release_evidence.rs", gone);
    assert_ne!(more, journeys);
    copy.write(&file, &more);
    let ran = script(&copy, &["trace"]);
    assert_eq!(ran.code, 1);
    assert!(
        ran.err.lines().any(|line| line.contains(gone)),
        "{}",
        ran.err
    );
}

fn git(copy: &Copy, args: &[&str]) -> String {
    let mut all = vec![
        "-c",
        "user.name=Test",
        "-c",
        "user.email=test@example.invalid",
        "-c",
        "commit.gpgsign=false",
        "-c",
        "tag.gpgsign=false",
        "-c",
        "core.hooksPath=/dev/null",
        "-c",
        "init.defaultBranch=main",
    ];
    all.extend(args);
    let ran = run("git", &copy.path, &all);
    assert_eq!(ran.code, 0, "{args:?}: {}", ran.err);
    ran.out.trim().to_owned()
}

/// A copy with a history of one commit, and the version of the crate.
fn committed(name: &str) -> (Copy, String) {
    let copy = Copy::new(name);
    git(&copy, &["init", "--quiet"]);
    git(&copy, &["add", "--all"]);
    git(&copy, &["commit", "--quiet", "-m", "chore: begin"]);
    let manifest = copy.toml("Cargo.toml");
    let version = at(&manifest, "package/version")
        .as_str()
        .unwrap()
        .to_owned();
    (copy, version)
}

/// A folder for the files, outside the copy, so that it does not count as a change.
fn outside(name: &str) -> PathBuf {
    let folder = root().join("target/contract-tools").join(name);
    if folder.exists() {
        fs::remove_dir_all(&folder).unwrap();
    }
    folder
}

/// The reasons of a run that refuses; it wrote nothing.
fn refused(copy: &Copy, tag: &str) -> BTreeSet<String> {
    let name = copy.path.file_name().unwrap().to_str().unwrap();
    let out = outside(&format!("{name}-out"));
    let ran = script(copy, &["bundle", tag, "--out", out.to_str().unwrap()]);
    assert_eq!(ran.code, 1, "{tag}: {}", ran.out);
    let empty = !out.exists() || fs::read_dir(&out).unwrap().next().is_none();
    assert!(empty, "nothing is written");
    let reasons: BTreeSet<String> = ran.err.lines().map(str::to_owned).collect();
    assert!(!reasons.is_empty());
    reasons
}

/// `RLE-013`, J2.3: each state that forbids a release is named, and all of them together.
#[test]
fn rle013_bundle_refuses_and_names_every_reason() {
    let (copy, version) = committed("evidence-refusal");
    let tag = format!("v{version}");

    let no_tag = refused(&copy, &tag);

    git(&copy, &["tag", &tag]);
    let readme = copy.read("README.md");
    copy.write("README.md", &format!("{readme}\nA change.\n"));
    let changed = refused(&copy, &tag);

    // Without a tag and with a change at once: both reasons stand there.
    git(&copy, &["tag", "--delete", &tag]);
    let both = refused(&copy, &tag);
    assert!(both.is_superset(&no_tag), "{both:?} and {no_tag:?}");
    assert!(both.is_superset(&changed), "{both:?} and {changed:?}");
    assert!(no_tag.difference(&changed).next().is_some(), "{no_tag:?}");
    assert!(changed.difference(&no_tag).next().is_some(), "{changed:?}");
    copy.write("README.md", &readme);

    // Main moved on since the tag.
    git(&copy, &["tag", &tag]);
    git(
        &copy,
        &["commit", "--quiet", "--allow-empty", "-m", "chore: go on"],
    );
    let moved = refused(&copy, &tag);
    assert!(moved.difference(&changed).next().is_some(), "{moved:?}");
}

/// `RLE-013`, J2.3: a version before in any of the three places, and a theme without its tag.
#[test]
fn rle013_bundle_refuses_an_old_version_and_a_theme_without_its_tag() {
    let (copy, version) = committed("evidence-version");
    // Every place has another version than this tag.
    git(&copy, &["tag", "v99.0.0"]);
    let other = refused(&copy, "v99.0.0");
    assert!(
        other.iter().any(|line| line.contains(&version)),
        "{other:?}"
    );

    let tag = format!("v{version}");
    let record = copy.read("compatibility.toml");
    let commit = |text: &str| {
        copy.write("compatibility.toml", text);
        git(
            &copy,
            &[
                "commit",
                "--quiet",
                "--all",
                "-m",
                "chore: change the record",
            ],
        );
        git(&copy, &["tag", "--force", &tag]);
    };
    // One platform result is still of the version before.
    let mut table: toml::Table = record.parse().unwrap();
    table["platform"].as_array_mut().unwrap()[0]["version"] = "0.0.9".into();
    commit(&table.to_string());
    let old = refused(&copy, &tag);

    let mut table: toml::Table = record.parse().unwrap();
    let theme = table["theme"].as_table_mut().unwrap();
    theme.remove("tag");
    commit(&table.to_string());
    let theme = refused(&copy, &tag);
    assert!(old.difference(&theme).next().is_some(), "{old:?}");
    assert!(theme.difference(&old).next().is_some(), "{theme:?}");
}

/// `RLE-013`, J2.3: a wrong version in `Cargo.toml` alone and in `compatibility.toml` alone. Each has a
/// reason of its own, and both stand there when both are wrong.
#[test]
fn rle013_each_place_of_the_version_is_compared() {
    let (copy, version) = committed("evidence-places");
    let tag = format!("v{version}");
    let refuse = |manifest: bool, record: bool| {
        let (cargo, compatibility) = (copy.read("Cargo.toml"), copy.read("compatibility.toml"));
        if manifest {
            let mut table: toml::Table = cargo.parse().unwrap();
            table["package"]["version"] = "0.0.9".into();
            copy.write("Cargo.toml", &table.to_string());
        }
        if record {
            let mut table: toml::Table = compatibility.parse().unwrap();
            table["version"] = "0.0.8".into();
            copy.write("compatibility.toml", &table.to_string());
        }
        git(&copy, &["commit", "--quiet", "--all", "-m", "chore: go on"]);
        git(&copy, &["tag", "--force", &tag]);
        let reasons = refused(&copy, &tag);
        copy.write("Cargo.toml", &cargo);
        copy.write("compatibility.toml", &compatibility);
        reasons
    };
    let manifest = refuse(true, false);
    let record = refuse(false, true);
    assert!(manifest.difference(&record).next().is_some());
    assert!(record.difference(&manifest).next().is_some());
    let both = refuse(true, true);
    let names = |what: &str| both.iter().any(|line| line.contains(what));
    assert!(names("0.0.9") || both.is_superset(&manifest), "{both:?}");
    assert!(names("0.0.8") || both.is_superset(&record), "{both:?}");
}

fn files(folder: &Path) -> BTreeMap<String, Vec<u8>> {
    let all = fs::read_dir(folder).unwrap().map(|entry| entry.unwrap());
    all.map(|entry| {
        let name = entry.file_name().into_string().unwrap();
        (name, fs::read(entry.path()).unwrap())
    })
    .collect()
}

/// The packages of the repository except the checks: name and version.
fn packages(copy: &Copy) -> Vec<(String, String)> {
    let metadata = run(
        "cargo",
        &copy.path,
        &["metadata", "--format-version", "1", "--no-deps", "--locked"],
    );
    let metadata: Value = serde_json::from_str(&metadata.out).unwrap();
    let all = metadata["packages"].as_array().unwrap().iter();
    let word = |value: &Value| value.as_str().unwrap().to_owned();
    all.map(|package| (word(&package["name"]), word(&package["version"])))
        .filter(|(name, _)| name != "xtask")
        .collect()
}

/// `RLE-010` to `RLE-012`, `RLE-014`, J1, J2.2, J3: a trial writes the bills, the description and the
/// sums; a second one writes the same bytes.
#[test]
#[ignore = "needs cargo-cyclonedx, as the contract says"]
fn rle010_rle011_rle012_rle014_a_trial_writes_the_same_files_twice() {
    let (copy, version) = committed("evidence-bundle");
    let tag = format!("v{version}");
    let (first, second) = (outside("evidence-first"), outside("evidence-second"));
    for out in [&first, &second] {
        let args = ["bundle", &tag, "--out", out.to_str().unwrap(), "--trial"];
        let ran = script(&copy, &args);
        assert_eq!(ran.code, 0, "{}", ran.err);
    }
    let all = files(&first);
    assert_eq!(all, files(&second));
    // The folder has to be empty: a third run into the first one changes nothing.
    let args = ["bundle", &tag, "--out", first.to_str().unwrap(), "--trial"];
    let again = script(&copy, &args);
    assert_eq!(again.code, 1, "{}", again.out);
    assert!(!again.err.trim().is_empty());
    assert_eq!(files(&first), all);

    let mut wanted: BTreeSet<String> = packages(&copy)
        .iter()
        .map(|(name, version)| format!("{name}-v{version}.cdx.json"))
        .collect();
    wanted.extend(["release.json".to_owned(), "SHA256SUMS".to_owned()]);
    assert_eq!(all.keys().cloned().collect::<BTreeSet<_>>(), wanted);

    let home = std::env::var("HOME").unwrap();
    let here = root().to_str().unwrap().to_owned();
    let commit = git(&copy, &["rev-parse", "HEAD"]);
    for (name, bytes) in &all {
        let text = std::str::from_utf8(bytes).unwrap();
        assert!(
            !text.contains(&here) && !text.contains(&home),
            "{name} names a folder"
        );
        if name.ends_with(".cdx.json") {
            let bill: Value = serde_json::from_str(text).unwrap();
            assert_eq!(bill["bomFormat"], "CycloneDX", "{name}");
            assert!(
                text.contains("source:commit") && text.contains(&commit),
                "{name}"
            );
            assert!(text.contains("\"toolchain\""), "{name}");
        }
    }
    sums(&first, &all);
    description(&copy, &all["release.json"], &tag, &commit);
}

/// One line for each other file, sorted by name, which the usual program accepts.
fn sums(folder: &Path, all: &BTreeMap<String, Vec<u8>>) {
    let text = std::str::from_utf8(&all["SHA256SUMS"]).unwrap();
    let names: Vec<&str> = text
        .lines()
        .map(|line| line.split_once("  ").unwrap().1)
        .collect();
    let wanted: Vec<&str> = all
        .keys()
        .map(String::as_str)
        .filter(|n| *n != "SHA256SUMS")
        .collect();
    assert_eq!(names, wanted);
    let ran = run("sha256sum", folder, &["--check", "--strict", "SHA256SUMS"]);
    assert_eq!(ran.code, 0, "{}{}", ran.out, ran.err);
}

fn description(copy: &Copy, bytes: &[u8], tag: &str, commit: &str) {
    let release: Value = serde_json::from_slice(bytes).unwrap();
    for key in [
        "schema",
        "release",
        "trial",
        "source",
        "toolchain",
        "tools",
        "rune",
        "theme",
        "packages",
        "contracts",
        "platforms",
    ] {
        assert!(release.get(key).is_some(), "{key}");
    }
    assert!(
        release["release"]
            .as_str()
            .unwrap()
            .contains(tag.trim_start_matches('v'))
    );
    assert_eq!(release["trial"], true);
    // The tag does not exist in this copy: a trial names the reason.
    assert!(!release["faults"].as_array().unwrap().is_empty());
    assert_eq!(release["source"]["commit"], commit);
    assert_eq!(
        release["source"]["tree"],
        git(copy, &["rev-parse", "HEAD^{tree}"]).as_str()
    );
    assert!(release["source"].get("git").is_some());
    let record = copy.toml("compatibility.toml");
    for (key, path) in [
        ("/rune/git", "rune/git"),
        ("/rune/rev", "rune/rev"),
        ("/theme/package", "theme/package"),
        ("/theme/git", "theme/git"),
        ("/theme/rev", "theme/rev"),
        ("/theme/tag", "theme/tag"),
        ("/toolchain/msrv", "msrv"),
    ] {
        let found = release.pointer(key).and_then(Value::as_str);
        assert_eq!(found, at(&record, path).as_str(), "{key}");
    }
    assert!(release.pointer("/toolchain/rust").is_some());
    let platforms = entries(&release["platforms"]);
    let wanted = at(&record, "platform").as_array().unwrap();
    assert_eq!(platforms.len(), wanted.len());
    for platform in wanted {
        let keys = ["target", "graphics", "tier", "level", "result"];
        let values = keys.map(|key| Value::from(platform[key].as_str().unwrap()).to_string());
        let has = |entry: &&String| values.iter().all(|value| entry.contains(value));
        assert!(platforms.iter().any(|entry| has(&entry)), "{values:?}");
    }
    let listed = entries(&release["contracts"]);
    for contract in contracts(copy) {
        let (slug, version) = contract.split_once('@').unwrap();
        let number = version.trim_start_matches('v');
        let same = |entry: &&String| {
            let mut words = entry.split(|c: char| !(c.is_alphanumeric() || c == '-'));
            let mut rest = entry.split(|c: char| !(c.is_alphanumeric() || c == '-'));
            words.any(|w| w == slug) && rest.any(|w| w == version || w == number)
        };
        assert!(listed.iter().any(|entry| same(&entry)), "{contract}");
    }
    let listed = entries(&release["packages"]);
    for (name, version) in packages(copy) {
        let same = |entry: &String| {
            let mut words = entry.split(|c: char| !(c.is_alphanumeric() || "-_".contains(c)));
            words.any(|word| word == name) && entry.contains(&version)
        };
        assert!(listed.iter().any(same), "{name} {version}");
    }
}

/// The entries of a list, or of a table with their names, as text. The contract leaves the form open.
fn entries(value: &Value) -> Vec<String> {
    match value {
        Value::Array(all) => all.iter().map(Value::to_string).collect(),
        Value::Object(all) => {
            let all = all.iter();
            all.map(|(name, value)| format!("\"{name}\": {value}"))
                .collect()
        }
        _ => panic!("{value} is no list"),
    }
}

/// `RLE-015`, J2.2: a bill names exactly the packages that `cargo tree` lists for normal and build
/// dependencies with all features and for all targets.
#[test]
#[ignore = "needs cargo-cyclonedx, as the contract says"]
fn rle015_a_bill_names_what_an_application_gets() {
    let (copy, version) = committed("evidence-bills");
    let out = outside("evidence-bills-out");
    let tag = format!("v{version}");
    let args = ["bundle", &tag, "--out", out.to_str().unwrap(), "--trial"];
    let ran = script(&copy, &args);
    assert_eq!(ran.code, 0, "{}", ran.err);
    for (name, version) in packages(&copy) {
        let tree = run(
            "cargo",
            &copy.path,
            &[
                "tree",
                "--locked",
                "--package",
                &name,
                "--all-features",
                "--target",
                "all",
                "--edges",
                "normal,build",
                "--prefix",
                "none",
                "--format",
                "{p}",
                "--no-dedupe",
            ],
        );
        assert_eq!(tree.code, 0, "{}", tree.err);
        let wanted: BTreeSet<(String, String)> = tree
            .out
            .lines()
            .filter_map(|line| {
                let mut words = line.split_whitespace();
                let name = words.next()?.to_owned();
                Some((name, words.next()?.trim_start_matches('v').to_owned()))
            })
            .filter(|(found, _)| *found != name)
            .collect();
        let file = out.join(format!("{name}-v{version}.cdx.json"));
        let bill: Value = serde_json::from_slice(&fs::read(file).unwrap()).unwrap();
        let word = |value: &Value| value.as_str().unwrap().to_owned();
        let found: BTreeSet<(String, String)> = bill["components"]
            .as_array()
            .unwrap()
            .iter()
            .map(|part| (word(&part["name"]), word(&part["version"])))
            .collect();
        assert_eq!(found, wanted, "{name}");
    }
}
