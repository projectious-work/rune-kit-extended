//! Notations of biology (`biological-notation@v1`), without a window. Pictures go to
//! `target/gallery/biology-views/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "biology")]

use rune_kit_extended::model::base::Loadable;
use rune_kit_extended::model::biology::{
    Affection, Alignment, Branches, Membrane, Molecule, Pedigree, Person, Phylogeny, Sequence, Sex,
    Shading, Union,
};
use rune_kit_extended::rune::{Cx, El, Env, Key, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::biology::{
    AlignmentPlace, AlignmentState, MembraneState, NotationEvent, NotationView, PedigreeState,
    PhylogenyState,
};
use rune_kit_extended::view::messages::german;

#[path = "support/window.rs"]
mod window;
use window::{click, focused, has, names, node, press, rect, save, settle, tab_to, type_text};

const SIZE: (f32, f32) = (900.0, 560.0);

/// A host with one notation.
struct App<N> {
    kit: Kit,
    size: (f32, f32),
    state: N,
    said: Vec<String>,
    waits: bool,
}

macro_rules! host {
    ($run:ident, $state:ty, $label:literal) => {
        fn $run(state: $state, size: (f32, f32), kit: Kit) -> Runtime<App<$state>> {
            fn view(app: &App<$state>, _: &mut Cx<App<$state>>) -> El {
                let mut layer = Vec::new();
                let data = if app.waits {
                    Loadable::Loading
                } else {
                    Loadable::Ready(())
                };
                let view = NotationView::new($label, |a: &App<$state>| &a.state, |a| &mut a.state)
                    .data(data)
                    .on_event(|a, event, _| {
                        a.said.push(match event {
                            NotationEvent::Selected(item) => format!("{item:?}"),
                            NotationEvent::Changed => "changed".into(),
                            _ => "new".into(),
                        });
                    })
                    .build_in(app, &app.kit, &mut layer);
                let page = col()
                    .size(app.size.0, app.size.1)
                    .padding(12.0)
                    .fill(app.kit.c.bg_base)
                    .child(view);
                rune_kit_extended::rune_kit::root(page, layer)
            }
            let dark = kit.dark;
            let app = App {
                kit,
                size,
                state,
                said: Vec::new(),
                waits: false,
            };
            let mut rt = Runtime::new(app, view, size, Env::new(dark, 2.0));
            settle(&mut rt);
            settle(&mut rt);
            rt
        }
    };
}

host!(alignment, AlignmentState, "Globins");
host!(membrane, MembraneState, "Protein");
host!(phylogeny, PhylogenyState, "Tree");
host!(pedigree, PedigreeState, "Family");

fn light() -> Kit {
    Kit::neutral(false)
}

fn globins() -> AlignmentState {
    let text = ">human\nVLSPADKTNVKAAWGKVGA--HAGEYGAEALERMFLSFPTTKTYFPHF\n\
        >horse\nVLSAADKTNVKAAWSKVGG--HAGEYGAEALERMFLGFPTTKTYFPHF\n\
        >whale\nVLSEGEWQLVLHVWAKVEA--DVAGHGQDILIRLFKSHPETLEKFDRF\n";
    AlignmentState::new("a", Alignment::parse(text).unwrap())
}

fn protein() -> MembraneState {
    let residues = "MKTIIALSYIFCLVFADYKDDDDKQLLVWAAILVFGLLTAWIRSRNKPGETVLLAGIVALLAFFTVWYLKRS";
    let protein = Membrane::parse(residues, "o4-20i30-46o52-70i").unwrap();
    MembraneState::new("m", protein)
}

fn apes() -> PhylogenyState {
    let text = "(((human:7,(chimpanzee:2,bonobo:2)Pan:5)99:2,gorilla:9)97:7,orangutan:16);";
    PhylogenyState::new("t", Phylogeny::parse(text).unwrap())
}

fn family() -> PedigreeState {
    let person = Person::new;
    let persons = vec![
        person("Ida", Sex::Female).affection(Affection::Carrier),
        person("Karl", Sex::Male).deceased(),
        person("Lea", Sex::Female).affection(Affection::Carrier),
        person("Max", Sex::Male),
        person("Otto", Sex::Male)
            .affection(Affection::Affected)
            .proband(),
        person("Pia", Sex::Female).note("born 1999"),
    ];
    let unions = vec![
        Union::new("Karl", "Ida").children(["Lea"]),
        Union::new("Max", "Lea").children(["Otto", "Pia"]).related(),
    ];
    PedigreeState::new("f", Pedigree::new(persons, unions, vec![]).unwrap())
}

fn place(sequence: usize, column: usize) -> Option<AlignmentPlace> {
    Some(AlignmentPlace { sequence, column })
}

#[test]
fn bio030_each_notation_has_a_name_a_summary_and_items() {
    let mut rt = alignment(globins(), SIZE, light());
    let pane = node(&mut rt, "list-box", "Globins");
    assert!(
        pane.to_string().contains("3 sequences, 48 columns"),
        "{pane}"
    );
    let rows = names(&mut rt, "list-box-option");
    assert_eq!(rows.len(), 3, "a line for each sequence: {rows:?}");
    assert!(rows[0].starts_with("human, columns 1 to "), "{}", rows[0]);
    let mut rt = membrane(protein(), SIZE, light());
    assert_eq!(names(&mut rt, "list-box-option").len(), 72);
    assert!(has(&mut rt, "M 1, Outside") && has(&mut rt, "Q 25, Inside"));
    assert!(has(&mut rt, "W 29, Inside") && has(&mut rt, "A 30, Helix 2"));
    let mut rt = phylogeny(apes(), SIZE, light());
    assert!(has(&mut rt, "human · 16 from the root"));
    let ape = "Branch with 3 tips: human, chimpanzee, bonobo · 9 from the root · support 99";
    assert!(names(&mut rt, "list-box-option").contains(&ape.to_owned()));
    let mut rt = pedigree(family(), SIZE, light());
    let otto = "III-1 · Otto · male · affected · proband · parents are related";
    assert!(has(&mut rt, otto));
    assert!(has(&mut rt, "Persons: 6, generations: 3, affected: 1"));
}

#[test]
fn bio020_a_press_selects_and_the_same_again_selects_nothing() {
    let mut rt = pedigree(family(), SIZE, light());
    click(&mut rt, "f/item/4");
    assert_eq!(rt.state.state.selected(), Some(4));
    node(
        &mut rt,
        "status",
        "III-1 · Otto · male · affected · proband · parents are related",
    );
    assert_eq!(focused(&rt), "f/pane", "the keys go on from there");
    click(&mut rt, "f/item/4");
    assert_eq!(rt.state.state.selected(), None);
    assert_eq!(rt.state.said, ["Some(4)", "None"]);
}

#[test]
fn bio020_a_press_on_a_line_of_an_alignment_finds_its_residue() {
    let mut rt = alignment(globins(), SIZE, light());
    let line = "a/item/2";
    let [x, y, width, height] = rect(&rt, line);
    let cell = width / 48.0;
    let at = (x + cell * 10.5, y + height / 2.0);
    rt.pointer_move(at.0, at.1);
    rt.pointer_down(at.0, at.1);
    settle(&mut rt);
    rt.pointer_up(at.0, at.1);
    settle(&mut rt);
    assert_eq!(rt.state.state.selected(), place(1, 10));
    let said = "horse: K 11, column 11 · K in 67 % of the sequences";
    node(&mut rt, "status", said);
}

#[test]
fn bio021_the_arrows_walk_through_every_notation() {
    let mut rt = alignment(globins(), (560.0, 560.0), light());
    tab_to(&mut rt, "a/pane");
    for key in [Key::Down, Key::Right, Key::Down] {
        press(&mut rt, key);
    }
    assert_eq!(rt.state.state.selected(), place(1, 1));
    press(&mut rt, Key::End);
    assert_eq!(rt.state.state.selected(), place(1, 47));
    press(&mut rt, Key::PageUp);
    let back = rt.state.state.selected().unwrap().column;
    assert_eq!(back % 10, 7, "a line has a multiple of ten columns");
    press(&mut rt, Key::Escape);
    assert_eq!(rt.state.state.selected(), None);

    let mut rt = membrane(protein(), SIZE, light());
    tab_to(&mut rt, "m/pane");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Down);
    assert_eq!(rt.state.state.selected(), Some(4), "the first helix");
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Left);
    assert_eq!(rt.state.state.selected(), Some(29));

    let mut rt = pedigree(family(), SIZE, light());
    tab_to(&mut rt, "f/pane");
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Down);
    assert_eq!(rt.state.state.selected(), Some(2), "a child");
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Right);
    assert_eq!(rt.state.state.selected(), Some(5));
    press(&mut rt, Key::Up);
    assert!(matches!(rt.state.state.selected(), Some(2 | 3)), "a parent");

    let mut rt = phylogeny(apes(), SIZE, light());
    tab_to(&mut rt, "t/pane");
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Down);
    let name = |rt: &Runtime<App<PhylogenyState>>| {
        let state = &rt.state.state;
        state.phylogeny().taxa()[state.selected().unwrap()]
            .name()
            .to_owned()
    };
    assert_eq!(name(&rt), "chimpanzee");
    press(&mut rt, Key::Left);
    assert_eq!(name(&rt), "Pan");
}

