//! `compatibility-record@v3`: the record of the repository, and what its fitness function finds.

#![allow(clippy::disallowed_methods)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::process::Command;

use toml::{Table, Value};

use crate::repository::{Copy, Ran, at, list, root, text, words};

const ID: &str = "compatibility-record";
const FILE: &str = "compatibility.toml";
const THEME: &str = "rune-theme-projectious";

fn here(file: &str) -> Table {
    fs::read_to_string(root().join(file))
        .unwrap()
        .parse()
        .unwrap()
}

/// All dependencies with a Git address, of every section, by name.
fn from_git(manifest: &Table) -> Vec<(String, Table)> {
    let mut sections = vec![manifest.clone()];
    if let Some(Value::Table(targets)) = manifest.get("target") {
        sections.extend(targets.values().map(|t| t.as_table().unwrap().clone()));
    }
    let mut all = Vec::new();
    for section in sections {
        for kind in ["dependencies", "dev-dependencies", "build-dependencies"] {
            if let Some(Value::Table(found)) = section.get(kind) {
                let git = found.iter().filter_map(|(name, value)| {
                    let table = value.as_table()?;
                    table
                        .contains_key("git")
                        .then(|| (name.clone(), table.clone()))
                });
                all.extend(git);
            }
        }
    }
    all
}

/// `CRC-001`, `CRC-002`, J1.1: the record is there, has schema 1, every key of the catalog and no
/// other.
#[test]
fn crc001_crc002_the_record_has_the_keys_of_the_catalog() {
    let record = here(FILE);
    assert_eq!(record["schema"].as_integer(), Some(1));
    let keys = |table: &Table| table.keys().cloned().collect::<BTreeSet<String>>();
    let set = |all: &[&str]| {
        all.iter()
            .map(|k| (*k).to_owned())
            .collect::<BTreeSet<String>>()
    };
    let top = [
        "schema",
        "version",
        "rune",
        "features",
        "toolchain",
        "msrv",
        "platform",
    ];
    let mut wanted = set(&top);
    if here("Cargo.toml")["dependencies"].get(THEME).is_some() {
        wanted.insert("theme".to_owned());
    }
    assert_eq!(keys(&record), wanted);
    let rune = record["rune"].as_table().unwrap();
    assert_eq!(keys(rune), set(&["git", "rev", "packages"]));
    for (name, feature) in record["features"].as_table().unwrap() {
        assert_eq!(
            keys(feature.as_table().unwrap()),
            set(&["rune_kit"]),
            "{name}"
        );
    }
    let entry = [
        "target",
        "os",
        "architecture",
        "graphics",
        "rune_features",
        "tier",
        "level",
        "result",
        "linked",
        "date",
        "version",
        "host",
    ];
    for platform in list(&record, "platform") {
        let mut found = keys(platform);
        found.remove("note");
        assert_eq!(found, set(&entry), "{}", text(platform, "target"));
    }
}

/// `CRC-003`, `CRC-004`, `CRC-005`, `CRC-025`, J1.2, J1.3: version, revision and packages are those
/// of the manifest and of the lock file.
#[test]
fn crc003_crc004_crc005_the_record_follows_the_manifests() {
    let (record, manifest) = (here(FILE), here("Cargo.toml"));
    assert_eq!(
        text(&record, "version"),
        at(&manifest, "package/version").as_str().unwrap()
    );
    let git = at(&record, "rune/git").as_str().unwrap();
    let rev = at(&record, "rune/rev").as_str().unwrap();
    assert!(
        rev.len() == 40
            && rev
                .chars()
                .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
    );
    let all = from_git(&manifest);
    assert!(!all.is_empty());
    for (name, dependency) in all.iter().filter(|(name, _)| name != THEME) {
        assert_eq!(
            (text(dependency, "git"), text(dependency, "rev")),
            (git, rev),
            "{name}"
        );
    }
    let lock = here("Cargo.lock");
    let begin = format!("git+{git}");
    let sources: Vec<&str> = list(&lock, "package")
        .iter()
        .filter_map(|package| package.get("source")?.as_str())
        .filter(|source| source.starts_with(&begin))
        .collect();
    assert!(!sources.is_empty());
    assert!(
        sources
            .iter()
            .all(|source| source.ends_with(&format!("#{rev}")))
    );

    let normal = manifest["dependencies"].as_table().unwrap();
    let mut packages: Vec<String> = normal
        .iter()
        .filter(|(name, value)| value.get("git").is_some() && *name != THEME)
        .map(|(name, _)| name.clone())
        .collect();
    packages.sort();
    assert_eq!(words(at(&record, "rune/packages")), packages);
}

