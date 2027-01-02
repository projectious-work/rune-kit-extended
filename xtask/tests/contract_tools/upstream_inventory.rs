//! `upstream-inventory@v2`: the inventory of Rune with its evidence package, and the matrix of the
//! capabilities with the fitness function that reads it.

#![allow(clippy::disallowed_methods)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use toml::Table;

use crate::repository::{Copy, Ran, at, list, root, text, words};

const ID: &str = "capability-matrix-paths";
const MATRIX: &str = "docs/capability-matrix.md";
const CONCEPT: &str = "docs/specs/rune-kit-extended/v5/interfaces.toml";
const NONE: &str = "—";

fn read(file: &str) -> String {
    fs::read_to_string(root().join(file)).unwrap_or_else(|e| panic!("{file}: {e}"))
}

fn parsed(file: &str) -> Table {
    read(file).parse().unwrap()
}

fn catalog() -> Table {
    parsed("docs/specs/upstream-inventory/v2/interfaces.toml")
}

/// The cells of a row; no text in a table holds the character `|`.
fn cells(line: &str) -> Vec<String> {
    let inner = line
        .trim()
        .strip_prefix('|')
        .unwrap()
        .strip_suffix('|')
        .unwrap();
    inner
        .split('|')
        .map(|cell| cell.trim().to_owned())
        .collect()
}

/// The rows below the one table with this header.
fn rows(document: &str, header: &str) -> Vec<Vec<String>> {
    let count = document.lines().filter(|line| *line == header).count();
    assert_eq!(count, 1, "one table with {header}");
    let after = document.lines().skip_while(|line| *line != header).skip(2);
    let wide = cells(header).len();
    after
        .take_while(|line| line.starts_with('|'))
        .map(|line| {
            let row = cells(line);
            assert_eq!(row.len(), wide, "{line}");
            row
        })
        .collect()
}

/// The values of a cell: code spans with a comma and a space between, or none.
fn values(cell: &str) -> Vec<String> {
    if cell == NONE {
        return Vec::new();
    }
    let value = |part: &str| {
        let inner = part
            .strip_prefix('`')
            .and_then(|part| part.strip_suffix('`'));
        inner
            .unwrap_or_else(|| panic!("a value: {cell}"))
            .to_owned()
    };
    cell.split(", ").map(value).collect()
}

struct Entry {
    id: String,
    items: Vec<String>,
    features: Vec<String>,
    class: String,
    gap: bool,
    roadmap: Vec<String>,
}

fn entries() -> Vec<Entry> {
    let header = at(&catalog(), "inventory/header")
        .as_str()
        .unwrap()
        .to_owned();
    let all = rows(&read("docs/upstream-inventory.md"), &header);
    let entry = |row: Vec<String>| {
        assert!(!row[1].is_empty());
        let one = |cell: &str| {
            let mut all = values(cell);
            assert_eq!(all.len(), 1, "{cell}");
            all.remove(0)
        };
        Entry {
            id: one(&row[0]),
            items: values(&row[2]),
            features: values(&row[3]),
            class: one(&row[4]),
            gap: row[5] != NONE,
            roadmap: values(&row[6]),
        }
    };
    all.into_iter().map(entry).collect()
}

fn pinned() -> (String, String) {
    let manifest = parsed("Cargo.toml");
    let get = |key: &str| {
        let value = at(&manifest, &format!("dependencies/rune/{key}"));
        value.as_str().unwrap().to_owned()
    };
    (get("git"), get("rev"))
}

/// `UPI-001`, J1.1, J4.2: the inventory names the pinned revision and the day of its review.
#[test]
fn upi001_the_inventory_names_the_revision_and_a_day() {
    let document = read("docs/upstream-inventory.md");
    let wanted = format!("Rune revision: `{}`", pinned().1);
    assert!(document.lines().any(|line| line.trim_end() == wanted));
    let day = document
        .lines()
        .find_map(|line| line.strip_prefix("Reviewed: "))
        .unwrap();
    let parts: Vec<&str> = day.trim_end().split('-').collect();
    let sizes: Vec<usize> = parts.iter().map(|part| part.len()).collect();
    assert_eq!(sizes, [4, 2, 2], "{day}");
    let number = |part: &str| part.parse::<u32>().unwrap();
    assert!((1..=12).contains(&number(parts[1])) && (1..=31).contains(&number(parts[2])));
}

