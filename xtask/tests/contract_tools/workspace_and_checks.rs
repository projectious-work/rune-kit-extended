//! `workspace-and-checks@v5`: what versions 3 to 5 added or changed. `WSC-001` to `WSC-027` of
//! versions 1 and 2 have tests of their own.

#![allow(clippy::disallowed_methods)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::process::Command;

use toml::{Table, Value};

use crate::repository::{Copy, Ran, at, list, root, text, words};

const THEME: &str = "rune-theme-projectious";
const OTHER: &str = "0123456789abcdef0123456789abcdef01234567";

fn here(file: &str) -> Table {
    fs::read_to_string(root().join(file))
        .unwrap()
        .parse()
        .unwrap()
}

fn checks() -> Table {
    here("docs/specs/workspace-and-checks/v5/interfaces.toml")
}

/// The folders below `crates/` that hold a package.
fn companions() -> Vec<String> {
    let mut all: Vec<String> = fs::read_dir(root().join("crates"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.join("Cargo.toml").exists())
        .map(|path| path.file_name().unwrap().to_str().unwrap().to_owned())
        .collect();
    all.sort();
    all
}

/// Every dependency section of a manifest, also those of targets.
fn sections(manifest: &Table) -> BTreeMap<String, Table> {
    let mut all = BTreeMap::new();
    let mut take = |place: &str, table: &Table| {
        for kind in ["dependencies", "dev-dependencies", "build-dependencies"] {
            if let Some(Value::Table(found)) = table.get(kind) {
                all.insert(format!("{place}{kind}"), found.clone());
            }
        }
    };
    take("", manifest);
    if let Some(Value::Table(targets)) = manifest.get("target") {
        for (target, table) in targets {
            take(&format!("{target} "), table.as_table().unwrap());
        }
    }
    all
}

/// `WSC-001`, `WSC-029`, J1.2: the members are `xtask` and the packages below `crates/`, none of them
/// published, and the crate depends on none.
#[test]
fn wsc001_the_members_are_xtask_and_the_companions() {
    let manifest = here("Cargo.toml");
    let mut members = words(at(&manifest, "workspace/members"));
    members.retain(|member| member != ".");
    members.sort();
    let mut wanted: Vec<String> = companions().iter().map(|c| format!("crates/{c}")).collect();
    wanted.push("xtask".to_owned());
    assert_eq!(members, wanted);
    assert_eq!(at(&manifest, "package/publish").as_bool(), Some(false));
    let mut names = vec!["xtask".to_owned()];
    for folder in companions() {
        let own = here(&format!("crates/{folder}/Cargo.toml"));
        let name = format!("rune-kit-extended-{folder}");
        assert_eq!(at(&own, "package/name").as_str(), Some(name.as_str()));
        assert_eq!(at(&own, "package/publish").as_bool(), Some(false));
        assert_eq!(at(&own, "lints/workspace").as_bool(), Some(true));
        names.push(name);
    }
    for (section, dependencies) in sections(&manifest) {
        for name in &names {
            assert!(!dependencies.contains_key(name), "{section} names {name}");
        }
    }
}

/// `WSC-001`, `WSC-027`, J6.1: each nested workspace is its own, is left out of the root's, is not
/// published and stands on the same revision of Rune.
#[test]
fn wsc001_wsc027_nested_workspaces_stand_apart() {
    let manifest = here("Cargo.toml");
    let excluded = words(at(&manifest, "workspace/exclude"));
    let rev = at(&manifest, "dependencies/rune/rev").as_str().unwrap();
    for folder in words(at(&checks(), "nested_workspaces/folders")) {
        assert!(excluded.contains(&folder), "{folder}");
        let own = here(&format!("{folder}/Cargo.toml"));
        assert!(own.contains_key("workspace"), "{folder}");
        assert_eq!(
            at(&own, "package/publish").as_bool(),
            Some(false),
            "{folder}"
        );
        let git = at(&manifest, "dependencies/rune/git");
        let mut found = 0;
        for dependencies in sections(&own).values() {
            for (name, dependency) in dependencies {
                if dependency.get("git") == Some(git) {
                    assert_eq!(dependency["rev"].as_str(), Some(rev), "{folder}: {name}");
                    found += 1;
                }
            }
        }
        assert!(found > 0, "{folder} uses Rune");
    }
}

/// A dependency as the catalog writes it, with the values of its names.
fn written(line: &str, manifest: &Table) -> (String, String, Value) {
    let (place, line) = match line.strip_prefix("[target.") {
        Some(rest) => {
            let (place, rest) = rest.split_once("] ").unwrap();
            let (target, kind) = place.rsplit_once('.').unwrap();
            (format!("{} {kind}", target.trim_matches('\'')), rest)
        }
        None => (String::new(), line),
    };
    let value = |path: &str| {
        let found = at(manifest, path).as_str().unwrap();
        format!("\"{found}\"")
    };
    let line = line
        .replace("rune_git", &value("dependencies/rune/git"))
        .replace("rune_rev", &value("dependencies/rune/rev"))
        .replace("theme_rev", &value(&format!("dependencies/{THEME}/rev")));
    let table: Table = line.parse().unwrap_or_else(|e| panic!("{line}: {e}"));
    let (name, value) = table.into_iter().next().unwrap();
    (place, name, value)
}

/// The features of a dependency are a set; a version alone is the short form of a table.
fn plain(value: &Value) -> Value {
    let mut table = match value {
        Value::Table(table) => table.clone(),
        short => Table::from_iter([("version".to_owned(), short.clone())]),
    };
    if let Some(Value::Array(features)) = table.get_mut("features") {
        features.sort_by_key(ToString::to_string);
    }
    Value::Table(table)
}

/// `WSC-002`, J1.3, J7.1: the manifest has exactly the dependencies of the catalog in each section.
#[test]
fn wsc002_the_dependencies_are_those_of_the_catalog() {
    let (manifest, checks) = (here("Cargo.toml"), checks());
    let mut wanted: BTreeMap<String, BTreeMap<String, Value>> = BTreeMap::new();
    for (key, section) in [
        ("dependencies", "dependencies"),
        ("dev_dependencies", "dev-dependencies"),
        ("target_dev_dependencies", ""),
    ] {
        for line in words(at(&checks, &format!("manifest/{key}"))) {
            let (place, name, value) = written(&line, &manifest);
            let section = if section.is_empty() {
                place
            } else {
                section.to_owned()
            };
            wanted
                .entry(section)
                .or_default()
                .insert(name, plain(&value));
        }
    }
    let found: BTreeMap<String, BTreeMap<String, Value>> = sections(&manifest)
        .into_iter()
        .map(|(section, table)| {
            let all = table
                .iter()
                .map(|(name, value)| (name.clone(), plain(value)));
            (section, all.collect())
        })
        .collect();
    assert_eq!(
        found.keys().collect::<Vec<_>>(),
        wanted.keys().collect::<Vec<_>>()
    );
    for (section, dependencies) in wanted {
        assert_eq!(found[&section], dependencies, "{section}");
    }
}

/// The newest frozen catalog of the architecture, which the checks may name (`WSC-017`).
fn architecture(copy: &Copy) -> Table {
    copy.toml(&copy.catalogs("rune-kit-extended-architecture")[0])
}

/// `WSC-004`, J7.1, J9.1: each feature of the crate turns on what the catalog of the architecture
/// says, and dates and storage exactly where the catalog of the checks says so.
#[test]
fn wsc004_features_turn_on_what_the_catalog_says() {
    let copy = Copy::new("checks-features");
    let (manifest, checks, catalog) = (copy.toml("Cargo.toml"), checks(), architecture(&copy));
    let features = manifest["features"].as_table().unwrap();
    assert!(features["default"].as_array().unwrap().is_empty());
    let jiff = words(at(&checks, "manifest/jiff_features"));
    let serde = words(at(&checks, "manifest/serde_features"));
    let some = |feature: &Table, key: &str| feature.get(key).map(words).unwrap_or_default();
    for feature in list(&catalog, "feature") {
        let name = text(feature, "name");
        // A feature that is announced has no code yet (`WSC-028`).
        let Some(found) = features.get(name) else {
            continue;
        };
        let mut wanted: BTreeSet<String> = some(feature, "enables").into_iter().collect();
        for (key, begin) in [
            ("rune_kit_features", "rune-kit/"),
            ("rune_features", "rune/"),
            ("dependencies", "dep:"),
        ] {
            let all = some(feature, key).into_iter();
            wanted.extend(all.map(|part| format!("{begin}{part}")));
        }
        wanted.remove("dep:jiff");
        wanted.remove("dep:serde");
        for (list, part) in [(&jiff, "dep:jiff"), (&serde, "dep:serde")] {
            if list.iter().any(|listed| listed == name) {
                wanted.insert(part.to_owned());
            }
        }
        let found: BTreeSet<String> = words(found).into_iter().collect();
        assert_eq!(found, wanted, "{name}");
    }
}

/// The direct dependencies of the crate with one feature, or with none.
fn tree(feature: Option<&str>) -> BTreeSet<String> {
    let mut command = Command::new("cargo");
    command.current_dir(root()).args([
        "tree",
        "--locked",
        "--offline",
        "--package",
        "rune-kit-extended",
        "--edges",
        "normal",
        "--depth",
        "1",
        "--prefix",
        "none",
    ]);
    command.args(feature.iter().flat_map(|name| ["--features", name]));
    let ran: Ran = command.output().unwrap().into();
    assert_eq!(ran.code, 0, "{}", ran.err);
    let names = ran.out.lines().filter_map(|line| line.split(' ').next());
    names.map(str::to_owned).collect()
}

/// `WSC-004`, `WSC-018`, J7.2, J8.4, J9.1: storage, dates and the theme come with their features only.
#[test]
fn wsc004_dependencies_come_with_their_features() {
    let none = tree(None);
    assert!(
        none.contains("rune") && none.contains("rune-kit"),
        "{none:?}"
    );
    for (name, with, without) in [
        ("serde", "serde", "patterns"),
        ("jiff", "planning", "mobile"),
        (THEME, "theme-projectious", "themes"),
    ] {
        assert!(!none.contains(name), "{name} without a feature");
        assert!(tree(Some(with)).contains(name), "{name} with {with}");
        assert!(!tree(Some(without)).contains(name), "{name} with {without}");
    }
}

fn push(manifest: &mut Table, feature: &str, part: &str) {
    let list = manifest["features"][feature].as_array_mut().unwrap();
    list.push(part.into());
}

fn dependency<'a>(manifest: &'a mut Table, name: &str) -> &'a mut Table {
    let all = manifest["dependencies"].as_table_mut().unwrap();
    all[name].as_table_mut().unwrap()
}

