//! `tree-diagram@v2`: the arrangement of a hierarchy and the view that opens and closes it.

use rune_kit_extended::model::base::{Id, Loadable};
use rune_kit_extended::model::graph::{Direction, MOST_TREE_ITEMS, Tree, TreeChange, TreeItem};
use rune_kit_extended::rune::Runtime;
use rune_kit_extended::rune::text;
use rune_kit_extended::view::graph::{
    GraphEdit, TreeDiagramEvent, TreeDiagramState, TreeDiagramView,
};
use rune_kit_extended::view::messages::{GraphMessages, Messages};

use crate::support::{click, nodes, press, settle};
use crate::tools::*;

const CARD: [f32; 2] = [120.0, 40.0];
const GAP: [f32; 2] = [20.0, 30.0];

/// Ann leads Bob and Dan; Bob leads Cleo, Carl and Cora; Dan leads Eva and Emil.
fn team() -> Tree {
    Tree::new(people()).unwrap()
}

fn people() -> Vec<TreeItem> {
    let below = |id: &str, name: &str, parent: &str| TreeItem::new(id, name).below(parent);
    vec![
        TreeItem::new("ann", "Ann").detail("Head"),
        below("bob", "Bob", "ann"),
        below("dan", "Dan", "ann"),
        below("cleo", "Cleo", "bob"),
        below("carl", "Carl", "bob"),
        below("cora", "Cora", "bob"),
        below("eva", "Eva", "dan"),
        below("emil", "Emil", "dan"),
    ]
}

/// The places of the cards by the identity of their entries.
fn places(tree: &Tree, folded: &[&str], way: Direction) -> Vec<(String, [f32; 2])> {
    let closed = |at: usize| folded.contains(&tree.items()[at].id().as_str());
    let done = tree.arranged(closed, way, CARD, GAP);
    let named = done.cards().iter();
    named
        .map(|(at, place)| (tree.items()[*at].id().as_str().to_owned(), *place))
        .collect()
}

fn of(all: &[(String, [f32; 2])], id: &str) -> [f32; 2] {
    all.iter()
        .find(|(name, _)| name == id)
        .unwrap_or_else(|| panic!("{id} has no card"))
        .1
}

/// `TRD-010`: a card stands over the middle of those directly below it, and none covers another.
#[test]
fn trd010_a_card_stands_over_the_middle() {
    for (way, along, across) in [(Direction::Down, 1, 0), (Direction::Right, 0, 1)] {
        let all = places(&team(), &[], way);
        assert_eq!(all.len(), 8);
        let middle = |a: &str, b: &str| f32::midpoint(of(&all, a)[across], of(&all, b)[across]);
        assert!(
            close(of(&all, "ann")[across], middle("bob", "dan"), 0.5),
            "{way:?} {all:?}"
        );
        assert!(
            close(of(&all, "dan")[across], middle("eva", "emil"), 0.5),
            "{way:?} {all:?}"
        );
        // Three cards of one size with no one below: the middle is the one between the others.
        assert!(
            close(of(&all, "bob")[across], of(&all, "carl")[across], 0.5),
            "{way:?} {all:?}"
        );
        assert!(of(&all, "bob")[along] > of(&all, "ann")[along]);
        for (at, (a, p)) in all.iter().enumerate() {
            for (b, q) in &all[at + 1..] {
                let apart =
                    (p[0] - q[0]).abs() >= CARD[0] - 0.01 || (p[1] - q[1]).abs() >= CARD[1] - 0.01;
                assert!(apart, "{way:?}: {a} covers {b}");
            }
        }
    }
}

