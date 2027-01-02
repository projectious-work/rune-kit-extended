//! `graph-editing@v1` in the tree diagram, and what holds for editing in all views.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::graph::{Direction, EditHistory, Tree, TreeChange, TreeItem};
use rune_kit_extended::rune::Runtime;
use rune_kit_extended::view::graph::{
    GraphEdit, TreeDiagramEvent, TreeDiagramState, TreeDiagramView,
};
use rune_kit_extended::view::messages::GraphMessages;

use crate::support::{focused, press, press_with, settle, swipe, tab_to, type_text};
use crate::tools::*;

struct Desk {
    tree: TreeDiagramState,
    history: EditHistory<Tree>,
    events: Vec<TreeDiagramEvent>,
    proposed: Vec<TreeChange>,
    asked_back: usize,
    /// Whether the application makes the changes that are proposed.
    takes: bool,
    editing: bool,
}

fn view(s: &Desk, _: &mut Cx<Desk>) -> El {
    let view = TreeDiagramView::new("Team", |s: &Desk| &s.tree, |s: &mut Desk| &mut s.tree)
        .on_event(|s: &mut Desk, event, _| s.events.push(event));
    if !s.editing {
        return view.build(s, &kit());
    }
    view.on_edit(|s: &mut Desk, edit, _| {
        match edit {
            GraphEdit::Proposed(change) => {
                if s.takes {
                    s.history
                        .apply(&change)
                        .expect("only what fits is proposed");
                }
                s.proposed.push(change);
            }
            GraphEdit::Undo => {
                s.asked_back += 1;
                s.history.undo();
            }
            GraphEdit::Redo => {
                s.history.redo();
            }
            _ => {}
        }
        s.tree.show(&s.history);
    })
    .build(s, &kit())
}

/// Ann leads Bob and Dan; Bob leads Cleo, Carl and Cora; Dan leads Eva; Eva leads Fay.
fn team() -> Tree {
    let below = |id: &str, name: &str, parent: &str| TreeItem::new(id, name).below(parent);
    let items = vec![
        TreeItem::new("ann", "Ann"),
        below("bob", "Bob", "ann"),
        below("dan", "Dan", "ann"),
        below("cleo", "Cleo", "bob"),
        below("carl", "Carl", "bob"),
        below("cora", "Cora", "bob"),
        below("eva", "Eva", "dan"),
        below("fay", "Fay", "eva"),
    ];
    Tree::new(items).unwrap()
}

fn desk(tree: Tree, size: (f32, f32)) -> Runtime<Desk> {
    let history = EditHistory::new(tree);
    let mut state = TreeDiagramState::new("team");
    state.show(&history);
    let desk = Desk {
        tree: state,
        history,
        events: Vec::new(),
        proposed: Vec::new(),
        asked_back: 0,
        takes: true,
        editing: true,
    };
    start(desk, view, size)
}

fn wide() -> Runtime<Desk> {
    desk(team(), (1400.0, 900.0))
}

fn card(rt: &Runtime<Desk>, id: &str) -> [f32; 4] {
    by_key(rt, &format!("team/node/{id}"))
        .unwrap_or_else(|| panic!("{id} has no card"))
        .rect
}

fn choose(rt: &mut Runtime<Desk>, name: &str) {
    rt.state.tree.select(Some(&id(name)));
    settle(rt);
}

fn is_open(rt: &Runtime<Desk>, part: &str) -> bool {
    by_key(rt, &format!("team/{part}")).is_some()
}

fn parent(s: &Desk, name: &str) -> Option<String> {
    let tree = s.history.now();
    let item = &tree.items()[tree.position(&id(name)).expect("the entry is there")];
    item.parent().map(|parent| parent.as_str().to_owned())
}

