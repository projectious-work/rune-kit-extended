//! `capability-matrix-paths` (`upstream-inventory@v1`, `UPI-035`): the capability matrix has one row
//! for every requirement of the concept's areas, and the paths it names exist.

pub(super) mod table;

use super::{Ctx, Outcome, Violation};
use crate::files::{self, Entry, FileText, LINK_MESSAGE};
use std::collections::{BTreeMap, BTreeSet};
use table::Row;

/// The catalog of the specification that defines this function.
const SPECIFICATION: &str = "docs/specs/upstream-inventory/v1/interfaces.toml";

/// Where the paths of a column may lie: a folder of the crate, or one of a crate below `crates/`.
const PATH_COLUMNS: [(&str, &[&str]); 3] = [
    ("Source", &["src"]),
    ("Example", &["examples"]),
    ("Tests", &["tests", "src"]),
];

/// What the rows are compared with, from the specification and the concept catalog.
struct Rules {
    matrix: String,
    header: Vec<String>,
    /// The allowed values of a column of `matrix.column`, by its name.
    values: BTreeMap<String, Vec<String>>,
    /// The requirements of each area of the concept, in catalog order.
    areas: Vec<(String, Vec<String>)>,
}

fn catalog(ctx: &Ctx, rel: &str) -> Result<toml::Table, String> {
    files::read_toml(&ctx.root, rel).map_err(|e| format!("{rel}: {e}"))
}

fn strings(v: Option<&toml::Value>) -> Option<Vec<String>> {
    v?.as_array()?
        .iter()
        .map(|x| x.as_str().map(str::to_string))
        .collect()
}

fn rules(ctx: &Ctx) -> Result<Rules, String> {
    let spec = catalog(ctx, SPECIFICATION)?;
    let bad = |what: &str| format!("{SPECIFICATION}: no {what}");
    let text = |v: Option<&toml::Value>, what: &str| {
        v.and_then(toml::Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| bad(what))
    };
    let matrix = spec.get("matrix").ok_or_else(|| bad("matrix"))?;
    let columns = matrix.get("column").and_then(toml::Value::as_array);
    let values = columns
        .ok_or_else(|| bad("matrix.column"))?
        .iter()
        .filter_map(|c| Some((c.get("name")?.as_str()?.into(), strings(c.get("values"))?)))
        .collect();
    let concept = text(spec.get("concept_catalog"), "concept_catalog")?;
    let areas = catalog(ctx, &concept)?;
    let areas = areas
        .get("area")
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .map(|a| {
            let id = a.get("id").and_then(toml::Value::as_str)?;
            Some((id.to_string(), strings(a.get("requirements"))?))
        })
        .collect::<Option<Vec<_>>>()
        .filter(|a| !a.is_empty())
        .ok_or(format!("{concept}: no [[area]] with id and requirements"))?;
    Ok(Rules {
        matrix: text(matrix.get("path"), "matrix.path")?,
        header: table::cells(&text(matrix.get("header"), "matrix.header")?),
        values,
        areas,
    })
}

/// The value of a cell that holds one code span, such as `` `reuse` ``.
fn code(cell: &str) -> Option<&str> {
    let inner = cell.strip_prefix('`')?.strip_suffix('`')?;
    (!inner.is_empty() && !inner.contains('`')).then_some(inner)
}

/// The paths of a cell: none for `—`, else code spans separated by a comma and a space.
fn paths(cell: &str) -> Option<Vec<&str>> {
    if cell == "—" {
        return Some(Vec::new());
    }
    cell.split(", ").map(code).collect()
}

/// Why `path` breaks `matrix.path_rule` or does not exist (`UPI-026`).
fn path_problem(ctx: &Ctx, path: &str, folders: &[&str]) -> Option<String> {
    let parts: Vec<&str> = path.split('/').collect();
    if path.contains('\\') || parts.iter().any(|p| matches!(*p, "" | "." | "..")) {
        return Some(format!("{path} is not a plain relative path"));
    }
    let inside = match parts.as_slice() {
        ["crates", _, folder, _, ..] | [folder, _, ..] => folders.contains(folder),
        _ => false,
    };
    if !inside {
        let allowed = folders.join("/ or ");
        return Some(format!(
            "{path} is not under {allowed}/ of the crate or of one below crates/"
        ));
    }
    match files::entry(&ctx.root, path) {
        Entry::Found(_) => None,
        Entry::Missing => Some(format!("{path} does not exist")),
        Entry::Link => Some(format!("{path} {LINK_MESSAGE}")),
        Entry::Unreadable(e) => Some(format!("{path} cannot be read: {e}")),
    }
}