/// `TRD-011`: a closed entry leaves out all below it, on every level, and their room is used.
#[test]
fn trd011_closed_entries_free_their_room() {
    let tree = team();
    let open = places(&tree, &[], Direction::Down);
    let closed = places(&tree, &["bob"], Direction::Down);
    let names: Vec<&str> = closed.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names.len(), 5, "{names:?}");
    assert!(
        ["cleo", "carl", "cora"]
            .iter()
            .all(|gone| !names.contains(gone))
    );
    let gap = |all: &[(String, [f32; 2])]| of(all, "dan")[0] - of(all, "bob")[0];
    assert!(gap(&closed) < gap(&open));
    let width = |folded: bool| {
        let at = tree.position(&id("bob")).unwrap();
        tree.arranged(|item| folded && item == at, Direction::Down, CARD, GAP)
            .size()[0]
    };
    assert!(width(true) < width(false));
    assert_eq!(places(&tree, &["ann"], Direction::Down).len(), 1);
}

/// `TRD-012`: doubled identities, unknown parents and cycles are refused; several entries without a
/// parent are fine.
#[test]
fn trd012_bad_hierarchies_are_refused() {
    let item = |id: &str, parent: &str| TreeItem::new(id, id).below(parent);
    let root = || TreeItem::new("a", "a");
    assert_eq!(code(Tree::new(vec![root(), root()])), "duplicate_id");
    assert_eq!(code(Tree::new(vec![root(), item("b", "z")])), "unknown_id");
    assert_eq!(code(Tree::new(vec![item("a", "a")])), "dependency_cycle");
    let ring = vec![root(), item("b", "d"), item("c", "b"), item("d", "c")];
    assert_eq!(code(Tree::new(ring)), "dependency_cycle");
    let roots = Tree::new(vec![root(), TreeItem::new("b", "b"), item("c", "b")]).unwrap();
    assert_eq!(roots.roots().len(), 2);
}

/// `TRD-012`: 10,000 entries are taken, one more is refused.
#[test]
fn trd012_the_number_of_entries_is_limited() {
    assert_eq!(MOST_TREE_ITEMS, 10_000);
    let many = |count: usize| {
        code(Tree::new(
            (0..count)
                .map(|at| TreeItem::new(at.to_string(), "Entry"))
                .collect(),
        ))
    };
    assert_eq!(many(10_000), "accepted");
    assert_eq!(many(10_001), "limit_exceeded");
}

/// `TRD-013`: the deepest and the widest hierarchy are arranged.
#[test]
fn trd013_deep_and_wide_hierarchies_are_arranged() {
    let chain = (0..10_000_usize).map(|at| {
        let item = TreeItem::new(at.to_string(), "Entry");
        if at == 0 {
            item
        } else {
            item.below((at - 1).to_string())
        }
    });
    let fan = (0..10_000_usize).map(|at| {
        let item = TreeItem::new(at.to_string(), "Entry");
        if at == 0 { item } else { item.below("0") }
    });
    for (items, levels) in [
        (chain.collect::<Vec<_>>(), 10_000_usize),
        (fan.collect(), 2),
    ] {
        let tree = Tree::new(items).unwrap();
        assert_eq!(tree.below(0), 9_999);
        let done = tree.arranged(|_| false, Direction::Down, CARD, GAP);
        assert_eq!(done.cards().len(), 10_000);
        let mut rows: Vec<u32> = done
            .cards()
            .iter()
            .map(|(_, [x, y])| {
                assert!(x.is_finite() && y.is_finite());
                y.to_bits()
            })
            .collect();
        rows.sort_unstable();
        rows.dedup();
        assert_eq!(rows.len(), levels);
    }
}

// The view

struct Desk {
    tree: TreeDiagramState,
    events: Vec<TreeDiagramEvent>,
    edits: Vec<TreeChange>,
    data: Loadable<()>,
    editing: bool,
    own_cards: bool,
}

fn view(s: &Desk, _: &mut Cx<Desk>) -> El {
    let mut tree = TreeDiagramView::new("Team", |s: &Desk| &s.tree, |s: &mut Desk| &mut s.tree)
        .data(s.data.clone())
        .on_event(|s: &mut Desk, event, _| s.events.push(event));
    if s.editing {
        tree = tree.on_edit(|s: &mut Desk, edit, _| {
            if let GraphEdit::Proposed(change) = edit {
                s.edits.push(change);
            }
        });
    }
    if s.own_cards {
        tree = tree.card(|_, _, _| text("drawn by the application"));
    }
    tree.build(s, &kit())
}

