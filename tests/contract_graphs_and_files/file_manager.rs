//! `file-manager@v1`: the entries of a folder, the check of names, and the view that asks the host for
//! every change.

use rune_kit_extended::model::base::{Applied, Id, Loadable, RequestId};
use rune_kit_extended::model::viewers::{FileEntry, FileList, FileNameFault, FileOrder};
use rune_kit_extended::rune::{ElementInfo, Pixels, Runtime};
use rune_kit_extended::view::files::{FileManager, FileManagerEvent, FileManagerState};
use rune_kit_extended::view::messages::{FileManagerMessages, Messages};
use rune_kit_extended::view::patterns::Crumb;

use crate::support::{press, press_with, settle, type_text};
use crate::tools::*;

/// Two folders and four files, in no order.
fn entries() -> Vec<FileEntry> {
    vec![
        FileEntry::file("zeta", "zeta.txt", 50).changed(3, "Monday"),
        FileEntry::file("ten", "note 10.txt", 900).changed(1, "Friday"),
        FileEntry::folder("pics", "Pictures").changed(9, "Sunday"),
        FileEntry::file("two", "Note 2.txt", 300).changed(4, "Tuesday"),
        FileEntry::folder("docs", "documents").changed(2, "Saturday"),
        FileEntry::file("alpha", "Alpha.txt", 7_000)
            .changed(2, "Thursday")
            .read_only(),
    ]
}

fn order(list: &FileList) -> Vec<&str> {
    list.entries()
        .iter()
        .map(|entry| entry.id.as_str())
        .collect()
}

fn chosen(list: &FileList) -> Vec<String> {
    let mut all: Vec<String> = list
        .chosen()
        .iter()
        .map(|e| e.id.as_str().to_owned())
        .collect();
    all.sort();
    all
}

/// `FLM-001`: folders first; names without regard to capitals and with numbers as numbers; by name,
/// size and time in both directions.
#[test]
fn flm001_entries_have_an_order() {
    let mut list = FileList::new(entries()).unwrap();
    list.set_order(FileOrder::Name, false);
    assert_eq!(
        order(&list),
        ["docs", "pics", "alpha", "two", "ten", "zeta"]
    );
    list.set_order(FileOrder::Name, true);
    assert_eq!(
        order(&list),
        ["pics", "docs", "zeta", "ten", "two", "alpha"]
    );
    // 50, 300, 900 and 7,000 bytes; folders have no size.
    list.set_order(FileOrder::Size, false);
    assert_eq!(order(&list)[2..], ["zeta", "two", "ten", "alpha"]);
    list.set_order(FileOrder::Size, true);
    assert_eq!(order(&list)[2..], ["alpha", "ten", "two", "zeta"]);
    list.set_order(FileOrder::Changed, false);
    assert_eq!(
        order(&list),
        ["docs", "pics", "ten", "alpha", "zeta", "two"]
    );
    list.set_order(FileOrder::Changed, true);
    assert_eq!(
        order(&list),
        ["pics", "docs", "two", "zeta", "alpha", "ten"]
    );
}

/// `FLM-002`: one, several, a range or all are chosen, and the choice stays with the entries when they
/// are renamed or ordered anew.
#[test]
fn flm002_the_choice_stays_with_the_entries() {
    let mut list = FileList::new(entries()).unwrap();
    list.set_order(FileOrder::Name, false);
    let at = |list: &FileList, name: &str| list.place(&id(name)).unwrap();
    list.choose(at(&list, "alpha"));
    assert_eq!(chosen(&list), ["alpha"]);
    list.toggle(at(&list, "zeta"));
    assert_eq!(chosen(&list), ["alpha", "zeta"]);
    list.toggle(at(&list, "alpha"));
    assert_eq!(chosen(&list), ["zeta"]);
    list.choose(at(&list, "alpha"));
    list.choose_to(at(&list, "ten"));
    assert_eq!(chosen(&list), ["alpha", "ten", "two"]);
    list.set_order(FileOrder::Size, true);
    assert_eq!(chosen(&list), ["alpha", "ten", "two"]);
    let mut renamed = entries();
    renamed[1].name = "zz last.txt".into();
    list.replace(renamed).unwrap();
    assert_eq!(chosen(&list), ["alpha", "ten", "two"]);
    assert!(list.is_chosen(&id("ten")) && !list.is_chosen(&id("zeta")));
    list.choose_all();
    assert_eq!(list.chosen().len(), 6);
    list.choose_none();
    assert!(list.chosen().is_empty());
}

