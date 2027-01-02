//! The panel for shapes, objects and templates, `CNV-290` to `CNV-295` and `CNV-385`.

use std::collections::BTreeSet;

use rune_kit_extended::model::canvas::{Form, Object, Outline, Template, TemplateWords};
use rune_kit_extended::rune::{Cx, El, Env, Key, Runtime};
use rune_kit_extended::rune_kit::{KitEnv, KitTheme};
use rune_kit_extended::view::canvas::{
    CanvasState, CreateItem, CreateKind, CreatePanel, CreateState,
};
use rune_kit_extended::view::messages::CanvasCreateMessages;

use crate::rig::{
    Control, act, close, control, controls, drawing, fits, has_words, holds, id, open, press_at,
    shape,
};
use crate::support::{nodes, press, settle, type_text};

struct Panel {
    state: CreateState,
    picked: Vec<CreateItem>,
    theme: KitTheme,
    width: f32,
}

fn view(s: &Panel, cx: &mut Cx<Panel>) -> El {
    let kit = s.theme.kit(&KitEnv::of(cx));
    CreatePanel::new(
        |s: &Panel| &s.state,
        |s| &mut s.state,
        |s, item, _| s.picked.push(item),
    )
    .width(s.width)
    .build(s, &kit)
}

fn open_panel(
    kind: CreateKind,
    size: (f32, f32),
    dark: bool,
    touch: bool,
    theme: KitTheme,
) -> Runtime<Panel> {
    let mut state = CreateState::new("create");
    state.set_kind(kind);
    let panel = Panel {
        state,
        picked: Vec::new(),
        theme,
        width: size.0,
    };
    let mut rt = Runtime::new(panel, view, size, Env::new(dark, 2.0));
    rt.set_touch_controls(touch);
    settle(&mut rt);
    rt
}

/// A window that is high enough for all tiles.
fn panel(kind: CreateKind) -> Runtime<Panel> {
    open_panel(kind, (400.0, 6_000.0), false, false, KitTheme::neutral())
}

fn words() -> CanvasCreateMessages {
    CanvasCreateMessages::default()
}

/// Everything that the panel offers, with its name.
fn items(words: &CanvasCreateMessages, kind: CreateKind) -> Vec<(CreateItem, String)> {
    match kind {
        CreateKind::Shapes => {
            let plain = [
                (CreateItem::Rectangle, words.rectangle.clone()),
                (CreateItem::Diamond, words.diamond.clone()),
                (CreateItem::Ellipse, words.ellipse.clone()),
            ];
            let others = Outline::ALL.iter();
            let others = others.map(|o| (CreateItem::Outline(*o), words.outline(*o).to_owned()));
            plain.into_iter().chain(others).collect()
        }
        CreateKind::Objects => vec![
            (CreateItem::Note, words.note.clone()),
            (CreateItem::Card, words.card.clone()),
            (CreateItem::Table, words.table.clone()),
            (CreateItem::Board, words.board.clone()),
            (CreateItem::Timeline, words.timeline.clone()),
            (CreateItem::Mind, words.mind.clone()),
        ],
        _ => Template::ALL
            .iter()
            .map(|t| (CreateItem::Template(*t), words.template(*t).to_owned()))
            .collect(),
    }
}

/// `CNV-290`, `CNV-380`: each shape, object and template is offered exactly once, and a press reports it.
#[test]
fn cnv290_each_thing_is_offered_once_and_reported() {
    for kind in CreateKind::ALL {
        let mut rt = panel(kind);
        for (item, name) in items(&words(), kind) {
            let own = controls(&rt, &name);
            assert_eq!(own.len(), 1, "{name}");
            press_at(&mut rt, own[0].middle());
            assert_eq!(rt.state.picked, [item], "{name}");
            rt.update(|s, _| s.picked.clear());
        }
    }
}

