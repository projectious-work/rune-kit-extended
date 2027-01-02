//! The gallery pages `talks` and `questions`: a visitor uses them as in the window. Their pictures go
//! to `target/gallery/talks/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "talks", feature = "operations", feature = "charts-core"))]

#[path = "../examples/gallery/app.rs"]
mod app;
#[path = "support/window.rs"]
mod window;

use app::{Appearance, Gallery, Page};
use rune::{Env, Key, Runtime};
use window::{click, has, press, rect, save, settle, type_text};

const WIDE: (f32, f32) = (1440.0, 900.0);
const MEDIUM: (f32, f32) = (1180.0, 800.0);
const PHONE: (f32, f32) = (360.0, 780.0);

fn open(page: &str, dark: bool, size: (f32, f32)) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    if dark {
        gallery.set_appearance(Appearance::Dark);
    }
    gallery.set_page(Page::from_id(page).unwrap());
    let mut rt = Runtime::new(gallery, app::view, size, Env::new(dark, 2.0));
    rt.poll = Some(app::poll);
    settle(&mut rt);
    rt
}

fn say(rt: &mut Runtime<Gallery>, field: &str, words: &str) {
    click(rt, field);
    type_text(rt, words);
    press(rt, Key::Enter);
}

#[test]
fn the_team_talks_in_channels_and_threads() {
    let mut rt = open("talks", false, WIDE);
    save(&mut rt, WIDE, "talks", "gallery-start");
    click(&mut rt, "talk-kassel/message/k7/retry");
    assert!(!has(&mut rt, "Not sent: no connection"));
    say(&mut rt, "talk-kassel/write", "Call me when it is signed.");
    assert!(has(&mut rt, "Call me when it is signed."));
    click(&mut rt, "talks-typing");
    assert!(has(&mut rt, "Ann Lee is typing"));
    click(&mut rt, "talks-arrive");
    assert!(has(&mut rt, "The carrier has confirmed Monday."));
    click(&mut rt, "talk-list/talk/sales");
    assert!(rt.find("talk-sales/messages").is_some());
    click(&mut rt, "talk-list/talk/kassel");
    click(&mut rt, "talk-kassel/message/k3/more");
    click(&mut rt, "talk-kassel/message/k3/menu/thread");
    say(&mut rt, "talk-thread/write", "Which one is the newest?");
    assert!(has(&mut rt, "Answers: 1, last 10:00"));
    save(&mut rt, WIDE, "talks", "gallery-thread");
    click(&mut rt, "talk-thread/back");
    assert!(rt.find("talk-thread/messages").is_none());
}

#[test]
fn a_mention_is_written_with_the_keys() {
    let mut rt = open("talks", false, MEDIUM);
    click(&mut rt, "talk-kassel/write");
    type_text(&mut rt, "@bo");
    press(&mut rt, Key::Enter);
    type_text(&mut rt, "thanks");
    press(&mut rt, Key::Enter);
    assert!(has(&mut rt, "@Bob Kim thanks"));
}

#[test]
fn a_question_takes_votes_answers_and_a_best_one() {
    let mut rt = open("questions", false, MEDIUM);
    save(&mut rt, MEDIUM, "talks", "gallery-question");
    assert!(has(&mut rt, "Votes: 4"));
    click(&mut rt, "question/message/q/up");
    assert!(has(&mut rt, "Votes: 5"));
    click(&mut rt, "question/message/a2/mark");
    assert!(rt.find("question/message/a2/best").is_some());
    assert!(rt.find("question/message/a3/best").is_none());
    say(&mut rt, "question/write", "Thank you all.");
    assert!(has(&mut rt, "Answers: 4"));
}

#[test]
fn a_phone_shows_the_list_or_the_talk() {
    let mut rt = open("talks", true, PHONE);
    let [x, _, width, height] = rect(&rt, "talk-kassel/messages");
    assert!(
        x >= 0.0 && x + width <= PHONE.0 && height > 200.0,
        "{height}"
    );
    save(&mut rt, PHONE, "talks", "gallery-phone-talk");
    click(&mut rt, "talk-kassel/back");
    save(&mut rt, PHONE, "talks", "gallery-phone-list");
    click(&mut rt, "talk-list/talk/ann");
    assert!(rt.find("talk-ann/messages").is_some() && rt.find("talk-list/talk/ann").is_none());
    let mut rt = open("questions", true, PHONE);
    save(&mut rt, PHONE, "talks", "gallery-phone-question");
}
