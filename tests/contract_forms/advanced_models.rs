//! `advanced-inputs@v1`, the models (`ADV-010` to `ADV-014`, `ADV-020`, `ADV-021`, `ADV-030` to
//! `ADV-032`, `ADV-040` to `ADV-043`, `ADV-051`).

use rune_kit_extended::model::base::{Applied, Id, ModelError, RequestId};
use rune_kit_extended::model::form::{
    Cursor, FileInfo, FileRefusal, FileRules, Number, NumberError, NumberFormat, NumberRules,
    PASTE_LIMIT, Side, TagRefusal, TagRules, TransferEvent, TransferItem, TransferState, TreeEvent,
    TreeNode, TreeOutput, TreeRow, TreeState, add_tags, format_number, read_number, step_number,
};

use crate::common::id;

fn german() -> NumberFormat {
    NumberFormat {
        decimal: ',',
        group: Some('.'),
    }
}

fn number(text: &str) -> Number {
    Number::parse(text).expect("a number")
}

fn read(text: &str) -> Result<Option<Number>, NumberError> {
    read_number(text, &german(), &NumberRules::default())
}

/// `ADV-010`: text is read with the separators of the locale, and exactly.
#[test]
fn adv010_numbers_are_read_exactly() {
    assert_eq!(read("1.234,5"), Ok(Some(number("1234.5"))));
    assert_eq!(read("1234,5"), Ok(Some(number("1234.5"))));
    assert_eq!(read("1.234.567"), Ok(Some(Number::whole(1_234_567))));
    let english = NumberFormat::default();
    assert_eq!((english.decimal, english.group), ('.', Some(',')));
    let rules = NumberRules::default();
    let value = read_number("1,234.5", &english, &rules).unwrap().unwrap();
    assert_eq!(value, number("1234.5"));
    // 18 digits before the point and 10 after it: a binary floating point number holds about 16.
    let long = "123456789012345678,0123456789";
    let value = read(long).unwrap().unwrap();
    assert_eq!(value.to_string(), long.replace(',', "."));
    // 0.1 + 0.2 is 0.3 exactly.
    let rules = NumberRules {
        step: number("0.2"),
        ..Default::default()
    };
    assert_eq!(
        step_number("0,1", &german(), &rules, 1),
        Some(number("0.3"))
    );
}

/// `ADV-011`: unclear text is no number and gives no value.
#[test]
fn adv011_unclear_text_is_invalid() {
    for bad in [
        "1.5",       // the last group has one digit
        "12.34,5",   // the last group has two digits
        "1234.567",  // the first group has four digits
        "1.2345",    // the last group has four digits
        ".123",      // the first group has no digit
        "1..234",    // an empty group
        "1,2,3",     // a second decimal separator
        "12a",       // another character
        "1,234.567", // a group separator behind the decimal separator
        ",",         // no digit
        "-",         // no digit
        "1e5",       // another character
    ] {
        assert_eq!(read(bad), Err(NumberError::Invalid), "{bad}");
        assert_eq!(
            step_number(bad, &german(), &NumberRules::default(), 1),
            None
        );
    }
}

/// `ADV-012`: 28 digits and 10 places are read, one more is reported.
#[test]
fn adv012_too_many_digits_are_reported() {
    let digits = "1234567890123456789012345678";
    assert_eq!(digits.len(), 28);
    let value = read(digits).unwrap().unwrap();
    assert_eq!(value.to_string(), digits);
    assert_eq!(read(&format!("{digits}9")), Err(NumberError::TooLong));
    let value = read("0,0123456789").unwrap().unwrap();
    assert_eq!(value.to_string(), "0.0123456789");
    let eleven = read("0,01234567891");
    assert!(
        matches!(
            eleven,
            Err(NumberError::TooPrecise(10) | NumberError::TooLong)
        ),
        "{eleven:?}"
    );
    let rules = NumberRules {
        places: Some(2),
        ..Default::default()
    };
    let with_places = |text: &str| read_number(text, &german(), &rules);
    assert_eq!(with_places("1,25"), Ok(Some(number("1.25"))));
    assert_eq!(with_places("1,255"), Err(NumberError::TooPrecise(2)));
}

