//! Acceptance tests of the bundled linker, written from the specification `workspace-and-checks@v1`
//! only: journey J4 steps 1 and 2 (`WSC-010`).
//!
//! Each test builds the `xtask` binary with the repository's `.cargo/config.toml` into its own target
//! directory under `target/acceptance-tmp/`, and reads the `.comment` section of the ELF binary. They
//! run only on Linux and are ignored by default, because they build a binary.

#![expect(
    clippy::expect_used,
    reason = "test helpers stop the test with a message when its setup fails"
)]
#![cfg(target_os = "linux")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the xtask package lives in a directory of the repository root")
        .to_path_buf()
}

fn scratch(test_name: &str) -> PathBuf {
    let dir = repo_root()
        .join("target")
        .join("acceptance-tmp")
        .join(test_name);
    if dir.exists() {
        fs::remove_dir_all(&dir).expect("can remove an earlier scratch directory");
    }
    fs::create_dir_all(&dir).expect("can create the scratch directory");
    dir
}

fn cargo() -> String {
    std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string())
}

fn is_executable_file(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    fs::metadata(path).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

/// The `PATH` without every directory that holds an `ld.lld`. Panics when that also removes `cc`,
/// because then the precondition of J4 step 1 cannot be set up on this machine.
fn path_without_ld_lld() -> String {
    let path = std::env::var_os("PATH").expect("PATH is set");
    let kept: Vec<PathBuf> = std::env::split_paths(&path)
        .filter(|dir| !is_executable_file(&dir.join("ld.lld")))
        .collect();
    assert!(
        kept.iter().any(|dir| is_executable_file(&dir.join("cc"))),
        "precondition: expected `cc` on a PATH without `ld.lld`; this machine has both in one directory"
    );
    std::env::join_paths(kept)
        .expect("the PATH entries join")
        .into_string()
        .expect("PATH is UTF-8")
}

/// Builds the xtask binary into `target_dir` with the given `PATH` and returns the binary's path.
fn build_xtask(target_dir: &Path, path: &str) -> PathBuf {
    let out = Command::new(cargo())
        .args(["build", "-p", "xtask", "--target-dir"])
        .arg(target_dir)
        .env("PATH", path)
        .current_dir(repo_root())
        .output()
        .expect("cargo starts");
    assert!(
        out.status.success(),
        "expected cargo build to succeed; stderr:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let binary = target_dir.join("debug").join("xtask");
    assert!(binary.is_file(), "expected the binary {}", binary.display());
    binary
}

fn u16_at(b: &[u8], at: usize) -> usize {
    usize::from(u16::from_le_bytes([b[at], b[at + 1]]))
}

fn u32_at(b: &[u8], at: usize) -> usize {
    let v = u32::from_le_bytes(b[at..at + 4].try_into().expect("four bytes"));
    usize::try_from(v).expect("fits usize")
}

fn u64_at(b: &[u8], at: usize) -> usize {
    let v = u64::from_le_bytes(b[at..at + 8].try_into().expect("eight bytes"));
    usize::try_from(v).expect("fits usize")
}

/// Returns the contents of the `.comment` section of a 64-bit little-endian ELF file.
fn elf_comment(bytes: &[u8]) -> Vec<u8> {
    assert!(
        bytes.len() >= 64 && bytes[..4] == *b"\x7fELF" && bytes[4] == 2 && bytes[5] == 1,
        "expected a 64-bit little-endian ELF binary"
    );
    let shoff = u64_at(bytes, 0x28);
    let shentsize = u16_at(bytes, 0x3a);
    let shnum = u16_at(bytes, 0x3c);
    let shstrndx = u16_at(bytes, 0x3e);
    let header = |i: usize| shoff + i * shentsize;
    let names = u64_at(bytes, header(shstrndx) + 0x18);
    for i in 0..shnum {
        let h = header(i);
        let name_at = names + u32_at(bytes, h);
        let end = bytes[name_at..]
            .iter()
            .position(|b| *b == 0)
            .map_or(bytes.len(), |p| name_at + p);
        if &bytes[name_at..end] == b".comment" {
            let offset = u64_at(bytes, h + 0x18);
            let size = u64_at(bytes, h + 0x20);
            return bytes[offset..offset + size].to_vec();
        }
    }
    panic!("expected a .comment section in the binary");
}

fn assert_linked_by_lld(binary: &Path) {
    let bytes = fs::read(binary).expect("can read the binary");
    let comment = String::from_utf8_lossy(&elf_comment(&bytes)).into_owned();
    assert!(
        comment.contains("LLD"),
        "expected the .comment section to name LLD, found {comment:?}"
    );
}

fn rustc_output(args: &[&str]) -> String {
    let out = Command::new("rustc")
        .args(args)
        .current_dir(repo_root())
        .output()
        .expect("rustc starts");
    assert!(out.status.success(), "expected rustc {args:?} to succeed");
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// WSC-010 (J4 step 1): on Linux without `ld.lld` on the `PATH`, `cargo build` succeeds and the
/// binary's `.comment` section names LLD (the lld of the Rust toolchain).
#[test]
#[ignore = "builds a binary; run with --ignored"]
fn build_without_ld_lld_on_path_links_with_lld() {
    let dir = scratch("build_without_ld_lld_on_path_links_with_lld");
    let binary = build_xtask(&dir.join("target"), &path_without_ld_lld());
    assert_linked_by_lld(&binary);
}

/// WSC-010 (J4 step 2): with an `ld.lld` on the `PATH`, that one is used, except on x86_64. The `ld.lld` here records
/// that it ran and then links with the toolchain's `rust-lld`.
#[test]
#[ignore = "builds a binary; run with --ignored"]
fn build_with_ld_lld_on_path_uses_it() {
    use std::os::unix::fs::PermissionsExt;
    let dir = scratch("build_with_ld_lld_on_path_uses_it");
    let sysroot = rustc_output(&["--print", "sysroot"]);
    let host = rustc_output(&["-vV"])
        .lines()
        .find_map(|l| l.strip_prefix("host: ").map(str::to_string))
        .expect("rustc -vV names the host");
    let rust_lld = Path::new(&sysroot)
        .join("lib/rustlib")
        .join(&host)
        .join("bin/rust-lld");
    assert!(
        rust_lld.is_file(),
        "expected the toolchain's rust-lld at {}",
        rust_lld.display()
    );

    let bin = dir.join("bin");
    fs::create_dir_all(&bin).expect("can create the bin directory");
    let log = dir.join("ld.lld.log");
    let fake = bin.join("ld.lld");
    fs::write(
        &fake,
        format!(
            "#!/bin/sh\necho \"$@\" >> '{}'\nexec '{}' -flavor gnu \"$@\"\n",
            log.display(),
            rust_lld.display()
        ),
    )
    .expect("can write the fake ld.lld");
    fs::set_permissions(&fake, fs::Permissions::from_mode(0o755))
        .expect("can make ld.lld executable");

    let path = format!("{}:{}", bin.display(), path_without_ld_lld());
    let binary = build_xtask(&dir.join("target"), &path);
    let calls = fs::read_to_string(&log).unwrap_or_default();
    // On x86_64, rustc itself puts the folder of the toolchain's lld first (WSC-010 of version 4).
    if cfg!(target_arch = "x86_64") {
        assert!(
            calls.trim().is_empty(),
            "expected the lld of the toolchain, not the one on the PATH"
        );
    } else {
        assert!(
            !calls.trim().is_empty(),
            "expected the ld.lld on the PATH to be started by the build"
        );
    }
    assert_linked_by_lld(&binary);
}
