//! The gallery pages `task-list` and `budget`, without a window. Their pictures go to
//! `target/gallery/tables/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "charts-core", feature = "planning"))]

#[path = "../examples/gallery/app.rs"]
mod app;
#[path = "support/table.rs"]
#[allow(dead_code, reason = "each test uses a part of it")]
mod support;

use app::{Appearance, Gallery, Page};
use rune::{Env, Key, Runtime};
use support::{PLAIN, click, picture, press, says, settle, shift};

const WIDE: (u32, u32) = (1200, 800);
/// A phone, with all of the page on it.
const PHONE: (u32, u32) = (390, 1900);

fn open(id: &str, dark: bool, size: (u32, u32)) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    if dark {
        gallery.set_appearance(Appearance::Dark);
    }
    let size = (size.0 as f32, size.1 as f32);
    let mut rt = Runtime::new(gallery, app::view, size, Env::new(dark, 1.0));
    rt.set_srgb_blend(true);
    let page = Page::from_id(id).unwrap();
    rt.update(move |g: &mut Gallery, _| g.open(page, None));
    settle(&mut rt);
    assert_eq!(rt.state.page(), page);
    rt
}

/// The page in light, dark and on a phone.
fn pictures(id: &str, step: impl Fn(&mut Runtime<Gallery>)) {
    for (dark, size, name) in [
        (false, WIDE, "light"),
        (true, WIDE, "dark"),
        (false, PHONE, "phone"),
    ] {
        let mut rt = open(id, dark, size);
        // On a phone the rows are cards, whose use `narrow_layouts` tests.
        if size != PHONE {
            step(&mut rt);
        }
        picture(&mut rt, size, &format!("page-{id}-{name}.png"));
    }
}

#[test]
fn the_task_list_filters_shows_notes_and_changes_many_tasks() {
    pictures("task-list", |rt| {
        click(rt, "tasks/views/view/large");
        assert!(says(rt, "Large and not done"));
        click(rt, "r/0/design-2/task/chevron");
        assert!(says(rt, "Linus knows more about this task."));
        for id in ["design-2", "design-3", "build-2-1"] {
            click(rt, &format!("tasks/tick/{id}"));
        }
        click(rt, "tasks/bulk/action/ada");
        assert!(says(rt, "3 of 3 rows change"));
    });
    let mut rt = open("task-list", false, WIDE);
    picture(&mut rt, WIDE, "page-task-list-start.png");
    click(&mut rt, "tasks/tick/plan");
    click(&mut rt, "tasks/tick/plan-1");
    click(&mut rt, "tasks/bulk/action/delete");
    assert!(says(
        &mut rt,
        "1 stay as they are: Other tasks are below it"
    ));
    click(&mut rt, "tasks/bulk/confirm");
    assert!(says(&mut rt, "Tasks deleted: 1") && rt.find("r/0/plan-1").is_none());
    click(&mut rt, "tasks/undo");
    assert!(says(&mut rt, "Undone"));
    click(&mut rt, "tasks/views/add");
    press(&mut rt, Key::Text("Mine".into()), PLAIN);
    press(&mut rt, Key::Enter, PLAIN);
    assert!(says(&mut rt, "Saved: Mine"));
}

#[test]
fn the_budget_is_filled_by_blocks_and_makes_a_chart() {
    pictures("budget", |rt| {
        click(rt, "r/0/item-6/q2");
        press(rt, Key::Right, shift());
        press(rt, Key::Right, shift());
        assert!(says(rt, "1 × 3 cells"));
        click(rt, "budget/block/right");
        assert!(says(rt, "Cells changed: 2"));
        click(rt, "budget/block/chart");
        assert!(says(rt, "Chart of the selected cells"));
    });
    let mut rt = open("budget", false, WIDE);
    picture(&mut rt, WIDE, "page-budget-start.png");
    click(&mut rt, "r/0/item-6/q3");
    press(&mut rt, Key::Text("2000".into()), PLAIN);
    press(&mut rt, Key::Enter, PLAIN);
    assert!(says(&mut rt, "Enter a number from 0 to 1000."));
    press(&mut rt, Key::Escape, PLAIN);
    press(&mut rt, Key::Text("52".into()), PLAIN);
    press(&mut rt, Key::Enter, PLAIN);
    assert!(says(&mut rt, "Cells changed: 1"));
    click(&mut rt, "budget/undo");
    assert!(says(&mut rt, "Undone, cells changed: 1"));
    click(&mut rt, "budget/pin");
    assert!(says(&mut rt, "Pinned rows: 2"));
}
