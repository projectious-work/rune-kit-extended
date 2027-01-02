//! `edit-beside@v2`, the notations of grammars and automata (`EDB-020` to `EDB-023`, `EDB-034`) and
//! what broken and long texts do (`EDB-002`, `EDB-022`).

use std::collections::BTreeMap;

use rune_kit_extended::model::base::SourceOption;
use rune_kit_extended::model::drawing::{
    Automaton, Drawing, Grammar, GrammarError, MOST_NOTATION_BYTES, Picture, Sketch, Spacing,
    State, Transition, Type,
};

use crate::common::id;

fn say(english: &str) -> String {
    english.to_owned()
}

/// A drawing with letters of a fixed size, without a window.
fn draw(picture: &impl Picture) -> Drawing {
    #[allow(clippy::cast_precision_loss)]
    let measure = |words: &str, _: Type| [words.chars().count() as f32 * 8.0, 16.0];
    let number = |value: f64, decimals: usize| format!("{value:.decimals$}");
    let mut pen = Sketch::new(&measure, &number, Spacing::default());
    picture.sketch(&mut pen);
    pen.finish()
}

/// The middle of each part with one of these identities.
fn places(drawing: &Drawing, ids: &[&str]) -> BTreeMap<String, [f32; 2]> {
    let mut all = BTreeMap::new();
    for part in drawing.parts() {
        if ids.contains(&part.id.as_str()) {
            // `bounds` may be left, top, right, bottom or left, top, width, height; the upper left
            // corner is the same for both, and all states have one size (`DRW-032`).
            let bounds = part.area.bounds();
            all.insert(part.id.as_str().to_owned(), [bounds[0], bounds[1]]);
        }
    }
    assert_eq!(all.len(), ids.len(), "{all:?}");
    all
}

fn near(a: [f32; 2], b: [f32; 2]) -> bool {
    (a[0] - b[0]).abs() < 0.01 && (a[1] - b[1]).abs() < 0.01
}

fn texts(options: &[SourceOption]) -> Vec<String> {
    let all = options.iter().map(|o| format!("{} {}", o.label, o.insert));
    all.collect()
}

/// `EDB-020`: the names of the rules, the names without a rule, and letters in quotes.
#[test]
fn edb020_names_and_letters() {
    let text = "number = digit, sign ;\ndigit = \"0\" | \"1\" ;\nother = ";
    let all = texts(&Grammar::suggest(text, text.len(), &say));
    for wanted in ["number", "digit", "sign", "\""] {
        assert!(all.iter().any(|t| t.contains(wanted)), "{wanted}: {all:?}");
    }
    // The start of a name gives this name, and it replaces what is written of it.
    let text = format!("{text}dig");
    let all = Grammar::suggest(&text, text.len(), &say);
    let digit = all.iter().find(|o| o.label.contains("digit")).unwrap();
    assert_eq!(digit.typed(&text), Some("dig"));
    let mut taken = text.clone();
    taken.replace_range(digit.replace.clone(), &digit.insert);
    assert!(taken.trim_end().ends_with("other = digit"), "{taken}");
    assert!(digit.caret <= digit.insert.len());
}

/// `EDB-020`: after a part come the signs that can follow.
#[test]
fn edb020_signs_that_can_follow() {
    let text = "number = digit ";
    let all = Grammar::suggest(text, text.len(), &say);
    let signs: Vec<_> = all.iter().map(|o| o.insert.trim()).collect();
    for wanted in ["|", ",", ";"] {
        assert!(signs.contains(&wanted), "{wanted}: {signs:?}");
    }
}

/// `EDB-020`: the help is in the form of the text.
#[test]
fn edb020_the_help_has_the_form_of_the_text() {
    let forms = [
        ("a = \"x\", b ;\nb = \"y\" ;", false),
        ("<a> ::= \"x\" <b>\n<b> ::= \"y\"", true),
    ];
    for (text, double) in forms {
        let all = Grammar::hints(text, &say);
        assert!(!all.is_empty());
        assert!(
            all.iter()
                .all(|h| !h.write.is_empty() && !h.means.is_empty())
        );
        let has = all.iter().any(|h| h.write.contains("::="));
        assert_eq!(has, double, "{text}");
    }
}

/// `EDB-002`: a mistake in rules is placed where the reader found it.
#[test]
fn edb002_a_mistake_in_rules_has_its_place() {
    let text = "a = \"x\" ;\nbä = ) ;";
    let error = Grammar::parse(text).unwrap_err();
    let GrammarError::Unexpected { at } = &error else {
        panic!("{error:?}");
    };
    assert_eq!((at.line, at.column), (2, 6));
    let mistake = error.mistake(text, &say);
    assert_eq!(mistake.at.unwrap().start, text.find(')').unwrap());
    assert!(!mistake.words.is_empty());
}

