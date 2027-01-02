//! `drawings@v1`: the pen, the view, automata and Petri nets.

use rune_kit_extended::model::base::{Loadable, ModelError};
use rune_kit_extended::model::drawing::{
    Anchor, Area, Automaton, Dash, Drawing, MOST_ARCS, MOST_DRAWN, MOST_PLACES, MOST_STATES,
    MOST_TRANSITIONS, Mark, NetArc, NetPlace, NetTransition, Paint, PetriNet, Picture, Sketch,
    Spacing, State, Stroke, Tip, Tone, Transition, Type, Weight,
};
use rune_kit_extended::model::time::Zone;
use rune_kit_extended::rune::{Color, Cx, El, Env, Key, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::export::{
    ExportFailure, ExportFile, ExportFormat, ExportState, Exportable, Exporter,
};
use rune_kit_extended::view::graph::{DrawingState, DrawingView};
use rune_kit_extended::view::messages::{DrawingMessages, german};
use rune_kit_extended::view::tokens::ChartTokens;

use crate::pen::{self, area, code, drawn, id, number, part, said, texts};
use crate::support;
use crate::window;

fn pen_of_its_own() -> Sketch<'static> {
    Sketch::new(&pen::measure, &number, Spacing::default())
}

/// Boxes of one size, each of them a part.
#[derive(Clone)]
struct Boxes(Vec<(String, [f32; 4])>);

impl Boxes {
    fn new(boxes: &[(&str, [f32; 4])]) -> Self {
        Self(boxes.iter().map(|(n, r)| ((*n).to_owned(), *r)).collect())
    }

    /// A grid of boxes of 80 by 40 points that is as wide and as high as asked for.
    fn grid(width: f32, height: f32) -> Self {
        let ends = [
            ("first", [0.0, 0.0, 80.0, 40.0]),
            ("middle", [width / 2.0, height / 2.0, 80.0, 40.0]),
            ("last", [width - 80.0, height - 40.0, 80.0, 40.0]),
        ];
        Self::new(&ends)
    }
}

impl Picture for Boxes {
    fn sketch(&self, pen: &mut Sketch<'_>) {
        pen.summarize("Some boxes of the application.");
        for (name, rect) in &self.0 {
            pen.rect(*rect, 4.0, Paint::node(Tone::Series(0)));
            pen.part(&id(name), name.clone(), "a box", Area::Rect(*rect));
        }
    }
}

/// `DRW-010`: an application writes a kind of its own. The drawing holds what it put on the pen,
/// named by its meaning: a tone, a weight and a kind of letters, not a color or a width.
#[test]
fn drw010_a_kind_is_plain_data_that_puts_marks_and_parts_on_the_pen() {
    struct Own;
    impl Picture for Own {
        fn sketch(&self, pen: &mut Sketch<'_>) {
            let stroke = Stroke::new(Tone::Warning, Weight::Strong)
                .dash(Dash::Dotted)
                .tip(Tip::Ring)
                .tail(Tip::Bar);
            pen.line([[0.0, 0.0], [90.0, 0.0]], stroke);
            pen.text(
                [20.0, 20.0],
                Anchor::Start,
                "Word",
                Type::Small,
                Tone::Quiet,
            );
            pen.part(
                &id("p"),
                "Name",
                "Detail",
                Area::Rect([0.0, 0.0, 90.0, 40.0]),
            );
            pen.summarize("One line.");
        }
    }
    let drawing = drawn(&Own);
    assert_eq!(drawing.summary(), "One line.");
    assert_eq!(
        (part(&drawing, "p").name.as_str(), drawing.parts().len()),
        ("Name", 1)
    );
    assert_eq!(part(&drawing, "p").detail, "Detail");
    let line = drawing.marks().iter().find_map(|mark| match mark {
        Mark::Line { stroke, .. } => Some(stroke),
        _ => None,
    });
    let line = line.expect("the line");
    assert!(matches!(line.tone, Tone::Warning) && matches!(line.weight, Weight::Strong));
    assert!(matches!(line.dash, Dash::Dotted));
    assert!(matches!(line.tips, [Tip::Bar, Tip::Ring]));
    let word = drawing.marks().iter().any(|mark| {
        matches!(mark, Mark::Text { words, style: Type::Small, tone: Tone::Quiet, .. } if words == "Word")
    });
    assert!(word, "the word is small and quiet");
    assert!(!drawing.is_cut());
}

fn lines(places: &[[f32; 2]]) -> Drawing {
    let mut pen = pen_of_its_own();
    for end in places {
        pen.line([[0.0, 0.0], *end], Stroke::new(Tone::Ink, Weight::Line));
    }
    pen.finish()
}

/// `DRW-011`: a place that is no number, or one that lies too far out (the contract gives no
/// number, so the largest one there is), leaves only that mark out, and the drawing tells it.
#[test]
fn drw011_a_mark_without_a_usable_place_is_left_out_and_told() {
    let good = lines(&[[50.0, 50.0], [90.0, 0.0]]);
    assert_eq!((good.marks().len(), good.is_cut()), (2, false));
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, f32::MAX] {
        let drawing = lines(&[[50.0, 50.0], [bad, 0.0], [90.0, 0.0]]);
        assert_eq!(drawing.marks().len(), 2, "with {bad}");
        assert!(drawing.is_cut(), "nothing tells that {bad} is missing");
    }
    let mut pen = pen_of_its_own();
    pen.circle([f32::NAN, 0.0], 4.0, Paint::full(Tone::Ink));
    pen.rect([0.0, f32::NAN, 9.0, 9.0], 0.0, Paint::full(Tone::Ink));
    pen.shape(
        [[0.0, 0.0], [f32::NAN, 1.0], [2.0, 2.0]],
        Paint::full(Tone::Ink),
    );
    pen.text(
        [f32::INFINITY, 0.0],
        Anchor::Start,
        "Lost",
        Type::Label,
        Tone::Ink,
    );
    let drawing = pen.finish();
    assert!(drawing.marks().is_empty() && drawing.is_cut());
}

