//! Marks on everything that a view shows: with the pointer, with the keys, and after the view changed.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "marks")]

#[path = "support/editor_window.rs"]
mod window;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::marks::{
    MarkAnchor, MarkBook, MarkChange, MarkKind, read_marks, write_marks,
};
use rune_kit_extended::model::time::Instant;
use rune_kit_extended::rune::{Cx, El, Env, Key, Mods, Runtime, ScrollSpec, Tx, col, row, text};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::marks::{
    MarkEvent, MarkLayer, MarkMap, MarkPart, MarkShown, MarkStanding, MarksState,
};
use window::{chord, click, press, save, says, settle};

const SIZE: (f32, f32) = (900.0, 560.0);

struct Host {
    kit: Kit,
    marks: MarksState,
    intro: String,
    rows: Vec<(u32, String)>,
    /// Whether the host answers at once.
    answers: bool,
    asked: Vec<MarkChange>,
    told: bool,
    /// A row that the host has, but not in its list now.
    further: Option<u32>,
    /// How often the heading was pressed.
    pressed: u32,
}

struct Rows;

impl MarkMap<Host> for Rows {
    fn has(&self, s: &Host, anchor: &MarkAnchor) -> Option<bool> {
        let is = |id: &u32| *anchor == MarkAnchor::item("row", Id::new(id.to_string()));
        s.further.map(|id| is(&id))
    }

    fn parts(&self, s: &Host, _: &MarkShown<'_>) -> Vec<MarkPart> {
        let part = |(id, text): &(u32, String)| {
            let anchor = MarkAnchor::item("row", Id::new(id.to_string()));
            MarkPart::new(anchor, format!("row/{id}")).text(text.clone())
        };
        s.rows.iter().filter(|_| s.told).map(part).collect()
    }
}

fn page(s: &Host) -> El {
    let c = &s.kit.c;
    let line = |words: &str| {
        text(words.to_owned())
            .font(s.kit.ty.body)
            .color(c.text_base)
    };
    col()
        .key("page")
        .w_full()
        .h_full()
        .px(24.0)
        .py(24.0)
        .gap(12.0)
        .child(
            line("A heading")
                .key("heading")
                .self_start()
                .on_press(|s: &mut Host, _: &mut Tx| s.pressed += 1),
        )
        .child(line(&s.intro).wrap().key("intro"))
        .child(
            col()
                .key("rows")
                .h(120.0)
                .self_stretch()
                .scroll(ScrollSpec::default())
                .children(s.rows.iter().map(|(id, words)| {
                    row()
                        .key(format!("row/{id}"))
                        .h(30.0)
                        .self_stretch()
                        .gap(20.0)
                        .child(line(words))
                        .child(line(&format!("{} €", id * 100)))
                })),
        )
}

fn view(s: &Host, _: &mut Cx<Host>) -> El {
    let mut layer = Vec::new();
    let marks = MarkLayer::new(|s: &Host| &s.marks, |s: &mut Host| &mut s.marks)
        .on_event(|s, event, _| {
            if let MarkEvent::Change { request, change } = event {
                s.asked.push(change);
                if s.answers {
                    let _ = s.marks.done(request);
                }
            }
        })
        .map(Rows)
        .over(page(s))
        .build(s, &s.kit, &mut layer);
    col()
        .w_full()
        .h_full()
        .fill(s.kit.c.bg_base)
        .child(marks)
        .children(layer)
}

const INTRO: &str = "The contract begins on the first of March and ends after twelve months. \
    Either side can end it with a notice of four weeks, which has to be written and signed by \
    the person who made the contract.";

