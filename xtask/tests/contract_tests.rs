//! Every requirement of every valid feature contract has a contract test, written by someone who did
//! not see the code (`SDD-034`, `SDD-035`), or a reason why no test can show it.
//!
//! A contract test stands in a folder `contract_<package>` below `tests/`, `crates/<crate>/tests/`
//! or `xtask/tests/` and names its requirement, as in `flg004_…`. The reasons stand beside it in
//! `not_tested.toml`. `FIRST` names older ones that came about in the same way.

#![expect(
    clippy::expect_used,
    reason = "test helpers stop the test with a message when its setup fails"
)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

/// Contracts that only a person or a machine at hand can try; their proof is a record.
const TRIALS: [&str; 2] = ["platform-build-trial", "scene-trial"];

/// The tests of the first phase (`docs/dev-notes/E0-discovery.md`, F-02), written apart from the code
/// as well: `workspace-and-checks`, `rendering-trial` and `gallery-application`.
const FIRST: [&str; 8] = [
    "acceptance_fitness.rs",
    "acceptance_gallery.rs",
    "acceptance_layout.rs",
    "acceptance_linker.rs",
    "acceptance_plot_model.rs",
    "acceptance_plot_view.rs",
    "acceptance_recording.rs",
    "acceptance_v2.rs",
];

