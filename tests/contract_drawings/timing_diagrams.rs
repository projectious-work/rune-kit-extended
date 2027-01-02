//! `timing-diagrams@v1`, signals over time and their text in WaveJSON. A mark is read as the edge between what
//! was given before it and what follows; a delay above zero as later.

use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::drawing::{
    Clock, Dash, Drawing, MOST_PIECES, MOST_ROWS, MOST_TEXT, MOST_TIME, MOST_TIMING_LINKS, Mark,
    Picture, TimingDiagram, TimingLink, TimingRow, TimingSignal, WaveError, WaveFault,
};

use crate::pen::{self, Rect, area, code, drawn, id, said, texts};
use crate::support;
use crate::window;

fn signal(name: &str) -> TimingSignal {
    TimingSignal::new(name, name.to_uppercase())
}

fn diagram(signals: Vec<TimingSignal>, links: Vec<TimingLink>) -> TimingDiagram {
    let rows = signals.into_iter().map(TimingRow::from).collect();
    TimingDiagram::new(rows, links).unwrap()
}

fn one(signal: TimingSignal) -> Result<TimingDiagram, ModelError> {
    TimingDiagram::new(vec![signal.into()], vec![])
}

/// The numbers that a text says.
fn numbers(words: &str) -> Vec<f64> {
    let parts = words.split(|c: char| !c.is_ascii_digit() && c != '.');
    parts
        .filter_map(|part| part.trim_matches('.').parse().ok())
        .collect()
}

fn says(words: &str, number: f64) -> bool {
    numbers(words).iter().any(|n| (n - number).abs() < 1e-6)
}

/// `TMD-010`.
#[test]
fn tmd010_wrong_diagrams_are_refused_with_a_code() {
    let of = |rows: Vec<TimingRow>, links| code(TimingDiagram::new(rows, links));
    let high = |name: &str| signal(name).high(1.0);
    assert_eq!(
        of(vec![high("a").into(), high("a").into()], vec![]),
        "duplicate_id"
    );
    let marked = || high("a").mark("m").low(1.0);
    assert_eq!(of(vec![marked().mark("m").into()], vec![]), "duplicate_id");
    let other = high("b").mark("m").low(1.0);
    assert_eq!(
        of(vec![marked().into(), other.into()], vec![]),
        "duplicate_id"
    );
    for (from, to) in [("m", "x"), ("x", "m")] {
        for link in [
            TimingLink::new("l", from, to),
            TimingLink::measure("l", from, to),
        ] {
            assert_eq!(of(vec![marked().into()], vec![link]), "unknown_id");
        }
    }
    let both = marked().high(1.0).mark("n").low(1.0);
    let twice = vec![
        TimingLink::new("l", "m", "n"),
        TimingLink::new("l", "n", "m"),
    ];
    assert_eq!(of(vec![both.into()], twice), "duplicate_id");
    for length in [0.0, -1.0] {
        assert_eq!(code(one(signal("a").high(length))), "invalid_domain");
        assert_eq!(code(one(signal("a").value("v", length))), "invalid_domain");
        let clock = Clock::rising(2).period(length);
        assert_eq!(code(one(signal("a").clock(clock))), "invalid_domain");
    }
    for length in [f32::NAN, f32::INFINITY] {
        assert_eq!(code(one(signal("a").low(length))), "non_finite");
        assert_eq!(code(one(signal("a").high(1.0).delay(length))), "non_finite");
    }
    let group = || TimingRow::Group("G".to_owned());
    assert_eq!(
        of(vec![group(), high("a").into()], vec![]),
        "invalid_domain"
    );
    assert_eq!(
        of(vec![group(), high("a").into(), TimingRow::End], vec![]),
        "accepted"
    );
    let open = vec![group(), group(), high("a").into(), TimingRow::End];
    assert_eq!(of(open, vec![]), "invalid_domain", "one of two has no end");
}

fn pieces(count: usize, steps: f32) -> TimingSignal {
    (0..count).fold(signal("a"), |signal, n| {
        if n % 2 == 0 {
            signal.high(steps)
        } else {
            signal.low(steps)
        }
    })
}