/// `ADV-013`: the bounds themselves are allowed, beyond them is reported.
#[test]
fn adv013_bounds_are_reported() {
    let (least, greatest) = (number("-2.5"), number("10"));
    let mut rules = NumberRules {
        min: Some(least),
        max: Some(greatest),
        ..Default::default()
    };
    let read = |text: &str| read_number(text, &german(), &rules);
    assert_eq!(read("-2,5"), Ok(Some(least)));
    assert_eq!(read("10"), Ok(Some(greatest)));
    assert_eq!(read("-2,51"), Err(NumberError::BelowMin(least)));
    assert_eq!(read("10,01"), Err(NumberError::AboveMax(greatest)));
    assert_eq!(read(""), Ok(None));
    rules.required = true;
    let empty = read_number("", &german(), &rules);
    assert_eq!(empty, Err(NumberError::Required));
}

/// `ADV-014`, journey 1: steps are held within the bounds, and an empty field takes zero.
#[test]
fn adv014_steps_are_held_within_the_bounds() {
    let mut rules = NumberRules::default();
    let plus = step_number("1.234,5", &german(), &rules, 1).expect("a step");
    assert_eq!(format_number(plus, &german()), "1.235,5");
    let ten = step_number("1.234,5", &german(), &rules, -10);
    assert_eq!(ten, Some(number("1224.5")));
    assert_eq!(step_number("", &german(), &rules, 1), Some(Number::ZERO));
    rules.min = Some(Number::whole(3));
    rules.max = Some(Number::whole(10));
    let step = |text: &str, by: i32| step_number(text, &german(), &rules, by);
    assert_eq!(step("", 1), Some(Number::whole(3)));
    assert_eq!(step("9,5", 1), Some(Number::whole(10)));
    assert_eq!(step("4", -10), Some(Number::whole(3)));
}

fn list(tags: &[&str]) -> Vec<String> {
    tags.iter().map(|t| (*t).to_owned()).collect()
}

/// `ADV-020`: commas, tabs and line breaks separate; outer spaces and empty parts go.
#[test]
fn adv020_a_text_is_split_into_tags() {
    let out = add_tags(&[], " bo , cy\tdi\n\n,, el fi ,", &TagRules::default());
    assert_eq!(out.added, ["bo", "cy", "di", "el fi"]);
    assert!(out.refused.is_empty());
}

/// `ADV-021`: what is not added is named with its reason.
#[test]
fn adv021_refused_tags_are_named() {
    let mut rules = TagRules::default();
    let out = add_tags(&list(&["Anna"]), "anna, bo", &rules);
    assert_eq!(out.added, ["bo"]);
    assert_eq!(out.refused, [("anna".to_owned(), TagRefusal::Duplicate)]);
    rules.max_chars = Some(3);
    let out = add_tags(&[], "abc, abcd", &rules);
    assert_eq!(out.added, ["abc"]);
    assert_eq!(out.refused, [("abcd".to_owned(), TagRefusal::TooLong(3))]);
    let rules = TagRules {
        max_tags: Some(2),
        ..Default::default()
    };
    let out = add_tags(&list(&["a"]), "b, c", &rules);
    assert_eq!(out.added, ["b"]);
    assert_eq!(out.refused, [("c".to_owned(), TagRefusal::TooMany(2))]);
}

/// `ADV-021`: 10,000 characters are read, one more is refused. An umlaut is one character.
#[test]
fn adv021_a_too_long_text_is_refused() {
    assert_eq!(PASTE_LIMIT, 10_000);
    let rules = TagRules::default();
    let most = "ä".repeat(10_000);
    assert_eq!(add_tags(&[], &most, &rules).added, [most.as_str()]);
    let over = add_tags(&[], &format!("a,{most}"), &rules);
    assert!(over.added.is_empty());
    assert_eq!(over.refused.len(), 1);
    assert_eq!(over.refused[0].1, TagRefusal::TextTooLong);
}

