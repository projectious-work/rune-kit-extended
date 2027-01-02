//! Acceptance tests of what `workspace-and-checks@v2` changed against v1, written from the
//! specification only. Each test runs the built `xtask` on a temporary copy of the repository
//! under `target/acceptance-tmp/`; the repository itself is never modified.
//!
//! | Requirement | Tests |
//! |-------------|-------|
//! | WSC-001 (nested workspaces) | `wsc001_*` |
//! | WSC-002 (development and target dependencies) | `wsc002_*` |
//! | WSC-015, WSC-020, WSC-025 (extension fitness) | `wsc025_*` |
//! | WSC-018 (acyclic catalog graph; `feature-matrix` method) | `wsc018_*` |
//! | WSC-019 (crate names of development dependencies) | `wsc019_*` |
//! | WSC-023 (symbolic links; the budget probe) | `wsc023_*` |
//! | WSC-026 (help) | `wsc026_*` |
//! | WSC-027 (one pinned revision, read from `Cargo.toml`) | `wsc027_*` |
//!
//! WSC-014 changed only by the `help` value, covered by `wsc026_*`.

#![expect(
    clippy::expect_used,
    reason = "test helpers stop the test with a message when its setup fails"
)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const ARCHITECTURE: &str = "docs/specs/rune-kit-extended-architecture/v10/interfaces.toml";

/// Fitness functions of v2 that need neither `feature-matrix`'s time nor a later specification.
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

/// What the copy holds. `upstream`, `trial` and `examples/mobile` exist only once their features are built.
const COPIED: [&str; 12] = [
    "Cargo.toml",
    "Cargo.lock",
    "rust-toolchain.toml",
    "clippy.toml",
    ".cargo",
    "crates",
    "src",
    "scripts",
    "docs",
    "xtask",
    "tests",
    "examples",
];

// --- helpers ---

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lies in the repository root")
        .to_path_buf()
}

fn copy_path(from: &Path, to: &Path) {
    if from.is_dir() {
        fs::create_dir_all(to).expect("create a directory");
        for entry in fs::read_dir(from).expect("read a directory") {
            let name = entry.expect("directory entry").file_name();
            if name != "target" && name != ".git" {
                copy_path(&from.join(&name), &to.join(&name));
            }
        }
    } else {
        fs::create_dir_all(to.parent().expect("parent")).expect("create a directory");
        fs::copy(from, to).expect("copy a file");
    }
}

fn scratch(name: &str) -> PathBuf {
    let dir = repo_root()
        .join("target/acceptance-tmp")
        .join(format!("v2-{name}"));
    if dir.exists() {
        fs::remove_dir_all(&dir).expect("remove an earlier copy");
    }
    fs::create_dir_all(&dir).expect("create the directory");
    dir
}

fn fresh_copy(name: &str) -> PathBuf {
    let copy = scratch(name);
    for rel in COPIED {
        let from = repo_root().join(rel);
        if from.exists() {
            copy_path(&from, &copy.join(rel));
        }
    }
    copy
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

fn write(path: &Path, content: &str) {
    fs::create_dir_all(path.parent().expect("parent")).expect("create a directory");
    fs::write(path, content).unwrap_or_else(|e| panic!("write {}: {e}", path.display()));
}

fn append(path: &Path, text: &str) {
    let mut content = read(path);
    content.push('\n');
    content.push_str(text);
    content.push('\n');
    write(path, &content);
}

fn parse(path: &Path) -> toml::Table {
    toml::from_str(&read(path)).unwrap_or_else(|e| panic!("parse {}: {e}", path.display()))
}

fn edit_toml(path: &Path, edit: impl FnOnce(&mut toml::Table)) {
    let mut table = parse(path);
    edit(&mut table);
    write(path, &toml::to_string(&table).expect("serialize"));
}

/// The table at a path of keys; each must exist.
fn table_at<'a>(table: &'a mut toml::Table, keys: &[&str]) -> &'a mut toml::Table {
    keys.iter().fold(table, |t, key| {
        t.get_mut(*key)
            .and_then(toml::Value::as_table_mut)
            .unwrap_or_else(|| panic!("expected the table {keys:?}"))
    })
}

