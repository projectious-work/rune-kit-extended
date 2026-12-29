//! The gallery pages `conversation`, `logs` and `services`: a visitor uses them as in the window, and
//! their pictures at three widths go to `target/gallery/p14/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "assistant", feature = "operations", feature = "charts-core"))]

#[path = "../examples/gallery/app.rs"]
mod app;
#[path = "support/window.rs"]
mod window;

use app::{Appearance, Gallery, Page};
use rune::{Env, Runtime};
use window::{click, has, names, node, press, rect, save, settle};

const WIDE: (f32, f32) = (1200.0, 800.0);
const PHONE: (f32, f32) = (390.0, 844.0);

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

/// Lets the page run until `done` says so.
fn until(rt: &mut Runtime<Gallery>, done: impl Fn(&mut Runtime<Gallery>) -> bool) {
    for _ in 0..40 {
        settle(rt);
        if done(rt) {
            return;
        }
    }
    panic!("the page does not get there");
}

#[test]
fn the_assistant_answers_and_its_action_waits_for_approval() {
    let mut rt = open("conversation", false, WIDE);
    node(&mut rt, "status", "Answer complete");
    click(&mut rt, "chat-example");
    click(&mut rt, "chat/send");
    node(&mut rt, "status", "Answering");
    until(&mut rt, |rt| has(rt, "Answer complete"));
    let id = rt.state.newest_message().unwrap();
    click(&mut rt, &format!("chat/message/{id}/steps"));
    assert_eq!(names(&mut rt, "list-item").len(), 2);
    click(&mut rt, "chat/approval/1/approve");
    assert!(has(&mut rt, "The host would send the email now."));
}

#[test]
fn an_answer_is_stopped_broken_off_and_asked_again() {
    let mut rt = open("conversation", false, WIDE);
    click(&mut rt, "chat-example");
    click(&mut rt, "chat/send");
    click(&mut rt, "chat/stop");
    node(&mut rt, "status", "Answer stopped");
    let id = rt.state.newest_message().unwrap();
    click(&mut rt, &format!("chat/message/{id}/retry"));
    node(&mut rt, "status", "Answering");
    click(&mut rt, "chat-break");
    let said = "The answer broke off: the connection was lost";
    node(&mut rt, "status", said);
}

#[test]
fn the_lines_arrive_only_while_they_run() {
    let mut rt = open("logs", false, WIDE);
    assert!(has(&mut rt, "400 of 400 lines"));
    settle(&mut rt);
    assert!(has(&mut rt, "400 of 400 lines"));
    click(&mut rt, "logs-run");
    until(&mut rt, |rt| !has(rt, "400 of 400 lines"));
    click(&mut rt, "logs-error");
    assert_eq!(
        names(&mut rt, "region").len(),
        2,
        "the page and the details"
    );
}

#[test]
fn a_broken_service_comes_first() {
    let mut rt = open("services", false, WIDE);
    let first = names(&mut rt, "list-box-option").remove(0);
    assert!(
        first.starts_with("mail, Service, Dublin, Failed"),
        "{first}"
    );
    click(&mut rt, "services/resource/orders");
    press(&mut rt, rune::Key::Enter);
    let said = "The host would open the page of \u{201c}orders\u{201d}.";
    assert!(has(&mut rt, said));
    click(&mut rt, "services-mail");
    let first = names(&mut rt, "list-box-option").remove(0);
    assert!(first.starts_with("orders"), "{first}");
}

#[test]
fn the_pages_fit_a_phone() {
    for (page, view) in [
        ("conversation", "chat/messages"),
        ("logs", "logs/lines"),
        ("services", "services/list"),
    ] {
        let rt = open(page, false, PHONE);
        let [x, _, width, height] = rect(&rt, view);
        assert!(x >= 0.0 && x + width <= PHONE.0, "{page}");
        assert!(height > 200.0, "{page} {height}");
    }
}

#[test]
fn the_pictures_of_the_pages() {
    for page in ["conversation", "logs", "services"] {
        for (name, size) in [("", WIDE), ("narrow-", PHONE)] {
            for (tone, dark) in [("light", false), ("dark", true)] {
                let mut rt = open(page, dark, size);
                save(
                    &mut rt,
                    size,
                    &format!("p14-{page}"),
                    &format!("{name}{tone}"),
                );
            }
        }
    }
}
