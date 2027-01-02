//! The message that the user writes.

use rune_kit_extended::model::base::{Applied, Id};
use rune_kit_extended::model::form::{Attachment, AttachmentState};
use rune_kit_extended::model::mailbox::{MailAddress, MailBody};
use rune_kit_extended::model::time::Zone;
use rune_kit_extended::rune::{Cx, El, Env, Key, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::mailbox::{
    MailComposer, MailDraftEvent, MailDraftState, MailDraftStatus, MailField,
};
use rune_kit_extended::view::tokens::Design;

use crate::host::{at, mira, tom};
use crate::window::{click, focused, has, names, press, rect, save, settle, type_text};

struct App {
    kit: Kit,
    draft: MailDraftState,
    size: (f32, f32),
    events: Vec<MailDraftEvent>,
}

fn known() -> Vec<MailAddress> {
    vec![mira(), tom(), MailAddress::new("mia@shop.example")]
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let mut layer = Vec::new();
    let view = MailComposer::new(
        |a: &App| &a.draft,
        |a: &mut App| &mut a.draft,
        |a: &App| a.draft.text(),
        |a: &mut App| a.draft.text_mut(),
    )
    .attaches(true)
    .on_event(|a: &mut App, event, _| {
        if let MailDraftEvent::SuggestionsWanted { request, query } = &event {
            let fits = |one: &MailAddress| {
                let all = format!("{} {}", one.name(), one.address()).to_lowercase();
                all.contains(&query.to_lowercase())
            };
            let found = known().into_iter().filter(fits).collect();
            assert_eq!(a.draft.suggest(*request, found), Applied::Accepted);
        }
        a.events.push(event);
    })
    .build(app, &app.kit, &mut layer);
    col()
        .size(app.size.0, app.size.1)
        .padding(8.0)
        .fill(app.kit.c.page)
        .child(view)
        .children(layer)
}

fn run(size: (f32, f32), dark: bool, change: impl FnOnce(&mut MailDraftState)) -> Runtime<App> {
    let mut draft = MailDraftState::new("d", Zone::utc());
    change(&mut draft);
    let app = App {
        kit: Design::look(Kit::neutral(dark)),
        draft,
        size,
        events: Vec::new(),
    };
    let mut rt = Runtime::new(app, view, size, Env::new(dark, 2.0));
    settle(&mut rt);
    rt
}

fn to(rt: &Runtime<App>) -> Vec<String> {
    let all = rt.state.draft.recipients(MailField::To).iter();
    all.map(ToString::to_string).collect()
}

#[test]
fn mbx100_recipients_come_from_suggestions_and_from_what_is_written() {
    let mut rt = run((760.0, 620.0), false, |_| {});
    click(&mut rt, "d/to/input");
    type_text(&mut rt, "mi");
    assert_eq!(
        names(&mut rt, "list-box-option").len(),
        3,
        "{:?}",
        names(&mut rt, "list-box-option")
    );
    save(&mut rt, (760.0, 620.0), "mailbox", "suggestions-light");
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Enter);
    assert_eq!(to(&rt), ["Tom Reed <tom@mill.example>"]);
    assert!(focused(&rt).ends_with("input"));
    type_text(&mut rt, "ines@bakery.example,");
    type_text(&mut rt, "nobody");
    press(&mut rt, Key::Enter);
    assert_eq!(to(&rt).len(), 3);
    assert!(has(&mut rt, "“nobody” is not a mail address"));
    click(&mut rt, "d/send");
    assert!(has(&mut rt, "Correct the marked addresses first."));
    click(&mut rt, "d/to/input");
    press(&mut rt, Key::Backspace);
    assert_eq!(to(&rt).len(), 2);
    click(&mut rt, "d/to/remove/0");
    assert_eq!(to(&rt), ["ines@bakery.example"]);
    // What is written and left counts too.
    type_text(&mut rt, "anna@b.example");
    click(&mut rt, "d/subject");
    assert_eq!(to(&rt).len(), 2, "{:?}", to(&rt));
}

#[test]
fn mbx104_a_message_is_sent_once_all_is_there() {
    let mut rt = run((760.0, 620.0), false, |draft| {
        let file = Attachment::new("a", "order.pdf").detail("240 KB");
        draft.attach(file.state(AttachmentState::Running(Some(0.4))));
        draft
            .set_quote(Some(MailBody::Plain("> Old\nWhen?".into())))
            .unwrap();
    });
    click(&mut rt, "d/send");
    assert!(has(&mut rt, "Add a recipient first."));
    assert!(focused(&rt).ends_with("input"));
    type_text(&mut rt, "tom@mill.example");
    click(&mut rt, "d/send");
    assert!(has(
        &mut rt,
        "Wait until every file is ready, or remove it."
    ));
    save(&mut rt, (760.0, 620.0), "mailbox", "draft-light");
    rt.state.draft.attach(Attachment::new("a", "order.pdf"));
    settle(&mut rt);
    click(&mut rt, "d/send");
    assert!(has(&mut rt, "This message has no subject."));
    let sent = |rt: &Runtime<App>| {
        let found = rt.state.events.iter().filter_map(|e| match e {
            MailDraftEvent::Send(draft) => Some(draft.clone()),
            _ => None,
        });
        found.collect::<Vec<_>>()
    };
    assert!(sent(&rt).is_empty());
    click(&mut rt, "d/send");
    let all = sent(&rt);
    assert_eq!(all.len(), 1, "the second try goes without a subject");
    assert_eq!(all[0].to, [MailAddress::new("tom@mill.example")]);
    assert_eq!(all[0].quote, Some(MailBody::Plain("> Old\nWhen?".into())));
    rt.state.draft.set_status(MailDraftStatus::Sending);
    settle(&mut rt);
    click(&mut rt, "d/send");
    assert_eq!(sent(&rt).len(), 1, "not twice");
}

