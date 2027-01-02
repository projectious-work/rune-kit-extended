//! The files that go with a message (`talks@v1`), without a window.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "patterns")]

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::form::{Attachment, AttachmentState};
use rune_kit_extended::rune::{Cx, El, Env, Key, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::patterns::{AttachmentEvent, AttachmentStrip};

#[path = "support/window.rs"]
mod window;
use window::{click, focused, has, names, nodes, press, rect, save, settle, tab_to};

struct App {
    kit: Kit,
    files: Vec<Attachment>,
    events: Vec<AttachmentEvent>,
    buttons: bool,
    width: f32,
}

fn files() -> Vec<Attachment> {
    let failed = AttachmentState::Failed("No connection to the server of the company".into());
    vec![
        Attachment::new("a", "offer.pdf").detail("240 KB"),
        Attachment::new("b", "plan.xlsx").state(AttachmentState::Running(Some(0.4))),
        Attachment::new("c", "photo.jpg").state(failed),
        Attachment::new(
            "d",
            "a-very-long-name-of-a-file-that-never-ends-in-one-line.pdf.exe",
        ),
    ]
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let on = app.buttons;
    let strip = AttachmentStrip::new("s", &app.files);
    let strip = strip.opens(on).saves(on).removes(on).retries(on);
    let strip = strip.on_event(|app: &mut App, event, _| app.events.push(event));
    col()
        .size(app.width, 360.0)
        .padding(16.0)
        .fill(app.kit.c.bg_base)
        .child(strip.build(&app.kit))
}

fn run(buttons: bool, dark: bool, width: f32) -> Runtime<App> {
    let app = App {
        kit: Kit::neutral(dark),
        files: files(),
        events: Vec::new(),
        buttons,
        width,
    };
    let mut rt = Runtime::new(app, view, (width, 360.0), Env::new(dark, 2.0));
    settle(&mut rt);
    rt
}

#[test]
fn tlk_attachments_say_how_they_stand() {
    let mut rt = run(false, false, 700.0);
    assert_eq!(names(&mut rt, "list"), ["Attachments"]);
    assert_eq!(names(&mut rt, "list-item").len(), 4);
    assert!(has(&mut rt, "Loading, 40%"), "{:#?}", nodes(&mut rt));
    assert!(names(&mut rt, "button").is_empty());
}

#[test]
fn tlk_attachments_only_report_what_the_user_wants() {
    let mut rt = run(true, false, 700.0);
    click(&mut rt, "s/file/a/name");
    click(&mut rt, "s/file/a/save");
    click(&mut rt, "s/file/c/retry");
    click(&mut rt, "s/file/b/remove");
    let id = |id: &str| Id::new(id);
    let wanted = [
        AttachmentEvent::Opened(id("a")),
        AttachmentEvent::Saved(id("a")),
        AttachmentEvent::Retried(id("c")),
        AttachmentEvent::Removed(id("b")),
    ];
    assert_eq!(rt.state.events, wanted);
    assert_eq!(rt.state.files.len(), 4);
    // What is not there cannot be opened or saved.
    assert!(rt.find("s/file/b/save").is_none());
    assert!(rt.find("s/file/a/retry").is_none());
}

#[test]
fn tlk_attachments_work_with_the_keyboard() {
    let mut rt = run(true, false, 700.0);
    tab_to(&mut rt, "s/file/a/name");
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Tab);
    assert_eq!(focused(&rt), "s/file/a/save");
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.events.len(), 2);
}

#[test]
fn tlk_attachments_fit_a_phone() {
    for dark in [false, true] {
        let mut rt = run(true, dark, 360.0);
        for id in ["a", "b", "c", "d"] {
            let file = rect(&rt, &format!("s/file/{id}"));
            assert!(file[0] + file[2] <= 344.5, "{id}: {file:?}");
            let end = rect(&rt, &format!("s/file/{id}/remove"));
            assert!(end[0] + end[2] <= file[0] + file[2] + 0.5, "{id}: {end:?}");
            let name = rect(&rt, &format!("s/file/{id}/name"));
            assert!(end[0] - name[0] - name[2] >= 7.9, "{id}: {name:?} {end:?}");
        }
        let name = if dark { "strip-dark" } else { "strip-light" };
        save(&mut rt, (360.0, 360.0), "talks", name);
    }
}
