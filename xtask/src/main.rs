//! Development checks of rune-kit-extended (`workspace-and-checks@v1`):
//!
//! - `cargo xtask check`: the fast gate, every step of `check_steps`;
//! - `cargo xtask fitness [--root <dir>] [<id>...]`: the fitness functions;
//! - `cargo xtask budget`: the build budget of `RKA-080`.
//!
//! Arguments are parsed by hand: three commands and one option do not justify a dependency.

mod catalog;
mod fitness;
mod scan;

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::Instant;

const USAGE: &str = "usage: cargo xtask check | fitness [--root <dir>] [<id>...] | budget";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let root = workspace_root();
    let result = match args.first().map(String::as_str) {
        Some("check") if args.len() == 1 => check(&root),
        Some("fitness") => match parse_fitness(&args[1..], &root) {
            Ok((dir, ids)) => run_fitness(&dir, &ids, true).map(|t| t.failed == 0),
            Err(e) => return usage(&e),
        },
        Some("budget") if args.len() == 1 => budget(&root),
        _ => return usage("unknown command"),
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("xtask: {e}");
            ExitCode::from(1)
        }
    }
}

fn usage(msg: &str) -> ExitCode {
    eprintln!("xtask: {msg}\n{USAGE}");
    ExitCode::from(2)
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
    let known: Vec<&str> = fitness::ALL.iter().map(|f| f.id).collect();
    if let Some(bad) = ids.iter().find(|i| !known.contains(&i.as_str())) {
        return Err(format!(
            "unknown fitness function {bad}; known: {}",
            known.join(", ")
        ));
    }
    Ok((root, ids))
}

/// Counts of one run, for the summary line.
#[derive(Default)]
struct Tally {
    passed: usize,
    failed: usize,
    skipped: usize,
}

fn run_fitness(root: &Path, only: &[String], summary: bool) -> Result<Tally, String> {
    let ctx = fitness::Ctx {
        root: root.to_path_buf(),
        catalog: catalog::load(root)?,
    };
    let mut tally = Tally::default();
    for f in fitness::ALL
        .iter()
        .filter(|f| only.is_empty() || only.iter().any(|i| i == f.id))
    {
        match (f.run)(&ctx) {
            Ok(v) if v.is_empty() => {
                println!("ok {}", f.id);
                tally.passed += 1;
            }
            Ok(v) => {
                println!("FAIL {}", f.id);
                for x in v {
                    let place = match (&x.path, x.line) {
                        (Some(p), Some(l)) => format!("{p}:{l}: "),
                        (Some(p), None) => format!("{p}: "),
                        _ => String::new(),
                    };
                    println!("  {}: {place}{}", f.id, x.message);
                }
                tally.failed += 1;
            }
            Err(e) => {
                println!("FAIL {}", f.id);
                println!("  {}: {e}", f.id);
                tally.failed += 1;
            }
        }
    }
    if only.is_empty() {
        for (id, item) in &ctx.catalog.pending {
            println!("skip {id}: {item}");
            tally.skipped += 1;
        }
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
    let f = run_fitness(root, &[], false)?;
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
    let probe = root.join("tests/smoke.rs");
    let file = std::fs::OpenOptions::new()
        .append(true)
        .open(&probe)
        .map_err(|e| format!("{}: {e}", probe.display()))?;
    file.set_modified(std::time::SystemTime::now())
        .map_err(|e| format!("{}: {e}", probe.display()))?;
    let warm = build()?;
    let (cold_limit, warm_limit) = c.budget_s;
    println!(
        "budget: cold {cold:.0} s (limit {cold_limit:.0} s), rebuild {warm:.1} s (limit {warm_limit:.0} s)"
    );
    Ok(cold <= cold_limit && warm <= warm_limit)
}
