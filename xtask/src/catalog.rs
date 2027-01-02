//! The architecture catalog and this feature's catalog, read from `docs/specs/` (`WSC-017`), with the
//! pinned Rune revision of the manifest (`WSC-027`) and the functions of other specifications.

use crate::extension::{self, Extension};
use crate::files;
use crate::manifest_lines::{Revisions, dependency_lines, target_dependency_lines};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Path of the architecture catalog, relative to the repository root.
pub const ARCHITECTURE: &str = "docs/specs/rune-kit-extended-architecture/v9/interfaces.toml";
/// Path of the catalog of `workspace-and-checks`, relative to the repository root.
pub const FEATURE: &str = "docs/specs/workspace-and-checks/v6/interfaces.toml";

/// The only theme package that the crate may depend on (`RKA-095`).
pub const THEME: &str = "rune-theme-projectious";

/// A layer of the crate (`[[layer]]` in the catalog).
#[derive(Debug, Clone)]
pub struct Layer {
    /// Identity such as `model`, the first part of its modules' identities.
    pub id: String,
    /// The directory of its files relative to the root, with a final `/`, such as `src/model/`.
    pub path: String,
    /// The Rust module name of the layer: the last part of `path`, such as `model`.
    pub dir: String,
    /// Crates the layer may use.
    pub may_use: BTreeSet<String>,
}

impl Layer {
    /// The layer file that declares the layer's modules, such as `src/model/mod.rs`.
    pub fn file(&self) -> String {
        format!("{}mod.rs", self.path)
    }
}

/// A module of the architecture.
#[derive(Debug, Clone)]
pub struct Module {
    /// Identity such as `view.grid`.
    pub id: String,
    /// Modules it may use, required and optional together.
    pub may_use: BTreeSet<String>,
}

impl Module {
    /// The layer, such as `model` or `view`.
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
    /// Features of Rune that it enables beyond `build.rune_features`.
    pub rune_features: Vec<String>,
    /// Optional dependencies that only it enables.
    pub dependencies: Vec<String>,
}

/// What the checks need from both catalogs.
#[derive(Debug, Clone)]
pub struct Catalog {
    /// Layers in catalog order.
    pub layers: Vec<Layer>,
    /// Modules by identity.
    pub modules: BTreeMap<String, Module>,
    /// Features in catalog order.
    pub features: Vec<Feature>,
    /// Modules compiled with every feature set.
    pub always_compiled: BTreeSet<String>,
    /// `build.rune_features`.
    pub rune_features: BTreeSet<String>,
    /// `build.rune_test_features`.
    pub rune_test_features: BTreeSet<String>,
    /// `build.jiff.features`.
    pub jiff_features: BTreeSet<String>,
    /// `build_budget` limits in seconds: cold build and rebuild.
    pub budget_s: (f64, f64),
    /// The feature catalog's `manifest.rune_git`.
    pub rune_git: String,
    /// The pinned Rune revision: `rev` of `[dependencies] rune` in the root's `Cargo.toml`
    /// (`WSC-027`), empty when there is none; `one-rune-revision` reports that.
    pub rune_rev: String,
    /// `manifest.dependencies`, parsed, with `rune_git` and `rune_rev` filled in.
    pub dependencies: toml::Table,
    /// `manifest.dev_dependencies`, parsed in the same way.
    pub dev_dependencies: toml::Table,
    /// `manifest.target_dev_dependencies`, parsed in the same way, by target `cfg`.
    pub target_dev_dependencies: BTreeMap<String, toml::Table>,
    /// `manifest.jiff_features`: the features that enable `dep:jiff`.
    pub jiff_enabled_by: BTreeSet<String>,
    /// `manifest.serde_features`: the features that enable `dep:serde`.
    pub serde_enabled_by: BTreeSet<String>,
    /// The feature catalog's `profile.values`.
    pub profile: toml::Table,
    /// The feature catalog's `linux_targets`.
    pub linux_targets: Vec<String>,
    /// Pending fitness functions and their roadmap items.
    pub pending: Vec<(String, String)>,
    /// Fitness functions of other frozen feature specifications (`WSC-025`).
    pub extensions: Vec<Extension>,
}

