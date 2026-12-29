//! R3 to R7 and R17: the values that follow from the manifests and the toolchain file.

use super::super::revision::sections;
use super::sources::Sources;
use super::{text, texts};
use crate::catalog::{THEME, is_revision};
use std::collections::{BTreeMap, BTreeSet};
use toml::Value;

fn short(rev: &str) -> String {
    match rev.get(..8) {
        Some(start) if rev.len() > 8 => format!("{start}..."),
        _ => rev.to_string(),
    }
}

/// R4 (`CRC-004`). The theme is no part of Rune; R17 compares it.
fn rune(record: &toml::Table, s: &Sources) -> Vec<String> {
    let (git, rev) = (text(record, "rune.git"), text(record, "rune.rev"));
    let mut out = Vec::new();
    if !is_revision(rev) {
        out.push(format!(
            "rune.rev {rev} is not a full hash of 40 lowercase hexadecimal characters"
        ));
    }
    for (section, dependencies) in sections(&s.manifest) {
        for (name, d) in dependencies {
            let value = |key| d.get(key).and_then(Value::as_str);
            let Some(url) = value("git").filter(|_| name != THEME) else {
                continue;
            };
            if url != git {
                out.push(format!(
                    "rune.git {git} differs from Cargo.toml ([{section}] {name} has {url})"
                ));
            }
            let found = value("rev").unwrap_or("no rev");
            if found != rev {
                out.push(format!(
                    "rune.rev {} differs from Cargo.toml ([{section}] {name} at {})",
                    short(rev),
                    short(found)
                ));
            }
        }
    }
    let prefix = format!("git+{git}");
    let packages = s.lock.get("package").and_then(Value::as_array);
    let mut locked = 0;
    for p in packages.into_iter().flatten() {
        let value = |key| p.get(key).and_then(Value::as_str).unwrap_or_default();
        let source = value("source");
        // `git+<url>` is followed by `?rev=`, `#` or nothing, never by more of the address.
        let rest = source.strip_prefix(&prefix);
        if !rest.is_some_and(|r| r.is_empty() || r.starts_with(['?', '#'])) {
            continue;
        }
        locked += 1;
        let at = source.rsplit_once('#').map_or("", |(_, at)| at);
        if at != rev {
            out.push(format!(
                "rune.rev {} differs from Cargo.lock ({} at {})",
                short(rev),
                value("name"),
                short(at)
            ));
        }
    }
    if locked == 0 {
        out.push(format!("Cargo.lock has no package from {git}"));
    }
    out
}

/// How a sorted list of the record differs from the one it should be.
fn list(name: &str, have: Option<Vec<String>>, want: &BTreeSet<String>) -> Option<String> {
    let have = have?;
    let wanted: Vec<String> = want.iter().cloned().collect();
    (have != wanted).then(|| format!("{name} is {have:?}, the manifest gives {wanted:?}"))
}

/// R5 (`CRC-005`).
fn packages(record: &toml::Table, s: &Sources) -> Option<String> {
    let dependencies = s.manifest.get("dependencies").and_then(Value::as_table);
    let want = dependencies
        .into_iter()
        .flatten()
        .filter(|(name, d)| d.get("git").is_some() && *name != THEME)
        .map(|(name, _)| name.clone())
        .collect();
    let have = record.get("rune").and_then(|r| r.get("packages"));
    list("rune.packages", texts(have), &want)
}

