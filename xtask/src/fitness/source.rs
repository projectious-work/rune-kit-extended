//! Fitness functions that scan source files (`scan` in the specification).

use super::{Ctx, SourceFile, Violation};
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

/// The catalog module a file belongs to, such as `view.charts`; `None` for the crate root and layer
/// files.
pub fn module_of(rel: &str) -> Option<String> {
    let p = module_path(rel);
    (p.len() >= 2).then(|| format!("{}.{}", p[0], p[1]))
}

/// The module that a path refers to, after resolving `crate`, `self` and `super` (`scan` in the
/// specification).
fn target_module(file_path: &[String], segments: &[String]) -> Option<String> {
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
    (base.len() >= 2 && (base[0] == "model" || base[0] == "view"))
        .then(|| format!("{}.{}", base[0], base[1]))
}

/// `module-dependencies`.
pub fn module_dependencies(ctx: &Ctx) -> Result<Vec<Violation>, String> {
    let mut out = Vec::new();
    for f in ctx.sources()? {
        let Some(own) = module_of(&f.rel) else {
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
            if let Some(target) = target_module(&file_path, &p.segments)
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

fn dedup(mut v: Vec<Violation>) -> Vec<Violation> {
    let mut seen = BTreeSet::new();
    v.retain(|x| seen.insert((x.path.clone(), x.line, x.message.clone())));
    v
}

/// Names of the crate's dependencies as they appear in paths: `-` replaced by `_`.
fn dependency_names(ctx: &Ctx) -> Result<BTreeSet<String>, String> {
    let text = std::fs::read_to_string(ctx.root.join("Cargo.toml"))
        .map_err(|e| format!("Cargo.toml: {e}"))?;
    let t: toml::Table = text.parse().map_err(|e| format!("Cargo.toml: {e}"))?;
    let mut names = BTreeSet::new();
    for section in ["dependencies", "dev-dependencies"] {
        if let Some(deps) = t.get(section).and_then(toml::Value::as_table) {
            names.extend(deps.keys().map(|k| k.replace('-', "_")));
        }
    }
    Ok(names)
}

/// `model-without-rune`.
pub fn model_without_rune(ctx: &Ctx) -> Result<Vec<Violation>, String> {
    let deps = dependency_names(ctx)?;
    let allowed: BTreeSet<String> = ctx
        .catalog
        .layer_may_use
        .get("model")
        .map(|s| s.iter().map(|n| n.replace('-', "_")).collect())
        .unwrap_or_default();
    let mut out = Vec::new();
    for f in ctx.sources()? {
        if module_path(&f.rel).first().map(String::as_str) != Some("model") {
            continue;
        }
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

fn each_token(
    files: &[SourceFile],
    keep: impl Fn(&str) -> bool,
    mut f: impl FnMut(&SourceFile, usize),
) {
    for file in files.iter().filter(|s| keep(&s.rel)) {
        for i in 0..file.tokens.len() {
            f(file, i);
        }
    }
}

fn pair(file: &SourceFile, i: usize, a: &str) -> Option<String> {
    let t = &file.tokens;
    (t[i].ident() == Some(a) && t.get(i + 1).map(|x| &x.tok) == Some(&Tok::PathSep))
        .then(|| {
            t.get(i + 2)
                .and_then(scan::Token::ident)
                .map(str::to_string)
        })
        .flatten()
}

/// `render-boundary`.
pub fn render_boundary(ctx: &Ctx) -> Result<Vec<Violation>, String> {
    let files = ctx.sources()?;
    let mut out = Vec::new();
    each_token(
        &files,
        |r| outside(r, "src/view/render"),
        |file, i| {
            let tok = &file.tokens[i];
            let Some(name) = tok.ident() else { return };
            let banned = matches!(
                name,
                "canvas" | "Shape" | "clip_rounded" | "on_wheel" | "wheel_event"
            ) || name.starts_with("on_pointer");
            if banned {
                out.push(Violation::at(
                    &file.rel,
                    tok.line,
                    format!("{name} is allowed only in view.render"),
                ));
            }
            if pair(file, i, "text").as_deref() == Some("measure") {
                out.push(Violation::at(
                    &file.rel,
                    tok.line,
                    "text::measure is allowed only in view.render",
                ));
            }
        },
    );
    Ok(out)
}

/// `no-literal-color`.
pub fn no_literal_color(ctx: &Ctx) -> Result<Vec<Violation>, String> {
    let files = ctx.sources()?;
    let mut out = Vec::new();
    each_token(
        &files,
        |r| outside(r, "src/view/tokens"),
        |file, i| {
            if let Some(ctor) = pair(file, i, "Color")
                && (matches!(ctor.as_str(), "hex" | "srgb" | "srgba" | "srgba_u8")
                    || ctor.starts_with("oklch"))
            {
                let line = file.tokens[i].line;
                out.push(Violation::at(
                    &file.rel,
                    line,
                    format!("Color::{ctor} is a literal color; use a token"),
                ));
            }
        },
    );
    Ok(out)
}

/// `no-ambient-access`.
pub fn no_ambient_access(ctx: &Ctx) -> Result<Vec<Violation>, String> {
    let files = ctx.sources()?;
    let mut out = Vec::new();
    each_token(
        &files,
        |_| true,
        |file, i| {
            let line = file.tokens[i].line;
            if let Some(m) = pair(file, i, "std")
                && matches!(m.as_str(), "fs" | "net" | "process" | "thread" | "env")
            {
                out.push(Violation::at(
                    &file.rel,
                    line,
                    format!("std::{m} is not allowed in the library"),
                ));
            }
            for clock in ["SystemTime", "Instant"] {
                if pair(file, i, clock).as_deref() == Some("now") {
                    out.push(Violation::at(
                        &file.rel,
                        line,
                        format!("{clock}::now reads the clock; take the time as input"),
                    ));
                }
            }
        },
    );
    Ok(out)
}

/// `no-glob-reexport`.
pub fn no_glob_reexport(ctx: &Ctx) -> Result<Vec<Violation>, String> {
    let mut out = Vec::new();
    for f in ctx.sources()? {
        let t = &f.tokens;
        for i in 0..t.len() {
            if t[i].ident() != Some("pub") {
                continue;
            }
            let mut j = i + 1;
            if t.get(j).map(|x| &x.tok) == Some(&Tok::Punct('(')) {
                while j < t.len() && t[j].tok != Tok::Punct(')') {
                    j += 1;
                }
                j += 1;
            }
            if t.get(j).and_then(scan::Token::ident) != Some("use") {
                continue;
            }
            let mut k = j + 1;
            if t.get(k).map(|x| &x.tok) == Some(&Tok::PathSep) {
                k += 1;
            }
            let first = t.get(k).and_then(scan::Token::ident).unwrap_or_default();
            let end = (k..t.len())
                .find(|&e| t[e].tok == Tok::Punct(';'))
                .unwrap_or(t.len());
            let glob = end > 0 && t[end - 1].tok == Tok::Punct('*');
            if (first == "rune" || first == "rune_kit") && glob {
                out.push(Violation::at(
                    &f.rel,
                    t[i].line,
                    format!("pub use {first}::...::* re-exports with a glob"),
                ));
            }
        }
    }
    Ok(out)
}

/// `no-unsafe`.
pub fn no_unsafe(ctx: &Ctx) -> Result<Vec<Violation>, String> {
    let raw = std::fs::read_to_string(ctx.root.join("src/lib.rs"))
        .map_err(|e| format!("src/lib.rs: {e}"))?;
    let compact: String = scan::strip(&raw)
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    Ok(if compact.contains("#![forbid(unsafe_code)]") {
        Vec::new()
    } else {
        vec![Violation::in_file(
            "src/lib.rs",
            "#![forbid(unsafe_code)] is missing",
        )]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn paths_resolve_to_modules() {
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
