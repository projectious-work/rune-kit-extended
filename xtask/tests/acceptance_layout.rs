//! Static acceptance tests of the workspace layout, written from the specification
//! `workspace-and-checks@v1`, updated to the manifest of `workspace-and-checks@v5`.
//!
//! They read files of the repository and compare them with the values of the feature catalog
//! (`docs/specs/workspace-and-checks/v5/interfaces.toml`, copied here as constants) and of the
//! architecture catalog, which they read: journey J1 steps 2 to 4 and `WSC-001` to `WSC-011`.

#![expect(
    clippy::expect_used,
    reason = "test helpers stop the test with a message when its setup fails"
)]

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

const CATALOG: &str = "docs/specs/rune-kit-extended-architecture/v10/interfaces.toml";
const RUNE_GIT: &str = "https://github.com/anomalyco/rune";
const LINUX_TARGETS: [&str; 2] = ["x86_64-unknown-linux-gnu", "aarch64-unknown-linux-gnu"];
const LINKER: &str = "scripts/cc-lld.sh";

// --- Helpers ---

/// The pinned revision (WSC-027): `rev` of `[dependencies] rune`, a full commit hash.
fn pinned_revision() -> String {
    let m = manifest();
    let rev = str_of(table(table(&m, "dependencies"), "rune"), "rev")
        .unwrap_or_default()
        .to_string();
    assert!(
        rev.len() == 40 && rev.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')),
        "expected a full commit hash, found {rev:?}"
    );
    rev
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the xtask package lives in a directory of the repository root")
        .to_path_buf()
}

fn read(rel: &str) -> String {
    let path = repo_root().join(rel);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("expected to read {}: {e}", path.display()))
}

fn parse(rel: &str) -> toml::Table {
    toml::from_str(&read(rel)).unwrap_or_else(|e| panic!("expected {rel} to be valid TOML: {e}"))
}

fn manifest() -> toml::Table {
    parse("Cargo.toml")
}

fn get<'a>(table: &'a toml::Table, key: &str) -> &'a toml::Value {
    table
        .get(key)
        .unwrap_or_else(|| panic!("expected the key `{key}`"))
}

fn table<'a>(t: &'a toml::Table, key: &str) -> &'a toml::Table {
    get(t, key)
        .as_table()
        .unwrap_or_else(|| panic!("expected `{key}` to be a table"))
}

fn str_of<'a>(t: &'a toml::Table, key: &str) -> Option<&'a str> {
    t.get(key).and_then(toml::Value::as_str)
}

fn bool_of(t: &toml::Table, key: &str) -> Option<bool> {
    t.get(key).and_then(toml::Value::as_bool)
}