fn read(root: &Path, rel: &str) -> Result<toml::Table, String> {
    files::read_toml(root, rel).map_err(|e| format!("{rel}: {e}"))
}

/// Whether `rev` is a full commit hash: 40 lowercase hexadecimal digits.
pub fn is_revision(rev: &str) -> bool {
    rev.len() == 40 && rev.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// `rev` of a dependency in `[dependencies]`, or an empty text: the functions that need it report it.
fn pinned_revision(manifest: &toml::Table, name: &str) -> String {
    manifest
        .get("dependencies")
        .and_then(|d| d.get(name)?.get("rev")?.as_str())
        .unwrap_or_default()
        .to_string()
}

/// The features of the catalog whose code does not exist yet (`WSC-028`): the manifest does not
/// declare them, and no module that only they list has its file or folder. Whoever starts one of the two is
/// held to both. A feature without a module of its own is announced as long as one that enables it is.
fn announced(
    root: &Path,
    crate_manifest: &toml::Table,
    features: &[Feature],
    layers: &[Layer],
) -> BTreeSet<String> {
    let Some(declared) = crate_manifest
        .get("features")
        .and_then(toml::Value::as_table)
    else {
        return BTreeSet::new();
    };
    let exists = |module: &String| {
        layers.iter().any(|l| {
            module
                .strip_prefix(&format!("{}.", l.id))
                .is_some_and(|name| {
                    [format!("{}{name}.rs", l.path), format!("{}{name}", l.path)]
                        .iter()
                        .any(|path| !matches!(files::entry(root, path), files::Entry::Missing))
                })
        })
    };
    let own = |f: &Feature| -> Vec<String> {
        let listed = |m: &String| features.iter().filter(|o| o.modules.contains(m)).count();
        let own = f.modules.iter().filter(|m| listed(m) == 1);
        own.cloned().collect()
    };
    let missing: Vec<&Feature> = features
        .iter()
        .filter(|f| !declared.contains_key(&f.name))
        .collect();
    let mut found: BTreeSet<String> = missing
        .iter()
        .filter(|f| !own(f).is_empty() && !own(f).iter().any(exists))
        .map(|f| f.name.clone())
        .collect();
    loop {
        let more: Vec<String> = missing
            .iter()
            .filter(|f| own(f).is_empty() && !found.contains(&f.name))
            .filter(|f| {
                let mut by = features.iter().filter(|o| found.contains(&o.name));
                by.any(|o| o.enables.contains(&f.name))
            })
            .map(|f| f.name.clone())
            .collect();
        if more.is_empty() {
            return found;
        }
        found.extend(more);
    }
}

/// A list of strings at `key`; an error names `what` when it is missing or holds a non-string.
pub(crate) fn strings(t: &toml::Table, key: &str, what: &str) -> Result<Vec<String>, String> {
    let list = t
        .get(key)
        .and_then(toml::Value::as_array)
        .ok_or(format!("{what}: no list {key}"))?;
    list.iter()
        .map(|x| {
            x.as_str()
                .map(str::to_string)
                .ok_or(format!("{what}: {key} holds a value that is not a string"))
        })
        .collect()
}

/// Like `strings`, but an absent key means an empty list.
fn optional_strings(t: &toml::Table, key: &str, what: &str) -> Result<Vec<String>, String> {
    if t.contains_key(key) {
        strings(t, key, what)
    } else {
        Ok(Vec::new())
    }
}

pub(crate) fn table<'a>(
    t: &'a toml::Table,
    key: &str,
    what: &str,
) -> Result<&'a toml::Table, String> {
    t.get(key)
        .and_then(toml::Value::as_table)
        .ok_or(format!("{what}: no table {key}"))
}

