//! The page `file-manager`: the files of a made-up project (`file-manager@v1`). The gallery is the
//! host: it keeps the folders in memory, takes changes over or refuses them, and can undo the last.

use std::collections::BTreeMap;

use rune::{El, Pixels, Tx};
use rune_kit_extended::model::base::{Id, Loadable, RequestId};
use rune_kit_extended::model::viewers::FileEntry;
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::files::{FileManager, FileManagerEvent, FileManagerState};
use rune_kit_extended::view::patterns::Crumb;

use super::patterns::button;
use super::{Gallery, Page, layout, shell};

const ROOT: &str = "house";

type Folders = BTreeMap<Id, Vec<FileEntry>>;

/// The state of the page.
pub struct Files {
    /// `None` only if the entries below were wrong, which the tests of the page would show.
    state: Option<FileManagerState>,
    folders: Folders,
    /// The folders before each change that was taken over, for undo.
    before: Vec<Folders>,
    made: u32,
    said: String,
}

/// Made-up files around the repair of a house.
fn folders() -> Folders {
    let file = |id: &str, name: &str, size: u64, order: i64, day: &str| {
        FileEntry::file(id, name, size).changed(order, format!("{day} 2026"))
    };
    let folder = |id: &str, name: &str, order: i64| {
        FileEntry::folder(id, name).changed(order, "18 May 2026")
    };
    let all = [
        (
            ROOT,
            vec![
                folder("photos", "Photos", 80),
                folder("offers", "Offers", 81),
                folder("archive", "Archive", 82),
                file("offer", "Offer for the roof.pdf", 76_300, 70, "18 May"),
                file("order", "Order.json", 1_240, 60, "17 May"),
                file("list-2", "Material 2.csv", 5_120, 50, "14 May"),
                file("list-10", "Material 10.csv", 7_410, 55, "16 May"),
                file("before", "Front in May.jpg", 2_480_000, 40, "11 May"),
                file("after", "Front in July.jpg", 3_120_000, 90, "20 July"),
                file("contract", "Contract.pdf", 812_000, 20, "2 April").read_only(),
            ],
        ),
        (
            "photos",
            vec![
                file("hall", "Hall.jpg", 1_910_000, 30, "3 May"),
                file("garden", "Garden.jpg", 4_020_000, 31, "4 May"),
            ],
        ),
        (
            "offers",
            vec![file(
                "windows",
                "Offer for the windows.docx",
                48_200,
                10,
                "9 March",
            )],
        ),
        ("archive", vec![]),
    ];
    all.map(|(id, entries)| (Id::new(id), entries)).into()
}

impl Files {
    pub fn new() -> Files {
        let folders = folders();
        let root = Crumb {
            id: Id::new(ROOT),
            label: "House".into(),
        };
        let entries = folders.get(&root.id).cloned().unwrap_or_default();
        Files {
            state: FileManagerState::new(root, Loadable::Ready(entries)).ok(),
            folders,
            before: Vec::new(),
            made: 0,
            said: "Made-up files. The archive refuses new ones.".into(),
        }
    }

    /// Takes a change over, or says why not.
    fn change(
        &mut self,
        request: RequestId,
        said: String,
        make: impl FnOnce(&mut Folders) -> Result<(), &'static str>,
    ) {
        let before = self.folders.clone();
        let result = make(&mut self.folders);
        let Some(state) = &mut self.state else {
            return;
        };
        let result = match result {
            Ok(()) => {
                self.before.push(before);
                self.said = said;
                Ok(self
                    .folders
                    .get(state.folder())
                    .cloned()
                    .unwrap_or_default())
            }
            Err(reason) => {
                self.folders = before;
                self.said = "Refused".into();
                Err(reason.to_owned())
            }
        };
        let _ = state.finish(request, result);
    }

