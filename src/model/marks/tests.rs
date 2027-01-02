use super::{
    MARK_NOTES, MARK_TEXT, MARK_TINTS, MARKS, Mark, MarkAnchor, MarkBook, MarkChange, MarkKind,
    MarkNote, MarkSpot, MarkWords, read_mark, read_marks, write_mark, write_marks,
};
use crate::model::base::{Id, ModelError};
use crate::model::time::Instant;

fn id(name: &str) -> Id {
    Id::new(name)
}

fn pin(name: &str) -> Mark {
    Mark::new(id(name), MarkKind::Pin, MarkSpot::new(MarkAnchor::Whole))
}

/// A mark of every kind, on a place of every kind.
fn all() -> MarkBook {
    let text = "We deliver about 300 chairs in May, and about 300 tables in June.";
    let words = MarkWords::new(text, 40..49).unwrap();
    let when = Instant::from_millis(1_798_000_000_123).unwrap();
    let note = MarkNote::new(id("n1"), id("ada"), "Ada \"A\"", "Enough?\n<b>").at(when);
    let on = [
        MarkSpot::new(MarkAnchor::Element("form/name".into())).area([0.1, 0.25, 1.0 / 3.0, 0.5]),
        MarkSpot::new(MarkAnchor::Page(3))
            .words(words)
            .area([0.1, 0.2, 0.3, 0.02]),
        MarkSpot::new(MarkAnchor::Cell {
            row: id("r/1"),
            column: id("price"),
        })
        .reading("12 €"),
        MarkSpot::new(MarkAnchor::item("node", id("n"))),
        MarkSpot::new(MarkAnchor::Value {
            series: id("s"),
            at: -1.5e300,
            nth: 2,
        }),
    ];
    let marks = MarkKind::ALL
        .into_iter()
        .zip(on)
        .enumerate()
        .map(|(at, (kind, spot))| {
            let mark = Mark::new(id(&format!("m{at}")), kind, spot);
            mark.also(MarkSpot::new(MarkAnchor::Whole))
                .made(id("ben"), Some(when))
                .tinted(at as u8)
        });
    let mut marks: Vec<Mark> = marks.collect();
    marks[0].notes.push(note);
    marks[1].resolved = true;
    marks[4].label = "Signature".into();
    MarkBook::of(marks).unwrap()
}

#[test]
fn a_file_gives_every_mark_again() {
    let book = all();
    let text = write_marks(&book);
    assert_eq!(read_marks(&text).unwrap(), book);
    for mark in book.marks() {
        assert_eq!(read_mark(&write_mark(mark)).unwrap(), *mark);
    }
    assert_eq!(
        read_marks(&write_marks(&MarkBook::new())).unwrap(),
        MarkBook::new()
    );
}

/// The form that hosts store; it may only change with `MARK_FORMAT` (`MRK-040`).
#[test]
fn the_format_is_as_it_is_written_down() {
    let text = "Price: 12 euro";
    let spot = MarkSpot::new(MarkAnchor::Page(0)).area([0.1, 0.2, 0.3, 0.05]);
    let spot = spot.words(MarkWords::new(text, 7..9).unwrap());
    let when = Instant::from_millis(0);
    let mark = Mark::new(id("m1"), MarkKind::Underline, spot).made(id("ada"), when);
    let mark = mark.noted(MarkNote::new(id("n1"), id("ada"), "Ada", "Net?"));
    let mut book = MarkBook::new();
    book.apply(&MarkChange::Add(mark)).unwrap();
    let written: serde_json::Value = serde_json::from_str(&write_marks(&book)).unwrap();
    let expected = serde_json::json!({
        "marks": 1,
        "items": [{
            "id": "m1", "number": 1, "kind": "underline", "tint": 0,
            "by": "ada", "when": "1970-01-01T00:00:00Z",
            "spots": [{
                "on": { "page": 0 },
                "areas": [[0.1, 0.2, 0.3, 0.05]],
                "words": { "start": 7, "quote": "12", "before": "Price: ", "after": " euro" },
            }],
            "notes": [{ "id": "n1", "by": "ada", "name": "Ada", "text": "Net?" }],
        }],
    });
    assert_eq!(written, expected);
}

