//! `biological-notation@v1`: how the four views show and change what is selected.

use rune_kit::Kit;
use rune_kit_extended::model::base::Loadable;
use rune_kit_extended::model::biology::{
    Alignment, Branches, Molecule, Pedigree, Person, Phylogeny, Sequence, Sex, Shading,
};
use rune_kit_extended::model::time::Zone;
use rune_kit_extended::rune::{Cx, El, Env, Key, Mods, Runtime, col};
use rune_kit_extended::view::biology::{
    AlignmentPlace, AlignmentState, MembraneState, NotationEvent, NotationView, PedigreeState,
    PhylogenyState,
};
use rune_kit_extended::view::export::Exportable;
use rune_kit_extended::view::messages::BiologyMessages;
use rune_kit_extended::view::tokens::Design;

use crate::biology::{TREE, alignment, comb, family, phylogeny, protein};
use crate::support;
use crate::window::{
    all_kits, assert_both_languages, contrast_in, differing, pixels, says, with_role,
};

const SIZE: (f32, f32) = (1_000.0, 700.0);

/// An application with one notation, and a function that opens it.
macro_rules! window {
    ($module:ident, $state:ty, $item:ty) => {
        mod $module {
            use super::*;

            pub struct Page {
                pub kit: Kit,
                pub notation: $state,
                pub data: Loadable<()>,
                pub events: Vec<NotationEvent<$item>>,
            }

            fn view(page: &Page, _: &mut Cx<Page>) -> El {
                let mut layer = Vec::new();
                let view = NotationView::new(
                    "My notation",
                    |page: &Page| &page.notation,
                    |page: &mut Page| &mut page.notation,
                )
                .data(page.data.clone())
                .on_event(|page: &mut Page, event, _| page.events.push(event));
                let view = view.build_in(page, &page.kit, &mut layer);
                col().w_full().h_full().child(view).children(layer)
            }

            pub fn open_with(
                kit: Kit,
                notation: $state,
                data: Loadable<()>,
                size: (f32, f32),
            ) -> Runtime<Page> {
                let page = Page {
                    kit,
                    notation,
                    data,
                    events: Vec::new(),
                };
                let mut rt = Runtime::new(page, view, size, Env::new(false, 1.0));
                support::settle(&mut rt);
                rt
            }

            pub fn open(notation: $state) -> Runtime<Page> {
                open_with(Kit::neutral(false), notation, Loadable::Ready(()), SIZE)
            }
        }
    };
}
window!(rows, AlignmentState, AlignmentPlace);
window!(chain, MembraneState, usize);
window!(tree, PhylogenyState, usize);
window!(persons, PedigreeState, usize);

/// Ten sequences of 64 columns, all alike but for the third, which has a gap, and the last column.
fn globins() -> Alignment {
    let base = "MKVLSPADKTNVKAAWGKVGAHAGEYGAEALERMFLSFPTTKTYFPHFDLSHGSAQVKGHGKKA";
    let rows = (0..10).map(|n| {
        let text = if n == 2 {
            format!("{}--{}", &base[..10], &base[12..])
        } else {
            base.to_owned()
        };
        let last = if n < 5 { 'A' } else { 'W' };
        Sequence::new(format!("globin {n}"), format!("{}{last}", &text[..63]))
    });
    Alignment::new(Molecule::Protein, rows.collect()).unwrap()
}

fn shown() -> AlignmentState {
    AlignmentState::new("b", globins())
}

fn place(sequence: usize, column: usize) -> AlignmentPlace {
    AlignmentPlace { sequence, column }
}

fn keys_with<A: 'static>(rt: &Runtime<A>, begin: &str) -> Vec<String> {
    rt.elements()
        .iter()
        .filter_map(|e| e.key.as_deref())
        .filter(|k| k.starts_with(begin))
        .map(str::to_owned)
        .collect()
}

fn options<A: 'static>(rt: &mut Runtime<A>) -> Vec<String> {
    let all = with_role(rt, "list-box-option");
    all.iter()
        .map(|n| {
            format!(
                "{} {}",
                n["name"].as_str().unwrap_or(""),
                n["description"].as_str().unwrap_or("")
            )
        })
        .collect()
}

/// The option of what is selected.
fn chosen<A: 'static>(rt: &mut Runtime<A>) -> String {
    let all = with_role(rt, "list-box-option");
    let is_chosen = |n: &&serde_json::Value| {
        n["states"]
            .as_array()
            .is_some_and(|s| s.iter().any(|s| s == "selected"))
    };
    let found = all
        .iter()
        .find(is_chosen)
        .unwrap_or_else(|| panic!("nothing is selected in {all:#?}"));
    found["name"].as_str().unwrap().to_owned()
}

