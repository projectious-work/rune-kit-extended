//! The gallery on a phone (`mobile-gallery@v1`) without a device: every page at the size of a phone
//! and used by touch.

// Helpers of a test are test code too; not every test file uses all helpers for phones.
#![allow(clippy::unwrap_used, dead_code)]
#![cfg(all(feature = "mobile", feature = "charts-core", feature = "planning"))]

#[path = "../examples/gallery/app.rs"]
mod app;
#[path = "support/phone.rs"]
mod phone;

use app::{Appearance, Gallery, PAGES, Page};
use phone::{names, rect, save, settle, tap, with_text};
use rune::{Env, Key, KeyEvent, Runtime};
use serde_json::Value;

const PHONE: (f32, f32) = (390.0, 844.0);
/// The narrowest common phone.
const NARROWEST: (f32, f32) = (360.0, 780.0);
/// The edges of a phone with a notch, held upright.
const EDGES: [f32; 4] = [47.0, 0.0, 34.0, 0.0];
/// So many pages in one window: a check of Rune's debug build stops after a longer walk.
const WALK: usize = 2;

fn open(dark: bool, size: (f32, f32), edges: [f32; 4]) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    if dark {
        gallery.set_appearance(Appearance::Dark);
    }
    let mut rt = Runtime::new(gallery, app::view, size, Env::new(dark, 2.0));
    rt.on_key = Some(app::on_key);
    with_text(&mut rt);
    rt.set_touch_controls(true);
    rt.set_safe_area(edges);
    settle(&mut rt);
    rt
}

fn show(rt: &mut Runtime<Gallery>, page: Page) {
    rt.state.set_page(page);
    app::decode_pictures(&mut rt.state);
    for _ in 0..3 {
        settle(rt);
    }
}

#[test]
fn mog001_a_phone_gets_the_frame_and_a_desk_the_window() {
    let mut rt = open(false, PHONE, EDGES);
    assert_eq!(names(&rt, "navigation"), ["Navigation"]);
    assert!(rt.presented("header").is_none());
    let at = rect(&rt, "phone/to/pages");
    tap(&mut rt, at, 1.0);
    // The list of pages is longer than the window.
    let at = rect(&rt, "nav-group/components");
    tap(&mut rt, at, 1.5);
    rt.update(|_, tx| tx.scroll_into_view("nav/forms"));
    settle(&mut rt);
    let at = rect(&rt, "nav/forms");
    assert!(at[3] >= 44.0, "{at:?}");
    tap(&mut rt, at, 2.0);
    assert_eq!(rt.state.page(), Page::Forms);
    // The bar leads back to the list, and the system's way back does the same.
    let at = rect(&rt, "phone/back");
    tap(&mut rt, at, 3.0);
    assert!(rt.presented("nav/forms").is_some());
    show(&mut rt, Page::Charts);
    let at = rect(&rt, "phone/to/start");
    tap(&mut rt, at, 4.0);
    assert_eq!(rt.state.page(), Page::Start);

    let rt = open(false, (1200.0, 800.0), [0.0; 4]);
    assert!(rt.presented("header").is_some());
    assert!(rt.presented("phone").is_none());
}

#[test]
fn mog002_the_way_back_of_the_system_leads_to_the_list() {
    let mut rt = open(false, PHONE, EDGES);
    show(&mut rt, Page::Charts);
    rt.key(KeyEvent::from(Key::Escape));
    settle(&mut rt);
    assert!(rt.presented("nav/charts").is_some());
}

#[test]
fn mog003_a_phone_held_sideways_has_its_navigation_at_the_side() {
    let edges = [0.0, 47.0, 21.0, 47.0];
    let mut rt = open(false, (844.0, 390.0), edges);
    let rail = rect(&rt, "phone/navigation");
    assert_eq!((rail[0], rail[3]), (0.0, 390.0));
    show(&mut rt, Page::DataGrid);
    save(&mut rt, (844.0, 390.0), "mobile-gallery", "sideways");
}

