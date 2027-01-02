//! Acceptance tests for `cargo xtask fitness`, written from the specification
//! `workspace-and-checks@v1`, run against the catalogs of v3.
//!
//! Journey J2 (each rule violation), journey J3 (running parts of the gate) and the output format and
//! exit codes of `WSC-013` and `WSC-014`. Each violation test copies the repository's tracked inputs to
//! `target/acceptance-tmp/<test-name>/`, makes one change there and runs
//! `xtask fitness --root <copy> <id>` with only the fitness function under test. The real repository
//! is never modified.

#![expect(
    clippy::expect_used,
    reason = "test helpers stop the test with a message when its setup fails"
)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Fitness functions this version implements (`fitness` in the feature catalog).
const IMPLEMENTED: [&str; 12] = [
    "model-without-rune",
    "module-dependencies",
    "module-layout",
    "render-boundary",
    "feature-matrix",
    "one-rune-revision",
    "no-literal-color",
    "no-ambient-access",
    "no-theme-dependency",
    "no-glob-reexport",
    "no-unsafe",
    "build-settings",
];

/// Implemented fitness functions without the slow `feature-matrix`.
const FAST: [&str; 11] = [
    "model-without-rune",
    "module-dependencies",
    "module-layout",
    "render-boundary",
    "one-rune-revision",
    "no-literal-color",
    "no-ambient-access",
    "no-theme-dependency",
    "no-glob-reexport",
    "no-unsafe",
    "build-settings",
];

/// Fitness functions that later specifications add. They ran as `skip` lines until those were implemented:
/// `upstream-inventory` (F-01), `compatibility-record` (F-36) and `token-contract-and-stories` (F-04).
const ADDED: [&str; 4] = [
    "capability-matrix-paths",
    "compatibility-record",
    "no-literal-size",
    "token-contract-complete",
];

/// Path of the architecture catalog, relative to the repository root.
const CATALOG: &str = "docs/specs/rune-kit-extended-architecture/v9/interfaces.toml";

/// Repository inputs copied for a violation test. `crates/` and `xtask/` are copied too, because Cargo needs every
/// workspace member to read the workspace (`no-theme-dependency` runs `cargo metadata`).
const COPIED: [&str; 10] = [
    "Cargo.toml",
    "Cargo.lock",
    "rust-toolchain.toml",
    "clippy.toml",
    ".cargo",
    "crates",
    "src",
    "scripts",
    "docs/specs",
    "xtask",
];

// --- Helpers ---

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the xtask package lives in a directory of the repository root")
        .to_path_buf()
}

fn copy_path(from: &Path, to: &Path) {
    let meta = fs::metadata(from).unwrap_or_else(|e| {
        panic!(
            "expected {} to exist in the repository: {e}",
            from.display()
        )
    });
    if meta.is_dir() {
        fs::create_dir_all(to).expect("can create a directory in the copy");
        for entry in fs::read_dir(from).expect("can read a repository directory") {
            let entry = entry.expect("can read a directory entry");
            let name = entry.file_name();
            if name == "target" || name == ".git" {
                continue;
            }
            copy_path(&entry.path(), &to.join(name));
        }
    } else {
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent).expect("can create a directory in the copy");
        }
        // fs::copy keeps the permission bits, so scripts/cc-lld.sh stays executable.
        fs::copy(from, to).expect("can copy a repository file");
    }
}

/// Copies the repository's tracked inputs to a fresh `target/acceptance-tmp/<test_name>/`.
fn fresh_copy(test_name: &str) -> PathBuf {
    let dest = repo_root()
        .join("target")
        .join("acceptance-tmp")
        .join(test_name);
    if dest.exists() {
        fs::remove_dir_all(&dest).expect("can remove an earlier copy");
    }
    fs::create_dir_all(&dest).expect("can create the copy directory");
    for rel in COPIED {
        copy_path(&repo_root().join(rel), &dest.join(rel));
    }
    dest
}

/// The result of one run of the xtask binary.
struct Run {
    code: i32,
    lines: Vec<String>,
    text: String,
}

impl Run {
    fn has_line(&self, line: &str) -> bool {
        self.lines.iter().any(|l| l == line)
    }

    fn has_line_starting(&self, prefix: &str) -> bool {
        self.lines.iter().any(|l| l.starts_with(prefix))
    }

    fn violation_lines(&self, id: &str) -> Vec<&String> {
        let prefix = format!("  {id}: ");
        self.lines
            .iter()
            .filter(|l| l.starts_with(&prefix))
            .collect()
    }
}

/// Runs the xtask binary in the repository root. Output of stdout and stderr is joined, because the
/// specification does not say which stream a line goes to.
fn xtask(args: &[&str]) -> Run {
    let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(args)
        .current_dir(repo_root())
        .output()
        .expect("the xtask binary starts");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let lines = text.lines().map(|l| l.trim_end().to_string()).collect();
    let code = out
        .status
        .code()
        .expect("xtask exits with a code, not by a signal");
    Run { code, lines, text }
}

/// Runs `xtask fitness --root <copy> <ids>...`.
fn fitness_in(copy: &Path, ids: &[&str]) -> Run {
    let root = copy.to_str().expect("the copy path is UTF-8");
    let mut args = vec!["fitness", "--root", root];
    args.extend_from_slice(ids);
    xtask(&args)
}

fn summary(passed: usize, failed: usize, skipped: usize) -> String {
    format!("check: {passed} passed, {failed} failed, {skipped} skipped")
}

/// Asserts that a run of exactly the one function `id` passed.
fn assert_passes(run: &Run, id: &str) {
    assert_eq!(
        run.code, 0,
        "expected exit code 0 when {id} passes; output:\n{}",
        run.text
    );
    assert!(
        run.has_line(&format!("ok {id}")),
        "expected the line `ok {id}`; output:\n{}",
        run.text
    );
    assert!(
        run.violation_lines(id).is_empty(),
        "expected no violation line of {id}; output:\n{}",
        run.text
    );
    assert!(
        run.has_line(&summary(1, 0, 0)),
        "expected the summary line `{}`; output:\n{}",
        summary(1, 0, 0),
        run.text
    );
}

/// Asserts that a run of exactly the one function `id` failed with a violation line that begins with
/// `  <id>: <path>:` and, where `line` is given, `  <id>: <path>:<line>: `.
fn assert_fails_at(run: &Run, id: &str, path: &str, line: Option<usize>) {
    assert_fails(run, id);
    let prefix = match line {
        Some(n) => format!("  {id}: {path}:{n}: "),
        None => format!("  {id}: {path}:"),
    };
    assert!(
        run.has_line_starting(&prefix),
        "expected a violation line starting with {prefix:?}; output:\n{}",
        run.text
    );
}

/// Asserts that a run of exactly the one function `id` failed with at least one violation line.
fn assert_fails(run: &Run, id: &str) {
    assert_eq!(
        run.code, 1,
        "expected exit code 1 for a violation of {id}; output:\n{}",
        run.text
    );
    assert!(
        run.has_line(&format!("FAIL {id}")),
        "expected the line `FAIL {id}`; output:\n{}",
        run.text
    );
    assert!(
        !run.violation_lines(id).is_empty(),
        "expected at least one violation line `  {id}: ...`; output:\n{}",
        run.text
    );
    assert!(
        run.has_line(&summary(0, 1, 0)),
        "expected the summary line `{}`; output:\n{}",
        summary(0, 1, 0),
        run.text
    );
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("expected to read {}: {e}", path.display()))
}