/// `TMD-011`: each limit exactly, and one more.
#[test]
fn tmd011_more_than_a_limit_is_refused() {
    assert_eq!(
        (MOST_ROWS, MOST_PIECES, MOST_TIMING_LINKS),
        (500, 10_000, 200)
    );
    let rows = |count: usize| {
        let all = (0..count).map(|n| signal(&format!("s{n}")).high(1.0).into());
        code(TimingDiagram::new(all.collect(), vec![]))
    };
    assert_eq!((rows(500), rows(501)), ("accepted", "limit_exceeded"));
    assert_eq!(code(one(pieces(10_000, 0.5))), "accepted");
    assert_eq!(code(one(pieces(10_001, 0.25))), "limit_exceeded");
    let halves = |more: usize| {
        let other = pieces(5_000 + more, 0.5);
        let rest = (0..5_000).fold(signal("b"), |signal, _| signal.value("v", 0.5));
        code(TimingDiagram::new(vec![other.into(), rest.into()], vec![]))
    };
    assert_eq!((halves(0), halves(1)), ("accepted", "limit_exceeded"));
    let links = |count: usize| {
        let signal = signal("a").low(1.0).mark("m").high(1.0).mark("n").low(1.0);
        let links = (0..count).map(|n| TimingLink::measure(n.to_string(), "m", "n"));
        code(TimingDiagram::new(vec![signal.into()], links.collect()))
    };
    assert_eq!((links(200), links(201)), ("accepted", "limit_exceeded"));
}

/// `TMD-011`: 5,000 steps, whether they come from a level or from a clock. A clock that would take all
/// memory is refused at once.
#[test]
fn tmd011_time_ends_after_5000_steps() {
    #[allow(clippy::float_cmp)]
    {
        assert_eq!(MOST_TIME, 5_000.0);
    }
    assert_eq!(code(one(signal("a").high(5_000.0))), "accepted");
    assert_eq!(code(one(signal("a").high(5_001.0))), "limit_exceeded");
    let clock = |count| code(one(signal("a").clock(Clock::rising(count))));
    assert_eq!(clock(5_001), "limit_exceeded");
    assert_eq!(clock(u32::MAX), "limit_exceeded");
}

/// `TMD-012`: 500 signals with 20 levels and values each, 5,000 steps and 200 links.
#[test]
fn tmd012_the_largest_diagram_is_drawn_whole() {
    let signals = (0..500).map(|n| {
        let signal = (0..10).fold(signal(&format!("s{n}")), |signal, _| {
            signal.high(250.0).value("v", 250.0)
        });
        // Each of the first 200 signals has an edge that is marked at its end.
        if n < 200 {
            signal.mark(format!("m{n}"))
        } else {
            signal
        }
    });
    let links = (0..200).map(|n| {
        let (from, to) = (format!("m{n}"), format!("m{}", (n + 1) % 200));
        TimingLink::new(format!("l{n}"), from, to)
    });
    let drawing = drawn(&diagram(signals.collect(), links.collect()));
    pen::assert_whole(&drawing, 500 + 5_000 + 200);
}

/// `TMD-020`: low for 20, high for 30 nanoseconds, then a value of 10.
#[test]
fn tmd020_parts_say_their_levels_and_times() {
    let made = |first_low: bool| {
        let a = signal("a");
        let a = if first_low {
            a.low(2.0).mark("m").high(3.0)
        } else {
            a.high(2.0).mark("m").low(3.0)
        };
        let b = signal("b").low(5.0).mark("n").value("DATA", 1.0);
        diagram(
            vec![a, b],
            vec![TimingLink::new("l", "m", "n").words("causes")],
        )
    };
    let drawing = drawn(&made(true).step(10.0, "ns"));
    let words = said(pen::part(&drawing, "a"));
    assert!(
        words.contains('A') && words.contains("ns") && says(&words, 20.0),
        "{words}"
    );
    let other = drawn(&made(false).step(10.0, "ns"));
    assert_ne!(
        words,
        said(pen::part(&other, "a")),
        "high and low sound alike"
    );
    let value = said(pen::part(&drawing, "b/1"));
    assert!(value.contains("DATA") && value.contains("ns"), "{value}");
    assert!(says(&value, 50.0) || says(&value, 10.0), "{value}");
    let link = said(pen::part(&drawing, "l"));
    assert!(link.contains("causes"), "{link}");
    let steps = said(pen::part(&drawn(&made(true)), "a"));
    assert!(says(&steps, 2.0) && !steps.contains("ns"), "{steps}");
    pen::assert_german(&made(true));
}