fn root() -> PathBuf {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    here.parent().expect("the repository").to_path_buf()
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn entries(folder: &Path) -> Vec<PathBuf> {
    let Ok(all) = fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut all: Vec<_> = all.map(|e| e.expect("an entry").path()).collect();
    all.sort();
    all
}

fn name(path: &Path) -> String {
    let name = path.file_name().expect("a name");
    name.to_string_lossy().into_owned()
}

/// The newest frozen version of each feature contract, as `slug@vN`, with its requirements.
fn contracts() -> BTreeMap<String, BTreeSet<String>> {
    let mut found = BTreeMap::new();
    for slug in entries(&root().join("docs/specs")) {
        let frozen = |v: &PathBuf| v.join("FREEZE.sha256").exists();
        let number = |v: &PathBuf| name(v).trim_start_matches('v').parse::<u32>().unwrap_or(0);
        let versions = entries(&slug).into_iter().filter(frozen);
        let Some(newest) = versions.max_by_key(number) else {
            continue;
        };
        if read(&newest.join("SPEC.toml")).contains("kind = \"feature\"") {
            let text = read(&newest.join("requirements.md"));
            let bold = text.split("**").filter(|t| is_id(t)).map(str::to_owned);
            found.insert(format!("{}@{}", name(&slug), name(&newest)), bold.collect());
        }
    }
    assert!(found.len() > 100, "the contracts were not read");
    found
}

/// Whether this is a number such as `FLG-004`.
fn is_id(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() == 7
        && bytes[..3].iter().all(u8::is_ascii_uppercase)
        && bytes[3] == b'-'
        && bytes[4..].iter().all(u8::is_ascii_digit)
}

/// The requirements that the names of tests begin with: `#[test] fn flg004_…`. Helpers do not count.
fn tested(text: &str, out: &mut BTreeSet<String>) {
    let mut is_test = false;
    for line in text.lines().map(str::trim_start) {
        is_test |= line.starts_with("#[test]");
        let Some((_, function)) = line.split_once("fn ") else {
            continue;
        };
        if line.starts_with("//") || !std::mem::take(&mut is_test) {
            continue;
        }
        let Some((letters, rest)) = function.split_at_checked(3) else {
            continue;
        };
        let id = format!("{}-{}", letters.to_uppercase(), rest.get(..3).unwrap_or(""));
        if is_id(&id) {
            out.insert(id);
        }
    }
}

/// Whether an attribute switches a test off, also behind a condition.
fn ignores(text: &str) -> bool {
    let attributes = text
        .lines()
        .map(str::trim_start)
        .filter(|l| l.starts_with("#"));
    attributes.into_iter().any(|l| l.contains("ignore"))
}

fn walk(folder: &Path, tests: &mut BTreeSet<String>, reasons: &mut BTreeMap<String, String>) {
    for path in entries(folder) {
        if path.is_dir() {
            walk(&path, tests, reasons);
        } else if path.extension().is_some_and(|e| e == "rs") {
            let text = read(&path);
            assert!(
                !ignores(&text),
                "{}: never ignore a contract test",
                path.display()
            );
            tested(&text, tests);
        } else if name(&path) == "not_tested.toml" {
            let table: toml::Table = read(&path).parse().expect("a readable list of reasons");
            for (contract, rows) in table {
                for (id, why) in rows.as_table().expect("one table for each contract") {
                    let why = why.as_str().expect("a reason in words");
                    assert!(why.len() > 20, "{contract} {id}: say why");
                    reasons.insert(format!("{contract} {id}"), why.to_owned());
                }
            }
        }
    }
}

#[test]
fn every_requirement_has_a_contract_test_or_a_reason() {
    let root = root();
    let mut homes = vec![root.join("tests"), root.join("xtask/tests")];
    homes.extend(
        entries(&root.join("crates"))
            .iter()
            .map(|c| c.join("tests")),
    );
    let (mut tests, mut reasons) = (BTreeSet::new(), BTreeMap::new());
    for path in homes.iter().flat_map(|home| entries(home)) {
        let name = name(&path);
        if path.is_dir() && name.starts_with("contract_") {
            walk(&path, &mut tests, &mut reasons);
        } else if FIRST.contains(&name.as_str()) {
            tested(&read(&path), &mut tests);
        }
    }
    let open: toml::Table = read(&root.join("tests/contracts_open.toml"))
        .parse()
        .expect("a readable list");
    let open = open["open"].as_array().expect("a list");
    let open: BTreeSet<_> = open.iter().filter_map(|o| o.as_str()).collect();

    let contracts = contracts();
    let mut missing = Vec::new();
    for (contract, needed) in &contracts {
        let slug = contract.split('@').next().unwrap_or("");
        if open.contains(contract.as_str()) || TRIALS.contains(&slug) {
            continue;
        }
        let without = needed.iter().filter(|id| {
            !tests.contains(*id) && !reasons.contains_key(&format!("{contract} {id}"))
        });
        missing.extend(without.map(|id| format!("{contract} {id}")));
    }
    assert!(
        missing.is_empty(),
        "no contract test and no reason in not_tested.toml: {missing:#?}"
    );
    let known = |row: &&String| {
        let (contract, id) = row.split_once(' ').unwrap_or(("", ""));
        !contracts.get(contract).is_some_and(|ids| ids.contains(id))
    };
    let stale: Vec<_> = reasons.keys().filter(known).collect();
    assert!(
        stale.is_empty(),
        "reasons for what no valid contract asks: {stale:#?}"
    );
    let valid: BTreeSet<_> = contracts.keys().map(String::as_str).collect();
    let gone: Vec<_> = open.difference(&valid).collect();
    assert!(
        gone.is_empty(),
        "no longer valid, so a newer version needs its tests: {gone:?}"
    );
}

#[test]
fn only_tests_count_and_none_is_ignored() {
    let mut found = BTreeSet::new();
    tested(
        "#[test]\n#[cfg(unix)]\nfn abc001_one() {}\nfn abc002_help() {}\n// #[test]\nfn abc003_x() {}",
        &mut found,
    );
    assert_eq!(found, BTreeSet::from(["ABC-001".to_owned()]));
    assert!(ignores(
        "#[test]\n  #[ignore = \"slow\"]\nfn abc001_one() {}"
    ));
    assert!(ignores("#[cfg_attr(unix, ignore)]"));
    assert!(!ignores("// never ignore\n#[test]\nfn abc001_ignore() {}"));
}