fn write(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("can create a directory in the copy");
    }
    fs::write(path, content)
        .unwrap_or_else(|e| panic!("expected to write {}: {e}", path.display()));
}

/// Appends one line to a file and returns its 1-based line number.
fn append_line(path: &Path, text: &str) -> usize {
    let mut content = read(path);
    if !content.is_empty() && !content.ends_with('\n') {
        content.push('\n');
    }
    let line = content.lines().count() + 1;
    content.push_str(text);
    content.push('\n');
    write(path, &content);
    line
}

/// Replaces the only occurrence of `from` in a file.
fn replace_once(path: &Path, from: &str, to: &str) {
    let content = read(path);
    assert_eq!(
        content.matches(from).count(),
        1,
        "expected exactly one occurrence of {from:?} in {}",
        path.display()
    );
    write(path, &content.replacen(from, to, 1));
}

/// Returns the 1-based number of the only line of a file whose trimmed text equals `text`.
fn line_of(path: &Path, text: &str) -> usize {
    let content = read(path);
    let found: Vec<usize> = content
        .lines()
        .enumerate()
        .filter(|(_, l)| l.trim() == text)
        .map(|(i, _)| i + 1)
        .collect();
    assert_eq!(
        found.len(),
        1,
        "expected exactly one line {text:?} in {}",
        path.display()
    );
    found[0]
}

/// Removes the line with the given 1-based number from a file.
fn remove_line(path: &Path, number: usize) {
    let content = read(path);
    let kept: Vec<&str> = content
        .lines()
        .enumerate()
        .filter(|(i, _)| i + 1 != number)
        .map(|(_, l)| l)
        .collect();
    write(path, &(kept.join("\n") + "\n"));
}

/// Replaces the line with the given 1-based number in a file.
fn set_line(path: &Path, number: usize, text: &str) {
    let content = read(path);
    let lines: Vec<String> = content
        .lines()
        .enumerate()
        .map(|(i, l)| {
            if i + 1 == number {
                text.to_string()
            } else {
                l.to_string()
            }
        })
        .collect();
    write(path, &(lines.join("\n") + "\n"));
}

/// Parses a TOML file, applies `edit` and writes it back. Formatting and comments are not kept,
/// which `round_trip_of_manifests_keeps_build_settings_passing` shows to be harmless.
fn edit_toml(path: &Path, edit: impl FnOnce(&mut toml::Table)) {
    let mut table: toml::Table = toml::from_str(&read(path))
        .unwrap_or_else(|e| panic!("expected {} to be valid TOML: {e}", path.display()));
    edit(&mut table);
    write(
        path,
        &toml::to_string(&table).expect("a TOML table serializes"),
    );
}

fn table_mut<'a>(table: &'a mut toml::Table, key: &str) -> &'a mut toml::Table {
    table
        .get_mut(key)
        .and_then(toml::Value::as_table_mut)
        .unwrap_or_else(|| panic!("expected a table `{key}`"))
}

fn dependency_mut<'a>(
    manifest: &'a mut toml::Table,
    section: &str,
    name: &str,
) -> &'a mut toml::Table {
    table_mut(table_mut(manifest, section), name)
}

// --- J3: running parts of the gate (WSC-013..WSC-016) ---

/// WSC-015, WSC-013 (J3 step 1): given identities, only those run; the output is exactly their two
/// lines and the summary.
#[test]
fn given_identities_run_only_those() {
    let run = xtask(&["fitness", "no-unsafe", "build-settings"]);
    assert_eq!(
        run.code, 0,
        "expected exit code 0 on the clean checkout; output:\n{}",
        run.text
    );
    let lines: Vec<&str> = run
        .lines
        .iter()
        .map(String::as_str)
        .filter(|l| !l.is_empty())
        .collect();
    let total = summary(2, 0, 0);
    let expected = ["ok no-unsafe", "ok build-settings", total.as_str()];
    assert_eq!(
        lines.len(),
        3,
        "expected exactly the lines {expected:?}; output:\n{}",
        run.text
    );
    for line in expected {
        assert!(
            lines.contains(&line),
            "expected the line {line:?}; output:\n{}",
            run.text
        );
    }
    assert_eq!(
        lines[2], expected[2],
        "expected the summary line last; output:\n{}",
        run.text
    );
}

/// WSC-015, WSC-014 (J3 step 2): an unknown identity prints the known ones and exits with 2.
#[test]
fn unknown_identity_prints_known_ones_and_exits_2() {
    let run = xtask(&["fitness", "no-such-check"]);
    assert_eq!(
        run.code, 2,
        "expected exit code 2 for an unknown identity; output:\n{}",
        run.text
    );
    for id in IMPLEMENTED {
        assert!(
            run.text.contains(id),
            "expected the known identity {id} in the output:\n{}",
            run.text
        );
    }
}

/// WSC-015, WSC-014: an unknown identity among known ones also exits with 2.
#[test]
fn unknown_identity_among_known_ones_exits_2() {
    let run = xtask(&["fitness", "no-unsafe", "no-such-check"]);
    assert_eq!(
        run.code, 2,
        "expected exit code 2 for an unknown identity; output:\n{}",
        run.text
    );
}

/// WSC-014: wrong arguments exit with 2: `--root` without a value.
#[test]
fn root_option_without_value_exits_2() {
    let run = xtask(&["fitness", "--root"]);
    assert_eq!(
        run.code, 2,
        "expected exit code 2 for `--root` without a directory; output:\n{}",
        run.text
    );
}

/// WSC-014: wrong arguments exit with 2: an unknown option.
#[test]
fn unknown_option_exits_2() {
    let run = xtask(&["fitness", "--no-such-option"]);
    assert_eq!(
        run.code, 2,
        "expected exit code 2 for an unknown option; output:\n{}",
        run.text
    );
}

/// WSC-014: wrong arguments exit with 2: an unknown command.
#[test]
fn unknown_command_exits_2() {
    let run = xtask(&["no-such-command"]);
    assert_eq!(
        run.code, 2,
        "expected exit code 2 for an unknown command; output:\n{}",
        run.text
    );
}

/// WSC-013, WSC-014, WSC-015 (J1 step 1 without `feature-matrix`): on the clean checkout every fast
/// fitness function prints `ok <id>`, the summary says 0 failed, and the exit code is 0.
#[test]
fn clean_checkout_passes_every_fast_function() {
    let mut args = vec!["fitness"];
    args.extend_from_slice(&FAST);
    let run = xtask(&args);
    assert_eq!(
        run.code, 0,
        "expected exit code 0 on the clean checkout; output:\n{}",
        run.text
    );
    for id in FAST {
        assert!(
            run.has_line(&format!("ok {id}")),
            "expected the line `ok {id}`; output:\n{}",
            run.text
        );
    }
    assert!(
        run.has_line(&summary(FAST.len(), 0, 0)),
        "expected the summary line `{}`; output:\n{}",
        summary(FAST.len(), 0, 0),
        run.text
    );
}

