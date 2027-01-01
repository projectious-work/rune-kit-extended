//! `graph-editing@v1` in a tree diagram: dragging, names, the choice of a target and the keys.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::graph::{EditHistory, Tree, TreeChange, TreeItem};
use rune_kit_extended::rune::{El, Key, Mods, Runtime, TouchPhase};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::graph::{
    GraphEdit, TreeDiagramEvent, TreeDiagramState, TreeDiagramView,
};

use super::{
    App, PHONE, WINDOW, click, command, drag, hold, middle, pictures, press, press_with, rect, run,
    settle, shows, spoken, tap, write,
};

struct Own {
    tree: TreeDiagramState,
    history: EditHistory<Tree>,
    refuses: bool,
    events: Vec<TreeDiagramEvent>,
}

fn own() -> Own {
    let item = |id: &str, name: &str, above: &str| {
        let item = TreeItem::new(id, name).detail("Role");
        if above.is_empty() {
            item
        } else {
            item.below(above)
        }
    };
    let items = vec![
        item("ada", "Ada", ""),
        item("ben", "Ben", "ada"),
        item("cleo", "Cleo", "ada"),
        item("dan", "Dan", "ada"),
        item("eva", "Eva", "ben"),
        item("finn", "Finn", "cleo"),
    ];
    let history = EditHistory::new(Tree::new(items).unwrap());
    let mut tree = TreeDiagramState::new("org");
    tree.show(&history);
    Own {
        tree,
        history,
        refuses: false,
        events: Vec::new(),
    }
}

fn edited(own: &mut Own, edit: GraphEdit<TreeChange>) {
    match edit {
        _ if own.refuses => {}
        GraphEdit::Proposed(change) => own.history.apply(&change).unwrap(),
        GraphEdit::Undo => assert!(own.history.undo()),
        GraphEdit::Redo => assert!(own.history.redo()),
        _ => {}
    }
    own.tree.show(&own.history);
}

fn build(app: &App<Own>, kit: &Kit) -> El {
    TreeDiagramView::new(
        "Who works for whom",
        |a: &App<Own>| &a.own.tree,
        |a: &mut App<Own>| &mut a.own.tree,
    )
    .on_event(|a: &mut App<Own>, event, _| a.own.events.push(event))
    .on_edit(|a: &mut App<Own>, edit, _| edited(&mut a.own, edit))
    .build(app, kit)
}

fn start() -> Runtime<App<Own>> {
    run(own(), build, false, WINDOW)
}

/// The names of those below an entry, in their order.
fn below(rt: &Runtime<App<Own>>, id: &str) -> Vec<String> {
    let tree = rt.state.own.history.now();
    let at = tree.position(&Id::new(id)).unwrap();
    let names = tree.children(at).iter();
    names
        .map(|at| tree.items()[*at].name().to_owned())
        .collect()
}

fn selected(rt: &Runtime<App<Own>>) -> Option<&str> {
    rt.state.own.tree.selected().map(Id::as_str)
}

fn choose(rt: &mut Runtime<App<Own>>, id: &str) {
    let at = middle(rt, &format!("org/node/{id}"));
    tap(rt, at, 1);
    assert_eq!(selected(rt), Some(id));
}

#[test]
fn gre_030_a_card_dropped_on_another_one_goes_below_it() {
    let mut rt = start();
    let before = rect(&rt, "org/node/dan");
    let (from, to) = (middle(&rt, "org/node/eva"), middle(&rt, "org/node/dan"));
    drag(&mut rt, from, to);
    assert_eq!(below(&rt, "dan"), ["Eva"]);
    assert!(below(&rt, "ben").is_empty());
    assert_eq!(selected(&rt), Some("eva"));
    // The new entry above it stays where it was in the pane.
    let after = rect(&rt, "org/node/dan");
    assert!((before[0] - after[0]).abs() < 2.0 && (before[1] - after[1]).abs() < 2.0);
    command(&mut rt, 'z', false);
    assert_eq!(below(&rt, "ben"), ["Eva"]);
}