/// `WSC-002`, `WSC-004`, J6.2, J7.1, J8.3, J8.5: changes of the manifest that `build-settings` finds.
#[test]
fn wsc002_wsc004_build_settings_finds_changes_of_the_manifest() {
    let id = "build-settings";
    let copy = Copy::new("checks-manifest");
    copy.fitness(&[id]).passes(id, "the copy");
    let run = |what: &str, change: fn(&mut Table)| {
        let ran = copy.with("Cargo.toml", id, change);
        ran.fails(id, what);
        // A file of this kind is named without a line.
        let all = ran.violations(id);
        assert!(
            all.iter()
                .any(|line| line.starts_with("  build-settings: Cargo.toml: "))
        );
    };
    run("serde is not optional", |m| {
        dependency(m, "serde").remove("optional");
    });
    run("serde in another feature", |m| {
        push(m, "patterns", "dep:serde")
    });
    run("jiff in another feature", |m| push(m, "mobile", "dep:jiff"));
    run("a feature of Rune Kit too much", |m| {
        push(m, "patterns", "rune-kit/chart");
    });
    run("woff2 in another feature", |m| {
        push(m, "patterns", "rune/woff2")
    });
    run("the theme without woff2", |m| {
        let list = m["features"]["theme-projectious"].as_array_mut().unwrap();
        let before = list.len();
        list.retain(|part| part.as_str() != Some("rune/woff2"));
        assert!(list.len() < before);
    });
    run("a short commit of the theme", |m| {
        let theme = dependency(m, THEME);
        let short = text(theme, "rev")[..12].to_owned();
        theme.insert("rev".to_owned(), short.into());
    });
    run("one more dependency of a target", |m| {
        let target = m["target"]["cfg(target_os = \"linux\")"]
            .as_table_mut()
            .unwrap();
        let all = target["dev-dependencies"].as_table_mut().unwrap();
        all.insert("serde_json".to_owned(), "1".into());
    });
    run("one more feature of Rune for the browser", |m| {
        let target = m["target"]["cfg(target_arch = \"wasm32\")"]
            .as_table_mut()
            .unwrap();
        let all = target["dev-dependencies"]["rune"]["features"]
            .as_array_mut()
            .unwrap();
        all.push("headless".into());
    });
    run("a default feature", |m| push(m, "default", "patterns"));
}