/// `FLM-010`: names that no system takes are refused with their reason.
#[test]
fn flm010_bad_names_are_refused() {
    let list = FileList::new(entries()).unwrap();
    let check = |name: &str| list.check_name(name, None);
    assert!(check("") == Err(FileNameFault::Empty));
    for name in [
        ".",
        "..",
        "a/b",
        "a\\b",
        "a\u{0}b",
        "a\nb",
        "a\u{7f}b",
        "a\u{85}b",
        "a\u{202e}b",
        "a\u{200f}b",
        "a\u{2066}b",
        "a\u{2028}b",
        "a\u{2029}b",
    ] {
        assert!(check(name) == Err(FileNameFault::Sign), "{name:?}");
    }
    // 127 letters of two bytes and one of one byte are 255 bytes.
    let most = "ä".repeat(127) + "x";
    assert_eq!(check(&most).ok().as_deref(), Some(most.as_str()));
    assert!(check(&(most + "x")) == Err(FileNameFault::TooLong));
    assert!(check("ZETA.txt") == Err(FileNameFault::Taken));
    assert!(check("DOCUMENTS") == Err(FileNameFault::Taken));
    assert!(list.check_name("ZETA.txt", Some(&id("two"))) == Err(FileNameFault::Taken));
    assert_eq!(
        list.check_name("ZETA.txt", Some(&id("zeta")))
            .ok()
            .as_deref(),
        Some("ZETA.txt")
    );
    for name in [".hidden", "a b", "...", "naïve 漢.txt"] {
        assert!(check(name).is_ok(), "{name}");
    }
}

/// `FLM-011`: 200,000 entries are taken, one more and a doubled identity are refused.
#[test]
fn flm011_the_number_of_entries_is_limited() {
    let many = |count: usize| {
        FileList::new(
            (0..count)
                .map(|at| FileEntry::file(at.to_string(), at.to_string(), 1))
                .collect(),
        )
    };
    assert_eq!(limit(many(200_001)), "file_entries");
    let mut list = many(200_000).unwrap();
    let twice = vec![FileEntry::file("a", "a", 1), FileEntry::folder("a", "b")];
    assert_eq!(code(list.replace(twice.clone())), "duplicate_id");
    assert_eq!(list.entries().len(), 200_000);
    assert_eq!(code(FileList::new(twice)), "duplicate_id");
}

// The view

struct Desk {
    files: FileManagerState,
    events: Vec<FileManagerEvent>,
    picture: Option<Pixels>,
    touch: bool,
}

fn view(s: &Desk, _: &mut Cx<Desk>) -> El {
    let kit = kit().with_touch_controls(s.touch);
    let mut layer = Vec::new();
    let main = FileManager::new(
        "files",
        "Files",
        |s: &Desk| &s.files,
        |s: &mut Desk| &mut s.files,
    )
    .on_event(|s: &mut Desk, event, _| s.events.push(event))
    .pictures(|s: &Desk, entry: &Id| s.picture.as_ref().filter(|_| entry.as_str() == "zeta"))
    .build(s, &kit, &mut layer);
    with_layers(main, layer)
}

fn desk(data: Loadable<Vec<FileEntry>>, size: (f32, f32), touch: bool) -> Runtime<Desk> {
    let files = FileManagerState::new(Crumb::new(id("root"), "Home"), data).unwrap();
    start(
        Desk {
            files,
            events: Vec::new(),
            picture: None,
            touch,
        },
        view,
        size,
    )
}

fn window() -> Runtime<Desk> {
    desk(Loadable::Ready(entries()), (1000.0, 700.0), false)
}

fn text() -> FileManagerMessages {
    FileManagerMessages::default()
}

fn list(rt: &Runtime<Desk>) -> &FileList {
    rt.state.files.list().expect("the folder has loaded")
}

/// The line of an entry, by its name.
fn entry(rt: &Runtime<Desk>, name: &str) -> (f32, f32) {
    let shown = text_of(rt, name).unwrap_or_else(|| panic!("{name} does not show"));
    middle(shown.rect)
}

/// Gives the list the focus and sets its place to an entry.
fn go_to(rt: &mut Runtime<Desk>, name: &str) {
    let at = entry(rt, name);
    click_at(rt, at);
    assert_eq!(list(rt).current().map(|e| e.name.as_str()), Some(name));
}

fn dialog(rt: &Runtime<Desk>) -> Option<ElementInfo> {
    live(rt)
        .into_iter()
        .find(|e| e.role == "dialog" || e.role == "alertdialog")
}

