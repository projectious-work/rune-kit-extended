//! `timing-diagrams@v1`, registers and the heads of packets. The fields are given in the order of their bits,
//! beginning with bit 0.

use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::drawing::{
    BitFields, Drawing, Field, MOST_BITS, MOST_FIELDS, MOST_WIDTH, WaveFault,
};
use rune_kit_extended::rune::Key;

use crate::pen::{self, Rect, area, code, drawn, id, said, texts};
use crate::support;
use crate::window;

fn field(name: &str, bits: u32) -> Field {
    Field::new(name, name.to_uppercase(), bits)
}

fn register(width: u32, fields: Vec<Field>) -> BitFields {
    BitFields::register(width, fields).unwrap()
}

fn packet(width: u32, fields: Vec<Field>) -> BitFields {
    BitFields::packet(width, fields).unwrap()
}

fn detail(drawing: &Drawing, name: &str) -> String {
    pen::part(drawing, name).detail.clone()
}

/// `TMD-050` and `TMD-010`: each fault by itself.
#[test]
fn tmd050_wrong_fields_are_refused_with_a_code() {
    let register = |fields| code(BitFields::register(32, fields));
    assert_eq!(register(vec![field("a", 0)]), "invalid_domain");
    assert_eq!(register(vec![Field::reserved("a", 0)]), "invalid_domain");
    assert_eq!(register(vec![field("a", 1), field("a", 1)]), "duplicate_id");
    assert_eq!(register(vec![field("a", 4).value(15)]), "accepted");
    assert_eq!(register(vec![field("a", 4).value(16)]), "invalid_domain");
    assert_eq!(register(vec![field("a", 64).value(u64::MAX)]), "accepted");
    assert_eq!(
        register(vec![field("a", 63).value(u64::MAX)]),
        "invalid_domain"
    );
    assert_eq!(register(vec![field("a", 80).value(u64::MAX)]), "accepted");
    let open = || vec![field("a", 4), Field::open("o", "Data")];
    assert_eq!(register(open()), "invalid_domain");
    assert_eq!(code(BitFields::packet(32, open())), "accepted");
    let group = |from: &str, to: &str| {
        let fields = self::register(8, vec![field("a", 4), field("b", 4)]);
        code(fields.group(from, to, "Both"))
    };
    assert_eq!(group("a", "b"), "accepted");
    assert_eq!(group("a", "x"), "unknown_id");
    assert_eq!(group("x", "b"), "unknown_id");
}

/// `TMD-011`: 300 fields, 128 bits in a row and 1,048,576 bits together.
#[test]
fn tmd011_fields_and_bits_have_limits() {
    assert_eq!((MOST_FIELDS, MOST_WIDTH, MOST_BITS), (300, 128, 1_048_576));
    let fields = |count: u32| (0..count).map(|n| field(&format!("f{n}"), 2)).collect();
    assert_eq!(code(BitFields::register(32, fields(300))), "accepted");
    assert_eq!(code(BitFields::register(32, fields(301))), "limit_exceeded");
    assert_eq!(code(BitFields::packet(128, fields(3))), "accepted");
    for width in [0, 129] {
        let code = code(BitFields::packet(width, fields(3)));
        assert!(
            ["limit_exceeded", "invalid_domain"].contains(&code),
            "{width}: {code}"
        );
    }
    let of = |bits: &[u32]| {
        let all = bits
            .iter()
            .enumerate()
            .map(|(n, bits)| field(&format!("f{n}"), *bits));
        code(BitFields::packet(32, all.collect()))
    };
    assert_eq!(of(&[1_048_576]), "accepted");
    assert_eq!(of(&[1_048_577]), "limit_exceeded");
    assert_eq!(of(&[1_048_575, 1]), "accepted");
    assert_eq!(of(&[1_048_575, 2]), "limit_exceeded");
    assert_eq!(of(&[u32::MAX, u32::MAX]), "limit_exceeded");
}

/// `TMD-012` for fields: 300 of them with 1,048,500 bits together.
#[test]
fn tmd012_the_largest_register_is_drawn_whole() {
    let fields = (0..300).map(|n| field(&format!("f{n}"), 3_495));
    pen::assert_whole(&drawn(&register(128, fields.collect())), 300);
}

