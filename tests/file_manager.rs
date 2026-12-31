//! Tests of the file manager (`docs/specs/file-manager`).

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]

#[path = "support/viewer.rs"]
mod viewer;

use std::collections::BTreeMap;

use rune_kit_extended::model::base::{Applied, Id, Loadable, RequestId};
use rune_kit_extended::model::viewers::{FileEntry, FileOrder};
use rune_kit_extended::rune::{Cx, El, Key, Mods, Pixels, Runtime};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::files::{FileManager, FileManagerEvent, FileManagerState};
use rune_kit_extended::view::patterns::Crumb;
use rune_kit_extended::view::tokens::Design;
use viewer::{
    Host, click, focused, has, letters, names, page, pictures, press, press_with, quarters, rect,
    run, settle, spacing, tab_to,
};

/// A host with its files in memory.
struct App {
    kit: Kit,
    size: (f32, f32),
    folders: BTreeMap<String, Vec<FileEntry>>,
    files: FileManagerState,
    photo: Pixels,
    log: Vec<String>,
    /// Whether the host answers at once.
    answers: bool,
    refuses: Option<String>,
    open: Vec<RequestId>,
}

impl Host for App {
    fn kit(&mut self) -> &mut Kit {
        &mut self.kit
    }

    fn size(&mut self) -> &mut (f32, f32) {
        &mut self.size
    }
}

impl App {
    fn change(&mut self, request: RequestId) {
        self.open.push(request);
        if !self.answers {
            return;
        }
        let result = match &self.refuses {
            Some(reason) => Err(reason.clone()),
            None => Ok(self.folders[self.files.folder().as_str()].clone()),
        };
        let applied = self.files.finish(request, result).unwrap();
        assert_eq!(applied, Applied::Accepted);
    }

    fn event(&mut self, event: FileManagerEvent) {
        match event {
            FileManagerEvent::OpenFolder { request, folder } => {
                self.log.push(format!("folder {folder}"));
                self.open.push(request);
                if self.answers {
                    let entries = self.folders.get(folder.as_str()).cloned();
                    let entries = entries.map_or(Loadable::Empty, Loadable::Ready);
                    let _ = self.files.show(request, entries).unwrap();
                }
            }
            FileManagerEvent::OpenFile(id) => self.log.push(format!("file {id}")),
            FileManagerEvent::CreateFolder {
                request,
                folder,
                name,
            } => {
                self.log.push(format!("create {name} in {folder}"));
                let entries = self.folders.entry(folder.to_string()).or_default();
                entries.push(FileEntry::folder(format!("new-{name}"), name));
                self.change(request);
            }
            FileManagerEvent::Rename {
                request,
                entry,
                name,
            } => {
                self.log.push(format!("rename {entry} to {name}"));
                for entries in self.folders.values_mut() {
                    entries
                        .iter_mut()
                        .filter(|e| e.id == entry)
                        .for_each(|e| e.name.clone_from(&name));
                }
                self.change(request);
            }
            FileManagerEvent::Move {
                request,
                entries,
                folder,
            } => {
                self.log.push(format!("move {} to {folder}", entries.len()));
                let mut moved = Vec::new();
                for all in self.folders.values_mut() {
                    moved.extend(all.extract_if(.., |e| entries.contains(&e.id)));
                }
                self.folders
                    .entry(folder.to_string())
                    .or_default()
                    .extend(moved);
                self.change(request);
            }
            FileManagerEvent::Delete { request, entries } => {
                self.log.push(format!("delete {}", entries.len()));
                for all in self.folders.values_mut() {
                    all.retain(|e| !entries.contains(&e.id));
                }
                self.change(request);
            }
            _ => {}
        }
    }
}

