//! `gallery-application@v7`: the pages with the components of the group "Forms and patterns": forms,
//! properties, the palette, states, accesses, approvals and versions. The gallery is their host.

use rune_kit_extended::rune::{ElementInfo, Key};

use crate::common::{
    all_words, at, choose, command, element, get, inside, is_there, named, page_words, push,
    push_named, words_in, write,
};
use crate::support::{focused, press, type_text};

/// `GAL-044`, `GAL-046`, J5.1: an order without values is not placed, and the first invalid field gets the
/// focus.
#[test]
fn gal046_an_empty_order_is_not_placed() {
    let mut rt = at("#forms/order");
    push_named(&mut rt, "Place order");
    let fields: Vec<ElementInfo> = inside(&rt, "example/order")
        .into_iter()
        .filter(|e| e.focusable)
        .collect();
    let now = fields
        .iter()
        .find(|e| e.focused)
        .expect("no field of the form has the focus");
    assert_ne!(now.role, "button", "the focus is on {now:?}");
    assert!(focused(&rt).contains("order"), "{}", focused(&rt));
}

/// `GAL-046`: the button to clear the form takes away what was typed.
#[test]
fn gal046_the_form_can_be_cleared() {
    let mut rt = at("#forms/order");
    write(&mut rt, "order/customer", "4711 Harbor Office");
    assert!(crate::common::value_of(&rt, "order/customer").contains("Harbor"));
    push_named(&mut rt, "Clear form");
    assert!(!crate::common::value_of(&rt, "order/customer").contains("Harbor"));
}

/// `GAL-046`, J5.2: a property of both parts is changed; undo gives both their values again.
#[test]
fn gal046_undo_gives_both_parts_their_values() {
    let mut rt = at("#properties/inspector");
    push_named(&mut rt, "Both");
    let fields: Vec<ElementInfo> = inside(&rt, "example/inspector")
        .into_iter()
        .filter(|e| e.path.contains("/input/") && e.role == "switch" || e.role == "checkbox")
        .collect();
    let field = fields
        .first()
        .expect("the inspector has no switch")
        .path
        .clone();
    let states = |rt: &crate::common::Window| -> Vec<Vec<String>> {
        let tail = field.rsplit("/input/").next().unwrap();
        crate::support_states(rt, &format!("input/{tail}"))
            .into_iter()
            .map(|s| vec![s])
            .collect()
    };
    let before = states(&rt);
    push(&mut rt, &field);
    assert_ne!(states(&rt), before, "the change does not show");
    push_named(&mut rt, "Title");
    let undo = named(&rt, "Undo")
        .or_else(|| named(&rt, "Undo last change"))
        .expect("no button to undo");
    push(&mut rt, &undo.path);
    push_named(&mut rt, "Both");
    assert_eq!(states(&rt), before, "undo does not give both their values");
}

/// `GAL-047`, J5.3: the palette opens with its keys, lists the commands, and runs the chosen one where its
/// example is seen.
#[test]
fn gal047_the_palette_runs_a_command() {
    let mut rt = at("#commands");
    command(&mut rt, 'k');
    let words = all_words(&rt);
    for name in [
        "Place order",
        "Clear form",
        "Delete order",
        "Show loading",
        "Show failure",
        "Lose connection",
        "Bring back conflicts",
        "End session",
        "Switch light or dark",
    ] {
        assert!(words.contains(name), "{name} is not listed");
    }
    type_text(&mut rt, "fail");
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.page().id(), "states");
    let example = get(&rt, "example/data");
    assert!(
        crate::common::is_seen(&example),
        "the example is out of view: {example:?}"
    );
}

