//! Headless tests of the gallery's pages for large networks, the tree diagram, the systems and the
//! node editor. They write their pictures to `target/gallery/graph-pages/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(all(feature = "charts-core", feature = "planning", feature = "node-editor"))]

#[path = "../examples/gallery/app.rs"]
mod app;

use std::path::PathBuf;

use app::{Appearance, Gallery, Page};
use rune::render::cpu_boot::{CpuPainter, Scene, Target, attach_text};
use rune::{Env, Key, KeyEvent, Mods, Runtime};

const WIDE: (u32, u32) = (1_200, 800);
const NARROW: (u32, u32) = (390, 844);
const PAGES: [&str; 4] = ["networks", "tree-diagram", "topology", "node-editor"];

fn open(id: &str, dark: bool, pixels: (u32, u32)) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    if dark {
        gallery.set_appearance(Appearance::Dark);
    }
    gallery.set_page(Page::from_id(id).unwrap());
    let size = (pixels.0 as f32, pixels.1 as f32);
    let mut rt = Runtime::new(gallery, app::view, size, Env::new(dark, 1.0));
    rt.set_srgb_blend(true);
    attach_text(&mut rt.text.atlas);
    settle(&mut rt);
    rt
}

fn settle(rt: &mut Runtime<Gallery>) {
    for dt in [1.0 / 60.0, 1.0 / 60.0, 1.0, 1.0, 1.0 / 60.0] {
        rt.frame(dt);
    }
}

fn click(rt: &mut Runtime<Gallery>, key: &str) {
    rt.click(key);
    settle(rt);
}

fn said(rt: &Runtime<Gallery>, key: &str) -> String {
    let details = rt.element_details(key).unwrap();
    details.displayed_text().unwrap_or_default().to_owned()
}

fn tree(rt: &Runtime<Gallery>) -> String {
    rt.accessibility_json().to_string()
}

fn picture(rt: &mut Runtime<Gallery>, size: (u32, u32), name: &str) {
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let clear = rt.clear_color();
    let scene = Scene::new(&rt.instances, &rt.text.atlas, &rt.images, size, clear)
        .srgb_blend(true)
        .fade_stops(rt.fade_stops())
        .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (size.0 * size.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, size.0, size.1));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let png = rune::image::encode_png_rgba8(size.0, size.1, &pixels).unwrap();
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/gallery/graph-pages");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(format!("{name}.png")), png).unwrap();
}

#[test]
fn every_page_is_drawn_light_dark_and_narrow() {
    for id in PAGES {
        for (name, dark, size) in [
            ("light", false, WIDE),
            ("dark", true, WIDE),
            ("narrow", false, NARROW),
        ] {
            let mut rt = open(id, dark, size);
            picture(&mut rt, size, &format!("{id}-{name}"));
        }
    }
}

/// Cards open at a size that can be read, on a desk and on a phone.
#[test]
fn every_drawing_of_cards_opens_large_enough_to_read() {
    for (id, key, card) in [
        ("tree-diagram", "tree/scale", "tree/node/ada"),
        ("topology", "topology/scale", "topology/node/orders"),
        ("node-editor", "editor/scale", "editor/pane:node:orders"),
    ] {
        let wide = open(id, false, WIDE);
        let shown = said(&wide, key);
        let percent: f32 = shown.trim_end_matches('%').trim().parse().unwrap();
        assert!(percent >= 85.0, "{id}: {shown}");
        // A phone has no room for the scale, but shows the card at its natural size.
        let width = |rt: &Runtime<Gallery>| {
            let ([_, _, width, _], ..) = rt.presented(card).unwrap();
            width
        };
        let at_desk = width(&wide);
        // A window with the whole gallery is large; two at once are too much for the stack.
        drop(wide);
        let at_phone = width(&open(id, false, NARROW));
        let natural = at_desk / percent * 100.0;
        assert!(at_phone > natural * 0.98, "{id}: {at_phone} of {natural}");
    }
}