/// WSC-016, WSC-014 (J3 step 3): `--root` on an unchanged copy passes every fast function.
#[test]
fn root_option_on_unchanged_copy_passes() {
    let copy = fresh_copy("root_option_on_unchanged_copy_passes");
    let run = fitness_in(&copy, &FAST);
    assert_eq!(
        run.code, 0,
        "expected exit code 0 on an unchanged copy; output:\n{}",
        run.text
    );
    for id in FAST {
        assert!(
            run.has_line(&format!("ok {id}")),
            "expected the line `ok {id}`; output:\n{}",
            run.text
        );
    }
}

/// WSC-016 (J3 step 3): `--root <copy>` with a violation reports it, while the checkout passes.
#[test]
fn root_option_reads_the_copy_not_the_checkout() {
    let copy = fresh_copy("root_option_reads_the_copy_not_the_checkout");
    replace_once(&copy.join("src/lib.rs"), "#![forbid(unsafe_code)]", "");
    assert_fails_at(
        &fitness_in(&copy, &["no-unsafe"]),
        "no-unsafe",
        "src/lib.rs",
        None,
    );
    assert_passes(&xtask(&["fitness", "no-unsafe"]), "no-unsafe");
}

/// WSC-015, WSC-018, WSC-020 (J1 step 1, J3 step 5): the full fitness run on the clean checkout,
/// including `feature-matrix`, passes and skips nothing, because every function of a frozen
/// specification is implemented; with only `patterns`, neither jiff nor rune-markdown is in the
/// normal dependency tree.
#[test]
#[ignore = "runs feature-matrix, which type-checks the crate once per feature"]
fn full_fitness_run_with_feature_matrix_passes() {
    let run = xtask(&["fitness"]);
    assert_eq!(
        run.code, 0,
        "expected exit code 0 on the clean checkout; output:\n{}",
        run.text
    );
    for id in IMPLEMENTED.into_iter().chain(ADDED) {
        assert!(
            run.has_line(&format!("ok {id}")),
            "expected the line `ok {id}`; output:\n{}",
            run.text
        );
    }
    let expected = summary(IMPLEMENTED.len() + ADDED.len(), 0, 0);
    assert!(
        run.has_line(&expected),
        "expected the summary line {expected:?}; output:\n{}",
        run.text
    );

    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let tree = Command::new(cargo)
        .args([
            "tree",
            "-e",
            "normal",
            "-p",
            "rune-kit-extended",
            "--no-default-features",
            "--features",
            "patterns",
        ])
        .current_dir(repo_root())
        .output()
        .expect("cargo tree starts");
    assert!(tree.status.success(), "expected cargo tree to succeed");
    let tree = String::from_utf8_lossy(&tree.stdout);
    assert!(
        !tree.contains("jiff v"),
        "expected no jiff with only `patterns`; tree:\n{tree}"
    );
    assert!(
        !tree.contains("rune-markdown v"),
        "expected no rune-markdown with only `patterns`; tree:\n{tree}"
    );
}

// --- J2 step 1: model-without-rune ---

/// WSC-018 (J2 step 1): `use rune_kit::Kit;` in `src/model/grid.rs` is a violation at its line.
#[test]
fn model_without_rune_rejects_rune_kit_in_model() {
    let copy = fresh_copy("model_without_rune_rejects_rune_kit_in_model");
    let line = append_line(&copy.join("src/model/grid.rs"), "use rune_kit::Kit;");
    let run = fitness_in(&copy, &["model-without-rune"]);
    assert_fails_at(&run, "model-without-rune", "src/model/grid.rs", Some(line));
}

/// WSC-018, WSC-019: a `rune::` path in a file under a module directory of the model layer is a
/// violation.
#[test]
fn model_without_rune_rejects_rune_in_nested_model_file() {
    let copy = fresh_copy("model_without_rune_rejects_rune_in_nested_model_file");
    write(
        &copy.join("src/model/plot/scale.rs"),
        "//! Scale.\n\nuse rune::El;\n",
    );
    let run = fitness_in(&copy, &["model-without-rune"]);
    assert_fails_at(
        &run,
        "model-without-rune",
        "src/model/plot/scale.rs",
        Some(3),
    );
}

/// WSC-018: crates of `layer.model.may_use` (jiff, thiserror) are allowed in the model layer.
#[test]
fn model_without_rune_allows_listed_crates() {
    let copy = fresh_copy("model_without_rune_allows_listed_crates");
    append_line(&copy.join("src/model/base.rs"), "use thiserror::Error;");
    append_line(&copy.join("src/model/time.rs"), "use jiff::civil::Date;");
    assert_passes(
        &fitness_in(&copy, &["model-without-rune"]),
        "model-without-rune",
    );
}

/// WSC-018: Rune paths in the view layer are not a model-without-rune violation.
#[test]
fn model_without_rune_ignores_view_layer() {
    let copy = fresh_copy("model_without_rune_ignores_view_layer");
    append_line(&copy.join("src/view/grid.rs"), "use rune_kit::Kit;");
    assert_passes(
        &fitness_in(&copy, &["model-without-rune"]),
        "model-without-rune",
    );
}

// --- J2 step 2: module-dependencies ---

/// WSC-018, WSC-019 (J2 step 2): `use crate::view::grid::X;` in `src/view/charts.rs` is a violation
/// that names both modules.
#[test]
fn module_dependencies_rejects_undeclared_module() {
    let copy = fresh_copy("module_dependencies_rejects_undeclared_module");
    let line = append_line(
        &copy.join("src/view/charts.rs"),
        "use crate::view::grid::X;",
    );
    let run = fitness_in(&copy, &["module-dependencies"]);
    assert_fails_at(
        &run,
        "module-dependencies",
        "src/view/charts.rs",
        Some(line),
    );
    let prefix = format!("  module-dependencies: src/view/charts.rs:{line}: ");
    let violation = run
        .lines
        .iter()
        .find(|l| l.starts_with(&prefix))
        .expect("the violation line exists");
    assert!(
        violation.contains("view.charts") && violation.contains("view.grid"),
        "expected the violation to name view.charts and view.grid: {violation}"
    );
}

/// WSC-018, WSC-019 (J2 step 2): the grouped import `use crate::{view::grid};` fails the same function.
#[test]
fn module_dependencies_rejects_grouped_crate_import() {
    let copy = fresh_copy("module_dependencies_rejects_grouped_crate_import");
    let line = append_line(&copy.join("src/view/charts.rs"), "use crate::{view::grid};");
    let run = fitness_in(&copy, &["module-dependencies"]);
    assert_fails_at(
        &run,
        "module-dependencies",
        "src/view/charts.rs",
        Some(line),
    );
}

/// WSC-019 (`scan.grouped_import`): a grouped crate import is a violation even when it names only an
/// allowed module.
#[test]
fn module_dependencies_rejects_grouped_import_of_allowed_module() {
    let copy = fresh_copy("module_dependencies_rejects_grouped_import_of_allowed_module");
    let line = append_line(
        &copy.join("src/view/charts.rs"),
        "use crate::{model::base::Id};",
    );
    let run = fitness_in(&copy, &["module-dependencies"]);
    assert_fails_at(
        &run,
        "module-dependencies",
        "src/view/charts.rs",
        Some(line),
    );
}