fn has_state<A: 'static>(rt: &mut Runtime<A>, key: &str, state: &str) -> bool {
    let all = support::nodes(rt);
    let node = all
        .iter()
        .find(|n| n["key"].as_str() == Some(key))
        .unwrap_or_else(|| panic!("{key} is not there"));
    node["states"]
        .as_array()
        .is_some_and(|s| s.iter().any(|s| s == state))
}

// --- Display ---

/// `BIO-010`, J2.1: blocks are as wide as the room, with a multiple of ten columns, or of five below twenty.
#[test]
fn bio010_blocks_fit_the_room() {
    let mut widths = Vec::new();
    for width in [300.0, 420.0, 700.0, 1_000.0, 1_400.0] {
        let residues = "MKVLSPADKT".repeat(40);
        let long = (0..3)
            .map(|n| Sequence::new(format!("s{n}"), &residues))
            .collect();
        let long = AlignmentState::new("b", Alignment::new(Molecule::Protein, long).unwrap());
        let mut rt = rows::open_with(
            Kit::neutral(false),
            long,
            Loadable::Ready(()),
            (width, 900.0),
        );
        // A page down is one line of columns, so it tells how wide a block is.
        rt.update(|page, _| page.notation.select(Some(place(0, 0))));
        support::settle(&mut rt);
        support::tab_to(&mut rt, "b/pane");
        support::press(&mut rt, Key::PageDown);
        let columns = rt.state.notation.selected().unwrap().column;
        assert!(
            columns > 0
                && (columns.is_multiple_of(10) || columns < 20 && columns.is_multiple_of(5)),
            "{columns} at {width}"
        );
        widths.push(columns);
    }
    assert!(widths.is_sorted() && widths[0] < widths[4], "{widths:?}");
}

/// `BIO-010`, J2.1: the names are there, and the logo and the consensus as chosen.
#[test]
fn bio010_logo_and_consensus_are_shown_as_chosen() {
    let words = BiologyMessages::default();
    let mut rt = rows::open(shown().with_logo(true).with_consensus(true));
    assert!(rt.state.notation.has_logo() && says(&mut rt, "globin 7"));
    for (switch, name) in [("b/logo", &words.logo), ("b/consensus", &words.consensus)] {
        assert!(says(&mut rt, name));
        let first = pixels(&mut rt, (1_000, 700));
        let pane = support::rect(&rt, "b/pane");
        support::click(&mut rt, switch);
        assert!(
            differing(&first, &pixels(&mut rt, (1_000, 700)), 1_000, pane) > 0,
            "{switch} changes nothing"
        );
        assert!(
            matches!(rt.state.events.last(), Some(NotationEvent::Changed)),
            "{:?}",
            rt.state.events
        );
        support::click(&mut rt, switch);
        rt.pointer_move(1.0, 699.0);
        support::settle(&mut rt);
    }
    support::click(&mut rt, "b/logo");
    assert!(!rt.state.notation.has_logo());
}

/// `BIO-011`, J2.1: a legend tells what the colors of the residues mean.
#[test]
fn bio011_a_legend_tells_the_colors() {
    let words = BiologyMessages::default();
    let mut rt = rows::open(shown().with_shading(Shading::Chemistry));
    assert!(rt.find("b/legend").is_some());
    for class in [
        &words.class_acidic,
        &words.class_basic,
        &words.class_hydrophobic,
    ] {
        assert!(says(&mut rt, class), "{class}");
    }
    assert!(rt.find("b/shading").is_some());
    assert_eq!(rt.state.notation.shading(), Shading::Chemistry);
}

/// `BIO-012`, J2.4: with too few sequences the switch of the logo is off and disabled.
#[test]
fn bio012_a_logo_needs_enough_sequences() {
    let few = alignment(">a\nMKV\n>b\nMKV\n>c\nMKV");
    let mut rt = rows::open(AlignmentState::new("b", few).with_logo(true));
    assert!(!rt.state.notation.has_logo() && has_state(&mut rt, "b/logo", "disabled"));
    let mut rt = rows::open(shown().with_logo(true));
    assert!(rt.state.notation.has_logo() && !has_state(&mut rt, "b/logo", "disabled"));
}

/// `BIO-013`, J3.1: a protein shows both sides and, with the switch, the helix of the selected residue from above.
#[test]
fn bio013_a_protein_has_sides_and_a_wheel() {
    let words = BiologyMessages::default();
    let mut rt = chain::open(MembraneState::new("b", protein()));
    assert!(says(&mut rt, &words.outside) && says(&mut rt, &words.inside));
    assert!(options(&mut rt).len() >= 100, "each residue is an option");
    rt.update(|page, _| page.notation.select(Some(55)));
    support::settle(&mut rt);
    assert_eq!(rt.state.notation.wheel(), None);
    support::click(&mut rt, "b/wheel");
    assert_eq!(
        rt.state.notation.wheel(),
        Some(1),
        "the second helix goes from 51 to 70"
    );
    rt.update(|page, _| page.notation.select(Some(12)));
    support::settle(&mut rt);
    assert_eq!(rt.state.notation.wheel(), Some(0));
    support::click(&mut rt, "b/wheel");
    assert_eq!(rt.state.notation.wheel(), None);
}