/// `UPI-002`, `UPI-006`, J1.2: one table, unique names, known classes, and every required entry with
/// its items and features.
#[test]
fn upi002_upi006_the_table_has_every_required_entry() {
    let (catalog, entries) = (catalog(), entries());
    let classes: Vec<&str> = list(&catalog, "class")
        .iter()
        .map(|c| text(c, "code"))
        .collect();
    let mut seen = BTreeSet::new();
    for entry in &entries {
        let id = &entry.id;
        assert!(seen.insert(id.clone()), "{id} twice");
        assert!(id.starts_with(|c: char| c.is_ascii_lowercase()), "{id}");
        let good = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_';
        assert!(id.chars().all(good), "{id}");
        assert!(classes.contains(&entry.class.as_str()), "{id}");
        assert!(
            !entry.items.is_empty() || entry.class == "N",
            "{id} names items"
        );
        assert!(
            entry.gap || entry.class != "N",
            "{id} is new, so Rune lacks it"
        );
        for item in &entry.items {
            assert!(
                item.starts_with("rune::") || item.starts_with("rune_kit::"),
                "{item}"
            );
        }
        for feature in &entry.features {
            assert!(feature.starts_with("rune/") || feature.starts_with("rune-kit/"));
        }
    }
    for required in list(&catalog, "required_entry") {
        let id = text(required, "id");
        let entry = entries.iter().find(|entry| entry.id == id).expect(id);
        for item in words(&required["items"]) {
            assert!(entry.items.contains(&item), "{id}: {item}");
        }
        for feature in words(&required["features"]) {
            assert!(entry.features.contains(&feature), "{id}: {feature}");
        }
    }
}

fn metadata() -> serde_json::Value {
    let out = Command::new("cargo")
        .current_dir(root())
        .args([
            "metadata",
            "--format-version",
            "1",
            "--locked",
            "--offline",
            "--all-features",
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}

fn sources(folder: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|end| end == "rs") {
            out.push(path);
        }
    }
}

/// The name that a line defines for others, and whether it is a definition at all.
fn defined(line: &str) -> Option<&str> {
    let mut rest = line.trim().strip_prefix("pub ")?;
    for word in ["const fn ", "async ", "unsafe ", "extern \"C\" "] {
        rest = match rest.strip_prefix(word) {
            Some(after) if word == "const fn " => return Some(name(after)),
            Some(after) => after,
            None => rest,
        };
    }
    let kinds = [
        "fn ", "struct ", "enum ", "trait ", "type ", "mod ", "const ", "static ",
    ];
    let after = kinds.iter().find_map(|kind| rest.strip_prefix(kind))?;
    Some(name(after))
}

fn name(text: &str) -> &str {
    let end = text.find(|c: char| !(c.is_alphanumeric() || c == '_'));
    &text[..end.unwrap_or(text.len())]
}

/// `UPI-005`, J1.3: no item that the inventory names is hidden from the documentation of Rune.
///
/// The test reads the sources of Rune as text: an item is open when one definition of its name is
/// public and has no `#[doc(hidden)]` before it. A name that a macro of Rune makes has no such line, so
/// it only must not be hidden; most names have to be found, so that the reading finds something.
#[test]
fn upi005_no_item_is_hidden_from_the_documentation() {
    let (git, rev) = pinned();
    let metadata = metadata();
    let mut files = Vec::new();
    for package in metadata["packages"].as_array().unwrap() {
        let source = package["source"].as_str().unwrap_or_default();
        if source.starts_with(&format!("git+{git}")) && source.ends_with(&rev) {
            let manifest = Path::new(package["manifest_path"].as_str().unwrap());
            sources(&manifest.parent().unwrap().join("src"), &mut files);
        }
    }
    assert!(!files.is_empty(), "the sources of Rune");
    let (mut open, mut hidden) = (BTreeSet::new(), BTreeSet::new());
    for file in files {
        let source = fs::read_to_string(file).unwrap();
        let mut covered = false;
        for line in source.lines().map(str::trim) {
            if line.starts_with("#[") || line.starts_with("//") || line.is_empty() {
                covered |= line.replace(' ', "").contains("doc(hidden)");
                continue;
            }
            if let Some(name) = defined(line) {
                let set = if covered { &mut hidden } else { &mut open };
                set.insert(name.to_owned());
            }
            covered = false;
        }
    }
    let (mut found, mut all) = (0, 0);
    for entry in entries() {
        for item in entry.items {
            let name = item.rsplit("::").next().unwrap();
            assert!(
                !hidden.contains(name) || open.contains(name),
                "{item} is hidden"
            );
            all += 1;
            found += usize::from(open.contains(name));
        }
    }
    assert!(
        found * 2 > all,
        "{found} of {all} names stand in the sources"
    );
}