/// `EDB-020`, reliability: no text and no place of the caret stops the application.
#[test]
fn edb020_broken_rules_stop_nothing() {
    let text = "nümber = [ \"ä\", { digit } ] | ( \"b\" ;\n<x> ::= \"y\n(* open";
    let long = "a = b ;\n".repeat(30_000);
    for end in (0..=text.len()).filter(|end| text.is_char_boundary(*end)) {
        let part = &text[..end];
        for caret in [0, end / 2, end, end + 9] {
            for option in Grammar::suggest(part, caret, &say) {
                // A place for the text, also where the caret is none.
                assert!(part.get(option.replace.clone()).is_some(), "{option:?}");
            }
        }
        let _ = Grammar::hints(part, &say);
        if let Err(error) = Grammar::parse(part) {
            let at = error.mistake(part, &say).at;
            assert!(at.is_none_or(|at| at.start <= at.end && part.get(at).is_some()));
        }
    }
    let _ = Grammar::hints(&long, &say);
    let _ = Grammar::parse(&long).map_err(|error| error.mistake(&long, &say));
}

fn example() -> Automaton {
    let states = vec![
        State::new("q0", "q₀").start().at(0.0, 0.0),
        State::new("q1", "q₁").at(1.0, 0.5),
        State::new("q2", "q₂").accepting().at(2.0, 0.0),
    ];
    let ways = [
        Transition::new("q0", "q1", "a").or("b"),
        Transition::new("q1", "q2", "b"),
        Transition::new("q2", "q0", "a"),
    ];
    Automaton::new(states, &ways).unwrap()
}

/// Whether both have the same states, drawing and runs.
fn same(a: &Automaton, b: &Automaton) {
    let states = |of: &Automaton| -> Vec<_> {
        let all = of.states().iter();
        all.map(|s| (s.id().as_str().to_owned(), s.name().to_owned()))
            .collect()
    };
    assert_eq!(states(a), states(b));
    assert_eq!(a.symbols(), b.symbols());
    let parts = |of: &Automaton| -> Vec<_> {
        let drawing = draw(of);
        let all = drawing.parts().iter();
        all.map(|p| (p.name.clone(), p.detail.clone(), p.area.bounds()))
            .collect()
    };
    assert_eq!(parts(a), parts(b));
    // Every word of up to three symbols is accepted by both or by none.
    let symbols: Vec<String> = a.symbols().into_iter().map(str::to_owned).collect();
    let mut words = vec![Vec::new()];
    for length in 0..3 {
        let longer: Vec<Vec<&String>> = words
            .iter()
            .filter(|word| word.len() == length)
            .flat_map(|word| {
                symbols
                    .iter()
                    .map(move |s| [word.clone(), vec![s]].concat())
            })
            .collect();
        words.extend(longer);
    }
    let accepts = |of: &Automaton, word: &[&String]| {
        let mut run = of.clone();
        run.restart();
        let steps: Vec<_> = word.iter().map(|symbol| run.step(symbol)).collect();
        (steps, run.accepts())
    };
    for word in words {
        assert_eq!(accepts(a, &word), accepts(b, &word), "{word:?}");
    }
}

/// `EDB-021`: a line for each state and transition, which reads as the same automaton.
#[test]
fn edb021_what_is_written_is_read_again() {
    let automaton = example();
    let text = automaton.write();
    let lines: Vec<_> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    // Three states and three transitions; the one with two symbols is one line (`EDB-021`).
    assert_eq!(lines.len(), 6, "{text}");
    same(&automaton, &Automaton::parse(&text).unwrap());
}

/// `EDB-021`: names and symbols that look like a part of the notation, and the farthest places.
#[test]
fn edb021_unusual_names_are_read_again() {
    let names = [
        "start",
        "accepting",
        "at 1, 2",
        "a b",
        "->",
        "a -> b: c",
        "say \"no\"",
        "back\\slash",
        "\\\"",
        "two\nlines",
        "tab\there",
        " spaces ",
        "1",
        "-",
        ":",
        ",",
        "#",
        "//",
        "ε",
        "状態",
        "'",
    ];
    for name in names {
        let states = vec![
            State::new(name, "shown").start(),
            State::new("other", name).accepting().at(-1_000.0, 0.25),
            State::new("third", "third").at(1_000.0, 1_000.0),
        ];
        let ways = [
            Transition::new(name, "other", name).or("b"),
            Transition::new("other", name, "c, d"),
        ];
        let automaton = Automaton::new(states, &ways).unwrap();
        let text = automaton.write();
        let again = Automaton::parse(&text);
        let again = again.unwrap_or_else(|error| panic!("{name:?}: {error:?}\n{text}"));
        same(&automaton, &again);
    }
}

