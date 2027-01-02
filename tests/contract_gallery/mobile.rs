//! `mobile-gallery@v1`: the gallery in the frame of a phone, its pages at 360 by 780 points, and the files
//! of the two apps.
//!
//! The contract gives the places of the shell only as `start`, `pages` and `settings`; the tests look for
//! these words as names, in any case of the letters.
#![allow(clippy::disallowed_methods)]

use rune_kit_extended::rune::{BackGestureEvent, ElementInfo};
use rune_kit_extended::view::messages::MobileMessages;

use crate::app::{Appearance, Gallery, PAGES};
use crate::catalog::{ADDS, FILLS, SAMPLES};
use crate::common::{
    PHONE, WINDOW, Window, all_words, at, beyond, element, get, go, inside, is_seen, is_there,
    named, on_phone, push, window,
};
use crate::support::{settle, type_text};

const TALL: (f32, f32) = (390.0, 844.0);

/// The button of a place of the shell.
fn place(rt: &Window, id: &str) -> Option<ElementInfo> {
    let fits = |e: &ElementInfo| {
        let name = e
            .accessible_name
            .as_deref()
            .or(e.text.as_deref())
            .unwrap_or_default();
        name.eq_ignore_ascii_case(id) && e.focusable && is_seen(e)
    };
    rt.elements().into_iter().rfind(|e| !e.exiting && fits(e))
}

fn go_to(rt: &mut Window, id: &str) {
    let found = place(rt, id).unwrap_or_else(|| panic!("no place {id}"));
    push(rt, &found.path);
}

fn has_shell(rt: &Window) -> bool {
    ["start", "pages", "settings"]
        .iter()
        .all(|id| place(rt, id).is_some())
}

/// The system's way back; false leaves the app to the system.
fn back(rt: &mut Window) -> bool {
    let taken = rt.back_gesture(BackGestureEvent::Committed);
    settle(rt);
    taken
}

/// `MOG-001`, J1.1: on a phone the frame with its places shows, and not the title bar of the desk; at 1,200
/// by 800 points it is the other way round.
#[test]
fn mog001_a_phone_has_the_mobile_frame() {
    for size in [PHONE, TALL] {
        let rt = on_phone("#start", size);
        assert!(has_shell(&rt), "{size:?}: {}", all_words(&rt));
        assert!(
            !is_there(&rt, "navigation-toggle"),
            "the title bar of the desk shows"
        );
        let bottom = place(&rt, "pages").unwrap().rect;
        assert!(
            bottom[1] > size.1 - 120.0,
            "the places are not at the bottom: {bottom:?}"
        );
    }
    let rt = window(Gallery::new(), WINDOW);
    assert!(is_there(&rt, "navigation-toggle") && place(&rt, "settings").is_none());
}

/// `MOG-001`: the frame begins below the first breakpoint, 640 points, without touch too.
#[test]
fn mog001_the_breakpoint_is_the_limit() {
    assert!(has_shell(&window(Gallery::new(), (639.0, 800.0))));
    assert!(!has_shell(&window(Gallery::new(), (640.0, 800.0))));
}

/// `MOG-001`, J1.3: held sideways, lower than 480 points and used by touch, the places stand at the side.
#[test]
fn mog001_held_sideways_the_places_stand_at_the_side() {
    let rt = on_phone("#start", (844.0, 479.0));
    assert!(has_shell(&rt));
    let side = place(&rt, "pages").unwrap().rect;
    assert!(side[0] + side[2] < 300.0, "{side:?}");
    assert!(
        !has_shell(&on_phone("#start", (844.0, 480.0))),
        "480 points are not lower than 480"
    );
    assert!(
        !has_shell(&window(Gallery::new(), (844.0, 479.0))),
        "a low window without touch is no phone"
    );
}

/// `MOG-002`, J1.2: the button of the bar leads from an example to its page and from the page to the list.
#[test]
fn mog002_the_button_of_the_bar_leads_back() {
    let mut rt = on_phone("#forms/order", TALL);
    let name = MobileMessages::default().back;
    let button = |rt: &Window| {
        named(rt, &name)
            .unwrap_or_else(|| panic!("no button {name}"))
            .path
    };
    let path = button(&rt);
    push(&mut rt, &path);
    assert_eq!((rt.state.page().id(), rt.state.example()), ("forms", None));
    let path = button(&rt);
    push(&mut rt, &path);
    assert!(is_there(&rt, "search"), "the list does not show");
}

