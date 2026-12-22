//! The package itself (`RTR-049`).

use std::path::Path;

use crate::results::RUNE_REV;

fn text(path: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap_or_default()
}

/// The revisions of the Rune sources a lock file names.
fn revisions(lock: &str) -> std::collections::BTreeSet<&str> {
    lock.lines()
        .filter(|l| l.contains("anomalyco/rune"))
        .collect()
}

#[test]
fn every_rune_package_is_at_the_root_revision() {
    let (own, root) = (text("Cargo.lock"), text("../Cargo.lock"));
    assert!(!revisions(&root).is_empty());
    assert_eq!(revisions(&own), revisions(&root));
    assert!(RUNE_REV.len() == 12 && revisions(&own).iter().all(|l| l.contains(RUNE_REV)));
}

/// The texts of the source files below `dir`.
fn sources(dir: &Path) -> Vec<String> {
    let entries = std::fs::read_dir(dir).into_iter().flatten().flatten();
    entries
        .flat_map(|e| match std::fs::read_to_string(e.path()) {
            Ok(text) => vec![text],
            Err(_) => sources(&e.path()),
        })
        .collect()
}

#[test]
fn the_program_draws_only_through_the_plot_surface() {
    let all = sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"));
    assert!(all.len() > 10);
    for word in [["can", "vas"].concat(), ["Sha", "pe"].concat()] {
        assert!(
            all.iter().all(|source| !source.contains(word.as_str())),
            "{word}"
        );
    }
}
