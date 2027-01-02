//! The look of elements, its shared values and its panel (`CNV-180` to `CNV-195`).

use rune_kit_extended::model::canvas::{
    BoardAct, CanvasColor, CanvasFont, Common, Course, Dashes, Edge, Element, Form, Hand, Hatch,
    Head, Hue, LookChange, Order, Shared, TextAlign, restyle,
};
use rune_kit_extended::rune::{Cx, El, ElementInfo, Env, Key, Runtime, col, el};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::canvas::{LOOK_PANEL_WIDTH, LookPanel, LookPanelState};
use rune_kit_extended::view::messages::CanvasLookMessages;

use crate::board::{
    CTRL, arrow, drawing, frame, id, ids, is_control, labelled, line, line_of, middle, near, note,
    shape, text,
};
use crate::support::{nodes, press, press_with, settle, type_text};

const RED: CanvasColor = CanvasColor::Named(Hue::Red);

/// `CNV-180`: what has the property gets it, and nothing else of it changes.
#[test]
fn cnv180_a_change_of_the_look_changes_one_property() {
    type ByHand = fn(&mut Element);
    let changes: [(LookChange, ByHand); 7] = [
        (LookChange::Ink(RED), |e| e.look.ink = RED),
        (LookChange::Fill(Some(RED)), |e| e.look.fill = Some(RED)),
        (LookChange::Hatch(Hatch::Crossed), |e| {
            e.look.hatch = Hatch::Crossed
        }),
        (LookChange::Dashes(Dashes::Dotted), |e| {
            e.look.dashes = Dashes::Dotted
        }),
        (LookChange::Hand(Hand::Quick), |e| e.look.hand = Hand::Quick),
        (LookChange::Width(3.0), |e| e.look.width = 3.0),
        (LookChange::Opacity(0.5), |e| e.look.opacity = 0.5),
    ];
    for (change, by_hand) in changes {
        let mut changed = labelled("a", [0.0, 0.0, 100.0, 50.0], "Words");
        changed.groups = ids(&["g"]);
        changed.link = Some("https://example.org/".to_owned());
        let mut expected = changed.clone();
        by_hand(&mut expected);
        assert!(change.apply(&mut changed), "{change:?}");
        assert!(changed == expected, "{change:?}: {changed:?}");
        assert!(
            !change.apply(&mut changed),
            "{change:?} again changes nothing"
        );
    }
}

/// `CNV-180`
#[test]
fn cnv180_lines_and_texts_have_properties_of_their_own() {
    let mut x = arrow("x", &[[0.0, 0.0], [100.0, 90.0]], None, None);
    assert!(LookChange::Course(Course::Elbow).apply(&mut x));
    assert!(LookChange::Start(Head::Dot).apply(&mut x));
    assert!(LookChange::End(Head::Triangle).apply(&mut x));
    let changed = line_of(&x);
    assert_eq!(
        (changed.course, changed.heads),
        (Course::Elbow, [Head::Dot, Head::Triangle])
    );
    let mut words = text("t", [0.0, 0.0, 100.0, 30.0], "Words");
    assert!(LookChange::Font(CanvasFont::Code).apply(&mut words));
    assert!(LookChange::Align(TextAlign::Right).apply(&mut words));
    assert!(LookChange::Size(30.0).apply(&mut words));
    let changed = words.words().unwrap();
    assert_eq!(
        (changed.font, changed.align, changed.text.as_str()),
        (CanvasFont::Code, TextAlign::Right, "Words")
    );
    assert!(near(changed.size, 30.0, 0.001));
}

/// `CNV-180`: a rectangle has no ends and no course, a text has neither, and a line has no letters.
#[test]
fn cnv180_what_does_not_have_the_property_stays_as_it_was() {
    let lines = [
        LookChange::Course(Course::Elbow),
        LookChange::Start(Head::Dot),
        LookChange::End(Head::Bar),
    ];
    for before in [
        shape("a", [0.0, 0.0, 50.0, 50.0]),
        text("t", [0.0, 0.0, 90.0, 30.0], "Words"),
    ] {
        for change in lines {
            let mut e = before.clone();
            assert!(!change.apply(&mut e) && e == before, "{change:?}");
        }
    }
    let letters = [
        LookChange::Font(CanvasFont::Code),
        LookChange::Size(33.0),
        LookChange::Align(TextAlign::Right),
    ];
    let before = line("x", &[[0.0, 0.0], [90.0, 9.0]]);
    for change in letters {
        let mut e = before.clone();
        assert!(!change.apply(&mut e) && e == before, "{change:?}");
    }
}