/// The features of Rune Kit that a feature turns on, also through other features of the crate.
fn closure(features: &Table, name: &str, seen: &mut BTreeSet<String>, kit: &mut BTreeSet<String>) {
    if !seen.insert(name.to_owned()) {
        return;
    }
    for part in words(&features[name]) {
        let direct = part.strip_prefix("rune-kit/");
        if let Some(found) = direct.or_else(|| part.strip_prefix("rune-kit?/")) {
            kit.insert(found.to_owned());
        } else if features.contains_key(&part) {
            closure(features, &part, seen, kit);
        }
    }
}

/// `CRC-006`, J1.4: one table for each feature except `default`, with the sorted features of Rune Kit
/// that it turns on.
#[test]
fn crc006_the_features_follow_the_manifest() {
    let (record, manifest) = (here(FILE), here("Cargo.toml"));
    let features = manifest["features"].as_table().unwrap();
    let mut wanted = BTreeMap::new();
    for name in features.keys().filter(|name| *name != "default") {
        let mut kit = BTreeSet::new();
        closure(features, name, &mut BTreeSet::new(), &mut kit);
        wanted.insert(name.clone(), kit.into_iter().collect::<Vec<String>>());
    }
    let found: BTreeMap<String, Vec<String>> = record["features"]
        .as_table()
        .unwrap()
        .iter()
        .map(|(name, table)| (name.clone(), words(&table["rune_kit"])))
        .collect();
    assert_eq!(found, wanted);
    assert_eq!(
        found["diagrams"],
        ["menu", "mermaid", "node-graph", "zoom-pan"]
    );
}

/// `CRC-007`, J1.5: both versions of Rust are the channel of the toolchain file.
#[test]
fn crc007_one_version_of_rust() {
    let record = here(FILE);
    let tools = here("rust-toolchain.toml");
    let channel = at(&tools, "toolchain/channel").as_str().unwrap();
    assert_eq!(
        (text(&record, "toolchain"), text(&record, "msrv")),
        (channel, channel)
    );
    let manifest = here("Cargo.toml");
    assert_eq!(
        at(&manifest, "package/rust-version").as_str(),
        Some(channel)
    );
}

fn system(target: &str) -> &'static str {
    let all = [
        ("-linux-android", "Android"),
        ("-linux-", "Linux"),
        ("-apple-darwin", "macOS"),
        ("-apple-ios", "iOS"),
        ("-windows-", "Windows"),
    ];
    let found = all.into_iter().find(|(part, _)| target.contains(part));
    match found {
        Some((_, os)) => os,
        None if target.starts_with("wasm32-") => "web",
        None => panic!("no system for {target}"),
    }
}