/// Where a drawing begins that does not fit: a tree at its top, a graph of nodes at its upper left
/// corner, and the title of a group that is cut at the left moves into view.
#[test]
fn drawings_begin_where_their_requirements_say() {
    let rect = |rt: &Runtime<Gallery>, key: &str| rt.presented(key).unwrap().0;
    let within = |inner: [f32; 4], pane: [f32; 4]| {
        let low = inner[0] >= pane[0] && inner[1] >= pane[1];
        let right = inner[0] + inner[2] <= pane[0] + pane[2];
        low && right && inner[1] + inner[3] <= pane[1] + pane[3]
    };
    for size in [WIDE, NARROW] {
        let rt = open("tree-diagram", false, size);
        let (top, pane) = (rect(&rt, "tree/node/ada"), rect(&rt, "tree/pane"));
        assert!(within(top, pane), "{top:?} in {pane:?}");
        // One of the next level shows as a whole too, whatever the direction.
        let next = rect(&rt, "tree/node/cleo");
        assert!(within(next, pane), "{next:?} in {pane:?}");

        let rt = open("node-editor", false, size);
        let first = rect(&rt, "editor/pane:node:orders");
        let pane = rect(&rt, "editor/pane");
        assert!(within(first, pane), "{first:?} in {pane:?}");
        assert!(first[0] - pane[0] < 48.0, "{first:?} in {pane:?}");

        let rt = open("topology", false, size);
        let (group, pane) = (rect(&rt, "topology/node/eu"), rect(&rt, "topology/pane"));
        assert!(group[0] < pane[0], "the group is not cut: {group:?}");
        let button = rect(&rt, "topology/fold/eu");
        assert!(within(button, pane), "{button:?} in {pane:?}");
        assert!(button[0] - pane[0] < 48.0, "{button:?} in {pane:?}");
    }
}

#[test]
fn a_network_takes_another_size_and_arrangement() {
    let mut rt = open("networks", false, WIDE);
    assert!(tree(&rt).contains("120"));
    click(&mut rt, "networks/size/1");
    click(&mut rt, "networks/way/1");
    assert!(tree(&rt).contains("600"));
    picture(&mut rt, WIDE, "networks-600-layers");
}

#[test]
fn the_people_open_and_close() {
    let mut rt = open("tree-diagram", false, WIDE);
    assert!(!tree(&rt).contains("Mia Yilmaz"));
    click(&mut rt, "tree/fold/eva");
    assert!(tree(&rt).contains("Mia Yilmaz"));
    assert_eq!(said(&rt, "tree/said"), "Opened: Eva Lind");
    click(&mut rt, "tree/way/1");
    picture(&mut rt, WIDE, "tree-diagram-right");
}

#[test]
fn a_new_report_changes_the_systems() {
    let mut rt = open("topology", false, WIDE);
    assert!(tree(&rt).contains("Disk is full"));
    click(&mut rt, "topology/report/0");
    assert!(!tree(&rt).contains("Disk is full"));
}

#[test]
fn a_step_is_added_and_taken_back() {
    let mut rt = open("node-editor", false, WIDE);
    click(&mut rt, "editor/add/text");
    assert_eq!(said(&rt, "editor/said"), "Added 1 node");
    picture(&mut rt, WIDE, "node-editor-added");
    click(&mut rt, "editor/undo");
    assert_eq!(said(&rt, "editor/said"), "Undone");
}

#[test]
fn a_person_goes_and_the_company_comes_back() {
    let mut rt = open("tree-diagram", false, WIDE);
    click(&mut rt, "tree/node/hana");
    picture(&mut rt, WIDE, "tree-diagram-selected");
    click(&mut rt, "tree/edit/delete");
    assert_eq!(said(&rt, "tree/said"), "Deleted Hana Ito");
    assert!(is_gone(&rt, "tree/node/hana"));
    click(&mut rt, "tree/edit/undo");
    assert!(!is_gone(&rt, "tree/node/hana"));
    click(&mut rt, "tree/edit/redo");
    click(&mut rt, "tree/reset");
    assert!(!is_gone(&rt, "tree/node/hana"));
    assert_eq!(said(&rt, "tree/said"), "As at the start");
}