/// `WSC-002`, `WSC-018`, J8.3: the theme is optional and belongs to one feature.
#[test]
fn wsc018_the_theme_belongs_to_one_feature() {
    let id = "no-theme-dependency";
    let copy = Copy::new("checks-theme");
    copy.fitness(&[id]).passes(id, "the copy");
    let ran = copy.with("Cargo.toml", id, |m| {
        dependency(m, THEME).remove("optional");
        let all = m["features"].as_table_mut().unwrap();
        for list in all.iter_mut().map(|(_, list)| list.as_array_mut().unwrap()) {
            list.retain(|part| part.as_str() != Some("dep:rune-theme-projectious"));
        }
    });
    ran.fails(id, "not optional");
    let ran = copy.with("Cargo.toml", id, |m| {
        push(m, "patterns", "dep:rune-theme-projectious");
    });
    ran.fails(id, "named in another feature");
}

/// `WSC-027`, J6.8: one revision of Rune in every section. Another or a shorter one is found.
#[test]
fn wsc027_one_revision_of_rune() {
    let id = "one-rune-revision";
    let copy = Copy::new("checks-revision");
    copy.fitness(&[id]).passes(id, "the copy");
    for (what, rev) in [
        ("another", Some(OTHER)),
        ("a short one", Some(&OTHER[..12])),
        ("none", None),
    ] {
        for name in ["rune-kit", "rune-font"] {
            let ran = copy.with("Cargo.toml", id, |m| {
                let table = dependency(m, name);
                table.remove("rev");
                if let Some(rev) = rev {
                    table.insert("rev".to_owned(), rev.into());
                }
            });
            ran.fails(id, what);
        }
    }
}

