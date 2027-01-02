//! `gallery-application@v7`: changing what a page shows: by its text, by its table, and by moving its parts.

use rune_kit_extended::model::drawing::{Automaton, State};
use rune_kit_extended::rune::{ElementInfo, Key};
use rune_kit_extended::view::messages::SourceMessages;

use crate::catalog::{EDIT_TEXT, EDIT_VALUES};
use crate::common::{
    Window, alt, at, drag, element, get, inside, is_seen, is_there, middle, page_words, push, told,
    value_of, words_in, write,
};
use crate::support::press;
use crate::tables::edit;

/// The keys of the text editors of the open page, without `/text` (`edit-beside@v1`: `<key>/text` and
/// `<key>/status`).
fn editors(rt: &Window) -> Vec<String> {
    let page = format!("page/{}", rt.state.page().id());
    let all = inside(rt, &page);
    let texts = all.iter().filter_map(|e| e.path.strip_suffix("/text"));
    let has = |key: &str| all.iter().any(|e| e.path == format!("{key}/status"));
    texts.filter(|key| has(key)).map(str::to_owned).collect()
}

/// The editor of the page, which is opened first if it stands behind a button or in an example.
fn editor(rt: &mut Window) -> Option<String> {
    if let Some(found) = editors(rt).first() {
        return Some(found.clone());
    }
    let page = format!("page/{}", rt.state.page().id());
    let words = ["text", "source", "edit", "write"];
    let doors: Vec<String> = inside(rt, &page)
        .iter()
        .filter(|e| e.focusable && matches!(e.role, "button" | "switch" | "radio" | "tab"))
        .filter(|e| {
            let name = e
                .accessible_name
                .as_deref()
                .or(e.text.as_deref())
                .unwrap_or_default()
                .to_lowercase();
            words.iter().any(|w| name.contains(w))
        })
        .map(|e| e.path.clone())
        .collect();
    for door in doors {
        if is_there(rt, &door) {
            push(rt, &door);
        }
        if let Some(found) = editors(rt).first() {
            return Some(found.clone());
        }
    }
    None
}

fn source(rt: &Window, key: &str) -> String {
    value_of(rt, &format!("{key}/text"))
}