/// `BIO-014`, J3.2: lengths or splits, angular or round up to 300 tips.
#[test]
fn bio014_a_tree_has_two_measures_and_two_forms() {
    let mut rt = tree::open(PhylogenyState::new("b", phylogeny(TREE)));
    let (branches, round) = (rt.state.notation.branches(), rt.state.notation.is_round());
    assert_eq!((branches, round), (Branches::Lengths, false));
    for key in ["b/lengths", "b/round"] {
        let first = pixels(&mut rt, (1_000, 700));
        let pane = support::rect(&rt, "b/pane");
        support::click(&mut rt, key);
        assert!(matches!(
            rt.state.events.last(),
            Some(NotationEvent::Changed)
        ));
        assert!(
            differing(&first, &pixels(&mut rt, (1_000, 700)), 1_000, pane) > 0,
            "{key}"
        );
    }
    assert_eq!(
        (rt.state.notation.branches(), rt.state.notation.is_round()),
        (Branches::Splits, true)
    );
    let star = |tips: usize| phylogeny(&format!("({}a);", "a,".repeat(tips - 1)));
    for (tips, round) in [(300, true), (301, false)] {
        let rt = tree::open(PhylogenyState::new("b", star(tips)).with_round(true));
        assert_eq!(rt.state.notation.is_round(), round, "{tips}");
    }
}

fn node(tree: &Phylogeny, name: &str) -> usize {
    tree.taxa().iter().position(|t| t.name() == name).unwrap()
}

/// `BIO-015`, J3.2: a closed ancestor stands for its tips, and a selection goes to it or opens it.
#[test]
fn bio015_an_ancestor_is_closed_and_opened() {
    let data = phylogeny(TREE);
    let (a, c) = (node(&data, "A"), node(&data, "C c"));
    let above = data.taxa()[a].parent().unwrap();
    let mut rt = tree::open(PhylogenyState::new("b", data));
    let all = options(&mut rt).len();
    rt.update(|page, _| page.notation.select(Some(a)));
    rt.update(|page, _| page.notation.fold(above, true));
    support::settle(&mut rt);
    assert!(rt.state.notation.is_folded(above));
    assert_eq!(
        rt.state.notation.selected(),
        Some(above),
        "the selection inside goes to the ancestor"
    );
    let closed = options(&mut rt);
    assert_eq!(closed.len(), all - 2);
    let name = chosen(&mut rt);
    assert!(
        name.contains('2') && name.contains('A'),
        "the first names and the number of tips: {name}"
    );
    rt.update(|page, _| page.notation.select(Some(a)));
    support::settle(&mut rt);
    assert!(
        !rt.state.notation.is_folded(above),
        "a selection inside opens it"
    );

    // Enter and Space close and open the selected ancestor.
    rt.update(|page, _| page.notation.select(Some(above)));
    support::settle(&mut rt);
    support::tab_to(&mut rt, "b/pane");
    support::press(&mut rt, Key::Enter);
    assert!(rt.state.notation.is_folded(above));
    assert!(
        matches!(rt.state.events.last(), Some(NotationEvent::Changed)),
        "{:?}",
        rt.state.events
    );
    support::press(&mut rt, Key::Enter);
    assert!(!rt.state.notation.is_folded(above));
    rt.update(|page, _| page.notation.select(Some(c)));
    support::settle(&mut rt);
    support::press(&mut rt, Key::Enter);
    assert!(
        !rt.state.notation.is_folded(c),
        "a tip has nothing to close"
    );
}

/// `BIO-016`: a legend has the signs that occur, and the generations have Roman numbers.
#[test]
fn bio016_a_family_has_a_legend_and_generations() {
    let words = BiologyMessages::default();
    let mut rt = persons::open(PedigreeState::new("b", family()));
    for sign in [
        &words.male,
        &words.female,
        &words.affected,
        &words.carrier,
        &words.deceased,
        &words.proband,
    ] {
        assert!(says(&mut rt, sign), "{sign}");
    }
    assert!(
        rt.find("b/legend").is_some() && says(&mut rt, "III"),
        "three generations"
    );
    let plain = Pedigree::new(vec![Person::new("a", Sex::Male)], vec![], vec![]).unwrap();
    let mut rt = persons::open(PedigreeState::new("b", plain));
    for sign in [
        &words.affected,
        &words.carrier,
        &words.deceased,
        &words.proband,
        &words.female,
    ] {
        let all = support::nodes(&mut rt);
        let shown = all.iter().any(|n| n["name"].as_str() == Some(sign));
        assert!(!shown, "{sign} does not occur");
    }
}