/// `DRW-011`: `MOST_DRAWN` is 40,000 for the marks and 40,000 for the parts.
#[test]
fn drw011_marks_and_parts_above_the_limit_are_left_out_and_told() {
    assert_eq!(MOST_DRAWN, 40_000);
    for (count, cut) in [(MOST_DRAWN, false), (MOST_DRAWN + 1, true)] {
        let mut pen = pen_of_its_own();
        for _ in 0..count {
            pen.line(
                [[0.0, 0.0], [9.0, 9.0]],
                Stroke::new(Tone::Ink, Weight::Line),
            );
        }
        let drawing = pen.finish();
        assert_eq!((drawing.marks().len(), drawing.is_cut()), (40_000, cut));
        let mut pen = pen_of_its_own();
        for n in 0..count {
            let area = Area::Rect([0.0, 0.0, 9.0, 9.0]);
            pen.part(&id(&n.to_string()), "Part", "", area);
        }
        let drawing = pen.finish();
        assert_eq!((drawing.parts().len(), drawing.is_cut()), (40_000, cut));
    }
}

/// `DRW-012`: the English form is the name of a text; an application replaces one by this name.
#[test]
fn drw012_every_text_comes_from_the_messages() {
    let automaton = ends_in_ab();
    pen::assert_all_from_messages(&automaton, &["Zero", "One", "Two", "a", "b"]);
    pen::assert_all_from_messages(&key_for_two(1), &["Idle", "Busy", "Take", "Give", "Key"]);
    pen::assert_german(&automaton);
    pen::assert_german(&key_for_two(1));

    let names = pen::asked(&automaton);
    let first = names.iter().next().expect("a text");
    let own = DrawingMessages::new("xx").with(first.clone(), "My own words");
    assert_eq!((own.say(first), own.language()), ("My own words", "xx"));
    assert_eq!(DrawingMessages::english().say(first), first);
}

/// `DRW-012`: the view uses the messages of its `Kit`.
#[test]
fn drw012_the_view_speaks_the_language_of_its_kit() {
    let messages = DrawingMessages::german();
    let sentence = pen::drawn_saying(&ends_in_ab(), &|english| messages.say(english).to_owned())
        .summary()
        .to_owned();
    let kit = german(Kit::neutral(false));
    let mut rt = window::open_with(ends_in_ab(), (900.0, 600.0), kit);
    assert!(
        window::heard(&mut rt).contains(&sentence),
        "{sentence:?} is not read out"
    );
}

const SHARP: f32 = 4.0;

fn open_sharp(picture: impl Picture + 'static, kit: Kit) -> (window::Pixels, [f32; 4]) {
    let size = (500.0, 400.0);
    let mut rt = window::open_sharp(picture, size, kit, SHARP);
    let place = window::place(&rt, "p");
    (window::pixels(&mut rt, size, 4), place)
}

fn near(a: [f32; 3], b: [f32; 3]) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.03)
}

/// `DRW-020`: the color of a series is the one of `ChartTokens`, also if an application changes it.
#[test]
fn drw020_colors_come_from_the_tokens() {
    struct Full;
    impl Picture for Full {
        fn sketch(&self, pen: &mut Sketch<'_>) {
            let rect = [0.0, 0.0, 120.0, 80.0];
            pen.rect(rect, 0.0, Paint::full(Tone::Series(0)));
            pen.part(&id("p"), "P", "", Area::Rect(rect));
        }
    }
    let kit = Kit::neutral(false);
    let mut tokens = ChartTokens::derive_of(&kit);
    tokens.series[0] = Color::srgb(0xff_00_ff);
    let (shown, place) = open_sharp(Full, kit.with_ext(tokens));
    let [x, y] = pen::middle(place);
    let color = shown.at(x, y);
    assert!(near(color, [1.0, 0.0, 1.0]), "{color:?}");
}

/// How thick a level line is that crosses the middle of an area, in points.
fn thickness(weight: Weight, kit: Kit) -> f32 {
    struct Level(Weight);
    impl Picture for Level {
        fn sketch(&self, pen: &mut Sketch<'_>) {
            pen.line([[0.0, 20.0], [200.0, 20.0]], Stroke::new(Tone::Ink, self.0));
            let rect = [0.0, 0.0, 200.0, 40.0];
            pen.part(&id("p"), "P", "", Area::Rect(rect));
        }
    }
    let (shown, place) = open_sharp(Level(weight), kit);
    let (x, step) = (place[0] + place[2] / 2.0, shown.step());
    let ground = shown.at(x, place[1] + place[3] / 4.0);
    let mut values = Vec::new();
    let mut y = place[1] + place[3] / 4.0;
    while y < place[1] + place[3] * 0.75 {
        let now = shown.at(x, y);
        values.push((0..3).map(|n| (now[n] - ground[n]).abs()).sum::<f32>());
        y += step;
    }
    let full = values.iter().copied().fold(0.0, f32::max);
    assert!(full > 0.1, "no line of {weight:?} is seen");
    values.iter().sum::<f32>() / full * step
}

/// `DRW-020`: connections are thinner than data, and both widths come from the tokens: a token
/// that is three times as wide gives a wider line.
#[test]
fn drw020_connections_are_thinner_than_data_and_widths_come_from_the_tokens() {
    let kit = Kit::neutral(false);
    let (link, data) = (
        thickness(Weight::Line, kit.clone()),
        thickness(Weight::Data, kit.clone()),
    );
    assert!(link + 0.1 < data, "connection {link}, data {data}");
    let mut tokens = ChartTokens::derive_of(&kit);
    tokens.line_width *= 3.0;
    let wide = thickness(Weight::Data, kit.with_ext(tokens));
    assert!(wide > 2.0 * data, "{wide} after {data}");
}

trait DeriveOf {
    fn derive_of(kit: &Kit) -> Self;
}

impl DeriveOf for ChartTokens {
    fn derive_of(kit: &Kit) -> Self {
        kit.ext::<Self>().into_owned()
    }
}