fn desk(
    tree: Tree,
    size: (f32, f32),
    prepare: impl FnOnce(&mut TreeDiagramState),
) -> Runtime<Desk> {
    let mut state = TreeDiagramState::new("team");
    state.set_tree(tree);
    prepare(&mut state);
    let desk = Desk {
        tree: state,
        events: Vec::new(),
        edits: Vec::new(),
        data: Loadable::Ready(()),
        editing: false,
        own_cards: false,
    };
    start(desk, view, size)
}

fn wide() -> Runtime<Desk> {
    desk(team(), (1200.0, 800.0), |_| {})
}

fn card(rt: &Runtime<Desk>, id: &str) -> [f32; 4] {
    by_key(rt, &format!("team/node/{id}"))
        .unwrap_or_else(|| panic!("{id} has no card"))
        .rect
}

fn shows(rt: &Runtime<Desk>, id: &str) -> bool {
    by_key(rt, &format!("team/node/{id}")).is_some()
}

fn chosen(s: &Desk) -> Option<&str> {
    s.tree.selected().map(Id::as_str)
}

fn same_place(a: [f32; 4], b: [f32; 4]) -> bool {
    close(a[0], b[0], 1.0) && close(a[1], b[1], 1.0)
}

/// `TRD-020`, TJ1.1: opening and closing keeps the card where it is and is reported.
#[test]
fn trd020_the_pressed_card_keeps_its_place() {
    let mut rt = wide();
    for folded in [true, false] {
        rt.state.events.clear();
        let before = card(&rt, "bob");
        click(&mut rt, "team/fold/bob");
        assert_eq!(rt.state.tree.is_folded(&id("bob")), folded);
        assert_eq!(shows(&rt, "carl"), !folded);
        let wanted = TreeDiagramEvent::Folded {
            id: id("bob"),
            folded,
        };
        assert_eq!(rt.state.events.iter().filter(|e| **e == wanted).count(), 1);
        let after = card(&rt, "bob");
        assert!(same_place(before, after), "{before:?} {after:?}");
    }
}

/// `TRD-023`, TJ1.2: when an entry closes over the selected one, the selection moves to it.
#[test]
fn trd023_the_selection_moves_to_the_closed_entry() {
    let mut rt = wide();
    rt.state.tree.select(Some(&id("carl")));
    settle(&mut rt);
    click(&mut rt, "team/fold/bob");
    assert_eq!(chosen(&rt.state), Some("bob"));
    rt.state.tree.set_folded(&id("bob"), false);
    rt.state.tree.select(Some(&id("eva")));
    settle(&mut rt);
    click(&mut rt, "team/fold/bob");
    assert_eq!(chosen(&rt.state), Some("eva"), "Eva is not below Bob");
}

/// `TRD-024`: one button closes all, one opens all, and both are reported.
#[test]
fn trd024_two_buttons_open_and_close_everything() {
    let mut rt = wide();
    let words = GraphMessages::default();
    let names = [
        &words.tree_fold,
        &words.tree_hide,
        &words.tree_unfold,
        &words.tree_show,
    ];
    let mut seen = Vec::new();
    for name in names.into_iter().chain([&words.tree_fold]) {
        let found = rt.find_all_by_role("button", name);
        let Some(button) = found.first().filter(|_| seen.len() < 2) else {
            continue;
        };
        let at = middle(button.rect);
        click_at(&mut rt, at);
        let last = rt.state.events.iter().rev().find_map(|event| match event {
            TreeDiagramEvent::FoldedAll(folded) => Some(*folded),
            _ => None,
        });
        if let Some(folded) = last.filter(|folded| !seen.contains(folded)) {
            seen.push(folded);
            assert_eq!(rt.state.tree.is_folded(&id("bob")), folded);
            assert_eq!(rt.state.tree.is_folded(&id("dan")), folded);
            assert_eq!(shows(&rt, "eva"), !folded);
        }
    }
    seen.sort_unstable();
    assert_eq!(seen, [false, true]);
}