/// Presses a button of the open question.
fn answer(rt: &mut Runtime<Desk>, name: &str) {
    let area = dialog(rt).expect("a question is open").rect;
    let inside = |e: &ElementInfo| {
        let (x, y) = middle(e.rect);
        x >= area[0] && x <= area[0] + area[2] && y >= area[1] && y <= area[1] + area[3]
    };
    let found = rt.find_all_by_role("button", name).into_iter().find(inside);
    let at = middle(
        found
            .unwrap_or_else(|| panic!("the question has no button {name}"))
            .rect,
    );
    click_at(rt, at);
}

fn ids(all: &[Id]) -> Vec<&str> {
    let mut all: Vec<&str> = all.iter().map(Id::as_str).collect();
    all.sort_unstable();
    all
}

fn last_request(rt: &Runtime<Desk>) -> RequestId {
    match rt.state.events.last().expect("an event") {
        FileManagerEvent::OpenFolder { request, .. }
        | FileManagerEvent::CreateFolder { request, .. }
        | FileManagerEvent::Rename { request, .. }
        | FileManagerEvent::Move { request, .. }
        | FileManagerEvent::Delete { request, .. } => *request,
        _ => panic!("an event with a request"),
    }
}

fn inside_docs() -> Vec<FileEntry> {
    vec![
        FileEntry::file("plan", "Plan.txt", 10),
        FileEntry::folder("old", "Old"),
    ]
}

/// Opens the folder of documents and gives the answer of the host.
fn open_docs(rt: &mut Runtime<Desk>) {
    go_to(rt, "documents");
    press(rt, Key::Enter);
    let request = last_request(rt);
    let done = rt
        .state
        .files
        .show(request, Loadable::Ready(inside_docs()))
        .unwrap();
    assert!(done == Applied::Accepted);
    settle(rt);
}

/// `FLM-001`: the user orders by name, size and time, and a second press turns the direction.
#[test]
fn flm001_the_user_orders_the_entries() {
    let mut rt = window();
    for (word, wanted) in [
        (text().size, FileOrder::Size),
        (text().changed, FileOrder::Changed),
        (text().name, FileOrder::Name),
    ] {
        let mut ways = Vec::new();
        for _ in 0..2 {
            let found = live(&rt).into_iter().find(|e| {
                let control = e.role == "button" || e.role == "columnheader";
                let named = e.accessible_name.as_deref().unwrap_or("");
                // "Rename" holds the word "name" too.
                let other = named == text().rename || named == text().new_folder;
                control
                    && e.focusable
                    && !other
                    && named.to_lowercase().contains(&word.to_lowercase())
            });
            let at = middle(
                found
                    .unwrap_or_else(|| panic!("no control to order by {word}"))
                    .rect,
            );
            click_at(&mut rt, at);
            let (order, descending) = rt.state.files.order();
            assert!(order == wanted, "ordered by {word}");
            ways.push(descending);
        }
        assert_ne!(ways[0], ways[1], "both directions of {word}");
    }
}

/// `FLM-002`, `FLM-040`, FJ2.1: the keyboard goes to entries and chooses one, several, a range and all.
#[test]
fn flm040_the_keyboard_goes_and_chooses() {
    let mut rt = window();
    go_to(&mut rt, "Alpha.txt");
    for (key, wanted) in [
        (Key::Down, 3),
        (Key::Up, 2),
        (Key::Home, 0),
        (Key::End, 5),
        (Key::PageUp, 0),
        (Key::PageDown, 5),
    ] {
        press(&mut rt, key);
        assert_eq!(list(&rt).cursor(), wanted);
    }
    command(&mut rt, 'a', false);
    assert_eq!(chosen(list(&rt)).len(), 6);
    go_to(&mut rt, "Alpha.txt");
    press_with(&mut rt, Key::Down, SHIFT);
    press_with(&mut rt, Key::Down, SHIFT);
    assert_eq!(chosen(list(&rt)), ["alpha", "ten", "two"]);
    let before = list(&rt).is_chosen(&id("ten"));
    press(&mut rt, letter(" "));
    assert_ne!(
        list(&rt).is_chosen(&id("ten")),
        before,
        "Space chooses or gives free"
    );
    assert!(rt.state.events.is_empty());
}

