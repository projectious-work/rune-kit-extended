#![allow(clippy::unwrap_used)]

use super::*;
use crate::model::drawing::{Drawing, Mark, Picture, Sketch, Spacing};

/// The tutorial's number of Pascal, in the form of ISO 14977.
const NUMBER: &str = r#"
(* A number without a sign. *)
unsigned number = unsigned integer,
    [ ".", digit, { digit } ],
    [ "E", [ "+" | "-" ], unsigned integer ] ;
unsigned integer = digit, { digit } ;
digit = "0" | "1" | "2" ;
"#;

fn parse(text: &str) -> Grammar {
    Grammar::parse(text).unwrap()
}

/// The right side of the only rule.
fn body(text: &str) -> Syntax {
    parse(text).rules()[0].body().clone()
}

fn lit(text: &str) -> Syntax {
    Syntax::literal(text)
}

fn rule(name: &str) -> Syntax {
    Syntax::rule(name)
}

fn spot(line: usize, column: usize) -> GrammarSpot {
    GrammarSpot { line, column }
}

#[test]
fn the_iso_form_is_read_with_names_of_several_words() {
    let grammar = parse(NUMBER);
    let names: Vec<_> = grammar.rules().iter().map(SyntaxRule::name).collect();
    assert_eq!(names, ["unsigned number", "unsigned integer", "digit"]);
    let expected = Syntax::sequence([
        rule("unsigned integer"),
        Syntax::sequence([lit("."), rule("digit").repeated()]).optional(),
        Syntax::sequence([
            lit("E"),
            Syntax::choice([lit("+"), lit("-")]).optional(),
            rule("unsigned integer"),
        ])
        .optional(),
    ]);
    assert_eq!(grammar.rules()[0].body(), &expected);
    assert_eq!(grammar.unknown(), Vec::<&str>::new());
}

#[test]
fn all_forms_of_ebnf_mean_the_same() {
    let expected = Syntax::sequence([
        rule("name"),
        Syntax::sequence([lit("="), rule("value").repeated_with(lit(","))]).optional(),
    ]);
    for text in [
        r#"pair = name, [ "=", value, { ",", value } ];"#,
        r#"pair = name [ "=" value { "," value } ] ."#,
        r#"pair ::= name ("=" value ("," value)*)?"#,
        r#"pair : name ( '=' value ( ',' value )* )? ;"#,
        r#"[1] pair ::= name [ "=" value { "," value } ]"#,
        r#"<pair> ::= <name> [ = <value> { , <value> } ]"#,
        "pair := name (* comment *) /* and */ [ \"=\" value // end\n { \",\" value } ]",
    ] {
        assert_eq!(body(text), expected, "{text}");
    }
}

#[test]
fn rules_without_an_end_stop_where_the_next_one_begins() {
    let grammar = parse("a ::= b c\nb ::= 'x'\n  | 'y'\nc ::= b+");
    assert_eq!(grammar.rules().len(), 3);
    let b = Syntax::choice([lit("x"), lit("y")]);
    assert_eq!(grammar.rule("b").unwrap().body(), &b);
    let line = parse("a = b b = 'x'");
    assert_eq!(line.rules()[0].body(), &rule("b"));
}

#[test]
fn words_of_bnf_without_brackets_are_letters() {
    let sum = body("<sum> ::= <sum> + <term> | <term> | BEGIN <sum>* END | <x> := 1");
    let expected = Syntax::choice([
        Syntax::sequence([rule("sum"), lit("+"), rule("term")]),
        rule("term"),
        Syntax::sequence([lit("BEGIN"), rule("sum").repeated().optional(), lit("END")]),
        Syntax::sequence([rule("x"), lit(":="), lit("1")]),
    ]);
    assert_eq!(sum, expected);
}