/// Gives every frozen catalog of the architecture one more feature with a module of its own.
fn announce(copy: &Copy) {
    let more = "\n[[module]]\nid = \"view.demo\"\nprovides = []\ndepends_on = []\n\n\
                [[feature]]\nname = \"demo\"\nenables = []\nmodules = [\"view.demo\"]\n\
                rune_kit_features = [\"table\"]\nfamilies = []\n";
    for catalog in copy.catalogs("rune-kit-extended-architecture") {
        let text = copy.read(&catalog) + more;
        text.parse::<Table>().unwrap();
        copy.write(&catalog, &text);
    }
}

const FEATURES: [&str; 2] = ["module-layout", "build-settings"];

/// `WSC-028`, `WSC-017`, J8.1: a feature that is only announced is not missing. When its name or its
/// file exists, every rule holds for all of it.
#[test]
fn wsc028_an_announced_feature_is_not_missing() {
    let copy = Copy::new("checks-announced");
    announce(&copy);
    let ran = copy.fitness(&FEATURES);
    for id in FEATURES {
        ran.passes(id, "announced");
    }

    // The feature is declared, and its file is missing.
    let manifest = copy.read("Cargo.toml");
    let mut declared: Table = manifest.parse().unwrap();
    let features = declared["features"].as_table_mut().unwrap();
    features.insert("demo".to_owned(), vec!["rune-kit/table"].into());
    copy.write("Cargo.toml", &declared.to_string());
    let ran = copy.fitness(&FEATURES);
    ran.fails("module-layout", "the file is missing");
    let named = ran.violations("module-layout");
    assert!(
        named
            .iter()
            .any(|line| line.contains("src/view/demo.rs") || line.contains("view.demo"))
    );

    // The file is there, and the feature is not declared.
    copy.write("Cargo.toml", &manifest);
    copy.write("src/view/demo.rs", "//! A part that is only announced.\n");
    let ran = copy.fitness(&FEATURES);
    ran.fails("build-settings", "the feature is missing");
    assert!(
        ran.violations("build-settings")
            .iter()
            .any(|line| line.contains("demo"))
    );

    // Both, but not what the catalog asks of the feature.
    features_of(&copy, &[]);
    let layer = copy.read("src/view/mod.rs");
    copy.write(
        "src/view/mod.rs",
        &format!("{layer}\n#[cfg(feature = \"demo\")]\npub mod demo;\n"),
    );
    copy.fitness(&FEATURES)
        .fails("build-settings", "without the table");
    // Everything together.
    features_of(&copy, &["rune-kit/table"]);
    let ran = copy.fitness(&FEATURES);
    for id in FEATURES {
        ran.passes(id, "the whole feature");
    }
}

