//! `timing-diagrams@v1`: signals over time and bit fields from outside of the crate.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "drawings")]

use std::cell::RefCell;

use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::drawing::{
    Area, BitFields, Clock, Drawing, Field, MOST_TEXT, Mark, Picture, Sketch, Spacing,
    TimingDiagram, TimingLink, TimingRow, TimingSignal, Tone, Type, WaveFault,
};
use rune_kit_extended::view::messages::DrawingMessages;

/// A letter is 7 wide and a line 16 high.
fn sketched(picture: &dyn Picture) -> Drawing {
    let measure = |words: &str, _: Type| [words.chars().count() as f32 * 7.0, 16.0];
    let number = |value: f64, _: usize| value.to_string();
    let spoken = RefCell::new(Vec::new());
    let say = |words: &str| {
        spoken.borrow_mut().push(words.to_owned());
        words.to_owned()
    };
    let mut pen = Sketch::new(&measure, &number, Spacing::default()).say(&say);
    picture.sketch(&mut pen);
    let drawing = pen.finish();
    // Whatever a kind says in English, there is a German text for it.
    let german = DrawingMessages::german();
    let known: Vec<_> = german.texts().map(|(english, _)| english).collect();
    for words in spoken.borrow().iter() {
        assert!(known.contains(&words.as_str()), "no German text: {words}");
    }
    drawing
}

fn part(drawing: &Drawing, id: &str) -> (String, [f32; 4]) {
    let part = drawing.parts().iter().find(|p| p.id.as_str() == id);
    let part = part.unwrap();
    (part.detail.clone(), part.area.bounds())
}

/// The box of a text.
fn text(drawing: &Drawing, said: &str) -> Option<[f32; 4]> {
    drawing.marks().iter().find_map(|mark| match mark {
        Mark::Text { rect, words, .. } if words == said => Some(*rect),
        _ => None,
    })
}

fn over(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]
}

fn signals(rows: Vec<TimingSignal>, links: Vec<TimingLink>) -> Result<TimingDiagram, ModelError> {
    TimingDiagram::new(rows.into_iter().map(TimingRow::from).collect(), links)
}

/// `TMD-010`: what is wrong is refused with a code.
#[test]
fn tmd_010_wrong_signals_are_refused() {
    let one = || TimingSignal::new("a", "A");
    let code = |rows, links| signals(rows, links).unwrap_err().code();
    assert_eq!(code(vec![one(), one()], vec![]), "duplicate_id");
    assert_eq!(code(vec![one().high(0.0)], vec![]), "invalid_domain");
    assert_eq!(code(vec![one().high(f32::NAN)], vec![]), "non_finite");
    assert_eq!(code(vec![one().delay(f32::INFINITY)], vec![]), "non_finite");
    assert_eq!(code(vec![one().high(6_000.0)], vec![]), "limit_exceeded");
    // This does not even take the time of so many periods.
    let endless = one().clock(Clock::rising(u32::MAX));
    assert_eq!(code(vec![endless], vec![]), "limit_exceeded");
    let tiny = one().clock(Clock::rising(u32::MAX).period(1.0e-30));
    assert_eq!(code(vec![tiny], vec![]), "limit_exceeded");
    let marks = one().mark("m").high(1.0).mark("m");
    assert_eq!(code(vec![marks], vec![]), "duplicate_id");
    let link = TimingLink::new("l", "here", "there");
    assert_eq!(code(vec![one()], vec![link]), "unknown_id");
    // The value of a signal has an identity of its own.
    let values = vec![one().value("1", 1.0), TimingSignal::new("a/1", "")];
    assert_eq!(code(values, vec![]), "duplicate_id");
    for rows in [vec![TimingRow::End], vec![TimingRow::Group("g".into())]] {
        let error = TimingDiagram::new(rows, vec![]).unwrap_err();
        assert_eq!(error.code(), "invalid_domain");
    }
}

