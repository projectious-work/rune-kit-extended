//! `diagram-view@v3`: drawings of Mermaid text, and zoom and pan, which both views share.

use rune_kit_extended::model::base::Loadable;
use rune_kit_extended::rune::{MagnifyEvent, Runtime};
use rune_kit_extended::view::graph::{DiagramLimits, DiagramProblem, DiagramState, DiagramView};
use rune_kit_extended::view::messages::Messages;

use crate::support::{nodes, press, settle};
use crate::tools::*;

const WIDTH: u32 = 1000;
const HEIGHT: u32 = 700;
/// One step of the zoom is a factor of the square root of 2.
const STEP: f32 = std::f32::consts::SQRT_2;

struct Desk {
    diagram: DiagramState,
    data: Loadable<()>,
    dark: bool,
}

fn view(s: &Desk, _: &mut Cx<Desk>) -> El {
    DiagramView::new("Plan", |s: &Desk| &s.diagram, |s: &mut Desk| &mut s.diagram)
        .data(s.data.clone())
        .build(s, &kit_in(s.dark))
}

fn desk(source: &str, size: (f32, f32)) -> Runtime<Desk> {
    let mut diagram = DiagramState::new("plan");
    diagram
        .set_source(source, &DiagramLimits::default())
        .unwrap();
    start(
        Desk {
            diagram,
            data: Loadable::Ready(()),
            dark: false,
        },
        view,
        size,
    )
}

fn window(source: &str) -> Runtime<Desk> {
    desk(source, (WIDTH as f32, HEIGHT as f32))
}

fn shot(rt: &mut Runtime<Desk>) -> Vec<[u8; 3]> {
    picture(rt, WIDTH, HEIGHT)
}

/// A flowchart in one row, from left to right.
fn row(boxes: usize) -> String {
    let links = (1..boxes).map(|at| format!("  n{}[Box {}] --> n{at}[Box {at}]\n", at - 1, at - 1));
    format!("flowchart LR\n{}", links.collect::<String>())
}

/// A flowchart with many boxes side by side and one below another.
fn grid() -> String {
    let links = (0..8).flat_map(|row| {
        (0..6).map(move |at| format!("  a{row}x{at}[Part {row} {at}] --> a{row}x{}\n", at + 1))
    });
    format!("flowchart LR\n{}", links.collect::<String>())
}

/// The inner part of the pane, without its edge.
fn inner(rt: &Runtime<Desk>) -> [f32; 4] {
    let [x, y, width, height] = pane(rt).visible;
    [x + 3.0, y + 3.0, width - 6.0, height - 6.0]
}

fn button(rt: &mut Runtime<Desk>, name: &str) {
    press_named(rt, "button", name);
}

/// Left, top, right and bottom of what is drawn in the middle band of the pane, where no button is.
fn ink(rt: &mut Runtime<Desk>) -> [u32; 4] {
    let (area, size) = (inner(rt), rt.state.diagram.scale());
    assert!(size > 0.0);
    let all = shot(rt);
    let mut counts = std::collections::HashMap::new();
    let band = || {
        let rows = (area[1] + area[3] * 0.25) as u32..(area[1] + area[3] * 0.75) as u32;
        rows.flat_map(|y| (area[0] as u32..(area[0] + area[2]) as u32).map(move |x| (x, y)))
    };
    let color = |x: u32, y: u32| all[(y * WIDTH + x) as usize];
    for (x, y) in band() {
        *counts.entry(color(x, y)).or_insert(0_usize) += 1;
    }
    let ground = *counts.iter().max_by_key(|(_, count)| **count).unwrap().0;
    let drawn =
        |(x, y): &(u32, u32)| (0..3).any(|part| color(*x, *y)[part].abs_diff(ground[part]) > 16);
    band()
        .filter(drawn)
        .fold([WIDTH, HEIGHT, 0, 0], |b, (x, y)| {
            [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)]
        })
}

