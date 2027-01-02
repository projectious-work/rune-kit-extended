//! `feature-matrix`: the crate type-checks without warnings with no features, each feature alone and
//! all features, and a feature's dependency tree holds only what it needs (`RKA-007`, `RKA-008`).

use super::{Ctx, Outcome, Violation};
use crate::catalog::{Feature, THEME};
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

/// The normal dependency tree with `feature` alone: the depth below the crate and the name of each
/// package.
fn tree(ctx: &Ctx, feature: &str) -> Result<Vec<(usize, String)>, String> {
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
            "depth",
            "--no-default-features",
            "--features",
            feature,
        ])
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
        .filter_map(|line| {
            let name = line.trim_start_matches(|c: char| c.is_ascii_digit());
            let depth = line[..line.len() - name.len()].parse().ok()?;
            Some((depth, name.split(" v").next()?.to_string()))
        })
        .collect())
}

/// The features of this kind of use stand across the others: export, formulas and stored settings
/// add code to most parts, so each part is also checked together with them (`RKA-104`).
const ACROSS: [&str; 3] = ["file-export", "formulas", "serde"];

/// `feature-matrix`.
pub fn feature_matrix(ctx: &Ctx) -> Outcome {
    let linked = ctx.linked_inputs();
    if !linked.is_empty() {
        return Ok(linked);
    }
    let features = &ctx.catalog.features;
    let mut sets: Vec<(String, Vec<String>)> =
        vec![("no features".into(), vec!["--no-default-features".into()])];
    let alone = |names: String| vec!["--no-default-features".into(), "--features".into(), names];
    for f in features {
        sets.push((format!("feature {}", f.name), alone(f.name.clone())));
    }
    let across = ACROSS.iter().all(|a| features.iter().any(|f| f.name == *a));
    for f in features.iter().filter(|f| across && is_part(f)) {
        let names = format!("{},{}", f.name, ACROSS.join(","));
        sets.push((format!("features {names}"), alone(names)));
    }
    sets.push(("all features".into(), vec!["--all-features".into()]));
    let mut out = Vec::new();
    for (label, args) in &sets {
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        for p in check(ctx, &args)? {
            out.push(Violation::general(format!("with {label}: {p}")));
        }
    }
    for f in features {
        dependencies(ctx, f, &mut out)?;
    }
    Ok(out)
}

/// Whether the feature is a part that a host chooses: not what parts share, and not an area, which
/// only turns on its parts.
fn is_part(f: &Feature) -> bool {
    let area = f.modules.is_empty() && f.enables.len() > 1;
    !area && !f.name.ends_with("-base") && !ACROSS.contains(&f.name.as_str())
}

/// Whether the tree of a feature holds what it needs and nothing else (`RKA-008`).
fn dependencies(ctx: &Ctx, f: &Feature, out: &mut Vec<Violation>) -> Result<(), String> {
    let tree = tree(ctx, &f.name)?;
    let closure = ctx.catalog.closure(&f.name);
    let on: Vec<&Feature> = ctx
        .catalog
        .features
        .iter()
        .filter(|d| closure.contains(&d.name))
        .collect();
    let own = |name: &str| on.iter().any(|d| d.dependencies.iter().any(|x| x == name));
    // Rune Kit's mermaid feature enables its markdown feature.
    let markdown = on.iter().any(|d| {
        let mut kit = d.rune_kit_features.iter();
        kit.any(|k| k == "markdown" || k == "mermaid")
    });
    let compiled = ctx.catalog.compiled_with(&f.name);
    // Rune reads its own fonts and may use serde itself, so only the crate's own dependencies count.
    for (name, needed, direct) in [
        ("jiff", compiled.contains("model.time"), false),
        (THEME, own(THEME), false),
        ("rune-markdown", markdown || own("rune-markdown"), false),
        ("rune-font", own("rune-font"), true),
        ("serde", closure.contains("serde"), true),
    ] {
        let has = tree
            .iter()
            .any(|(depth, package)| package == name && (!direct || *depth == 1));
        if has != needed {
            out.push(Violation::general(format!(
                "feature {}: {name} must {}be {}",
                f.name,
                if needed { "" } else { "not " },
                if direct {
                    "a direct dependency"
                } else {
                    "in the tree"
                }
            )));
        }
    }
    Ok(())
}
