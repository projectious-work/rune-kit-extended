//! Acceptance tests of the companion packages, written from `workspace-and-checks@v5` (journey J9,
//! `WSC-029`): each changes a copy of the repository and runs `xtask` on it.

#![expect(
    clippy::unwrap_used,
    reason = "test helpers stop the test with a message when its setup fails"
)]

mod support;

use std::fs;
use std::path::Path;
use support::{fitness_in, fresh_copy};

const GOOD: &str = "#![forbid(unsafe_code)]\n";

/// A copy with the package `crates/<name>`, a member of the workspace.
fn with_package(
    copy_name: &str,
    name: &str,
    dependencies: &str,
    source: &str,
) -> std::path::PathBuf {
    let copy = fresh_copy(copy_name);
    let dir = copy.join("crates").join(name);
    fs::create_dir_all(dir.join("src")).unwrap();
    let manifest = format!(
        "[package]\nname = \"rune-kit-extended-{name}\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\
         publish = false\n\n[lints]\nworkspace = true\n\n[dependencies]\n{dependencies}"
    );
    fs::write(dir.join("Cargo.toml"), manifest).unwrap();
    fs::write(dir.join("src/lib.rs"), source).unwrap();
    members(&copy, &format!("\"crates/{name}\", "));
    copy
}

/// Puts `added` before the other members of the workspace.
fn members(copy: &Path, added: &str) {
    let path = copy.join("Cargo.toml");
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains("members = ["));
    let changed = text.replacen("members = [", &format!("members = [{added}"), 1);
    fs::write(&path, changed).unwrap();
}

fn edit(path: &Path, from: &str, to: &str) {
    let text = fs::read_to_string(path).unwrap();
    assert!(text.contains(from), "{from:?} is not in {}", path.display());
    fs::write(path, text.replacen(from, to, 1)).unwrap();
}

fn passes(copy: &Path, id: &str) {
    let run = fitness_in(copy, &[id]);
    assert_eq!(run.code, 0, "{}", run.text);
}

fn fails(copy: &Path, id: &str, message: &str) {
    let run = fitness_in(copy, &[id]);
    assert_eq!(run.code, 1, "{}", run.text);
    let found = run.violations(id);
    assert!(
        found.iter().any(|l| l.contains(message)),
        "expected {message:?}, found {found:#?}"
    );
}

#[test]
fn a_correct_package_passes() {
    let copy = with_package("companion-good", "demo", "", GOOD);
    for id in [
        "no-unsafe",
        "no-ambient-access",
        "one-rune-revision",
        "build-settings",
    ] {
        passes(&copy, id);
    }
}

#[test]
fn unsafe_code_must_be_forbidden_in_each_package() {
    let copy = with_package("companion-unsafe", "adapter-demo", "", "//! Demo.\n");
    fails(&copy, "no-unsafe", "crates/adapter-demo/src/lib.rs: ");
}

#[test]
fn only_an_adapter_may_read_files() {
    let source = format!("{GOOD}fn f() {{ let _ = std::fs::read(\"x\"); }}\n");
    let copy = with_package("companion-files", "demo", "", &source);
    fails(&copy, "no-ambient-access", "crates/demo/src/lib.rs:2: ");
    let copy = with_package("companion-adapter", "adapter-demo", "", &source);
    passes(&copy, "no-ambient-access");
}

#[test]
fn a_package_uses_the_pinned_rune_revision() {
    let rev = "0".repeat(40);
    let rune =
        format!("rune = {{ git = \"https://github.com/anomalyco/rune\", rev = \"{rev}\" }}\n");
    let copy = with_package("companion-revision", "demo", &rune, GOOD);
    fails(&copy, "one-rune-revision", "crates/demo/Cargo.toml: ");
}

#[test]
fn members_and_manifests_are_checked() {
    let copy = with_package("companion-settings", "demo", "", GOOD);
    let manifest = copy.join("crates/demo/Cargo.toml");
    edit(&manifest, "publish = false", "publish = true");
    fails(&copy, "build-settings", "package.publish must be false");
    edit(&manifest, "publish = true", "publish = false");
    edit(&manifest, "workspace = true", "workspace = false");
    fails(&copy, "build-settings", "lints.workspace must be true");
    edit(&manifest, "workspace = false", "workspace = true");
    edit(&copy.join("Cargo.toml"), "\"crates/demo\", ", "");
    fails(
        &copy,
        "build-settings",
        "workspace.members lacks crates/demo",
    );
}

#[test]
fn the_crate_does_not_depend_on_a_package() {
    let copy = with_package("companion-dependency", "demo", "", GOOD);
    edit(
        &copy.join("Cargo.toml"),
        "\nthiserror = \"2\"\n",
        "\nthiserror = \"2\"\nrune-kit-extended-demo = { path = \"crates/demo\" }\n",
    );
    fails(
        &copy,
        "build-settings",
        "must not depend on a companion package",
    );
}