/// `CNV-181`: the limits are not named, so a far and a farther number must give the same.
#[test]
fn cnv181_numbers_beyond_the_limits_become_the_limit() {
    let read = |change: LookChange| {
        let mut e = labelled("a", [0.0, 0.0, 100.0, 50.0], "Words");
        change.apply(&mut e);
        [e.look.width, e.look.opacity, e.words().unwrap().size]
    };
    let usual = read(LookChange::Width(f32::NAN));
    let made: [fn(f32) -> LookChange; 3] =
        [LookChange::Width, LookChange::Opacity, LookChange::Size];
    for (at, make) in made.into_iter().enumerate() {
        let [most, least] = [1e8_f32, -1e8].map(|v| read(make(v))[at]);
        assert!(near(most, read(make(1e9))[at], 0.001) && near(least, read(make(-1e9))[at], 0.001));
        assert!(
            least >= 0.0 && most > least && most.is_finite(),
            "{least} to {most}"
        );
        for odd in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            let mut e = labelled("a", [0.0, 0.0, 100.0, 50.0], "Words");
            let before = e.clone();
            assert!(
                !make(odd).apply(&mut e) && e == before,
                "{odd} changes nothing"
            );
        }
    }
    assert!(
        near(read(LookChange::Opacity(7.0))[1], 1.0, 0.001),
        "nothing is more than opaque"
    );
    assert!(usual.iter().all(|v| v.is_finite()));
}

/// `CNV-182`
#[test]
fn cnv182_shared_values_are_one_many_or_none() {
    let mut a = shape("a", [0.0, 0.0, 50.0, 50.0]);
    a.look.ink = RED;
    a.look.width = 2.0;
    let mut b = a.clone();
    b.look.width = 4.0;
    let x = line("x", &[[0.0, 0.0], [50.0, 50.0]]);
    let shared = Shared::of(&[&a, &b]);
    assert_eq!(shared.count, 2);
    assert!(matches!(shared.ink, Some(Common::One(RED))));
    assert!(matches!(shared.width, Some(Common::Mixed)));
    assert!(shared.start.is_none() && shared.end.is_none() && shared.course.is_none());
    let mut thin = x.clone();
    thin.look.width = 2.0;
    // Only the line has a course, so that its value is shared by all that have one.
    let shared = Shared::of(&[&a, &thin]);
    assert_eq!(
        shared.course.and_then(Common::one),
        Some(line_of(&thin).course)
    );
    assert!(
        shared
            .width
            .is_some_and(|w| w.one().is_some_and(|w| near(w, 2.0, 0.001)))
    );
    let words = text("t", [0.0, 0.0, 50.0, 20.0], "Words");
    assert_eq!(
        Shared::of(&[&a, &words]).font.and_then(Common::one),
        Some(words.words().unwrap().font)
    );
}

/// `CNV-183`
#[test]
fn cnv183_locked_elements_keep_their_look_and_are_not_counted() {
    let mut locked = shape("a", [0.0, 0.0, 50.0, 50.0]);
    locked.locked = true;
    locked.look.width = 9.0;
    let mut free = shape("b", [0.0, 0.0, 50.0, 50.0]);
    free.look.width = 2.0;
    let shared = Shared::of(&[&locked, &free]);
    assert_eq!((shared.count, shared.locked), (2, 1));
    assert!(
        shared
            .width
            .is_some_and(|w| w.one().is_some_and(|w| near(w, 2.0, 0.001)))
    );
    assert!(Shared::of(&[&locked]).width.is_none());
    let mut canvas = drawing([locked.clone(), free]);
    assert_eq!(
        restyle(&mut canvas, &ids(&["a", "b"]), LookChange::Ink(RED)),
        ids(&["b"])
    );
    assert!(*canvas.get(&id("a")).unwrap() == locked);
    assert!(!LookChange::Ink(RED).apply(&mut locked));
}