fn features_of(copy: &Copy, parts: &[&str]) {
    let mut manifest = copy.toml("Cargo.toml");
    let features = manifest["features"].as_table_mut().unwrap();
    features.insert("demo".to_owned(), parts.to_vec().into());
    copy.write("Cargo.toml", &manifest.to_string());
}

/// `WSC-017`, J3.4: the modules come from the catalog: what a module may use there decides, without a
/// change to the tool.
#[test]
fn wsc017_the_rules_follow_the_catalog() {
    let id = "module-dependencies";
    let copy = Copy::new("checks-catalog");
    copy.fitness(&[id]).passes(id, "the copy");
    for catalog in copy.catalogs("rune-kit-extended-architecture") {
        let mut table = copy.toml(&catalog);
        for module in table["module"].as_array_mut().unwrap() {
            if module["id"].as_str() == Some("view.charts") {
                let module = module.as_table_mut().unwrap();
                module.insert("depends_on".to_owned(), Value::Array(Vec::new()));
                module.remove("optional_depends_on");
            }
        }
        copy.write(&catalog, &table.to_string());
    }
    let ran = copy.fitness(&[id]);
    ran.fails(id, "charts may use nothing now");
    let begin = format!("  {id}: src/view/charts");
    let all = ran.violations(id);
    assert!(all.iter().all(|line| line.starts_with(&begin)), "{all:?}");
    // Path, line and message (`WSC-018`).
    let line = all[0]
        .split(": ")
        .nth(1)
        .unwrap()
        .rsplit_once(':')
        .unwrap()
        .1;
    assert!(line.parse::<u32>().is_ok(), "{}", all[0]);
}

/// `WSC-018`, J8.2: a color may be written in the themes, and not in the charts.
#[test]
fn wsc018_colors_are_written_in_themes_only() {
    let id = "no-literal-color";
    let copy = Copy::new("checks-colors");
    let code = "\nfn demo() -> rune::Color { rune::Color::srgb(0x336699) }\n";
    let themes = copy.read("src/view/themes.rs") + code;
    copy.with_text("src/view/themes.rs", id, &themes)
        .passes(id, "in the themes");
    let more = format!("//! Colors of a theme.\n{code}");
    copy.with_text("src/view/themes/contract_demo.rs", id, &more)
        .passes(id, "below the themes");
    let charts = copy.read("src/view/charts.rs");
    let line = charts.lines().count() + 2;
    let ran = copy.with_text("src/view/charts.rs", id, &(charts + code));
    ran.fails(id, "in the charts");
    let begin = format!("  {id}: src/view/charts.rs:{line}: ");
    assert!(ran.out.contains(&begin), "{begin}: {}", ran.out);
}