fn module(id: &str) -> String {
    read(&format!("upstream/src/{id}.rs"))
}

/// The code of a module without its comments.
fn code(source: &str) -> String {
    let lines = source
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"));
    lines.collect::<Vec<&str>>().join("\n")
}

fn has_word(text: &str, word: &str) -> bool {
    text.split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .any(|found| found == word)
}

/// `UPI-013`, `UPI-018`, J1.4, J3.2: each entry has a module that uses its items and tests them, and
/// that shows its gap.
#[test]
fn upi013_upi018_each_entry_has_its_evidence() {
    let library = read("upstream/src/lib.rs");
    for line in ["#![deny(warnings)]", "#![forbid(unsafe_code)]"] {
        assert!(library.lines().any(|found| found.trim() == line), "{line}");
    }
    for entry in entries() {
        let id = &entry.id;
        let declared = [format!("mod {id};"), format!("pub mod {id};")];
        assert!(
            library
                .lines()
                .any(|line| declared.iter().any(|d| d == line.trim())),
            "{id}"
        );
        let source = module(id);
        let code = code(&source);
        for item in &entry.items {
            let name = item.rsplit("::").next().unwrap();
            assert!(has_word(&code, name), "{id} uses {item}");
        }
        assert!(!code.contains("#[ignore"), "{id} leaves no test out");
        let gap_test = code.contains("fn gap_");
        let fence = source
            .split("compile_fail,E")
            .skip(1)
            .any(|rest| rest.len() >= 4 && rest.as_bytes()[..4].iter().all(u8::is_ascii_digit));
        if entry.gap {
            assert!(gap_test || fence, "{id} shows its gap");
        }
        if entry.class != "N" {
            assert!(
                code.contains("#[test]") && code.contains("assert"),
                "{id} has a test"
            );
        }
    }
}

/// `UPI-017`, J2.4: the evidence connects to nothing, starts nothing and writes nothing.
#[test]
fn upi017_the_evidence_touches_nothing() {
    let mut files = Vec::new();
    sources(&root().join("upstream/src"), &mut files);
    assert!(!files.is_empty());
    for file in files {
        let code = code(&fs::read_to_string(&file).unwrap());
        for call in [
            "std::net",
            "TcpStream",
            "TcpListener",
            "UdpSocket",
            "std::process",
            "Command::new",
            "fs::write",
            "File::create",
            "File::options",
            "OpenOptions",
            "create_dir",
            "fs::remove",
            "fs::rename",
            "fs::copy",
        ] {
            assert!(!code.contains(call), "{}: {call}", file.display());
        }
    }
}

/// `UPI-010`, `UPI-011`, J2.2: the evidence package is its own workspace, with Rune alone at the pinned
/// revision and only the features that the inventory and the architecture name.
#[test]
fn upi010_upi011_the_evidence_package_stands_apart() {
    let (git, rev) = pinned();
    let manifest = parsed("upstream/Cargo.toml");
    let package = manifest["package"].as_table().unwrap();
    let head = ["name", "version", "edition"].map(|key| text(package, key));
    assert_eq!(head, ["upstream-evidence", "0.0.0", "2024"]);
    assert_eq!(package["publish"].as_bool(), Some(false));
    assert!(manifest["workspace"].as_table().unwrap().is_empty());
    for other in ["dev-dependencies", "build-dependencies", "target"] {
        assert!(!manifest.contains_key(other), "{other}");
    }
    // The package also has a copy of the architecture catalog's names: read them where they are.
    let copy = Copy::new("inventory-features");
    let newest = copy.catalogs("rune-kit-extended-architecture").remove(0);
    let architecture = copy.toml(&newest);
    let mut allowed = BTreeSet::new();
    for key in ["rune_features", "rune_test_features"] {
        let all = words(at(&architecture, &format!("build/{key}"))).into_iter();
        allowed.extend(all.map(|feature| format!("rune/{feature}")));
    }
    allowed.extend(entries().into_iter().flat_map(|entry| entry.features));
    let dependencies = manifest["dependencies"].as_table().unwrap();
    let names: Vec<&str> = dependencies.keys().map(String::as_str).collect();
    assert_eq!(names, ["rune", "rune-kit"]);
    for (name, dependency) in dependencies {
        let dependency = dependency.as_table().unwrap();
        assert_eq!(
            (text(dependency, "git"), text(dependency, "rev")),
            (&*git, &*rev)
        );
        assert_eq!(
            dependency["default-features"].as_bool(),
            Some(false),
            "{name}"
        );
        for feature in words(&dependency["features"]) {
            assert!(
                allowed.contains(&format!("{name}/{feature}")),
                "{name}/{feature}"
            );
        }
    }
    let lock = parsed("upstream/Cargo.lock");
    let locked = list(&lock, "package");
    let found = locked
        .iter()
        .find(|package| text(package, "name") == "rune")
        .unwrap();
    assert!(text(found, "source").ends_with(&format!("#{rev}")));
}