#[test]
fn ranges_and_words_are_described() {
    let word = |text: &str| Syntax::described(text);
    assert_eq!(body("a ::= [a-zA-Z] [^\"<&] [#x20-#x7E] #x9"), {
        Syntax::sequence([
            word("a-zA-Z"),
            word("^\"<&"),
            word("#x20-#x7E"),
            word("#x9"),
        ])
    });
    assert_eq!(body("a = [0-9], ? any   letter ?;"), {
        Syntax::sequence([word("0-9"), word("any letter")])
    });
    assert_eq!(body("a : 'a'..'z' ;"), word("a–z"));
    assert_eq!(body("a = letter - 'x', b;"), {
        Syntax::sequence([word("letter - 'x'"), rule("b")])
    });
    assert_eq!(body(r#"a ::= ["\/bn] ["b"]"#), {
        Syntax::sequence([word("\"\\/bn"), lit("b").optional()])
    });
    // A name in brackets may be left out, and so may what is in quotes.
    let known = parse("a ::= [b] ['c']\nb ::= 'b'");
    let expected = Syntax::sequence([rule("b").optional(), lit("c").optional()]);
    assert_eq!(known.rules()[0].body(), &expected);
    assert_eq!(body("a = [unsigned-digit];"), {
        rule("unsigned-digit").optional()
    });
}

#[test]
fn counts_and_the_empty_part_are_read() {
    assert_eq!(body("a = 3 * b;"), rule("b").times(3));
    assert_eq!(body("a = 1 * b;"), rule("b"));
    assert_eq!(body("a = { b }-;"), rule("b").repeated());
    assert_eq!(body("a = | b;"), rule("b").optional());
    assert_eq!(body("a = ;"), Syntax::Nothing);
    assert_eq!(body("a = b | ε;"), rule("b").optional());
}

#[test]
fn an_error_says_where_it_is() {
    let error = |text: &str| Grammar::parse(text).unwrap_err();
    assert_eq!(error(" (* nothing *) "), GrammarError::Empty);
    let unexpected = |l, c| GrammarError::Unexpected { at: spot(l, c) };
    let unclosed = |l, c| GrammarError::Unclosed { at: spot(l, c) };
    assert_eq!(error("a = b;\nb = , c;"), unexpected(2, 5));
    assert_eq!(error("a = b, ;"), unexpected(1, 8));
    assert_eq!(error("a = b );"), unexpected(1, 7));
    assert_eq!(error("a = ü § b;"), unexpected(1, 7));
    assert_eq!(error("= b;"), unexpected(1, 1));
    assert_eq!(error("a = 3;"), unexpected(1, 5));
    assert_eq!(error("a = b***;"), unexpected(1, 5));
    assert_eq!(error("a = 'x;\nb = 'y';"), unclosed(1, 5));
    assert_eq!(error("a = ( b ;"), unclosed(1, 5));
    assert_eq!(error("a = [ b\nc = d"), unclosed(1, 5));
    assert_eq!(error("a = (* b ;"), unclosed(1, 5));
    let second = GrammarError::SecondRule { at: spot(2, 2) };
    assert_eq!(error("a = b;\n a = c;"), second);
    let long = "x".repeat(MOST_SYNTAX_LETTERS + 1);
    let at = spot(1, 5);
    assert_eq!(
        error(&format!("a = {long};")),
        GrammarError::LongText { at }
    );
}

