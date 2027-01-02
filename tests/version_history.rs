//! Version history (`version-history@v2`), without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "patterns")]

use std::path::Path;

use rune_kit_extended::model::base::{Applied, Id, Loadable, RequestId};
use rune_kit_extended::model::form::{RecordField, Version};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::patterns::{
    VersionComparison, VersionHistory, VersionHistoryEvent, VersionHistoryState, VersionLimits,
};
use rune_kit_extended::view::tokens::Design;
use serde_json::Value;

#[path = "support/spacing.rs"]
mod spacing;

/// The host: it owns the versions and the state and records the events.
struct App {
    kit: Kit,
    versions: Loadable<Vec<Version>>,
    state: VersionHistoryState,
    events: Vec<VersionHistoryEvent>,
    /// The content of each version, by its place; the first is the present one.
    texts: Vec<String>,
    records: bool,
    /// Whether the host answers a choice at once.
    answers: bool,
    listens: bool,
    restorable: bool,
    stacked: bool,
    size: (f32, f32),
}

const PRESENT: &str =
    "# Delivery\n\nThe parts arrive on 19 May.\n\nThe papers are in the box.\nThe end.\n";
const FIRST: &str =
    "# Delivery\n\nThe parts arrive on 12 May.\n\nAsk Ben for the papers.\nThe end.\n";

fn versions() -> Vec<Version> {
    vec![
        Version::new("3", "Today, 09:14").author("Ada").present(),
        Version::new("2", "Monday, 16:02")
            .author("Ben")
            .note("Dates agreed with the supplier"),
        Version::new("1", "1 December, 11:30").author("Ada"),
    ]
}

fn app() -> App {
    App {
        kit: Kit::neutral(false),
        versions: Loadable::Ready(versions()),
        state: VersionHistoryState::new("h"),
        events: Vec::new(),
        texts: vec![PRESENT.into(), FIRST.into(), PRESENT.into()],
        records: false,
        answers: true,
        listens: true,
        restorable: true,
        stacked: false,
        size: (960.0, 560.0),
    }
}

fn record(text: &str) -> Vec<RecordField> {
    let present = text == PRESENT;
    let mut out = vec![
        RecordField::new("title", "Title", "Delivery"),
        RecordField::new("date", "Date", if present { "19 May" } else { "12 May" }),
    ];
    out.push(if present {
        RecordField::new("owner", "Owner", "")
    } else {
        RecordField::new("room", "Room", "2.14")
    });
    out
}

