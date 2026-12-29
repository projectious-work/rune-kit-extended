//! `cargo xtask platform` (`platform-build-trial@v1`): for every target of the architecture catalog,
//! check, build and test the crate with all features, as far as this machine can. Starts only
//! `cargo` and `rustc` and writes nothing itself (`PBT-027`).

mod plan;

use crate::catalog::{ARCHITECTURE, tables, text};
use crate::files;
use plan::{Host, STEPS, Step, skip_reason};
use std::path::Path;
use std::process::Command;
use std::time::Instant;

/// The targets of the catalog, in its order (`PBT-001`).
fn targets(root: &Path) -> Result<Vec<String>, String> {
    let catalog =
        files::read_toml(root, ARCHITECTURE).map_err(|e| format!("{ARCHITECTURE}: {e}"))?;
    tables(&catalog, "target", ARCHITECTURE)?
        .into_iter()
        .map(|t| text(t, "triple", &format!("{ARCHITECTURE}: [[target]]")))
        .collect()
}

/// What `rustc` says, run in the root so that the pinned toolchain answers; `None` when it fails.
fn rustc(root: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("rustc")
        .current_dir(root)
        .args(args)
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// The triple of this machine.
fn host(root: &Path) -> Result<Host, String> {
    let answer = rustc(root, &["-vV"]).ok_or("rustc -vV failed")?;
    let triple = answer
        .lines()
        .find_map(|l| l.strip_prefix("host: "))
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .ok_or("rustc -vV names no host")?;
    Ok(Host(triple.to_string()))
}

/// Whether the standard library of `target` is installed.
fn has_std(root: &Path, target: &str) -> bool {
    let Some(dir) = rustc(root, &["--print", "target-libdir", "--target", target]) else {
        return false;
    };
    let Ok(entries) = std::fs::read_dir(dir.trim()) else {
        return false;
    };
    entries
        .flatten()
        .any(|e| e.file_name().to_string_lossy().starts_with("libcore-"))
}

/// Runs the Cargo command of `step` with the trial's environment. Everything Cargo and its
/// children print goes to standard error.
fn run_step(root: &Path, step: &Step, target: &str) -> bool {
    let program = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let status = Command::new(program)
        .current_dir(root)
        .args(step.command)
        .args(["--package", "rune-kit-extended", "--all-features"])
        .args(["--target", target, "--locked"])
        .stdout(std::io::stderr())
        .status();
    status.map_or_else(
        |e| {
            eprintln!("xtask: cargo: {e}");
            false
        },
        |s| s.success(),
    )
}

/// Runs the trial and returns whether no step failed. An error is a setup error: no step ran.
pub fn run(root: &Path) -> Result<bool, String> {
    let targets = targets(root)?;
    let host = host(root)?;
    let (mut passed, mut failed, mut skipped) = (0, 0, 0);
    for target in &targets {
        let std_installed = has_std(root, target);
        let mut failed_step = None;
        for step in &STEPS {
            let name = step.name;
            if let Some(reason) = skip_reason(&host, target, name, std_installed, failed_step) {
                println!("skip {target} {name}: {reason}");
                skipped += 1;
                continue;
            }
            let start = Instant::now();
            let ok = run_step(root, step, target);
            let seconds = start.elapsed().as_secs_f64();
            if ok {
                println!("ok {target} {name} ({seconds:.1} s)");
                passed += 1;
            } else {
                println!("FAIL {target} {name} ({seconds:.1} s)");
                failed += 1;
                failed_step = Some(name);
            }
        }
    }
    println!("platform: {passed} passed, {failed} failed, {skipped} skipped");
    Ok(failed == 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn targets_come_from_the_catalog_in_its_order() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let found = targets(root).unwrap();
        assert_eq!(found.len(), 8);
        assert_eq!(found[0], "x86_64-unknown-linux-gnu");
        assert_eq!(found[5], "wasm32-unknown-unknown");
        assert_eq!(found[7], "aarch64-linux-android");

        let copy = root.join("target/unit-tmp/platform");
        let file = copy.join(ARCHITECTURE);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, "[[target]]\ntriple = \"a-b\"\n").unwrap();
        assert_eq!(targets(&copy).unwrap(), ["a-b"]);
        std::fs::write(&file, "[[").unwrap();
        assert!(targets(&copy).unwrap_err().contains(ARCHITECTURE));
    }
}