#[test]
fn a_grammar_keeps_its_limits() {
    let nested = |depth: usize| format!("a = {}b{};", "(".repeat(depth), ")".repeat(depth));
    assert!(Grammar::parse(&nested(20)).is_ok());
    for open in ["(", "[", "{", "2 * ", "( b | "] {
        let deep = format!("a = {}", open.repeat(50_000));
        let error = Grammar::parse(&deep).unwrap_err();
        assert!(matches!(error, GrammarError::TooDeep { .. }), "{open}");
    }
    let many = "a = ".to_owned() + &"b, ".repeat(MOST_SYNTAX_PARTS) + "b;";
    assert_eq!(Grammar::parse(&many), Err(GrammarError::TooLarge));
    let large = " ".repeat(MOST_GRAMMAR_BYTES + 1);
    assert_eq!(Grammar::parse(&large), Err(GrammarError::TooLarge));
    // The deepest text that is read is also a grammar that is accepted.
    for open in ["[ 'x' ", "{ 'x' ", "( 'x' | 'y' "] {
        let close = [" ]", " }", " )"][["[", "{", "("]
            .iter()
            .position(|o| open.starts_with(o))
            .unwrap()];
        for depth in 1..=MOST_SYNTAX_DEPTH {
            let text = format!("a = {}{};", open.repeat(depth), close.repeat(depth));
            match Grammar::parse(&text) {
                Ok(_) | Err(GrammarError::TooDeep { .. }) => {}
                other => panic!("{open} {depth}: {other:?}"),
            }
        }
    }
    let twice = vec![
        SyntaxRule::new("a", lit("x")),
        SyntaxRule::new("a", lit("y")),
    ];
    assert_eq!(Grammar::new(twice).unwrap_err().code(), "duplicate_id");
    let limits = [
        (0..=MOST_SYNTAX_RULES)
            .map(|n| SyntaxRule::new(n.to_string(), Syntax::Nothing))
            .collect(),
        vec![SyntaxRule::new("a", lit(&"x".repeat(201)))],
        vec![SyntaxRule::new(
            "a",
            Syntax::Sequence(vec![lit("x"); MOST_SYNTAX_PARTS]),
        )],
        vec![SyntaxRule::new(
            "a",
            (0..MOST_SYNTAX_DEPTH).fold(lit("x"), |p, _| Syntax::Sequence(vec![p])),
        )],
    ];
    for rules in limits {
        assert_eq!(Grammar::new(rules).unwrap_err().code(), "limit_exceeded");
    }
}

/// Parts made from a number, as many kinds as possible.
fn made(seed: &mut u64, depth: usize) -> Syntax {
    *seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
    let pick = (*seed >> 33) % if depth == 0 { 3 } else { 9 };
    let some = |seed: &mut u64| {
        let count = 2 + (*seed >> 40) % 3;
        (0..count)
            .map(|_| made(seed, depth - 1))
            .collect::<Vec<_>>()
    };
    let n = (*seed >> 50) % 4;
    match pick {
        0 => lit(["x", "\"", "'", "a b"][n as usize]),
        1 => rule(["a", "two words", "with-hyphen", "§ odd"][n as usize]),
        2 => Syntax::described(["any letter", "0-9", "#x20", "é"][n as usize]),
        3 | 4 => Syntax::sequence(some(seed)),
        5 => Syntax::choice(some(seed)),
        6 => made(seed, depth - 1).optional(),
        7 => made(seed, depth - 1).repeated(),
        _ => {
            let between = made(seed, 0);
            made(seed, depth - 1).repeated_with(between)
        }
    }
}

#[test]
fn what_is_written_reads_the_same_again() {
    let (mut seed, mut same) = (7, 0);
    for _ in 0..2_000 {
        let rules = vec![
            SyntaxRule::new("a", made(&mut seed, 3)),
            SyntaxRule::new("two words", made(&mut seed, 2)),
            // A comma, so that names of several words are known as such.
            SyntaxRule::new("c", Syntax::sequence([lit("x"), rule("y")])),
        ];
        let text = Grammar::new(rules).unwrap().to_string();
        let again = Grammar::parse(&text).unwrap_or_else(|e| panic!("{e}: {text}"));
        // Repetitions of repetitions can become simpler once; then the text stays.
        let written = again.to_string();
        same += usize::from(written == text);
        let last = Grammar::parse(&written).unwrap();
        assert_eq!(last.to_string(), written);
    }
    assert!(same > 1_900, "{same}");
}

