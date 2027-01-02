//! `json-tree@v1`: the reader of JSON, its rows, the search and the view.

use rune_kit_extended::model::viewers::{JsonDocument, JsonFault, JsonKind, JsonLimits, JsonTree};
use rune_kit_extended::rune::Runtime;
use rune_kit_extended::view::messages::ViewerMessages;
use rune_kit_extended::view::viewers::{JsonTreeState, JsonTreeView};

use crate::support::{press, settle, type_text};
use crate::tools::*;

const ORDER: &str = r#"{
  "number": 7,
  "customer": { "name": "Ada \"A\" Lovelace", "city": "London" },
  "items": [1.50e3, true, null, "London bus"],
  "number": "again"
}"#;

fn read(text: &str) -> JsonDocument {
    JsonDocument::parse(text, &JsonLimits::default())
        .unwrap_or_else(|_| panic!("{text:.60} is JSON"))
}

/// The value with this name; values are numbered from 0 to `len()`.
fn named_value(document: &JsonDocument, name: &str) -> usize {
    let mut all = 0..document.len();
    all.find(|at| document.name(*at).as_deref() == Some(name))
        .unwrap_or_else(|| panic!("no {name}"))
}

/// `JST-001`: what RFC 8259 calls JSON is read.
#[test]
fn jst001_json_is_read() {
    for text in [
        "0",
        "-0",
        "-12.5E+10",
        "1e5",
        "1E-2",
        "true",
        "false",
        "null",
        "\"\"",
        "[]",
        "{}",
        "[[],{}]",
        " \t\r\n[ 1 , 2 ] \n",
        r#""\"\\\/\b\f\n\r\t\u00e9""#,
        r#"{"":1}"#,
        "\"\u{7f}\u{2028}\"",
    ] {
        assert!(
            JsonDocument::parse(text, &JsonLimits::default()).is_ok(),
            "{text}"
        );
    }
}

/// `JST-001`, `JST-003`: everything else is refused.
#[test]
fn jst001_what_is_no_json_is_refused() {
    for text in [
        "01",
        "+1",
        ".5",
        "1.",
        "1e",
        "1e+",
        "-",
        "0x10",
        "NaN",
        "Infinity",
        "True",
        "nul",
        "'a'",
        "[1,]",
        "[,1]",
        "[1 2]",
        "{\"a\":1,}",
        "{\"a\" 1}",
        "{a:1}",
        "{1:2}",
        "{\"a\"}",
        "1 2",
        "[] []",
        "]",
        "\"a\nb\"",
        "\"a\tb\"",
        r#""\x""#,
        r#""\u12g4""#,
        "// c\n1",
        "/* c */ 1",
        "\u{a0}1",
        "",
        "  ",
        "[",
        "{",
        "\"a",
        "[1",
        "{\"a\":",
        "\"\\",
        "\"\\u12",
    ] {
        assert!(
            JsonDocument::parse(text, &JsonLimits::default()).is_err(),
            "{text:?}"
        );
    }
}

/// `JST-003`: a fault has its line, its column and its kind. Lines and columns are counted from 1, as
/// people count them; the contract does not say so.
#[test]
fn jst003_a_fault_has_a_place() {
    let fault = |text: &str| match JsonDocument::parse(text, &JsonLimits::default()) {
        Err(error) => (error.line, error.column, error.fault),
        Ok(_) => panic!("{text} is no JSON"),
    };
    // The second line is ` 2 x]`, and its fourth sign is the fault.
    assert!(fault("[1,\n 2 x]") == (2, 4, JsonFault::Syntax));
    assert!(fault("x") == (1, 1, JsonFault::Syntax));
    assert!(fault("{\n\"a\": 1,\n\"b\": ?\n}") == (3, 6, JsonFault::Syntax));
    for text in ["[1,", "{\"a\":", "\"abc", ""] {
        assert!(matches!(fault(text).2, JsonFault::End), "{text:?}");
    }
}

/// `JST-003`: a fault holds nothing of the text.
#[test]
fn jst003_a_fault_holds_nothing_of_the_text() {
    for text in [
        "{\"zorro\": zorro}",
        "[\"zorro\" \"zorro\"]",
        "zorro",
        "{\"a\": \"zorro",
    ] {
        let Err(error) = JsonDocument::parse(text, &JsonLimits::default()) else {
            panic!("{text} is no JSON")
        };
        assert!(!format!("{error:?}").contains("zorro"), "{error:?}");
    }
}

