//! Headless tests of the pages of the gallery whose drawings are made from the text beside them
//! (`diagram-texts@v1`). They write their pictures to `target/gallery/diagram-texts/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(all(feature = "charts-core", feature = "planning", feature = "drawings"))]

#[path = "../examples/gallery/app.rs"]
mod app;
#[path = "support/window.rs"]
mod window;

use std::collections::BTreeSet;

use app::{Appearance, Gallery, Page};
use rune::render::cpu_boot::attach_text;
use rune::{Env, Key, Mods, Runtime};
use rune_kit_extended::model::base::{SourceHint, SourceOption};
use rune_kit_extended::model::drawing::{
    Chain, CommutativeDiagram, EntityDiagram, Mindmap, PetriNet, Proof,
};
use rune_kit_extended::view::messages::DrawingMessages;
use window::{click, has, node, press_with, rect, save, settle, type_text};

const WIDE: (f32, f32) = (1_300.0, 860.0);
const PHONE: (f32, f32) = (360.0, 780.0);
const DIR: &str = "diagram-texts";

fn open(page: &str, dark: bool, size: (f32, f32)) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    if dark {
        gallery.set_appearance(Appearance::Dark);
    }
    gallery.set_page(Page::from_id(page).unwrap());
    let mut rt = Runtime::new(gallery, app::view, size, Env::new(dark, 2.0));
    rt.set_srgb_blend(true);
    attach_text(&mut rt.text.atlas);
    settle(&mut rt);
    settle(&mut rt);
    rt
}

fn shown(rt: &Runtime<Gallery>, key: &str) -> String {
    let details = rt.element_details(key).unwrap();
    details.displayed_text().unwrap_or_default().to_owned()
}

fn text(rt: &mut Runtime<Gallery>, name: &str) -> String {
    let field = node(rt, "multiline-text-input", name);
    field["value"].as_str().unwrap().to_owned()
}

/// Writes at the end of the text of a page.
fn write(rt: &mut Runtime<Gallery>, page: &str, words: &str) {
    click(rt, &format!("{page}/text/text"));
    let ctrl = Mods {
        ctrl: true,
        ..Mods::default()
    };
    press_with(rt, Key::End, ctrl);
    type_text(rt, words);
}

fn status(rt: &Runtime<Gallery>, page: &str) -> String {
    shown(rt, &format!("{page}/text/status"))
}

#[test]
fn every_drawing_of_the_pages_has_a_text() {
    for (page, key, count) in [
        ("state-machines", "machines", 4),
        ("mind-maps", "mind-maps", 2),
        ("entities", "entities", 6),
        ("proofs", "proofs", 8),
    ] {
        let mut rt = open(page, false, WIDE);
        for sample in 0..count {
            click(&mut rt, &format!("{key}/pick/{sample}"));
            let words = status(&rt, key);
            assert_eq!(words, "Drawn as written", "{page} {sample}");
            // What is wrong is said, and the way back leads to the example.
            write(&mut rt, key, "\"");
            click(&mut rt, &format!("{key}/text/reset"));
            assert_eq!(status(&rt, key), "Drawn as written", "{page} {sample}");
            save(&mut rt, WIDE, DIR, &format!("{key}-{sample}"));
        }
    }
}

#[test]
fn a_net_fires_the_transition_that_was_written() {
    let mut rt = open("state-machines", false, WIDE);
    click(&mut rt, "machines/pick/3");
    write(
        &mut rt,
        "machines",
        "transition leak at 2, 1.5\nwater -> leak\n",
    );
    assert_eq!(status(&rt, "machines"), "Drawn as written");
    click(&mut rt, "machines/do/fire/burn");
    click(&mut rt, "machines/do/fire/leak");
    assert_eq!(shown(&rt, "machines/said"), "Fired: leak");
    let summary = shown(&rt, "net-burning/summary");
    assert!(summary.contains("transitions: 2, tokens: 7"), "{summary}");
    write(&mut rt, "machines", "water ->");
    assert!(status(&rt, "machines").starts_with("Line 11"));
    save(&mut rt, WIDE, DIR, "net-mistake");
    click(&mut rt, "machines/do/again");
}

#[test]
fn a_branch_grows_where_the_spaces_say() {
    let mut rt = open("mind-maps", false, WIDE);
    write(&mut rt, "mind-maps", "");
    // The first option goes on beside the last concept.
    click(&mut rt, "mind-maps/text/next/0");
    type_text(&mut rt, "Oil the tools");
    assert_eq!(status(&rt, "mind-maps"), "Drawn as written");
    assert!(text(&mut rt, "Concepts").ends_with("\n    Oil the tools"));
    rect(&rt, "mind-maps/part/Oil the tools");
    save(&mut rt, WIDE, DIR, "mind-map-grown");
}

#[test]
fn the_buttons_of_a_process_change_its_text() {
    let mut rt = open("entities", false, WIDE);
    click(&mut rt, "entities/do/turn");
    assert!(text(&mut rt, "Entities and relations").starts_with("direction TB\n"));
    write(&mut rt, "entities", "invoice ||..o{ payment : settles");
    assert_eq!(status(&rt, "entities"), "Drawn as written");
    let summary = shown(&rt, "entities-tables/summary");
    assert_eq!(summary, "Entities: 6, relations: 6");
    save(&mut rt, WIDE, DIR, "tables-more");
    click(&mut rt, "entities/pick/3");
    click(&mut rt, "entities/do/next");
    let now = text(&mut rt, "Steps");
    assert!(
        now.contains("contract \"Contract\" signal done\ndelivery \"Delivery\" signal current\n"),
        "{now}"
    );
    click(&mut rt, "entities/do/again");
    let now = text(&mut rt, "Steps");
    assert!(
        now.contains("request \"Request\" signal current\noffer \"Offer\" signal ahead\n"),
        "{now}"
    );
    // Each button was one step.
    click(&mut rt, "entities/text/undo");
    click(&mut rt, "entities/text/undo");
    assert!(text(&mut rt, "Steps").contains("contract \"Contract\" signal current\n"));
    // A note and a name are no stages, and a word can stand behind a state.
    let more = "pay \"All done now\" ahead detail \"later\"\n# the rest is done";
    write(&mut rt, "entities", more);
    click(&mut rt, "entities/do/again");
    assert!(text(&mut rt, "Steps").ends_with(more));
}

