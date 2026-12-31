//! The planning pages of the gallery change one plan, take changes back and start again
//! (`gantt-editing@v3`, `planning-views@v2`).

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "charts-core", feature = "planning"))]

#[path = "../examples/gallery/app.rs"]
mod app;
#[path = "support/window.rs"]
mod window;

use app::{Gallery, Page};
use rune::{Env, Key, KeyEvent, Mods, Runtime};
use window::settle;

fn show(page: &str, size: (f32, f32)) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    gallery.set_page(Page::from_id(page).unwrap());
    let mut rt = Runtime::new(gallery, app::view, size, Env::new(false, 1.0));
    rt.poll = Some(app::poll);
    settle(&mut rt);
    rt
}

fn visit(rt: &mut Runtime<Gallery>, page: &str) {
    rt.state.set_page(Page::from_id(page).unwrap());
    settle(rt);
}

fn click(rt: &mut Runtime<Gallery>, key: &str) {
    rt.click(key);
    settle(rt);
}

fn press(rt: &mut Runtime<Gallery>, key: Key) {
    let mods = Mods::default();
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

fn typed(rt: &mut Runtime<Gallery>, text: &str) {
    for letter in text.chars() {
        press(rt, Key::Text(letter.to_string().into()));
    }
}

/// What the page says now, without the last announcement.
fn tree(rt: &Runtime<Gallery>) -> String {
    rt.accessibility_json().to_string()
}

#[test]
fn ged_a_task_is_created_undone_and_the_plan_reset() {
    let mut rt = show("planning", (1200.0, 800.0));
    assert!(rt.find("planning/reset").is_none());
    click(&mut rt, "gantt/row/research");
    typed(&mut rt, "n");
    typed(&mut rt, "Interviews");
    press(&mut rt, Key::Enter);
    assert!(rt.find("gantt/row/task-10").is_some());
    click(&mut rt, "planning/undo");
    assert!(rt.find("gantt/row/task-10").is_none());
    click(&mut rt, "gantt/row/build");
    press(&mut rt, Key::Delete);
    assert!(rt.find("gantt/row/screens").is_none());
    visit(&mut rt, "roadmap");
    assert!(!tree(&rt).contains("Screens"));
    click(&mut rt, "planning/reset");
    assert!(tree(&rt).contains("Screens"));
    assert!(rt.find("planning/reset").is_none());
    assert!(rt.find("planning/undo").is_none());
    visit(&mut rt, "planning");
    assert!(rt.find("gantt/row/screens").is_some());
}

#[test]
fn plv_the_roadmap_and_the_calendar_change_the_same_plan() {
    let mut rt = show("roadmap", (1200.0, 800.0));
    let marks = |rt: &Runtime<Gallery>| {
        let keys = rt.elements().into_iter().filter_map(|e| e.key);
        let mut keys = keys.filter(|k| k.starts_with("roadmap/mark/") && k.ends_with("/interface"));
        keys.next().unwrap().to_string()
    };
    let mark = marks(&rt);
    click(&mut rt, &mark);
    typed(&mut rt, "m");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    assert!(tree(&rt).contains("Interface, task, 18 Mar 2026"));
    visit(&mut rt, "calendar");
    typed(&mut rt, "");
    click(&mut rt, "calendar/edit/move");
    click(&mut rt, "calendar/edit/more");
    click(&mut rt, "calendar/edit/apply");
    visit(&mut rt, "roadmap");
    assert!(tree(&rt).contains("Interface, task, 19 Mar 2026"));
    click(&mut rt, "planning/undo");
    click(&mut rt, "planning/undo");
    assert!(tree(&rt).contains("Interface, task, 17 Mar 2026"));
    // A change that waits belongs to its view; the answer reaches it there.
    click(&mut rt, "planning/later");
    click(&mut rt, "roadmap/edit/start");
    click(&mut rt, "roadmap/edit/more");
    click(&mut rt, "roadmap/edit/apply");
    assert!(rt.find("planning/yes").is_some());
    click(&mut rt, "planning/no");
    assert!(rt.find("planning/yes").is_none());
    assert!(tree(&rt).contains("The host refuses changes"));
}

#[test]
fn plv_the_pages_fit_a_phone() {
    for page in ["planning", "roadmap", "calendar"] {
        let mut rt = show(page, (360.0, 740.0));
        settle(&mut rt);
        let own = if page == "planning" { "gantt" } else { page };
        let ([x, _, w, h], _) = rt.presented(&format!("{own}/grid")).unwrap();
        assert!(
            x >= 0.0 && x + w <= 360.0 && h > 150.0,
            "{page}: {x} {w} {h}"
        );
    }
}