#[test]
fn another_text_is_refused_with_its_reason() {
    let code = |text: &str| read_marks(text).unwrap_err().code();
    assert_eq!(code(""), "invalid_domain");
    assert_eq!(code("[]"), "invalid_domain");
    assert_eq!(code(r#"{"marks":0,"items":[]}"#), "invalid_domain");
    assert_eq!(code(r#"{"marks":2,"items":[]}"#), "unsupported_version");
    assert_eq!(code(r#"{"marks":1,"items":[{}]}"#), "invalid_domain");
    assert_eq!(code(&"[".repeat(3_000_000)), "limit_exceeded");
    let good = write_marks(&all());
    for (from, to) in [
        ("\"pin\"", "\"comet\""),
        ("0.25", "1e39"),
        ("0.25", "-5000"),
        ("\"tint\":1", "\"tint\":200"),
        ("\"m1\"", "\"m0\""),
    ] {
        let bad = good.replacen(from, to, 1);
        assert_ne!(bad, good, "{from}");
        assert!(read_marks(&bad).is_err(), "{from} as {to}");
    }
}

#[test]
fn every_cut_text_is_refused_without_a_stop() {
    let good = write_marks(&all());
    for end in (0..good.len()).filter(|end| good.is_char_boundary(*end)) {
        assert!(read_marks(&good[..end]).is_err());
    }
}

#[test]
fn words_are_found_where_their_surroundings_are() {
    let text = "We deliver about 300 chairs in May, and about 300 tables in June.";
    let second = text.rfind("about 300").unwrap();
    let words = MarkWords::new(text, second - 1..second + 10).unwrap();
    assert_eq!(
        (words.quote.as_str(), words.range.start),
        ("about 300", second)
    );
    assert_eq!(words.find(text), Some(second..second + 9));
    // Words before it: the place moves along, and does not fall on the same words before.
    let longer = format!("Dear Ada, here is what we said on the phone. {text}");
    assert_eq!(
        words.find(&longer).unwrap().start,
        second + longer.len() - text.len()
    );
    let swapped = "In June about 300 tables, and we deliver about 300 chairs in May.";
    assert_eq!(
        words.find(swapped).unwrap().start,
        swapped.find("about").unwrap()
    );
    assert_eq!(words.find("We deliver about 400 tables."), None);
    assert_eq!(words.find(""), None);
    assert_eq!(MarkWords::new("a   b", 1..4), None);
    // Bytes within a letter go to its edges.
    assert_eq!(MarkWords::new("für", 2..2).map(|w| w.quote), None);
    assert_eq!(
        MarkWords::new("für", 2..3).unwrap().quote,
        "ür".split_at(2).0
    );
    assert_eq!(MarkWords::new("abc", 1..900).unwrap().quote, "bc");
}

#[test]
fn a_change_does_what_it_says_or_nothing() {
    let mut book = MarkBook::new();
    for name in ["a", "b", "c"] {
        book.apply(&MarkChange::Add(pin(name))).unwrap();
    }
    book.apply(&MarkChange::Remove(id("b"))).unwrap();
    book.apply(&MarkChange::Add(pin("d"))).unwrap();
    let numbers: Vec<u32> = book.marks().iter().map(|m| m.number).collect();
    assert_eq!(
        numbers,
        [1, 3, 4],
        "no number changes when another mark goes"
    );
    let (mark, note) = (id("a"), id("n"));
    let steps = [
        MarkChange::Note {
            mark: mark.clone(),
            note: MarkNote::new(note.clone(), id("ada"), "Ada", "One"),
        },
        MarkChange::Rewrite {
            mark: mark.clone(),
            note: note.clone(),
            text: "Two".into(),
        },
        MarkChange::Style {
            mark: mark.clone(),
            label: "Here".into(),
            tint: 2,
        },
        MarkChange::Resolve {
            mark: mark.clone(),
            resolved: true,
        },
        MarkChange::Place {
            mark: mark.clone(),
            spots: vec![MarkSpot::new(MarkAnchor::Page(1))],
        },
    ];
    for step in &steps {
        book.apply(step).unwrap();
    }
    let a = book.get(&mark).unwrap();
    assert_eq!((a.notes[0].text.as_str(), a.notes[0].edited), ("Two", true));
    assert_eq!((a.about().as_str(), a.tint, a.resolved), ("Here", 2, true));
    assert_eq!(a.spots[0].anchor, MarkAnchor::Page(1));
    let before = book.clone();
    let refused = [
        (MarkChange::Add(pin("a")), "duplicate_id"),
        (MarkChange::Remove(id("x")), "unknown_id"),
        (
            MarkChange::Erase {
                mark: mark.clone(),
                note: id("x"),
            },
            "unknown_id",
        ),
        (
            MarkChange::Place {
                mark: mark.clone(),
                spots: Vec::new(),
            },
            "invalid_domain",
        ),
        (
            MarkChange::Style {
                mark: mark.clone(),
                label: String::new(),
                tint: MARK_TINTS,
            },
            "invalid_domain",
        ),
        (steps[0].clone(), "duplicate_id"),
    ];
    for (change, code) in refused {
        assert_eq!(book.apply(&change).unwrap_err().code(), code, "{change:?}");
        assert_eq!(book, before);
    }
    book.apply(&MarkChange::Erase {
        mark: mark.clone(),
        note,
    })
    .unwrap();
    assert!(book.get(&mark).unwrap().notes.is_empty());
}

#[test]
fn limits_hold() {
    let many = (0..=MARKS).map(|n| pin(&n.to_string())).collect();
    assert_eq!(
        MarkBook::of(many),
        Err(ModelError::LimitExceeded { limit: "marks" })
    );
    let mut mark = pin("a");
    for n in 0..=MARK_NOTES {
        mark = mark.noted(MarkNote::new(id(&n.to_string()), id("ada"), "Ada", "x"));
    }
    assert_eq!(
        MarkBook::of(vec![mark]).unwrap_err().code(),
        "limit_exceeded"
    );
    let mut mark = pin("a");
    mark.spots[0].areas.push([0.0, f32::NAN, 1.0, 1.0]);
    assert_eq!(MarkBook::of(vec![mark]).unwrap_err().code(), "non_finite");
}

#[test]
fn numbers_are_given_once() {
    let mut marks = vec![pin("a"), pin("b"), pin("c")];
    marks[0].number = 7;
    marks[2].number = 7;
    let book = MarkBook::of(marks).unwrap();
    let numbers: Vec<u32> = book.marks().iter().map(|m| m.number).collect();
    assert_eq!(numbers, [7, 8, 9]);
}

#[test]
fn debug_output_holds_no_words() {
    let book = all();
    let add = MarkChange::Add(book.marks()[0].clone());
    let said = format!("{book:?} {add:?} {:?}", book.marks()[0].notes);
    for secret in [
        "Ada",
        "Enough",
        "about 300",
        "12 €",
        "Signature",
        "r/1",
        "form/name",
    ] {
        assert!(!said.contains(secret), "{secret}");
    }
}

#[test]
fn what_a_book_takes_can_be_read_again() {
    // Each of these signs takes six bytes in a file.
    let long = "\u{1}".repeat(MARK_TEXT);
    let full = |name: &str| {
        let note = |n: usize| MarkNote::new(id(&n.to_string()), id("ada"), "Ada", long.clone());
        (0..MARK_NOTES).fold(pin(name), |mark, n| mark.noted(note(n)))
    };
    let too_large = Err(ModelError::LimitExceeded { limit: "mark_file" });
    let mut book = MarkBook::new();
    let mut count = 0;
    let refused = loop {
        let before = book.clone();
        let done = book.apply(&MarkChange::Add(full(&count.to_string())));
        if done.is_err() {
            assert_eq!(book, before);
            break done;
        }
        count += 1;
    };
    assert_eq!(refused, too_large);
    assert_eq!(read_marks(&write_marks(&book)), Ok(book.clone()));
    let all: Vec<Mark> = (0..=count).map(|n| full(&n.to_string())).collect();
    assert_eq!(MarkBook::of(all), too_large.map(|()| MarkBook::new()));
    // Room comes back with a mark that goes.
    book.apply(&MarkChange::Remove(id("0"))).unwrap();
    book.apply(&MarkChange::Add(full("x"))).unwrap();
}
