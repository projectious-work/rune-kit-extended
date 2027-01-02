//! The pages of the gallery with a text beside a drawing: `diagram-texts@v1`, `figure-texts@v1`, `drag-parts@v1` and
//! `tikz-reader@v1`.

#[path = "../../examples/gallery/app.rs"]
mod app;

use rune_kit_extended::model::drawing::{
    Circuit, CommutativeDiagram, FeynmanDiagram, Figure, Logic, Mindmap, PetriNet, Picture, Sets,
    Tikz,
};
use rune_kit_extended::rune::{ClipboardContent, Env, Key, Mods, Runtime};
use serde_json::Value;

use crate::common::*;
use crate::support;
use crate::window::{Host, bounds, center, drag, open};

type Window = Runtime<app::Gallery>;

const SIZE: (f32, f32) = (1_400.0, 1_500.0);
const PHONE: (f32, f32) = (360.0, 780.0);

/// The address of each page and what the keys of its elements begin with.
const DIAGRAMS: [(&str, &str); 4] = [
    ("state-machines", "machines"),
    ("mind-maps", "mind-maps"),
    ("entities", "entities"),
    ("proofs", "proofs"),
];
const FIGURES: [(&str, &str); 4] = [
    ("circuits", "circuits"),
    ("geometry", "geometry"),
    ("feynman", "feynman"),
    ("quantum-circuits", "quantum"),
];

fn page(address: &str, size: (f32, f32)) -> Window {
    let mut rt = Runtime::new(app::Gallery::new(), app::view, size, Env::new(false, 1.0));
    rt.state.open_address(&format!("#{address}"));
    support::settle(&mut rt);
    rt
}

fn keys(rt: &Window) -> Vec<String> {
    rt.elements()
        .iter()
        .filter_map(|e| e.key.as_deref().map(str::to_owned))
        .collect()
}

/// The key of the editor on the page. `diagram-texts@v1` calls it `<page>/source`, `gallery-application@v7`
/// `<page>/text`, so it is found by the button that every editor has (`edit-beside@v1`).
fn editor_of(rt: &Window) -> Option<String> {
    keys(rt)
        .iter()
        .find_map(|key| key.strip_suffix("/undo").map(str::to_owned))
}

#[track_caller]
fn editor(rt: &Window) -> String {
    editor_of(rt).unwrap_or_else(|| panic!("no text beside the drawing in {:?}", keys(rt)))
}

/// What an element with this key and all that stands in it say.
fn said(rt: &mut Window, key: &str) -> String {
    let [x, y, w, h] = support::rect(rt, key);
    let inside = |node: &Value| {
        let bounds: Vec<f64> = match &node["bounds"] {
            Value::Array(all) => all.iter().filter_map(Value::as_f64).collect(),
            other => ["x", "y", "w", "h"]
                .iter()
                .filter_map(|side| other[side].as_f64())
                .collect(),
        };
        let [left, top, width, height] = bounds[..] else {
            return false;
        };
        let (x, y, w, h) = (f64::from(x), f64::from(y), f64::from(w), f64::from(h));
        let middle = (left + width / 2.0, top + height / 2.0);
        middle.0 >= x - 1.0
            && middle.0 <= x + w + 1.0
            && middle.1 >= y - 1.0
            && middle.1 <= y + h + 1.0
    };
    let all = support::nodes(rt);
    let own = all
        .iter()
        .filter(|n| n["key"].as_str() == Some(key) || inside(n));
    own.filter_map(|n| {
        n["name"]
            .as_str()
            .filter(|s| !s.is_empty())
            .or(n["value"].as_str())
    })
    .collect::<Vec<_>>()
    .join(" ")
}

fn text_of(rt: &mut Window) -> String {
    let key = format!("{}/text", editor(rt));
    let all = support::nodes(rt);
    let inputs = || all.iter().filter(|n| n["role"] == "multiline-text-input");
    let found = inputs()
        .find(|n| n["key"].as_str() == Some(&key))
        .or_else(|| inputs().next());
    let value = &found.unwrap_or_else(|| panic!("no text at {key}"))["value"];
    value.as_str().unwrap_or("").to_owned()
}

/// Puts another text in the place of the whole one, as a user does who pastes it.
fn paste(rt: &mut Window, text: &str) {
    let field = format!("{}/text", editor(rt));
    support::click(rt, &field);
    let command = Mods {
        cmd: true,
        ..Mods::default()
    };
    support::press_with(rt, Key::Command('a'), command);
    support::press_with(rt, Key::Command('v'), command);
    let asked = rt.take_paste_requests();
    assert!(
        !asked.is_empty(),
        "the field takes nothing from the clipboard"
    );
    rt.complete_paste(asked[0].id, Some(ClipboardContent::new(text)));
    support::settle(rt);
    assert_eq!(text_of(rt), text);
}

