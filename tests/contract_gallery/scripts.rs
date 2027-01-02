//! `gallery-application@v7`, `mobile-gallery@v1`: the example in Cargo, its options, the scripts and the guide.
#![allow(clippy::disallowed_methods)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use crate::app::Gallery;
use crate::common::{WINDOW, get, window};

pub fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

pub fn read(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// An empty folder of this test below `target/`.
pub fn folder(name: &str) -> PathBuf {
    let path = root().join("target/contract_gallery").join(name);
    if path.exists() {
        std::fs::remove_dir_all(&path).unwrap();
    }
    std::fs::create_dir_all(&path).unwrap();
    path
}

/// Both outputs of a program.
pub fn words(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

fn bash(script: &str, arguments: &[&str]) -> Command {
    let mut command = Command::new("bash");
    command
        .arg(root().join("scripts").join(script))
        .args(arguments)
        .current_dir(root());
    command
}

/// `GAL-001`: the gallery is the Cargo example of the contract and needs every feature of the catalog.
#[test]
fn gal001_the_example_needs_every_feature() {
    let manifest = read("Cargo.toml");
    let example = manifest
        .split("[[example]]")
        .skip(1)
        .map(|e| e.split("\n[").next().unwrap());
    let example = example
        .into_iter()
        .find(|e| e.contains("name = \"gallery\""))
        .expect("no example gallery");
    assert!(example.contains("path = \"examples/gallery/main.rs\""));
    let catalog = read("docs/specs/rune-kit-extended-architecture/v8/interfaces.toml");
    let entries = catalog
        .split("[[feature]]")
        .skip(1)
        .map(|f| f.split("\n[").next().unwrap());
    let names = entries.filter_map(|f| {
        let line = f.lines().find(|l| l.starts_with("name"))?;
        line.split('"').nth(1)
    });
    let missing: Vec<&str> = names
        .filter(|n| !example.contains(&format!("\"{n}\"")))
        .collect();
    assert!(
        missing.is_empty(),
        "the example can be built without {missing:?}"
    );
}

/// The gallery as a program. `cargo test --test ...` does not build the examples, so it is built here; after
/// a full `cargo test` nothing is left to do.
fn program() -> PathBuf {
    let own = std::env::current_exe().unwrap();
    let profile = own
        .parent()
        .and_then(Path::parent)
        .expect("no folder of the profile");
    let target = profile.parent().unwrap();
    let mut build = Command::new(env!("CARGO"));
    build.args([
        "build",
        "--example",
        "gallery",
        "--all-features",
        "--locked",
        "--offline",
        "--quiet",
    ]);
    build.arg("--target-dir").arg(target).current_dir(root());
    if profile.file_name().is_some_and(|n| n == "release") {
        build.arg("--release");
    }
    let out = build.output().unwrap();
    assert!(
        out.status.success(),
        "the gallery does not build: {}",
        words(&out)
    );
    profile
        .join("examples")
        .join(format!("gallery{}", std::env::consts::EXE_SUFFIX))
}

/// `GAL-031`, `GAL-036`, `GAL-041`, J4.5: a wrong option or value is a usage error with exit 2; an existing
/// file is not changed and ends the gallery with exit 1. None of these opens a window.
#[test]
fn gal031_wrong_options_are_usage_errors() {
    let place = folder("options");
    let file = place.join("new.jsonl").display().to_string();
    let long = "x".repeat(201);
    let gallery = program();
    let cases: [&[&str]; 6] = [
        &["--standard-test"],
        &["--host", "A Mac"],
        &["--record"],
        &["--record", &file, "--unknown"],
        &["--record", &file, "--host", &long],
        &["--record", &file, "--host"],
    ];
    for arguments in cases {
        let out = Command::new(&gallery).args(arguments).output().unwrap();
        let usage = String::from_utf8_lossy(&out.stderr).into_owned();
        assert_eq!(out.status.code(), Some(2), "{arguments:?}: {usage}");
        for option in ["--record", "--standard-test", "--host"] {
            assert!(
                usage.contains(option),
                "the usage does not name {option}: {usage}"
            );
        }
        assert!(
            usage.contains("as given"),
            "nothing says that the text of --host is written as given"
        );
    }
    assert!(!Path::new(&file).exists(), "a usage error leaves a file");

    std::fs::write(&file, "mine\n").unwrap();
    let out = Command::new(&gallery)
        .args(["--record", &file])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "{}", words(&out));
    assert!(!out.stderr.is_empty(), "no reason is printed");
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        "mine\n",
        "the file was overwritten"
    );
}

/// `GAL-018`, J2.1: without a command the script prints its usage with each command and exits with 2.
#[test]
fn gal018_the_mac_script_shows_its_usage() {
    let out = bash("build-macos.sh", &[]).output().unwrap();
    let text = words(&out);
    assert_eq!(out.status.code(), Some(2), "{text}");
    for command in ["check", "web", "gallery", "record", "trial"] {
        assert!(
            text.contains(command),
            "the usage does not name {command}: {text}"
        );
    }
}