// --- Use ---

/// Presses an item, presses it again, and checks the state, the events and what is said.
macro_rules! assert_pressed {
    ($rt:expr, $which:expr) => {{
        let mut rt = $rt;
        let items = keys_with(&rt, "b/item/");
        assert!(items.len() > $which, "{items:?}");
        support::click(&mut rt, &items[$which]);
        let selected = rt.state.notation.selected();
        assert!(selected.is_some());
        assert_eq!(rt.state.events, [NotationEvent::Selected(selected)]);
        assert!(rt.find("b/said").is_some());
        let name = chosen(&mut rt);
        assert!(!name.is_empty());
        support::click(&mut rt, &items[$which]);
        assert_eq!(rt.state.notation.selected(), None);
        assert_eq!(rt.state.events.last(), Some(&NotationEvent::Selected(None)));
    }};
}

/// `BIO-020`, `BIO-023`, J2.3: a press selects an item, and the next one on it selects none.
#[test]
fn bio020_a_press_selects_an_item() {
    assert_pressed!(rows::open(shown()), 5);
    assert_pressed!(chain::open(MembraneState::new("b", protein())), 12);
    assert_pressed!(tree::open(PhylogenyState::new("b", phylogeny(TREE))), 1);
    assert_pressed!(persons::open(PedigreeState::new("b", family())), 2);
}

/// `BIO-023`, J2.3: each change by the user is reported, and none that the host makes itself.
#[test]
fn bio023_changes_by_the_user_are_reported() {
    let mut rt = chain::open(MembraneState::new("b", protein()));
    rt.update(|page, _| page.notation.select(Some(3)));
    support::settle(&mut rt);
    assert_eq!(rt.state.events, []);
    support::tab_to(&mut rt, "b/pane");
    support::press(&mut rt, Key::Right);
    assert_eq!(rt.state.events, [NotationEvent::Selected(Some(4))]);
}

/// `BIO-020`: what is selected is said in words below the drawing.
#[test]
fn bio020_what_is_selected_is_said() {
    let mut rt = persons::open(PedigreeState::new("b", family()));
    for (person, name) in [(0, "Grandfather"), (4, "Son")] {
        rt.update(|page, _| page.notation.select(Some(person)));
        support::settle(&mut rt);
        let [_, top, ..] = support::rect(&rt, "b/said");
        assert!(top >= support::rect(&rt, "b/pane")[1]);
        let others = support::nodes(&mut rt);
        let said = others.iter().filter(|n| n["role"] != "list-box-option");
        let words: String = said
            .map(|n| {
                format!(
                    "{} {} ",
                    n["name"].as_str().unwrap_or(""),
                    n["value"].as_str().unwrap_or("")
                )
            })
            .collect();
        assert!(words.contains(name), "{words}");
    }
}

/// `BIO-021`, `[keys]`, J2.3: the keys of an alignment.
#[test]
fn bio021_keys_walk_through_an_alignment() {
    let mut rt = rows::open(shown());
    rt.update(|page, _| page.notation.select(Some(place(4, 20))));
    support::settle(&mut rt);
    support::tab_to(&mut rt, "b/pane");
    for (key, want) in [
        (Key::Right, place(4, 21)),
        (Key::Down, place(5, 21)),
        (Key::Left, place(5, 20)),
        (Key::Up, place(4, 20)),
    ] {
        support::press(&mut rt, key);
        assert_eq!(rt.state.notation.selected(), Some(want));
    }
    support::press(&mut rt, Key::PageDown);
    let next = rt.state.notation.selected().unwrap();
    assert!(next.sequence == 4 && next.column > 20, "{next:?}");
    support::press(&mut rt, Key::PageUp);
    assert_eq!(rt.state.notation.selected(), Some(place(4, 20)));
    // The first and the last one, be it of the sequence or of all.
    support::press(&mut rt, Key::End);
    assert_eq!(rt.state.notation.selected().unwrap().column, 63);
    support::press(&mut rt, Key::Home);
    assert_eq!(rt.state.notation.selected().unwrap().column, 0);
    support::press(&mut rt, Key::Escape);
    assert_eq!(rt.state.notation.selected(), None);
}