/// `TRD-024`: with a new hierarchy, entries that are still there stay open or closed.
#[test]
fn trd024_a_new_hierarchy_keeps_what_is_closed() {
    let mut rt = wide();
    rt.state.tree.set_folded(&id("bob"), true);
    let mut items = people();
    items.push(TreeItem::new("fay", "Fay").below("bob"));
    items.push(TreeItem::new("gus", "Gus").below("dan"));
    rt.state.tree.set_tree(Tree::new(items).unwrap());
    settle(&mut rt);
    assert!(rt.state.tree.is_folded(&id("bob")) && !rt.state.tree.is_folded(&id("dan")));
    assert!(!shows(&rt, "fay") && shows(&rt, "gus"));
}

/// `TRD-029`: a closed entry says how many entries are below it, on all levels.
#[test]
fn trd029_a_closed_entry_counts_what_is_below() {
    let mut items = people();
    items.push(TreeItem::new("fay", "Fay").below("carl"));
    let mut rt = desk(Tree::new(items).unwrap(), (1200.0, 800.0), |_| {});
    rt.state.tree.set_folded(&id("bob"), true);
    settle(&mut rt);
    let all = nodes(&mut rt);
    let entry = all.iter().find(|n| n["key"] == "team/node/bob").unwrap();
    let said = format!(
        "{} {} {}",
        entry["name"], entry["description"], entry["value"]
    );
    assert!(said.contains('4'), "{said}");
}

/// `TRD-021`, `TRD-022`, TJ2.1: the keyboard walks through all levels along the direction of the
/// drawing, opens and closes with Space and opens the entry of the application with Enter.
#[test]
fn trd021_trd022_the_arrows_follow_the_drawing() {
    let down = [Key::Down, Key::Up, Key::Right, Key::Left];
    let right = [Key::Right, Key::Left, Key::Down, Key::Up];
    for (way, [deeper, back, next, before]) in [(Direction::Down, down), (Direction::Right, right)]
    {
        let mut rt = desk(team(), (1200.0, 800.0), |tree| tree.set_direction(way));
        rt.state.tree.select(Some(&id("bob")));
        enter_pane(&mut rt);
        rt.state.tree.select(Some(&id("bob")));
        settle(&mut rt);
        press(&mut rt, next);
        assert_eq!(chosen(&rt.state), Some("dan"), "{way:?}");
        press(&mut rt, before);
        assert_eq!(chosen(&rt.state), Some("bob"), "{way:?}");
        press(&mut rt, back.clone());
        assert_eq!(chosen(&rt.state), Some("ann"), "{way:?}");
        press(&mut rt, deeper.clone());
        let below = chosen(&rt.state).unwrap().to_owned();
        assert!(["bob", "dan"].contains(&below.as_str()), "{way:?}: {below}");
        press(&mut rt, letter(" "));
        assert!(rt.state.tree.is_folded(&id(&below)), "{way:?}");
        press(&mut rt, letter(" "));
        assert!(!rt.state.tree.is_folded(&id(&below)), "{way:?}");
        press(&mut rt, deeper);
        let lowest = chosen(&rt.state).unwrap().to_owned();
        assert!(
            !["ann", "bob", "dan"].contains(&lowest.as_str()),
            "{way:?}: {lowest}"
        );
        rt.state.events.clear();
        press(&mut rt, Key::Enter);
        assert!(rt.state.events == [TreeDiagramEvent::Activated(id(&lowest))]);
    }
}