/// `GAL-019`, J2.5: in the container each command says to use the Mac, in the form of `macos.output`, and
/// exits with 1.
#[cfg(target_os = "linux")]
#[test]
fn gal019_the_mac_script_refuses_to_run_in_the_container() {
    for command in ["check", "web", "gallery", "record", "trial"] {
        let out = bash("build-macos.sh", &[command]).output().unwrap();
        let text = words(&out);
        assert_eq!(out.status.code(), Some(1), "{command}: {text}");
        let lines: Vec<&str> = text.lines().collect();
        let at = lines
            .iter()
            .position(|l| *l == "  MISSING  macOS")
            .unwrap_or_else(|| panic!("{command}: {text}"));
        let fix = "Fix: Run this script on the Mac, in Terminal, not in the container.";
        assert!(
            lines.get(at + 1).is_some_and(|l| l.trim() == fix),
            "{command}: {text}"
        );
    }
}

/// `GAL-028`, J1.1: with another version of `wasm-bindgen` the web build stops, names the tool and the
/// command that installs the version of `Cargo.lock`.
#[cfg(unix)]
#[test]
fn gal028_another_version_of_a_tool_stops_the_build() {
    use std::os::unix::fs::PermissionsExt;
    let lock = read("Cargo.lock");
    let package = lock
        .split("[[package]]")
        .find(|p| p.contains("name = \"wasm-bindgen\"\n"))
        .unwrap();
    let version = package
        .lines()
        .find_map(|l| l.strip_prefix("version = "))
        .unwrap()
        .trim_matches('"');
    let place = folder("wrong-tool");
    let tool = place.join("wasm-bindgen");
    std::fs::write(&tool, "#!/bin/sh\necho 'wasm-bindgen 0.0.1'\n").unwrap();
    std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("{}:{}", place.display(), std::env::var("PATH").unwrap());
    let out = bash("build-web.sh", &[])
        .env("PATH", path)
        .output()
        .unwrap();
    let text = words(&out);
    assert_eq!(out.status.code(), Some(1), "{text}");
    assert!(
        text.contains("wasm-bindgen") && text.contains(version) && text.contains("install"),
        "{text}"
    );
}

/// `GAL-024`: Git ignores what the scripts write.
#[test]
fn gal024_git_ignores_what_the_scripts_write() {
    for path in [
        "target/gallery/web/index.html",
        "target/gallery/recordings/a.jsonl",
        "target/macos/release/a",
    ] {
        let out = Command::new("git")
            .args(["check-ignore", "-q", path])
            .current_dir(root())
            .output()
            .unwrap();
        assert!(out.status.success(), "{path} is not ignored");
    }
}

/// `GAL-023`, J3.4: the guide names both ways to open the gallery and to record, each in five steps at most.
#[test]
fn gal023_the_guide_has_five_steps_at_most() {
    let guide = read("docs/gallery.md");
    for words in [
        "scripts/build-web.sh",
        "scripts/build-macos.sh",
        "record",
        "browser",
        "agent",
    ] {
        assert!(guide.contains(words), "the guide does not name {words}");
    }
    let mut lists = 0;
    for line in guide.lines() {
        let number: String = line
            .trim_start()
            .chars()
            .take_while(char::is_ascii_digit)
            .collect();
        if !number.is_empty() && line.trim_start()[number.len()..].starts_with(". ") {
            lists += usize::from(number == "1");
            assert!(
                number.parse::<u32>().unwrap() <= 5,
                "more than five steps: {line}"
            );
        }
    }
    assert!(
        lists >= 3,
        "opening in the browser, on the Mac, and recording: {lists} lists of steps"
    );
}

/// `GAL-010`: the margin of a page is a step of the design layer that the `Kit` carries: with `space.s6`
/// eight points wider, the page begins eight points farther right.
#[test]
fn gal010_the_margin_comes_from_the_layer() {
    use rune_kit_extended::rune_kit::Kit;
    use rune_kit_extended::view::tokens::Design;
    fn wide(dark: bool) -> Kit {
        let kit = Design::look(Kit::neutral(dark));
        let mut design = kit.ext::<Design>().into_owned();
        design.space.s6 += 8.0;
        design.apply(kit)
    }
    let mut lefts = Vec::new();
    for other in [false, true] {
        let mut gallery = Gallery::new();
        if other {
            gallery.set_kit(wide);
        }
        gallery.open_address("#forms");
        lefts.push(get(&window(gallery, WINDOW), "page-title").rect[0]);
    }
    assert!((lefts[1] - lefts[0] - 8.0).abs() < 0.5, "{lefts:?}");
}

/// `MOG-022`, J2.2: without the tools both scripts name what is missing and how to install it.
#[cfg(target_os = "linux")]
#[test]
fn mog022_the_scripts_name_what_is_missing() {
    let home = folder("no-tools").display().to_string();
    for (script, argument) in [("build-android.sh", "check"), ("build-ios.sh", "simulator")] {
        let mut command = bash(script, &[argument]);
        command
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", &home);
        let out = command.output().unwrap();
        let text = words(&out);
        assert!(!out.status.success(), "{script} passes without its tools");
        assert!(
            text.contains("MISSING") || text.to_lowercase().contains("install"),
            "{script}: {text}"
        );
    }
    assert_eq!(
        std::fs::read_dir(&home).unwrap().count(),
        0,
        "something was installed"
    );
}
