//! Every view of the gallery exports itself in every format (`CHE-046`). The files are written to
//! `target/gallery/exports/`, for a look at them.

// Helpers of a test are test code too; this file uses only some of those for phones.
#![allow(clippy::unwrap_used, clippy::disallowed_methods, dead_code)]
#![cfg(all(
    feature = "mobile",
    feature = "export",
    feature = "charts-special",
    feature = "charts-network",
    feature = "maps",
    feature = "node-editor",
    feature = "scheduling"
))]

#[path = "../examples/gallery/app.rs"]
mod app;
#[path = "support/phone.rs"]
mod phone;

use std::path::Path;

use app::{Appearance, Gallery, Page, Theme};
use phone::{settle, with_text};
use rune::{Env, FileHandle, Runtime};

/// The pages with a height that shows all of each, and the views on them.
const PAGES: [(&str, f32, &[&str]); 57] = [
    (
        "charts",
        2400.0,
        &["charts/0", "charts/1", "charts/2", "charts/3"],
    ),
    ("live", 900.0, &["live"]),
    ("price", 1000.0, &["price"]),
    (
        "statistical",
        2900.0,
        &["statistics/0", "statistics/1", "statistics/2"],
    ),
    (
        "delivery",
        3000.0,
        &[
            "delivery/0",
            "delivery/1",
            "delivery/2",
            "delivery/3",
            "delivery/flow",
        ],
    ),
    (
        "shares",
        3600.0,
        &[
            "shares/treemap",
            "shares/sunburst",
            "shares/sankey",
            "answers",
        ],
    ),
    (
        "compare",
        3800.0,
        &[
            "compare/0",
            "compare/1",
            "compare/2",
            "compare/3",
            "compare/costs",
            "compare/cities",
            "compare/orders",
        ],
    ),
    (
        "trends",
        4200.0,
        &[
            "trends/0",
            "trends/1",
            "trends/2",
            "trends/3",
            "trends/4",
            "trends/linked/0",
            "trends/linked/1",
            "trends/index",
        ],
    ),
    (
        "spreadsheet",
        4400.0,
        &[
            "spreadsheet/0",
            "spreadsheet/1",
            "spreadsheet/2",
            "spreadsheet/3",
            "spreadsheet/4",
            "spreadsheet/5",
            "spreadsheet/prices",
        ],
    ),
    (
        "pies",
        4000.0,
        &[
            "spreadsheet/special/0",
            "spreadsheet/special/1",
            "spreadsheet/special/2",
            "spreadsheet/special/3",
            "spreadsheet/special/4",
            "spreadsheet/special/5",
            "spreadsheet/special/6",
        ],
    ),
    (
        "goals-and-stages",
        2400.0,
        &["gauge", "goals", "funnel", "radar"],
    ),
    (
        "distributions",
        2900.0,
        &["violins", "ridgelines", "swarm", "marimekko", "horizon"],
    ),
    (
        "scientific",
        3000.0,
        &["matrix", "parallel", "contours", "spectrogram", "hexagons"],
    ),
    (
        "directions",
        2200.0,
        &["wind", "antennas", "soils", "matching"],
    ),
    (
        "ranges",
        1900.0,
        &[
            "requests",
            "events",
            "reading-1",
            "reading-2",
            "reading-3",
            "reading-4",
        ],
    ),
    (
        "functions",
        7700.0,
        &[
            "own",
            "waves",
            "spring",
            "courses",
            "filter",
            "sent",
            "push",
            "arrows",
            "streamlines",
            "closer",
            "lap",
        ],
    ),
    ("chart-builder", 900.0, &["chart-builder"]),
    (
        "chemistry",
        4600.0,
        &[
            "chemistry/balance",
            "chemistry/molecule-2",
            "chemistry/scheme",
            "chemistry/angles",
        ],
    ),
    (
        "maps",
        2600.0,
        &["maps/world", "maps/europe", "maps/districts"],
    ),
    ("formulas", 3600.0, &["formulas/own-export"]),
    ("proofs", 900.0, &["proofs"]),
    (
        "algorithms",
        3200.0,
        &["algorithm-walk", "algorithm-search", "own-algorithm"],
    ),
    (
        "diagrams",
        3600.0,
        &[
            "diagrams/Flowchart",
            "diagrams/Sequence",
            "diagrams/Diagram as text",
            "diagrams/graph",
        ],
    ),
    ("networks", 900.0, &["networks"]),
    ("tree-diagram", 900.0, &["tree"]),
    ("topology", 900.0, &["topology"]),
    ("node-editor", 900.0, &["node-editor"]),
    ("state-machines", 900.0, &["machines"]),
    ("syntax-diagrams", 900.0, &["syntax"]),
    ("mind-maps", 900.0, &["mind-maps"]),
    ("entities", 900.0, &["entities"]),
    ("circuits", 900.0, &["circuits"]),
    ("geometry", 900.0, &["geometry"]),
    ("timing", 900.0, &["timing"]),
    ("feynman", 900.0, &["feynman"]),
    ("quantum-circuits", 900.0, &["quantum"]),
    ("tikz", 900.0, &["tikz"]),
    ("planning", 900.0, &["planning-plan"]),
    ("network", 900.0, &["network"]),
    ("capacity", 900.0, &["capacity"]),
    ("portfolio", 900.0, &["portfolio"]),
    ("canvas", 900.0, &["canvas"]),
    ("whiteboard", 900.0, &["whiteboard"]),
    ("board", 900.0, &["board"]),
    ("alignment", 900.0, &["globins"]),
    ("membrane", 900.0, &["pump"]),
    ("phylogeny", 900.0, &["descent"]),
    ("pedigree", 900.0, &["family"]),
    ("appointments", 900.0, &["appointments"]),
    ("bookings", 900.0, &["bookings"]),
    ("roadmap", 900.0, &["planning-roadmap"]),
    ("calendar", 900.0, &["planning-calendar"]),
    ("resources", 900.0, &["planning-resources"]),
    ("exchange", 900.0, &["exchange-plan"]),
    ("sparklines", 700.0, &["sparklines"]),
    ("chess", 3000.0, &["chess-game", "chess-board"]),
    ("chords", 4400.0, &["chord-song", "riff", "own-song"]),
];