/// `CNV-291`: the search finds tiles of all kinds by every word, in upper or lower case, and counts them.
#[test]
fn cnv291_the_search_finds_things_of_all_kinds() {
    let words = words();
    let mut rt = panel(CreateKind::Shapes);
    act(&mut rt, &words.search);
    type_text(&mut rt, "MIND");
    assert!(!controls(&rt, &words.mind).is_empty());
    assert!(!controls(&rt, &words.mind_map).is_empty());
    assert!(controls(&rt, &words.cloud).is_empty());
    let shown = CreateKind::ALL.iter().flat_map(|kind| items(&words, *kind));
    let names: BTreeSet<String> = shown.map(|(_, name)| name).collect();
    let tiles: usize = names.iter().map(|name| controls(&rt, name).len()).sum();
    let all = nodes(&mut rt);
    let said = all.iter().filter_map(|n| n["name"].as_str());
    let said: Vec<&str> = said.filter(|t| fits(&words.found, t)).collect();
    assert!(
        said.iter().any(|t| has_words(t, &tiles.to_string())),
        "{said:?} {tiles}"
    );
    // The first is the one on the left of the upper line. Things of two kinds may have the same name.
    let all = CreateKind::ALL.iter().flat_map(|kind| items(&words, *kind));
    let all: Vec<(CreateItem, String)> = all.collect();
    let first = names.iter().flat_map(|name| {
        let own = controls(&rt, name).into_iter();
        own.map(move |c| (c.rect[1].round(), c.rect[0].round(), name))
    });
    let first = first.min_by(|a, b| (a.0, a.1).partial_cmp(&(b.0, b.1)).unwrap());
    let first = first.expect("something was found").2;
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.picked.len(), 1);
    let picked = all
        .iter()
        .find(|(item, name)| *item == rt.state.picked[0] && name == first);
    assert!(
        picked.is_some(),
        "{:?} is not {first}, the first",
        rt.state.picked
    );
    press(&mut rt, Key::Escape);
    assert!(
        !controls(&rt, &words.cloud).is_empty(),
        "the search is over"
    );
    // Every word has to be there: no name has both of these.
    type_text(&mut rt, "mind cloud");
    assert!(controls(&rt, &words.mind).is_empty() && controls(&rt, &words.cloud).is_empty());
}

/// `CNV-291`: Enter takes the first of what was found.
#[test]
fn cnv291_enter_takes_the_first() {
    let words = words();
    let mut rt = panel(CreateKind::Shapes);
    act(&mut rt, &words.search);
    type_text(&mut rt, &words.octagon);
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.picked, [CreateItem::Outline(Outline::Octagon)]);
}

fn tiles(rt: &Runtime<Panel>, kind: CreateKind) -> Vec<(CreateItem, Control)> {
    let all = items(&words(), kind).into_iter();
    all.map(|(item, name)| (item, control(rt, &name))).collect()
}

/// `CNV-292`: the arrow keys, Home and End go through the tiles in their lines.
#[test]
fn cnv292_the_keys_go_through_the_lines_of_tiles() {
    let mut rt = panel(CreateKind::Shapes);
    let mut all = tiles(&rt, CreateKind::Shapes);
    all.sort_by(|a, b| {
        let at = |c: &Control| (c.rect[1].round(), c.rect[0].round());
        at(&a.1).partial_cmp(&at(&b.1)).unwrap()
    });
    let line = all
        .iter()
        .filter(|t| close(t.1.rect[1], all[0].1.rect[1], 1.0))
        .count();
    assert!(line >= 2, "{line} tiles in a line");
    press_at(&mut rt, all[0].1.middle());
    let take = |rt: &mut Runtime<Panel>, key: Key| {
        press(rt, key);
        rt.update(|s, _| s.picked.clear());
        press(rt, Key::Enter);
        rt.state.picked.last().copied().expect("Enter takes it")
    };
    assert_eq!(take(&mut rt, Key::Right), all[1].0);
    assert_eq!(take(&mut rt, Key::Left), all[0].0);
    let below = take(&mut rt, Key::Down);
    let below = &all.iter().find(|t| t.0 == below).unwrap().1.rect;
    assert!(below[1] > all[0].1.rect[1] && close(below[0], all[0].1.rect[0], 1.0));
    assert_eq!(take(&mut rt, Key::Up), all[0].0);
    assert_ne!(take(&mut rt, Key::End), all[0].0);
    assert_eq!(take(&mut rt, Key::Home), all[0].0);
    rt.update(|s, _| s.picked.clear());
    press(&mut rt, Key::Text(" ".into()));
    assert_eq!(rt.state.picked, [all[0].0]);
}