/// `CNV-184`
#[test]
fn cnv184_the_elements_that_are_now_different_are_named() {
    let mut red = shape("red", [0.0, 0.0, 50.0, 50.0]);
    red.look.ink = RED;
    let mut canvas = drawing([
        red,
        shape("a", [0.0, 0.0, 50.0, 50.0]),
        line("x", &[[0.0, 0.0], [9.0, 9.0]]),
    ]);
    let all = ids(&["red", "a", "x"]);
    let mut changed = restyle(&mut canvas, &all, LookChange::Ink(RED));
    changed.sort_by(|a, b| a.as_str().cmp(b.as_str()));
    assert_eq!(changed, ids(&["a", "x"]));
    assert!(restyle(&mut canvas, &all, LookChange::Ink(RED)).is_empty());
    assert_eq!(
        restyle(&mut canvas, &all, LookChange::End(Head::Dot)),
        ids(&["x"])
    );
}

fn acts() -> Vec<BoardAct> {
    vec![
        BoardAct::Order(Order::Front),
        BoardAct::Align(Edge::Left),
        BoardAct::Distribute { down: false },
        BoardAct::Group,
        BoardAct::Ungroup,
        BoardAct::Duplicate,
        BoardAct::Lock,
        BoardAct::Unlock,
        BoardAct::Delete,
    ]
}

/// `CNV-185`
#[test]
fn cnv185_an_act_is_offered_where_number_and_state_allow_it() {
    let make = |names: &[&str], change: fn(&mut Element)| -> Vec<Element> {
        names
            .iter()
            .map(|n| {
                let mut e = shape(n, [0.0, 0.0, 9.0, 9.0]);
                change(&mut e);
                e
            })
            .collect()
    };
    let allowed = |elements: &[Element]| -> Vec<BoardAct> {
        let shared = Shared::of(&elements.iter().collect::<Vec<_>>());
        acts()
            .into_iter()
            .filter(|act| shared.allows(*act))
            .collect()
    };
    let one = allowed(&make(&["a"], |_| {}));
    for no in [
        BoardAct::Align(Edge::Left),
        BoardAct::Group,
        BoardAct::Ungroup,
        BoardAct::Distribute { down: false },
    ] {
        assert!(!one.contains(&no), "{no:?} of one");
    }
    for yes in [
        BoardAct::Duplicate,
        BoardAct::Delete,
        BoardAct::Lock,
        BoardAct::Order(Order::Front),
    ] {
        assert!(one.contains(&yes), "{yes:?} of one");
    }
    let two = allowed(&make(&["a", "b"], |_| {}));
    assert!(two.contains(&BoardAct::Align(Edge::Left)) && two.contains(&BoardAct::Group));
    assert!(!two.contains(&BoardAct::Distribute { down: false }));
    let three = allowed(&make(&["a", "b", "c"], |_| {}));
    assert!(
        three.contains(&BoardAct::Distribute { down: false })
            && !three.contains(&BoardAct::Ungroup)
    );
    assert!(allowed(&make(&["a", "b"], |e| e.groups = ids(&["g"]))).contains(&BoardAct::Ungroup));
    let mut mixed = make(&["a", "b", "c"], |e| e.groups = ids(&["g"]));
    mixed[1].locked = true;
    // Whether "locking" means taking the lock away too is not said, so that is left open.
    let mut some = allowed(&mixed);
    some.retain(|act| *act != BoardAct::Unlock);
    assert_eq!(some, [BoardAct::Duplicate, BoardAct::Lock]);
    assert_eq!(
        allowed(&make(&["a", "b", "c"], |e| e.locked = true)),
        [BoardAct::Duplicate, BoardAct::Unlock]
    );
}

/// `CNV-186`: `abc` stands for `aabbcc`.
#[test]
fn cnv186_a_color_is_three_or_six_digits() {
    let rgb = |r, g, b| Some(CanvasColor::Rgb([r, g, b]));
    for (text, color) in [
        ("12aBf0", rgb(0x12, 0xAB, 0xF0)),
        ("#12abf0", rgb(0x12, 0xAB, 0xF0)),
        ("abc", rgb(0xAA, 0xBB, 0xCC)),
        ("#ABC", rgb(0xAA, 0xBB, 0xCC)),
    ] {
        assert_eq!(CanvasColor::from_hex(text), color, "{text}");
    }
    for text in [
        "", "#", "12", "1234", "12345", "1234567", "12345g", "##abc", "abc#", "red", "-12345",
        "+12345", "äöü", "ab c",
    ] {
        assert_eq!(CanvasColor::from_hex(text), None, "{text:?}");
    }
    assert_eq!(CanvasColor::from_hex(&"a".repeat(10_000_000)), None);
}

