//! What the record is compared with: the manifests, the toolchain, Cargo's own lists and the
//! catalogs (`CRC-022`, `CRC-026`).

use super::super::Ctx;
use super::texts;
use crate::catalog::ARCHITECTURE;
use crate::files;
use std::collections::BTreeSet;
use std::process::Command;

/// The catalog of the specification that defines this function.
const SPECIFICATION: &str = "docs/specs/compatibility-record/v1/interfaces.toml";

/// A rule of `platform_os`: how a target triple is recognised.
pub enum Match {
    /// The triple contains the text.
    Contains(String),
    /// The triple begins with the text.
    Begins(String),
}

impl Match {
    fn parse(rule: &str) -> Option<Match> {
        let (kind, value) = rule.rsplit_once(' ')?;
        match kind {
            "contains" => Some(Match::Contains(value.into())),
            "begins with" => Some(Match::Begins(value.into())),
            _ => None,
        }
    }

    /// Whether the rule holds for `triple`.
    pub fn holds(&self, triple: &str) -> bool {
        match self {
            Match::Contains(t) => triple.contains(t.as_str()),
            Match::Begins(t) => triple.starts_with(t.as_str()),
        }
    }
}

/// The names of `record_key` and `platform_key`.
pub struct Keys {
    /// Keys of the record, such as `rune.rev` and `features.<name>.rune_kit`.
    pub record: Vec<String>,
    /// Keys of an entry.
    pub platform: Vec<String>,
}

/// Everything the rules compare with.
pub struct Sources {
    pub keys: Keys,
    pub manifest: toml::Table,
    pub lock: toml::Table,
    /// `toolchain.channel` of `rust-toolchain.toml`.
    pub channel: String,
    /// `rustc --print target-list`.
    pub known_targets: BTreeSet<String>,
    /// The features of the package `rune`.
    pub rune_features: BTreeSet<String>,
    pub graphics: Vec<String>,
    pub tiers: Vec<String>,
    /// `levels.order`, the lowest first.
    pub levels: Vec<String>,
    /// The triples of `[[target]]`.
    pub targets: Vec<String>,
    pub os: Vec<(Match, String)>,
    pub mobile: Vec<String>,
}

fn toml_file(ctx: &Ctx, rel: &str) -> Result<toml::Table, String> {
    files::read_toml(&ctx.root, rel).map_err(|e| format!("{rel}: {e}"))
}

/// The text `key` of every table of the list `name`.
fn column(catalog: &toml::Table, at: &str, name: &str, key: &str) -> Result<Vec<String>, String> {
    catalog
        .get(name)
        .and_then(toml::Value::as_array)
        .filter(|a| !a.is_empty())
        .and_then(|a| {
            a.iter()
                .map(|t| Some(t.get(key)?.as_str()?.to_string()))
                .collect()
        })
        .ok_or_else(|| format!("{at}: no [[{name}]] with {key}"))
}

fn output(command: &mut Command, what: &str) -> Result<Vec<u8>, String> {
    let out = command.output().map_err(|e| format!("{what}: {e}"))?;
    if out.status.success() {
        return Ok(out.stdout);
    }
    let reason = String::from_utf8_lossy(&out.stderr);
    Err(format!("{what} failed: {}", reason.trim()))
}

/// The features of the package `rune`, as Cargo lists them. `--locked` as in `no-theme-dependency`.
fn rune_features(ctx: &Ctx) -> Result<BTreeSet<String>, String> {
    let what = "cargo metadata --locked";
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let mut command = Command::new(cargo);
    command
        .args(["metadata", "--locked", "--format-version", "1"])
        .args(["--all-features", "--manifest-path"])
        .arg(ctx.root.join("Cargo.toml"));
    let meta: serde_json::Value =
        serde_json::from_slice(&output(&mut command, what)?).map_err(|e| format!("{what}: {e}"))?;
    let packages = meta["packages"].as_array().into_iter().flatten();
    packages
        .filter(|p| p["name"] == "rune")
        .find_map(|p| Some(p["features"].as_object()?.keys().cloned().collect()))
        .ok_or_else(|| format!("{what} lists no package rune"))
}

impl Sources {
    pub fn read(ctx: &Ctx) -> Result<Sources, String> {
        let own = toml_file(ctx, SPECIFICATION)?;
        let architecture = toml_file(ctx, ARCHITECTURE)?;
        let allowed = |key: &str| {
            let record = architecture.get("compatibility_record");
            texts(record.and_then(|r| r.get(key)))
                .ok_or_else(|| format!("{ARCHITECTURE}: no compatibility_record.{key}"))
        };
        let os = column(&own, SPECIFICATION, "platform_os", "match")?
            .into_iter()
            .zip(column(&own, SPECIFICATION, "platform_os", "os")?)
            .map(|(rule, os)| {
                let parsed = Match::parse(&rule);
                Ok((
                    parsed.ok_or(format!("{SPECIFICATION}: platform_os: {rule}"))?,
                    os,
                ))
            })
            .collect::<Result<_, String>>()?;
        let toolchain = toml_file(ctx, "rust-toolchain.toml")?;
        let mut rustc = Command::new("rustc");
        rustc
            .args(["--print", "target-list"])
            .current_dir(&ctx.root);
        let known = output(&mut rustc, "rustc --print target-list")?;
        Ok(Sources {
            keys: Keys {
                record: column(&own, SPECIFICATION, "record_key", "key")?,
                platform: column(&own, SPECIFICATION, "platform_key", "key")?,
            },
            manifest: toml_file(ctx, "Cargo.toml")?,
            lock: toml_file(ctx, "Cargo.lock")?,
            channel: super::text(&toolchain, "toolchain.channel").to_string(),
            known_targets: String::from_utf8_lossy(&known)
                .lines()
                .map(str::to_string)
                .collect(),
            rune_features: rune_features(ctx)?,
            graphics: allowed("graphics")?,
            tiers: allowed("tiers")?,
            levels: texts(own.get("levels").and_then(|l| l.get("order")))
                .filter(|l| l.len() == 3)
                .ok_or_else(|| format!("{SPECIFICATION}: levels.order needs three levels"))?,
            targets: column(&architecture, ARCHITECTURE, "target", "triple")?,
            os,
            mobile: texts(own.get("mobile_os"))
                .ok_or_else(|| format!("{SPECIFICATION}: no mobile_os"))?,
        })
    }
}