/// `DRW-020`: letters on the full color of each of the five series and of the color of text keep
/// 4.5 to 1 in light and dark. The darkest or lightest pixel within the text is the color of the
/// letters. The name of a concept of a mind map is such a text (`MMP-016`).
#[test]
fn drw020_letters_on_a_color_have_enough_contrast() {
    use rune_kit_extended::model::drawing::Mindmap;
    use rune_kit_extended::model::graph::TreeItem;
    let names = ["a", "b", "c", "d", "e"];
    let branches = names.map(|n| TreeItem::new(n, "MMM").below("m"));
    let items: Vec<_> = [TreeItem::new("m", "MMM")]
        .into_iter()
        .chain(branches)
        .collect();
    let size = (600.0, 600.0);
    for dark in [false, true] {
        let map = Mindmap::new(items.clone()).unwrap();
        let mut rt = window::open_sharp(map, size, Kit::neutral(dark), SHARP);
        let shown = window::pixels(&mut rt, size, 4);
        for name in ["m", "a", "b", "c", "d", "e"] {
            let place = window::place(&rt, name);
            let [x, y] = pen::middle(place);
            // A quarter of the radius from the edge there are no letters.
            let ground = shown.at(x, place[1] + place[3] * 0.1);
            let mut best = 1.0_f32;
            for column in 0_u8..120 {
                for row in 0_u8..40 {
                    let at = [
                        x + (f32::from(column) - 60.0) * shown.step(),
                        y + (f32::from(row) - 20.0) * shown.step(),
                    ];
                    best = best.max(window::contrast(ground, shown.at(at[0], at[1])));
                }
            }
            assert!(best >= 4.5, "{name}, dark {dark}: {best}");
        }
    }
}

fn whole(rt: &rune_kit_extended::rune::Runtime<window::App>, names: &[&str]) -> bool {
    let pane = support::rect(rt, "d/pane");
    let in_pane = |name: &&str| {
        window::is_shown(rt, name) && pen::encloses(pen::grown(pane, 1.0), window::place(rt, name))
    };
    names.iter().all(in_pane)
}

/// `DRW-021`: a small drawing opens larger than it is, but not above 140 percent. `scale()` is
/// taken as a factor, 1 for the natural size.
#[test]
fn drw021_a_small_drawing_is_enlarged_to_at_most_140_percent() {
    for side in [90.0, 300.0] {
        let rt = window::open(Boxes::grid(side, side), (1000.0, 800.0));
        let scale = rt.state.state.scale();
        assert!(scale > 1.0 && scale <= 1.401, "{scale} for {side} points");
        assert!(whole(&rt, &["first", "middle", "last"]));
    }
}

/// `DRW-021`: 1,100 points in a window of 1,000 need about 90 percent, which is not below 70, so the
/// whole drawing shows.
#[test]
fn drw021_a_drawing_that_needs_no_less_than_70_percent_shows_as_a_whole() {
    let rt = window::open(Boxes::grid(1100.0, 300.0), (1000.0, 800.0));
    let scale = rt.state.state.scale();
    assert!((0.7..1.0).contains(&scale), "{scale}");
    assert!(whole(&rt, &["first", "middle", "last"]));
}

/// `DRW-021` with `NED-029`: a drawing of 4,000 points would need less than 70 percent. It begins at
/// its upper left corner at 85 percent or more.
#[test]
fn drw021_a_large_drawing_begins_at_its_upper_left_corner() {
    let mut rt = window::open(Boxes::grid(4000.0, 3000.0), (1000.0, 800.0));
    let scale = rt.state.state.scale();
    assert!((0.849..=1.401).contains(&scale), "{scale}");
    let pane = support::rect(&rt, "d/pane");
    let first = window::place(&rt, "first");
    assert!(whole(&rt, &["first"]));
    assert!(
        first[0] - pane[0] < 100.0 && first[1] - pane[1] < 100.0,
        "{first:?} in {pane:?}"
    );
    rt.state.state.show_all();
    support::settle(&mut rt);
    assert!(rt.state.state.scale() < 0.7);
    assert!(whole(&rt, &["first", "middle", "last"]));
}

fn three_boxes() -> Boxes {
    Boxes::new(&[
        ("left", [0.0, 0.0, 80.0, 40.0]),
        ("next", [120.0, 0.0, 80.0, 40.0]),
        ("end", [240.0, 0.0, 80.0, 40.0]),
    ])
}

/// `DRW-022`: a press selects, says and reports.
#[test]
fn drw022_a_press_selects_says_and_reports_a_part() {
    let mut rt = window::open(three_boxes(), (900.0, 600.0));
    assert!(!window::line_below(&rt).contains("next"));
    support::click(&mut rt, &window::key("next"));
    assert_eq!(window::selected(&rt).as_deref(), Some("next"));
    assert_eq!(rt.state.events.len(), 1);
    assert!(window::was_selected(&rt.state.events[0], Some("next")));
    let words = window::line_below(&rt);
    assert!(
        words.contains("next") && words.contains("a box"),
        "{words:?}"
    );
}

/// `DRW-022`: a double press reports that the part is opened.
#[test]
fn drw022_a_double_press_opens_a_part() {
    let mut rt = window::open(three_boxes(), (900.0, 600.0));
    let (x, y) = rt.find(&window::key("next")).expect("the part");
    for _ in 0..2 {
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
    }
    support::settle(&mut rt);
    let opened = rt.state.events.iter();
    assert_eq!(
        opened
            .filter(|event| window::was_opened(event, "next"))
            .count(),
        1
    );
}

