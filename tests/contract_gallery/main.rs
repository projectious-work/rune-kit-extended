//! Contract tests of the gallery and of the plot view that it began with, written from the contracts and the
//! public interface alone (`SDD-035`).
#![cfg(all(
    feature = "algorithms",
    feature = "assistant",
    feature = "bibliography",
    feature = "biology",
    feature = "canvas",
    feature = "charts-core",
    feature = "charts-financial",
    feature = "charts-network",
    feature = "charts-special",
    feature = "charts-statistical",
    feature = "chemistry",
    feature = "chess",
    feature = "chords",
    feature = "data-grid",
    feature = "diagrams",
    feature = "document-view",
    feature = "drawings",
    feature = "editors",
    feature = "embeds",
    feature = "exchange",
    feature = "export",
    feature = "maps",
    feature = "math",
    feature = "mobile",
    feature = "node-editor",
    feature = "notices",
    feature = "operations",
    feature = "patterns",
    feature = "planning",
    feature = "print",
    feature = "scheduling",
    feature = "serde",
    feature = "special-inputs",
    feature = "stories",
    feature = "theme-projectious",
    feature = "themes",
    feature = "viewers",
    feature = "workbench"
))]
#![allow(clippy::unwrap_used, clippy::expect_used)]
#[path = "../../examples/gallery/app.rs"]
mod app;
mod catalog;
mod common;
mod components;
mod editing;
mod frame;
mod mobile;
mod more;
mod planning;
mod plot;
mod recording;
mod scripts;
mod site;
#[path = "../contract_support/mod.rs"]
mod support;
mod tables;
mod themes;
mod trial_draw;
mod trial_model;

/// The states that a screen reader gets for the element with this key.
pub fn support_states(rt: &common::Window, key: &str) -> Vec<String> {
    let tree: serde_json::Value =
        serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
    fn walk(at: &serde_json::Value, key: &str, out: &mut Vec<String>) {
        let named = at["key"]
            .as_str()
            .is_some_and(|k| k == key || k.ends_with(&format!("/{key}")));
        if let (true, Some(all)) = (named, at["states"].as_array()) {
            out.extend(all.iter().filter_map(|s| s.as_str().map(str::to_owned)));
        }
        let children = at["children"].as_array().into_iter().flatten();
        children.for_each(|c| walk(c, key, out));
    }
    let mut out = Vec::new();
    walk(&tree, key, &mut out);
    out
}
