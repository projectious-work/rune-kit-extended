//! `gallery-on-site@v1`: the links of the documentation site into the gallery, and the script that puts a
//! build of the gallery beside the site. The script runs in a copy of the repository below `target/`.
#![allow(clippy::disallowed_methods)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use crate::app::Gallery;
use crate::scripts::{folder, read, root, words};

const FILES: [&str; 5] = [
    "index.html",
    "app.js",
    "app_bg.wasm",
    "THIRD_PARTY_NOTICES.txt",
    "RUST_LIBRARY_NOTICES.html",
];

fn pages(folder: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            pages(&path, out);
        } else if path.extension().is_some_and(|e| e == "md" || e == "html") {
            out.push(path);
        }
    }
}

/// The addresses in a text: those of the shortcode `gallery-link` and those after `gallery/app/#`.
fn addresses(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for part in text.split("gallery-link").skip(1) {
        let first = part.split(['"', '`']).nth(1);
        out.extend(
            first
                .filter(|_| part.trim_start().starts_with(['"', '`']))
                .map(str::to_owned),
        );
    }
    for part in text.split("gallery/app/#").skip(1) {
        out.push(
            part.chars()
                .take_while(|c| c.is_ascii_alphanumeric() || "-_/".contains(*c))
                .collect(),
        );
    }
    out
}

