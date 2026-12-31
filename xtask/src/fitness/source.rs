//! Fitness functions that scan source files (`scan` in the specification).

use super::companion;
use super::{Ctx, Failure, Outcome, SourceFile, Violation};
use crate::catalog::Catalog;
use crate::files::{self, FileText, LINK_MESSAGE};
use crate::scan::{self, Tok};
use std::collections::BTreeSet;

/// The module path of a file, such as `["view", "charts"]` for `src/view/charts.rs` or
/// `["view", "charts", "axis"]` for `src/view/charts/axis.rs`. Empty for `src/lib.rs`; the layer
/// alone for a layer file.
pub fn module_path(rel: &str) -> Vec<String> {
    let inner = rel
        .strip_prefix("src/")
        .unwrap_or(rel)
        .trim_end_matches(".rs");
    let mut parts: Vec<String> = inner.split('/').map(str::to_string).collect();
    if parts.last().is_some_and(|p| p == "mod" || p == "lib") {
        parts.pop();
    }
    parts
}

/// The catalog module of a module path such as `["view", "charts", "axis"]`: `view.charts`, where
/// the first part is the directory of a layer of the catalog. `None` for the crate root, layer
/// files and paths outside every layer.
fn module_at(catalog: &Catalog, path: &[String]) -> Option<String> {
    let layer = catalog.layer_of_dir(path.first()?)?;
    (path.len() >= 2).then(|| format!("{}.{}", layer.id, path[1]))
}

/// The catalog module a file belongs to, such as `view.charts`; `None` for the crate root and layer
/// files.
pub fn module_of(catalog: &Catalog, rel: &str) -> Option<String> {
    module_at(catalog, &module_path(rel))
}

/// The module that a path refers to, after resolving `crate`, `self` and `super` (`scan` in the
/// specification).
fn target_module(catalog: &Catalog, file_path: &[String], segments: &[String]) -> Option<String> {
    let mut base: Vec<String> = match segments.first().map(String::as_str) {
        Some("crate") => Vec::new(),
        Some("self" | "super") => file_path.to_vec(),
        _ => return None,
    };
    let mut rest = &segments[1..];
    if segments[0] == "super" {
        base.pop();
    }
    while let Some(first) = rest.first() {
        match first.as_str() {
            "super" => {
                base.pop();
            }
            "self" => {}
            _ => break,
        }
        rest = &rest[1..];
    }
    base.extend(rest.iter().cloned());
    module_at(catalog, &base)
}

/// `module-dependencies`: the use paths of each module file, and the catalog graph, which must be
/// acyclic (`RKA-005`).
pub fn module_dependencies(ctx: &Ctx) -> Outcome {
    let (files, mut out) = ctx.sources()?;
    out.extend(unknown_dependencies(&ctx.catalog));
    if let Some(cycle) = ctx.catalog.dependency_cycle() {
        out.push(Violation::in_file(
            crate::catalog::ARCHITECTURE,
            format!(
                "the module graph of depends_on and optional_depends_on has a cycle: {}",
                cycle.join(" -> ")
            ),
        ));
    }
    for f in files {
        let Some(own) = module_of(&ctx.catalog, &f.rel) else {
            continue;
        };
        let allowed = ctx
            .catalog
            .modules
            .get(&own)
            .map(|m| m.may_use.clone())
            .unwrap_or_default();
        let file_path = module_path(&f.rel);
        for p in scan::paths(&f.tokens) {
            if p.grouped && p.segments == ["crate"] {
                out.push(Violation::at(
                    &f.rel,
                    p.line,
                    "use crate::{...} hides the module it uses; name the module path",
                ));
                continue;
            }
            if p.grouped {
                continue;
            }
            if let Some(target) = target_module(&ctx.catalog, &file_path, &p.segments)
                && target != own
                && !allowed.contains(&target)
            {
                out.push(Violation::at(
                    &f.rel,
                    p.line,
                    format!("{own} uses {target}"),
                ));
            }
        }
    }
    Ok(dedup(out))
}