/// `TMD-020`: every level is said with its time, and a clock as one thing.
#[test]
fn tmd_020_a_signal_is_said_in_words() {
    let clock = TimingSignal::new("clock", "Clock").clock(Clock::rising(4));
    let data = TimingSignal::new("data", "Data")
        .active_low()
        .floating(1.0)
        .low(1.0)
        .low(0.5)
        .value("7F", 1.5);
    let diagram = signals(vec![clock, data], vec![]).unwrap().step(10.0, "ns");
    let drawing = sketched(&diagram);
    assert_eq!(
        part(&drawing, "clock").0,
        "clock with 4 periods from 0 to 40 ns"
    );
    let said = "active low; not driven from 0 to 10 ns; low from 10 to 25 ns; 7F from 25 to 40 ns";
    assert_eq!(part(&drawing, "data").0, said);
    assert_eq!(part(&drawing, "data/1").0, "Data from 25 to 40 ns");
    assert_eq!(drawing.summary(), "Signals: 2, length: 40 ns");
}

/// `TMD-021`: signals that begin at the same time do so at the same place.
#[test]
fn tmd_021_the_same_time_is_at_the_same_place() {
    let rows = vec![
        TimingSignal::new("a", "A")
            .value("one", 2.0)
            .value("two", 1.0),
        TimingSignal::new("b", "A longer name")
            .low(1.0)
            .value("one", 1.0)
            .value("two", 1.0),
    ];
    let drawing = sketched(&signals(rows, vec![]).unwrap());
    let (a, b) = (part(&drawing, "a/2").1, part(&drawing, "b/2").1);
    assert!((a[0] - b[0]).abs() < 0.01 && (a[2] - b[2]).abs() < 0.01);
    assert!(b[1] > a[1] + a[3]);
}

/// `TMD-022`: what begins before the start is cut off.
#[test]
fn tmd_022_an_earlier_signal_is_cut() {
    let early = TimingSignal::new("a", "A").high(2.0).low(2.0).delay(-1.0);
    let diagram = signals(vec![early], vec![]).unwrap();
    assert!((diagram.steps() - 3.0).abs() < 1.0e-6);
    let said = part(&sketched(&diagram), "a").0;
    assert_eq!(said, "high from 0 to 1; low from 1 to 3");
}

/// `TMD-023`: a value that is longer than its time is shortened, and its part still says all.
#[test]
fn tmd_023_a_long_value_is_shortened() {
    let long = "a value that is far too long for one step of time";
    let rows = vec![TimingSignal::new("a", "A").value(long, 1.0)];
    let drawing = sketched(&signals(rows, vec![]).unwrap());
    assert_eq!(text(&drawing, long), None);
    let value = part(&drawing, "a/1").1;
    let shown = drawing.marks().iter().find_map(|mark| match mark {
        Mark::Text { rect, words, .. } if words.ends_with('…') => Some(*rect),
        _ => None,
    });
    assert!(shown.unwrap()[2] <= value[2]);
    assert_eq!(drawing.parts()[1].name, long);
}

/// `TMD-030`, `TMD-031`: measures stand below their signals without lying over each other, and say the
/// time where they have no words.
#[test]
fn tmd_030_measures_have_strips_of_their_own() {
    let rows = vec![
        TimingSignal::new("a", "A").low(1.0).mark("up").high(3.0),
        TimingSignal::new("b", "B")
            .low(2.0)
            .mark("first")
            .high(1.0)
            .mark("second")
            .low(1.0),
        TimingSignal::new("c", "C").high(4.0),
    ];
    let links = vec![
        TimingLink::measure("long", "up", "second"),
        TimingLink::measure("short", "first", "up").words("setup"),
        TimingLink::new("cause", "up", "second").words("why"),
    ];
    let diagram = signals(rows, links).unwrap().step(5.0, "ns");
    let drawing = sketched(&diagram);
    let [long, short] = ["long", "short"].map(|id| part(&drawing, id));
    assert!(!over(long.1, short.1) && short.1[1] < long.1[1]);
    let below = part(&drawing, "b").1;
    assert!(short.1[1] >= below[1] + below[3]);
    assert!(part(&drawing, "c").1[1] >= long.1[1] + long.1[3]);
    assert!(text(&drawing, "10 ns").is_some());
    assert_eq!(long.0, "from A at 5 ns to B at 15 ns");
    assert_eq!(part(&drawing, "cause").0, "A at 5 ns leads to B at 15 ns");
}