fn people() -> TransferState {
    let mut off = TransferItem::new("off", "Olaf");
    off.disabled = true;
    TransferState::new(vec![
        TransferItem::new("a", "Anna"),
        TransferItem::new("b", "Bernd"),
        off,
        TransferItem::new("c", "Carla"),
        TransferItem::new("d", "Dana"),
    ])
    .expect("a list")
}

fn shown(state: &TransferState, side: Side) -> Vec<String> {
    (0..state.len(side))
        .map(|row| state.item(side, row).expect("a row").id.as_str().to_owned())
        .collect()
}

fn mark(state: &mut TransferState, side: Side, names: &[&str]) {
    for name in names {
        state.apply(&TransferEvent::Toggled(side, id(name)));
    }
}

/// `ADV-030`: the host's order on the left, the order of moving on the right.
#[test]
fn adv030_the_order_of_both_lists() {
    let mut state = people();
    assert_eq!(shown(&state, Side::Source), ["a", "b", "off", "c", "d"]);
    mark(&mut state, Side::Source, &["d"]);
    state.apply(&TransferEvent::MoveMarked(Side::Source));
    // Marked from the last to the first, they still keep the order of the list.
    mark(&mut state, Side::Source, &["c", "a"]);
    state.apply(&TransferEvent::MoveMarked(Side::Source));
    assert_eq!(state.chosen(), [id("d"), id("a"), id("c")]);
    assert_eq!(shown(&state, Side::Chosen), ["d", "a", "c"]);
    assert_eq!(shown(&state, Side::Source), ["b", "off"]);
    state.apply(&TransferEvent::Move(Side::Chosen, id("a")));
    assert_eq!(shown(&state, Side::Source), ["a", "b", "off"]);
    let state = people().with_chosen(&[id("c"), id("a")]).unwrap();
    assert_eq!(shown(&state, Side::Chosen), ["c", "a"]);
}

/// `ADV-030`: wrong identities are refused.
#[test]
fn adv030_wrong_identities_are_refused() {
    let twice = vec![TransferItem::new("a", "A"), TransferItem::new("a", "B")];
    assert_eq!(
        TransferState::new(twice).err().map(|e| e.code()),
        Some("duplicate_id")
    );
    let chosen = |names: &[&str]| {
        let names: Vec<Id> = names.iter().map(|n| id(n)).collect();
        people().with_chosen(&names).err().map(|e| e.code())
    };
    assert_eq!(chosen(&["a", "a"]), Some("duplicate_id"));
    assert_eq!(chosen(&["nobody"]), Some("unknown_id"));
}

/// `ADV-031`, `ADV-032`: each list has its own search, and only what it shows is moved.
#[test]
fn adv032_only_shown_items_are_moved() {
    let mut state = people();
    mark(&mut state, Side::Source, &["b", "c"]);
    state.apply(&TransferEvent::Searched(Side::Source, "AR".to_owned()));
    assert_eq!(shown(&state, Side::Source), ["c"]);
    assert_eq!(state.query(Side::Chosen), "");
    assert_eq!(state.marked_shown(Side::Source), 1);
    state.apply(&TransferEvent::MoveMarked(Side::Source));
    assert_eq!(state.chosen(), [id("c")], "the hidden mark stays behind");
    state.apply(&TransferEvent::Searched(Side::Source, "A".to_owned()));
    assert_eq!(shown(&state, Side::Source), ["a", "off", "d"]);
    assert_eq!(state.movable_shown(Side::Source), 2);
    state.apply(&TransferEvent::MoveAll(Side::Source));
    assert_eq!(state.chosen(), [id("c"), id("a"), id("d")]);
    state.apply(&TransferEvent::Searched(Side::Source, String::new()));
    assert_eq!(shown(&state, Side::Source), ["b", "off"]);
}

/// `ADV-032`: disabled items are neither marked nor moved.
#[test]
fn adv032_disabled_items_stay() {
    let mut state = people();
    mark(&mut state, Side::Source, &["off"]);
    assert!(!state.is_marked(Side::Source, &id("off")));
    state.apply(&TransferEvent::MarkedAll(Side::Source));
    assert!(!state.is_marked(Side::Source, &id("off")));
    assert!(state.is_marked(Side::Source, &id("a")));
    state.apply(&TransferEvent::Move(Side::Source, id("off")));
    state.apply(&TransferEvent::MoveAll(Side::Source));
    assert_eq!(shown(&state, Side::Source), ["off"]);
}

