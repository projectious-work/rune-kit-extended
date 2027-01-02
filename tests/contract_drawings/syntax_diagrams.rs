//! `syntax-diagrams@v1`: rules, their text and their diagrams.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::drawing::{
    Grammar, GrammarError, MOST_GRAMMAR_BYTES, MOST_SYNTAX_DEPTH, MOST_SYNTAX_LETTERS,
    MOST_SYNTAX_PARTS, MOST_SYNTAX_RULES, Mark, Syntax, SyntaxBoxKind, SyntaxDiagram, SyntaxNote,
    SyntaxPlaces, SyntaxRule,
};

use crate::pen::{self, code, drawn, id, part};
use crate::support;
use crate::window;

fn read(text: &str) -> Grammar {
    Grammar::parse(text).unwrap_or_else(|error| panic!("{text:?}: {error:?}"))
}

fn rule(name: &str) -> Syntax {
    Syntax::rule(name)
}

fn letters(text: &str) -> Syntax {
    Syntax::literal(text)
}

/// The body of the first rule of `text` is written like `body`: equal rules have equal texts
/// (`SYD-014`).
fn assert_reads(text: &str, body: Syntax) {
    let body_read = read(text).rules()[0].body().to_string();
    assert_eq!(body_read, body.to_string(), "from {text:?}");
}

/// `SYD-010`: ISO 14977: commas, bars, three kinds of brackets, counts, comments, a sign at the end.
#[test]
fn syd010_rules_of_iso_14977_are_read() {
    assert_reads(
        "a = \"x\", b | 'y';",
        Syntax::choice([Syntax::sequence([letters("x"), rule("b")]), letters("y")]),
    );
    assert_reads(
        "a = b, [ \"x\" ], ( c | d );",
        Syntax::sequence([
            rule("b"),
            letters("x").optional(),
            Syntax::choice([rule("c"), rule("d")]),
        ]),
    );
    assert_reads("a = { b };", rule("b").repeated().optional());
    assert_reads("a = 3 * b;", rule("b").times(3));
    assert_reads("a = (* a comment *) b;", rule("b"));
    assert_reads("a = ? any sign ?;", Syntax::described("any sign"));
}

/// `SYD-010`: the W3C: `::=`, spaces between parts, `*`, `+` and `?` behind a part, ranges, comments.
#[test]
fn syd010_rules_of_the_w3c_are_read() {
    assert_reads(
        "a ::= b? c+ d*",
        Syntax::sequence([
            rule("b").optional(),
            rule("c").repeated(),
            rule("d").repeated().optional(),
        ]),
    );
    assert_reads("a ::= /* a comment */ 'x' | b", {
        Syntax::choice([letters("x"), rule("b")])
    });
    for text in ["a ::= [a-z]", "a ::= [0-9]"] {
        let grammar = read(text);
        let places = places(&grammar, None);
        assert_eq!(places.boxes.len(), 1, "{text}");
        assert!(matches!(places.boxes[0].kind, SyntaxBoxKind::Described));
    }
}

/// `SYD-010`: Wirth: spaces between parts, braces, a point at the end. BNF: names in angle brackets.
#[test]
fn syd010_rules_of_wirth_and_bnf_are_read() {
    assert_reads(
        "a = b { \"x\" } [ c ] .",
        Syntax::sequence([
            rule("b"),
            letters("x").repeated().optional(),
            rule("c").optional(),
        ]),
    );
    assert_reads(
        "<a> ::= <b> \"x\" | <c>",
        Syntax::choice([Syntax::sequence([rule("b"), letters("x")]), rule("c")]),
    );
}

/// `SYD-010`: the four signs after a name mean the same.
#[test]
fn syd010_four_signs_stand_after_a_name() {
    for sign in ["=", "::=", ":=", ":"] {
        assert_reads(&format!("a {sign} \"x\" ;"), letters("x"));
    }
}

