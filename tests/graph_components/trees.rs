//! `tree-diagram@v2`: the view of a hierarchy.

use rune_kit_extended::model::base::{Id, Loadable};
use rune_kit_extended::model::graph::{Direction, Tree, TreeItem};
use rune_kit_extended::rune::{El, Key, Runtime, text};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::graph::{TreeDiagramEvent, TreeDiagramState, TreeDiagramView};

use super::{
    App, PHONE, WINDOW, click, drag, keys, pictures, press, rect, run, settle, shows, spoken, tap,
    typed,
};

struct Own {
    tree: TreeDiagramState,
    events: Vec<TreeDiagramEvent>,
    data: Loadable<()>,
    own_cards: bool,
}

/// Name, role and the entry above.
const PEOPLE: [(&str, &str, &str); 17] = [
    ("ada", "Ada Berg, Management", ""),
    ("ben", "Ben Ali, Product", "ada"),
    ("cleo", "Cleo Roth, Technology", "ada"),
    ("dan", "Dan Weiss, Operations", "ada"),
    ("eva", "Eva Lind, Design", "ben"),
    ("finn", "Finn Maas, Research", "ben"),
    ("gus", "Gus Tran, Platform", "cleo"),
    ("hana", "Hana Ito, Apps", "cleo"),
    ("ida", "Ida Novak, Quality", "cleo"),
    ("jon", "Jon Bell, Support", "dan"),
    ("kai", "Kai Wolf, Finance", "dan"),
    ("lia", "Lia Sand, Platform", "gus"),
    ("max", "Max Horn, Platform", "gus"),
    ("noa", "Noa Fink, Apps", "hana"),
    ("ole", "Ole Dahl, Apps", "hana"),
    ("pia", "Pia Kern, Support", "jon"),
    ("rui", "Rui Costa, Support", "jon"),
];

fn people() -> Tree {
    let items = PEOPLE.iter().map(|(id, name, above)| {
        let (name, role) = name.split_once(", ").unwrap();
        let item = TreeItem::new(*id, name).detail(role);
        if above.is_empty() {
            item
        } else {
            item.below(*above)
        }
    });
    Tree::new(items.collect()).unwrap()
}

fn own() -> Own {
    let mut tree = TreeDiagramState::new("org");
    tree.set_tree(people());
    Own {
        tree,
        events: Vec::new(),
        data: Loadable::Ready(()),
        own_cards: false,
    }
}

fn build(app: &App<Own>, kit: &Kit) -> El {
    let view = TreeDiagramView::new(
        "Who works for whom",
        |a: &App<Own>| &a.own.tree,
        |a: &mut App<Own>| &mut a.own.tree,
    )
    .on_event(|a: &mut App<Own>, event, _| a.own.events.push(event))
    .data(app.own.data.clone());
    let view = if app.own.own_cards {
        view.card(|_, id, _| text(format!("Card of {id}")))
    } else {
        view
    };
    view.build(app, kit)
}

fn start() -> Runtime<App<Own>> {
    run(own(), build, false, WINDOW)
}

fn selected(rt: &Runtime<App<Own>>) -> String {
    let id = rt.state.own.tree.selected();
    id.map_or_else(String::new, ToString::to_string)
}

fn focus(rt: &mut Runtime<App<Own>>) {
    let [x, y, _, h] = rect(rt, "org/pane");
    tap(rt, [x + 4.0, y + h - 4.0], 1);
}

fn middle(rt: &Runtime<App<Own>>, key: &str) -> [f32; 2] {
    let [x, y, w, h] = rect(rt, key);
    [x + w / 2.0, y + h / 2.0]
}

fn folded(id: &str, folded: bool) -> TreeDiagramEvent {
    let id = Id::new(id);
    TreeDiagramEvent::Folded { id, folded }
}