fn app() -> App {
    let root = vec![
        FileEntry::folder("plans", "Plans").changed(40, "12 May 2026"),
        FileEntry::folder("photos", "Photos").changed(50, "14 May 2026"),
        FileEntry::file("offer", "Offer 10.pdf", 48_200).changed(30, "11 May 2026"),
        FileEntry::file("offer9", "Offer 9.pdf", 51_000).changed(20, "9 May 2026"),
        FileEntry::file("site", "Site from the north.jpg", 12_400_000).changed(10, "2 May 2026"),
        FileEntry::file("contract", "Contract.pdf", 812_000)
            .changed(5, "2 April 2026")
            .read_only(),
    ];
    let photos = vec![FileEntry::file("p1", "Roof.png", 900)];
    let files = FileManagerState::new(
        Crumb {
            id: Id::new("root"),
            label: "Project".into(),
        },
        Loadable::Ready(root.clone()),
    );
    App {
        kit: Kit::neutral(false),
        size: (900.0, 560.0),
        folders: [("root", root), ("photos", photos), ("plans", vec![])]
            .map(|(id, entries)| (id.to_owned(), entries))
            .into(),
        files: files.unwrap(),
        photo: quarters(120, 80),
        log: vec![],
        answers: true,
        refuses: None,
        open: vec![],
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut layer = Vec::new();
    let manager = FileManager::new(
        "f",
        "Files of the project",
        |a: &App| &a.files,
        |a: &mut App| &mut a.files,
    )
    .on_event(|a, event, _| a.event(event))
    .pictures(|a, id| (id.as_str() == "site").then_some(&a.photo))
    .build(app, &app.kit, &mut layer);
    page(&app.kit, app.size, manager, layer)
}

fn order(rt: &mut Runtime<App>) -> Vec<String> {
    let first = |name: String| name.split(',').next().unwrap_or_default().to_owned();
    names(rt, "list-box-option")
        .into_iter()
        .map(first)
        .collect()
}

fn double(rt: &mut Runtime<App>, key: &str) {
    let [x, y, w, h] = rect(rt, key);
    for _ in 0..2 {
        rt.pointer_move(x + w / 2.0, y + h / 2.0);
        rt.pointer_down(x + w / 2.0, y + h / 2.0);
        rt.pointer_up(x + w / 2.0, y + h / 2.0);
        rt.frame(1.0 / 60.0);
    }
    settle(rt);
}

fn shift() -> Mods {
    Mods {
        shift: true,
        ..Mods::default()
    }
}

#[test]
fn fj1_a_person_goes_through_folders_and_opens_a_file() {
    let mut rt = run(app(), view);
    let want = [
        "Photos",
        "Plans",
        "Contract.pdf",
        "Offer 9.pdf",
        "Offer 10.pdf",
        "Site from the north.jpg",
    ];
    assert_eq!(order(&mut rt), want);
    double(&mut rt, "f/entry/photos");
    assert_eq!(order(&mut rt), ["Roof.png"]);
    double(&mut rt, "f/entry/p1");
    click(&mut rt, "f/path/crumb/root");
    assert_eq!(rt.state.log, ["folder photos", "file p1", "folder root"]);
    double(&mut rt, "f/entry/plans");
    assert!(has(&mut rt, "This folder is empty") || !names(&mut rt, "status").is_empty());
    assert!(rt.find("f/entry/offer").is_none());
}

#[test]
fn fj2_the_keyboard_is_enough() {
    let mut rt = run(app(), view);
    tab_to(&mut rt, "Files of the project");
    press(&mut rt, Key::End);
    press_with(&mut rt, Key::Up, shift());
    let chosen = |rt: &Runtime<App>| {
        let list = rt.state.files.list().unwrap().chosen();
        list.iter().map(|e| e.id.to_string()).collect::<Vec<_>>()
    };
    assert_eq!(chosen(&rt), ["offer", "site"]);
    letters(&mut rt, "o");
    assert_eq!(chosen(&rt), ["offer9"]);
    press(&mut rt, Key::Function(2));
    assert_eq!(focused(&mut rt), "New name");
    letters(&mut rt, "Quote");
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.log, ["rename offer9 to Quote.pdf"]);
    assert_eq!(focused(&mut rt), "Files of the project");
    press(&mut rt, Key::Delete);
    assert!(has(&mut rt, "Delete “Quote.pdf”?"));
    press(&mut rt, Key::Escape);
    assert_eq!(rt.state.log.len(), 1, "Escape deletes nothing");
    // Taking an entry along and putting it into another folder.
    press_with(&mut rt, Key::Command('x'), Mods::CMD);
    press(&mut rt, Key::Home);
    press(&mut rt, Key::Enter);
    press_with(&mut rt, Key::Command('v'), Mods::CMD);
    assert_eq!(order(&mut rt), ["Quote.pdf", "Roof.png"]);
    press(&mut rt, Key::Backspace);
    assert_eq!(rt.state.log.last().unwrap(), "folder root");
    assert_eq!(order(&mut rt).len(), 5);
}

