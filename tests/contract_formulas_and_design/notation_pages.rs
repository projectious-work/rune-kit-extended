//! `notation-source@v1`: the pages of the gallery, each with its text beside the drawing.

use rune_kit_extended::model::chess::{ChessGame, ChessLimits};
use rune_kit_extended::rune::{Env, Key, Runtime, clipboard};
use rune_kit_extended::view::messages::SourceMessages;

use crate::app::{Gallery, Page, view};
use crate::common::{press_at, select_all};
use crate::support::{click, press, settle, type_text};

/// The pages of the notations of the catalog: 15.
const PAGES: [&str; 15] = [
    "timing",
    "alignment",
    "membrane",
    "phylogeny",
    "pedigree",
    "diagrams",
    "chess",
    "bibliography",
    "chemistry",
    "chords",
    "formulas",
    "algorithms",
    "references",
    "json-tree",
    "documents",
];

/// A page in a window that is high enough for all of its examples.
fn open(id: &str) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    gallery.set_page(Page::from_id(id).unwrap_or_else(|| panic!("no page {id}")));
    let mut rt = Runtime::new(gallery, view, (1400.0, 5000.0), Env::new(false, 1.0));
    rt.frame(0.0);
    settle(&mut rt);
    rt
}

/// The keys of the source editors: `<key>/text` with `<key>/copy` beside it (`edit-beside@v1`).
fn editors(rt: &Runtime<Gallery>) -> Vec<String> {
    let all: Vec<String> = rt.elements().into_iter().filter_map(|e| e.key).collect();
    let bases = all.iter().filter_map(|k| k.strip_suffix("/text"));
    bases
        .filter(|b| all.contains(&format!("{b}/copy")))
        .map(str::to_owned)
        .collect()
}

/// The text of an editor, as its button copies it.
fn text(rt: &mut Runtime<Gallery>, editor: &str) -> String {
    let memory = clipboard::memory();
    rt.use_clipboard(&memory);
    click(rt, &format!("{editor}/copy"));
    let content = memory.content();
    content.map_or_else(String::new, |c| c.text().to_owned())
}

/// Writes another text in place of the whole one.
fn write(rt: &mut Runtime<Gallery>, editor: &str, words: &str) {
    click(rt, &format!("{editor}/text"));
    select_all(rt);
    type_text(rt, words);
    // Closes a list of options that may cover the buttons.
    press(rt, Key::Escape);
}

fn says(rt: &Runtime<Gallery>, words: &str) -> bool {
    let all = rt.elements().into_iter();
    let mut texts = all.flat_map(|e| [e.text, e.accessible_name]).flatten();
    texts.any(|t| t.contains(words))
}

fn check_page(id: &str) {
    let mut rt = open(id);
    let editors = editors(&rt);
    assert!(!editors.is_empty(), "{id} has no text");
    // `NTS-013`: the help of one example is open.
    let keys: Vec<String> = rt.elements().into_iter().filter_map(|e| e.key).collect();
    let helps = |e: &String| keys.iter().any(|k| k.starts_with(&format!("{e}/help/")));
    assert!(editors.iter().any(helps), "no help is open on {id}");

    let editor = &editors[0];
    let first = text(&mut rt, editor);
    assert!(!first.trim().is_empty(), "{id}");
    write(&mut rt, editor, "x");
    assert_eq!(text(&mut rt, editor), "x", "{id}");
    click(&mut rt, &format!("{editor}/reset"));
    assert_eq!(text(&mut rt, editor), first, "{id}");
}

/// `NTS-010`, `NTS-013`, NJ1.1, NJ1.3: a text on each page can be changed, and one press brings the first one back.
#[test]
fn nts010_texts_of_the_first_pages() {
    PAGES[..5].iter().for_each(|id| check_page(id));
}

/// `NTS-010`, `NTS-013`: the next five pages.
#[test]
fn nts010_texts_of_the_next_pages() {
    PAGES[5..10].iter().for_each(|id| check_page(id));
}

/// `NTS-010`, `NTS-013`: the last five pages.
#[test]
fn nts010_texts_of_the_last_pages() {
    PAGES[10..].iter().for_each(|id| check_page(id));
}

