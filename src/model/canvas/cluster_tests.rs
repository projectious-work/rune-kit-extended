#![allow(clippy::unwrap_used)]

use super::*;
use crate::model::canvas::{Attachment, Head, Note};

fn note(id: &str, at: [f32; 2], color: Option<Hue>, tag: &str, author: &str) -> Element {
    let note = Note {
        tags: (!tag.is_empty())
            .then(|| Tag::named(tag))
            .into_iter()
            .collect(),
        author: (!author.is_empty()).then(|| author.to_owned()),
        ..Note::new(id)
    };
    let area = [at[0], at[1], 100.0, 100.0];
    let mut element = Element::new(
        Id::new(id),
        Form::Object(Box::new(Object::Note(note))),
        area,
    );
    element.look.fill = color.map(CanvasColor::Named);
    element
}

fn board() -> (Canvas, Vec<Id>) {
    let mut canvas = Canvas::new();
    let all = [
        note("d", [10.0, 300.0], Some(Hue::Red), "", "Ben"),
        note("b", [150.0, 20.0], Some(Hue::Red), "late", "Ada"),
        note("a", [0.0, 0.0], None, "new", ""),
        note("c", [300.0, 10.0], Some(Hue::Yellow), "late", "Ada"),
    ];
    let ids = all.iter().map(|e| e.id.clone()).collect();
    canvas.add_all(all).unwrap();
    (canvas, ids)
}

fn names(piles: &[Pile]) -> Vec<Vec<&str>> {
    let members = |pile: &Pile| pile.members.iter().map(|id| canvas_name(id)).collect();
    piles.iter().map(members).collect()
}

fn canvas_name(id: &Id) -> &'static str {
    ["a", "b", "c", "d", "e", "f"]
        .into_iter()
        .find(|n| *n == id.as_str())
        .unwrap()
}

fn place(canvas: &Canvas, id: &str) -> [f32; 2] {
    let area = canvas.get(&Id::new(id)).unwrap().area;
    [area[0], area[1]]
}

#[test]
fn cnv210_piles_hold_what_has_the_same_mark() {
    let (canvas, ids) = board();
    let piles = cluster(&canvas, &ids, ClusterBy::Color);
    // Without a color of its own a note is yellow.
    assert_eq!(names(&piles), [vec!["a", "c"], vec!["b", "d"]]);
    assert_eq!(piles[1].color, Some(CanvasColor::Named(Hue::Red)));
    let piles = cluster(&canvas, &ids, ClusterBy::Tag);
    assert_eq!(names(&piles), [vec!["a"], vec!["b", "c"], vec!["d"]]);
    assert_eq!(piles[1].name.as_deref(), Some("late"));
    assert_eq!(piles[2].name, None);
    let piles = cluster(&canvas, &ids, ClusterBy::Author);
    assert_eq!(names(&piles), [vec!["b", "c"], vec!["d"], vec!["a"]]);
    assert!(cluster(&canvas, &[], ClusterBy::Tag).is_empty());
}

#[test]
fn cnv211_piles_stand_side_by_side() {
    let (mut canvas, ids) = board();
    let piles = cluster_out(
        &mut canvas,
        &ids,
        ClusterBy::Color,
        Arrangement::Column,
        20.0,
    );
    assert_eq!(place(&canvas, "a"), [0.0, 0.0]);
    assert_eq!(place(&canvas, "c"), [0.0, 120.0]);
    assert_eq!(place(&canvas, "b"), [160.0, 0.0]);
    assert_eq!(piles[1].area, [160.0, 0.0, 100.0, 220.0]);
}

#[test]
fn cnv212_rows_columns_grids_and_piles() {
    let places = |arrangement, gap| {
        let (mut canvas, ids) = board();
        lay_out(&mut canvas, &ids, arrangement, gap);
        ["a", "b", "c", "d"].map(|id| place(&canvas, id))
    };
    let row = [[0.0, 0.0], [110.0, 0.0], [220.0, 0.0], [330.0, 0.0]];
    assert_eq!(places(Arrangement::Row, 10.0), row);
    let grid = [[0.0, 0.0], [110.0, 0.0], [0.0, 110.0], [110.0, 110.0]];
    assert_eq!(places(Arrangement::Grid, 10.0), grid);
    let column = [[0.0, 0.0], [0.0, 100.0], [0.0, 200.0], [0.0, 300.0]];
    assert_eq!(places(Arrangement::Column, f32::NAN), column);
    let pile = [[0.0, 0.0], [12.0, 12.0], [24.0, 24.0], [36.0, 36.0]];
    assert_eq!(places(Arrangement::Pile, 10.0), pile);
}

#[test]
fn cnv213_groups_and_frames_move_as_one_and_locked_elements_stay() {
    let (mut canvas, mut ids) = board();
    canvas.change(&ids[2..], |e| e.groups = vec![Id::new("g")]);
    canvas.change(&ids[..1], |e| e.locked = true);
    let frame = Element::new(
        Id::new("e"),
        Form::Frame("F".into()),
        [500.0, 0.0, 200.0, 200.0],
    );
    let mut held = note("f", [520.0, 30.0], None, "", "");
    held.frame = Some(Id::new("e"));
    ids.push(frame.id.clone());
    ids.push(held.id.clone());
    canvas.add_all([frame, held]).unwrap();
    lay_out(&mut canvas, &ids, Arrangement::Column, 0.0);
    assert_eq!(place(&canvas, "d"), [10.0, 300.0]);
    // The group is as high as from the top of `a` to the end of `c`.
    assert_eq!(
        [place(&canvas, "a"), place(&canvas, "c")],
        [[0.0, 0.0], [300.0, 10.0]]
    );
    assert_eq!(
        [place(&canvas, "e"), place(&canvas, "f")],
        [[0.0, 210.0], [20.0, 240.0]]
    );
    assert_eq!(place(&canvas, "b"), [0.0, 110.0]);
}

#[test]
fn cnv214_an_arrow_between_elements_takes_no_place() {
    let (mut canvas, mut ids) = board();
    let mut arrow = Element::line(Id::new("e"), &[[0.0; 2], [9.0; 2]], [Head::None; 2]);
    if let Form::Line(line) = &mut arrow.form {
        line.ends[0] = Some(Attachment {
            to: Id::new("a"),
            at: [0.5; 2],
            gap: 0.0,
        });
    }
    ids.push(arrow.id.clone());
    canvas.add(arrow).unwrap();
    lay_out(&mut canvas, &ids, Arrangement::Row, 0.0);
    assert_eq!(place(&canvas, "d"), [300.0, 0.0]);
    let piles = cluster(&canvas, &ids, ClusterBy::Color);
    assert_eq!(piles.iter().map(|p| p.members.len()).sum::<usize>(), 4);
}

#[test]
fn cnv215_order_for_a_full_canvas_is_found_quickly() {
    let mut canvas = Canvas::new();
    let hues = Hue::ALL;
    let all = (0..20_000_usize).map(|n| {
        let at = [(n % 200) as f32 * 7.0, (n / 200) as f32 * 9.0];
        note(&format!("n{n}"), at, Some(hues[n % 9]), "", "")
    });
    canvas.add_all(all).unwrap();
    let ids: Vec<Id> = canvas.elements().map(|e| e.id.clone()).collect();
    let start = std::time::Instant::now();
    let piles = cluster_out(&mut canvas, &ids, ClusterBy::Color, Arrangement::Grid, 10.0);
    assert_eq!(piles.len(), 9);
    // A tenth of a second in a release; tests run without optimization.
    assert!(start.elapsed().as_secs() < 5, "{:?}", start.elapsed());
}