#[test]
fn trd_020_a_button_hides_and_shows_what_is_below_and_the_card_stays() {
    let mut rt = start();
    click(&mut rt, "org/natural");
    let before = middle(&rt, "org/node/cleo");
    click(&mut rt, "org/fold/cleo");
    assert_eq!(rt.state.own.events, [folded("cleo", true)]);
    assert!(!shows(&rt, "org/node/gus") && !shows(&rt, "org/node/lia"));
    assert!(shows(&rt, "org/node/cleo"));
    let after = middle(&rt, "org/node/cleo");
    // At the natural size the tree is wider than the pane, so the card can stay.
    assert!((before[0] - after[0]).abs() < 2.0, "{before:?} {after:?}");
    assert!(spoken(&rt).contains("Cleo Roth, Technology, closed, 7 below"));
    click(&mut rt, "org/fold/cleo");
    assert_eq!(rt.state.own.events.len(), 2);
    assert!(shows(&rt, "org/node/gus"));
}

#[test]
fn trd_021_the_keyboard_walks_folds_and_opens() {
    let mut rt = start();
    focus(&mut rt);
    let steps = [
        (Key::Down, "ada"),
        (Key::Down, "cleo"),
        (Key::Right, "dan"),
        (Key::Right, "dan"),
        (Key::Left, "cleo"),
        (Key::Down, "hana"),
        (Key::Down, "noa"),
        (Key::Left, "max"),
        (Key::Up, "gus"),
        (Key::Home, "ada"),
        (Key::End, "kai"),
        (Key::Left, "jon"),
    ];
    for (n, (key, want)) in steps.into_iter().enumerate() {
        press(&mut rt, key);
        assert_eq!(selected(&rt), want, "step {n}");
    }
    rt.state.own.events.clear();
    press(&mut rt, typed(" "));
    assert_eq!(rt.state.own.events, [folded("jon", true)]);
    // Away from the top, a closed entry opens first.
    press(&mut rt, Key::Down);
    assert_eq!(selected(&rt), "jon");
    assert_eq!(rt.state.own.events[1..], [folded("jon", false)]);
    press(&mut rt, Key::Down);
    assert_eq!(selected(&rt), "pia");
    press(&mut rt, Key::Enter);
    let last = rt.state.own.events.last();
    assert_eq!(last, Some(&TreeDiagramEvent::Activated(Id::new("pia"))));
    press(&mut rt, Key::Escape);
    assert_eq!(selected(&rt), "");
}

#[test]
fn trd_022_the_arrows_follow_the_direction() {
    let mut rt = start();
    rt.state.own.tree.set_direction(Direction::Right);
    settle(&mut rt);
    focus(&mut rt);
    for (key, want) in [
        (Key::Right, "ada"),
        (Key::Right, "cleo"),
        (Key::Down, "dan"),
        (Key::Left, "ada"),
    ] {
        press(&mut rt, key);
        assert_eq!(selected(&rt), want);
    }
    let [a, c] = ["org/node/ada", "org/node/cleo"].map(|k| middle(&rt, k));
    assert!(c[0] > a[0]);
}

#[test]
fn trd_023_closing_an_entry_moves_the_selection_out_of_it() {
    let mut rt = start();
    rt.state.own.tree.select(Some(&Id::new("lia")));
    settle(&mut rt);
    click(&mut rt, "org/fold/cleo");
    assert_eq!(selected(&rt), "cleo");
    let chosen = TreeDiagramEvent::Selected(Some(Id::new("cleo")));
    assert_eq!(rt.state.own.events, [folded("cleo", true), chosen]);
    // Selecting what is hidden opens the way to it.
    rt.state.own.tree.select(Some(&Id::new("max")));
    settle(&mut rt);
    assert!(shows(&rt, "org/node/max"));
}

#[test]
fn trd_024_all_can_be_closed_and_opened_and_a_new_tree_keeps_what_was_closed() {
    let mut rt = start();
    let below = people()
        .items()
        .iter()
        .find(|i| i.parent().is_some())
        .unwrap()
        .id()
        .clone();
    rt.state.own.tree.select(Some(&below));
    rt.state.own.events.clear();
    click(&mut rt, "org/fold");
    let top = rt.state.own.tree.selected().cloned();
    let told = [
        TreeDiagramEvent::FoldedAll(true),
        TreeDiagramEvent::Selected(top),
    ];
    assert_eq!(rt.state.own.events, told);
    let cards = |rt: &Runtime<App<Own>>| {
        let all = keys(rt);
        all.iter().filter(|k| k.starts_with("org/node/")).count()
    };
    assert_eq!(cards(&rt), 1);
    rt.state.own.tree.fold_from(1);
    settle(&mut rt);
    assert_eq!(cards(&rt), 4);
    rt.state.own.tree.set_tree(people());
    settle(&mut rt);
    assert_eq!(cards(&rt), 4);
    click(&mut rt, "org/unfold");
    // Only what is in the pane is built.
    click(&mut rt, "org/fit");
    assert_eq!(cards(&rt), 17);
}

