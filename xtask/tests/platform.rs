//! `cargo xtask platform` (`platform-build-trial@v1`) with a recording stand-in for Cargo and a
//! `rustc` that answers for a fixed machine, so that nothing is built.

#![cfg(unix)]
#![expect(
    clippy::expect_used,
    reason = "test helpers stop the test with a message when its setup fails"
)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const TARGETS: [&str; 8] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "aarch64-apple-darwin",
    "x86_64-apple-darwin",
    "x86_64-pc-windows-msvc",
    "wasm32-unknown-unknown",
    "aarch64-apple-ios",
    "aarch64-linux-android",
];

fn script(path: &Path, body: &str) {
    fs::write(path, format!("#!/bin/sh\n{body}\n")).expect("can write a script");
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("can set the mode");
}

/// A folder with `rustc` and `cargo`. `without_std` has no standard library, and the Cargo command
/// `fail` (a shell pattern without spaces) fails.
fn machine(name: &str, without_std: &str, fail: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives in the repository root")
        .join("target/acceptance-tmp")
        .join(format!("platform-{name}"));
    if dir.exists() {
        fs::remove_dir_all(&dir).expect("can remove an earlier folder");
    }
    for d in ["std", "none"] {
        fs::create_dir_all(dir.join(d)).expect("can create a folder");
    }
    fs::write(dir.join("std/libcore-0.rlib"), "").expect("can write");
    let d = dir.display();
    script(
        &dir.join("rustc"),
        &format!(
            "if [ \"$1\" = -vV ]; then echo 'host: aarch64-unknown-linux-gnu'\n\
             elif [ \"$4\" = '{without_std}' ]; then echo '{d}/none'\n\
             else echo '{d}/std'; fi"
        ),
    );
    script(
        &dir.join("cargo"),
        &format!(
            "echo \"$* PROBE=$PROBE\" >>'{d}/calls'\necho from-cargo\n\
             case \"$*\" in {fail}) exit 1;; esac"
        ),
    );
    dir
}

fn platform(dir: &Path, args: &[&str]) -> Output {
    let path = std::env::var("PATH").unwrap_or_default();
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("platform")
        .args(args)
        .env("CARGO", dir.join("cargo"))
        .env("PATH", format!("{}:{path}", dir.display()))
        .env("PROBE", "kept")
        .output()
        .expect("the xtask binary starts")
}

/// The result lines with the times left out.
fn lines(out: &Output) -> Vec<String> {
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| l.split(" (").next().unwrap_or(l).to_string())
        .collect()
}

#[test]
fn every_target_has_three_result_lines_and_cargo_output_is_on_stderr() {
    let dir = machine("all", "-", "-");
    let out = platform(&dir, &[]);
    assert_eq!(out.status.code(), Some(0));
    let lines = lines(&out);
    assert_eq!(lines.len(), 25, "{lines:?}");
    for (i, target) in TARGETS.iter().enumerate() {
        for (j, step) in ["check", "build", "headless"].iter().enumerate() {
            let line = &lines[i * 3 + j];
            assert!(line.contains(&format!(" {target} {step}")), "{line}");
        }
    }
    assert_eq!(lines[24], "platform: 12 passed, 0 failed, 12 skipped");
    assert_eq!(
        lines[0..3],
        [
            "ok x86_64-unknown-linux-gnu check",
            "ok x86_64-unknown-linux-gnu build",
            "skip x86_64-unknown-linux-gnu headless: this host cannot run x86_64-unknown-linux-gnu",
        ]
    );
    assert!(String::from_utf8_lossy(&out.stderr).contains("from-cargo"));
    let calls = fs::read_to_string(dir.join("calls")).expect("cargo was started");
    assert_eq!(calls.lines().count(), 12);
    assert_eq!(
        calls.lines().next(),
        Some(
            "check --lib --package rune-kit-extended --all-features --target \
             x86_64-unknown-linux-gnu --locked PROBE=kept"
        )
    );
    assert!(calls.contains("test --lib --tests --package"), "{calls}");
}

#[test]
fn a_failed_step_skips_the_later_ones_of_its_target_only() {
    let dir = machine("fail", "-", "check*wasm32*");
    let out = platform(&dir, &[]);
    assert_eq!(out.status.code(), Some(1));
    let lines = lines(&out);
    assert_eq!(
        lines[15..18],
        [
            "FAIL wasm32-unknown-unknown check",
            "skip wasm32-unknown-unknown build: after failed check",
            "skip wasm32-unknown-unknown headless: after failed check",
        ]
    );
    assert_eq!(lines[24], "platform: 10 passed, 1 failed, 13 skipped");
}

#[test]
fn a_missing_standard_library_skips_all_steps() {
    let target = "x86_64-pc-windows-msvc";
    let out = platform(&machine("no-std", target, "-"), &[]);
    assert_eq!(out.status.code(), Some(0));
    let reason = format!("no standard library for {target}");
    assert_eq!(
        lines(&out).iter().filter(|l| l.ends_with(&reason)).count(),
        3
    );
}

#[test]
fn an_argument_is_a_usage_error_and_runs_nothing() {
    let dir = machine("args", "-", "-");
    let out = platform(&dir, &["--plan"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    let err = String::from_utf8_lossy(&out.stderr);
    let mut lines = err.lines();
    assert_eq!(lines.next(), Some("xtask: platform takes no arguments"));
    assert!(
        lines.next().is_some_and(|l| l.starts_with("usage:")),
        "{err}"
    );
    assert!(!dir.join("calls").exists());
}