fn click_editor(rt: &mut Window, button: &str) {
    let key = format!("{}/{button}", editor(rt));
    support::click(rt, &key);
}

/// Runs a check on the page with each of its drawings.
fn each_drawing(address: &str, prefix: &str, mut check: impl FnMut(&mut Window, usize)) -> usize {
    let mut rt = page(address, SIZE);
    let picks = (0..40)
        .filter(|n| rt.find(&format!("{prefix}/pick/{n}")).is_some())
        .count();
    for pick in 0..picks.max(1) {
        if picks > 0 {
            support::click(&mut rt, &format!("{prefix}/pick/{pick}"));
        }
        check(&mut rt, pick);
    }
    picks.max(1)
}

fn buttons(rt: &Window, prefix: &str) -> Vec<String> {
    let begin = format!("{prefix}/do/");
    keys(rt)
        .into_iter()
        .filter(|key| key.starts_with(&begin))
        .collect()
}

/// What the parts of the drawing are for a screen reader.
fn parts<A: 'static>(rt: &mut Runtime<A>) -> Vec<String> {
    let all = support::nodes(rt);
    let parts = all
        .iter()
        .filter(|n| n["key"].as_str().is_some_and(|k| k.contains("/part/")));
    parts
        .map(|n| format!("{} {} {}", n["name"], n["value"], n["description"]))
        .collect()
}

/// The parts of the drawing with their names and how they stand to the first one. What stands out is a state of the
/// view and not part of this.
fn arrangement(rt: &mut Window) -> Vec<(String, [i32; 4])> {
    let all = support::nodes(rt);
    let parts: Vec<&Value> = all
        .iter()
        .filter(|n| n["key"].as_str().is_some_and(|k| k.contains("/part/")))
        .collect();
    let first = parts.first().map_or([0.0; 4], |n| bounds(n));
    parts
        .iter()
        .map(|n| {
            let [x, y, w, h] = bounds(n);
            let place = [x - first[0], y - first[1], w, h].map(|side| side.round() as i32);
            (format!("{} {}", n["key"], n["name"]), place)
        })
        .collect()
}

fn shows(rt: &mut Window, name: &str) -> bool {
    parts(rt).iter().any(|part| part.contains(name))
}

/// Another text of the same kind, in which something is called `Newcomer`.
fn grown(page: &str, text: &str) -> String {
    let end = text.trim_end();
    if page == "mind-maps" {
        return format!("{end}\n    Newcomer");
    }
    if text.contains("erDiagram") {
        return format!("{end}\nNewcomer ||--|| Newcomer2 : knows");
    }
    if let Some((before, rest)) = text.split_once('"')
        && let Some((_, after)) = rest.split_once('"')
    {
        return format!("{before}\"Newcomer\"{after}");
    }
    let line = text
        .lines()
        .find(|line| line.contains(" at "))
        .unwrap_or_else(|| panic!("no name in\n{text}"));
    text.replacen(line, &format!("{} \"Newcomer\"", line.trim_end()), 1)
}

/// Each drawing of a page has its text beside it, which can be changed and brought back.
fn assert_text_beside(address: &str, prefix: &str) {
    each_drawing(address, prefix, |rt, pick| {
        let first = text_of(rt);
        assert!(
            !first.trim().is_empty() && !parts(rt).is_empty(),
            "{address} {pick}"
        );
        assert!(!shows(rt, "Newcomer"));
        let other = grown(address, &first);
        paste(rt, &other);
        assert!(
            shows(rt, "Newcomer"),
            "{address} {pick}: {:?} for\n{other}",
            parts(rt)
        );
        click_editor(rt, "undo");
        assert_eq!(text_of(rt), first, "undo on {address} {pick}");
        assert!(!shows(rt, "Newcomer"));
        // Several changes, and one press back to the first text.
        paste(rt, &other);
        paste(rt, &format!("{}\n", other.replace("Newcomer", "Latecomer")));
        assert!(shows(rt, "Latecomer"), "{address} {pick}");
        click_editor(rt, "reset");
        assert_eq!(text_of(rt), first, "reset on {address} {pick}");
        assert!(!shows(rt, "Latecomer"));
    });
}

// --- diagram-texts@v1 ---

/// `DGT-080`, DJ1: each example of the four pages is drawn from the text beside it.
#[test]
fn dgt080_diagrams_are_drawn_from_their_texts() {
    for (address, prefix) in DIAGRAMS {
        assert_text_beside(address, prefix);
    }
}