/// `DRW-022`: the arrow keys move, Enter opens, Escape selects nothing; each is reported.
#[test]
fn drw022_keys_select_open_and_leave() {
    let mut rt = window::open(three_boxes(), (900.0, 600.0));
    window::enter_by_keyboard(&mut rt);
    rt.state.state.select(Some(&id("left")));
    support::settle(&mut rt);
    rt.state.events.clear();
    support::press(&mut rt, Key::Right);
    assert_eq!(window::selected(&rt).as_deref(), Some("next"));
    assert!(window::line_below(&rt).contains("next"));
    support::press(&mut rt, Key::Enter);
    support::press(&mut rt, Key::Escape);
    assert_eq!(window::selected(&rt), None);
    let events = &rt.state.events;
    assert_eq!(events.len(), 3, "{events:?}");
    assert!(window::was_selected(&events[0], Some("next")));
    assert!(window::was_opened(&events[1], "next"));
    assert!(window::was_selected(&events[2], None));
}

/// `DRW-023`: one entry for each part in view, and one sentence about the drawing.
#[test]
fn drw023_the_drawing_is_a_list_with_a_sentence() {
    let mut rt = window::open(three_boxes(), (900.0, 600.0));
    assert!(window::has_list(&mut rt));
    let entries = window::entries(&mut rt);
    assert_eq!(entries.len(), 3, "{entries:?}");
    for name in ["left", "next", "end"] {
        assert!(entries.iter().any(|entry| entry.contains(name)));
    }
    assert!(window::heard(&mut rt).contains("Some boxes of the application."));
}

/// `DRW-023`: of a drawing that is larger than the window only what is in view.
#[test]
fn drw023_the_list_has_the_parts_in_view() {
    let mut rt = window::open(Boxes::grid(6_000.0, 4_000.0), (900.0, 600.0));
    let entries = window::entries(&mut rt);
    assert!(
        entries.iter().any(|entry| entry.contains("first")),
        "{entries:?}"
    );
    assert!(
        !entries.iter().any(|entry| entry.contains("last")),
        "{entries:?}"
    );
}

/// `DRW-024`: the zoom stays with a new picture of another size, the selection if its part is there.
#[test]
fn drw024_a_new_picture_keeps_the_zoom_and_the_selection() {
    let mut rt = window::open(Boxes::grid(2400.0, 900.0), (1000.0, 800.0));
    rt.state.state.show_all();
    rt.state.state.select(Some(&id("middle")));
    support::settle(&mut rt);
    let scale = rt.state.state.scale();
    assert!(scale < 0.7);
    rt.state.state.set_picture(Boxes::grid(300.0, 200.0));
    support::settle(&mut rt);
    let now = rt.state.state.scale();
    assert!((now - scale).abs() < 0.001, "{scale} became {now}");
    assert_eq!(window::selected(&rt).as_deref(), Some("middle"));
    rt.state.state.set_picture(three_boxes());
    support::settle(&mut rt);
    assert_eq!(window::selected(&rt), None);
    assert!((rt.state.state.scale() - scale).abs() < 0.001);
}

/// `DRW-025` with `NWL-027`: what is missing shows in place of the drawing.
#[test]
fn drw025_loading_empty_and_failed_data_show_in_place_of_the_drawing() {
    let mut rt = window::open(three_boxes(), (900.0, 600.0));
    let ready = window::heard(&mut rt);
    let mut seen = vec![ready];
    let failed = Loadable::Failed("The server is away".to_owned());
    for data in [Loadable::Loading, Loadable::Empty, failed] {
        rt.state.data = data;
        support::settle(&mut rt);
        assert!(!window::is_shown(&rt, "next"), "the drawing is still there");
        let words = window::heard(&mut rt);
        assert!(!seen.contains(&words), "nothing tells this state apart");
        seen.push(words);
    }
    assert!(seen[3].contains("The server is away"));
    rt.state.data = Loadable::Ready(());
    support::settle(&mut rt);
    assert!(window::is_shown(&rt, "next"));
}

/// `DRW-025`: the list of parts has one row for each, with its name and its words.
#[test]
fn drw025_the_list_of_parts_is_exported() {
    let rt = window::open(three_boxes(), (900.0, 600.0));
    let sheet = rt
        .state
        .state
        .export_sheet(&Zone::utc(), &rt.state.kit)
        .expect("a list");
    assert_eq!(sheet.rows.len(), 3);
    for (row, name) in sheet.rows.iter().zip(["left", "next", "end"]) {
        let words: Vec<_> = row.iter().map(|cell| cell.words()).collect();
        assert!(words.iter().any(|w| w == name), "{words:?}");
        assert!(words.iter().any(|w| w.contains("a box")), "{words:?}");
    }
}

/// Words that end in "ab", with no places given.
/// A drawing with the export of `chart-export@v1`.
struct Desk {
    state: DrawingState,
    export: ExportState,
    files: Vec<Result<ExportFile, ExportFailure>>,
    kit: Kit,
}

fn desk(app: &Desk, _: &mut Cx<Desk>) -> El {
    let view = DrawingView::new("Lesson", |s: &Desk| &s.state, |s: &mut Desk| &mut s.state)
        .build(app, &app.kit);
    let exporter = Exporter::new(|s: &Desk| &s.export, |s: &mut Desk| &mut s.export)
        .formats(&[ExportFormat::Svg])
        .on_file(|s: &mut Desk, file, _| s.files.push(file));
    let view = exporter.attach(app, &app.kit, "out", |s: &Desk| &s.state, view);
    let page = col().w_full().h_full().child(view);
    let layers = exporter.layer(app).into_iter();
    layers.fold(page, |page, layer| page.child(layer))
}

/// `DRW-025`: the drawing itself is exported, here as an SVG file, which names its words (`CHE-041`).
#[test]
fn drw025_the_drawing_is_exported() {
    let app = Desk {
        state: DrawingState::new("d", ends_in_ab()),
        export: ExportState::new("export"),
        files: Vec::new(),
        kit: Kit::neutral(false),
    };
    let mut rt = Runtime::new(app, desk, (900.0, 600.0), Env::new(false, 1.0));
    support::settle(&mut rt);
    support::click(&mut rt, "out/export-trigger");
    let all = rt.elements().into_iter().filter_map(|e| e.key);
    let item = all
        .map(|key| key.to_string())
        .find(|key| key.starts_with("out/export") && key.ends_with("svg"));
    support::click(&mut rt, &item.expect("SVG in the menu"));
    for _ in 0..4 {
        support::settle(&mut rt);
    }
    let [Ok(file)] = &rt.state.files[..] else {
        panic!("{:?}", rt.state.files)
    };
    let text = String::from_utf8(file.bytes.clone()).unwrap();
    assert!(text.contains("<svg"));
    for name in ["Zero", "One", "Two"] {
        assert!(text.contains(name), "{name} is missing");
    }
}

