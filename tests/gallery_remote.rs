//! The page `data-grid-remote` of the gallery changes cells on its made-up server.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "charts-core", feature = "data-grid"))]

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
        press(rt, Key::Text(letter.to_string()));
    }
}

/// What the page says now, without the last announcement.
fn tree(rt: &Runtime<Gallery>) -> String {
    rt.accessibility_json().to_string()
}

/// The text of the first customer in the grid.
fn first(rt: &Runtime<Gallery>) -> String {
    let all = tree(rt);
    // Below the headings.
    let (_, all) = all.split_once("A-00001").unwrap();
    let (_, from) = all.split_once(r#""key":"customer","name":""#).unwrap();
    from.split('"').next().unwrap().to_owned()
}

/// Types one letter into the first customer.
fn change(rt: &mut Runtime<Gallery>, letter: &str) {
    click(rt, "r/0/0/order");
    press(rt, Key::Right);
    press(rt, Key::Enter);
    typed(rt, letter);
    press(rt, Key::Enter);
}

#[test]
fn gdp_a_cell_of_the_server_changes_and_changes_back() {
    let mut rt = show("data-grid-remote", (1200.0, 800.0));
    let before = first(&rt);
    assert!(!before.is_empty() && rt.find("remote/reset").is_none());
    change(&mut rt, "X");
    assert!(tree(&rt).contains("The server stored it, cells changed: 1"));
    assert_eq!(first(&rt), "X");
    // A new sort reads the rows again, with what the server has now.
    click(&mut rt, "order");
    assert_eq!(first(&rt), "X");
    click(&mut rt, "remote/undo");
    assert_eq!(first(&rt), before);
    change(&mut rt, "Y");
    click(&mut rt, "remote/reset");
    assert_eq!(first(&rt), before);
    assert!(rt.find("remote/reset").is_none() && rt.find("remote/undo").is_none());
}

#[test]
fn gdp_a_change_waits_until_the_server_answers() {
    let mut rt = show("data-grid-remote", (1200.0, 800.0));
    let before = first(&rt);
    click(&mut rt, "remote/hold");
    change(&mut rt, "X");
    assert_eq!(first(&rt), before, "the old value stays");
    click(&mut rt, "remote/refuse");
    assert_eq!(first(&rt), before);
    assert!(rt.find("remote/store").is_none());
    change(&mut rt, "X");
    click(&mut rt, "remote/store");
    assert_eq!(first(&rt), "X");
    // What still waits when the server answers again is stored too.
    change(&mut rt, "Z");
    click(&mut rt, "remote/hold");
    assert_eq!(first(&rt), "Z");
}