/// WSC-019 (`scan.path_reference`): a `super::` path is resolved against the file's module path;
/// `super::grid` in `src/view/charts.rs` names view.grid.
#[test]
fn module_dependencies_resolves_super_paths() {
    let copy = fresh_copy("module_dependencies_resolves_super_paths");
    let line = append_line(&copy.join("src/view/charts.rs"), "use super::grid::X;");
    let run = fitness_in(&copy, &["module-dependencies"]);
    assert_fails_at(
        &run,
        "module-dependencies",
        "src/view/charts.rs",
        Some(line),
    );
}

/// WSC-019 (`scan.module_of_file`): a file under `src/view/charts/` belongs to view.charts.
#[test]
fn module_dependencies_checks_files_under_module_directory() {
    let copy = fresh_copy("module_dependencies_checks_files_under_module_directory");
    write(
        &copy.join("src/view/charts/axis.rs"),
        "//! Axis.\n\nuse crate::view::grid::X;\n",
    );
    let run = fitness_in(&copy, &["module-dependencies"]);
    assert_fails_at(
        &run,
        "module-dependencies",
        "src/view/charts/axis.rs",
        Some(3),
    );
}

/// WSC-018: references to modules in `depends_on` and `optional_depends_on` are allowed.
#[test]
fn module_dependencies_allows_declared_and_optional_dependencies() {
    let copy = fresh_copy("module_dependencies_allows_declared_and_optional_dependencies");
    let charts = copy.join("src/view/charts.rs");
    append_line(&charts, "use crate::view::tokens::X;");
    append_line(&charts, "use crate::model::chart::Series;");
    append_line(&charts, "use crate::view::export::Y;");
    assert_passes(
        &fitness_in(&copy, &["module-dependencies"]),
        "module-dependencies",
    );
}

// --- J2 step 3: module-layout ---

/// WSC-006 (J2 step 3): removing the `cfg` attribute of model.time in `src/model/mod.rs` fails
/// module-layout with a violation in that file.
#[test]
fn module_layout_rejects_missing_cfg() {
    let copy = fresh_copy("module_layout_rejects_missing_cfg");
    let layer = copy.join("src/model/mod.rs");
    let decl = line_of(&layer, "pub mod time;");
    let content = read(&layer);
    let lines: Vec<&str> = content.lines().map(str::trim).collect();
    let start = lines[..decl - 1]
        .iter()
        .rposition(|l| l.starts_with("#[cfg("))
        .expect("model.time has a cfg attribute");
    assert!(
        !lines[start..decl - 1]
            .iter()
            .any(|l| l.starts_with("pub mod")),
        "expected the cfg attribute of model.time right before `pub mod time;`"
    );
    // rustfmt breaks a long attribute over several lines.
    for line in (start + 1..decl).rev() {
        remove_line(&layer, line);
    }
    let run = fitness_in(&copy, &["module-layout"]);
    assert_fails_at(&run, "module-layout", "src/model/mod.rs", None);
}

/// WSC-006: the features of the attribute are sorted by name; another order is a violation.
#[test]
fn module_layout_rejects_unsorted_features() {
    let copy = fresh_copy("module_layout_rejects_unsorted_features");
    let layer = copy.join("src/model/mod.rs");
    let decl = line_of(&layer, "pub mod time;");
    set_line(
        &layer,
        decl - 1,
        r#"#[cfg(any(feature = "planning", feature = "charts-core", feature = "data-grid"))]"#,
    );
    let run = fitness_in(&copy, &["module-layout"]);
    assert_fails_at(&run, "module-layout", "src/model/mod.rs", None);
}

/// WSC-006: a feature that is missing in an attribute over several lines is a violation.
#[test]
fn module_layout_rejects_missing_feature_in_long_attribute() {
    let copy = fresh_copy("module_layout_rejects_missing_feature_in_long_attribute");
    let layer = copy.join("src/model/mod.rs");
    let decl = line_of(&layer, "pub mod time;");
    let content = read(&layer);
    let lines: Vec<&str> = content.lines().map(str::trim).collect();
    assert_eq!(lines[decl - 2], "))]", "model.time has a long attribute");
    remove_line(&layer, decl - 2);
    let run = fitness_in(&copy, &["module-layout"]);
    assert_fails_at(&run, "module-layout", "src/model/mod.rs", None);
}

/// WSC-006: a module in `always_compiled` has no attribute; adding one is a violation.
#[test]
fn module_layout_rejects_cfg_on_always_compiled_module() {
    let copy = fresh_copy("module_layout_rejects_cfg_on_always_compiled_module");
    let layer = copy.join("src/model/mod.rs");
    let decl = line_of(&layer, "pub mod base;");
    set_line(
        &layer,
        decl,
        "#[cfg(feature = \"patterns\")]\npub mod base;",
    );
    let run = fitness_in(&copy, &["module-layout"]);
    assert_fails_at(&run, "module-layout", "src/model/mod.rs", None);
}

/// WSC-005: a file under a layer that belongs to no catalog module is a violation.
#[test]
fn module_layout_rejects_unknown_module_file() {
    let copy = fresh_copy("module_layout_rejects_unknown_module_file");
    write(
        &copy.join("src/model/extra.rs"),
        "//! Not in the catalog.\n",
    );
    let run = fitness_in(&copy, &["module-layout"]);
    assert_fails_at(&run, "module-layout", "src/model/extra.rs", None);
}

/// WSC-005: a missing module file is a violation.
#[test]
fn module_layout_rejects_missing_module_file() {
    let copy = fresh_copy("module_layout_rejects_missing_module_file");
    fs::remove_file(copy.join("src/view/graph.rs")).expect("src/view/graph.rs exists in the copy");
    let run = fitness_in(&copy, &["module-layout"]);
    assert_fails(&run, "module-layout");
}

/// WSC-005: a module file that does not begin with a module documentation comment is a violation.
#[test]
fn module_layout_rejects_module_file_without_doc_comment() {
    let copy = fresh_copy("module_layout_rejects_module_file_without_doc_comment");
    let file = copy.join("src/model/base.rs");
    let content = read(&file);
    let stripped: Vec<&str> = content
        .lines()
        .filter(|l| !l.trim_start().starts_with("//!"))
        .collect();
    write(&file, &(stripped.join("\n") + "\n"));
    let run = fitness_in(&copy, &["module-layout"]);
    assert_fails_at(&run, "module-layout", "src/model/base.rs", None);
}

// --- J2 step 4: render-boundary ---

/// WSC-018 (J2 step 4): the identifier `canvas` in `src/view/grid.rs` is a violation at its line.
#[test]
fn render_boundary_rejects_canvas_outside_render() {
    let copy = fresh_copy("render_boundary_rejects_canvas_outside_render");
    let line = append_line(&copy.join("src/view/grid.rs"), "use rune::canvas;");
    let run = fitness_in(&copy, &["render-boundary"]);
    assert_fails_at(&run, "render-boundary", "src/view/grid.rs", Some(line));
}