/// `FLM-003`: typed letters lead to the next entry that starts with them.
#[test]
fn flm003_typed_letters_lead_to_an_entry() {
    let mut rt = window();
    go_to(&mut rt, "Alpha.txt");
    for (typed, wanted) in [
        ("z", "zeta.txt"),
        ("P", "Pictures"),
        ("nO", "Note 2.txt"),
        ("D", "documents"),
    ] {
        // Letters after a pause begin a new word.
        rt.frame(3.0);
        type_text(&mut rt, typed);
        assert_eq!(
            list(&rt).current().map(|e| e.name.as_str()),
            Some(wanted),
            "{typed}"
        );
        rt.frame(3.0);
    }
    // The same letter after a pause goes on to the next entry with it.
    go_to(&mut rt, "Alpha.txt");
    for wanted in ["Note 2.txt", "note 10.txt"] {
        rt.frame(3.0);
        type_text(&mut rt, "n");
        assert_eq!(list(&rt).current().map(|e| e.name.as_str()), Some(wanted));
    }
}

/// `FLM-004`: the user changes between rows and tiles, and tiles show the picture of the host.
#[test]
fn flm004_tiles_show_pictures() {
    let mut rt = window();
    let red = [230, 10, 20, 255].repeat(64 * 64);
    rt.state.picture = Some(Pixels::from_rgba(64, 64, red));
    settle(&mut rt);
    let count = |rt: &mut Runtime<Desk>| {
        let all = picture(rt, 1000, 700);
        all.iter()
            .filter(|c| c[0] > 200 && c[1] < 60 && c[2] < 70)
            .count()
    };
    let rows = entry(&rt, "zeta.txt").1 - entry(&rt, "Note 2.txt").1;
    assert!(rows > 0.0, "one below the other");
    let found = live(&rt).into_iter().find(|e| {
        e.accessible_name.as_deref() == Some(text().layout_tiles.as_str()) && e.focusable
    });
    let at = middle(found.expect("a control for tiles").rect);
    click_at(&mut rt, at);
    assert!(rt.state.files.tiles());
    assert!(count(&mut rt) > 400, "the picture shows");
    let (two, ten) = (entry(&rt, "Note 2.txt"), entry(&rt, "note 10.txt"));
    assert!(
        close(two.1, ten.1, 20.0) || two.0 > ten.0,
        "tiles stand side by side"
    );
}

/// `FLM-020`, FJ1.1: a folder is asked for with a request, late answers change nothing, and the path
/// leads back. A file is only reported.
#[test]
fn flm020_folders_open_with_a_request() {
    let mut rt = window();
    let at = entry(&rt, "documents");
    double_at(&mut rt, at);
    let [FileManagerEvent::OpenFolder { request, folder }] = &rt.state.events[..] else {
        panic!("{:?}", rt.state.events)
    };
    assert_eq!(folder.as_str(), "docs");
    let request = *request;
    let other = RequestId(request.0 + 1_000);
    let late = rt.state.files.show(other, Loadable::Ready(vec![])).unwrap();
    assert!(late == Applied::Stale);
    assert!(
        rt.state
            .files
            .list()
            .is_none_or(|list| !list.entries().is_empty())
    );
    let done = rt
        .state
        .files
        .show(request, Loadable::Ready(inside_docs()))
        .unwrap();
    assert!(done == Applied::Accepted);
    settle(&mut rt);
    assert!(text_of(&rt, "Plan.txt").is_some() && text_of(&rt, "zeta.txt").is_none());
    assert_eq!(rt.state.files.folder().as_str(), "docs");
    assert_eq!(rt.state.files.path().len(), 2);
    let at = entry(&rt, "Plan.txt");
    double_at(&mut rt, at);
    assert!(
        matches!(rt.state.events.last(), Some(FileManagerEvent::OpenFile(file)) if file.as_str() == "plan")
    );
    let home = live(&rt).into_iter().find(|e| {
        e.focusable
            && e.accessible_name
                .as_deref()
                .is_some_and(|name| name.contains("Home"))
    });
    click_at(&mut rt, middle(home.expect("a part of the path").rect));
    assert!(
        matches!(rt.state.events.last(), Some(FileManagerEvent::OpenFolder { folder, .. }) if folder.as_str() == "root")
    );
}

/// Gives the selected entry another name by the keyboard, and returns the event for it.
fn rename(rt: &mut Runtime<Desk>, name: &str, to: &str) {
    go_to(rt, name);
    press(rt, Key::Function(2));
    write_name(rt, to);
    press(rt, Key::Enter);
}

/// Writes into the field that is open for a name.
fn write_name(rt: &mut Runtime<Desk>, name: &str) {
    let field = live(rt)
        .into_iter()
        .find(|e| e.role == "textbox" && e.focused);
    assert!(field.is_some(), "the field for the name has the focus");
    command(rt, 'a', false);
    type_text(rt, name);
}