/// What is wrong with the cells of one row, apart from which requirement it is (`UPI-020`,
/// `UPI-026`, `UPI-027`). `cells` are in the order of the header.
fn row_problems(ctx: &Ctx, rules: &Rules, cells: &[String]) -> Vec<String> {
    let cell = |name: &str| {
        let at = rules.header.iter().position(|h| h == name);
        at.and_then(|i| cells.get(i))
            .map(String::as_str)
            .unwrap_or_default()
    };
    let subject = code(cell("Requirement")).unwrap_or("the row");
    let mut out = Vec::new();
    if matches!(cell("Capability"), "" | "—") {
        out.push(format!("{subject} has no capability"));
    }
    for name in ["Classification", "Status"] {
        let allowed = rules.values.get(name);
        if !code(cell(name)).is_some_and(|v| allowed.is_some_and(|a| a.iter().any(|x| x == v))) {
            out.push(format!(
                "{name} of {subject} must be one of {}, as a code span",
                allowed.map(|a| a.join(", ")).unwrap_or_default()
            ));
        }
    }
    let needs_paths = matches!(code(cell("Status")), Some("available" | "partial"));
    for (name, folders) in PATH_COLUMNS {
        let Some(list) = paths(cell(name)) else {
            out.push(format!("{name} of {subject} must be code spans or —"));
            continue;
        };
        if needs_paths && list.is_empty() {
            out.push(format!(
                "{subject} is {} but has no {}",
                code(cell("Status")).unwrap_or_default(),
                name.to_lowercase()
            ));
        }
        out.extend(list.iter().filter_map(|p| path_problem(ctx, p, folders)));
    }
    out
}

/// One row for each requirement of each area and no other (`UPI-022`): the violations with the line
/// of the row, or none for a missing row.
fn coverage(rules: &Rules, rows: &[Row]) -> Vec<(Option<usize>, String)> {
    let at = |name: &str| rules.header.iter().position(|h| h == name);
    let value = |row: &Row, name: &str| {
        let cell = at(name).and_then(|i| row.cells.get(i));
        cell.and_then(|c| code(c)).unwrap_or_default().to_string()
    };
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for row in rows.iter().filter(|r| r.cells.len() == rules.header.len()) {
        let (requirement, area) = (value(row, "Requirement"), value(row, "Area"));
        let listed = rules.areas.iter().find(|(id, _)| *id == area);
        let message = match listed {
            None => Some(format!(
                "Area of {requirement} must be an area of the concept, as a code span"
            )),
            Some((_, list)) if !list.contains(&requirement) => Some(format!(
                "the area {area} does not list the requirement '{requirement}'"
            )),
            Some(_) if !seen.insert(requirement.clone()) => {
                Some(format!("{requirement} has a second row"))
            }
            Some(_) => None,
        };
        out.extend(message.map(|m| (Some(row.line), m)));
    }
    for (area, list) in &rules.areas {
        for requirement in list.iter().filter(|r| !seen.contains(*r)) {
            out.push((None, format!("{requirement} of {area} has no row")));
        }
    }
    out
}

fn check(ctx: &Ctx, rules: &Rules, document: &str) -> Vec<(Option<usize>, String)> {
    let mut tables = table::with_header(document, &rules.header);
    let rows = match tables.len() {
        1 => tables.remove(0),
        n => {
            let header = rules.header.join(" | ");
            let message = format!("needs exactly one table with the header | {header} |, has {n}");
            return vec![(None, message)];
        }
    };
    let mut out = Vec::new();
    for row in &rows {
        if row.cells.len() == rules.header.len() {
            let found = row_problems(ctx, rules, &row.cells);
            out.extend(found.into_iter().map(|m| (Some(row.line), m)));
        } else {
            let (have, want) = (row.cells.len(), rules.header.len());
            out.push((
                Some(row.line),
                format!("the row has {have} cells, not {want}"),
            ));
        }
    }
    out.extend(coverage(rules, &rows));
    out
}

/// `capability-matrix-paths`.
pub fn capability_matrix_paths(ctx: &Ctx) -> Outcome {
    let rules = rules(ctx)?;
    let rel = rules.matrix.as_str();
    let document = match files::read_rel(&ctx.root, rel) {
        FileText::Text(t) => t,
        FileText::Missing => return Ok(vec![Violation::in_file(rel, "the matrix is missing")]),
        FileText::Link => return Ok(vec![Violation::in_file(rel, LINK_MESSAGE)]),
        FileText::Unreadable(e) => {
            return Ok(vec![Violation::in_file(
                rel,
                format!("cannot be read: {e}"),
            )]);
        }
    };
    Ok(check(ctx, &rules, &document)
        .into_iter()
        .map(|(line, message)| match line {
            Some(line) => Violation::at(rel, line, message),
            None => Violation::in_file(rel, message),
        })
        .collect())
}