fn ends_in_ab() -> Automaton {
    let states = vec![
        State::new("q0", "Zero").start(),
        State::new("q1", "One"),
        State::new("q2", "Two").accepting(),
    ];
    let ways = [
        Transition::new("q0", "q0", "b"),
        Transition::new("q0", "q1", "a"),
        Transition::new("q1", "q1", "a"),
        Transition::new("q1", "q2", "b"),
        Transition::new("q2", "q1", "a"),
        Transition::new("q2", "q0", "b"),
    ];
    Automaton::new(states, &ways).unwrap()
}

fn states(count: usize) -> Vec<State> {
    (0..count)
        .map(|n| State::new(n.to_string(), n.to_string()))
        .collect()
}

fn ring(count: usize, ways: usize) -> Vec<Transition> {
    let way = |n: usize| {
        let (from, to) = (n % count, (n + 1 + n / count) % count);
        Transition::new(from.to_string(), to.to_string(), "a")
    };
    (0..ways).map(way).collect()
}

/// `DRW-030`: each fault has its code.
#[test]
fn drw030_wrong_automata_are_refused_with_a_code() {
    let twice = Automaton::new(vec![State::new("a", "A"), State::new("a", "B")], &[]);
    assert_eq!(code(twice), "duplicate_id");
    for (from, to) in [("a", "x"), ("x", "a")] {
        let ways = [Transition::new(from, to, "1")];
        let lost = Automaton::new(vec![State::new("a", "A")], &ways);
        assert_eq!(code(lost), "unknown_id");
    }
    for place in [[f32::NAN, 0.0], [0.0, f32::INFINITY]] {
        let nowhere = vec![State::new("a", "A").at(place[0], place[1])];
        assert_eq!(code(Automaton::new(nowhere, &[])), "non_finite");
    }
}

/// `DRW-030`: 500 states and 5,000 transitions, and the largest automaton is drawn.
#[test]
fn drw030_the_largest_automaton_is_drawn_and_a_larger_one_refused() {
    assert_eq!((MOST_STATES, MOST_TRANSITIONS), (500, 5_000));
    let largest = Automaton::new(states(500), &ring(500, 5_000)).unwrap();
    pen::assert_whole(&drawn(&largest), 500);
    let states_over = Automaton::new(states(501), &[]);
    assert_eq!(code(states_over), "limit_exceeded");
    let ways_over = Automaton::new(states(500), &ring(500, 5_001));
    assert_eq!(code(ways_over), "limit_exceeded");
}

/// Three states in a row, one step apart.
fn in_a_row(ways: &[Transition]) -> Drawing {
    let names = ["a", "b", "c"];
    let row = names.iter().zip([0.0, 1.0, 2.0]);
    let states = row.map(|(n, column)| State::new(*n, *n).at(column, 0.0));
    drawn(&Automaton::new(states.collect(), ways).unwrap())
}

/// `DRW-031`: the way from the first to the third state goes around the second one. Its bend, the
/// angle between its first piece and the straight way, is at most 70 degrees.
#[test]
fn drw031_an_arrow_goes_around_a_state_that_it_does_not_belong_to() {
    let drawing = in_a_row(&[Transition::new("a", "c", "jump")]);
    let arrows = pen::arrows(&drawing);
    assert_eq!(arrows.len(), 1);
    let way = &arrows[0];
    let state = area(&drawing, "b");
    assert!(
        pen::away(pen::middle(state), way) > state[2] / 2.0,
        "the arrow runs through the state"
    );
    let (from, to) = (
        pen::middle(area(&drawing, "a")),
        pen::middle(area(&drawing, "c")),
    );
    assert!(pen::distance(way[0], from) < pen::distance(way[0], to));
    let first = [way[1][0] - way[0][0], way[1][1] - way[0][1]];
    let bend = first[1].abs().atan2(first[0]).to_degrees();
    assert!(bend <= 71.0, "a bend of {bend} degrees");
}

/// `DRW-031`: to and fro, one arrow lies above the line between the states and the other below.
#[test]
fn drw031_two_arrows_to_and_fro_bend_away_from_each_other() {
    let ways = [
        Transition::new("a", "b", "go"),
        Transition::new("b", "a", "back"),
    ];
    let drawing = in_a_row(&ways);
    let arrows = pen::arrows(&drawing);
    assert_eq!(arrows.len(), 2);
    let level = pen::middle(area(&drawing, "a"))[1];
    let side = |way: &[pen::Point]| way[way.len() / 2][1] - level;
    let sides = [side(&arrows[0]), side(&arrows[1])];
    assert!(
        sides[0] * sides[1] < 0.0 && sides[0].abs() > 1.0 && sides[1].abs() > 1.0,
        "{sides:?}"
    );
    assert!(!pen::lines_cross(&arrows[0], &arrows[1]));
}

fn rings(drawing: &Drawing, name: &str) -> usize {
    let at = pen::middle(area(drawing, name));
    let size = area(drawing, name)[2];
    let shapes = pen::shapes(drawing).into_iter();
    shapes
        .filter(|(points, paint)| {
            let rect = pen::bounds(points);
            paint.outline.is_some()
                && pen::distance(pen::middle(rect), at) < 1.0
                && rect[2] > size * 0.5
        })
        .count()
}