/// `BIO-021`, `[keys]`, J3: the keys of a protein, a tree and a family.
#[test]
fn bio021_keys_walk_through_the_other_notations() {
    let mut rt = chain::open(MembraneState::new("b", protein()));
    rt.update(|page, _| page.notation.select(Some(15)));
    support::settle(&mut rt);
    support::tab_to(&mut rt, "b/pane");
    support::press(&mut rt, Key::Right);
    assert_eq!(rt.state.notation.selected(), Some(16));
    support::press(&mut rt, Key::Down);
    assert!(
        (51..=70).contains(&rt.state.notation.selected().unwrap()),
        "the helix after"
    );
    support::press(&mut rt, Key::Up);
    assert!(
        (11..=30).contains(&rt.state.notation.selected().unwrap()),
        "the helix before"
    );
    support::press(&mut rt, Key::End);
    assert_eq!(rt.state.notation.selected(), Some(100));
    support::press(&mut rt, Key::Home);
    assert_eq!(rt.state.notation.selected(), Some(1));

    let data = phylogeny(TREE);
    let (a, e) = (node(&data, "A"), node(&data, "E"));
    let above = data.taxa()[a].parent().unwrap();
    let mut rt = tree::open(PhylogenyState::new("b", data));
    rt.update(|page, _| page.notation.select(Some(a)));
    support::settle(&mut rt);
    support::tab_to(&mut rt, "b/pane");
    for (key, want) in [
        (Key::Left, above),
        (Key::Left, 0),
        (Key::Right, above),
        (Key::Right, a),
    ] {
        support::press(&mut rt, key);
        assert_eq!(rt.state.notation.selected(), Some(want));
    }
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..12 {
        seen.insert(rt.state.notation.selected());
        support::press(&mut rt, Key::Down);
    }
    assert!(seen.contains(&Some(e)), "the last tip is reached: {seen:?}");

    let mut rt = persons::open(PedigreeState::new("b", family()));
    rt.update(|page, _| page.notation.select(Some(2)));
    support::settle(&mut rt);
    support::tab_to(&mut rt, "b/pane");
    support::press(&mut rt, Key::Up);
    assert!(
        [Some(0), Some(1)].contains(&rt.state.notation.selected()),
        "a parent of the mother"
    );
    support::press(&mut rt, Key::Down);
    assert_eq!(rt.state.notation.selected(), Some(2));
    support::press(&mut rt, Key::Down);
    assert!(
        [Some(4), Some(5), Some(6)].contains(&rt.state.notation.selected()),
        "a child"
    );
}

/// `BIO-021`: every person is reached, and what is selected is brought into view.
#[test]
fn bio021_what_is_selected_comes_into_view() {
    let mut rt = persons::open(PedigreeState::new("b", family()));
    support::tab_to(&mut rt, "b/pane");
    support::press(&mut rt, Key::Home);
    let first = rt.state.notation.selected().expect("Home selects a person");
    // Every key from every person that was reached.
    let mut seen = vec![first];
    let mut next = 0;
    while let Some(from) = seen.get(next).copied() {
        for key in [Key::Left, Key::Right, Key::Up, Key::Down] {
            rt.update(|page, _| page.notation.select(Some(from)));
            support::settle(&mut rt);
            support::press(&mut rt, key);
            if let Some(to) = rt.state.notation.selected().filter(|to| !seen.contains(to)) {
                seen.push(to);
            }
        }
        next += 1;
    }
    assert_eq!(seen.len(), family().persons().len(), "{seen:?}");

    let mut rt = rows::open_with(
        Kit::neutral(false),
        shown(),
        Loadable::Ready(()),
        (420.0, 400.0),
    );
    rt.update(|page, _| page.notation.select(Some(place(9, 60))));
    support::settle(&mut rt);
    support::tab_to(&mut rt, "b/pane");
    support::press(&mut rt, Key::End);
    let all = with_role(&mut rt, "list-box-option");
    let found = all.iter().find(|n| {
        n["states"]
            .as_array()
            .is_some_and(|s| s.iter().any(|s| s == "selected"))
    });
    assert!(found.is_some(), "the selected residue is not in view");
}

/// `BIO-022`, J2.2: a search marks what it finds and says how many, and Enter goes round.
#[test]
fn bio022_a_search_goes_round() {
    let read = globins();
    let motif = "ghgk";
    let found = read.find(motif, 100);
    assert_eq!(found.len(), 10, "once in each sequence");
    let mut rt = rows::open(shown());
    support::click(&mut rt, "b/query");
    support::type_text(&mut rt, motif);
    assert!(rt.find("b/found").is_some() && says(&mut rt, "10"));
    let at =
        |rt: &Runtime<rows::Page>| rt.state.notation.selected().map(|p| (p.sequence, p.column));
    let place = |n: usize| Some((found[n].0, found[n].1.start));
    for n in 0..10 {
        support::press(&mut rt, Key::Enter);
        assert_eq!(at(&rt), place(n));
    }
    support::press(&mut rt, Key::Enter);
    assert_eq!(at(&rt), place(0), "after the last one comes the first");
    support::press_with(
        &mut rt,
        Key::Enter,
        Mods {
            shift: true,
            ..Mods::default()
        },
    );
    assert_eq!(at(&rt), place(9), "before the first one comes the last");

    let data = phylogeny("((fox:1,foxglove:1):1,(bear:1,Fox two:1):1);");
    let names: Vec<usize> = (0..data.taxa().len())
        .filter(|n| data.taxa()[*n].name().to_lowercase().contains("fox"))
        .collect();
    let mut rt = tree::open(PhylogenyState::new("b", data));
    support::click(&mut rt, "b/query");
    support::type_text(&mut rt, "fox");
    assert!(rt.find("b/found").is_some() && says(&mut rt, "3"));
    let mut seen = Vec::new();
    for _ in 0..4 {
        support::press(&mut rt, Key::Enter);
        seen.push(rt.state.notation.selected().unwrap());
    }
    assert_eq!(seen[3], seen[0]);
    seen.truncate(3);
    seen.sort_unstable();
    assert_eq!(seen, names);
    support::type_text(&mut rt, "qqq");
    assert!(says(&mut rt, &BiologyMessages::default().found_nothing));
}