/// WSC-018: an identifier that begins with `on_pointer` outside view.render is a violation.
#[test]
fn render_boundary_rejects_on_pointer_identifier() {
    let copy = fresh_copy("render_boundary_rejects_on_pointer_identifier");
    let line = append_line(
        &copy.join("src/view/charts.rs"),
        "fn f(x: X) { x.on_pointer_down(g); }",
    );
    let run = fitness_in(&copy, &["render-boundary"]);
    assert_fails_at(&run, "render-boundary", "src/view/charts.rs", Some(line));
}

/// WSC-018: the path `text::measure` outside view.render is a violation.
#[test]
fn render_boundary_rejects_text_measure() {
    let copy = fresh_copy("render_boundary_rejects_text_measure");
    let line = append_line(
        &copy.join("src/view/planning.rs"),
        "fn f() { rune::text::measure(s); }",
    );
    let run = fitness_in(&copy, &["render-boundary"]);
    assert_fails_at(&run, "render-boundary", "src/view/planning.rs", Some(line));
}

/// WSC-019 (J2 step 4): `canvas` in comments (line, nested block) and in string, raw string and byte
/// string literals is not a violation.
#[test]
fn render_boundary_ignores_comments_and_literals() {
    let copy = fresh_copy("render_boundary_ignores_comments_and_literals");
    let file = copy.join("src/view/grid.rs");
    append_line(&file, "// canvas");
    append_line(&file, "/* outer /* inner */ canvas */");
    append_line(
        &file,
        "/* a block comment\n   over two lines with canvas */",
    );
    append_line(&file, "const _A: &str = \"canvas\";");
    append_line(&file, "const _B: &str = r#\"a \"quoted\" canvas\"#;");
    append_line(&file, "const _C: &[u8] = b\"canvas\";");
    assert_passes(&fitness_in(&copy, &["render-boundary"]), "render-boundary");
}

/// WSC-018: the rule names the identifier `canvas`; a longer identifier that contains it is allowed.
#[test]
fn render_boundary_allows_longer_identifier() {
    let copy = fresh_copy("render_boundary_allows_longer_identifier");
    append_line(
        &copy.join("src/view/grid.rs"),
        "const _: usize = canvas_size;",
    );
    assert_passes(&fitness_in(&copy, &["render-boundary"]), "render-boundary");
}

/// WSC-018: a module, a field, a value and a variant may be called like Rune's `canvas` and `Shape`.
#[test]
fn render_boundary_allows_own_names() {
    let copy = fresh_copy("render_boundary_allows_own_names");
    let file = copy.join("src/view/grid.rs");
    append_line(&file, "use crate::model::canvas::Canvas;");
    append_line(
        &file,
        "fn f(canvas: &C) -> Form { canvas.get(); s.canvas(); Form::Shape(1) }",
    );
    append_line(&file, "enum Form { Shape(u8) }");
    assert_passes(&fitness_in(&copy, &["render-boundary"]), "render-boundary");
}

/// WSC-018: Rune's names are a violation in a group and where they are used.
#[test]
fn render_boundary_rejects_grouped_and_used_names() {
    for code in [
        "use rune::{El, Shape};",
        "fn f() { Shape::new(); }",
        "fn f() { rune::canvas(s); }",
        "use rune::canvas_with;",
        "fn f() { canvas_with(s); }",
    ] {
        let copy = fresh_copy("render_boundary_rejects_grouped_and_used_names");
        let line = append_line(&copy.join("src/view/grid.rs"), code);
        let run = fitness_in(&copy, &["render-boundary"]);
        assert_fails_at(&run, "render-boundary", "src/view/grid.rs", Some(line));
    }
}

/// WSC-018: `src/view/render.rs` and files under `src/view/render/` may use `canvas`.
#[test]
fn render_boundary_allows_render_module() {
    let copy = fresh_copy("render_boundary_allows_render_module");
    append_line(&copy.join("src/view/render.rs"), "use rune::canvas;");
    write(
        &copy.join("src/view/render/paint.rs"),
        "//! Painting.\n\nuse rune::canvas;\n",
    );
    assert_passes(&fitness_in(&copy, &["render-boundary"]), "render-boundary");
}

// --- J2 step 5: no-literal-color ---

/// WSC-018 (J2 step 5): `Color::hex(0x336699)` in `src/view/charts.rs` is a violation at its line.
#[test]
fn no_literal_color_rejects_hex_outside_tokens() {
    let copy = fresh_copy("no_literal_color_rejects_hex_outside_tokens");
    let line = append_line(
        &copy.join("src/view/charts.rs"),
        "fn f() { let _ = Color::hex(0x336699); }",
    );
    let run = fitness_in(&copy, &["no-literal-color"]);
    assert_fails_at(&run, "no-literal-color", "src/view/charts.rs", Some(line));
}

/// WSC-018: a `Color::` name that begins with `oklch` outside view.tokens is a violation.
#[test]
fn no_literal_color_rejects_oklch() {
    let copy = fresh_copy("no_literal_color_rejects_oklch");
    let line = append_line(
        &copy.join("src/view/grid.rs"),
        "fn f() { let _ = Color::oklch(0.5, 0.1, 200.0); }",
    );
    let run = fitness_in(&copy, &["no-literal-color"]);
    assert_fails_at(&run, "no-literal-color", "src/view/grid.rs", Some(line));
}

/// WSC-018: `Color::srgba_u8` outside view.tokens is a violation.
#[test]
fn no_literal_color_rejects_srgba_u8() {
    let copy = fresh_copy("no_literal_color_rejects_srgba_u8");
    let line = append_line(
        &copy.join("src/view/planning.rs"),
        "fn f() { let _ = Color::srgba_u8(1, 2, 3, 4); }",
    );
    let run = fitness_in(&copy, &["no-literal-color"]);
    assert_fails_at(&run, "no-literal-color", "src/view/planning.rs", Some(line));
}

/// WSC-018: `src/view/tokens.rs` and files under `src/view/tokens/` may construct colors.
#[test]
fn no_literal_color_allows_tokens_module() {
    let copy = fresh_copy("no_literal_color_allows_tokens_module");
    append_line(
        &copy.join("src/view/tokens.rs"),
        "fn f() { let _ = Color::hex(0x336699); }",
    );
    write(
        &copy.join("src/view/tokens/neutral.rs"),
        "//! Neutral tokens.\n\nfn f() { let _ = Color::srgb(0.1, 0.2, 0.3); }\n",
    );
    assert_passes(
        &fitness_in(&copy, &["no-literal-color"]),
        "no-literal-color",
    );
}

// --- J2 step 6: no-ambient-access ---

/// WSC-018 (J2 step 6): `std::fs::read("x")` in `src/model/base.rs` is a violation at its line.
#[test]
fn no_ambient_access_rejects_std_fs() {
    let copy = fresh_copy("no_ambient_access_rejects_std_fs");
    let line = append_line(
        &copy.join("src/model/base.rs"),
        "fn f() { let _ = std::fs::read(\"x\"); }",
    );
    let run = fitness_in(&copy, &["no-ambient-access"]);
    assert_fails_at(&run, "no-ambient-access", "src/model/base.rs", Some(line));
}

