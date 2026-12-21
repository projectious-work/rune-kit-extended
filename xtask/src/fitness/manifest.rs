//! Fitness functions over manifests and the lock file.

use super::{Ctx, Failure, Outcome, Violation};
use std::collections::BTreeSet;
use std::process::Command;

/// Reads a TOML file of the root; a file that cannot be read or parsed is a setup error.
fn read_toml(ctx: &Ctx, rel: &str) -> Result<toml::Table, Failure> {
    let text = std::fs::read_to_string(ctx.root.join(rel))
        .map_err(|e| Failure::Setup(format!("{rel}: {e}")))?;
    text.parse()
        .map_err(|e| Failure::Setup(format!("{rel}: {e}")))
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
pub fn one_rune_revision(ctx: &Ctx) -> Outcome {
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

/// `no-theme-dependency`. With `--locked`, so that the run neither rewrites the checked root's
/// `Cargo.lock` nor resolves anew; a lock file that does not fit the manifests fails the function.
pub fn no_theme_dependency(ctx: &Ctx) -> Outcome {
    let output = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
        .args([
            "metadata",
            "--locked",
            "--format-version",
            "1",
            "--all-features",
            "--manifest-path",
        ])
        .arg(ctx.root.join("Cargo.toml"))
        .output()
        .map_err(|e| format!("cargo metadata: {e}"))?;
    if !output.status.success() {
        return Err(Failure::Check(format!(
            "cargo metadata --locked failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )));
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

/// A dependency in a comparable form: a version string becomes `{ version = ... }` and features
/// are sorted.
fn normalized(v: &toml::Value) -> toml::Value {
    let mut t = match v {
        toml::Value::String(s) => {
            let mut t = toml::Table::new();
            t.insert("version".into(), s.clone().into());
            t
        }
        toml::Value::Table(t) => t.clone(),
        other => return other.clone(),
    };
    if let Some(toml::Value::Array(f)) = t.get_mut("features") {
        f.sort_by(|a, b| a.as_str().cmp(&b.as_str()));
    }
    toml::Value::Table(t)
}

/// Compares a dependency section with the catalog's list exactly (`WSC-002`).
fn exact_dependencies(
    section: &str,
    have: Option<&toml::Value>,
    want: &toml::Table,
) -> Vec<String> {
    let empty = toml::Table::new();
    let have = have.and_then(toml::Value::as_table).unwrap_or(&empty);
    let mut out = Vec::new();
    for (name, w) in want {
        match have.get(name) {
            None => out.push(format!("[{section}] has no {name}")),
            Some(h) if normalized(h) != normalized(w) => {
                out.push(format!("[{section}] {name} must be {name} = {w}"));
            }
            Some(_) => {}
        }
    }
    for name in have.keys().filter(|k| !want.contains_key(*k)) {
        out.push(format!(
            "[{section}] {name} is not a dependency of the catalog's manifest"
        ));
    }
    out
}

/// Dependency sections that the catalog's manifest does not have: build and target dependencies.
fn extra_sections(m: &toml::Table) -> Vec<String> {
    let mut out = Vec::new();
    if m.get("build-dependencies")
        .and_then(toml::Value::as_table)
        .is_some_and(|t| !t.is_empty())
    {
        out.push("[build-dependencies] must not exist".to_string());
    }
    for (cfg, t) in m
        .get("target")
        .and_then(toml::Value::as_table)
        .into_iter()
        .flatten()
    {
        for section in ["dependencies", "dev-dependencies", "build-dependencies"] {
            if t.get(section).is_some() {
                out.push(format!("[target.{cfg}.{section}] must not exist"));
            }
        }
    }
    out
}

/// The Rune dependencies against the catalog's `build` settings (`RKA-076`).
fn rune_dependencies(
    c: &crate::catalog::Catalog,
    deps: &toml::Table,
    dev: &toml::Table,
) -> Vec<String> {
    let mut out = Vec::new();
    let test_features: BTreeSet<String> = c
        .rune_features
        .union(&c.rune_test_features)
        .cloned()
        .collect();
    for (section, table, name, want) in [
        ("dependencies", deps, "rune", &c.rune_features),
        ("dependencies", deps, "rune-kit", &BTreeSet::new()),
        ("dev-dependencies", dev, "rune", &test_features),
    ] {
        let Some(d) = table.get(name) else {
            out.push(format!("[{section}] has no {name}"));
            continue;
        };
        if d.get("git").and_then(toml::Value::as_str) != Some(c.rune_git.as_str()) {
            out.push(format!("[{section}] {name}: git must be {}", c.rune_git));
        }
        if d.get("rev").and_then(toml::Value::as_str) != Some(c.rune_rev.as_str()) {
            out.push(format!("[{section}] {name}: rev must be {}", c.rune_rev));
        }
        if d.get("default-features").and_then(toml::Value::as_bool) != Some(false) {
            out.push(format!(
                "[{section}] {name}: default-features must be false"
            ));
        }
        let features = str_set(d.get("features"));
        if &features != want {
            out.push(format!(
                "[{section}] {name}: features {features:?} must be {want:?}, as the catalog's build settings say"
            ));
        }
    }
    match deps.get("jiff") {
        None => out.push("[dependencies] has no jiff".into()),
        Some(j) => {
            let ok = j.get("optional").and_then(toml::Value::as_bool) == Some(true)
                && j.get("default-features").and_then(toml::Value::as_bool) == Some(false)
                && str_set(j.get("features")) == c.jiff_features;
            if !ok {
                out.push(format!(
                    "[dependencies] jiff must be optional, without default features, with {:?}",
                    c.jiff_features
                ));
            }
        }
    }
    out
}

/// `build-settings`.
pub fn build_settings(ctx: &Ctx) -> Outcome {
    let m = read_toml(ctx, "Cargo.toml")?;
    let c = &ctx.catalog;
    let empty = toml::Table::new();
    let deps = m
        .get("dependencies")
        .and_then(toml::Value::as_table)
        .unwrap_or(&empty);
    let dev = m
        .get("dev-dependencies")
        .and_then(toml::Value::as_table)
        .unwrap_or(&empty);
    let mut msgs = exact_dependencies("dependencies", m.get("dependencies"), &c.dependencies);
    msgs.extend(exact_dependencies(
        "dev-dependencies",
        m.get("dev-dependencies"),
        &c.dev_dependencies,
    ));
    msgs.extend(extra_sections(&m));
    msgs.extend(rune_dependencies(c, deps, dev));
    let profile = m
        .get("profile")
        .and_then(|p| p.get("dev"))
        .and_then(|p| p.get("package"))
        .and_then(|p| p.get("*"));
    for (k, v) in &c.profile {
        if profile.and_then(|p| p.get(k)) != Some(v) {
            msgs.push(format!("[profile.dev.package.\"*\"] {k} must be {v}"));
        }
    }
    msgs.extend(feature_messages(ctx, &m));
    let mut out: Vec<Violation> = msgs
        .into_iter()
        .map(|msg| Violation::in_file("Cargo.toml", msg))
        .collect();
    out.extend(linker_violations(ctx)?);
    Ok(out)
}

/// What a catalog feature must enable, exactly: its `enables`, `rune-kit/<f>` for its
/// `rune_kit_features`, and `dep:jiff` when `manifest.jiff_features` lists it (`WSC-004`).
fn expected_feature(ctx: &Ctx, f: &crate::catalog::Feature) -> BTreeSet<String> {
    let mut want: BTreeSet<String> = f.enables.iter().cloned().collect();
    want.extend(f.rune_kit_features.iter().map(|k| format!("rune-kit/{k}")));
    if ctx.catalog.jiff_enabled_by.contains(&f.name) {
        want.insert("dep:jiff".into());
    }
    want
}

/// The features of `WSC-004`, compared exactly, so that `rune/...`, `rune-kit?/...` or an extra
/// feature fail.
fn feature_messages(ctx: &Ctx, manifest: &toml::Table) -> Vec<String> {
    let mut out = Vec::new();
    let empty = toml::Table::new();
    let features = manifest
        .get("features")
        .and_then(toml::Value::as_table)
        .unwrap_or(&empty);
    let default_ok = features
        .get("default")
        .and_then(toml::Value::as_array)
        .is_some_and(Vec::is_empty);
    if !default_ok {
        out.push("the feature default must exist and be empty".to_string());
    }
    for name in features.keys().filter(|k| *k != "default") {
        if !ctx.catalog.features.iter().any(|f| &f.name == name) {
            out.push(format!("feature {name} is not in the catalog"));
        }
    }
    for f in &ctx.catalog.features {
        let Some(have) = features.get(&f.name) else {
            out.push(format!("feature {} is missing", f.name));
            continue;
        };
        let listed = have.as_array().map_or(0, Vec::len);
        let have = str_set(Some(have));
        let want = expected_feature(ctx, f);
        for need in want.difference(&have) {
            out.push(format!("feature {} must enable {need}", f.name));
        }
        for extra in have.difference(&want) {
            out.push(format!("feature {} must not enable {extra}", f.name));
        }
        if listed != have.len() {
            out.push(format!(
                "feature {} must be a list of distinct names",
                f.name
            ));
        }
    }
    out
}

/// The linker of `WSC-010`.
fn linker_violations(ctx: &Ctx) -> Result<Vec<Violation>, Failure> {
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
