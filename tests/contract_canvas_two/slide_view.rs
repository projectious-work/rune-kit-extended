//! The presentation, the list of slides, the map and the list of contents, `CNV-324` to `CNV-339`.

use std::rc::Rc;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::canvas::{Canvas, Deck, DeckChange, Stop, Way};
use rune_kit_extended::rune::{Cx, El, Env, Key, Runtime, text};
use rune_kit_extended::rune_kit::{KitEnv, KitTheme};
use rune_kit_extended::view::canvas::{
    ContentsList, DrawPart, OverviewMap, OverviewState, Presentation, SlideList, SlidesEvent,
    SlidesState,
};
use rune_kit_extended::view::messages::CanvasSlidesMessages;

use crate::rig::{
    ALT, Picture, act, announced, close, controls, drag, drawing, fits, hold, id, middle, note,
    press_at, shape, spots, within,
};
use crate::slides::{four, order};
use crate::support::{focused, nodes, press, press_with, settle, swipe, tab_to, type_text};

const SIZE: (f32, f32) = (1_200.0, 800.0);

#[derive(Clone, Copy, PartialEq)]
enum Part {
    Slides,
    Map,
    Contents,
}

struct Host {
    canvas: Canvas,
    deck: Deck,
    slides: SlidesState,
    overview: OverviewState,
    visible: [f32; 4],
    centers: Vec<[f32; 2]>,
    events: Vec<SlidesEvent>,
    gone: Vec<Stop>,
    chosen: Option<Id>,
    part: Part,
}

fn draw() -> DrawPart<Host> {
    Rc::new(|_, _, _| text("picture"))
}

fn take(s: &mut Host, event: SlidesEvent) {
    if let SlidesEvent::Changed(change) = &event {
        s.deck.apply(&s.canvas, change.clone()).unwrap();
    }
    s.events.push(event);
}

fn view(s: &Host, cx: &mut Cx<Host>) -> El {
    let kit = KitTheme::neutral().kit(&KitEnv::of(cx));
    let slides = s.deck.slides(&s.canvas);
    match s.part {
        Part::Slides => {
            let list = SlideList::new(
                "list",
                &s.deck,
                slides.clone(),
                |s: &mut Host| &mut s.slides,
                draw(),
            )
            .on_event(|s, event, _| take(s, event))
            .build(&s.slides, &kit);
            let mut layer = Vec::new();
            let way = s.overview.way(&s.canvas, &s.deck);
            Presentation::new(
                "show",
                &s.deck,
                slides,
                way,
                |s: &mut Host| &mut s.slides,
                draw(),
            )
            .on_event(|s, event, _| take(s, event))
            .build(s, &s.slides, &kit, &mut layer);
            layer.into_iter().fold(list, El::child)
        }
        Part::Map => OverviewMap::new(
            "map",
            &s.canvas,
            s.visible,
            |s: &mut Host| &mut s.overview,
            |s, at, _| {
                s.centers.push(at);
                s.visible[0] = at[0] - s.visible[2] / 2.0;
                s.visible[1] = at[1] - s.visible[3] / 2.0;
            },
        )
        .size([400.0, 300.0])
        .build(&s.overview, &kit),
        Part::Contents => {
            let way = s.overview.way(&s.canvas, &s.deck);
            ContentsList::new(
                "contents",
                way,
                s.chosen.as_ref(),
                |s: &mut Host, stop, _| {
                    s.chosen = Some(stop.ids[0].clone());
                    s.gone.push(stop.clone());
                },
            )
            .build(&kit)
        }
    }
}

fn open(canvas: Canvas, deck: Deck, part: Part) -> Runtime<Host> {
    let host = Host {
        canvas,
        deck,
        slides: SlidesState::default(),
        overview: OverviewState::default(),
        visible: [0.0, 0.0, 400.0, 300.0],
        centers: Vec::new(),
        events: Vec::new(),
        gone: Vec::new(),
        chosen: None,
        part,
    };
    let mut rt = Runtime::new(host, view, SIZE, Env::new(false, 2.0));
    settle(&mut rt);
    rt
}

fn start(rt: &mut Runtime<Host>, from: Option<&str>) {
    let slides = rt.state.deck.slides(&rt.state.canvas);
    let from = from.map(id);
    rt.update(move |s, tx| assert!(s.slides.start(&slides, from.as_ref(), tx)));
    settle(rt);
}