/// The keys of the drawings of a page that the user moves and zooms: what stands in them may be small
/// and runs over their edges.
fn drawings(page: Page) -> &'static [&'static str] {
    match page {
        Page::Topology => &["topology/pane"],
        Page::Canvas => &["canvas/stage"],
        Page::Whiteboard => &["whiteboard/stage"],
        Page::NodeEditor => &["editor/pane"],
        Page::Machines => &["machine-words/pane"],
        Page::Proofs => &["proof-pullback/pane"],
        Page::Syntax => &["syntax-diagrams/pane"],
        Page::MindMaps => &["mind-maps/pane"],
        Page::Geometry => &["geometry-triangle/pane"],
        Page::Circuits => &["circuit-lamp/pane"],
        Page::Entities => &["entities-tables/pane"],
        Page::Timing => &["timing-spi/pane"],
        Page::Feynman => &["feynman-pair/pane"],
        Page::Quantum => &["quantum-teleport/pane"],
        Page::Tikz => &["tikz-flow/pane"],
        Page::Hierarchy => &["tree/pane"],
        Page::Network => &["network/graph"],
        Page::Roadmap => &["roadmap/grid"],
        Page::Diagrams => &[
            "diagrams/flow/pane",
            "diagrams/sequence/pane",
            "diagrams/graph/pane",
        ],
        _ => &[],
    }
}

/// What a page tells assistive technology, without what stands in its drawings.
fn told(rt: &Runtime<Gallery>, page: Page) -> Value {
    fn empty(node: &mut Value, pane: [f64; 4]) {
        let is_pane = (0..4).all(|k| {
            let side = node["bounds"][k].as_f64().unwrap_or(f64::NAN);
            (side - pane[k]).abs() < 0.5
        });
        if is_pane {
            node["children"] = Value::Null;
        }
        for child in node["children"].as_array_mut().into_iter().flatten() {
            empty(child, pane);
        }
    }
    let mut tree = serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
    for key in drawings(page) {
        empty(&mut tree, rect(rt, key).map(f64::from));
    }
    tree
}

/// What a finger cannot hit or see on a page: controls below 44 points and what runs out of the
/// window without a place that scrolls sideways.
fn faults(rt: &Runtime<Gallery>, page: Page) -> Vec<String> {
    let mut out = Vec::new();
    let tree = told(rt, page);
    // A text field tells only its line of text, whose frame is larger; links stand in a text.
    for role in [
        "button",
        "radio-button",
        "switch",
        "checkbox",
        "tab",
        "combobox",
    ] {
        for node in phone::within(&tree, role) {
            let b = &node["bounds"];
            let side = |k: usize| b[k].as_f64().unwrap_or(f64::NAN);
            if side(2) < 43.9 || side(3) < 43.9 {
                out.push(format!("{}: {role} {} {b}", page.id(), node["name"]));
            }
        }
    }
    out
}

/// The texts and controls beside a window of this width, apart from what a place that scrolls
/// sideways holds.
fn outside(rt: &Runtime<Gallery>, page: Page, width: f32) -> Vec<String> {
    fn look(node: &Value, width: f64, out: &mut Vec<String>) {
        let has = |action: &str| {
            let all = node["actions"].as_array();
            all.is_some_and(|all| all.iter().any(|a| a == action))
        };
        if has("scroll-left") || has("scroll-right") {
            return;
        }
        let b = &node["bounds"];
        let side = |k: usize| b[k].as_f64().unwrap_or_default();
        if side(0) < -0.5 || side(0) + side(2) > width + 0.5 {
            out.push(format!("{} {} {b}", node["role"], node["name"]));
        }
        for child in node["children"].as_array().into_iter().flatten() {
            look(child, width, out);
        }
    }
    let tree = told(rt, page);
    let mut out = Vec::new();
    look(&tree, f64::from(width), &mut out);
    out.iter()
        .map(|o| format!("{} is wider than the window: {o}", page.id()))
        .collect()
}

/// What stands below the window without a place that scrolls up and down to it.
fn unreachable(rt: &Runtime<Gallery>, page: Page, height: f32) -> Vec<String> {
    fn look(node: &Value, height: f64, out: &mut Vec<String>) {
        let has = |action: &str| {
            let all = node["actions"].as_array();
            all.is_some_and(|all| all.iter().any(|a| a == action))
        };
        if has("scroll-up") || has("scroll-down") {
            return;
        }
        let b = &node["bounds"];
        let side = |k: usize| b[k].as_f64().unwrap_or_default();
        if side(1) + side(3) > height + 0.5 {
            out.push(format!("{} {} {b}", node["role"], node["name"]));
        }
        for child in node["children"].as_array().into_iter().flatten() {
            look(child, height, out);
        }
    }
    let tree: Value = serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
    let mut out = Vec::new();
    look(&tree, f64::from(height), &mut out);
    out.iter()
        .map(|o| format!("{} cannot scroll to {o}", page.id()))
        .collect()
}