#[test]
fn bio015_a_branch_closes_and_opens_and_a_hidden_selection_moves_up() {
    let mut rt = phylogeny(apes(), SIZE, light());
    let taxa = rt.state.state.phylogeny().taxa();
    let pan = taxa.iter().position(|t| t.name() == "Pan").unwrap();
    click(&mut rt, &format!("t/item/{pan}"));
    press(&mut rt, Key::Enter);
    assert!(rt.state.state.is_folded(pan));
    assert!(rt.find(&format!("t/item/{}", pan + 1)).is_none(), "hidden");
    assert!(has(&mut rt, "Pan, 2 tips · closed · 14 from the root"));
    click(&mut rt, "t/unfold");
    assert!(!rt.state.state.is_folded(pan));
    rt.state.state.select(Some(pan + 1));
    rt.state.state.fold(pan, true);
    assert_eq!(rt.state.state.selected(), Some(pan));
    rt.state.state.select(Some(pan + 1));
    assert!(!rt.state.state.is_folded(pan), "what is selected is shown");
}

#[test]
fn bio022_the_search_goes_from_hit_to_hit() {
    let mut rt = alignment(globins(), SIZE, light());
    click(&mut rt, "a/query");
    type_text(&mut rt, "ADK");
    node(&mut rt, "status", "0 of 2");
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.state.selected(), place(0, 4));
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.state.selected(), place(1, 4));
    node(&mut rt, "status", "2 of 2");
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.state.selected(), place(0, 4), "round to the first");
    save(&mut rt, SIZE, "biology-views", "alignment-search");
    let mut rt = phylogeny(apes(), SIZE, light());
    click(&mut rt, "t/query");
    type_text(&mut rt, "Bono");
    press(&mut rt, Key::Enter);
    assert!(rt.state.state.selected().is_some());
    type_text(&mut rt, "bos");
    node(&mut rt, "status", "Not found");
}