fn shown(rt: &Runtime<Host>) -> String {
    let id = rt.state.slides.presents();
    id.map(ToString::to_string).unwrap_or_default()
}

fn words() -> CanvasSlidesMessages {
    CanvasSlidesMessages::default()
}

/// `CNV-324`: a presentation passes over a slide that is left out, unless it starts there.
#[test]
fn cnv324_a_presentation_passes_over_what_is_left_out() {
    let mut deck = Deck::new();
    deck.leave_out(id("b"), true);
    let mut rt = open(four(), deck, Part::Slides);
    start(&mut rt, None);
    assert_eq!(shown(&rt), "a");
    press(&mut rt, Key::Right);
    assert_eq!(shown(&rt), "c");
    press(&mut rt, Key::Left);
    assert_eq!(shown(&rt), "a");
    press(&mut rt, Key::Escape);
    start(&mut rt, Some("b"));
    assert_eq!(shown(&rt), "b");
}

/// `CNV-330`: the keys go through the slides, each is announced, and Escape gives the focus back.
#[test]
fn cnv330_the_keys_go_through_the_slides() {
    let mut rt = open(four(), Deck::new(), Part::Slides);
    press(&mut rt, Key::Tab);
    let before = focused(&rt);
    assert!(!before.is_empty());
    start(&mut rt, None);
    let heard = announced(&mut rt);
    assert!(heard.iter().any(|t| t.contains("First")), "{heard:?}");
    let space = Key::Text(" ".into());
    for (key, wanted, name) in [
        (Key::Right, "b", "Second"),
        (Key::Down, "c", "Third"),
        (Key::Left, "b", "Second"),
        (Key::Up, "a", "First"),
        (Key::PageDown, "b", "Second"),
        (space, "c", "Third"),
        (Key::Enter, "d", "Fourth"),
        (Key::PageUp, "c", "Third"),
        (Key::Backspace, "b", "Second"),
        (Key::Home, "a", "First"),
        (Key::End, "d", "Fourth"),
    ] {
        press(&mut rt, key.clone());
        assert_eq!(shown(&rt), wanted, "{key:?}");
        let heard = announced(&mut rt);
        assert!(heard.iter().any(|t| t.contains(name)), "{key:?}: {heard:?}");
    }
    press(&mut rt, Key::Escape);
    assert_eq!(shown(&rt), "");
    assert_eq!(focused(&rt), before);
    assert_eq!(rt.state.events.last(), Some(&SlidesEvent::Ended(id("d"))));
}

/// `CNV-331`: a press goes on, in the left third back; a swipe to the left goes on, to the right back.
#[test]
fn cnv331_presses_and_swipes_go_through_the_slides() {
    let mut rt = open(four(), Deck::new(), Part::Slides);
    start(&mut rt, None);
    // The left third of 1,200 points ends at 400.
    press_at(&mut rt, (700.0, 400.0));
    assert_eq!(shown(&rt), "b");
    press_at(&mut rt, (1_000.0, 400.0));
    assert_eq!(shown(&rt), "c");
    press_at(&mut rt, (300.0, 400.0));
    assert_eq!(shown(&rt), "b");
    swipe(&mut rt, (800.0, 400.0), (300.0, 400.0), 10.0);
    assert_eq!(shown(&rt), "c");
    swipe(&mut rt, (500.0, 400.0), (1_000.0, 400.0), 20.0);
    assert_eq!(shown(&rt), "b");
}

/// `CNV-332`: with the laser pointer a press draws a trail that fades, and the slide stays.
#[test]
fn cnv332_the_laser_pointer_draws_a_trail() {
    let mut rt = open(four(), Deck::new(), Part::Slides);
    start(&mut rt, None);
    act(&mut rt, &words().laser);
    let (from, to) = ((500.0, 300.0), (900.0, 300.0));
    rt.pointer_move(from.0, from.1);
    settle(&mut rt);
    // Halfway, far from where the pointer stands at the end.
    let halfway = [680.0, 280.0, 40.0, 40.0];
    let before = Picture::of(&mut rt, SIZE).part(halfway);
    rt.pointer_down(from.0, from.1);
    for step in 1..=8_u8 {
        rt.pointer_move(from.0 + 50.0 * f32::from(step), from.1);
        rt.frame(0.01);
    }
    let during = Picture::of(&mut rt, SIZE).part(halfway);
    assert!(during != before, "a trail shows");
    rt.pointer_up(to.0, to.1);
    // 31 pictures of a sixtieth are a little more than half a second.
    for _ in 0..31 {
        rt.frame(1.0 / 60.0);
    }
    let after = Picture::of(&mut rt, SIZE).part(halfway);
    assert!(after == before, "the trail is gone");
    press_at(&mut rt, (800.0, 400.0));
    assert_eq!(shown(&rt), "a");
}

