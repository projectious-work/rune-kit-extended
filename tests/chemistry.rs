//! Formulas, structures and schemes as components (`chemical-notation@v1`), without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(
    feature = "chemistry",
    feature = "export",
    feature = "theme-projectious"
))]

use rune_kit_extended::model::chemistry::{ArrowKind, Equation, Scheme, Structure};
use rune_kit_extended::model::export::SheetCell;
use rune_kit_extended::model::time::Zone;
use rune_kit_extended::rune::{Cx, El, Env, Runtime, clipboard, col};
use rune_kit_extended::rune_kit::{Kit, KitEnv};
use rune_kit_extended::view::chemistry::{
    ChemicalNotation, ChemistryEvent, ChemistryState, ChemistryView,
};
use rune_kit_extended::view::export::Exportable;
use rune_kit_extended::view::messages::german;
use rune_kit_extended::view::theme_projectious::{AppearanceChoice, kit as projectious};
use rune_kit_extended::view::tokens::ChemistryTokens;

#[path = "support/window.rs"]
mod window;
use window::{click, names, nodes, rect, settle, tab_to};

const CAFFEINE: &str = "CN1C=NC2=C1C(=O)N(C(=O)N2C)C";

struct App {
    kit: Kit,
    state: ChemistryState,
    events: Vec<ChemistryEvent>,
    width: f32,
    tools: bool,
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let water = Equation::parse("2 H2O").unwrap();
    let view = ChemistryView::new(|a: &App| &a.state, |a: &mut App| &mut a.state)
        .toolbar(app.tools)
        .on_event(|a: &mut App, event, _| a.events.push(event))
        .build(app, &app.kit);
    let water = ChemicalNotation::new(water).build(&app.kit).key("water");
    // The window makes its own content as wide as itself.
    let place = col().w(app.width).child(view).child(water);
    col().items_start().child(place)
}

fn open(state: ChemistryState, width: f32, kit: Kit) -> Runtime<App> {
    let app = App {
        kit,
        state,
        events: Vec::new(),
        width,
        tools: true,
    };
    let mut rt = Runtime::new(app, view, (900.0, 700.0), Env::new(false, 1.0));
    settle(&mut rt);
    settle(&mut rt);
    rt
}

fn neutral() -> Kit {
    Kit::neutral(false)
}

fn caffeine() -> ChemistryState {
    let made = Structure::from_smiles(CAFFEINE).unwrap();
    ChemistryState::new("c", "Caffeine", made)
}

#[test]
fn chn050_a_drawing_is_one_picture_that_says_its_formula() {
    let mut rt = open(caffeine(), 600.0, neutral());
    let pictures = names(&mut rt, "image");
    assert_eq!(
        pictures,
        ["Caffeine: C₈H₁₀N₄O₂", "2\u{2009}H₂O"].map(|t| t.replace('\u{2009}', " "))
    );
    // The letters of the drawing are no texts of their own.
    let all = nodes(&mut rt);
    let words: Vec<_> = all.iter().filter_map(|n| n["name"].as_str()).collect();
    assert!(!words.contains(&"N"), "{words:?}");
}

#[test]
fn chn051_the_buttons_copy_and_write_all_carbon_atoms() {
    let mut rt = open(caffeine(), 600.0, neutral());
    let memory = clipboard::memory();
    rt.use_clipboard(&memory);
    tab_to(&mut rt, "c/toolbar/carbons");
    click(&mut rt, "c/toolbar/carbons");
    assert!(rt.state.state.shows_carbons());
    click(&mut rt, "c/toolbar/copy");
    let copied = memory.text().map(|t| t.to_string());
    assert_eq!(copied.as_deref(), Some("C₈H₁₀N₄O₂"));
    assert_eq!(
        rt.state.events,
        [ChemistryEvent::CarbonsToggled(true), ChemistryEvent::Copied]
    );
    rt.state.tools = false;
    settle(&mut rt);
    assert!(rt.find("c/toolbar").is_none());
}