/// `TMD-051`: eight bits in a row; A has the bits 0 to 3, B 4 to 7 and C 8 to 15.
#[test]
fn tmd051_bit_0_is_right_below_or_left_above() {
    let fields = || vec![field("a", 4), field("b", 4), field("c", 8)];
    let [a, b, c] = ["a", "b", "c"].map(|name| area(&drawn(&register(8, fields())), name));
    assert!(pen::right(b) <= a[0] + 1.0, "A is at the right of B");
    assert!((pen::right(a) - pen::right(c)).abs() < 1.0);
    assert!(pen::bottom(c) <= a[1] + 1.0, "A is in the last row");
    let [a, b, c] = ["a", "b", "c"].map(|name| area(&drawn(&packet(8, fields())), name));
    assert!(pen::right(a) <= b[0] + 1.0, "A is at the left of B");
    assert!((a[0] - c[0]).abs() < 1.0);
    assert!(pen::bottom(a) <= c[1] + 1.0, "A is in the first row");
}

/// `TMD-052`: four letters stand in a field of one bit, one below the other if there is no room beside each
/// other.
#[test]
fn tmd052_a_short_name_is_shown_in_its_field() {
    let fields = (0..32).map(|n| Field::new(format!("f{n}"), "WXYZ", 1));
    let drawing = drawn(&register(32, fields.collect()));
    for n in 0..32 {
        let room = pen::grown(area(&drawing, &format!("f{n}")), 1.0);
        let inside = texts(&drawing)
            .into_iter()
            .filter(|(_, rect)| pen::encloses(room, *rect));
        let letters: Vec<_> = inside.map(|(words, _)| words).collect();
        let all = letters.concat();
        for letter in ["W", "X", "Y", "Z"] {
            assert!(all.contains(letter), "{letter} is missing in field {n}");
        }
        assert!(!letters.concat().contains('…'));
    }
}

/// `TMD-052`: a longer name without room stands below its row, and a line leads from it to the field.
#[test]
fn tmd052_a_longer_name_stands_below_at_a_line() {
    let long = "INTERRUPT ENABLE OF THE SECOND TIMER";
    let fields = vec![field("a", 15), Field::new("x", long, 1), field("b", 16)];
    let drawing = drawn(&register(32, fields));
    let (room, name) = (area(&drawing, "x"), pen::text(&drawing, long));
    assert!(name[2] > room[2], "the name has room, so nothing is tested");
    assert!(name[1] >= pen::bottom(room) - 1.0);
    let leads = pen::strokes(&drawing).iter().any(|(points, _)| {
        let ends = [points[0], points[points.len() - 1]];
        let at = |rect: Rect| {
            ends.iter()
                .any(|end| pen::holds(pen::grown(rect, 8.0), *end))
        };
        at(room) && at(name)
    });
    assert!(leads, "no line leads from the name to its field");
}

/// `TMD-052`: no name but that of a reserved field is missing.
#[test]
fn tmd052_every_name_is_shown() {
    let names = ["ENABLE", "MODE", "PRESCALER", "OVERFLOW FLAG", "A"];
    let fields = names.iter().enumerate();
    let mut fields: Vec<_> = fields
        .map(|(n, name)| Field::new(n.to_string(), *name, 1))
        .collect();
    fields.push(Field::reserved("r", 27));
    let drawing = drawn(&register(32, fields));
    let shown = texts(&drawing);
    for (n, name) in names.iter().enumerate() {
        let room = pen::grown(area(&drawing, &n.to_string()), 1.0);
        let mut letters: Vec<_> = shown
            .iter()
            .filter(|(_, rect)| pen::encloses(room, *rect))
            .collect();
        letters.sort_by(|a, b| a.1[1].total_cmp(&b.1[1]));
        let inside: String = letters.iter().map(|(words, _)| words.as_str()).collect();
        assert!(
            pen::shows(&drawing, name) || inside.contains(name),
            "{name}: {shown:?}"
        );
    }
}

/// `TMD-053`: 32 narrow fields with names and notes that are much wider than they are.
#[test]
fn tmd053_texts_do_not_lie_over_each_other() {
    let fields = (0..32).map(|n| {
        let name = if n % 3 == 0 {
            format!("LONG NAME {n}")
        } else {
            format!("N{n}")
        };
        Field::new(format!("f{n}"), name, 1).note(format!("a note about bit {n}"))
    });
    let drawing = drawn(&register(32, fields.collect()).title("Title").offsets());
    pen::assert_apart(&texts(&drawing));
    for n in 0..32 {
        let words = said(pen::part(&drawing, &format!("f{n}")));
        assert!(words.contains(&format!("a note about bit {n}")), "{words}");
    }
}

/// `TMD-054`: the rest of a row of eight bits after four, and a whole row after eight.
#[test]
fn tmd054_an_open_field_takes_the_rest_of_its_row() {
    let open = || Field::open("o", "Data");
    let drawing = drawn(&packet(8, vec![field("a", 4), open()]));
    let (a, o) = (area(&drawing, "a"), area(&drawing, "o"));
    assert!(
        (a[2] - o[2]).abs() < 1.5 && (a[1] - o[1]).abs() < 1.0,
        "{a:?}, {o:?}"
    );
    let drawing = drawn(&packet(8, vec![field("a", 8), open()]));
    let (a, o) = (area(&drawing, "a"), area(&drawing, "o"));
    assert!((a[2] - o[2]).abs() < 1.5 && o[1] > a[1], "{a:?}, {o:?}");
}