/// `CRC-008`, `CRC-010` to `CRC-015`, J1.6: every entry holds together, every target of the catalog
/// has one, and the web has one with and one without a graphics card.
#[test]
fn crc008_to_crc015_the_entries_hold_together() {
    let copy = Copy::new("record-entries");
    let record = copy.toml(FILE);
    let catalog = copy.toml(&copy.catalogs("rune-kit-extended-architecture")[0]);
    let allowed = |name: &str| words(at(&catalog, &format!("compatibility_record/{name}")));
    let entries = list(&record, "platform");
    let mut seen = BTreeSet::new();
    let (mut supported, mut linux) = (false, false);
    for entry in &entries {
        let target = text(entry, "target");
        assert_eq!(text(entry, "os"), system(target));
        assert_eq!(
            text(entry, "architecture"),
            target.split('-').next().unwrap()
        );
        assert!(allowed("graphics").contains(&text(entry, "graphics").to_owned()));
        assert!(allowed("tiers").contains(&text(entry, "tier").to_owned()));
        let (level, passed) = (text(entry, "level"), text(entry, "result") == "passed");
        assert!(["build", "headless", "inspected"].contains(&level));
        assert!(passed || text(entry, "result") == "failed");
        let linked = entry["linked"].as_bool().unwrap();
        assert!(level == "build" || linked, "{target}: {level} is linked");
        let date = entry["date"].as_datetime().unwrap();
        assert!(date.date.is_some() && date.time.is_none() && date.offset.is_none());
        assert_eq!(text(entry, "version"), text(&record, "version"));
        assert!(!text(entry, "host").trim().is_empty());
        let extra = words(&entry["rune_features"]);
        let mut sorted = extra.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(extra, sorted);
        let same = (target, text(entry, "graphics"), extra);
        assert!(seen.insert(same), "{target} is listed twice");

        linux |=
            text(entry, "os") == "Linux" && (level == "inspected" || level == "headless" && passed);
        if text(entry, "tier") == "supported" {
            supported = true;
            assert!(level != "build" || passed, "{target} reached build");
            if ["iOS", "Android"].contains(&text(entry, "os")) {
                assert!(level == "inspected" && passed, "{target} ran on a device");
            }
        }
    }
    assert!(linux || !supported, "a Linux entry reached headless");
    for target in list(&catalog, "target") {
        let triple = text(target, "triple");
        assert!(
            entries.iter().any(|e| text(e, "target") == triple),
            "{triple}"
        );
    }
    let web: BTreeSet<&str> = entries
        .iter()
        .filter(|e| text(e, "os") == "web")
        .map(|e| {
            assert_eq!(words(&e["rune_features"]), ["web-browser"]);
            text(e, "graphics")
        })
        .collect();
    assert_eq!(web, BTreeSet::from(["WebGPU", "software"]));
}

fn section<'a>(text: &'a str, head: &str) -> Option<&'a str> {
    let begin = text.lines().find(|line| line.starts_with(head))?;
    let from = begin.as_ptr() as usize - text.as_ptr() as usize + begin.len();
    let rest = &text[from..];
    Some(rest.split("\n## ").next().unwrap())
}

/// `CRC-023`, `CRC-024`, J1.7, J5.2: the README names the record and the revision and shows the
/// dependencies to copy; the changelog names the revision of the release.
#[test]
fn crc023_crc024_the_documents_name_the_revision() {
    let record = here(FILE);
    let rev = at(&record, "rune/rev").as_str().unwrap();
    let readme = fs::read_to_string(root().join("README.md")).unwrap();
    let part = section(&readme, "## Compatibility").expect("the section");
    assert!(part.contains("(compatibility.toml)") || part.contains("compatibility.toml)"));
    assert!(part.contains(rev));
    let block = part.split("```toml").nth(1).expect("a block to copy");
    let block = block.split("```").next().unwrap();
    for name in ["rune", "rune-kit"] {
        let found = block.lines().find(|line| {
            let rest = line.trim_start().strip_prefix(name);
            rest.is_some_and(|rest| rest.trim_start().starts_with('='))
        });
        assert!(found.expect(name).contains(rev), "{name}");
    }
    let log = fs::read_to_string(root().join("CHANGELOG.md")).unwrap();
    if let Some(part) = section(&log, &format!("## [{}]", text(&record, "version"))) {
        assert!(part.contains(&rev[..12]));
    }
}

/// `CRC-018`, `CRC-021`, `CRC-025`, J3.2: alone, the function prints its line and the summary.
#[test]
fn crc021_the_function_runs_alone() {
    let copy = Copy::new("record-alone");
    let ran = copy.fitness(&[ID]);
    assert_eq!(
        ran.out.lines().collect::<Vec<&str>>(),
        [
            "ok compatibility-record",
            "check: 1 passed, 0 failed, 0 skipped"
        ]
    );
    assert_eq!(ran.code, 0);
    let ran = copy.fitness(&["no-such-check"]);
    assert_eq!(ran.code, 2);
    assert!(
        format!("{}{}", ran.out, ran.err).contains(ID),
        "{}",
        ran.err
    );
}

/// One violation with the file of the rule and without a line (`CRC-018`).
fn broken(ran: &Ran, file: &str, what: &str) {
    ran.fails(ID, what);
    for line in ran.violations(ID) {
        let begin = format!("  {ID}: {file}: ");
        assert!(line.starts_with(&begin), "{what}: {line}");
    }
}

