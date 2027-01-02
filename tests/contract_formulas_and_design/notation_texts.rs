//! `notation-source@v1`: the texts for what had none, and the additions to known ones.

use rune_kit_extended::model::base::{Id, SourceMistake};
use rune_kit_extended::model::biology::{
    Affection, Membrane, NotationError, Pedigree, Person, Sex, Twins, Union,
};
use rune_kit_extended::model::chemistry::{ChemistryError, Scheme};
use rune_kit_extended::model::chess::{ChessMark, ChessPosition};
use rune_kit_extended::model::drawing::{
    BitFields, Picture, TimingDiagram, TimingRow, TimingSignal, WaveFault,
};
use rune_kit_extended::rune::{Cx, El, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::graph::{DrawingState, DrawingView};
use rune_kit_extended::view::messages::SourceMessages;
use rune_kit_extended::view::patterns::{SourceDraft, SourceEditor};

use crate::common::{Ink, window};
use crate::support::has;

fn english(text: &str) -> String {
    text.to_owned()
}

/// A family with every kind of person, a related couple and twins.
fn family(names: &[&str]) -> Pedigree {
    let name = |i: usize| names[i % names.len()];
    let persons = vec![
        Person::new("a", Sex::Male).named(name(0)).deceased(),
        Person::new("b", Sex::Female)
            .named(name(1))
            .affection(Affection::Carrier),
        Person::new("c", Sex::Female)
            .named(name(2))
            .affection(Affection::Affected)
            .proband(),
        Person::new("d", Sex::Unknown)
            .named(name(3))
            .affection(Affection::Unknown),
        Person::new("e", Sex::Male).named(name(4)).note("born 1999"),
        Person::new("f", Sex::Female),
    ];
    let unions = vec![
        Union::new("a", "b").children(["c", "d", "e"]),
        Union::new("e", "c").children(["f"]).related(),
    ];
    let twins = vec![Twins::new(["c", "d"], false)];
    Pedigree::new(persons, unions, twins).unwrap()
}

fn same(one: &Pedigree, two: &Pedigree) {
    assert_eq!(one.persons().len(), two.persons().len());
    for (a, b) in one.persons().iter().zip(two.persons()) {
        assert_eq!(a.name(), b.name());
        assert!(
            a.sex() == b.sex() && a.condition() == b.condition(),
            "{}",
            a.name()
        );
        assert_eq!(a.is_deceased(), b.is_deceased());
        assert_eq!(a.is_proband(), b.is_proband());
        assert_eq!(a.second_line(), b.second_line());
    }
    let couples = |p: &Pedigree| -> Vec<([usize; 2], Vec<usize>, bool)> {
        p.couples()
            .map(|(pair, children, related)| (pair, children.to_vec(), related))
            .collect()
    };
    assert_eq!(couples(one), couples(two));
    let twins = |p: &Pedigree| -> Vec<(Vec<usize>, bool)> {
        p.twins()
            .map(|(ids, identical)| (ids.to_vec(), identical))
            .collect()
    };
    assert_eq!(twins(one), twins(two));
}

/// `NTS-020`, NJ3: what is written reads as the same family, for every name.
#[test]
fn nts020_a_written_family_reads_as_the_same() {
    let odd = [
        "Anna",
        "Anna Maria von Berg",
        "O'Neill \"Bob\"",
        "a + b",
        "x, y; z",
        "#1",
        "= 5",
        "(no name)",
        "née Ünal",
        "male",
        "twins",
        "couple",
        "a: b",
        "- dash",
        "back\\slash",
        "[1]",
        "{x}",
        "%",
        "1",
        "a",
        "李",
    ];
    for shift in 0..odd.len() {
        let names: Vec<&str> = odd.iter().cycle().skip(shift).take(5).copied().collect();
        let first = family(&names);
        let text = first.write();
        let again = Pedigree::read(&text);
        let again = again.unwrap_or_else(|e| panic!("{}: {names:?}\n{text}", e.words));
        same(&first, &again);
    }
    let mut persons = vec![Person::new("x", Sex::Male), Person::new("y", Sex::Male)];
    persons.extend([Person::new("m", Sex::Female), Person::new("v", Sex::Male)]);
    let unions = vec![Union::new("m", "v").children(["x", "y"])];
    let identical = Pedigree::new(persons, unions, vec![Twins::new(["x", "y"], true)]).unwrap();
    same(&identical, &Pedigree::read(&identical.write()).unwrap());
}

/// `NTS-007`, NJ3.1: the options offer the persons that the text names.
#[test]
fn nts007_the_persons_of_a_family_are_offered() {
    let text = family(&["Anselm", "Bertha", "Cecilia", "Dorian", "Emil"]).write();
    for name in ["Anselm", "Bertha", "Cecilia"] {
        let places = text.char_indices().map(|(at, _)| at).chain([text.len()]);
        let offered = places.into_iter().any(|caret| {
            let options = Pedigree::suggest(&text, caret, &english);
            options
                .iter()
                .any(|o| o.label.contains(name) || o.detail.contains(name))
        });
        assert!(offered, "{name} in\n{text}");
    }
}

/// `NTS-021`: 500 persons are read, one more is refused with the cause.
#[test]
fn nts021_limit_of_a_family() {
    let single = |from: usize, count: usize| {
        let persons = (from..from + count).map(|i| Person::new(format!("p{i}"), Sex::Male));
        Pedigree::new(persons.collect(), Vec::new(), Vec::new())
            .unwrap()
            .write()
    };
    let (first, second) = (single(0, 300), single(300, 200));
    let read = Pedigree::read(&format!("{first}\n{second}"));
    assert_eq!(read.map(|p| p.persons().len()).ok(), Some(500));
    let error = Pedigree::read(&format!("{first}\n{}", single(300, 201)))
        .err()
        .unwrap();
    assert!(!error.mistake(&english).words.is_empty());
}

struct Board {
    kit: Kit,
    drawing: DrawingState,
}

fn board(s: &Board, _: &mut Cx<Board>) -> El {
    let view = DrawingView::new(
        "Drawing",
        |s: &Board| &s.drawing,
        |s: &mut Board| &mut s.drawing,
    )
    .build(s, &s.kit);
    col().w_full().h_full().child(view)
}

fn drawn(picture: impl Picture + 'static) -> Runtime<Board> {
    let (kit, drawing) = (Kit::neutral(false), DrawingState::new("d", picture));
    window(Board { kit, drawing }, board, (900.0, 500.0))
}

/// Whether two pictures have the same pixels.
fn equal(one: impl Picture + 'static, two: impl Picture + 'static) -> bool {
    let (one, two) = (Ink::of(&mut drawn(one)), Ink::of(&mut drawn(two)));
    one.same(&two)
}

fn timing(text: &str) -> TimingDiagram {
    TimingDiagram::from_wavejson(text).unwrap()
}

const SIGNAL: &str = r#""signal": [ { "name": "cs", "wave": "01" } ]"#;

/// `NTS-021`: what the library draws and WaveDrom does not know, in a timing diagram.
#[test]
fn nts021_additions_to_wavejson() {
    let plain = || timing(&format!("{{ {SIGNAL} }}"));
    let low = r#"{ "signal": [ { "name": "cs", "wave": "01", "activeLow": true } ] }"#;
    let signal = TimingSignal::new("signal-1", "cs")
        .active_low()
        .low(1.0)
        .high(1.0);
    let built = TimingDiagram::new(vec![TimingRow::from(signal)], Vec::new()).unwrap();
    assert!(equal(timing(low), built));
    assert!(!equal(timing(low), plain()));

    let step = format!(r#"{{ {SIGNAL}, "config": {{ "step": 10, "unit": "ns" }} }}"#);
    assert!(equal(timing(&step), plain().step(10.0, "ns")));
    assert!(!equal(timing(&step), plain()));

    let guides = format!(r#"{{ {SIGNAL}, "guides": [[1, "here"]] }}"#);
    assert!(equal(timing(&guides), plain().guide(1.0, "here")));
    assert!(!equal(timing(&guides), plain()));
}

fn fields(text: &str) -> BitFields {
    BitFields::from_wavejson(text).unwrap()
}

const REGISTER: &str = r#""reg": [ { "bits": 4, "name": "a" }, { "bits": 4, "name": "b" }, { "bits": 8, "name": "c" } ]"#;

/// `NTS-021`: the same for bit fields. How a group counts its fields is open, so only that it is drawn is asked.
#[test]
fn nts021_additions_to_bit_fields() {
    let with = |more: &str| fields(&format!("{{ {REGISTER}, {more} }}"));
    let plain = || with(r#""config": { "bits": 16 }"#);
    let titled = with(r#""config": { "bits": 16 }, "head": { "text": "Frame" }"#);
    assert!(equal(titled, plain().title("Frame")));
    let offsets = with(r#""config": { "bits": 16, "offsets": true }"#);
    assert!(equal(offsets, plain().offsets()));
    assert!(!equal(plain().offsets(), plain()));
    assert!(!equal(
        with(r#""config": { "bits": 16, "packet": true }"#),
        plain()
    ));
    let grouped = with(r#""config": { "bits": 16 }, "groups": [[1, 2, "Both"]]"#);
    assert!(!equal(grouped, plain()));

    let open = fields(
        r#"{ "reg": [ { "bits": 8, "name": "kind" }, { "bits": "open", "name": "rest" } ], "config": { "packet": true } }"#,
    );
    assert_eq!(open.name_of(&Id::new("field-1")), Some("kind"));
    assert_eq!(open.name_of(&Id::new("field-2")), Some("rest"));
}

/// `NTS-021`: 1,048,576 bytes of WaveJSON are read, one more is refused by the name of the limit.
#[test]
fn nts021_limit_of_wavejson() {
    for (bytes, fits) in [(1_048_576, true), (1_048_577, false)] {
        for base in [format!("{{ {SIGNAL} }}"), format!("{{ {REGISTER} }}")] {
            let text = format!("{base}{}", " ".repeat(bytes - base.len()));
            let fault = if base.contains("reg") {
                BitFields::from_wavejson(&text).err().map(|e| e.fault)
            } else {
                TimingDiagram::from_wavejson(&text).err().map(|e| e.fault)
            };
            assert_eq!(fault.is_none(), fits, "{bytes}");
            assert!(matches!(fault, None | Some(WaveFault::Limit(_))));
        }
    }
}

/// `NTS-022`: only the signs of the value change, in the same number system.
#[test]
fn nts022_a_changed_value_keeps_its_number_system() {
    let field = Id::new("field-1");
    for (written, system) in [("0x37", 16), ("55", 10)] {
        let text = format!(
            "{{ reg: [\n  {{ bits: 7, name: {written} }}, // kept\n  {{ bits: 5, name: 'rd' }}\n] }}"
        );
        assert_eq!(fields(&text).value(&field), Some(55), "0x37 is 55");
        let (range, by) = BitFields::valued(&text, &field, 19).expect("a value");
        assert_eq!(&text[range.clone()], written);
        let digits = by.trim_start_matches("0x");
        assert_eq!(u64::from_str_radix(digits, system), Ok(19), "{by}");
        assert_eq!(by.starts_with("0x"), system == 16, "{by}");
        let mut changed = text.clone();
        changed.replace_range(range, &by);
        assert_eq!(fields(&changed).value(&field), Some(19));
        assert!(BitFields::valued(&text, &Id::new("field-9"), 1).is_none());
    }
}

/// `NTS-021`: a position is read, and its marks with the commands that PGN has for them.
#[test]
fn nts021_a_position_with_marks_is_read() {
    let fen = "4k3/8/8/8/8/8/4P3/4K3 w - - 0 1";
    let (position, marks) = ChessPosition::read(fen).unwrap();
    assert_eq!(position.fen(), fen);
    assert!(marks.is_empty());
    let (position, marks) = ChessPosition::read(&format!("{fen} [%csl Ge4] [%cal Re2e4]")).unwrap();
    assert_eq!(position.fen(), fen);
    let squares = marks
        .iter()
        .filter(|m| matches!(m, ChessMark::Square(..)))
        .count();
    let arrows = marks
        .iter()
        .filter(|m| matches!(m, ChessMark::Arrow(..)))
        .count();
    assert_eq!((squares, arrows), (1, 1));
}

/// `NTS-021`: a scheme is read from one text, as its own help writes it; empty and too long texts are refused.
#[test]
fn nts021_a_scheme_is_read_from_one_text() {
    let hints = Scheme::hints(&english);
    let read = hints
        .iter()
        .filter_map(|h| Scheme::parse(h.insert.as_ref().unwrap_or(&h.write)).ok());
    assert!(
        read.filter(|s| !s.is_empty()).count() >= 1,
        "no example of the help is a scheme"
    );
    assert!(matches!(Scheme::parse(""), Err(ChemistryError::Empty)));
    let long = "a".repeat(4001);
    assert!(matches!(
        Scheme::parse(&long),
        Err(ChemistryError::TooLarge { .. })
    ));
}

/// `NTS-021`: a protein above the limits of its notation is refused with the cause.
#[test]
fn nts021_a_protein_that_is_too_long_is_refused() {
    assert!(Membrane::read("").is_err());
    // 8 MiB is the limit of every text of this notation.
    let long = "M".repeat(8_388_609);
    let error = Membrane::read(&long).err().unwrap();
    assert!(
        matches!(error, NotationError::LimitExceeded { .. }),
        "{}",
        error.code()
    );
}

struct Desk {
    kit: Kit,
    draft: SourceDraft,
}

fn desk(s: &Desk, _: &mut Cx<Desk>) -> El {
    let mut layer = Vec::new();
    let editor = SourceEditor::new("s", "Source", &s.draft)
        .on_change(|s: &mut Desk| Some(&mut s.draft), |_, _| {})
        .build_in(&s.kit, &mut layer);
    let mut all = col().w_full().h_full().child(editor);
    for el in layer {
        all = all.child(el);
    }
    all
}

/// `NTS-005`: the editor says that the drawing shows an older text only when it does.
#[test]
fn nts005_the_editor_claims_an_older_drawing_only_when_it_is_so() {
    let kept = SourceMessages::default().kept;
    for drawn in [false, true] {
        let mut mistake = SourceMistake::new(0..1, "Nothing is there.");
        if drawn {
            mistake = mistake.still_drawn();
        }
        let mut draft = SourceDraft::new("a text");
        draft.set_mistake(Some(mistake));
        let kit = Kit::neutral(false);
        let mut rt = window(Desk { kit, draft }, desk, (700.0, 400.0));
        let texts: Vec<String> = rt.elements().into_iter().filter_map(|e| e.text).collect();
        let claims = has(&mut rt, &kept) || texts.iter().any(|t| t.contains(&kept));
        assert_eq!(claims, !drawn, "{texts:?}");
        assert!(
            texts.iter().any(|t| t.contains("Nothing is there.")),
            "{texts:?}"
        );
    }
}
