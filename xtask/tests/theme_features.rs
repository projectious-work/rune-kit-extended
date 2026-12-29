//! Version 4 of `workspace-and-checks` (journey J8) and version 2 of `compatibility-record` (journey
//! J6): announced features, the color themes and the theme of projectious.work.

#![expect(
    clippy::expect_used,
    reason = "a test stops with a message when its setup fails"
)]

mod support;

use std::path::Path;
use support::{
    CATALOG, assert_fails_with, assert_passes, companion_manifests, copy_path, fitness_in,
    fresh_copy, read, replace_once, repo_root, write,
};

const REV: &str = "0123456789abcdef0123456789abcdef01234567";
const GIT: &str = "https://github.com/projectious-work/rune-theme-projectious";

/// A copy in which the catalog announces a feature `x-demo` with the module `view.x_demo`.
fn announced(name: &str) -> std::path::PathBuf {
    let copy = fresh_copy(name);
    let catalog = copy.join(CATALOG);
    let text = read(&catalog)
        + "\n[[module]]\nid = \"view.x_demo\"\ndepends_on = [\"view.tokens\"]\n\n[[feature]]\nname = \"x-demo\"\nenables = []\nmodules = [\"view.x_demo\"]\nrune_kit_features = []\n";
    write(&catalog, &text);
    copy
}

/// Declares the feature in the manifest.
fn declare(copy: &Path) {
    replace_once(
        &copy.join("Cargo.toml"),
        "\nstories = []\n",
        "\nstories = []\nx-demo = []\n",
    );
}

#[test]
fn an_announced_feature_is_no_violation() {
    let copy = announced("announced");
    for id in ["module-layout", "build-settings", "module-dependencies"] {
        assert_passes(&fitness_in(&copy, &[id]), id);
    }
}

#[test]
fn a_feature_with_one_part_needs_all() {
    let copy = announced("announced-declared");
    declare(&copy);
    assert_fails_with(
        &fitness_in(&copy, &["module-layout"]),
        "module-layout",
        "src/view/x_demo.rs: ",
    );

    let copy = announced("announced-file");
    write(&copy.join("src/view/x_demo.rs"), "//! Demo.\n");
    assert_fails_with(
        &fitness_in(&copy, &["build-settings"]),
        "build-settings",
        "Cargo.toml: feature x-demo is missing",
    );
    assert_fails_with(
        &fitness_in(&copy, &["module-layout"]),
        "module-layout",
        "src/view/mod.rs: ",
    );
}

#[test]
fn colors_may_stand_in_the_module_of_the_color_themes() {
    let copy = fresh_copy("theme-colors");
    let line = "//! Colors.\nfn a() -> rune::Color { rune::Color::srgb(1.0, 0.0, 0.0) }\n";
    for file in ["src/view/themes.rs", "src/view/themes/table.rs"] {
        write(&copy.join(file), line);
    }
    let run = fitness_in(&copy, &["no-literal-color"]);
    assert_passes(&run, "no-literal-color");
    write(&copy.join("src/view/themes_more.rs"), line);
    assert_fails_with(
        &fitness_in(&copy, &["no-literal-color"]),
        "no-literal-color",
        "src/view/themes_more.rs:2: ",
    );
}

/// Takes the theme of the repository, once it has one, out of the manifest of the copy.
fn without_theme(copy: &Path) {
    let manifest = copy.join("Cargo.toml");
    let text = read(&manifest);
    let lines = text.lines().filter(|l| {
        !l.starts_with("rune-theme-projectious = ") && !l.starts_with("theme-projectious = ")
    });
    let kept: String = lines.flat_map(|l| [l, "\n"]).collect();
    write(&manifest, &kept.replace("    \"theme-projectious\",\n", ""));
    // The example of a companion package shows the theme.
    for path in companion_manifests(copy) {
        write(&path, &read(&path).replace(", \"theme-projectious\"", ""));
    }
}

/// Brings the lock file of the copy up to date with its manifest.
fn resolve(copy: &Path) {
    let status = std::process::Command::new(env!("CARGO"))
        .args(["metadata", "--offline", "--format-version", "1"])
        .current_dir(copy)
        .output()
        .expect("cargo starts");
    assert!(
        status.status.success(),
        "{}",
        String::from_utf8_lossy(&status.stderr)
    );
}