/// `SYD-010`: an exception is read; its letters are not lost.
#[test]
fn syd010_exceptions_are_read() {
    let grammar = read("a = letter - \"x\" ;");
    let places = places(&grammar, None);
    let words: String = places.boxes.iter().map(|b| b.text.as_str()).collect();
    assert!(words.contains("letter") && words.contains('x'), "{words:?}");
}

/// `SYD-011`: with commas a name has several words.
#[test]
fn syd011_names_have_several_words_where_commas_stand() {
    let grammar = read("real number = whole part, \".\", whole part; whole part = \"1\";");
    assert!(grammar.has("real number") && grammar.has("whole part"));
    let body = Syntax::sequence([rule("whole part"), letters("."), rule("whole part")]);
    assert_eq!(grammar.rules()[0].body().to_string(), body.to_string());
}

/// `SYD-011`: without a sign at the end a rule ends where the next one begins.
#[test]
fn syd011_a_rule_ends_where_the_next_one_begins() {
    let grammar = read("a ::= b \"x\"\nb ::= \"y\"\n");
    let names: Vec<_> = grammar.rules().iter().map(SyntaxRule::name).collect();
    assert_eq!(names, ["a", "b"]);
    let body = Syntax::sequence([rule("b"), letters("x")]);
    assert_eq!(
        grammar.rule("a").unwrap().body().to_string(),
        body.to_string()
    );
}

fn spot(error: &GrammarError) -> Option<(usize, usize)> {
    match error {
        GrammarError::Unexpected { at }
        | GrammarError::Unclosed { at }
        | GrammarError::SecondRule { at }
        | GrammarError::TooDeep { at }
        | GrammarError::LongText { at } => Some((at.line, at.column)),
        _ => None,
    }
}

/// `SYD-012`, SJ2.2: line and column count from 1; an open bracket is named where it begins.
#[test]
fn syd012_a_text_that_cannot_be_read_is_refused_with_its_place() {
    let fail = |text: &str| Grammar::parse(text).expect_err(text);
    for open in ["a = ( \"x\" ;", "a = [ \"x\" ;", "a = { \"x\" ;"] {
        let error = fail(open);
        assert!(matches!(error, GrammarError::Unclosed { .. }), "{error:?}");
        assert_eq!(spot(&error), Some((1, 5)), "{open}");
    }
    let error = fail("a = \"x\" ;\nbc = ) ;");
    assert!(
        matches!(error, GrammarError::Unexpected { .. }),
        "{error:?}"
    );
    assert_eq!(spot(&error), Some((2, 6)));
    let error = fail("a = \"x\" ;\na = \"y\" ;");
    assert!(
        matches!(error, GrammarError::SecondRule { .. }),
        "{error:?}"
    );
    assert_eq!(spot(&error), Some((2, 1)));
    assert!(matches!(fail(""), GrammarError::Empty));
}

/// `SYD-012`: an error says nothing of the text.
#[test]
fn syd012_an_error_does_not_repeat_the_text() {
    for text in [
        "secretname = ) ;",
        "secretname = ( \"secretword\" ;",
        "secretname = \"secretword",
        "secretname = \"a\"; secretname = \"b\";",
    ] {
        let error = Grammar::parse(text).expect_err(text);
        assert!(!format!("{error:?}").contains("secret"), "{error:?}");
        let words = error.mistake(text, &|english| english.to_owned());
        assert!(!format!("{words:?}").contains("secret"), "{words:?}");
    }
}

fn many_rules(count: usize) -> Vec<SyntaxRule> {
    (0..count)
        .map(|n| SyntaxRule::new(format!("r{n}"), letters("x")))
        .collect()
}