/// `CNV-292`: the tiles fill the width of the panel.
#[test]
fn cnv292_the_tiles_fill_the_width() {
    for width in [360.0, 400.0, 470.0, 530.0] {
        let size = (width, 6_000.0);
        let rt = open_panel(CreateKind::Shapes, size, false, false, KitTheme::neutral());
        let all = tiles(&rt, CreateKind::Shapes);
        let left = all.iter().map(|t| t.1.rect[0]).fold(f32::MAX, f32::min);
        let right = all
            .iter()
            .map(|t| t.1.rect[0] + t.1.rect[2])
            .fold(0.0, f32::max);
        // As much room at the right as at the left, up to a scroll bar.
        assert!(width - right <= left + 16.0, "{width}: {left} {right}");
    }
}

/// `CNV-293`: each thing is put on the drawing in one step and chosen.
#[test]
fn cnv293_each_thing_is_one_step_and_chosen() {
    let texts = TemplateWords::default();
    for kind in CreateKind::ALL {
        for (item, name) in items(&words(), kind) {
            let start = drawing([shape("s", "", [0.0, 0.0, 50.0, 50.0])]);
            let mut state = CanvasState::new(start.clone());
            state.create(item, &texts, Some([300.0, 300.0])).unwrap();
            let chosen = state.chosen().to_vec();
            assert!(!chosen.is_empty() && !chosen.contains(&id("s")), "{name}");
            assert!(state.canvas().elements().len() > 1, "{name}");
            assert!(state.undo());
            assert_eq!(*state.canvas(), start, "{name}");
            assert!(!state.can_undo());
            state.set_read_only(true);
            assert!(state.create(item, &texts, None).is_err(), "{name}");
            assert_eq!(*state.canvas(), start);
        }
    }
}

/// `CNV-293`: what is put down is what was chosen in the panel.
#[test]
fn cnv293_the_right_thing_is_put_down() {
    let texts = TemplateWords::default();
    let put = |item| {
        let mut state = CanvasState::new(drawing([]));
        state.create(item, &texts, Some([0.0, 0.0])).unwrap();
        state.canvas().elements().next().unwrap().form.clone()
    };
    assert_eq!(put(CreateItem::Diamond), Form::Diamond);
    assert_eq!(
        put(CreateItem::Outline(Outline::Star)),
        Form::Shape(Outline::Star)
    );
    let object = |item| match put(item) {
        Form::Object(object) => *object,
        other => panic!("{other:?}"),
    };
    assert!(matches!(object(CreateItem::Note), Object::Note(_)));
    assert!(matches!(object(CreateItem::Card), Object::Card(_)));
    assert!(matches!(object(CreateItem::Table), Object::Table(_)));
    assert!(matches!(object(CreateItem::Mind), Object::Mind(_)));
    use rune_kit_extended::model::canvas::Layout;
    for (item, layout) in [
        (CreateItem::Board, Layout::Columns),
        (CreateItem::Timeline, Layout::Timeline),
    ] {
        let Object::Records(list) = object(item) else {
            panic!("no list");
        };
        assert_eq!(list.layout, layout);
    }
}

/// `CNV-294`: a template without a place goes to the right of everything and is shown.
#[test]
fn cnv294_a_template_goes_to_the_right_and_is_shown() {
    let start = drawing([
        shape("a", "", [0.0, 0.0, 400.0, 300.0]),
        shape("b", "", [900.0, -200.0, 400.0, 300.0]),
    ]);
    for template in [Template::Kanban, Template::Swot, Template::MindMap] {
        let mut rt = open(start.clone());
        rt.update(|s, _| {
            let item = CreateItem::Template(template);
            s.state
                .create(item, &TemplateWords::default(), None)
                .unwrap();
        });
        settle(&mut rt);
        let canvas = rt.state.state.canvas();
        let frame = canvas.elements().find(|e| matches!(e.form, Form::Frame(_)));
        let area = frame.unwrap().area;
        assert!(area[0] >= 1_300.0, "{area:?}");
        let shown = rt.state.state.spot().shown;
        assert!(holds(shown, area), "{template:?}: {area:?} in {shown:?}");
    }
}