/// `DGT-081`, DJ4: a button that changes the drawing changes the text, as one step of undo.
#[test]
fn dgt081_buttons_change_the_text() {
    let mut changes = 0;
    let mut downwards = 0;
    for (address, prefix) in DIAGRAMS {
        each_drawing(address, prefix, |rt, pick| {
            let first = text_of(rt);
            for button in buttons(rt, prefix) {
                if button.contains("/fire/") || rt.find(&button).is_none() {
                    continue;
                }
                let before = arrangement(rt);
                support::click(rt, &button);
                let after = text_of(rt);
                if after == first {
                    assert_eq!(
                        arrangement(rt),
                        before,
                        "{button} of {address} {pick} changes the drawing and not its text"
                    );
                } else {
                    changes += 1;
                    click_editor(rt, "undo");
                    assert_eq!(
                        text_of(rt),
                        first,
                        "one step of undo for {button} of {address} {pick}"
                    );
                }
            }
            let all = support::nodes(rt);
            if let Some(node) = all.iter().find(|n| n["name"] == "Show downwards") {
                let name = node["key"].as_str().unwrap_or("").to_owned();
                downwards += 1;
                support::click(rt, &name);
                let after = text_of(rt);
                let [_, new] = other_lines(&first, &after);
                let says = |line: &&str| line.contains("TB") || line.contains("down");
                assert!(new.iter().any(says), "{new:?} in\n{after}");
                click_editor(rt, "undo");
                assert_eq!(text_of(rt), first);
            }
        });
    }
    assert!(changes > 0 && downwards > 0, "{changes} {downwards}");
}

/// `DGT-082`, DJ3: a net is played without a change of the text, and begins anew with each new text.
#[test]
fn dgt082_playing_a_net_leaves_the_text() {
    let mut nets = 0;
    each_drawing("state-machines", "machines", |rt, pick| {
        let text = text_of(rt);
        let Ok(mut net) = PetriNet::parse(&text) else {
            return;
        };
        nets += 1;
        let begin = parts(rt);
        for _ in 0..3 {
            let Some(gate) = net.enabled().next().cloned() else {
                break;
            };
            support::click(rt, &format!("machines/do/fire/{}", gate.as_str()));
            assert!(net.fire(&gate));
            assert_eq!(text_of(rt), text, "{pick}");
            let mut same = open(Host::of(net.clone()), SIZE);
            assert_eq!(parts(rt), parts(&mut same), "{pick} after {gate:?}");
        }
        assert_ne!(parts(rt), begin, "{pick}: no token moved");
        // A place that nothing joins stands below the others, and the tokens are where they were at first.
        let more = format!("{}\nplace newcomer \"Newcomer\"", text.trim_end());
        paste(rt, &more);
        let mut same = open(Host::of(PetriNet::parse(&more).unwrap()), SIZE);
        assert_eq!(parts(rt), parts(&mut same), "{pick} begins anew");
    });
    assert!(nets > 0, "no net on the page");
}

/// DJ2, `DGT-001`, `DGT-010`, `DGT-060`: the list offers a statement, and until its name is complete the last proof stays.
#[test]
fn dgt010_a_proof_is_written_with_the_list() {
    let mut proofs = 0;
    each_drawing("proofs", "proofs", |rt, _| {
        if rune_kit_extended::model::drawing::Proof::parse(&text_of(rt)).is_err() {
            return;
        }
        proofs += 1;
        paste(rt, "rain \"It rains\"\nwet \"It is wet\" from rain");
        let before = parts(rt);
        assert!(before.iter().any(|p| p.contains("It rains")));
        paste(rt, "rain \"It rains\"\nwet \"It is wet\" from ");
        support::type_text(rt, "ra");
        assert_eq!(parts(rt), before, "the last proof stays");
        let status = format!("{}/status", editor(rt));
        assert!(
            !said(rt, &status).trim().is_empty(),
            "the mistake is not named"
        );
        let options = support::names(rt, "list-box-option");
        assert!(options.iter().any(|o| o.contains("rain")), "{options:?}");
        support::press(rt, Key::Down);
        support::press(rt, Key::Enter);
        assert_eq!(
            text_of(rt).trim_end(),
            "rain \"It rains\"\nwet \"It is wet\" from rain"
        );
    });
    assert!(proofs > 0, "no proof on the page");
}

/// `DGT-083`, first half: at 360 points the text opens with a button. That nothing is cut off is a demonstration.
#[test]
fn dgt083_the_text_opens_with_a_button_on_a_phone() {
    for (address, _) in DIAGRAMS {
        assert_opens_with_a_button(address);
    }
}