/// The identities directly below an entry, or at the top, in their order.
fn below(s: &Desk, name: Option<&str>) -> Vec<String> {
    let tree = s.history.now();
    let all = match name {
        Some(name) => tree.children(tree.position(&id(name)).unwrap()),
        None => tree.roots(),
    };
    all.iter()
        .map(|at| tree.items()[*at].id().as_str().to_owned())
        .collect()
}

fn name_of(s: &Desk, name: &str) -> String {
    let tree = s.history.now();
    tree.items()[tree.position(&id(name)).unwrap()]
        .name()
        .to_owned()
}

/// `GRE-020`: without editing there are no buttons, no field for a name, no marks, and no key and no
/// drag changes anything.
#[test]
fn gre020_without_editing_nothing_of_it_shows() {
    let mut rt = wide();
    rt.state.editing = false;
    settle(&mut rt);
    choose(&mut rt, "carl");
    enter_pane(&mut rt);
    choose(&mut rt, "carl");
    let (from, to) = (middle(card(&rt, "carl")), middle(card(&rt, "dan")));
    hold(&mut rt, from, to);
    let marks = ["landing", "link-handle"];
    assert!(marks.iter().all(|mark| !is_open(&rt, mark)));
    rt.pointer_up(to.0, to.1);
    settle(&mut rt);
    for key in [Key::Insert, Key::Delete, Key::Backspace, Key::Function(2)] {
        press(&mut rt, key);
    }
    assert!(rt.state.proposed.is_empty());
    let editing = live(&rt).into_iter().filter_map(|e| e.key);
    let editing: Vec<_> = editing
        .filter(|key| key.starts_with("team/edit") || key.starts_with("team/name"))
        .collect();
    assert!(editing.is_empty(), "{editing:?}");
}

/// `GRE-022`, `GRE-030`, `GRE-026`, GJ1.1: a dragged card says where it would land and goes below the
/// card on which it is dropped, as one proposal, and the picture does not jump.
#[test]
fn gre022_gre030_a_card_goes_below_the_one_it_is_dropped_on() {
    let mut rt = wide();
    let before = card(&rt, "dan");
    let (from, to) = (middle(card(&rt, "carl")), middle(before));
    hold(&mut rt, from, to);
    assert!(is_open(&rt, "landing"), "the landing place is marked");
    let told = announced(&mut rt)
        .iter()
        .any(|text| text.contains("Below Dan"));
    assert!(told || says(&mut rt, "Below Dan"));
    assert!(
        rt.state.proposed.is_empty(),
        "nothing happens before the drop"
    );
    rt.pointer_up(to.0, to.1);
    settle(&mut rt);
    assert_eq!(rt.state.proposed.len(), 1);
    assert_eq!(parent(&rt.state, "carl").as_deref(), Some("dan"));
    assert!(!is_open(&rt, "landing"));
    let (after, moved) = (card(&rt, "dan"), middle(card(&rt, "carl")));
    let stays = close(after[0], before[0], 1.0) && close(after[1], before[1], 1.0);
    let lands = close(moved.0, to.0, 1.0) && close(moved.1, to.1, 1.0);
    assert!(stays || lands, "{before:?} {after:?}");
}

/// `GRE-030`: a dropped card brings all below it.
#[test]
fn gre030_a_card_brings_all_below_it() {
    let mut rt = wide();
    let (from, to) = (middle(card(&rt, "eva")), middle(card(&rt, "bob")));
    drag(&mut rt, from, to);
    assert_eq!(parent(&rt.state, "eva").as_deref(), Some("bob"));
    assert_eq!(parent(&rt.state, "fay").as_deref(), Some("eva"));
}