/// WSC-018: `Instant::now` is a violation.
#[test]
fn no_ambient_access_rejects_instant_now() {
    let copy = fresh_copy("no_ambient_access_rejects_instant_now");
    let line = append_line(
        &copy.join("src/view/charts.rs"),
        "fn f() { let _ = Instant::now(); }",
    );
    let run = fitness_in(&copy, &["no-ambient-access"]);
    assert_fails_at(&run, "no-ambient-access", "src/view/charts.rs", Some(line));
}

/// WSC-018, WSC-019 (`scan.files`): `std::env` in `src/lib.rs`, which belongs to no module, is a
/// violation.
#[test]
fn no_ambient_access_scans_lib_rs() {
    let copy = fresh_copy("no_ambient_access_scans_lib_rs");
    let line = append_line(
        &copy.join("src/lib.rs"),
        "fn f() { let _ = std::env::var(\"X\"); }",
    );
    let run = fitness_in(&copy, &["no-ambient-access"]);
    assert_fails_at(&run, "no-ambient-access", "src/lib.rs", Some(line));
}

/// WSC-019 (`scan.files`): `std::thread` in a new nested source file is a violation.
#[test]
fn no_ambient_access_scans_nested_files() {
    let copy = fresh_copy("no_ambient_access_scans_nested_files");
    write(
        &copy.join("src/view/charts/worker.rs"),
        "//! Worker.\n\nfn f() { std::thread::spawn(|| ()); }\n",
    );
    let run = fitness_in(&copy, &["no-ambient-access"]);
    assert_fails_at(
        &run,
        "no-ambient-access",
        "src/view/charts/worker.rs",
        Some(3),
    );
}

// --- J2 step 7: no-glob-reexport and no-unsafe ---

/// WSC-018 (J2 step 7): `pub use rune_kit::*;` in `src/lib.rs` is a violation at its line.
#[test]
fn no_glob_reexport_rejects_rune_kit_glob() {
    let copy = fresh_copy("no_glob_reexport_rejects_rune_kit_glob");
    let line = append_line(&copy.join("src/lib.rs"), "pub use rune_kit::*;");
    let run = fitness_in(&copy, &["no-glob-reexport"]);
    assert_fails_at(&run, "no-glob-reexport", "src/lib.rs", Some(line));
}

/// WSC-018: a `pub use` of a path under `rune` that ends in `::*` is a violation in any source file.
#[test]
fn no_glob_reexport_rejects_nested_rune_glob() {
    let copy = fresh_copy("no_glob_reexport_rejects_nested_rune_glob");
    let line = append_line(&copy.join("src/view/grid.rs"), "pub use rune::prelude::*;");
    let run = fitness_in(&copy, &["no-glob-reexport"]);
    assert_fails_at(&run, "no-glob-reexport", "src/view/grid.rs", Some(line));
}

/// WSC-018: a glob import that is not `pub use` is not a no-glob-reexport violation.
#[test]
fn no_glob_reexport_allows_private_glob_import() {
    let copy = fresh_copy("no_glob_reexport_allows_private_glob_import");
    append_line(&copy.join("src/view/grid.rs"), "use rune_kit::*;");
    assert_passes(
        &fitness_in(&copy, &["no-glob-reexport"]),
        "no-glob-reexport",
    );
}

/// WSC-018 (J2 step 7): removing `#![forbid(unsafe_code)]` from `src/lib.rs` fails no-unsafe.
#[test]
fn no_unsafe_rejects_missing_forbid() {
    let copy = fresh_copy("no_unsafe_rejects_missing_forbid");
    replace_once(&copy.join("src/lib.rs"), "#![forbid(unsafe_code)]", "");
    let run = fitness_in(&copy, &["no-unsafe"]);
    assert_fails_at(&run, "no-unsafe", "src/lib.rs", None);
}

// --- J2 steps 8 and 9: build-settings ---

/// Control for the build-settings tests: rewriting the manifest and `.cargo/config.toml` through the
/// TOML parser without a change keeps build-settings passing.
#[test]
fn round_trip_of_manifests_keeps_build_settings_passing() {
    let copy = fresh_copy("round_trip_of_manifests_keeps_build_settings_passing");
    edit_toml(&copy.join("Cargo.toml"), |_| ());
    edit_toml(&copy.join(".cargo/config.toml"), |_| ());
    assert_passes(&fitness_in(&copy, &["build-settings"]), "build-settings");
}

/// WSC-009, WSC-018 (J2 step 8): Rune with default features fails build-settings.
#[test]
fn build_settings_rejects_rune_default_features() {
    let copy = fresh_copy("build_settings_rejects_rune_default_features");
    edit_toml(&copy.join("Cargo.toml"), |m| {
        dependency_mut(m, "dependencies", "rune").insert("default-features".into(), true.into());
    });
    assert_fails_at(
        &fitness_in(&copy, &["build-settings"]),
        "build-settings",
        "Cargo.toml",
        None,
    );
}

/// WSC-002, WSC-018: Rune Kit with default features fails build-settings.
#[test]
fn build_settings_rejects_rune_kit_default_features() {
    let copy = fresh_copy("build_settings_rejects_rune_kit_default_features");
    edit_toml(&copy.join("Cargo.toml"), |m| {
        dependency_mut(m, "dependencies", "rune-kit")
            .insert("default-features".into(), true.into());
    });
    assert_fails_at(
        &fitness_in(&copy, &["build-settings"]),
        "build-settings",
        "Cargo.toml",
        None,
    );
}

/// WSC-002, WSC-018: a Rune test feature (`headless`) in the normal dependency fails build-settings.
#[test]
fn build_settings_rejects_extra_rune_feature() {
    let copy = fresh_copy("build_settings_rejects_extra_rune_feature");
    edit_toml(&copy.join("Cargo.toml"), |m| {
        let rune = dependency_mut(m, "dependencies", "rune");
        let features = rune
            .get_mut("features")
            .and_then(toml::Value::as_array_mut)
            .expect("rune has a features list");
        features.push("headless".into());
    });
    assert_fails_at(
        &fitness_in(&copy, &["build-settings"]),
        "build-settings",
        "Cargo.toml",
        None,
    );
}

/// WSC-002, WSC-018: jiff with default features fails build-settings.
#[test]
fn build_settings_rejects_jiff_default_features() {
    let copy = fresh_copy("build_settings_rejects_jiff_default_features");
    edit_toml(&copy.join("Cargo.toml"), |m| {
        dependency_mut(m, "dependencies", "jiff").insert("default-features".into(), true.into());
    });
    assert_fails_at(
        &fitness_in(&copy, &["build-settings"]),
        "build-settings",
        "Cargo.toml",
        None,
    );
}

