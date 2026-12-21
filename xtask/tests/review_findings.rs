//! Negative tests for the findings of the post-integration review of F-02 (2026-12-21), see
//! `docs/dev-notes/F-02-workspace-and-local-checks.md`. Each test copies the repository's inputs to
//! `target/acceptance-tmp/review-<name>/`, makes one change and runs `xtask fitness --root <copy>`, as
//! the acceptance tests do. The real repository is never modified.

#![expect(
    clippy::expect_used,
    reason = "test helpers stop the test with a message when its setup fails"
)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const CATALOG: &str = "docs/specs/rune-kit-extended-architecture/v1/interfaces.toml";

const COPIED: [&str; 9] = [
    "Cargo.toml",
    "Cargo.lock",
    "rust-toolchain.toml",
    "clippy.toml",
    ".cargo",
    "src",
    "scripts",
    "docs/specs",
    "xtask",
];

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives in the repository root")
        .to_path_buf()
}

fn copy_path(from: &Path, to: &Path) {
    let meta = fs::metadata(from).expect("a repository input exists");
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
        fs::copy(from, to).expect("can copy a repository file");
    }
}

fn fresh_copy(name: &str) -> PathBuf {
    let dest = repo_root()
        .join("target/acceptance-tmp")
        .join(format!("review-{name}"));
    if dest.exists() {
        fs::remove_dir_all(&dest).expect("can remove an earlier copy");
    }
    fs::create_dir_all(&dest).expect("can create the copy directory");
    for rel in COPIED {
        copy_path(&repo_root().join(rel), &dest.join(rel));
    }
    dest
}

struct Run {
    code: i32,
    stdout: Vec<String>,
    stderr: Vec<String>,
    text: String,
}

impl Run {
    fn violations(&self, id: &str) -> Vec<&String> {
        let prefix = format!("  {id}: ");
        self.stdout
            .iter()
            .filter(|l| l.starts_with(&prefix))
            .collect()
    }
}

fn xtask(args: &[&str]) -> Run {
    let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(args)
        .current_dir(repo_root())
        .output()
        .expect("the xtask binary starts");
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    Run {
        code: out.status.code().expect("xtask exits with a code"),
        stdout: stdout.lines().map(str::to_string).collect(),
        stderr: stderr.lines().map(str::to_string).collect(),
        text: format!("{stdout}{stderr}"),
    }
}

fn fitness_in(copy: &Path, ids: &[&str]) -> Run {
    let root = copy.to_str().expect("the copy path is UTF-8");
    let mut args = vec!["fitness", "--root", root];
    args.extend_from_slice(ids);
    xtask(&args)
}

/// The run of the one function `id` failed, and every line between `FAIL <id>` and the summary is
/// a single violation line of it (`WSC-018`).
fn assert_fails(run: &Run, id: &str) {
    assert_eq!(run.code, 1, "expected exit 1; output:\n{}", run.text);
    let fail = format!("FAIL {id}");
    let at = run
        .stdout
        .iter()
        .position(|l| *l == fail)
        .unwrap_or_else(|| panic!("expected `{fail}`; output:\n{}", run.text));
    let rest = &run.stdout[at + 1..];
    assert!(
        rest.len() >= 2,
        "expected violations and a summary; output:\n{}",
        run.text
    );
    let (summary, lines) = rest.split_last().expect("not empty");
    assert_eq!(
        summary, "check: 0 passed, 1 failed, 0 skipped",
        "{}",
        run.text
    );
    for l in lines {
        assert!(
            l.starts_with(&format!("  {id}: ")),
            "every line after `{fail}` is one violation line; got {l:?}; output:\n{}",
            run.text
        );
    }
}

fn assert_fails_with(run: &Run, id: &str, prefix: &str) {
    assert_fails(run, id);
    let want = format!("  {id}: {prefix}");
    assert!(
        run.violations(id).iter().any(|l| l.starts_with(&want)),
        "expected a violation starting with {want:?}; output:\n{}",
        run.text
    );
}