/// `GRE-030`: a drop at the edge of a card stands beside it. The strip is a fifth of a card, so that
/// a tenth of it is well inside.
#[test]
fn gre030_a_drop_at_an_edge_stands_beside_the_card() {
    for (part, wanted) in [
        (0.1, ["cora", "cleo", "carl"]),
        (0.9, ["cleo", "cora", "carl"]),
    ] {
        let mut rt = wide();
        let from = middle(card(&rt, "cora"));
        let [x, y, width, height] = card(&rt, "cleo");
        drag(&mut rt, from, (x + width * part, y + height / 2.0));
        assert_eq!(
            below(&rt.state, Some("bob")),
            wanted,
            "at {part} of the card"
        );
        assert_eq!(rt.state.proposed.len(), 1);
    }
    let mut rt = wide();
    rt.state.tree.set_direction(Direction::Right);
    settle(&mut rt);
    let from = middle(card(&rt, "cora"));
    let [x, y, width, height] = card(&rt, "cleo");
    drag(&mut rt, from, (x + width / 2.0, y + height * 0.1));
    assert_eq!(below(&rt.state, Some("bob")), ["cora", "cleo", "carl"]);
}

/// `GRE-022`, `GRE-030`: a drop on a card below the dragged one, or where the card is already, proposes
/// nothing.
#[test]
fn gre022_a_drop_that_does_not_fit_proposes_nothing() {
    let mut rt = wide();
    let (bob, carl) = (middle(card(&rt, "bob")), middle(card(&rt, "carl")));
    drag(&mut rt, bob, carl);
    // Fay is the only one below Eva, so that a drop on Eva changes nothing.
    let (fay, eva) = (middle(card(&rt, "fay")), middle(card(&rt, "eva")));
    drag(&mut rt, fay, eva);
    let away = (carl.0 + 60.0, carl.1 + 60.0);
    hold(&mut rt, carl, away);
    rt.pointer_move(carl.0, carl.1);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(carl.0, carl.1);
    settle(&mut rt);
    assert!(
        rt.state.proposed.is_empty(),
        "{} changes",
        rt.state.proposed.len()
    );
}

/// `GRE-021`: when the application does not make a change, the view shows what was there and says so.
#[test]
fn gre021_a_refusal_is_shown_and_said() {
    let mut rt = wide();
    rt.state.takes = false;
    let before = card(&rt, "carl");
    let (from, to) = (middle(before), middle(card(&rt, "dan")));
    announced(&mut rt);
    drag(&mut rt, from, to);
    assert_eq!(rt.state.proposed.len(), 1);
    assert!(heard(&mut rt, &GraphMessages::default().refused));
    let (after, bob) = (card(&rt, "carl"), card(&rt, "bob"));
    assert!(after[1] > bob[1], "Carl still stands below Bob");
    assert!(
        close(middle(after).0, middle(bob).0, 1.0),
        "the middle one of three"
    );
}

/// `GRE-010`, `GRE-012`, GJ1.2: buttons and keys take a change back and make it again.
#[test]
fn gre012_changes_go_back_and_forth() {
    let mut rt = wide();
    let (from, to) = (middle(card(&rt, "carl")), middle(card(&rt, "dan")));
    drag(&mut rt, from, to);
    edit_tool(&mut rt, "team", "undo");
    assert_eq!(below(&rt.state, Some("bob")), ["cleo", "carl", "cora"]);
    edit_tool(&mut rt, "team", "redo");
    assert_eq!(parent(&rt.state, "carl").as_deref(), Some("dan"));
    enter_pane(&mut rt);
    command(&mut rt, 'z', false);
    assert_eq!(parent(&rt.state, "carl").as_deref(), Some("bob"));
    command(&mut rt, 'z', true);
    assert_eq!(parent(&rt.state, "carl").as_deref(), Some("dan"));
    command(&mut rt, 'z', false);
    command(&mut rt, 'y', false);
    assert_eq!(parent(&rt.state, "carl").as_deref(), Some("dan"));
    assert_eq!(rt.state.asked_back, 3);
    assert_eq!(rt.state.proposed.len(), 1, "going back is no new change");
}

