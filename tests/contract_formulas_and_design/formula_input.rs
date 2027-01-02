//! `formula-input@v1`: the draft and the input.

use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::math::{Formula, MathErrorKind, MathStyle};
use rune_kit_extended::rune::{Cx, El, Key, Mods, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::math::{FormulaDraft, FormulaInput, FormulaInputEvent, math_words};
use rune_kit_extended::view::messages::{MathInputMessages, MathMessages};

use crate::common::{Ink, keyed, named, press_named, select_all, window};
use crate::support::{
    click, focused, has, press, press_with, rect, settle, tab_to, tap, type_text,
};

const FIELD: &str = "f/tex";
const WIDE: (f32, f32) = (800.0, 700.0);

struct Page {
    kit: Kit,
    draft: FormulaDraft,
    events: Vec<FormulaInputEvent>,
    handled: bool,
    disabled: bool,
}

fn page(s: &Page, _: &mut Cx<Page>) -> El {
    let mut input = FormulaInput::new("f", "Formula", &s.draft).disabled(s.disabled);
    if s.handled {
        input = input.on_event(
            |s: &mut Page| &mut s.draft,
            |s: &mut Page, event, _| s.events.push(event),
        );
    }
    let below = rune_kit_extended::rune::el()
        .key("below")
        .role("button")
        .label("Below")
        .focusable(true)
        .size(60.0, 20.0);
    col()
        .w_full()
        .h_full()
        .child(input.build(&s.kit))
        .child(below)
}

fn open_with(kit: Kit, tex: &str, size: (f32, f32)) -> Runtime<Page> {
    let mut draft = FormulaDraft::new(MathStyle::Display);
    draft.open(tex).unwrap();
    let state = Page {
        kit,
        draft,
        events: Vec::new(),
        handled: true,
        disabled: false,
    };
    window(state, page, size)
}

fn open(tex: &str) -> Runtime<Page> {
    open_with(Kit::neutral(false), tex, WIDE)
}

/// Puts the focus into the field and the caret at its end.
fn enter(rt: &mut Runtime<Page>) {
    click(rt, FIELD);
    press(rt, Key::End);
}

/// The text without spaces, where a contract leaves them open.
fn tight(rt: &Runtime<Page>) -> String {
    rt.state.draft.tex().replace([' ', '\n'], "")
}

fn words() -> MathInputMessages {
    MathInputMessages::default()
}

/// How a sign of a button is called: as the formula is read out (overview, "Decisions and alternatives").
fn called(tex: &str) -> String {
    let formula = Formula::parse(tex, MathStyle::Text).unwrap();
    math_words(&formula, &Kit::neutral(false))
}

fn last(rt: &Runtime<Page>) -> String {
    format!("{:?}", rt.state.events.last())
}

/// `FOI-001`, FJ1.1: each change is read, reported and shown.
#[test]
fn foi001_typing_reads_reports_and_shows_the_formula() {
    let mut rt = open("");
    enter(&mut rt);
    type_text(&mut rt, r"\frac{1}{2}");
    assert_eq!(rt.state.draft.tex(), r"\frac{1}{2}");
    let changed = rt.state.events.iter();
    let changed = changed.filter(|e| matches!(e, FormulaInputEvent::Changed));
    assert_eq!(changed.count(), 11, "one report for each letter");
    let formula = rt.state.draft.formula().expect("the formula").clone();
    assert_eq!(formula.tex(), r"\frac{1}{2}");
    let said = math_words(&formula, &rt.state.kit);
    assert!(has(&mut rt, &said), "the preview does not show {said}");
}

/// `FOI-001`: Enter submits, Shift+Enter begins a line, Escape cancels.
#[test]
fn foi001_enter_submits_shift_enter_begins_a_line_and_escape_cancels() {
    let mut rt = open("x");
    enter(&mut rt);
    press(&mut rt, Key::Enter);
    assert!(last(&rt).contains("Submitted"), "{}", last(&rt));
    assert_eq!(rt.state.draft.tex(), "x");
    let shift = Mods {
        shift: true,
        ..Mods::default()
    };
    press_with(&mut rt, Key::Enter, shift);
    assert!(last(&rt).contains("Changed"), "{}", last(&rt));
    assert_eq!(rt.state.draft.tex(), "x\n");
    press(&mut rt, Key::Escape);
    assert!(last(&rt).contains("Cancelled"), "{}", last(&rt));
}

/// `FOI-002`, FJ1.1: an empty text is no mistake, and the preview says that the formula appears there.
#[test]
fn foi002_an_empty_text_is_no_mistake() {
    let mut rt = open("");
    assert!(rt.state.draft.is_empty());
    assert!(rt.state.draft.mistake().is_none() && rt.state.draft.formula().is_none());
    assert!(has(&mut rt, &words().empty));
    enter(&mut rt);
    type_text(&mut rt, "x");
    assert!(!rt.state.draft.is_empty() && !has(&mut rt, &words().empty));
    press(&mut rt, Key::Backspace);
    assert!(rt.state.draft.mistake().is_none());
    assert!(has(&mut rt, &words().empty));
}

/// How wide the ink of the preview is; nothing else of the preview is inked when the formula can be read.
fn inked(tex: &str) -> f32 {
    let mut rt = open(tex);
    let [left, top, width, height] = rect(&rt, "f/preview");
    let ink = Ink::of(&mut rt);
    let inside = ink.within([left + 2.0, top + 2.0, width - 4.0, height - 4.0]);
    let edges = inside.unwrap_or_else(|| panic!("the preview of {tex} is empty"));
    edges[2] - edges[0]
}

/// `FOI-003`: an empty group shows a box, one before an index stays empty, and no box comes into the text.
#[test]
fn foi003_empty_groups_show_a_box() {
    let plain = inked("x");
    for tex in ["x^{}", "x_{}"] {
        assert!(inked(tex) > plain + 2.0, "{tex} shows no box");
        assert_eq!(open(tex).state.draft.tex(), tex);
    }
    // The two lines of a fraction stand above and below its bar.
    let mut rt = open(r"\frac{}{}");
    let [left, top, width, height] = rect(&rt, "f/preview");
    let ink = Ink::of(&mut rt);
    let inside = ink.within([left + 2.0, top + 2.0, width - 4.0, height - 4.0]);
    let edges = inside.expect("an empty fraction shows nothing");
    assert!(
        edges[3] - edges[1] > 8.0,
        "no boxes in a fraction: {edges:?}"
    );
    assert!(inked(r"\sqrt{}") > inked(r"\sqrt{\,}"), "no box in a root");
    let (empty, bare) = (inked("{}^{14}C"), inked("^{14}C"));
    assert!((empty - bare).abs() <= 1.0, "{empty} and {bare}");
}

fn is_colored(color: [u8; 3]) -> bool {
    let most = color.iter().max().unwrap();
    let least = color.iter().min().unwrap();
    most - least > 50
}

/// The left and right edge of what is colored in the field that has no focus.
fn marked(tex: &str) -> Option<[f32; 2]> {
    let mut rt = open(tex);
    let [left, top, width, height] = rect(&rt, FIELD);
    let ink = Ink::of(&mut rt);
    let inside = |x: usize, y: usize| {
        let (x, y) = (x as f32 / 2.0, y as f32 / 2.0);
        x > left + 2.0 && x < left + width - 2.0 && y > top + 2.0 && y < top + height - 2.0
    };
    let found = ink.edges(|x, y| inside(x, y) && is_colored(ink.at(x, y)));
    found.map(|e| [e[0] - left, e[2] - left])
}

/// `FOI-010`, FJ2.1: the place of a mistake is marked in the text, the last character for one at the end.
#[test]
fn foi010_the_place_of_a_mistake_is_marked_in_the_text() {
    assert_eq!(marked("aaaaaaaa + b"), None, "a right text has no mark");
    let early = marked(r"\foobar + aaaaaaaa").expect("no mark");
    let late = marked(r"aaaaaaaa + \foobar").expect("no mark");
    assert!(
        late[0] > early[0] + 20.0,
        "the mark does not follow the mistake: {early:?}, {late:?}"
    );
    // The mark of a text that goes on is one letter wide, at the end of the text.
    let end = marked(r"aaaaaaaa + \sqrt{2").expect("no mark");
    assert!(end[0] > late[0], "{end:?} is not at the end");
    assert!(end[1] - end[0] < (late[1] - late[0]) / 2.0, "{end:?}");
}

/// `FOI-010`, FJ2.1: words say what is wrong, and there is no formula.
#[test]
fn foi010_words_say_what_is_wrong_and_no_formula_is_given() {
    let mut rt = open("x");
    enter(&mut rt);
    type_text(&mut rt, r" + \foobar");
    let mistake = rt.state.draft.mistake().expect("a mistake").clone();
    assert_eq!(mistake.kind(), MathErrorKind::UnknownCommand);
    assert!(rt.state.draft.formula().is_none());
    let says = MathMessages::default().fault(&mistake);
    assert!(says.contains("foobar"), "{says}");
    let all = crate::support::nodes(&mut rt);
    assert!(
        all.iter()
            .any(|n| n["name"].as_str().is_some_and(|n| n.contains(&says))),
        "{says} is not said"
    );
    assert!(rt.find("f/mistake").is_some());
}

/// `FOI-011`, FJ2.1: the last formula stays in a quieter color, and nothing moves.
#[test]
fn foi011_the_last_formula_stays_quieter_and_nothing_moves() {
    let mut rt = open(r"\frac{a+b}{c+d}");
    enter(&mut rt);
    let places =
        |rt: &Runtime<Page>| ["f/tex", "f/preview", "f/groups", "f/signs"].map(|k| rect(rt, k));
    let before = places(&rt);
    let ink = Ink::of(&mut rt);
    let [left, top, width, height] = before[1];
    let area = [left + 2.0, top + 2.0, width - 4.0, height - 4.0];
    let shown = ink.within(area).expect("the formula");
    let good = ink.darkest(shown);

    type_text(&mut rt, "}");
    assert!(rt.state.draft.mistake().is_some());
    assert_eq!(before, places(&rt), "a mistake moves the input");
    let ink = Ink::of(&mut rt);
    let quiet = ink.darkest(shown);
    assert!(quiet > 90, "the last formula is gone");
    assert!(quiet + 30 < good, "{quiet} is as strong as {good}");

    press(&mut rt, Key::Backspace);
    assert!(rt.state.draft.mistake().is_none());
    assert_eq!(before, places(&rt));
}

/// `FOI-020`, `FOI-041`, FJ1.2: a structure takes the selection in, the caret goes to the first empty group, and one
/// step of undo takes it back.
#[test]
fn foi020_a_structure_takes_the_selection_in() {
    let mut rt = open("x");
    enter(&mut rt);
    select_all(&mut rt);
    press_named(&mut rt, "f/signs", &words().fraction);
    assert_eq!(tight(&rt), r"\frac{x}{}");
    assert_eq!(focused(&rt), FIELD, "the focus is not in the field");
    type_text(&mut rt, "2");
    assert_eq!(tight(&rt), r"\frac{x}{2}");

    let mut rt = open("x");
    enter(&mut rt);
    select_all(&mut rt);
    press_named(&mut rt, "f/signs", &words().fraction);
    let undo = Mods {
        cmd: true,
        ..Mods::default()
    };
    press_with(&mut rt, Key::Command('z'), undo);
    assert_eq!(rt.state.draft.tex(), "x", "one step of undo");
}

/// `FOI-020`: a sign takes the place of the selection, and the caret stands behind it.
#[test]
fn foi020_a_sign_replaces_the_selection() {
    let mut rt = open("x");
    enter(&mut rt);
    press_named(&mut rt, "f/groups", &words().greek);
    click(&mut rt, FIELD);
    select_all(&mut rt);
    press_named(&mut rt, "f/signs", &called(r"\alpha"));
    assert_eq!(tight(&rt), r"\alpha");
    type_text(&mut rt, "+1");
    assert_eq!(tight(&rt), r"\alpha+1");
}

/// `FOI-021`: a caret within a command counts as behind it, and a letter behind a command gets a space.
#[test]
fn foi021_commands_stay_whole() {
    let mut rt = open(r"\alpha");
    enter(&mut rt);
    press_named(&mut rt, "f/groups", &words().greek);
    click(&mut rt, FIELD);
    press(&mut rt, Key::Home);
    for _ in 0..3 {
        press(&mut rt, Key::Right);
    }
    press_named(&mut rt, "f/signs", &called(r"\beta"));
    assert_eq!(tight(&rt), r"\alpha\beta");

    let mut rt = open("x");
    enter(&mut rt);
    press_named(&mut rt, "f/groups", &words().greek);
    click(&mut rt, FIELD);
    press(&mut rt, Key::Home);
    press_named(&mut rt, "f/signs", &called(r"\alpha"));
    assert_eq!(rt.state.draft.tex(), r"\alpha x");
}

/// `FOI-021`: a selection that holds only a part of a group is not replaced.
#[test]
fn foi021_half_a_group_is_not_replaced() {
    let mut rt = open(r"\frac{1}{2}");
    enter(&mut rt);
    press_named(&mut rt, "f/groups", &words().greek);
    click(&mut rt, FIELD);
    press(&mut rt, Key::Home);
    // Behind `\frac{`, then over `1}{`.
    for _ in 0..6 {
        press(&mut rt, Key::Right);
    }
    let shift = Mods {
        shift: true,
        ..Mods::default()
    };
    for _ in 0..3 {
        press_with(&mut rt, Key::Right, shift);
    }
    press_named(&mut rt, "f/signs", &called(r"\alpha"));
    let kept = rt.state.draft.tex().replace(r"\alpha", "").replace(' ', "");
    assert_eq!(kept, r"\frac{1}{2}");
    assert!(
        rt.state.draft.mistake().is_none(),
        "{:?}",
        rt.state.draft.tex()
    );
}

/// `FOI-021`: a structure behind `^` or `_` stands in a group.
#[test]
fn foi021_a_structure_behind_an_index_sign_stands_in_a_group() {
    for sign in ["^", "_"] {
        let mut rt = open(&format!("x{sign}"));
        enter(&mut rt);
        press_named(&mut rt, "f/signs", &words().fraction);
        assert_eq!(tight(&rt), format!(r"x{sign}{{\frac{{}}{{}}}}"));
    }
}

/// `FOI-021`, `FOI-030`, quality "0 texts stop the application": signs go into broken texts too.
#[test]
fn foi021_broken_texts_take_signs() {
    for tex in [r"\", r"}{", r"\frac{", "^", "ä\\", r"\text{€", "{{{{"] {
        for steps in 0..tex.chars().count() {
            let mut rt = open(tex);
            enter(&mut rt);
            for _ in 0..steps {
                press(&mut rt, Key::Left);
            }
            press_named(&mut rt, "f/signs", &words().root);
            let after = rt.state.draft.tex();
            assert!(after.contains(r"\sqrt"), "{tex}: {after}");
            let gone = after.replacen(r"\sqrt", "", 1);
            for letter in tex.chars() {
                assert!(gone.contains(letter), "{tex} lost {letter}: {after}");
            }
        }
    }
}

fn signs(rt: &Runtime<Page>) -> Vec<String> {
    let all = rt.elements().into_iter().filter(|e| e.role == "button");
    all.filter_map(|e| e.key)
        .filter(|k| k.starts_with("f/signs/"))
        .collect()
}

/// `FOI-022`: four groups, one at a time.
#[test]
fn foi022_the_toolbar_offers_four_groups_one_at_a_time() {
    let w = words();
    let groups = [
        (
            &w.structures,
            vec![w.fraction.clone(), w.root.clone(), w.matrix.clone()],
        ),
        (
            &w.greek,
            vec![called(r"\alpha"), called(r"\pi"), called(r"\Omega")],
        ),
        (
            &w.operators,
            vec![called(r"\times"), called(r"\leq"), called(r"\neq")],
        ),
        (
            &w.arrows,
            vec![called(r"\to"), called(r"\forall"), called(r"\exists")],
        ),
    ];
    let mut rt = open("");
    for (group, offered) in &groups {
        press_named(&mut rt, "f/groups", group);
        for name in offered {
            assert!(
                named(&rt, "f/signs", name).is_some(),
                "{group} does not offer {name}"
            );
        }
        for (_, others) in groups.iter().filter(|(g, _)| g != group) {
            for name in others {
                assert!(
                    named(&rt, "f/signs", name).is_none(),
                    "{name} shows beside {group}"
                );
            }
        }
    }
}

/// `FOI-020`, `FOI-022`, `FOI-040`: every button has a name of its own and writes something that can be read.
#[test]
fn foi022_every_button_has_a_name_and_writes_a_formula() {
    let w = words();
    let mut rt = open("");
    for group in [&w.structures, &w.greek, &w.operators, &w.arrows] {
        press_named(&mut rt, "f/groups", group);
        let keys = signs(&rt);
        assert!(keys.len() >= 4, "{group} has {} signs", keys.len());
        let mut names = Vec::new();
        for key in keys {
            let name = keyed(&rt, &key).accessible_name.unwrap_or_default();
            assert!(!name.trim().is_empty(), "{key} has no name");
            assert!(!names.contains(&name), "{name} twice in {group}");
            names.push(name);
            rt.state.draft.open("").unwrap();
            settle(&mut rt);
            click(&mut rt, &key);
            assert!(!rt.state.draft.tex().is_empty(), "{key} writes nothing");
            assert!(
                rt.state.draft.mistake().is_none(),
                "{key} writes {}",
                rt.state.draft.tex()
            );
        }
    }
}

/// `FOI-023`: Tab goes to the next empty group and Shift+Tab to the one before.
#[test]
fn foi023_tab_goes_through_the_empty_groups() {
    let mut rt = open("");
    enter(&mut rt);
    press_named(&mut rt, "f/signs", &words().fraction);
    press(&mut rt, Key::Tab);
    type_text(&mut rt, "2");
    assert_eq!(tight(&rt), r"\frac{}{2}");
    let shift = Mods {
        shift: true,
        ..Mods::default()
    };
    press_with(&mut rt, Key::Tab, shift);
    type_text(&mut rt, "1");
    assert_eq!(tight(&rt), r"\frac{1}{2}");
    assert_eq!(focused(&rt), FIELD);
    press(&mut rt, Key::Tab);
    assert_ne!(focused(&rt), FIELD, "nobody is caught in the field");
}

/// `FOI-023`, FJ1.3: a matrix is filled with Tab, and the same key leaves the field.
#[test]
fn foi023_a_matrix_is_filled_with_tab() {
    let mut rt = open("");
    enter(&mut rt);
    press_named(&mut rt, "f/signs", &words().matrix);
    let mut filled = 0;
    while focused(&rt) == FIELD && filled < 20 {
        type_text(&mut rt, "7");
        filled += 1;
        press(&mut rt, Key::Tab);
    }
    assert_ne!(focused(&rt), FIELD);
    // A matrix has at least two rows and two columns.
    assert!(
        filled >= 4,
        "only {filled} places: {}",
        rt.state.draft.tex()
    );
    assert_eq!(rt.state.draft.tex().matches('7').count(), filled);
    assert!(rt.state.draft.mistake().is_none() && !tight(&rt).contains("{}"));
}

/// `FOI-030`: 4,000 bytes open, 4,001 are refused and change nothing.
#[test]
fn foi030_a_text_above_the_limit_is_refused() {
    let mut draft = FormulaDraft::new(MathStyle::Text);
    let fits = format!("x{}", " ".repeat(3999));
    draft.open(&fits).unwrap();
    assert_eq!(draft.tex(), fits);
    let refused = draft.open(&format!("y{}", " ".repeat(4000))).unwrap_err();
    assert!(matches!(refused, ModelError::LimitExceeded { .. }));
    assert_eq!(refused.code(), "limit_exceeded");
    assert_eq!(draft.tex(), fits, "a refusal changes nothing");
    assert!(draft.formula().is_some());
    assert_eq!(draft.style(), MathStyle::Text);
    draft.set_style(MathStyle::Display);
    assert_eq!(draft.formula().unwrap().style(), MathStyle::Display);
}

/// `FOI-030`: typing above the limit does nothing.
#[test]
fn foi030_typing_above_the_limit_does_nothing() {
    let fits = format!("x{}", " ".repeat(3999));
    let mut rt = open(&fits);
    click(&mut rt, FIELD);
    press(&mut rt, Key::Home);
    type_text(&mut rt, "y");
    assert_eq!(rt.state.draft.tex(), fits);
}

/// `FOI-031`: without a handler, or if the host says so, nothing is taken and there is no toolbar.
#[test]
fn foi031_without_a_handler_nothing_is_taken() {
    for (handled, disabled) in [(false, false), (true, true)] {
        let mut draft = FormulaDraft::new(MathStyle::Display);
        draft.open("x^2").unwrap();
        let state = Page {
            kit: Kit::neutral(false),
            draft,
            events: Vec::new(),
            handled,
            disabled,
        };
        let mut rt = window(state, page, WIDE);
        assert!(rt.find("f/signs").is_none() && rt.find("f/groups").is_none());
        if let Some((x, y)) = rt.find(FIELD) {
            rt.pointer_move(x, y);
            rt.pointer_down(x, y);
            rt.pointer_up(x, y);
            settle(&mut rt);
        }
        type_text(&mut rt, "y");
        press(&mut rt, Key::Enter);
        assert_eq!(rt.state.draft.tex(), "x^2");
        assert!(rt.state.events.is_empty());
    }
}

/// `FOI-040`, `FOI-041`, FJ3.1: a root with keys alone; the signs are one stop of Tab.
#[test]
fn foi040_a_root_with_keys_alone() {
    let mut rt = open("");
    tab_to(&mut rt, FIELD);
    let mut stops = Vec::new();
    for _ in 0..12 {
        press(&mut rt, Key::Tab);
        stops.push(focused(&rt));
    }
    let around = stops.iter().position(|k| k == FIELD);
    let round = &stops[..around.unwrap_or(stops.len())];
    let toolbar = round
        .iter()
        .filter(|k| k.starts_with("f/signs") || k.starts_with("f/groups"));
    assert_eq!(toolbar.count(), 1, "{stops:?}");

    for _ in 0..12 {
        press(&mut rt, Key::Tab);
        let at = focused(&rt);
        if at.starts_with("f/signs") || at.starts_with("f/groups") {
            break;
        }
    }
    let root = words().root;
    let name = |rt: &Runtime<Page>| keyed(rt, &focused(rt)).accessible_name;
    for _ in 0..40 {
        if name(&rt).as_deref() == Some(&root) {
            break;
        }
        press(&mut rt, Key::Right);
    }
    assert_eq!(
        name(&rt).as_deref(),
        Some(root.as_str()),
        "arrows do not reach it"
    );
    press(&mut rt, Key::Enter);
    assert_eq!(focused(&rt), FIELD, "a group is to be filled");
    type_text(&mut rt, "2");
    assert_eq!(tight(&rt), r"\sqrt{2}");
}

/// `FOI-040`, FJ3.2: at 360 points with a finger every button is at least 44 points wide and high and within the window.
#[test]
fn foi040_every_button_is_reached_with_a_finger() {
    let kit = Kit::neutral(false).with_touch_controls(true);
    let mut rt = open_with(kit, "", (360.0, 1000.0));
    let w = words();
    for group in [&w.structures, &w.greek, &w.operators, &w.arrows] {
        press_named(&mut rt, "f/groups", group);
        for e in rt.elements() {
            let key = e.key.clone().unwrap_or_default();
            let button = e.focusable || e.role == "button";
            if !button || !(key.starts_with("f/signs/") || key.starts_with("f/groups/")) {
                continue;
            }
            let [left, _, width, height] = e.rect;
            assert!(width >= 43.9 && height >= 43.9, "{key}: {:?}", e.rect);
            assert!(left >= 0.0 && left + width <= 360.0, "{key}: {:?}", e.rect);
            assert_eq!(e.visible, e.rect, "{key} is cut off");
        }
    }
    press_named(&mut rt, "f/groups", &w.structures);
    let key = named(&rt, "f/signs", &w.root).expect("the root");
    let at = rect(&rt, &key);
    tap(&mut rt, at, 1.0);
    assert_eq!(tight(&rt), r"\sqrt{}");
}

/// `FOI-042`: the texts come from `MathInputMessages`.
#[test]
fn foi042_texts_come_from_the_messages() {
    let german = MathInputMessages::german();
    assert_ne!(german.fraction, words().fraction);
    let kit = Kit::neutral(false).with_ext(german.clone());
    let mut rt = open_with(kit, "", WIDE);
    assert!(has(&mut rt, &german.empty));
    for group in [
        &german.structures,
        &german.greek,
        &german.operators,
        &german.arrows,
    ] {
        assert!(named(&rt, "f/groups", group).is_some(), "{group}");
    }
    assert!(named(&rt, "f/signs", &german.fraction).is_some());
}

/// `FOI-060`: the debug output of the draft holds no part of the formula.
#[test]
fn foi060_the_debug_output_holds_no_formula() {
    let mut draft = FormulaDraft::new(MathStyle::Display);
    for tex in ["Geheim", r"Geheim^{77", r"\Geheim"] {
        draft.open(tex).unwrap();
        let debug = format!("{draft:?}");
        assert!(
            !debug.contains("Geheim") && !debug.contains("77"),
            "{debug}"
        );
    }
}

/// `FOI-010`: the place of a mistake has a line below it, so that it is not marked by color alone.
#[test]
fn foi010_the_place_of_a_mistake_is_underlined() {
    let field = |tex: &str| {
        let mut rt = open(tex);
        let [left, top, width, height] = rect(&rt, FIELD);
        let inner = [left + 2.0, top + 2.0, width - 4.0, height - 4.0];
        (Ink::of(&mut rt), inner)
    };
    // No letter of this text reaches below the line on which it stands.
    let (ink, inner) = field("aaaaaaaa + b");
    let base = ink.within(inner).expect("no text")[3];
    let (ink, [left, top, width, height]) = field(r"\foobar + aaaaaaaa");
    let inside = |x: usize, y: usize| {
        let (x, y) = (x as f32 / 2.0, y as f32 / 2.0);
        x > left && x < left + width && y > top && y < top + height
    };
    let colored = |x: usize, y: usize| inside(x, y) && is_colored(ink.at(x, y));
    let mark = ink.edges(colored).expect("no mark");
    let columns = (0..ink.width).filter(|x| {
        let low = (0..ink.height).filter(|y| *y as f32 / 2.0 > base + 0.5);
        low.into_iter().any(|y| colored(*x, y))
    });
    let under = columns.count() as f32 / 2.0;
    assert!(
        under > (mark[2] - mark[0]) / 3.0,
        "{under} points of a line below {mark:?}"
    );
}

/// `FOI-030`: the limit of a text that is opened counts bytes, not letters.
#[test]
fn foi030_the_limit_counts_bytes() {
    let text = |letters: usize| format!("x\\text{{{}}}", "ä".repeat(letters));
    assert_eq!(text(1996).len(), 4000);
    let mut draft = FormulaDraft::new(MathStyle::Text);
    draft.open(&text(1996)).unwrap();
    assert_eq!(draft.tex(), text(1996));
    let refused = draft.open(&text(1997)).unwrap_err();
    assert_eq!(refused.code(), "limit_exceeded");
}