/// `UPI-010`, J2.3: the workspace of the crate does not know the evidence package.
#[test]
fn upi010_the_crate_does_not_build_the_evidence() {
    let metadata = metadata();
    let packages = metadata["packages"].as_array().unwrap();
    assert!(!packages.is_empty());
    assert!(
        packages
            .iter()
            .all(|package| package["name"] != "upstream-evidence")
    );
}

/// The part below a heading, up to the next one of the same or a higher level.
fn below<'a>(document: &'a str, heading: &str) -> Option<&'a str> {
    let level = heading.chars().take_while(|c| *c == '#').count();
    let mut start = None;
    let mut at = 0;
    for line in document.split_inclusive('\n') {
        let own = line.chars().take_while(|c| *c == '#').count();
        if let Some(start) = start
            && (1..=level).contains(&own)
        {
            return Some(&document[start..at]);
        }
        at += line.len();
        if start.is_none() && line.starts_with(heading) {
            start = Some(at);
        }
    }
    start.map(|start| &document[start..])
}

/// `UPI-008`, J3.1, J3.3: each gap names items of the roadmap and has a text for an issue.
#[test]
fn upi008_each_gap_has_a_draft_of_an_issue() {
    let document = read("docs/upstream-inventory.md");
    let roadmap = read("roadmap.yaml");
    let items: BTreeSet<&str> = roadmap
        .lines()
        .filter_map(|line| line.trim_start().strip_prefix("- id: "))
        .map(|id| id.trim().trim_matches('"'))
        .collect();
    let drafts = below(&document, "## Issue drafts").expect("the section");
    let mut gaps = 0;
    for entry in entries() {
        let id = &entry.id;
        for item in &entry.roadmap {
            assert!(items.contains(item.as_str()), "{id}: {item}");
        }
        if !entry.gap {
            continue;
        }
        gaps += 1;
        assert!(
            !entry.roadmap.is_empty(),
            "{id} names an item of the roadmap"
        );
        let draft = below(drafts, &format!("### {id}: ")).unwrap_or_else(|| panic!("{id}"));
        let line = |begin: &str| {
            let found = draft.lines().find_map(|line| line.strip_prefix(begin));
            found
                .unwrap_or_else(|| panic!("{id}: {begin}"))
                .trim()
                .to_owned()
        };
        assert!(line("Reproducer:").contains(id.as_str()), "{id}");
        assert!(!line("Expected:").is_empty() && !line("Actual:").is_empty());
        let filed = line("Filed:");
        assert!(
            filed == "no" || filed.starts_with("https://"),
            "{id}: {filed}"
        );
    }
    assert!(gaps > 0 || drafts.contains("No gaps."));
}

fn header() -> String {
    at(&catalog(), "matrix/header").as_str().unwrap().to_owned()
}

fn good_path(path: &str, begins: &[&str], inside: &[&str]) -> bool {
    let parts: Vec<&str> = path.trim_end_matches('/').split('/').collect();
    let clean = parts.iter().all(|part| !["", ".", ".."].contains(part));
    let own = parts.len() > 1 && begins.contains(&parts[0]);
    let companion = parts.len() > 3 && parts[0] == "crates" && inside.contains(&parts[2]);
    clean && (own || companion) && root().join(path).exists()
}