struct Run {
    code: i32,
    out: Vec<String>,
    err: String,
}

impl Run {
    fn has(&self, line: &str) -> bool {
        self.out.iter().any(|l| l == line)
    }

    fn position(&self, start: &str) -> usize {
        self.out
            .iter()
            .position(|l| l.starts_with(start))
            .unwrap_or_else(|| panic!("no line starting {start:?} in {:#?} {}", self.out, self.err))
    }

    fn violations(&self, id: &str) -> Vec<&str> {
        let prefix = format!("  {id}: ");
        self.out
            .iter()
            .filter(|l| l.starts_with(&prefix))
            .map(String::as_str)
            .collect()
    }
}

fn xtask(args: &[&str]) -> Run {
    let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(args)
        .current_dir(repo_root())
        .output()
        .expect("xtask starts");
    Run {
        code: out.status.code().expect("exit code"),
        out: String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(|l| l.trim_end().to_owned())
            .collect(),
        err: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

fn fitness(copy: &Path, ids: &[&str]) -> Run {
    let root = copy.to_str().expect("UTF-8 path");
    let mut args = vec!["fitness", "--root", root];
    args.extend_from_slice(ids);
    xtask(&args)
}

fn assert_passes(copy: &Path, id: &str) {
    let run = fitness(copy, &[id]);
    assert_eq!(run.code, 0, "{id}: {:#?} {}", run.out, run.err);
    assert!(run.has(&format!("ok {id}")), "{:#?}", run.out);
}

/// The function fails with a violation that starts with `  <id>: <path>`.
fn assert_fails_at(copy: &Path, id: &str, path: &str) -> Run {
    let run = fitness(copy, &[id]);
    assert_eq!(run.code, 1, "{id} must fail: {:#?} {}", run.out, run.err);
    assert!(run.has(&format!("FAIL {id}")), "{:#?}", run.out);
    let prefix = format!("  {id}: {path}");
    assert!(
        run.violations(id).iter().any(|l| l.starts_with(&prefix)),
        "no violation {prefix:?}: {:#?}",
        run.out
    );
    run
}

// --- WSC-026: help ---

#[test]
fn wsc026_help_goes_to_standard_output_and_exits_0() {
    let calls: [&[&str]; 6] = [
        &["-h"],
        &["--help"],
        &["fitness", "--help"],
        &["check", "--help"],
        &["budget", "--help"],
        &["fitness", "no-unsafe", "--help"],
    ];
    for args in calls {
        let run = xtask(args);
        assert_eq!(run.code, 0, "{args:?}: {}", run.err);
        let text = run.out.join("\n");
        assert!(
            text.contains(
                "usage: cargo xtask <check | fitness [--root <dir>] [<id>...] | budget | "
            ),
            "{args:?}: {text}"
        );
        for command in ["check", "fitness", "budget"] {
            assert!(
                run.out.iter().skip(1).any(|l| l.contains(command)),
                "{args:?}: no line for {command}: {text}"
            );
        }
        assert!(
            !run.out.iter().any(|l| l.starts_with("ok ")),
            "nothing runs: {text}"
        );
    }
}

#[test]
fn wsc026_usage_errors_still_go_to_standard_error() {
    let calls: [&[&str]; 3] = [&[], &["no-such-command"], &["check", "extra"]];
    for args in calls {
        let run = xtask(args);
        assert_eq!(run.code, 2, "{args:?}");
        assert!(
            run.out.iter().all(String::is_empty),
            "{args:?}: {:#?}",
            run.out
        );
        assert!(!run.err.is_empty(), "{args:?}");
    }
}

// --- WSC-001: nested workspaces ---

#[test]
fn wsc001_nested_workspaces_of_the_repository_are_excluded_and_unpublished() {
    let root = parse(&repo_root().join("Cargo.toml"));
    let excluded = root["workspace"]
        .get("exclude")
        .and_then(toml::Value::as_array);
    for folder in ["upstream", "trial", "examples/mobile"] {
        let manifest = repo_root().join(folder).join("Cargo.toml");
        if !manifest.exists() {
            continue;
        }
        assert!(
            excluded.is_some_and(|e| e.iter().any(|v| v.as_str() == Some(folder))),
            "{folder} is not in workspace.exclude"
        );
        let nested = parse(&manifest);
        assert!(
            nested.contains_key("workspace"),
            "{folder} is a workspace of its own"
        );
        assert_eq!(
            nested["package"]["publish"].as_bool(),
            Some(false),
            "{folder}"
        );
        assert!(
            repo_root().join(folder).join("Cargo.lock").exists(),
            "{folder}"
        );
    }
}

#[test]
fn wsc001_the_gate_does_not_scan_nested_workspaces() {
    let copy = fresh_copy("nested");
    let bad = "use std::fs;\nuse rune_kit::Kit;\npub use rune::*;\nfn f() { let _ = canvas; }\n";
    for folder in ["upstream", "trial", "examples/mobile"] {
        write(&copy.join(folder).join("src/lib.rs"), bad);
        write(&copy.join(folder).join("src/model/grid.rs"), bad);
    }
    edit_toml(&copy.join("Cargo.toml"), |m| {
        table_at(m, &["workspace"]).insert(
            "exclude".to_owned(),
            toml::Value::Array(vec![
                "upstream".into(),
                "trial".into(),
                "examples/mobile".into(),
            ]),
        );
    });
    let run = fitness(&copy, &FAST);
    assert_eq!(run.code, 0, "{:#?} {}", run.out, run.err);
}

// --- WSC-002: dependencies of the manifest ---

const LINUX: &str = "cfg(target_os = \"linux\")";
const MACOS: &str = "cfg(target_os = \"macos\")";
const WASM: &str = "cfg(target_arch = \"wasm32\")";
const NATIVE: &str = "cfg(not(target_arch = \"wasm32\"))";

fn features_of(dependency: &toml::Value) -> Vec<String> {
    let list = dependency.get("features").and_then(toml::Value::as_array);
    let mut names: Vec<String> = list
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect();
    names.sort();
    names
}

#[test]
fn wsc002_manifest_has_the_development_and_target_dependencies() {
    let manifest = parse(&repo_root().join("Cargo.toml"));
    let dev = &manifest["dev-dependencies"];
    let dev_features = [
        "a11y-tree",
        "accessibility",
        "cpu-boot",
        "devtools",
        "embedded-fonts",
        "headless",
        "icc",
        "json",
        "png",
        "svg",
    ];
    assert_eq!(features_of(&dev["rune"]), dev_features);
    assert_eq!(dev["serde_json"].as_str(), Some("1"));
    assert_eq!(dev.as_table().map(toml::Table::len), Some(3));

    let target = manifest["target"].as_table().expect("target dependencies");
    assert_eq!(target.len(), 4, "{:?}", target.keys().collect::<Vec<_>>());
    for (cfg, section) in target {
        let keys: Vec<_> = section.as_table().expect("table").keys().collect();
        assert_eq!(keys, ["dev-dependencies"], "{cfg}");
    }
    let of = |cfg: &str| &target[cfg]["dev-dependencies"];
    assert_eq!(features_of(&of(LINUX)["rune"]), ["x11"]);
    assert_eq!(
        features_of(&of(MACOS)["rune"]),
        ["macos-media", "metal-backend"]
    );
    assert_eq!(
        features_of(&of(WASM)["rune"]),
        ["split", "web-browser", "web-video"]
    );
    assert_eq!(of(WASM)["web-sys"]["version"].as_str(), Some("0.3"));
    assert_eq!(features_of(&of(WASM)["web-sys"]), ["Navigator", "Window"]);
    let rune = &manifest["dependencies"]["rune"];
    assert_eq!(of(NATIVE)["procwatch"]["git"], rune["git"]);
    assert_eq!(of(NATIVE)["procwatch"]["rev"], rune["rev"]);
    for cfg in [LINUX, MACOS, WASM] {
        let entry = &of(cfg)["rune"];
        assert_eq!(entry["rev"], rune["rev"], "{cfg}");
        assert_eq!(entry["default-features"].as_bool(), Some(false), "{cfg}");
    }
    assert!(!manifest.contains_key("build-dependencies"));
}

#[test]
fn wsc002_build_settings_rejects_other_dependency_entries() {
    type Edit = fn(&mut toml::Table);
    let cases: [(&str, Edit); 7] = [
        ("target dependency", |m| {
            let linux = table_at(m, &["target", LINUX, "dev-dependencies"]);
            linux.insert("serde".to_owned(), "1".into());
        }),
        ("target section", |m| {
            let mut dependencies = toml::Table::new();
            dependencies.insert("serde".to_owned(), "1".into());
            let mut windows = toml::Table::new();
            windows.insert("dependencies".to_owned(), dependencies.into());
            table_at(m, &["target"]).insert("cfg(windows)".to_owned(), windows.into());
        }),
        ("build dependencies", |m| {
            let mut build = toml::Table::new();
            build.insert("serde".to_owned(), "1".into());
            m.insert("build-dependencies".to_owned(), build.into());
        }),
        ("extra rune feature on linux", |m| {
            let rune = table_at(m, &["target", LINUX, "dev-dependencies", "rune"]);
            rune.insert(
                "features".to_owned(),
                toml::Value::Array(vec!["x11".into(), "wayland-csd-title".into()]),
            );
        }),
        ("missing development feature", |m| {
            let rune = table_at(m, &["dev-dependencies", "rune"]);
            let kept = ["a11y-tree", "accessibility", "headless", "json"];
            rune.insert(
                "features".to_owned(),
                toml::Value::Array(kept.map(toml::Value::from).to_vec()),
            );
        }),
        ("missing target entry", |m| {
            table_at(m, &["target", LINUX, "dev-dependencies"]).remove("rune");
        }),
        ("missing procwatch", |m| {
            table_at(m, &["target", NATIVE, "dev-dependencies"]).remove("procwatch");
        }),
    ];
    let unchanged = fresh_copy("deps-unchanged");
    assert_passes(&unchanged, "build-settings");
    for (n, (what, edit)) in cases.into_iter().enumerate() {
        let copy = fresh_copy(&format!("deps-{n}"));
        edit_toml(&copy.join("Cargo.toml"), edit);
        let run = fitness(&copy, &["build-settings"]);
        assert_eq!(run.code, 1, "{what}: {:#?} {}", run.out, run.err);
        assert!(run.has("FAIL build-settings"), "{what}: {:#?}", run.out);
    }
}

// --- WSC-015, WSC-020, WSC-025: fitness functions of other frozen specifications ---

fn spec(copy: &Path, slug: &str, version: u32, kind: &str, status: &str, ids: &[&str]) {
    let folder = copy.join(format!("docs/specs/{slug}/v{version}"));
    write(
        &folder.join("SPEC.toml"),
        &format!(
            "slug = \"{slug}\"\nkind = \"{kind}\"\nversion = {version}\nstatus = \"{status}\"\n\
             basis = [\"rune-kit-extended-architecture@v2\"]\nroadmap = [\"F-98\", \"F-99\"]\n"
        ),
    );
    let tables: String = ids
        .iter()
        .map(|id| format!("[[fitness]]\nid = \"{id}\"\nrule = \"demo\"\n"))
        .collect();
    write(
        &folder.join("interfaces.toml"),
        &format!("catalog_version = 1\n{tables}"),
    );
}

#[test]
fn wsc025_defined_functions_run_after_fitness_by_slug_then_table_order() {
    let copy = fresh_copy("ext-order");
    spec(&copy, "zz-demo", 1, "feature", "frozen", &["x-alpha"]);
    spec(
        &copy,
        "aa-demo",
        1,
        "feature",
        "frozen",
        &["x-zulu", "x-mike"],
    );
    // Given in another order: the output follows the order of the specification.
    let run = fitness(&copy, &["x-alpha", "x-mike", "no-unsafe", "x-zulu"]);
    assert_eq!(run.code, 0, "{:#?} {}", run.out, run.err);
    let lines: Vec<&str> = run
        .out
        .iter()
        .map(String::as_str)
        .filter(|l| !l.is_empty())
        .collect();
    assert_eq!(
        lines,
        [
            "ok no-unsafe",
            "skip x-zulu: F-98",
            "skip x-mike: F-98",
            "skip x-alpha: F-98",
            "check: 1 passed, 0 failed, 3 skipped",
        ]
    );
}

/// Makes the pending functions undefined by any frozen specification, as they were before
/// `compatibility-record@v1` and `token-contract-and-stories@v1` were frozen.
fn undefine_pending(copy: &Path) {
    for slug in ["compatibility-record", "token-contract-and-stories"] {
        let versions = std::fs::read_dir(copy.join("docs/specs").join(slug)).expect("the versions");
        for version in versions {
            let spec = version.expect("a version").path().join("SPEC.toml");
            let text = std::fs::read_to_string(&spec).expect("the specification");
            // A later version may still be a draft.
            std::fs::write(&spec, text.replace("\"frozen\"", "\"draft\""))
                .expect("a copy to write");
        }
    }
}

#[test]
fn wsc025_only_the_highest_frozen_feature_version_defines_functions() {
    let copy = fresh_copy("ext-versions");
    spec(&copy, "aa-demo", 1, "feature", "frozen", &["x-old"]);
    spec(&copy, "aa-demo", 2, "feature", "frozen", &["x-new"]);
    spec(&copy, "aa-demo", 3, "feature", "draft", &["x-draft"]);
    spec(&copy, "bb-demo", 1, "feature", "draft", &["x-unfrozen"]);
    let run = fitness(&copy, &["x-new"]);
    assert_eq!(run.code, 0, "{:#?} {}", run.out, run.err);
    assert!(run.has("skip x-new: F-98"), "{:#?}", run.out);
    for id in ["x-old", "x-draft", "x-unfrozen"] {
        assert_eq!(fitness(&copy, &[id]).code, 2, "{id}");
    }
}

#[test]
fn wsc025_unknown_identity_lists_fitness_and_extension_identities_only() {
    let copy = fresh_copy("ext-known");
    undefine_pending(&copy);
    spec(&copy, "aa-demo", 1, "feature", "frozen", &["x-demo"]);
    let run = fitness(&copy, &["no-such-check"]);
    assert_eq!(run.code, 2);
    for id in FAST
        .into_iter()
        .chain(["feature-matrix", "x-demo", "capability-matrix-paths"])
    {
        assert!(run.err.contains(id), "{id} missing: {}", run.err);
    }
    for id in ["compatibility-record", "token-contract-complete"] {
        assert!(!run.err.contains(id), "{id} listed: {}", run.err);
    }
}

#[test]
fn wsc020_undefined_pending_identities_are_not_accepted() {
    let copy = fresh_copy("pending-undefined");
    undefine_pending(&copy);
    for id in ["compatibility-record", "token-contract-complete"] {
        assert_eq!(fitness(&copy, &[id]).code, 2, "{id}");
    }
}

/// `upstream-inventory@v2` defines `capability-matrix-paths`: it is accepted, and either runs or is
/// still skipped with the roadmap item.
#[test]
fn wsc025_a_defined_pending_function_is_accepted_once() {
    let copy = fresh_copy("pending-defined");
    let id = "capability-matrix-paths";
    let run = fitness(&copy, &[id]);
    assert_ne!(run.code, 2, "{}", run.err);
    let mine: Vec<_> = run
        .out
        .iter()
        .filter(|l| {
            [
                format!("ok {id}"),
                format!("FAIL {id}"),
                format!("skip {id}: F-01"),
            ]
            .contains(l)
        })
        .collect();
    assert_eq!(mine.len(), 1, "{:#?}", run.out);
}

#[test]
fn wsc025_a_function_that_is_also_pending_keeps_its_pending_position() {
    let copy = fresh_copy("ext-pending");
    undefine_pending(&copy);
    spec(
        &copy,
        "aa-demo",
        1,
        "feature",
        "frozen",
        &["compatibility-record", "x-demo"],
    );
    let run = fitness(&copy, &["compatibility-record", "x-demo", "no-unsafe"]);
    assert_ne!(run.code, 2, "{}", run.err);
    let of = |id: &str| -> Vec<usize> {
        let starts = [
            format!("ok {id}"),
            format!("FAIL {id}"),
            format!("skip {id}:"),
        ];
        (0..run.out.len())
            .filter(|&i| starts.iter().any(|s| run.out[i].starts_with(s)))
            .collect()
    };
    let (extension, pending) = (of("x-demo"), of("compatibility-record"));
    assert_eq!((extension.len(), pending.len()), (1, 1), "{:#?}", run.out);
    assert!(run.position("ok no-unsafe") < extension[0] && extension[0] < pending[0]);
}

// --- WSC-018: the catalog graph is acyclic ---

fn module_mut<'a>(catalog: &'a mut toml::Table, id: &str) -> &'a mut toml::Table {
    catalog["module"]
        .as_array_mut()
        .expect("[[module]]")
        .iter_mut()
        .filter_map(toml::Value::as_table_mut)
        .find(|m| m.get("id").and_then(toml::Value::as_str) == Some(id))
        .unwrap_or_else(|| panic!("module {id}"))
}