/// `DRW-032`: one size whatever the name, a second ring for accepting states, and an arrow from
/// nowhere to the start.
#[test]
fn drw032_states_have_one_size_a_second_ring_and_a_start() {
    let states = vec![
        State::new("s", "q").start().at(0.0, 0.0),
        State::new("t", "A rather long name").at(3.0, 0.0),
        State::new("u", "q").accepting().at(6.0, 0.0),
    ];
    let drawing = drawn(&Automaton::new(states, &[]).unwrap());
    let sizes = ["s", "t", "u"].map(|name| area(&drawing, name));
    for size in sizes {
        assert!(
            (size[2] - sizes[0][2]).abs() < 0.5 && (size[3] - sizes[0][3]).abs() < 0.5,
            "{sizes:?}"
        );
    }
    assert_eq!(rings(&drawing, "u"), rings(&drawing, "t") + 1);
    let arrows = pen::arrows(&drawing);
    assert_eq!(arrows.len(), 1, "only the start has an arrow");
    let (tail, head) = (arrows[0][0], arrows[0][arrows[0].len() - 1]);
    let radius = sizes[0][2] / 2.0;
    let start = pen::middle(sizes[0]);
    assert!((pen::distance(head, start) - radius).abs() < 4.0);
    for size in sizes {
        assert!(pen::distance(tail, pen::middle(size)) > radius + 2.0);
    }
}

/// `DRW-033`: symbols between the same states share an arrow, in one transition or in several.
#[test]
fn drw033_symbols_between_the_same_states_share_one_arrow() {
    let ways = [
        Transition::new("a", "b", "x").or("y"),
        Transition::new("a", "b", "z"),
    ];
    let drawing = in_a_row(&ways);
    assert_eq!(pen::arrows(&drawing).len(), 1);
    let words: String = texts(&drawing).into_iter().map(|(w, _)| w).collect();
    for symbol in ["x", "y", "z"] {
        assert!(words.contains(symbol), "{symbol} is not in {words:?}");
    }
}

/// `DRW-033`: with room around each arrow, its name covers no state, no name and no arrow.
#[test]
fn drw033_names_of_arrows_keep_clear() {
    let places = [("a", 0.0, 0.0), ("b", 3.0, 0.0), ("c", 1.5, 3.0)];
    let states = places.map(|(n, x, y)| State::new(n, n.to_uppercase()).at(x, y));
    let ways = [
        Transition::new("a", "b", "go"),
        Transition::new("b", "a", "back"),
        Transition::new("b", "c", "down"),
        Transition::new("c", "a", "up"),
        Transition::new("c", "c", "stay"),
    ];
    let drawing = drawn(&Automaton::new(states.to_vec(), &ways).unwrap());
    let names: Vec<_> = texts(&drawing);
    pen::assert_apart(&names);
    for symbol in ["go", "back", "down", "up", "stay"] {
        let rect = pen::text(&drawing, symbol);
        for (name, ..) in places {
            let state = area(&drawing, name);
            let corner = pen::away(
                pen::middle(state),
                &pen::closed(&[
                    [rect[0], rect[1]],
                    [pen::right(rect), rect[1]],
                    [pen::right(rect), pen::bottom(rect)],
                    [rect[0], pen::bottom(rect)],
                ]),
            );
            assert!(corner > state[2] / 2.0 - 0.5, "{symbol} lies on {name}");
        }
        for way in pen::arrows(&drawing) {
            assert!(!pen::enters(&way, rect), "an arrow runs through {symbol}");
        }
    }
}

/// Reading `x` leads from a to a and to b, from b to c.
fn nondeterministic() -> Automaton {
    let states = vec![
        State::new("a", "A").start().at(0.0, 0.0),
        State::new("b", "B").at(2.0, 0.0),
        State::new("c", "C").accepting().at(4.0, 0.0),
    ];
    let ways = [
        Transition::new("a", "a", "x"),
        Transition::new("a", "b", "x"),
        Transition::new("b", "c", "x"),
    ];
    Automaton::new(states, &ways).unwrap()
}

fn active(automaton: &Automaton) -> Vec<String> {
    let mut all: Vec<_> = automaton
        .active()
        .map(|s| s.id().as_str().to_owned())
        .collect();
    all.sort();
    all
}

/// `DRW-034`: the run takes all ways from all active states.
#[test]
fn drw034_a_symbol_takes_every_transition_from_all_active_states() {
    let mut run = nondeterministic();
    assert_eq!((active(&run), run.accepts()), (vec!["a".to_owned()], false));
    assert!(run.step("x"));
    assert_eq!(active(&run), ["a", "b"]);
    assert!(!run.accepts());
    assert!(run.step("x"));
    assert_eq!(active(&run), ["a", "b", "c"]);
    assert!(run.accepts());
    assert!(!run.step("unknown"), "no transition reads it");
    run.restart();
    assert_eq!((active(&run), run.accepts()), (vec!["a".to_owned()], false));
}

/// `DRW-034`, DJ1.1: the active states look different from the others, and so do the ways taken.
#[test]
fn drw034_the_drawing_shows_active_states_and_the_ways_taken() {
    let mut run = nondeterministic();
    let look = |drawing: &Drawing, name: &str| pen::look(drawing, area(drawing, name));
    let before = drawn(&run);
    run.step("x");
    let drawing = drawn(&run);
    assert_ne!(look(&before, "b"), look(&drawing, "b"), "b became active");
    assert_eq!(look(&before, "c"), look(&drawing, "c"), "c did not");
    let toward = |name: &str| {
        let goal = pen::middle(area(&drawing, name));
        let radius = area(&drawing, name)[2] / 2.0;
        let lines = pen::strokes(&drawing).into_iter();
        let found = lines.filter(|(points, stroke)| {
            matches!(stroke.tips[1], Tip::Arrow)
                && (pen::distance(points[points.len() - 1], goal) - radius).abs() < 4.0
        });
        found.map(|(_, s)| *s).next().expect("an arrow")
    };
    let (taken, rest) = (toward("b"), toward("c"));
    assert_ne!(
        format!("{:?} {:?}", taken.tone, taken.weight),
        format!("{:?} {:?}", rest.tone, rest.weight)
    );
}