/// The pages of the list whose text or table cannot be found.
fn without(pages: &[&'static str], find: fn(&mut Window) -> Option<String>) -> Vec<&'static str> {
    let missing = pages
        .iter()
        .copied()
        .filter(|page| find(&mut at(&format!("#{page}"))).is_none());
    missing.collect()
}

fn written(rt: &mut Window) -> Option<String> {
    editor(rt).filter(|key| !source(rt, key).trim().is_empty())
}

/// `GAL-190`: each page of `editing.text` has the text of its drawing beside it, pages 1 to 9.
#[test]
fn gal190_each_page_has_its_text_1() {
    assert_eq!(without(&EDIT_TEXT[..9], written), [""; 0]);
}

/// `GAL-190`: the same, pages 10 to 17.
#[test]
fn gal190_each_page_has_its_text_2() {
    assert_eq!(without(&EDIT_TEXT[9..17], written), [""; 0]);
}

/// `GAL-190`: the same, the rest of the 25 pages.
#[test]
fn gal190_each_page_has_its_text_3() {
    assert_eq!(EDIT_TEXT.len(), 25);
    assert_eq!(without(&EDIT_TEXT[17..], written), [""; 0]);
}

/// A whole text for each notation with the one part "Zebra", and one that cannot be read. The notations are
/// those of `diagram-texts@v1`, `figure-texts@v1`, `syntax-diagrams@v1` and WaveJSON.
fn zebras() -> Vec<(&'static str, String, &'static str)> {
    let state = State::new("zebra", "Zebra").start().at(0.0, 0.0);
    let automaton = Automaton::new(vec![state], &[]).unwrap().write();
    vec![
        ("state-machines", automaton, ") ( ]"),
        (
            "syntax-diagrams",
            "Zebra = \"a\" | \"b\" ;".to_owned(),
            "Zebra = ( \"a\"",
        ),
        ("mind-maps", "Zebra\n  Lion".to_owned(), "Zebra\n  Lion {#"),
        ("entities", "Zebra\nLion".to_owned(), ") ( ]"),
        (
            "circuits",
            "zebra resistor 0, 0 -> 4, 0 \"Zebra\"".to_owned(),
            ") ( ]",
        ),
        (
            "geometry",
            "zebra at 1, 1 \"Zebra\" dot".to_owned(),
            ") ( ]",
        ),
        ("proofs", "zebra \"Zebra\"".to_owned(), ") ( ]"),
        (
            "feynman",
            "zebra vertex \"Zebra\" at 1, 1".to_owned(),
            ") ( ]",
        ),
        (
            "quantum-circuits",
            "zebra qubit \"Zebra\"".to_owned(),
            ") ( ]",
        ),
        (
            "timing",
            "{ \"signal\": [{ \"name\": \"Zebra\", \"wave\": \"01.0\" }] }".to_owned(),
            "{ \"signal\": [",
        ),
    ]
}

/// `GAL-190`, J8.1: a valid text changes the drawing at once; while a text is not valid, the last drawing
/// stays and the page names the mistake and its line.
#[test]
fn gal190_a_drawing_follows_its_text_1() {
    follow(&zebras()[..5]);
}

/// `GAL-190`, J8.1: the same for the other notations.
#[test]
fn gal190_a_drawing_follows_its_text_2() {
    follow(&zebras()[5..]);
}

fn follow(cases: &[(&str, String, &str)]) {
    for (page, valid, broken) in cases {
        let mut rt = at(&format!("#{page}"));
        let key = editor(&mut rt).unwrap_or_else(|| panic!("{page} has no text"));
        let first = told(&rt, &key);
        assert!(!first.contains("Zebra"), "{page}");
        write(&mut rt, &format!("{key}/text"), valid);
        let drawn = told(&rt, &key);
        assert!(
            drawn.contains("Zebra"),
            "{page} does not draw: {valid}\n{drawn}"
        );
        let fine = words_in(&rt, &format!("{key}/status"));
        assert!(
            fine.contains(&SourceMessages::default().fine),
            "{page}: {fine}"
        );

        write(&mut rt, &format!("{key}/text"), broken);
        let status = words_in(&rt, &format!("{key}/status"));
        assert_ne!(status, fine, "{page}: no mistake is named in {broken}");
        // edit-beside, EDB-002: the line and the column.
        assert!(
            status.chars().filter(char::is_ascii_digit).count() >= 2,
            "{page}: no place in: {status}"
        );
        assert!(
            told(&rt, &key).contains("Zebra"),
            "{page}: the last drawing is gone"
        );

        push(&mut rt, &format!("{key}/reset"));
        let back = told(&rt, &key);
        assert!(
            !back.contains("Zebra"),
            "{page}: the first text does not come back"
        );
    }
}

/// `GAL-190`, `GAL-115`: on "Chemistry" the field of `notation-own` is drawn after each change, and a fault
/// is named while the last drawing stays.
#[test]
fn gal115_the_own_molecule_is_drawn() {
    let mut rt = at("#chemistry/notation-own");
    let field = if is_there(&rt, "chemistry/own") {
        "chemistry/own"
    } else {
        "example/notation-own"
    };
    let choice = crate::common::named(&rt, "SMILES").map(|e| e.path);
    if let Some(smiles) = choice {
        push(&mut rt, &smiles);
    }
    // C1CCCCC1 is cyclohexane, C6H12; CCO is ethanol, C2H6O.
    write(&mut rt, field, "CCO");
    let ethanol = drawing(&rt);
    write(&mut rt, field, "C1CCCCC1");
    let ring = drawing(&rt);
    assert_ne!(ethanol, ring, "the drawing does not follow");
    let fine = page_words(&rt);
    write(&mut rt, field, "C1CC(");
    assert_eq!(drawing(&rt), ring, "the last drawing is gone");
    assert_ne!(page_words(&rt), fine, "no fault is named");
}

/// What a screen reader gets of the pictures of the page.
fn drawing(rt: &Window) -> String {
    let all = inside(rt, &format!("page/{}", rt.state.page().id()));
    let pictures = all
        .iter()
        .filter(|e| matches!(e.role, "img" | "image" | "figure"));
    pictures
        .map(|e| format!("{:?} {:?}", e.accessible_name, e.description))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The part of a drawing with this identity (`drawings@v1`: `<key>/part/<id>`).
fn part(rt: &Window, id: &str) -> ElementInfo {
    let tail = format!("/part/{id}");
    let all = rt
        .elements()
        .into_iter()
        .find(|e| !e.exiting && e.path.ends_with(&tail));
    all.unwrap_or_else(|| panic!("no part {id}"))
}

/// `GAL-192`, J8.3: a part is moved by the pointer and by Alt with an arrow key; its text has the new place,
/// and one undo brings both back.
#[test]
fn gal192_a_part_moves_with_its_text() {
    let cases = [
        (
            "circuits",
            "zebra resistor 4, 4 -> 8, 4 \"Zebra\"\nlion resistor 4, 8 -> 8, 8 \"Lion\"",
            "5, 4 -> 9, 4",
        ),
        (
            "feynman",
            "zebra vertex \"Zebra\" at 1, 1\nlion vertex \"Lion\" at 3, 2\nzebra -> lion",
            "",
        ),
    ];
    for (page, text, moved) in cases {
        let mut rt = at(&format!("#{page}"));
        let key = editor(&mut rt).expect("no text");
        write(&mut rt, &format!("{key}/text"), text);
        let written = source(&rt, &key);
        let place = part(&rt, "zebra");
        push(&mut rt, &place.path);
        alt(&mut rt, Key::Right);
        let after = source(&rt, &key);
        assert_ne!(after, written, "{page}: Alt with an arrow moves nothing");
        assert!(
            after.contains(moved),
            "{page}: not one step to the right: {after}"
        );
        assert!(after.contains("Zebra") && after.contains("Lion"));
        assert!(
            page_words(&rt).contains("Moved: "),
            "{page} does not say what moved"
        );
        push(&mut rt, &format!("{key}/undo"));
        assert_eq!(source(&rt, &key), written, "{page}: one undo is not enough");
        assert_eq!(
            part(&rt, "zebra").rect,
            place.rect,
            "{page}: the part is not back"
        );

        let from = middle(part(&rt, "zebra").rect);
        drag(&mut rt, from, (from.0 + 60.0, from.1));
        assert_ne!(source(&rt, &key), written, "{page}: a drag moves nothing");
        push(&mut rt, &format!("{key}/undo"));
        assert_eq!(
            source(&rt, &key),
            written,
            "{page}: a drag is more than one step"
        );
    }
}

/// `GAL-193`, `GAL-194`, J8.3: a part that cannot go to a place stays, and the page says so; the button to
/// reset brings back the first drawing.
#[test]
fn gal193_a_part_cannot_go_onto_another() {
    let mut rt = at("#circuits");
    let key = editor(&mut rt).expect("no text");
    let first = source(&rt, &key);
    let text = "zebra resistor 4, 4 -> 8, 4 \"Zebra\"\nlion resistor 4, 8 -> 8, 8 \"Lion\"";
    write(&mut rt, &format!("{key}/text"), text);
    let written = source(&rt, &key);
    let zebra = part(&rt, "zebra").path;
    push(&mut rt, &zebra);
    let (from, to) = (
        middle(part(&rt, "zebra").rect),
        middle(part(&rt, "lion").rect),
    );
    drag(&mut rt, from, to);
    assert!(
        page_words(&rt).contains("Cannot go there"),
        "{}",
        page_words(&rt)
    );
    assert_eq!(source(&rt, &key), written, "the text changed");
    push(&mut rt, &format!("{key}/reset"));
    assert_eq!(source(&rt, &key), first);
}

/// `GAL-194`: after something was deleted, the page has the button that brings back what stood there.
#[test]
fn gal194_a_changed_drawing_can_be_brought_back() {
    let pages = [
        ("diagrams/graph", "diagrams/graph/reset"),
        ("networks", "networks/reset"),
        ("tree-diagram", "tree/reset"),
        ("topology", "topology/reset"),
        ("network", "network/reset"),
    ];
    for (address, reset) in pages {
        let mut rt = at(&format!("#{address}"));
        assert!(
            element(&rt, reset).is_none_or(|e| e.disabled),
            "{address}: reset without a change"
        );
        let before = names(&rt);
        let mut nodes = rt.elements().into_iter().filter(|e| {
            let id = e
                .path
                .rsplit_once("/node/")
                .or_else(|| e.path.rsplit_once("/entry/"))
                .map(|p| p.1);
            !e.exiting && is_seen(e) && id.is_some_and(|id| !id.contains('/'))
        });
        let node = nodes
            .next_back()
            .unwrap_or_else(|| panic!("{address} shows no node"));
        push(&mut rt, &node.path);
        press(&mut rt, Key::Delete);
        assert_ne!(names(&rt), before, "{address}: nothing was deleted");
        push(&mut rt, reset);
        assert_eq!(names(&rt), before, "{address}: it is not as it was");
        assert!(
            element(&rt, reset).is_none_or(|e| e.disabled),
            "{address}: the button stays"
        );
    }
}

/// The names of all nodes of the page, in alphabetical order.
fn names(rt: &Window) -> Vec<String> {
    let all = rt.elements().into_iter().filter(|e| !e.exiting);
    let all = all.filter(|e| e.path.contains("/node/") || e.path.contains("/entry/"));
    let mut names: Vec<String> = all.filter_map(|e| e.accessible_name.or(e.text)).collect();
    names.sort();
    names.dedup();
    names
}

/// The key of a table of values (`edit-beside@v1`: `<key>/add-row`), opened by its button if need be.
fn table(rt: &mut Window) -> Option<String> {
    let find = |rt: &Window| {
        let all = rt.elements().into_iter().filter(|e| !e.exiting);
        all.filter_map(|e| e.path.strip_suffix("/add-row").map(str::to_owned))
            .next()
    };
    if find(rt).is_none() {
        let page = format!("page/{}", rt.state.page().id());
        let door = inside(rt, &page).into_iter().find(|e| {
            let own = e.key.as_deref().unwrap_or(&e.path);
            e.focusable && (own.ends_with("-values") || own.ends_with("/values"))
        });
        push(rt, &door?.path);
    }
    find(rt)
}

/// `GAL-191`: each page of `editing.values` has a table with the values beside a chart or map, pages 1
/// to 8.
#[test]
fn gal191_each_page_has_its_values_1() {
    assert_eq!(without(&EDIT_VALUES[..8], table), [""; 0]);
}

/// `GAL-191`: the same, the rest of the 17 pages.
#[test]
fn gal191_each_page_has_its_values_2() {
    assert_eq!(EDIT_VALUES.len(), 17);
    assert_eq!(without(&EDIT_VALUES[8..], table), [""; 0]);
}

/// `GAL-191`, J8.2: a number that is changed in the table changes the drawing at once, and undo brings both
/// back.
#[test]
fn gal191_a_changed_value_changes_the_drawing() {
    for address in ["maps/world", "charts/regions", "pies/garden"] {
        let mut rt = at(&format!("#{address}"));
        let key = table(&mut rt).unwrap_or_else(|| panic!("{address} has no table"));
        let before = told(&rt, &key);
        let grid = rt
            .elements()
            .into_iter()
            .filter(|e| e.path.contains(&key) && e.role == "gridcell" && is_seen(e));
        let number = |e: &ElementInfo| {
            let words = words_in(&rt, &e.path);
            words.trim().replace(',', "").parse::<f64>().ok()
        };
        let cells: Vec<(ElementInfo, f64)> =
            grid.filter_map(|e| number(&e).map(|n| (e, n))).collect();
        let largest = cells
            .iter()
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .expect("no number in the table");
        let wanted = format!("{}", (largest.1 / 2.0).round());
        edit(&mut rt, &largest.0, &wanted);
        assert_ne!(
            told(&rt, &key),
            before,
            "{address}: the drawing tells the old values"
        );
        push(&mut rt, &format!("{key}/undo"));
        assert_eq!(
            told(&rt, &key),
            before,
            "{address}: undo does not bring the drawing back"
        );
    }
}

/// `GAL-192`: a value of a chart moves with the arrow keys on its grip, and the table follows in one step.
#[test]
fn gal192_a_value_moves_with_keys_on_its_grip() {
    let mut rt = at("#charts/regions");
    let key = table(&mut rt).expect("no table");
    let words = |rt: &Window| words_in(rt, &format!("{key}/grid"));
    let before = words(&rt);
    // The grip appears with the value: the chart has the focus, and an arrow chooses a value.
    let chart = inside(&rt, "page/charts").into_iter().find(|e| {
        e.focusable
            && !e.path.contains(&key)
            && matches!(e.role, "figure" | "img" | "image" | "group" | "application")
    });
    push(&mut rt, &chart.expect("the chart takes no focus").path);
    press(&mut rt, Key::Right);
    let grip = rt
        .elements()
        .into_iter()
        .find(|e| !e.exiting && e.path.ends_with("/grip"));
    assert!(grip.is_some(), "no grip for the value");
    alt(&mut rt, Key::Up);
    let after = words(&rt);
    assert_ne!(after, before, "the value does not move");
    push(&mut rt, &format!("{key}/undo"));
    assert_eq!(words(&rt), before, "one undo is not enough");
}

/// `GAL-196`, J8.5: the five samples are drawn from their code, which can be changed, and what the page
/// leaves out is named.
#[test]
fn gal196_tikz_samples_are_drawn_from_their_code() {
    let mut rt = at("#tikz");
    let mut codes = Vec::new();
    for sample in ["Flowchart", "Automaton", "Curves", "Triangle", "Network"] {
        crate::common::choose(&mut rt, "Sample", sample);
        let key = editor(&mut rt).unwrap_or_else(|| panic!("{sample} has no code"));
        let code = source(&rt, &key);
        assert!(!codes.contains(&code), "{sample} has the code of another");
        codes.push(code);
    }
    let key = editor(&mut rt).expect("no code");
    let small = "\\begin{tikzpicture}\n\\node[draw] at (0,0) {Zebra};\n\\end{tikzpicture}";
    write(&mut rt, &format!("{key}/text"), small);
    assert!(told(&rt, &key).contains("Zebra"), "the code is not drawn");
    let field = format!("{key}/text");
    let before = told(&rt, &field);
    let more = small.replace("\\end", "\\zebrafoo;\n\\end");
    write(&mut rt, &field, &more);
    assert_ne!(told(&rt, &field), before, "what is left out is not named");
    assert!(told(&rt, &key).contains("Zebra"), "the rest is not drawn");
}

/// `GAL-190`: documents and JSON have their text beside them too; a broken JSON text names its mistake.
#[test]
fn gal190_json_follows_its_text() {
    let mut rt = at("#json-tree");
    let key = editor(&mut rt).expect("no text");
    write(&mut rt, &format!("{key}/text"), "{ \"zebra\": 1 }");
    assert!(told(&rt, &key).contains("zebra"));
    let fine = words_in(&rt, &format!("{key}/status"));
    write(&mut rt, &format!("{key}/text"), "{ \"zebra\": ");
    assert_ne!(words_in(&rt, &format!("{key}/status")), fine);
    assert!(told(&rt, &key).contains("zebra"), "the last tree is gone");
    let _ = get(&rt, &format!("{key}/reset"));
}
