//! The list: what it shows, the keys, the selection and its actions.

use std::time::Instant as Clock;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::mailbox::{MailAddress, MailSummary};
use rune_kit_extended::rune::{Key, Mods, Runtime, TouchPhase};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::mailbox::{MailEvent, MailLayout};
use rune_kit_extended::view::tokens::Design;

use crate::host::{App, app, at, ids, run};
use crate::window::{click, focused, names, nodes, press, press_with, rect, save, settle, tab_to};

fn shift() -> Mods {
    Mods::SHIFT
}

/// What a reader says where the keys stand.
fn active(rt: &mut Runtime<App>) -> String {
    let all = nodes(rt);
    let list = all.iter().find(|n| n["role"] == "list-box").unwrap();
    let here = &list["activeDescendant"];
    let found = all.iter().find(|n| !here.is_null() && n["key"] == *here);
    found.map_or_else(String::new, |n| n["name"].as_str().unwrap_or("").to_owned())
}

fn last(rt: &Runtime<App>) -> MailEvent {
    rt.state.events.last().unwrap().clone()
}

#[test]
fn mbx020_rows_say_all_that_they_show() {
    let mut rt = run(app());
    save(&mut rt, (1100.0, 720.0), "mailbox", "list-light");
    let rows = names(&mut rt, "list-box-option");
    assert_eq!(rows.len(), 4, "{rows:#?}");
    assert_eq!(
        rows[0],
        "unread, Mira Vale, thread, messages: 3, Re: Rye bread for the weekend, Today, 9:30, \
         with attachments, Labels: Orders, Twelve loaves are fine. Please send the order before \
         noon, so that the mill can deliver."
    );
    assert_eq!(
        rows[1],
        "flagged, City Power, Your bill for December, Today, 7:00, with attachments, \
         Labels: Invoices, 2027, Energy, Ines Falk is answering, The amount is due on 15 January."
    );
    assert!(rows[2].starts_with("unread, Trade Fair"), "{}", rows[2]);
    assert!(
        rows[2].ends_with("See what is new this year."),
        "{}",
        rows[2]
    );
    assert!(
        rows[3].starts_with("ines@bakery.example, No subject"),
        "{}",
        rows[3]
    );
    for key in ["m/day/20820", "m/day/20819", "m/count"] {
        assert!(rt.find(key).is_some(), "{key}");
    }
}

#[test]
fn mbx030_threads_open_and_close() {
    let mut rt = run(app());
    click(&mut rt, "m/thread/bread");
    assert_eq!(names(&mut rt, "list-box-option").len(), 7);
    assert_eq!(rt.state.mail.opened(), Some(&Id::new("3")), "the newest");
    save(&mut rt, (1100.0, 720.0), "mailbox", "thread-light");
    click(&mut rt, "m/thread/bread");
    assert_eq!(names(&mut rt, "list-box-option").len(), 4);
    assert_eq!(rt.state.events, [MailEvent::Opened(Id::new("3"))]);
}

#[test]
fn mbx040_the_keys_lead_through_the_list() {
    let mut rt = run(app());
    tab_to(&mut rt, "m/list");
    press(&mut rt, Key::Down);
    assert!(active(&mut rt).contains("Mira Vale"), "{}", active(&mut rt));
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Down);
    assert!(active(&mut rt).contains("Tom Reed"), "{}", active(&mut rt));
    press(&mut rt, Key::Enter);
    assert_eq!(last(&rt), MailEvent::Opened(Id::new("2")));
    press(&mut rt, Key::Left);
    press(&mut rt, Key::Left);
    assert_eq!(names(&mut rt, "list-box-option").len(), 4);
    press(&mut rt, Key::End);
    assert!(active(&mut rt).contains("ines@"), "{}", active(&mut rt));
    press(&mut rt, Key::Home);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Text("f".into()));
    let (mails, on) = (ids(&["4"]), false);
    assert_eq!(last(&rt), MailEvent::Flagged { mails, on });
    press(&mut rt, Key::Text("u".into()));
    let (mails, on) = (ids(&["4"]), false);
    assert_eq!(last(&rt), MailEvent::Read { mails, on });
}