/// R17 (`CRC-028`): the record names the theme exactly as the manifest pins it, and the lock file
/// holds that commit.
fn theme(record: &toml::Table, s: &Sources) -> Vec<String> {
    let dependency = s.manifest.get("dependencies").and_then(|d| d.get(THEME));
    let (dependency, entry) = match (dependency, record.get("theme")) {
        (None, None) => return Vec::new(),
        (None, Some(_)) => return vec![format!("theme is recorded, Cargo.toml has no {THEME}")],
        (Some(_), None) => return vec![format!("theme is missing, Cargo.toml has {THEME}")],
        (Some(dependency), Some(entry)) => (dependency, entry),
    };
    let have = |key: &str| entry.get(key).and_then(Value::as_str).unwrap_or_default();
    let want = |key: &str| dependency.get(key).and_then(Value::as_str);
    let mut out = Vec::new();
    if have("package") != THEME {
        out.push(format!("theme.package is not {THEME}"));
    }
    if !is_revision(have("rev")) {
        out.push("theme.rev is not a full hash of 40 lowercase hexadecimal characters".into());
    }
    for key in ["git", "rev"] {
        let want = want(key).unwrap_or("missing");
        if have(key) != want {
            out.push(format!(
                "theme.{key} is {}, Cargo.toml has {want}",
                have(key)
            ));
        }
    }
    let packages = s.lock.get("package").and_then(Value::as_array);
    let locked = packages
        .into_iter()
        .flatten()
        .filter(|p| p.get("name").and_then(Value::as_str) == Some(THEME))
        .filter_map(|p| p.get("source")?.as_str()?.rsplit_once('#'))
        .map(|(_, at)| at);
    if locked.collect::<Vec<_>>() != [have("rev")] {
        out.push("theme.rev is not the one commit of the theme in Cargo.lock".into());
    }
    out
}

/// The Rune Kit features that `name` turns on through the crate's own features.
fn closure(features: &BTreeMap<String, Vec<String>>, name: &str) -> BTreeSet<String> {
    let (mut out, mut seen) = (BTreeSet::new(), BTreeSet::new());
    let mut open = vec![name.to_string()];
    while let Some(next) = open.pop() {
        if !seen.insert(next.clone()) {
            continue;
        }
        for item in features.get(&next).into_iter().flatten() {
            let kit = item
                .split_once('/')
                .filter(|(package, _)| matches!(*package, "rune-kit" | "rune-kit?"));
            match kit {
                Some((_, feature)) => {
                    out.insert(feature.to_string());
                }
                None => open.push(item.clone()),
            }
        }
    }
    out
}

/// R6 (`CRC-006`).
fn features(record: &toml::Table, s: &Sources) -> Vec<String> {
    let declared: BTreeMap<String, Vec<String>> = s
        .manifest
        .get("features")
        .and_then(Value::as_table)
        .into_iter()
        .flatten()
        .map(|(name, list)| (name.clone(), texts(Some(list)).unwrap_or_default()))
        .collect();
    let empty = toml::Table::new();
    let have = record.get("features").and_then(Value::as_table);
    let have = have.unwrap_or(&empty);
    let mut out = Vec::new();
    for name in declared.keys().filter(|n| *n != "default") {
        match have.get(name) {
            None => out.push(format!("features lacks {name}")),
            Some(f) => out.extend(list(
                &format!("features.{name}.rune_kit"),
                texts(f.get("rune_kit")),
                &closure(&declared, name),
            )),
        }
    }
    for name in have.keys() {
        if name == "default" || !declared.contains_key(name) {
            out.push(format!("features.{name} is not a feature to record"));
        }
    }
    out
}

pub fn problems(record: &toml::Table, s: &Sources) -> Vec<String> {
    let mut out = Vec::new();
    let version = text(record, "version");
    let crate_version = text(&s.manifest, "package.version");
    if version != crate_version {
        out.push(format!(
            "version is {version}, Cargo.toml has {crate_version}"
        ));
    }
    out.extend(rune(record, s));
    out.extend(packages(record, s));
    out.extend(features(record, s));
    out.extend(theme(record, s));
    let (toolchain, msrv) = (text(record, "toolchain"), text(record, "msrv"));
    if toolchain != s.channel {
        out.push(format!(
            "toolchain {toolchain} differs from rust-toolchain.toml, which has {}",
            s.channel
        ));
    }
    let rust_version = text(&s.manifest, "package.rust-version");
    if msrv != rust_version {
        out.push(format!(
            "msrv {msrv} differs from the rust-version of Cargo.toml, {rust_version}"
        ));
    }
    if msrv != toolchain {
        out.push(format!("msrv {msrv} differs from toolchain {toolchain}"));
    }
    out
}