fn str_set(value: Option<&toml::Value>) -> BTreeSet<String> {
    value
        .and_then(toml::Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn set(items: &[&str]) -> BTreeSet<String> {
    items.iter().map(|s| (*s).to_string()).collect()
}

/// A catalog module, the features whose `modules` list it (sorted by name), and whether it is in
/// `always_compiled`.
struct Module {
    id: String,
    features: Vec<String>,
    always: bool,
}

/// WSC-028: a feature that the manifest does not declare and none of whose modules has its file. The
/// features without code at the time of version 4 are the only ones that may be in this state.
fn is_announced(feature: &toml::Table) -> bool {
    let name = str_of(feature, "name").expect("a feature has a name");
    let modules = str_set(feature.get("modules"));
    let exists = |id: &String| {
        let (layer, name) = split_module(id);
        repo_root().join(format!("src/{layer}/{name}.rs")).exists()
    };
    ["theme-projectious", "themes"].contains(&name)
        && !table(&manifest(), "features").contains_key(name)
        && !modules.iter().any(exists)
}

/// The features of the catalog that are not announced only.
fn catalog_features(catalog: &toml::Table) -> Vec<toml::Table> {
    get(catalog, "feature")
        .as_array()
        .expect("the catalog lists features")
        .iter()
        .map(|f| f.as_table().expect("a feature is a table").clone())
        .filter(|f| !is_announced(f))
        .collect()
}

fn catalog_modules() -> Vec<Module> {
    let catalog = parse(CATALOG);
    let always = str_set(catalog.get("always_compiled"));
    let features = catalog_features(&catalog);
    get(&catalog, "module")
        .as_array()
        .expect("the catalog lists modules")
        .iter()
        .map(|m| {
            let m = m.as_table().expect("a module is a table");
            let id = str_of(m, "id").expect("a module has an id").to_string();
            let mut listing: Vec<String> = features
                .iter()
                .filter(|f| str_set(f.get("modules")).contains(&id))
                .map(|f| str_of(f, "name").expect("a feature has a name").to_string())
                .collect();
            listing.sort();
            Module {
                always: always.contains(&id),
                id,
                features: listing,
            }
        })
        // Only an announced feature lists it.
        .filter(|m| {
            m.always
                || !m.features.is_empty()
                || !["view.themes", "view.theme_projectious"].contains(&m.id.as_str())
        })
        .collect()
}

fn split_module(id: &str) -> (&str, &str) {
    id.split_once('.')
        .unwrap_or_else(|| panic!("expected a module id <layer>.<name>, got {id}"))
}

/// The lint table of the crate: `[lints]`, or `[workspace.lints]` where `[lints] workspace = true`.
fn lints(manifest: &toml::Table) -> toml::Table {
    let own = table(manifest, "lints");
    if bool_of(own, "workspace") == Some(true) {
        table(table(manifest, "workspace"), "lints").clone()
    } else {
        own.clone()
    }
}

/// The level of a lint, written as `"deny"` or as `{ level = "deny", ... }`.
fn lint_level(group: &toml::Table, name: &str) -> String {
    match group.get(name) {
        Some(toml::Value::String(level)) => level.clone(),
        Some(toml::Value::Table(t)) => str_of(t, "level").unwrap_or_default().to_string(),
        _ => String::new(),
    }
}

// --- J1 step 2: the workspace (WSC-001) ---

/// WSC-001 (J1 step 2): the root package is the crate; the only other member is `xtask`, which has
/// `publish = false`; the crate does not depend on `xtask`.
#[test]
fn workspace_has_crate_xtask_and_companions() {
    let m = manifest();
    assert_eq!(
        str_of(table(&m, "package"), "name"),
        Some("rune-kit-extended"),
        "expected the root package to be rune-kit-extended"
    );
    let members: BTreeSet<String> = str_set(table(&m, "workspace").get("members"))
        .into_iter()
        .map(|s| s.trim_end_matches('/').to_string())
        .filter(|s| s != ".")
        .collect();
    let mut expected = set(&["xtask"]);
    if let Ok(entries) = fs::read_dir(repo_root().join("crates")) {
        for entry in entries {
            let name = entry.expect("can read crates/").file_name();
            expected.insert(format!("crates/{}", name.to_string_lossy()));
        }
    }
    assert_eq!(
        members, expected,
        "expected `xtask` and the companion packages as the only other workspace members"
    );

    let xtask = parse("xtask/Cargo.toml");
    let xpackage = table(&xtask, "package");
    assert_eq!(
        str_of(xpackage, "name"),
        Some("xtask"),
        "expected the package name xtask"
    );
    assert_eq!(
        bool_of(xpackage, "publish"),
        Some(false),
        "expected `publish = false` in xtask/Cargo.toml"
    );

    for section in ["dependencies", "dev-dependencies", "build-dependencies"] {
        if let Some(deps) = m.get(section).and_then(toml::Value::as_table) {
            assert!(
                !deps.contains_key("xtask"),
                "expected the crate not to depend on xtask in [{section}]"
            );
        }
    }
}

// --- J1 step 3: manifest and toolchain (WSC-002, WSC-003) ---

/// The version in `manifest` of the specification is the one before the first release. A release
/// is a tag `vX.Y.Z` (RKA-054), so a later version needs its section in the changelog.
#[test]
fn a_released_version_is_in_the_changelog() {
    let m = manifest();
    let version = str_of(table(&m, "package"), "version").unwrap_or_default();
    let numbers: Vec<&str> = version.split('.').collect();
    assert!(
        numbers.len() == 3 && numbers.iter().all(|n| n.parse::<u32>().is_ok()),
        "expected package.version X.Y.Z, found {version}"
    );
    let changelog = read("CHANGELOG.md");
    assert!(
        version == "0.0.0" || changelog.contains(&format!("\n## [{version}]")),
        "expected a section [{version}] in CHANGELOG.md"
    );
}

/// WSC-002 (J1 step 3): the package values of `manifest`.
#[test]
fn manifest_has_package_values() {
    let m = manifest();
    let p = table(&m, "package");
    for (key, expected) in [
        ("name", "rune-kit-extended"),
        ("edition", "2024"),
        ("rust-version", "1.99.1"),
        ("license", "MIT"),
    ] {
        assert_eq!(
            str_of(p, key),
            Some(expected),
            "expected package.{key} = {expected:?}"
        );
    }
    assert_eq!(
        bool_of(p, "publish"),
        Some(false),
        "expected package.publish = false"
    );
}

fn assert_rune_dependency(dep: &toml::Table, what: &str, features: &[&str]) {
    assert_eq!(
        str_of(dep, "git"),
        Some(RUNE_GIT),
        "expected {what} from {RUNE_GIT}"
    );
    let rev = pinned_revision();
    assert_eq!(
        str_of(dep, "rev"),
        Some(rev.as_str()),
        "expected {what} at rev {rev}"
    );
    assert!(
        dep.get("branch").is_none() && dep.get("tag").is_none(),
        "expected {what} pinned by rev only"
    );
    assert_eq!(
        bool_of(dep, "default-features"),
        Some(false),
        "expected {what} with default-features = false"
    );
    assert_eq!(
        str_set(dep.get("features")),
        set(features),
        "expected {what} with exactly the features {features:?}"
    );
}

/// WSC-002 (J1 step 3): the dependencies of `manifest`, and no others.
#[test]
fn manifest_has_dependencies() {
    let m = manifest();
    let deps = table(&m, "dependencies");
    let names: BTreeSet<String> = deps.keys().cloned().collect();
    assert_eq!(
        names,
        set(&[
            "rune",
            "rune-kit",
            "rune-font",
            "rune-markdown",
            "rune-theme-projectious",
            "jiff",
            "miniz_oxide",
            "ratex-katex-fonts",
            "ratex-layout",
            "ratex-parser",
            "ratex-types",
            "roxmltree",
            "serde",
            "serde_json",
            "thiserror"
        ]),
        "expected exactly the dependencies of `manifest`"
    );

    let theme = table(deps, "rune-theme-projectious");
    let keys: BTreeSet<String> = theme.keys().cloned().collect();
    assert_eq!(keys, set(&["git", "rev", "optional", "default-features"]));
    assert_eq!(
        str_of(theme, "git"),
        Some("https://github.com/projectious-work/rune-theme-projectious")
    );
    let rev = str_of(theme, "rev").unwrap_or_default();
    assert!(
        rev.len() == 40 && rev.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')),
        "expected a full commit hash, got {rev}"
    );
    assert_eq!(bool_of(theme, "optional"), Some(true));
    assert_eq!(bool_of(theme, "default-features"), Some(false));

    assert_rune_dependency(table(deps, "rune"), "rune", &["a11y-tree", "accessibility"]);
    assert_rune_dependency(table(deps, "rune-kit"), "rune-kit", &[]);
    let markdown = table(deps, "rune-markdown");
    assert_rune_dependency(markdown, "rune-markdown", &[]);
    assert_eq!(bool_of(markdown, "optional"), Some(true));
    let font = table(deps, "rune-font");
    assert_rune_dependency(font, "rune-font", &[]);
    assert_eq!(bool_of(font, "optional"), Some(true));

    let jiff = table(deps, "jiff");
    assert_eq!(
        str_of(jiff, "version"),
        Some("1.1"),
        "expected jiff version 1.1"
    );
    assert_eq!(
        bool_of(jiff, "optional"),
        Some(true),
        "expected jiff to be optional"
    );
    assert_eq!(
        bool_of(jiff, "default-features"),
        Some(false),
        "expected jiff with default-features = false"
    );
    assert_eq!(
        str_set(jiff.get("features")),
        set(&["std", "tzdb-bundle-always"]),
        "expected jiff with the features std and tzdb-bundle-always"
    );

    let serde = table(deps, "serde");
    assert_eq!(str_of(serde, "version"), Some("1"));
    assert_eq!(bool_of(serde, "optional"), Some(true));
    assert_eq!(str_set(serde.get("features")), set(&["derive"]));

    let thiserror = match get(deps, "thiserror") {
        toml::Value::String(v) => v.clone(),
        toml::Value::Table(t) => str_of(t, "version").unwrap_or_default().to_string(),
        _ => String::new(),
    };
    assert_eq!(thiserror, "2", "expected thiserror = \"2\"");
}

/// WSC-002: the development dependencies, and no others.
#[test]
fn manifest_has_dev_dependencies() {
    let m = manifest();
    let deps = table(&m, "dev-dependencies");
    let names: BTreeSet<String> = deps.keys().cloned().collect();
    assert_eq!(
        names,
        set(&["rune", "rune-kit", "serde_json"]),
        "expected exactly the dev-dependencies of `manifest`"
    );
    assert_rune_dependency(
        table(deps, "rune"),
        "dev-dependency rune",
        &[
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
        ],
    );
    assert_eq!(str_of(deps, "serde_json"), Some("1"));
}

/// WSC-002: the target-specific development dependencies, and no other target section.
#[test]
fn manifest_has_target_dev_dependencies() {
    let m = manifest();
    let targets = table(&m, "target");
    let expected: [(&str, &[&str], &[&str]); 4] = [
        ("cfg(target_os = \"linux\")", &["rune"], &["x11"]),
        (
            "cfg(target_os = \"macos\")",
            &["rune"],
            &["macos-media", "metal-backend"],
        ),
        (
            "cfg(target_arch = \"wasm32\")",
            &["rune", "web-sys"],
            &["split", "web-browser", "web-video"],
        ),
        ("cfg(not(target_arch = \"wasm32\"))", &["procwatch"], &[]),
    ];
    assert_eq!(
        targets.keys().cloned().collect::<BTreeSet<_>>(),
        expected.iter().map(|e| e.0.to_string()).collect()
    );
    for (cfg, names, features) in expected {
        let t = table(targets, cfg);
        assert_eq!(t.len(), 1, "only dev-dependencies under {cfg}");
        let deps = table(t, "dev-dependencies");
        assert_eq!(deps.keys().cloned().collect::<BTreeSet<_>>(), set(names));
        if names.contains(&"rune") {
            assert_rune_dependency(table(deps, "rune"), cfg, features);
        }
    }
    let wasm = table(
        table(targets, "cfg(target_arch = \"wasm32\")"),
        "dev-dependencies",
    );
    let web = table(wasm, "web-sys");
    assert_eq!(str_of(web, "version"), Some("0.3"));
    assert_eq!(str_set(web.get("features")), set(&["Navigator", "Window"]));
    let native = table(
        table(targets, "cfg(not(target_arch = \"wasm32\"))"),
        "dev-dependencies",
    );
    let watch = table(native, "procwatch");
    assert_eq!(str_of(watch, "git"), Some(RUNE_GIT));
    assert_eq!(str_of(watch, "rev"), Some(pinned_revision().as_str()));
}

/// WSC-002: jiff is enabled by the features of `jiff_features` (data-grid, charts-core, planning).
#[test]
fn jiff_is_enabled_by_time_features() {
    let m = manifest();
    let features = table(&m, "features");
    for f in ["data-grid", "charts-core", "planning"] {
        let list = str_set(features.get(f));
        assert!(
            list.contains("dep:jiff") || list.contains("jiff"),
            "expected the feature {f} to enable jiff, found {list:?}"
        );
    }
}

/// WSC-004 (J7 step 1): the feature `serde` and no other enables `dep:serde`.
#[test]
fn serde_is_enabled_by_its_feature_only() {
    let m = manifest();
    for (name, list) in table(&m, "features") {
        let enables = str_set(Some(list)).contains("dep:serde");
        assert_eq!(enables, name == "serde", "feature {name}");
    }
}

/// WSC-003 (J1 step 3): `rust-toolchain.toml` pins 1.99.1 with clippy, rustfmt and wasm32.
#[test]
fn toolchain_is_pinned() {
    let t = parse("rust-toolchain.toml");
    let toolchain = table(&t, "toolchain");
    assert_eq!(
        str_of(toolchain, "channel"),
        Some("1.99.1"),
        "expected channel 1.99.1"
    );
    let components = str_set(toolchain.get("components"));
    for c in ["clippy", "rustfmt"] {
        assert!(
            components.contains(c),
            "expected the component {c}, found {components:?}"
        );
    }
    assert!(
        str_set(toolchain.get("targets")).contains("wasm32-unknown-unknown"),
        "expected the target wasm32-unknown-unknown"
    );
}

// --- WSC-004: features ---

/// WSC-004: every catalog feature exists, enables its `enables` and `rune-kit/<f>` for each of its
/// `rune_kit_features`, and no other Rune Kit feature; `default` is empty.
#[test]
fn features_match_catalog() {
    let m = manifest();
    let features = table(&m, "features");
    for f in catalog_features(&parse(CATALOG)) {
        let name = str_of(&f, "name").expect("a feature has a name");
        assert!(
            features.contains_key(name),
            "expected the Cargo feature {name}"
        );
        let list = str_set(features.get(name));
        for e in str_set(f.get("enables")) {
            assert!(
                list.contains(&e),
                "expected the feature {name} to enable {e}, found {list:?}"
            );
        }
        let expected_kit: BTreeSet<String> = str_set(f.get("rune_kit_features"))
            .into_iter()
            .map(|k| format!("rune-kit/{k}"))
            .collect();
        let kit: BTreeSet<String> = list
            .iter()
            .filter(|v| v.starts_with("rune-kit/") || v.starts_with("rune-kit?/"))
            .cloned()
            .collect();
        assert_eq!(
            kit, expected_kit,
            "expected the feature {name} to enable exactly the Rune Kit features {expected_kit:?}"
        );
    }
    if let Some(default) = features.get("default") {
        let default = default.as_array().expect("the feature default is a list");
        assert!(
            default.is_empty(),
            "expected the feature default to be empty, found {default:?}"
        );
    }
}

// --- WSC-005, WSC-006: module files ---

/// WSC-005 (static part of J1 step 5): every catalog module has its file `src/<layer>/<name>.rs`,
/// which begins with a module documentation comment.
#[test]
fn every_module_has_documented_file() {
    for module in catalog_modules() {
        let (layer, name) = split_module(&module.id);
        let rel = format!("src/{layer}/{name}.rs");
        let content = read(&rel);
        let first = content
            .lines()
            .find(|l| !l.trim().is_empty())
            .unwrap_or_default();
        assert!(
            first.trim_start().starts_with("//!") || first.trim_start().starts_with("/*!"),
            "expected {rel} to begin with a module documentation comment, found {first:?}"
        );
    }
}

/// WSC-006: each module is declared once as `pub mod <name>;` in its layer file; the line before it
/// is `#[cfg(feature = "<f>")]` for one feature and `#[cfg(any(feature = "<f1>", ...))]` for more,
/// sorted by name; modules in `always_compiled` have no attribute.
#[test]
fn module_declarations_have_cfg_attributes() {
    for module in catalog_modules() {
        let (layer, name) = split_module(&module.id);
        let rel = format!("src/{layer}/mod.rs");
        let content = read(&rel);
        let lines: Vec<&str> = content.lines().map(str::trim).collect();
        let decl = format!("pub mod {name};");
        let found: Vec<usize> = lines
            .iter()
            .enumerate()
            .filter(|(_, l)| **l == decl)
            .map(|(i, _)| i)
            .collect();
        assert_eq!(
            found.len(),
            1,
            "expected exactly one line `{decl}` in {rel}"
        );
        let previous = if found[0] == 0 {
            ""
        } else {
            lines[found[0] - 1]
        };
        if module.always {
            assert!(
                !previous.starts_with("#[cfg") && previous != "))]",
                "expected no cfg attribute for the always compiled module {}, found {previous:?}",
                module.id
            );
            continue;
        }
        let expected = match module.features.as_slice() {
            [] => panic!(
                "expected the module {} to be listed by a feature or in always_compiled",
                module.id
            ),
            [one] => format!("#[cfg(feature = \"{one}\")]"),
            many => {
                let list: Vec<String> = many.iter().map(|f| format!("feature = \"{f}\"")).collect();
                format!("#[cfg(any({}))]", list.join(", "))
            }
        };
        // rustfmt breaks a long attribute over several lines.
        let start = lines[..found[0]]
            .iter()
            .rposition(|l| l.starts_with("#["))
            .unwrap_or(found[0]);
        let squash = |s: String| s.replace(' ', "").replace(",))]", "))]");
        assert_eq!(
            squash(lines[start..found[0]].concat()),
            squash(expected),
            "expected the attribute of {} right before `{decl}` in {rel}",
            module.id
        );
    }
}

/// WSC-006 (`module_layout.layer_files`): both layer files exist.
#[test]
fn layer_files_exist() {
    for rel in ["src/model/mod.rs", "src/view/mod.rs"] {
        assert!(
            repo_root().join(rel).is_file(),
            "expected the layer file {rel}"
        );
    }
}

// --- J1 step 4: src/lib.rs (WSC-007) ---

/// Removes `//` comments (doc comments included) and blank lines.
fn code_lines(text: &str) -> Vec<String> {
    text.lines()
        .map(|l| l.find("//").map_or(l, |at| &l[..at]).trim().to_string())
        .filter(|l| !l.is_empty())
        .collect()
}

/// WSC-007 (J1 step 4): `src/lib.rs` forbids unsafe code, declares `model` and `view`, re-exports
/// `rune` and `rune_kit`, and has no other public item.
#[test]
fn lib_rs_has_only_the_specified_items() {
    let content = read("src/lib.rs");
    assert!(
        content.contains("#![forbid(unsafe_code)]"),
        "expected #![forbid(unsafe_code)] in src/lib.rs"
    );
    let allowed = [
        "pub mod model;",
        "pub mod view;",
        "pub use rune;",
        "pub use ::rune;",
        "pub use rune_kit;",
        "pub use ::rune_kit;",
    ];
    let public: Vec<String> = code_lines(&content)
        .into_iter()
        .filter(|l| l.starts_with("pub ") || l.starts_with("pub("))
        .collect();
    for item in &public {
        assert!(
            allowed.contains(&item.as_str()),
            "expected no other public item in src/lib.rs, found {item:?}"
        );
    }
    let has = |forms: &[&str]| public.iter().any(|l| forms.contains(&l.as_str()));
    assert!(
        has(&["pub mod model;"]),
        "expected `pub mod model;` in src/lib.rs"
    );
    assert!(
        has(&["pub mod view;"]),
        "expected `pub mod view;` in src/lib.rs"
    );
    assert!(
        has(&["pub use rune;", "pub use ::rune;"]),
        "expected a re-export of rune"
    );
    assert!(
        has(&["pub use rune_kit;", "pub use ::rune_kit;"]),
        "expected a re-export of rune_kit"
    );
}

// --- WSC-008: lints ---

/// WSC-008: the lint levels of `lints` are in the manifest.
#[test]
fn manifest_has_lint_levels() {
    let l = lints(&manifest());
    let rust = table(&l, "rust");
    assert_eq!(
        lint_level(rust, "missing_docs"),
        "deny",
        "expected missing_docs = deny"
    );
    assert_eq!(
        lint_level(rust, "unsafe_code"),
        "forbid",
        "expected unsafe_code = forbid"
    );
    let clippy = table(&l, "clippy");
    for lint in [
        "unwrap_used",
        "expect_used",
        "too_many_lines",
        "undocumented_unsafe_blocks",
    ] {
        assert_eq!(
            lint_level(clippy, lint),
            "deny",
            "expected clippy {lint} = deny"
        );
    }
}

/// WSC-008 (Clippy part of J2 step 6): `clippy.toml` has the thresholds and every disallowed method.
#[test]
fn clippy_toml_has_settings() {
    let c = parse("clippy.toml");
    assert_eq!(
        c.get("too-many-lines-threshold")
            .and_then(toml::Value::as_integer),
        Some(100),
        "expected too-many-lines-threshold = 100"
    );
    for key in ["allow-unwrap-in-tests", "allow-expect-in-tests"] {
        assert_eq!(bool_of(&c, key), Some(true), "expected {key} = true");
    }
    let listed: BTreeSet<String> = c
        .get("disallowed-methods")
        .and_then(toml::Value::as_array)
        .expect("expected disallowed-methods in clippy.toml")
        .iter()
        .filter_map(|v| match v {
            toml::Value::String(s) => Some(s.clone()),
            toml::Value::Table(t) => str_of(t, "path").map(str::to_string),
            _ => None,
        })
        .collect();
    for method in [
        "std::time::SystemTime::now",
        "std::time::Instant::now",
        "std::thread::spawn",
        "std::env::var",
        "std::env::vars",
        "std::process::Command::new",
        "std::fs::read",
        "std::fs::read_to_string",
        "std::fs::write",
        "std::fs::File::open",
        "std::fs::File::create",
        "std::net::TcpStream::connect",
    ] {
        assert!(
            listed.contains(method),
            "expected {method} in disallowed-methods of clippy.toml"
        );
    }
}

// --- WSC-009 to WSC-011: build settings ---

/// WSC-009: the manifest has `[profile.dev.package."*"]` with `debug = false` and `codegen-units = 16`.
#[test]
fn manifest_has_dependency_profile() {
    let m = manifest();
    let profile = table(table(table(table(&m, "profile"), "dev"), "package"), "*");
    assert_eq!(
        bool_of(profile, "debug"),
        Some(false),
        "expected debug = false"
    );
    assert_eq!(
        profile
            .get("codegen-units")
            .and_then(toml::Value::as_integer),
        Some(16),
        "expected codegen-units = 16"
    );
}

/// WSC-010: `.cargo/config.toml` sets the linker `scripts/cc-lld.sh` for each target of
/// `linux_targets`.
#[test]
fn cargo_config_sets_linker() {
    let c = parse(".cargo/config.toml");
    let targets = table(&c, "target");
    for triple in LINUX_TARGETS {
        assert_eq!(
            str_of(table(targets, triple), "linker"),
            Some(LINKER),
            "expected target.{triple}.linker = {LINKER:?}"
        );
    }
}

/// WSC-010: `scripts/cc-lld.sh` exists and is executable.
#[cfg(unix)]
#[test]
fn linker_script_is_executable() {
    use std::os::unix::fs::PermissionsExt;
    let path = repo_root().join(LINKER);
    let meta = fs::metadata(&path).unwrap_or_else(|e| panic!("expected {}: {e}", path.display()));
    assert!(meta.is_file(), "expected {LINKER} to be a file");
    assert!(
        meta.permissions().mode() & 0o100 != 0,
        "expected {LINKER} to be executable by its owner"
    );
}

/// Returns the lines of the Markdown section whose heading is `title`, up to the next heading of the
/// same or a higher level. Lines in fenced code blocks are never headings.
fn markdown_section(text: &str, title: &str) -> Option<Vec<String>> {
    let mut in_fence = false;
    let mut open: Option<usize> = None;
    let mut body = Vec::new();
    for line in text.lines() {
        let fence = line.trim_start().starts_with("```");
        let level = line.chars().take_while(|c| *c == '#').count();
        let heading = !in_fence && !fence && level > 0 && line[level..].starts_with(' ');
        if fence {
            in_fence = !in_fence;
        }
        if heading {
            match open {
                Some(l) if level <= l => return Some(body),
                None if line[level..].trim() == title => {
                    open = Some(level);
                    continue;
                }
                _ => {}
            }
        }
        if open.is_some() {
            body.push(line.trim().to_string());
        }
    }
    open.map(|_| body)
}

/// WSC-011 (J4 step 3): the README section "Using the crate" shows the profile of `profile`.
#[test]
fn readme_shows_profile() {
    let body = markdown_section(&read("README.md"), "Using the crate")
        .expect("expected a README section \"Using the crate\"");
    for line in [
        "[profile.dev.package.\"*\"]",
        "debug = false",
        "codegen-units = 16",
    ] {
        assert!(
            body.iter().any(|l| l == line),
            "expected the line {line:?} in the README section \"Using the crate\""
        );
    }
}