/// `SYD-013`: 1,000 rules, 200 letters, 500,000 bytes, 7,000 parts and 64 levels. What counts as a
/// part or a level beside boxes and brackets is open in the contract, so those two are
/// tested with clear distance.
#[test]
fn syd013_rules_and_letters_above_the_limits_are_refused() {
    assert_eq!((MOST_SYNTAX_RULES, MOST_SYNTAX_LETTERS), (1_000, 200));
    let largest = Grammar::new(many_rules(1_000)).unwrap();
    pen::assert_whole(&drawn(&SyntaxDiagram::new(largest)), 2_000);
    assert_eq!(code(Grammar::new(many_rules(1_001))), "limit_exceeded");

    let word = |count: usize| vec![SyntaxRule::new("a", letters(&"x".repeat(count)))];
    assert!(Grammar::new(word(200)).is_ok());
    assert_eq!(code(Grammar::new(word(201))), "limit_exceeded");
    let text = |count: usize| format!("a = \"{}\" ;", "x".repeat(count));
    assert!(Grammar::parse(&text(200)).is_ok());
    let error = Grammar::parse(&text(201)).expect_err("201 letters");
    assert!(matches!(error, GrammarError::LongText { .. }), "{error:?}");
}

/// `SYD-013`: see above.
#[test]
fn syd013_bytes_parts_and_levels_above_the_limits_are_refused() {
    assert_eq!((MOST_GRAMMAR_BYTES, MOST_SYNTAX_PARTS), (500_000, 7_000));
    assert_eq!(MOST_SYNTAX_DEPTH, 64);
    let padded = |bytes: usize| format!("{:<bytes$}", "a = \"x\" ;");
    assert!(Grammar::parse(&padded(500_000)).is_ok());
    let error = Grammar::parse(&padded(500_001)).expect_err("too many bytes");
    assert!(matches!(error, GrammarError::TooLarge), "{error:?}");

    let parts = |count: usize| {
        let all = (0..count).map(|_| letters("x"));
        vec![SyntaxRule::new("a", Syntax::sequence(all))]
    };
    assert!(Grammar::new(parts(6_900)).is_ok());
    assert_eq!(code(Grammar::new(parts(7_001))), "limit_exceeded");

    let nested = |levels: usize| {
        let body = (0..levels).fold(letters("x"), |body, _| {
            Syntax::sequence([letters("y"), body]).optional()
        });
        vec![SyntaxRule::new("a", body)]
    };
    assert!(Grammar::new(nested(20)).is_ok());
    assert_eq!(code(Grammar::new(nested(65))), "limit_exceeded");
    let deep = format!("a = {}\"x\"{} ;", "[".repeat(5_000), "]".repeat(5_000));
    let error = Grammar::parse(&deep).expect_err("5,000 levels");
    assert!(matches!(error, GrammarError::TooDeep { .. }), "{error:?}");
}

/// `interfaces.toml`, `[errors]`: two rules with one name are `duplicate_id` for the model.
#[test]
fn syd013_a_second_rule_with_a_name_is_refused() {
    let twice = vec![
        SyntaxRule::new("a", letters("x")),
        SyntaxRule::new("a", letters("y")),
    ];
    assert_eq!(code(Grammar::new(twice)), "duplicate_id");
}

const NUMBER: &str = "number = [ \"-\" ], digits, [ \".\", digits ];\n\
    digits = digit, { digit };\n\
    digit = \"0\" | \"1\" | \"2\";\n\
    list = number, { \",\", number };\n\
    word = 2 * digit, ? any letter ?;\n";

/// `SYD-014`: what is written reads as the same rules again.
#[test]
fn syd014_written_rules_read_as_the_same_again() {
    for text in [
        NUMBER,
        "a ::= (b | c d)+ 'it''s' [x-z]?",
        "q = '\"' , \"'\" , ( \"(*\" | \"]\" ) ;",
    ] {
        let first = read(text);
        let written = first.to_string();
        let second = read(&written);
        assert_eq!(second.to_string(), written);
        assert_eq!(first.rules().len(), second.rules().len());
        for (a, b) in first.rules().iter().zip(second.rules()) {
            assert_eq!(a.name(), b.name());
            assert_eq!(a.body().to_string(), b.body().to_string());
        }
        let boxes = |g: &Grammar| {
            let all = places(g, None).boxes.into_iter();
            all.map(|b| (b.text, format!("{:?}", b.kind)))
                .collect::<Vec<_>>()
        };
        assert_eq!(boxes(&first), boxes(&second), "the boxes of {text:?}");
    }
}