#[test]
fn gre_030_a_card_dropped_beside_another_one_stands_beside_it() {
    let mut rt = start();
    let from = middle(&rt, "org/node/dan");
    let [x, y, _, h] = rect(&rt, "org/node/ben");
    drag(&mut rt, from, [x + 4.0, y + h / 2.0]);
    assert_eq!(below(&rt, "ada"), ["Dan", "Ben", "Cleo"]);
    let from = middle(&rt, "org/node/dan");
    let [x, y, w, h] = rect(&rt, "org/node/cleo");
    drag(&mut rt, from, [x + w - 4.0, y + h / 2.0]);
    assert_eq!(below(&rt, "ada"), ["Ben", "Cleo", "Dan"]);
}

#[test]
fn gre_022_what_does_not_fit_changes_nothing() {
    let mut rt = start();
    let (from, to) = (middle(&rt, "org/node/ben"), middle(&rt, "org/node/eva"));
    hold(&mut rt, from, to);
    rt.pointer_up(to[0], to[1]);
    settle(&mut rt);
    assert!(!rt.state.own.history.can_undo(), "not below itself");
    // Neither does a drop beside everything or on the entry above.
    drag(&mut rt, from, [from[0], from[1] + 500.0]);
    let above = middle(&rt, "org/node/ada");
    drag(&mut rt, from, above);
    assert!(!rt.state.own.history.can_undo());
    // The host has the last word.
    rt.state.own.refuses = true;
    let _ = rt.take_announcements();
    let dan = middle(&rt, "org/node/dan");
    drag(&mut rt, to, dan);
    assert_eq!(below(&rt, "ben"), ["Eva"]);
    let said = format!("{:?}", rt.take_announcements());
    assert!(said.contains("Not possible"), "{said}");
    rt.state.own.refuses = false;
    drag(&mut rt, to, dan);
    let said = format!("{:?}", rt.take_announcements());
    assert!(said.contains("Eva moved"), "{said}");
}

#[test]
fn gre_025_a_double_press_gives_a_name() {
    let mut rt = start();
    let at = middle(&rt, "org/node/ben");
    tap(&mut rt, at, 2);
    assert!(shows(&rt, "org/name/0"));
    write(&mut rt, "Bea");
    press(&mut rt, Key::Enter);
    assert_eq!(below(&rt, "ada"), ["Bea", "Cleo", "Dan"]);
    assert!(!shows(&rt, "org/name/0"));
    // Escape leaves the name, and the keys go to the drawing again.
    press(&mut rt, Key::Function(2));
    write(&mut rt, "Nobody");
    press(&mut rt, Key::Escape);
    assert_eq!(below(&rt, "ada"), ["Bea", "Cleo", "Dan"]);
    press(&mut rt, Key::Right);
    assert_eq!(selected(&rt), Some("cleo"));
    // A press beside the box takes what was typed.
    press(&mut rt, Key::Function(2));
    write(&mut rt, "Cle");
    let far = rect(&rt, "org/pane");
    tap(&mut rt, [far[0] + 5.0, far[1] + far[3] - 5.0], 1);
    assert_eq!(below(&rt, "ada"), ["Bea", "Cle", "Dan"]);
}

#[test]
fn gre_025_a_very_long_name_stays_until_it_is_typed() {
    let long = "->".repeat(20_000);
    let mut own = own();
    let mut items = own.history.now().items().to_vec();
    items[1] = TreeItem::new("ben", &long).below("ada");
    own.history = EditHistory::new(Tree::new(items).unwrap());
    own.tree.show(&own.history);
    let mut rt = run(own, build, false, WINDOW);
    let at = middle(&rt, "org/node/ben");
    tap(&mut rt, at, 2);
    press(&mut rt, Key::Enter);
    assert!(!shows(&rt, "org/name/0"));
    assert_eq!(below(&rt, "ada"), [&long, "Cleo", "Dan"]);
    tap(&mut rt, at, 2);
    write(&mut rt, "Bea");
    press(&mut rt, Key::Enter);
    assert_eq!(below(&rt, "ada"), ["Bea", "Cleo", "Dan"]);
}