/// `WSC-018`, `render-boundary`, J2.4: calls that draw, and the paths and names of the rule, are found
/// outside of `view.render`; a name `canvas` alone, a comment and a text are not.
#[test]
fn wsc018_drawing_is_called_in_one_place_only() {
    let id = "render-boundary";
    let file = "src/view/grid.rs";
    let copy = Copy::new("checks-render");
    copy.fitness(&[id]).passes(id, "the copy");
    let before = copy.read(file);
    let line = before.lines().count() + 2;
    let with = |code: &str| {
        let text = format!("{before}\nfn demo() {{ {code} }}\n");
        copy.with_text(file, id, &text)
    };
    for code in [
        "let canvas = 1; let _ = canvas;",
        "let _ = \"canvas(1) Shape::Rect\";",
        "// canvas(1)\n",
    ] {
        with(code).passes(id, code);
    }
    for code in [
        "let _ = canvas(1);",
        "let _ = canvas_with(1);",
        "let _ = rune::canvas;",
        "let _ = Shape::Rect;",
        "let _: rune::Shape;",
        "el().clip_rounded();",
        "el().on_wheel(1);",
        "el().on_pointer_demo(1);",
        "let _ = text::measure;",
    ] {
        let ran = with(code);
        ran.fails(id, code);
        let begin = format!("  {id}: {file}:{line}: ");
        assert!(ran.out.contains(&begin), "{begin}: {}", ran.out);
    }
    // The same call stands where it belongs.
    let more = "//! Draws.\nfn demo() { let _ = canvas(1); }\n";
    copy.with_text("src/view/render/contract_demo.rs", id, more)
        .passes(id, "below view.render");
}

/// `WSC-010`, J4.1, J4.2: every Linux target is linked by the script, with `lld`: on `x86_64` with the
/// one of the toolchain, also when another `ld.lld` stands first on the `PATH`; on `aarch64` with that
/// one.
#[test]
#[cfg(target_os = "linux")]
fn wsc010_the_script_links_with_lld() {
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;

    let config = here(".cargo/config.toml");
    for target in words(at(&checks(), "linux_targets")) {
        let linker = at(&config, &format!("target/{target}/linker"));
        assert_eq!(linker.as_str(), Some("scripts/cc-lld.sh"), "{target}");
    }

    let folder = root().join("target/contract-tools/linker");
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(folder.join("bin")).unwrap();
    let (source, mark) = (folder.join("main.rs"), folder.join("mark"));
    fs::write(&source, "fn main() {}\n").unwrap();
    let other = folder.join("bin/ld.lld");
    fs::write(
        &other,
        format!("#!/bin/sh\n: > '{}'\nexit 1\n", mark.display()),
    )
    .unwrap();
    fs::set_permissions(&other, fs::Permissions::from_mode(0o755)).unwrap();

    let path = std::env::var("PATH").unwrap();
    let link = |path: &str, name: &str| {
        let out = folder.join(name);
        let linker = root().join("scripts/cc-lld.sh");
        let ran: Ran = Command::new("rustc")
            .current_dir(root())
            .env("PATH", path)
            .arg("-C")
            .arg(format!("linker={}", linker.display()))
            .arg(&source)
            .arg("-o")
            .arg(&out)
            .output()
            .unwrap()
            .into();
        (ran, out)
    };
    let by_lld = |file: &Path| {
        let bytes = fs::read(file).unwrap();
        bytes.windows(3).any(|part| part == b"LLD")
    };
    let (ran, out) = link(&path, "plain");
    assert_eq!(ran.code, 0, "{}", ran.err);
    assert!(by_lld(&out), "the program names its linker");

    let first = format!("{}:{path}", folder.join("bin").display());
    let (ran, out) = link(&first, "other");
    match std::env::consts::ARCH {
        "x86_64" => {
            assert_eq!(ran.code, 0, "{}", ran.err);
            assert!(!mark.exists() && by_lld(&out), "the one of the toolchain");
        }
        "aarch64" => assert!(mark.exists(), "the one of the `PATH`"),
        other => panic!("{other} is none of the targets"),
    }
}

/// Adds a package below `crates/`; `head` begins its source.
fn companion(copy: &Copy, folder: &str, source: &str) {
    let version = at(&copy.toml("Cargo.toml"), "package/edition").clone();
    let manifest = format!(
        "[package]\nname = \"rune-kit-extended-{folder}\"\nversion = \"0.0.0\"\n\
         edition = {version}\npublish = false\nlicense = \"MIT\"\n\n[lints]\nworkspace = true\n"
    );
    copy.write(&format!("crates/{folder}/Cargo.toml"), &manifest);
    copy.write(&format!("crates/{folder}/src/lib.rs"), source);
    let mut root = copy.toml("Cargo.toml");
    let members = root["workspace"]["members"].as_array_mut().unwrap();
    members.push(format!("crates/{folder}").into());
    copy.write("Cargo.toml", &root.to_string());
}