/// A name in `depends_on` or `optional_depends_on` that no `[[module]]` has would allow nothing
/// and hide a spelling mistake.
fn unknown_dependencies(catalog: &Catalog) -> Vec<Violation> {
    let mut out = Vec::new();
    for m in catalog.modules.values() {
        for name in m
            .may_use
            .iter()
            .filter(|n| !catalog.modules.contains_key(*n))
        {
            out.push(Violation::in_file(
                crate::catalog::ARCHITECTURE,
                format!("{} depends on {name}, which is not a module", m.id),
            ));
        }
    }
    out
}

fn dedup(mut v: Vec<Violation>) -> Vec<Violation> {
    let mut seen = BTreeSet::new();
    v.retain(|x| seen.insert((x.path.clone(), x.line, x.message.clone())));
    v
}

/// The dependency names of a manifest (`crate_names`): its `[dependencies]` and
/// `[dev-dependencies]` and those of every `[target.<cfg>]`, with `-` replaced by `_`.
fn manifest_crate_names(manifest: &toml::Table) -> BTreeSet<String> {
    let mut tables: Vec<&toml::Table> = vec![manifest];
    if let Some(targets) = manifest.get("target").and_then(toml::Value::as_table) {
        tables.extend(targets.values().filter_map(toml::Value::as_table));
    }
    let mut names = BTreeSet::new();
    for t in tables {
        for section in ["dependencies", "dev-dependencies"] {
            if let Some(deps) = t.get(section).and_then(toml::Value::as_table) {
                names.extend(deps.keys().map(|k| k.replace('-', "_")));
            }
        }
    }
    names
}

/// `model-without-rune`.
pub fn model_without_rune(ctx: &Ctx) -> Outcome {
    let model = ctx.catalog.layer("model").ok_or(Failure::Setup(format!(
        "{}: no [[layer]] model",
        crate::catalog::ARCHITECTURE
    )))?;
    let allowed: BTreeSet<String> = model.may_use.iter().map(|n| n.replace('-', "_")).collect();
    let (files, mut out) = ctx.sources()?;
    let deps = match files::read_toml(&ctx.root, "Cargo.toml") {
        Ok(manifest) => manifest_crate_names(&manifest),
        Err(e) => {
            out.push(Violation::in_file("Cargo.toml", e));
            BTreeSet::new()
        }
    };
    for f in files.iter().filter(|f| f.rel.starts_with(&model.path)) {
        for p in scan::paths(&f.tokens) {
            let first = &p.segments[0];
            if deps.contains(first) && !allowed.contains(first) {
                out.push(Violation::at(
                    &f.rel,
                    p.line,
                    format!("{first} is not allowed in the model layer"),
                ));
            }
        }
    }
    Ok(dedup(out))
}

fn outside(rel: &str, dir_or_file: &str) -> bool {
    rel != format!("{dir_or_file}.rs") && !rel.starts_with(&format!("{dir_or_file}/"))
}

/// Whether `segments` holds `a` directly followed by `b`.
fn has_pair(segments: &[String], a: &str, b: impl Fn(&str) -> bool) -> bool {
    segments.windows(2).any(|w| w[0] == a && b(&w[1]))
}

/// Calls `f` with each path of the files that `keep` accepts, groups expanded.
fn each_path(
    files: &[SourceFile],
    keep: impl Fn(&str) -> bool,
    mut f: impl FnMut(&str, &scan::Path),
) {
    for file in files.iter().filter(|s| keep(&s.rel)) {
        for p in scan::paths(&file.tokens).iter().filter(|p| !p.grouped) {
            f(&file.rel, p);
        }
    }
}

/// Whether the identifier is a call of Rune's `canvas` or `canvas_with` or a use of its `Shape`. A module, a field, a
/// variant or a value may have these names.
fn draws(tokens: &[scan::Token], at: usize) -> bool {
    let before = at.checked_sub(1).and_then(|i| tokens.get(i));
    let part = before.is_some_and(|t| matches!(t.tok, scan::Tok::PathSep | scan::Tok::Punct('.')))
        || before.and_then(scan::Token::ident) == Some("fn");
    let next = tokens.get(at + 1).map(|t| &t.tok);
    match tokens[at].ident() {
        Some("canvas" | "canvas_with") => !part && next == Some(&scan::Tok::Punct('(')),
        Some("Shape") => !part && next == Some(&scan::Tok::PathSep),
        _ => false,
    }
}

