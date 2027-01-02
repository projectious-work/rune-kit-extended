//! The open message.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::mailbox::{
    MailAddress, MailBody, MailColleague, MailLetter, MailSummary,
};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::mailbox::MailEvent;
use rune_kit_extended::view::tokens::Design;

use crate::host::{App, app, at, letter, run};
use crate::window::{click, has, names, nodes, press, save, settle};
use rune_kit_extended::rune::{Key, Runtime};
use rune_kit_extended::view::document::LinkTarget;

fn opened(app: App, mail: &str) -> Runtime<App> {
    let mut rt = run(app);
    click(&mut rt, &format!("m/mail/{mail}"));
    rt
}

fn text(rt: &mut Runtime<App>) -> String {
    let all = nodes(rt);
    let all = all.iter().filter_map(|n| n["name"].as_str());
    all.collect::<Vec<_>>().join("\n")
}

#[test]
fn mbx070_a_message_shows_its_head_its_files_and_its_text() {
    let mut app = app();
    let who = vec![
        MailColleague::reading("Ines Falk"),
        MailColleague::answering("Jo Park"),
    ];
    app.mail.set_colleagues(&Id::new("5"), who);
    let mut rt = opened(app, "5");
    save(&mut rt, (1100.0, 720.0), "mailbox", "letter-light");
    let all = text(&mut rt);
    for words in [
        "Tom Reed",
        "tom@mill.example",
        "To: Tom Reed, ines@bakery.example",
        "Cc: Guest 0, Guest 1, Guest 2 +27",
        "Today, 9:30",
        "Jo Park is answering",
        "order.pdf",
        "new oven",
    ] {
        assert!(all.contains(words), "{words} in {all}");
    }
    click(&mut rt, "m/letter/recipients");
    assert!(has(&mut rt, "Cc: Guest 0 <guest0@bakery.example>"));
    save(&mut rt, (1100.0, 720.0), "mailbox", "recipients-light");
}

/// The message "5" with this text, from this address.
fn shown(from: &str, body: MailBody) -> Runtime<App> {
    let mut app = app();
    app.answers = false;
    let mut rt = opened(app, "5");
    let time = at("2027-01-02T09:30:00Z");
    let letter = MailLetter::new("5", MailAddress::new(from), "x", time, body);
    assert!(rt.state.mail.show(letter));
    settle(&mut rt);
    rt
}

#[test]
fn mbx064_brackets_stand_as_they_were_written() {
    let plain = MailBody::Plain("see (a) and [1]\n\n[x]\n\n(y)\\[z\\]".into());
    let mut rt = shown("a@b.example", plain);
    let all = text(&mut rt);
    for line in ["see (a) and [1]", "[x]", "(y)\\[z\\]"] {
        assert!(all.lines().any(|l| l == line), "{line} in {all}");
    }
    let marked = MailBody::Markdown(
        "see \\(a\\) and \\[1\\]\n\n\\[x\\]\n\nfrom $5 \\[net\\] to 6$\n\n`\\[z\\]`".into(),
    );
    let mut rt = shown("a@b.example", marked);
    let all = text(&mut rt);
    for line in ["see (a) and [1]", "[x]", "from $5 [net] to 6$"] {
        assert!(all.lines().any(|l| l == line), "{line} in {all}");
    }
    assert!(all.contains("\\[z\\]"), "code stays: {all}");
}

