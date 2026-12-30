//! Tests of the state and of the way through the tiles, without a window.
#![allow(clippy::unwrap_used)]

use super::state::Note;
use super::*;
use crate::model::base::Id;
use crate::model::canvas::{Canvas, Element, Form, Library, write_library};

fn drawing(name: &str) -> Canvas {
    let mut canvas = Canvas::new();
    let element = Element::new(Id::new(name), Form::Rectangle, [0.0, 0.0, 10.0, 10.0]);
    canvas.add_all([element]).unwrap();
    canvas
}

#[test]
fn cnv154_the_arrow_keys_go_through_the_lines_of_tiles() {
    let tiles = Tiles {
        count: 3,
        width: 90.0,
    };
    for (from, key, to) in [
        (None, Key::Down, Some(0)),
        (None, Key::End, Some(6)),
        (Some(0), Key::Left, Some(0)),
        (Some(2), Key::Right, Some(3)),
        (Some(1), Key::Down, Some(4)),
        (Some(4), Key::Down, Some(6)),
        (Some(6), Key::Down, Some(6)),
        (Some(1), Key::Up, Some(1)),
        (Some(5), Key::Up, Some(2)),
        (Some(5), Key::Home, Some(0)),
        (Some(9), Key::Right, Some(0)),
        (Some(1), Key::Tab, None),
    ] {
        assert_eq!(tiles.step(from, 7, &key), to, "{from:?} {key:?}");
    }
    assert_eq!(tiles.step(None, 0, &Key::Down), None);
    assert_eq!(Tiles::fit(288.0, 8.0).count, 3);
    assert_eq!(Tiles::fit(20.0, 8.0).count, 1);
}

#[test]
fn cnv155_a_search_finds_all_words_of_a_name_also_of_one_without() {
    let messages = CanvasLibraryMessages::german();
    let mut state = LibraryState::new("l", messages.library());
    state.set_query("HAFT notiz");
    assert_eq!(state.shown(&messages).len(), 1);
    assert!(state.add(&drawing("a"), " "));
    assert_eq!(state.query.text, "", "what is new shows");
    state.set_query("zeichnung 19");
    assert_eq!(state.shown(&messages), [18]);
    state.set_query("x".repeat(500));
    assert_eq!(state.query.text.len(), 100);
}

#[test]
fn cnv156_a_drawing_is_added_named_deleted_and_brought_back() {
    let mut state = LibraryState::new("l", Library::starter());
    let before = state.library().clone();
    assert!(state.add(&drawing("a"), "Box"));
    assert!(state.edits());
    assert_eq!(state.current, Some(18));
    state.name.replace_text("A  large box");
    assert!(state.named());
    assert_eq!(state.library().items[18].name, "A large box");
    assert!(!state.named(), "the same name is no change");
    let full = state.library().clone();
    assert!(state.remove());
    assert_eq!(*state.library(), before);
    assert!(!state.remove(), "nothing is chosen");
    assert!(state.bring_back());
    assert_eq!(*state.library(), full);
    assert!(!state.bring_back());
}

#[test]
fn cnv157_a_file_adds_what_is_new_and_a_wrong_one_is_told() {
    let mut state = LibraryState::new("l", Library::default());
    let text = write_library(&Library::starter());
    assert_eq!(state.read(&text), Ok(18));
    assert_eq!(state.read(&text), Ok(0));
    let revision = state.revision();
    assert!(state.read("{}").is_err());
    assert!(matches!(state.note, Some(Note::Foreign)));
    assert!(!state.add(&Canvas::new(), "nothing"));
    assert!(matches!(state.note, Some(Note::Pictures)));
    assert_eq!(state.revision(), revision);
    let one = LibraryItem::new("one", &drawing("a")).unwrap();
    let many = Library {
        items: vec![one; 1_000],
    };
    state.set_library(many);
    assert!(!state.add(&drawing("b"), "one more"));
    assert!(matches!(state.note, Some(Note::Full)));
}