/// `render-boundary`.
pub fn render_boundary(ctx: &Ctx) -> Outcome {
    let (files, mut out) = ctx.sources()?;
    let keep = |r: &str| outside(r, "src/view/render");
    for file in files.iter().filter(|s| keep(&s.rel)) {
        for (at, tok) in file.tokens.iter().enumerate() {
            let Some(name) = tok.ident() else { continue };
            let banned = matches!(name, "clip_rounded" | "on_wheel" | "wheel_event")
                || name.starts_with("on_pointer")
                || draws(&file.tokens, at);
            if banned {
                out.push(Violation::at(
                    &file.rel,
                    tok.line,
                    format!("{name} is allowed only in view.render"),
                ));
            }
        }
    }
    each_path(&files, keep, |rel, p| {
        for name in ["canvas", "canvas_with", "Shape"] {
            if has_pair(&p.segments, "rune", |b| b == name) {
                out.push(Violation::at(
                    rel,
                    p.line,
                    format!("{name} is allowed only in view.render"),
                ));
            }
        }
        if has_pair(&p.segments, "text", |b| b == "measure") {
            out.push(Violation::at(
                rel,
                p.line,
                "text::measure is allowed only in view.render",
            ));
        }
    });
    Ok(dedup(out))
}

/// `no-literal-color`.
pub fn no_literal_color(ctx: &Ctx) -> Outcome {
    let (files, mut out) = ctx.sources()?;
    each_path(
        &files,
        |r| outside(r, "src/view/tokens") && outside(r, "src/view/themes"),
        |rel, p| {
            let literal = |c: &str| {
                matches!(c, "hex" | "srgb" | "srgba" | "srgba_u8") || c.starts_with("oklch")
            };
            for w in p.segments.windows(2) {
                if w[0] == "Color" && literal(&w[1]) {
                    out.push(Violation::at(
                        rel,
                        p.line,
                        format!("Color::{} is a literal color; use a token", w[1]),
                    ));
                }
            }
        },
    );
    Ok(dedup(out))
}

/// `no-ambient-access`: on the expanded paths, so that `use std::{fs, env};` counts.
pub fn no_ambient_access(ctx: &Ctx) -> Outcome {
    let (mut files, mut out) = ctx.sources()?;
    let (companions, problems) = companion::companions(ctx);
    out.extend(problems);
    for c in companions.iter().filter(|c| !c.is_adapter()) {
        let (found, problems) = ctx.sources_of(&format!("{}/src", c.dir))?;
        files.extend(found);
        out.extend(problems);
    }
    each_path(
        &files,
        |_| true,
        |rel, p| {
            if let [first, second, ..] = p.segments.as_slice()
                && first == "std"
                && matches!(second.as_str(), "fs" | "net" | "process" | "thread" | "env")
            {
                out.push(Violation::at(
                    rel,
                    p.line,
                    format!("std::{second} is not allowed in the library"),
                ));
            }
            for clock in ["SystemTime", "Instant"] {
                if has_pair(&p.segments, clock, |b| b == "now") {
                    out.push(Violation::at(
                        rel,
                        p.line,
                        format!("{clock}::now reads the clock; take the time as input"),
                    ));
                }
            }
        },
    );
    Ok(dedup(out))
}

/// The index of the `use` of a `pub use` or `pub(...) use` that starts at `i`, if one does.
fn pub_use_at(t: &[scan::Token], i: usize) -> Option<usize> {
    if t[i].ident() != Some("pub") {
        return None;
    }
    let mut j = i + 1;
    if t.get(j).map(|x| &x.tok) == Some(&Tok::Punct('(')) {
        while j < t.len() && t[j].tok != Tok::Punct(')') {
            j += 1;
        }
        j += 1;
    }
    (t.get(j).and_then(scan::Token::ident) == Some("use")).then_some(j)
}