#[test]
fn bio032_a_line_far_away_comes_into_view() {
    let rows = (0..500).map(|n| Sequence::new(format!("s{n}"), "ACGTACGTAC".repeat(30)));
    let many = Alignment::new(Molecule::Dna, rows.collect()).unwrap();
    let mut rt = alignment(AlignmentState::new("a", many), SIZE, light());
    let drawn = names(&mut rt, "list-box-option").len();
    assert!(drawn < 80, "only what is in view: {drawn}");
    tab_to(&mut rt, "a/pane");
    press(&mut rt, Key::Down);
    press(&mut rt, Key::End);
    settle(&mut rt);
    assert!(has(
        &mut rt,
        "s0: C 300, column 300 · C in 100 % of the sequences"
    ));
    let line = rt.state.state.selected().unwrap();
    assert_eq!((line.sequence, line.column), (0, 299));
    let shown = names(&mut rt, "list-box-option");
    assert!(
        shown.iter().any(|n| n.starts_with("s0: C 300")),
        "{shown:?}"
    );
}

#[test]
fn bio013_the_tools_change_the_look() {
    let mut rt = alignment(globins(), SIZE, light());
    click(&mut rt, "a/logo");
    assert!(!rt.state.state.has_logo(), "three sequences say too little");
    click(&mut rt, "a/consensus");
    rt.state.state = rt.state.state.clone().with_shading(Shading::Chemistry);
    rt.state.state.select(place(2, 9));
    settle(&mut rt);
    assert!(has(&mut rt, "Hydrophobic"), "the colors have a legend");
    save(&mut rt, SIZE, "biology-views", "alignment-chemistry");
    let mut rt = membrane(protein(), SIZE, light());
    click(&mut rt, "m/item/30");
    save(&mut rt, SIZE, "biology-views", "membrane-chain");
    click(&mut rt, "m/wheel");
    assert_eq!(rt.state.state.wheel(), Some(1));
    assert_eq!(names(&mut rt, "list-box-option").len(), 17);
    click(&mut rt, "m/item/35");
    save(&mut rt, SIZE, "biology-views", "membrane-wheel");
    let mut rt = phylogeny(apes(), SIZE, light());
    click(&mut rt, "t/item/1");
    save(&mut rt, SIZE, "biology-views", "phylogeny-angular");
    click(&mut rt, "t/round");
    assert!(rt.state.state.is_round());
    click(&mut rt, "t/lengths");
    assert_eq!(rt.state.state.branches(), Branches::Splits);
    rt.state.state.select(Some(4));
    settle(&mut rt);
    save(&mut rt, SIZE, "biology-views", "phylogeny-round");
}

