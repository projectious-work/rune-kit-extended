//! Contract tests of the checks that `token-contract-and-stories@v3`, `design-layer@v5`, `color-themes@v2` and
//! `projectious-theme@v2` ask for, written from the contracts alone (`SDD-035`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::disallowed_methods)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The repository: the folder above the package `xtask`.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

/// Copies the files of a folder for which `takes` is true.
fn copy(from: &Path, to: &Path, takes: fn(&str) -> bool) {
    for entry in fs::read_dir(from).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap().to_owned();
        if path.is_dir() {
            copy(&path, &to.join(&name), takes);
        } else if takes(&name) {
            fs::create_dir_all(to).unwrap();
            fs::copy(&path, to.join(&name)).unwrap();
        }
    }
}

/// A copy of what the two checks read, in a folder of its own below `target/`.
fn copied(name: &str) -> PathBuf {
    let (root, to) = (root(), root().join("target/contract-design").join(name));
    let _ = fs::remove_dir_all(&to);
    copy(&root.join("docs/specs"), &to.join("docs/specs"), |n| {
        n.ends_with(".toml")
    });
    copy(&root.join("src"), &to.join("src"), |n| n.ends_with(".rs"));
    copy(
        &root.join("examples/gallery"),
        &to.join("examples/gallery"),
        |n| n.ends_with(".rs"),
    );
    for file in ["Cargo.toml", "docs/token-contract.md"] {
        fs::copy(root.join(file), to.join(file)).unwrap();
    }
    to
}

/// Runs one check on a copy: whether it passed, and what it wrote.
fn fitness(copy: &Path, id: &str) -> (bool, String) {
    let run = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["fitness", "--root"])
        .arg(copy)
        .arg(id)
        .output()
        .unwrap();
    let words = String::from_utf8_lossy(&run.stdout).into_owned();
    (run.status.success(), words)
}

/// Changes the contract document of a copy.
fn edit_document(copy: &Path, change: impl Fn(&str) -> String) {
    let path = copy.join("docs/token-contract.md");
    let changed = change(&fs::read_to_string(&path).unwrap());
    fs::write(path, changed).unwrap();
}

/// Finds the file below `view/tokens` that has the group, and puts a line first into it.
fn add_field(copy: &Path, line: &str) {
    let mut files = vec![copy.join("src/view/tokens.rs")];
    let mut folders = vec![copy.join("src/view/tokens")];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).into_iter().flatten() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path)
            } else {
                files.push(path)
            }
        }
    }
    let head = "pub struct GridTokens {";
    for file in files.iter().filter(|f| f.is_file()) {
        let text = fs::read_to_string(file).unwrap();
        if text.contains(head) {
            fs::write(file, text.replacen(head, &format!("{head}\n    {line}"), 1)).unwrap();
            return;
        }
    }
    panic!("no file has the group");
}