/// Another arrangement keeps what the user changed, and undo brings back the one before.
#[test]
fn an_arrangement_keeps_a_new_package() {
    let mut rt = open("networks", false, WIDE);
    let chosen = |rt: &Runtime<Gallery>, name: &str| {
        fn find(node: &serde_json::Value, name: &str) -> Option<String> {
            if node["name"] == name && node["role"] != "group" {
                return Some(node.to_string());
            }
            let mut children = node["children"].as_array()?.iter();
            children.find_map(|child| find(child, name))
        }
        let found = find(&serde_json::from_str(&tree(rt)).unwrap(), name).unwrap();
        found.contains("\"checked\"")
    };
    click(&mut rt, "networks/edit/add");
    click(&mut rt, "networks/name/done");
    assert_eq!(said(&rt, "networks/said"), "Added 1 package");
    click(&mut rt, "networks/way/2");
    assert!(tree(&rt).contains("New node"));
    assert!(chosen(&rt, "Down"));
    picture(&mut rt, WIDE, "networks-added");
    click(&mut rt, "networks/edit/undo");
    assert!(chosen(&rt, "Forces"));
    click(&mut rt, "networks/edit/undo");
    assert!(!tree(&rt).contains("New node"));
}

/// A new report leaves what the user changed.
#[test]
fn a_report_keeps_a_deleted_system() {
    let mut rt = open("topology", false, WIDE);
    click(&mut rt, "topology/node/search");
    click(&mut rt, "topology/edit/delete");
    assert_eq!(said(&rt, "topology/said"), "Deleted 1 part");
    click(&mut rt, "topology/report/0");
    assert!(is_gone(&rt, "topology/node/search"));
    // Back again it has the state of the last report, not the one from before.
    click(&mut rt, "topology/edit/undo");
    click(&mut rt, "topology/report/1");
    assert!(tree(&rt).contains("Disk is full"));
    click(&mut rt, "topology/node/orders");
    click(&mut rt, "topology/edit/delete");
    click(&mut rt, "topology/report/0");
    click(&mut rt, "topology/edit/undo");
    assert!(!tree(&rt).contains("Disk is full"));
    click(&mut rt, "topology/report/1");
    click(&mut rt, "topology/reset");
    picture(&mut rt, WIDE, "topology-reset");
    assert!(!is_gone(&rt, "topology/node/search"));
}

/// The graph of the page with diagrams is edited and comes back.
#[test]
fn a_service_goes_with_its_links_and_the_graph_comes_back() {
    let tall = (1_200, 3_200);
    let mut rt = open("diagrams", false, tall);
    click(&mut rt, "diagrams/graph/node/orders");
    click(&mut rt, "diagrams/graph/edit/delete");
    assert_eq!(
        said(&rt, "diagrams/graph-said"),
        "Reported: deleted 1 service"
    );
    assert!(is_gone(&rt, "diagrams/graph/node/orders"));
    assert!(is_gone(&rt, "diagrams/graph/link/orders-billing-7"));
    click(&mut rt, "diagrams/graph/edit/undo");
    assert!(!is_gone(&rt, "diagrams/graph/link/orders-billing-7"));
    click(&mut rt, "diagrams/graph/node/orders");
    picture(&mut rt, tall, "diagrams-selected");
    click(&mut rt, "diagrams/graph/edit/redo");
    click(&mut rt, "diagrams/graph/reset");
    assert!(!is_gone(&rt, "diagrams/graph/node/orders"));
    assert!(tree(&rt).contains("Nothing selected"));
    let phone = (390, 3_600);
    let mut rt = open("diagrams", true, phone);
    picture(&mut rt, phone, "diagrams-phone");
}