/// `TMD-020`: one step takes 100 units, so that no time is mistaken for the number of what is left out. Read
/// as: twelve levels are said, and of more than that all others are left out.
#[test]
fn tmd020_more_than_twelve_levels_say_how_many_are_left_out() {
    for (levels, left) in [(13, 1.0), (15, 3.0), (40, 28.0)] {
        let diagram = one(pieces(levels, 1.0)).unwrap().step(100.0, "ns");
        let words = said(pen::part(&drawn(&diagram), "a"));
        assert!(says(&words, left), "{left} is not in {words}");
    }
    let twelve = one(pieces(12, 1.0)).unwrap().step(100.0, "ns");
    let words = said(pen::part(&drawn(&twelve), "a"));
    assert!(says(&words, 1_100.0), "the last level is left out: {words}");
}

/// `TMD-020`: a clock of 50 periods says no more numbers than one of 5.
#[test]
fn tmd020_a_clock_is_said_as_one_thing() {
    let of = |clock: Clock| {
        let drawing = drawn(&one(signal("c").clock(clock)).unwrap());
        assert_eq!(drawing.parts().len(), 1);
        said(pen::part(&drawing, "c"))
    };
    let (short, long) = (of(Clock::rising(5)), of(Clock::rising(50)));
    assert_eq!(
        numbers(&short).len(),
        numbers(&long).len(),
        "{short}; {long}"
    );
    assert!(numbers(&long).len() <= 4, "{long}");
}

/// `TMD-020` and `TMD-030`, TJ1.2.
#[test]
fn tmd020_journey_1_a_measure_is_selected_and_heard() {
    let parts = ["a", "b", "b/1", "t"].map(str::to_owned);
    let mut rt = window::open(memory().step(10.0, "ns"), (900.0, 600.0));
    window::assert_all_reached(&mut rt, &parts);
    rt.state.state.select(Some(&id("t")));
    support::settle(&mut rt);
    let line = window::line_below(&rt);
    assert!(says(&line, 40.0) && line.contains("ns"), "{line}");
}

/// The address is there after one step, the data four steps later.
fn memory() -> TimingDiagram {
    let address = signal("a").low(1.0).mark("m").high(6.0);
    let data = signal("b").floating(5.0).mark("n").value("D", 2.0);
    diagram(
        vec![address, data],
        vec![TimingLink::measure("t", "m", "n")],
    )
}

/// Six values of one step each, to find the place of each time.
fn ruler() -> TimingSignal {
    (0..6).fold(signal("r"), |signal, n| signal.value(n.to_string(), 1.0))
}

fn start(drawing: &Drawing, value: &str) -> f32 {
    area(drawing, value)[0]
}

/// `TMD-021`, TJ1.1: three steps are one value in the one signal, two in another, and an edge in the third.
#[test]
fn tmd021_journey_1_the_same_time_is_at_the_same_place() {
    let a = signal("a").value("x", 3.0).value("y", 3.0);
    let b = signal("b").value("u", 2.0).value("v", 1.0).value("w", 3.0);
    let c = signal("c").low(3.0).high(3.0);
    let drawing = drawn(&diagram(vec![ruler(), a, b, c], vec![]));
    let at = start(&drawing, "r/4");
    assert!((start(&drawing, "a/2") - at).abs() < 1.0);
    assert!((start(&drawing, "b/3") - at).abs() < 1.0);
    assert!((pen::right(area(&drawing, "b/2")) - pen::right(area(&drawing, "r/3"))).abs() < 1.0);
    // The level changes there, within the slope of an edge.
    let wide = start(&drawing, "r/5") - at;
    let (before, after) = (
        level(&drawing, "c", at - wide / 3.0),
        level(&drawing, "c", at + wide / 3.0),
    );
    assert!(before.0 > after.0 + 2.0, "low stands lower than high");
}