/// `CRC-001`, `CRC-019`, J2.1: without a readable record only the first rule is reported.
#[test]
fn crc019_without_a_readable_record_only_one_rule_is_reported() {
    let copy = Copy::new("record-unreadable");
    for broken_text in [None, Some("version = \n")] {
        copy.remove(FILE);
        if let Some(text) = broken_text {
            copy.write(FILE, text);
        }
        // Other rules are broken as well, and are not reported.
        copy.write("README.md", "nothing\n");
        let ran = copy.fitness(&[ID]);
        broken(&ran, FILE, "R1");
        assert_eq!(ran.violations(ID).len(), 1, "{}", ran.out);
        assert!(ran.has("check: 0 passed, 1 failed, 0 skipped"));
    }
}

fn set(table: &mut Table, path: &str, value: impl Into<Value>) {
    let (place, last) = match path.rsplit_once('/') {
        Some((place, last)) => {
            let mut table = table;
            for part in place.split('/') {
                table = table.get_mut(part).unwrap().as_table_mut().unwrap();
            }
            (table, last)
        }
        None => (table, path),
    };
    place.insert(last.to_owned(), value.into());
}

/// `CRC-002` to `CRC-007`, J2.2 to J2.7: each change of the record alone breaks it.
#[test]
fn crc002_to_crc007_each_change_of_the_record_is_found() {
    let copy = Copy::new("record-values");
    copy.fitness(&[ID]).passes(ID, "the copy");
    let short = at(&copy.toml(FILE), "rune/rev").as_str().unwrap()[..12].to_owned();
    let changes: [(&str, &str, Value); 10] = [
        ("an unknown key", "rune/branch", "main".into()),
        ("an unknown key at the top", "extra", 1.into()),
        ("another schema", "schema", 2.into()),
        ("a schema of another type", "schema", "1".into()),
        ("another version", "version", "99.0.0".into()),
        ("a short revision", "rune/rev", short.into()),
        (
            "another address",
            "rune/git",
            "https://example.invalid/rune".into(),
        ),
        ("another Rust", "msrv", "1.98.0".into()),
        ("another toolchain", "toolchain", "1.98.0".into()),
        (
            "a feature that is not there",
            "features/extra",
            Table::from_iter([("rune_kit".to_owned(), Value::Array(Vec::new()))]).into(),
        ),
    ];
    for (what, path, value) in changes {
        let ran = copy.with(FILE, ID, |record| set(record, path, value));
        broken(&ran, FILE, what);
    }
    let mut packages = words(at(&copy.toml(FILE), "rune/packages"));
    packages.reverse();
    let unsorted: Vec<Value> = packages.iter().map(|p| p.clone().into()).collect();
    let fewer: Vec<Value> = unsorted[1..].iter().rev().cloned().collect();
    for (what, list) in [("unsorted", unsorted), ("one less", fewer)] {
        let ran = copy.with(FILE, ID, |record| set(record, "rune/packages", list));
        broken(&ran, FILE, what);
    }
    for key in ["version", "toolchain", "msrv", "schema"] {
        let ran = copy.with(FILE, ID, |record| {
            record.remove(key);
        });
        broken(&ran, FILE, &format!("{key} is missing"));
    }
}

/// `CRC-003`, `CRC-004`, `CRC-006`, `CRC-007`, J2.3 to J2.7: each change of a manifest alone is found
/// too.
#[test]
fn crc003_to_crc007_each_change_of_a_manifest_is_found() {
    let copy = Copy::new("record-manifests");
    let other = "0123456789abcdef0123456789abcdef01234567";
    let ran = copy.with("Cargo.toml", ID, |m| set(m, "package/version", "99.0.0"));
    broken(&ran, FILE, "the version of the crate");
    let ran = copy.with("Cargo.toml", ID, |m| set(m, "dependencies/rune/rev", other));
    broken(&ran, FILE, "the revision of rune");
    let ran = copy.with("Cargo.toml", ID, |m| {
        set(m, "features/extra", Value::Array(Vec::new()));
    });
    broken(&ran, FILE, "one more feature");
    let ran = copy.with("Cargo.toml", ID, |m| {
        let list = m["features"]["patterns"].as_array_mut().unwrap();
        list.push("rune-kit/chart".into());
    });
    broken(&ran, FILE, "one more feature of Rune Kit");
    let ran = copy.with("rust-toolchain.toml", ID, |t| {
        set(t, "toolchain/channel", "1.98.0");
    });
    broken(&ran, FILE, "the channel");
    let ran = copy.with("Cargo.toml", ID, |m| {
        set(m, "package/rust-version", "1.98.0");
    });
    broken(&ran, FILE, "the version of Rust of the crate");

    let rev = at(&copy.toml(FILE), "rune/rev")
        .as_str()
        .unwrap()
        .to_owned();
    let lock = copy.read("Cargo.lock");
    let changed = lock.replacen(&format!("#{rev}"), &format!("#{other}"), 1);
    assert_ne!(lock, changed);
    broken(
        &copy.with_text("Cargo.lock", ID, &changed),
        FILE,
        "one package of the lock file",
    );
}