fn assert_cycle(name: &str, module: &str, key: &str, on: &str) {
    let copy = fresh_copy(name);
    assert_passes(&copy, "module-dependencies");
    edit_toml(&copy.join(ARCHITECTURE), |catalog| {
        let entry = module_mut(catalog, module)
            .entry(key)
            .or_insert_with(|| toml::Value::Array(Vec::new()));
        entry.as_array_mut().expect("a list").push(on.into());
    });
    let run = fitness(&copy, &["module-dependencies"]);
    assert_eq!(run.code, 1, "{:#?} {}", run.out, run.err);
    let named = run
        .violations("module-dependencies")
        .iter()
        .any(|l| l.contains(module) && l.contains(on));
    assert!(named, "the cycle is not named: {:#?}", run.out);
}

#[test]
fn wsc018_a_cycle_in_depends_on_fails_module_dependencies() {
    // model.plot depends on model.base already.
    assert_cycle("cycle", "model.base", "depends_on", "model.plot");
}

#[test]
fn wsc018_a_cycle_through_optional_depends_on_fails_module_dependencies() {
    // model.form optionally depends on model.time.
    assert_cycle(
        "cycle-optional",
        "model.time",
        "optional_depends_on",
        "model.form",
    );
}

/// A warning of the crate fails the cell, also when Cargo replays it from the cache.
#[test]
#[ignore = "runs feature-matrix, which builds Rune in the copy"]
fn wsc018_feature_matrix_fails_on_a_warning_also_when_replayed() {
    let copy = fresh_copy("matrix");
    append(&copy.join("src/lib.rs"), "fn never_used() {}");
    for _ in 0..2 {
        let run = fitness(&copy, &["feature-matrix"]);
        assert_eq!(run.code, 1, "{:#?} {}", run.out, run.err);
        assert!(run.has("FAIL feature-matrix"), "{:#?}", run.out);
    }
}