/// `CNV-333`: the notes show with the slide, and a screen reader gets the texts in reading order.
#[test]
fn cnv333_notes_and_texts_of_a_slide() {
    let mut canvas = four();
    for element in [
        within(&note("n2", "Right words", [500.0, 100.0]), "a"),
        within(&note("n1", "Left words", [100.0, 100.0]), "a"),
    ] {
        canvas.add(element).unwrap();
    }
    let mut deck = Deck::new();
    deck.set_notes(id("a"), "Say hello").unwrap();
    let mut rt = open(canvas, deck, Part::Slides);
    start(&mut rt, None);
    let seen = |rt: &Runtime<Host>| {
        let all = rt.elements();
        all.iter()
            .any(|e| e.text.as_deref() == Some("Say hello") && e.role != "textbox")
    };
    if !seen(&rt) {
        act(&mut rt, &words().notes);
    }
    assert!(seen(&rt), "the notes show");
    let coming = words().coming;
    let next = |rt: &Runtime<Host>| {
        let all = rt.elements();
        let mut texts = all.iter().filter_map(|e| e.text.as_deref());
        texts.any(|t| fits(&coming, t) || t == coming)
    };
    assert!(next(&rt), "the next slide shows");
    let all = nodes(&mut rt);
    let texts: Vec<String> = all
        .iter()
        .map(|n| format!("{} {} {}", n["name"], n["value"], n["description"]))
        .collect();
    let texts = texts.join("\n");
    let place = |words: &str| {
        texts
            .find(words)
            .unwrap_or_else(|| panic!("{words} is missing"))
    };
    assert!(place("Left words") < place("Right words"));
}

fn rows(rt: &Runtime<Host>) -> Vec<[f32; 4]> {
    ["First", "Second", "Third", "Fourth"]
        .iter()
        .map(|name| spots(rt, name)[0])
        .collect()
}

/// `CNV-336`: arrow keys and a press choose a slide.
#[test]
fn cnv336_the_list_chooses_a_slide() {
    let mut rt = open(four(), Deck::new(), Part::Slides);
    let second = middle(rows(&rt)[1]);
    press_at(&mut rt, second);
    assert_eq!(rt.state.slides.chosen(), Some(&id("b")));
    press(&mut rt, Key::Down);
    assert_eq!(rt.state.slides.chosen(), Some(&id("c")));
    press(&mut rt, Key::Up);
    press(&mut rt, Key::Up);
    assert_eq!(rt.state.slides.chosen(), Some(&id("a")));
    let chose = |e: &SlidesEvent| matches!(e, SlidesEvent::Chosen(slide) if slide.id == id("c"));
    assert!(rt.state.events.iter().any(chose));
}

/// `CNV-336`: Alt with an arrow, the buttons and the mouse move a slide.
#[test]
fn cnv336_the_list_moves_a_slide() {
    let now = |rt: &Runtime<Host>| order(&rt.state.deck.slides(&rt.state.canvas)).concat();
    let mut rt = open(four(), Deck::new(), Part::Slides);
    let second = middle(rows(&rt)[1]);
    press_at(&mut rt, second);
    press_with(&mut rt, Key::Down, ALT);
    assert_eq!(now(&rt), "acbd");
    press_with(&mut rt, Key::Up, ALT);
    assert_eq!(now(&rt), "abcd");
    press_button(&mut rt, &words().move_down, "Second");
    assert_eq!(now(&rt), "acbd");
    press_button(&mut rt, &words().move_up, "Second");
    assert_eq!(now(&rt), "abcd");
    let all = rows(&rt);
    let (from, to) = (middle(all[0]), middle(all[2]));
    drag(&mut rt, from, (to.0, to.1 + 10.0));
    assert_ne!(now(&rt), "abcd");
    assert_eq!(now(&rt).replace('a', ""), "bcd");
}