#[test]
fn a_way_stays_while_its_arrows_are_there() {
    let mut rt = open("proofs", false, WIDE);
    click(&mut rt, "proofs/do/upper");
    write(&mut rt, "proofs", "k: Z -> T \"$k$\"");
    assert_eq!(status(&rt, "proofs"), "Drawn as written");
    let summary = shown(&rt, "proof-pullback/summary");
    assert!(
        summary.contains("arrows: 8") && summary.contains("shown way"),
        "{summary}"
    );
    save(&mut rt, WIDE, DIR, "pullback-more");
    click(&mut rt, "proofs/pick/5");
    write(&mut rt, "proofs", "next \"$C$\" from en");
    assert!(has(&mut rt, "Suggestions"));
    save(&mut rt, WIDE, DIR, "proof-list");
}

#[test]
fn the_pages_fit_a_dark_window_and_a_phone() {
    for (page, key, sample) in [
        ("state-machines", "machines", 2),
        ("mind-maps", "mind-maps", 0),
        ("entities", "entities", 2),
        ("proofs", "proofs", 0),
    ] {
        let mut rt = open(page, true, WIDE);
        click(&mut rt, &format!("{key}/pick/{sample}"));
        save(&mut rt, WIDE, DIR, &format!("{key}-dark"));
        let mut rt = open(page, false, PHONE);
        // The first press may only move the choice, where it is too long for the window.
        for _ in 0..2 {
            click(&mut rt, &format!("{key}/pick/{sample}"));
        }
        save(&mut rt, PHONE, DIR, &format!("{key}-phone"));
        click(&mut rt, "phone/aside");
        save(&mut rt, PHONE, DIR, &format!("{key}-phone-text"));
    }
}

type Say<'s> = &'s dyn Fn(&str) -> String;

/// Goes through the help, the options at each place of a text, and the mistakes of a text that breaks off,
/// that lacks a word or that has one twice.
fn say_all(
    text: &str,
    say: Say<'_>,
    hints: fn(Say<'_>) -> Vec<SourceHint>,
    suggest: fn(&str, usize, Say<'_>) -> Vec<SourceOption>,
    mistake: impl Fn(&str),
) {
    assert!(!hints(say).is_empty());
    for caret in (0..=text.len()).filter(|at| text.is_char_boundary(*at)) {
        mistake(&text[..caret]);
        for option in suggest(text, caret, say) {
            let mut next = text.to_owned();
            next.replace_range(option.replace, &option.insert);
            mistake(&next);
        }
    }
    let mut at = 0;
    for word in text.split_inclusive([' ', '\n']) {
        let (before, behind) = (&text[..at], &text[at + word.len()..]);
        mistake(&format!("{before}{behind}"));
        mistake(&format!("{before}{word}{word}{behind}"));
        at += word.len();
    }
}

/// Each option, line of the help and mistake of a notation has a German text (`DGT-012`).
#[test]
fn every_word_of_the_aid_has_a_german_text() {
    let german = DrawingMessages::german();
    let known: BTreeSet<&str> = german.texts().map(|(english, _)| english).collect();
    let say = |english: &str| {
        assert!(known.contains(english), "no German text: {english}");
        english.to_owned()
    };
    macro_rules! say_all {
        ($kind:ident, $text:expr) => {
            say_all($text, &say, $kind::hints, $kind::suggest, |text| {
                if let Err(error) = $kind::parse(text) {
                    say(error.words);
                }
            });
        };
    }
    say_all!(
        PetriNet,
        r#"place full "Full" tokens 3 at 0, 0
place empty room 3 at 2, 0.5
transition pour "Pour it" at 1, 0 # over

full -> pour: 2
pour -> empty
empty -> pour blocks
"#
    );
    say_all!(
        Mindmap,
        r#"Garden
  Spring
    - Roses {.quiet detail="in \"March\""}
	* Straw\-berries
# note
  Autumn {#fall}
    Roses
"#
    );
    say_all!(
        EntityDiagram,
        r#"erDiagram
direction TB
notation chen
customer["Our customers"] {
  uuid id PK
  text phone many
  age derived
}
weak line{
  uuid order PK, FK
}
customer||..o{order : places
order ||--|{ line : contains {
  int quantity
}
staff "boss" |o..o{ "team" staff : leads %% note
order }o..|| staff, o{ "by" parcel : p1["places"]
staff }|..o| order : places
"#
    );
    say_all!(
        Chain,
        r#"course down
start "Order" round
stock "In stock?" diamond # ask
pack via yes detail "Ware\"house" current

branch stock -> pack
buy "Buy" via "no" series 2 ahead
branch start opposite
mail hexagon
"#
    );
    say_all!(
        Proof,
        r#"a "$[A \land B]^1$"
b "$B$" from a by "$\land E_2$" # and
c by Ax
d "D" from b, c double
"#
    );
    say_all!(
        CommutativeDiagram,
        r#"A "$A$" at 0, 0
B pullback at 2, 0.5
C

f: A -> B "$\bar f$" epi dashed bend -30 left # up
A -> B "g" inclusion
A -> B
C -> C equal
f => "A -> B 2" "$\alpha$" on
"#
    );
}