/// `BIO-024`: a panel stands in the place of data that are not ready.
#[test]
fn bio024_a_panel_stands_for_data_that_are_not_ready() {
    for data in [
        Loadable::Loading,
        Loadable::Empty,
        Loadable::Failed("No line to the lab".to_owned()),
    ] {
        let failed = matches!(data, Loadable::Failed(_));
        let mut rt = rows::open_with(Kit::neutral(false), shown(), data, SIZE);
        assert!(rt.find("b/state").is_some() && rt.find("b/pane").is_none());
        assert!(options(&mut rt).is_empty());
        assert!(!failed || says(&mut rt, "No line to the lab"));
    }
    let rt = rows::open(shown());
    assert!(rt.find("b/state").is_none() && rt.find("b/pane").is_some());
}

// --- Access, size and files ---

/// `BIO-030`: the drawing is a list box with a name and a summary, and the name of an option says what it looks like.
#[test]
fn bio030_names_say_what_the_look_says() {
    fn list<A: 'static>(rt: &mut Runtime<A>) {
        let all = with_role(rt, "list-box");
        let node = all.iter().find(|n| {
            n["name"]
                .as_str()
                .is_some_and(|s| s.contains("My notation"))
        });
        let node = node.unwrap_or_else(|| panic!("{all:#?}"));
        let words = format!(
            "{} {}",
            node["name"].as_str().unwrap(),
            node["description"].as_str().unwrap_or("")
        );
        assert!(
            words.chars().any(|c| c.is_ascii_digit()),
            "a summary has numbers: {words}"
        );
    }
    let words = BiologyMessages::default();
    let mut rt = rows::open(shown());
    list(&mut rt);
    rt.update(|page, _| page.notation.select(Some(place(1, 0))));
    support::settle(&mut rt);
    let name = chosen(&mut rt);
    assert!(
        name.contains("globin 1") && name.contains('M') && name.contains('1'),
        "{name}"
    );
    assert!(
        options(&mut rt)
            .iter()
            .any(|o| o.contains("globin 3") && o.contains("MKVLSPADKT")),
        "a line of a sequence"
    );

    let mut rt = chain::open(MembraneState::new("b", protein()));
    list(&mut rt);
    rt.update(|page, _| page.notation.select(Some(12)));
    support::settle(&mut rt);
    let name = chosen(&mut rt);
    assert!(name.contains("12") && name.contains('K'), "{name}");

    let data = phylogeny(TREE);
    let (b, above) = (
        node(&data, "B"),
        data.taxa()[node(&data, "B")].parent().unwrap(),
    );
    let mut rt = tree::open(PhylogenyState::new("b", data));
    list(&mut rt);
    for (at, says) in [(b, ["B", "2"]), (above, ["2", "90"])] {
        rt.update(|page, _| page.notation.select(Some(at)));
        support::settle(&mut rt);
        let name = chosen(&mut rt);
        assert!(says.iter().all(|s| name.contains(s)), "{name}");
    }

    let mut rt = persons::open(PedigreeState::new("b", family()));
    list(&mut rt);
    for (at, says) in [
        (0, vec!["Grandfather", &words.male, &words.deceased]),
        (1, vec!["Grandmother", &words.female, &words.carrier]),
        (4, vec!["Son", &words.affected, &words.proband]),
    ] {
        rt.update(|page, _| page.notation.select(Some(at)));
        support::settle(&mut rt);
        let name = chosen(&mut rt).to_lowercase();
        assert!(
            says.iter().all(|s| name.contains(&s.to_lowercase())),
            "{name} without {says:?}"
        );
    }
}

