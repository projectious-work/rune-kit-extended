//! `token-contract-complete` (`token-contract-and-stories@v1`, journey J4).

#![expect(
    clippy::expect_used,
    reason = "test helpers stop the test with a message when its setup fails"
)]

mod support;

use std::path::PathBuf;
use support::*;

const ID: &str = "token-contract-complete";
const CONTRACT: &str = "docs/token-contract.md";
const SPEC: &str = "docs/specs/token-contract-and-stories/v1/SPEC.toml";
const GRID: &str = "src/view/tokens/grid.rs";

/// A copy whose specification says that it is frozen, so that the function exists.
fn copy(name: &str) -> PathBuf {
    let copy = fresh_copy(&format!("tokens-{name}"));
    copy_path(&repo_root().join(CONTRACT), &copy.join(CONTRACT));
    let spec = copy.join(SPEC);
    write(&spec, &read(&spec).replace("\"draft\"", "\"frozen\""));
    copy
}

/// The line `n` (1-based) and text of the row of `focus` in the section of `GridTokens`.
fn focus_row(copy: &std::path::Path) -> (usize, String) {
    let text = read(&copy.join(CONTRACT));
    let mut lines = text.lines().enumerate();
    lines
        .by_ref()
        .find(|(_, l)| *l == "## GridTokens")
        .expect("the section");
    let (n, row) = lines
        .find(|(_, l)| l.starts_with("| `focus` |"))
        .expect("the row");
    (n + 1, row.to_string())
}

#[test]
fn the_repository_passes_and_private_fields_do_not_count() {
    let copy = copy("passes");
    assert_passes(&fitness_in(&copy, &[ID]), ID);
    let field = "    pub row_height: f32,\n}";
    replace_once(
        &copy.join(GRID),
        field,
        "    pub row_height: f32,\n    pub(crate) b: f32,\n    a: f32,\n}",
    );
    assert_passes(&fitness_in(&copy, &[ID]), ID);
}

#[test]
fn a_new_field_needs_a_row() {
    let copy = copy("new-field");
    let field = "    pub row_height: f32,\n}";
    replace_once(
        &copy.join(GRID),
        field,
        "    pub row_height: f32,\n    pub blink: Color,\n}",
    );
    let run = fitness_in(&copy, &[ID]);
    assert_fails_with(
        &run,
        ID,
        &format!("{CONTRACT}: GridTokens.blink has no row"),
    );
    assert_eq!(run.violations(ID).len(), 1, "{}", run.text);
}

/// The name of a copy, the edit of the row of `focus` and the end of the expected message.
type Case = (&'static str, fn(&str) -> String, &'static str);

#[test]
fn rows_and_fields_match_one_to_one() {
    let cases: [Case; 4] = [
        (
            "removed",
            |_| String::new(),
            ": GridTokens.focus has no row",
        ),
        (
            "unknown",
            |r| format!("{r}\n{}", r.replace("focus", "blink")),
            ":{+1}: GridTokens.blink is no public field",
        ),
        (
            "twice",
            |r| format!("{r}\n{r}"),
            ":{+1}: GridTokens.focus has a second row",
        ),
        (
            "empty",
            |r| {
                let mut cells: Vec<&str> = r.split('|').collect();
                cells[2] = " ";
                cells.join("|")
            },
            ":{+0}: GridTokens.focus has an empty cell",
        ),
    ];
    for (name, edit, message) in cases {
        let copy = copy(name);
        let (line, row) = focus_row(&copy);
        let new = edit(&row);
        let from = if new.is_empty() {
            format!("{row}\n")
        } else {
            row
        };
        replace_once(&copy.join(CONTRACT), &from, &new);
        let message = message
            .replace("{+0}", &line.to_string())
            .replace("{+1}", &(line + 1).to_string());
        assert_fails_with(
            &fitness_in(&copy, &[ID]),
            ID,
            &format!("{CONTRACT}{message}"),
        );
    }
}

#[test]
fn a_missing_section_or_document_is_reported() {
    let copy = copy("section");
    replace_once(&copy.join(CONTRACT), "## GridTokens\n", "## Grid\n");
    let run = fitness_in(&copy, &[ID]);
    assert_fails_with(
        &run,
        ID,
        &format!("{CONTRACT}: the section ## GridTokens is missing"),
    );
    std::fs::remove_file(copy.join(CONTRACT)).expect("can remove the document");
    assert_fails_with(
        &fitness_in(&copy, &[ID]),
        ID,
        &format!("{CONTRACT}: the file is missing"),
    );
}