/// `TMD-021`: an upright line through all signals at each of the five times within the diagram.
#[test]
fn tmd021_each_step_has_a_line() {
    let drawing = drawn(&diagram(vec![ruler(), signal("b").low(6.0)], vec![]));
    let wide = start(&drawing, "r/2") - start(&drawing, "r/1");
    let (top, low) = (area(&drawing, "r/1"), area(&drawing, "b"));
    let lines: Vec<Rect> = pen::strokes(&drawing)
        .into_iter()
        .map(|(points, _)| pen::bounds(points))
        .filter(|rect| {
            rect[2] < 0.5
                && rect[1] <= pen::middle(top)[1]
                && pen::bottom(*rect) >= pen::middle(low)[1]
        })
        .collect();
    for n in 2..=6 {
        let at = start(&drawing, &format!("r/{n}"));
        let near = lines.iter().any(|rect| (rect[0] - at).abs() < wide * 0.2);
        assert!(near, "no line at the start of step {n}");
    }
}

/// `TMD-022`: one step of the first value is before the start, so one is left.
#[test]
fn tmd022_what_a_delay_moves_before_the_start_is_cut_off() {
    let moved = |delay: f32| {
        let a = signal("a").value("x", 2.0).value("y", 2.0).delay(delay);
        drawn(&diagram(vec![ruler(), a], vec![]))
    };
    let drawing = moved(-1.0);
    assert!((start(&drawing, "a/1") - start(&drawing, "r/1")).abs() < 1.5);
    assert!((start(&drawing, "a/2") - start(&drawing, "r/2")).abs() < 1.5);
    let later = moved(1.0);
    assert!((start(&later, "a/2") - start(&later, "r/4")).abs() < 1.5);
}

/// `TMD-023`: a value of 20 letters has room in its step; one of 1,000 letters is shortened.
#[test]
fn tmd023_a_step_is_as_wide_as_its_values_need() {
    let of = |words: &str| drawn(&one(signal("a").value(words, 1.0).low(1.0)).unwrap());
    let (small, wide) = (of("x"), of(&"w".repeat(20)));
    assert!(pen::shows(&wide, &"w".repeat(20)));
    let long = "w".repeat(1_000);
    let huge = of(&long);
    let size = |drawing: &Drawing| area(drawing, "a/1")[2];
    assert!(size(&small) < size(&wide));
    assert!(size(&huge) < 1_000.0 * 6.0, "a step has a limit");
    assert!(!pen::shows(&huge, &long));
    assert!(said(pen::part(&huge, "a/1")).contains(&long));
    let shown = texts(&huge);
    let (words, rect) = shown
        .iter()
        .find(|(words, _)| words.contains("ww"))
        .expect("the rest");
    assert!(words.len() < 1_000);
    assert!(pen::encloses(pen::grown(area(&huge, "a/1"), 1.0), *rect));
}

/// Height and dash of the level line of a signal at a place.
fn level(drawing: &Drawing, signal: &str, x: f32) -> (f32, Dash) {
    let room = area(drawing, signal);
    let pieces = pen::strokes(drawing)
        .into_iter()
        .flat_map(|(points, stroke)| points.windows(2).map(move |p| ([p[0], p[1]], stroke.dash)));
    let mut found = pieces.filter(|([a, b], _)| {
        (a[1] - b[1]).abs() < 0.5
            && a[0].min(b[0]) <= x
            && a[0].max(b[0]) >= x
            && a[1] >= room[1] - 2.0
            && a[1] <= pen::bottom(room) + 2.0
    });
    let (piece, dash) = found
        .next()
        .unwrap_or_else(|| panic!("{signal} has no line at {x}"));
    (piece[0][1], dash)
}