fn assert_passes(run: &Run, id: &str) {
    assert_eq!(run.code, 0, "expected exit 0; output:\n{}", run.text);
    assert!(
        run.stdout.iter().any(|l| *l == format!("ok {id}")),
        "expected `ok {id}`; output:\n{}",
        run.text
    );
}

/// A setup error: `xtask: <reason>` on standard error, exit 1 (`output.setup_error`).
fn assert_setup_error(run: &Run, reason: &str) {
    assert_eq!(run.code, 1, "expected exit 1; output:\n{}", run.text);
    assert!(
        run.stderr
            .iter()
            .any(|l| l.starts_with("xtask: ") && l.contains(reason)),
        "expected `xtask: ...{reason}...` on stderr; output:\n{}",
        run.text
    );
    assert!(
        !run.stdout.iter().any(|l| l.starts_with("ok ")),
        "no function passes; output:\n{}",
        run.text
    );
}

fn read(p: &Path) -> String {
    fs::read_to_string(p).expect("can read a file of the copy")
}

fn write(p: &Path, s: &str) {
    if let Some(d) = p.parent() {
        fs::create_dir_all(d).expect("can create a directory in the copy");
    }
    fs::write(p, s).expect("can write a file of the copy");
}

fn append(p: &Path, s: &str) -> usize {
    let mut c = read(p);
    if !c.ends_with('\n') {
        c.push('\n');
    }
    let line = c.lines().count() + 1;
    c.push_str(s);
    c.push('\n');
    write(p, &c);
    line
}

fn replace_once(p: &Path, from: &str, to: &str) {
    let c = read(p);
    assert_eq!(
        c.matches(from).count(),
        1,
        "one {from:?} in {}",
        p.display()
    );
    write(p, &c.replacen(from, to, 1));
}

// --- F1: Cargo runs with --locked ---

/// F1: a manifest that no longer fits Cargo.lock fails no-theme-dependency, reported as one
/// violation line, and leaves Cargo.lock byte-identical.
#[test]
fn f1_cargo_metadata_is_locked() {
    let copy = fresh_copy("f1-locked");
    let lock = fs::read(copy.join("Cargo.lock")).expect("the copy has a lock file");
    replace_once(
        &copy.join("Cargo.toml"),
        "thiserror = \"2\"\n",
        "thiserror = \"2\"\nserde_json = \"1\"\n",
    );
    let run = fitness_in(&copy, &["no-theme-dependency"]);
    assert_eq!(
        fs::read(copy.join("Cargo.lock")).expect("the lock file is still there"),
        lock,
        "Cargo.lock must stay byte-identical; output:\n{}",
        run.text
    );
    assert_fails(&run, "no-theme-dependency");
    assert_eq!(
        run.violations("no-theme-dependency").len(),
        1,
        "{}",
        run.text
    );
}

// --- F2: grouped imports ---

#[test]
fn f2_grouped_std_imports_are_ambient_access() {
    for (n, src) in [
        (1, "use std::{fs, env};"),
        (2, "use std::{process::Command, thread::sleep};"),
        (3, "use ::std::{net};"),
        (
            4,
            "use std::time::{Instant, Duration}; fn f() { let _ = Instant::now(); }",
        ),
    ] {
        let copy = fresh_copy(&format!("f2-ambient-{n}"));
        let line = append(&copy.join("src/model/base.rs"), src);
        let run = fitness_in(&copy, &["no-ambient-access"]);
        assert_fails_with(
            &run,
            "no-ambient-access",
            &format!("src/model/base.rs:{line}: "),
        );
    }
}

#[test]
fn f2_harmless_grouped_std_import_passes() {
    let copy = fresh_copy("f2-ambient-ok");
    append(
        &copy.join("src/model/base.rs"),
        "use std::{fmt, collections::BTreeMap};",
    );
    assert_passes(
        &fitness_in(&copy, &["no-ambient-access"]),
        "no-ambient-access",
    );
}

#[test]
fn f2_grouped_text_measure_crosses_the_render_boundary() {
    let copy = fresh_copy("f2-measure");
    let line = append(&copy.join("src/view/grid.rs"), "use rune::text::{measure};");
    let run = fitness_in(&copy, &["render-boundary"]);
    assert_fails_with(
        &run,
        "render-boundary",
        &format!("src/view/grid.rs:{line}: "),
    );
}

