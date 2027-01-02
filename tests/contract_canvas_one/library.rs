//! The panel of the library (`CNV-153` to `CNV-159`).

use rune_kit_extended::model::canvas::{Library, LibraryItem, write_library};
use rune_kit_extended::rune::{Cx, El, ElementInfo, Env, Key, Mods, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::canvas::{LibraryEvent, LibraryPanel, LibraryState};
use rune_kit_extended::view::messages::CanvasLibraryMessages;

use crate::board::{CTRL, drawing, fits, full, is_control, middle};
use crate::support::{press, press_with, settle, type_text};

struct App {
    library: LibraryState,
    events: Vec<LibraryEvent>,
    adds: bool,
    touch: bool,
    dark: bool,
    german: bool,
    size: (f32, f32),
}

impl App {
    fn kit(&self) -> Kit {
        let kit = Kit::neutral(self.dark).with_touch_controls(self.touch);
        if self.german {
            kit.with_ext(CanvasLibraryMessages::german())
        } else {
            kit
        }
    }
}

fn view(s: &App, _: &mut Cx<App>) -> El {
    let panel = LibraryPanel::new(
        |s: &App| &s.library,
        |s: &mut App| &mut s.library,
        |s, event, _| {
            // The host puts what is chosen on its canvas into the library.
            if matches!(event, LibraryEvent::Add) {
                assert!(
                    s.library
                        .add(&drawing([full("mine", [0.0, 0.0, 50.0, 50.0])]), "")
                );
            }
            s.events.push(event);
        },
    );
    col()
        .size(s.size.0, s.size.1)
        .child(panel.adds(s.adds).width(s.size.0).build(s, &s.kit()))
}

fn library_of<T: AsRef<str>>(names: &[T]) -> Library {
    let mut library = Library::default();
    for (at, name) in names.iter().enumerate() {
        // Each drawing is of another size, so that no two are the same.
        let canvas = drawing([full("e", [0.0, 0.0, 20.0 + at as f32, 30.0])]);
        library
            .add(LibraryItem::new(name.as_ref(), &canvas).unwrap())
            .unwrap();
    }
    library
}

fn panel(library: Library, change: impl FnOnce(&mut App)) -> Runtime<App> {
    let mut app = App {
        library: LibraryState::new("library", library),
        events: Vec::new(),
        adds: true,
        touch: false,
        dark: false,
        german: false,
        size: (360.0, 900.0),
    };
    change(&mut app);
    let size = app.size;
    let mut rt = Runtime::new(app, view, size, Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

fn messages(rt: &Runtime<App>) -> CanvasLibraryMessages {
    rt.state.kit().ext::<CanvasLibraryMessages>().into_owned()
}

fn name_of(e: &ElementInfo) -> &str {
    e.accessible_name
        .as_deref()
        .or(e.label.as_deref())
        .or(e.text.as_deref())
        .unwrap_or("")
}

fn controls(rt: &Runtime<App>) -> Vec<ElementInfo> {
    rt.elements().into_iter().filter(is_control).collect()
}

fn tile(rt: &Runtime<App>, name: &str) -> Option<ElementInfo> {
    controls(rt).into_iter().find(|e| name_of(e) == name)
}

fn push_at(rt: &mut Runtime<App>, rect: [f32; 4]) {
    let (x, y) = middle(rect);
    rt.pointer_move(x, y);
    rt.frame(1.0 / 60.0);
    rt.pointer_down(x, y);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(x, y);
    settle(rt);
}

fn push(rt: &mut Runtime<App>, words: &str) {
    let found = tile(rt, words).or_else(|| {
        controls(rt)
            .into_iter()
            .find(|e| name_of(e).contains(words))
    });
    let found = found.unwrap_or_else(|| {
        panic!(
            "no {words:?} in {:?}",
            controls(rt)
                .iter()
                .map(|e| name_of(e).to_owned())
                .collect::<Vec<_>>()
        )
    });
    push_at(rt, found.rect);
}

fn says(rt: &Runtime<App>, test: impl Fn(&str) -> bool) -> bool {
    rt.elements().iter().any(|e| {
        [&e.text, &e.accessible_name, &e.label]
            .into_iter()
            .any(|t| t.as_deref().is_some_and(&test))
    })
}

/// The words of a message whose only place holds a number.
fn says_number(rt: &Runtime<App>, message: &str, number: &str) -> bool {
    says(rt, |text| {
        fits(message, text)
            && text
                .split(|c: char| !c.is_ascii_digit())
                .any(|n| n == number)
    })
}

fn inserted(rt: &Runtime<App>) -> Vec<String> {
    rt.state
        .events
        .iter()
        .filter_map(|e| match e {
            LibraryEvent::Insert(item) => Some(item.name.clone()),
            _ => None,
        })
        .collect()
}

/// `CNV-153`
#[test]
fn cnv153_a_press_of_a_tile_gives_its_drawing() {
    let library = library_of(&["Ball", "House", "Tree"]);
    let mut rt = panel(library.clone(), |_| {});
    for name in ["Ball", "House", "Tree"] {
        let shown = tile(&rt, name).unwrap_or_else(|| panic!("no tile {name}"));
        assert!(
            shown.rect[2] > 20.0 && shown.rect[3] > 20.0,
            "room for a picture: {:?}",
            shown.rect
        );
    }
    push(&mut rt, "House");
    assert!(
        matches!(&rt.state.events[..], [LibraryEvent::Insert(item)] if *item == library.items[1]),
        "{:?}",
        rt.state.events
    );
}

/// `CNV-154`: what Enter takes tells where the arrows went.
#[test]
fn cnv154_keys_go_through_the_tiles_in_their_lines() {
    let names: Vec<_> = (0..14).map(|i| format!("Drawing {i:02}")).collect();
    let mut rt = panel(library_of(&names), |_| {});
    let rects: Vec<_> = names.iter().map(|n| tile(&rt, n).unwrap().rect).collect();
    let across = rects
        .iter()
        .take_while(|r| (r[1] - rects[0][1]).abs() < 1.0)
        .count();
    assert!(
        across >= 2 && names.len() > across,
        "several lines of tiles"
    );
    push(&mut rt, &names[0]);
    let at = |rt: &mut Runtime<App>, key: Key, take: Key| {
        press(rt, key);
        press(rt, take);
        inserted(rt).last().unwrap().clone()
    };
    assert_eq!(at(&mut rt, Key::Right, Key::Enter), names[1]);
    assert_eq!(
        at(&mut rt, Key::Down, Key::Text(" ".to_owned())),
        names[1 + across]
    );
    assert_eq!(at(&mut rt, Key::Left, Key::Enter), names[across]);
    assert_eq!(at(&mut rt, Key::Up, Key::Enter), names[0]);
    // Whether End means the line or all of them is not said.
    let end = at(&mut rt, Key::End, Key::Enter);
    assert!(end == names[13] || end == names[across - 1], "{end}");
    assert_eq!(at(&mut rt, Key::Home, Key::Enter), names[0]);
    assert_eq!(inserted(&rt).len(), 7, "each key took one");
}

/// `CNV-155`
#[test]
fn cnv155_the_search_finds_every_word_in_any_case() {
    let mut rt = panel(
        library_of(&["Red house", "HOUSE boat, red", "Green house", "Red car"]),
        |_| {},
    );
    let field = rt
        .elements()
        .into_iter()
        .find(|e| ["textbox", "searchbox", "textfield", "input"].contains(&e.role))
        .expect("a search");
    push_at(&mut rt, field.rect);
    type_text(&mut rt, "hou RED");
    for (name, there) in [
        ("Red house", true),
        ("HOUSE boat, red", true),
        ("Green house", false),
        ("Red car", false),
    ] {
        assert_eq!(tile(&rt, name).is_some(), there, "{name}");
    }
    let m = messages(&rt);
    assert!(says_number(&rt, &m.found, "2"));
    rt.state.library.set_query("");
    settle(&mut rt);
    assert!(tile(&rt, "Red car").is_some());
}

/// `CNV-156`
#[test]
fn cnv156_what_is_added_gets_its_name_at_once() {
    let mut rt = panel(library_of(&["Ball"]), |_| {});
    let m = messages(&rt);
    push(&mut rt, &m.add);
    assert!(matches!(rt.state.events[0], LibraryEvent::Add));
    assert_eq!(rt.state.library.library().items.len(), 2);
    // The name has the keys, so that typing goes there without another press.
    press_with(&mut rt, Key::Command('a'), CTRL);
    type_text(&mut rt, "My box");
    press_with(&mut rt, Key::Enter, Mods::NONE);
    let names: Vec<_> = rt
        .state
        .library
        .library()
        .items
        .iter()
        .map(|i| i.name.clone())
        .collect();
    assert!(
        names.contains(&"My box".to_owned()) && names.contains(&"Ball".to_owned()),
        "{names:?}"
    );
    assert!(
        rt.state
            .events
            .iter()
            .any(|e| matches!(e, LibraryEvent::Changed))
    );
}

/// `CNV-156`
#[test]
fn cnv156_without_a_choice_the_button_to_add_is_off_and_says_why() {
    let mut rt = panel(library_of(&["Ball"]), |app| app.adds = false);
    let m = messages(&rt);
    let all = rt.elements();
    let add = all
        .iter()
        .find(|e| name_of(e).contains(&m.add))
        .expect("the button");
    assert!(add.disabled);
    let told = add
        .help
        .iter()
        .chain(&add.description)
        .any(|t| t.contains(&m.add_needs))
        || says(&rt, |t| t.contains(&m.add_needs));
    let rect = add.rect;
    push_at(&mut rt, rect);
    assert!(
        told || says(&rt, |t| t.contains(&m.add_needs)),
        "why it is off"
    );
    assert!(rt.state.events.is_empty());
}

/// `CNV-156`
#[test]
fn cnv156_drawings_are_renamed_deleted_and_brought_back() {
    let mut rt = panel(library_of(&["Ball", "House", "Tree"]), |_| {});
    let m = messages(&rt);
    let names = |rt: &Runtime<App>| {
        rt.state
            .library
            .library()
            .items
            .iter()
            .map(|i| i.name.clone())
            .collect::<Vec<_>>()
    };
    push(&mut rt, &m.edit);
    assert!(rt.state.library.edits());
    push(&mut rt, "House");
    assert!(inserted(&rt).is_empty(), "a press only chooses");
    let fields: Vec<_> = rt
        .elements()
        .into_iter()
        .filter(|e| ["textbox", "textfield", "input"].contains(&e.role))
        .collect();
    let field = fields
        .iter()
        .find(|e| name_of(e).contains(&m.name))
        .or(fields.last())
        .expect("a field for the name");
    push_at(&mut rt, field.rect);
    press_with(&mut rt, Key::Command('a'), CTRL);
    type_text(&mut rt, "Hut");
    press(&mut rt, Key::Enter);
    assert_eq!(names(&rt), ["Ball", "Hut", "Tree"]);
    if controls(&rt)
        .iter()
        .all(|e| !name_of(e).contains(&m.delete))
    {
        push(&mut rt, "Hut");
    }
    push(&mut rt, &m.delete);
    assert_eq!(names(&rt), ["Ball", "Tree"]);
    push(&mut rt, &m.undo);
    assert_eq!(names(&rt), ["Ball", "Hut", "Tree"], "back at its place");
}

/// `CNV-157`
#[test]
fn cnv157_files_are_asked_for_and_what_came_of_them_is_said() {
    let mut rt = panel(library_of(&["Ball"]), |_| {});
    let m = messages(&rt);
    push(&mut rt, &m.open);
    push(&mut rt, &m.save);
    assert!(
        matches!(
            rt.state.events[..],
            [LibraryEvent::Open, LibraryEvent::Save]
        ),
        "{:?}",
        rt.state.events
    );
    // The first drawing of the file is there already.
    let text = write_library(&library_of(&["Ball", "House", "Tree", "Car"]));
    assert_eq!(rt.state.library.read(&text).unwrap(), 3);
    settle(&mut rt);
    assert!(says_number(&rt, &m.read, "3"));
    assert_eq!(rt.state.library.read(&text).unwrap(), 0);
    settle(&mut rt);
    assert!(
        says_number(&rt, &m.read, "0") || says(&rt, |t| fits(&m.nothing, t)),
        "why there is none"
    );
    assert!(rt.state.library.read("no library").is_err());
    settle(&mut rt);
    assert!(says(&rt, |t| fits(&m.foreign, t)), "why there is none");
    assert_eq!(rt.state.library.library().items.len(), 4);
}

/// `CNV-157`, `CNV-151`
#[test]
fn cnv157_an_empty_library_offers_the_drawings_of_its_own() {
    let mut rt = panel(Library::default(), |_| {});
    let m = messages(&rt);
    push(&mut rt, &m.starter);
    let mut names: Vec<_> = rt
        .state
        .library
        .library()
        .items
        .iter()
        .map(|i| i.name.clone())
        .collect();
    let mut expected = m.drawings.to_vec();
    names.sort();
    expected.sort();
    assert_eq!(names, expected);
    assert!(
        rt.state
            .events
            .iter()
            .any(|e| matches!(e, LibraryEvent::Changed))
    );
}

/// `CNV-158`: the window is high enough for all tiles.
#[test]
fn cnv158_at_most_100_drawings_show_until_more_are_asked_for() {
    let names: Vec<_> = (0..101).map(|i| format!("Drawing {i:03}")).collect();
    let high = |app: &mut App| app.size = (360.0, 20_000.0);
    let mut rt = panel(library_of(&names), high);
    let count = |rt: &Runtime<App>| {
        controls(rt)
            .iter()
            .filter(|e| names.iter().any(|n| n == name_of(e)))
            .count()
    };
    assert_eq!(count(&rt), 100);
    let more = messages(&rt)
        .more
        .split('{')
        .next()
        .unwrap()
        .trim()
        .to_owned();
    push(&mut rt, &more);
    assert_eq!(count(&rt), 101);
    let rt = panel(library_of(&names[..100]), high);
    assert_eq!(count(&rt), 100);
    assert!(
        !controls(&rt).iter().any(|e| name_of(e).contains(&more)),
        "nothing more to ask for"
    );
}

/// `CNV-159`
#[test]
fn cnv159_the_panel_fits_into_360_points_with_targets_for_touch() {
    for dark in [false, true] {
        let names = [
            "Ball",
            "Ein Haus mit einem sehr langen Namen, der nicht in eine Zeile passt",
            "Baum",
            "Auto",
        ];
        for edits in [false, true] {
            let mut rt = panel(library_of(&names), |app| {
                (app.touch, app.dark, app.german) = (true, dark, true)
            });
            rt.state.library.set_edits(edits);
            settle(&mut rt);
            let german = CanvasLibraryMessages::german();
            assert!(says(&rt, |t| t.contains(&german.search)), "German texts");
            for name in names {
                assert!(tile(&rt, name).is_some(), "{name}");
            }
            for e in rt.elements().iter().filter(|e| e.rect[2] > 0.0) {
                assert!(
                    e.rect[0] >= -0.5 && e.rect[0] + e.rect[2] <= 360.5,
                    "{} at {:?}",
                    name_of(e),
                    e.rect
                );
            }
            for e in controls(&rt) {
                assert!(
                    e.target[2] >= 43.99 && e.target[3] >= 43.99,
                    "{} has {:?}",
                    name_of(&e),
                    e.target
                );
            }
        }
    }
}