/// `DGM-001`, `DGM-005`, J1.2: buttons zoom out and in, fit and show the actual size, and the scale is
/// shown.
#[test]
fn dgm001_buttons_zoom_and_fit() {
    let words = Messages::default();
    let mut rt = window(&row(3));
    button(&mut rt, &words.diagram_natural);
    assert!(close(rt.state.diagram.scale(), 1.0, 0.000_1));
    assert!(says(&mut rt, "100"), "the scale is shown");
    button(&mut rt, &words.diagram_zoom_in);
    assert!(close(rt.state.diagram.scale(), STEP, 0.001));
    assert!(says(&mut rt, "141"), "the scale is shown");
    button(&mut rt, &words.diagram_zoom_out);
    button(&mut rt, &words.diagram_zoom_out);
    assert!(close(rt.state.diagram.scale(), 1.0 / STEP, 0.001));
    button(&mut rt, &words.diagram_fit);
    let fit = rt.state.diagram.scale();
    button(&mut rt, &words.diagram_zoom_in);
    button(&mut rt, &words.diagram_fit);
    assert!(close(rt.state.diagram.scale(), fit, 0.000_1));
}

/// `DGM-002`: the keys of the pane zoom, fit and show the actual size, between 0.05 and 8.
#[test]
fn dgm002_keys_zoom_and_fit() {
    let mut rt = window(&grid());
    enter_pane(&mut rt);
    press(&mut rt, letter("1"));
    assert!(close(rt.state.diagram.scale(), 1.0, 0.000_1));
    press(&mut rt, letter("+"));
    assert!(close(rt.state.diagram.scale(), STEP, 0.001));
    press(&mut rt, letter("-"));
    assert!(close(rt.state.diagram.scale(), 1.0, 0.001));
    for (key, most) in [("+", 8.0), ("-", 0.05)] {
        for _ in 0..20 {
            tap_key(&mut rt, letter(key));
        }
        settle(&mut rt);
        assert!(
            close(rt.state.diagram.scale(), most, 0.001),
            "{}",
            rt.state.diagram.scale()
        );
    }
    press(&mut rt, letter("0"));
    let fit = rt.state.diagram.scale();
    button(&mut rt, &Messages::default().diagram_fit);
    assert!(close(rt.state.diagram.scale(), fit, 0.000_1));
}

/// `DGM-002`: arrow keys pan, and the opposite one goes back.
#[test]
fn dgm002_arrows_pan() {
    let mut rt = window(&grid());
    enter_pane(&mut rt);
    press(&mut rt, letter("0"));
    for _ in 0..4 {
        press(&mut rt, letter("+"));
    }
    let scale = rt.state.diagram.scale();
    let area = inner(&rt);
    let first = shot(&mut rt);
    for (there, back) in [(Key::Right, Key::Left), (Key::Down, Key::Up)] {
        press(&mut rt, there);
        let second = shot(&mut rt);
        assert!(differs(&first, &second, WIDTH, area) > 200);
        press(&mut rt, back);
        let third = shot(&mut rt);
        assert!(differs(&first, &third, WIDTH, area) < 50);
    }
    assert!(close(rt.state.diagram.scale(), scale, 0.000_1));
}

/// `DGM-003`, J1.2: a drag takes the drawing along, a double click fits, and Ctrl with the wheel and
/// a pinch zoom.
#[test]
fn dgm003_the_pointer_pans_and_zooms() {
    let mut rt = window(&grid());
    enter_pane(&mut rt);
    press(&mut rt, letter("0"));
    let fit = rt.state.diagram.scale();
    for _ in 0..3 {
        press(&mut rt, letter("+"));
    }
    let area = inner(&rt);
    let centre = middle(area);
    let (first, scale) = (shot(&mut rt), rt.state.diagram.scale());
    drag(&mut rt, centre, (centre.0 - 60.0, centre.1 + 40.0));
    rt.pointer_move(centre.0, centre.1);
    settle(&mut rt);
    let second = shot(&mut rt);
    let (x, y) = shift(&first, &second, WIDTH, area, (-60, 40));
    assert!(
        (x + 60).abs() <= 6 && (y - 40).abs() <= 6,
        "the drawing went by {x}, {y}"
    );
    assert!(close(rt.state.diagram.scale(), scale, 0.000_1));
    for wheel in [true, false] {
        let before = rt.state.diagram.scale();
        rt.magnify_event(MagnifyEvent::new(0.2).at(centre.0, centre.1).wheel(wheel));
        settle(&mut rt);
        let larger = rt.state.diagram.scale();
        assert!(larger > before * 1.02, "{before} {larger}");
        rt.magnify_event(MagnifyEvent::new(-0.3).at(centre.0, centre.1).wheel(wheel));
        settle(&mut rt);
        assert!(rt.state.diagram.scale() < larger * 0.98);
    }
    double_at(&mut rt, centre);
    assert!(close(rt.state.diagram.scale(), fit, 0.001));
}