#[test]
fn fj3_a_drag_moves_the_chosen_entries_into_a_folder() {
    let mut rt = run(app(), view);
    click(&mut rt, "f/entry/offer9");
    click(&mut rt, "f/mark/offer");
    let [x, y, w, h] = rect(&rt, "f/entry/offer");
    let [to_x, to_y, _, to_h] = rect(&rt, "f/entry/plans");
    rt.pointer_move(x + w / 2.0, y + h / 2.0);
    rt.pointer_down(x + w / 2.0, y + h / 2.0);
    for step in 1..=8 {
        let part = step as f32 / 8.0;
        rt.pointer_move(
            x + w / 2.0 + (to_x + 200.0 - x - w / 2.0) * part,
            y + h / 2.0 + (to_y + to_h / 2.0 - y - h / 2.0) * part,
        );
        rt.frame(1.0 / 60.0);
    }
    rt.pointer_up(to_x + 200.0, to_y + to_h / 2.0);
    settle(&mut rt);
    assert_eq!(rt.state.log, ["move 2 to plans"]);
    assert_eq!(order(&mut rt).len(), 4);
}

#[test]
fn fj4_a_new_folder_needs_a_name_that_fits() {
    let mut rt = run(app(), view);
    click(&mut rt, "f/new");
    press(&mut rt, Key::Enter);
    assert!(rt.find("f/ask/fault").is_some());
    letters(&mut rt, "plans");
    press(&mut rt, Key::Enter);
    assert!(has(&mut rt, "Another item here has this name."));
    letters(&mut rt, " 2027");
    assert!(
        rt.find("f/ask/fault").is_none(),
        "typing takes the fault away"
    );
    click(&mut rt, "f/ask/confirm");
    assert_eq!(rt.state.log, ["create plans 2027 in root"]);
    assert_eq!(order(&mut rt)[2], "plans 2027");
}

#[test]
fn fj5_deleting_asks_first() {
    let mut rt = run(app(), view);
    click(&mut rt, "f/entry/offer");
    press_with(&mut rt, Key::Command('a'), Mods::CMD);
    click(&mut rt, "f/delete");
    // The file that is read only is chosen too, but nothing can happen to it.
    assert!(has(&mut rt, "Delete 5 items?"));
    click(&mut rt, "f/ask/confirm");
    assert_eq!(rt.state.log, ["delete 5"]);
    assert_eq!(order(&mut rt), ["Contract.pdf"]);
}

#[test]
fn flm020_late_answers_change_nothing() {
    let mut app = app();
    app.answers = false;
    let mut rt = run(app, view);
    double(&mut rt, "f/entry/photos");
    let first = rt.state.open[0];
    press(&mut rt, Key::Backspace);
    let entries = vec![FileEntry::file("late", "Late.txt", 1)];
    let files = &mut rt.state.files;
    let late = files.show(first, Loadable::Ready(entries.clone())).unwrap();
    assert_eq!(late, Applied::Stale);
    assert!(files.list().is_none());
    let open = rt.state.open[1];
    let root = rt.state.folders["root"].clone();
    let files = &mut rt.state.files;
    let shown = files.show(open, Loadable::Ready(root)).unwrap();
    assert_eq!(shown, Applied::Accepted);
    settle(&mut rt);
    // A change that ends when another folder shows leaves that folder alone.
    click(&mut rt, "f/entry/offer");
    click(&mut rt, "f/delete");
    click(&mut rt, "f/ask/confirm");
    assert!(rt.state.files.is_changing());
    let change = rt.state.open[2];
    double(&mut rt, "f/entry/photos");
    let photos = rt.state.open[3];
    let files = &mut rt.state.files;
    let _ = files.show(photos, Loadable::Ready(entries)).unwrap();
    assert_eq!(files.finish(change, Ok(vec![])).unwrap(), Applied::Accepted);
    assert!(!files.is_changing());
    assert_eq!(files.list().unwrap().entries().len(), 1);
    assert_eq!(files.finish(change, Ok(vec![])).unwrap(), Applied::Stale);
}

#[test]
fn flm021_a_failed_change_says_why() {
    let mut app = app();
    app.refuses = Some("Someone else has this file open.".into());
    let mut rt = run(app, view);
    click(&mut rt, "f/entry/site");
    click(&mut rt, "f/delete");
    click(&mut rt, "f/ask/confirm");
    assert_eq!(
        names(&mut rt, "alert"),
        ["Someone else has this file open."]
    );
}

#[test]
fn flm022_a_folder_does_not_move_into_itself() {
    let mut rt = run(app(), view);
    click(&mut rt, "f/entry/photos");
    click(&mut rt, "f/take");
    double(&mut rt, "f/entry/photos");
    click(&mut rt, "f/put");
    assert_eq!(rt.state.log, ["folder photos"]);
}