/// `TMD-024`: the drawing of an unknown level has a filled area; a floating one stands between high and low;
/// a pulled one is a broken line.
#[test]
fn tmd024_levels_are_told_apart_without_color() {
    let a = signal("a")
        .high(1.0)
        .floating(1.0)
        .low(1.0)
        .pulled_up(1.0)
        .pulled_down(1.0)
        .unknown(1.0);
    let drawing = drawn(&diagram(vec![ruler(), a], vec![]));
    let at = |n: usize| pen::middle(area(&drawing, &format!("r/{n}")))[0];
    let [high, floating, low, up, down] = [1, 2, 3, 4, 5].map(|n| level(&drawing, "a", at(n)));
    assert!(high.0 + 2.0 < floating.0 && floating.0 + 2.0 < low.0);
    assert!(high.1 == Dash::Solid && low.1 == Dash::Solid);
    assert!(up.1 != Dash::Solid && down.1 != Dash::Solid);
    assert!(up.0 < down.0);
    let row = area(&drawing, "a");
    let middle = [at(6), pen::middle(row)[1]];
    let fills = |x: f32| {
        let shapes = pen::shapes(&drawing).into_iter();
        shapes
            .filter(|(points, paint)| paint.fill.is_some() && pen::inside([x, middle[1]], points))
            .count()
    };
    assert!(
        fills(at(6)) > fills(at(1)),
        "nothing fills an unknown level"
    );
}

/// `TMD-030`: three measures at the same time between the first two of three signals.
#[test]
fn tmd030_measures_stand_below_the_lower_signal_and_apart() {
    let a = signal("a").low(1.0).mark("m").high(5.0);
    let b = signal("b").low(4.0).mark("n").high(1.0).mark("o").low(1.0);
    let links = vec![
        TimingLink::measure("t1", "m", "n").words("first"),
        TimingLink::measure("t2", "m", "o").words("second"),
        TimingLink::measure("t3", "n", "m").words("third"),
    ];
    let drawing = drawn(&diagram(vec![a, b, ruler()], links));
    let upper = pen::bottom(area(&drawing, "b"));
    let lower = area(&drawing, "r/1")[1];
    let areas = ["t1", "t2", "t3"].map(|name| (name.to_owned(), area(&drawing, name)));
    for (name, rect) in &areas {
        let middle = pen::middle(*rect)[1];
        assert!(
            middle > upper - 1.0 && middle < lower,
            "{name} is elsewhere"
        );
    }
    pen::assert_apart(&areas);
    for pair in areas.windows(2) {
        assert!((pen::middle(pair[0].1)[1] - pen::middle(pair[1].1)[1]).abs() > 2.0);
    }
    pen::assert_apart(&texts(&drawing));
}

/// `TMD-031`: from step 1 to step 5 are four steps, here of 10 nanoseconds.
#[test]
fn tmd031_a_measure_without_words_says_the_time() {
    let shown = |diagram: &TimingDiagram| {
        let drawing = drawn(diagram);
        let all: Vec<_> = texts(&drawing)
            .into_iter()
            .map(|(words, _)| words)
            .collect();
        all
    };
    let words = shown(&memory().step(10.0, "ns"));
    assert!(
        words.iter().any(|w| says(w, 40.0) && w.contains("ns")),
        "{words:?}"
    );
    let words = shown(&memory());
    assert!(words.iter().any(|w| says(w, 4.0)), "{words:?}");
}

/// A cause in the first signal and its effect in the last one, with values between them.
fn cause(from: f32, to: f32, between: TimingSignal) -> TimingDiagram {
    let edge = |name: &str, at: f32, mark: &str| signal(name).low(at).mark(mark).high(10.0 - at);
    let link = TimingLink::new("l", "m", "n").words("causes");
    diagram(
        vec![edge("a", from, "m"), between, edge("b", to, "n")],
        vec![link],
    )
}

/// `TMD-032`: an arrow to a later edge comes from the left and one to an earlier edge from the right.
#[test]
fn tmd032_an_arrow_ends_at_the_near_side_of_its_edge() {
    for (from, to) in [(2.0, 8.0), (8.0, 2.0)] {
        let between = (0..10).fold(signal("r"), |s, n| s.value(n.to_string(), 1.0));
        let drawing = drawn(&cause(from, to, between));
        let arrows = pen::arrows(&drawing);
        assert_eq!(arrows.len(), 1);
        let end = *arrows[0].last().unwrap();
        let row = pen::grown(area(&drawing, "b"), 2.0);
        assert!(end[1] >= row[1] && end[1] <= pen::bottom(row), "{end:?}");
        // The edge lies where step `to` begins, which is the value with the next number.
        let edge = start(&drawing, if to > from { "r/9" } else { "r/3" });
        let before = if to > from {
            edge - end[0]
        } else {
            end[0] - edge
        };
        assert!(
            (-1.5..20.0).contains(&before),
            "{before} points before the edge"
        );
    }
}