/// `SYD-015`: `x, { x }` and `x, { ",", x }` are one repetition each, drawn with one box for `x`.
#[test]
fn syd015_a_part_followed_by_itself_is_one_repetition() {
    assert_reads("a = digit, { digit };", rule("digit").repeated());
    assert_reads("a ::= digit digit*", rule("digit").repeated());
    assert_reads(
        "a = item, { \",\", item };",
        rule("item").repeated_with(letters(",")),
    );
    let places = places(&read("a = item, { \",\", item };"), None);
    let mut words: Vec<_> = places.boxes.iter().map(|b| b.text.as_str()).collect();
    words.sort_unstable();
    assert_eq!(words, [",", "item"]);
}

/// `SYD-016`: names without a rule are told and drawn.
#[test]
fn syd016_names_without_a_rule_are_told_and_drawn() {
    let grammar = read("a = b, c, \"x\"; b = c;");
    assert_eq!(grammar.unknown(), ["c"]);
    assert!(!grammar.has("c") && grammar.rule("c").is_none());
    let drawing = drawn(&SyntaxDiagram::new(grammar));
    assert!(pen::shows(&drawing, "c"));
}

/// A box is as wide as 8 points for each letter.
fn places(grammar: &Grammar, room: Option<f64>) -> SyntaxPlaces {
    grammar.places(room, |text, _| {
        8.0 * f64::from(u32::try_from(text.chars().count()).unwrap())
    })
}

fn level([_, top, _, height]: [f64; 4]) -> f64 {
    top + height / 2.0
}

/// The box with this text.
fn place(places: &SyntaxPlaces, text: &str) -> [f64; 4] {
    let found = places.boxes.iter().find(|b| b.text == text);
    found.unwrap_or_else(|| panic!("no box {text}")).area
}

/// Whether a track passes above (-1) or below (1) a box.
fn passes(places: &SyntaxPlaces, [left, top, width, height]: [f64; 4], side: i8) -> bool {
    places.tracks.iter().any(|track| {
        track.points.windows(2).any(|piece| {
            let (a, b) = (piece[0], piece[1]);
            let over = a[0].min(b[0]) < left + width / 2.0 && a[0].max(b[0]) > left + width / 2.0;
            let beyond = if side < 0 {
                a[1].max(b[1]) < top
            } else {
                a[1].min(b[1]) > top + height
            };
            over && beyond
        })
    })
}

/// `SYD-020`: three forms with the same text, compared without their colors.
#[test]
fn syd020_three_kinds_of_boxes_have_three_forms() {
    let rules = vec![
        SyntaxRule::new("one", letters("ab")),
        SyntaxRule::new("two", rule("ab")),
        SyntaxRule::new("three", Syntax::described("ab")),
    ];
    let drawing = drawn(&SyntaxDiagram::new(Grammar::new(rules).unwrap()));
    let forms = ["0.0", "1.0", "2.0"].map(|name| {
        let rect = pen::area(&drawing, name);
        let marks = pen::marks_in(&drawing, rect).into_iter();
        let corners = marks.filter_map(|mark| match mark {
            Mark::Box { radius, .. } => Some(format!("box, corners {radius:.0}")),
            Mark::Outline { points, .. } => Some(format!("outline of {}", points.len())),
            _ => None,
        });
        corners.collect::<Vec<_>>()
    });
    assert!(forms.iter().all(|form| !form.is_empty()), "{forms:?}");
    assert_ne!(forms[0], forms[1]);
    assert_ne!(forms[1], forms[2]);
    assert_ne!(forms[0], forms[2]);
}

