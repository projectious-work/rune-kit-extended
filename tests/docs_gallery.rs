//! The documentation site links into the gallery by address (`gallery-on-site@v1`, `GOS-006`).
//! Each of these links has to open a page or example that exists.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "charts-core", feature = "planning"))]

#[path = "../examples/gallery/app.rs"]
mod app;

use std::path::{Path, PathBuf};

use app::Gallery;

const SHORTCODE: &str = "{{< gallery-link \"";

fn pages(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            pages(&path, found);
        } else if path.extension().is_some_and(|e| e == "md") {
            found.push(path);
        }
    }
}

/// The addresses that a page of the site links to.
fn addresses(text: &str) -> Vec<&str> {
    text.split(SHORTCODE)
        .skip(1)
        .map(|rest| rest.split('"').next().unwrap())
        .collect()
}

// The test reads the pages of the site.
#[allow(clippy::disallowed_methods)]
#[test]
fn links_of_the_site_open_what_they_name() {
    let mut files = Vec::new();
    pages(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("docs-site/content"),
        &mut files,
    );
    let mut links = 0;
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        for address in addresses(&text) {
            let mut gallery = Gallery::new();
            gallery.open_address(address);
            assert_eq!(gallery.address(), address, "in {}", file.display());
            links += 1;
        }
    }
    assert!(links > 0, "the site links to no page of the gallery");
}

#[test]
fn an_unknown_address_would_be_found() {
    let mut gallery = Gallery::new();
    gallery.open_address("no-such-page");
    assert_ne!(gallery.address(), "no-such-page");
}