#[test]
fn flm030_many_entries_build_only_what_is_in_view() {
    let mut app = app();
    let many = (0..100_000).map(|i| FileEntry::file(i.to_string(), format!("Scan {i}.pdf"), 1));
    let root = Crumb {
        id: Id::new("root"),
        label: "Scans".into(),
    };
    app.files = FileManagerState::new(root, Loadable::Ready(many.collect())).unwrap();
    app.files.order_by(FileOrder::Size);
    let mut rt = run(app, view);
    let built = names(&mut rt, "list-box-option").len();
    assert!((5..80).contains(&built), "{built}");
    rt.state.files.set_tiles(true);
    settle(&mut rt);
    let built = names(&mut rt, "list-box-option").len();
    assert!((5..120).contains(&built), "{built}");
}

#[test]
fn flm031_controls_stand_apart() {
    let mut rt = run(app(), view);
    click(&mut rt, "f/entry/offer");
    let space = rt.state.kit().ext::<Design>().spacing();
    let found = spacing::too_close(&rt, space, |_, _| false);
    assert_eq!(found, Vec::<String>::new());
}

#[test]
fn fj6_pictures() {
    pictures("file-manager", "rows", app, view, |rt| {
        click(rt, "f/entry/offer9");
        click(rt, "f/mark/offer");
    });
    pictures("file-manager", "tiles", app, view, |rt| {
        click(rt, "f/layout/tiles");
        click(rt, "f/entry/offer");
    });
    pictures("file-manager", "rename", app, view, |rt| {
        click(rt, "f/entry/offer");
        click(rt, "f/rename");
    });
}

#[test]
fn flm031_a_finger_is_enough_on_a_phone() {
    viewer::a_finger_is_enough(app(), view);
}

/// Drags an entry onto the element with the key `to`.
fn drag(rt: &mut Runtime<App>, from: &str, to: &str) {
    let middle = |[x, y, w, h]: [f32; 4]| [x + w / 2.0, y + h / 2.0];
    let (from, to) = (middle(rect(rt, from)), middle(rect(rt, to)));
    rt.pointer_move(from[0], from[1]);
    rt.pointer_down(from[0], from[1]);
    for step in 1..=8 {
        let part = step as f32 / 8.0;
        let at = |i: usize| from[i] + (to[i] - from[i]) * part;
        rt.pointer_move(at(0), at(1));
        rt.frame(1.0 / 60.0);
    }
    rt.pointer_up(to[0], to[1]);
    settle(rt);
}

#[test]
fn flm024_an_entry_moves_onto_a_part_of_the_path() {
    let mut rt = run(app(), view);
    double(&mut rt, "f/entry/photos");
    drag(&mut rt, "f/entry/p1", "f/path/crumb/root");
    assert_eq!(rt.state.log, ["folder photos", "move 1 to root"]);
    assert!(rt.state.files.list().is_none(), "nothing is left in Photos");
}

#[test]
fn flm003_a_capital_letter_goes_to_an_entry_and_chooses_no_range() {
    let mut rt = run(app(), view);
    tab_to(&mut rt, "Files of the project");
    press(&mut rt, Key::Home);
    press_with(&mut rt, Key::Text("S".into()), shift());
    let chosen = rt.state.files.list().unwrap().chosen();
    assert_eq!(chosen.len(), 1);
    assert_eq!(chosen[0].id, Id::new("site"));
}

#[test]
fn flm024_what_was_deleted_waits_no_more() {
    let mut rt = run(app(), view);
    click(&mut rt, "f/entry/offer");
    click(&mut rt, "f/take");
    assert!(rt.find("f/put").is_some());
    click(&mut rt, "f/delete");
    click(&mut rt, "f/ask/confirm");
    assert_eq!(rt.state.log.last().unwrap(), "delete 1");
    assert!(rt.find("f/put").is_none());
}

#[test]
fn flm_after_move_the_focus_is_on_the_way_back_and_not_on_delete() {
    for width in [360.0, 900.0] {
        let mut own = app();
        own.size = (width, 760.0);
        let mut rt = run(own, view);
        click(&mut rt, "f/mark/offer");
        click(&mut rt, "f/mark/offer9");
        viewer::tool(&mut rt, "f", "take");
        settle(&mut rt);
        assert_eq!(rt.presented_focus_key(), Some("f/cancel"), "{width}");
    }
}
