//! `module-layout`: each catalog module has its file and compile condition (`WSC-005`, `WSC-006`).

use super::{Ctx, Violation};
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

/// `module-layout`.
pub fn module_layout(ctx: &Ctx) -> Result<Vec<Violation>, String> {
    let mut out = Vec::new();
    for layer in ["model", "view"] {
        let layer_rel = format!("src/{layer}/mod.rs");
        let layer_text = std::fs::read_to_string(ctx.root.join(&layer_rel)).unwrap_or_default();
        let lines: Vec<&str> = layer_text.lines().collect();
        let mut declared = BTreeSet::new();
        for (i, line) in lines.iter().enumerate() {
            let t = line.trim();
            let Some(name) = t.strip_prefix("pub mod ").and_then(|r| r.strip_suffix(';')) else {
                continue;
            };
            let id = format!("{layer}.{}", name.trim());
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
        for m in ctx.catalog.modules.values().filter(|m| m.layer() == layer) {
            let file = format!("src/{layer}/{}.rs", m.name());
            match std::fs::read_to_string(ctx.root.join(&file)) {
                Err(_) => out.push(Violation::in_file(
                    &file,
                    format!("file of module {} is missing", m.id),
                )),
                Ok(text) => {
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

/// Files or directories under a layer that belong to no catalog module.
fn stray_files(ctx: &Ctx, layer: &str) -> Vec<Violation> {
    let Ok(entries) = std::fs::read_dir(ctx.root.join("src").join(layer)) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        let stem = name.strip_suffix(".rs").unwrap_or(&name).to_string();
        if stem == "mod" {
            continue;
        }
        if !ctx.catalog.modules.contains_key(&format!("{layer}.{stem}")) {
            out.push(Violation::in_file(
                &format!("src/{layer}/{name}"),
                format!("{layer}.{stem} is not a module of the catalog"),
            ));
        }
    }
    out.sort_by(|a, b| a.path.cmp(&b.path));
    out
}
