//! Development checks of rune-kit-extended (`workspace-and-checks@v3`):
//!
//! - `cargo xtask check`: the fast gate, every step of `check_steps`;
//! - `cargo xtask fitness [--root <dir>] [<id>...]`: the fitness functions;
//! - `cargo xtask budget`: the build budget of `RKA-080`;
//! - `cargo xtask platform`: the platform build trial (`platform-build-trial@v1`).
//!
//! Arguments are parsed by hand: four commands and one option do not justify a dependency.

mod catalog;
mod extension;
mod files;
mod fitness;
mod manifest_lines;
mod message;
mod platform;
mod scan;

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::Instant;

/// `output.help`: one line per command with its purpose. A specification that adds a command adds
/// its line here.
const USAGE: &str =
    "usage: cargo xtask <check | fitness [--root <dir>] [<id>...] | budget | platform>
  check    the fast gate: format, lints, documentation, tests and the fitness functions
  fitness  the fitness functions, all or those named, of this repository or of --root
  budget   the cold-build and rebuild times against the build budget
  platform check, build and test for each supported target, as far as this machine can";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let root = workspace_root();
    if asks_for_help(&args) {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let mut checked = root.clone();
    let result = match args.first().map(String::as_str) {
        Some(cmd @ ("check" | "budget" | "platform")) if args.len() > 1 => {
            return usage(&format!("{cmd} takes no arguments"));
        }
        Some("check") => check(&root),
        Some("fitness") => match parse_fitness(&args[1..], &root) {
            Ok((dir, ids)) => {
                checked = dir;
                match catalog::load(&checked) {
                    Ok(c) => match unknown(&c, &ids) {
                        Some(e) => return usage(&e),
                        None => run_fitness(&checked, c, &ids, true).map(|t| t.failed == 0),
                    },
                    Err(e) => Err(e),
                }
            }
            Err(e) => return usage(&e),
        },
        Some("budget") => budget(&root),
        Some("platform") => platform::run(&root),
        Some(other) => return usage(&format!("unknown command {other}")),
        None => return usage("no command"),
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("xtask: {}", message::clean(&checked, &e));
            ExitCode::from(1)
        }
    }
}

fn usage(msg: &str) -> ExitCode {
    eprintln!("xtask: {msg}\n{USAGE}");
    ExitCode::from(2)
}

/// `-h` or `--help` alone, or `--help` after a command (`WSC-026`).
fn asks_for_help(args: &[String]) -> bool {
    match args.first().map(String::as_str) {
        Some("-h" | "--help") => true,
        Some("check" | "fitness" | "budget" | "platform") => args.iter().any(|a| a == "--help"),
        _ => false,
    }
}

/// The workspace root: the parent of this package's manifest directory.
fn workspace_root() -> PathBuf {
    let here = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    here.parent().map_or(here.clone(), Path::to_path_buf)
}

fn parse_fitness(args: &[String], default_root: &Path) -> Result<(PathBuf, Vec<String>), String> {
    let mut root = default_root.to_path_buf();
    let mut ids = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--root" {
            root = PathBuf::from(it.next().ok_or("--root needs a directory")?);
        } else if a.starts_with('-') {
            return Err(format!("unknown option {a}"));
        } else {
            ids.push(a.clone());
        }
    }
    Ok((root, ids))
}

/// The usage error for the first identity that no specification of the root defines.
fn unknown(catalog: &catalog::Catalog, ids: &[String]) -> Option<String> {
    let known = fitness::known(catalog);
    let bad = ids.iter().find(|i| !known.contains(&i.as_str()))?;
    Some(format!(
        "unknown fitness function {bad}; known: {}",
        known.join(", ")
    ))
}

/// Counts of one run, for the summary line.
#[derive(Default)]
struct Tally {
    passed: usize,
    failed: usize,
    skipped: usize,
}

fn run_fitness(
    root: &Path,
    catalog: catalog::Catalog,
    only: &[String],
    summary: bool,
) -> Result<Tally, String> {
    let ctx = fitness::Ctx {
        root: root.to_path_buf(),
        catalog,
    };
    let mut tally = Tally::default();
    for (id, action) in fitness::plan(&ctx.catalog) {
        if !only.is_empty() && !only.contains(&id) {
            continue;
        }
        let violations = match action {
            fitness::Action::Skip(item) => {
                println!("skip {id}: {item}");
                tally.skipped += 1;
                continue;
            }
            fitness::Action::Run(run) => match run(&ctx) {
                Ok(found) => found,
                Err(fitness::Failure::Check(e)) => vec![fitness::Violation::general(e)],
                Err(fitness::Failure::Setup(e)) => return Err(e),
            },
        };
        if violations.is_empty() {
            println!("ok {id}");
            tally.passed += 1;
            continue;
        }
        println!("FAIL {id}");
        for x in violations {
            let place = match (&x.path, x.line) {
                (Some(p), Some(l)) => format!("{p}:{l}: "),
                (Some(p), None) => format!("{p}: "),
                _ => String::new(),
            };
            println!("  {id}: {place}{}", message::clean(root, &x.message));
        }
        tally.failed += 1;
    }
    if summary {
        println!(
            "check: {} passed, {} failed, {} skipped",
            tally.passed, tally.failed, tally.skipped
        );
    }
    Ok(tally)
}

