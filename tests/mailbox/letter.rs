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