/// A key that two processes need: `take1` needs it and the idle process, `give1` returns both.
fn key_for_two(keys: u32) -> PetriNet {
    let places = vec![
        NetPlace::new("idle1", "Idle").tokens(1).at(0.0, 0.0),
        NetPlace::new("busy1", "Busy").at(4.0, 0.0),
        NetPlace::new("key", "Key").tokens(keys).at(2.0, 2.0),
        NetPlace::new("idle2", "Idle").tokens(1).at(0.0, 4.0),
        NetPlace::new("busy2", "Busy").at(4.0, 4.0),
    ];
    let gates = vec![
        NetTransition::new("take1", "Take").at(2.0, 0.0),
        NetTransition::new("give1", "Give").at(6.0, 1.0),
        NetTransition::new("take2", "Take").at(2.0, 4.0),
        NetTransition::new("give2", "Give").at(6.0, 3.0),
    ];
    let arcs: Vec<_> = ["1", "2"]
        .iter()
        .flat_map(|n| {
            let name = |what: &str| format!("{what}{n}");
            [
                NetArc::new(name("idle"), name("take")),
                NetArc::new("key", name("take")),
                NetArc::new(name("take"), name("busy")),
                NetArc::new(name("busy"), name("give")),
                NetArc::new(name("give"), name("idle")),
                NetArc::new(name("give"), "key"),
            ]
        })
        .collect();
    PetriNet::new(places, gates, &arcs).unwrap()
}

fn small_net(place: NetPlace, arcs: &[NetArc]) -> Result<PetriNet, ModelError> {
    PetriNet::new(
        vec![place, NetPlace::new("q", "Q")],
        vec![NetTransition::new("t", "T"), NetTransition::new("u", "U")],
        arcs,
    )
}

/// `DRW-040`: the kinds of faults. The contract names no code for an arc between two places, for an arc
/// without tokens or for too many tokens, so each of the codes of `interfaces.toml` is fine there.
#[test]
fn drw040_wrong_nets_are_refused_with_a_code() {
    let place = || NetPlace::new("p", "P");
    let twice = small_net(NetPlace::new("q", "P"), &[]);
    assert_eq!(code(twice), "duplicate_id");
    let shared = small_net(NetPlace::new("t", "P"), &[]);
    assert_eq!(code(shared), "duplicate_id");
    let lost = small_net(place(), &[NetArc::new("p", "x")]);
    assert_eq!(code(lost), "unknown_id");
    let known = ["duplicate_id", "unknown_id", "non_finite", "invalid_domain"];
    for (from, to) in [("p", "q"), ("t", "u")] {
        let wrong = small_net(place(), &[NetArc::new(from, to)]);
        assert!(known.contains(&code(wrong)), "{from} to {to}");
    }
    let none = small_net(place(), &[NetArc::new("p", "t").tokens(0)]);
    assert!(known.contains(&code(none)));
    assert!(small_net(place().tokens(2).room(2), &[]).is_ok());
    let over = small_net(place().tokens(3).room(2), &[]);
    assert!(known.contains(&code(over)));
}

/// `DRW-040`: 500 places and transitions and 5,000 arcs. Whether the 500 count places and transitions
/// together is open in the contract, so the test uses 250 of each and 501 of one.
#[test]
fn drw040_the_limits_of_nets_are_refused() {
    assert_eq!((MOST_PLACES, MOST_ARCS), (500, 5_000));
    let places = |count: usize| {
        (0..count)
            .map(|n| NetPlace::new(format!("p{n}"), "P"))
            .collect::<Vec<_>>()
    };
    let gates = |count: usize| {
        (0..count)
            .map(|n| NetTransition::new(format!("t{n}"), "T"))
            .collect::<Vec<_>>()
    };
    let arcs = |count: usize| {
        let arc = |n: usize| NetArc::new(format!("p{}", n % 250), format!("t{}", n / 250));
        (0..count).map(arc).collect::<Vec<_>>()
    };
    let largest = PetriNet::new(places(250), gates(250), &arcs(5_000)).unwrap();
    pen::assert_whole(&drawn(&largest), 500);
    let many = PetriNet::new(places(250), gates(250), &arcs(5_001));
    assert_eq!(code(many), "limit_exceeded");
    let many = PetriNet::new(places(501), gates(1), &[]);
    assert_eq!(code(many), "limit_exceeded");
    let many = PetriNet::new(places(1), gates(501), &[]);
    assert_eq!(code(many), "limit_exceeded");
}

fn tokens(net: &PetriNet, places: &[&str]) -> Vec<u32> {
    let all = places.iter().map(|p| net.tokens(&id(p)));
    all.map(|n| n.expect("a place")).collect()
}

/// `DRW-041`: one key, so only one of two processes gets it.
#[test]
fn drw041_a_transition_fires_only_with_enough_tokens() {
    let all = ["idle1", "busy1", "key", "idle2", "busy2"];
    let mut net = key_for_two(1);
    let can: Vec<_> = net.enabled().map(|t| t.as_str().to_owned()).collect();
    assert_eq!(can, ["take1", "take2"]);
    assert!(net.fire(&id("take1")));
    assert_eq!(tokens(&net, &all), [0, 1, 0, 1, 0]);
    assert!(!net.fire(&id("take2")), "the key is gone");
    assert!(!net.fire(&id("nobody")));
    assert_eq!(tokens(&net, &all), [0, 1, 0, 1, 0]);
    assert!(net.fire(&id("give1")));
    assert_eq!(tokens(&net, &all), [1, 0, 1, 1, 0]);
    net.fire(&id("take2"));
    net.restart();
    assert_eq!(tokens(&net, &all), [1, 0, 1, 1, 0]);
}

/// `DRW-041`: an arc for three tokens needs three; two are not enough and stay.
#[test]
fn drw041_an_arc_takes_and_gives_its_number_of_tokens() {
    let arcs = [
        NetArc::new("p", "t").tokens(3),
        NetArc::new("t", "q").tokens(2),
    ];
    let mut short = small_net(NetPlace::new("p", "P").tokens(2), &arcs).unwrap();
    assert!(!short.fire(&id("t")));
    assert_eq!(tokens(&short, &["p", "q"]), [2, 0]);
    let mut enough = small_net(NetPlace::new("p", "P").tokens(4), &arcs).unwrap();
    assert!(enough.fire(&id("t")));
    assert_eq!(tokens(&enough, &["p", "q"]), [1, 2]);
}