/// The array of tables `[[key]]`, which must hold at least one table.
pub(crate) fn tables<'a>(
    t: &'a toml::Table,
    key: &str,
    file: &str,
) -> Result<Vec<&'a toml::Table>, String> {
    let list = t
        .get(key)
        .and_then(toml::Value::as_array)
        .ok_or(format!("{file}: no [[{key}]]"))?;
    let found: Vec<&toml::Table> = list.iter().filter_map(toml::Value::as_table).collect();
    if found.is_empty() || found.len() != list.len() {
        return Err(format!(
            "{file}: [[{key}]] must hold at least one table and only tables"
        ));
    }
    Ok(found)
}

pub(crate) fn text(t: &toml::Table, key: &str, what: &str) -> Result<String, String> {
    t.get(key)
        .and_then(toml::Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .ok_or(format!("{what}: no text {key}"))
}

fn layers(a: &toml::Table) -> Result<Vec<Layer>, String> {
    tables(a, "layer", ARCHITECTURE)?
        .into_iter()
        .map(|l| {
            let id = text(l, "id", &format!("{ARCHITECTURE}: [[layer]]"))?;
            let what = format!("{ARCHITECTURE}: layer {id}");
            let path = text(l, "path", &what)?;
            let dir = path
                .strip_prefix("src/")
                .and_then(|r| r.strip_suffix('/'))
                .filter(|d| !d.is_empty() && !d.contains('/'))
                .ok_or(format!("{what}: path must have the form src/<dir>/"))?
                .to_string();
            let may_use = strings(l, "may_use", &what)?.into_iter().collect();
            Ok(Layer {
                id,
                path,
                dir,
                may_use,
            })
        })
        .collect()
}

fn modules(a: &toml::Table, layers: &[Layer]) -> Result<BTreeMap<String, Module>, String> {
    let mut out = BTreeMap::new();
    for m in tables(a, "module", ARCHITECTURE)? {
        let id = text(m, "id", &format!("{ARCHITECTURE}: [[module]]"))?;
        let what = format!("{ARCHITECTURE}: module {id}");
        let mut may_use: BTreeSet<String> = strings(m, "depends_on", &what)?.into_iter().collect();
        may_use.extend(optional_strings(m, "optional_depends_on", &what)?);
        let module = Module {
            id: id.clone(),
            may_use,
        };
        if module.name().is_empty() || !layers.iter().any(|l| l.id == module.layer()) {
            return Err(format!(
                "{what}: the identity must be <layer>.<name> with a layer of [[layer]]"
            ));
        }
        out.insert(id, module);
    }
    Ok(out)
}

fn features(a: &toml::Table) -> Result<Vec<Feature>, String> {
    tables(a, "feature", ARCHITECTURE)?
        .into_iter()
        .map(|t| {
            let name = text(t, "name", &format!("{ARCHITECTURE}: [[feature]]"))?;
            let what = format!("{ARCHITECTURE}: feature {name}");
            Ok(Feature {
                enables: strings(t, "enables", &what)?,
                modules: strings(t, "modules", &what)?,
                rune_kit_features: strings(t, "rune_kit_features", &what)?,
                rune_features: optional_strings(t, "rune_features", &what)?,
                dependencies: optional_strings(t, "dependencies", &what)?,
                name,
            })
        })
        .collect()
}

fn budget(a: &toml::Table) -> Result<(f64, f64), String> {
    let what = format!("{ARCHITECTURE}: build_budget");
    let budget = table(a, "build_budget", ARCHITECTURE)?;
    let num = |k: &str| {
        budget
            .get(k)
            .and_then(toml::Value::as_integer)
            .filter(|n| *n > 0)
            .map(|n| n as f64)
            .ok_or(format!("{what}: no positive integer {k}"))
    };
    Ok((
        num("cold_build_tests_all_features_s")?,
        num("rebuild_after_test_change_s")?,
    ))
}

/// Reads both catalogs below `root`. A missing table, list or key is an error, not a default, so
/// that no check passes for want of something to check.
pub fn load(root: &Path) -> Result<Catalog, String> {
    let a = read(root, ARCHITECTURE)?;
    let f = read(root, FEATURE)?;
    let layers = layers(&a)?;
    let mut modules = modules(&a, &layers)?;
    let mut features = features(&a)?;
    // A manifest that cannot be read is not a setup error: the functions that need it report it.
    let crate_manifest = files::read_toml(root, "Cargo.toml").unwrap_or_default();
    let announced = announced(root, &crate_manifest, &features, &layers);
    let (later, built): (Vec<Feature>, Vec<Feature>) = features
        .drain(..)
        .partition(|f| announced.contains(&f.name));
    let features = built;
    let build = table(&a, "build", ARCHITECTURE)?;
    let build_what = format!("{ARCHITECTURE}: build");
    let jiff = table(build, "jiff", &build_what)?;
    let manifest = table(&f, "manifest", FEATURE)?;
    let manifest_what = format!("{FEATURE}: manifest");
    let rune_git = text(manifest, "rune_git", &manifest_what)?;
    let rune_rev = pinned_revision(&crate_manifest, "rune");
    let theme_rev = pinned_revision(&crate_manifest, THEME);
    let profile = table(&f, "profile", FEATURE)?;
    let pending = match f.get("pending_fitness") {
        None => Vec::new(),
        Some(_) => tables(&f, "pending_fitness", FEATURE)?
            .into_iter()
            .map(|p| {
                let what = format!("{FEATURE}: [[pending_fitness]]");
                Ok((text(p, "id", &what)?, text(p, "roadmap", &what)?))
            })
            .collect::<Result<_, String>>()?,
    };
    let always_compiled: BTreeSet<String> = strings(&a, "always_compiled", ARCHITECTURE)?
        .into_iter()
        .collect();
    for m in later.iter().flat_map(|f| &f.modules) {
        if !always_compiled.contains(m) && !features.iter().any(|f| f.modules.contains(m)) {
            modules.remove(m);
            for other in modules.values_mut() {
                other.may_use.remove(m);
            }
        }
    }
    let revs = Revisions {
        rune_git: &rune_git,
        rune_rev: &rune_rev,
        theme_rev: &theme_rev,
    };
    let mut dependencies = dependency_lines(manifest, "dependencies", &revs)?;
    let jiff_enabled_by: BTreeSet<String> = strings(manifest, "jiff_features", &manifest_what)?
        .into_iter()
        .collect();
    for d in later.iter().flat_map(|f| &f.dependencies) {
        let used = |f: &Feature| {
            f.dependencies.contains(d) || (d == "jiff" && jiff_enabled_by.contains(&f.name))
        };
        if !features.iter().any(used) {
            dependencies.remove(d);
        }
    }
    let own = match f.get("fitness") {
        None => Vec::new(),
        Some(_) => tables(&f, "fitness", FEATURE)?
            .into_iter()
            .map(|t| text(t, "id", &format!("{FEATURE}: [[fitness]]")))
            .collect::<Result<Vec<_>, String>>()?,
    };
    Ok(Catalog {
        target_dev_dependencies: target_dependency_lines(manifest, &revs)?,
        extensions: extension::load(root, &own)?,
        modules,
        always_compiled,
        features,
        layers,
        rune_features: strings(build, "rune_features", &build_what)?
            .into_iter()
            .collect(),
        rune_test_features: strings(build, "rune_test_features", &build_what)?
            .into_iter()
            .collect(),
        jiff_features: strings(jiff, "features", &format!("{build_what}.jiff"))?
            .into_iter()
            .collect(),
        budget_s: budget(&a)?,
        dependencies,
        dev_dependencies: dependency_lines(manifest, "dev_dependencies", &revs)?,
        jiff_enabled_by,
        serde_enabled_by: strings(manifest, "serde_features", &manifest_what)?
            .into_iter()
            .collect(),
        rune_git,
        rune_rev,
        profile: table(profile, "values", &format!("{FEATURE}: profile"))?.clone(),
        linux_targets: strings(&f, "linux_targets", FEATURE)?,
        pending,
    })
}

impl Catalog {
    /// The layer with identity `id`.
    pub fn layer(&self, id: &str) -> Option<&Layer> {
        self.layers.iter().find(|l| l.id == id)
    }

    /// The layer whose Rust module name is `dir`, such as `view` for `crate::view`.
    pub fn layer_of_dir(&self, dir: &str) -> Option<&Layer> {
        self.layers.iter().find(|l| l.dir == dir)
    }

    /// A cycle in the graph of `depends_on` and `optional_depends_on` (`RKA-005`), as the modules
    /// along it with the first repeated at the end; `None` when the graph is acyclic. Names that are
    /// not modules of the catalog are ignored here.
    pub fn dependency_cycle(&self) -> Option<Vec<String>> {
        // 0: not visited, 1: on the current path, 2: done.
        let mut state: BTreeMap<&str, u8> = BTreeMap::new();
        for start in self.modules.keys() {
            let mut path: Vec<&str> = Vec::new();
            if let Some(c) = self.cycle_from(start, &mut state, &mut path) {
                return Some(c);
            }
        }
        None
    }

    fn cycle_from<'a>(
        &'a self,
        id: &'a str,
        state: &mut BTreeMap<&'a str, u8>,
        path: &mut Vec<&'a str>,
    ) -> Option<Vec<String>> {
        match state.get(id).copied().unwrap_or(0) {
            2 => return None,
            1 => {
                let from = path.iter().position(|p| *p == id).unwrap_or(0);
                let mut cycle: Vec<String> = path[from..].iter().map(|s| s.to_string()).collect();
                cycle.push(id.to_string());
                return Some(cycle);
            }
            _ => {}
        }
        state.insert(id, 1);
        path.push(id);
        if let Some(m) = self.modules.get(id) {
            for next in &m.may_use {
                if self.modules.contains_key(next)
                    && let Some(c) = self.cycle_from(next, state, path)
                {
                    return Some(c);
                }
            }
        }
        path.pop();
        state.insert(id, 2);
        None
    }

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

#[cfg(test)]
mod tests {
    use super::*;

    fn module(id: &str, uses: &[&str]) -> (String, Module) {
        (
            id.to_string(),
            Module {
                id: id.to_string(),
                may_use: uses.iter().map(|u| u.to_string()).collect(),
            },
        )
    }

    fn with_modules(modules: &[(&str, &[&str])]) -> Catalog {
        let mut c = load(Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()).unwrap();
        c.modules = modules.iter().map(|(id, u)| module(id, u)).collect();
        c
    }

    #[test]
    fn the_catalog_graph_is_acyclic() {
        let c = load(Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()).unwrap();
        assert_eq!(c.dependency_cycle(), None);
    }

    #[test]
    fn a_cycle_is_found_and_named() {
        let c = with_modules(&[
            ("model.a", &["model.b"]),
            ("model.b", &["model.c"]),
            ("model.c", &["model.a", "model.unknown"]),
        ]);
        assert_eq!(
            c.dependency_cycle(),
            Some(vec![
                "model.a".to_string(),
                "model.b".into(),
                "model.c".into(),
                "model.a".into()
            ])
        );
        let selfloop = with_modules(&[("view.x", &["view.x"])]);
        assert_eq!(
            selfloop.dependency_cycle(),
            Some(vec!["view.x".to_string(), "view.x".into()])
        );
        let diamond = with_modules(&[
            ("model.a", &["model.b", "model.c"]),
            ("model.b", &["model.d"]),
            ("model.c", &["model.d"]),
            ("model.d", &[]),
        ]);
        assert_eq!(diamond.dependency_cycle(), None);
    }

    #[test]
    fn manifest_dependencies_are_filled_in() {
        let c = load(Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()).unwrap();
        let rune = c.dependencies["rune"].as_table().unwrap();
        assert_eq!(rune["git"].as_str(), Some(c.rune_git.as_str()));
        assert_eq!(rune["rev"].as_str(), Some(c.rune_rev.as_str()));
        assert_eq!(c.dependencies["thiserror"].as_str(), Some("2"));
        assert!(c.dev_dependencies.contains_key("rune"));
    }
}