/// `SYD-021`, SJ1.1: around what can be left out above, back to what is repeated below.
#[test]
fn syd021_ways_around_lie_above_and_ways_back_below() {
    let left_out = places(&read("a = \"s\", [ \"x\" ], \"e\";"), None);
    let x = place(&left_out, "x");
    assert!((level(x) - level(place(&left_out, "s"))).abs() < 0.5);
    assert!(passes(&left_out, x, -1) && !passes(&left_out, x, 1));

    let repeated = places(&read("a ::= \"s\" \"x\"+ \"e\""), None);
    let x = place(&repeated, "x");
    assert!((level(x) - level(place(&repeated, "s"))).abs() < 0.5);
    assert!(passes(&repeated, x, 1) && !passes(&repeated, x, -1));
    let (s, e) = (place(&repeated, "s"), place(&repeated, "e"));
    assert!(
        s[0] < x[0] && x[0] < e[0],
        "the main track runs to the right"
    );
}

/// `SYD-021`: of three ways the middle one stays on the main track; if they can be left out, it is the
/// way without a box.
#[test]
fn syd021_the_middle_way_stays_on_the_main_track() {
    let ways = places(&read("a = \"s\", ( \"x\" | \"y\" | \"z\" ), \"e\";"), None);
    let main = level(place(&ways, "s"));
    let levels = ["x", "y", "z"].map(|name| level(place(&ways, name)));
    assert!((levels[1] - main).abs() < 0.5, "{levels:?} at {main}");
    assert!(levels[0] < main && levels[2] > main, "{levels:?} at {main}");

    let ways = places(&read("a = \"s\", [ \"x\" | \"y\" ], \"e\";"), None);
    let main = level(place(&ways, "s"));
    for name in ["x", "y"] {
        assert!((level(place(&ways, name)) - main).abs() > 5.0, "{name}");
    }
}

const SAMPLES: [&str; 5] = [
    NUMBER,
    "a = ( \"x\" | b, c | [ d ] ), { e | f }, 3 * ( g, h );",
    "a ::= ((b | c)+ d?)* e",
    "a = [ [ \"x\" ], \"y\" ], ( \"p\" | \"q\" | \"r\" | \"s\" );",
    "a = item, { \",\", item }, [ \"longer words\", ? a sign ? ];",
];

/// `SYD-022`: at least 12 points between two boxes, and no track through a box.
#[test]
fn syd022_boxes_keep_apart_and_no_track_runs_through_one() {
    for text in SAMPLES {
        for room in [None, Some(260.0)] {
            let places = places(&read(text), room);
            for (n, one) in places.boxes.iter().enumerate() {
                let [left, top, width, height] = one.area;
                for other in &places.boxes[n + 1..] {
                    let [x, y, w, h] = other.area;
                    let wide = (x - left - width).max(left - x - w);
                    let high = (y - top - height).max(top - y - h);
                    assert!(
                        wide.max(high) >= 11.99,
                        "{:?} and {:?} in {text:?}",
                        one.text,
                        other.text
                    );
                }
                for track in &places.tracks {
                    for piece in track.points.windows(2) {
                        let (a, b) = (piece[0], piece[1]);
                        let out = a[0].max(b[0]) <= left + 0.5
                            || a[0].min(b[0]) >= left + width - 0.5
                            || a[1].max(b[1]) <= top + 0.5
                            || a[1].min(b[1]) >= top + height - 0.5;
                        assert!(out, "{a:?} to {b:?} through {:?} in {text:?}", one.text);
                    }
                }
            }
        }
    }
}

/// `SYD-022`: all corners have the radius `SyntaxPlaces::CORNER`. The points of a track are taken as its
/// corners before they are rounded; two neighbours then need twice the radius between them.
#[test]
fn syd022_all_corners_have_room_for_the_same_radius() {
    let bends = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| {
        let turn = (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0]);
        turn.abs() > 0.01
    };
    for text in SAMPLES {
        for track in &places(&read(text), None).tracks {
            let all = &track.points;
            let corners: Vec<_> = (1..all.len().saturating_sub(1))
                .filter(|n| bends(all[n - 1], all[*n], all[n + 1]))
                .map(|n| all[n])
                .collect();
            for pair in corners.windows(2) {
                let long = (pair[1][0] - pair[0][0]).hypot(pair[1][1] - pair[0][1]);
                assert!(
                    long >= 2.0 * SyntaxPlaces::CORNER - 0.01,
                    "{pair:?} in {text:?}"
                );
            }
        }
    }
}