// --- WSC-019: crate names include development and target-specific dependencies ---

#[test]
fn wsc019_development_and_target_dependencies_are_crate_names() {
    for (n, line) in ["use procwatch::usage;", "use web_sys::window;"]
        .into_iter()
        .enumerate()
    {
        let copy = fresh_copy(&format!("crate-names-{n}"));
        append(&copy.join("src/model/base.rs"), line);
        assert_fails_at(&copy, "model-without-rune", "src/model/base.rs:");
    }
}

// --- WSC-023: symbolic links and the budget probe ---

/// Content that would violate several rules if it were read.
const OUTSIDE: &str = "//! Outside.\nuse rune_kit::Kit;\nuse std::fs;\nuse crate::view::grid::X;\n\
    pub use rune_kit::*;\nfn f() { let _ = canvas; let _ = Color::hex(1); }\n";

/// The functions that read source files.
#[cfg(unix)]
// no-unsafe reads only src/lib.rs, so it does not scan sources.
const SCANNING: [&str; 6] = [
    "model-without-rune",
    "module-dependencies",
    "render-boundary",
    "no-literal-color",
    "no-ambient-access",
    "no-glob-reexport",
];

#[cfg(unix)]
fn link(target: &Path, at: &Path) {
    std::os::unix::fs::symlink(target, at).expect("symbolic link");
}

