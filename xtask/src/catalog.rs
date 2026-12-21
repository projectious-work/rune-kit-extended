//! The architecture catalog and this feature's catalog, read from `docs/specs/` (`WSC-017`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Path of the architecture catalog, relative to the repository root.
pub const ARCHITECTURE: &str = "docs/specs/rune-kit-extended-architecture/v1/interfaces.toml";
/// Path of the catalog of `workspace-and-checks`, relative to the repository root.
pub const FEATURE: &str = "docs/specs/workspace-and-checks/v1/interfaces.toml";

/// A module of the architecture.
#[derive(Debug, Clone)]
pub struct Module {
    /// Identity such as `view.grid`.
    pub id: String,
    /// Modules it may use, required and optional together.
    pub may_use: BTreeSet<String>,
}

impl Module {
    /// The layer, `model` or `view`.
    pub fn layer(&self) -> &str {
        self.id.split_once('.').map_or("", |(l, _)| l)
    }
    /// The name after the layer.
    pub fn name(&self) -> &str {
        self.id.split_once('.').map_or("", |(_, n)| n)
    }
}

/// A Cargo feature of the architecture.
#[derive(Debug, Clone)]
pub struct Feature {
    /// The feature name.
    pub name: String,
    /// Features it enables.
    pub enables: Vec<String>,
    /// Modules it compiles.
    pub modules: Vec<String>,
    /// Rune Kit features it enables.
    pub rune_kit_features: Vec<String>,
}

/// What the checks need from both catalogs.
#[derive(Debug, Clone)]
pub struct Catalog {
    /// Modules by identity.
    pub modules: BTreeMap<String, Module>,
    /// Features in catalog order.
    pub features: Vec<Feature>,
    /// Modules compiled with every feature set.
    pub always_compiled: BTreeSet<String>,
    /// Crates each layer may use.
    pub layer_may_use: BTreeMap<String, BTreeSet<String>>,
    /// `build.rune_features`.
    pub rune_features: BTreeSet<String>,
    /// `build.rune_test_features`.
    pub rune_test_features: BTreeSet<String>,
    /// `build.jiff.features`.
    pub jiff_features: BTreeSet<String>,
    /// `build_budget` limits in seconds: cold build and rebuild.
    pub budget_s: (f64, f64),
    /// The feature catalog's `manifest.rune_git` and `manifest.rune_rev`.
    pub rune_git: String,
    /// The pinned Rune revision.
    pub rune_rev: String,
    /// The feature catalog's `profile.values`.
    pub profile: toml::Table,
    /// The feature catalog's `linux_targets`.
    pub linux_targets: Vec<String>,
    /// Pending fitness functions and their roadmap items.
    pub pending: Vec<(String, String)>,
}

fn read(root: &Path, rel: &str) -> Result<toml::Table, String> {
    let text = std::fs::read_to_string(root.join(rel)).map_err(|e| format!("{rel}: {e}"))?;
    text.parse::<toml::Table>()
        .map_err(|e| format!("{rel}: {e}"))
}

fn strings(v: Option<&toml::Value>) -> Vec<String> {
    v.and_then(toml::Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn table<'a>(t: &'a toml::Table, key: &str, file: &str) -> Result<&'a toml::Table, String> {
    t.get(key)
        .and_then(toml::Value::as_table)
        .ok_or(format!("{file}: no table {key}"))
}

fn tables<'a>(t: &'a toml::Table, key: &str) -> Vec<&'a toml::Table> {
    t.get(key)
        .and_then(toml::Value::as_array)
        .map(|a| a.iter().filter_map(toml::Value::as_table).collect())
        .unwrap_or_default()
}

fn text(t: &toml::Table, key: &str) -> String {
    t.get(key)
        .and_then(toml::Value::as_str)
        .unwrap_or_default()
        .to_string()
}

/// Reads both catalogs below `root`.
pub fn load(root: &Path) -> Result<Catalog, String> {
    let a = read(root, ARCHITECTURE)?;
    let f = read(root, FEATURE)?;
    let modules = tables(&a, "module")
        .into_iter()
        .map(|m| {
            let id = text(m, "id");
            let mut may_use: BTreeSet<String> = strings(m.get("depends_on")).into_iter().collect();
            may_use.extend(strings(m.get("optional_depends_on")));
            (id.clone(), Module { id, may_use })
        })
        .collect();
    let features = tables(&a, "feature")
        .into_iter()
        .map(|t| Feature {
            name: text(t, "name"),
            enables: strings(t.get("enables")),
            modules: strings(t.get("modules")),
            rune_kit_features: strings(t.get("rune_kit_features")),
        })
        .collect();
    let layer_may_use = tables(&a, "layer")
        .into_iter()
        .map(|l| {
            (
                text(l, "id"),
                strings(l.get("may_use")).into_iter().collect(),
            )
        })
        .collect();
    let build = table(&a, "build", ARCHITECTURE)?;
    let jiff = build
        .get("jiff")
        .and_then(toml::Value::as_table)
        .cloned()
        .unwrap_or_default();
    let budget = table(&a, "build_budget", ARCHITECTURE)?;
    let num = |k: &str| {
        budget
            .get(k)
            .and_then(toml::Value::as_integer)
            .map_or(0.0, |n| n as f64)
    };
    let manifest = table(&f, "manifest", FEATURE)?;
    let profile = table(&f, "profile", FEATURE)?;
    Ok(Catalog {
        modules,
        features,
        always_compiled: strings(a.get("always_compiled")).into_iter().collect(),
        layer_may_use,
        rune_features: strings(build.get("rune_features")).into_iter().collect(),
        rune_test_features: strings(build.get("rune_test_features"))
            .into_iter()
            .collect(),
        jiff_features: strings(jiff.get("features")).into_iter().collect(),
        budget_s: (
            num("cold_build_tests_all_features_s"),
            num("rebuild_after_test_change_s"),
        ),
        rune_git: text(manifest, "rune_git"),
        rune_rev: text(manifest, "rune_rev"),
        profile: profile
            .get("values")
            .and_then(toml::Value::as_table)
            .cloned()
            .unwrap_or_default(),
        linux_targets: strings(f.get("linux_targets")),
        pending: tables(&f, "pending_fitness")
            .into_iter()
            .map(|p| (text(p, "id"), text(p, "roadmap")))
            .collect(),
    })
}

impl Catalog {
    /// The features that list `module` in their `modules`, sorted.
    pub fn features_listing(&self, module: &str) -> Vec<String> {
        let mut v: Vec<String> = self
            .features
            .iter()
            .filter(|f| f.modules.iter().any(|m| m == module))
            .map(|f| f.name.clone())
            .collect();
        v.sort();
        v
    }

    /// The feature and every feature it enables, directly or not.
    pub fn closure(&self, feature: &str) -> BTreeSet<String> {
        let mut seen = BTreeSet::new();
        let mut todo = vec![feature.to_string()];
        while let Some(f) = todo.pop() {
            if seen.insert(f.clone())
                && let Some(def) = self.features.iter().find(|d| d.name == f)
            {
                todo.extend(def.enables.iter().cloned());
            }
        }
        seen
    }

    /// Modules compiled when only `feature` is enabled.
    pub fn compiled_with(&self, feature: &str) -> BTreeSet<String> {
        let mut out = self.always_compiled.clone();
        for f in self.closure(feature) {
            if let Some(def) = self.features.iter().find(|d| d.name == f) {
                out.extend(def.modules.iter().cloned());
            }
        }
        out
    }
}
