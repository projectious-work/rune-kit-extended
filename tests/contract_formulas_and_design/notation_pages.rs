//! `notation-source@v1`: the pages of the gallery, each with its text beside the drawing.

use rune_kit_extended::model::algorithm::Algorithm;
use rune_kit_extended::model::bibliography::{Bibliography, BibliographyLimits};
use rune_kit_extended::model::biology::{
    Alignment, Membrane, Pedigree, Person, Phylogeny, Sex, Union,
};
use rune_kit_extended::model::chess::{ChessGame, ChessLimits};
use rune_kit_extended::model::drawing::TimingDiagram;
use rune_kit_extended::model::viewers::{JsonDocument, JsonLimits};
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
    let spoken = |rt: &Runtime<Gallery>| -> Vec<String> {
        let all = rt.elements().into_iter();
        all.filter_map(|e| e.text).collect()
    };
    let before = spoken(&rt);
    let _ = rt.take_announcements();
    assert!(!play(&mut rt, &editor, ["e7", "e5"]));
    assert_eq!(text(&mut rt, &editor), "1. e4 zz");
    let announced = !rt.take_announcements().is_empty();
    assert!(
        announced || spoken(&rt) != before,
        "the page does not say that the move is taken back"
    );
}

/// A notation on a page: how its text is known, another right text that names "Zebra", and a wrong one.
struct Sample {
    page: &'static str,
    reads: fn(&str) -> bool,
    right: String,
    wrong: &'static str,
}

fn plain(page: &'static str, reads: fn(&str) -> bool, right: &str, wrong: &'static str) -> Sample {
    let right = right.to_owned();
    Sample {
        page,
        reads,
        right,
        wrong,
    }
}

fn samples() -> Vec<Sample> {
    let persons = vec![
        Person::new("a", Sex::Male).named("Zebra"),
        Person::new("b", Sex::Female).named("Yak"),
        Person::new("c", Sex::Female).named("Xerus"),
    ];
    let family = Pedigree::new(
        persons,
        vec![Union::new("a", "b").children(["c"])],
        Vec::new(),
    );
    vec![
        plain(
            "timing",
            |t| TimingDiagram::from_wavejson(t).is_ok(),
            r#"{ "signal": [ { "name": "Zebra", "wave": "01" } ] }"#,
            "{",
        ),
        plain(
            "phylogeny",
            |t| Phylogeny::parse(t).is_ok(),
            "((Zebra:1,Yak:2):1,Xerus:3);",
            "((A",
        ),
        plain(
            "alignment",
            |t| Alignment::parse(t).is_ok(),
            ">Zebra\nMKV-LA\n>Yak\nMKVILA",
            ">one\nMKV\n>two\nMKVILA",
        ),
        plain(
            "pedigree",
            |t| Pedigree::read(t).is_ok(),
            family.unwrap().write().trim_end(),
            "",
        ),
        plain(
            "json-tree",
            |t| JsonDocument::parse(t, &JsonLimits::default()).is_ok(),
            r#"{ "Zebra": 1, "Yak": 2 }"#,
            "{",
        ),
        plain(
            "algorithms",
            |t| Algorithm::parse(t).is_ok(),
            r"\begin{algorithmic} \State Zebra \end{algorithmic}",
            r"\begin{algorithmic} \If{b \end{algorithmic}",
        ),
        plain("documents", |_| true, "# Zebra", ""),
        plain("references", |_| true, "# Zebra", ""),
    ]
}

/// Whether "Zebra" is said or shown by a part of the page that is not the editor.
fn drawn(rt: &Runtime<Gallery>, editor: &str) -> bool {
    let all = rt.elements();
    let field = all
        .iter()
        .find(|e| e.key.as_deref() == Some(&format!("{editor}/text")));
    let [left, top, width, height] = field.expect("the field").rect;
    let within = format!("{editor}/");
    all.iter().any(|e| {
        let (x, y) = (e.rect[0] + e.rect[2] / 2.0, e.rect[1] + e.rect[3] / 2.0);
        let inside = x >= left && x <= left + width && y >= top && y <= top + height;
        let words = [&e.text, &e.accessible_name, &e.description];
        let named = words.into_iter().flatten().any(|t| t.contains("Zebra"));
        named && !inside && !e.path.contains(&within)
    })
}

/// `NTS-010`, `NTS-011`, NJ1.1, NJ1.2: the drawing follows its text, and with a mistake the last one stays.
#[test]
fn nts010_the_drawing_follows_the_text() {
    for sample in samples() {
        let id = sample.page;
        let mut rt = open(id);
        let all = editors(&rt);
        let editor = all
            .into_iter()
            .find(|e| (sample.reads)(&text(&mut rt, e)))
            .unwrap_or_else(|| panic!("no such text on {id}"));
        assert!(!drawn(&rt, &editor), "{id} begins with another drawing");
        write(&mut rt, &editor, &sample.right);
        assert_eq!(text(&mut rt, &editor), sample.right, "{id}");
        assert!(drawn(&rt, &editor), "{id}: the drawing does not follow");
        if !sample.wrong.is_empty() {
            write(&mut rt, &editor, sample.wrong);
            assert!(drawn(&rt, &editor), "{id}: the last drawing is gone");
        }
        click(&mut rt, &format!("{editor}/reset"));
        assert!(!drawn(&rt, &editor), "{id}: the first drawing is not back");
    }
}

/// `NTS-010`: the list of works follows the file of the works.
#[test]
fn nts010_the_works_follow_their_file() {
    let limits = BibliographyLimits::default();
    let mut rt = open("bibliography");
    let mut found = None;
    for editor in editors(&rt) {
        let file = text(&mut rt, &editor);
        let read = Bibliography::read(&file, &limits);
        if let Some(works) = read.ok().filter(|r| !r.bibliography.entries().is_empty()) {
            found = Some((editor, file, works.bibliography));
            break;
        }
    }
    let (editor, file, works) = found.expect("a file of works");
    let titles = works.entries().iter().filter_map(|e| e.field("title"));
    let changed = titles.fold(file.clone(), |t, title| t.replace(title, "Zebra"));
    assert_ne!(changed, file, "no title stands in the file as it is read");
    assert!(!drawn(&rt, &editor));
    write(&mut rt, &editor, &changed);
    assert!(drawn(&rt, &editor), "the list does not follow");
}

/// `NTS-021`: a protein is read from one text, as the page shows it.
#[test]
fn nts021_a_protein_is_read_from_one_text() {
    let mut rt = open("membrane");
    let read = editors(&rt)
        .iter()
        .any(|e| Membrane::read(&text(&mut rt, e)).is_ok());
    assert!(read, "no text of the page is a protein");
}