fn start() -> Runtime<Host> {
    let mut marks = MarksState::new("marks");
    marks.set_user(Id::new("ada"), "Ada");
    marks.set_now(Instant::parse("2027-01-01T09:30:00Z"));
    let rows = (1..=12).map(|n| (n, format!("Position {n}"))).collect();
    let host = Host {
        kit: Kit::neutral(false),
        marks,
        intro: INTRO.to_owned(),
        rows,
        answers: true,
        asked: Vec::new(),
        told: false,
        further: None,
        pressed: 0,
    };
    let mut rt = Runtime::new(host, view, SIZE, Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn rect(rt: &mut Runtime<Host>, of: &str) -> [f32; 4] {
    let all = rt.elements();
    let found = all
        .iter()
        .find(|e| e.key.as_deref() == Some(of) || e.text.as_deref() == Some(of));
    found.unwrap_or_else(|| panic!("no {of}")).rect
}

fn drag(rt: &mut Runtime<Host>, from: [f32; 2], to: [f32; 2]) {
    rt.pointer_down(from[0], from[1]);
    rt.pointer_move((from[0] + to[0]) / 2.0, (from[1] + to[1]) / 2.0);
    rt.frame(0.02);
    rt.pointer_move(to[0], to[1]);
    rt.frame(0.02);
    rt.pointer_up(to[0], to[1]);
    settle(rt);
}

fn take(rt: &mut Runtime<Host>, tool: MarkKind) {
    rt.update(move |s: &mut Host, _: &mut Tx| s.marks.set_tool(Some(tool)));
    settle(rt);
}

#[test]
fn a_press_sets_a_numbered_point_and_asks_for_its_comment() {
    let mut rt = start();
    take(&mut rt, MarkKind::Pin);
    let [x, y, w, h] = rect(&mut rt, "Position 2");
    rt.pointer_down(x + w / 4.0, y + h / 2.0);
    rt.pointer_up(x + w / 4.0, y + h / 2.0);
    settle(&mut rt);
    let mark = rt.state.marks.marks().marks()[0].clone();
    assert_eq!((mark.kind, mark.number), (MarkKind::Pin, 1));
    assert_eq!(mark.spots[0].anchor, MarkAnchor::Element("row/2/#0".into()));
    assert_eq!(mark.spots[0].text, "Position 2");
    assert!((mark.spots[0].areas[0][0] - 0.25).abs() < 0.01);
    // The keyboard is in the field for the comment.
    assert_eq!(window::focused(&mut rt), "Comment");
    window::write(&mut rt, "Is this right?");
    chord(&mut rt, Key::Enter, window::COMMAND);
    let mark = &rt.state.marks.marks().marks()[0];
    assert_eq!(mark.notes.len(), 1, "{:?}", rt.state.asked);
    assert_eq!(mark.notes[0].text, "Is this right?");
    assert!(says(&mut rt, "09:30"));
    save(&mut rt, "marks", "pin.png", SIZE);
}

#[test]
fn words_are_highlighted_across_lines_and_found_again_in_a_changed_text() {
    let mut rt = start();
    take(&mut rt, MarkKind::Highlight);
    let [x, y, w, h] = rect(&mut rt, "intro");
    drag(&mut rt, [x + 30.0, y + 8.0], [x + w * 0.4, y + h - 8.0]);
    let mark = rt.state.marks.marks().marks()[0].clone();
    let words = mark.spots[0].words.clone().unwrap();
    assert!(
        words.quote.starts_with("contract begins"),
        "{}",
        words.quote
    );
    assert_eq!(mark.spots[0].areas.len(), 2);
    save(&mut rt, "marks", "highlight.png", SIZE);

    rt.update(|s: &mut Host, _: &mut Tx| s.intro = format!("Draft 2. {}", s.intro));
    settle(&mut rt);
    assert_eq!(rt.state.marks.standing(&mark.id), Some(MarkStanding::Here));
    save(&mut rt, "marks", "highlight-moved.png", SIZE);

    rt.update(|s: &mut Host, _: &mut Tx| s.intro = "Something else.".into());
    settle(&mut rt);
    assert_eq!(rt.state.marks.standing(&mark.id), Some(MarkStanding::Lost));
    assert!(says(&mut rt, "What was marked here is no longer there."));
}

#[test]
fn a_circle_takes_what_is_in_it_and_a_frame_a_place() {
    let mut rt = start();
    take(&mut rt, MarkKind::Circle);
    let [x, y, ..] = rect(&mut rt, "Position 1");
    let [a, b, c, d] = rect(&mut rt, "Position 2");
    drag(&mut rt, [x - 6.0, y - 4.0], [a + c + 60.0, b + d + 4.0]);
    let mark = rt.state.marks.marks().marks()[0].clone();
    let quotes: Vec<&str> = mark.spots.iter().map(|spot| spot.about()).collect();
    assert_eq!(quotes, ["Position 1", "100 €", "Position 2", "200 €"]);

    let [x, y, w, _] = rect(&mut rt, "intro");
    drag(&mut rt, [x + 50.0, y - 3.0], [x + w * 0.35, y + 20.0]);
    let mark = rt.state.marks.marks().marks()[1].clone();
    assert_eq!(mark.spots.len(), 1);
    assert!(INTRO.contains(mark.spots[0].about()));

    take(&mut rt, MarkKind::Frame);
    drag(&mut rt, [400.0, 300.0], [540.0, 360.0]);
    let frame = rt.state.marks.marks().marks()[2].clone();
    assert_eq!(frame.kind, MarkKind::Frame);
    assert_eq!(frame.spots[0].anchor, MarkAnchor::Element("page".into()));
    save(&mut rt, "marks", "circle.png", SIZE);
}

#[test]
fn the_keys_choose_words_and_mark_them() {
    let mut rt = start();
    click(&mut rt, "marks/tools/underline");
    assert_eq!(rt.state.marks.tool(), Some(MarkKind::Underline));
    rt.update(|_: &mut Host, tx: &mut Tx| tx.focus("marks/surface", true));
    settle(&mut rt);
    let _ = rt.take_announcements();
    press(&mut rt, Key::Down);
    let said = format!("{:?}", rt.take_announcements());
    assert!(said.contains("A heading"), "{said}");
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Right);
    let shift = Mods {
        shift: true,
        ..Mods::default()
    };
    chord(&mut rt, Key::Right, shift);
    save(&mut rt, "marks", "keys.png", SIZE);
    press(&mut rt, Key::Enter);
    let mark = rt.state.marks.marks().marks()[0].clone();
    assert_eq!(mark.spots[0].about(), "contract begins");
    let said = format!("{:?}", rt.take_announcements());
    assert!(said.contains("Mark 1 made"), "{said}");
    press(&mut rt, Key::Escape);
    assert_eq!(rt.state.marks.tool(), None);
}

#[test]
fn marks_follow_what_scrolls_and_what_the_view_says() {
    let mut rt = start();
    rt.update(|s: &mut Host, _: &mut Tx| s.told = true);
    settle(&mut rt);
    take(&mut rt, MarkKind::Underline);
    let [x, y, w, h] = rect(&mut rt, "Position 3");
    drag(&mut rt, [x + 2.0, y + h / 2.0], [x + w - 2.0, y + h / 2.0]);
    let mark = rt.state.marks.marks().marks()[0].clone();
    assert_eq!(mark.spots[0].anchor, MarkAnchor::item("row", Id::new("3")));
    let sign = format!("marks/mark/{}", mark.id.as_str());
    let before = rect(&mut rt, &sign);
    rt.update(|_: &mut Host, tx: &mut Tx| tx.scroll_to_instant("rows", 0.0, 30.0));
    settle(&mut rt);
    let after = rect(&mut rt, &sign);
    assert!(
        (before[1] - after[1] - 30.0).abs() < 1.0,
        "{before:?} {after:?}"
    );
    // The row goes to another place, and another row takes the place of it.
    rt.update(|s: &mut Host, _: &mut Tx| s.rows.reverse());
    settle(&mut rt);
    assert_eq!(rt.state.marks.standing(&mark.id), Some(MarkStanding::Here));
    // `MRK-032`: a row that the host keeps for later is not lost.
    rt.update(|s: &mut Host, _: &mut Tx| {
        s.rows.retain(|(id, _)| *id != 3);
        s.further = Some(3);
    });
    settle(&mut rt);
    assert_eq!(rt.state.marks.standing(&mark.id), Some(MarkStanding::Away));
    rt.update(|s: &mut Host, _: &mut Tx| s.further = None);
    settle(&mut rt);
    assert_eq!(rt.state.marks.standing(&mark.id), Some(MarkStanding::Lost));
}

#[test]
fn the_host_can_refuse_and_others_can_change() {
    let mut rt = start();
    rt.update(|s: &mut Host, _: &mut Tx| s.answers = false);
    take(&mut rt, MarkKind::Underline);
    let [x, y, w, h] = rect(&mut rt, "heading");
    drag(&mut rt, [x + 2.0, y + h / 2.0], [x + w - 2.0, y + h / 2.0]);
    assert!(rt.state.marks.marks().marks().is_empty());
    let change = rt.state.asked[0].clone();
    rt.update(|s: &mut Host, _: &mut Tx| {
        let _ = s
            .marks
            .failed(rune_kit_extended::model::base::RequestId(2), "No space");
    });
    settle(&mut rt);
    assert!(says(&mut rt, "Not done: No space"));
    rt.update(move |s: &mut Host, _: &mut Tx| s.marks.apply(&change).unwrap());
    settle(&mut rt);
    assert_eq!(rt.state.marks.marks().marks().len(), 1);
    let saved = write_marks(rt.state.marks.marks());
    assert_eq!(&read_marks(&saved).unwrap(), rt.state.marks.marks());
    rt.update(|s: &mut Host, _: &mut Tx| s.marks.set_marks(MarkBook::new()));
    settle(&mut rt);
    assert!(says(&mut rt, "Comments"));
}

#[test]
fn a_press_beside_everything_marks_no_word_and_reaches_no_button() {
    let mut rt = start();
    let [x, y, w, h] = rect(&mut rt, "heading");
    let middle = [x + w / 4.0, y + h / 2.0];
    take(&mut rt, MarkKind::Underline);
    drag(&mut rt, [700.0, 400.0], [700.0, 400.0]);
    assert!(rt.state.asked.is_empty());
    drag(&mut rt, middle, middle);
    assert_eq!(rt.state.marks.marks().marks().len(), 1);
    assert_eq!(rt.state.pressed, 0);
    take(&mut rt, MarkKind::Underline);
    press(&mut rt, Key::Escape);
    rt.update(|s: &mut Host, _: &mut Tx| s.marks.set_tool(None));
    settle(&mut rt);
    drag(&mut rt, [x + w - 4.0, middle[1]], [x + w - 4.0, middle[1]]);
    assert_eq!(rt.state.pressed, 1);
}

#[test]
fn a_mark_gets_another_color_and_place_and_is_deleted() {
    let mut rt = start();
    take(&mut rt, MarkKind::Underline);
    let [x, y, w, h] = rect(&mut rt, "heading");
    drag(&mut rt, [x + 2.0, y + h / 2.0], [x + w - 2.0, y + h / 2.0]);
    rt.update(|s: &mut Host, _: &mut Tx| s.marks.set_tool(None));
    settle(&mut rt);
    click(&mut rt, "marks/tools/color");
    click(&mut rt, "marks/tools/tools/menu/3");
    let tint = |rt: &Runtime<Host>| rt.state.marks.marks().marks()[0].tint;
    assert_eq!(tint(&rt), 3, "{:?}", rt.state.asked);
    click(&mut rt, "marks/tools/move");
    let [x, y, w, h] = rect(&mut rt, "Position 1");
    drag(&mut rt, [x + 2.0, y + h / 2.0], [x + w - 2.0, y + h / 2.0]);
    let mark = rt.state.marks.marks().marks()[0].clone();
    assert_eq!((mark.number, mark.spots[0].about()), (1, "Position 1"));
    click(&mut rt, "marks/tools/show");
    let sign = format!("marks/mark/{}", mark.id.as_str());
    assert!(rt.find(&sign).is_none());
    click(&mut rt, "marks/tools/show");
    assert!(rt.find(&sign).is_some());
    rt.update(move |_: &mut Host, tx: &mut Tx| tx.focus(sign, true));
    settle(&mut rt);
    press(&mut rt, Key::Delete);
    assert!(rt.state.marks.marks().marks().is_empty());
}

#[test]
fn nobody_marks_without_a_name_and_a_finger_finds_everything() {
    let mut rt = start();
    take(&mut rt, MarkKind::Underline);
    let [x, y, w, h] = rect(&mut rt, "heading");
    drag(&mut rt, [x + 2.0, y + h / 2.0], [x + w - 2.0, y + h / 2.0]);
    rt.update(|s: &mut Host, _: &mut Tx| {
        s.kit = s.kit.clone().with_touch_controls(true);
        s.marks.clear_user();
    });
    settle(&mut rt);
    let id = rt.state.marks.marks().marks()[0].id.clone();
    let [_, _, w, h] = rect(&mut rt, &format!("marks/mark/{}", id.as_str()));
    assert!(w >= 44.0 && h >= 44.0, "{w} {h}");
    assert!(rt.find("marks/tools/pin").is_none());
    assert!(
        rt.find(&format!("marks/comments/thread/{}/reply", id.as_str()))
            .is_none()
    );
    rt.update(|s: &mut Host, _: &mut Tx| s.marks.set_tool(Some(MarkKind::Pin)));
    assert_eq!(rt.state.marks.tool(), None);
}

#[test]
fn the_content_scrolls_while_a_tool_is_used() {
    let mut rt = start();
    take(&mut rt, MarkKind::Highlight);
    let [x, y, w, h] = rect(&mut rt, "rows");
    let before = rect(&mut rt, "row/5");
    rt.wheel(x + w / 2.0, y + h / 2.0, -40.0);
    settle(&mut rt);
    let after = rect(&mut rt, "row/5");
    assert!(before[1] - after[1] > 20.0, "{before:?} {after:?}");
}
