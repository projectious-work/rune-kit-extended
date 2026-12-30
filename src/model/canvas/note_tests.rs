#![allow(clippy::unwrap_used)]

use super::*;

fn note(canvas: &Canvas, id: &Id) -> Note {
    match &canvas.get(id).unwrap().form {
        Form::Object(object) => match &**object {
            Object::Note(note) => note.clone(),
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

#[test]
fn cnv200_each_line_or_cell_is_a_note() {
    assert_eq!(
        note_texts("one\r\n\n  two \nthree"),
        ["one", "two", "three"]
    );
    let cells = "a\tb\n\"two\nlines\"\t\"say \"\"yes\"\"\"\r\n\t\t\nend";
    assert_eq!(
        note_texts(cells),
        ["a", "b", "two\nlines", "say \"yes\"", "end"]
    );
    // A quotation in a line of text is no cell.
    assert_eq!(
        note_texts("\"Hello\" she said\nx"),
        ["\"Hello\" she said", "x"]
    );
    assert_eq!(note_texts("\"open\nend"), ["\"open", "end"]);
    assert!(note_texts(" \n\t\r\n").is_empty());
}

#[test]
fn cnv201_many_notes_stop_at_the_limits() {
    assert_eq!(note_texts(&"x\n".repeat(5_000)).len(), NOTES);
    let long = note_texts(&"ä".repeat(TEXT));
    assert!(long.len() == 1 && long[0].len() <= TEXT);
    let long = note_texts(&format!("\"{}\"", "ä\n".repeat(3 * TEXT)));
    assert!(long.len() == 1 && long[0].len() <= TEXT);
}

#[test]
fn cnv202_many_notes_stand_in_rows_around_the_point() {
    let mut canvas = Canvas::new();
    let texts: Vec<String> = (0..5).map(|n| n.to_string()).collect();
    let red = CanvasColor::Named(Hue::Red);
    let ids = add_notes(&mut canvas, &texts, &Note::default(), Some(red), [0.0; 2]).unwrap();
    let area = |at: usize| canvas.get(&ids[at]).unwrap().area;
    assert_eq!(area(0), [-320.0, -210.0, 200.0, 200.0]);
    assert_eq!(area(2)[..2], [120.0, -210.0]);
    assert_eq!(area(3)[..2], [-320.0, 10.0]);
    assert_eq!(note(&canvas, &ids[4]).text, "4");
    assert_eq!(canvas.get(&ids[4]).unwrap().look.fill, Some(red));
    let more = add_notes(&mut canvas, &texts, &Note::default(), None, [0.0; 2]).unwrap();
    assert!(more.iter().all(|id| !ids.contains(id)));
    let none = add_notes(&mut canvas, &[], &Note::default(), None, [0.0; 2]);
    assert_eq!(none.unwrap(), []);
    // All or none.
    let before = canvas.clone();
    let wrong = ["fine".to_owned(), "x".repeat(TEXT + 1)];
    assert!(add_notes(&mut canvas, &wrong, &Note::default(), None, [0.0; 2]).is_err());
    assert_eq!(canvas, before);
}

#[test]
fn cnv203_a_note_keeps_its_limits() {
    let fine = Note {
        tags: vec![Tag::named("a"); TAGS],
        ..Note::new("x")
    };
    assert!(fine.check().is_ok());
    let tags = Note {
        tags: vec![Tag::named("a"); TAGS + 1],
        ..Note::default()
    };
    let author = Note {
        author: Some("x".repeat(NAME + 1)),
        ..Note::default()
    };
    let reactions = Note {
        reactions: vec![NoteReaction::default(); REACTIONS + 1],
        ..Note::default()
    };
    for wrong in [Note::new("x".repeat(TEXT + 1)), tags, author, reactions] {
        assert!(wrong.check().is_err());
    }
}

#[test]
fn cnv204_a_reaction_is_given_once_and_taken_back() {
    let mut note = Note::new("x");
    note.reactions.push(NoteReaction {
        sign: ReactionSign::Idea,
        count: 2,
        mine: false,
    });
    note.react(ReactionSign::Idea);
    assert_eq!((note.reactions[0].count, note.reactions[0].mine), (3, true));
    note.react(ReactionSign::Idea);
    assert_eq!(
        (note.reactions[0].count, note.reactions[0].mine),
        (2, false)
    );
    note.react(ReactionSign::Love);
    note.react(ReactionSign::Love);
    assert_eq!(note.reactions.len(), 1);
}

#[test]
fn cnv205_a_tag_has_the_same_color_everywhere() {
    assert_eq!(Tag::named("urgent"), Tag::named("urgent"));
    let colors: HashSet<CanvasColor> = ["a", "b", "c", "d"].map(|n| Tag::named(n).color).into();
    assert!(colors.len() > 1 && !colors.contains(&CanvasColor::default()));
}
