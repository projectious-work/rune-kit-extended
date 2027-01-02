//! The companion packages under `crates/` (`companion_packages` in the specification, `WSC-029`).

use super::revision::sections;
use super::{Ctx, Violation};
use crate::files::{self, Entry, LINK_MESSAGE};
use std::collections::BTreeSet;

/// The folder that holds them.
const FOLDER: &str = "crates";
/// What the name of each package begins with.
const PREFIX: &str = "rune-kit-extended-";

/// One package.
pub struct Companion {
    /// Its folder relative to the root, such as `crates/sim`.
    pub dir: String,
    /// The name of the folder.
    name: String,
}

impl Companion {
    /// Whether it connects a source of data, so that it may use network and files (`RKA-101`).
    pub fn is_adapter(&self) -> bool {
        self.name.starts_with("adapter-")
    }

    /// Its manifest, relative to the root.
    pub fn manifest(&self) -> String {
        format!("{}/Cargo.toml", self.dir)
    }
}

/// The packages, sorted, and a violation for each entry that cannot be used.
pub fn companions(ctx: &Ctx) -> (Vec<Companion>, Vec<Violation>) {
    match files::entry(&ctx.root, FOLDER) {
        Entry::Missing => return (Vec::new(), Vec::new()),
        Entry::Link => return (Vec::new(), vec![Violation::in_file(FOLDER, LINK_MESSAGE)]),
        Entry::Unreadable(e) => return (Vec::new(), vec![unreadable(&e)]),
        Entry::Found(_) => {}
    }
    let names = std::fs::read_dir(ctx.root.join(FOLDER)).and_then(|entries| {
        entries
            .map(|e| Ok(e?.file_name().to_string_lossy().into_owned()))
            .collect::<std::io::Result<BTreeSet<_>>>()
    });
    let names = match names {
        Ok(names) => names,
        Err(e) => return (Vec::new(), vec![unreadable(&e.to_string())]),
    };
    let mut found = Vec::new();
    let mut out = Vec::new();
    for name in names {
        let dir = format!("{FOLDER}/{name}");
        match files::entry(&ctx.root, &format!("{dir}/Cargo.toml")) {
            Entry::Found(_) => found.push(Companion { dir, name }),
            Entry::Link => out.push(Violation::in_file(&dir, LINK_MESSAGE)),
            Entry::Missing => {
                out.push(Violation::in_file(&dir, "has no Cargo.toml"));
            }
            Entry::Unreadable(e) => {
                out.push(Violation::in_file(&dir, format!("cannot be read: {e}")));
            }
        }
    }
    (found, out)
}

fn unreadable(e: &str) -> Violation {
    Violation::in_file(FOLDER, format!("cannot be read: {e}"))
}

/// The part of `build-settings` for the packages: the members of the workspace, the manifests, and
/// that the crate depends on none of them but those that a feature of the architecture names.
pub fn settings(ctx: &Ctx, manifest: &toml::Table) -> Vec<Violation> {
    let (packages, mut out) = companions(ctx);
    let members: BTreeSet<String> = manifest
        .get("workspace")
        .and_then(|w| w.get("members")?.as_array())
        .into_iter()
        .flatten()
        .filter_map(toml::Value::as_str)
        .map(|m| m.trim_end_matches('/').to_string())
        .collect();
    let want: BTreeSet<String> = packages
        .iter()
        .map(|p| p.dir.clone())
        .chain(["xtask".to_string()])
        .collect();
    let mut root = |message: String| out.push(Violation::in_file("Cargo.toml", message));
    for missing in want.difference(&members) {
        root(format!("workspace.members lacks {missing}"));
    }
    for extra in members.difference(&want) {
        root(format!("workspace.members must not name {extra}"));
    }
    for (section, dependencies) in sections(manifest) {
        for (name, d) in dependencies {
            let package = d
                .get("package")
                .and_then(toml::Value::as_str)
                .unwrap_or(name);
            let planned = |f: &crate::catalog::Feature| f.dependencies.iter().any(|d| d == package);
            if package.starts_with(PREFIX) && !ctx.catalog.features.iter().any(planned) {
                root(format!(
                    "[{section}] {name}: the crate must not depend on a companion package"
                ));
            }
        }
    }
    for p in &packages {
        let rel = p.manifest();
        let messages = match files::read_toml(&ctx.root, &rel) {
            Ok(m) => manifest_messages(p, &m),
            Err(e) => vec![e],
        };
        out.extend(messages.into_iter().map(|m| Violation::in_file(&rel, m)));
    }
    out
}

fn manifest_messages(p: &Companion, m: &toml::Table) -> Vec<String> {
    let package = m.get("package").and_then(toml::Value::as_table);
    let value = |key: &str| package.and_then(|t| t.get(key));
    let mut out = Vec::new();
    let name = format!("{PREFIX}{}", p.name);
    if value("name").and_then(toml::Value::as_str) != Some(name.as_str()) {
        out.push(format!("package.name must be {name}"));
    }
    if value("publish").and_then(toml::Value::as_bool) != Some(false) {
        out.push("package.publish must be false".into());
    }
    let inherited = m.get("lints").and_then(|l| l.get("workspace")?.as_bool());
    if inherited != Some(true) {
        out.push("lints.workspace must be true".into());
    }
    out
}