#[test]
fn chn052_a_narrow_place_breaks_shrinks_and_then_scrolls() {
    let scheme = Scheme::new()
        .named(
            Structure::from_smiles("OC(=O)c1ccccc1O").unwrap(),
            "Salicylic acid",
        )
        .arrow(ArrowKind::Forward, None, None)
        .named(
            Structure::from_smiles("COC(=O)c1ccccc1O").unwrap(),
            "Methyl salicylate",
        );
    let state = ChemistryState::new("c", "Methyl salicylate", scheme);
    let high = |width| {
        let rt = open(state.clone(), width, neutral());
        let [_, _, wide, high] = rect(&rt, "c/stage");
        assert!(wide <= width + 0.5);
        high
    };
    assert!(high(300.0) > 1.6 * high(800.0));
    let role = |width| {
        let mut rt = open(caffeine(), width, neutral());
        let stage = rect(&rt, "c/stage");
        assert!(stage[2] <= width + 0.5);
        nodes(&mut rt)
            .iter()
            .any(|n| n["name"] == "Caffeine" && n["role"] != "label")
    };
    assert!(!role(300.0), "it fits");
    assert!(role(60.0), "it scrolls");
}

#[test]
fn chn053_places_that_are_not_shown_are_said() {
    let ring = Structure::from_smiles("C1CCC/C=C/CC1").unwrap();
    let state = ChemistryState::new("c", "Cyclooctene", ring);
    let rt = open(state, 600.0, neutral());
    let note = rt.element_details("c/unshown").unwrap();
    assert!(note.displayed_text().unwrap().contains("not shown at 1"));
    assert!(
        open(caffeine(), 600.0, neutral())
            .find("c/unshown")
            .is_none()
    );
}

#[test]
fn chn054_the_texts_follow_the_kit() {
    let mut rt = open(caffeine(), 600.0, german(neutral()));
    let buttons = names(&mut rt, "button");
    assert_eq!(
        buttons,
        ["Alle Kohlenstoffatome zeigen", "Als Text kopieren"]
    );
}

#[test]
fn chn055_a_file_holds_atoms_and_bonds_or_the_formula() {
    let kit = neutral();
    let zone = Zone::utc();
    let sheet = caffeine().export_sheet(&zone, &kit).unwrap();
    assert_eq!(caffeine().export_name(&kit), "Caffeine");
    assert_eq!(sheet.rows.len(), 14 + 15);
    assert_eq!(sheet.rows[1][2], SheetCell::Text("N".into()));
    assert_eq!(sheet.rows[14][5], SheetCell::Integer(1));
    let water = ChemistryState::new("w", "", Equation::parse("H2O").unwrap());
    let sheet = water.export_sheet(&zone, &kit).unwrap();
    assert_eq!(sheet.rows, [[SheetCell::Text("H₂O".into())]]);
    assert_eq!(water.export_name(&kit), "H₂O");
}

/// The contrast of WCAG 2.2; `Color` is linear light.
#[test]
fn chn056_every_letter_can_be_read() {
    for dark in [false, true] {
        let shade = if dark {
            AppearanceChoice::NavyDark
        } else {
            AppearanceChoice::Light
        };
        for kit in [Kit::neutral(dark), projectious(shade, &KitEnv::new(dark))] {
            let tokens = kit.ext::<ChemistryTokens>().into_owned();
            let below = kit.c.bg_base.luminance() + 0.05;
            for color in [
                tokens.ink,
                tokens.oxygen,
                tokens.nitrogen,
                tokens.sulfur,
                tokens.phosphorus,
                tokens.halogen,
            ] {
                let light = color.luminance() + 0.05;
                let ratio = light.max(below) / light.min(below);
                assert!(ratio >= 4.5, "{color:?} has {ratio}");
            }
        }
    }
}

/// Groups below groups are refused before they use up the stack of a browser, also where an escaped
/// bracket seems to close them.
#[test]
fn chn041_deep_groups_stay_within_a_small_stack() {
    let deep = format!("H^{}a{}", r"{\}".repeat(900), "}".repeat(900));
    let small = std::thread::Builder::new().stack_size(1024 * 1024);
    let read = small.spawn(move || {
        let label = Structure::from_chemfig(&deep);
        (Equation::parse(&deep).unwrap_err().code(), label.is_err())
    });
    assert_eq!(read.unwrap().join().unwrap(), ("limit_exceeded", true));
}