/// `TMD-032`: values fill the time near the cause, then near the effect; the other half is free for the arrow.
#[test]
fn tmd032_an_arrow_keeps_clear_of_values() {
    let early = signal("v").low(1.2).value("VALUE", 2.8).low(6.0);
    let late = signal("v").low(6.0).value("VALUE", 2.8).low(1.2);
    for between in [early, late] {
        let drawing = drawn(&cause(1.0, 9.0, between));
        let arrow = &pen::arrows(&drawing)[0];
        assert!(
            !pen::enters(arrow, area(&drawing, "v/1")),
            "it crosses the value"
        );
        pen::assert_apart(&texts(&drawing));
        let words = pen::text(&drawing, "causes");
        assert!(!pen::overlap(words, area(&drawing, "v/1")));
    }
}

/// `TMD-032`: curved without a word, in one direction if it is asked to be straight.
#[test]
fn tmd032_an_arrow_is_curved() {
    let of = |link: TimingLink| {
        let a = signal("a").low(1.0).mark("m").high(5.0);
        let b = signal("b").low(5.0).mark("n").high(1.0);
        let drawing = drawn(&diagram(vec![a, b], vec![link]));
        let arrow = pen::arrows(&drawing).remove(0);
        let chord = [arrow[0], arrow[arrow.len() - 1]];
        arrow
            .iter()
            .map(|p| pen::away(*p, &chord))
            .fold(0.0, f32::max)
    };
    assert!(of(TimingLink::new("l", "m", "n")) > 1.0);
    assert!(of(TimingLink::new("l", "m", "n").straight()) < 0.5);
}

const WAVE: &str = r#"
{ // the text of a stranger
  signal: [
    {name: 'clk', wave: 'p.....'},
    {"name": "bus", "wave": "x.34.x", data: "head body",},
    {},
    ['Group', {name: 'req', wave: '0.1..0', node: '..a..b'},
      /* a comment
         of two lines */
      {name: 'ack', wave: '1|.0z1', phase: 0.5, node: '.....c'}],
    {name: 'slow', wave: 'ud0', period: 2},
  ],
  edge: ['a~>b cause', 'a+b 30 ns', 'a->x nowhere'],
  head: {text: 'Title'}, foot: {text: 'Note'},
}
"#;

fn wave(text: &str) -> TimingDiagram {
    TimingDiagram::from_wavejson(text).unwrap_or_else(|error| panic!("{error:?}"))
}

/// `TMD-040`, TJ2.1: names without quotes, single quotes, comments and a comma after the last value. What is
/// read says the same as the signals made by hand. An edge to a mark that is not there is left out.
#[test]
fn tmd040_journey_2_wavejson_is_read() {
    let drawing = drawn(&wave(WAVE));
    for words in [
        "clk", "bus", "Group", "req", "ack", "slow", "head", "body", "cause", "30 ns", "Title",
        "Note",
    ] {
        assert!(pen::shows(&drawing, words), "{words} is missing");
    }
    for part in [
        "signal-1",
        "signal-2",
        "signal-2/1",
        "signal-2/2",
        "link-1",
        "link-2",
    ] {
        pen::part(&drawing, part);
    }
    assert!(
        !texts(&drawing)
            .iter()
            .any(|(words, _)| words.contains("nowhere"))
    );
    assert!((wave(WAVE).steps() - 6.0).abs() < 1e-3);
}