/// `MOG-002`: the system's way back does the same, and on the list, the settings and the start page leaves
/// the app to the system.
#[test]
fn mog002_the_way_back_of_the_system() {
    let mut rt = on_phone("#forms/order", TALL);
    assert!(back(&mut rt));
    assert_eq!((rt.state.page().id(), rt.state.example()), ("forms", None));
    assert!(back(&mut rt));
    assert!(is_there(&rt, "search"));
    assert!(!back(&mut rt), "the list keeps the way back");
    for id in ["settings", "start"] {
        go_to(&mut rt, id);
        assert!(!back(&mut rt), "{id} keeps the way back");
    }
}

/// `MOG-003`, J1.2: the list holds every page with its mark, and the search opens one.
#[test]
fn mog003_the_list_holds_every_page() {
    let mut rt = on_phone("#start", TALL);
    go_to(&mut rt, "pages");
    rt.state.unfold_all();
    settle(&mut rt);
    for page in PAGES.iter().filter(|p| p.id() != "start") {
        assert!(
            is_there(&rt, &format!("nav/{}", page.id())),
            "{} is not in the list",
            page.id()
        );
    }
    let marked = get(&rt, &format!("nav/{}", ADDS[0].0));
    assert!(
        marked
            .accessible_name
            .is_some_and(|n| n.contains("Extended")),
        "the mark is missing"
    );
    push(&mut rt, "search");
    type_text(&mut rt, "data states");
    push(&mut rt, "nav/states");
    assert_eq!(rt.state.page().id(), "states");
}

/// `MOG-003`, J1.5: appearance, theme, size and less motion are in the settings, and the appearance changes.
#[test]
fn mog003_the_settings_change_the_appearance() {
    let mut rt = on_phone("#start", TALL);
    go_to(&mut rt, "settings");
    for key in [
        "appearance/light",
        "appearance/dark",
        "theme",
        "size/larger",
        "less-motion",
    ] {
        assert!(is_there(&rt, key), "the settings have no {key}");
    }
    push(&mut rt, "appearance/dark");
    assert_eq!(rt.state.appearance(), Appearance::Dark);
}

/// `MOG-010`, J1.4: every sixteenth page, from `start` on, at 360 by 780 points: nothing stands outside of the
/// window beside what scrolls sideways or belongs to a drawing.
fn check_width(start: usize) {
    for page in PAGES.iter().skip(start).step_by(16) {
        let rt = on_phone(&format!("#{}", page.id()), PHONE);
        let found = beyond(&rt, &format!("page/{}", page.id()), -0.5, PHONE.0 + 0.5);
        assert!(found.is_empty(), "{}: {found:?}", page.id());
    }
}

macro_rules! widths {
    ($($name:ident $start:literal),*) => {
        $(
            /// `MOG-010`: a sixteenth of all pages.
            #[test]
            fn $name() {
                check_width($start);
            }
        )*
    };
}
widths!(
    mog010_nothing_stands_outside_01 0,
    mog010_nothing_stands_outside_02 1,
    mog010_nothing_stands_outside_03 2,
    mog010_nothing_stands_outside_04 3,
    mog010_nothing_stands_outside_05 4,
    mog010_nothing_stands_outside_06 5,
    mog010_nothing_stands_outside_07 6,
    mog010_nothing_stands_outside_08 7,
    mog010_nothing_stands_outside_09 8,
    mog010_nothing_stands_outside_10 9,
    mog010_nothing_stands_outside_11 10,
    mog010_nothing_stands_outside_12 11,
    mog010_nothing_stands_outside_13 12,
    mog010_nothing_stands_outside_14 13,
    mog010_nothing_stands_outside_15 14,
    mog010_nothing_stands_outside_16 15
);

/// `MOG-010`: what stands below the window is reached by scrolling.
#[test]
fn mog010_a_long_page_scrolls() {
    let mut rt = on_phone("#forms", PHONE);
    assert!(
        get(&rt, "example/files").visible[3] < 1.0,
        "the page is not longer than the window"
    );
    rt.update(|_, tx| tx.scroll_into_view("example/files".to_owned()));
    settle(&mut rt);
    assert!(is_seen(&get(&rt, "example/files")));
}