fn assert_opens_with_a_button(address: &str) {
    let mut rt = page(address, PHONE);
    assert!(editor_of(&rt).is_none(), "{address}: the text is open");
    let pane = |rt: &Window| keys(rt).iter().any(|key| key.ends_with("/pane"));
    assert!(pane(&rt), "{address}: no drawing");
    let all = support::nodes(&mut rt);
    let buttons = all
        .iter()
        .filter(|n| n["role"] == "button")
        .filter_map(|n| n["key"].as_str().map(str::to_owned));
    let opened = buttons.collect::<Vec<_>>().into_iter().any(|button| {
        let mut rt = page(address, PHONE);
        if rt.find(&button).is_none() {
            return false;
        }
        support::click(&mut rt, &button);
        editor_of(&rt).is_some()
    });
    assert!(opened, "{address}: no button opens the text");
}

// --- figure-texts@v1 ---

/// `FTX-040`, FJ1.3: each drawing of the four pages has its text beside it, which can be changed and brought back.
#[test]
fn ftx040_figures_have_their_texts_beside_them() {
    for (address, prefix) in FIGURES {
        assert_text_beside(address, prefix);
    }
}

/// `FTX-041`, FJ2: the buttons for inputs and symbols change the text, each as one step of undo.
#[test]
fn ftx041_buttons_change_the_text() {
    let (mut values, mut symbols) = (0, 0);
    each_drawing("circuits", "circuits", |rt, pick| {
        let first = text_of(rt);
        for button in buttons(rt, "circuits") {
            let before = parts(rt);
            support::click(rt, &button);
            let after = text_of(rt);
            if after == first {
                assert_eq!(
                    parts(rt),
                    before,
                    "{button} of {pick} changes the drawing and not its text"
                );
                continue;
            }
            let norms = [Logic::parse(&first), Logic::parse(&after)]
                .map(|l| l.map(|l| l.current_norm()).ok());
            let circuits = [Circuit::parse(&first), Circuit::parse(&after)]
                .map(|c| c.map(|c| c.current_norm()).ok());
            if norms[0] != norms[1] || circuits[0] != circuits[1] {
                symbols += 1;
            } else {
                values += 1;
                assert_eq!(
                    other_lines(&first, &after)[1].len(),
                    1,
                    "{button} of {pick}"
                );
            }
            click_editor(rt, "undo");
            assert_eq!(
                text_of(rt),
                first,
                "one step of undo for {button} of {pick}"
            );
        }
        // Two presses are two steps.
        let all = buttons(rt, "circuits");
        if all.len() > 1 {
            support::click(rt, &all[0]);
            let between = text_of(rt);
            support::click(rt, &all[1]);
            if between != first && text_of(rt) != between {
                click_editor(rt, "undo");
                assert_eq!(text_of(rt), between);
                click_editor(rt, "undo");
                assert_eq!(text_of(rt), first);
            }
        }
        click_editor(rt, "reset");
    });
    assert!(values > 0 && symbols > 0, "{values} {symbols}");
}

/// `FTX-041`, `FTX-003`: while the text cannot be read, the drawing stays, and the buttons change nothing and say so.
#[test]
fn ftx041_buttons_wait_for_a_text_that_can_be_read() {
    let mut pressed = 0;
    each_drawing("circuits", "circuits", |rt, pick| {
        let broken = format!("{}\nno such thing", text_of(rt).trim_end());
        let before = parts(rt);
        paste(rt, &broken);
        assert_eq!(parts(rt), before, "the drawing of {pick} stays");
        let status = format!("{}/status", editor(rt));
        assert!(
            !said(rt, &status).trim().is_empty(),
            "the mistake of {pick} is not named"
        );
        for button in buttons(rt, "circuits") {
            let told = said(rt, "circuits/said");
            support::click(rt, &button);
            assert_eq!(text_of(rt), broken, "{button} of {pick}");
            assert_eq!(parts(rt), before, "{button} of {pick}");
            let now = said(rt, "circuits/said");
            assert!(
                !now.trim().is_empty() && (now != told || pressed > 0),
                "{button} of {pick} says nothing: {now}"
            );
            pressed += 1;
        }
        click_editor(rt, "undo");
    });
    assert!(pressed > 0);
}