/// `TMD-054`: the same field says the same after four and after eight bits with an open field, because its
/// place is not known. Without the open field its place is said.
#[test]
fn tmd054_fields_after_an_open_one_say_only_their_length() {
    let after = |bits: u32, open: bool| {
        let mut fields = vec![field("a", bits)];
        if open {
            fields.push(Field::open("o", "Data"));
        }
        fields.push(field("c", 3));
        detail(&drawn(&packet(16, fields)), "c")
    };
    assert_eq!(after(4, true), after(8, true));
    assert!(after(4, true).contains('3'), "{}", after(4, true));
    assert_ne!(after(4, false), after(8, false));
}

/// `TMD-054`: three rows of eight bits are as high as a field of a hundred rows.
#[test]
fn tmd054_a_field_over_more_than_three_rows_shows_as_three() {
    let high = |bits: u32| {
        let drawing = drawn(&packet(8, vec![field("a", bits)]));
        (area(&drawing, "a")[3], drawing.marks().len())
    };
    let (two, three, many) = (high(16), high(24), high(800));
    assert!(two.0 < three.0);
    assert!(
        (three.0 - many.0).abs() < two.0 / 4.0,
        "{three:?}, {many:?}"
    );
    assert!(detail(&drawn(&packet(8, vec![field("a", 800)])), "a").contains("800"));
}

/// The bits that are shown in a field, row by row from the left.
fn bits(drawing: &Drawing, name: &str) -> String {
    let room = pen::grown(area(drawing, name), 1.0);
    let mut all: Vec<_> = texts(drawing)
        .into_iter()
        .filter(|(words, rect)| {
            pen::encloses(room, *rect) && words.chars().all(|c| matches!(c, '0' | '1' | ' '))
        })
        .collect();
    all.sort_by(|a, b| {
        (a.1[1].round(), a.1[0])
            .partial_cmp(&(b.1[1].round(), b.1[0]))
            .unwrap()
    });
    let signs: String = all.into_iter().map(|(words, _)| words).collect();
    signs.replace(' ', "")
}

/// `TMD-055`: 0xA5 is 1010 0101, with bit 0 at the right. In two rows, the upper one has the bits 8 to 15.
#[test]
fn tmd055_a_value_shows_its_bits_in_each_row() {
    let mut fields = register(8, vec![field("a", 8)]);
    assert!(bits(&drawn(&fields), "a").is_empty());
    fields.set_value(&id("a"), 0xa5).unwrap();
    assert_eq!(fields.value(&id("a")), Some(0xa5));
    assert_eq!(bits(&drawn(&fields), "a"), "10100101");
    fields.set_value(&id("a"), 0x01).unwrap();
    assert_eq!(bits(&drawn(&fields), "a"), "00000001");

    let fields = register(8, vec![field("a", 16).value(0xf00d)]);
    assert_eq!(bits(&drawn(&fields), "a"), "1111000000001101");
    assert!(pen::part(&drawn(&fields), "a").name.contains('A'));
}

/// `TMD-055` and `TMD-050`: a value that does not fit changes nothing.
#[test]
fn tmd055_a_value_that_does_not_fit_is_refused() {
    let mut fields = register(8, vec![field("a", 4).value(3)]);
    assert_eq!(code(fields.set_value(&id("a"), 16)), "invalid_domain");
    assert_eq!(code(fields.set_value(&id("x"), 1)), "unknown_id");
    assert_eq!(fields.value(&id("a")), Some(3));
    assert_eq!(code(fields.set_value(&id("a"), 15)), "accepted");
}

/// `TMD-055`: in a field with broken sides, and when fields of more than 20,000 bits have values, only the
/// words say it. 250 fields of 80 bits have exactly 20,000 bits; one more bit is too much.
#[test]
fn tmd055_values_of_large_fields_are_only_said() {
    let broken = |value| drawn(&register(8, vec![field("a", 40).value(value)]));
    assert!(bits(&broken(5), "a").is_empty());
    assert_ne!(detail(&broken(5), "a"), detail(&broken(6), "a"));

    let many = |more: u32| {
        let bits = |n| if n == 0 { 80 + more } else { 80 };
        let fields = (0..250).map(|n| field(&format!("f{n}"), bits(n)).value(5));
        drawn(&register(128, fields.collect()))
    };
    let shown = bits(&many(0), "f3");
    assert!(shown.ends_with("101") && shown.len() == 80, "{shown}");
    let drawing = many(1);
    assert!(bits(&drawing, "f3").is_empty());
    assert!(detail(&drawing, "f3").contains('5') || detail(&drawing, "f3").contains("101"));
}

