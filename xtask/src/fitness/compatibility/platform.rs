//! R8 to R14: the platform entries (`CRC-008` to `CRC-015`).

use super::sources::Sources;
use super::{text, texts};
use std::collections::BTreeSet;
use toml::Value;

/// One `[[platform]]` table.
struct Entry<'a> {
    table: &'a toml::Table,
    target: &'a str,
}

impl<'a> Entry<'a> {
    fn get(&self, key: &str) -> &'a str {
        text(self.table, key)
    }

    fn rune_features(&self) -> Vec<String> {
        texts(self.table.get("rune_features")).unwrap_or_default()
    }

    /// The entry in a message.
    fn name(&self) -> String {
        let mut what = vec![self.get("graphics").to_string()];
        what.extend(self.rune_features());
        format!("platform {} ({})", self.target, what.join(", "))
    }

    /// `reached` of `levels`: the entry got past the level, or passed it.
    fn reached(&self, level: &str, order: &[String]) -> bool {
        let rank = |l: &str| order.iter().position(|o| o == l);
        match (rank(self.get("level")), rank(level)) {
            (Some(own), Some(asked)) => {
                own > asked || (own == asked && self.get("result") == "passed")
            }
            _ => false,
        }
    }
}

/// The keys of R8 that are missing or have another type.
fn untyped(e: &Entry, keys: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for key in keys.iter().map(String::as_str) {
        let Some(value) = e.table.get(key) else {
            if key != "note" {
                out.push(format!("{key} is missing"));
            }
            continue;
        };
        let (fits, wanted) = match key {
            "rune_features" => (texts(Some(value)).is_some(), "an array of texts"),
            "linked" => (value.is_bool(), "true or false"),
            "date" => {
                let local = value
                    .as_datetime()
                    .is_some_and(|d| d.date.is_some() && d.time.is_none() && d.offset.is_none());
                (local, "a date such as 2026-12-21, without quotes")
            }
            _ => (value.is_str(), "a text"),
        };
        if !fits {
            out.push(format!("{key} must be {wanted}"));
        }
    }
    out
}

/// The values of R8.
fn values(e: &Entry, s: &Sources) -> Vec<String> {
    let mut out = Vec::new();
    if !s.known_targets.contains(e.target) {
        out.push("the toolchain does not know the target".into());
    }
    let os = s.os.iter().find(|(rule, _)| rule.holds(e.target));
    match os {
        None => out.push("no rule of platform_os gives its os".into()),
        Some((_, os)) if os != e.get("os") => {
            out.push(format!("os is {}, the target gives {os}", e.get("os")));
        }
        Some(_) => {}
    }
    let architecture = e.target.split('-').next().unwrap_or_default();
    if e.get("architecture") != architecture {
        out.push(format!(
            "architecture is {}, the target gives {architecture}",
            e.get("architecture")
        ));
    }
    let results = ["passed".to_string(), "failed".to_string()];
    let allowed: [(&str, &[String]); 4] = [
        ("graphics", &s.graphics),
        ("tier", &s.tiers),
        ("level", &s.levels),
        ("result", &results),
    ];
    for (key, list) in allowed {
        if !list.iter().any(|v| v == e.get(key)) {
            out.push(format!(
                "{key} is {}, allowed are {}",
                e.get(key),
                list.join(", ")
            ));
        }
    }
    let features = e.rune_features();
    if !features.windows(2).all(|w| w[0] < w[1]) {
        out.push("rune_features must be sorted, each once".into());
    }
    for f in features.iter().filter(|f| !s.rune_features.contains(*f)) {
        out.push(format!("Rune has no feature {f}"));
    }
    if e.get("host").trim().is_empty() {
        out.push("host is empty".into());
    }
    out
}

/// R9 and R12 to R14 for one entry whose keys are right.
fn claims(e: &Entry, s: &Sources, version: &str, linux_tested: bool) -> Vec<String> {
    let mut out = Vec::new();
    let lowest = s.levels.first().map(String::as_str).unwrap_or_default();
    let linked = e.table.get("linked").and_then(Value::as_bool);
    if e.get("level") != lowest && linked == Some(false) {
        out.push(format!("level {} needs linked = true", e.get("level")));
    }
    if e.get("tier") == "supported" {
        let device = s.levels.last().map(String::as_str).unwrap_or_default();
        if s.mobile.iter().any(|os| os == e.get("os")) && !e.reached(device, &s.levels) {
            out.push("is supported, but did not run on a device".into());
        } else if !s.targets.iter().any(|t| t == e.target) {
            out.push("is supported, but is no target of the architecture".into());
        }
        if !e.reached(lowest, &s.levels) {
            out.push(format!("is supported, but its {lowest} failed"));
        }
        if !linux_tested {
            out.push("is supported, but no Linux entry passed the headless tests".into());
        }
    }
    if e.get("version") != version {
        out.push(format!(
            "was run with {}, the record is {version}",
            e.get("version")
        ));
    }
    out
}

pub fn problems(record: &toml::Table, s: &Sources) -> Vec<String> {
    let entries: Vec<Entry> = record
        .get("platform")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_table)
        .map(|table| Entry {
            table,
            target: text(table, "target"),
        })
        .collect();
    let headless = s.levels.get(1).map(String::as_str).unwrap_or_default();
    let linux_tested = entries
        .iter()
        .any(|e| e.get("os") == "Linux" && e.reached(headless, &s.levels));
    let version = text(record, "version");
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for e in &entries {
        let mut found = untyped(e, &s.keys.platform);
        if found.is_empty() {
            found = values(e, s);
        }
        found.extend(claims(e, s, version, linux_tested));
        if !seen.insert((e.target, e.get("graphics"), e.rune_features())) {
            found.push("is listed twice".into());
        }
        out.extend(found.into_iter().map(|m| {
            let name = e.name();
            // A sentence about the entry, or about one of its keys.
            let joint = if m.starts_with("is ") || m.starts_with("was ") || m.starts_with("cannot ")
            {
                " "
            } else {
                ": "
            };
            format!("{name}{joint}{m}")
        }));
    }
    for target in &s.targets {
        if !entries.iter().any(|e| e.target == target) {
            out.push(format!("target {target} has no platform entry"));
        }
    }
    out
}