/// `GAL-047`: the keys work on each page of the group, the button on `commands`; a page of another group
/// does not answer.
#[test]
fn gal047_the_palette_opens_on_the_pages_of_its_group() {
    let open = |words: &str| words.contains("Bring back conflicts");
    // Six pages at most, so that the palette stays quick to check.
    let pages = crate::catalog::PAGES
        .iter()
        .filter(|p| p.2 == "components")
        .map(|p| p.0)
        .take(6);
    for page in pages {
        let mut rt = at(&format!("#{page}"));
        assert!(
            !open(&all_words(&rt)),
            "{page}: the palette is open at start"
        );
        command(&mut rt, 'k');
        assert!(open(&all_words(&rt)), "{page}: the keys open nothing");
        press(&mut rt, Key::Escape);
        assert!(!open(&all_words(&rt)), "{page}: Escape closes nothing");
    }
    let mut rt = at("#commands/palette");
    push(&mut rt, "pat/commands");
    assert!(open(&all_words(&rt)));
    let mut rt = at("#maps");
    command(&mut rt, 'k');
    assert!(
        !open(&all_words(&rt)),
        "the palette opens on a page of another group"
    );
}

/// `GAL-047`: a command is disabled with its reason unless the person is signed in as owner.
#[test]
fn gal047_deleting_needs_the_owner() {
    let mut rt = at("#commands");
    command(&mut rt, 'k');
    let mut entries = rt.elements().into_iter().filter(|e| {
        let name = e.accessible_name.as_deref().unwrap_or_default();
        e.disabled && name.contains("Delete order")
    });
    let entry = entries.next_back().expect("Delete order is not disabled");
    let told = format!(
        "{:?} {:?} {:?}",
        entry.accessible_name, entry.description, entry.help
    );
    assert!(
        told.len() > "Some(\"Delete order\") None None".len() || all_words(&rt).contains("owner"),
        "{told}"
    );
}

/// `GAL-077`, J7.11: an access ends only when the person answers for the host.
#[test]
fn gal077_an_access_ends_when_the_host_says_so() {
    let mut rt = at("#states/access");
    let end = "pat/access/access/files/end";
    push(&mut rt, end);
    assert!(words_in(&rt, "pat/access/access/files").contains("ending"));
    assert!(get(&rt, end).disabled, "it can be ended twice");
    push(&mut rt, "pat/access/refused");
    let words = words_in(&rt, "pat/access/access/files");
    assert!(
        words.contains("active") && !words.contains("ending"),
        "{words}"
    );
    assert!(!get(&rt, end).disabled);
    assert!(
        !words_in(&rt, "pat/access/said").trim().is_empty(),
        "no reason is shown"
    );
    push(&mut rt, end);
    push(&mut rt, "pat/access/ended");
    assert!(!is_there(&rt, "pat/access/access/files"), "the entry stays");
    push(&mut rt, "pat/access/again");
    assert!(is_there(&rt, "pat/access/access/files"));
}

/// `GAL-046`: the line and the list of the accesses, as `sample` lists them.
#[test]
fn gal046_the_accesses_are_listed() {
    let mut rt = at("#states/access");
    for (id, name, state) in [
        ("files", "Orders 2026", "active"),
        ("helper", "Packing helper", "active"),
        ("mail", "Mail", "remembered"),
        ("calendar", "Calendar", "missing"),
    ] {
        let words = words_in(&rt, &format!("pat/access/access/{id}"));
        assert!(
            words.contains(name) && words.contains(state),
            "{id}: {words}"
        );
    }
    push(&mut rt, "pat/access/hide");
    assert!(
        !is_there(&rt, "pat/access/access/mail"),
        "the list is not hidden"
    );
    push(&mut rt, "pat/reach/show");
    assert!(
        is_there(&rt, "pat/access/access/mail"),
        "the line does not show the list"
    );
}