/// `SYD-023`, SJ3.1: twelve boxes of 40 points and the gaps between them need more than 300 points.
#[test]
fn syd023_a_long_rule_continues_in_further_rows() {
    let parts: Vec<_> = (0..12).map(|n| format!("\"abc{n:02}\"")).collect();
    let grammar = read(&format!("a = {};", parts.join(", ")));
    let rows = |places: &SyntaxPlaces| {
        let mut all: Vec<_> = places.boxes.iter().map(|b| level(b.area)).collect();
        all.sort_by(f64::total_cmp);
        all.dedup_by(|a, b| (*a - *b).abs() < 1.0);
        all.len()
    };
    let wide = places(&grammar, None);
    assert!(rows(&wide) == 1 && wide.size()[0] > 12.0 * 40.0 + 11.0 * 12.0);
    let narrow = places(&grammar, Some(300.0));
    assert!(rows(&narrow) > 1);
    assert!(narrow.size()[0] <= 300.0, "{:?}", narrow.size());

    let drawing = drawn(&SyntaxDiagram::new(grammar.clone()).room(320.0));
    assert!(drawing.size()[0] <= 320.0, "{:?}", drawing.size());
    let line = drawn(&SyntaxDiagram::new(grammar).on_one_line());
    assert!(line.size()[0] > 600.0);
}

/// `SYD-024`: the number stands below the box, where the track back runs.
#[test]
fn syd024_a_fixed_number_of_times_is_shown() {
    let grammar = read("a = \"s\", 4 * \"x\", \"e\";");
    let places = places(&grammar, None);
    let notes = places.notes.iter();
    let times: Vec<_> = notes
        .filter_map(|(note, at)| match note {
            SyntaxNote::Times(times) => Some((*times, *at)),
            _ => None,
        })
        .collect();
    assert_eq!(times.len(), 1);
    let x = place(&places, "x");
    let (count, [across, down]) = times[0];
    assert_eq!(count, 4);
    assert!(down > x[1] + x[3], "not below the box");
    assert!(across > x[0] - 40.0 && across < x[0] + x[2] + 40.0);
    let drawing = drawn(&SyntaxDiagram::new(grammar));
    let shown = pen::texts(&drawing);
    assert!(
        shown.iter().any(|(words, _)| words.contains('4')),
        "{shown:?}"
    );
}

/// `SYD-025`: each box has a track that ends in an arrow at its side, and the ways around and back have
/// an arrow.
#[test]
fn syd025_tracks_end_in_arrows() {
    for text in SAMPLES {
        let places = places(&read(text), None);
        for one in &places.boxes {
            let [left, top, width, height] = one.area;
            let arrives = places.tracks.iter().any(|track| {
                let [x, y] = track.points[track.points.len() - 1];
                let side = (x - left).abs() < 1.0 || (x - left - width).abs() < 1.0;
                track.arrow && side && y > top && y < top + height
            });
            assert!(arrives, "no arrow into {:?} of {text:?}", one.text);
        }
    }
    for (text, side) in [
        ("a = \"s\", [ \"x\" ], \"e\";", -1),
        ("a ::= \"s\" \"x\"+ \"e\"", 1),
    ] {
        let mut places = places(&read(text), None);
        places.tracks.retain(|track| track.arrow);
        let x = place(&places, "x");
        assert!(passes(&places, x, side), "no arrow on the way of {text:?}");
    }
}

