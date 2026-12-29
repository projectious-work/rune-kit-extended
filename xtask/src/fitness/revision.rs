//! `one-rune-revision`: every Rune dependency and every locked Rune package has the revision that
//! `[dependencies] rune` pins (`WSC-027`, `RKA-009`).

use super::{Ctx, Outcome, Violation};
use crate::catalog::is_revision;
use crate::files;

/// The dependency sections of a manifest, each with its name: the three kinds, the same per
/// target, and the workspace's.
pub(super) fn sections(m: &toml::Table) -> Vec<(String, &toml::Table)> {
    let kinds = ["dependencies", "dev-dependencies", "build-dependencies"];
    let targets = m.get("target").and_then(toml::Value::as_table);
    let mut found: Vec<(String, Option<&toml::Value>)> = kinds
        .iter()
        .map(|kind| (kind.to_string(), m.get(*kind)))
        .collect();
    for (cfg, t) in targets.into_iter().flatten() {
        for kind in kinds {
            found.push((format!("target.'{cfg}'.{kind}"), t.get(kind)));
        }
    }
    found.push((
        "workspace.dependencies".to_string(),
        m.get("workspace").and_then(|w| w.get("dependencies")),
    ));
    found
        .into_iter()
        .filter_map(|(name, v)| Some((name, v?.as_table()?)))
        .collect()
}

/// Whether `url` names the repository `git`, also with a final `/` or `.git`.
fn same_repository(url: &str, git: &str) -> bool {
    let trim = |u: &str| {
        let u = u.trim_end_matches('/');
        u.strip_suffix(".git").unwrap_or(u).to_string()
    };
    trim(url) == trim(git)
}

/// What is wrong with the `rev` of one dependency.
fn revision_problem(rev: Option<&str>, pinned: &str) -> Option<String> {
    match rev {
        None => Some("has no rev".into()),
        Some(r) if !is_revision(r) => Some(format!(
            "rev {r} is not a full hash of 40 lowercase hexadecimal digits"
        )),
        Some(r) if r != pinned => Some(format!("rev {r} is not the pinned revision {pinned}")),
        Some(_) => None,
    }
}

fn manifest_violations(ctx: &Ctx, manifest: &toml::Table) -> Vec<String> {
    let (git, pinned) = (&ctx.catalog.rune_git, &ctx.catalog.rune_rev);
    let mut out = Vec::new();
    for (section, deps) in sections(manifest) {
        for (name, d) in deps {
            let url = d.get("git").and_then(toml::Value::as_str);
            if !url.is_some_and(|u| same_repository(u, git)) {
                continue;
            }
            let rev = d.get("rev").and_then(toml::Value::as_str);
            if let Some(problem) = revision_problem(rev, pinned) {
                out.push(format!("[{section}] {name}: {problem}"));
            }
        }
    }
    if out.is_empty() && !is_revision(pinned) {
        out.push("[dependencies] rune pins no full revision".into());
    }
    out
}

fn lock_violations(ctx: &Ctx, lock: &toml::Table) -> Vec<String> {
    let prefix = format!("git+{}", ctx.catalog.rune_git);
    let pinned = &ctx.catalog.rune_rev;
    let want = format!("#{pinned}");
    let mut found = 0;
    let mut out = Vec::new();
    let packages = lock.get("package").and_then(toml::Value::as_array);
    for p in packages.into_iter().flatten() {
        let text = |key| p.get(key).and_then(toml::Value::as_str).unwrap_or_default();
        let (name, source) = (text("name"), text("source"));
        if source.starts_with(&prefix) {
            found += 1;
            // Without a pinned revision there is nothing to compare with; the manifest says so.
            if is_revision(pinned) && !source.ends_with(&want) {
                out.push(format!("{name} comes from {source}, not {want}"));
            }
        }
    }
    if found == 0 {
        out.push(format!("no package comes from {prefix}"));
    }
    out
}

/// `one-rune-revision`.
pub fn one_rune_revision(ctx: &Ctx) -> Outcome {
    type Check = fn(&Ctx, &toml::Table) -> Vec<String>;
    let inputs: [(&str, Check); 2] = [
        ("Cargo.toml", manifest_violations),
        ("Cargo.lock", lock_violations),
    ];
    let (companions, mut out) = super::companion::companions(ctx);
    let own = inputs.map(|(rel, check)| (rel.to_string(), check));
    let theirs = companions
        .iter()
        .map(|c| (c.manifest(), manifest_violations as Check));
    for (rel, check) in own.into_iter().chain(theirs) {
        let messages = match files::read_toml(&ctx.root, &rel) {
            Ok(t) => check(ctx, &t),
            Err(e) => vec![e],
        };
        out.extend(messages.into_iter().map(|m| Violation::in_file(&rel, m)));
    }
    Ok(out)
}