#[cfg(unix)]
#[test]
fn wsc023_a_linked_source_file_is_a_violation_and_is_not_read() {
    let copy = fresh_copy("link-file");
    let outside = scratch("link-file-outside").join("target.rs");
    write(&outside, OUTSIDE);
    let file = copy.join("src/model/base.rs");
    fs::remove_file(&file).expect("remove");
    link(&outside, &file);
    for id in SCANNING {
        let run = assert_fails_at(&copy, id, "src/model/base.rs");
        let from_content = run
            .violations(id)
            .iter()
            .any(|l| l.starts_with(&format!("  {id}: src/model/base.rs:")) && has_line_number(l));
        assert!(!from_content, "{id} read the target: {:#?}", run.out);
    }
    assert_eq!(read(&outside), OUTSIDE);
}

/// Whether `  <id>: <path>:<line>: <message>` carries a line number.
#[cfg(unix)]
fn has_line_number(violation: &str) -> bool {
    violation
        .split(':')
        .nth(2)
        .is_some_and(|part| part.parse::<u32>().is_ok())
}

#[cfg(unix)]
#[test]
fn wsc023_a_linked_folder_is_a_violation_and_is_not_followed() {
    let copy = fresh_copy("link-folder");
    let outside = scratch("link-folder-outside");
    write(&outside.join("inner.rs"), OUTSIDE);
    link(&outside, &copy.join("src/model/linked"));
    for id in SCANNING {
        let run = assert_fails_at(&copy, id, "src/model/linked");
        assert!(
            !run.violations(id).iter().any(|l| l.contains("inner.rs")),
            "{id} followed the link: {:#?}",
            run.out
        );
    }
}

