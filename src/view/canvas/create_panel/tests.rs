//! Tests of the panel without a window, and of what it puts on a canvas.
#![allow(clippy::unwrap_used)]

use super::*;
use crate::model::canvas::{Canvas, Element, Form, Outline, Template};
use crate::view::canvas::CanvasState;

fn found(query: &str, messages: &CanvasCreateMessages) -> Vec<CreateItem> {
    let mut state = CreateState::new("c");
    state.set_query(query);
    let groups = state.shown(messages);
    groups.into_iter().flat_map(|(_, items)| items).collect()
}

fn all() -> impl Iterator<Item = CreateItem> {
    let messages = CanvasCreateMessages::default();
    let groups = CreateKind::ALL.map(|kind| kind.groups(&messages));
    let items = groups.into_iter().flatten().flat_map(|(_, items)| items);
    items.collect::<Vec<_>>().into_iter()
}

#[test]
fn cnv290_the_panel_offers_every_shape_and_template_once() {
    let items: Vec<_> = all().collect();
    let count = |item| items.iter().filter(|i| **i == item).count();
    for outline in Outline::ALL {
        assert_eq!(count(CreateItem::Outline(*outline)), 1, "{outline:?}");
    }
    for template in Template::ALL {
        assert_eq!(count(CreateItem::Template(template)), 1);
    }
    assert_eq!(
        items.len(),
        Outline::ALL.len() + 3 + 6 + Template::ALL.len()
    );
}

#[test]
fn cnv291_a_search_goes_through_all_kinds_and_knows_other_words() {
    let messages = CanvasCreateMessages::default();
    let flow = found("flow CHART", &messages);
    assert_eq!(flow, [CreateItem::Template(Template::Flowchart)]);
    assert_eq!(found("decision", &messages)[0], CreateItem::Diamond);
    assert_eq!(
        found("cylinder", &messages),
        [CreateItem::Outline(Outline::Cylinder)]
    );
    assert!(found("  ", &messages).len() > 40, "nothing is searched for");
    assert!(found("xyz", &messages).is_empty());
    let german = CanvasCreateMessages::german();
    assert_eq!(found("entscheidung", &german)[0], CreateItem::Diamond);
    assert_eq!(found("haftnotiz", &german), [CreateItem::Note]);
}

#[test]
fn cnv292_the_arrow_keys_go_through_the_lines_of_tiles() {
    let [a, b, c, d] = [
        CreateItem::Rectangle,
        CreateItem::Diamond,
        CreateItem::Ellipse,
        CreateItem::Note,
    ];
    let lines = [vec![a, b], vec![c], vec![d]];
    for (from, key, to) in [
        (None, Key::Down, Some(a)),
        (Some(a), Key::Right, Some(b)),
        (Some(b), Key::Right, Some(c)),
        (Some(b), Key::Down, Some(c)),
        (Some(c), Key::Left, Some(b)),
        (Some(c), Key::Up, Some(a)),
        (Some(a), Key::Up, Some(a)),
        (Some(d), Key::Down, Some(d)),
        (Some(d), Key::Right, Some(d)),
        (Some(a), Key::Left, Some(a)),
        (Some(a), Key::End, Some(d)),
        (Some(d), Key::Home, Some(a)),
        (Some(a), Key::Tab, None),
    ] {
        assert_eq!(step(&lines, from, &key), to, "{from:?} {key:?}");
    }
}

#[test]
fn cnv292_tiles_fill_the_width_and_none_is_too_narrow() {
    for width in [80.0, 276.0, 328.0, 700.0, 4_000.0] {
        let tiles = Tiles { width, gap: 8.0 };
        for item in [CreateItem::Rectangle, CreateItem::Template(Template::Swot)] {
            let (count, each) = tiles.fit(item);
            let count = f32::from(u8::try_from(count).unwrap());
            assert!(count * each + (count - 1.0) * 8.0 <= width);
            assert!(each >= TILE[usize::from(large(item))] - 1.0 || count == 1.0);
        }
    }
    let (count, _) = Tiles {
        width: 276.0,
        gap: 8.0,
    }
    .fit(CreateItem::Rectangle);
    assert_eq!(count, 3);
}

#[test]
fn cnv293_everything_offered_gets_on_the_canvas_in_one_step() {
    let words = TemplateWords::default();
    for item in all() {
        let mut state = CanvasState::new(Canvas::new());
        state.create(item, &words, None).unwrap();
        let made = state.canvas().elements().len();
        assert!(made >= 1, "{item:?}");
        assert!(!state.chosen().is_empty(), "{item:?}");
        state.create(item, &words, None).unwrap();
        assert_eq!(state.canvas().elements().len(), 2 * made, "{item:?}");
        assert!(state.undo() && state.undo(), "{item:?}");
        assert!(state.canvas().is_empty() && !state.can_undo(), "{item:?}");
        state.set_read_only(true);
        assert!(state.create(item, &words, None).is_err());
    }
}

#[test]
fn cnv294_a_template_stands_beside_what_is_there_or_where_it_is_wanted() {
    let words = TemplateWords::default();
    let item = CreateItem::Template(Template::Swot);
    let mut state = CanvasState::new(Canvas::new());
    state.create(item, &words, None).unwrap();
    state.create(item, &words, None).unwrap();
    state.create(item, &words, Some([-3_000.0, 0.0])).unwrap();
    let frames = state.canvas().elements();
    let frames = frames.filter(|e| matches!(e.form, Form::Frame(_)));
    let areas: Vec<[f32; 4]> = frames.map(|e: &Element| e.area).collect();
    let [first, second, third] = areas.as_slice() else {
        panic!("three frames")
    };
    assert!(second[0] > first[0] + first[2]);
    assert_eq!(second[1], first[1]);
    assert!((third[0] + third[2] / 2.0 + 3_000.0).abs() < 1.0);
}