/// Writes over the text of the graph.
fn write(rt: &mut Runtime<Gallery>, text: &str) {
    click(rt, "diagrams/graph-text/text");
    rt.key(KeyEvent {
        key: Key::Command('a'),
        mods: Mods {
            ctrl: true,
            ..Mods::default()
        },
    });
    rt.paste(text);
    settle(rt);
}

/// The drawing and its text are one: what is changed in one of them shows in the other.
#[test]
fn a_graph_and_its_text_change_together() {
    let mut rt = open("diagrams", false, (1_200, 3_600));
    let text = |rt: &Runtime<Gallery>| {
        let mut nodes = vec![rt.accessibility_json()];
        while let Some(node) = nodes.pop() {
            if let (true, Some(text)) =
                (node["name"] == "Services and links", node["value"].as_str())
            {
                return text.to_owned();
            }
            nodes.extend(node["children"].as_array().into_iter().flatten().cloned());
        }
        panic!("the text is not there");
    };
    let before = text(&rt);
    assert!(before.contains("orders -> users") && before.contains("orders \"Orders\""));
    click(&mut rt, "diagrams/graph/node/orders");
    click(&mut rt, "diagrams/graph/edit/delete");
    let after = text(&rt);
    assert!(!after.contains("orders") && after.contains("accounts -> users"));
    assert_eq!(said(&rt, "diagrams/graph-text/status"), "Drawn as written");
    click(&mut rt, "diagrams/graph/edit/undo");
    assert!(text(&rt).contains("orders -> users"));

    write(
        &mut rt,
        "# Two\na \"A\" x at 0, 0\nb \"B\" at 1, 0.5\na -> b: asks\n",
    );
    assert!(is_gone(&rt, "diagrams/graph/node/orders"));
    click(&mut rt, "diagrams/graph/node/b");
    click(&mut rt, "diagrams/graph/edit/add");
    click(&mut rt, "diagrams/graph/name/done");
    let lines = "# Two\na \"A\" x at 0, 0\nb \"B\" at 1, 0.5\nnode-1 \"New node\" at ";
    let now = text(&rt);
    assert!(now.starts_with(lines), "{now}");
    assert!(now.contains("a -> b: asks\nb -> node-1"), "{now}");

    // What is half written stays when the drawing changes.
    write(&mut rt, "a:b \"A\" x at 0, 0\nb \"B\" at 1, 0\nb -> a:b\n");
    assert_eq!(said(&rt, "diagrams/graph-text/status"), "Drawn as written");
    let half = "a:b \"A\" x at 0, 0\nb \"B2\" at 1, 0\nc \"C\" at 2, 0\nb -> c\nc -> \n";
    write(&mut rt, half);
    click(&mut rt, "diagrams/graph/node/a:b");
    click(&mut rt, "diagrams/graph/edit/delete");
    let rest = "b \"B2\" at 1, 0\nc \"C\" at 2, 0\nb -> c\nc -> \n";
    assert_eq!(text(&rt), rest);

    // Once the mistake is gone with its node, the rest of the text is drawn.
    write(&mut rt, "a \"A\" x at 0, 0\nb \"B\" at 1, 0\n");
    write(
        &mut rt,
        "a \"A\" x at 0, 0\nb \"B at 1, 0\nc \"C\" at 2, 0\n",
    );
    click(&mut rt, "diagrams/graph/node/b");
    click(&mut rt, "diagrams/graph/edit/delete");
    assert_eq!(said(&rt, "diagrams/graph-text/status"), "Drawn as written");
    assert!(!is_gone(&rt, "diagrams/graph/node/c"));
    click(&mut rt, "diagrams/graph/reset");
    assert_eq!(text(&rt), before);
}

fn is_gone(rt: &Runtime<Gallery>, key: &str) -> bool {
    rt.element_details(key).is_none()
}