const COMPANION: [&str; 4] = [
    "one-rune-revision",
    "no-unsafe",
    "build-settings",
    "no-ambient-access",
];
const SAFE: &str = "//! A demo.\n#![forbid(unsafe_code)]\n";

/// Changes one file of the copy, checks the packages, and puts the file back.
fn changed(copy: &Copy, file: &str, text: &str) -> Ran {
    let before = copy.read(file);
    copy.write(file, text);
    let ran = copy.fitness(&COMPANION);
    copy.write(file, &before);
    ran
}

/// `WSC-029`, J9.2: the rules for a package below `crates/`.
#[test]
fn wsc029_the_rules_hold_for_companion_packages() {
    let copy = Copy::new("checks-companion");
    companion(&copy, "demo", SAFE);
    let ran = copy.fitness(&COMPANION);
    for id in COMPANION {
        ran.passes(id, "a good package");
    }
    let (source, manifest) = ("crates/demo/src/lib.rs", "crates/demo/Cargo.toml");

    changed(&copy, source, "//! A demo.\n").fails("no-unsafe", "unsafe is not forbidden");
    let reads = format!("{SAFE}fn read() {{ let _ = std::fs::read(\"x\"); }}\n");
    let ran = changed(&copy, source, &reads);
    ran.fails("no-ambient-access", "it reads a file");
    assert!(
        ran.out
            .contains("  no-ambient-access: crates/demo/src/lib.rs:3: ")
    );

    let good = copy.read(manifest);
    let git = at(&copy.toml("Cargo.toml"), "dependencies/rune/git")
        .as_str()
        .unwrap()
        .to_owned();
    let rune = format!("{good}\n[dependencies]\nrune = {{ git = \"{git}\", rev = \"{OTHER}\" }}\n");
    changed(&copy, manifest, &rune).fails("one-rune-revision", "another revision");
    let lints = good.replace("[lints]\nworkspace = true\n", "");
    changed(&copy, manifest, &lints).fails("build-settings", "without the lints");
    let public = good.replace("publish = false\n", "");
    changed(&copy, manifest, &public).fails("build-settings", "it may be published");
    let name = good.replace("rune-kit-extended-demo", "demo");
    changed(&copy, manifest, &name).fails("build-settings", "another name");

    let mut root = copy.toml("Cargo.toml");
    let members = root["workspace"]["members"].as_array_mut().unwrap();
    members.retain(|member| member.as_str() != Some("crates/demo"));
    changed(&copy, "Cargo.toml", &root.to_string()).fails("build-settings", "not a member");

    // The crate depends on the package (`WSC-001`).
    let mut root = copy.toml("Cargo.toml");
    let own = Table::from_iter([("path".to_owned(), Value::from("crates/demo"))]);
    let all = root["dependencies"].as_table_mut().unwrap();
    all.insert("rune-kit-extended-demo".to_owned(), own.into());
    changed(&copy, "Cargo.toml", &root.to_string()).fails("build-settings", "the crate uses it");
}

/// `WSC-029`, J9.2: an adapter may open files.
#[test]
fn wsc029_an_adapter_may_open_files() {
    let copy = Copy::new("checks-adapter");
    let reads = format!("{SAFE}fn read() {{ let _ = std::fs::read(\"x\"); }}\n");
    companion(&copy, "adapter-demo", &reads);
    let ran = copy.fitness(&COMPANION);
    for id in COMPANION {
        ran.passes(id, "an adapter");
    }
}