/// `GRE-023`, GJ5.1: a finger moves the selected card only; on any other it moves the picture.
#[test]
fn gre023_a_finger_moves_only_the_selected_card() {
    let mut rt = desk(team(), (390.0, 844.0));
    rt.state.tree.select(None);
    settle(&mut rt);
    let all = ["ann", "bob", "dan", "cleo", "carl", "cora", "eva", "fay"];
    let inside = |area: [f32; 4]| area[0] >= 10.0 && area[0] + area[2] <= 380.0;
    let seen = all.into_iter().find(|name| {
        let built = by_key(&rt, &format!("team/node/{name}"));
        built.is_some_and(|e| inside(e.rect) && close(e.visible[3], e.rect[3], 1.0))
    });
    let name = seen.expect("a card in view");
    let before = card(&rt, name);
    let from = middle(before);
    let to = (from.0 - 50.0, from.1 + 40.0);
    swipe(&mut rt, from, to, 10.0);
    settle(&mut rt);
    assert!(rt.state.proposed.is_empty());
    assert!(
        card(&rt, name)[1] > before[1] + 10.0,
        "the picture follows the finger"
    );
    let mut rt = wide();
    choose(&mut rt, "carl");
    let (from, to) = (middle(card(&rt, "carl")), middle(card(&rt, "dan")));
    swipe(&mut rt, from, to, 20.0);
    settle(&mut rt);
    assert_eq!(rt.state.proposed.len(), 1);
    assert_eq!(parent(&rt.state, "carl").as_deref(), Some("dan"));
}

/// Opens the list of targets for the selected entry.
fn open_choice(rt: &mut Runtime<Desk>) {
    edit_tool(rt, "team", "place");
    assert!(is_open(rt, "choice"), "the list of targets");
}

/// `GRE-024`: the list offers only targets that fit, is searched, and a press on one moves the entry.
#[test]
fn gre024_a_target_is_chosen_from_a_list() {
    let mut rt = wide();
    choose(&mut rt, "bob");
    open_choice(&mut rt);
    assert!(is_open(&rt, "choice/to/dan") && is_open(&rt, "choice/to/eva"));
    for name in ["bob", "cleo", "carl", "cora"] {
        assert!(
            !is_open(&rt, &format!("choice/to/{name}")),
            "{name} is below Bob or Bob"
        );
    }
    write_over(&mut rt, "team/choice/find", "ev");
    assert!(is_open(&rt, "choice/to/eva") && !is_open(&rt, "choice/to/dan"));
    crate::support::click(&mut rt, "team/choice/to/eva");
    assert_eq!(parent(&rt.state, "bob").as_deref(), Some("eva"));
    assert_eq!(rt.state.proposed.len(), 1);
    assert!(!is_open(&rt, "choice"));
    open_choice(&mut rt);
    crate::support::click(&mut rt, "team/choice/top");
    assert!(parent(&rt.state, "bob").is_none());
    open_choice(&mut rt);
    crate::support::click(&mut rt, "team/choice/cancel");
    assert!(!is_open(&rt, "choice"));
    open_choice(&mut rt);
    press(&mut rt, Key::Escape);
    assert!(!is_open(&rt, "choice"));
    assert_eq!(rt.state.proposed.len(), 2);
}

/// `GRE-024`: while a target is asked for, a press in the drawing chooses it.
#[test]
fn gre024_a_target_is_chosen_in_the_drawing() {
    let mut rt = wide();
    choose(&mut rt, "fay");
    open_choice(&mut rt);
    let cover = by_key(&rt, "team/choice").unwrap().rect;
    let free = |at: (f32, f32)| {
        at.0 < cover[0]
            || at.0 > cover[0] + cover[2]
            || at.1 < cover[1]
            || at.1 > cover[1] + cover[3]
    };
    let targets = ["ann", "bob", "cleo", "carl", "dan", "cora"];
    let target = targets
        .into_iter()
        .find(|name| free(middle(card(&rt, name))));
    let target = target.expect("a card beside the list");
    let at = middle(card(&rt, target));
    click_at(&mut rt, at);
    assert_eq!(parent(&rt.state, "fay").as_deref(), Some(target));
}