/// `SYD-030`: names and boxes are parts, letters stand in quotes, and a name comes with its rule.
#[test]
fn syd030_names_and_boxes_are_parts_in_the_direction_of_reading() {
    let grammar = read("number = \"x\", digit, ? any ?; digit = \"1\";");
    let first = grammar.rules()[0].body().to_string();
    let drawing = drawn(&SyntaxDiagram::new(grammar));
    let ids: Vec<_> = drawing.parts().iter().map(|p| p.id.as_str()).collect();
    assert_eq!(ids, ["0", "0.0", "0.1", "0.2", "1", "1.0"]);
    let name = &part(&drawing, "0.0").name;
    assert!(
        name.contains('x') && name.starts_with(['"', '“', '„', '\'', '‘']),
        "{name:?} has no quotes"
    );
    assert!(part(&drawing, "0.1").name.contains("digit"));
    assert!(part(&drawing, "0.2").name.contains("any"));
    let title = part(&drawing, "0");
    assert!(title.name.contains("number"));
    assert!(
        pen::said(title).contains(&first),
        "{title:?} without {first}"
    );
}

/// `SYD-031`, SJ1.2: a press on a box leads to its rule.
#[test]
fn syd031_a_press_on_a_box_leads_to_its_rule() {
    let diagram = SyntaxDiagram::new(read("number = \"x\", digit; digit = lost;"));
    assert_eq!(diagram.rule_at(&id("0.1")), Some("digit"));
    assert_eq!(diagram.rule_at(&id("0.0")), None, "letters are no rule");
    assert_eq!(diagram.rule_at(&id("7.7")), None);
    assert_eq!(diagram.part_of("digit"), Some(id("1")));
    assert_eq!(diagram.part_of("lost"), None);
    assert_eq!(diagram.grammar().rules().len(), 2);

    let mut rt = window::open(diagram.clone(), (900.0, 600.0));
    support::click(&mut rt, &window::key("0.1"));
    let pressed = Id::new(window::selected(&rt).expect("the box"));
    let goal = diagram
        .rule_at(&pressed)
        .and_then(|name| diagram.part_of(name))
        .expect("its rule");
    rt.state.state.select(Some(&goal));
    support::settle(&mut rt);
    assert!(window::line_below(&rt).contains("digit"));
}

/// `SYD-030`: all texts come from the messages, also in German, and the keys reach every part.
#[test]
fn syd030_every_part_is_reached_and_said() {
    let diagram = SyntaxDiagram::new(read(NUMBER));
    pen::assert_german(&diagram);
    let drawing = drawn(&diagram);
    let all: Vec<_> = drawing
        .parts()
        .iter()
        .map(|p| p.id.as_str().to_owned())
        .collect();
    let mut rt = window::open(diagram, (1400.0, 1200.0));
    window::assert_all_reached(&mut rt, &all);
}

/// `SYD-023`, SJ3.1: on a phone each box lies within the 390 points of the window.
#[test]
fn syd023_journey_3_a_long_rule_is_read_without_moving_sideways() {
    let parts: Vec<_> = (0..12).map(|n| format!("\"abc{n:02}\"")).collect();
    let grammar = read(&format!("a = {};", parts.join(", ")));
    let diagram = SyntaxDiagram::new(grammar).room(340.0);
    let rt = window::open(diagram, (390.0, 780.0));
    for n in 0..12 {
        let rect = window::place(&rt, &format!("0.{n}"));
        assert!(rect[0] >= 0.0 && pen::right(rect) <= 390.0, "{n}: {rect:?}");
    }
}

/// SJ2.1: a changed text gives a changed diagram.
#[test]
fn syd010_journey_2_the_diagram_follows_the_text() {
    let mut rt = window::open(SyntaxDiagram::new(read("a = \"x\";")), (900.0, 600.0));
    assert!(!window::is_shown(&rt, "0.1"));
    let longer = SyntaxDiagram::new(read("a = \"x\", \"y\";"));
    rt.state.state.set_picture(longer);
    support::settle(&mut rt);
    assert!(window::is_shown(&rt, "0.1"));
}