/// `BIO-031`, J4.2: all texts are there in English and German, and come from the kit.
#[test]
fn bio031_texts_are_there_in_both_languages() {
    assert_both_languages(&BiologyMessages::default(), &BiologyMessages::german());
    let german = BiologyMessages::german();
    let kit = Kit::neutral(false).with_ext(german.clone());
    let mut rt = persons::open_with(
        kit,
        PedigreeState::new("b", family()),
        Loadable::Ready(()),
        SIZE,
    );
    assert!(says(&mut rt, &german.male) && says(&mut rt, &german.deceased));
    rt.update(|page, _| page.notation.select(Some(0)));
    support::settle(&mut rt);
    let name = chosen(&mut rt).to_lowercase();
    assert!(name.contains(&german.male.to_lowercase()), "{name}");
}

/// `BIO-032`, quality (capacity), J4.3: of 500 sequences fewer than 80 rows are built.
#[test]
fn bio032_only_the_rows_in_view_are_built() {
    let residues = "MKVLSPADKT".repeat(30);
    let many = (0..500)
        .map(|n| Sequence::new(format!("s{n}"), &residues))
        .collect();
    let many = Alignment::new(Molecule::Protein, many).unwrap();
    let rt = rows::open(AlignmentState::new("b", many));
    let lines = keys_with(&rt, "b/line/").len();
    assert!(lines > 0 && lines < 80, "{lines}");
}

/// `BIO-002`, `BIO-032`, quality (capacity), J4.3: a tree of 10,001 nodes, each on the last, is drawn and used.
#[test]
fn bio032_a_deep_tree_is_drawn_and_used() {
    let data = phylogeny(&comb(5_000));
    let mut rt = tree::open(PhylogenyState::new("b", data));
    let items = keys_with(&rt, "b/item/").len();
    assert!(items > 0 && items < 1_000, "{items}");
    support::tab_to(&mut rt, "b/pane");
    support::press(&mut rt, Key::End);
    let last = rt.state.notation.selected().unwrap();
    assert!(
        rt.state.notation.phylogeny().taxa()[last]
            .children()
            .is_empty()
    );
    support::press(&mut rt, Key::Home);
    assert!(rt.state.notation.selected().is_some() && rt.state.notation.selected() != Some(last));
}

/// `BIO-033`, J4.1: at 360 points nothing of the frame is cut off, and each control is high enough.
#[test]
fn bio033_nothing_is_cut_off_at_360_points() {
    fn check<A: 'static>(mut rt: Runtime<A>, kit: &Kit, own: &[&str]) {
        let least = kit.ext::<Design>().size.touch;
        let controls = [
            "b/query",
            "b/shading",
            "b/logo",
            "b/consensus",
            "b/wheel",
            "b/round",
            "b/lengths",
            "b/unfold",
        ];
        for key in ["b", "b/pane", "b/said", "b/legend", "b/found"]
            .iter()
            .chain(&controls)
        {
            if rt.find(key).is_none() {
                continue;
            }
            let [left, _, width, height] = support::rect(&rt, key);
            assert!(
                left >= -0.5 && left + width <= 360.5,
                "{key}: {left} {width}"
            );
            assert!(
                !controls.contains(key) || height >= least - 0.5,
                "{key} is {height} high, not {least}"
            );
        }
        for key in own {
            assert!(rt.find(key).is_some(), "{key} is not there");
        }
        assert!(!support::nodes(&mut rt).is_empty());
    }
    let kit = Kit::neutral(false).with_touch_controls(true);
    let (size, ready) = ((360.0, 780.0), Loadable::Ready(()));
    check(
        rows::open_with(kit.clone(), shown(), ready.clone(), size),
        &kit,
        &["b/pane", "b/query", "b/shading", "b/logo", "b/consensus"],
    );
    check(
        chain::open_with(
            kit.clone(),
            MembraneState::new("b", protein()),
            ready.clone(),
            size,
        ),
        &kit,
        &["b/pane", "b/wheel"],
    );
    check(
        tree::open_with(
            kit.clone(),
            PhylogenyState::new("b", phylogeny(TREE)),
            ready.clone(),
            size,
        ),
        &kit,
        &["b/pane", "b/query", "b/round", "b/lengths"],
    );
    check(
        persons::open_with(kit.clone(), PedigreeState::new("b", family()), ready, size),
        &kit,
        &["b/pane", "b/legend"],
    );
}

fn sheet(state: &impl Exportable) -> (Vec<String>, Vec<Vec<String>>) {
    let sheet = state
        .export_sheet(&Zone::utc(), &Kit::neutral(false))
        .unwrap();
    let titles = sheet.columns.iter().map(|c| c.title.clone()).collect();
    (
        titles,
        sheet
            .rows
            .iter()
            .map(|row| row.iter().map(|cell| cell.words()).collect())
            .collect(),
    )
}