/// `GRE-024`: buttons and Alt with an arrow give an entry another place among its neighbours.
#[test]
fn gre024_entries_change_places_without_a_drag() {
    let mut rt = wide();
    choose(&mut rt, "carl");
    edit_tool(&mut rt, "team", "later");
    assert_eq!(below(&rt.state, Some("bob")), ["cleo", "cora", "carl"]);
    edit_tool(&mut rt, "team", "earlier");
    edit_tool(&mut rt, "team", "earlier");
    assert_eq!(below(&rt.state, Some("bob")), ["carl", "cleo", "cora"]);
    enter_pane(&mut rt);
    choose(&mut rt, "carl");
    press_with(&mut rt, Key::Right, ALT);
    assert_eq!(below(&rt.state, Some("bob")), ["cleo", "carl", "cora"]);
    press_with(&mut rt, Key::Left, ALT);
    assert_eq!(below(&rt.state, Some("bob")), ["carl", "cleo", "cora"]);
}

/// `GRE-025`, `GRE-029`: a double press, F2 and a button open a field for the name. Enter and a press
/// beside it take the name, Escape leaves the old one.
#[test]
fn gre025_a_name_is_given_in_place() {
    for way in 0..3 {
        let mut rt = wide();
        enter_pane(&mut rt);
        choose(&mut rt, "carl");
        let open = |rt: &mut Runtime<Desk>| {
            let at = middle(card(rt, "carl"));
            match way {
                0 => double_at(rt, at),
                1 => press(rt, Key::Function(2)),
                _ => edit_tool(rt, "team", "rename"),
            }
            assert!(is_open(rt, "name/0"), "way {way} opens the field");
        };
        open(&mut rt);
        write_over(&mut rt, "team/name/0", "Karl");
        press(&mut rt, Key::Enter);
        assert!(!is_open(&rt, "name"));
        assert_eq!(name_of(&rt.state, "carl"), "Karl");
        enter_pane(&mut rt);
        choose(&mut rt, "carl");
        open(&mut rt);
        write_over(&mut rt, "team/name/0", "Wrong");
        press(&mut rt, Key::Escape);
        assert!(!is_open(&rt, "name"));
        assert_eq!(name_of(&rt.state, "carl"), "Karl");
        enter_pane(&mut rt);
        choose(&mut rt, "carl");
        open(&mut rt);
        write_over(&mut rt, "team/name/0", "Charles");
        let area = pane(&rt).visible;
        click_at(&mut rt, (area[0] + 6.0, area[1] + area[3] - 6.0));
        assert!(!is_open(&rt, "name"));
        assert_eq!(name_of(&rt.state, "carl"), "Charles");
        assert_eq!(rt.state.proposed.len(), 2);
        let opened = |event: &TreeDiagramEvent| matches!(event, TreeDiagramEvent::Activated(_));
        assert!(
            !rt.state.events.iter().any(opened),
            "a double press opens nothing"
        );
    }
}

/// `GRE-029`: Enter still opens the selected entry in the application.
#[test]
fn gre029_enter_still_opens() {
    let mut rt = wide();
    enter_pane(&mut rt);
    choose(&mut rt, "eva");
    rt.state.events.clear();
    press(&mut rt, Key::Enter);
    assert!(rt.state.events == [TreeDiagramEvent::Activated(id("eva"))]);
    assert!(rt.state.proposed.is_empty());
}

/// `GRE-031`, `GRE-026`: an entry is added below the selected one, or at the top when none is.
#[test]
fn gre031_entries_are_added() {
    let mut rt = wide();
    choose(&mut rt, "dan");
    let before = card(&rt, "dan");
    edit_tool(&mut rt, "team", "add");
    assert_eq!(below(&rt.state, Some("dan")).len(), 2);
    let after = card(&rt, "dan");
    assert!(
        close(before[0], after[0], 1.0) && close(before[1], after[1], 1.0),
        "no jump"
    );
    let mut rt = wide();
    rt.state.tree.select(None);
    settle(&mut rt);
    edit_tool(&mut rt, "team", "add");
    assert_eq!(below(&rt.state, None).len(), 2);
}