/// The copy with a theme package beside it, whose manifest ends with `extra`, and with `entry` as the
/// dependency of the crate. No lock file, so that Cargo resolves the packages of the copy only.
fn themed(name: &str, entry: &str, feature: &str, extra: &str) -> std::path::PathBuf {
    let copy = fresh_copy(name);
    without_theme(&copy);
    let theme = copy.join("vendor/rune-theme-projectious");
    write(
        &copy.join("vendor/other/Cargo.toml"),
        "[package]\nname = \"rune-kit-extended\"\nversion = \"0.0.1\"\nedition = \"2024\"\n",
    );
    write(&copy.join("vendor/other/src/lib.rs"), "//! Another one.\n");
    replace_once(
        &copy.join("Cargo.toml"),
        "exclude = [",
        "exclude = [\"vendor\", ",
    );
    write(
        &theme.join("Cargo.toml"),
        &format!(
            "[package]\nname = \"rune-theme-projectious\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n{extra}"
        ),
    );
    write(&theme.join("src/lib.rs"), "//! Test theme.\n");
    let manifest = copy.join("Cargo.toml");
    replace_once(
        &manifest,
        "\nthiserror = \"2\"\n",
        &format!("\nthiserror = \"2\"\nrune-theme-projectious = {entry}\n"),
    );
    // Cargo knows `dep:` only for an optional dependency.
    let enables = if entry.contains("optional = true") {
        "\"dep:rune-theme-projectious\""
    } else {
        ""
    };
    replace_once(
        &manifest,
        "\nstories = []\n",
        &format!("\nstories = []\n{feature} = [{enables}]\n"),
    );
    resolve(&copy);
    copy
}

const OPTIONAL: &str = "{ path = \"vendor/rune-theme-projectious\", optional = true }";

#[test]
fn the_theme_comes_only_through_its_feature() {
    let id = "no-theme-dependency";
    let copy = themed("theme-good", OPTIONAL, "theme-projectious", "");
    assert_passes(&fitness_in(&copy, &[id]), id);

    let copy = themed("theme-feature", OPTIONAL, "x-demo", "");
    let message = "the feature x-demo must not enable rune-theme-projectious";
    assert_fails_with(&fitness_in(&copy, &[id]), id, message);
}

#[test]
fn the_theme_does_not_lead_back_to_the_crate() {
    let id = "no-theme-dependency";
    // Cargo itself refuses a cycle of paths, so the theme names another package of that name, as it
    // does when it names a release of the crate.
    let back = "[dependencies]\nrune-kit-extended = { path = \"../other\", optional = true }\n";
    let copy = themed("theme-back", OPTIONAL, "theme-projectious", back);
    let message = "the theme rune-theme-projectious depends on rune-kit-extended itself";
    assert_fails_with(&fitness_in(&copy, &[id]), id, message);
}

#[test]
fn the_commit_of_the_theme_is_written_in_full() {
    let id = "build-settings";
    let entry = |rev: &str| {
        format!(
            "rune-theme-projectious = {{ git = \"{GIT}\", rev = \"{rev}\", optional = true, default-features = false }}"
        )
    };
    let message = "[dependencies] rune-theme-projectious: rev must have 40 lowercase hexadecimal";
    for (rev, whole) in [(REV, true), (&REV[..7], false)] {
        let copy = fresh_copy("theme-rev");
        without_theme(&copy);
        replace_once(
            &copy.join("Cargo.toml"),
            "\nthiserror = \"2\"\n",
            &format!("\nthiserror = \"2\"\n{}\n", entry(rev)),
        );
        let run = fitness_in(&copy, &[id]);
        assert_eq!(!run.text.contains(message), whole, "{}", run.text);
    }
}

#[test]
fn the_theme_is_optional() {
    let id = "no-theme-dependency";
    let entry = OPTIONAL.replace(", optional = true", "");
    let copy = themed("theme-always", &entry, "x-demo", "");
    let message = "rune-kit-extended must not name rune-theme-projectious except as an optional";
    assert_fails_with(&fitness_in(&copy, &[id]), id, message);
}

/// `R17` of the compatibility record.
#[test]
fn the_record_names_the_theme_of_the_manifest() {
    let id = "compatibility-record";
    let record = "compatibility.toml";
    let copy = fresh_copy("theme-record");
    without_theme(&copy);
    resolve(&copy);
    for rel in [record, "README.md", "CHANGELOG.md"] {
        copy_path(&repo_root().join(rel), &copy.join(rel));
    }
    let entry = |rev: &str| {
        format!(
            "\n[theme]\npackage = \"rune-theme-projectious\"\ngit = \"{GIT}\"\nrev = \"{rev}\"\n"
        )
    };
    // The manifest of the copy has no theme now, so the entry of the real record is replaced.
    let real = read(&copy.join(record));
    let (before, theme) = real
        .split_once("\n[theme]\n")
        .expect("the record names the theme");
    let (_, after) = theme.split_once("\n[").expect("a table follows the theme");
    let plain = format!("{before}\n[{after}");
    write(&copy.join(record), &(plain + &entry(REV)));
    let message = "compatibility.toml: theme is recorded, Cargo.toml has no rune-theme-projectious";
    assert_fails_with(&fitness_in(&copy, &[id]), id, message);
}