/// `DGM-004`, J1.3: a drawing of the same size keeps the zoom and the place; one of another size gets
/// a first look.
#[test]
fn dgm004_a_new_text_of_the_same_size_keeps_the_view() {
    // Two labels change their places, so that the drawing keeps its width and height.
    let (one, two) = (
        "flowchart TD\n  a[Alpha] --> b[Gamma]\n",
        "flowchart TD\n  a[Gamma] --> b[Alpha]\n",
    );
    let mut rt = window(one);
    enter_pane(&mut rt);
    for _ in 0..2 {
        press(&mut rt, letter("+"));
    }
    press(&mut rt, Key::Down);
    let (scale, before) = (rt.state.diagram.scale(), ink(&mut rt));
    rt.state
        .diagram
        .set_source(two, &DiagramLimits::default())
        .unwrap();
    settle(&mut rt);
    assert!(close(rt.state.diagram.scale(), scale, 0.000_1));
    let after = ink(&mut rt);
    assert!(
        (0..4).all(|side| before[side].abs_diff(after[side]) <= 2),
        "{before:?} {after:?}"
    );
    let long = row(30);
    rt.state
        .diagram
        .set_source(long.clone(), &DiagramLimits::default())
        .unwrap();
    settle(&mut rt);
    let fresh = window(&long);
    assert!(close(
        rt.state.diagram.scale(),
        fresh.state.diagram.scale(),
        0.001
    ));
}

/// `DGM-006`, J5.1: a small drawing shows whole; a wide one starts at 0.85, or at 1 on a phone, with
/// its beginning in view.
#[test]
fn dgm006_the_first_look_can_be_read() {
    let mut rt = window(&row(3));
    assert!(rt.state.diagram.scale() >= 0.85);
    let (area, drawn) = (inner(&rt), ink(&mut rt));
    assert!(drawn[0] as f32 > area[0] + 1.0 && (drawn[2] as f32) < area[0] + area[2] - 2.0);
    let mut rt = window(&row(40));
    assert!(
        close(rt.state.diagram.scale(), 0.85, 0.001),
        "{}",
        rt.state.diagram.scale()
    );
    let (area, drawn) = (inner(&rt), ink(&mut rt));
    // The first box begins within the pane, and the row goes on beyond the right edge.
    assert!(drawn[0] as f32 > area[0] + 1.0, "{drawn:?}");
    assert!((drawn[0] as f32) < area[0] + area[2] / 4.0, "{drawn:?}");
    assert!(drawn[2] as f32 >= area[0] + area[2] - 30.0, "{drawn:?}");
    let centre = (drawn[1] + drawn[3]) as f32 / 2.0;
    assert!(
        close(centre, middle(area).1, 12.0),
        "the middle across: {centre} in {area:?}"
    );
    let phone = desk(&row(40), (390.0, 844.0));
    assert!(close(phone.state.diagram.scale(), 1.0, 0.001));
}

/// `DGM-006`, J5.2: the user pans on from the first look without a jump.
#[test]
fn dgm006_the_first_pan_does_not_jump() {
    let mut rt = window(&row(40));
    let area = inner(&rt);
    let centre = middle(area);
    rt.pointer_move(centre.0, centre.1);
    settle(&mut rt);
    let first = shot(&mut rt);
    drag(&mut rt, centre, (centre.0 - 80.0, centre.1));
    rt.pointer_move(centre.0, centre.1);
    settle(&mut rt);
    let second = shot(&mut rt);
    let (x, y) = shift(&first, &second, WIDTH, area, (-80, 0));
    assert!(
        (x + 80).abs() <= 6 && y.abs() <= 1,
        "the drawing went by {x}, {y}"
    );
    assert!(close(rt.state.diagram.scale(), 0.85, 0.001));
}