/// `GAL-076`, J7.10: the page says which actions a host would run, with their values, and runs nothing.
#[test]
fn gal076_an_approval_shows_what_a_host_would_run() {
    let mut rt = at("#approvals/proposal");
    push(&mut rt, "approval/proposal/three");
    // Actions with a warning start not selected; the deletion is one.
    push(&mut rt, "approval/action/delete/include");
    let values: Vec<String> = inside(&rt, "approval/action/delete")
        .iter()
        .filter_map(|e| e.text.clone())
        .filter(|t| t.contains('.') || t.contains('/'))
        .collect();
    assert!(!values.is_empty(), "the deletion names no file");
    push_named(&mut rt, "Approve 3 of 3");
    let said = words_in(&rt, "approval/said");
    assert!(said.lines().count() >= 3, "not three actions: {said}");
    for value in values {
        assert!(said.contains(&value), "{value} is not in: {said}");
    }
    push(&mut rt, "approval/again");
    assert!(
        is_there(&rt, "approval/reject"),
        "the proposal does not come back"
    );
    push(&mut rt, "approval/reject");
    assert!(
        !is_there(&rt, "approval/action/delete"),
        "a decided list stays open"
    );
}

/// `GAL-076`, J7.10: a refused proposal shows no list, but the reason that the agent gets.
#[test]
fn gal076_a_refused_proposal_shows_its_reason() {
    let mut reasons = Vec::new();
    for proposal in ["unknown", "large"] {
        let mut rt = at("#approvals/proposal");
        let before = page_words(&rt);
        push(&mut rt, &format!("approval/proposal/{proposal}"));
        assert!(
            !is_there(&rt, "approval/approve"),
            "{proposal}: a list appears"
        );
        let words = page_words(&rt);
        let news: Vec<&str> = words
            .lines()
            .filter(|l| !before.lines().any(|b| b == *l))
            .collect();
        let news = news.join("\n");
        assert!(
            news.to_lowercase().contains("agent"),
            "{proposal}: nothing new is marked as said to the agent: {news}"
        );
        reasons.push(news);
    }
    assert_ne!(reasons[0], reasons[1], "both give the same reason");
}

/// The version of the document whose entry holds these words.
fn version(rt: &crate::common::Window, list: &str, words: &str) -> String {
    let mark = format!("versions/{list}/version/");
    let all = rt.elements();
    let entries = all.iter().filter(|e| e.path.contains(&mark) && !e.exiting);
    let keys: Vec<String> = entries.map(|e| e.path.clone()).collect();
    let found = keys.iter().find(|key| words_in(rt, key).contains(words));
    found
        .unwrap_or_else(|| panic!("no version {words}"))
        .clone()
}

/// `GAL-078`, J7.12: a version comes back only after a question, as a new one at the top; the replaced
/// one stays, and what is gone cannot come back.
#[test]
fn gal078_a_restored_version_is_a_new_one() {
    let mut rt = at("#versions/document-versions");
    let chosen = version(&rt, "document", "3 May, 10:45");
    push(&mut rt, &chosen);
    push(&mut rt, "versions/document/restore");
    assert!(words_in(&rt, "versions/document/list").contains("Today, 09:14"));
    push(&mut rt, "versions/document/ask/cancel");
    let count = |rt: &crate::common::Window| {
        words_in(rt, "versions/document/list")
            .matches("3 May, 10:45")
            .count()
    };
    let before = count(&rt);
    push(&mut rt, "versions/document/restore");
    push(&mut rt, "versions/document/ask/confirm");
    let list = words_in(&rt, "versions/document/list");
    assert!(
        list.contains("Today, 09:14"),
        "the replaced version is lost: {list}"
    );
    assert!(
        count(&rt) > before,
        "the note of the new version does not name its source: {list}"
    );
    let (source, newest) = (
        list.rfind("3 May, 10:45").unwrap(),
        list.find("3 May, 10:45").unwrap(),
    );
    assert!(
        newest < list.find("Today, 09:14").unwrap() && source > newest,
        "the new version is not at the top"
    );

    let gone = version(&rt, "document", "1 April, 11:30");
    push(&mut rt, &gone);
    assert!(
        page_words(&rt).contains("not kept any more"),
        "no reason is shown"
    );
    let restore = element(&rt, "versions/document/restore");
    assert!(
        restore.is_none_or(|e| e.disabled),
        "a version without content can be restored"
    );
}

