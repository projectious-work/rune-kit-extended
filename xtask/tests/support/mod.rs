//! Helpers of the negative tests: copy the repository's inputs to `target/acceptance-tmp/<name>/`,
//! change the copy and run `xtask` on it. The real repository is never modified.

#![expect(
    clippy::expect_used,
    reason = "test helpers stop the test with a message when its setup fails"
)]
#![allow(dead_code, reason = "each test file uses its own part of the helpers")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const CATALOG: &str = "docs/specs/rune-kit-extended-architecture/v10/interfaces.toml";

const COPIED: [&str; 11] = [
    "Cargo.toml",
    "Cargo.lock",
    "rust-toolchain.toml",
    "clippy.toml",
    ".cargo",
    "crates",
    "src",
    "tests",
    "scripts",
    "docs/specs",
    "xtask",
];

pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives in the repository root")
        .to_path_buf()
}

pub fn copy_path(from: &Path, to: &Path) {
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

pub fn fresh_copy(name: &str) -> PathBuf {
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

pub struct Run {
    pub code: i32,
    pub stdout: Vec<String>,
    pub stderr: Vec<String>,
    pub text: String,
}

impl Run {
    pub fn violations(&self, id: &str) -> Vec<&String> {
        let prefix = format!("  {id}: ");
        self.stdout
            .iter()
            .filter(|l| l.starts_with(&prefix))
            .collect()
    }
}

pub fn xtask(args: &[&str]) -> Run {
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

/// The manifests of the companion packages of a copy.
pub fn companion_manifests(copy: &Path) -> Vec<PathBuf> {
    fs::read_dir(copy.join("crates"))
        .expect("the companion packages")
        .map(|entry| entry.expect("an entry").path().join("Cargo.toml"))
        .collect()
}

pub fn fitness_in(copy: &Path, ids: &[&str]) -> Run {
    let root = copy.to_str().expect("the copy path is UTF-8");
    let mut args = vec!["fitness", "--root", root];
    args.extend_from_slice(ids);
    xtask(&args)
}

/// The run of the one function `id` failed, and every line between `FAIL <id>` and the summary is
/// a single violation line of it (`WSC-018`).
pub fn assert_fails(run: &Run, id: &str) {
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

pub fn assert_fails_with(run: &Run, id: &str, prefix: &str) {
    assert_fails(run, id);
    let want = format!("  {id}: {prefix}");
    assert!(
        run.violations(id).iter().any(|l| l.starts_with(&want)),
        "expected a violation starting with {want:?}; output:\n{}",
        run.text
    );
}

pub fn assert_passes(run: &Run, id: &str) {
    assert_eq!(run.code, 0, "expected exit 0; output:\n{}", run.text);
    assert!(
        run.stdout.iter().any(|l| *l == format!("ok {id}")),
        "expected `ok {id}`; output:\n{}",
        run.text
    );
}

/// A setup error: `xtask: <reason>` on standard error, exit 1 (`output.setup_error`).
pub fn assert_setup_error(run: &Run, reason: &str) {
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

pub fn read(p: &Path) -> String {
    fs::read_to_string(p).expect("can read a file of the copy")
}

pub fn write(p: &Path, s: &str) {
    if let Some(d) = p.parent() {
        fs::create_dir_all(d).expect("can create a directory in the copy");
    }
    fs::write(p, s).expect("can write a file of the copy");
}

pub fn append(p: &Path, s: &str) -> usize {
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

pub fn replace_once(p: &Path, from: &str, to: &str) {
    let c = read(p);
    assert_eq!(
        c.matches(from).count(),
        1,
        "one {from:?} in {}",
        p.display()
    );
    write(p, &c.replacen(from, to, 1));
}
