//! Negative tests for the defects that the verification of the merged F-02 fixes found, and for the
//! behaviour that `workspace-and-checks@v2` adds. Each test changes a copy of the repository and runs
//! `xtask` on it (see `support`).

#![expect(
    clippy::expect_used,
    reason = "test helpers stop the test with a message when its setup fails"
)]

mod support;

use std::fs;
use std::path::Path;
use support::*;

/// Appends `src` to `file` of a fresh copy and expects `id` to report that line.
fn assert_reports(name: &str, id: &str, file: &str, src: &str) {
    let copy = fresh_copy(name);
    let line = append(&copy.join(file), src);
    let run = fitness_in(&copy, &[id]);
    assert_fails_with(&run, id, &format!("{file}:{line}: "));
}

/// Appends `src` to `file` of a fresh copy and expects `id` to pass.
fn assert_accepts(name: &str, id: &str, file: &str, src: &str) {
    let copy = fresh_copy(name);
    append(&copy.join(file), src);
    assert_passes(&fitness_in(&copy, &[id]), id);
}

#[test]
fn paths_after_a_range_or_struct_update_are_read() {
    let base = "src/model/base.rs";
    assert_reports(
        "v-range-thread",
        "no-ambient-access",
        base,
        "fn f() { let _ = 0..std::thread::available_parallelism(); }",
    );
    assert_reports(
        "v-range-clock",
        "no-ambient-access",
        base,
        "fn f(a: u8) { let _ = a..Instant::now(); }",
    );
    assert_reports(
        "v-update",
        "no-literal-color",
        "src/view/grid.rs",
        "fn f() { let _ = S { ..Color::hex(1) }; }",
    );
    assert_reports(
        "v-range-measure",
        "render-boundary",
        "src/view/grid.rs",
        "fn f() { let _ = 0..text::measure(1); }",
    );
}

#[test]
fn a_leading_separator_after_an_arrow_is_read() {
    let base = "src/model/base.rs";
    assert_reports(
        "v-arrow",
        "no-ambient-access",
        base,
        "fn f() -> ::std::fs::File { todo!() }",
    );
    assert_reports(
        "v-fat-arrow",
        "no-ambient-access",
        base,
        "fn f(a: u8) { match a { _ => ::std::process::exit(1) } }",
    );
    assert_reports(
        "v-arrow-rune",
        "model-without-rune",
        base,
        "fn f() -> ::rune::El { todo!() }",
    );
    assert_reports(
        "v-lifetime",
        "model-without-rune",
        base,
        "fn f<'a>(_: &'a ::rune::El) {}",
    );
}

#[test]
fn aliases_in_groups_are_not_paths() {
    assert_accepts(
        "v-alias-std",
        "no-ambient-access",
        "src/model/base.rs",
        "use std::{io as fs, fmt};",
    );
    assert_accepts(
        "v-alias-super",
        "module-dependencies",
        "src/view/grid.rs",
        "use super::{tokens::A as B};",
    );
}

#[test]
fn nested_groups_and_raw_identifiers_are_read() {
    let base = "src/model/base.rs";
    assert_reports(
        "v-nested-group",
        "no-ambient-access",
        base,
        "use std::{{io}, fs};",
    );
    assert_reports("v-raw", "no-ambient-access", base, "use std::r#fs;");
}

#[test]
fn an_unknown_name_in_depends_on_fails() {
    let copy = fresh_copy("v-unknown-dependency");
    replace_once(
        &copy.join(CATALOG),
        "id = \"model.time\"\n",
        "id = \"model.time\"\noptional_depends_on = [\"model.nothing\"]\n",
    );
    let run = fitness_in(&copy, &["module-dependencies"]);
    assert_fails_with(&run, "module-dependencies", &format!("{CATALOG}: "));
    assert!(run.text.contains("model.nothing"), "{}", run.text);
}