/// `UPI-020`, `UPI-022`, `UPI-026`, `UPI-027`, J5.1: the matrix has one row for each requirement of
/// each area, and every available one names code, an example and tests that exist.
#[test]
fn upi020_to_upi027_the_matrix_covers_every_area() {
    let mut found = BTreeMap::new();
    for row in rows(&read(MATRIX), &header()) {
        let one = |index: usize| values(&row[index]).join(",");
        let (requirement, area) = (one(0), one(1));
        assert!(!row[2].is_empty(), "{requirement}");
        assert!(
            ["reuse", "extend", "new"].contains(&one(3).as_str()),
            "{requirement}"
        );
        let status = one(4);
        let known = ["available", "partial", "planned", "unsupported"];
        assert!(known.contains(&status.as_str()), "{requirement}");
        for (index, begins, inside) in [
            (5, &["src"][..], &["src"][..]),
            (6, &["examples"], &["examples"]),
            (7, &["tests", "src"], &["tests", "src"]),
        ] {
            let paths = values(&row[index]);
            for path in &paths {
                assert!(good_path(path, begins, inside), "{requirement}: {path}");
            }
            let built = status == "available" || status == "partial";
            assert!(!built || !paths.is_empty(), "{requirement} is {status}");
        }
        let again = found.insert((area, requirement.clone()), ());
        assert!(again.is_none(), "{requirement} twice");
    }
    let concept = parsed(CONCEPT);
    let mut wanted = BTreeMap::new();
    for area in list(&concept, "area") {
        for requirement in words(&area["requirements"]) {
            wanted.insert((text(area, "id").to_owned(), requirement), ());
        }
    }
    assert_eq!(found, wanted);
}

/// `UPI-035`, J5.2: the function passes and ends with 0.
#[test]
fn upi035_the_function_passes() {
    let copy = Copy::new("matrix-good");
    let ran = copy.fitness(&[ID]);
    assert_eq!(
        ran.out,
        format!("ok {ID}\ncheck: 1 passed, 0 failed, 0 skipped\n")
    );
    assert_eq!(ran.code, 0);
}

/// The matrix with one row changed, and the number of its line.
fn row_changed(document: &str, id: &str, change: impl Fn(&mut Vec<String>)) -> (String, usize) {
    let begin = format!("| `{id}` |");
    let index = document
        .lines()
        .position(|line| line.starts_with(&begin))
        .expect(id);
    let mut lines: Vec<String> = document.lines().map(str::to_owned).collect();
    let mut row = cells(&lines[index]);
    change(&mut row);
    lines[index] = format!("| {} |", row.join(" | "));
    (lines.join("\n") + "\n", index + 1)
}

fn broken(ran: &Ran, what: &str) {
    ran.fails(ID, what);
    for line in ran.violations(ID) {
        assert!(
            line.starts_with(&format!("  {ID}: {MATRIX}:")),
            "{what}: {line}"
        );
    }
}

/// `UPI-020`, `UPI-026`, `UPI-027`, `UPI-035`, J5.3: changes within one row are found at its line.
#[test]
fn upi035_a_wrong_row_is_found_at_its_line() {
    let copy = Copy::new("matrix-row");
    let good = copy.read(MATRIX);
    let code = |value: &str| format!("`{value}`");
    let cases: [(&str, usize, String); 14] = [
        ("an unknown status", 4, code("done")),
        ("an unknown classification", 3, code("reused")),
        ("two classifications", 3, "`new`, `reuse`".to_owned()),
        ("a value without a code span", 4, "available".to_owned()),
        ("no capability", 2, String::new()),
        ("an area that is not there", 1, code("no-such-area")),
        ("a path that does not exist", 5, code("src/no/such/file.rs")),
        ("a path with two points", 5, code("src/view/../lib.rs")),
        ("a path with one point", 5, code("src/./lib.rs")),
        ("an empty part", 5, code("src//lib.rs")),
        ("an example below src", 6, code("src/lib.rs")),
        ("a source below examples", 5, code("examples/gallery")),
        ("available without an example", 6, NONE.to_owned()),
        ("available without tests", 7, NONE.to_owned()),
    ];
    for (what, column, value) in cases {
        let (text, line) = row_changed(&good, "RKE-032", |row| {
            row[4] = code("available");
            row[column].clone_from(&value);
        });
        let ran = copy.with_text(MATRIX, ID, &text);
        broken(&ran, what);
        let place = format!("  {ID}: {MATRIX}:{line}: ");
        assert!(ran.out.contains(&place), "{what}: {}", ran.out);
    }
    let (text, line) = row_changed(&good, "RKE-032", |row| {
        row.pop();
    });
    let ran = copy.with_text(MATRIX, ID, &text);
    broken(&ran, "one cell less");
    assert!(ran.out.contains(&format!("{MATRIX}:{line}: ")));
    let (text, _) = row_changed(&good, "RKE-032", |row| row.push("more".to_owned()));
    broken(&copy.with_text(MATRIX, ID, &text), "one cell more");
    for status in ["partial", "planned", "unsupported"] {
        let (text, _) = row_changed(&good, "RKE-032", |row| {
            row[4] = code(status);
            row[6] = NONE.to_owned();
        });
        let ran = copy.with_text(MATRIX, ID, &text);
        if status == "partial" {
            broken(&ran, "partial without an example");
        } else {
            ran.passes(ID, status);
        }
    }
}

