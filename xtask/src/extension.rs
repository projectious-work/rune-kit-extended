//! Fitness functions that other frozen feature specifications define (`extension_fitness`,
//! `WSC-025`).

use crate::files::{self, Entry};
use std::collections::BTreeSet;
use std::path::Path;

/// The folder of the specifications, relative to the root.
const SPECS: &str = "docs/specs";
/// The specification whose own functions are `[[fitness]]` of the feature catalog.
const OWN_SLUG: &str = "workspace-and-checks";

/// A fitness function of another specification.
#[derive(Debug, Clone)]
pub struct Extension {
    /// Identity, unique among all fitness functions.
    pub id: String,
    /// The first roadmap item of its specification.
    pub roadmap: String,
}

/// The names of the folders in `rel`, sorted.
fn folders(root: &Path, rel: &str) -> Result<Vec<String>, String> {
    let io = |e: std::io::Error| format!("{rel}: {e}");
    match files::entry(root, rel) {
        Entry::Found(_) => {}
        Entry::Link => return Err(format!("{rel}: {}", files::LINK_MESSAGE)),
        Entry::Missing => return Err(format!("{rel}: the folder is missing")),
        Entry::Unreadable(e) => return Err(format!("{rel}: {e}")),
    }
    let mut out = Vec::new();
    for e in std::fs::read_dir(root.join(rel)).map_err(io)? {
        let e = e.map_err(io)?;
        let kind = e.file_type().map_err(io)?;
        let name = e.file_name().to_string_lossy().into_owned();
        if kind.is_symlink() {
            return Err(format!("{rel}/{name}: {}", files::LINK_MESSAGE));
        }
        if kind.is_dir() {
            out.push(name);
        }
    }
    out.sort();
    Ok(out)
}

/// The TOML file `rel`, or `None` when there is none.
fn optional_toml(root: &Path, rel: &str) -> Result<Option<toml::Table>, String> {
    if matches!(files::entry(root, rel), Entry::Missing) {
        return Ok(None);
    }
    files::read_toml(root, rel)
        .map(Some)
        .map_err(|e| format!("{rel}: {e}"))
}

/// The folder and `SPEC.toml` of the highest frozen version of `slug`.
fn frozen(root: &Path, slug: &str) -> Result<Option<(String, toml::Table)>, String> {
    let dir = format!("{SPECS}/{slug}");
    let mut versions: Vec<(u32, String)> = folders(root, &dir)?
        .into_iter()
        .filter_map(|v| Some((v.strip_prefix('v')?.parse().ok()?, v)))
        .collect();
    versions.sort();
    for (_, version) in versions.into_iter().rev() {
        let at = format!("{dir}/{version}");
        let spec = optional_toml(root, &format!("{at}/SPEC.toml"))?;
        if let Some(spec) = spec
            && spec.get("status").and_then(toml::Value::as_str) == Some("frozen")
        {
            return Ok(Some((at, spec)));
        }
    }
    Ok(None)
}

/// The identities of the `[[fitness]]` tables of one specification folder.
fn identities(root: &Path, at: &str) -> Result<Vec<String>, String> {
    let file = format!("{at}/interfaces.toml");
    let Some(catalog) = optional_toml(root, &file)? else {
        return Ok(Vec::new());
    };
    let Some(list) = catalog.get("fitness") else {
        return Ok(Vec::new());
    };
    let bad = || format!("{file}: every [[fitness]] needs the texts id and rule");
    let text = |t: &toml::Value, key: &str| {
        t.get(key)
            .and_then(toml::Value::as_str)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    };
    list.as_array()
        .ok_or_else(bad)?
        .iter()
        .map(|t| {
            text(t, "rule").ok_or_else(bad)?;
            text(t, "id").ok_or_else(bad)
        })
        .collect()
}

/// The functions of every frozen feature specification, by slug and then in the order of its table.
/// `own` holds the identities of the feature catalog, which no other specification may take.
pub fn load(root: &Path, own: &[String]) -> Result<Vec<Extension>, String> {
    let mut taken: BTreeSet<String> = own.iter().cloned().collect();
    let mut out = Vec::new();
    for slug in folders(root, SPECS)? {
        if slug == OWN_SLUG {
            continue;
        }
        let Some((at, spec)) = frozen(root, &slug)? else {
            continue;
        };
        if spec.get("kind").and_then(toml::Value::as_str) != Some("feature") {
            continue;
        }
        for id in identities(root, &at)? {
            let roadmap = spec
                .get("roadmap")
                .and_then(|r| r.get(0))
                .and_then(toml::Value::as_str)
                .ok_or(format!("{at}/SPEC.toml: no roadmap item for {id}"))?;
            if !taken.insert(id.clone()) {
                return Err(format!(
                    "{at}/interfaces.toml: the fitness function {id} is defined twice"
                ));
            }
            out.push(Extension {
                id,
                roadmap: roadmap.to_string(),
            });
        }
    }
    Ok(out)
}