#[test]
fn f2_glob_inside_a_group_is_a_glob_reexport() {
    let copy = fresh_copy("f2-glob");
    let line = append(&copy.join("src/lib.rs"), "pub use rune_kit::{self, *};");
    let run = fitness_in(&copy, &["no-glob-reexport"]);
    assert_fails_with(&run, "no-glob-reexport", &format!("src/lib.rs:{line}: "));
}

// --- F3: build-settings compares exactly ---

fn assert_build_settings_fails(name: &str, from: &str, to: &str) {
    let copy = fresh_copy(&format!("f3-{name}"));
    replace_once(&copy.join("Cargo.toml"), from, to);
    let run = fitness_in(&copy, &["build-settings"]);
    assert_fails_with(&run, "build-settings", "Cargo.toml: ");
}

#[test]
fn f3a_feature_enabling_rune_feature_fails() {
    assert_build_settings_fails(
        "rune-headless",
        "data-grid = [\"patterns\", \"dep:jiff\", \"rune-kit/table\"]",
        "data-grid = [\"patterns\", \"dep:jiff\", \"rune-kit/table\", \"rune/headless\"]",
    );
    assert_build_settings_fails(
        "rune-optional-headless",
        "export = []",
        "export = [\"rune?/headless\"]",
    );
}

#[test]
fn f3b_dev_rune_without_headless_fails() {
    assert_build_settings_fails(
        "dev-headless",
        "\"accessibility\", \"headless\", \"json\"]",
        "\"accessibility\", \"json\"]",
    );
}

#[test]
fn f3c_wrong_or_extra_dependency_fails() {
    assert_build_settings_fails("thiserror-1", "thiserror = \"2\"", "thiserror = \"1\"");
    assert_build_settings_fails(
        "extra-serde",
        "thiserror = \"2\"",
        "thiserror = \"2\"\nserde = \"1\"",
    );
}

#[test]
fn f3d_jiff_version_fails() {
    assert_build_settings_fails(
        "jiff-version",
        "jiff = { version = \"1.1\"",
        "jiff = { version = \"0.2\"",
    );
}

#[test]
fn f3e_feature_enabling_another_catalog_feature_fails() {
    assert_build_settings_fails(
        "patterns-export",
        "patterns = [\"rune-kit/menu\"]",
        "patterns = [\"rune-kit/menu\", \"export\"]",
    );
}

#[test]
fn f3f_optional_rune_kit_feature_fails() {
    assert_build_settings_fails(
        "rune-kit-optional",
        "patterns = [\"rune-kit/menu\"]",
        "patterns = [\"rune-kit/menu\", \"rune-kit?/table\"]",
    );
}

// --- F4: the catalog's module graph is acyclic ---

#[test]
fn f4_cycle_in_the_catalog_graph_fails() {
    let copy = fresh_copy("f4-cycle");
    let catalog = copy.join(CATALOG);
    replace_once(
        &catalog,
        "id = \"model.base\"\nprovides = [",
        "id = \"model.base\"\noptional_depends_on = [\"model.embed\"]\nprovides = [",
    );
    let run = fitness_in(&copy, &["module-dependencies"]);
    assert_fails_with(&run, "module-dependencies", &format!("{CATALOG}: "));
    assert!(
        run.text.contains("model.base") && run.text.contains("model.embed"),
        "the cycle is named; output:\n{}",
        run.text
    );
}

// --- F5: escaped quotes in character literals ---

#[test]
fn f5_escaped_quote_does_not_hide_code() {
    let copy = fresh_copy("f5-char");
    let line = append(
        &copy.join("src/view/grid.rs"),
        "fn f() { let _ = ('\\'','\"'); canvas(); let _s = \"x\"; }",
    );
    let run = fitness_in(&copy, &["render-boundary"]);
    assert_fails_with(
        &run,
        "render-boundary",
        &format!("src/view/grid.rs:{line}: "),
    );
}

// --- F6: layers come from the catalog ---

