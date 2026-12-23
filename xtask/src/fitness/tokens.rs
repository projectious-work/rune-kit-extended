//! `token-contract-complete` (`token-contract-and-stories@v1`, `TCS-012`): every public field of a
//! token group has one row in the token contract, and the contract names no other field. The groups
//! are the structs named `...Tokens` and every public struct of the design layer.

use super::capability::table::cells;
use super::{Ctx, Outcome, Violation};
use crate::files::{self, FileText, LINK_MESSAGE};
use crate::scan::{Tok, Token};
use std::collections::BTreeSet;

const CONTRACT: &str = "docs/token-contract.md";
/// The file of the design layer, whose structs are all token groups (`design-layer@v1`, `DSL-013`).
const DESIGN: &str = "src/view/tokens/design.rs";
/// The cells of a row (`contract.header`).
const CELLS: usize = 7;

/// A token group of the source with its public fields.
struct Group {
    name: String,
    fields: Vec<String>,
}

/// A row of the contract: its group, field and line, and whether every cell is filled.
struct Row {
    group: String,
    field: String,
    line: usize,
    complete: bool,
}

/// The public fields of the struct whose `{` is at `open`.
fn fields(toks: &[Token], open: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0;
    for i in open..toks.len() {
        match &toks[i].tok {
            Tok::Punct('{' | '(' | '[') => depth += 1,
            Tok::Punct('}' | ')' | ']') => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            // `pub name:`; a field that is `pub(crate)` is not public.
            Tok::Ident(word) if word == "pub" && depth == 1 => {
                let name = toks.get(i + 1).and_then(Token::ident);
                let colon = toks.get(i + 2).map(|t| &t.tok) == Some(&Tok::Punct(':'));
                out.extend(name.filter(|_| colon).map(str::to_string));
            }
            _ => {}
        }
    }
    out
}

/// The groups that one source file declares.
fn groups(toks: &[Token], every: bool) -> Vec<Group> {
    let word = |i: usize| toks.get(i).and_then(Token::ident);
    (0..toks.len())
        .filter(|&i| word(i) == Some("pub") && word(i + 1) == Some("struct"))
        .filter_map(|i| {
            let name = word(i + 2).filter(|n| every || n.ends_with("Tokens"))?;
            let opens = toks.get(i + 3)?.tok == Tok::Punct('{');
            opens.then(|| Group {
                name: name.to_string(),
                fields: fields(toks, i + 3),
            })
        })
        .collect()
}

/// The sections of the contract that are named like a group, and their rows.
fn contract(document: &str) -> (BTreeSet<String>, Vec<Row>) {
    let (mut sections, mut rows) = (BTreeSet::new(), Vec::new());
    let mut section = String::new();
    let mut fenced = false;
    for (i, line) in document.lines().enumerate() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        }
        if fenced {
            continue;
        }
        if let Some(heading) = line.strip_prefix("## ") {
            section = heading.trim().to_string();
            sections.insert(section.clone());
            continue;
        }
        if !line.starts_with('|') {
            continue;
        }
        let cells = cells(line);
        // The header and the line of dashes hold no code span in the first cell.
        let field = cells
            .first()
            .and_then(|c| c.strip_prefix('`')?.strip_suffix('`'));
        if let Some(field) = field {
            rows.push(Row {
                group: section.clone(),
                field: field.to_string(),
                line: i + 1,
                complete: cells.len() == CELLS && cells.iter().all(|c| !c.is_empty()),
            });
        }
    }
    (sections, rows)
}

fn compare(groups: &[Group], document: &str) -> Vec<Violation> {
    let (sections, rows) = contract(document);
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for row in &rows {
        let name = format!("{}.{}", row.group, row.field);
        let group = groups.iter().find(|g| g.name == row.group);
        let message = if !group.is_some_and(|g| g.fields.contains(&row.field)) {
            "is no public field"
        } else if !seen.insert(name.clone()) {
            "has a second row"
        } else if !row.complete {
            "has an empty cell"
        } else {
            continue;
        };
        out.push(Violation::at(
            CONTRACT,
            row.line,
            format!("{name} {message}"),
        ));
    }
    for group in groups {
        if !sections.contains(&group.name) {
            let message = format!("the section ## {} is missing", group.name);
            out.push(Violation::in_file(CONTRACT, message));
            continue;
        }
        for field in &group.fields {
            let name = format!("{}.{field}", group.name);
            if !seen.contains(&name) {
                out.push(Violation::in_file(CONTRACT, format!("{name} has no row")));
            }
        }
    }
    out
}

/// `token-contract-complete`.
pub fn token_contract_complete(ctx: &Ctx) -> Outcome {
    let (sources, mut out) = ctx.sources()?;
    let groups: Vec<Group> = sources
        .iter()
        .filter(|s| s.rel == "src/view/tokens.rs" || s.rel.starts_with("src/view/tokens/"))
        .flat_map(|s| groups(&s.tokens, s.rel == DESIGN))
        .collect();
    match files::read_rel(&ctx.root, CONTRACT) {
        FileText::Text(document) => out.extend(compare(&groups, &document)),
        FileText::Missing => out.push(Violation::in_file(CONTRACT, "the file is missing")),
        FileText::Link => out.push(Violation::in_file(CONTRACT, LINK_MESSAGE)),
        FileText::Unreadable(e) => {
            out.push(Violation::in_file(CONTRACT, format!("cannot be read: {e}")));
        }
    }
    Ok(out)
}