/// `JST-001`: values keep their kind, name and text as written, and equal names all stay.
#[test]
fn jst001_values_keep_what_was_written() {
    let document = read(ORDER);
    assert_eq!(document.source(), ORDER);
    // The object with four values, two and four below them.
    assert_eq!(document.len(), 11);
    assert!(document.kind(0) == Some(JsonKind::Object));
    assert_eq!(document.count(0), 4);
    let numbers: Vec<usize> = (0..11)
        .filter(|at| document.name(*at).as_deref() == Some("number"))
        .collect();
    assert_eq!(numbers.len(), 2);
    assert_eq!(
        (document.raw(numbers[0]), document.raw(numbers[1])),
        ("7", "\"again\"")
    );
    let name = named_value(&document, "name");
    assert_eq!(document.raw(name), r#""Ada \"A\" Lovelace""#);
    assert_eq!(document.shown(name), "Ada \"A\" Lovelace");
    assert!(document.kind(name) == Some(JsonKind::Text));
    let items = named_value(&document, "items");
    assert!(document.kind(items) == Some(JsonKind::List) && document.count(items) == 4);
    let first = (0..11)
        .find(|at| document.raw(*at) == "1.50e3")
        .expect("the number as written");
    assert!(document.kind(first) == Some(JsonKind::Number));
    assert!(document.kind(11).is_none());
    let kinds = (0..11).filter_map(|at| document.kind(at));
    assert_eq!(
        kinds
            .filter(|kind| matches!(kind, JsonKind::Bool | JsonKind::Null))
            .count(),
        2
    );
}

/// `JST-002`: two halves are one sign, and a half alone is the replacement sign.
#[test]
fn jst002_halves_of_signs_are_read() {
    for (text, wanted) in [
        (r#""\ud83d\ude00""#, "\u{1f600}"),
        (r#""\uD83D\uDE00!""#, "\u{1f600}!"),
        (r#""a\ud83d""#, "a\u{fffd}"),
        (r#""\ude00b""#, "\u{fffd}b"),
        (r#""\ud83dx""#, "\u{fffd}x"),
        (r#""\u0041\t""#, "A\t"),
    ] {
        assert_eq!(read(text).shown(0), wanted, "{text}");
    }
    assert_eq!(
        read(r#"{"\ud83d\ude00": 1}"#).name(1).as_deref(),
        Some("\u{1f600}")
    );
}

/// `JST-004`: 16,777,216 bytes, 500,000 values and 256 levels are read, and not one more.
#[test]
fn jst004_texts_have_limits() {
    let limits = JsonLimits::default();
    assert_eq!(
        (limits.bytes, limits.values, limits.depth),
        (16_777_216, 500_000, 256)
    );
    let refused = |text: String| match JsonDocument::parse(text, &JsonLimits::default()) {
        Ok(_) => false,
        Err(error) => {
            assert!(matches!(error.fault, JsonFault::Limit(name) if !name.is_empty()));
            true
        }
    };
    let long = |bytes: usize| format!("\"{}\"", "a".repeat(bytes - 2));
    assert!(!refused(long(16_777_216)) && refused(long(16_777_217)));
    // The list is a value too.
    let many = |values: usize| format!("[{}0]", "0,".repeat(values - 2));
    assert!(!refused(many(500_000)) && refused(many(500_001)));
    let deep = |levels: usize| "[".repeat(levels) + &"]".repeat(levels);
    assert!(!refused(deep(256)) && refused(deep(257)));
    assert!(refused("[".repeat(5_000_000)));
}

/// `JST-004`: the reader does not call itself for each level: 200,000 levels do not exhaust the stack
/// of a test, which is 2 MB.
#[test]
fn jst004_deep_texts_do_not_exhaust_the_stack() {
    let limits = JsonLimits {
        depth: 300_000,
        ..JsonLimits::default()
    };
    let text = "[".repeat(200_000) + &"]".repeat(200_000);
    let document =
        JsonDocument::parse(text, &limits).unwrap_or_else(|_| panic!("within the limits"));
    assert_eq!(document.len(), 200_000);
    let mut tree = JsonTree::new(document);
    tree.open_levels(200_000);
    assert_eq!(tree.len(), 200_000);
}

fn rows(tree: &JsonTree) -> Vec<String> {
    let all = (0..tree.len()).filter_map(|at| tree.row(at));
    all.map(|row| {
        let name = tree
            .document()
            .name(row.value)
            .map(|name| name.into_owned());
        name.unwrap_or_else(|| row.place.map_or("root".into(), |place| place.to_string()))
    })
    .collect()
}

fn row_of(tree: &JsonTree, name: &str) -> usize {
    rows(tree)
        .iter()
        .position(|one| one == name)
        .unwrap_or_else(|| panic!("no row {name}"))
}

/// `JST-010`, JJ1.1: a value has a row while all its holders are open.
#[test]
fn jst010_open_values_have_rows() {
    let mut tree = JsonTree::new(read(ORDER));
    tree.set_open(0, false);
    assert_eq!(tree.len(), 1);
    tree.set_open(0, true);
    tree.set_open(row_of(&tree, "customer"), false);
    tree.set_open(row_of(&tree, "items"), false);
    assert_eq!(
        rows(&tree),
        ["root", "number", "customer", "items", "number"]
    );
    let customer = row_of(&tree, "customer");
    assert!(tree.set_open(customer, true));
    assert_eq!(
        rows(&tree),
        [
            "root", "number", "customer", "name", "city", "items", "number"
        ]
    );
    let row = tree.row(customer + 1).unwrap();
    assert!(row.open.is_none() && row.depth == tree.row(customer).unwrap().depth + 1);
    assert_eq!(tree.holder(customer + 1), Some(customer));
    tree.set_open(customer, false);
    tree.open_levels(5);
    assert_eq!(tree.len(), 11);
    // A closed holder hides what is open below it.
    tree.set_open(0, false);
    assert_eq!(tree.len(), 1);
    assert!(tree.row(1).is_none());
}

/// `JST-011`: the search looks at names and values in any case, and a match opens what holds it.
#[test]
fn jst011_matches_are_found_and_opened() {
    let mut tree = JsonTree::new(read(ORDER));
    tree.set_open(0, false);
    tree.search("LONDON");
    assert_eq!((tree.query(), tree.found()), ("LONDON", 2));
    tree.step_match(false);
    let first = tree.at_match().expect("a match");
    let at = tree.cursor();
    let value = tree.row(at).expect("its row is there").value;
    assert!(tree.is_match(value));
    assert!(tree.document().shown(value).contains("London"));
    tree.step_match(false);
    assert_ne!(tree.at_match(), Some(first));
    let other = tree.row(tree.cursor()).unwrap().value;
    assert!(other != value && tree.is_match(other));
    tree.step_match(true);
    assert_eq!(tree.at_match(), Some(first));
    tree.search("City");
    assert_eq!(tree.found(), 1);
    tree.search("nowhere");
    assert_eq!(tree.found(), 0);
    tree.step_match(false);
    assert!(tree.at_match().is_none());
}

// The view

struct Desk {
    json: JsonTreeState,
    touch: bool,
}

fn view(s: &Desk, _: &mut Cx<Desk>) -> El {
    let kit = kit().with_touch_controls(s.touch);
    let mut layer = Vec::new();
    let main = JsonTreeView::new(
        "json",
        "Order",
        |s: &Desk| &s.json,
        |s: &mut Desk| &mut s.json,
    )
    .build_in(s, &kit, &mut layer);
    with_layers(main, layer)
}

fn desk(text: &str, size: (f32, f32), touch: bool) -> Runtime<Desk> {
    let mut json = JsonTreeState::new(read(text));
    json.tree_mut().open_levels(1);
    start(Desk { json, touch }, view, size)
}

fn window() -> Runtime<Desk> {
    desk(ORDER, (900.0, 700.0), false)
}

fn text() -> ViewerMessages {
    ViewerMessages::default()
}

fn tree(rt: &Runtime<Desk>) -> &JsonTree {
    rt.state.json.tree()
}

/// Presses the row with this name, so that the tree has the focus and the row is the chosen one.
fn go_to(rt: &mut Runtime<Desk>, name: &str) {
    let at = row_of(tree(rt), name);
    let found = live(rt).into_iter().find(|e| {
        e.text
            .as_deref()
            .is_some_and(|text| text.trim_matches(['"', ':', ' ']) == name)
    });
    let place = middle(found.unwrap_or_else(|| panic!("{name} does not show")).rect);
    click_at(rt, place);
    rt.state.json.tree_mut().move_to(at);
    settle(rt);
}

/// `JST-010`, JJ1.1: a row shows its name, and its value or how many it holds.
#[test]
fn jst010_rows_show_names_and_values() {
    let mut rt = window();
    let at = row_of(tree(&rt), "customer");
    rt.state.json.tree_mut().set_open(at, true);
    settle(&mut rt);
    for words in ["customer", "name", "Lovelace", "London", "7", "again"] {
        assert!(says(&mut rt, words), "{words}");
    }
    // The list is closed and holds four values.
    let items = live(&rt)
        .into_iter()
        .find(|e| e.text.as_deref().is_some_and(|t| t.contains("items")));
    let line = middle(items.unwrap().rect).1;
    let held = live(&rt).into_iter().any(|e| {
        close(middle(e.rect).1, line, 6.0) && e.text.as_deref().is_some_and(|t| t.contains('4'))
    });
    assert!(held, "how many the list holds");
}

/// `JST-020`, `JST-021`, JJ2.1: the tree is one stop, and the keys move, open, close, go in and out.
#[test]
fn jst020_the_keyboard_walks_the_tree() {
    let mut rt = window();
    go_to(&mut rt, "customer");
    let customer = tree(&rt).cursor();
    let open = |rt: &Runtime<Desk>, at: usize| tree(rt).row(at).unwrap().open;
    assert_eq!(open(&rt, customer), Some(false));
    press(&mut rt, Key::Right);
    assert_eq!(
        (open(&rt, customer), tree(&rt).cursor()),
        (Some(true), customer)
    );
    press(&mut rt, Key::Right);
    assert_eq!(tree(&rt).cursor(), customer + 1, "goes in");
    press(&mut rt, Key::Down);
    assert_eq!(tree(&rt).cursor(), customer + 2);
    press(&mut rt, Key::Up);
    press(&mut rt, Key::Left);
    assert_eq!(tree(&rt).cursor(), customer, "goes out");
    press(&mut rt, Key::Left);
    assert_eq!(open(&rt, customer), Some(false));
    let last = tree(&rt).len() - 1;
    for (key, wanted) in [
        (Key::End, last),
        (Key::Home, 0),
        (Key::PageDown, last),
        (Key::PageUp, 0),
    ] {
        press(&mut rt, key);
        assert_eq!(tree(&rt).cursor(), wanted);
    }
    press(&mut rt, Key::Tab);
    press(&mut rt, Key::Down);
    assert_eq!(tree(&rt).cursor(), 0, "Tab leaves the tree");
}

/// `JST-021`: each row is a tree item with a name, a level and whether it is open.
#[test]
fn jst021_rows_are_tree_items() {
    let mut rt = window();
    let at = row_of(tree(&rt), "customer");
    rt.state.json.tree_mut().set_open(at, true);
    settle(&mut rt);
    let all = live(&rt);
    assert!(all.iter().any(|e| e.role == "tree"));
    let item = |name: &str| {
        let found = all.iter().find(|e| {
            e.role == "treeitem"
                && e.accessible_name
                    .as_deref()
                    .is_some_and(|n| n.contains(name))
        });
        found.unwrap_or_else(|| panic!("no tree item {name}"))
    };
    assert_eq!(item("customer").expanded, Some(true));
    assert_eq!(item("items").expanded, Some(false));
    assert_eq!(item("city").expanded, None);
    assert_eq!(
        item("city").level,
        item("customer").level.map(|level| level + 1)
    );
}

/// `JST-021`: the kind of a value is told by its form: a text differs from a number and a word with the
/// same letters.
#[test]
fn jst021_kinds_differ_by_their_form() {
    let shown = |text: &str| -> Vec<String> {
        let mut rt = desk(text, (900.0, 700.0), false);
        words(&mut rt)
    };
    for (one, two) in [("10", "\"10\""), ("true", "\"true\""), ("null", "\"null\"")] {
        let of = |value: &str| shown(&format!("{{\"a\": {value}}}"));
        assert_ne!(of(one), of(two), "{one}");
    }
}

/// `JST-011`, JJ3.1: the user types a word and goes from match to match; the number shows.
#[test]
fn jst011_the_user_searches() {
    let mut rt = window();
    let field = live(&rt).into_iter().find(|e| {
        (e.role == "textbox" || e.role == "searchbox")
            && e.accessible_name.as_deref() == Some(text().data_search.as_str())
    });
    click_at(&mut rt, middle(field.expect("a field for the search").rect));
    type_text(&mut rt, "london");
    assert_eq!(tree(&rt).found(), 2);
    assert!(tells(&mut rt, &text().data_found));
    let mut seen = Vec::new();
    for _ in 0..2 {
        press_named(&mut rt, "button", &text().data_next);
        let row = tree(&rt).row(tree(&rt).cursor()).unwrap();
        let shown = tree(&rt).document().shown(row.value).into_owned();
        assert!(says(&mut rt, &shown), "the match shows");
        seen.push(shown);
    }
    seen.sort();
    assert_eq!(seen, ["London", "London bus"]);
}

/// `JST-012`, JJ4.1: a value is copied, a text without quotes and escapes and all else as written, or
/// its path, and that is announced.
#[test]
fn jst012_values_and_paths_are_copied() {
    let mut rt = window();
    rt.state.json.tree_mut().open_levels(5);
    settle(&mut rt);
    for (name, wanted) in [
        ("name", "Ada \"A\" Lovelace"),
        (
            "customer",
            r#"{ "name": "Ada \"A\" Lovelace", "city": "London" }"#,
        ),
        ("items", r#"[1.50e3, true, null, "London bus"]"#),
    ] {
        go_to(&mut rt, name);
        announced(&mut rt);
        press_named(&mut rt, "button", &text().data_copy);
        assert_eq!(rt.take_copy_request().as_deref(), Some(wanted), "{name}");
        let heard = announced(&mut rt);
        assert!(
            heard.iter().any(|said| fills(&text().data_copied, said)),
            "{heard:?}"
        );
        press_named(&mut rt, "button", &text().data_copy_path);
        let value = tree(&rt).row(tree(&rt).cursor()).unwrap().value;
        let path = tree(&rt).document().path(value);
        assert!(
            path.contains(if name == "name" { "customer" } else { name }),
            "{path}"
        );
        assert_eq!(rt.take_copy_request().as_deref(), Some(path.as_str()));
    }
}

/// `JST-022`: a text of one million letters shows in part and is copied whole.
#[test]
fn jst022_long_values_show_in_part() {
    let long = "abcdefghi ".repeat(100_000);
    let mut rt = desk(&format!("{{\"long\": \"{long}\"}}"), (900.0, 700.0), false);
    let most = live(&rt)
        .iter()
        .filter_map(|e| e.text.as_ref().map(|text| text.len()))
        .max();
    assert!(most.is_some_and(|most| most < 20_000), "{most:?}");
    assert!(says(&mut rt, "abcdefghi"));
    go_to(&mut rt, "long");
    press_named(&mut rt, "button", &text().data_copy);
    assert!(rt.take_copy_request().as_deref() == Some(long.as_str()));
}

/// `JST-023`: everything fits into 360 points, a long name leaves room for the value, and controls
/// are 44 points for touch and 8 points apart.
#[test]
fn jst023_everything_fits_a_phone() {
    let text = format!("{{\"{}\": 4711, \"b\": [1]}}", "verylongname".repeat(20));
    let rt = desk(&text, (360.0, 700.0), true);
    assert_fits(&rt, 360.0);
    assert_touch(&rt);
    assert_apart(&rt);
    let value = live(&rt)
        .into_iter()
        .find(|e| e.text.as_deref().is_some_and(|t| t.contains("4711")));
    let value = value.expect("the value");
    assert!(
        value.visible[2] > 20.0 && value.rect[0] + value.rect[2] <= 360.5,
        "{:?}",
        value.rect
    );
}

/// `JST-030`, JJ5.1: of 20,000 values fewer than 1,000 elements are built.
#[test]
fn jst030_only_rows_in_view_are_built() {
    let text = format!("[{}0]", "0,".repeat(19_999));
    let mut rt = desk(&text, (900.0, 700.0), false);
    assert_eq!(tree(&rt).len(), 20_001);
    assert!(live(&rt).len() < 1_000, "{} elements", live(&rt).len());
    rt.state.json.tree_mut().move_to(15_000);
    settle(&mut rt);
    assert!(live(&rt).len() < 1_000);
}