#[test]
fn mbx043_several_are_selected_with_keys_and_pointer() {
    let mut rt = run(app());
    tab_to(&mut rt, "m/list");
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Text(" ".into()));
    assert_eq!(rt.state.mail.selected(), ids(&["3", "2", "1"]));
    press_with(&mut rt, Key::Down, shift());
    press_with(&mut rt, Key::Down, shift());
    assert_eq!(rt.state.mail.selected(), ids(&["3", "2", "4", "1", "5"]));
    save(&mut rt, (1100.0, 720.0), "mailbox", "selected-light");
    press(&mut rt, Key::Escape);
    assert!(rt.state.mail.selected().is_empty());
    press_with(&mut rt, Key::Command('a'), Mods::CMD);
    assert_eq!(rt.state.mail.selected().len(), 6);
    click(&mut rt, "m/every");
    assert!(rt.state.mail.selected().is_empty());
    click(&mut rt, "m/mail/4/select");
    assert_eq!(rt.state.mail.selected(), ids(&["4"]), "the box");
    assert_eq!(rt.state.mail.opened(), None);
}

#[test]
fn mbx046_an_action_of_the_host_takes_the_selection_and_the_keys_go_on() {
    let mut rt = run(app());
    tab_to(&mut rt, "m/list");
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Text("e".into()));
    let (action, mails) = (Id::new("done"), ids(&["4"]));
    assert_eq!(last(&rt), MailEvent::Action { action, mails });
    assert!(
        active(&mut rt).contains("Trade Fair"),
        "{}",
        active(&mut rt)
    );
    press(&mut rt, Key::Text(" ".into()));
    click(&mut rt, "m/archive");
    let (action, mails) = (Id::new("archive"), ids(&["5"]));
    assert_eq!(last(&rt), MailEvent::Action { action, mails });
    assert_eq!(rt.state.mail.list().mails().len(), 4);
}

#[test]
fn mbx048_a_finger_swipes_a_row() {
    let mut app = app();
    app.kit = Design::look(Kit::neutral(false).with_touch_controls(true));
    (app.layout, app.size) = (MailLayout::Single, (360.0, 640.0));
    let mut rt = run(app);
    save(&mut rt, (360.0, 640.0), "mailbox", "phone-light");
    let [x, y, w, h] = rect(&rt, "m/mail/4");
    let (from, line) = (x + w * 0.1, y + h / 2.0);
    rt.touch(1, TouchPhase::Started, from, line, 0.0);
    for step in 1_u8..=12 {
        let by = f32::from(step) * w * 0.07;
        rt.touch(
            1,
            TouchPhase::Moved,
            from + by,
            line,
            f64::from(step) * 0.016,
        );
        rt.frame(0.016);
    }
    rt.touch(1, TouchPhase::Ended, from + w * 0.84, line, 0.3);
    settle(&mut rt);
    let (action, mails) = (Id::new("done"), ids(&["4"]));
    assert_eq!(last(&rt), MailEvent::Action { action, mails });
    for name in names(&mut rt, "list-box-option") {
        assert!(!name.contains("City Power"));
    }
}

#[test]
fn mbx060_a_phone_goes_back_to_the_same_row() {
    let mut app = app();
    (app.layout, app.size) = (MailLayout::Single, (360.0, 640.0));
    let day = at("2026-12-01T00:00:00Z").millis();
    let older = (0..400_i64).map(|n| {
        let at = rune_kit_extended::model::time::Instant::from_millis(day - n * 3_600_000).unwrap();
        MailSummary::new(
            format!("o{n}"),
            MailAddress::new("a@b.example"),
            format!("No. {n}"),
            at,
        )
    });
    app.mail.put(older);
    let mut rt = run(app);
    tab_to(&mut rt, "m/list");
    for _ in 0..20 {
        press(&mut rt, Key::PageDown);
    }
    let here = active(&mut rt);
    press(&mut rt, Key::Enter);
    assert!(rt.find("m/list").is_none(), "the message takes its place");
    assert_eq!(focused(&rt), "m/letter/back");
    save(&mut rt, (360.0, 640.0), "mailbox", "phone-letter-light");
    press(&mut rt, Key::Enter);
    assert_eq!(active(&mut rt), here);
    assert_eq!(last(&rt), MailEvent::Closed);
}

