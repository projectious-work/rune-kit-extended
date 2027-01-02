//! `function-text@v1`

use std::cell::RefCell;
use std::collections::BTreeSet;

use rune_kit_extended::model::base::SourceOption;
use rune_kit_extended::model::chart::{FunctionTextError, Functions, Xy, XyAxis};
use rune_kit_extended::view::messages::FunctionMessages;

use crate::harness::{close, show};
use crate::support::settle;

fn same(words: &str) -> String {
    words.to_owned()
}

fn names(text: &str) -> Vec<String> {
    Functions::parse(text)
        .unwrap()
        .names()
        .map(str::to_owned)
        .collect()
}

fn refused(text: &str) -> FunctionTextError {
    match Functions::parse(text) {
        Err(error) => error,
        Ok(_) => panic!("{text:?} is taken"),
    }
}

fn options(text: &str) -> Vec<SourceOption> {
    Functions::suggest(text, text.len(), &same)
}

fn offers(text: &str, word: &str) -> bool {
    options(text)
        .iter()
        .any(|option| option.insert.trim_start().starts_with(word))
}

/// `FNT-001`, FJ1.1: a formula alone, a formula with a name, empty lines and notes.
#[test]
fn fnt001_each_line_is_a_function() {
    let text = "x^2\n\n# a note = sin(x)\nWave = sin(x)\n   \n";
    assert_eq!(names(text), ["x^2", "Wave"]);
    let all = Functions::parse(text).unwrap().series();
    close(all[0].at(3.0).unwrap(), 9.0, 1e-12);
    close(all[1].at(0.5).unwrap(), 0.5_f64.sin(), 1e-12);
    assert!(all.iter().all(|series| series.is_function()));
}

/// `FNT-002`, FJ1.2: a curve has two formulas of t from 0 to 2 pi.
#[test]
fn fnt002_two_formulas_of_t_are_a_curve() {
    let all = Functions::parse("Circle = 2*cos(t), 2*sin(t)")
        .unwrap()
        .series();
    assert_eq!(all.len(), 1);
    assert!(all[0].is_rule() && !all[0].is_function());
    let [x, y] = Xy::new(all).unwrap().home();
    for [from, to] in [x, y] {
        assert!(
            (-2.6..=-2.0).contains(&from) && (2.0..2.6).contains(&to),
            "{from} to {to}"
        );
    }
    let [x, _] = Xy::new(Functions::parse("t, t").unwrap().series())
        .unwrap()
        .home();
    let turn = std::f64::consts::TAU;
    assert!(
        x[0] > -0.15 * turn && x[1] >= 0.999 * turn && x[1] < 1.15 * turn,
        "{x:?}"
    );
}

/// `FNT-002`: a comma inside brackets separates no formulas.
#[test]
fn fnt002_a_comma_in_brackets_belongs_to_its_function() {
    let all = Functions::parse("max(x, 1)\nmin(t, 1), max(t, 2)")
        .unwrap()
        .series();
    assert!(all[0].is_function());
    close(all[0].at(-5.0).unwrap(), 1.0, 1e-12);
    assert!(!all[1].is_function());
}

/// `FNT-003`, FJ1.3: `for` bounds the function and `fill` its area; ends are formulas.
#[test]
fn fnt003_for_and_fill_have_two_ends() {
    let all =
        Functions::parse("x + 1; for 0 to pi/2\nx; fill 1 to 2*2\nx; for 0 to 9; fill 2 to 3")
            .unwrap();
    let all = all.series();
    close(all[0].at(1.5).unwrap(), 2.5, 1e-12);
    assert_eq!(all[0].at(1.6), None, "pi / 2 is 1.571");
    assert_eq!(all[0].at(-0.1), None);
    assert_eq!(all[0].area(), None);
    assert_eq!(all[1].area(), Some([1.0, 4.0]));
    close(all[1].at(8.0).unwrap(), 8.0, 1e-12);
    assert_eq!(all[2].area(), Some([2.0, 3.0]));
    assert_eq!(all[2].at(9.5), None);
    refused("x; for 0 to x");
    refused("t, t; for 0 to t");
}

/// `FNT-004`: order and identity.
#[test]
fn fnt004_series_stand_in_order_and_are_named_by_their_names() {
    let text = "Zeta = x\nAlpha = 2*x\nx^3";
    let all = Functions::parse(text).unwrap().series();
    let ids: Vec<&str> = all.iter().map(|series| series.id.as_str()).collect();
    let titles: Vec<&str> = all.iter().map(|series| series.title.as_str()).collect();
    assert_eq!(ids, ["Zeta", "Alpha", "x^3"]);
    assert_eq!(titles, ids);
}