/// `TMD-032`: an arrow leads past the words of a value between its ends and ends at the near side.
#[test]
fn tmd_032_an_arrow_keeps_clear_of_values() {
    let rows = vec![
        TimingSignal::new("a", "A").low(1.0).mark("from").high(3.0),
        TimingSignal::new("b", "B")
            .unknown(1.0)
            .value("D0", 2.0)
            .unknown(1.0),
        TimingSignal::new("c", "C").low(2.0).mark("to").high(2.0),
    ];
    let links = vec![TimingLink::new("cause", "from", "to")];
    let drawing = sketched(&signals(rows, links).unwrap());
    let part = drawing.parts().iter().find(|p| p.id.as_str() == "cause");
    let Area::Along(line) = &part.unwrap().area else {
        panic!("an arrow is a line");
    };
    let [x, y, w, h] = text(&drawing, "D0").unwrap();
    let hit = |p: &&[f32; 2]| (x..x + w).contains(&p[0]) && (y..y + h).contains(&p[1]);
    assert_eq!(line.iter().find(hit), None);
    let top = part_top(&drawing, "c");
    assert!((line.last().unwrap()[1] - top).abs() < 0.1);
}

fn part_top(drawing: &Drawing, id: &str) -> f32 {
    part(drawing, id).1[1]
}