/// `EDB-021`: no state, no name and a place beyond 1,000 are refused; 1,000 is not.
#[test]
fn edb021_what_is_refused() {
    let read = |states: Vec<State>| {
        let automaton = Automaton::new(states, &[]);
        automaton.is_ok_and(|a| Automaton::parse(&a.write()).is_ok())
    };
    assert!(!read(Vec::new()));
    assert!(!read(vec![State::new("", "")]));
    for far in [1_000.0, -1_000.0] {
        assert!(read(vec![State::new("q", "q").at(far, far)]));
        assert!(!read(vec![State::new("q", "q").at(far * 1.001, 0.0)]));
        assert!(!read(vec![State::new("q", "q").at(0.0, far * 1.001)]));
    }
}

/// The text of the pictures in the contract (`design/drag.png`).
const TEXT: &str = "q0 \"q₀\" start at 0, 0\nq1 \"q₁\" at 1, 0\nq2 \"q₂\" accepting at 2, 0\n\n\
                    q0 -> q0: b\nq0 -> q1: a\nq1 -> q2: b\n";

/// `EDB-022`: a text that cannot be read is refused with its place and the cause.
#[test]
fn edb022_a_broken_text_is_refused_with_its_place() {
    assert!(Automaton::parse(TEXT).is_ok());
    let first = "q0 \"ä\"\n";
    for broken in [
        "q0 -> ",
        "q1 \"open",
        "q1 at x, y",
        "q1 at 1,001, 0",
        "-> ->",
    ] {
        let text = format!("{first}{broken}");
        let error = Automaton::parse(&text).expect_err(broken);
        assert!(error.at.end <= text.len() && error.at.start <= error.at.end);
        // The place is in the second line, also where something is missing at its end.
        assert!(error.at.end > first.len(), "{broken}: {error:?}");
        assert!(!error.words.is_empty());
        let mistake = error.mistake(&say);
        assert!(!mistake.words.is_empty());
        let at = mistake.at.expect("a place");
        assert!(text.get(at.clone()).is_some() && at.end > first.len());
        // The cause is the library's own words and comes through `say`.
        assert_eq!(error.mistake(&|_| "other".to_owned()).words, "other");
    }
}

/// `EDB-022`: 200,000 bytes are read, one more is refused, whatever stands there.
#[test]
fn edb022_the_limit_of_a_text() {
    assert_eq!(MOST_NOTATION_BYTES, 200_000);
    let full = format!("q0\n{}", "\n".repeat(MOST_NOTATION_BYTES - 3));
    assert_eq!(full.len(), 200_000);
    assert!(Automaton::parse(&full).is_ok());
    let error = Automaton::parse(&format!("{full}\n")).unwrap_err();
    assert!(!error.words.is_empty());
}

/// `EDB-022`, reliability: no text and no place of the caret stops the application.
#[test]
fn edb022_broken_texts_stop_nothing() {
    let wild = "q0 \"ä\\\" start at 1e999, NaN\nq0 -> -> q1: ,,\n\" \\\n: a\nq1 at -, 7";
    for text in [TEXT, wild] {
        for end in (0..=text.len()).filter(|end| text.is_char_boundary(*end)) {
            let part = &text[..end];
            if let Err(error) = Automaton::parse(part) {
                assert!(part.get(error.at.clone()).is_some(), "{error:?}");
            }
            for caret in [0, end / 2, end, end + 9] {
                for option in Automaton::suggest(part, caret, &say) {
                    assert!(part.get(option.replace.clone()).is_some(), "{option:?}");
                }
            }
            let _ = Automaton::moved(part, &id("q1"), [1.0, 1.0]);
            let _ = Automaton::moved(part, &id("q1"), [f32::NAN, f32::INFINITY]);
        }
    }
}

/// `EDB-015`, `EDB-010`: an automaton offers its states and explains each form.
#[test]
fn edb015_the_aid_for_automata() {
    let hints = Automaton::hints(&say);
    assert!(!hints.is_empty());
    assert!(
        hints
            .iter()
            .all(|h| !h.write.is_empty() && !h.means.is_empty())
    );
    for form in ["start", "accepting", "at ", "->"] {
        assert!(hints.iter().any(|h| h.write.contains(form)), "{form}");
    }
    let text = format!("{TEXT}q1 -> ");
    let all = texts(&Automaton::suggest(&text, text.len(), &say));
    for state in ["q0", "q1", "q2"] {
        assert!(all.iter().any(|t| t.contains(state)), "{state}: {all:?}");
    }
}