#[test]
fn gre_031_entries_are_added_and_deleted() {
    let mut rt = start();
    choose(&mut rt, "dan");
    click(&mut rt, "org/edit/add");
    write(&mut rt, "Gus");
    click(&mut rt, "org/name/done");
    assert_eq!(below(&rt, "dan"), ["Gus"]);
    assert_eq!(selected(&rt), Some("entry-1"));
    press(&mut rt, Key::Delete);
    assert!(below(&rt, "dan").is_empty());
    assert_eq!(selected(&rt), Some("dan"));
    // Everything can go, and come back.
    choose(&mut rt, "ada");
    click(&mut rt, "org/edit/delete");
    assert!(rt.state.own.history.now().items().is_empty());
    assert!(matches!(
        rt.state.own.events.last(),
        Some(TreeDiagramEvent::Selected(None))
    ));
    click(&mut rt, "org/edit/undo");
    assert_eq!(rt.state.own.history.now().items().len(), 6);
    click(&mut rt, "org/edit/redo");
    click(&mut rt, "org/edit/add");
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.own.history.now().items().len(), 1);
}

#[test]
fn gre_024_the_keys_do_what_a_drag_does() {
    let mut rt = start();
    choose(&mut rt, "cleo");
    let alt = Mods {
        alt: true,
        ..Mods::default()
    };
    press_with(&mut rt, Key::Left, alt);
    assert_eq!(below(&rt, "ada"), ["Cleo", "Ben", "Dan"]);
    press_with(&mut rt, Key::Right, alt);
    press_with(&mut rt, Key::Down, alt);
    assert_eq!(below(&rt, "ben"), ["Eva", "Cleo"]);
    press_with(&mut rt, Key::Up, alt);
    assert_eq!(below(&rt, "ada"), ["Ben", "Cleo", "Dan"]);
    // At the end nothing happens, and it is no step.
    choose(&mut rt, "dan");
    press_with(&mut rt, Key::Right, alt);
    assert_eq!(below(&rt, "ada"), ["Ben", "Cleo", "Dan"]);
}

#[test]
fn gre_024_a_target_is_chosen_from_a_list_or_in_the_drawing() {
    let mut rt = start();
    choose(&mut rt, "eva");
    click(&mut rt, "org/edit/place");
    let said = spoken(&rt);
    assert!(said.contains("Move Eva below") && said.contains("Top level"));
    assert!(!shows(&rt, "org/choice/to/eva"));
    assert!(!shows(&rt, "org/choice/to/ben"), "it is there already");
    write(&mut rt, "cl");
    press(&mut rt, Key::Enter);
    assert_eq!(below(&rt, "cleo"), ["Finn", "Eva"]);
    click(&mut rt, "org/edit/place");
    let at = middle(&rt, "org/node/dan");
    tap(&mut rt, at, 1);
    assert_eq!(below(&rt, "dan"), ["Eva"]);
    click(&mut rt, "org/edit/place");
    click(&mut rt, "org/choice/top");
    assert_eq!(rt.state.own.history.now().roots().len(), 2);
    click(&mut rt, "org/edit/place");
    press(&mut rt, Key::Escape);
    assert!(!shows(&rt, "org/choice"));
    assert_eq!(selected(&rt), Some("eva"));
}

#[test]
fn gre_020_without_the_word_of_the_host_nothing_can_be_edited() {
    let still = |app: &App<Own>, kit: &Kit| {
        TreeDiagramView::new(
            "Who works for whom",
            |a: &App<Own>| &a.own.tree,
            |a: &mut App<Own>| &mut a.own.tree,
        )
        .on_event(|a: &mut App<Own>, event, _| a.own.events.push(event))
        .build(app, kit)
    };
    let mut rt = run(own(), still, false, WINDOW);
    assert!(!shows(&rt, "org/edit/add"));
    let at = middle(&rt, "org/node/ben");
    tap(&mut rt, at, 2);
    press(&mut rt, Key::Function(2));
    press(&mut rt, Key::Delete);
    assert!(!shows(&rt, "org/name"));
    assert_eq!(rt.state.own.history.now().items().len(), 6);
}

