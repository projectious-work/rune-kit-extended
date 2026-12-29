//! R2: the keys of the record and their types (`CRC-002`).

use super::sources::Keys;
use super::texts;
use toml::Value;

/// The features table: its keys are the crate's, so the catalog writes them as `<name>`.
const FEATURE_KEY: &str = "features.<name>.rune_kit";

/// The start of the keys of the theme's table.
const THEME_TABLE: &str = "theme.";

/// The type of a key as the specification names it; every other key is a text.
fn type_of(key: &str) -> (&'static str, fn(&Value) -> bool) {
    match key {
        "schema" => ("an integer", Value::is_integer),
        "rune.packages" | FEATURE_KEY => ("an array of texts", |v| texts(Some(v)).is_some()),
        "platform" => ("an array of tables", |v| {
            v.as_array().is_some_and(|a| a.iter().all(Value::is_table))
        }),
        _ => ("a text", Value::is_str),
    }
}

fn typed(name: &str, key: &str, value: Option<&Value>, out: &mut Vec<String>) {
    let (wanted, holds) = type_of(key);
    match value {
        None => out.push(format!("the key {name} is missing")),
        Some(v) if !holds(v) => out.push(format!("{name} must be {wanted}")),
        Some(_) => {}
    }
}

/// The keys of the table `name` that `allowed` does not hold.
fn unknown(name: &str, table: &toml::Table, allowed: &[&str], out: &mut Vec<String>) {
    for key in table.keys().filter(|k| !allowed.contains(&k.as_str())) {
        out.push(format!("unknown key {name}{key}"));
    }
}

fn features(record: &toml::Table, out: &mut Vec<String>) {
    let Some(features) = record.get("features").and_then(Value::as_table) else {
        return out.push("the table features is missing".into());
    };
    for (name, feature) in features {
        let at = format!("features.{name}");
        match feature.as_table() {
            None => out.push(format!("{at} must be a table")),
            Some(t) => {
                unknown(&format!("{at}."), t, &["rune_kit"], out);
                let key = format!("{at}.rune_kit");
                typed(&key, FEATURE_KEY, t.get("rune_kit"), out);
            }
        }
    }
}

/// The optional table of the theme: R17 says when it has to be there. Only its tag may be left out.
fn theme(record: &toml::Table, out: &mut Vec<String>) {
    let Some(theme) = record.get("theme") else {
        return;
    };
    let Some(theme) = theme.as_table() else {
        return out.push("theme must be a table".into());
    };
    for key in ["package", "git", "rev", "tag"] {
        if key != "tag" || theme.contains_key(key) {
            typed(&format!("theme.{key}"), key, theme.get(key), out);
        }
    }
}

pub fn problems(record: &toml::Table, keys: &Keys) -> Vec<String> {
    let mut out = Vec::new();
    let top: Vec<&str> = keys
        .record
        .iter()
        .map(|k| k.split('.').next().unwrap_or(k))
        .collect();
    unknown("", record, &top, &mut out);
    for key in keys
        .record
        .iter()
        .filter(|k| *k != FEATURE_KEY && !k.starts_with(THEME_TABLE))
    {
        let value = match key.split_once('.') {
            Some((table, inner)) => record.get(table).and_then(|t| t.get(inner)),
            None => record.get(key),
        };
        typed(key, key, value, &mut out);
    }
    for name in ["rune.", THEME_TABLE] {
        let table = record.get(name.trim_end_matches('.'));
        let Some(table) = table.and_then(Value::as_table) else {
            continue;
        };
        let known = keys.record.iter().filter_map(|k| k.strip_prefix(name));
        let known: Vec<&str> = known.collect();
        unknown(name, table, &known, &mut out);
    }
    theme(record, &mut out);
    if record
        .get("schema")
        .and_then(Value::as_integer)
        .is_some_and(|s| s != 1)
    {
        out.push("schema must be 1".into());
    }
    features(record, &mut out);
    let entries = record.get("platform").and_then(Value::as_array);
    let allowed: Vec<&str> = keys.platform.iter().map(String::as_str).collect();
    for entry in entries.into_iter().flatten().filter_map(Value::as_table) {
        unknown("platform.", entry, &allowed, &mut out);
    }
    out
}