/// The key of the element that a page is about, or why it may begin in the lower half of a phone.
/// The other pages are lists of examples, each with its own words above it.
#[rustfmt::skip] // One page to a line, and those without content together.
fn content(page: Page) -> Option<Result<&'static str, &'static str>> {
    // Without a rule for the rest, so that a new page has to be named here.
    Some(match page {
        Page::Customers => Ok("workbench-board/stack"),
        Page::Analytics => Ok("analytics-board/stack"),
        Page::Project => Ok("project-board/stack"),
        Page::Notifications => Ok("notices/list"),
        Page::Activity => Ok("activity/list"),
        Page::Conversation => Ok("chat/messages"),
        Page::Talks => Ok("talk-kassel/messages"),
        Page::Questions => Ok("question/page"),
        Page::Mailbox => Ok("mailbox/list"),
        Page::Docking => Ok("docking/area"),
        Page::Ribbon => Ok("ribbon/panel"),
        Page::DataGrid => Ok("orders/root"),
        Page::RemoteGrid => Ok("remote/root"),
        Page::Pivot => Ok("pivot/grid"),
        Page::TaskList => Ok("tasks/root"),
        Page::Budget => Ok("budget/root"),
        Page::Documents => Ok("document/text"),
        Page::MarkdownEditor => Ok("markdown/source-scroll"),
        Page::BlockEditor => Ok("blocks/scroll"),
        Page::Comments => Ok("notes/scroll"),
        Page::Together => Ok("mira-notes/scroll"),
        Page::Bibliography => Ok("works"),
        Page::JsonTree => Ok("json/tree"),
        Page::Paged => Ok("offer/pages"),
        Page::ImageEditing => Ok("photo/stage"),
        Page::Canvas => Ok("canvas/stage"),
        Page::Whiteboard => Ok("whiteboard/stage"),
        Page::FileManager => Ok("files/list"),
        Page::FormDesigner => Ok("form-designer/palette"),
        Page::Print => Ok("print-view/preview/0"),
        Page::Networks => Ok("networks/pane"),
        Page::Hierarchy => Ok("tree/pane"),
        Page::Topology => Ok("topology/pane"),
        Page::NodeEditor => Ok("editor/pane"),
        Page::Machines => Ok("machine-words/pane"),
        Page::Proofs => Ok("proof-pullback/pane"),
        Page::Syntax => Ok("syntax-diagrams/pane"),
        Page::MindMaps => Ok("mind-maps/pane"),
        Page::Geometry => Ok("geometry-triangle/pane"),
        Page::Circuits => Ok("circuit-lamp/pane"),
        Page::Entities => Ok("entities-tables/pane"),
        Page::Timing => Ok("timing-spi/pane"),
        Page::Feynman => Ok("feynman-pair/pane"),
        Page::Quantum => Ok("quantum-teleport/pane"),
        Page::Tikz => Ok("tikz-flow/pane"),
        Page::Logs => Ok("logs/lines"),
        Page::Services => Err("the states above the list are its summary and its filter"),
        // The choices are what this page is about.
        Page::ChartBuilder => Ok("chart-builder/choices"),
        Page::Network => Ok("network/graph"),
        Page::Roadmap => Ok("roadmap/grid"),
        Page::Calendar => Ok("calendar/grid"),
        Page::Resources => Ok("resources/grid"),
        Page::Board => Ok("board/board"),
        Page::Bookings => Ok("rooms/grid"),
        Page::Planning => Ok("gantt/head"),
        Page::Capacity => Ok("capacity/grid"),
        Page::Portfolio => Ok("portfolio/scroll"),
        Page::Alignment => Ok("globins/pane"),
        Page::Membrane => Ok("pump/pane"),
        Page::Phylogeny => Ok("descent/pane"),
        Page::Pedigree => Ok("family/pane"),
        Page::Exchange => Ok("exchange-plan/head"),
        Page::Marks => Ok("marks/page/view/pages"),
        Page::Latex => Ok("latex/editor/source/lines"),
        Page::Appointments => Err("the choice of the time zone and of the dates is its subject"),
        Page::Start | Page::FormulaInput | Page::Report | Page::Forms | Page::Properties
        | Page::Navigation | Page::Commands | Page::States | Page::Approvals | Page::Rules | Page::Versions
        | Page::Phones | Page::Sparklines | Page::Charts | Page::Live | Page::Price
        | Page::Statistical | Page::Delivery | Page::Shares | Page::Goals | Page::Distributions
        | Page::Scientific | Page::Ranges | Page::Functions | Page::Directions | Page::Maps
        | Page::Formulas | Page::Algorithms | Page::References | Page::Chess | Page::Chemistry
        | Page::Chords | Page::Compare | Page::Trends | Page::Export | Page::Tours
        | Page::Diagrams | Page::Images | Page::Overview | Page::Plot | Page::Video
        | Page::Spreadsheet | Page::Pies | Page::Standard(_) | Page::Planned(_) => return None,
    })
}

