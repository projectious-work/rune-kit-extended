//! `compatibility-record` (`compatibility-record@v1`, `CRC-018`): `compatibility.toml` says what the
//! manifests, the lock file and the toolchain file say, and its platform entries are consistent.

mod derived;
mod document;
mod platform;
mod shape;
mod sources;

use super::{Ctx, Outcome, Violation};
use crate::files;
use sources::Sources;

/// The record, relative to the root.
const RECORD: &str = "compatibility.toml";

/// `compatibility-record`.
pub fn compatibility_record(ctx: &Ctx) -> Outcome {
    let record = match files::read_toml(&ctx.root, RECORD) {
        Ok(record) => record,
        // R1; no other rule can be evaluated (`CRC-019`).
        Err(e) => return Ok(vec![Violation::in_file(RECORD, e)]),
    };
    let linked = ctx.linked_inputs();
    if !linked.is_empty() {
        return Ok(linked);
    }
    let sources = Sources::read(ctx)?;
    let mut messages = shape::problems(&record, &sources.keys);
    messages.extend(derived::problems(&record, &sources));
    messages.extend(platform::problems(&record, &sources));
    let mut out: Vec<Violation> = messages
        .into_iter()
        .map(|m| Violation::in_file(RECORD, m))
        .collect();
    out.extend(document::problems(ctx, &record));
    Ok(out)
}

/// The text at `path`, such as `rune.rev`, or an empty one: a missing key is reported by its shape.
fn text<'a>(table: &'a toml::Table, path: &str) -> &'a str {
    let mut parts = path.split('.');
    let first = parts.next().and_then(|p| table.get(p));
    parts
        .fold(first, |v, p| v?.get(p))
        .and_then(toml::Value::as_str)
        .unwrap_or_default()
}

/// An array of texts, or `None` if the value is anything else.
fn texts(v: Option<&toml::Value>) -> Option<Vec<String>> {
    v?.as_array()?
        .iter()
        .map(|x| x.as_str().map(str::to_string))
        .collect()
}