/// WSC-002, WSC-004 (J7 step 1): serde must be optional and only its own feature enables it.
#[test]
fn build_settings_rejects_serde_outside_its_feature() {
    let copy = fresh_copy("build_settings_rejects_required_serde");
    edit_toml(&copy.join("Cargo.toml"), |m| {
        dependency_mut(m, "dependencies", "serde").remove("optional");
    });
    let other = fresh_copy("build_settings_rejects_serde_in_another_feature");
    edit_toml(&other.join("Cargo.toml"), |m| {
        table_mut(m, "features").insert("export".into(), vec!["dep:serde"].into());
    });
    for copy in [copy, other] {
        assert_fails_at(
            &fitness_in(&copy, &["build-settings"]),
            "build-settings",
            "Cargo.toml",
            None,
        );
    }
}

fn dependency_profile(manifest: &mut toml::Table) -> &mut toml::Table {
    table_mut(
        table_mut(table_mut(table_mut(manifest, "profile"), "dev"), "package"),
        "*",
    )
}

/// WSC-009, WSC-018 (J2 step 8): `debug = true` in the dependency profile fails build-settings.
#[test]
fn build_settings_rejects_debug_in_profile() {
    let copy = fresh_copy("build_settings_rejects_debug_in_profile");
    edit_toml(&copy.join("Cargo.toml"), |m| {
        dependency_profile(m).insert("debug".into(), true.into());
    });
    assert_fails_at(
        &fitness_in(&copy, &["build-settings"]),
        "build-settings",
        "Cargo.toml",
        None,
    );
}

/// WSC-009, WSC-018: another `codegen-units` in the dependency profile fails build-settings.
#[test]
fn build_settings_rejects_other_codegen_units() {
    let copy = fresh_copy("build_settings_rejects_other_codegen_units");
    edit_toml(&copy.join("Cargo.toml"), |m| {
        dependency_profile(m).insert("codegen-units".into(), 256.into());
    });
    assert_fails_at(
        &fitness_in(&copy, &["build-settings"]),
        "build-settings",
        "Cargo.toml",
        None,
    );
}

fn remove_linker(test_name: &str, triple: &str) {
    let copy = fresh_copy(test_name);
    edit_toml(&copy.join(".cargo/config.toml"), |c| {
        let removed = table_mut(table_mut(c, "target"), triple).remove("linker");
        assert!(
            removed.is_some(),
            "expected a linker for {triple} in .cargo/config.toml"
        );
    });
    let run = fitness_in(&copy, &["build-settings"]);
    assert_fails_at(&run, "build-settings", ".cargo/config.toml", None);
}

/// WSC-010, WSC-018 (J2 step 8): removing the linker of x86_64-unknown-linux-gnu fails build-settings.
#[test]
fn build_settings_rejects_missing_x86_64_linker() {
    remove_linker(
        "build_settings_rejects_missing_x86_64_linker",
        "x86_64-unknown-linux-gnu",
    );
}

/// WSC-010, WSC-018 (J2 step 8): removing the linker of aarch64-unknown-linux-gnu fails build-settings.
#[test]
fn build_settings_rejects_missing_aarch64_linker() {
    remove_linker(
        "build_settings_rejects_missing_aarch64_linker",
        "aarch64-unknown-linux-gnu",
    );
}

/// WSC-010, WSC-018: a linker other than `scripts/cc-lld.sh` fails build-settings.
#[test]
fn build_settings_rejects_other_linker() {
    let copy = fresh_copy("build_settings_rejects_other_linker");
    edit_toml(&copy.join(".cargo/config.toml"), |c| {
        table_mut(table_mut(c, "target"), "x86_64-unknown-linux-gnu")
            .insert("linker".into(), "cc".into());
    });
    let run = fitness_in(&copy, &["build-settings"]);
    assert_fails_at(&run, "build-settings", ".cargo/config.toml", None);
}

/// WSC-010, WSC-018: a `scripts/cc-lld.sh` that is not executable fails build-settings.
#[cfg(unix)]
#[test]
fn build_settings_rejects_script_not_executable() {
    use std::os::unix::fs::PermissionsExt;
    let copy = fresh_copy("build_settings_rejects_script_not_executable");
    let script = copy.join("scripts/cc-lld.sh");
    fs::set_permissions(&script, fs::Permissions::from_mode(0o644)).expect("can change the mode");
    let run = fitness_in(&copy, &["build-settings"]);
    assert_fails_at(&run, "build-settings", "scripts/cc-lld.sh", None);
}

/// WSC-010, WSC-018: a missing `scripts/cc-lld.sh` fails build-settings.
#[test]
fn build_settings_rejects_missing_script() {
    let copy = fresh_copy("build_settings_rejects_missing_script");
    fs::remove_file(copy.join("scripts/cc-lld.sh")).expect("the script exists in the copy");
    assert_fails(&fitness_in(&copy, &["build-settings"]), "build-settings");
}

fn feature_mut<'a>(manifest: &'a mut toml::Table, name: &str) -> &'a mut Vec<toml::Value> {
    table_mut(manifest, "features")
        .get_mut(name)
        .and_then(toml::Value::as_array_mut)
        .unwrap_or_else(|| panic!("expected the feature {name} in the manifest"))
}

/// WSC-004, WSC-018 (J2 step 9): adding `"rune-kit/chart"` to the feature `patterns` fails
/// build-settings.
#[test]
fn build_settings_rejects_extra_rune_kit_feature() {
    let copy = fresh_copy("build_settings_rejects_extra_rune_kit_feature");
    edit_toml(&copy.join("Cargo.toml"), |m| {
        feature_mut(m, "patterns").push("rune-kit/chart".into());
    });
    assert_fails_at(
        &fitness_in(&copy, &["build-settings"]),
        "build-settings",
        "Cargo.toml",
        None,
    );
}

/// WSC-004, WSC-018: removing `"rune-kit/table"` from the feature `data-grid` fails build-settings.
#[test]
fn build_settings_rejects_missing_rune_kit_feature() {
    let copy = fresh_copy("build_settings_rejects_missing_rune_kit_feature");
    edit_toml(&copy.join("Cargo.toml"), |m| {
        feature_mut(m, "data-grid-base").retain(|v| v.as_str() != Some("rune-kit/table"));
    });
    assert_fails_at(
        &fitness_in(&copy, &["build-settings"]),
        "build-settings",
        "Cargo.toml",
        None,
    );
}

/// WSC-004, WSC-018: removing an enabled feature (`patterns` from `workbench`) fails build-settings.
#[test]
fn build_settings_rejects_missing_enabled_feature() {
    let copy = fresh_copy("build_settings_rejects_missing_enabled_feature");
    edit_toml(&copy.join("Cargo.toml"), |m| {
        feature_mut(m, "workbench").retain(|v| v.as_str() != Some("patterns"));
    });
    assert_fails_at(
        &fitness_in(&copy, &["build-settings"]),
        "build-settings",
        "Cargo.toml",
        None,
    );
}

/// WSC-004, WSC-018: a non-empty `default` feature fails build-settings.
#[test]
fn build_settings_rejects_non_empty_default() {
    let copy = fresh_copy("build_settings_rejects_non_empty_default");
    edit_toml(&copy.join("Cargo.toml"), |m| {
        table_mut(m, "features")
            .insert("default".into(), vec![toml::Value::from("patterns")].into());
    });
    assert_fails_at(
        &fitness_in(&copy, &["build-settings"]),
        "build-settings",
        "Cargo.toml",
        None,
    );
}

