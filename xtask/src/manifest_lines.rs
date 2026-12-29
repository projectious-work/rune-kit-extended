//! The dependency lines of the feature catalog's `manifest`, such as
//! `rune = { git = rune_git, rev = rune_rev }`, read as TOML.

use crate::catalog::{FEATURE, strings, table};
use std::collections::BTreeMap;

/// What the placeholders in the lines stand for.
pub struct Revisions<'a> {
    /// `rune_git`.
    pub rune_git: &'a str,
    /// `rune_rev`, the pinned Rune revision.
    pub rune_rev: &'a str,
    /// `theme_rev`, the pinned commit of the theme.
    pub theme_rev: &'a str,
}

impl Revisions<'_> {
    fn fill(&self, line: &str) -> String {
        line.replace("rune_git", &format!("{:?}", self.rune_git))
            .replace("rune_rev", &format!("{:?}", self.rune_rev))
            .replace("theme_rev", &format!("{:?}", self.theme_rev))
    }
}

/// Parses the dependency lines of `manifest.dependencies` or `manifest.dev_dependencies`, such as
/// `rune = { git = rune_git, rev = rune_rev }`, after filling in the placeholders.
pub fn dependency_lines(
    manifest: &toml::Table,
    key: &str,
    revs: &Revisions<'_>,
) -> Result<toml::Table, String> {
    let what = format!("{FEATURE}: manifest.{key}");
    let mut out = toml::Table::new();
    for line in strings(manifest, key, &what)? {
        let filled = revs.fill(&line);
        let parsed: toml::Table = filled.parse().map_err(|e| format!("{what}: {line}: {e}"))?;
        out.extend(parsed);
    }
    Ok(out)
}

/// Parses `manifest.target_dev_dependencies`, whose lines are a table header and one dependency,
/// such as `[target.'cfg(unix)'.dev-dependencies] libc = "0.2"`.
pub fn target_dependency_lines(
    manifest: &toml::Table,
    revs: &Revisions<'_>,
) -> Result<BTreeMap<String, toml::Table>, String> {
    let what = format!("{FEATURE}: manifest.target_dev_dependencies");
    let mut out: BTreeMap<String, toml::Table> = BTreeMap::new();
    for line in strings(manifest, "target_dev_dependencies", &what)? {
        let filled = revs
            .fill(&line)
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
