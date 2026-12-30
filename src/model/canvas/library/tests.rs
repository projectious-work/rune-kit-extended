#![allow(clippy::unwrap_used)]

use std::collections::HashSet;

use serde_json::json;

use super::*;
use crate::model::canvas::{bounds, read_excalidraw};

#[test]
fn cnv148_a_library_comes_back_as_it_was() {
    let library = Library::starter();
    assert_eq!(read_library(&write_library(&library)).unwrap(), library);
    assert_eq!(
        read_library(&write_library(&Library::default())).unwrap(),
        Library::default()
    );
}

#[test]
fn cnv149_libraries_of_both_versions_are_read() {
    let shape = json!({ "type": "ellipse", "id": "e", "width": 10, "height": 10 });
    let picture = json!({ "type": "image", "id": "i", "fileId": "f" });
    let first =
        json!({ "type": "excalidrawlib", "version": 1, "library": [[shape, picture], [picture]] });
    let library = read_library(&first.to_string()).unwrap();
    assert_eq!(library.items.len(), 1);
    assert_eq!(library.items[0].name, "");
    assert_eq!(library.items[0].elements.len(), 1);
    let second = json!({ "type": "excalidrawlib", "version": 2, "libraryItems": [
        { "id": "x", "status": "published", "name": " A \n name ", "elements": [shape] },
    ]});
    let library = read_library(&second.to_string()).unwrap();
    assert_eq!(library.items[0].name, "A name");
    for bad in [
        json!({ "type": "excalidraw", "libraryItems": [] }),
        json!({ "type": "excalidrawlib" }),
        json!({ "type": "excalidrawlib", "libraryItems": [7] }),
        json!({ "type": "excalidrawlib", "libraryItems": [[{ "type": "ellipse", "x": 1e30 }]] }),
    ] {
        assert!(read_library(&bad.to_string()).is_err(), "{bad}");
    }
    assert!(read_excalidraw(&second.to_string()).is_err());
}

#[test]
fn cnv150_a_library_has_limits_and_a_refusal_changes_nothing() {
    let item = Library::starter().items.remove(0);
    let mut library = Library {
        items: vec![item.clone(); ITEMS],
    };
    let full = library.clone();
    assert!(library.add(item.clone()).is_err());
    let mut other = item.clone();
    other.elements.truncate(1);
    let more = Library {
        items: vec![other.clone()],
    };
    assert!(library.merge(more.clone()).is_err());
    assert_eq!(library, full);
    let shapes = json!({ "type": "excalidrawlib", "libraryItems":
        vec![vec![json!({ "type": "ellipse" })]; ITEMS + 1] });
    assert!(read_library(&shapes.to_string()).is_err());

    let mut library = Library { items: vec![item] };
    assert_eq!(library.merge(library.clone()).unwrap(), 0);
    assert_eq!(library.merge(more).unwrap(), 1);
    assert!(library.rename(1, "  New   name "));
    assert!(!library.rename(1, "New name"));
    assert!(!library.rename(9, "x"));
    assert_eq!(library.items[1].name, "New name");
    library.rename(1, &"x".repeat(500));
    assert_eq!(library.items[1].name.len(), ITEM_NAME);
}

#[test]
fn cnv151_the_starter_set_is_ready_to_use() {
    let library = Library::starter();
    let names: HashSet<&str> = library.items.iter().map(|i| i.name.as_str()).collect();
    assert_eq!(names.len(), Starter::ALL.len());
    for item in &library.items {
        let canvas = item.canvas().unwrap();
        for element in canvas.elements() {
            let [x, y, w, h] = bounds(element);
            assert!(x > -5.0 && y > -5.0, "{}: {x} {y}", item.name);
            assert!(x + w < 230.0 && y + h < 170.0, "{}", item.name);
        }
    }
    let german = Library::starter_named(|drawing| format!("{drawing:?}!"));
    assert_eq!(german.items[0].name, "Note!");
}