/// The functions in the order in which they run: those of the checks, those of the other frozen
/// contracts by name, and the pending ones.
fn order(copy: &Copy) -> Vec<String> {
    let checks = checks();
    let ids = |table: &Table, key: &str| {
        let all = list(table, key).into_iter();
        all.map(|function| text(function, "id").to_owned())
            .collect::<Vec<String>>()
    };
    let pending = ids(&checks, "pending_fitness");
    let mut slugs: Vec<String> = fs::read_dir(copy.path.join("docs/specs"))
        .unwrap()
        .map(|entry| entry.unwrap())
        .filter(|entry| entry.file_type().unwrap().is_dir())
        .map(|entry| entry.file_name().into_string().unwrap())
        .collect();
    slugs.sort();
    let mut all = ids(&checks, "fitness");
    for slug in slugs {
        if slug == "workspace-and-checks" {
            continue;
        }
        let Some(newest) = copy.catalogs(&slug).into_iter().next() else {
            continue;
        };
        // Only feature specifications add functions, not the architecture.
        let spec = copy.toml(&newest.replace("interfaces.toml", "SPEC.toml"));
        if text(&spec, "kind") != "feature" || !copy.path.join(&newest).exists() {
            continue;
        }
        let catalog = copy.toml(&newest);
        if catalog.contains_key("fitness") {
            let own = ids(&catalog, "fitness").into_iter();
            all.extend(own.filter(|id| !pending.contains(id)));
        }
    }
    all.extend(pending);
    all
}

/// `WSC-025`, `CRC-020`, `UPI-035`, J1.1, J3.1, J6.4: all functions run in their order; the pending
/// ones that a frozen contract defines are no longer skipped; one that the tool does not know yet is
/// skipped with its roadmap item.
#[test]
fn wsc025_crc020_upi035_the_functions_run_in_their_order() {
    let copy = Copy::new("checks-order");
    copy.write(
        "docs/specs/x-demo/v1/SPEC.toml",
        "slug = \"x-demo\"\nkind = \"feature\"\nversion = 1\nstatus = \"frozen\"\n\
         roadmap = [\"F-990\", \"F-991\"]\n",
    );
    copy.write(
        "docs/specs/x-demo/v1/interfaces.toml",
        "catalog_version = 1\n\n[[fitness]]\nid = \"x-demo\"\nrule = \"a demo\"\n",
    );
    // Cargo refuses this manifest at once, so that the function that builds every feature fails
    // early; the order does not depend on it.
    let mut manifest = copy.toml("Cargo.toml");
    manifest["package"]["edition"] = "1999".into();
    copy.write("Cargo.toml", &manifest.to_string());

    let ran = copy.fitness(&[]);
    let lines = ran.out.lines().filter(|line| !line.starts_with(' '));
    let mut found: Vec<String> = Vec::new();
    for line in lines.filter(|line| !line.starts_with("check: ")) {
        let (_, rest) = line.split_once(' ').unwrap();
        found.push(rest.split(':').next().unwrap().to_owned());
    }
    assert_eq!(found, order(&copy), "{}", ran.out);
    assert!(ran.has("skip x-demo: F-990"), "{}", ran.out);
    for id in [
        "compatibility-record",
        "token-contract-complete",
        "capability-matrix-paths",
    ] {
        assert!(!ran.out.contains(&format!("skip {id}")), "{id}");
    }
    let count = |begin: &str| {
        ran.out
            .lines()
            .filter(|line| line.starts_with(begin))
            .count()
    };
    let summary = format!(
        "check: {} passed, {} failed, {} skipped",
        count("ok "),
        count("FAIL "),
        count("skip ")
    );
    assert_eq!(ran.out.lines().last(), Some(summary.as_str()));
    assert_eq!(ran.code, 1);

    // The name of the demo is known, and a list of names keeps the order of the catalog.
    let ran = copy.fitness(&["x-demo"]);
    assert_eq!(ran.code, 0);
    assert_eq!(
        ran.out,
        "skip x-demo: F-990\ncheck: 0 passed, 0 failed, 1 skipped\n"
    );
}

/// `CRC-020`, J3.1: the record is checked after the settings and before the contract of the tokens.
#[test]
fn crc020_the_record_is_checked_at_its_place() {
    let copy = Copy::new("checks-place");
    let ran = copy.fitness(&[
        "build-settings",
        "compatibility-record",
        "token-contract-complete",
    ]);
    let lines: Vec<&str> = ran.out.lines().collect();
    assert_eq!(
        lines,
        [
            "ok build-settings",
            "ok compatibility-record",
            "ok token-contract-complete",
            "check: 3 passed, 0 failed, 0 skipped"
        ]
    );
    assert_eq!(ran.code, 0);
}