/// Every function runs although one input is broken, and the broken file is named.
fn assert_broken_input(copy: &Path, ids: &[&str], failing: &str, path: &str) {
    let run = fitness_in(copy, ids);
    assert_eq!(run.code, 1, "{}", run.text);
    for id in ids {
        let fail = format!("FAIL {id}");
        let ok = format!("ok {id}");
        assert!(
            run.stdout.iter().any(|l| *l == fail || *l == ok),
            "{id} ran; output:\n{}",
            run.text
        );
    }
    assert_fails_line(&run, failing, path);
    assert!(
        run.stdout.last().is_some_and(|l| l.starts_with("check: ")),
        "{}",
        run.text
    );
}

fn assert_fails_line(run: &Run, id: &str, path: &str) {
    let want = format!("  {id}: {path}: ");
    assert!(
        run.violations(id).iter().any(|l| l.starts_with(&want)),
        "expected a violation starting with {want:?}; output:\n{}",
        run.text
    );
}

#[test]
fn a_broken_config_or_lock_file_is_a_violation() {
    for (name, rel, content, id) in [
        (
            "config-missing",
            ".cargo/config.toml",
            None,
            "build-settings",
        ),
        (
            "config-bad",
            ".cargo/config.toml",
            Some("[["),
            "build-settings",
        ),
        ("lock-missing", "Cargo.lock", None, "one-rune-revision"),
        ("lock-bad", "Cargo.lock", Some("[["), "one-rune-revision"),
    ] {
        let copy = fresh_copy(&format!("v-{name}"));
        match content {
            Some(c) => write(&copy.join(rel), c),
            None => fs::remove_file(copy.join(rel)).expect("can remove the file"),
        }
        assert_broken_input(&copy, &[id, "no-unsafe"], id, rel);
    }
}

#[test]
fn a_source_that_is_not_utf8_is_a_violation() {
    let copy = fresh_copy("v-not-utf8");
    fs::write(copy.join("src/model/base.rs"), [0xff, 0xfe]).expect("can write bytes");
    for id in ["no-ambient-access", "module-layout"] {
        assert_broken_input(&copy, &[id, "no-unsafe"], id, "src/model/base.rs");
    }
}

#[cfg(unix)]
#[test]
fn no_function_reads_through_a_linked_folder() {
    for (name, rel) in [("src", "src"), ("model", "src/model"), ("cargo", ".cargo")] {
        let copy = fresh_copy(&format!("v-link-{name}"));
        let outside = copy.with_file_name(format!("v-link-{name}-outside"));
        if outside.exists() {
            fs::remove_dir_all(&outside).expect("can remove an earlier target");
        }
        fs::rename(copy.join(rel), &outside).expect("can move the folder outside");
        std::os::unix::fs::symlink(&outside, copy.join(rel)).expect("can create a link");
        if rel == ".cargo" {
            let run = fitness_in(&copy, &["build-settings"]);
            assert_fails_with(&run, "build-settings", ".cargo/config.toml: ");
            continue;
        }
        // Were the target read, this would be reported with a line.
        append(
            &outside.join(if rel == "src" {
                "model/base.rs"
            } else {
                "base.rs"
            }),
            "use std::fs;",
        );
        let run = fitness_in(&copy, &["no-ambient-access", "module-layout", "no-unsafe"]);
        assert_eq!(run.code, 1, "{}", run.text);
        assert!(
            !run.text.contains("is not allowed in the library"),
            "{rel}: the target is not read; output:\n{}",
            run.text
        );
        assert_fails_line(&run, "no-ambient-access", rel);
        assert_fails_line(&run, "module-layout", "src/model/base.rs");
    }
}

#[test]
fn messages_are_single_lines_without_absolute_paths() {
    // A setup error from a malformed catalog, and a violation that quotes Cargo.
    let copy = fresh_copy("v-messages-catalog");
    write(&copy.join(CATALOG), "[[");
    let run = fitness_in(&copy, &["no-unsafe"]);
    assert_setup_error(&run, CATALOG);
    assert_eq!(run.stderr.len(), 1, "{}", run.text);
    let root = repo_root().to_string_lossy().into_owned();
    assert!(!run.text.contains(&root), "{}", run.text);

    let copy = fresh_copy("v-messages-cargo");
    write(&copy.join("Cargo.toml"), "[[");
    let run = fitness_in(&copy, &["no-theme-dependency", "model-without-rune"]);
    assert_eq!(run.code, 1, "{}", run.text);
    assert!(!run.text.contains(&root), "{}", run.text);
    assert_fails_line(&run, "model-without-rune", "Cargo.toml");
}