/// `no-glob-reexport`: a glob anywhere in the `pub use`, groups expanded, as in
/// `pub use rune_kit::{self, *};`.
pub fn no_glob_reexport(ctx: &Ctx) -> Outcome {
    let (files, mut out) = ctx.sources()?;
    for f in &files {
        let t = &f.tokens;
        for i in 0..t.len() {
            let Some(j) = pub_use_at(t, i) else { continue };
            let end = (j..t.len())
                .find(|&e| t[e].tok == Tok::Punct(';'))
                .unwrap_or(t.len());
            for p in scan::paths(&t[j + 1..end]).iter().filter(|p| p.glob) {
                let first = p.segments.first().map(String::as_str).unwrap_or_default();
                if first == "rune" || first == "rune_kit" {
                    out.push(Violation::at(
                        &f.rel,
                        t[i].line,
                        format!("pub use {first}::...::* re-exports with a glob"),
                    ));
                }
            }
        }
    }
    Ok(dedup(out))
}

/// `no-unsafe`.
pub fn no_unsafe(ctx: &Ctx) -> Outcome {
    let (companions, mut out) = companion::companions(ctx);
    let roots = companions.iter().map(|c| format!("{}/src/lib.rs", c.dir));
    for rel in ["src/lib.rs".to_string()].into_iter().chain(roots) {
        let problem = match files::read_rel(&ctx.root, &rel) {
            FileText::Text(raw) => {
                let compact: String = scan::strip(&raw)
                    .chars()
                    .filter(|c| !c.is_whitespace())
                    .collect();
                if compact.contains("#![forbid(unsafe_code)]") {
                    continue;
                }
                "#![forbid(unsafe_code)] is missing".to_string()
            }
            FileText::Unreadable(e) => format!("cannot be read: {e}"),
            FileText::Missing => "the crate root is missing".to_string(),
            FileText::Link => LINK_MESSAGE.to_string(),
        };
        out.push(Violation::in_file(&rel, problem));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    fn catalog() -> Catalog {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap();
        crate::catalog::load(root).unwrap()
    }

    #[test]
    fn target_dependencies_are_crate_names() {
        let m: toml::Table = "[dependencies]\nrune-kit = \"1\"\n[target.'cfg(unix)'.dependencies]\nlibc = \"0.2\"\n[target.'cfg(windows)'.dev-dependencies]\nwin-api = \"1\"\n"
            .parse()
            .unwrap();
        let names = manifest_crate_names(&m);
        assert!(
            names.contains("rune_kit") && names.contains("libc") && names.contains("win_api"),
            "{names:?}"
        );
    }

    #[test]
    fn paths_resolve_to_modules() {
        let c = catalog();
        let target_module = |f: &[String], p: &[String]| super::target_module(&c, f, p);
        let module_of = |r: &str| super::module_of(&c, r);
        let charts = s(&["view", "charts"]);
        assert_eq!(
            target_module(&charts, &s(&["crate", "view", "grid", "X"])),
            Some("view.grid".into())
        );
        assert_eq!(
            target_module(&charts, &s(&["super", "grid", "X"])),
            Some("view.grid".into())
        );
        assert_eq!(
            target_module(&charts, &s(&["self", "axis"])),
            Some("view.charts".into())
        );
        let nested = s(&["view", "charts", "axis"]);
        assert_eq!(
            target_module(&nested, &s(&["super", "Y"])),
            Some("view.charts".into())
        );
        assert_eq!(
            target_module(&nested, &s(&["super", "super", "grid"])),
            Some("view.grid".into())
        );
        assert_eq!(target_module(&charts, &s(&["rune", "El"])), None);
        assert_eq!(
            module_of("src/view/charts/axis.rs"),
            Some("view.charts".into())
        );
        assert_eq!(module_of("src/view/mod.rs"), None);
    }
}