/// `GRE-031`, `GRE-027`: an entry is deleted with all below it, by a button and two keys, and one that
/// is still there is selected.
#[test]
fn gre031_gre027_entries_are_deleted() {
    for way in 0..3 {
        let mut rt = wide();
        enter_pane(&mut rt);
        choose(&mut rt, "bob");
        match way {
            0 => press(&mut rt, Key::Delete),
            1 => press(&mut rt, Key::Backspace),
            _ => edit_tool(&mut rt, "team", "delete"),
        }
        let left: Vec<String> = {
            let all = rt.state.history.now().items().iter();
            all.map(|item| item.id().as_str().to_owned()).collect()
        };
        assert_eq!(left, ["ann", "dan", "eva", "fay"], "way {way}");
        assert_eq!(rt.state.proposed.len(), 1);
        let chosen = rt.state.tree.selected().map(Id::as_str);
        assert!(
            chosen.is_some_and(|name| left.iter().any(|one| one == name)),
            "{chosen:?}"
        );
    }
    let mut rt = desk(
        Tree::new(vec![TreeItem::new("ann", "Ann")]).unwrap(),
        (1400.0, 900.0),
    );
    choose(&mut rt, "ann");
    rt.state.events.clear();
    edit_tool(&mut rt, "team", "delete");
    assert!(rt.state.tree.selected().is_none());
    assert!(rt.state.events.contains(&TreeDiagramEvent::Selected(None)));
}

/// Takes one of the ways in which a list with a search is used from the keyboard: Enter for the first
/// that is found, an arrow before it, or Tab to the entry.
fn pick_by_keyboard(rt: &mut Runtime<Desk>, key: &str) {
    let count = rt.state.proposed.len();
    press(rt, Key::Enter);
    if rt.state.proposed.len() == count {
        press(rt, Key::Down);
        press(rt, Key::Enter);
    }
    if rt.state.proposed.len() == count {
        tab_to(rt, key);
        press(rt, Key::Enter);
    }
}

/// GJ2.1, `GRE-024`, `GRE-025`, `GRE-031`: an entry is added, named, moved and put below another one
/// with the keyboard only.
#[test]
fn gre024_everything_works_with_the_keyboard_only() {
    let mut rt = wide();
    enter_pane(&mut rt);
    choose(&mut rt, "bob");
    press(&mut rt, Key::Insert);
    assert_eq!(below(&rt.state, Some("bob")).len(), 4);
    let new = below(&rt.state, Some("bob"))
        .into_iter()
        .find(|name| !["cleo", "carl", "cora"].contains(&name.as_str()))
        .unwrap();
    assert_eq!(
        rt.state.tree.selected().map(Id::as_str),
        Some(new.as_str()),
        "the new one"
    );
    if !is_open(&rt, "name/0") {
        press(&mut rt, Key::Function(2));
    }
    assert_eq!(focused(&rt), "team/name/0");
    command(&mut rt, 'a', false);
    type_text(&mut rt, "Gus");
    press(&mut rt, Key::Enter);
    assert_eq!(name_of(&rt.state, &new), "Gus");
    enter_pane(&mut rt);
    let place = |rt: &Runtime<Desk>| below(&rt.state, Some("bob")).iter().position(|n| *n == new);
    let first = place(&rt);
    press_with(&mut rt, Key::Left, ALT);
    if place(&rt) == first {
        press_with(&mut rt, Key::Right, ALT);
    }
    assert_ne!(place(&rt), first, "it has another place");
    tab_to(&mut rt, "team/edit/place");
    press(&mut rt, Key::Enter);
    assert!(is_open(&rt, "choice"));
    if focused(&rt) != "team/choice/find" {
        tab_to(&mut rt, "team/choice/find");
    }
    type_text(&mut rt, "Dan");
    pick_by_keyboard(&mut rt, "team/choice/to/dan");
    assert_eq!(parent(&rt.state, &new).as_deref(), Some("dan"));
}