/// `FTX-042`, FJ2.3: a latch and a flip-flop keep what they remember while inputs and symbols change.
#[test]
fn ftx042_a_latch_keeps_its_value() {
    let mut remembered = 0;
    each_drawing("circuits", "circuits", |rt, pick| {
        let mut text = text_of(rt);
        let Ok(mut logic) = Logic::parse(&text) else {
            return;
        };
        let all = buttons(rt, "circuits");
        for turn in 0..3 * all.len() {
            // Each button twice in a row, and the next one between: set, take away, reset, take away.
            support::click(rt, &all[(turn / 2) % all.len()]);
            let after = text_of(rt);
            let read = Logic::parse(&after).unwrap();
            logic.set_norm(read.current_norm());
            let inputs: Vec<_> = logic
                .parts()
                .iter()
                .filter(|p| p.inputs().is_empty())
                .map(|p| p.id().clone())
                .collect();
            for input in inputs {
                let (old, new) = (
                    Logic::parse(&text).unwrap().value(&input),
                    read.value(&input),
                );
                if old != new {
                    assert!(logic.set(&input, &[new]), "{input:?}");
                }
            }
            let values = |logic: &Logic| {
                logic
                    .parts()
                    .iter()
                    .map(|p| logic.value(p.id()))
                    .collect::<Vec<_>>()
            };
            // The text alone no longer says what is remembered.
            remembered += usize::from(values(&logic) != values(&read));
            let mut same = open(Host::of(logic.clone()), SIZE);
            assert_eq!(parts(rt), parts(&mut same), "{pick} after {turn} presses");
            text = after;
        }
    });
    assert!(remembered > 0, "no drawing of the page remembers anything");
}

/// FJ1, `FTX-020`, `FTX-003`: a word is taken from the list, and a wrong one is named while the drawing stays.
#[test]
fn ftx020_a_part_is_added_with_the_list() {
    let mut rt = page("circuits", SIZE);
    let pick = (0..40).find(|n| {
        let key = format!("circuits/pick/{n}");
        rt.find(&key).is_some() && {
            support::click(&mut rt, &key);
            Circuit::parse(&text_of(&mut rt)).is_ok()
        }
    });
    assert!(pick.is_some());
    let first = text_of(&mut rt);
    paste(&mut rt, "R1 resistor 0, 0 -> 4, 0\nL9 ");
    support::type_text(&mut rt, "indu");
    support::press(&mut rt, Key::Down);
    support::press(&mut rt, Key::Enter);
    support::type_text(&mut rt, " 4, 0 -> 8, 0");
    let now = text_of(&mut rt);
    let circuit = read::<Circuit>(&now);
    assert_eq!(circuit.parts().len(), 2, "{now}");
    assert!(shows(&mut rt, "L9"), "{:?}", parts(&mut rt));
    let before = parts(&mut rt);
    support::press(&mut rt, Key::End);
    support::press(&mut rt, Key::Enter);
    support::type_text(&mut rt, "X1 koil 0, 4 -> 4, 4");
    assert_eq!(parts(&mut rt), before);
    let status = format!("{}/status", editor(&rt));
    assert!(
        said(&mut rt, &status).contains('3'),
        "the line of the mistake: {}",
        said(&mut rt, &status)
    );
    click_editor(&mut rt, "reset");
    assert_eq!(text_of(&mut rt), first);
}

/// FJ3, `FTX-034`: a curve is written as a formula and drawn on the axes.
#[test]
fn ftx034_a_curve_is_written_on_the_page() {
    let mut curves = 0;
    each_drawing("geometry", "geometry", |rt, _| {
        let text = text_of(rt);
        if Figure::parse(&text).is_ok() && text.lines().any(|line| line.starts_with("axes ")) {
            curves += 1;
            paste(
                rt,
                &format!(
                    "{}\ncurve 0.5(x - 1)^2 from 0 to 2 \"Newcomer\"",
                    text.trim_end()
                ),
            );
            assert!(shows(rt, "Newcomer"), "{:?}", parts(rt));
        }
    });
    assert!(curves > 0, "no figure with axes on the page");
}

// --- drag-parts@v1 ---

/// The parts of the drawing that the text lets move, and on what each can land.
fn movable(text: &str) -> Vec<(String, Vec<String>)> {
    fn of(picture: &impl Picture) -> Vec<(String, Vec<String>)> {
        let drawing = draw(picture);
        let all = drawing.parts().iter().map(|part| {
            let onto: Vec<String> = drawing
                .targets(&part.id)
                .map(|t| t.as_str().to_owned())
                .collect();
            (part.id.as_str().to_owned(), onto)
        });
        all.filter(|(name, onto)| !onto.is_empty() || drawing.is_movable(&id(name)))
            .collect()
    }
    if let Ok(net) = PetriNet::parse(text) {
        return of(&net);
    }
    if let Ok(diagram) = CommutativeDiagram::parse(text) {
        return of(&diagram);
    }
    if let Ok(diagram) = FeynmanDiagram::parse(text) {
        return of(&diagram);
    }
    if let Ok(circuit) = Circuit::parse(text) {
        return of(&circuit);
    }
    if let Ok(logic) = Logic::parse(text) {
        return of(&logic);
    }
    if let Ok(figure) = Figure::parse(text) {
        return of(&figure);
    }
    Sets::parse(text).map(|sets| of(&sets)).unwrap_or_default()
}

