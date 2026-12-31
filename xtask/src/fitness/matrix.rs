//! `feature-matrix`: the crate type-checks without warnings with no features, each feature alone and
//! all features, and a feature's dependency tree holds only what it needs (`RKA-007`, `RKA-008`).

use super::{Ctx, Outcome, Violation};
use crate::catalog::THEME;
use std::process::Command;

/// Cargo in the checked root. Every command passes `--locked`, so that a fitness run never rewrites
/// the root's `Cargo.lock` or resolves dependencies anew.
fn cargo(ctx: &Ctx) -> Command {
    let mut c = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
    c.current_dir(&ctx.root);
    c
}

/// Type-checks the library with the given feature arguments and returns the warnings and errors of
/// the crate itself, read from Cargo's JSON messages.
fn check(ctx: &Ctx, args: &[&str]) -> Result<Vec<String>, String> {
    let out = cargo(ctx)
        .args([
            "check",
            "--locked",
            "--lib",
            "--quiet",
            "--package",
            "rune-kit-extended",
            "--message-format=json",
        ])
        .args(args)
        .output()
        .map_err(|e| format!("cargo check: {e}"))?;
    let mut problems = Vec::new();
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        let Ok(msg) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        let ours = msg["package_id"]
            .as_str()
            .is_some_and(|p| p.contains("rune-kit-extended"));
        let level = msg["message"]["level"].as_str().unwrap_or_default();
        if msg["reason"] == "compiler-message" && ours && (level == "warning" || level == "error") {
            problems.push(
                msg["message"]["rendered"]
                    .as_str()
                    .unwrap_or(level)
                    .lines()
                    .next()
                    .unwrap_or(level)
                    .to_string(),
            );
        }
    }
    if !out.status.success() && problems.is_empty() {
        problems.push(
            String::from_utf8_lossy(&out.stderr)
                .lines()
                .last()
                .unwrap_or("cargo check failed")
                .to_string(),
        );
    }
    Ok(problems)
}

/// Whether `package` is in the normal dependency tree with `feature` alone, down to `depth` levels
/// below the crate, or anywhere without a depth.
fn tree_has(ctx: &Ctx, feature: &str, package: &str, depth: Option<u8>) -> Result<bool, String> {
    let depth = depth.map(|d| format!("--depth={d}"));
    let out = cargo(ctx)
        .args([
            "tree",
            "--locked",
            "--quiet",
            "--package",
            "rune-kit-extended",
            "-e",
            "normal",
            "--prefix",
            "none",
            "--no-default-features",
            "--features",
            feature,
        ])
        .args(depth)
        .output()
        .map_err(|e| format!("cargo tree: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "cargo tree --features {feature} failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout)
        .lines()
        .any(|l| l.starts_with(&format!("{package} v"))))
}

/// `feature-matrix`.
pub fn feature_matrix(ctx: &Ctx) -> Outcome {
    let linked = ctx.linked_inputs();
    if !linked.is_empty() {
        return Ok(linked);
    }
    let mut sets: Vec<(String, Vec<String>)> =
        vec![("no features".into(), vec!["--no-default-features".into()])];
    for f in &ctx.catalog.features {
        sets.push((
            format!("feature {}", f.name),
            vec![
                "--no-default-features".into(),
                "--features".into(),
                f.name.clone(),
            ],
        ));
    }
    sets.push(("all features".into(), vec!["--all-features".into()]));
    let mut out = Vec::new();
    for (label, args) in &sets {
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        for p in check(ctx, &args)? {
            out.push(Violation::general(format!("with {label}: {p}")));
        }
    }
    for f in &ctx.catalog.features {
        let compiled = ctx.catalog.compiled_with(&f.name);
        let needs_jiff = compiled.contains("model.time");
        // Rune Kit's mermaid feature enables its markdown feature.
        let needs_markdown = ctx.catalog.closure(&f.name).iter().any(|g| {
            ctx.catalog.features.iter().any(|d| {
                &d.name == g
                    && d.rune_kit_features
                        .iter()
                        .any(|k| k == "markdown" || k == "mermaid")
            })
        });
        if tree_has(ctx, &f.name, "jiff", None)? != needs_jiff {
            out.push(Violation::general(format!(
                "feature {}: jiff must {}be in the tree",
                f.name,
                if needs_jiff { "" } else { "not " }
            )));
        }
        let needs_theme = ctx.catalog.closure(&f.name).iter().any(|g| {
            let mut all = ctx.catalog.features.iter();
            all.any(|d| &d.name == g && d.dependencies.iter().any(|x| x == THEME))
        });
        if tree_has(ctx, &f.name, THEME, None)? != needs_theme {
            out.push(Violation::general(format!(
                "feature {}: {THEME} must {}be in the tree",
                f.name,
                if needs_theme { "" } else { "not " }
            )));
        }
        if tree_has(ctx, &f.name, "rune-markdown", None)? != needs_markdown {
            out.push(Violation::general(format!(
                "feature {}: rune-markdown must {}be in the tree",
                f.name,
                if needs_markdown { "" } else { "not " }
            )));
        }
        // Rune reads its own fonts, so only the crate's own dependencies count.
        let needs_font = ctx.catalog.closure(&f.name).iter().any(|g| {
            let mut all = ctx.catalog.features.iter();
            all.any(|d| &d.name == g && d.dependencies.iter().any(|x| x == "rune-font"))
        });
        if tree_has(ctx, &f.name, "rune-font", Some(1))? != needs_font {
            out.push(Violation::general(format!(
                "feature {}: rune-font must {}be a direct dependency",
                f.name,
                if needs_font { "" } else { "not " }
            )));
        }
        // Rune may use serde itself, so only the crate's own dependencies count.
        let needs_serde = ctx.catalog.closure(&f.name).contains("serde");
        if tree_has(ctx, &f.name, "serde", Some(1))? != needs_serde {
            out.push(Violation::general(format!(
                "feature {}: serde must {}be a direct dependency",
                f.name,
                if needs_serde { "" } else { "not " }
            )));
        }
    }
    Ok(out)
}