/// `TMD-040`: each sign of the notation, against the same signal made with the constructors.
#[test]
fn tmd040_the_signs_of_wavejson_are_levels() {
    let new = |name: &str| TimingSignal::new("signal-1", name);
    let detail = |diagram: &dyn Picture| said(pen::part(&drawn(diagram), "signal-1"));
    for (wave, wanted) in [
        (
            "01.zx",
            new("s").low(1.0).high(2.0).floating(1.0).unknown(1.0),
        ),
        (
            "lhud",
            new("s").low(1.0).high(1.0).pulled_up(1.0).pulled_down(1.0),
        ),
        ("0?1", new("s").low(1.0).unknown(1.0).high(1.0)),
    ] {
        let text = format!("{{signal: [{{name: 's', wave: '{wave}'}}]}}");
        let wanted = detail(&one(wanted).unwrap());
        assert_eq!(detail(&self::wave(&text)), wanted, "{wave}");
    }
    let text = "{signal: [{name: 's', wave: '01', period: 2}]}";
    let wanted = detail(&one(new("s").low(2.0).high(2.0)).unwrap());
    assert_eq!(detail(&wave(text)), wanted, "a period of two steps");
    // A phase moves to the left, as in WaveDrom.
    let text = "{signal: [{name: 's', wave: '0.1.', phase: 1}]}";
    let wanted = detail(&one(new("s").low(2.0).high(2.0).delay(-1.0)).unwrap());
    assert_eq!(detail(&wave(text)), wanted, "a phase of one step");
    let text = "{signal: [{name: 's', wave: '=.2', data: ['one', 'two']}]}";
    let drawing = drawn(&wave(text));
    for (part, words) in [("signal-1/1", "one"), ("signal-1/2", "two")] {
        assert!(said(pen::part(&drawing, part)).contains(words));
    }
    let wide = |part: &str| area(&drawing, part)[2];
    assert!(
        wide("signal-1/1") > 1.5 * wide("signal-1/2"),
        "two steps and one"
    );
}

/// `TMD-040`: p, n, P and N are clocks of one step for each sign, the large ones with arrows.
#[test]
fn tmd040_the_signs_of_clocks_are_read() {
    let of = |wave: &str| {
        let text = format!("{{signal: [{{name: 's', wave: '{wave}'}}]}}");
        drawn(&self::wave(&text))
    };
    let (rising, falling) = (
        || Clock::rising(3).period(1.0),
        Clock::falling(3).period(1.0),
    );
    for (wave, clock) in [
        ("p..", rising()),
        ("n..", falling),
        ("P..", rising().arrows()),
        ("N..", falling.arrows()),
    ] {
        let signal = TimingSignal::new("signal-1", "s").clock(clock);
        let wanted = drawn(&one(signal).unwrap());
        let words = |drawing: &Drawing| said(pen::part(drawing, "signal-1"));
        assert_eq!(words(&of(wave)), words(&wanted), "{wave}");
    }
    let looks = ["p..", "n..", "P..", "N.."].map(|wave| format!("{:?}", of(wave).marks()));
    for (n, look) in looks.iter().enumerate() {
        assert!(!looks[n + 1..].contains(look), "two clocks look alike");
    }
}

/// `TMD-040` with `[wavejson]`: tick and tock count from the number that they give, and a scale of two makes each
/// step twice as wide.
#[test]
fn tmd040_numbers_of_steps_and_their_width_are_read() {
    let of = |more: &str| {
        let text = format!("{{signal: [{{name: 's', wave: '=.'}}]{more}}}");
        drawn(&self::wave(&text))
    };
    let plain = of("");
    for more in [", head: {tick: 70}", ", head: {tock: 70}"] {
        let drawing = of(more);
        for number in ["70", "71"] {
            assert!(pen::shows(&drawing, number), "no {number} with {more}");
            assert!(!pen::shows(&plain, number));
        }
    }
    let wide = |drawing: &Drawing| area(drawing, "signal-1/1")[2];
    let double = of(", config: {hscale: 2}");
    let times = wide(&double) / wide(&plain);
    assert!((times - 2.0).abs() < 0.3, "{times} times as wide");
}

/// `TMD-040`: a gap takes its step and can be seen.
#[test]
fn tmd040_a_gap_is_read() {
    let of = |wave: &str| self::wave(&format!("{{signal: [{{name: 's', wave: '{wave}'}}]}}"));
    let (gap, plain) = (of("0|1"), of("0.1"));
    assert!((gap.steps() - 3.0).abs() < 1e-3);
    assert_ne!(drawn(&gap).marks(), drawn(&plain).marks());
}

fn fault(text: &str) -> WaveError {
    TimingDiagram::from_wavejson(text)
        .err()
        .unwrap_or_else(|| panic!("{text:?} was read"))
}