struct App {
    look: LookPanelState,
    elements: Vec<Element>,
    changes: Vec<LookChange>,
    previews: Vec<Option<LookChange>>,
    acts: Vec<BoardAct>,
    touch: bool,
    sheet: bool,
    dark: bool,
    width: f32,
}

impl App {
    fn kit(&self) -> Kit {
        Kit::neutral(self.dark).with_touch_controls(self.touch)
    }
}

fn view(s: &App, cx: &mut Cx<App>) -> El {
    let kit = s.kit();
    let panel = LookPanel::new(
        &s.look,
        Shared::of(&s.elements.iter().collect::<Vec<_>>()),
        |s: &mut App| &mut s.look,
    )
    .on_change(|s, change, _| {
        s.changes.push(change);
        for e in &mut s.elements {
            change.apply(e);
        }
    })
    .on_preview(|s, change, _| s.previews.push(change))
    .on_act(|s, act, _| s.acts.push(act));
    if !s.sheet {
        return col().size(s.width, HEIGHT).child(panel.build(&kit));
    }
    let mut layer = Vec::new();
    panel.build_sheet("opener", &kit, cx, &mut layer);
    col()
        .size(s.width, HEIGHT)
        .child(el().key("opener").size(50.0, 50.0))
        .children(layer)
}

/// High enough for the whole panel, so that nothing has to be scrolled.
const HEIGHT: f32 = 2400.0;