#[test]
fn mbx072_pictures_of_links_show_and_others_are_counted() {
    let body = "[![Sale](https://x.example/1)](https://y.example)\n\n\
        ![b](data:image/png;base64,AA)\n\n# ![c](https://x.example/2)\n\n\
        | ![d](https://x.example/3) |\n|---|\n| e |";
    let mut rt = shown("a@b.example", MailBody::Markdown(body.into()));
    save(&mut rt, (1100.0, 720.0), "mailbox", "pictures-light");
    let own = ["data:image/png;base64,AA"];
    assert!(rt.state.asked.borrow().iter().all(|p| own.contains(&&**p)));
    assert!(!rt.state.asked.borrow().is_empty());
    assert!(has(&mut rt, "Blocked pictures from outside: 1"));
    assert!(has(
        &mut rt,
        "Pictures in tables and headings that do not show here: 2"
    ));
    assert_eq!(names(&mut rt, "link"), ["Sale"]);
    click(&mut rt, "m/letter/pictures/once");
    let asked = |rt: &Runtime<App>| {
        rt.state
            .asked
            .borrow()
            .contains(&"https://x.example/1".into())
    };
    assert!(asked(&rt));
    // The same row again changes nothing.
    click(&mut rt, "m/mail/5");
    assert!(rt.find("m/letter/loading").is_none());
    assert!(rt.find("m/letter/pictures").is_none());
    // The host hears of it all the same: it may show something else in this place.
    assert_eq!(rt.state.events.len(), 3);
    let again = rt.state.mail.letter().cloned().unwrap();
    assert!(rt.state.mail.show(again));
    settle(&mut rt);
    assert!(rt.find("m/letter/pictures").is_none(), "still allowed");
}

#[test]
fn mbx034_a_long_address_keeps_its_end() {
    let from = format!("support@bank.example.{}evil.example", "secure.".repeat(36));
    let mut rt = shown(&from, MailBody::Plain("Pay".into()));
    let who = MailAddress::new(from.clone()).named("help@bank.example");
    let time = at("2027-01-02T09:30:00Z");
    rt.state
        .mail
        .put([MailSummary::new("5", who.clone(), "Invoice", time)]);
    let body = MailBody::Plain("Pay".into());
    let letter = MailLetter::new("5", who, "x", time, body).to([MailAddress::new(from.clone())]);
    assert!(rt.state.mail.show(letter));
    settle(&mut rt);
    save(&mut rt, (1100.0, 720.0), "mailbox", "long-address-light");
    assert!(has(
        &mut rt,
        &format!("The name holds another address. This message comes from {from}.")
    ));
    let rows = names(&mut rt, "list-box-option");
    assert!(rows.iter().any(|r| r.contains("evil.example")), "{rows:?}");
}

#[test]
fn mbx072_pictures_from_outside_wait_for_the_user() {
    let mut rt = opened(app(), "5");
    let asked = |rt: &Runtime<App>| rt.state.asked.borrow().clone();
    assert!(
        asked(&rt).iter().all(|place| place == "cid:logo"),
        "{:?}",
        asked(&rt)
    );
    assert!(
        !asked(&rt).is_empty(),
        "what came with the message shows at once"
    );
    assert!(has(&mut rt, "Blocked pictures from outside: 1"));
    click(&mut rt, "m/letter/pictures/once");
    assert!(asked(&rt).iter().any(|place| place.starts_with("https://")));
    let (mail, always) = (Id::new("5"), false);
    assert_eq!(
        rt.state.events.last(),
        Some(&MailEvent::PicturesAllowed { mail, always })
    );
    assert!(rt.find("m/letter/pictures").is_none());
}

#[test]
fn mbx073_pictures_wait_wherever_they_stand_in_the_text() {
    for source in [
        "before ![a](https://x.example/1) after",
        "- item\n- ![a](https://x.example/1)",
        "> ![a](https://x.example/1)",
        "| a |\n|---|\n| ![a](https://x.example/1) |",
        "[![a](https://x.example/1)](https://y.example)",
        "![a][p]\n\n[p]: https://x.example/1",
        "# ![a](https://x.example/1)",
        "![a](//x.example/1)",
        "![a](CID.evil:1)",
    ] {
        let mut app = app();
        app.answers = false;
        let mut rt = opened(app, "5");
        let body = MailBody::Markdown(source.into());
        let time = at("2027-01-02T09:30:00Z");
        let letter = MailLetter::new("5", MailAddress::new("a@b.example"), "x", time, body);
        assert!(rt.state.mail.show(letter));
        settle(&mut rt);
        assert_eq!(*rt.state.asked.borrow(), Vec::<String>::new(), "{source}");
        // Either the view says that it blocked a picture, or none can show in this place.
        let blocked = rt.find("m/letter/pictures/once").is_some();
        if blocked {
            click(&mut rt, "m/letter/pictures/once");
        }
        assert!(blocked || rt.state.asked.borrow().is_empty());
    }
}