/// `TMD-040`: the loose notation of WaveDrom is read, with its groups, periods, gaps and edges.
#[test]
fn tmd_040_wavejson_is_read() {
    let text = "// a bus
    {signal: [
      {name: 'clk', wave: 'p..|', period: 2},
      ['Side', {name: \"dat\", wave: 'x.=3z', data: ['a', \"b\"], node: '..m.N'}, {}],
      {name: ['tspan', {class: 'info'}, 'req'], wave: '0.1..', phase: 1, data: 'x y', node: '..o',},
    ],
    edge: ['m-~>o t1', 'm<->N t2', 'q->m lost'],
    head: {text: 'Title', tick: 3}, config: {hscale: 2, skin: 'narrow'}, }";
    let diagram = TimingDiagram::from_wavejson(text).unwrap();
    let drawing = sketched(&diagram);
    assert_eq!(drawing.summary(), "Title. Signals: 3, length: 8");
    let clock = "clock with 4 periods from 0 to 8";
    assert_eq!(part(&drawing, "signal-1").0, clock);
    let data = "unknown from 0 to 2; a from 2 to 3; b from 3 to 4; not driven from 4 to 5";
    assert_eq!(part(&drawing, "signal-2").0, data);
    let request = "low from 0 to 1; high from 1 to 4";
    assert_eq!(part(&drawing, "signal-3").0, request);
    assert_eq!(part(&drawing, "link-1").0, "dat at 2 leads to req at 1");
    assert_eq!(part(&drawing, "link-2").0, "from dat at 2 to dat at 4");
    assert_eq!(
        drawing
            .parts()
            .iter()
            .filter(|p| p.id.as_str().starts_with("link"))
            .count(),
        2
    );
    assert!(text_there(&drawing, "3") && text_there(&drawing, "Side"));
}

fn text_there(drawing: &Drawing, said: &str) -> bool {
    text(drawing, said).is_some()
}

/// `TMD-041`: a text that cannot be read is refused with its place, and nothing makes the reader stop.
#[test]
fn tmd_041_a_broken_text_is_refused_with_its_place() {
    let read = |text: &str| TimingDiagram::from_wavejson(text).unwrap_err();
    let error = read("{signal: [\n  {name: 'a' wave: '1'}]}");
    assert_eq!(
        (error.fault, error.line, error.column),
        (WaveFault::Syntax, 2, 14)
    );
    assert_eq!(read("{signal: ['a'").fault, WaveFault::End);
    assert_eq!(read("{}").fault, WaveFault::Missing("signal"));
    assert_eq!(read("").fault, WaveFault::End);
    assert_eq!(read(&"[".repeat(100_000)).fault, WaveFault::Limit("depth"));
    assert_eq!(
        read(&" ".repeat(MOST_TEXT + 1)).fault,
        WaveFault::Limit("bytes")
    );
    let many = format!("{{signal: [{}]}}", "1,".repeat(60_000));
    assert_eq!(read(&many).fault, WaveFault::Limit("values"));
    let long = format!("{{signal: [{{wave: '{}'}}]}}", "01".repeat(50_000));
    assert!(matches!(read(&long).fault, WaveFault::Refused(_)));
    // Odd data of a file that can be read do no harm.
    for odd in [
        "{signal: [{wave: '|.=?ä'}, {wave: ''}, {}, [], [[]], 3, {data: 4, node: 'aa'}]}",
        "{signal: [{wave: 'p', period: -1}]}",
        "{signal: [{wave: '1', phase: 1e38}]}",
        "{signal: [{wave: '1', period: 1e-9}], head: {tick: 1e300}, edge: ['', 'a', 'é>', 5]}",
    ] {
        if let Ok(diagram) = TimingDiagram::from_wavejson(odd) {
            sketched(&diagram);
        }
    }
}

/// `TMD-012`: the largest diagram is drawn as a whole.
#[test]
fn tmd_012_the_largest_diagram_is_drawn() {
    let mut signal = TimingSignal::new("a", "A");
    for n in 0..5_000 {
        signal = signal.value(n.to_string(), 1.0);
    }
    let mut other = TimingSignal::new("b", "B");
    for n in 0..5_000 {
        other = other.colored(n.to_string(), 1.0, Tone::Series(n));
    }
    let drawing = sketched(&signals(vec![signal, other], vec![]).unwrap());
    assert!(!drawing.is_cut());
    assert_eq!(drawing.parts().len(), 10_002);
}

/// `TMD-050`: what is wrong with fields is refused with a code.
#[test]
fn tmd_050_wrong_fields_are_refused() {
    let one = |bits| Field::new("a", "A", bits);
    let register = |width, fields| BitFields::register(width, fields).unwrap_err().code();
    assert_eq!(register(8, vec![one(1), one(1)]), "duplicate_id");
    assert_eq!(register(8, vec![one(0)]), "invalid_domain");
    assert_eq!(register(0, vec![one(1)]), "invalid_domain");
    assert_eq!(register(8, vec![one(2).value(4)]), "invalid_domain");
    assert_eq!(register(8, vec![Field::open("o", "O")]), "invalid_domain");
    assert_eq!(register(256, vec![one(1)]), "limit_exceeded");
    assert_eq!(register(8, vec![one(u32::MAX)]), "limit_exceeded");
    let fields = BitFields::register(8, vec![one(8)]).unwrap();
    let error = fields.group("a", "z", "Group").unwrap_err();
    assert_eq!(error.code(), "unknown_id");
}

/// `TMD-051`: bit 0 of a register is at the right of its last row, that of a packet at the left of its
/// first one.
#[test]
fn tmd_051_registers_and_packets_count_from_their_own_side() {
    let fields = || vec![Field::new("low", "Low", 4), Field::new("high", "High", 12)];
    let register = sketched(&BitFields::register(8, fields()).unwrap());
    let packet = sketched(&BitFields::packet(8, fields()).unwrap());
    let ([low, high], [first, rest]) = (
        ["low", "high"].map(|id| part(&register, id).1),
        ["low", "high"].map(|id| part(&packet, id).1),
    );
    assert!(low[0] > high[0] && low[1] > high[1]);
    assert!(first[0] <= rest[0] && first[1] <= rest[1]);
    assert_eq!(part(&register, "high").0, "bits 4 to 15, 12 bits");
    assert_eq!(part(&packet, "low").0, "bits 0 to 3, 4 bits");
}

/// `TMD-052`, `TMD-053`: every name is there, below the row where a box is too narrow, and no two texts
/// lie over each other.
#[test]
fn tmd_052_names_have_room() {
    let mut fields: Vec<_> = ["Overrun", "Framing", "Noise found", "Idle line"]
        .iter()
        .enumerate()
        .map(|(n, name)| {
            Field::new(n.to_string(), *name, 1)
                .value(1)
                .note("read only")
        })
        .collect();
    fields.push(Field::reserved("free", 3));
    fields.push(Field::new("rest", "Data", 9).note("RW").value(0x155));
    let drawing = sketched(&BitFields::register(16, fields).unwrap());
    for name in ["Overrun", "Framing", "Noise found", "Idle line", "Data"] {
        assert!(text_there(&drawing, name), "{name}");
    }
    let texts: Vec<_> = drawing
        .marks()
        .iter()
        .filter_map(|mark| match mark {
            Mark::Text { rect, words, .. } => Some((*rect, words.clone())),
            _ => None,
        })
        .collect();
    for (at, (a, x)) in texts.iter().enumerate() {
        for (b, y) in &texts[at + 1..] {
            assert!(!over(*a, *b), "{x} lies over {y}");
        }
    }
    assert_eq!(part(&drawing, "0").0, "bit 0; read only; value 1 (0x1)");
}

/// `TMD-054`: an open field ends its row, and what follows says no place that nobody knows.
#[test]
fn tmd_054_an_open_field_ends_its_row() {
    let fields = vec![
        Field::new("kind", "Kind", 8),
        Field::open("options", "Options"),
        Field::open("data", "Data"),
        Field::new("check", "Check", 32),
        Field::new("large", "Large", 32 * 1_000),
    ];
    let packet = BitFields::packet(32, fields).unwrap().offsets();
    let drawing = sketched(&packet.group("kind", "options", "Head").unwrap());
    let [kind, options, data, check, large] =
        ["kind", "options", "data", "check", "large"].map(|id| part(&drawing, id));
    assert!((kind.1[1] - options.1[1]).abs() < 0.01 && data.1[1] > options.1[1]);
    assert_eq!(options.0, "length varies");
    assert_eq!(check.0, "32 bits");
    // A thousand rows show as three.
    assert!(large.1[3] < check.1[3] * 4.0);
    assert!(text_there(&drawing, "0x00") && !text_there(&drawing, "0x04"));
    assert_eq!(drawing.summary(), "Fields: 5, length varies");
}

/// `TMD-055`: a host changes a value.
#[test]
fn tmd_055_a_value_is_set() {
    let mut register = BitFields::register(8, vec![Field::new("a", "A", 3)]).unwrap();
    let id = Id::new("a");
    assert_eq!(register.value(&id), None);
    register.set_value(&id, 5).unwrap();
    assert_eq!(register.value(&id), Some(5));
    assert_eq!(
        register.set_value(&id, 8).unwrap_err().code(),
        "invalid_domain"
    );
    assert_eq!(
        part(&sketched(&register), "a").0,
        "bits 0 to 2, 3 bits; value 5 (0x5)"
    );
}

/// `TMD-042`: registers in the notation of WaveDrom.
#[test]
fn tmd_042_a_register_is_read() {
    let text = "{reg: [
      {bits: 7, name: 'opcode', attr: 0x33, type: 8},
      {bits: 5, name: 'rd', attr: ['dest', 2]},
      {bits: 4},
      {bits: 16, name: 'imm'},
    ], config: {lanes: 2}}";
    let drawing = sketched(&BitFields::from_wavejson(text).unwrap());
    let first = "bits 0 to 6, 7 bits; value 51 (0x33)";
    assert_eq!(part(&drawing, "field-1").0, first);
    let second = "bits 7 to 11, 5 bits; dest; value 2 (0x2)";
    assert_eq!(part(&drawing, "field-2").0, second);
    assert_eq!(drawing.parts()[2].name, "reserved");
    assert!(part(&drawing, "field-4").1[1] < part(&drawing, "field-1").1[1]);
    let fault = |text| BitFields::from_wavejson(text).unwrap_err().fault;
    assert_eq!(fault("{signal: []}"), WaveFault::Missing("reg"));
    assert_eq!(fault("{reg: [{name: 'a'}]}"), WaveFault::Missing("bits"));
    assert!(matches!(
        fault("{reg: [{bits: 1e30}]}"),
        WaveFault::Refused(_)
    ));
}