/// `DGM-006`, J5.3: the first look follows the size of the pane until the user does something; after a
/// fit all of the drawing shows, however small, also in another window.
#[test]
fn dgm006_a_fit_stays_a_fit() {
    let mut rt = window(&row(40));
    rt.set_viewport((390.0, 844.0), 1.0);
    settle(&mut rt);
    assert!(
        close(rt.state.diagram.scale(), 1.0, 0.001),
        "the first look of a phone"
    );
    enter_pane(&mut rt);
    press(&mut rt, letter("0"));
    let small = rt.state.diagram.scale();
    assert!(small < 0.5, "{small}");
    rt.set_viewport((WIDTH as f32, HEIGHT as f32), 1.0);
    settle(&mut rt);
    let large = rt.state.diagram.scale();
    assert!(large > small && large < 0.85, "{small} {large}");
    let (area, drawn) = (inner(&rt), ink(&mut rt));
    assert!(drawn[0] as f32 >= area[0] && (drawn[2] as f32) < area[0] + area[2] - 1.0);
    press(&mut rt, letter("1"));
    rt.set_viewport((800.0, 700.0), 1.0);
    settle(&mut rt);
    assert!(
        close(rt.state.diagram.scale(), 1.0, 0.001),
        "the view is the user's"
    );
}

/// `DGM-010`, J1.1: the text is drawn in the colors of the kit: dark signs on a light ground, or light
/// ones on a dark ground.
#[test]
fn dgm010_the_drawing_has_the_colors_of_the_kit() {
    let mut rt = window(&row(3));
    let area = inner(&rt);
    let light = shot(&mut rt);
    let drawn = ink(&mut rt);
    assert!(drawn[2] > drawn[0] + 100, "something is drawn: {drawn:?}");
    rt.state.dark = true;
    settle(&mut rt);
    let dark = shot(&mut rt);
    let within = |all: &[[u8; 3]]| -> (u32, u32, u64) {
        let mut sum = 0_u64;
        let (mut least, mut most) = (255, 0);
        for y in drawn[1]..=drawn[3] {
            for x in drawn[0]..=drawn[2] {
                let green = all[(y * WIDTH + x) as usize][1];
                sum += u64::from(green);
                least = least.min(u32::from(green));
                most = most.max(u32::from(green));
            }
        }
        (
            least,
            most,
            sum / u64::from((drawn[2] - drawn[0] + 1) * (drawn[3] - drawn[1] + 1)),
        )
    };
    let (light, dark) = (within(&light), within(&dark));
    assert!(
        light.2 > 150 && dark.2 < 105,
        "{light:?} {dark:?} in {area:?}"
    );
    assert!(
        light.1 - light.0 > 100 && dark.1 - dark.0 > 100,
        "readable: {light:?} {dark:?}"
    );
}

/// `DGM-011`, J2.2: 262,144 bytes are taken, one more is refused, and what was there stays.
#[test]
fn dgm011_the_length_of_the_text_is_limited() {
    let limits = DiagramLimits::default();
    assert_eq!(limits.diagram_bytes, 262_144);
    let start = "flowchart LR\n  a[One] --> b[Two]\n";
    let filled = |size: usize| {
        let mut text = start.to_owned();
        while text.len() + 50 <= size {
            text.push_str("%% a line that is a comment and nothing else now\n");
        }
        text.extend(std::iter::repeat_n(' ', size - text.len()));
        text
    };
    let mut state = DiagramState::new("plan");
    assert_eq!(
        limit(state.set_source(filled(262_145), &limits)),
        "diagram_bytes"
    );
    assert_eq!(state.source(), "");
    assert_eq!(
        limit(state.set_source(filled(262_144), &limits)),
        "accepted"
    );
    let less = DiagramLimits {
        diagram_bytes: start.len(),
    };
    assert_eq!(
        limit(state.set_source(format!("{start} "), &less)),
        "diagram_bytes"
    );
    assert_eq!(state.source().len(), 262_144, "what was there stays");
    assert_eq!(limit(state.set_source(start, &less)), "accepted");
}

/// `DGM-011`, J2.2: a line that costs far more than its length is refused with `paragraph_effort`; a
/// line of 5,000 characters is not, whatever its script.
#[test]
fn dgm011_a_costly_line_is_refused() {
    let limits = DiagramLimits::default();
    let mut rt = window("flowchart LR\n  a[One] --> b[Two]\n");
    let before = rt.state.diagram.source().to_owned();
    // By the rule of `document-viewer@v4` the marks of a text may weigh 6,000 in all. This one of
    // Tibetan weighs 46, so that 4,000 on one letter weigh 184,000.
    let costly = format!("flowchart LR\n  a[\u{0f40}{}]\n", "\u{0f77}".repeat(4_000));
    assert_eq!(
        limit(rt.state.diagram.set_source(costly, &limits)),
        "paragraph_effort"
    );
    assert_eq!(rt.state.diagram.source(), before);
    for words in ["word ", "漢", "سلام ", "नमस्ते ", "สวัสดี ", "བཀྲ་ཤིས་", "привет "]
    {
        let line: String = words.chars().cycle().take(4_990).collect();
        let text = format!("flowchart LR\n  a[{line}]\n");
        let longest = text.lines().map(|line| line.chars().count()).max().unwrap();
        assert!(longest <= 5_000);
        let mut state = DiagramState::new("plan");
        assert_eq!(
            limit(state.set_source(text, &limits)),
            "accepted",
            "{words}"
        );
    }
}