fn exports(rt: &mut Runtime<Gallery>, key: &str, folder: &str) {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target/gallery")
        .join(folder);
    std::fs::create_dir_all(&folder).unwrap();
    let name = key.replace(['/', ' '], "-");
    for ending in ["csv", "png", "svg", "pdf"] {
        let trigger = format!("{key}/export-trigger");
        assert!(rt.find(&trigger).is_some(), "{key} has no button");
        rt.click(&trigger);
        settle(rt);
        rt.click(ending);
        settle(rt);
        let file = folder.join(format!("{name}.{ending}"));
        let _ = std::fs::remove_file(&file);
        let answer = rt.resolve_file_dialog_handle(Some(FileHandle::from_path(&file)));
        assert!(answer.is_ok(), "{key} gives no {ending}");
        settle(rt);
        assert!(
            std::fs::metadata(&file).unwrap().len() > 20,
            "{key} {ending}"
        );
    }
}

fn part(part: usize) {
    for (page, high, keys) in PAGES.into_iter().skip(part).step_by(4) {
        let mut rt = Runtime::new(
            Gallery::new(),
            app::view,
            (1200.0, high),
            Env::new(false, 1.0),
        );
        with_text(&mut rt);
        settle(&mut rt);
        let page = Page::from_id(page).unwrap_or_else(|| panic!("no page {page}"));
        rt.state.set_page(page);
        for _ in 0..3 {
            settle(&mut rt);
        }
        for key in keys {
            exports(&mut rt, key, "exports");
        }
    }
}

#[test]
fn che046_views_1() {
    part(0);
}

#[test]
fn che046_views_2() {
    part(1);
}

#[test]
fn che046_views_3() {
    part(2);
}

#[test]
fn che046_views_4() {
    part(3);
}

/// The same in the projectious theme, dark and on a phone.
#[test]
fn che046_views_on_a_dark_phone() {
    let some = ["charts", "networks", "planning", "maps", "board"];
    for (page, high, keys) in PAGES.into_iter().filter(|p| some.contains(&p.0)) {
        let size = (390.0, high * 1.5);
        let mut rt = Runtime::new(Gallery::new(), app::view, size, Env::new(true, 1.0));
        with_text(&mut rt);
        rt.state.set_theme(Theme::Projectious);
        rt.state.set_appearance(Appearance::Dark);
        rt.state.set_page(Page::from_id(page).unwrap());
        for _ in 0..4 {
            settle(&mut rt);
        }
        exports(&mut rt, keys[0], "exports-phone");
    }
}

/// The hours before and after the window, which these views build only when they are scrolled to.
#[test]
fn che045_a_day_is_in_the_picture_with_all_its_hours() {
    for (page, key) in [("appointments", "appointments"), ("bookings", "bookings")] {
        let mut rt = Runtime::new(
            Gallery::new(),
            app::view,
            (1200.0, 600.0),
            Env::new(false, 1.0),
        );
        with_text(&mut rt);
        rt.state.set_page(Page::from_id(page).unwrap());
        for _ in 0..4 {
            settle(&mut rt);
        }
        let slots = |rt: &Runtime<Gallery>| {
            let all = rt.elements();
            all.iter().filter(|n| n.role == "gridcell").count()
        };
        let before = slots(&rt);
        exports(&mut rt, key, "exports-low");
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/exports-low");
        let svg = std::fs::read_to_string(folder.join(format!("{key}.svg"))).unwrap();
        for hour in ["01:00", "12:00", "23:00"] {
            assert!(
                svg.contains(&format!("aria-label=\"{hour}\"")),
                "{key}: {hour}"
            );
        }
        assert_eq!(
            slots(&rt),
            before,
            "{key} builds only what is in view again"
        );
    }
}