#[test]
fn f6_new_catalog_layer_is_enforced() {
    let copy = fresh_copy("f6-layer");
    let catalog = copy.join(CATALOG);
    replace_once(
        &catalog,
        "always_compiled = [\"model.base\", \"view.tokens\", \"view.messages\"]",
        "always_compiled = [\"model.base\", \"view.tokens\", \"view.messages\", \"app.shell\"]",
    );
    append(
        &catalog,
        "\n[[layer]]\nid = \"app\"\nmodules = \"app.*\"\npath = \"src/app/\"\nmay_use = []\n\n\
         [[module]]\nid = \"app.shell\"\nprovides = []\ndepends_on = []",
    );
    let run = fitness_in(&copy, &["module-layout"]);
    assert_fails_with(&run, "module-layout", "src/app/shell.rs: ");
}

// --- F7: errors are one line, setup errors are not swallowed ---

#[test]
fn f7_missing_src_is_a_setup_error() {
    let copy = fresh_copy("f7-no-src");
    fs::remove_dir_all(copy.join("src")).expect("can remove src");
    assert_setup_error(&fitness_in(&copy, &["render-boundary"]), "src");
}

#[test]
fn f7_unreadable_module_file_is_a_setup_error() {
    let copy = fresh_copy("f7-unreadable");
    let file = copy.join("src/model/base.rs");
    fs::remove_file(&file).expect("can remove the module file");
    fs::create_dir(&file).expect("can put a directory in its place");
    assert_setup_error(&fitness_in(&copy, &["module-layout"]), "src/model/base.rs");
}

#[test]
fn f7_catalog_without_modules_is_a_setup_error() {
    let copy = fresh_copy("f7-no-modules");
    let catalog = copy.join(CATALOG);
    write(
        &catalog,
        &read(&catalog).replace("[[module]]", "[[unused_module]]"),
    );
    assert_setup_error(&fitness_in(&copy, &["module-layout"]), "module");
}

#[test]
fn f7_catalog_without_budget_key_is_a_setup_error() {
    let copy = fresh_copy("f7-no-budget");
    replace_once(
        &copy.join(CATALOG),
        "cold_build_tests_all_features_s = 300\n",
        "",
    );
    assert_setup_error(
        &fitness_in(&copy, &["no-unsafe"]),
        "cold_build_tests_all_features_s",
    );
}

// --- F8: arguments after check or budget ---

#[test]
fn f8_arguments_after_check_or_budget_are_named() {
    for cmd in ["check", "budget"] {
        let run = xtask(&[cmd, "extra"]);
        assert_eq!(run.code, 2, "{}", run.text);
        assert!(
            run.stderr
                .iter()
                .any(|l| l == &format!("xtask: {cmd} takes no arguments")),
            "{}",
            run.text
        );
        assert!(!run.text.contains("unknown command"), "{}", run.text);
    }
}

// --- F9: symbolic links under src/ ---

#[cfg(unix)]
#[test]
fn f9_symlink_under_src_is_reported_not_followed() {
    let copy = fresh_copy("f9-symlink");
    let outside = copy.join("outside.rs");
    write(&outside, "fn f() { canvas(); }\n");
    std::os::unix::fs::symlink(&outside, copy.join("src/view/linked.rs"))
        .expect("can create a symbolic link");
    let run = fitness_in(&copy, &["render-boundary"]);
    assert_fails_with(&run, "render-boundary", "src/view/linked.rs: ");
    assert!(
        !run.text.contains("canvas is allowed"),
        "the link target is not read; output:\n{}",
        run.text
    );
}

// --- F12: target-specific dependencies are crate names ---

#[test]
fn f12_target_dependency_counts_for_model_without_rune() {
    let copy = fresh_copy("f12-target");
    append(
        &copy.join("Cargo.toml"),
        "\n[target.'cfg(unix)'.dependencies]\nlibc = \"0.2\"",
    );
    let line = append(&copy.join("src/model/base.rs"), "use libc::c_int;");
    let run = fitness_in(&copy, &["model-without-rune"]);
    assert_fails_with(
        &run,
        "model-without-rune",
        &format!("src/model/base.rs:{line}: "),
    );
}
