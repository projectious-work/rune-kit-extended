//! `module-layout`: each catalog module has its file and compile condition (`WSC-005`, `WSC-006`).

use super::{Ctx, Failure, FileText, LINK_MESSAGE, Outcome, Violation, read_rel};
use crate::catalog::Layer;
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
        let before = i
            .checked_sub(1)
            .map(|p| lines[p].trim())
            .unwrap_or_default();
        let found = before.starts_with("#[cfg").then(|| squash(before));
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
        let declared = match read_rel(&ctx.root, &layer_rel)? {
            FileText::Text(text) => declarations(ctx, layer, &text, &mut out),
            FileText::Missing => {
                out.push(Violation::in_file(&layer_rel, "the layer file is missing"));
                BTreeSet::new()
            }
            FileText::Link => {
                out.push(Violation::in_file(&layer_rel, LINK_MESSAGE));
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
            match read_rel(&ctx.root, &file)? {
                FileText::Missing => out.push(Violation::in_file(
                    &file,
                    format!("file of module {} is missing", m.id),
                )),
                FileText::Link => out.push(Violation::in_file(&file, LINK_MESSAGE)),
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
        out.extend(stray_files(ctx, layer)?);
    }
    Ok(out)
}

/// Files or directories under a layer that belong to no catalog module. A missing layer directory
/// has none; the missing files are reported above.
fn stray_files(ctx: &Ctx, layer: &Layer) -> Result<Vec<Violation>, Failure> {
    let dir = ctx.root.join(&layer.path);
    let setup = |e: std::io::Error| Failure::Setup(format!("{}: {e}", layer.path));
    let entries = match std::fs::read_dir(&dir) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        r => r.map_err(setup)?,
    };
    let mut out = Vec::new();
    for e in entries {
        let name = e.map_err(setup)?.file_name().to_string_lossy().to_string();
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
    Ok(out)
}