fn entry(record: &mut Table, choose: impl Fn(&Table) -> bool) -> &mut Table {
    let all = record["platform"].as_array_mut().unwrap().iter_mut();
    let mut all = all.map(|v| v.as_table_mut().unwrap());
    all.find(|e| choose(e)).expect("an entry")
}

fn of<'a>(record: &'a mut Table, target: &str) -> &'a mut Table {
    entry(record, |e| text(e, "target") == target)
}

/// `CRC-008`, J2.8: wrong values of an entry, each alone.
#[test]
fn crc008_wrong_values_of_an_entry_are_found() {
    let copy = Copy::new("record-entry");
    let strange: [(&str, Value); 12] = [
        ("os", "Linux".into()),
        ("architecture", "arm".into()),
        ("graphics", "OpenGL".into()),
        ("target", "no-such-target".into()),
        ("rune_features", vec!["no-such-feature"].into()),
        ("date", "yesterday".into()),
        ("tier", "loved".into()),
        ("level", "finished".into()),
        ("result", "perhaps".into()),
        ("linked", "yes".into()),
        ("host", "".into()),
        ("owner", "someone".into()),
    ];
    for (key, value) in strange {
        let ran = copy.with(FILE, ID, |record| {
            of(record, "aarch64-apple-darwin").insert(key.to_owned(), value);
        });
        broken(&ran, FILE, key);
    }
    for key in ["host", "os", "linked", "date", "rune_features"] {
        let ran = copy.with(FILE, ID, |record| {
            of(record, "aarch64-apple-darwin").remove(key);
        });
        broken(&ran, FILE, key);
    }
}

fn put(entry: &mut Table, values: &[(&str, &str)]) {
    for (key, value) in values {
        entry.insert((*key).to_owned(), (*value).into());
    }
}