/// The document with the row of `focus` in the section of `GridTokens` changed.
fn with_row(text: &str, change: impl Fn(&str) -> String) -> String {
    let mut inside = false;
    let mut out = String::new();
    for line in text.lines() {
        if line.starts_with("## ") {
            inside = line.trim_end() == "## GridTokens";
        }
        if inside && line.starts_with("| `focus` |") {
            out.push_str(&change(line));
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

const TOKENS: &str = "token-contract-complete";

/// `TCS-012`, J4: a copy without a change passes, and so does one with a private field (step 6).
#[test]
fn tcs012_a_complete_document_passes() {
    let copy = copied("complete");
    let (passes, words) = fitness(&copy, TOKENS);
    assert!(passes, "{words}");
    add_field(&copy, "/// Not a part of the contract.\n    blink: f32,");
    let (passes, words) = fitness(&copy, TOKENS);
    assert!(passes, "{words}");
}

/// `TCS-012`, J4.1, J4.2: a field without a row.
#[test]
fn tcs012_a_field_without_a_row_is_named() {
    let copy = copied("field");
    add_field(&copy, "/// A color.\n    pub blink: Color,");
    let (passes, words) = fitness(&copy, TOKENS);
    let message = "token-contract-complete: docs/token-contract.md: GridTokens.blink has no row";
    assert!(!passes && words.contains(message), "{words}");

    let copy = copied("row");
    edit_document(&copy, |text| with_row(text, |_| String::new()));
    let (passes, words) = fitness(&copy, TOKENS);
    let message = "token-contract-complete: docs/token-contract.md: GridTokens.focus has no row";
    assert!(!passes && words.contains(message), "{words}");
}

/// The line, from 1, of the first row that begins with this field below the section of `GridTokens`.
fn line_of(copy: &Path, field: &str, skip: usize) -> usize {
    let text = fs::read_to_string(copy.join("docs/token-contract.md")).unwrap();
    let start = text
        .lines()
        .position(|l| l.trim_end() == "## GridTokens")
        .unwrap();
    let row = format!("| `{field}` |");
    let all = text.lines().enumerate().skip(start);
    all.filter(|(_, l)| l.starts_with(&row))
        .nth(skip)
        .unwrap()
        .0
        + 1
}

/// `TCS-012`, J4.3, J4.4: a row without a field, a second row, and an empty cell, each with its line.
#[test]
fn tcs012_wrong_rows_are_named_with_their_line() {
    let at = |line: usize, what: &str| {
        format!("token-contract-complete: docs/token-contract.md:{line}: GridTokens.{what}")
    };
    let copy = copied("more");
    edit_document(&copy, |text| {
        with_row(text, |row| {
            format!("{row}\n{}\n", row.replacen("focus", "blink", 1))
        })
    });
    let (passes, words) = fitness(&copy, TOKENS);
    let message = at(line_of(&copy, "blink", 0), "blink is no public field");
    assert!(!passes && words.contains(&message), "{message}\n{words}");

    let copy = copied("twice");
    edit_document(&copy, |text| {
        with_row(text, |row| format!("{row}\n{row}\n"))
    });
    let (passes, words) = fitness(&copy, TOKENS);
    let message = at(line_of(&copy, "focus", 1), "focus has a second row");
    assert!(!passes && words.contains(&message), "{message}\n{words}");

    let copy = copied("empty");
    edit_document(&copy, |text| {
        with_row(text, |row| {
            let mut cells: Vec<&str> = row.split('|').collect();
            cells[2] = " ";
            format!("{}\n", cells.join("|"))
        })
    });
    let (passes, words) = fitness(&copy, TOKENS);
    let message = at(line_of(&copy, "focus", 0), "focus has an empty cell");
    assert!(!passes && words.contains(&message), "{message}\n{words}");
}

/// `TCS-012`, J4.5: a section that is missing.
#[test]
fn tcs012_a_missing_section_is_named() {
    let copy = copied("section");
    edit_document(&copy, |text| text.replacen("\n## GridTokens\n", "\n", 1));
    let (passes, words) = fitness(&copy, TOKENS);
    let message =
        "token-contract-complete: docs/token-contract.md: the section ## GridTokens is missing";
    assert!(!passes && words.contains(message), "{words}");
}

/// `DSL-013`, J5.2: a field of the layer without a row fails as well.
#[test]
fn dsl013_a_field_of_the_layer_needs_a_row() {
    let copy = copied("layer");
    let path = copy.join("src/view/tokens/design.rs");
    let text = fs::read_to_string(&path).unwrap();
    let head = "pub struct Space {";
    assert!(text.contains(head));
    let changed = text.replacen(
        head,
        &format!("{head}\n    /// More.\n    pub blink: f32,"),
        1,
    );
    fs::write(&path, changed).unwrap();
    let (passes, words) = fitness(&copy, TOKENS);
    assert!(
        !passes && words.contains("Space.blink has no row"),
        "{words}"
    );
}

const SIZES: &str = "no-literal-size";

/// Puts a file with this body below a folder of a copy and runs the check.
fn with_file(copy: &Path, path: &str, body: &str) -> (bool, String) {
    let file = copy.join(path);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, format!("//! A view.\n{body}\n")).unwrap();
    let found = fitness(copy, SIZES);
    fs::remove_file(file).unwrap();
    found
}

/// `DSL-011`, J5.1: a number in a size argument is named with its file and line, in a view and on a page of the gallery.
#[test]
fn dsl011_a_literal_size_is_named() {
    let copy = copied("sizes");
    let (passes, words) = fitness(&copy, SIZES);
    assert!(passes, "{words}");
    for (path, body, call) in [
        (
            "src/view/grid/zz_new.rs",
            "fn a(e: El) -> El {\n    e.gap(7.0)\n}",
            ".gap(7.0)",
        ),
        (
            "src/view/grid/zz_new.rs",
            "fn a(e: El) -> El {\n    e.radius(3.0)\n}",
            ".radius(3.0)",
        ),
        (
            "src/view/zz_new.rs",
            "fn a(e: El) -> El {\n    e.font_size(11.0)\n}",
            ".font_size(11.0)",
        ),
        (
            "examples/gallery/zz_new.rs",
            "fn a(e: El) -> El {\n    e.padding(7.0)\n}",
            ".padding(7.0)",
        ),
    ] {
        let (passes, words) = with_file(&copy, path, body);
        // The call stands on the third line of the file.
        let message = format!("no-literal-size: {path}:3: {call}");
        assert!(!passes && words.contains(&message), "{message}\n{words}");
    }
    let hidden = "const WIDE: f32 = 7.0;\nfn a(e: El) -> El { e.gap(WIDE) }";
    let (passes, words) = with_file(&copy, "src/view/grid/zz_new.rs", hidden);
    assert!(!passes, "a constant of f32: {words}");
    for body in [
        "const WIDE: [f32; 2] = [7.0, 9.0];\nfn a(e: El) -> El { e.radii(WIDE) }",
        "fn a() -> Duration { Duration::from_millis(200) }",
        "fn a(t: Spring) -> Spring { t.tween(0.2) }",
        "fn a(e: El, c: Color) -> El { e.border(2.0, c) }",
        "fn a(e: El, c: Color) -> El { e.outline(2.0, 1.0, c) }",
    ] {
        let (passes, words) = with_file(&copy, "src/view/grid/zz_new.rs", body);
        assert!(!passes, "{body}: {words}");
    }
}

/// `DSL-011`: what the rule leaves out is no violation.
#[test]
fn dsl011_other_numbers_are_allowed() {
    let copy = copied("allowed");
    for (path, body) in [
        (
            "src/view/grid/zz_new.rs",
            "fn a(e: El) -> El { e.gap(0.0).gap(0) }",
        ),
        (
            "src/view/grid/zz_new.rs",
            "fn a(e: El, s: f32) -> El { e.gap(s).at(7.0) }",
        ),
        (
            "src/view/grid/zz_new.rs",
            "#[cfg(test)]\nmod tests {\n    fn a(e: El) -> El { e.gap(7.0) }\n}",
        ),
        (
            "src/view/tokens/zz_new.rs",
            "fn a(e: El) -> El { e.gap(7.0) }",
        ),
        (
            "examples/gallery/zz_new.rs",
            "fn a(e: El) -> El { e.radius(7.0) }",
        ),
    ] {
        let (passes, words) = with_file(&copy, path, body);
        assert!(passes, "{path}: {body}\n{words}");
    }
}

fn manifest() -> toml::Table {
    fs::read_to_string(root().join("Cargo.toml"))
        .unwrap()
        .parse()
        .unwrap()
}

/// `CTH-001`, J1.1: the feature `themes` adds no dependency and enables no other feature.
#[test]
fn cth001_the_feature_themes_brings_nothing_else() {
    let manifest = manifest();
    let themes = manifest["features"]["themes"]
        .as_array()
        .expect("the feature");
    assert!(themes.is_empty(), "{themes:?}");
}

/// `PTH-002`, `PTH-003`, J1.1, J1.4: only the feature brings the theme, and there is one of each package.
#[test]
fn pth002_only_the_feature_brings_the_theme() {
    let name = "rune-theme-projectious";
    let manifest = manifest();
    let theme = &manifest["dependencies"][name];
    assert_eq!(
        theme.get("optional").and_then(toml::Value::as_bool),
        Some(true)
    );
    for (feature, brings) in manifest["features"].as_table().unwrap() {
        let brings = brings
            .as_array()
            .unwrap()
            .iter()
            .filter_map(toml::Value::as_str);
        let named = brings.into_iter().any(|b| b.contains(name));
        assert_eq!(named, feature == "theme-projectious", "{feature}");
    }
    let lock: toml::Table = fs::read_to_string(root().join("Cargo.lock"))
        .unwrap()
        .parse()
        .unwrap();
    for package in ["rune", "rune-kit", "rune-kit-extended", name] {
        let all = lock["package"].as_array().unwrap().iter();
        let count = all.filter(|p| p["name"].as_str() == Some(package)).count();
        assert_eq!(count, 1, "{package}");
    }
}
