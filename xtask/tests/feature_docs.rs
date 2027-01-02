//! The page "Choose the parts you need" names every feature that a host can choose (`RKA-103`).

use std::collections::BTreeSet;
use std::path::Path;

#[test]
fn rka103_the_page_names_every_part_and_area() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let read = |path: &str| std::fs::read_to_string(root.join(path)).unwrap();
    let manifest: toml::Table = read("Cargo.toml").parse().unwrap();
    let page = read("docs-site/content/docs/choose-parts.md");
    let features = manifest["features"].as_table().unwrap();
    let chosen = features
        .keys()
        .filter(|f| *f != "default" && !f.ends_with("-base"));
    let missing: Vec<&String> = chosen
        .filter(|f| !page.contains(&format!("`{f}`")))
        .collect();
    assert!(missing.is_empty(), "not on the page: {missing:?}");
    let mut on = BTreeSet::new();
    let mut todo = vec!["full"];
    while let Some(name) = todo.pop() {
        if let Some(next) = features.get(name).and_then(|v| v.as_array())
            && on.insert(name)
        {
            todo.extend(next.iter().filter_map(|f| f.as_str()));
        }
    }
    let off: Vec<&String> = features
        .keys()
        .filter(|f| *f != "default" && !on.contains(f.as_str()))
        .collect();
    assert!(off.is_empty(), "`full` does not turn on: {off:?}");
}
