//! Tests of `mailbox@v1` without a view.
#![allow(clippy::unwrap_used, reason = "a failed step stops the test")]

use super::*;
use crate::model::base::Id;
use crate::model::time::{Instant, Zone};

fn at(text: &str) -> Instant {
    Instant::parse(text).unwrap()
}

fn mail(id: &str, time: &str) -> MailSummary {
    let who = MailAddress::new("mira@bakery.example").named("Mira Vale");
    MailSummary::new(id, who, format!("About {id}"), at(time))
}

fn list() -> MailList {
    let mut list = MailList::new(Zone::new("Europe/Berlin").unwrap());
    list.set(vec![
        mail("old", "2026-12-30T10:00:00Z"),
        mail("t1", "2026-12-31T10:00:00Z").thread("t").unread(true),
        // In Berlin this is the next day.
        mail("t2", "2027-01-01T23:30:00Z").thread("t").flagged(true),
        mail("new", "2027-01-02T09:00:00Z").thread("alone"),
    ])
    .unwrap();
    list
}

/// The rows in short: the day of the month, `T` for a thread, `>` for a message below it.
fn lines(list: &MailList) -> Vec<String> {
    let id = |number: usize| list.mails()[number].id.to_string();
    let rows = list.rows().iter().map(|row| match *row {
        MailRow::Day(day) => format!("day {}", day - 20_820),
        MailRow::Thread(number) => format!("T {}", id(number)),
        MailRow::Mail { number, inner } => {
            format!("{}{}", if inner { "> " } else { "" }, id(number))
        }
    });
    rows.collect()
}

#[test]
fn mbx010_messages_stand_by_day_and_the_newest_first() {
    let list = list();
    let day = list.day(at("2027-01-02T09:00:00Z")) - 20_820;
    assert_eq!(
        lines(&list),
        [
            format!("day {day}"),
            "new".into(),
            "T t2".into(),
            format!("day {}", day - 3),
            "old".into(),
        ]
    );
}

#[test]
fn mbx011_a_thread_opens_and_closes_and_knows_its_messages() {
    let mut list = list();
    let thread = Id::new("t");
    let all = list.thread(&thread).unwrap();
    assert_eq!((all.members.len(), all.unread, all.flagged), (2, 1, 1));
    assert!(list.thread(&Id::new("alone")).is_none(), "one is no thread");
    let inner = MailPlace::Mail(Id::new("t1"));
    assert_eq!(
        list.row(&inner),
        list.row(&MailPlace::Thread(thread.clone()))
    );
    list.set_open(&thread, true);
    assert_eq!(lines(&list)[2..5], ["T t2", "> t2", "> t1"]);
    assert_eq!(list.place(list.row(&inner).unwrap()), Some(inner));
    // A new message moves the thread up and leaves it open.
    list.put([mail("t3", "2027-01-02T10:00:00Z").thread("t")]);
    assert_eq!(lines(&list)[1..6], ["T t3", "> t3", "> t2", "> t1", "new"]);
    list.set_open(&thread, false);
    assert_eq!(lines(&list)[1..3], ["T t3", "new"]);
    list.remove(&[Id::new("t3"), Id::new("t2"), Id::new("unknown")]);
    assert_eq!(list.members(&MailPlace::Thread(thread)), [], "one is left");
    assert!(lines(&list).contains(&"t1".to_owned()));
}

#[test]
fn mbx001_two_with_one_identity_change_nothing() {
    let mut list = list();
    let twice = vec![mail("a", "2027-01-02T09:00:00Z"); 2];
    assert!(list.set(twice).is_err());
    assert_eq!(list.mails().len(), 4);
    let revision = list.revision();
    list.put([mail("old", "2026-12-30T10:00:00Z").unread(true)]);
    assert!(list.revision() > revision);
    assert_eq!((list.mails().len(), list.unread()), (4, 2));
}

#[test]
fn mbx050_addresses_are_read_as_people_write_them() {
    let read = |text: &str| -> Vec<(String, String)> {
        let all = read_addresses(text).into_iter();
        all.map(|a| (a.name().into(), a.address().into())).collect()
    };
    let one = |name: &str, address: &str| (name.to_owned(), address.to_owned());
    assert_eq!(
        read(
            " a@b.example,, Mira Vale <m@b.example>;\"Vale, \\\"Jo\\\"\" <j@b.example>\nmailto:c@d.example"
        ),
        [
            one("", "a@b.example"),
            one("Mira Vale", "m@b.example"),
            one("Vale, \"Jo\"", "j@b.example"),
            one("", "c@d.example"),
        ]
    );
    // A quote without an end swallows nothing.
    assert_eq!(read("\"Mira, a@b.example").len(), 2);
    for address in
        read_addresses("\"Vale, \\\"Jo\\\"\" <j@b.example>, x@y.example, A B <a@b.example>")
    {
        assert_eq!(read_addresses(&address.to_string()), [address]);
    }
}

#[test]
fn mbx051_an_address_has_a_shape() {
    for good in [
        "a@b",
        "a.b+c@d-e.example",
        "jörg@bäckerei.example",
        "o'neil@x.example",
    ] {
        assert!(is_address(good), "{good}");
    }
    let long = format!("{}@b.example", "a".repeat(MAX_ADDRESS));
    for bad in [
        "",
        "a",
        "@b",
        "a@",
        "a@b@c",
        "a b@c",
        ".a@b",
        "a..b@c",
        "a@b..c",
        "a@-b",
        "a@b.",
        "a\u{202e}@b.example",
        "a@b\u{200b}c.example",
        &long,
    ] {
        assert!(!is_address(bad), "{bad}");
    }
}

#[test]
fn mbx034_a_name_that_looks_like_another_address_is_known() {
    let of = |name: &str| MailAddress::new("x@evil.example").named(name);
    assert!(of("boss@bakery.example").is_misleading());
    assert!(of("The boss (boss@bakery.example)").is_misleading());
    assert!(!of("X@Evil.example").is_misleading());
    assert!(!of("Mira Vale").is_misleading());
}