/// `TRD-025`: a press selects, a double press opens, and a drag only moves the picture.
#[test]
fn trd025_presses_select_and_drags_move_the_picture() {
    let mut rt = wide();
    let at = middle(card(&rt, "dan"));
    click_at(&mut rt, at);
    assert!(rt.state.events == [TreeDiagramEvent::Selected(Some(id("dan")))]);
    rt.state.events.clear();
    let at = middle(card(&rt, "eva"));
    double_at(&mut rt, at);
    let opened = TreeDiagramEvent::Activated(id("eva"));
    assert_eq!(rt.state.events.iter().filter(|e| **e == opened).count(), 1);
    rt.state.tree.select(None);
    settle(&mut rt);
    rt.state.events.clear();
    let (before, other) = (card(&rt, "eva"), card(&rt, "ann"));
    let at = middle(before);
    drag(&mut rt, at, (at.0 - 60.0, at.1 - 40.0));
    let (after, moved) = (card(&rt, "eva"), card(&rt, "ann"));
    assert!(
        after[0] < before[0] - 20.0 && after[1] < before[1] - 10.0,
        "{before:?} {after:?}"
    );
    assert!(
        close(moved[0] - other[0], after[0] - before[0], 1.0),
        "all of it moves"
    );
    assert!(rt.state.events.is_empty() && chosen(&rt.state).is_none());
}

/// `TRD-033`: with editing on, a double press asks for a name and a drag moves the entry.
#[test]
fn trd033_editing_replaces_the_double_press_and_the_drag() {
    let mut rt = wide();
    rt.state.editing = true;
    settle(&mut rt);
    let (from, to) = (middle(card(&rt, "eva")), middle(card(&rt, "bob")));
    drag(&mut rt, from, to);
    assert!(
        matches!(&rt.state.edits[..], [TreeChange::Place { id: moved, parent, .. }]
            if *moved == id("eva") && *parent == Some(id("bob")))
    );
    rt.state.events.clear();
    let at = middle(card(&rt, "emil"));
    double_at(&mut rt, at);
    assert!(by_key(&rt, "team/name").is_some(), "a field for the name");
    assert!(
        !rt.state
            .events
            .contains(&TreeDiagramEvent::Activated(id("emil")))
    );
}

fn large() -> Tree {
    let items = (0..10_000_usize).map(|at| {
        let item = TreeItem::new(at.to_string(), format!("Entry {at}"));
        if at == 0 {
            item
        } else {
            item.below(((at - 1) / 6).to_string())
        }
    });
    Tree::new(items.collect()).unwrap()
}

/// `TRD-031` with `NED-029`: a large hierarchy opens at its top, at 85 percent or more, and at the
/// natural size on a phone.
#[test]
fn trd031_a_large_hierarchy_opens_at_its_top() {
    for (size, least) in [((1200.0, 800.0), 0.85), ((390.0, 844.0), 0.999)] {
        let rt = desk(large(), size, |_| {});
        assert!(rt.state.tree.scale() >= least, "{}", rt.state.tree.scale());
        let first = by_key(&rt, "team/node/0").expect("the top is built");
        assert!(
            close(first.visible[2], first.rect[2], 1.0)
                && close(first.visible[3], first.rect[3], 1.0),
            "the top entry is in view: {:?}",
            first.rect
        );
    }
}

/// `TRD-032`: a phone takes the direction that is named for it and keeps it once the user has done
/// something.
#[test]
fn trd032_a_phone_can_have_its_own_direction() {
    let both = |tree: &mut TreeDiagramState| tree.set_directions(Direction::Down, Direction::Right);
    let rt = desk(team(), (1200.0, 800.0), both);
    assert!(rt.state.tree.direction() == Direction::Down);
    let mut rt = desk(team(), (390.0, 844.0), both);
    assert!(rt.state.tree.direction() == Direction::Right);
    assert!(
        card(&rt, "bob")[0] > card(&rt, "ann")[0],
        "drawn to the right"
    );
    let at = middle(card(&rt, "ann"));
    click_at(&mut rt, at);
    rt.set_viewport((1200.0, 800.0), 1.0);
    settle(&mut rt);
    assert!(
        rt.state.tree.direction() == Direction::Right,
        "it stays after a selection"
    );
}

