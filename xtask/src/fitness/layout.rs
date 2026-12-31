//! `module-layout`: each catalog module has its file and compile condition (`WSC-005`, `WSC-006`).

use super::{Ctx, Outcome, Violation};
use crate::catalog::Layer;
use crate::files::{self, Entry, FileText, LINK_MESSAGE, read_rel};
use std::collections::BTreeSet;

/// The attribute that `module_layout` requires for `module`, or `None` when it is always compiled.
pub fn expected_attribute(ctx: &Ctx, module: &str) -> Option<String> {
    if ctx.catalog.always_compiled.contains(module) {
        return None;
    }
    let f = ctx.catalog.features_listing(module);
    Some(match f.as_slice() {
        [one] => format!("#[cfg(feature = \"{one}\")]"),
        many => format!(
            "#[cfg(any({}))]",
            many.iter()
                .map(|x| format!("feature = \"{x}\""))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    })
}

fn squash(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

/// The attribute that ends right before the end of `lines`, as one line; rustfmt breaks a long one
/// over several. Without an attribute, the last line.
fn attribute_before(lines: &[&str]) -> String {
    let last = lines.last().map(|l| l.trim()).unwrap_or_default();
    if last != "))]" {
        return last.to_string();
    }
    let start = lines
        .iter()
        .rposition(|l| l.trim().starts_with("#["))
        .unwrap_or(lines.len() - 1);
    let joined: String = lines[start..].iter().map(|l| l.trim()).collect();
    joined.replace(",))]", "))]")
}

/// The `pub mod` lines of a layer file: checks each against the catalog and returns the modules
/// declared.
fn declarations(
    ctx: &Ctx,
    layer: &Layer,
    text: &str,
    out: &mut Vec<Violation>,
) -> BTreeSet<String> {
    let layer_rel = layer.file();
    let lines: Vec<&str> = text.lines().collect();
    let mut declared = BTreeSet::new();
    for (i, line) in lines.iter().enumerate() {
        let t = line.trim();
        let Some(name) = t.strip_prefix("pub mod ").and_then(|r| r.strip_suffix(';')) else {
            continue;
        };
        let id = format!("{}.{}", layer.id, name.trim());
        declared.insert(id.clone());
        if !ctx.catalog.modules.contains_key(&id) {
            out.push(Violation::at(
                &layer_rel,
                i + 1,
                format!("{id} is not a module of the catalog"),
            ));
            continue;
        }
        let before = attribute_before(&lines[..i]);
        let found = before.starts_with("#[cfg").then(|| squash(&before));
        let want = expected_attribute(ctx, &id);
        if found != want.as_deref().map(squash) {
            let msg = match want {
                Some(w) => format!("{id} needs {w}"),
                None => format!("{id} is always compiled and takes no cfg attribute"),
            };
            out.push(Violation::at(&layer_rel, i + 1, msg));
        }
    }
    declared
}

/// `module-layout`, for each layer of the catalog's `[[layer]]`.
pub fn module_layout(ctx: &Ctx) -> Outcome {
    let mut out = Vec::new();
    for layer in &ctx.catalog.layers {
        let layer_rel = layer.file();
        let declared = match read_rel(&ctx.root, &layer_rel) {
            FileText::Text(text) => declarations(ctx, layer, &text, &mut out),
            FileText::Missing => {
                out.push(Violation::in_file(&layer_rel, "the layer file is missing"));
                BTreeSet::new()
            }
            FileText::Link => {
                out.push(Violation::in_file(&layer_rel, LINK_MESSAGE));
                BTreeSet::new()
            }
            FileText::Unreadable(e) => {
                out.push(Violation::in_file(
                    &layer_rel,
                    format!("cannot be read: {e}"),
                ));
                BTreeSet::new()
            }
        };
        for m in ctx
            .catalog
            .modules
            .values()
            .filter(|m| m.layer() == layer.id)
        {
            let file = format!("{}{}.rs", layer.path, m.name());
            match read_rel(&ctx.root, &file) {
                FileText::Missing => out.push(Violation::in_file(
                    &file,
                    format!("file of module {} is missing", m.id),
                )),
                FileText::Link => out.push(Violation::in_file(&file, LINK_MESSAGE)),
                FileText::Unreadable(e) => {
                    out.push(Violation::in_file(&file, format!("cannot be read: {e}")));
                }
                FileText::Text(text) => {
                    if !text.trim_start().starts_with("//!") {
                        out.push(Violation::at(
                            &file,
                            1,
                            "the file must begin with a //! module comment",
                        ));
                    }
                }
            }
            if !declared.contains(&m.id) {
                out.push(Violation::in_file(
                    &layer_rel,
                    format!("pub mod {}; is missing", m.name()),
                ));
            }
        }
        out.extend(stray_files(ctx, layer));
    }
    Ok(out)
}

/// Files or directories under a layer that belong to no catalog module. A layer directory that is
/// missing or linked has none; the missing and linked files are reported above.
fn stray_files(ctx: &Ctx, layer: &Layer) -> Vec<Violation> {
    let rel = layer.path.trim_end_matches('/');
    let unreadable = |e: String| {
        vec![Violation::in_file(
            &layer.path,
            format!("cannot be read: {e}"),
        )]
    };
    match files::entry(&ctx.root, rel) {
        Entry::Found(_) => {}
        Entry::Missing | Entry::Link => return Vec::new(),
        Entry::Unreadable(e) => return unreadable(e),
    }
    let names = std::fs::read_dir(ctx.root.join(rel)).and_then(|entries| {
        entries
            .map(|e| Ok(e?.file_name().to_string_lossy().into_owned()))
            .collect::<std::io::Result<Vec<_>>>()
    });
    let names = match names {
        Ok(names) => names,
        Err(e) => return unreadable(e.to_string()),
    };
    let mut out = Vec::new();
    for name in names {
        let stem = name.strip_suffix(".rs").unwrap_or(&name).to_string();
        if stem == "mod" {
            continue;
        }
        let id = format!("{}.{stem}", layer.id);
        if !ctx.catalog.modules.contains_key(&id) {
            out.push(Violation::in_file(
                &format!("{}{name}", layer.path),
                format!("{id} is not a module of the catalog"),
            ));
        }
    }
    out.sort_by(|a, b| a.path.cmp(&b.path));
    out
}