fn panel_of(elements: Vec<Element>, change: impl FnOnce(&mut App)) -> Runtime<App> {
    let mut app = App {
        look: LookPanelState::new("look"),
        elements,
        changes: Vec::new(),
        previews: Vec::new(),
        acts: Vec::new(),
        touch: false,
        sheet: false,
        dark: false,
        width: LOOK_PANEL_WIDTH,
    };
    change(&mut app);
    let size = (app.width, HEIGHT);
    let mut rt = Runtime::new(app, view, size, Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn messages() -> CanvasLookMessages {
    Kit::neutral(false).ext::<CanvasLookMessages>().into_owned()
}

fn name_of(e: &ElementInfo) -> &str {
    e.accessible_name
        .as_deref()
        .or(e.label.as_deref())
        .or(e.text.as_deref())
        .unwrap_or("")
}

/// The control with exactly this name, or else the first whose name holds it.
fn control(rt: &Runtime<App>, words: &str) -> Option<ElementInfo> {
    let all: Vec<_> = rt.elements().into_iter().filter(is_control).collect();
    let exact = all.iter().find(|e| name_of(e) == words);
    exact
        .or_else(|| all.iter().find(|e| name_of(e).contains(words)))
        .cloned()
}

fn push(rt: &mut Runtime<App>, words: &str) {
    let found = control(rt, words).unwrap_or_else(|| {
        panic!(
            "no {words:?} in {:?}",
            rt.elements()
                .iter()
                .filter(|e| is_control(e))
                .map(|e| name_of(e).to_owned())
                .collect::<Vec<_>>()
        )
    });
    let (x, y) = middle(found.rect);
    rt.pointer_move(x, y);
    rt.frame(1.0 / 60.0);
    rt.pointer_down(x, y);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(x, y);
    settle(rt);
}

fn says(rt: &Runtime<App>, words: &str) -> bool {
    let holds = |text: &Option<String>| text.as_deref().is_some_and(|t| t.contains(words));
    rt.elements()
        .iter()
        .any(|e| holds(&e.accessible_name) || holds(&e.label) || holds(&e.text))
}

/// A rectangle and a text in it, and an arrow: together they have every property.
fn everything() -> Vec<Element> {
    let mut a = labelled("a", [0.0, 0.0, 100.0, 50.0], "Words");
    a.look.fill = Some(RED);
    vec![a, arrow("x", &[[0.0, 0.0], [100.0, 100.0]], None, None)]
}

/// `CNV-187`
#[test]
fn cnv187_a_press_of_a_choice_reports_one_change() {
    let m = messages();
    let choices = [
        (&m.dashes_dashed, LookChange::Dashes(Dashes::Dashed)),
        (&m.dashes_dotted, LookChange::Dashes(Dashes::Dotted)),
        (&m.hatch_crossed, LookChange::Hatch(Hatch::Crossed)),
        (&m.hatch_zigzag, LookChange::Hatch(Hatch::Zigzag)),
        (&m.hand_quick, LookChange::Hand(Hand::Quick)),
        (&m.hand_ruler, LookChange::Hand(Hand::Ruler)),
        (&m.course_elbow, LookChange::Course(Course::Elbow)),
        (&m.font_code, LookChange::Font(CanvasFont::Code)),
        (&m.align_right, LookChange::Align(TextAlign::Right)),
    ];
    for (words, change) in choices {
        let mut rt = panel_of(everything(), |_| {});
        push(&mut rt, words);
        assert_eq!(rt.state.changes, [change], "{words}");
        assert!(rt.state.acts.is_empty());
    }
    let mut widths = Vec::new();
    for words in [
        &m.width_thin,
        &m.width_medium,
        &m.width_bold,
        &m.width_heavy,
    ] {
        let mut elements = everything();
        elements.iter_mut().for_each(|e| e.look.width = 7.7);
        let mut rt = panel_of(elements, |_| {});
        push(&mut rt, words);
        match rt.state.changes[..] {
            [LookChange::Width(width)] => widths.push(width),
            ref other => panic!("{words}: {other:?}"),
        }
    }
    assert!(
        widths.is_sorted_by(|a, b| a < b),
        "thin to heavy: {widths:?}"
    );
}

/// `CNV-188`
#[test]
fn cnv188_only_what_the_elements_have_is_shown() {
    let m = messages();
    let rt = panel_of(vec![text("t", [0.0, 0.0, 90.0, 30.0], "Words")], |_| {});
    assert!(says(&rt, &m.font_code) && says(&rt, &m.size_huge));
    for words in [
        &m.hatch_zigzag,
        &m.dashes_dotted,
        &m.course_elbow,
        &m.head_triangle,
    ] {
        assert!(!says(&rt, words), "a text has no {words}");
    }
    let rt = panel_of(vec![shape("a", [0.0, 0.0, 90.0, 30.0])], |_| {});
    assert!(says(&rt, &m.dashes_dotted) && says(&rt, &m.to_front) && says(&rt, &m.lock));
    for words in [
        &m.course_elbow,
        &m.at_left,
        &m.spread_across,
        &m.ungroup,
        &m.unlock,
    ] {
        assert!(control(&rt, words).is_none(), "one shape has no {words}");
    }
    let rt = panel_of(vec![line("x", &[[0.0, 0.0], [90.0, 9.0]])], |_| {});
    assert!(says(&rt, &m.course_elbow));
    assert!(
        !says(&rt, &m.font_code) && !says(&rt, &m.size_huge),
        "a line has no letters"
    );
}

/// How many of the choices with these names are marked as the one that holds.
fn marked(rt: &mut Runtime<App>, choices: &[&String]) -> usize {
    let on = |node: &serde_json::Value| {
        let states = node["states"].as_array();
        states.is_some_and(|all| {
            all.iter()
                .filter_map(|s| s.as_str())
                .any(|s| ["selected", "checked", "pressed"].contains(&s))
        })
    };
    nodes(rt)
        .iter()
        .filter(|n| choices.iter().any(|c| n["name"].as_str() == Some(c)) && on(n))
        .count()
}

/// `CNV-189`
#[test]
fn cnv189_values_that_differ_mark_nothing_and_are_named() {
    let m = messages();
    let dashes = [&m.dashes_dashed, &m.dashes_dotted, &m.dashes_solid];
    let with = |a: Dashes, b: Dashes| {
        let [mut one, mut two] = ["a", "b"].map(|n| shape(n, [0.0, 0.0, 50.0, 50.0]));
        (one.look.dashes, two.look.dashes) = (a, b);
        panel_of(vec![one, two], |_| {})
    };
    let mut same = with(Dashes::Dashed, Dashes::Dashed);
    assert_eq!(
        marked(&mut same, &dashes),
        1,
        "equal values mark their choice"
    );
    assert!(
        !same
            .elements()
            .iter()
            .any(|e| name_of(e).contains(&m.dashes) && name_of(e).contains(&m.mixed))
    );
    let mut mixed = with(Dashes::Dashed, Dashes::Dotted);
    assert_eq!(marked(&mut mixed, &dashes), 0);
    assert!(
        mixed
            .elements()
            .iter()
            .any(|e| e.text.as_deref().is_some_and(|t| t.contains(&m.mixed))),
        "in words"
    );
    assert!(
        nodes(&mut mixed).iter().any(|n| {
            n["name"]
                .as_str()
                .is_some_and(|name| name.contains(&m.dashes) && name.contains(&m.mixed))
        }),
        "in the name of the group"
    );
}

/// `CNV-189`: a width between two choices is none of them.
#[test]
fn cnv189_a_value_that_is_no_choice_marks_nothing_and_is_named() {
    let m = messages();
    let widths = [
        &m.width_thin,
        &m.width_medium,
        &m.width_bold,
        &m.width_heavy,
    ];
    let with = |width: f32| {
        let mut a = shape("a", [0.0, 0.0, 50.0, 50.0]);
        a.look.width = width;
        panel_of(vec![a], |_| {})
    };
    let mut rt = with(7.7);
    push(&mut rt, &m.width_thin);
    assert_eq!(marked(&mut rt, &widths), 1);
    let names = |rt: &mut Runtime<App>| -> Vec<String> {
        nodes(rt)
            .iter()
            .filter_map(|n| n["name"].as_str())
            .filter(|n| n.starts_with(m.width.as_str()))
            .map(str::to_owned)
            .collect()
    };
    let plain = names(&mut rt);
    let mut other = with(7.7);
    assert_eq!(marked(&mut other, &widths), 0);
    let told = names(&mut other);
    assert!(
        told.iter().any(|name| !plain.contains(name)),
        "{told:?} says nothing else than {plain:?}"
    );
}

fn field(rt: &Runtime<App>) -> Option<ElementInfo> {
    rt.elements()
        .into_iter()
        .find(|e| ["textbox", "textarea", "textfield", "input"].contains(&e.role))
}

/// Opens the field for a color of one's own and writes in it.
fn write_color(rt: &mut Runtime<App>, words: &str) {
    if field(rt).is_none() {
        push(rt, &messages().own_color);
    }
    let (x, y) = middle(field(rt).expect("a field for the color").rect);
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
    press_with(rt, Key::Command('a'), CTRL);
    type_text(rt, words);
}

fn words_only() -> Runtime<App> {
    panel_of(vec![text("t", [0.0, 0.0, 90.0, 30.0], "Words")], |_| {})
}

/// `CNV-190`: a text has one color, that of its letters.
#[test]
fn cnv190_an_own_color_counts_on_enter_or_by_its_button() {
    let color = CanvasColor::Rgb([0x12, 0xAB, 0xF0]);
    let mut rt = words_only();
    write_color(&mut rt, "#12abf0");
    assert!(rt.state.changes.is_empty(), "typing alone uses nothing");
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.changes, [LookChange::Ink(color)]);
    let mut rt = words_only();
    write_color(&mut rt, "12abf0");
    push(&mut rt, &messages().use_color);
    assert_eq!(rt.state.changes, [LookChange::Ink(color)]);
}

/// `CNV-190`: after Escape or another choice, Enter has nothing left to use either.
#[test]
fn cnv190_a_wrong_color_is_told_and_escape_or_another_choice_uses_nothing() {
    let m = messages();
    let mut rt = words_only();
    write_color(&mut rt, "blueish");
    press(&mut rt, Key::Enter);
    assert!(rt.state.changes.is_empty());
    assert!(says(&rt, &m.wrong_color));
    let mut rt = words_only();
    write_color(&mut rt, "12abf0");
    press(&mut rt, Key::Escape);
    press(&mut rt, Key::Enter);
    assert!(rt.state.changes.is_empty());
    let mut rt = words_only();
    write_color(&mut rt, "12abf0");
    rt.state.elements = vec![text("other", [0.0, 0.0, 90.0, 30.0], "Other words")];
    settle(&mut rt);
    assert!(rt.state.changes.is_empty());
    press(&mut rt, Key::Enter);
    assert!(
        rt.state.changes.is_empty(),
        "the color was for the others: {:?}",
        rt.state.changes
    );
}

/// `CNV-191`
#[test]
fn cnv191_a_drag_of_the_opacity_reports_previews_and_one_change() {
    let mut rt = panel_of(vec![shape("a", [0.0, 0.0, 50.0, 50.0])], |_| {});
    let slider = rt
        .elements()
        .into_iter()
        .find(|e| e.role == "slider")
        .expect("a slider");
    let [x, y, w, h] = slider.rect;
    let at = y + h / 2.0;
    rt.pointer_move(x + w * 0.9, at);
    rt.frame(1.0 / 60.0);
    rt.pointer_down(x + w * 0.9, at);
    rt.frame(1.0 / 60.0);
    for step in 0..8_u8 {
        rt.pointer_move(x + w * (0.9 - f32::from(step) * 0.05), at);
        rt.frame(1.0 / 60.0);
    }
    assert!(
        rt.state.changes.is_empty(),
        "no change yet: {:?}",
        rt.state.changes
    );
    let seen: Vec<f32> = rt
        .state
        .previews
        .iter()
        .filter_map(|p| match p {
            Some(LookChange::Opacity(value)) => Some(*value),
            _ => None,
        })
        .collect();
    assert!(seen.len() >= 2 && seen.first() > seen.last(), "{seen:?}");
    rt.pointer_up(x + w * 0.55, at);
    settle(&mut rt);
    match rt.state.changes[..] {
        // The pointer stood at 0.55 of the track, whose ends may be a little within its box.
        [LookChange::Opacity(value)] => assert!(near(value, 0.55, 0.12), "{value}"),
        ref other => panic!("{other:?}"),
    }
}

/// `CNV-192`
#[test]
fn cnv192_the_ends_of_lines_fold_out_one_group_at_a_time() {
    let m = messages();
    let heads = [
        &m.head_arrow,
        &m.head_bar,
        &m.head_circle,
        &m.head_diamond,
        &m.head_diamond_edge,
        &m.head_dot,
        &m.head_many,
        &m.head_none,
        &m.head_one,
        &m.head_one_or_many,
        &m.head_triangle,
        &m.head_triangle_edge,
    ];
    let count = |rt: &Runtime<App>, words: &str| {
        rt.elements()
            .iter()
            .filter(|e| is_control(e) && name_of(e) == words)
            .count()
    };
    let mut rt = panel_of(vec![line("x", &[[0.0, 0.0], [90.0, 9.0]])], |_| {});
    assert_eq!(count(&rt, &m.head_diamond_edge), 0, "folded at first");
    push(&mut rt, &m.start);
    for head in heads {
        assert!(count(&rt, head) >= 1, "{head}");
    }
    assert_eq!(count(&rt, &m.head_diamond_edge), 1);
    push(&mut rt, &m.end);
    assert_eq!(count(&rt, &m.head_diamond_edge), 1, "one group at a time");
    push(&mut rt, &m.head_diamond_edge);
    assert_eq!(rt.state.changes, [LookChange::End(Head::DiamondEdge)]);
}

/// `CNV-193`: Tab reaches a group and an act, the arrows move and choose within the group.
#[test]
fn cnv193_the_panel_works_by_keyboard_alone() {
    let m = messages();
    let now = |rt: &Runtime<App>| {
        rt.elements()
            .into_iter()
            .find(|e| e.focused)
            .map(|e| name_of(&e).to_owned())
            .unwrap_or_default()
    };
    let mut rt = panel_of(everything(), |_| {});
    let dashes = [&m.dashes_dashed, &m.dashes_dotted, &m.dashes_solid].map(String::as_str);
    let (mut moved, mut acted) = (false, false);
    for _ in 0..80 {
        press(&mut rt, Key::Tab);
        let name = now(&rt);
        let in_group = dashes.contains(&name.as_str());
        if in_group && !moved && control(&rt, &m.dashes_dashed).is_some() {
            rt.state.changes.clear();
            press(&mut rt, Key::Right);
            if rt.state.changes.is_empty() {
                // It was the last one.
                press(&mut rt, Key::Left);
            }
            moved = matches!(rt.state.changes[..], [LookChange::Dashes(_)]);
            assert!(moved, "an arrow chooses: {:?}", rt.state.changes);
        }
        if name == m.duplicate {
            press(&mut rt, Key::Enter);
            acted = rt.state.acts == [BoardAct::Duplicate];
        }
    }
    assert!(moved, "Tab reaches the kinds of dashes");
    assert!(acted, "Tab reaches the acts, and Enter does them");
}

/// `CNV-194`
#[test]
fn cnv194_buttons_report_their_act_and_change_nothing() {
    let m = messages();
    let acts = [
        (&m.to_front, BoardAct::Order(Order::Front)),
        (&m.forward, BoardAct::Order(Order::Forward)),
        (&m.backward, BoardAct::Order(Order::Backward)),
        (&m.to_back, BoardAct::Order(Order::Back)),
        (&m.at_left, BoardAct::Align(Edge::Left)),
        (&m.at_center, BoardAct::Align(Edge::Center)),
        (&m.at_right, BoardAct::Align(Edge::Right)),
        (&m.at_top, BoardAct::Align(Edge::Top)),
        (&m.at_middle, BoardAct::Align(Edge::Middle)),
        (&m.at_bottom, BoardAct::Align(Edge::Bottom)),
        (&m.spread_across, BoardAct::Distribute { down: false }),
        (&m.spread_down, BoardAct::Distribute { down: true }),
        (&m.flip_across, BoardAct::Flip { down: false }),
        (&m.flip_down, BoardAct::Flip { down: true }),
        (&m.group, BoardAct::Group),
        (&m.ungroup, BoardAct::Ungroup),
        (&m.duplicate, BoardAct::Duplicate),
        (&m.lock, BoardAct::Lock),
        (&m.delete, BoardAct::Delete),
    ];
    let mut elements: Vec<_> = ["a", "b", "c", "d"]
        .map(|n| shape(n, [0.0, 0.0, 50.0, 50.0]))
        .into();
    for e in &mut elements[..2] {
        e.groups = ids(&["g"]);
    }
    for (words, act) in acts {
        let mut rt = panel_of(elements.clone(), |_| {});
        push(&mut rt, words);
        assert_eq!(rt.state.acts, [act], "{words}");
        assert!(rt.state.changes.is_empty() && rt.state.elements == elements);
    }
    elements.iter_mut().for_each(|e| e.locked = true);
    let mut rt = panel_of(elements, |_| {});
    push(&mut rt, &m.unlock);
    assert_eq!(rt.state.acts, [BoardAct::Unlock]);
}

/// `CNV-195`
#[test]
fn cnv195_targets_are_large_enough_for_touch() {
    for elements in [
        everything(),
        vec![note("n", [0.0, 0.0, 90.0, 90.0], "Words")],
        vec![frame("f", [0.0, 0.0, 90.0, 90.0])],
    ] {
        let rt = panel_of(elements, |app| app.touch = true);
        let small: Vec<_> = rt
            .elements()
            .into_iter()
            .filter(|e| {
                (is_control(e) || e.role == "slider")
                    && (e.target[2] < 43.99 || e.target[3] < 43.99)
            })
            .map(|e| (name_of(&e).to_owned(), e.target))
            .collect();
        assert!(small.is_empty(), "{small:?}");
    }
}

/// `CNV-195`
#[test]
fn cnv195_in_a_narrow_window_the_panel_is_a_sheet_from_the_bottom() {
    for dark in [false, true] {
        let mut rt = panel_of(everything(), |app| {
            (app.touch, app.sheet, app.dark, app.width) = (true, true, dark, 360.0);
        });
        assert!(
            control(&rt, &messages().duplicate).is_none(),
            "closed at first"
        );
        rt.state.look.open_sheet();
        settle(&mut rt);
        assert!(rt.state.look.sheet_is_open());
        let controls: Vec<_> = rt.elements().into_iter().filter(is_control).collect();
        assert!(controls.iter().any(|e| name_of(e) == messages().duplicate));
        for e in &controls {
            assert!(
                e.rect[0] >= -0.5 && e.rect[0] + e.rect[2] <= 360.5,
                "{} at {:?}",
                name_of(e),
                e.rect
            );
        }
        let lowest = controls
            .iter()
            .map(|e| e.rect[1] + e.rect[3])
            .fold(0.0, f32::max);
        assert!(
            (HEIGHT - 200.0..=HEIGHT + 0.5).contains(&lowest),
            "it stands at the lower edge: {lowest}"
        );
    }
}

/// `CNV-180`: a picture has no lines, letters or ends.
#[test]
fn cnv180_a_picture_has_neither_lines_nor_letters() {
    let before = Element::new(id("p"), Form::Image(id("picture")), [0.0, 0.0, 50.0, 50.0]);
    for change in [
        LookChange::Course(Course::Elbow),
        LookChange::Font(CanvasFont::Code),
        LookChange::End(Head::Dot),
    ] {
        let mut e = before.clone();
        assert!(!change.apply(&mut e) && e == before, "{change:?}");
    }
}