/// `GOS-006`, J2.3: each link of the site into the app names a page and an example that the gallery has.
#[test]
fn gos006_each_link_into_the_app_leads_somewhere() {
    let mut all = Vec::new();
    pages(&root().join("docs-site/content"), &mut all);
    let mut wrong = Vec::new();
    for path in &all {
        for address in addresses(&std::fs::read_to_string(path).unwrap()) {
            let mut gallery = Gallery::new();
            gallery.open_address(&format!("#{address}"));
            if gallery.address().trim_start_matches('#') != address {
                wrong.push((path.clone(), address));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "links to what the gallery does not have: {wrong:?}"
    );
}

/// The areas of `rune-kit-extended@v5` that pages of the gallery show. Simulation has no page of its own
/// name, and the host adapters are programs, not views.
const SHOWN: [&str; 16] = [
    "Forms and patterns",
    "Data grid",
    "Charts",
    "Planning",
    "Documents",
    "Diagrams and graphs",
    "Workbench layouts",
    "Scenes",
    "Editors",
    "Files and media",
    "Canvas",
    "Drawings",
    "Notation",
    "Maps",
    "Assistant",
    "Operations",
];

/// `GOS-006`, J1.3: in the table of the page Scope the row of each area that the gallery shows links into the
/// app, that of Charts to the price chart too.
#[test]
fn gos006_the_page_scope_links_to_the_areas() {
    let mut all = Vec::new();
    pages(&root().join("docs-site/content"), &mut all);
    let scope = all
        .iter()
        .find(|p| {
            p.file_stem()
                .is_some_and(|n| n.eq_ignore_ascii_case("scope"))
        })
        .expect("no page Scope");
    let text = std::fs::read_to_string(scope).unwrap();
    let rows: Vec<&str> = text
        .lines()
        .filter(|l| l.trim_start().starts_with('|'))
        .collect();
    let mut without = Vec::new();
    for area in SHOWN {
        let own = rows.iter().find(|row| {
            let first = row.trim_start().split('|').nth(1).unwrap_or_default();
            first.trim_matches([' ', '*']).eq_ignore_ascii_case(area)
        });
        let links = own.map(|row| addresses(row)).unwrap_or_default();
        if links.is_empty() {
            without.push(area);
        }
        if area == "Charts" {
            assert!(
                links.iter().any(|l| l.starts_with("price")),
                "the row Charts has no link to the price chart: {links:?}"
            );
        }
    }
    assert!(without.is_empty(), "areas without a link: {without:?}");
}

fn git(at: &Path, arguments: &[&str]) -> String {
    let out = Command::new("git")
        .args(arguments)
        .current_dir(at)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {arguments:?}: {}", words(&out));
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

/// A copy of the last commit with a made-up build of the gallery in `target/gallery/web`.
fn copy(name: &str) -> PathBuf {
    let place = folder(name);
    let from = root().display().to_string();
    git(&place, &["clone", "--quiet", "--no-hardlinks", &from, "."]);
    let web = place.join("target/gallery/web");
    std::fs::create_dir_all(&web).unwrap();
    for file in FILES {
        // index.html, app.js and app_bg.wasm together are 3,000,000 bytes = 3.0 MB.
        std::fs::write(web.join(file), "x".repeat(1_000_000)).unwrap();
    }
    place
}

fn take_over(at: &Path, arguments: &[&str]) -> Output {
    Command::new("bash")
        .arg("scripts/docs-gallery.sh")
        .args(arguments)
        .current_dir(at)
        .output()
        .unwrap()
}

/// `GOS-001`, J2.2: the build is taken over with its record, and Git sees no new file; the record says
/// whether the checkout has changes.
#[cfg(unix)]
#[test]
fn gos001_the_build_is_taken_over_with_its_record() {
    let place = copy("site-build");
    let commit = git(&place, &["rev-parse", "HEAD"]);
    for modified in [false, true] {
        if modified {
            std::fs::write(place.join("README.md"), "changed\n").unwrap();
        }
        let before = git(&place, &["status", "--porcelain"]);
        let out = take_over(&place, &["--built"]);
        let text = words(&out);
        assert!(out.status.success(), "{text}");
        let last = format!(
            "docs-gallery ok: docs-site/gallery-build, version {}, commit {}",
            env!("CARGO_PKG_VERSION"),
            &commit[..12]
        );
        assert!(text.contains(&last) && text.contains("3.0 MB"), "{text}");
        let build = place.join("docs-site/gallery-build");
        for file in FILES {
            assert!(build.join("app").join(file).is_file(), "{file} is missing");
        }
        let record = std::fs::read_to_string(build.join("build.json")).unwrap();
        let record: serde_json::Value = serde_json::from_str(&record).unwrap();
        assert_eq!(record["version"], env!("CARGO_PKG_VERSION"));
        assert_eq!(record["commit"], commit.as_str());
        assert_eq!(record["modified"], modified);
        assert_eq!(record["size_mb"], "3.0");
        assert!(
            record["size_gzip_mb"]
                .as_str()
                .is_some_and(|s| s.split_once('.').is_some_and(|p| p.1.len() == 1))
        );
        let rune = record["rune"].as_str().unwrap();
        assert!(
            rune.len() == 40 && read("Cargo.lock").contains(rune),
            "another revision of Rune: {rune}"
        );
        assert_eq!(
            git(&place, &["status", "--porcelain"]),
            before,
            "Git sees the build"
        );
    }
}

/// `GOS-010`, J3.2: a required file that is missing or empty is named, with exit 1.
#[cfg(unix)]
#[test]
fn gos010_a_missing_file_is_named() {
    let place = copy("site-missing");
    let web = place.join("target/gallery/web");
    for file in [
        "THIRD_PARTY_NOTICES.txt",
        "RUST_LIBRARY_NOTICES.html",
        "app.js",
    ] {
        std::fs::remove_file(web.join(file)).unwrap();
        let out = take_over(&place, &["--built"]);
        assert_eq!(out.status.code(), Some(1), "{file}: {}", words(&out));
        assert!(
            words(&out).contains(file),
            "{file} is not named: {}",
            words(&out)
        );
        std::fs::write(web.join(file), "").unwrap();
        let out = take_over(&place, &["--built"]);
        assert_eq!(
            out.status.code(),
            Some(1),
            "{file} is empty: {}",
            words(&out)
        );
        std::fs::write(web.join(file), "x").unwrap();
    }
}

/// `build.usage_error`: another option gives the usage on standard error and exit 2.
#[cfg(unix)]
#[test]
fn gos001_another_option_is_a_usage_error() {
    let out = take_over(root(), &["--unknown"]);
    assert_eq!(out.status.code(), Some(2), "{}", words(&out));
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("--built"),
        "no usage"
    );
}