#[cfg(unix)]
#[test]
fn wsc023_src_itself_as_a_link_is_a_violation() {
    let copy = fresh_copy("link-src");
    let outside = scratch("link-src-outside").join("src");
    fs::rename(copy.join("src"), &outside).expect("move src");
    link(&outside, &copy.join("src"));
    for id in SCANNING {
        assert_fails_at(&copy, id, "src");
    }
}

/// The probe file keeps its content; only its modification time changes. Runs the copy's own
/// `cargo xtask budget`, because `budget` takes no `--root`.
#[test]
#[ignore = "a cold build of several minutes"]
fn wsc023_budget_changes_only_the_time_of_the_probe_file() {
    let copy = fresh_copy("budget");
    let probe = copy.join("tests/smoke.rs");
    let state = || {
        let time = fs::metadata(&probe)
            .and_then(|m| m.modified())
            .expect("mtime");
        (fs::read(&probe).expect("read"), time)
    };
    let before = state();
    let status = Command::new(env!("CARGO"))
        .args(["xtask", "budget"])
        .current_dir(&copy)
        .env_remove("CARGO_TARGET_DIR")
        .status()
        .expect("cargo starts");
    assert!(status.code().is_some_and(|c| c < 2), "{status}");
    let after = state();
    assert_eq!(after.0, before.0, "content");
    assert!(after.1 > before.1, "modification time");
}