/// `FLM-020`, `FLM-021`, `FLM-040`: a new name is asked for; while that is open nothing else starts;
/// the reason of a refusal shows and the entries stay; a late answer is stale.
#[test]
fn flm021_one_change_at_a_time() {
    let mut rt = window();
    rename(&mut rt, "zeta.txt", "Omega.txt");
    assert!(
        matches!(&rt.state.events[..], [FileManagerEvent::Rename { entry, name, .. }]
        if entry.as_str() == "zeta" && name == "Omega.txt")
    );
    assert!(rt.state.files.is_changing());
    let request = last_request(&rt);
    for key in [Key::Delete, Key::Function(2)] {
        press(&mut rt, key);
        assert!(dialog(&rt).is_none(), "no other change starts");
    }
    command(&mut rt, 'x', false);
    command(&mut rt, 'v', false);
    assert_eq!(rt.state.events.len(), 1);
    let late = rt
        .state
        .files
        .finish(RequestId(request.0 + 7), Ok(vec![]))
        .unwrap();
    assert!(late == Applied::Stale && rt.state.files.is_changing());
    assert_eq!(list(&rt).entries().len(), 6);
    let done = rt
        .state
        .files
        .finish(request, Err("The disk is full".into()))
        .unwrap();
    assert!(done == Applied::Accepted && !rt.state.files.is_changing());
    settle(&mut rt);
    assert!(says(&mut rt, "The disk is full"));
    assert!(text_of(&rt, "zeta.txt").is_some() && list(&rt).entries().len() == 6);
    press(&mut rt, Key::Escape);
    rename(&mut rt, "zeta.txt", "Omega.txt");
    let request = last_request(&rt);
    let mut renamed = entries();
    renamed[0].name = "Omega.txt".into();
    assert!(rt.state.files.finish(request, Ok(renamed)).unwrap() == Applied::Accepted);
    settle(&mut rt);
    assert!(text_of(&rt, "Omega.txt").is_some() && text_of(&rt, "zeta.txt").is_none());
    assert!(rt.state.files.finish(request, Ok(vec![])).unwrap() == Applied::Stale);
}

/// `FLM-010`, FJ4.1: a taken name is refused at the field; the next one makes the folder.
#[test]
fn flm010_a_taken_name_is_told_at_the_field() {
    let mut rt = window();
    press_named(&mut rt, "button", &text().new_folder);
    write_name(&mut rt, "PICTURES");
    answer(&mut rt, &text().create);
    assert!(rt.state.events.is_empty());
    assert!(tells(&mut rt, &text().fault_taken));
    let area = dialog(&rt).expect("the question stays open").rect;
    let field = live(&rt).into_iter().find(|e| e.role == "textbox").unwrap();
    assert!(field.rect[1] >= area[1] && field.rect[1] <= area[1] + area[3]);
    click_at(&mut rt, middle(field.rect));
    write_name(&mut rt, "Music");
    answer(&mut rt, &text().create);
    assert!(
        matches!(&rt.state.events[..], [FileManagerEvent::CreateFolder { folder, name, .. }]
        if folder.as_str() == "root" && name == "Music")
    );
}

/// `FLM-010`: each reason for which a name is refused shows with the field, and nothing is reported.
#[test]
fn flm010_each_reason_shows_at_the_field() {
    let list = FileList::new(entries()).unwrap();
    for name in ["..", "a/b", "a\\b", &"x".repeat(256)] {
        assert!(list.check_name(name, None).is_err(), "{name}");
        let mut rt = window();
        press_named(&mut rt, "button", &text().new_folder);
        write_name(&mut rt, "Music");
        let before = words(&mut rt);
        write_name(&mut rt, name);
        answer(&mut rt, &text().create);
        assert!(rt.state.events.is_empty(), "{name}");
        let area = dialog(&rt).expect("the question stays open").rect;
        // A sentence that was not there, within the question and not the name itself.
        let reason = live(&rt).into_iter().any(|e| {
            let (x, y) = middle(e.rect);
            let within =
                x >= area[0] && x <= area[0] + area[2] && y >= area[1] && y <= area[1] + area[3];
            let new =
                |text: &str| !text.is_empty() && text != name && !before.iter().any(|b| b == text);
            within && e.text.as_deref().is_some_and(new)
        });
        assert!(reason, "no reason for {name}");
    }
}