impl App {
    fn compared(&self, id: &Id) -> VersionComparison {
        let Loadable::Ready(versions) = &self.versions else {
            panic!("no versions");
        };
        let at = versions.iter().position(|v| v.id == *id).unwrap();
        let (earlier, present) = (&self.texts[at], &self.texts[0]);
        if self.records {
            VersionComparison::of_record(&record(earlier), &record(present)).unwrap()
        } else {
            VersionComparison::of_text(earlier, present, &VersionLimits::default()).unwrap()
        }
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut layer = Vec::new();
    let mut history = VersionHistory::new(
        |app: &App| &app.state,
        |app: &mut App| &mut app.state,
        |app: &App| &app.versions,
    )
    .stacked(app.stacked)
    .restorable(app.restorable);
    if app.listens {
        history = history.on_event(|app, event, _| {
            if let VersionHistoryEvent::Chosen { request, version } = &event
                && app.answers
            {
                let compared = Loadable::Ready(app.compared(version));
                assert_eq!(app.state.show(*request, compared), Applied::Accepted);
            }
            app.events.push(event);
        });
    }
    let history = history.build(app, &app.kit, &mut layer);
    col()
        .size(app.size.0, app.size.1)
        .fill(app.kit.c.bg_base)
        .child(
            col()
                .w_full()
                .h_full()
                .min_h(0.0)
                .padding(16.0)
                .child(history),
        )
        .children(layer)
}

fn run(app: App) -> Runtime<App> {
    let size = app.size;
    let mut rt = Runtime::new(app, view, size, Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn settle(rt: &mut Runtime<App>) {
    rt.invalidate();
    // Long enough for a dialog to come or go.
    for _ in 0..40 {
        rt.frame(1.0 / 60.0);
    }
}

fn click(rt: &mut Runtime<App>, key: &str) {
    rt.click(key);
    settle(rt);
}

fn press(rt: &mut Runtime<App>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    settle(rt);
}

/// Every node of the accessibility tree, without its children.
fn nodes(rt: &mut Runtime<App>) -> Vec<Value> {
    fn walk(value: &Value, out: &mut Vec<Value>) {
        match value {
            Value::Object(map) => {
                if map.contains_key("role") {
                    let mut node = value.clone();
                    if let Some(node) = node.as_object_mut() {
                        node.remove("children");
                    }
                    out.push(node);
                }
                map.values().for_each(|v| walk(v, out));
            }
            Value::Array(all) => all.iter().for_each(|v| walk(v, out)),
            _ => {}
        }
    }
    let tree: Value = serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
    let mut out = Vec::new();
    walk(&tree, &mut out);
    out
}

/// The names of the nodes with this role.
fn names(rt: &mut Runtime<App>, role: &str) -> Vec<String> {
    let all = nodes(rt).into_iter().filter(|n| n["role"] == role);
    all.map(|n| n["name"].as_str().unwrap_or("").to_owned())
        .collect()
}

fn has(rt: &mut Runtime<App>, name: &str) -> bool {
    nodes(rt).iter().any(|n| n["name"] == name)
}

fn focused(rt: &mut Runtime<App>) -> String {
    let all = nodes(rt);
    let found = all.into_iter().find(|n| {
        n["states"]
            .as_array()
            .is_some_and(|s| s.iter().any(|s| s == "focused"))
    });
    found.map_or_else(String::new, |n| n["name"].as_str().unwrap_or("").to_owned())
}

/// Presses Tab until the control with this name has the focus.
fn tab_to(rt: &mut Runtime<App>, name: &str) {
    let mut seen = Vec::new();
    for _ in 0..40 {
        press(rt, Key::Tab);
        let now = focused(rt);
        if now == name {
            return;
        }
        seen.push(now);
    }
    panic!("Tab does not reach {name}, only {seen:?}");
}

fn events(rt: &mut Runtime<App>) -> Vec<VersionHistoryEvent> {
    std::mem::take(&mut rt.state.events)
}

fn chosen(request: u64, id: &str) -> VersionHistoryEvent {
    VersionHistoryEvent::Chosen {
        request: RequestId(request),
        version: Id::new(id),
    }
}

const CHOOSE: &str = "Choose a version to compare it with the present one";

#[test]
fn vj1_a_text_is_compared_line_by_line() {
    let mut rt = run(app());
    let all = names(&mut rt, "list-box-option");
    assert_eq!(
        all,
        [
            "Today, 09:14, Present version, Ada",
            "Monday, 16:02, Ben, Dates agreed with the supplier",
            "1 December, 11:30, Ada",
        ]
    );
    assert!(has(&mut rt, CHOOSE));
    click(&mut rt, "h/version/2");
    assert_eq!(events(&mut rt), [chosen(1, "2")]);
    for line in [
        "Only in this version, line 3: The parts arrive on 12 May.",
        "Only in the present version, line 3: The parts arrive on 19 May.",
        "Only in this version, line 5: Ask Ben for the papers.",
        "In both, line 6: The end.",
    ] {
        assert!(has(&mut rt, line), "{line}: {:#?}", nodes(&mut rt));
    }
    assert!(!rt.state.state.two_columns());
    click(&mut rt, "h/layout/two");
    assert!(rt.state.state.two_columns());
    // The next version keeps the layout, and the same text says so.
    click(&mut rt, "h/version/1");
    assert!(rt.state.state.two_columns());
    assert!(has(&mut rt, "No difference from the present version"));
    click(&mut rt, "h/version/3");
    assert!(has(&mut rt, "This is the present version"));
    assert!(rt.find("h/restore").is_none());
}

#[test]
fn vj2_a_record_is_compared_field_by_field() {
    let mut app = app();
    app.records = true;
    let mut rt = run(app);
    click(&mut rt, "h/version/2");
    assert_eq!(
        names(&mut rt, "list-item"),
        [
            "Date: 12 May in this version, 19 May in the present one",
            "Room: 2.14, Only in this version",
            "Owner: No value, Only in the present version",
        ]
    );
    click(&mut rt, "h/unfold");
    assert_eq!(names(&mut rt, "list-item").len(), 4);
    assert!(has(&mut rt, "Title: Delivery, Unchanged"));
    assert!(has(&mut rt, "Hide unchanged fields (1)"));
    click(&mut rt, "h/version/1");
    assert!(has(&mut rt, "No difference from the present version"));
}

#[test]
fn vj3_restoring_asks_first_and_reports_the_answer() {
    let mut rt = run(app());
    click(&mut rt, "h/version/2");
    events(&mut rt);
    click(&mut rt, "h/restore");
    assert!(has(&mut rt, "Restore the version of Monday, 16:02?"));
    click(&mut rt, "h/ask/cancel");
    assert!(!has(&mut rt, "Restore the version of Monday, 16:02?"));
    click(&mut rt, "h/restore");
    press(&mut rt, Key::Escape);
    assert!(!has(&mut rt, "Restore the version of Monday, 16:02?"));
    assert_eq!(events(&mut rt), [], "neither answer asks the host");

    click(&mut rt, "h/restore");
    click(&mut rt, "h/ask/confirm");
    let asked = VersionHistoryEvent::Restore(Id::new("2"));
    assert_eq!(events(&mut rt), std::slice::from_ref(&asked));
    assert!(rt.state.state.restoring());
    assert!(has(&mut rt, "Restoring the version of Monday, 16:02"));
    click(&mut rt, "h/restore");
    assert!(rt.find("h/ask/confirm").is_none(), "no second request");

    let answer = rt.state.state.restore_failed("The disk is full.");
    assert_eq!(answer, Applied::Accepted);
    settle(&mut rt);
    let failed = "The version of Monday, 16:02 is not restored. The disk is full.";
    assert!(names(&mut rt, "alert").contains(&failed.to_owned()));

    click(&mut rt, "h/restore");
    click(&mut rt, "h/ask/confirm");
    assert_eq!(events(&mut rt), [asked]);
    assert_eq!(rt.state.state.restored(), Applied::Accepted);
    settle(&mut rt);
    assert!(has(&mut rt, "The version of Monday, 16:02 is restored"));
    assert!(has(&mut rt, CHOOSE));
}

#[test]
fn vj4_the_keyboard_is_enough() {
    let mut rt = run(app());
    press(&mut rt, Key::Tab);
    assert_eq!(focused(&mut rt), "Versions");
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Down);
    assert_eq!(events(&mut rt), [chosen(1, "3"), chosen(2, "2")]);
    press(&mut rt, Key::End);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Home);
    assert_eq!(events(&mut rt), [chosen(3, "1"), chosen(4, "3")]);
    press(&mut rt, Key::Down);
    events(&mut rt);
    tab_to(&mut rt, "Next difference");
    press(&mut rt, Key::Enter);
    tab_to(&mut rt, "Restore this version");
    press(&mut rt, Key::Enter);
    assert!(rt.find("h/ask/confirm").is_some());
    tab_to(&mut rt, "Restore");
    press(&mut rt, Key::Enter);
    assert_eq!(
        events(&mut rt),
        [VersionHistoryEvent::Restore(Id::new("2"))]
    );
    assert_eq!(focused(&mut rt), "Versions", "the focus is not lost");
}

#[test]
fn vj5_loading_empty_and_failed() {
    let mut app = app();
    app.versions = Loadable::Loading;
    app.answers = false;
    let mut rt = run(app);
    assert!(has(&mut rt, "Loading"));
    assert!(!has(&mut rt, CHOOSE));
    rt.state.versions = Loadable::Ready(Vec::new());
    settle(&mut rt);
    assert!(rt.find("h/list").is_none());
    rt.state.versions = Loadable::Failed("The server did not answer.".into());
    settle(&mut rt);
    assert!(has(&mut rt, "The server did not answer."));

    rt.state.versions = Loadable::Ready(versions());
    settle(&mut rt);
    click(&mut rt, "h/version/2");
    assert!(rt.find("h/loading").is_some());
    // The answer to a request that another one replaced changes nothing.
    click(&mut rt, "h/version/1");
    let cancelled = VersionHistoryEvent::Cancelled(RequestId(1));
    assert_eq!(events(&mut rt), [chosen(1, "2"), cancelled, chosen(2, "1")]);
    let late = Loadable::Ready(rt.state.compared(&Id::new("2")));
    assert_eq!(rt.state.state.show(RequestId(1), late), Applied::Stale);
    settle(&mut rt);
    assert!(rt.find("h/loading").is_some());
    let gone = Loadable::Failed("This version is gone.".into());
    assert_eq!(rt.state.state.show(RequestId(2), gone), Applied::Accepted);
    settle(&mut rt);
    assert!(has(&mut rt, "This version is gone."));
    click(&mut rt, "h/restore");
    assert!(rt.find("h/ask/confirm").is_none(), "nobody has seen it");
    // The host takes the chosen version away.
    rt.state.versions = Loadable::Ready(versions()[..2].to_vec());
    settle(&mut rt);
    assert!(has(&mut rt, CHOOSE));
}

#[test]
fn vhi045_nothing_is_offered_that_the_host_does_not_take() {
    let mut quiet = app();
    quiet.listens = false;
    let mut rt = run(quiet);
    click(&mut rt, "h/version/2");
    assert_eq!(rt.state.state.chosen(), None);

    let mut fixed = app();
    fixed.restorable = false;
    let mut rt = run(fixed);
    click(&mut rt, "h/version/2");
    assert!(has(&mut rt, "Next difference"));
    assert!(rt.find("h/restore").is_none());
}

/// A text of many lines, of which every `step`th differs.
fn long(lines: usize, step: usize, word: &str) -> String {
    let line = |i: usize| {
        let word = if i.is_multiple_of(step) { word } else { "same" };
        format!("Line {i} is {word}.\n")
    };
    (0..lines).map(line).collect()
}

#[test]
fn vj6_long_lists_and_texts_build_only_what_is_in_view() {
    let mut app = app();
    let more = (4..2_000).map(|i| Version::new(i.to_string(), format!("Day {i}")));
    app.versions = Loadable::Ready(versions().into_iter().chain(more).collect());
    app.texts = vec![long(20_000, 100, "new"); 3];
    app.texts[1] = long(20_000, 100, "old");
    let mut rt = run(app);
    let options = names(&mut rt, "list-box-option").len();
    assert!((3..100).contains(&options), "{options}");
    click(&mut rt, "h/version/2");
    let first = "Only in this version, line 1: Line 0 is old.";
    assert!(has(&mut rt, first));
    let elements = rt.elements().len();
    assert!(elements < 2_500, "{elements}");
    // Folded lines are shown on request, by the button that the keyboard reaches.
    let unfold = "Show unchanged lines (";
    let buttons = names(&mut rt, "button");
    assert!(buttons.iter().any(|b| b.starts_with(unfold)), "{buttons:?}");
    assert!(!has(&mut rt, "In both, line 10: Line 9 is same."));
    click(&mut rt, "h/unfold");
    assert!(has(&mut rt, "In both, line 10: Line 9 is same."));
    let elements = rt.elements().len();
    assert!(elements < 2_500, "{elements}");
}

#[test]
fn a_text_that_would_stop_the_text_engine_is_shown_in_part() {
    let mut app = app();
    let slow = "<-".repeat(60_000);
    app.versions = Loadable::Ready(vec![
        Version::new("3", slow.clone()).present(),
        Version::new("2", "Monday")
            .author(slow.clone())
            .note(slow.clone()),
    ]);
    let request = app.state.choose(Id::new("2"));
    let field = |value: &str| [RecordField::new("a", slow.clone(), value)];
    let compared = VersionComparison::of_record(&field(&slow), &field("")).unwrap();
    let _ = app.state.show(request, Loadable::Ready(compared));
    // Without the guard one of these texts alone takes minutes.
    let rt = run(app);
    assert!(rt.find("h/field/a").is_some());
}

/// Presses where this text begins, selects what belongs to it and copies.
fn copied(rt: &mut Runtime<App>, words: &str) -> String {
    let all = rt.elements();
    let found = all.iter().rfind(|e| e.text.as_deref() == Some(words));
    let [x, y, _, _] = found.unwrap().rect;
    rt.pointer_down(x + 5.0, y + 8.0);
    rt.pointer_up(x + 5.0, y + 8.0);
    for letter in ['a', 'c'] {
        let mut keys = KeyEvent::from(Key::Command(letter));
        keys.mods.cmd = true;
        rt.key(keys);
        settle(rt);
    }
    let copy = rt.take_copy_request().unwrap();
    copy.content().text().to_owned()
}

/// A value that is drawn shorter is copied whole, and a field together with its values.
#[test]
fn txc009_a_field_is_copied_with_its_values() {
    let mut app = app();
    let slow = "<-".repeat(60_000);
    let request = app.state.choose(Id::new("2"));
    let field = |value: &str| [RecordField::new("a", "Date", value)];
    let compared = VersionComparison::of_record(&field(&slow), &field("19 May")).unwrap();
    let _ = app.state.show(request, Loadable::Ready(compared));
    let mut rt = run(app);
    let copy = copied(&mut rt, "Date");
    assert!(copy.starts_with("Date"), "{}", copy.len());
    assert!(copy.contains(&slow), "{}", copy.len());
    assert!(copy.ends_with("19 May"), "{}", copy.len());
}

#[test]
fn vhi051_separate_controls_stand_apart() {
    for (records, stacked) in [(false, false), (true, false), (false, true)] {
        let mut app = app();
        app.records = records;
        app.stacked = stacked;
        let space = app.kit.ext::<Design>().spacing();
        let mut rt = run(app);
        click(&mut rt, "h/version/2");
        let found = spacing::too_close(&rt, space, |_, _| false);
        assert_eq!(found, Vec::<String>::new());
    }
}

#[test]
fn vhi050_a_stacked_comparison_has_the_whole_width() {
    let mut app = app();
    app.stacked = true;
    app.size = (480.0, 720.0);
    let mut rt = run(app);
    click(&mut rt, "h/version/2");
    let wide = |key: &str| {
        let element = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some(key))
            .unwrap();
        element.rect[2]
    };
    assert_eq!(wide("h/compared"), wide("h/list"));
}