/// `DRW-041`: a token behind a blocking arc stops the transition; without one it fires and the place
/// stays empty. A place without room stops it too.
#[test]
fn drw041_blocking_arcs_and_missing_room_stop_a_transition() {
    let net = |blocker: u32, held: u32| {
        let places = vec![
            NetPlace::new("from", "From").tokens(1),
            NetPlace::new("no", "No").tokens(blocker),
            NetPlace::new("to", "To").tokens(held).room(1),
        ];
        let arcs = [
            NetArc::new("from", "t"),
            NetArc::new("no", "t").blocks(),
            NetArc::new("t", "to"),
        ];
        PetriNet::new(places, vec![NetTransition::new("t", "T")], &arcs).unwrap()
    };
    let all = ["from", "no", "to"];
    for (blocker, held, fires) in [(0, 0, true), (1, 0, false), (0, 1, false)] {
        let mut net = net(blocker, held);
        assert_eq!(net.enabled().count() == 1, fires);
        assert_eq!(net.fire(&id("t")), fires);
        let after = if fires {
            vec![0, 0, 1]
        } else {
            vec![1, blocker, held]
        };
        assert_eq!(tokens(&net, &all), after);
    }
}

/// `DRW-042`: dots are full shapes that are smaller than half of the place.
#[test]
fn drw042_up_to_nine_tokens_are_dots_and_more_a_number() {
    for count in 0..=11_u32 {
        let places = vec![NetPlace::new("p", "P").tokens(count).at(0.0, 0.0)];
        let gate = vec![NetTransition::new("t", "T").at(3.0, 0.0)];
        let drawing = drawn(&PetriNet::new(places, gate, &[]).unwrap());
        let place = area(&drawing, "p");
        let dots = pen::shapes(&drawing).into_iter().filter(|(points, paint)| {
            let rect = pen::bounds(points);
            paint.fill.is_some() && pen::encloses(place, rect) && rect[2] < place[2] / 2.0
        });
        let dots = dots.count();
        let number = texts(&drawing)
            .iter()
            .any(|(words, rect)| *words == count.to_string() && pen::overlap(*rect, place));
        if count <= 9 {
            assert_eq!((dots, number), (count as usize, false), "{count} tokens");
        } else {
            assert_eq!((dots, number), (0, true), "{count} tokens");
        }
    }
}

/// `DRW-042`: a transition that can fire is filled: its fill is not that of one that cannot.
#[test]
fn drw042_a_transition_that_can_fire_is_filled() {
    let mut net = key_for_two(1);
    let fill = |net: &PetriNet, name: &str| {
        let drawing = drawn(net);
        let at = pen::middle(area(&drawing, name));
        let shapes = pen::shapes(&drawing).into_iter();
        let fills = shapes.filter(|(points, _)| pen::inside(at, points));
        fills
            .filter_map(|(_, paint)| paint.fill.map(|fill| format!("{fill:?}")))
            .collect::<Vec<_>>()
    };
    let can = fill(&net, "take1");
    assert!(!can.is_empty(), "nothing fills it");
    assert_ne!(can, fill(&net, "give1"));
    net.fire(&id("take1"));
    assert_ne!(fill(&net, "take1"), can);
    assert_eq!(fill(&net, "give1"), can);
}

/// DJ1: the application reads a symbol and shows the new picture; after the last one the word is
/// accepted.
#[test]
fn drw034_journey_1_a_word_is_read() {
    let mut run = ends_in_ab();
    let mut rt = window::open(run.clone(), (900.0, 600.0));
    let looks = |run: &Automaton| {
        let drawing = drawn(run);
        ["q0", "q2"].map(|name| pen::look(&drawing, area(&drawing, name)))
    };
    let before = looks(&run);
    for symbol in ["a", "a", "b"] {
        assert!(run.step(symbol));
        rt.state.state.set_picture(run.clone());
        support::settle(&mut rt);
    }
    assert!(run.accepts());
    assert_eq!(active(&run), ["q2"]);
    let after = looks(&run);
    assert!(
        before[0] != after[0] && before[1] != after[1],
        "the active state does not show"
    );
    assert!(whole(&rt, &["q0", "q1", "q2"]));
}

/// DJ2: without a mouse: walk through the net, hear each part, and fire with Enter.
#[test]
fn drw041_journey_2_a_net_is_used_with_the_keyboard() {
    let mut net = key_for_two(1);
    let drawing = drawn(&net);
    let names: Vec<_> = drawing
        .parts()
        .iter()
        .map(|p| p.id.as_str().to_owned())
        .collect();
    for name in ["idle1", "busy1", "key", "take1", "give1", "take2", "give2"] {
        assert!(names.iter().any(|n| n == name), "{name} is no part");
        assert!(!said(part(&drawing, name)).trim().is_empty());
    }
    let mut rt = window::open(net.clone(), (1200.0, 900.0));
    window::assert_all_reached(&mut rt, &names);
    rt.state.state.select(Some(&id("take1")));
    support::settle(&mut rt);
    assert!(window::line_below(&rt).contains("Take"));
    rt.state.events.clear();
    support::press(&mut rt, Key::Enter);
    let opened = rt
        .state
        .events
        .iter()
        .any(|e| window::was_opened(e, "take1"));
    assert!(opened && net.fire(&id("take1")));
    rt.state.state.set_picture(net.clone());
    support::settle(&mut rt);
    assert_eq!(window::selected(&rt).as_deref(), Some("take1"));
}

/// DJ3: a small automaton shows as a whole in a window of 390 points.
#[test]
fn drw021_journey_3_a_small_automaton_fits_on_a_phone() {
    let rt = window::open(ends_in_ab(), (390.0, 700.0));
    assert!(whole(&rt, &["q0", "q1", "q2"]));
}