/// `FLM-040`: after each question the focus is back in the list, also when it was answered.
#[test]
fn flm040_the_focus_returns_after_each_question() {
    let back = |rt: &mut Runtime<Desk>, question: &str| {
        assert!(dialog(rt).is_none(), "{question} is closed");
        press(rt, Key::End);
        let last = list(rt).entries().len() - 1;
        assert_eq!(list(rt).cursor(), last, "after {question}");
        press(rt, Key::Home);
        assert_eq!(list(rt).cursor(), 0, "after {question}");
    };
    let mut rt = window();
    go_to(&mut rt, "zeta.txt");
    press_named(&mut rt, "button", &text().new_folder);
    write_name(&mut rt, "Music");
    answer(&mut rt, &text().create);
    let request = last_request(&rt);
    let mut more = entries();
    more.push(FileEntry::folder("music", "Music"));
    assert!(rt.state.files.finish(request, Ok(more)).unwrap() == Applied::Accepted);
    settle(&mut rt);
    back(&mut rt, "a new folder");
    let mut rt = window();
    rename(&mut rt, "zeta.txt", "Omega.txt");
    let request = last_request(&rt);
    let mut renamed = entries();
    renamed[0].name = "Omega.txt".into();
    assert!(rt.state.files.finish(request, Ok(renamed)).unwrap() == Applied::Accepted);
    settle(&mut rt);
    back(&mut rt, "another name");
    let mut rt = window();
    go_to(&mut rt, "zeta.txt");
    press(&mut rt, Key::Delete);
    answer(&mut rt, &text().delete);
    let request = last_request(&rt);
    let left = entries()[1..].to_vec();
    assert!(rt.state.files.finish(request, Ok(left)).unwrap() == Applied::Accepted);
    settle(&mut rt);
    back(&mut rt, "deleting");
}

/// `FLM-040`: Ctrl as well as Cmd with A, X and V choose all, take and move here.
#[test]
fn flm040_both_keys_choose_take_and_move() {
    for mac in [false, true] {
        let mut rt = window();
        go_to(&mut rt, "zeta.txt");
        command_on(&mut rt, mac, 'a', false);
        assert_eq!(chosen(list(&rt)).len(), 6, "on a Mac: {mac}");
        go_to(&mut rt, "zeta.txt");
        command_on(&mut rt, mac, 'x', false);
        open_docs(&mut rt);
        let at = entry(&rt, "Plan.txt");
        click_at(&mut rt, at);
        command_on(&mut rt, mac, 'v', false);
        assert!(
            matches!(rt.state.events.last(), Some(FileManagerEvent::Move { entries, folder, .. })
            if ids(entries) == ["zeta"] && folder.as_str() == "docs"),
            "on a Mac: {mac}"
        );
    }
}

/// `FLM-022`: a folder does not move into itself or into what it holds.
#[test]
fn flm022_a_folder_does_not_move_into_itself() {
    let mut rt = window();
    go_to(&mut rt, "documents");
    command(&mut rt, 'x', false);
    open_docs(&mut rt);
    let count = rt.state.events.len();
    command(&mut rt, 'v', false);
    assert_eq!(rt.state.events.len(), count, "not into itself");
    let old = text_of(&rt, "Old").map(|e| middle(e.rect)).unwrap();
    click_at(&mut rt, old);
    press(&mut rt, Key::Enter);
    let request = last_request(&rt);
    let deep = vec![FileEntry::file("deep", "Deep.txt", 1)];
    assert!(rt.state.files.show(request, Loadable::Ready(deep)).unwrap() == Applied::Accepted);
    settle(&mut rt);
    let at = entry(&rt, "Deep.txt");
    click_at(&mut rt, at);
    let count = rt.state.events.len();
    command(&mut rt, 'v', false);
    assert_eq!(rt.state.events.len(), count, "not into what it holds");
}

/// `FLM-023`, FJ5.1: deleting asks first, with the name or the number; Cancel and Escape report nothing.
#[test]
fn flm023_deleting_asks_first() {
    let mut rt = window();
    go_to(&mut rt, "zeta.txt");
    press(&mut rt, Key::Delete);
    assert!(dialog(&rt).is_some());
    let area = dialog(&rt).unwrap().rect;
    let inside = |rt: &Runtime<Desk>, words: &str| {
        live(rt).into_iter().any(|e| {
            let (x, y) = middle(e.rect);
            let within =
                x >= area[0] && x <= area[0] + area[2] && y >= area[1] && y <= area[1] + area[3];
            within && e.text.as_deref().is_some_and(|text| text.contains(words))
        })
    };
    assert!(inside(&rt, "zeta.txt"), "the name of the single entry");
    answer(&mut rt, &text().cancel);
    assert!(dialog(&rt).is_none() && rt.state.events.is_empty());
    // `FLM-040`: the focus is back in the list.
    press(&mut rt, Key::Home);
    assert_eq!(list(&rt).cursor(), 0);
    go_to(&mut rt, "Note 2.txt");
    press_with(&mut rt, Key::Down, SHIFT);
    press_with(&mut rt, Key::Down, SHIFT);
    press(&mut rt, Key::Delete);
    assert!(inside(&rt, "3"), "the number of several entries");
    press(&mut rt, Key::Escape);
    assert!(dialog(&rt).is_none() && rt.state.events.is_empty());
    press(&mut rt, Key::Delete);
    answer(&mut rt, &text().delete);
    let [FileManagerEvent::Delete { entries, .. }] = &rt.state.events[..] else {
        panic!("one event")
    };
    assert_eq!(ids(entries), ["ten", "two", "zeta"]);
}