#[test]
fn mbx106_the_text_has_a_form_and_changes_the_draft() {
    let mut rt = run((360.0, 640.0), true, |draft| {
        draft.set_recipients(MailField::To, vec![mira()]);
        draft.set_recipients(MailField::Cc, vec![tom()]);
        draft.set_subject("Rye\nbread");
        draft
            .text_mut()
            .open_markdown("The **oven** is hot.")
            .unwrap();
        draft.set_status(MailDraftStatus::Saved(Some(at("2027-01-02T09:05:00Z"))));
    });
    assert_eq!(rt.state.draft.subject(), "Rye bread");
    assert!(has(&mut rt, "Draft saved at 9:05"));
    save(&mut rt, (360.0, 640.0), "mailbox", "draft-phone-dark");
    click(&mut rt, "d/subject");
    press(&mut rt, Key::End);
    type_text(&mut rt, "!");
    assert_eq!(rt.state.draft.status(), &MailDraftStatus::Unsaved);
    let version = rt.state.draft.version();
    assert_eq!(
        rt.state.events.last(),
        Some(&MailDraftEvent::Changed(version))
    );
    // The answer to what the user has changed since then says nothing about the draft of now.
    type_text(&mut rt, "!");
    assert_eq!(rt.state.draft.saved(version, None), Applied::Stale);
    assert_eq!(rt.state.draft.save_failed(version, "Full"), Applied::Stale);
    assert_eq!(rt.state.draft.status(), &MailDraftStatus::Unsaved);
    let version = rt.state.draft.version();
    assert_eq!(rt.state.draft.saved(version, None), Applied::Accepted);
    rt.state.draft.attach(Attachment::new("a", "order.pdf"));
    assert_eq!(rt.state.draft.status(), &MailDraftStatus::Unsaved);
    let failed = MailDraftStatus::SaveFailed("mira".into());
    assert!(!format!("{failed:?}").contains("mira"));
    let draft = rt.state.draft.draft();
    assert_eq!(draft.body.to_markdown().trim(), "The **oven** is hot.");
    assert!(!format!("{draft:?}").contains("mira"));
}

#[test]
fn mbx108_the_quoted_text_folds_and_goes() {
    let mut rt = run((760.0, 620.0), false, |draft| {
        draft
            .set_quote(Some(MailBody::Plain("When is the oven ready?".into())))
            .unwrap();
    });
    click(&mut rt, "d/quoted/fold");
    save(&mut rt, (760.0, 620.0), "mailbox", "quote-light");
    assert!(rt.find("d/quoted/scroll").is_some());
    click(&mut rt, "d/quoted/leave");
    assert!(rt.state.draft.draft().quote.is_none());
}

#[test]
fn mbx102_a_pasted_book_of_recipients_stops_nothing() {
    let mut rt = run((760.0, 620.0), false, |_| {});
    let start = std::time::Instant::now();
    let many: Vec<_> = (0..20_000)
        .map(|n| MailAddress::new(format!("g{n}@b.example")))
        .collect();
    rt.state.draft.set_recipients(MailField::To, many);
    settle(&mut rt);
    assert_eq!(rt.state.draft.recipients(MailField::To).len(), 500);
    assert!(has(&mut rt, "No more than 500 recipients fit here"));
    assert!(start.elapsed().as_secs() < 30, "{:?}", start.elapsed());
    rt.state.draft.detach(&Id::new("none"));
}

#[test]
fn mbx111_a_phone_leaves_room_for_the_text() {
    for (height, copies) in [(640.0, 3), (360.0, 0)] {
        let size = (360.0, height);
        let mut draft = MailDraftState::new("d", Zone::utc());
        let some = |count: usize| {
            let all = (0..count).map(|n| MailAddress::new(format!("guest{n}@b.example")));
            all.collect::<Vec<_>>()
        };
        draft.set_recipients(MailField::To, some(copies.max(1)));
        draft.set_recipients(MailField::Cc, some(copies));
        let app = App {
            kit: Design::look(Kit::neutral(false).with_touch_controls(true)),
            draft,
            size,
            events: Vec::new(),
        };
        let mut rt = Runtime::new(app, view, size, Env::new(false, 2.0));
        settle(&mut rt);
        save(&mut rt, size, "mailbox", &format!("draft-touch-{height}"));
        let [_, _, _, room] = rect(&rt, "d/text/scroll");
        assert!(room >= 88.0, "{room} at {height}");
        // Also over the text itself, which has nothing to scroll.
        rt.wheel(20.0, height - 20.0, -2_000.0);
        settle(&mut rt);
        save(
            &mut rt,
            size,
            "mailbox",
            &format!("draft-touch-end-{height}"),
        );
        let [_, top, _, room] = rect(&rt, "d/text/scroll");
        assert!(top >= 0.0 && top + room <= height, "{top} {room} {height}");
        click(&mut rt, "d/text/below");
        type_text(&mut rt, "Hello");
        assert_eq!(rt.state.draft.draft().body.to_markdown().trim(), "Hello");
    }
}