fn part_key(rt: &Window, name: &str) -> Option<String> {
    let end = format!("/part/{name}");
    keys(rt).into_iter().find(|key| key.ends_with(&end))
}

/// Drags parts of the drawing until the text changes, and says whether it did.
fn drag_any(rt: &mut Window, all: &[(String, Vec<String>)]) -> bool {
    let first = text_of(rt);
    for (name, targets) in all {
        let Some(key) = part_key(rt, name) else {
            continue;
        };
        let from = center(support::rect(rt, &key));
        let mut ways = vec![(70.0, 0.0), (0.0, 70.0), (-70.0, 0.0), (0.0, -70.0)];
        if !targets.is_empty() {
            let places = targets
                .iter()
                .filter_map(|t| part_key(rt, t))
                .collect::<Vec<_>>();
            ways = places
                .iter()
                .map(|key| center(support::rect(rt, key)))
                .map(|to| (to.0 - from.0, to.1 - from.1))
                .collect();
        }
        for by in ways {
            drag(rt, from, by);
            if text_of(rt) != first {
                return true;
            }
        }
    }
    false
}

/// `DRP-070`, `DRP-071`: each example with parts that can be moved is changed by a drag, and the page says what was moved.
#[test]
fn drp070_each_example_is_changed_by_a_drag() {
    let pages = [
        DIAGRAMS[0],
        DIAGRAMS[1],
        DIAGRAMS[3],
        FIGURES[0],
        FIGURES[1],
        FIGURES[2],
    ];
    for (address, prefix) in pages {
        let mut dragged = 0;
        each_drawing(address, prefix, |rt, pick| {
            let first = text_of(rt);
            let all = if address == "mind-maps" {
                let map = draw(&read::<Mindmap>(&first));
                let onto = |name: &str| {
                    map.targets(&id(name))
                        .map(|t| t.as_str().to_owned())
                        .collect::<Vec<_>>()
                };
                map.parts()
                    .iter()
                    .map(|p| (p.id.as_str().to_owned(), onto(p.id.as_str())))
                    .filter(|(_, t)| !t.is_empty())
                    .collect()
            } else {
                movable(&first)
            };
            if all.is_empty() {
                return;
            }
            dragged += 1;
            assert!(
                drag_any(rt, &all),
                "{address} {pick}: no drag changes the text"
            );
            let told = said(rt, &format!("{prefix}/said"));
            assert!(told.contains("Moved: "), "{address} {pick}: {told}");
            click_editor(rt, "undo");
            assert_eq!(text_of(rt), first, "one step back on {address} {pick}");
        });
        assert!(dragged > 0, "nothing can be dragged on {address}");
    }
}

/// `DRP-071`, `DRP-041`: the line below the drawing says that a part cannot go there.
#[test]
fn drp071_the_page_says_that_it_cannot_go_there() {
    let mut figures = 0;
    each_drawing("geometry", "geometry", |rt, _| {
        if Figure::parse(&text_of(rt)).is_err() || figures > 0 {
            return;
        }
        figures += 1;
        // One step down, D is as high as C, and the lines never cross.
        let text = "A at 0, 0\nB at 4, 0\nC at 0, 2\nD at 4, 3\nX crossing A, B and C, D\nscale 50";
        paste(rt, text);
        let places = ["point/2", "point/3"]
            .map(|name| center(support::rect(rt, &part_key(rt, name).unwrap())));
        drag(rt, places[1], (0.0, places[0].1 - places[1].1));
        assert_eq!(text_of(rt), text);
        let told = said(rt, "geometry/said");
        assert!(told.contains("Cannot go there: "), "{told}");
    });
    assert!(figures > 0);
}

/// `EDB-035` for each drag: while the text cannot be read, a drag changes nothing.
#[test]
fn drp001_a_drag_waits_for_a_text_that_can_be_read() {
    let mut rt = page("circuits", SIZE);
    let broken = format!("{}\nno such thing", text_of(&mut rt).trim_end());
    let all = movable(&text_of(&mut rt));
    assert!(!all.is_empty());
    paste(&mut rt, &broken);
    assert!(!drag_any(&mut rt, &all));
}

