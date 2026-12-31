//! `capability-matrix-paths` (`upstream-inventory@v2`) on copies of the repository with a matrix
//! built from the concept catalog.

#![expect(
    clippy::expect_used,
    reason = "test helpers stop the test with a message when its setup fails"
)]

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use support::*;

const ID: &str = "capability-matrix-paths";
const MATRIX: &str = "docs/capability-matrix.md";
const CONCEPT: &str = "docs/specs/rune-kit-extended/v5/interfaces.toml";
const HEADER: &str = "| Requirement | Area | Capability | Classification | Status | Source | Example | Tests | Notes |";

/// One planned row for every requirement of every area.
fn rows(copy: &Path) -> Vec<String> {
    let concept: toml::Table = read(&copy.join(CONCEPT)).parse().expect("TOML");
    let mut out = Vec::new();
    for area in concept["area"].as_array().expect("areas") {
        let id = area["id"].as_str().expect("an id");
        for r in area["requirements"].as_array().expect("requirements") {
            let r = r.as_str().expect("a requirement");
            out.push(format!(
                "| `{r}` | `{id}` | Something | `new` | `planned` | — | — | — | — |"
            ));
        }
    }
    out
}

/// A copy with a matrix that passes; the first row is on line 9.
fn copy_with_matrix(name: &str) -> (PathBuf, Vec<String>) {
    let copy = fresh_copy(&format!("matrix-{name}"));
    let rows = rows(&copy);
    write_matrix(&copy, HEADER, &rows);
    (copy, rows)
}

fn write_matrix(copy: &Path, header: &str, rows: &[String]) {
    // The header inside the fence is an example, not a second table.
    let text = format!(
        "# Capability matrix\n\n```\n{HEADER}\n```\n\n{header}\n\
         |---|---|---|---|---|---|---|---|---|\n{}\n\nText.\n",
        rows.join("\n")
    );
    write(&copy.join(MATRIX), &text);
}

fn run(copy: &Path) -> Run {
    fitness_in(copy, &[ID])
}

/// Replaces `from` by `to` in the row of `requirement` and expects a violation on that line.
fn assert_row_fails(name: &str, requirement: &str, from: &str, to: &str) {
    let (copy, mut rows) = copy_with_matrix(name);
    let at = rows
        .iter()
        .position(|r| r.contains(&format!("`{requirement}`")))
        .expect("the requirement has a row");
    rows[at] = rows[at].replacen(from, to, 1);
    write_matrix(&copy, HEADER, &rows);
    assert_fails_with(&run(&copy), ID, &format!("{MATRIX}:{}: ", at + 9));
}

#[test]
fn a_complete_matrix_passes() {
    let (copy, mut rows) = copy_with_matrix("ok");
    assert_passes(&run(&copy), ID);
    write(&copy.join("examples/a.rs"), "");
    write(&copy.join("crates/sim/src/a.rs"), "");
    rows[0] = rows[0].replace(
        "`planned` | — | — | —",
        "`available` | `crates/sim/src/a.rs` | `examples/a.rs` | `tests/smoke.rs`, `src/model`",
    );
    write_matrix(&copy, HEADER, &rows);
    assert_passes(&run(&copy), ID);
}

#[test]
fn the_document_and_its_table_are_required() {
    let (copy, rows) = copy_with_matrix("table");
    let prefix = format!("{MATRIX}: ");
    write_matrix(&copy, &HEADER.replace("Status", "State"), &rows);
    assert_fails_with(&run(&copy), ID, &prefix);
    let twice = [rows.join("\n"), String::new(), HEADER.to_string()];
    write_matrix(&copy, HEADER, &[twice.join("\n"), "|---|".into()]);
    assert_fails_with(&run(&copy), ID, &prefix);
    fs::remove_file(copy.join(MATRIX)).expect("can remove the matrix");
    assert_fails_with(&run(&copy), ID, &prefix);
}

#[test]
fn every_cell_is_checked() {
    for (name, from, to) in [
        ("cell", " | — |", " |"),
        ("status", "`planned`", "`done`"),
        ("class", "`new`", "`reused`"),
        ("plain", "`new`", "new"),
        ("capability", "Something", "—"),
        ("area", "`data-grid`", "`charts`"),
        ("requirement", "`RKE-032`", "`RKE-999`"),
        ("available", "`planned`", "`available`"),
        ("missing-path", "| — |", "| `src/nothing.rs` |"),
        ("dots", "| — |", "| `src/view/../lib.rs` |"),
        ("folder", "— | — | —", "— | `src/lib.rs` | —"),
        ("bare", "| — |", "| src/lib.rs |"),
    ] {
        assert_row_fails(&format!("cell-{name}"), "RKE-032", from, to);
    }
}

#[test]
fn a_missing_and_a_repeated_row_are_reported() {
    let (copy, mut rows) = copy_with_matrix("rows");
    let row = rows.remove(0);
    write_matrix(&copy, HEADER, &rows);
    assert_fails_with(&run(&copy), ID, &format!("{MATRIX}: "));
    rows.insert(0, row.clone());
    rows.push(row);
    write_matrix(&copy, HEADER, &rows);
    assert_fails_with(&run(&copy), ID, &format!("{MATRIX}:{}: ", rows.len() + 8));
}

#[test]
fn a_new_requirement_of_the_concept_needs_a_row() {
    let (copy, _) = copy_with_matrix("concept");
    replace_once(
        &copy.join(CONCEPT),
        "requirements = [\"RKE-105\", \"RKE-120\"]",
        "requirements = [\"RKE-105\", \"RKE-120\", \"RKE-900\"]",
    );
    let run = run(&copy);
    assert_fails_with(&run, ID, &format!("{MATRIX}: "));
    assert!(run.text.contains("RKE-900"), "{}", run.text);
}

#[cfg(unix)]
#[test]
fn a_linked_path_is_not_accepted() {
    let (copy, mut rows) = copy_with_matrix("link");
    std::os::unix::fs::symlink("lib.rs", copy.join("src/linked.rs")).expect("can link");
    rows[0] = rows[0].replacen("| — |", "| `src/linked.rs` |", 1);
    write_matrix(&copy, HEADER, &rows);
    assert_fails_with(&run(&copy), ID, &format!("{MATRIX}:9: "));
}