// --- J2 step 10: one-rune-revision ---

/// WSC-018 (J2 step 10): one Rune package of `Cargo.lock` at another revision fails one-rune-revision.
#[test]
fn one_rune_revision_rejects_second_revision() {
    let copy = fresh_copy("one_rune_revision_rejects_second_revision");
    let lock = copy.join("Cargo.lock");
    let content = read(&lock);
    let mut changed = false;
    let lines: Vec<String> = content
        .lines()
        .map(|l| {
            if !changed
                && l.starts_with("source = \"git+https://github.com/anomalyco/rune")
                && let Some(hash) = l.rfind('#')
            {
                changed = true;
                return format!("{}#{}\"", &l[..hash], "0".repeat(40));
            }
            l.to_string()
        })
        .collect();
    assert!(
        changed,
        "expected a Rune package with a git source in Cargo.lock"
    );
    write(&lock, &(lines.join("\n") + "\n"));
    let run = fitness_in(&copy, &["one-rune-revision"]);
    assert_fails_at(&run, "one-rune-revision", "Cargo.lock", None);
}

/// WSC-018: a `Cargo.lock` without any Rune package fails one-rune-revision ("there is at least one").
#[test]
fn one_rune_revision_rejects_no_rune_package() {
    let copy = fresh_copy("one_rune_revision_rejects_no_rune_package");
    let lock = copy.join("Cargo.lock");
    let content = read(&lock);
    let lines: Vec<&str> = content
        .lines()
        .filter(|l| !l.starts_with("source = \"git+https://github.com/anomalyco/rune"))
        .collect();
    write(&lock, &(lines.join("\n") + "\n"));
    assert_fails(
        &fitness_in(&copy, &["one-rune-revision"]),
        "one-rune-revision",
    );
}

// --- J2 step 11: no-theme-dependency ---

fn add_theme_package(copy: &Path) {
    write(
        &copy.join("vendor/rune-theme-test/Cargo.toml"),
        "[package]\nname = \"rune-theme-test\"\nversion = \"0.0.0\"\nedition = \"2024\"\npublish = false\n",
    );
    write(
        &copy.join("vendor/rune-theme-test/src/lib.rs"),
        "//! Test theme.\n",
    );
}

fn theme_dependency() -> toml::Value {
    let mut dep = toml::Table::new();
    dep.insert("path".into(), "vendor/rune-theme-test".into());
    dep.into()
}

/// WSC-018 (J2 step 11): a path dependency on `rune-theme-test` fails no-theme-dependency.
#[test]
fn no_theme_dependency_rejects_theme_package() {
    let copy = fresh_copy("no_theme_dependency_rejects_theme_package");
    add_theme_package(&copy);
    edit_toml(&copy.join("Cargo.toml"), |m| {
        table_mut(m, "dependencies").insert("rune-theme-test".into(), theme_dependency());
    });
    assert_fails(
        &fitness_in(&copy, &["no-theme-dependency"]),
        "no-theme-dependency",
    );
}

/// WSC-018: a development dependency on `rune-theme-test` also fails no-theme-dependency, because
/// `cargo metadata` lists development dependencies.
#[test]
fn no_theme_dependency_rejects_theme_dev_dependency() {
    let copy = fresh_copy("no_theme_dependency_rejects_theme_dev_dependency");
    add_theme_package(&copy);
    edit_toml(&copy.join("Cargo.toml"), |m| {
        table_mut(m, "dev-dependencies").insert("rune-theme-test".into(), theme_dependency());
    });
    assert_fails(
        &fitness_in(&copy, &["no-theme-dependency"]),
        "no-theme-dependency",
    );
}

// --- J3 step 4 and WSC-017: the catalog drives the checks ---

/// WSC-017 (J3 step 4): adding view.grid to the `depends_on` of view.charts in the catalog makes
/// `use crate::view::grid::X;` in `src/view/charts.rs` pass, without a change to xtask.
#[test]
fn module_dependencies_follows_catalog_depends_on() {
    let copy = fresh_copy("module_dependencies_follows_catalog_depends_on");
    append_line(
        &copy.join("src/view/charts.rs"),
        "use crate::view::grid::X;",
    );
    let catalog = copy.join(CATALOG);
    let content = read(&catalog);
    let block = content
        .find("id = \"view.charts\"")
        .expect("the catalog has view.charts");
    let key = "depends_on = [";
    let at = block
        + content[block..]
            .find(key)
            .expect("view.charts has depends_on")
        + key.len();
    let mut changed = content.clone();
    changed.insert_str(at, "\"view.grid\", ");
    write(&catalog, &changed);
    assert_passes(
        &fitness_in(&copy, &["module-dependencies"]),
        "module-dependencies",
    );
}

/// WSC-017: removing thiserror from `layer.model.may_use` in the catalog makes `use thiserror::Error;`
/// in the model layer a model-without-rune violation.
#[test]
fn model_without_rune_follows_catalog_may_use() {
    let copy = fresh_copy("model_without_rune_follows_catalog_may_use");
    let line = append_line(&copy.join("src/model/base.rs"), "use thiserror::Error;");
    replace_once(
        &copy.join(CATALOG),
        r#"may_use = ["jiff", "miniz_oxide", "ratex-layout", "ratex-parser", "ratex-types", "roxmltree", "serde", "serde_json", "thiserror"]"#,
        r#"may_use = ["jiff", "miniz_oxide", "ratex-layout", "ratex-parser", "ratex-types", "roxmltree", "serde", "serde_json"]"#,
    );
    let run = fitness_in(&copy, &["model-without-rune"]);
    assert_fails_at(&run, "model-without-rune", "src/model/base.rs", Some(line));
}

/// WSC-017: a module added to the catalog and to `always_compiled` is required by module-layout.
#[test]
fn module_layout_follows_catalog_modules() {
    let copy = fresh_copy("module_layout_follows_catalog_modules");
    let catalog = copy.join(CATALOG);
    replace_once(
        &catalog,
        r#"always_compiled = ["model.base", "view.tokens", "view.messages"]"#,
        r#"always_compiled = ["model.base", "view.tokens", "view.messages", "view.extra"]"#,
    );
    append_line(
        &catalog,
        "\n[[module]]\nid = \"view.extra\"\nprovides = []\ndepends_on = []",
    );
    let run = fitness_in(&copy, &["module-layout"]);
    assert_fails(&run, "module-layout");
    assert!(
        run.violation_lines("module-layout")
            .iter()
            .any(|l| l.contains("extra")),
        "expected a violation about view.extra; output:\n{}",
        run.text
    );
}

/// WSC-017: changing `build.jiff` in the catalog makes the unchanged manifest a build-settings
/// violation.
#[test]
fn build_settings_follows_catalog_build() {
    let copy = fresh_copy("build_settings_follows_catalog_build");
    replace_once(
        &copy.join(CATALOG),
        r#"jiff = { default-features = false, features = ["std", "tzdb-bundle-always"] }"#,
        r#"jiff = { default-features = false, features = ["std"] }"#,
    );
    assert_fails_at(
        &fitness_in(&copy, &["build-settings"]),
        "build-settings",
        "Cargo.toml",
        None,
    );
}