/// The picture as RGBA bytes.
fn picture(rt: &mut Runtime<App>, size: (u32, u32)) -> Vec<u8> {
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let scene = Scene::new(
        &rt.instances,
        &rt.text.atlas,
        &rt.images,
        size,
        rt.clear_color(),
    )
    .srgb_blend(true)
    .fade_stops(rt.fade_stops())
    // Without these nothing that scrolls is clipped.
    .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (size.0 * size.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, size.0, size.1));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    pixels
}

// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn save(name: &str, pixels: &[u8], size: (u32, u32)) {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/version-history");
    let bytes = rune_kit_extended::rune::image::encode_png_rgba8(size.0, size.1, pixels).unwrap();
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(name), bytes).unwrap();
}

#[test]
fn vj7_pictures_light() {
    pictures(false);
}

#[test]
fn vj7_pictures_dark() {
    pictures(true);
}

fn pictures(dark: bool) {
    let cases = [
        ("text", false, false, false),
        ("split", false, false, true),
        ("record", true, false, false),
        ("stacked", false, true, false),
    ];
    for (name, records, stacked, two) in cases {
        let mut app = app();
        let kit = Kit::neutral(dark);
        let layer = kit.ext::<Design>().into_owned();
        app.kit = layer.apply(kit);
        app.records = records;
        app.stacked = stacked;
        app.state.set_two_columns(two);
        if stacked {
            app.size = (480.0, 720.0);
        }
        let points = app.size;
        let size = (points.0 as u32 * 2, points.1 as u32 * 2);
        let mut rt = Runtime::new(app, view, points, Env::new(dark, 2.0));
        settle(&mut rt);
        click(&mut rt, "h/version/2");
        let compared = picture(&mut rt, size);
        let file = |what: &str| format!("{name}{what}-{}.png", if dark { "dark" } else { "light" });
        save(&file(""), &compared, size);
        click(&mut rt, "h/restore");
        let asked = picture(&mut rt, size);
        assert_ne!(compared, asked);
        save(&file("-ask"), &asked, size);
    }
}