/// `EDB-023`: states without a place stand in a row below the others, which stay where they are.
#[test]
fn edb023_a_new_line_moves_nothing() {
    let text = "a at 0, 0\nb at 1, 2\nc at 2, 1\nd\n";
    let before = draw(&Automaton::parse(text).unwrap());
    let before = places(&before, &["a", "b", "c", "d"]);
    let after = draw(&Automaton::parse(&format!("{text}e\n")).unwrap());
    let after = places(&after, &["a", "b", "c", "d", "e"]);
    for (state, place) in &before {
        assert!(near(*place, after[state]), "{state}: {before:?} {after:?}");
    }
    assert!((after["d"][1] - after["e"][1]).abs() < 0.01, "one row");
    for state in ["a", "b", "c"] {
        assert!(after["d"][1] > after[state][1] + 1.0, "below {state}");
    }
    assert!((after["d"][0] - after["e"][0]).abs() > 1.0);
}

/// `EDB-034`: the states can be moved if one of them has a place, and not if none has.
#[test]
fn edb034_which_states_can_be_moved() {
    let placed = draw(&Automaton::parse("a at 0, 0\nb\na -> b: x").unwrap());
    let free = draw(&Automaton::parse("a\nb\na -> b: x").unwrap());
    for state in ["a", "b"] {
        assert!(placed.is_movable(&id(state)), "{state}");
        assert!(!free.is_movable(&id(state)), "{state}");
    }
    assert!(!placed.is_movable(&id("nobody")));
}

/// `EDB-034`: only the place changes in the text.
#[test]
fn edb034_only_the_place_changes() {
    // Spaces that nobody would write, which must stay.
    let text = TEXT.replace("q1 \"q₁\" at 1, 0", "q1   \"q₁\"  at  1,0  ");
    let (range, by) = Automaton::moved(&text, &id("q1"), [1.5, -0.5]).unwrap();
    let line = text.find("q1   ").unwrap();
    let place = line + text[line..].find("at").unwrap();
    let end = place + text[place..].find('\n').unwrap();
    assert!(range.start >= place && range.end <= end, "{range:?}");
    let mut after = text.clone();
    after.replace_range(range, &by);
    // 1 + 1.5 and 0 - 0.5.
    let numbers: Vec<f32> = after[place..]
        .lines()
        .next()
        .unwrap()
        .trim_start_matches("at")
        .split(',')
        .map(|n| n.trim().parse().unwrap())
        .collect();
    assert_eq!(numbers, [2.5, -0.5], "{after}");
    let states = ["q0", "q1", "q2"];
    let before = draw(&Automaton::parse(&text).unwrap());
    let now = draw(&Automaton::parse(&after).unwrap());
    let (before, now) = (places(&before, &states), places(&now, &states));
    let between =
        |of: &BTreeMap<String, [f32; 2]>| [of["q2"][0] - of["q0"][0], of["q2"][1] - of["q0"][1]];
    assert!(near(between(&before), between(&now)));
}

/// `EDB-034`: a state that has no place yet gets one, and a state that is not there nothing.
#[test]
fn edb034_a_state_without_a_place() {
    let text = "a at 0, 0\nb \"B\"\na -> b: x\n";
    let (range, by) = Automaton::moved(text, &id("b"), [1.0, 1.0]).unwrap();
    let mut after = text.to_owned();
    after.replace_range(range, &by);
    let again = Automaton::parse(&after).unwrap();
    assert_eq!(again.states().len(), 2);
    assert_eq!(again.states()[1].name(), "B");
    for (old, new) in text.lines().zip(after.lines()) {
        assert!(old == new || old.starts_with('b'), "{after}");
    }
    assert_eq!(text.lines().count(), after.lines().count());
    assert_eq!(Automaton::moved(text, &id("nobody"), [1.0, 1.0]), None);
}

/// `EDB-021`, `EDB-034`: a move beyond the farthest place leaves a text that can be read.
#[test]
fn edb034_a_move_too_far() {
    let text = "a at 999, 0\nb at 0, 0\n";
    for by in [[5.0, 0.0], [0.0, -5_000.0], [f32::MAX, 0.0]] {
        if let Some((range, new)) = Automaton::moved(text, &id("a"), by) {
            let mut after = text.to_owned();
            after.replace_range(range, &new);
            assert!(Automaton::parse(&after).is_ok(), "{after}");
        }
    }
}