/// Presses the button with this name, the one of this slide where each slide has its own.
fn press_button(rt: &mut Runtime<Host>, name: &str, slide: &str) {
    let all = controls(rt, name);
    let row = spots(rt, slide)[0];
    let nearest = all
        .iter()
        .filter(|c| !c.disabled)
        .min_by(|a, b| {
            let far = |c: &crate::rig::Control| (c.middle().1 - middle(row).1).abs();
            far(a).total_cmp(&far(b))
        })
        .unwrap_or_else(|| panic!("{name} for {slide}"));
    let at = nearest.middle();
    press_at(rt, at);
}

/// `CNV-337`: changed notes are reported as one change when the user leaves the field.
#[test]
fn cnv337_notes_are_one_change() {
    let mut rt = open(four(), Deck::new(), Part::Slides);
    let first = middle(rows(&rt)[0]);
    press_at(&mut rt, first);
    let all = rt.elements();
    let field = all
        .iter()
        .find(|e| e.role == "textbox")
        .expect("a field for notes");
    let key = field.key.clone().expect("a key");
    tab_to(&mut rt, &key);
    type_text(&mut rt, "Three words here");
    let changes = |rt: &Runtime<Host>| {
        let all = rt.state.events.iter();
        all.filter(|e| matches!(e, SlidesEvent::Changed(_)))
            .cloned()
            .collect::<Vec<_>>()
    };
    assert!(changes(&rt).is_empty());
    press(&mut rt, Key::Tab);
    let notes = DeckChange::Notes(id("a"), "Three words here".into());
    assert_eq!(changes(&rt), [SlidesEvent::Changed(notes)]);
    tab_to(&mut rt, &key);
    press(&mut rt, Key::Tab);
    assert_eq!(changes(&rt).len(), 1, "nothing was changed");
}

/// A drawing of 4,000 by 3,000 points, which a map of 400 by 300 shows at a tenth.
fn wide() -> Canvas {
    drawing([
        shape("a", "", [0.0, 0.0, 1_000.0, 600.0]),
        shape("b", "", [3_000.0, 2_400.0, 1_000.0, 600.0]),
    ])
}

fn map_rect(rt: &Runtime<Host>) -> [f32; 4] {
    let all = rt.elements();
    let found = all
        .iter()
        .find(|e| e.focusable)
        .expect("the map takes the keys");
    found.rect
}

/// `CNV-334`, `CNV-338`: a press brings its place to the middle, evenly in both directions.
#[test]
fn cnv334_cnv338_a_press_on_the_map_goes_there() {
    let mut rt = open(wide(), Deck::new(), Part::Map);
    let map = map_rect(&rt);
    let (x, y) = middle(map);
    press_at(&mut rt, (x + 30.0, y + 30.0));
    press_at(&mut rt, (x + 130.0, y + 90.0));
    let all = &rt.state.centers;
    let (first, last) = (all[0], *all.last().unwrap());
    // 100 points to the right and 60 down on the map, in the proportions of the drawing.
    let scale = (last[0] - first[0]) / 100.0;
    assert!(scale >= 10.0, "4,000 points fit into 400: {scale}");
    assert!(close((last[1] - first[1]) / 60.0, scale, scale * 0.05));
    press_at(&mut rt, (x, y));
    // The middle of the map is the middle of the drawing.
    let middle = *rt.state.centers.last().unwrap();
    assert!(
        close(middle[0], 2_000.0, 250.0) && close(middle[1], 1_500.0, 250.0),
        "{middle:?}"
    );
}

/// `CNV-338`: the frame on the map follows the pointer evenly, without a jump.
#[test]
fn cnv338_the_frame_on_the_map_is_dragged() {
    let mut rt = open(wide(), Deck::new(), Part::Map);
    let map = map_rect(&rt);
    let (x, y) = middle(map);
    // First find the scale and bring the visible part to the middle of the map.
    press_at(&mut rt, (x - 80.0, y));
    let left = rt.state.centers.last().unwrap()[0];
    press_at(&mut rt, (x, y));
    let from = *rt.state.centers.last().unwrap();
    let scale = (from[0] - left) / 80.0;
    // Not in the middle of the frame, which is 40 points wide on the map.
    hold(&mut rt, (x + 10.0, y + 5.0), (x + 70.0, y + 35.0));
    rt.pointer_up(x + 70.0, y + 35.0);
    settle(&mut rt);
    let to = *rt.state.centers.last().unwrap();
    assert!(
        close(to[0] - from[0], 60.0 * scale, 5.0 * scale),
        "{from:?} {to:?}"
    );
    assert!(
        close(to[1] - from[1], 30.0 * scale, 5.0 * scale),
        "{from:?} {to:?}"
    );
}