/// `TRD-032`: the direction also stays once the user has zoomed or moved the drawing.
#[test]
fn trd032_the_direction_stays_after_zooming_and_moving() {
    let both = |tree: &mut TreeDiagramState| tree.set_directions(Direction::Down, Direction::Right);
    for zooms in [true, false] {
        let mut rt = desk(team(), (390.0, 844.0), both);
        if zooms {
            enter_pane(&mut rt);
            let before = rt.state.tree.scale();
            press(&mut rt, letter("+"));
            if close(rt.state.tree.scale(), before, 0.001) {
                press(&mut rt, letter("-"));
            }
            assert!(!close(rt.state.tree.scale(), before, 0.001), "it zooms");
        } else {
            let [x, y, width, height] = pane(&rt).visible;
            let from = (x + width / 2.0, y + height - 12.0);
            let before = card(&rt, "ann");
            drag(&mut rt, from, (from.0 - 20.0, from.1 - 40.0));
            assert!(card(&rt, "ann")[1] < before[1] - 10.0, "it moves");
        }
        rt.set_viewport((1200.0, 800.0), 1.0);
        settle(&mut rt);
        assert!(
            rt.state.tree.direction() == Direction::Right,
            "zoomed: {zooms}"
        );
    }
}

/// `TRD-027`: cards of the application keep the names of their entries.
#[test]
fn trd027_own_cards_keep_their_names() {
    let mut rt = wide();
    rt.state.own_cards = true;
    settle(&mut rt);
    assert!(says(&mut rt, "drawn by the application"));
    for (id, name) in [("ann", "Ann"), ("eva", "Eva")] {
        let all = nodes(&mut rt);
        let entry = all
            .iter()
            .find(|n| n["key"] == format!("team/node/{id}"))
            .unwrap();
        assert!(entry["name"].as_str().unwrap().contains(name), "{entry}");
    }
}

/// `TRD-028`: loading, empty and failed data show in place of the drawing.
#[test]
fn trd028_other_states_replace_the_drawing() {
    let words = Messages::default();
    let mut rt = wide();
    for (data, role, name) in [
        (Loadable::Loading, "status", words.loading.clone()),
        (Loadable::Empty, "status", words.empty.clone()),
        (
            Loadable::Failed("No rights".into()),
            "alert",
            words.failed.clone(),
        ),
    ] {
        rt.state.data = data;
        settle(&mut rt);
        assert!(is_named(&rt, role, &name), "{name}");
        assert!(!shows(&rt, "ann"), "{name}: the drawing still shows");
    }
    assert!(says(&mut rt, "No rights"));
}

/// `TRD-026`, TJ3.1: of 10,000 entries only those in view are built.
#[test]
fn trd026_only_cards_in_view_are_built() {
    let rt = desk(large(), (1200.0, 800.0), |_| {});
    let all = live(&rt);
    assert!(all.len() < 1_000, "{} elements", all.len());
    let cards = all.iter().filter(|e| {
        e.key
            .as_deref()
            .is_some_and(|key| key.starts_with("team/node/"))
    });
    assert!(cards.count() > 0);
}

/// `TRD-030`: assistive technology gets a tree with the level of each entry, and whether it is open
/// and selected.
#[test]
fn trd030_the_drawing_is_a_tree_for_screen_readers() {
    let mut rt = wide();
    rt.state.tree.set_folded(&id("bob"), true);
    rt.state.tree.select(Some(&id("dan")));
    settle(&mut rt);
    assert!(live(&rt).iter().any(|e| e.role == "tree"));
    let entry = |id: &str| by_key(&rt, &format!("team/node/{id}")).unwrap();
    for id in ["ann", "bob", "dan", "eva"] {
        assert_eq!(entry(id).role, "treeitem", "{id}");
    }
    let level = |id: &str| entry(id).level.expect("a level");
    assert_eq!(level("bob"), level("ann") + 1);
    assert_eq!(level("dan"), level("bob"));
    assert_eq!(level("eva"), level("ann") + 2);
    assert_eq!(entry("bob").expanded, Some(false));
    assert_eq!(entry("dan").expanded, Some(true));
    assert_eq!(entry("eva").expanded, None, "nobody is below Eva");
    assert!(entry("dan").item_selected && !entry("bob").item_selected);
}