#[test]
fn letters_with_both_quotes_are_put_together() {
    let both = lit("a\"b'c");
    assert_eq!(both.to_string(), r#"( "a", '"', "b'c" )"#);
    let odd = SyntaxRule::new("§ 1", rule("two words"));
    assert_eq!(odd.to_string(), "<§ 1> = two words ;");
}

#[test]
fn any_text_is_read_or_refused() {
    let signs = [
        "a", "b ", "=", "::=", ";", ".", "|", ",", "(", ")", "[", "]", "{", "}", "*", "+", "?",
        "-", "\"", "'", "<", ">", "#x", "20", "3", "\n", " ", "(*", "*)", "/*", "ε", "..", "^",
        "→", "é", "//",
    ];
    let mut seed = 11_u64;
    for _ in 0..50_000 {
        let mut text = "a = ".to_owned();
        for _ in 0..12 {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            text.push_str(signs[(seed >> 33) as usize % signs.len()]);
        }
        if let Ok(grammar) = Grammar::parse(&text) {
            check(&grammar, Some(200.0));
        }
    }
}

fn letters(text: &str, _: SyntaxBoxKind) -> f64 {
    text.chars().count() as f64 * 7.0
}

/// What holds for every diagram.
fn check(grammar: &Grammar, room: Option<f64>) -> SyntaxPlaces {
    let places = grammar.places(room, letters);
    let text = grammar.to_string();
    for (at, a) in places.boxes.iter().enumerate() {
        let [x, y, w, h] = a.area;
        let [rx, ry, rw, rh] = places.rules[a.rule];
        let inside = x >= rx && y >= ry && x + w <= rx + rw && y + h <= ry + rh;
        assert!(inside, "outside of its rule: {text}");
        if at < 200 {
            for b in &places.boxes[at + 1..] {
                let [bx, by, bw, bh] = b.area;
                let apart = x + w + LANE_BETWEEN <= bx
                    || bx + bw + LANE_BETWEEN <= x
                    || y + h + LANE_BETWEEN <= by
                    || by + bh + LANE_BETWEEN <= y;
                assert!(apart, "too close: {text}");
            }
        }
    }
    for track in &places.tracks {
        for pair in track.points.windows(2) {
            let [[ax, ay], [bx, by]] = [pair[0], pair[1]];
            assert!(near(ax, bx) || near(ay, by), "slanted: {text}");
            for b in &places.boxes {
                let [x, y, w, h] = b.area;
                let through = ax.min(bx) < x + w - 0.01
                    && ax.max(bx) > x + 0.01
                    && ay.min(by) < y + h - 0.01
                    && ay.max(by) > y + 0.01;
                assert!(!through, "a track goes through a box: {text}");
            }
        }
        // Corners have room to be round, and arrows for their tip.
        let long = |p: &[[f64; 2]]| (p[0][0] - p[1][0]).abs() + (p[0][1] - p[1][1]).abs();
        let corners = track.points.len() - 2;
        for (at, pair) in track.points.windows(2).enumerate() {
            let tip = track.arrow && at == corners;
            let needed = match corners {
                0 => 0.0,
                _ if tip => SyntaxPlaces::CORNER + 10.0,
                _ => 2.0 * SyntaxPlaces::CORNER,
            };
            assert!(long(pair) + 0.01 >= needed, "too short: {track:?} {text}");
        }
    }
    places
}

/// The space that boxes keep between them.
const LANE_BETWEEN: f64 = 12.0;

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

#[test]
fn boxes_keep_apart_and_tracks_go_around_them() {
    let mut seed = 3;
    for _ in 0..1_500 {
        let grammar = Grammar::new(vec![SyntaxRule::new("a", made(&mut seed, 4))]).unwrap();
        for room in [None, Some(900.0), Some(328.0), Some(0.0)] {
            check(&grammar, room);
        }
    }
}

#[test]
fn every_way_through_a_diagram_is_connected() {
    let grammar = parse(NUMBER);
    for room in [None, Some(320.0)] {
        let places = check(&grammar, room);
        // Each end of a track lies on another track or at the edge of a box, but for the two ends of a rule.
        let on = |p: [f64; 2], track: &SyntaxTrack| {
            track.points.windows(2).any(|w| {
                let within = |i: usize| {
                    p[i] >= w[0][i].min(w[1][i]) - 8.01 && p[i] <= w[0][i].max(w[1][i]) + 8.01
                };
                within(0) && within(1)
            })
        };
        let mut loose = 0;
        for (at, track) in places.tracks.iter().enumerate() {
            for end in [track.points[0], *track.points.last().unwrap()] {
                let others = places.tracks.iter().enumerate();
                let joined = others.filter(|(o, _)| *o != at).any(|(_, t)| on(end, t));
                let boxed = places.boxes.iter().any(|b| {
                    let [x, y, w, h] = b.area;
                    near(end[1], y + h / 2.0) && (near(end[0], x) || near(end[0], x + w))
                });
                loose += usize::from(!joined && !boxed);
            }
        }
        assert_eq!(loose, 2 * grammar.rules().len());
    }
}

#[test]
fn a_narrow_room_breaks_the_track_into_rows() {
    let grammar = parse(NUMBER);
    let wide = check(&grammar, None).rules[0];
    let narrow = check(&grammar, Some(328.0)).rules[0];
    assert!(wide[2] > 600.0);
    assert!(narrow[2] <= 328.0, "{}", narrow[2]);
    assert!(narrow[3] > wide[3]);
}

#[test]
fn a_choice_that_may_be_left_out_keeps_its_free_track_in_the_middle() {
    let places = check(&parse(r#"a = [ "+" | "-" ];"#), None);
    let middle = |b: &SyntaxBox| b.area[1] + b.area[3] / 2.0;
    let begin = places.tracks[0].points[0][1];
    let [plus, minus] = [middle(&places.boxes[0]), middle(&places.boxes[1])];
    assert!(near(begin - plus, minus - begin) && plus < begin);
}

/// Texts that make much work are refused or drawn soon. The work is counted, not timed.
#[test]
fn many_brackets_and_long_rules_make_little_work() {
    for open in ["[a ", "[a-", "a\n", "a ", "[[", "<a> ", "\"a\" "] {
        let text = format!("a = {}", open.repeat(MOST_GRAMMAR_BYTES / open.len() - 2));
        assert!(Grammar::parse(&text).is_err(), "{open}");
    }
    let half = MOST_SYNTAX_PARTS / 2 - 10;
    let rules = vec![
        SyntaxRule::new("a", Syntax::Sequence(vec![lit("x"); half])),
        SyntaxRule::new("b", Syntax::Sequence(vec![rule("a"); half])),
    ];
    let drawing = drawn(&SyntaxDiagram::new(Grammar::new(rules).unwrap()));
    let told = drawing.parts().iter().map(|p| p.detail.chars().count());
    assert_eq!(told.max(), Some(301));
    // Each word is measured once, however deep it stands.
    let deep = (0..20).fold(lit("x"), |part, _| {
        Syntax::Sequence(vec![part.repeated_with(lit(",")), rule("a")])
    });
    let asked = std::cell::Cell::new(0);
    let grammar = Grammar::new(vec![SyntaxRule::new("a", deep)]).unwrap();
    let _ = grammar.places(Some(300.0), |text, kind| {
        asked.set(asked.get() + 1);
        letters(text, kind)
    });
    assert_eq!(asked.get(), 3);
}

#[test]
fn the_largest_grammars_are_drawn_whole() {
    let many = MOST_SYNTAX_PARTS - 1;
    let of = |part: Syntax, count: usize| vec![part; count];
    for body in [
        Syntax::Choice(of(lit("x"), many)),
        Syntax::Sequence(of(lit("x"), many)),
        Syntax::Sequence(of(lit("x").optional(), many / 2)),
        Syntax::Sequence(of(lit("x").repeated_with(lit(",")), many / 3)),
        Syntax::Choice(of(rule("x").times(3), many / 2)),
        Syntax::Choice(of(Syntax::Nothing, many)),
    ] {
        let grammar = Grammar::new(vec![SyntaxRule::new("a", body)]).unwrap();
        for room in [300.0, 1e9] {
            assert!(!drawn(&SyntaxDiagram::new(grammar.clone()).room(room)).is_cut());
        }
    }
}

fn drawn(diagram: &SyntaxDiagram) -> Drawing {
    let measure = |text: &str, _| [text.chars().count() as f32 * 7.0, 16.0];
    let number = |value: f64, _| format!("{value}");
    let mut pen = Sketch::new(&measure, &number, Spacing::default());
    diagram.sketch(&mut pen);
    pen.finish()
}

#[test]
fn each_box_and_each_name_is_a_part_that_tells_its_rule() {
    let diagram = SyntaxDiagram::new(parse(NUMBER));
    let drawing = drawn(&diagram);
    let parts = drawing.parts();
    let names: Vec<_> = parts.iter().take(8).map(|p| p.name.as_str()).collect();
    let first = ["unsigned number", "unsigned integer", "\".\"", "digit"];
    assert_eq!(names[..4], first);
    assert_eq!(names[4..], ["\"E\"", "\"+\"", "\"-\"", "unsigned integer"]);
    for part in parts {
        let rule = diagram.rule_at(&part.id);
        let letters = part.name.starts_with('"');
        assert_eq!(rule, (!letters).then_some(part.name.as_str()));
        let told = if letters { "" } else { part.name.as_str() };
        assert!(part.detail.starts_with(told), "{}", part.detail);
    }
    assert_eq!(parts[3].detail, r#"digit = "0" | "1" | "2""#);
    let digit = diagram.part_of("digit").unwrap();
    assert_eq!(diagram.rule_at(&digit), Some("digit"));
    assert_eq!(diagram.part_of("letter"), None);
    for odd in ["", "9", "0.99", "0.x", "x", "-1", "0.1.1"] {
        assert_eq!(diagram.rule_at(&Id::new(odd)), None, "{odd}");
    }
    assert_eq!(drawing.summary(), "Rules: 3");
}

#[test]
fn boxes_differ_in_their_form_and_a_count_is_written() {
    let drawing = drawn(&SyntaxDiagram::new(parse("a = 'x', b, ? words ?, 3 * c;")));
    let kinds = drawing.marks().iter().filter_map(|mark| match mark {
        Mark::Box { radius, .. } => Some(*radius),
        Mark::Outline { points, .. } => Some(points.len() as f32),
        _ => None,
    });
    assert_eq!(kinds.collect::<Vec<_>>(), [14.0, 2.0, 8.0, 2.0]);
    let mut words = drawing.marks().iter().filter_map(|mark| match mark {
        Mark::Text { words, .. } => Some(words.as_str()),
        _ => None,
    });
    assert_eq!(words.next_back(), Some("3\u{202f}×"));
    assert!(!drawing.is_cut());
}

#[test]
fn a_drawing_follows_the_width_of_its_pane() {
    let measure = |text: &str, _| [text.chars().count() as f32 * 7.0, 16.0];
    let number = |value: f64, _| format!("{value}");
    let width = |diagram: SyntaxDiagram, pane: f32| {
        let mut pen = Sketch::new(&measure, &number, Spacing::default()).within(pane);
        diagram.sketch(&mut pen);
        let drawing = pen.finish();
        (drawing.size()[0], drawing.follows_room())
    };
    let diagram = SyntaxDiagram::new(parse(NUMBER));
    let (narrow, follows) = width(diagram.clone(), 328.0);
    assert!(narrow <= 328.0 && follows);
    let (wide, follows) = width(diagram.clone().on_one_line(), 328.0);
    assert!(wide > 600.0 && !follows);
    assert!(width(diagram.room(500.0), 328.0).0 > 328.0);
}

#[test]
fn a_name_without_a_rule_is_drawn_and_told() {
    let grammar = parse("a = b, a;");
    assert_eq!(grammar.unknown(), ["b"]);
    let drawing = drawn(&SyntaxDiagram::new(grammar));
    assert_eq!(drawing.parts()[1].detail, "a rule that is not here");
    assert_eq!(drawing.summary(), "Rules: 1");
}