fn cargo() -> Command {
    Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
}

/// A step of `check_steps` run through Cargo: name, arguments and an environment variable.
type Step<'a> = (&'a str, &'a [&'a str], Option<(&'a str, &'a str)>);

/// The steps of `check_steps`, all of them even after a failure (`WSC-012`).
fn check(root: &Path) -> Result<bool, String> {
    let steps: [Step; 4] = [
        ("fmt", &["fmt", "--all", "--check"], None),
        (
            "clippy",
            &[
                "clippy",
                "--workspace",
                "--all-targets",
                "--all-features",
                "--",
                "-D",
                "warnings",
            ],
            None,
        ),
        (
            "doc",
            &["doc", "--no-deps", "--all-features"],
            Some(("RUSTDOCFLAGS", "-D warnings")),
        ),
        ("test", &["test", "--workspace", "--all-features"], None),
    ];
    let mut tally = Tally::default();
    for (name, args, env) in steps {
        let start = Instant::now();
        let mut c = cargo();
        c.current_dir(root).args(args);
        if let Some((k, v)) = env {
            c.env(k, v);
        }
        let ok = c
            .status()
            .map_err(|e| format!("cargo {name}: {e}"))?
            .success();
        step_line(name, ok, start, &mut tally);
    }
    let start = Instant::now();
    let f = run_fitness(root, catalog::load(root)?, &[], false)?;
    step_line("fitness", f.failed == 0, start, &mut tally);
    tally.skipped += f.skipped;
    println!(
        "check: {} passed, {} failed, {} skipped",
        tally.passed, tally.failed, tally.skipped
    );
    Ok(tally.failed == 0)
}

fn step_line(name: &str, ok: bool, start: Instant, tally: &mut Tally) {
    let s = start.elapsed().as_secs_f64();
    if ok {
        println!("ok {name} ({s:.1} s)");
        tally.passed += 1;
    } else {
        println!("FAIL {name} ({s:.1} s)");
        tally.failed += 1;
    }
}

/// `cargo xtask budget` (`WSC-021`).
fn budget(root: &Path) -> Result<bool, String> {
    let c = catalog::load(root)?;
    let dir = root.join("target/budget");
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let build = || -> Result<f64, String> {
        let start = Instant::now();
        let ok = cargo()
            .current_dir(root)
            .env("CARGO_TARGET_DIR", &dir)
            .args([
                "test",
                "--package",
                "rune-kit-extended",
                "--all-features",
                "--no-run",
                "--quiet",
            ])
            .status()
            .map_err(|e| format!("cargo test --no-run: {e}"))?
            .success();
        if !ok {
            return Err("cargo test --no-run failed".into());
        }
        Ok(start.elapsed().as_secs_f64())
    };
    let cold = build()?;
    let probe = "tests/smoke.rs";
    if !matches!(files::entry(root, probe), files::Entry::Found(_)) {
        return Err(format!("{probe}: not a regular file of the repository"));
    }
    touch(&root.join(probe))?;
    let warm = build()?;
    let (cold_limit, warm_limit) = c.budget_s;
    println!(
        "budget: cold {cold:.0} s (limit {cold_limit:.0} s), rebuild {warm:.1} s (limit {warm_limit:.0} s)"
    );
    Ok(cold <= cold_limit && warm <= warm_limit)
}

/// Sets the modification time of `probe` to now, so that Cargo rebuilds the test. The file is opened
/// for writing only to set the time: neither appended to nor truncated, its content stays the same.
fn touch(probe: &Path) -> Result<(), String> {
    let file = std::fs::OpenOptions::new()
        .write(true)
        .open(probe)
        .map_err(|e| format!("{}: {e}", probe.display()))?;
    file.set_modified(std::time::SystemTime::now())
        .map_err(|e| format!("{}: {e}", probe.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn touch_keeps_the_content_and_sets_the_time() {
        let dir = workspace_root().join("target/unit-tmp/touch");
        std::fs::create_dir_all(&dir).unwrap();
        let probe = dir.join("smoke.rs");
        std::fs::write(&probe, "fn main() {}\n").unwrap();
        let old = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000);
        std::fs::File::options()
            .write(true)
            .open(&probe)
            .unwrap()
            .set_modified(old)
            .unwrap();
        touch(&probe).unwrap();
        assert_eq!(std::fs::read(&probe).unwrap(), b"fn main() {}\n");
        let now = std::fs::metadata(&probe).unwrap().modified().unwrap();
        assert!(now > old, "the time is set");
    }
}