/// `CNV-295`: light, dark, in German and 360 points wide, with tiles of 44 points inside of the panel.
#[test]
fn cnv295_the_tiles_are_large_and_inside() {
    let german = CanvasCreateMessages::german();
    for dark in [false, true] {
        for touch in [false, true] {
            let theme = KitTheme::neutral().with_ext(german.clone());
            for kind in CreateKind::ALL {
                let rt = open_panel(kind, (360.0, 6_000.0), dark, touch, theme.clone());
                for (_, name) in items(&german, kind) {
                    let tile = control(&rt, &name).rect;
                    assert!(tile[2] >= 44.0 && tile[3] >= 44.0, "{name}: {tile:?}");
                    assert!(
                        tile[0] >= 0.0 && tile[0] + tile[2] <= 360.5,
                        "{name}: {tile:?}"
                    );
                }
            }
        }
    }
}

/// `CNV-385`: the picture of a template shows its own columns, lanes and cards. Boards that differ in
/// them have pictures that differ, and each is drawn with more than one color.
#[test]
fn cnv385_the_picture_of_a_template_is_its_own() {
    let mut rt = panel(CreateKind::Templates);
    let all = tiles(&rt, CreateKind::Templates);
    let picture = crate::rig::Picture::of(&mut rt, (400.0, 6_000.0));
    let boards = [
        rune_kit_extended::model::canvas::Template::Kanban,
        rune_kit_extended::model::canvas::Template::SprintBoard,
        rune_kit_extended::model::canvas::Template::SprintPlanning,
        rune_kit_extended::model::canvas::Template::RiskBoard,
    ];
    let pictures: Vec<_> = boards
        .iter()
        .map(|own| {
            let tile = all
                .iter()
                .find(|(item, _)| *item == CreateItem::Template(*own));
            let [x, y, w, h] = tile.expect("a tile").1.rect;
            // The upper half holds the picture; the name stands below it.
            picture.part([x + 4.0, y + 4.0, w - 8.0, h / 2.0])
        })
        .collect();
    for (n, one) in pictures.iter().enumerate() {
        let mut colors = one.clone();
        colors.sort_unstable();
        colors.dedup();
        assert!(colors.len() > 2, "{:?}", boards[n]);
        for other in &pictures[n + 1..] {
            assert!(one != other, "{:?} looks like another board", boards[n]);
        }
    }
}

/// `CNV-290`: each tile has a picture above or beside its name, so more than the color of its ground is
/// where the name is not.
#[test]
fn cnv290_each_tile_has_a_picture() {
    let size = (400.0, 6_000.0);
    for kind in CreateKind::ALL {
        let mut rt = open_panel(kind, size, false, false, KitTheme::neutral());
        let all = tiles(&rt, kind);
        let picture = crate::rig::Picture::of(&mut rt, size);
        for (item, tile) in all {
            let name = &items(&words(), kind)
                .into_iter()
                .find(|(own, _)| *own == item)
                .unwrap()
                .1;
            let [x, y, w, h] = tile.rect;
            let inner = [x + 3.0, y + 3.0, w - 6.0, h - 6.0];
            let elements = rt.elements();
            let text = elements.iter().find(|e| {
                e.text.as_deref() == Some(name.as_str()) && crate::rig::overlap(e.rect, tile.rect)
            });
            // Without a text that shows, all of the tile is the picture.
            let part = text.map_or(inner, |e| {
                let above = [inner[0], inner[1], inner[2], e.rect[1] - inner[1]];
                let beside = [inner[0], inner[1], e.rect[0] - inner[0], inner[3]];
                if above[3] * above[2] > beside[2] * beside[3] {
                    above
                } else {
                    beside
                }
            });
            assert!(picture.contrast(part) > 1.1, "{name} has no picture");
        }
    }
}