/// `TMD-055`, TJ3.1: Enter opens the field; the application sets its value, and the window shows it.
#[test]
fn tmd055_journey_3_a_bit_is_turned() {
    let fields = |value| register(8, vec![field("a", 1).value(value), field("b", 7)]);
    let parts = ["a", "b"].map(str::to_owned);
    let mut rt = window::open(fields(0), (900.0, 500.0));
    window::assert_all_reached(&mut rt, &parts);
    rt.state.state.select(Some(&id("a")));
    support::settle(&mut rt);
    rt.state.events.clear();
    support::press(&mut rt, Key::Enter);
    assert!(rt.state.events.iter().any(|e| window::was_opened(e, "a")));
    let before = window::entries(&mut rt);
    rt.state.state.set_picture(fields(1));
    support::settle(&mut rt);
    assert_ne!(
        window::entries(&mut rt),
        before,
        "the new value is not heard"
    );
}

/// `TMD-042`: a field without a name is reserved, as one made with the constructor.
#[test]
fn tmd042_registers_of_wavejson_are_read() {
    let text =
        "{reg: [{bits: 7, name: 'opcode', attr: 'OP', type: 2}, {bits: 5}, {bits: 4, name: 'rd'}]}";
    let drawing = drawn(&BitFields::from_wavejson(text).unwrap());
    assert!(pen::part(&drawing, "field-1").name.contains("opcode"));
    assert!(said(pen::part(&drawing, "field-1")).contains("OP"));
    assert!(pen::part(&drawing, "field-3").name.contains("rd"));
    let by_hand = register(32, vec![field("a", 7), Field::reserved("r", 5)]);
    assert_eq!(
        pen::part(&drawing, "field-2").name,
        pen::part(&drawn(&by_hand), "r").name
    );
    let text = "{reg: [{bits: 8, name: 'a'}, {bits: 8, name: 'b'}], config: {lanes: 2, bits: 16}}";
    let drawing = drawn(&BitFields::from_wavejson(text).unwrap());
    let [a, b] = ["field-1", "field-2"].map(|name| area(&drawing, name));
    assert!((a[1] - b[1]).abs() > 4.0, "two lanes of eight bits each");
}

/// `TMD-042`: 2^53 + 1 is no number of a browser. It is read exactly or refused; so are broken bits.
#[test]
fn tmd042_a_value_is_read_exactly_or_refused() {
    let read = |value: &str| {
        let text = format!("{{reg: [{{bits: 64, name: 'a', attr: {value}}}]}}");
        BitFields::from_wavejson(&text)
    };
    for value in ["5", "9007199254740993", "18446744073709551615"] {
        let Ok(fields) = read(value) else {
            assert_ne!(value, "5", "a small value is refused");
            continue;
        };
        let found = fields.value(&id("field-1")).map(|n| n.to_string());
        let shown = pen::shows(&drawn(&fields), value);
        assert!(
            found.as_deref() == Some(value) || shown,
            "{found:?} for {value}"
        );
    }
    for bits in ["1.5", "0", "-3", "1e99"] {
        let text = format!("{{reg: [{{bits: {bits}, name: 'a'}}]}}");
        assert!(BitFields::from_wavejson(&text).is_err(), "{bits} bits");
    }
}

/// `TMD-041` for registers: the place of the fault and nothing of the text.
#[test]
fn tmd041_a_fault_in_a_register_is_told() {
    let second = "  {bits: 8, name: 'secret' ! }";
    let error = BitFields::from_wavejson(&format!("{{reg: [\n{second}\n]}}")).unwrap_err();
    assert_eq!(error.fault, WaveFault::Syntax);
    assert_eq!(
        (error.line, error.column),
        (2, second.find('!').unwrap() + 1)
    );
    assert!(!format!("{error:?}").contains("secret"));
    let text = "{reg: [{bits: 7, name: 'opcode', attr: 'OP'}, {bits: 5}], config: {lanes: 1}}";
    for at in 0..text.len() {
        assert!(BitFields::from_wavejson(&text[..at]).is_err(), "{at} signs");
    }
}

/// `TMD-020` and `DRW`: the words of registers are there in German.
#[test]
fn tmd020_fields_are_said_in_german() {
    let fields: Result<BitFields, ModelError> =
        register(8, vec![field("a", 4).value(3), Field::reserved("r", 4)]).group("a", "r", "Both");
    let fields = fields.unwrap();
    pen::assert_german(&fields);
    assert!(pen::shows(&drawn(&fields), "Both"));
}
