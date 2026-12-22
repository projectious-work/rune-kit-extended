//! The dependency lines of the feature catalog's `manifest`, such as
//! `rune = { git = rune_git, rev = rune_rev }`, read as TOML.

use crate::catalog::{FEATURE, strings, table};
use std::collections::BTreeMap;

/// Parses the dependency lines of `manifest.dependencies` or `manifest.dev_dependencies`, such as
/// `rune = { git = rune_git, rev = rune_rev }`, after filling in `rune_git` and `rune_rev`.
pub fn dependency_lines(
    manifest: &toml::Table,
    key: &str,
    git: &str,
    rev: &str,
) -> Result<toml::Table, String> {
    let what = format!("{FEATURE}: manifest.{key}");
    let mut out = toml::Table::new();
    for line in strings(manifest, key, &what)? {
        let filled = line
            .replace("rune_git", &format!("{git:?}"))
            .replace("rune_rev", &format!("{rev:?}"));
        let parsed: toml::Table = filled.parse().map_err(|e| format!("{what}: {line}: {e}"))?;
        out.extend(parsed);
    }
    Ok(out)
}

/// Parses `manifest.target_dev_dependencies`, whose lines are a table header and one dependency,
/// such as `[target.'cfg(unix)'.dev-dependencies] libc = "0.2"`.
pub fn target_dependency_lines(
    manifest: &toml::Table,
    git: &str,
    rev: &str,
) -> Result<BTreeMap<String, toml::Table>, String> {
    let what = format!("{FEATURE}: manifest.target_dev_dependencies");
    let mut out: BTreeMap<String, toml::Table> = BTreeMap::new();
    for line in strings(manifest, "target_dev_dependencies", &what)? {
        let filled = line
            .replace("rune_git", &format!("{git:?}"))
            .replace("rune_rev", &format!("{rev:?}"))
            .replacen(".dev-dependencies] ", ".dev-dependencies]\n", 1);
        let parsed: toml::Table = filled.parse().map_err(|e| format!("{what}: {line}: {e}"))?;
        for (cfg, t) in table(&parsed, "target", &what)? {
            let deps = t.get("dev-dependencies").and_then(toml::Value::as_table);
            let deps = deps.ok_or(format!("{what}: {line}: no dev-dependencies"))?;
            out.entry(cfg.clone()).or_default().extend(deps.clone());
        }
    }
    Ok(out)
}