// --- WSC-027: one pinned revision ---

fn pinned(copy: &Path) -> String {
    let manifest = parse(&copy.join("Cargo.toml"));
    manifest["dependencies"]["rune"]["rev"]
        .as_str()
        .expect("rev")
        .to_owned()
}

#[test]
fn wsc027_another_revision_everywhere_passes_without_a_change_under_docs_specs() {
    let copy = fresh_copy("rev-other");
    let (old, new) = (pinned(&copy), "0123456789abcdef0123456789abcdef01234567");
    assert_eq!(old.len(), 40);
    let mut files = vec![copy.join("Cargo.toml"), copy.join("Cargo.lock")];
    for package in fs::read_dir(copy.join("crates")).expect("the companion packages") {
        files.push(package.expect("an entry").path().join("Cargo.toml"));
    }
    for path in files {
        write(&path, &read(&path).replace(&old, new));
    }
    assert_passes(&copy, "one-rune-revision");
    assert_passes(&copy, "build-settings");
}

/// Changes one `rev` (or all, with `None`) of the Rune dependencies in the manifest of a copy.
fn assert_revision_fails(name: &str, section: Option<&[&str]>, rev: fn(&str) -> Option<String>) {
    let copy = fresh_copy(name);
    assert_passes(&copy, "one-rune-revision");
    let old = pinned(&copy);
    let new = rev(&old);
    edit_toml(&copy.join("Cargo.toml"), |m| match section {
        Some(keys) => {
            let entry = table_at(m, keys);
            match new {
                Some(new) => entry.insert("rev".to_owned(), new.into()),
                None => entry.remove("rev"),
            };
        }
        None => set_every_rev(m, &old, &new.expect("a revision")),
    });
    assert_fails_at(&copy, "one-rune-revision", "Cargo.toml");
}