/// `NTS-011`, NJ1.2: with a mistake the page says it and that the drawing is the one from before.
#[test]
fn nts011_a_mistake_is_said_and_the_drawing_stays() {
    for (id, wrong) in [
        ("json-tree", "{"),
        ("timing", "{"),
        ("phylogeny", "((A"),
        ("formulas", "\\frac{"),
        ("chess", "zz"),
        ("chemistry", "(("),
    ] {
        let mut rt = open(id);
        let editor = editors(&rt).remove(0);
        let kept = rt.state.kit().ext::<SourceMessages>().kept.clone();
        assert!(!says(&rt, &kept), "{id}: no mistake at first");
        write(&mut rt, &editor, wrong);
        assert!(says(&rt, &kept), "{id}");
        assert!(rt.find(&format!("{editor}/status")).is_some(), "{id}");
        click(&mut rt, &format!("{editor}/reset"));
        assert!(!says(&rt, &kept), "{id}");
    }
}

/// The cells of the boards that name this square.
fn squares(rt: &Runtime<Gallery>, name: &str) -> Vec<[f32; 4]> {
    let all = rt.elements().into_iter();
    let named = all.filter(|e| {
        let words = e.accessible_name.as_deref().unwrap_or("");
        let mut words = words.split(|c: char| !c.is_ascii_alphanumeric());
        // A single square, not a board that is drawn smaller than a cell.
        words.any(|w| w == name) && e.rect[2] < 120.0
    });
    named.map(|e| e.rect).collect()
}

/// Moves a piece on every board of the page, until the text has another content; says whether it has.
fn play(rt: &mut Runtime<Gallery>, editor: &str, [from, to]: [&str; 2]) -> bool {
    let before = text(rt, editor);
    let (starts, ends) = (squares(rt, from), squares(rt, to));
    assert!(!starts.is_empty(), "no board names its squares");
    for (start, end) in starts.into_iter().zip(ends) {
        press_at(rt, start);
        press_at(rt, end);
        if text(rt, editor) != before {
            return true;
        }
    }
    false
}

/// The editor of a game in PGN.
fn game(rt: &mut Runtime<Gallery>) -> String {
    let limits = ChessLimits::default();
    let mut all = editors(rt).into_iter();
    let found = all.find(|editor| {
        let read = ChessGame::parse(&text(rt, editor), &limits);
        read.is_ok_and(|games| games.iter().any(|g| g.main_line().len() > 2))
    });
    found.expect("a game on the page")
}

/// `NTS-012`, NJ2.2: a move on the board is in the text, as one step of undo, and further games stay.
#[test]
fn nts012_a_move_on_the_board_is_in_the_text() {
    let mut rt = open("chess");
    let editor = game(&mut rt);
    let written = "[White \"Ada\"]\n\n1. e4 *\n\n[White \"Bob\"]\n\n1. d4 d5 *";
    write(&mut rt, &editor, written);
    // The page may show the start of the game: then the board goes to the move at the caret.
    for _ in 0..9 {
        press(&mut rt, Key::Up);
    }
    let before = text(&mut rt, &editor);
    assert!(
        play(&mut rt, &editor, ["e7", "e5"]),
        "the text stays as it was"
    );
    let games = ChessGame::parse(&text(&mut rt, &editor), &ChessLimits::default()).unwrap();
    assert_eq!(games.len(), 2, "the further game stays");
    let line = |g: &ChessGame| -> Vec<String> {
        let all = g.main_line().into_iter().map(|at| g.san(at).to_owned());
        all.filter(|san| !san.is_empty()).collect()
    };
    assert_eq!(line(&games[0]), ["e4", "e5"]);
    assert_eq!(line(&games[1]), ["d4", "d5"]);
    click(&mut rt, &format!("{editor}/undo"));
    assert_eq!(text(&mut rt, &editor), before);
}

/// `NTS-012`: while the text has a mistake, a move is taken back and the text stays.
#[test]
fn nts012_no_move_while_the_text_has_a_mistake() {
    let mut rt = open("chess");
    let editor = game(&mut rt);
    write(&mut rt, &editor, "1. e4 *");
    write(&mut rt, &editor, "1. e4 zz");
    assert!(!play(&mut rt, &editor, ["e7", "e5"]));
    assert_eq!(text(&mut rt, &editor), "1. e4 zz");
}