/// `CRC-010` to `CRC-013`, `CRC-015`, J2.9 to J2.12, J2.14.
#[test]
fn crc010_to_crc015_entries_that_contradict_each_other_are_found() {
    let copy = Copy::new("record-contradictions");
    let windows = "x86_64-pc-windows-msvc";
    let ran = copy.with(FILE, ID, |record| {
        let entry = of(record, windows);
        put(entry, &[("level", "headless"), ("tier", "investigated")]);
        entry.insert("linked".to_owned(), false.into());
    });
    broken(&ran, FILE, "a headless run that was not linked");

    let ran = copy.with(FILE, ID, |record| {
        let twin = entry(record, |e| text(e, "graphics") == "WebGPU").clone();
        record["platform"].as_array_mut().unwrap().push(twin.into());
    });
    broken(&ran, FILE, "an entry twice");

    let ran = copy.with(FILE, ID, |record| {
        let all = record["platform"].as_array_mut().unwrap();
        all.retain(|e| e["target"].as_str() != Some(windows));
    });
    broken(&ran, FILE, "a target without an entry");
    assert!(ran.out.contains(windows));

    let ran = copy.with(FILE, ID, |record| {
        put(
            of(record, windows),
            &[
                ("level", "build"),
                ("tier", "supported"),
                ("result", "failed"),
            ],
        );
    });
    broken(&ran, FILE, "supported, but its build failed");

    let ran = copy.with(FILE, ID, |record| {
        put(
            of(record, windows),
            &[("tier", "supported"), ("result", "passed")],
        );
        for entry in record["platform"].as_array_mut().unwrap() {
            let entry = entry.as_table_mut().unwrap();
            if text(entry, "os") == "Linux" {
                put(entry, &[("level", "build")]);
            }
        }
    });
    broken(&ran, FILE, "no run of the tests on Linux");

    // A target that Rust knows and the catalog does not name.
    for (tier, good) in [("investigated", true), ("supported", false)] {
        let ran = copy.with(FILE, ID, |record| {
            let mut more = of(record, "aarch64-unknown-linux-gnu").clone();
            put(
                &mut more,
                &[
                    ("target", "riscv64gc-unknown-linux-gnu"),
                    ("architecture", "riscv64gc"),
                    ("tier", tier),
                    ("level", "build"),
                    ("result", "passed"),
                ],
            );
            record["platform"].as_array_mut().unwrap().push(more.into());
        });
        if good {
            ran.passes(ID, tier);
        } else {
            broken(&ran, FILE, "supported, but no target of the catalog");
        }
    }

    let count = list(&copy.toml(FILE), "platform").len();
    let manifest = copy.read("Cargo.toml");
    let mut next: Table = manifest.parse().unwrap();
    set(&mut next, "package/version", "99.0.0");
    copy.write("Cargo.toml", &next.to_string());
    let ran = copy.with(FILE, ID, |record| set(record, "version", "99.0.0"));
    broken(&ran, FILE, "entries of the version before");
    assert!(ran.violations(ID).len() >= count, "one for each entry");
}

/// `CRC-014`, J2.13: a phone is supported only after a run on a device.
#[test]
fn crc014_a_phone_is_supported_after_a_run_on_a_device() {
    let copy = Copy::new("record-phone");
    for target in ["aarch64-apple-ios", "aarch64-linux-android"] {
        for (level, good) in [("build", false), ("headless", false), ("inspected", true)] {
            let ran = copy.with(FILE, ID, |record| {
                let entry = of(record, target);
                put(
                    entry,
                    &[
                        ("tier", "supported"),
                        ("level", level),
                        ("result", "passed"),
                    ],
                );
                entry.insert("linked".to_owned(), true.into());
            });
            if good {
                ran.passes(ID, level);
            } else {
                broken(&ran, FILE, level);
            }
        }
    }
}

/// `CRC-023`, `CRC-024`, J2.15, J2.16: the documents lose the revision.
#[test]
fn crc023_crc024_documents_without_the_revision_are_found() {
    let copy = Copy::new("record-documents");
    let rev = at(&copy.toml(FILE), "rune/rev")
        .as_str()
        .unwrap()
        .to_owned();
    let readme = copy.read("README.md");
    let ran = copy.with_text("README.md", ID, &readme.replace(&rev, "somewhere"));
    broken(&ran, "README.md", "the revision");
    let ran = copy.with_text(
        "README.md",
        ID,
        &readme.replace("## Compatibility", "## Fits"),
    );
    broken(&ran, "README.md", "the section");

    let version = text(&copy.toml(FILE), "version").to_owned();
    for (words, good) in [("Nothing.", false), (&rev[..12], true)] {
        let log = format!("# Changelog\n\n## [{version}]\n\n{words}\n\n## [0.0.1]\n\n{rev}\n");
        let ran = copy.with_text("CHANGELOG.md", ID, &log);
        if good {
            ran.passes(ID, words);
        } else {
            broken(&ran, "CHANGELOG.md", "the release does not name Rune");
        }
    }
}