fn set_every_rev(table: &mut toml::Table, old: &str, new: &str) {
    for (key, value) in table.iter_mut() {
        match value {
            toml::Value::Table(inner) => set_every_rev(inner, old, new),
            toml::Value::String(s) if key == "rev" && s == old => new.clone_into(s),
            _ => {}
        }
    }
}

fn other(old: &str) -> Option<String> {
    let first = if old.starts_with('0') { "1" } else { "0" };
    Some(format!("{first}{}", &old[1..]))
}

#[test]
fn wsc027_a_different_revision_of_one_dependency_fails() {
    let sections: [(&str, &[&str]); 4] = [
        ("rev-kit", &["dependencies", "rune-kit"]),
        ("rev-dev", &["dev-dependencies", "rune"]),
        ("rev-linux", &["target", LINUX, "dev-dependencies", "rune"]),
        (
            "rev-procwatch",
            &["target", NATIVE, "dev-dependencies", "procwatch"],
        ),
    ];
    for (name, section) in sections {
        assert_revision_fails(name, Some(section), other);
    }
}

#[test]
fn wsc027_a_shortened_or_missing_revision_fails() {
    let kit: &[&str] = &["dependencies", "rune-kit"];
    assert_revision_fails("rev-short-one", Some(kit), |old| Some(old[..12].to_owned()));
    assert_revision_fails("rev-missing", Some(kit), |_| None);
    assert_revision_fails("rev-short-all", None, |old| Some(old[..12].to_owned()));
}

#[test]
fn wsc027_nested_workspaces_of_the_repository_use_the_same_revision() {
    let pinned = pinned(&repo_root());
    for folder in ["upstream", "trial", "examples/mobile"] {
        let lock = repo_root().join(folder).join("Cargo.lock");
        if !lock.exists() {
            continue;
        }
        for line in read(&lock).lines() {
            if line.starts_with("source = \"git+https://github.com/anomalyco/rune") {
                assert!(line.ends_with(&format!("#{pinned}\"")), "{folder}: {line}");
            }
        }
    }
}