#[test]
fn mbx080_a_hundred_thousand_messages_take_no_time() {
    let mut app = app();
    let day = at("2027-01-02T00:00:00Z").millis();
    let many = (0..100_000_i64).map(|n| {
        let at = rune_kit_extended::model::time::Instant::from_millis(day - n * 600_000).unwrap();
        MailSummary::new(
            format!("x{n}"),
            MailAddress::new("a@b.example"),
            "Subject",
            at,
        )
        .thread(format!("t{}", n / 3))
        .unread(n % 5 == 0)
    });
    app.mail.set(many.collect()).unwrap();
    let mut rt = run(app);
    tab_to(&mut rt, "m/list");
    press(&mut rt, Key::End);
    let all = nodes(&mut rt).len();
    assert!(all < 200, "only what is in view is built, not {all}");
    press_with(&mut rt, Key::Command('a'), Mods::CMD);
    assert_eq!(rt.state.mail.selected().len(), 100_000);
    let start = Clock::now();
    for _ in 0..30 {
        rt.invalidate();
        rt.frame(1.0 / 60.0);
    }
    let each = start.elapsed() / 30;
    assert!(each.as_millis() < 120, "{each:?} for each picture");
    // To know that all are read and have a flag, each of them has to be looked at.
    let all: Vec<_> = rt.state.mail.list().mails().to_vec();
    let all = all.into_iter().map(|mail| mail.unread(false).flagged(true));
    rt.state.mail.put(all);
    settle(&mut rt);
    let start = Clock::now();
    for _ in 0..30 {
        rt.invalidate();
        rt.frame(1.0 / 60.0);
    }
    let each = start.elapsed() / 30;
    assert!(each.as_millis() < 120, "{each:?} for each picture");
}

#[test]
fn mbx040_the_rows_have_the_names_of_their_mailbox_and_layout() {
    let mut first = app();
    first.kit = Design::look(Kit::neutral(false).with_touch_controls(true));
    (first.layout, first.size) = (MailLayout::Single, (360.0, 640.0));
    let mut rt = run(first);
    let [_, _, wide, tall] = rect(&rt, "m/mail/4/select");
    assert!(wide >= 44.0 && tall >= 44.0, "{wide} {tall}");
    assert!(rt.find("m/mail/4/swipe").is_some());
    tab_to(&mut rt, "m/list");
    press(&mut rt, Key::Down);
    // The same rows without what a finger does.
    rt.state.kit = Design::look(Kit::neutral(false));
    rt.state.layout = MailLayout::Beside;
    settle(&mut rt);
    assert!(rt.find("m/mail/4/swipe").is_none());
    assert!(!active(&mut rt).is_empty());
    // Another mailbox with as many rows, changed as often.
    let mut other = app().mail;
    let mails = crate::host::mails().into_iter().map(|mut mail| {
        mail.id = Id::new(format!("b{}", mail.id.as_str()));
        mail
    });
    other.set(mails.collect()).unwrap();
    rt.state.mail = other;
    settle(&mut rt);
    assert!(rt.find("m/mail/b4").is_some());
    assert!(rt.find("m/mail/4").is_none());
}

#[test]
fn mbx046_the_keys_go_to_the_list_when_the_open_message_is_gone() {
    let mut app = app();
    (app.layout, app.size) = (MailLayout::Single, (360.0, 640.0));
    let mut rt = run(app);
    click(&mut rt, "m/mail/4");
    assert_eq!(focused(&rt), "m/letter/back");
    // The server took it away.
    rt.state.mail.remove(&ids(&["4"]));
    settle(&mut rt);
    assert_eq!(focused(&rt), "m/list");
    assert!(active(&mut rt).contains("Trade Fair"));
}

#[test]
fn mbx021_a_wide_list_has_one_line_for_each_message() {
    let mut app = app();
    app.layout = MailLayout::Below;
    app.kit = Design::look(Kit::neutral(true));
    let mut rt = run(app);
    click(&mut rt, "m/mail/5");
    save(&mut rt, (1100.0, 720.0), "mailbox", "below-dark");
    let [_, _, _, height] = rect(&rt, "m/mail/5");
    assert!(height < 48.0, "{height}");
    let (list, side) = (rect(&rt, "m/list"), rect(&rt, "m/letter"));
    assert!(list[1] + list[3] <= side[1]);
}