/// `BIO-034`, `[export]`, J4.4: each notation is exported with its rows.
#[test]
fn bio034_each_notation_is_exported() {
    let words = BiologyMessages::default();
    let rows = vec![
        Sequence::new("a", "MK-V").starts_at(7),
        Sequence::new("b", "MKLV"),
    ];
    let state = AlignmentState::new("b", Alignment::new(Molecule::Protein, rows).unwrap());
    let (titles, rows) = sheet(&state);
    assert_eq!(titles.len(), 3);
    assert_eq!(rows, [["a", "7", "MK-V"], ["b", "1", "MKLV"]]);

    let (titles, rows) = sheet(&MembraneState::new("b", protein()));
    assert_eq!((titles.len(), rows.len()), (4, 100));
    assert_eq!((rows[11][0].as_str(), rows[11][1].as_str()), ("12", "K"));
    assert_ne!(rows[11][2], rows[0][2], "the place");
    assert!(titles.contains(&words.column_residue) && titles.contains(&words.column_place));

    let data = phylogeny(TREE);
    let (b, count) = (node(&data, "B"), data.taxa().len());
    let (titles, rows) = sheet(&PhylogenyState::new("b", data));
    assert_eq!((titles.len(), rows.len()), (5, count));
    let row = rows.iter().find(|row| row[1] == "B").unwrap();
    assert_eq!((rows[b][1].as_str(), row[3].as_str()), ("B", "2"));
    assert!(rows.iter().any(|row| row[4] == "90"));

    let (titles, rows) = sheet(&PedigreeState::new("b", family()));
    assert_eq!((titles.len(), rows.len()), (8, 7));
    let son = rows.iter().find(|row| row[2] == "Son").unwrap();
    assert!(
        son[3].eq_ignore_ascii_case(&words.male) && son[4].eq_ignore_ascii_case(&words.affected),
        "{son:?}"
    );
    let father = rows.iter().find(|row| row[2] == "Father").unwrap();
    assert!(
        son[6..].iter().all(|p| !p.is_empty()) && father[6..].iter().all(String::is_empty),
        "{son:?} {father:?}"
    );
}

/// `BIO-040`, J4.3: a name of 100,000 marks is drawn cut, and what is said has an end too.
#[test]
fn bio040_a_very_long_name_is_drawn() {
    let long = "x".repeat(100_000);
    let one = Pedigree::new(
        vec![Person::new("a", Sex::Male).named(&long)],
        vec![],
        vec![],
    )
    .unwrap();
    let mut rt = persons::open(PedigreeState::new("b", one));
    assert!(
        support::nodes(&mut rt)
            .iter()
            .all(|n| n["name"].as_str().is_none_or(|s| s.len() < 10_000))
    );
    let all = options(&mut rt);
    assert!(all.len() == 1 && all[0].contains("xxxxx") && all[0].len() < 10_000);
    let rows = vec![Sequence::new(&long, "MKV"), Sequence::new("b", "MKV")];
    let mut rt = rows::open(AlignmentState::new(
        "b",
        Alignment::new(Molecule::Protein, rows).unwrap(),
    ));
    assert!(options(&mut rt).iter().all(|o| o.len() < 10_000));
}

/// `BIO-011`: letters stay readable on every color, in every appearance: each of the twenty residues, and columns from
/// all alike to all different.
#[test]
fn bio011_letters_are_readable_on_every_color() {
    const LETTERS: &str = "ACDEFGHIKLMNPQRSTVWY";
    let rows = (0..10_usize).map(|row| {
        // The first column is alike in all rows; in each later one another row more differs.
        let turned = LETTERS.chars().enumerate().map(|(column, letter)| {
            if row > 0 && row <= column / 2 {
                LETTERS.chars().nth((column + row) % 20).unwrap()
            } else {
                letter
            }
        });
        Sequence::new(format!("row {row}"), turned.collect::<String>())
    });
    let data = Alignment::new(Molecule::Protein, rows.collect()).unwrap();
    for (name, kit) in all_kits() {
        for shading in Shading::ALL {
            let state = AlignmentState::new("b", data.clone()).with_shading(shading);
            let mut rt = rows::open_with(kit.clone(), state, Loadable::Ready(()), SIZE);
            let picture = pixels(&mut rt, (1_000, 700));
            let items = keys_with(&rt, "b/item/");
            assert!(items.len() >= 100, "{} residues", items.len());
            // For each ground the best contrast of all letters on it: a narrow letter alone has only soft edges.
            let mut grounds: Vec<([u8; 4], f32)> = Vec::new();
            for item in &items {
                let (ground, best) = contrast_in(&picture, 1_000, support::rect(&rt, item));
                match grounds.iter_mut().find(|(color, _)| *color == ground) {
                    Some((_, most)) => *most = most.max(best),
                    None => grounds.push((ground, best)),
                }
            }
            // The edges of small letters are soft, so a part of the 4.5 to 1 of full color is asked for here.
            for (ground, best) in grounds {
                assert!(best >= 3.0, "{shading:?} in {name} on {ground:?}: {best}");
            }
        }
    }
}