// --- workspace-and-checks@v2 ---

#[test]
fn help_is_printed_to_standard_output() {
    for args in [
        &["-h"][..],
        &["--help"],
        &["check", "--help"],
        &["fitness", "--help"],
        &["fitness", "--root", "x", "--help"],
        &["budget", "--help"],
        &["platform", "--help"],
    ] {
        let run = xtask(args);
        assert_eq!(run.code, 0, "{args:?}: {}", run.text);
        assert!(run.stderr.is_empty(), "{args:?}: {}", run.text);
        assert!(
            run.stdout[0].starts_with("usage: cargo xtask <check | fitness"),
            "{}",
            run.text
        );
        for cmd in ["check", "fitness", "budget", "platform"] {
            assert!(
                run.stdout[1..].iter().any(|l| l.trim().starts_with(cmd)),
                "{}",
                run.text
            );
        }
    }
    assert_eq!(xtask(&["nothing", "--help"]).code, 2);
}

/// Writes a feature specification with one fitness function into the copy.
/// Makes `compatibility-record` a function that no frozen specification defines, as it was before
/// `compatibility-record@v1` was frozen.
fn undefine_record(copy: &Path) {
    let versions = std::fs::read_dir(copy.join("docs/specs/compatibility-record"));
    for version in versions.expect("the versions") {
        let spec = version.expect("a version").path().join("SPEC.toml");
        let text = std::fs::read_to_string(&spec).expect("the specification");
        std::fs::write(&spec, text.replace("\"frozen\"", "\"draft\"")).expect("a copy to write");
    }
}

fn add_spec(copy: &Path, slug: &str, version: u8, status: &str, fitness: &str) {
    let dir = copy.join(format!("docs/specs/{slug}/v{version}"));
    write(
        &dir.join("SPEC.toml"),
        &format!(
            "slug = \"{slug}\"\nkind = \"feature\"\nversion = {version}\n\
             status = \"{status}\"\nroadmap = [\"F-99\", \"F-98\"]\n"
        ),
    );
    write(
        &dir.join("interfaces.toml"),
        &format!("[[fitness]]\nid = \"{fitness}\"\nrule = \"a rule\"\n"),
    );
}

#[test]
fn functions_of_frozen_feature_specifications_are_listed() {
    let copy = fresh_copy("v-extension");
    undefine_record(&copy);
    add_spec(&copy, "x-demo", 1, "frozen", "x-old");
    add_spec(&copy, "x-demo", 2, "frozen", "x-demo");
    add_spec(&copy, "x-demo", 3, "draft", "x-draft");
    add_spec(&copy, "a-first", 1, "frozen", "x-first");
    let run = fitness_in(&copy, &["x-demo", "x-first"]);
    assert_eq!(run.code, 0, "{}", run.text);
    assert_eq!(
        run.stdout,
        [
            "skip x-first: F-99",
            "skip x-demo: F-99",
            "check: 0 passed, 0 failed, 2 skipped"
        ],
        "{}",
        run.text
    );
    for unknown in ["x-old", "x-draft", "compatibility-record"] {
        let run = fitness_in(&copy, &[unknown]);
        assert_eq!(run.code, 2, "{unknown}: {}", run.text);
        assert!(run.text.contains("x-demo"), "known names: {}", run.text);
    }
}