#[test]
fn trd_025_presses_select_and_open_and_a_drag_only_moves() {
    let mut rt = start();
    click(&mut rt, "org/fit");
    let ben = middle(&rt, "org/node/ben");
    tap(&mut rt, ben, 2);
    let ben_id = Id::new("ben");
    let want = [
        TreeDiagramEvent::Selected(Some(ben_id.clone())),
        TreeDiagramEvent::Activated(ben_id),
    ];
    assert_eq!(rt.state.own.events, want);
    click(&mut rt, "org/natural");
    let from = middle(&rt, "org/node/ada");
    drag(&mut rt, from, [from[0] + 60.0, from[1]]);
    let moved = middle(&rt, "org/node/ada");
    assert!(
        (moved[0] - from[0] - 60.0).abs() < 2.0,
        "{from:?} {moved:?}"
    );
    assert_eq!(rt.state.own.events.len(), 2);
}

#[test]
fn trd_026_ten_thousand_entries_build_few_elements() {
    let mut own = own();
    let items = (0..10_000).map(|at: usize| {
        let item = TreeItem::new(at.to_string(), format!("Entry {at}"));
        if at == 0 {
            item
        } else {
            item.below(((at - 1) / 4).to_string())
        }
    });
    own.tree.set_tree(Tree::new(items.collect()).unwrap());
    let mut rt = run(own, build, false, WINDOW);
    assert!(rt.elements().len() < 200, "{}", rt.elements().len());
    click(&mut rt, "org/natural");
    assert!(rt.elements().len() < 700, "{}", rt.elements().len());
    focus(&mut rt);
    press(&mut rt, Key::End);
    assert!(shows(&rt, &format!("org/node/{}", selected(&rt))));
}

#[test]
fn trd_027_the_host_can_fill_the_cards_and_the_names_stay() {
    let mut own = own();
    own.own_cards = true;
    let rt = run(own, build, false, WINDOW);
    let said = spoken(&rt);
    assert!(said.contains("Card of ada") && said.contains("Ada Berg, Management, open"));
}

#[test]
fn trd_028_without_data_the_view_shows_the_presets() {
    let mut rt = start();
    rt.state.own.data = Loadable::Failed("no answer".into());
    settle(&mut rt);
    assert!(spoken(&rt).contains("no answer"));
    rt.state.own.data = Loadable::Ready(());
    rt.state.own.tree.set_tree(Tree::default());
    settle(&mut rt);
    assert!(!shows(&rt, "org/pane"));
}

#[test]
fn the_pictures_of_a_tree() {
    pictures("tree-plain", own, build, |_| {});
    pictures("tree-down", own, build, |rt| {
        rt.state.own.tree.select(Some(&Id::new("hana")));
        rt.state.own.tree.set_folded(&Id::new("jon"), true);
        settle(rt);
    });
    pictures("tree-right", own, build, |rt| {
        rt.state.own.tree.set_direction(Direction::Right);
        rt.state.own.tree.set_folded(&Id::new("dan"), true);
        settle(rt);
    });
}

#[test]
fn trd_032_a_phone_can_have_its_own_direction() {
    let start = |size| {
        let mut own = own();
        own.tree.set_directions(Direction::Right, Direction::Down);
        run(own, build, false, size)
    };
    assert_eq!(start(WINDOW).state.own.tree.direction(), Direction::Right);
    let mut rt = start(PHONE);
    assert_eq!(rt.state.own.tree.direction(), Direction::Down);
    // Turned to its side before anything was moved, it takes the other one; afterwards it stays.
    rt.set_viewport((WINDOW.0 as f32, WINDOW.1 as f32), 1.0);
    settle(&mut rt);
    assert_eq!(rt.state.own.tree.direction(), Direction::Right);
    click(&mut rt, "org/natural");
    rt.set_viewport((PHONE.0 as f32, PHONE.1 as f32), 1.0);
    settle(&mut rt);
    assert_eq!(rt.state.own.tree.direction(), Direction::Right);
}