/// RJ4, RJ5: "Fox" goes into both sets, "Tomatoes" onto "Spring" with its three branches, and both stay selected.
#[test]
fn drp054_the_journeys_of_sets_and_thoughts() {
    let mut found = 0;
    each_drawing("geometry", "geometry", |rt, _| {
        let first = text_of(rt);
        if found > 0 || !first.contains("Fox") || Sets::parse(&first).is_err() {
            return;
        }
        found += 1;
        let from = center(support::rect(rt, &part_key(rt, "entry/Fox").unwrap()));
        let to = center(support::rect(rt, &part_key(rt, "region/3").unwrap()));
        drag(rt, from, (to.0 - from.0, to.1 - from.1));
        let after = text_of(rt);
        let sets = read::<Sets>(&after);
        let both: Vec<&str> = sets.items()[..2].iter().map(|s| s.id().as_str()).collect();
        assert_eq!(
            sets.region(&both)
                .unwrap()
                .shown_entries()
                .last()
                .map(String::as_str),
            Some("Fox"),
            "{after}"
        );
        // It is still selected, so the keys take it further.
        for key in [Key::Left, Key::Right] {
            support::press_with(
                rt,
                key,
                Mods {
                    alt: true,
                    ..Mods::default()
                },
            );
        }
        assert_ne!(text_of(rt), first);
        assert!(text_of(rt).contains("Fox"));
    });
    assert_eq!(found, 1, "no sets with a fox");

    let mut found = 0;
    each_drawing("mind-maps", "mind-maps", |rt, _| {
        let first = text_of(rt);
        if found > 0 || !first.contains("Tomatoes") || !first.contains("Spring") {
            return;
        }
        found += 1;
        let map = read::<Mindmap>(&first);
        let key = |rt: &Window, name: &str| {
            let item = map
                .concepts()
                .items()
                .iter()
                .find(|item| item.name() == name)
                .unwrap();
            part_key(rt, item.id().as_str()).unwrap()
        };
        let (from, to) = (key(rt, "Tomatoes"), key(rt, "Spring"));
        let (from, to) = (
            center(support::rect(rt, &from)),
            center(support::rect(rt, &to)),
        );
        drag(rt, from, (to.0 - from.0, to.1 - from.1));
        let after = read::<Mindmap>(&text_of(rt));
        let (old, new) = (map.concepts(), after.concepts());
        let at = |tree: &rune_kit_extended::model::graph::Tree, name: &str| {
            tree.items()
                .iter()
                .position(|item| item.name() == name)
                .unwrap()
        };
        let moved = at(new, "Tomatoes");
        assert_eq!(new.parent(moved), Some(at(new, "Spring")));
        assert_eq!(
            new.children(moved).len(),
            old.children(at(old, "Tomatoes")).len()
        );
        assert_eq!(new.children(moved).len(), 3);
    });
    assert_eq!(found, 1, "no garden with tomatoes");
}

// --- tikz-reader@v1 ---

/// `TKZ-040`, TJ1: five pictures are drawn from the code beside them, which can be changed and brought back.
#[test]
fn tkz040_five_pictures_have_their_code_beside_them() {
    let count = each_drawing("tikz", "tikz", |rt, pick| {
        let first = text_of(rt);
        let picture = Tikz::parse(&first).unwrap_or_else(|e| panic!("{pick}: {e:?}"));
        assert!(
            picture.left_out().is_empty(),
            "{pick}: {:?}",
            picture.left_out()
        );
        let other = "\\begin{document}\\begin{tikzpicture}\\node[draw] {Newcomer};\\end{tikzpicture}\\end{document}";
        paste(rt, other);
        assert!(shows(rt, "Newcomer"), "{pick}: {:?}", parts(rt));
        // A bracket is gone: the place is named, and the last drawing stays.
        paste(rt, &other.replace("Newcomer}", "Newcomer"));
        assert!(shows(rt, "Newcomer"));
        let status = format!("{}/status", editor(rt));
        assert!(!said(rt, &status).trim().is_empty());
        click_editor(rt, "reset");
        assert_eq!(text_of(rt), first);
        assert!(!shows(rt, "Newcomer"));
    });
    assert_eq!(count, 5);
}

/// `TKZ-041`, TJ1.2: what was left out is named below the code while the drawing follows.
#[test]
fn tkz041_what_is_left_out_is_named_on_the_page() {
    let mut rt = page("tikz", SIZE);
    let names = |rt: &mut Window, word: &str| {
        let all = support::nodes(rt);
        let fields = ["name", "value", "description"];
        let others = all.iter().filter(|n| n["role"] != "multiline-text-input");
        others
            .filter(|n| {
                fields
                    .iter()
                    .any(|f| n[*f].as_str().is_some_and(|s| s.contains(word)))
            })
            .count()
    };
    let code =
        |option: &str| format!("\\draw[{option}] (0,0) -- (2,0);\n\\node at (1,1) {{Newcomer}};");
    paste(&mut rt, &code("thick"));
    let cause = read::<Tikz>(&code("wobbly")).left_out()[0].words;
    assert_eq!(names(&mut rt, cause), 0);
    paste(&mut rt, &code("wobbly"));
    assert!(shows(&mut rt, "Newcomer"));
    assert!(names(&mut rt, cause) > 0, "{cause} is not said");
}

