//! Fitness functions over manifests and the lock file.

use super::{Ctx, Failure, Outcome, Violation};
use crate::catalog::{THEME, is_revision};
use crate::files::{self, Entry, LINK_MESSAGE};
use std::collections::{BTreeMap, BTreeSet};
use std::process::Command;

const CRATE: &str = "rune-kit-extended";
/// The one feature that enables the theme (`RKA-094`).
const THEME_FEATURE: &str = "theme-projectious";

fn str_set(v: Option<&toml::Value>) -> BTreeSet<String> {
    v.and_then(toml::Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

/// `no-theme-dependency`. With `--locked`, so that the run neither rewrites the checked root's
/// `Cargo.lock` nor resolves anew; a lock file that does not fit the manifests fails the function.
pub fn no_theme_dependency(ctx: &Ctx) -> Outcome {
    let linked = ctx.linked_inputs();
    if !linked.is_empty() {
        return Ok(linked);
    }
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
    Ok(theme_problems(&meta)
        .into_iter()
        .map(Violation::general)
        .collect())
}

/// The rule of `no-theme-dependency` on the packages of `cargo metadata`: no theme but the one of
/// `RKA-095`, that one only through its feature, and no way back from it to the crate.
fn theme_problems(meta: &serde_json::Value) -> Vec<String> {
    let mut out = Vec::new();
    for p in meta["packages"].as_array().into_iter().flatten() {
        let name = p["name"].as_str().unwrap_or_default();
        let dependencies = || p["dependencies"].as_array().into_iter().flatten();
        if name == THEME {
            if dependencies().any(|d| d["name"] == CRATE) {
                out.push(format!("the theme {THEME} depends on {CRATE} itself"));
            }
        } else if name.starts_with("rune-theme-") {
            out.push(format!("the workspace depends on the theme crate {name}"));
        }
        let own = name == CRATE || name == "xtask";
        for d in dependencies().filter(|d| own && d["name"] == THEME) {
            if name != CRATE || d["optional"] != true || !d["kind"].is_null() {
                out.push(format!(
                    "{name} must not name {THEME} except as an optional dependency of {CRATE}"
                ));
            }
        }
        if name != CRATE {
            continue;
        }
        for (feature, list) in p["features"].as_object().into_iter().flatten() {
            let enables = |item: &serde_json::Value| {
                let item = item.as_str().unwrap_or_default();
                let item = item.strip_prefix("dep:").unwrap_or(item);
                item.split(['/', '?']).next() == Some(THEME)
            };
            if feature != THEME_FEATURE && list.as_array().into_iter().flatten().any(enables) {
                out.push(format!("the feature {feature} must not enable {THEME}"));
            }
        }
    }
    out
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

/// The dependency sections besides `[dependencies]` and `[dev-dependencies]`: the target-specific
/// development dependencies of the catalog's manifest, compared exactly, and no other (`WSC-002`).
fn other_sections(m: &toml::Table, targets: &BTreeMap<String, toml::Table>) -> Vec<String> {
    let mut out = Vec::new();
    let filled = |t: Option<&toml::Value>| {
        t.and_then(toml::Value::as_table)
            .is_some_and(|t| !t.is_empty())
    };
    if filled(m.get("build-dependencies")) {
        out.push("[build-dependencies] must not exist".to_string());
    }
    if filled(m.get("workspace").and_then(|w| w.get("dependencies"))) {
        out.push("[workspace.dependencies] must not exist".to_string());
    }
    let empty = toml::Table::new();
    let have = m
        .get("target")
        .and_then(toml::Value::as_table)
        .unwrap_or(&empty);
    for (cfg, t) in have {
        for section in ["dependencies", "dev-dependencies", "build-dependencies"] {
            let listed = section == "dev-dependencies" && targets.contains_key(cfg);
            if t.get(section).is_some() && !listed {
                out.push(format!("[target.'{cfg}'.{section}] must not exist"));
            }
        }
    }
    for (cfg, want) in targets {
        out.extend(exact_dependencies(
            &format!("target.'{cfg}'.dev-dependencies"),
            have.get(cfg).and_then(|t| t.get("dev-dependencies")),
            want,
        ));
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
        ("dependencies", deps, "rune-markdown", &BTreeSet::new()),
        ("dependencies", deps, "rune-font", &BTreeSet::new()),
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
    if let Some(theme) = deps.get(THEME) {
        let rev = theme.get("rev").and_then(toml::Value::as_str);
        if !rev.is_some_and(is_revision) {
            out.push(format!(
                "[dependencies] {THEME}: rev must have 40 lowercase hexadecimal digits"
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

/// What `build-settings` says about the root's `Cargo.toml`.
fn manifest_messages(ctx: &Ctx, m: &toml::Table) -> Vec<String> {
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
    msgs.extend(other_sections(m, &c.target_dev_dependencies));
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
    msgs.extend(feature_messages(ctx, m));
    msgs
}

/// `build-settings`.
pub fn build_settings(ctx: &Ctx) -> Outcome {
    let manifest = files::read_toml(&ctx.root, "Cargo.toml");
    let companions = manifest
        .as_ref()
        .map(|m| super::companion::settings(ctx, m))
        .unwrap_or_default();
    let msgs = match manifest {
        Ok(m) => manifest_messages(ctx, &m),
        Err(e) => vec![e],
    };
    let mut out: Vec<Violation> = msgs
        .into_iter()
        .map(|msg| Violation::in_file("Cargo.toml", msg))
        .collect();
    out.extend(companions);
    out.extend(linker_violations(ctx));
    Ok(out)
}

/// What a catalog feature must enable, exactly: its `enables`, `rune-kit/<f>` for its
/// `rune_kit_features`, `rune/<f>` and `dep:<d>` for its
/// `rune_features` and `dependencies`, and `dep:jiff` or `dep:serde` when `manifest.jiff_features` or
/// `manifest.serde_features` lists it (`WSC-004`).
fn expected_feature(ctx: &Ctx, f: &crate::catalog::Feature) -> BTreeSet<String> {
    let mut want: BTreeSet<String> = f.enables.iter().cloned().collect();
    want.extend(f.rune_kit_features.iter().map(|k| format!("rune-kit/{k}")));
    want.extend(f.rune_features.iter().map(|r| format!("rune/{r}")));
    want.extend(f.dependencies.iter().map(|d| format!("dep:{d}")));
    if ctx.catalog.jiff_enabled_by.contains(&f.name) {
        want.insert("dep:jiff".into());
    }
    if ctx.catalog.serde_enabled_by.contains(&f.name) {
        want.insert("dep:serde".into());
    }
    want
}

/// The features of `WSC-004`, compared exactly, so that `rune-kit?/...` or an extra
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
fn linker_violations(ctx: &Ctx) -> Vec<Violation> {
    let mut out = Vec::new();
    let config_rel = ".cargo/config.toml";
    match files::read_toml(&ctx.root, config_rel) {
        Err(e) => out.push(Violation::in_file(config_rel, e)),
        Ok(config) => {
            for t in &ctx.catalog.linux_targets {
                let linker = config
                    .get("target")
                    .and_then(|x| x.get(t))
                    .and_then(|x| x.get("linker"))
                    .and_then(toml::Value::as_str);
                if linker != Some("scripts/cc-lld.sh") {
                    out.push(Violation::in_file(
                        config_rel,
                        format!("target {t} must use the linker scripts/cc-lld.sh"),
                    ));
                }
            }
        }
    }
    let script = "scripts/cc-lld.sh";
    let problem = match files::entry(&ctx.root, script) {
        Entry::Found(meta) if is_executable(&meta) => None,
        Entry::Found(_) => Some("the linker script is not executable".to_string()),
        Entry::Missing => Some("the linker script is missing".to_string()),
        Entry::Link => Some(LINK_MESSAGE.to_string()),
        Entry::Unreadable(e) => Some(format!("cannot be read: {e}")),
    };
    out.extend(problem.map(|p| Violation::in_file(script, p)));
    out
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