/// `GAL-078`, `GAL-046`: the versions of a record restore too, in the same gallery.
#[test]
fn gal078_a_record_can_be_restored() {
    let mut rt = at("#versions/record-versions");
    let mark = "versions/record/version/";
    let paths = |rt: &crate::common::Window| -> Vec<String> {
        let all = rt.elements().into_iter().filter(|e| !e.exiting);
        let all = all.filter_map(|e| {
            e.path
                .split_once(mark)
                .map(|(_, id)| id.split('/').next().unwrap().to_owned())
        });
        let mut out: Vec<String> = Vec::new();
        all.for_each(|id| {
            if !out.contains(&id) {
                out.push(id);
            }
        });
        out
    };
    let before = paths(&rt);
    assert_eq!(
        before.len(),
        4,
        "sample: four versions of an order, {before:?}"
    );
    push(&mut rt, &format!("{mark}{}", before[1]));
    push(&mut rt, "versions/record/restore");
    push(&mut rt, "versions/record/ask/confirm");
    let after = paths(&rt);
    assert_eq!(after.len(), 5);
    assert_eq!(after[1..], before[..], "the older versions changed");
}

/// `GAL-046`: an answer that the host gives comes with a button and no clock.
#[test]
fn gal044_the_data_states_wait_for_the_person() {
    let mut rt = at("#states/data");
    push_named(&mut rt, "Loading");
    let waiting = page_words(&rt);
    for _ in 0..120 {
        rt.frame(1.0 / 60.0);
    }
    assert_eq!(
        page_words(&rt),
        waiting,
        "the data arrive without an answer"
    );
    push_named(&mut rt, "Deliver data");
    assert_ne!(page_words(&rt), waiting);
}

/// `GAL-046`, `GAL-053`: dropped files are listed by name or refused with a reason; nothing is read.
#[test]
fn gal053_dropped_files_are_named_and_not_read() {
    let mut rt = at("#forms/files");
    let place = get(&rt, "inputs/files").rect;
    let middle = crate::common::middle(place);
    // Neither file exists, so that any reading would fail or show.
    rt.drop_files(
        vec!["/nowhere/harbor.csv".into(), "/nowhere/harbor.exe".into()],
        Some(middle),
    );
    crate::support::settle(&mut rt);
    let words = page_words(&rt);
    assert!(
        words.contains("harbor.exe") || words_in(&rt, "inputs/files-said").contains("exe"),
        "{words}"
    );
    assert!(!words.contains("/nowhere"), "the folder of a file is shown");
}

/// `GAL-046`: the folders of the tree wait for the button that delivers or fails their contents.
#[test]
fn gal046_the_tree_loads_on_demand() {
    let mut rt = at("#forms/tree");
    let rows = |rt: &crate::common::Window| {
        inside(rt, "inputs/tree")
            .iter()
            .filter(|e| e.role == "treeitem" || e.role == "tree-item")
            .count()
    };
    if rows(&rt) == 0 {
        let open = inside(&rt, "inputs/tree")
            .into_iter()
            .find(|e| e.focusable)
            .expect("no control");
        push(&mut rt, &open.path);
    }
    let first = rows(&rt);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Right);
    push(&mut rt, "inputs/tree/deliver");
    assert!(
        rows(&rt) > first,
        "the contents of the folder do not arrive"
    );
}

/// `GAL-046`: the separators of the price can be German or English.
#[test]
fn gal046_the_price_takes_other_separators() {
    let mut rt = at("#forms/number");
    write(&mut rt, "inputs/price", "1234.5");
    press(&mut rt, Key::Enter);
    let english = crate::common::value_of(&rt, "inputs/price");
    let choices: Vec<ElementInfo> = inside(&rt, "inputs/separators")
        .into_iter()
        .filter(|e| e.focusable)
        .collect();
    let other = choices
        .iter()
        .find(|e| format!("{:?} {:?}", e.accessible_name, e.text).contains("German"));
    match other {
        Some(german) => push(&mut rt, &german.path.clone()),
        None => choose(&mut rt, "Separators", "German"),
    }
    let german = crate::common::value_of(&rt, "inputs/price");
    assert!(
        english.contains('.') && german.contains(','),
        "{english} and {german}"
    );
}
