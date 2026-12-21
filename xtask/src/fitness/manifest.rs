//! Fitness functions over manifests and the lock file.

use super::{Ctx, Violation};
use std::collections::BTreeSet;
use std::process::Command;

fn read_toml(ctx: &Ctx, rel: &str) -> Result<toml::Table, String> {
    let text = std::fs::read_to_string(ctx.root.join(rel)).map_err(|e| format!("{rel}: {e}"))?;
    text.parse().map_err(|e| format!("{rel}: {e}"))
}

fn str_set(v: Option<&toml::Value>) -> BTreeSet<String> {
    v.and_then(toml::Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

/// `one-rune-revision`.
pub fn one_rune_revision(ctx: &Ctx) -> Result<Vec<Violation>, String> {
    let lock = read_toml(ctx, "Cargo.lock")?;
    let prefix = format!("git+{}", ctx.catalog.rune_git);
    let want = format!("#{}", ctx.catalog.rune_rev);
    let mut found = 0;
    let mut out = Vec::new();
    for p in lock
        .get("package")
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
    {
        let name = p
            .get("name")
            .and_then(toml::Value::as_str)
            .unwrap_or_default();
        let source = p
            .get("source")
            .and_then(toml::Value::as_str)
            .unwrap_or_default();
        if source.starts_with(&prefix) {
            found += 1;
            if !source.ends_with(&want) {
                out.push(Violation::in_file(
                    "Cargo.lock",
                    format!("{name} comes from {source}, not {want}"),
                ));
            }
        }
    }
    if found == 0 {
        out.push(Violation::in_file(
            "Cargo.lock",
            format!("no package comes from {prefix}"),
        ));
    }
    Ok(out)
}

/// `no-theme-dependency`.
pub fn no_theme_dependency(ctx: &Ctx) -> Result<Vec<Violation>, String> {
    let output = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
        .args([
            "metadata",
            "--format-version",
            "1",
            "--all-features",
            "--manifest-path",
        ])
        .arg(ctx.root.join("Cargo.toml"))
        .output()
        .map_err(|e| format!("cargo metadata: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let meta: serde_json::Value = serde_json::from_slice(&output.stdout)
        .map_err(|e| format!("cargo metadata output: {e}"))?;
    let mut out = Vec::new();
    for p in meta["packages"].as_array().into_iter().flatten() {
        let name = p["name"].as_str().unwrap_or_default();
        if name.starts_with("rune-theme-") {
            out.push(Violation::general(format!(
                "the workspace depends on the theme crate {name}"
            )));
        }
    }
    Ok(out)
}

/// `build-settings`.
pub fn build_settings(ctx: &Ctx) -> Result<Vec<Violation>, String> {
    let m = read_toml(ctx, "Cargo.toml")?;
    let mut out = Vec::new();
    let c = &ctx.catalog;
    let deps = m
        .get("dependencies")
        .and_then(toml::Value::as_table)
        .cloned()
        .unwrap_or_default();
    let dev = m
        .get("dev-dependencies")
        .and_then(toml::Value::as_table)
        .cloned()
        .unwrap_or_default();
    let mut bad = |msg: String| out.push(Violation::in_file("Cargo.toml", msg));
    for (section, table, name) in [
        ("dependencies", &deps, "rune"),
        ("dependencies", &deps, "rune-kit"),
        ("dev-dependencies", &dev, "rune"),
    ] {
        let Some(d) = table.get(name) else {
            bad(format!("[{section}] has no {name}"));
            continue;
        };
        if d.get("git").and_then(toml::Value::as_str) != Some(c.rune_git.as_str()) {
            bad(format!("[{section}] {name}: git must be {}", c.rune_git));
        }
        if d.get("rev").and_then(toml::Value::as_str) != Some(c.rune_rev.as_str()) {
            bad(format!("[{section}] {name}: rev must be {}", c.rune_rev));
        }
        if d.get("default-features").and_then(toml::Value::as_bool) != Some(false) {
            bad(format!(
                "[{section}] {name}: default-features must be false"
            ));
        }
        let features = str_set(d.get("features"));
        let ok = match (section, name) {
            ("dependencies", "rune") => features == c.rune_features,
            ("dependencies", _) => features.is_empty(),
            _ => features
                .iter()
                .all(|f| c.rune_features.contains(f) || c.rune_test_features.contains(f)),
        };
        if !ok {
            bad(format!(
                "[{section}] {name}: features {features:?} differ from the catalog's build settings"
            ));
        }
    }
    match deps.get("jiff") {
        None => bad("[dependencies] has no jiff".into()),
        Some(j) => {
            let ok = j.get("optional").and_then(toml::Value::as_bool) == Some(true)
                && j.get("default-features").and_then(toml::Value::as_bool) == Some(false)
                && str_set(j.get("features")) == c.jiff_features;
            if !ok {
                bad(format!(
                    "[dependencies] jiff must be optional, without default features, with {:?}",
                    c.jiff_features
                ));
            }
        }
    }
    let profile = m
        .get("profile")
        .and_then(|p| p.get("dev"))
        .and_then(|p| p.get("package"))
        .and_then(|p| p.get("*"));
    for (k, v) in &c.profile {
        if profile.and_then(|p| p.get(k)) != Some(v) {
            bad(format!("[profile.dev.package.\"*\"] {k} must be {v}"));
        }
    }
    out.extend(feature_violations(ctx, &m));
    out.extend(linker_violations(ctx)?);
    Ok(out)
}

/// The features of `WSC-004`.
fn feature_violations(ctx: &Ctx, manifest: &toml::Table) -> Vec<Violation> {
    let mut out = Vec::new();
    let features = manifest
        .get("features")
        .and_then(toml::Value::as_table)
        .cloned()
        .unwrap_or_default();
    if str_set(features.get("default")) != BTreeSet::new() || !features.contains_key("default") {
        out.push(Violation::in_file(
            "Cargo.toml",
            "the feature default must exist and be empty",
        ));
    }
    for name in features.keys().filter(|k| *k != "default") {
        if !ctx.catalog.features.iter().any(|f| &f.name == name) {
            out.push(Violation::in_file(
                "Cargo.toml",
                format!("feature {name} is not in the catalog"),
            ));
        }
    }
    for f in &ctx.catalog.features {
        let Some(have) = features.get(&f.name) else {
            out.push(Violation::in_file(
                "Cargo.toml",
                format!("feature {} is missing", f.name),
            ));
            continue;
        };
        let have = str_set(Some(have));
        let kit: BTreeSet<String> = f
            .rune_kit_features
            .iter()
            .map(|k| format!("rune-kit/{k}"))
            .collect();
        for need in f.enables.iter().chain(kit.iter()) {
            if !have.contains(need) {
                out.push(Violation::in_file(
                    "Cargo.toml",
                    format!("feature {} must enable {need}", f.name),
                ));
            }
        }
        for extra in have
            .iter()
            .filter(|h| h.starts_with("rune-kit/") && !kit.contains(*h))
        {
            out.push(Violation::in_file(
                "Cargo.toml",
                format!("feature {} must not enable {extra}", f.name),
            ));
        }
    }
    out
}

/// The linker of `WSC-010`.
fn linker_violations(ctx: &Ctx) -> Result<Vec<Violation>, String> {
    let mut out = Vec::new();
    let config = read_toml(ctx, ".cargo/config.toml")?;
    for t in &ctx.catalog.linux_targets {
        let linker = config
            .get("target")
            .and_then(|x| x.get(t))
            .and_then(|x| x.get("linker"))
            .and_then(toml::Value::as_str);
        if linker != Some("scripts/cc-lld.sh") {
            out.push(Violation::in_file(
                ".cargo/config.toml",
                format!("target {t} must use the linker scripts/cc-lld.sh"),
            ));
        }
    }
    let script = ctx.root.join("scripts/cc-lld.sh");
    match std::fs::metadata(&script) {
        Err(_) => out.push(Violation::in_file(
            "scripts/cc-lld.sh",
            "the linker script is missing",
        )),
        Ok(meta) => {
            if !is_executable(&meta) {
                out.push(Violation::in_file(
                    "scripts/cc-lld.sh",
                    "the linker script is not executable",
                ));
            }
        }
    }
    Ok(out)
}

#[cfg(unix)]
fn is_executable(meta: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    meta.permissions().mode() & 0o111 != 0
}

#[cfg(not(unix))]
fn is_executable(_meta: &std::fs::Metadata) -> bool {
    true
}