#[test]
fn mbx071_a_name_that_is_another_address_is_shown_with_a_warning() {
    let mut app = app();
    app.answers = false;
    app.kit = Design::look(Kit::neutral(true));
    let from = MailAddress::new("thief@evil.example").named("boss@bakery.example");
    let time = at("2027-01-02T09:30:00Z");
    app.mail
        .put([MailSummary::new("5", from.clone(), "Invoice", time)]);
    let mut rt = opened(app, "5");
    // The list names the address that the message comes from.
    let rows = names(&mut rt, "list-box-option");
    assert!(
        rows.iter().any(|r| r.contains("thief@evil.example")),
        "{rows:?}"
    );
    let body = MailBody::Plain("Pay at once: https://evil.example/pay\n> really?".into());
    assert!(
        rt.state
            .mail
            .show(MailLetter::new("5", from, "Invoice", time, body))
    );
    settle(&mut rt);
    save(&mut rt, (1100.0, 720.0), "mailbox", "misleading-dark");
    let all = text(&mut rt);
    assert!(
        all.contains("This message comes from thief@evil.example."),
        "{all}"
    );
    assert_eq!(names(&mut rt, "link"), ["https://evil.example/pay"]);
}

#[test]
fn mbx075_a_text_without_end_shows_its_beginning() {
    for text in [
        "a\u{301}\u{302}".repeat(3_000_000),
        "https://a.example/b ".repeat(200_000),
        "> ".repeat(500_000),
        "word ".repeat(2_000_000),
    ] {
        for body in [
            MailBody::Plain(text.clone()),
            MailBody::Markdown(text.clone()),
        ] {
            let mut app = app();
            app.answers = false;
            let mut rt = opened(app, "5");
            let time = at("2027-01-02T09:30:00Z");
            let letter = MailLetter::new("5", MailAddress::new("a@b.example"), "x", time, body);
            let start = std::time::Instant::now();
            assert!(rt.state.mail.show(letter));
            settle(&mut rt);
            let took = start.elapsed();

            assert!(took.as_secs() < 30, "{took:?}");
            let cut = rt.find("m/letter/cut").is_some();
            assert!(cut || text.len() < 2_000_001);
        }
    }
}

#[test]
fn mbx062_an_answer_for_another_message_changes_nothing() {
    let mut app = app();
    app.answers = false;
    let mut rt = opened(app, "5");
    assert!(has(&mut rt, "The message is loading"));
    assert!(!rt.state.mail.show(letter(&Id::new("4"))));
    assert!(
        rt.state
            .mail
            .failed(&Id::new("5"), "No answer from the server")
    );
    settle(&mut rt);
    save(&mut rt, (1100.0, 720.0), "mailbox", "failed-light");
    assert!(has(&mut rt, "The message could not be loaded"));
    click(&mut rt, "m/letter/failed/action");
    assert_eq!(rt.state.events.len(), 2, "asked again");
}

#[test]
fn mbx074_links_and_files_are_only_reported() {
    let mut rt = opened(app(), "5");
    click(&mut rt, "m/letter/files/file/a/save");
    let (mail, file) = (Id::new("5"), Id::new("a"));
    assert_eq!(
        rt.state.events.last(),
        Some(&MailEvent::FileSaved { mail, file })
    );
    for _ in 0..60 {
        press(&mut rt, Key::Tab);
        let on_link = nodes(&mut rt).iter().any(|n| {
            let states = n["states"].as_array();
            n["role"] == "link" && states.is_some_and(|s| s.iter().any(|s| s == "focused"))
        });
        if on_link {
            break;
        }
    }
    press(&mut rt, Key::Enter);
    let target = LinkTarget::Address("https://fair.example/plan".into());
    let mail = Id::new("5");
    assert_eq!(
        rt.state.events.last(),
        Some(&MailEvent::Link { mail, target })
    );
}