/// `MOG-012`, `gallery-application@v7`: the gallery's own controls are at least 44 by 44 points on touch.
#[test]
fn mog012_the_controls_are_large_enough() {
    let mut rt = on_phone("#forms", TALL);
    let large = |rt: &Window, key: &str| {
        let found = element(rt, key).unwrap_or_else(|| panic!("no {key}"));
        assert!(
            found.rect[2] >= 43.9 && found.rect[3] >= 43.9,
            "{key}: {:?}",
            found.rect
        );
    };
    large(&rt, "open/order");
    for id in ["start", "pages", "settings"] {
        let found = place(&rt, id).unwrap();
        assert!(
            found.rect[2] >= 43.9 && found.rect[3] >= 43.9,
            "{id}: {:?}",
            found.rect
        );
    }
    go_to(&mut rt, "settings");
    ["appearance/light", "theme", "size/larger", "less-motion"]
        .iter()
        .for_each(|key| large(&rt, key));
    for (page, keys) in [
        ("plot", ["control/mixed/Zoom in", "control/gantt/Next task"]),
        ("board", ["board-undo", "board-undo"]),
        ("data-grid", ["orders/accepts", "orders/group"]),
    ] {
        go(&mut rt, &format!("#{page}"));
        keys.iter().for_each(|key| large(&rt, key));
    }
}

/// `MOG-011`: a component that fills its page has at least 600 points with its controls, and the page
/// scrolls for it.
#[test]
fn mog011_a_filling_component_keeps_its_height() {
    for page in ["planning", "networks", "logs", "calendar"] {
        assert!(FILLS.contains(&page));
        let rt = on_phone(&format!("#{page}"), PHONE);
        let all = inside(&rt, &format!("page/{page}"));
        let end = all
            .iter()
            .map(|e| e.rect[1] + e.rect[3])
            .fold(0.0, f32::max);
        let head = get(&rt, "head").rect;
        assert!(
            end - head[1] - head[3] >= 600.0 - 0.5,
            "{page}: {} points",
            end - head[1] - head[3]
        );
    }
}

/// `MOG-011`: a table is shown as cards, so that no column needs a scroll to the side.
#[test]
fn mog011_a_table_becomes_cards() {
    let rt = on_phone("#data-grid", PHONE);
    let wide = at("#data-grid");
    let heads = |rt: &Window| {
        inside(rt, "page/data-grid")
            .iter()
            .filter(|e| e.role == "columnheader" && is_seen(e))
            .count()
    };
    assert!(
        heads(&wide) >= 7 && heads(&rt) < 7,
        "the table keeps its columns"
    );
}

/// The place of everything that belongs to one panel of a dashboard.
fn panel(rt: &Window, id: &str) -> [f32; 4] {
    let part = format!("analytics-board/panel/{id}");
    let own: Vec<ElementInfo> = rt
        .elements()
        .into_iter()
        .filter(|e| !e.exiting && e.path.contains(&part) && e.rect[2] > 0.0)
        .collect();
    assert!(!own.is_empty(), "no panel {id}");
    let least = |i: usize| own.iter().map(|e| e.rect[i]).fold(f32::MAX, f32::min);
    let most = |i: usize| {
        own.iter()
            .map(|e| e.rect[i] + e.rect[i + 2])
            .fold(0.0, f32::max)
    };
    [least(0), least(1), most(0) - least(0), most(1) - least(1)]
}

/// `MOG-011`: the panels of a dashboard stand in one stack, each below the one before, and not beside each
/// other as at the desk.
#[test]
fn mog011_a_dashboard_becomes_a_stack() {
    let beside = |rt: &Window| {
        let mut all = ["orders", "months", "products"].map(|id| panel(rt, id));
        all.sort_by(|a, b| a[1].total_cmp(&b[1]));
        all.windows(2).any(|p| p[1][1] < p[0][1] + p[0][3] - 1.0)
    };
    assert!(
        beside(&at("#analytics")),
        "the desk has no panels side by side"
    );
    assert!(
        !beside(&on_phone("#analytics", PHONE)),
        "the panels are no stack"
    );
}