#[test]
fn a_defined_pending_function_stays_at_its_pending_position() {
    let copy = fresh_copy("v-pending");
    undefine_record(&copy);
    for rel in ["compatibility.toml", "README.md", "CHANGELOG.md"] {
        copy_path(&repo_root().join(rel), &copy.join(rel));
    }
    // By the order of the specifications, the function of `a-first` would come first.
    add_spec(&copy, "a-first", 1, "frozen", "compatibility-record");
    add_spec(&copy, "x-demo", 1, "frozen", "x-other");
    let run = fitness_in(&copy, &["compatibility-record", "x-other"]);
    assert_eq!(run.code, 0, "{}", run.text);
    assert_eq!(
        run.stdout[..2],
        ["skip x-other: F-99", "ok compatibility-record"],
        "{}",
        run.text
    );
}

#[test]
fn a_duplicate_fitness_identity_is_a_setup_error() {
    let copy = fresh_copy("v-duplicate");
    add_spec(&copy, "x-demo", 1, "frozen", "no-unsafe");
    assert_setup_error(&fitness_in(&copy, &["no-unsafe"]), "no-unsafe");
}

/// The pinned revision of the copy's `[dependencies] rune`.
fn revision(copy: &Path) -> String {
    let m: toml::Table = read(&copy.join("Cargo.toml")).parse().expect("TOML");
    m["dependencies"]["rune"]["rev"]
        .as_str()
        .expect("a rev")
        .to_string()
}

#[test]
fn another_revision_in_every_dependency_passes() {
    let copy = fresh_copy("v-rev-changed");
    let old = revision(&copy);
    let new = "0123456789012345678901234567890123456789";
    let own = ["Cargo.toml", "Cargo.lock"].map(|file| copy.join(file));
    for path in own.into_iter().chain(companion_manifests(&copy)) {
        write(&path, &read(&path).replace(&old, new));
    }
    let run = fitness_in(&copy, &["one-rune-revision", "build-settings"]);
    assert_eq!(run.code, 0, "{}", run.text);
}

#[test]
fn a_different_shortened_or_missing_revision_fails() {
    let kit = "rune-kit = { git = \"https://github.com/anomalyco/rune\", rev = \"";
    let dev = "procwatch = { git = \"https://github.com/anomalyco/rune\", rev = \"";
    // The normal dependency: the one of the tests also names features.
    let end = "\", default-features = false }";
    for (name, at, end, to) in [
        (
            "different",
            kit,
            end,
            "0123456789012345678901234567890123456789",
        ),
        ("shortened", dev, "\"", "6e57ad7"),
    ] {
        let copy = fresh_copy(&format!("v-rev-{name}"));
        let old = revision(&copy);
        replace_once(
            &copy.join("Cargo.toml"),
            &format!("{at}{old}{end}"),
            &format!("{at}{to}{end}"),
        );
        let run = fitness_in(&copy, &["one-rune-revision"]);
        assert_fails_with(&run, "one-rune-revision", "Cargo.toml: ");
    }
    let copy = fresh_copy("v-rev-missing");
    let old = revision(&copy);
    replace_once(
        &copy.join("Cargo.toml"),
        &format!("{kit}{old}{end}"),
        "rune-kit = { git = \"https://github.com/anomalyco/rune\", default-features = false }",
    );
    let run = fitness_in(&copy, &["one-rune-revision"]);
    assert_fails_with(&run, "one-rune-revision", "Cargo.toml: ");
}

#[test]
fn target_dependencies_are_compared_exactly() {
    for (name, from, to) in [
        (
            "feature",
            "features = [\"x11\"]",
            "features = [\"x11\", \"png\"]",
        ),
        (
            "extra",
            "features = [\"Navigator\", \"Window\"] }\n",
            "features = [\"Navigator\", \"Window\"] }\nlibc = \"0.2\"\n",
        ),
        (
            "cfg",
            "[target.'cfg(target_os = \"macos\")'.dev-dependencies]",
            "[target.'cfg(windows)'.dev-dependencies]",
        ),
    ] {
        let copy = fresh_copy(&format!("v-target-{name}"));
        replace_once(&copy.join("Cargo.toml"), from, to);
        let run = fitness_in(&copy, &["build-settings"]);
        assert_fails_with(&run, "build-settings", "Cargo.toml: ");
    }
}