/// `TKZ-042`, TJ2: on a phone a button opens the code, which has the window to itself, and nothing is cut off.
#[test]
fn tkz042_the_code_opens_with_a_button_on_a_phone() {
    assert_opens_with_a_button("tikz");
    let mut rt = page("tikz", PHONE);
    let pane = keys(&rt)
        .into_iter()
        .find(|key| key.ends_with("/pane"))
        .unwrap();
    let [left, _, width, _] = support::rect(&rt, &pane);
    assert!(
        left >= 0.0 && left + width <= PHONE.0 && width > 0.8 * PHONE.0,
        "the drawing fills the width: {left} {width}"
    );
    let before = parts(&mut rt);
    support::click(&mut rt, "tikz/pick/1");
    assert_ne!(parts(&mut rt), before, "another one was chosen");
}

// --- Chess and chords ---

/// `CHD-053`: the page exports both games, each in at least four formats.
#[test]
fn chd053_the_page_exports_both_games() {
    let mut rt = page("chess", SIZE);
    let triggers: Vec<String> = keys(&rt)
        .into_iter()
        .filter(|key| key.ends_with("/export-trigger"))
        .collect();
    assert!(triggers.len() >= 2, "{triggers:?}");
    for trigger in triggers {
        support::click(&mut rt, &trigger);
        let formats = ["/csv", "/tsv", "/xlsx", "/png", "/pdf", "/svg"];
        let offered = formats
            .iter()
            .filter(|end| keys(&rt).iter().any(|key| key.ends_with(**end)))
            .count();
        assert!(offered >= 4, "{offered} formats at {trigger}");
        support::press(&mut rt, Key::Escape);
    }
}

/// `CRD-043`, J4.1: on the page the chords of the song move, and its fingerings are hidden.
#[test]
fn crd043_the_song_of_the_page_moves() {
    let mut rt = page("chords", SIZE);
    let of = |rt: &Window, end: &str| {
        let found = keys(rt).into_iter().find(|key| key.ends_with(end));
        found.unwrap_or_else(|| panic!("no {end} in {:?}", keys(rt)))
    };
    let higher = of(&rt, "/higher");
    let song = higher.trim_end_matches("/higher").to_owned();
    let words = |rt: &mut Window| support::names(rt, "list-item");
    let before = words(&mut rt);
    support::click(&mut rt, &higher);
    assert_ne!(words(&mut rt), before);
    support::click(&mut rt, &format!("{song}/lower"));
    assert_eq!(words(&mut rt), before);
    support::click(&mut rt, &format!("{song}/fingers"));
    assert!(rt.find(&format!("{song}/fingerings")).is_none());
}

/// `CRD-032`, J4.3: the page names a directive that nobody knows in an own song.
#[test]
fn crd032_the_page_names_what_it_does_not_know() {
    let own = "{title: Own}\n{zorro: 7}\n[C]Own [G]words";
    let editors: Vec<String> = keys(&page("chords", SIZE))
        .into_iter()
        .filter(|key| key.ends_with("/undo"))
        .collect();
    assert!(!editors.is_empty(), "no text to write in");
    let named = editors.iter().any(|undo| {
        let mut rt = page("chords", SIZE);
        let field = format!("{}/text", undo.trim_end_matches("/undo"));
        support::click(&mut rt, &field);
        let command = Mods {
            cmd: true,
            ..Mods::default()
        };
        support::press_with(&mut rt, Key::Command('a'), command);
        support::press_with(&mut rt, Key::Command('v'), command);
        for asked in rt.take_paste_requests() {
            rt.complete_paste(asked.id, Some(ClipboardContent::new(own)));
        }
        support::settle(&mut rt);
        // The field itself holds the word too, so it is looked for elsewhere.
        let all = support::nodes(&mut rt);
        let elsewhere = all.iter().filter(|n| n["role"] != "multiline-text-input");
        elsewhere.into_iter().any(|n| {
            n["name"]
                .as_str()
                .is_some_and(|s| s.contains("zorro") && !s.contains("{zorro"))
        })
    });
    assert!(named, "no hint names the directive");
}
