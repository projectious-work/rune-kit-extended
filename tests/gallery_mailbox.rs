//! The gallery page `mailbox`: a visitor uses it as in the window, and its pictures at two widths go
//! to `target/gallery/mailbox-page/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "mailbox", feature = "charts-core"))]

#[path = "../examples/gallery/app.rs"]
mod app;
#[path = "support/window.rs"]
mod window;

use app::{Appearance, Gallery, Page};
use rune::{Env, Runtime};
use window::{click, has, save, settle};

const WIDE: (f32, f32) = (1280.0, 820.0);
const PHONE: (f32, f32) = (390.0, 844.0);

fn open(dark: bool, size: (f32, f32)) -> Runtime<Gallery> {
    let mut gallery = Gallery::new();
    if dark {
        gallery.set_appearance(Appearance::Dark);
    }
    gallery.set_page(Page::from_id("mailbox").unwrap());
    let mut rt = Runtime::new(gallery, app::view, size, Env::new(dark, 2.0));
    settle(&mut rt);
    rt
}

#[test]
fn a_visitor_reads_answers_and_files_a_message() {
    let mut rt = open(false, WIDE);
    click(&mut rt, "mailbox/mail/oven");
    assert!(has(&mut rt, "Blocked pictures from outside: 1"));
    save(&mut rt, WIDE, "mailbox-page", "letter-light");
    click(&mut rt, "mailbox/letter/reply");
    save(&mut rt, WIDE, "mailbox-page", "reply-light");
    click(&mut rt, "mail-draft/send");
    assert!(has(
        &mut rt,
        "The host would send the message now. Recipients: 1."
    ));
    click(&mut rt, "mailbox/letter/archive");
    assert!(has(&mut rt, "1 message moved to the archive."));
    assert!(rt.find("mailbox/mail/oven").is_none());
}

#[test]
fn the_message_also_opens_below_the_list_and_alone_on_a_phone() {
    let mut rt = open(true, WIDE);
    click(&mut rt, "mailbox-layout/1");
    click(&mut rt, "mailbox/mail/bill");
    save(&mut rt, WIDE, "mailbox-page", "below-dark");
    let mut rt = open(true, PHONE);
    save(&mut rt, PHONE, "mailbox-page", "phone-dark");
    click(&mut rt, "mailbox/mail/trap");
    assert!(rt.find("mailbox/list").is_none());
    save(&mut rt, PHONE, "mailbox-page", "phone-letter-dark");
    click(&mut rt, "mailbox/letter/back");
    assert!(rt.find("mailbox/mail/trap").is_some());
}