/// What begins below 45 of 100 parts of the height.
fn low(rt: &Runtime<Gallery>, page: Page, height: f32) -> Option<String> {
    let key = content(page)?.ok()?;
    let top = rect(rt, key)[1];
    (top > height * 0.45).then(|| format!("{}: {key} begins only at {top}", page.id()))
}

/// Opens every fourth page from `part` on; four tests share the pages, so that they run at the
/// same time.
fn walk(part: usize) {
    let mut found = Vec::new();
    let mut wide = Vec::new();
    for pages in PAGES.chunks(WALK * 4) {
        let mut rt = open(false, NARROWEST, EDGES);
        for page in pages.iter().skip(part).step_by(4) {
            show(&mut rt, *page);
            found.extend(faults(&rt, *page));
            wide.extend(low(&rt, *page, NARROWEST.1));
            if !page.id().starts_with("rune-") {
                wide.extend(outside(&rt, *page, NARROWEST.0));
                wide.extend(unreachable(&rt, *page, NARROWEST.1));
            }
            save(&mut rt, NARROWEST, "mobile-gallery", page.id());
        }
    }
    // The button of the comparison of texts is Rune's, and so is the sign at a line of LaTeX, which the
    // list of problems has too, large enough for a finger.
    found.retain(|f| {
        let foreign = [
            "rune-",
            "versions: button \"Show more lines",
            "latex: button \"Undefined control sequence.\"",
        ];
        !foreign.iter().any(|start| f.starts_with(start))
    });
    found.extend(wide);
    assert!(found.is_empty(), "{}", found.join("\n"));
}

#[test]
fn mog010_pages_open_on_a_phone_1() {
    walk(0);
}

#[test]
fn mog010_pages_open_on_a_phone_2() {
    walk(1);
}

#[test]
fn mog010_pages_open_on_a_phone_3() {
    walk(2);
}

#[test]
fn mog010_pages_open_on_a_phone_4() {
    walk(3);
}

/// The first thing on the page of a plan is the plan, not its controls.
#[test]
fn mog010_a_plan_begins_in_the_upper_third() {
    let mut rt = open(false, NARROWEST, EDGES);
    show(&mut rt, Page::Planning);
    let [_, top, ..] = rect(&rt, "gantt/head");
    assert!(top < NARROWEST.1 / 3.0, "{top}");
    let at = rect(&rt, "gantt/toolbar/more");
    tap(&mut rt, at, 1.0);
    let items = names(&rt, "menu-item");
    assert!(items.iter().any(|i| i == "Today"), "{items:?}");
}

/// The buttons for more and for files stand beside the choice in the head of a plan, not on it.
#[test]
fn mog010_the_head_of_a_plan_has_room_for_both_buttons() {
    let heads = [
        (Page::Planning, "gantt"),
        (Page::Capacity, "capacity"),
        (Page::Portfolio, "portfolio"),
    ];
    for size in [NARROWEST, PHONE] {
        let mut rt = open(false, size, EDGES);
        for (page, key) in heads {
            show(&mut rt, page);
            let [left, _, wide, _] = rect(&rt, &format!("{key}/toolbar/choice"));
            let more = rect(&rt, &format!("{key}/toolbar/more"))[0];
            assert!(
                left + wide <= more + 0.5,
                "{key}: {} on {more}",
                left + wide
            );
        }
    }
}