pub fn folders(multiple: bool) -> TreeState {
    let mut tree = TreeState::new(multiple);
    let mut off = TreeNode::leaf("off", "Locked");
    off.disabled = true;
    tree.set_roots(vec![
        TreeNode::branch("docs", "Documents"),
        TreeNode::branch("pics", "Pictures"),
        off,
    ])
    .expect("roots");
    tree
}

pub fn wanted(out: &[TreeOutput]) -> Option<RequestId> {
    out.iter().find_map(|o| match o {
        TreeOutput::NeedChildren { request_id, .. } => Some(*request_id),
        _ => None,
    })
}

fn rows(tree: &TreeState) -> Vec<String> {
    (0..tree.len())
        .map(|at| match tree.row(at).expect("a row") {
            TreeRow::Node { node, depth, .. } => format!("{depth} {}", node.id.as_str()),
            TreeRow::Loading { depth, .. } => format!("{depth} loading"),
            TreeRow::Failed { depth, reason, .. } => format!("{depth} failed {reason}"),
        })
        .collect()
}

/// `ADV-040`: an identity twice or an unknown parent changes nothing.
#[test]
fn adv040_wrong_identities_change_nothing() {
    let mut tree = folders(false);
    let leaf = |name: &str| TreeNode::leaf(name, name.to_uppercase());
    tree.set_children(&id("docs"), vec![leaf("one")]).unwrap();
    tree.apply(&TreeEvent::Expanded(id("docs")));
    let before = rows(&tree);
    let code = |result: Result<(), ModelError>| result.err().map(|e| e.code());
    let pics = id("pics");
    assert_eq!(
        code(tree.set_children(&pics, vec![leaf("one")])),
        Some("duplicate_id")
    );
    let twice = vec![leaf("x"), leaf("x")];
    assert_eq!(code(tree.set_children(&pics, twice)), Some("duplicate_id"));
    assert_eq!(
        code(tree.set_children(&id("no"), vec![leaf("x")])),
        Some("unknown_id")
    );
    let again = tree.set_children(&id("docs"), vec![leaf("y")]);
    assert_eq!(code(again), Some("duplicate_id"), "its children are there");
    assert_eq!(rows(&tree), before);
    // The refused children are not half there: they can be given properly now.
    tree.set_children(&pics, vec![leaf("x")]).unwrap();
}

/// `ADV-041`: children are asked for once; a failure can be tried again; stale answers do nothing.
#[test]
fn adv041_children_are_asked_for_once() {
    let mut tree = folders(false);
    let first = wanted(&tree.apply(&TreeEvent::Expanded(id("docs")))).expect("a request");
    assert_eq!(rows(&tree), ["0 docs", "1 loading", "0 pics", "0 off"]);
    tree.apply(&TreeEvent::Collapsed(id("docs")));
    assert_eq!(wanted(&tree.apply(&TreeEvent::Expanded(id("docs")))), None);
    let down = Err("offline".to_owned());
    assert_eq!(tree.answer(first, down), Ok(Applied::Accepted));
    assert_eq!(rows(&tree)[1], "1 failed offline");
    let second = wanted(&tree.apply(&TreeEvent::Retried(Some(id("docs"))))).expect("again");
    assert_ne!(first, second);
    assert_eq!(rows(&tree)[1], "1 loading");
    let children = |name: &str| Ok(vec![TreeNode::leaf(name, "Letter")]);
    assert_eq!(tree.answer(first, children("old")), Ok(Applied::Stale));
    assert_eq!(rows(&tree)[1], "1 loading");
    assert_eq!(
        tree.answer(second, children("letter")),
        Ok(Applied::Accepted)
    );
    assert_eq!(rows(&tree), ["0 docs", "1 letter", "0 pics", "0 off"]);
    assert_eq!(tree.answer(second, children("late")), Ok(Applied::Stale));
    assert_eq!(rows(&tree).len(), 4);
}