/// `CRC-028`, J6.1, J6.2: the table of the theme is there exactly with the dependency and names the
/// same commit.
#[test]
fn crc028_the_theme_is_named_exactly_with_the_dependency() {
    let copy = Copy::new("record-theme");
    let (record, manifest) = (copy.toml(FILE), copy.toml("Cargo.toml"));
    let other = "0123456789abcdef0123456789abcdef01234567";
    let theme = at(&manifest, &format!("dependencies/{THEME}"));
    let known = at(&record, "theme").as_table().unwrap();
    assert_eq!(text(known, "package"), THEME);
    assert_eq!(known["git"], theme["git"]);
    assert_eq!(known["rev"], theme["rev"]);

    let ran = copy.with(FILE, ID, |record| {
        record.remove("theme");
    });
    broken(&ran, FILE, "no table");
    for (key, value) in [
        ("rev", other),
        ("rev", &text(known, "rev")[..12]),
        ("git", "https://example.invalid/theme"),
        ("package", "rune-theme-other"),
    ] {
        let ran = copy.with(FILE, ID, |record| {
            set(record, &format!("theme/{key}"), value);
        });
        broken(&ran, FILE, key);
    }
    let ran = copy.with("Cargo.toml", ID, |manifest| {
        set(manifest, &format!("dependencies/{THEME}/rev"), other);
    });
    broken(&ran, FILE, "another commit in the manifest");

    let lock = copy.read("Cargo.lock");
    let changed = lock.replace(&format!("#{}", text(known, "rev")), &format!("#{other}"));
    assert_ne!(lock, changed);
    let ran = copy.with_text("Cargo.lock", ID, &changed);
    broken(&ran, FILE, "another commit in the lock file");
}

/// Takes the theme out of the manifest and out of the features that turn it on.
fn without_theme(manifest: &mut Table) {
    let all = manifest["dependencies"].as_table_mut().unwrap();
    all.remove(THEME);
    for (_, parts) in manifest["features"].as_table_mut().unwrap() {
        let parts = parts.as_array_mut().unwrap();
        parts.retain(|part| !part.as_str().unwrap().contains(THEME));
    }
}

/// `CRC-028`, J6.1: without the dependency the record has no table `theme`, and with the table it is
/// wrong.
#[test]
fn crc028_without_the_dependency_no_theme_is_named() {
    let copy = Copy::new("record-no-theme");
    let mut manifest = copy.toml("Cargo.toml");
    without_theme(&mut manifest);
    copy.write("Cargo.toml", &manifest.to_string());
    copy.lock_again();
    broken(&copy.fitness(&[ID]), FILE, "a table without the dependency");
    let ran = copy.with(FILE, ID, |record| {
        record.remove("theme");
    });
    ran.passes(ID, "no table and no dependency");
}

/// `CRC-018`, J2.17: the record of the fixture passes in a copy whose version, features, toolchain and
/// revision of Rune are its own.
///
/// The revision of the fixture is an old one that would have to be loaded from the network, so the
/// fixture gets the revision of the copy instead.
#[test]
fn crc018_the_fixture_is_a_good_record() {
    let copy = Copy::new("record-fixture");
    let newest = &copy.catalogs(ID)[0];
    let fixture = newest.replace("interfaces.toml", "fixtures/compatibility.toml");
    let mut record = copy.toml(&fixture);
    let rev = at(&copy.toml(FILE), "rune/rev").clone();
    set(&mut record, "rune/rev", rev.clone());

    let mut manifest = copy.toml("Cargo.toml");
    without_theme(&mut manifest);
    set(&mut manifest, "package/version", record["version"].clone());
    // Each feature turns on what the fixture says, and nothing else.
    let mut features = Table::new();
    for (name, feature) in record["features"].as_table().unwrap() {
        let parts = words(&feature["rune_kit"]).into_iter();
        let parts: Vec<String> = parts.map(|part| format!("rune-kit/{part}")).collect();
        features.insert(name.clone(), parts.into());
    }
    // Cargo wants every optional dependency in one of them.
    let optional = manifest["dependencies"].as_table().unwrap().iter();
    let optional = optional.filter(|(_, d)| d.get("optional").is_some());
    let parts = features["patterns"].as_array_mut().unwrap();
    parts.extend(optional.map(|(name, _)| format!("dep:{name}").into()));
    manifest.insert("features".to_owned(), features.into());
    set(
        &mut manifest,
        "package/rust-version",
        record["msrv"].clone(),
    );
    for kind in ["example", "test", "bench", "bin"] {
        let targets = manifest.get_mut(kind).and_then(Value::as_array_mut);
        for target in targets.into_iter().flatten() {
            target.as_table_mut().unwrap().remove("required-features");
        }
    }
    // The packages beside the crate ask for features that the fixture does not have.
    set(&mut manifest, "workspace/members", vec!["xtask"]);
    copy.write("Cargo.toml", &manifest.to_string());
    assert_eq!(
        at(&copy.toml("rust-toolchain.toml"), "toolchain/channel"),
        &record["toolchain"]
    );
    let first = &rev.as_str().unwrap()[..12];
    let version = text(&record, "version");
    let log = format!("# Changelog\n\n## [{version}]\n\nRune {first}.\n");
    copy.write("CHANGELOG.md", &log);
    copy.write(FILE, &record.to_string());
    copy.lock_again();
    copy.fitness(&[ID]).passes(ID, "the fixture");
}

