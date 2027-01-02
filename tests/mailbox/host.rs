//! An application with a mailbox, as a host would write it.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::form::Attachment;
use rune_kit_extended::model::mailbox::{
    MailAddress, MailBody, MailColleague, MailLabel, MailLabelTone, MailLetter, MailSummary,
};
use rune_kit_extended::model::time::{Instant, Zone};
use rune_kit_extended::rune::{Cx, El, Env, Image, Runtime, col};
use rune_kit_extended::rune_kit::{Kit, glyphs};
use rune_kit_extended::view::mailbox::{
    MailAction, MailEvent, MailLayout, MailSwipe, MailboxState, MailboxView,
};
use rune_kit_extended::view::tokens::Design;

use crate::window::settle;

pub struct App {
    pub kit: Kit,
    pub mail: MailboxState,
    pub layout: MailLayout,
    pub size: (f32, f32),
    pub events: Vec<MailEvent>,
    /// The pictures that the view asked for.
    pub asked: std::rc::Rc<std::cell::RefCell<Vec<String>>>,
    /// Whether the host answers what the user opens.
    pub answers: bool,
}

pub fn at(text: &str) -> Instant {
    Instant::parse(text).unwrap()
}

pub fn mira() -> MailAddress {
    MailAddress::new("mira.vale@bakery.example").named("Mira Vale")
}

pub fn tom() -> MailAddress {
    MailAddress::new("tom@mill.example").named("Tom Reed")
}

/// Six messages of two days and one older, with a thread of three.
pub fn mails() -> Vec<MailSummary> {
    let bread = |id: &str, who, subject: &str, time: &str| {
        MailSummary::new(id, who, subject, at(time)).thread("bread")
    };
    vec![
        bread("3", mira(), "Re: Rye bread for the weekend", "2027-01-02T09:30:00Z")
            .unread(true)
            .preview("Twelve loaves are fine. Please send the order before noon, so that the mill can deliver.")
            .label(MailLabel::new("Orders").tone(MailLabelTone::Info)),
        bread("2", tom(), "Re: Rye bread for the weekend", "2027-01-02T08:10:00Z")
            .preview("We can mill on Friday."),
        bread("1", mira(), "Rye bread for the weekend", "2027-01-01T17:00:00Z")
            .attachments(true)
            .preview("How many loaves do we need?"),
        MailSummary::new("4", MailAddress::new("billing@power.example").named("City Power"), "Your bill for December", at("2027-01-02T07:00:00Z"))
            .flagged(true)
            .attachments(true)
            .preview("The amount is due on 15 January.")
            .label(MailLabel::new("Invoices").tone(MailLabelTone::Warning))
            .label(MailLabel::new("2027"))
            .label(MailLabel::new("Energy")),
        MailSummary::new("5", MailAddress::new("news@fair.example").named("Trade Fair"), "Ovens, flour and new ideas", at("2027-01-01T12:00:00Z"))
            .unread(true)
            .preview("\u{200c}\u{200c}\u{200c} See what is new \u{34f} this year."),
        MailSummary::new("6", MailAddress::new("ines@bakery.example"), "", at("2026-12-20T12:00:00Z")),
    ]
}

pub fn letter(mail: &Id) -> MailLetter {
    let text = "Hello,\n\nthe **new oven** arrives on Monday.\n\n\
        ![The oven](https://pictures.fair.example/oven.png?reader=42)\n\n\
        ![Our sign](cid:logo)\n\n\
        - 12 loaves of rye bread\n- 4 trays of rolls\n\n\
        See the [plan](https://fair.example/plan).\n\n> Can we bake on Friday?\n";
    let from = if mail.as_str() == "3" { mira() } else { tom() };
    let many = (0..30)
        .map(|n| MailAddress::new(format!("guest{n}@bakery.example")).named(format!("Guest {n}")));
    MailLetter::new(
        mail.as_str(),
        from,
        "Re: Rye bread for the weekend",
        at("2027-01-02T09:30:00Z"),
        MailBody::Markdown(text.into()),
    )
    .to([tom(), MailAddress::new("ines@bakery.example")])
    .cc(many)
    .attachments([
        Attachment::new("a", "order.pdf").detail("240 KB"),
        Attachment::new("b", "oven-plan.png").detail("1.2 MB"),
    ])
}

pub fn app() -> App {
    let mut mail = MailboxState::new("m", Zone::utc());
    mail.set(mails()).unwrap();
    mail.set_now(at("2027-01-02T10:00:00Z"));
    mail.set_colleagues(&Id::new("4"), vec![MailColleague::answering("Ines Falk")]);
    App {
        kit: Design::look(Kit::neutral(false)),
        mail,
        layout: MailLayout::Beside,
        size: (1100.0, 720.0),
        events: Vec::new(),
        asked: std::rc::Rc::default(),
        answers: true,
    }
}

pub fn actions() -> Vec<MailAction> {
    vec![
        MailAction::new("reply", "Reply").single(),
        MailAction::new("done", "Done")
            .icon(&glyphs::CHECK)
            .keys("e")
            .swipe(MailSwipe::Start),
        MailAction::new("snooze", "Snooze")
            .icon(&glyphs::CLOCK)
            .swipe(MailSwipe::End),
        MailAction::new("archive", "Archive").icon(&glyphs::FOLDER),
        MailAction::new("delete", "Delete").danger(),
    ]
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let asked = std::rc::Rc::clone(&app.asked);
    let mut layer = Vec::new();
    let view = MailboxView::new(|a: &App| &a.mail, |a: &mut App| &mut a.mail)
        .actions(actions())
        .layout(app.layout)
        .images(move |place| {
            asked.borrow_mut().push(place.to_owned());
            None::<Image>
        })
        .on_event(|a: &mut App, event, _| {
            match &event {
                MailEvent::Opened(id) if a.answers => {
                    a.mail.show(letter(id));
                    change(a, std::slice::from_ref(id), |mail| mail.unread = false);
                }
                MailEvent::Flagged { mails, on } => change(a, mails, |mail| mail.flagged = *on),
                MailEvent::Read { mails, on } => change(a, mails, |mail| mail.unread = !*on),
                MailEvent::Action { action, mails } if action.as_str() != "reply" => {
                    a.mail.remove(mails);
                }
                _ => {}
            }
            a.events.push(event);
        })
        .build(app, &app.kit, &mut layer);
    col()
        .size(app.size.0, app.size.1)
        .padding(if app.layout == MailLayout::Single {
            8.0
        } else {
            16.0
        })
        .fill(app.kit.c.page)
        .child(view)
        .children(layer)
}

fn change(app: &mut App, mails: &[Id], f: impl Fn(&mut MailSummary)) {
    let changed: Vec<_> = mails
        .iter()
        .filter_map(|id| app.mail.list().get(id).cloned())
        .map(|mut mail| {
            f(&mut mail);
            mail
        })
        .collect();
    app.mail.put(changed);
}

pub fn run(app: App) -> Runtime<App> {
    let (size, dark) = (app.size, app.kit.dark);
    let mut rt = Runtime::new(app, view, size, Env::new(dark, 2.0));
    settle(&mut rt);
    rt
}

pub fn ids(all: &[&str]) -> Vec<Id> {
    all.iter().map(|id| Id::new(*id)).collect()
}