/// `CNV-338`: the arrow keys move the view by a quarter of it.
#[test]
fn cnv338_the_keys_move_the_view_by_a_quarter() {
    let mut rt = open(wide(), Deck::new(), Part::Map);
    rt.update(|s, _| s.visible = [1_000.0, 1_000.0, 400.0, 300.0]);
    settle(&mut rt);
    press(&mut rt, Key::Tab);
    // The middle is 1,200 and 1,150; a quarter is 100 and 75.
    for (key, wanted) in [
        (Key::Right, [1_300.0, 1_150.0]),
        (Key::Down, [1_300.0, 1_225.0]),
        (Key::Left, [1_200.0, 1_225.0]),
        (Key::Up, [1_200.0, 1_150.0]),
    ] {
        press(&mut rt, key);
        let at = *rt.state.centers.last().unwrap();
        assert!(
            close(at[0], wanted[0], 0.5) && close(at[1], wanted[1], 0.5),
            "{at:?}"
        );
    }
}

/// The map of this many large elements, two of which reach to the edges on the right and below, and of a
/// little smaller red one in the corner that is free otherwise, or without that one.
fn map_of(large: u16, smaller: bool) -> Vec<[u8; 3]> {
    let heap = (0..large - 2).map(|n| [f32::from(n % 50) * 4.0, f32::from(n / 50) * 4.0]);
    let all = heap.chain([[600.0, 250.0], [250.0, 500.0]]);
    let all = (0..).zip(all);
    let mut canvas =
        drawing(all.map(|(n, [x, y])| shape(&format!("s{n}"), "", [x, y, 100.0, 100.0])));
    if smaller {
        let mut own = shape("smaller", "", [605.0, 505.0, 90.0, 90.0]);
        own.look.fill = Some(crate::rig::named(
            rune_kit_extended::model::canvas::Hue::Red,
        ));
        canvas.add(own).unwrap();
    }
    let mut rt = open(canvas, Deck::new(), Part::Map);
    let map = map_rect(&rt);
    Picture::of(&mut rt, SIZE).part(map)
}

/// `CNV-335`: the map draws 2,000 elements and no more, and leaves out the smallest.
#[test]
fn cnv335_the_map_draws_the_2000_largest_elements() {
    assert!(
        map_of(1_999, true) != map_of(1_999, false),
        "the last of 2,000 shows"
    );
    assert!(
        map_of(2_000, true) == map_of(2_000, false),
        "the smallest of 2,001 does not, although it stands in front"
    );
}

fn long() -> Canvas {
    let notes = (0..1_000_u16).map(|n| {
        note(
            &format!("n{n}"),
            &format!("Note {n}"),
            [0.0, f32::from(n) * 300.0],
        )
    });
    drawing(notes)
}

/// `CNV-339`: the contents show the way, build what is near the view, and lead there.
#[test]
fn cnv339_the_contents_lead_to_each_element() {
    let mut rt = open(long(), Deck::new(), Part::Contents);
    assert_eq!(
        Way::of(&rt.state.canvas, &rt.state.deck).stops().len(),
        1_000
    );
    let built = |rt: &Runtime<Host>| {
        let all = rt.elements();
        all.iter()
            .filter(|e| e.text.as_deref().is_some_and(|t| t.contains("Note ")))
            .count()
    };
    // A row less than 8 points high is none, so 800 points show fewer than 100.
    let count = built(&rt);
    assert!((1..200).contains(&count), "{count}");
    let third = middle(spots(&rt, "Note 2")[0]);
    press_at(&mut rt, third);
    assert_eq!(rt.state.gone.last().unwrap().ids, [id("n2")]);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.gone.last().unwrap().ids, [id("n3")]);
    press(&mut rt, Key::End);
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.gone.last().unwrap().ids, [id("n999")]);
    assert!(built(&rt) < 200);
}