/// A finger pans the drawing; only the selected card goes with it.
#[test]
fn gre_023_a_finger_moves_only_the_selected_card() {
    let mut rt = start();
    rt.set_touch_controls(true);
    settle(&mut rt);
    let swipe = |rt: &mut Runtime<App<Own>>, from: [f32; 2], to: [f32; 2]| {
        rt.touch(1, TouchPhase::Started, from[0], from[1], 0.0);
        for step in 1..=10_u8 {
            let part = f32::from(step) / 10.0;
            let at = [0, 1].map(|i| from[i] + (to[i] - from[i]) * part);
            rt.touch(1, TouchPhase::Moved, at[0], at[1], 0.02 * f64::from(step));
            rt.frame(1.0 / 60.0);
        }
        rt.touch(1, TouchPhase::Moved, to[0], to[1], 0.6);
        rt.touch(1, TouchPhase::Ended, to[0], to[1], 0.8);
        settle(rt);
    };
    let (eva, dan) = (middle(&rt, "org/node/eva"), middle(&rt, "org/node/dan"));
    swipe(&mut rt, eva, dan);
    assert_eq!(below(&rt, "ben"), ["Eva"]);
    choose(&mut rt, "eva");
    let (eva, dan) = (middle(&rt, "org/node/eva"), middle(&rt, "org/node/dan"));
    swipe(&mut rt, eva, dan);
    assert_eq!(below(&rt, "dan"), ["Eva"]);
}

/// What is held near the edge lets the drawing follow, so that every place can be reached.
#[test]
fn gre_028_the_drawing_follows_at_the_edge() {
    let mut rt = run(own(), build, false, PHONE);
    let [x, y, w, h] = rect(&rt, "org/pane");
    let from = middle(&rt, "org/node/ada");
    let before = rect(&rt, "org/node/ada");
    hold(&mut rt, from, [x + w - 4.0, y + h / 2.0]);
    for step in 0..5_u8 {
        rt.pointer_move(x + w - 4.0, y + h / 2.0 + f32::from(step));
        rt.frame(1.0 / 60.0);
    }
    let after = rect(&rt, "org/node/ada");
    assert!(after[0] < before[0] - 20.0, "{before:?} {after:?}");
}

/// On a phone the buttons are near the thumb, and the drawing begins higher.
#[test]
fn gre_040_the_buttons_stand_below_the_drawing_on_a_phone() {
    let rt = run(own(), build, false, PHONE);
    let [_, y, _, h] = rect(&rt, "org/pane");
    assert!(rect(&rt, "org/edit/undo")[1] >= y + h);
    let rt = run(own(), build, false, WINDOW);
    assert!(rect(&rt, "org/edit/undo")[1] < rect(&rt, "org/pane")[1]);
}

/// The button for another place, or the one of the menu that holds it on a phone.
fn open(rt: &Runtime<App<Own>>) -> &'static str {
    if shows(rt, "org/edit/place") {
        "org/edit/place"
    } else {
        "org/edit/tools/more"
    }
}

/// Selects an entry for the host and gives the pane the keys, also where the card lies outside.
fn select(rt: &mut Runtime<App<Own>>, id: &str) {
    let [x, y, _, h] = rect(rt, "org/pane");
    tap(rt, [x + 2.0, y + h - 2.0], 1);
    rt.state.own.tree.select(Some(&Id::new(id)));
    settle(rt);
}

#[test]
fn the_pictures_of_editing_a_tree() {
    pictures("tree-edit", own, build, |rt| {
        select(rt, "cleo");
    });
    pictures("tree-edit-name", own, build, |rt| {
        select(rt, "ben");
        press(rt, Key::Function(2));
    });
    pictures("tree-edit-choice", own, build, |rt| {
        select(rt, "eva");
        click(rt, open(rt));
        if !shows(rt, "org/choice") {
            click(rt, "org/edit/tools/menu/place");
        }
    });
    let mut rt = run(own(), build, false, WINDOW);
    let (from, to) = (middle(&rt, "org/node/eva"), middle(&rt, "org/node/dan"));
    hold(&mut rt, from, to);
    super::save(&mut rt, "tree-edit-drag-light", WINDOW);
    let mut rt = run(own(), build, true, WINDOW);
    let [x, y, _, h] = rect(&rt, "org/node/ben");
    let from = middle(&rt, "org/node/dan");
    hold(&mut rt, from, [x + 4.0, y + h / 2.0]);
    super::save(&mut rt, "tree-edit-between-dark", WINDOW);
    let mut rt = run(own(), build, false, PHONE);
    choose(&mut rt, "ada");
    let key = open(&rt);
    click(&mut rt, key);
    super::save(&mut rt, "tree-edit-menu-phone", PHONE);
}