/// `ADV-042`: a search lists loaded nodes, case ignored, and each has a path.
#[test]
fn adv042_a_search_lists_matches_with_their_path() {
    let mut tree = folders(false);
    let letters = vec![TreeNode::branch("letters", "Letters")];
    tree.set_children(&id("docs"), letters).unwrap();
    let offer = vec![TreeNode::leaf("offer", "Offer for docUments")];
    tree.set_children(&id("letters"), offer).unwrap();
    tree.apply(&TreeEvent::Searched("DOCUMENT".to_owned()));
    assert!(tree.is_searching());
    let found: Vec<_> = rows(&tree).iter().map(|r| r[2..].to_owned()).collect();
    assert_eq!(found, ["docs", "offer"], "not their parents or others");
    let path = tree.path(&id("offer"));
    assert_eq!(path[..2], ["Documents", "Letters"]);
    tree.apply(&TreeEvent::Searched(String::new()));
    assert_eq!(rows(&tree), ["0 docs", "0 pics", "0 off"]);
}

/// `ADV-043`: one or several nodes, each for itself, and no disabled one.
#[test]
fn adv043_nodes_are_chosen_by_themselves() {
    for multiple in [false, true] {
        let mut tree = folders(multiple);
        let letter = vec![TreeNode::leaf("letter", "Letter")];
        tree.set_children(&id("docs"), letter).unwrap();
        tree.apply(&TreeEvent::Expanded(id("docs")));
        let out = tree.apply(&TreeEvent::Chose(id("docs")));
        assert!(out.contains(&TreeOutput::Selected(vec![id("docs")])));
        assert!(!tree.is_selected(&id("letter")));
        tree.apply(&TreeEvent::Chose(id("pics")));
        assert_eq!(tree.is_selected(&id("docs")), multiple);
        assert!(tree.is_selected(&id("pics")));
        let before = tree.selected().to_vec();
        tree.apply(&TreeEvent::Chose(id("off")));
        assert_eq!(tree.selected(), before);
    }
}

/// `ADV-044`: the cursor stops at the ends.
#[test]
fn adv044_the_cursor_stops_at_the_ends() {
    let mut tree = folders(false);
    tree.apply(&TreeEvent::Cursor(Cursor::Last));
    assert_eq!(tree.cursor(), 2);
    tree.apply(&TreeEvent::Cursor(Cursor::By(1)));
    assert_eq!(tree.cursor(), 2);
    tree.apply(&TreeEvent::Cursor(Cursor::By(-8)));
    assert_eq!(tree.cursor(), 0);
}

fn file(name: &str, size: Option<u64>) -> FileInfo {
    FileInfo {
        name: name.to_owned(),
        size,
    }
}

/// `ADV-051`: ending, size and number of files; the limits themselves are allowed.
#[test]
fn adv051_files_are_checked() {
    let mut rules = FileRules::default();
    let all = [file("a.exe", None), file("b", Some(u64::MAX))];
    assert_eq!(rules.check(&all, 1_000).accepted, [0, 1], "no rules");
    rules.extensions = vec!["pdf".to_owned(), "png".to_owned()];
    rules.max_size = Some(100);
    let all = [
        file("a.pdf", Some(100)),
        file("b.pdf", Some(101)),
        file("c.txt", Some(1)),
        file("d.png", None),
    ];
    let out = rules.check(&all, 0);
    assert_eq!(out.accepted, [0]);
    let expected = [
        (1, FileRefusal::TooLarge(100)),
        (2, FileRefusal::Ending),
        (3, FileRefusal::SizeUnknown),
    ];
    assert_eq!(out.refused, expected);
}

/// `ADV-051`: too many accepted files with those that are held refuse all.
#[test]
fn adv051_too_many_files_refuse_all() {
    let rules = FileRules {
        max_files: Some(3),
        ..Default::default()
    };
    let two = [file("a", None), file("b", None)];
    assert_eq!(rules.check(&two, 1).accepted, [0, 1]);
    let out = rules.check(&two, 2);
    assert!(out.accepted.is_empty());
    let many = FileRefusal::TooMany(3);
    assert_eq!(out.refused, [(0, many), (1, many)]);
}