/// `DGM-012`, J2.1: what cannot be drawn says why and shows its text unchanged.
#[test]
fn dgm012_a_text_that_cannot_be_drawn_is_shown() {
    let words = Messages::default();
    let nested = (0..9)
        .map(|at| format!("subgraph s{at}\n"))
        .collect::<String>()
        + "  a[Core]\n"
        + &"end\n".repeat(9);
    let single = (0..401)
        .map(|at| format!("  n{at}[Item]\n"))
        .collect::<String>();
    for (source, problem, message) in [
        (
            "kanban\n  Todo <now>\n".to_owned(),
            DiagramProblem::Unsupported,
            &words.diagram_unsupported,
        ),
        (
            format!("flowchart LR\n{single}"),
            DiagramProblem::TooManyItems,
            &words.diagram_too_many,
        ),
        (
            format!("flowchart LR\n{nested}"),
            DiagramProblem::TooDeep,
            &words.diagram_too_deep,
        ),
        (
            "flowchart LR\n  ]]]\n".to_owned(),
            DiagramProblem::Nothing,
            &words.diagram_nothing,
        ),
    ] {
        let mut rt = window(&source);
        assert!(rt.state.diagram.problem() == Some(problem), "{source:.40}");
        assert!(tells(&mut rt, message), "{message}");
        assert_eq!(rt.state.diagram.source(), source);
        for line in source.lines().take(2) {
            assert!(says(&mut rt, line.trim()), "the line {line}");
        }
    }
    let rt = window("flowchart LR\n  a --> b\n");
    assert!(rt.state.diagram.problem().is_none());
}

/// `DGM-012`: of a long text only the lines in view are built.
#[test]
fn dgm012_only_lines_in_view_are_built() {
    let source = format!("kanban\n{}", "  a line of the board\n".repeat(8_000));
    let mut rt = window(&source);
    assert!(says(&mut rt, "a line of the board"));
    let count = live(&rt).len();
    assert!(count < 1_000, "{count} elements");
}

/// `DGM-013`, J1.1: the drawing has the title or a name of the messages, and the description and the
/// text describe it.
#[test]
fn dgm013_the_drawing_has_a_name_and_a_description() {
    let source = "flowchart LR\n  a[Order] --> b[Invoice]\n";
    let mut rt = window(source);
    let label = Messages::default().diagram_label;
    let described = |rt: &mut Runtime<Desk>, name: &str, words: &[&str]| {
        nodes(rt).iter().any(|node| {
            let about = node["description"].as_str().unwrap_or("");
            node["name"] == name && words.iter().all(|one| about.contains(one))
        })
    };
    assert!(described(&mut rt, &label, &["a[Order]", "b[Invoice]"]));
    rt.state.diagram.set_title("From order to invoice");
    rt.state.diagram.set_description("Two steps of the sale");
    settle(&mut rt);
    let words = ["Two steps of the sale", "a[Order]", "b[Invoice]"];
    assert!(described(&mut rt, "From order to invoice", &words));
}

/// `DGM-014`: loading, failed and empty data show their presets.
#[test]
fn dgm014_other_states_have_presets() {
    let words = Messages::default();
    let mut rt = window(&row(3));
    for (data, role, name) in [
        (Loadable::Loading, "status", words.loading.clone()),
        (Loadable::Empty, "status", words.empty.clone()),
        (
            Loadable::Failed("No rights".into()),
            "alert",
            words.failed.clone(),
        ),
    ] {
        rt.state.data = data;
        settle(&mut rt);
        assert!(is_named(&rt, role, &name), "{name}");
    }
    assert!(says(&mut rt, "No rights"));
    let rt = window("");
    assert!(is_named(&rt, "status", &words.empty), "empty text");
}