#[test]
fn mog011_the_settings_in_the_dark() {
    let mut rt = open(true, PHONE, EDGES);
    save(&mut rt, PHONE, "mobile-gallery", "start-dark");
    for (tab, time) in [("pages", 1.0), ("settings", 2.0)] {
        let at = rect(&rt, &format!("phone/to/{tab}"));
        tap(&mut rt, at, time);
        save(&mut rt, PHONE, "mobile-gallery", tab);
    }
    let at = rect(&rt, "appearance/light");
    tap(&mut rt, at, 3.0);
    assert_eq!(rt.state.appearance(), Appearance::Light);
}

#[test]
fn mog003_every_page_stands_in_the_list() {
    let mut rt = open(false, (390.0, 6000.0), EDGES);
    rt.state.unfold_all();
    let at = rect(&rt, "phone/to/pages");
    tap(&mut rt, at, 1.0);
    for page in PAGES {
        assert!(
            rt.presented(&format!("nav/{}", page.id())).is_some(),
            "{} is not in the list",
            page.id()
        );
    }
}

/// The page with the layouts for phones, on a desk.
#[test]
fn mog010_the_page_phone_layouts_shows_each_part_on_a_desk() {
    let size = (1200.0, 800.0);
    let mut rt = open(false, size, [0.0; 4]);
    rt.set_touch_controls(false);
    show(&mut rt, Page::Phones);
    save(&mut rt, size, "mobile-gallery", "desk-frame");
    let at = rect(&rt, "phones/app/to/Orders");
    tap(&mut rt, at, 1.0);
    for (part, time) in [("cards", 2.0), ("stack", 3.0), ("toolbar", 4.0)] {
        let at = rect(&rt, &format!("phones/part/{part}"));
        tap(&mut rt, at, time);
        settle(&mut rt);
        save(&mut rt, size, "mobile-gallery", &format!("desk-{part}"));
    }
}

/// The app has no page of its own, stands on the Rune revision of the root and asks for one
/// permission only.
#[test]
fn mog020_mog023_the_app_is_only_an_entry() {
    let lock = include_str!("../Cargo.lock");
    let own = include_str!("../examples/mobile/Cargo.lock");
    let rune = |lock: &str| {
        let mut all: Vec<String> = lock
            .lines()
            .filter(|l| {
                l.contains("anomalyco/rune?rev=") || l.contains("rune-theme-projectious?rev=")
            })
            .filter_map(|l| l.split('"').nth(1).map(str::to_owned))
            .collect();
        all.sort();
        all.dedup();
        all
    };
    assert_eq!(rune(own), rune(lock));
    let manifest = include_str!("../examples/mobile/AndroidManifest.xml");
    let asked: Vec<&str> = manifest
        .lines()
        .filter(|l| l.contains("uses-permission"))
        .collect();
    assert_eq!(asked.len(), 1);
    assert!(asked[0].contains("ACCESS_NETWORK_STATE"));
    for file in [
        include_str!("../examples/mobile/src/lib.rs"),
        include_str!("../examples/mobile/src/main.rs"),
    ] {
        assert!(file.lines().count() < 50, "pages belong to the gallery");
    }
}

/// The features in the list that follows `start` in the text of a manifest, in order.
fn features<'a>(manifest: &'a str, start: &str) -> Vec<&'a str> {
    let list = manifest.split_once(start).unwrap().1;
    let list = list.split_once("features = [").unwrap().1;
    let mut names: Vec<_> = list
        .split_once(']')
        .unwrap()
        .0
        .split(',')
        .map(|name| name.trim().trim_matches('"'))
        .filter(|name| !name.is_empty())
        .collect();
    names.sort_unstable();
    names
}

// The app has the same pages, so it does not build without a feature that the example needs.
#[test]
fn mog020_the_app_has_every_feature_of_the_gallery() {
    let app = include_str!("../examples/mobile/Cargo.toml");
    let root = include_str!("../Cargo.toml");
    assert_eq!(
        features(app, "[dependencies.rune-kit-extended]"),
        features(root, "name = \"gallery\"\n")
    );
}