/// `MOG-011`: a button shows the side column in the place of the component, and brings the component back.
#[test]
fn mog011_a_button_shows_the_side_column() {
    let mut rt = on_phone("#pivot", PHONE);
    let fields = |rt: &Window| {
        let all = rt.elements().into_iter();
        all.filter(|e| !e.exiting && is_seen(e) && e.path.contains("/fields/field/"))
            .count()
    };
    assert_eq!(fields(&rt), 0, "the side column takes the room at once");
    push(&mut rt, "pivot/side");
    assert!(fields(&rt) > 0, "the button does not show the fields");
    push(&mut rt, "pivot/side");
    assert_eq!(fields(&rt), 0, "the button does not bring the table back");
}

/// `MOG-013`: a page with a single example is about one component: it begins at 351 points at the latest. A
/// page that may begin later stands here with its reason; the contract names none.
#[test]
fn mog013_single_examples_begin_early() {
    let late: [(&str, &str); 0] = [];
    let mut found = Vec::new();
    for (page, example, _) in SAMPLES {
        let single = SAMPLES.iter().filter(|s| s.0 == *page).count() == 1;
        if !single || late.iter().any(|l| l.0 == *page) {
            continue;
        }
        let rt = on_phone(&format!("#{page}"), PHONE);
        // A page that fills the window has its component without a frame.
        if let Some(frame) = element(&rt, &format!("example/{example}"))
            && frame.rect[1] > 351.5
        {
            found.push((*page, frame.rect[1]));
        }
    }
    assert!(found.is_empty(), "begin too late: {found:?}");
}

/// `MOG-013`: the component of a page about one component begins at the latest at 45 of 100 parts of the
/// height: 0.45 * 780 = 351 points.
#[test]
fn mog013_the_component_begins_early() {
    for (page, key) in [
        ("planning", "gantt"),
        ("maps", "example/world"),
        ("properties", "example/inspector"),
    ] {
        let rt = on_phone(&format!("#{page}"), PHONE);
        let top = get(&rt, key).rect[1];
        assert!(top <= 351.5, "{page} begins at {top}");
    }
}

fn read(path: &str) -> String {
    let path = format!("{}/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The commit of the crate `rune` in a lock file.
fn rune_of(lock: &str) -> String {
    let package = lock
        .split("[[package]]")
        .find(|p| p.contains("name = \"rune\"\n"))
        .expect("no crate rune");
    let source = package
        .lines()
        .find(|l| l.starts_with("source"))
        .expect("rune has no source");
    source
        .trim_end_matches('"')
        .rsplit('#')
        .next()
        .unwrap()
        .to_owned()
}

/// `MOG-020`, J2.1: `examples/mobile` is a workspace with its own lock file on the same Rune revision, with
/// the package and the library of the contract.
#[test]
fn mog020_the_apps_are_a_workspace_of_their_own() {
    let manifest = read("examples/mobile/Cargo.toml");
    assert!(
        manifest
            .lines()
            .any(|l| l.trim().starts_with("[workspace]")),
        "no workspace of its own"
    );
    assert!(
        manifest.contains("name = \"gallery-mobile\"")
            && manifest.contains("name = \"gallery_mobile\"")
    );
    assert_eq!(
        rune_of(&read("examples/mobile/Cargo.lock")),
        rune_of(&read("Cargo.lock"))
    );
}

fn files(folder: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n != "target") {
                files(&path, out);
            }
        } else {
            out.push(path);
        }
    }
}

/// `MOG-023`: the only permission that the Android app names is `ACCESS_NETWORK_STATE`; and `[app]`: its
/// identity and the least systems stand in the packaging data.
#[test]
fn mog023_the_app_asks_for_one_permission_at_most() {
    let mut all = Vec::new();
    files(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/mobile"),
        &mut all,
    );
    let texts: Vec<String> = all
        .iter()
        .filter_map(|p| std::fs::read_to_string(p).ok())
        .collect();
    let mut asked = Vec::new();
    for text in &texts {
        for part in text.split("android.permission.").skip(1) {
            asked.push(
                part.chars()
                    .take_while(|c| c.is_ascii_uppercase() || *c == '_')
                    .collect::<String>(),
            );
        }
    }
    assert!(
        asked.iter().all(|p| p == "ACCESS_NETWORK_STATE"),
        "{asked:?}"
    );
    let has = |words: &str| texts.iter().any(|t| t.contains(words));
    assert!(
        has("work.projectious.runekitextended.gallery"),
        "another identity"
    );
    assert!(has("15.0") && has("26"), "the least systems are not named");
}
