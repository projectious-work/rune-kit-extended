//! R15 and R16: what the README and the changelog say about the record (`CRC-023`, `CRC-024`).

use super::super::{Ctx, Violation};
use super::{RECORD, text};
use crate::files::{self, FileText, LINK_MESSAGE};

/// The text below the second-level heading that `is_heading` accepts, up to the next one. A `##`
/// inside a fenced block is no heading.
fn section(document: &str, is_heading: impl Fn(&str) -> bool) -> Option<String> {
    let mut found: Option<String> = None;
    let mut fenced = false;
    for line in document.lines() {
        let fence = line.trim_start().starts_with("```");
        if !fenced && !fence && line.starts_with("## ") {
            if found.is_some() {
                break;
            }
            if is_heading(line.trim_end()) {
                found = Some(String::new());
            }
            continue;
        }
        fenced ^= fence;
        if let Some(text) = &mut found {
            text.push_str(line);
            text.push('\n');
        }
    }
    found
}

fn read(ctx: &Ctx, rel: &str) -> Result<String, Violation> {
    match files::read_rel(&ctx.root, rel) {
        FileText::Text(t) => Ok(t),
        FileText::Missing => Err(Violation::in_file(rel, "the file is missing")),
        FileText::Link => Err(Violation::in_file(rel, LINK_MESSAGE)),
        FileText::Unreadable(e) => Err(Violation::in_file(rel, format!("cannot be read: {e}"))),
    }
}

fn readme(document: &str, rev: &str) -> Vec<String> {
    let Some(section) = section(document, |h| h == "## Compatibility") else {
        return vec!["has no section ## Compatibility".into()];
    };
    let mut out = Vec::new();
    if !section.contains(RECORD) {
        out.push(format!("section ## Compatibility does not name {RECORD}"));
    }
    if rev.is_empty() || !section.contains(rev) {
        out.push(format!(
            "section ## Compatibility does not name the Rune revision {rev}"
        ));
    }
    out
}

fn changelog(document: &str, version: &str, rev: &str) -> Vec<String> {
    let heading = format!("## [{version}]");
    let start = rev.get(..12).unwrap_or(rev);
    match section(document, |h| h.starts_with(&heading)) {
        Some(s) if start.is_empty() || !s.contains(start) => {
            vec![format!("section [{version}] does not name Rune {start}")]
        }
        _ => Vec::new(),
    }
}

pub fn problems(ctx: &Ctx, record: &toml::Table) -> Vec<Violation> {
    let (version, rev) = (text(record, "version"), text(record, "rune.rev"));
    let mut out = Vec::new();
    let mut check = |rel: &str, rule: &dyn Fn(&str) -> Vec<String>| match read(ctx, rel) {
        Ok(t) => out.extend(rule(&t).into_iter().map(|m| Violation::in_file(rel, m))),
        Err(v) => out.push(v),
    };
    check("README.md", &|t| readme(t, rev));
    check("CHANGELOG.md", &|t| changelog(t, version, rev));
    out
}