/// `TMD-055`: a value over several rows shows a digit for each bit, below the name in each row.
#[test]
fn tmd_055_a_value_over_several_rows_shows_its_bits() {
    let digits = |drawing: &Drawing| -> Vec<([f32; 4], String)> {
        let marks = drawing.marks().iter();
        let own = marks.filter_map(|mark| match mark {
            Mark::Text {
                rect,
                words,
                style: Type::Code,
                ..
            } => Some((*rect, words.clone())),
            _ => None,
        });
        own.collect()
    };
    for packet in [false, true] {
        let fields = vec![Field::new("a", "Word", 24).value(0xF0_0001).note("RW")];
        let diagram = if packet {
            BitFields::packet(8, fields)
        } else {
            BitFields::register(8, fields)
        };
        let drawing = sketched(&diagram.unwrap());
        let found = digits(&drawing);
        assert_eq!(found.len(), 24);
        assert_eq!(found.iter().filter(|(_, w)| w == "1").count(), 5);
        let within = part(&drawing, "a").1;
        for (at, (rect, _)) in found.iter().enumerate() {
            assert!(over(*rect, within), "{rect:?} is outside of {within:?}");
            assert!(found[..at].iter().all(|(other, _)| !over(*rect, *other)));
            assert!(!over(*rect, text(&drawing, "Word").unwrap()));
        }
    }
    // One with broken sides says its value only in words.
    let long = vec![Field::new("a", "Long", 3_000).value(5)];
    let drawing = sketched(&BitFields::register(1, long).unwrap());
    assert!(digits(&drawing).is_empty());
    assert!(part(&drawing, "a").0.contains("value 5 (0x5)"));
    let text = "{reg: [{bits: 16, attr: 5}], config: {bits: 8}}";
    assert_eq!(
        digits(&sketched(&BitFields::from_wavejson(text).unwrap())).len(),
        16
    );
}