/// `GRE-028`: while a card is held near an edge of the pane, the picture follows.
#[test]
fn gre028_the_picture_follows_at_the_edge() {
    let items = (0..200_usize).map(|at| {
        let item = TreeItem::new(at.to_string(), format!("Entry {at}"));
        if at == 0 {
            item
        } else {
            item.below(((at - 1) / 4).to_string())
        }
    });
    let mut rt = desk(Tree::new(items.collect()).unwrap(), (900.0, 700.0));
    let area = pane(&rt).visible;
    let others = ["1", "2", "3", "4", "0"];
    let seen = |rt: &Runtime<Desk>, name: &str| {
        by_key(rt, &format!("team/node/{name}"))
            .filter(|e| e.visible[2] > 20.0)
            .map(|e| e.rect)
    };
    let held = others
        .into_iter()
        .rev()
        .find(|name| seen(&rt, name).is_some())
        .unwrap();
    let from = middle(seen(&rt, held).unwrap());
    let edge = (area[0] + area[2] - 5.0, area[1] + area[3] / 2.0);
    hold(&mut rt, from, edge);
    let other = others
        .into_iter()
        .find(|name| *name != held && seen(&rt, name).is_some_and(|at| at[0] > area[0] + 50.0))
        .expect("another card in view");
    let before = seen(&rt, other).unwrap();
    for _ in 0..10 {
        rt.frame(1.0 / 60.0);
    }
    let after = by_key(&rt, &format!("team/node/{other}")).map(|e| e.rect);
    assert!(
        after.is_none_or(|at| at[0] < before[0] - 1.0),
        "{before:?} {after:?}"
    );
    rt.cancel_pointer();
}

/// `GRE-040`: on a phone the line stands below the drawing and has all buttons, the rest of them in
/// its menu, and the boxes for a name and a target stay in the window.
#[test]
fn gre040_a_phone_has_all_buttons() {
    let mut rt = wide();
    choose(&mut rt, "carl");
    let wanted = edit_tools(&mut rt, "team");
    let needed = [
        "undo", "redo", "add", "rename", "place", "earlier", "later", "delete",
    ];
    let has = |tools: &[String], tool: &str| tools.iter().any(|one| one == tool);
    assert!(needed.iter().all(|tool| has(&wanted, tool)), "{wanted:?}");
    let mut rt = desk(team(), (390.0, 844.0));
    choose(&mut rt, "carl");
    let there = edit_tools(&mut rt, "team");
    assert!(
        wanted.iter().all(|tool| has(&there, tool)),
        "{wanted:?} {there:?}"
    );
    let drawing = pane(&rt).visible;
    let line = live(&rt).into_iter().filter(|e| {
        e.role == "button"
            && e.key
                .as_deref()
                .is_some_and(|key| key.starts_with("team/edit/"))
    });
    for button in line {
        assert!(
            button.rect[1] >= drawing[1] + drawing[3] - 1.0,
            "{:?}",
            button.key
        );
        assert!(button.rect[0] >= 0.0 && button.rect[0] + button.rect[2] <= 390.5);
    }
    for (tool, part) in [("rename", "name"), ("place", "choice")] {
        edit_tool(&mut rt, "team", tool);
        let area = by_key(&rt, &format!("team/{part}"))
            .expect("the box is open")
            .rect;
        assert!(
            area[0] >= -0.5 && area[0] + area[2] <= 390.5,
            "{part}: {area:?}"
        );
        assert!(
            area[1] >= -0.5 && area[1] + area[3] <= 844.5,
            "{part}: {area:?}"
        );
        press(&mut rt, Key::Escape);
    }
}