/// `CRC-022`, J3.4: a target with a new name in the architecture catalog is missing in the record,
/// without a change to the tool.
#[test]
fn crc022_the_targets_come_from_the_catalog() {
    let copy = Copy::new("record-catalog");
    for catalog in copy.catalogs("rune-kit-extended-architecture") {
        let text = copy.read(&catalog);
        let text = text.replace("x86_64-pc-windows-msvc", "aarch64-pc-windows-msvc");
        copy.write(&catalog, &text);
    }
    let ran = copy.fitness(&[ID]);
    broken(&ran, FILE, "the new target");
    assert!(ran.out.contains("aarch64-pc-windows-msvc"), "{}", ran.out);
}

/// Changes the text of every frozen catalog of a contract.
fn in_catalogs(copy: &Copy, slug: &str, from: &str, to: &str) {
    for catalog in copy.catalogs(slug) {
        let text = copy.read(&catalog);
        copy.write(&catalog, &text.replace(from, to));
    }
}

/// `CRC-022`: the allowed values come from the architecture catalog, and the systems from the catalog
/// of this contract, without a change to the tool.
#[test]
fn crc022_the_values_come_from_the_catalogs() {
    let copy = Copy::new("record-values-of-catalog");
    let mac = |record: &mut Table| {
        put(
            of(record, "aarch64-apple-darwin"),
            &[("graphics", "OpenGL")],
        );
    };
    broken(
        &copy.with(FILE, ID, mac),
        FILE,
        "graphics that nobody names",
    );
    for catalog in copy.catalogs("rune-kit-extended-architecture") {
        let mut table = copy.toml(&catalog);
        let Some(record) = table.get_mut("compatibility_record") else {
            continue;
        };
        let graphics = record["graphics"].as_array_mut().unwrap();
        graphics.push("OpenGL".into());
        copy.write(&catalog, &table.to_string());
    }
    copy.with(FILE, ID, mac).passes(ID, "named by the catalog");

    // Without systems of phones, a phone is supported as any other target.
    let phone = |record: &mut Table| {
        let values = [
            ("tier", "supported"),
            ("level", "build"),
            ("result", "passed"),
        ];
        put(of(record, "aarch64-apple-ios"), &values);
    };
    broken(&copy.with(FILE, ID, phone), FILE, "a phone");
    let phones = "mobile_os = [\"iOS\", \"Android\"]";
    in_catalogs(&copy, ID, phones, "mobile_os = []");
    copy.with(FILE, ID, phone).passes(ID, "no system of phones");

    in_catalogs(&copy, ID, "os = \"macOS\"", "os = \"Darwin\"");
    broken(&copy.fitness(&[ID]), FILE, "another name of the system");
}

/// `CRC-026`, J3.5: the function finds its programs when nothing but cargo and rustc is there, and
/// writes no file.
#[test]
fn crc026_the_function_starts_only_cargo_and_rustc_and_writes_nothing() {
    let copy = Copy::new("record-quiet");
    let tools = root().join("target/contract-tools/only-rust");
    fs::create_dir_all(&tools).unwrap();
    for name in ["cargo", "rustc"] {
        let found = Command::new("sh")
            .args(["-c", &format!("command -v {name}")])
            .output()
            .unwrap();
        let found = String::from_utf8(found.stdout).unwrap();
        let link = tools.join(name);
        let _ = fs::remove_file(&link);
        std::os::unix::fs::symlink(found.trim(), link).unwrap();
    }
    let before = copy.files();
    let ran: Ran = copy
        .command(&[ID])
        .env("PATH", &tools)
        .output()
        .unwrap()
        .into();
    ran.passes(ID, "with cargo and rustc only");
    assert_eq!(copy.files(), before, "no file was written");
}