/// `FLM-024`, FJ3.1: two chosen entries are dragged onto a folder, and one onto a part of the path.
#[test]
fn flm024_entries_move_by_drag() {
    let mut rt = window();
    go_to(&mut rt, "Note 2.txt");
    press_with(&mut rt, Key::Down, SHIFT);
    let (from, to) = (entry(&rt, "Note 2.txt"), entry(&rt, "Pictures"));
    drag(&mut rt, from, to);
    let [
        FileManagerEvent::Move {
            entries, folder, ..
        },
    ] = &rt.state.events[..]
    else {
        panic!("{:?}", rt.state.events)
    };
    assert_eq!(
        (ids(entries), folder.as_str()),
        (vec!["ten", "two"], "pics")
    );
    let mut rt = window();
    open_docs(&mut rt);
    let home = live(&rt).into_iter().find(|e| {
        e.focusable
            && e.accessible_name
                .as_deref()
                .is_some_and(|name| name.contains("Home"))
    });
    let from = entry(&rt, "Plan.txt");
    drag(&mut rt, from, middle(home.unwrap().rect));
    assert!(
        matches!(rt.state.events.last(), Some(FileManagerEvent::Move { entries, folder, .. })
        if ids(entries) == ["plan"] && folder.as_str() == "root")
    );
}

/// `FLM-024`, `FLM-040`, FJ2.1: entries move with buttons and with keys: taken here, put there.
#[test]
fn flm024_entries_move_without_a_drag() {
    for keys in [true, false] {
        let mut rt = window();
        go_to(&mut rt, "zeta.txt");
        if keys {
            command(&mut rt, 'x', false);
        } else {
            press_named(&mut rt, "button", &text().take);
        }
        open_docs(&mut rt);
        if keys {
            let at = entry(&rt, "Plan.txt");
            click_at(&mut rt, at);
            command(&mut rt, 'v', false);
        } else {
            press_named(&mut rt, "button", &text().put);
        }
        assert!(
            matches!(rt.state.events.last(), Some(FileManagerEvent::Move { entries, folder, .. })
            if ids(entries) == ["zeta"] && folder.as_str() == "docs"),
            "{:?}",
            rt.state.events
        );
    }
}

/// `FLM-024`: what was deleted no longer waits to move.
#[test]
fn flm024_deleted_entries_wait_no_longer() {
    let mut rt = window();
    go_to(&mut rt, "zeta.txt");
    command(&mut rt, 'x', false);
    press(&mut rt, Key::Delete);
    answer(&mut rt, &text().delete);
    let request = last_request(&rt);
    let left = entries()[1..].to_vec();
    assert!(rt.state.files.finish(request, Ok(left)).unwrap() == Applied::Accepted);
    settle(&mut rt);
    open_docs(&mut rt);
    let at = entry(&rt, "Plan.txt");
    click_at(&mut rt, at);
    command(&mut rt, 'v', false);
    let moved = |event: &FileManagerEvent| matches!(event, FileManagerEvent::Move { .. });
    assert!(!rt.state.events.iter().any(moved));
}

/// `FLM-025`: what is read only is not renamed, moved or deleted, also not among others.
#[test]
fn flm025_read_only_entries_stay() {
    let mut rt = window();
    go_to(&mut rt, "Alpha.txt");
    press(&mut rt, Key::Function(2));
    assert!(!live(&rt).iter().any(|e| e.role == "textbox" && e.focused));
    press(&mut rt, Key::Delete);
    assert!(dialog(&rt).is_none());
    let (from, to) = (entry(&rt, "Alpha.txt"), entry(&rt, "Pictures"));
    drag(&mut rt, from, to);
    assert!(rt.state.events.is_empty());
    go_to(&mut rt, "Alpha.txt");
    press_with(&mut rt, Key::Down, SHIFT);
    press(&mut rt, Key::Delete);
    if dialog(&rt).is_some() {
        answer(&mut rt, &text().delete);
    }
    for event in &rt.state.events {
        let FileManagerEvent::Delete { entries, .. } = event else {
            panic!("only deleting")
        };
        assert!(!ids(entries).contains(&"alpha"));
    }
}