/// `TMD-041`, TJ2.2: the sign `!` stands in the second line; lines and columns count from 1.
#[test]
fn tmd041_journey_2_a_fault_is_told_with_its_place_and_no_content() {
    let second = "  {name: 'secret', wave: '01' ! }";
    let error = fault(&format!("{{signal: [\n{second}\n]}}"));
    assert_eq!(error.fault, WaveFault::Syntax);
    assert_eq!(
        (error.line, error.column),
        (2, second.find('!').unwrap() + 1)
    );
    assert!(!format!("{error:?}").contains("secret"));
    let error = fault("{signal: [\n  {name: 'secret', wave: '01'");
    assert_eq!((error.fault.clone(), error.line), (WaveFault::End, 2));
    assert!(!format!("{error:?}").contains("secret"));
}

/// `TMD-041` and `TMD-011`: the limits of a text. Objects and lists within each other count as its depth; the
/// contract leaves open whether the outermost one counts, so the exact border is not tested.
#[test]
fn tmd041_a_text_has_limits() {
    assert_eq!(MOST_TEXT, 1_048_576);
    let limited = |text: &str| matches!(fault(text).fault, WaveFault::Limit(_));
    let small = "{signal: [{name: 's', wave: '01'}]}";
    let padded = |bytes: usize| format!("{small}{}", " ".repeat(bytes - small.len()));
    assert!(TimingDiagram::from_wavejson(&padded(MOST_TEXT)).is_ok());
    assert!(limited(&padded(MOST_TEXT + 1)));
    let data = |count: usize| {
        let data = vec!["'d'"; count].join(",");
        format!("{{signal: [{{name: 's', wave: '=', data: [{data}]}}]}}")
    };
    assert!(TimingDiagram::from_wavejson(&data(49_900)).is_ok());
    assert!(limited(&data(50_001)));
    let deep = |groups: usize| {
        let (open, close) = ("['g',".repeat(groups), "]".repeat(groups));
        format!("{{signal: [{open} {{name: 's', wave: '01'}} {close}]}}")
    };
    assert!(TimingDiagram::from_wavejson(&deep(10)).is_ok());
    assert!(limited(&deep(17)));
    assert!(limited(&"[".repeat(200_000)), "nothing overflows");
    let long = "0".repeat(5_001);
    let error = fault(&format!("{{signal: [{{name: 's', wave: '{long}'}}]}}"));
    assert!(matches!(
        &error.fault,
        WaveFault::Limit(_) | WaveFault::Refused(ModelError::LimitExceeded { .. })
    ));
}

/// `TMD-041`: every beginning of a text, and the text with a strange sign at each place.
#[test]
fn tmd041_no_text_stops_the_application() {
    let ends = WAVE.char_indices().map(|(at, _)| at);
    for at in ends {
        let _ = TimingDiagram::from_wavejson(&WAVE[..at]);
        for sign in ["\u{0}", "{", "]", "'", "\\", "é", "/*", "-1e999"] {
            let text = format!("{}{sign}{}", &WAVE[..at], &WAVE[at..]);
            let _ = TimingDiagram::from_wavejson(&text);
        }
    }
    for text in [
        "",
        "null",
        "[]",
        "{}",
        "{signal: 5}",
        "{signal: [5]}",
        "{signal: [{wave: 7}]}",
    ] {
        if let Ok(diagram) = TimingDiagram::from_wavejson(text) {
            drawn(&diagram);
        }
    }
}

/// Titles, notes, numbers of steps and lines through all signals are drawn where asked for (`interfaces.toml`);
/// the lines are named in `TMD-021`.
#[test]
fn tmd021_times_can_be_numbered() {
    let plain = || diagram(vec![signal("a").low(3.0)], vec![]);
    let drawing = drawn(
        &plain()
            .title("Title")
            .note("Note")
            .numbered(7)
            .guide(1.5, "here"),
    );
    for words in ["Title", "Note", "here", "7", "8", "9"] {
        assert!(pen::shows(&drawing, words), "{words} is missing");
    }
    let marks = drawing.marks().iter();
    assert!(marks.filter(|m| matches!(m, Mark::Line { .. })).count() > 3);
    assert!(!pen::shows(&drawn(&plain()), "8"));
}