/// `FNT-010`, FJ1.3: every mistake of the contract is refused, and its place is in the wrong line.
#[test]
fn fnt010_each_mistake_is_refused_with_its_place() {
    let wrong = [
        "sin(",
        "x +",
        "y",
        " = x",
        "Good = 2*x",
        "cos(t), sin(t); fill 0 to 1",
        "x; draw 0 to 1",
        "x; for 0 to 1; for 1 to 2",
        "x; fill 0 to 1; fill 1 to 2",
        "x; for",
        "x; for 0",
        "x; for 0 to",
        "x; for 1/0 to 2",
        "x; for 0/0 to 2",
        "x; for 2 to 1",
        "x; for 0 to 1e13",
        "x; for -2e12 to 1",
    ];
    for line in wrong {
        let text = format!("Good = x\n{line}\n");
        let error = refused(&text);
        let start = "Good = x\n".len();
        assert!(!error.words.is_empty(), "{line}");
        assert!(
            error.at.start >= start && error.at.end <= text.len(),
            "{line}: {:?}",
            error.at
        );
        assert!(
            error.at.start <= error.at.end && text.is_char_boundary(error.at.start),
            "{line}"
        );
        let mistake = error.mistake(&same);
        assert!(!mistake.words.is_empty());
        assert_eq!(mistake.at, Some(error.at));
    }
    assert!(Functions::parse("x; for -1e12 to 1e12").is_ok());
}

/// `FNT-010`: a text that draws nothing is refused too.
#[test]
fn fnt010_a_text_without_a_function_is_refused() {
    for text in ["", "\n\n", "# only a note", "   "] {
        refused(text);
    }
}

/// `FNT-011`: 20 functions and 20,000 bytes, and no more.
#[test]
fn fnt011_long_texts_are_refused() {
    let lines = |count: u32| {
        (0..count)
            .map(|at| format!("f{at} = x + {at}\n"))
            .collect::<String>()
    };
    assert!(Functions::parse(&lines(20)).is_ok());
    refused(&lines(21));
    let long = |bytes: usize| format!("x\n#{}", "n".repeat(bytes - 3));
    assert_eq!(long(20_000).len(), 20_000);
    assert!(Functions::parse(&long(20_000)).is_ok());
    refused(&long(20_001));
}

/// `FNT-012`: what is read makes a chart, also with ends that hardly differ and huge values.
#[test]
fn fnt012_each_text_that_is_read_makes_a_chart() {
    let texts = [
        "x",
        "1/x",
        "exp(exp(x))",
        "sqrt(-1 - x^2)",
        "x; for 1 to 1.0000000000000002",
        "x; for -1e12 to 1e12",
        "1e300*x; fill 0 to 1",
        "1e308*10*t, t",
        "tan(t), ln(t - 7)",
        "sin(1/x); for 0 to 1",
    ];
    for text in texts {
        let Ok(functions) = Functions::parse(text) else {
            continue;
        };
        let data = Xy::new(functions.series()).unwrap_or_else(|e| panic!("{text}: {e:?}"));
        let data = data.axes(XyAxis::default(), XyAxis::default()).unwrap();
        settle(&mut show(data));
    }
    assert!(Functions::parse(texts[0]).is_ok() && Functions::parse(texts[1]).is_ok());
}

/// `FNT-020`: in a formula its variable and the functions.
#[test]
fn fnt020_a_formula_is_offered_its_variable_and_functions() {
    for text in ["", "Wave = ", "2*", "x\nsin(x) + "] {
        assert!(offers(text, "x"), "{text:?}: {:?}", options(text));
        for function in ["sin", "cos", "sqrt", "exp", "max"] {
            assert!(offers(text, function), "{text:?} {function}");
        }
    }
    assert!(
        offers("cos(t), ", "t"),
        "the second formula of a curve: {:?}",
        options("cos(t), ")
    );
}