/// `FLM-030`: of 50,000 entries fewer than 2,000 elements are built, in rows and in tiles.
#[test]
fn flm030_only_entries_in_view_are_built() {
    let many = (0..50_000).map(|at| FileEntry::file(at.to_string(), format!("File {at}"), 1));
    let mut rt = desk(Loadable::Ready(many.collect()), (1000.0, 700.0), false);
    assert!(text_of(&rt, "File 0").is_some());
    assert!(live(&rt).len() < 2_000, "{} elements", live(&rt).len());
    rt.state.files.set_tiles(true);
    settle(&mut rt);
    assert!(live(&rt).len() < 2_000, "{} elements", live(&rt).len());
}

/// `FLM-031`: size and time stand beside the name in a wide window and below it under 600 points.
#[test]
fn flm031_narrow_rows_have_two_lines() {
    let places = |width: f32| {
        let rt = desk(Loadable::Ready(entries()), (width, 700.0), false);
        let time = live(&rt).into_iter().find(|e| {
            e.text
                .as_deref()
                .is_some_and(|text| text.contains("Monday"))
        });
        let name = text_of(&rt, "zeta.txt").unwrap().rect;
        (name, time.expect("the time of the entry").rect)
    };
    let (name, time) = places(1000.0);
    assert!(close(middle(name).1, middle(time).1, 4.0) && time[0] >= name[0] + name[2]);
    let (name, time) = places(600.0);
    assert!(close(middle(name).1, middle(time).1, 4.0), "at 600 points");
    for width in [599.0, 590.0, 400.0] {
        let (name, time) = places(width);
        assert!(time[1] >= name[1] + name[3] - 4.0, "{name:?} {time:?}");
    }
}

/// `FLM-031`: everything fits into 360 points, and touch controls are 44 points high and wide.
#[test]
fn flm031_everything_fits_a_phone() {
    for tiles in [false, true] {
        let mut rt = desk(Loadable::Ready(entries()), (360.0, 700.0), true);
        rt.state.files.set_tiles(tiles);
        settle(&mut rt);
        assert_fits(&rt, 360.0);
        assert_touch(&rt);
        go_to(&mut rt, "zeta.txt");
        press(&mut rt, Key::Delete);
        let area = dialog(&rt).expect("the question").rect;
        assert!(area[0] >= 0.0 && area[0] + area[2] <= 360.5, "{area:?}");
        assert_touch(&rt);
    }
}

/// `FLM-040`: the list is one stop of the Tab key, and Backspace goes up.
#[test]
fn flm040_the_list_is_one_stop() {
    let mut rt = window();
    go_to(&mut rt, "Alpha.txt");
    press(&mut rt, Key::Tab);
    assert_eq!(list(&rt).cursor(), 2);
    press(&mut rt, Key::Down);
    assert_eq!(list(&rt).cursor(), 2, "the focus has left the list");
    open_docs(&mut rt);
    let at = entry(&rt, "Plan.txt");
    click_at(&mut rt, at);
    press(&mut rt, Key::Backspace);
    assert!(
        matches!(rt.state.events.last(), Some(FileManagerEvent::OpenFolder { folder, .. })
        if folder.as_str() == "root")
    );
}

/// `FLM-041`: a folder shows that it loads, is empty or failed, with the reason and a new try.
#[test]
fn flm041_a_folder_shows_its_state() {
    let size = (1000.0, 700.0);
    let mut rt = desk(Loadable::Loading, size, false);
    assert!(says(&mut rt, &Messages::default().loading));
    for data in [Loadable::Empty, Loadable::Ready(vec![])] {
        let mut rt = desk(data, size, false);
        assert!(says(&mut rt, &text().empty));
    }
    let mut rt = desk(Loadable::Failed("No rights here".into()), size, false);
    assert!(says(&mut rt, "No rights here"));
    press_named(&mut rt, "button", &text().again);
    let [FileManagerEvent::OpenFolder { request, folder }] = &rt.state.events[..] else {
        panic!("the folder is asked for again")
    };
    assert_eq!(folder.as_str(), "root");
    let request = *request;
    assert!(
        rt.state
            .files
            .show(request, Loadable::Ready(entries()))
            .unwrap()
            == Applied::Accepted
    );
    settle(&mut rt);
    assert!(text_of(&rt, "zeta.txt").is_some());
}