/// `TMD-012`: neither many values nor many rows cut the fields off.
#[test]
fn tmd_012_the_largest_fields_are_drawn() {
    for (width, bits) in [
        (1, 3),
        (1, 64),
        (1, 3_000),
        (128, 384),
        (128, 3_000),
        (7, 64),
    ] {
        for packet in [false, true] {
            let field = |n: usize| {
                Field::new(format!("f{n}"), "Name", bits)
                    .value(5)
                    .note("RW")
            };
            let fields = (0..300).map(field).collect();
            let diagram = if packet {
                BitFields::packet(width, fields)
            } else {
                BitFields::register(width, fields)
            };
            let drawing = sketched(&diagram.unwrap());
            assert!(!drawing.is_cut(), "{width} {bits} {packet}");
            assert_eq!(drawing.parts().len(), 300);
        }
    }
}

/// `TMD-042`: a value is exact, or it is refused.
#[test]
fn tmd_042_a_large_value_is_exact() {
    let read = |attr: &str| {
        let text = format!("{{reg: [{{bits: 64, name: 'a', attr: {attr}}}]}}");
        BitFields::from_wavejson(&text)
    };
    let value = |attr: &str| read(attr).unwrap().value(&Id::new("field-1"));
    assert_eq!(value("0x123456789ABCDEF1"), Some(0x1234_5678_9ABC_DEF1));
    assert_eq!(value("18446744073709551615"), Some(u64::MAX));
    assert_eq!(value("5.0"), Some(5));
    // Half a bit is no value, so it is only a note.
    assert_eq!(value("1.5"), None);
    for attr in ["18446744073709551616", "1e30", "0x10000000000000000"] {
        assert!(read(attr).is_err(), "{attr}");
    }
    assert!(BitFields::from_wavejson("{reg: [{bits: 1.5}]}").is_err());
}

/// `TMD-011`: gaps count for the limit of the whole diagram.
#[test]
fn tmd_011_gaps_have_a_limit_together() {
    let wave = format!("0{}", "|".repeat(4_998));
    let text = |signals: usize| {
        let one = format!("{{wave: '{wave}'}},");
        format!("{{signal: [{}]}}", one.repeat(signals))
    };
    let error = TimingDiagram::from_wavejson(&text(4)).unwrap_err();
    let limit = ModelError::LimitExceeded { limit: "pieces" };
    assert_eq!(error.fault, WaveFault::Refused(limit));
    let two = TimingDiagram::from_wavejson(&text(2)).unwrap();
    assert!(!sketched(&two).is_cut());
}

/// `TMD-012`: many links with words between many values, which took nine seconds once.
#[test]
fn tmd_012_links_between_many_values_are_drawn() {
    let rows = |row: usize| {
        let mut signal = TimingSignal::new(format!("s{row}"), "S");
        for at in 0..500 {
            if at % 50 == 0 {
                signal = signal.mark(format!("{row}-{}", at / 50));
            }
            signal = signal.value("12", 1.0);
        }
        signal
    };
    let link = |n: usize| {
        let (from, to) = (n % 20, (n * 7 + 3) % 20);
        let ends = [format!("{from}-{}", n % 10), format!("{to}-{}", n / 20)];
        let [from, to] = ends;
        TimingLink::new(format!("l{n}"), from, to).words("because")
    };
    let diagram = signals((0..20).map(rows).collect(), (0..200).map(link).collect());
    let drawing = sketched(&diagram.unwrap());
    assert!(!drawing.is_cut());
    assert_eq!(drawing.parts().len(), 10_220);
}