/// `FNT-020`: behind a formula, a semicolon and the first end.
#[test]
fn fnt020_behind_a_formula_stand_the_ways_to_go_on() {
    assert!(
        options("x ")
            .iter()
            .any(|option| option.insert.contains(';')),
        "{:?}",
        options("x ")
    );
    for text in ["x; ", "Wave = sin(x);"] {
        assert!(
            offers(text, "for") && offers(text, "fill"),
            "{text:?}: {:?}",
            options(text)
        );
        assert!(!offers(text, "sin"), "{text:?}");
    }
    assert!(offers("x; for 0 ", "to"), "{:?}", options("x; for 0 "));
    assert!(!offers("x; for 0 ", "fill"));
}

/// `FNT-020`: a note is no formula.
#[test]
fn fnt020_a_note_has_no_options() {
    assert!(options("# about s").is_empty());
    assert!(options("x\n#").is_empty());
    let text = "# note\nx";
    assert!(Functions::suggest(text, 3, &same).is_empty());
}

/// `FNT-021`: the caret of `sin()` stands at 4.
#[test]
fn fnt021_a_function_brings_its_brackets() {
    let all = options("");
    let sine = all
        .iter()
        .find(|option| option.insert.starts_with("sin("))
        .expect("sin is offered");
    assert_eq!((sine.insert.as_str(), sine.caret), ("sin()", 4));
    assert_eq!(sine.replace, 0..0);
}

/// `FNT-022`, FJ1.2: six forms, each with an example that is read.
#[test]
fn fnt022_each_example_of_the_help_is_read() {
    let hints = Functions::hints(&same);
    assert!(hints.len() >= 6, "{hints:?}");
    let mut curves = 0;
    for hint in &hints {
        assert!(!hint.means.is_empty());
        let example = hint.insert.as_deref().unwrap_or(&hint.write).trim();
        // A note is a line that is taken, but draws nothing alone.
        let text = if example.starts_with('#') {
            format!("{example}\nx")
        } else {
            example.to_owned()
        };
        let read = Functions::parse(&text).unwrap_or_else(|e| panic!("{example:?}: {e:?}"));
        curves += usize::from(read.series().iter().any(|series| !series.is_function()));
    }
    assert!(curves > 0, "the help has a curve");
    let all: String = hints
        .iter()
        .map(|h| h.insert.clone().unwrap_or_else(|| h.write.clone()))
        .collect();
    for word in ["=", ",", "for", "fill", "to"] {
        assert!(all.contains(word), "{word} in {all}");
    }
}

/// `FNT-023`: each text that the model says has a German one, and a host may change it.
#[test]
fn fnt023_all_words_go_through_the_application() {
    let heard: RefCell<BTreeSet<String>> = RefCell::new(BTreeSet::new());
    let say = |words: &str| {
        heard.borrow_mut().insert(words.to_owned());
        format!("<{words}>")
    };
    let hints = Functions::hints(&say);
    assert!(
        hints.iter().all(|hint| hint.means.contains('<')),
        "{hints:?}"
    );
    for text in ["", "x ", "x; ", "x; for 0 "] {
        let all = Functions::suggest(text, text.len(), &say);
        let details = all.iter().filter(|option| !option.detail.is_empty());
        for option in details {
            assert!(
                option.detail.contains('<') || option.label.contains('<'),
                "{option:?}"
            );
        }
    }
    for text in [
        "",
        "sin(",
        " = x",
        "x\nx",
        "cos(t), sin(t); fill 0 to 1",
        "x; draw 0 to 1",
        "x; for 2 to 1",
        "x; for 0 to 1e13",
        "x; for 0 to 1; for 1 to 2",
        "x; for",
    ] {
        assert!(refused(text).mistake(&say).words.contains('<'), "{text:?}");
    }
    let german = FunctionMessages::german();
    let known: BTreeSet<&str> = german.texts().map(|(english, _)| english).collect();
    for words in heard.borrow().iter() {
        assert!(known.contains(words.as_str()), "no German for {words:?}");
    }
    assert!(german.texts().all(|(_, text)| !text.is_empty()));
    let own = FunctionMessages::german().with("an own text", "ein eigener Text");
    assert_eq!(own.say("an own text"), "ein eigener Text");
}

/// `FNT-030`: an error has the place and the cause and nothing of the text.
#[test]
fn fnt030_an_error_repeats_nothing_of_the_text() {
    for text in [
        "Secret = hidden(x)",
        "Secret = x\nSecret = x",
        "x; secret 0 to 1",
        "secret, secret, secret",
    ] {
        let error = refused(text);
        let words = format!("{error:?} {}", error.mistake(&same).words).to_lowercase();
        assert!(
            !words.contains("secret") && !words.contains("hidden"),
            "{words}"
        );
    }
}