    fn event(&mut self, event: FileManagerEvent) {
        let count = |n: usize| {
            if n == 1 {
                "1 entry".to_owned()
            } else {
                format!("{n} entries")
            }
        };
        match event {
            FileManagerEvent::OpenFolder { request, folder } => {
                let entries = self.folders.get(&folder).cloned();
                let entries = entries.map_or_else(
                    || Loadable::Failed("The folder is gone.".into()),
                    Loadable::Ready,
                );
                if let Some(state) = &mut self.state {
                    let _ = state.show(request, entries);
                }
            }
            FileManagerEvent::CreateFolder {
                request,
                folder,
                name,
            } => {
                self.made += 1;
                let entry = FileEntry::folder(format!("made-{}", self.made), name.clone());
                self.change(request, format!("Created: {name}"), |all| {
                    all.insert(entry.id.clone(), Vec::new());
                    all.entry(folder).or_default().push(entry);
                    Ok(())
                });
            }
            FileManagerEvent::Rename {
                request,
                entry,
                name,
            } => self.change(request, format!("Renamed: {name}"), |all| {
                let found = all.values_mut().flatten().find(|e| e.id == entry);
                found.ok_or("The entry is gone.")?.name = name;
                Ok(())
            }),
            FileManagerEvent::Move {
                request,
                entries,
                folder,
            } => {
                let said = format!("Moved: {}", count(entries.len()));
                self.change(request, said, |all| {
                    if folder.as_str() == "archive" {
                        return Err("The archive is closed. Choose another folder.");
                    }
                    let mut moved = Vec::new();
                    for held in all.values_mut() {
                        moved.extend(held.extract_if(.., |e| entries.contains(&e.id)));
                    }
                    all.entry(folder).or_default().extend(moved);
                    Ok(())
                });
            }
            FileManagerEvent::Delete { request, entries } => {
                let said = format!("Deleted: {}", count(entries.len()));
                self.change(request, said, |all| {
                    for held in all.values_mut() {
                        held.retain(|e| !entries.contains(&e.id));
                    }
                    Ok(())
                });
            }
            _ => {}
        }
    }

    fn undo(&mut self) {
        let (Some(before), Some(state)) = (self.before.pop(), &mut self.state) else {
            return;
        };
        self.folders = before;
        // A folder that the undone change made is gone; its nearest holder shows instead.
        let mut path = state.path().to_vec();
        path.retain(|crumb| self.folders.contains_key(&crumb.id));
        if let Some(request) = state.open(path) {
            let entries = self
                .folders
                .get(state.folder())
                .cloned()
                .unwrap_or_default();
            let _ = state.show(request, Loadable::Ready(entries));
        }
        self.said = "Undone".into();
    }

    /// The name of a file, for what the page says.
    fn name(&self, id: &Id) -> &str {
        let found = self.folders.values().flatten().find(|e| e.id == *id);
        found.map_or("", |e| &e.name)
    }
}

/// A file opens on the page of the gallery that can show it.
fn reported(s: &mut Gallery, event: FileManagerEvent, tx: &mut Tx) {
    let FileManagerEvent::OpenFile(id) = event else {
        s.file_manager.event(event);
        return;
    };
    match id.as_str() {
        "offer" => shell::go(s, tx, Page::Paged, None),
        "order" => shell::go(s, tx, Page::JsonTree, None),
        "before" => shell::go(s, tx, Page::ImageEditing, None),
        _ => s.file_manager.said = format!("Opened: {}", s.file_manager.name(&id)),
    }
}

fn picture<'a>(s: &'a Gallery, id: &Id) -> Option<&'a Pixels> {
    s.viewers.picture(id.as_str())
}

fn manager(state: &Gallery, k: &Kit, layer: &mut Vec<El>) -> Option<El> {
    state.file_manager.state.as_ref()?;
    // The accessors run only below this line, so there is a state.
    let manager = FileManager::new(
        "files",
        "Files of the house",
        |s: &Gallery| {
            let own = s.file_manager.state.as_ref();
            own.unwrap_or_else(|| unreachable!())
        },
        |s: &mut Gallery| {
            let own = s.file_manager.state.as_mut();
            own.unwrap_or_else(|| unreachable!())
        },
    );
    let manager = manager.on_event(reported).pictures(picture);
    Some(manager.build(state, k, layer))
}

/// The page.
pub fn page(state: &Gallery, k: &Kit) -> El {
    let mut items = Vec::new();
    if !state.file_manager.before.is_empty() {
        items.push(button(k, "files-undo", "Undo last change", |g| {
            g.file_manager.undo();
        }));
    }
    let said = layout::status(k, "files/said", &state.file_manager.said);
    let controls = (!items.is_empty()).then(|| layout::controls(k, items));
    // The questions go to the window, see `question`.
    let manager = manager(state, k, &mut Vec::new()).unwrap_or_else(rune::el);
    layout::told(k, controls, said, manager, None)
}

/// The questions of the file manager, over the whole window.
pub fn question(state: &Gallery, k: &Kit) -> Vec<El> {
    let mut layer = Vec::new();
    if state.page() == Page::FileManager {
        let _ = manager(state, k, &mut layer);
    }
    layer
}