#[test]
fn bio033_the_notations_fit_a_phone_and_the_dark() {
    let phone = (360.0, 640.0);
    let kit = || Kit::neutral(true);
    let mut rt = alignment(globins().with_logo(true), phone, kit());
    save(&mut rt, phone, "biology-views", "alignment-phone");
    let mut rt = membrane(protein().with_wheel(2), phone, kit());
    save(&mut rt, phone, "biology-views", "membrane-phone");
    let mut rt = phylogeny(apes().with_round(true), phone, kit());
    save(&mut rt, phone, "biology-views", "phylogeny-phone");
    let mut state = family();
    state.select(Some(5));
    let mut rt = pedigree(state, phone, kit());
    save(&mut rt, phone, "biology-views", "pedigree-phone");
    let [x, _, width, _] = rect(&rt, "f/pane");
    assert!(x >= 0.0 && x + width <= phone.0);
}

#[test]
fn bio016_unusual_families_are_drawn() {
    let sex = |id: &str| if id < "a" { Sex::Male } else { Sex::Female };
    let family = |ids: &[&str], unions| {
        let persons = ids.iter().map(|id| Person::new(*id, sex(id))).collect();
        PedigreeState::new("f", Pedigree::new(persons, unions, vec![]).unwrap())
    };
    // An uncle marries his niece.
    let uncle = family(
        &[
            "Alf", "berta", "Carl", "dora", "Emil", "fine", "Gerd", "Hans",
        ],
        vec![
            Union::new("Alf", "berta").children(["Carl", "dora", "Hans"]),
            Union::new("Emil", "dora").children(["fine"]),
            Union::new("Carl", "fine").children(["Gerd"]),
        ],
    );
    let mut rt = pedigree(uncle, SIZE, light());
    save(&mut rt, SIZE, "biology-views", "pedigree-uncle");
    assert_eq!(names(&mut rt, "list-box-option").len(), 8);
    // A man with four partners, one of them related to him.
    let partners = family(
        &["Alf", "b", "c", "d", "e", "f", "g", "h", "i"],
        vec![
            Union::new("Alf", "b").children(["f"]),
            Union::new("Alf", "c").children(["g"]),
            Union::new("Alf", "d").children(["h"]).related(),
            Union::new("Alf", "e").children(["i"]),
        ],
    );
    let mut rt = pedigree(partners, SIZE, light());
    save(&mut rt, SIZE, "biology-views", "pedigree-partners");
    assert_eq!(names(&mut rt, "list-box-option").len(), 9);
}

#[test]
fn bio031_the_texts_are_german_with_a_german_kit() {
    let mut rt = pedigree(family(), SIZE, german(light()));
    let otto = "III-1 · Otto · männlich · betroffen · Indexperson · Eltern sind verwandt";
    assert!(has(&mut rt, otto));
    let mut rt = membrane(protein().with_wheel(0), SIZE, german(light()));
    let said = names(&mut rt, "status").join(" ");
    assert!(
        said.contains("Helix 1: Hydrophobizität 0,") || said.contains("-0,"),
        "{said}"
    );
}

#[test]
fn bio024_without_data_the_preset_stands_there() {
    let mut rt = pedigree(family(), SIZE, light());
    rt.state.waits = true;
    settle(&mut rt);
    assert!(rt.find("f/pane").is_none() && rt.find("f/state").is_some());
}

#[test]
fn bio032_a_large_tree_draws_only_what_is_in_view() {
    // A stair with 5,000 steps, the worst case for the lines through a row.
    let mut text = "(".repeat(5_000);
    text += "a:1";
    for n in 0..5_000 {
        text += &format!(",b{n}:1):1");
    }
    text += ";";
    let mut rt = phylogeny(
        PhylogenyState::new("t", Phylogeny::parse(&text).unwrap()),
        SIZE,
        light(),
    );
    assert!(names(&mut rt, "list-box-option").len() < 1_500);
    tab_to(&mut rt, "t/pane");
    press(&mut rt, Key::Down);
    press(&mut rt, Key::End);
    assert!(rt.state.state.selected().is_some());
}

#[test]
fn bio040_hostile_names_stay_small() {
    let long = "\u{301}".repeat(100_000);
    let rows = vec![Sequence::new(&long, "ACGT"), Sequence::new("b", "ACGA")];
    let state = AlignmentState::new("a", Alignment::new(Molecule::Dna, rows).unwrap());
    let mut rt = alignment(state, SIZE, light());
    let longest = names(&mut rt, "list-box-option")
        .iter()
        .map(String::len)
        .max();
    assert!(longest.unwrap() < 2_000, "{longest:?}");
}