/// `UPI-020`, `UPI-022`, `UPI-035`, J5.3: the document, its table and its rows.
#[test]
fn upi035_missing_and_repeated_rows_are_found() {
    let copy = Copy::new("matrix-rows");
    let good = copy.read(MATRIX);
    let row = good
        .lines()
        .find(|line| line.starts_with("| `RKE-032` |"))
        .unwrap();
    let row = format!("{row}\n");
    let missing = good.replacen(&row, "", 1);
    let ran = copy.with_text(MATRIX, ID, &missing);
    broken(&ran, "a row is missing");
    // A missing row has no line.
    let named = ran.violations(ID);
    let begin = format!("  {ID}: {MATRIX}: ");
    assert!(
        named
            .iter()
            .any(|line| line.starts_with(&begin) && line.contains("RKE-032"))
    );

    let twice = good.replacen(&row, &row.repeat(2), 1);
    broken(&copy.with_text(MATRIX, ID, &twice), "a row twice");
    let (moved, _) = row_changed(&good, "RKE-032", |row| row[1] = "`charts`".to_owned());
    broken(&copy.with_text(MATRIX, ID, &moved), "a row in another area");
    let (strange, _) = row_changed(&good, "RKE-032", |row| row[0] = "`RKE-999`".to_owned());
    broken(
        &copy.with_text(MATRIX, ID, &strange),
        "a requirement that no area lists",
    );

    let other = good.replacen("| Requirement |", "| Need |", 1);
    broken(&copy.with_text(MATRIX, ID, &other), "another header");
    let second = format!(
        "{good}\n{}\n|---|---|---|---|---|---|---|---|---|\n",
        header()
    );
    broken(&copy.with_text(MATRIX, ID, &second), "two tables");
    copy.remove(MATRIX);
    let ran = copy.fitness(&[ID]);
    broken(&ran, "no document");
    assert!(ran.out.contains(&begin));
}

/// `UPI-035`, J5.4: the areas come from the concept catalog.
#[test]
fn upi035_the_areas_come_from_the_concept() {
    let copy = Copy::new("matrix-concept");
    let new = "RKE-999";
    let ran = copy.with(CONCEPT, ID, |concept| {
        let area = concept["area"].as_array_mut().unwrap()[0]
            .as_table_mut()
            .unwrap();
        area["requirements"]
            .as_array_mut()
            .unwrap()
            .push(new.into());
    });
    broken(&ran, "a new requirement");
    assert!(
        ran.violations(ID).iter().any(|line| line.contains(new)),
        "{}",
        ran.out
    );
}

/// `UPI-039`, J5.5: the function finds no program to start, needs none, and writes no file.
#[test]
fn upi039_the_function_starts_nothing_and_writes_nothing() {
    let copy = Copy::new("matrix-quiet");
    let before = copy.files();
    let empty = root().join("target/contract-tools/no-programs");
    fs::create_dir_all(&empty).unwrap();
    let mut command = copy.command(&[ID]);
    let ran: Ran = command
        .env("PATH", &empty)
        .env_remove("CARGO")
        .output()
        .unwrap()
        .into();
    ran.passes(ID, "without programs");
    assert_eq!(copy.files(), before);
}
