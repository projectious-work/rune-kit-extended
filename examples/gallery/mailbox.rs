//! The page `mailbox`: the messages of a made-up bakery (`mailbox@v1`). The gallery is the host: it
//! keeps the messages in memory, answers at once, and sends nothing to anybody.

use rune::image::Image;
use rune::{El, Tx};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::form::Attachment;
use rune_kit_extended::model::mailbox::{
    MailAddress, MailBody, MailColleague, MailLabel, MailLabelTone, MailLetter, MailSummary,
};
use rune_kit_extended::model::time::{Instant, Zone};
use rune_kit_extended::rune_kit::{Kit, SegmentedControl, glyphs};
use rune_kit_extended::view::document::LinkTarget;
use rune_kit_extended::view::mailbox::{
    MailAction, MailComposer, MailDraftEvent, MailDraftState, MailEvent, MailField, MailLayout,
    MailSwipe, MailboxState, MailboxView,
};

use super::editors::plan;
use super::patterns::button;
use super::{Gallery, layout, phone};

/// The time on the page: 2 January 2027, 10:00.
const NOW: i64 = 1_798_884_000_000;
const MINUTE: i64 = 60_000;
/// How many messages are older than those that are written out.
const OLDER: i64 = 2_000;
/// The width of the choice of the layout, in points.
const LAYOUT_WIDE: f32 = 220.0;

const PEOPLE: [(&str, &str); 6] = [
    ("Mira Vale", "mira.vale@bakery.example"),
    ("Tom Reed", "tom@mill.example"),
    ("Ines Falk", "ines@bakery.example"),
    ("City Power", "billing@power.example"),
    ("Trade Fair", "news@fair.example"),
    ("Theo Brandt", "theo@cafe.example"),
];

const SUBJECTS: [(&str, &str); 5] = [
    (
        "Order for tomorrow",
        "Two trays of rolls and four loaves, please.",
    ),
    (
        "Delivery note",
        "The flour comes on Thursday between 7 and 9.",
    ),
    (
        "A table for six",
        "We would like to sit outside if the weather allows it.",
    ),
    ("Shifts next week", "I can take the early shift on Tuesday."),
    (
        "Thank you",
        "The cake was wonderful, and everybody asked for more.",
    ),
];

fn person(at: usize) -> MailAddress {
    let (name, address) = PEOPLE[at % PEOPLE.len()];
    MailAddress::new(address).named(name)
}

fn before(minutes: i64) -> Instant {
    // The moment stands well within the range of time.
    Instant::from_millis(NOW - minutes * MINUTE).unwrap_or_else(|| unreachable!())
}

fn mails() -> Vec<MailSummary> {
    let bread = |id: &str, who, minutes| {
        let subject = "Re: Rye bread for the weekend";
        MailSummary::new(id, person(who), subject, before(minutes)).thread("bread")
    };
    let mut all = vec![
        bread("bread-3", 0, 30)
            .unread(true)
            .preview("Twelve loaves are fine. Please send the order before noon.")
            .label(MailLabel::new("Orders").tone(MailLabelTone::Info)),
        bread("bread-2", 1, 95).preview("We can mill on Friday, if you need it."),
        bread("bread-1", 0, 1_020)
            .attachments(true)
            .preview("How many loaves do we need for the market?"),
        MailSummary::new("oven", person(4), "The new oven", before(70))
            .unread(true)
            .attachments(true)
            .preview("It arrives on Monday. The plan of the room is in this message."),
        MailSummary::new("bill", person(3), "Your bill for December", before(180))
            .flagged(true)
            .attachments(true)
            .preview("The amount is due on 15 January.")
            .label(MailLabel::new("Invoices").tone(MailLabelTone::Warning)),
        MailSummary::new(
            "trap",
            MailAddress::new("prize@win.example").named("mira.vale@bakery.example"),
            "Urgent: please pay today",
            before(240),
        )
        .preview("Can you pay this at once? I am in a meeting.")
        .label(MailLabel::new("Suspicious").tone(MailLabelTone::Danger)),
    ];
    all.extend((0..OLDER).map(|n| {
        let at = usize::try_from(n).unwrap_or_default();
        let (subject, preview) = SUBJECTS[at % SUBJECTS.len()];
        MailSummary::new(
            format!("older-{n}"),
            person(at * 7 / 3),
            subject,
            before(1_500 + n * 173),
        )
        .preview(preview)
        .unread(at < 4)
        .attachments(at.is_multiple_of(9))
    }));
    all
}

/// The text of a message, as the host of a real mailbox would have made it from what came in.
fn body(mail: &Id) -> MailBody {
    match mail.as_str() {
        "oven" => MailBody::Markdown(
            "Hello,\n\nthe **new oven** arrives on *Monday*. This is where it stands:\n\n\
             ![The plan of the room](cid:plan)\n\n\
             | Oven | Width | Power |\n|---|---|---|\n| Old | 1.2 m | 9 kW |\n| New | 1.6 m | 12 kW |\n\n\
             Please clear the wall on the left. All dates are on our \
             [page](https://fair.example/ovens).\n\n\
             ![Our newest ovens](https://fair.example/ovens.png?reader=4711)\n"
                .into(),
        ),
        "trap" => MailBody::Plain(
            "Can you pay this at once? I am in a meeting.\n\nhttps://win.example/pay\n".into(),
        ),
        "bread-3" => MailBody::Plain(
            "Twelve loaves are fine. Please send the order before noon.\n\nMira\n\n\
             > We can mill on Friday, if you need it.\n> Tom\n"
                .into(),
        ),
        _ => MailBody::Plain(
            "Hello,\n\nthis text is made up, like everything on this page.\n\nBest regards\n"
                .into(),
        ),
    }
}

fn actions() -> Vec<MailAction> {
    vec![
        MailAction::new("reply", "Reply").single(),
        MailAction::new("done", "Done")
            .icon(&glyphs::CHECK)
            .keys("e")
            .swipe(MailSwipe::Start),
        MailAction::new("snooze", "Snooze")
            .icon(&glyphs::CLOCK)
            .swipe(MailSwipe::End),
        MailAction::new("assign", "Assign to Ines"),
        MailAction::new("archive", "Archive").icon(&glyphs::FOLDER),
    ]
}

/// The state of the page.
pub struct Post {
    mail: MailboxState,
    draft: MailDraftState,
    writing: bool,
    below: bool,
    files: usize,
    said: String,
    picture: Image,
}

impl Post {
    pub fn new() -> Post {
        let mut mail = MailboxState::new("mailbox", Zone::utc());
        // The list is far below its limit.
        let _ = mail.set(mails());
        mail.set_now(before(0));
        mail.set_colleagues(
            &Id::new("bill"),
            vec![MailColleague::answering("Ines Falk")],
        );
        mail.set_colleagues(
            &Id::new("oven"),
            vec![MailColleague::reading("Theo Brandt")],
        );
        Post {
            mail,
            draft: MailDraftState::new("mail-draft", Zone::utc()),
            writing: false,
            below: false,
            files: 0,
            said: "A made-up mailbox: nothing is fetched or sent.".into(),
            picture: plan(),
        }
    }

    /// Shows a message that was opened, and counts it as read.
    fn letter(&mut self, mail: &Id) {
        let Some(line) = self.mail.list().get(mail).cloned() else {
            return;
        };
        let to = [person(2), MailAddress::new("orders@bakery.example")];
        let mut letter =
            MailLetter::new(mail.as_str(), line.who, line.subject, line.at, body(mail)).to(to);
        if mail.as_str() == "oven" {
            letter = letter.cc((0..12).map(|n| {
                MailAddress::new(format!("guest{n}@cafe.example")).named(format!("Guest {n}"))
            }));
        }
        if line.attachments {
            letter = letter.attachments([Attachment::new("plan", "plan.pdf").detail("240 KB")]);
        }
        self.mail.show(letter);
        self.change(std::slice::from_ref(mail), |mail| mail.unread = false);
    }

    fn change(&mut self, mails: &[Id], f: impl Fn(&mut MailSummary)) {
        let list = self.mail.list();
        let changed = mails.iter().filter_map(|id| list.get(id).cloned());
        let changed = changed.map(|mut mail| {
            f(&mut mail);
            mail
        });
        let changed: Vec<_> = changed.collect();
        self.mail.put(changed);
    }

    fn write(&mut self) {
        self.draft = MailDraftState::new("mail-draft", Zone::utc());
        self.writing = true;
    }

    fn reply(&mut self, mail: &Id) {
        let Some(line) = self.mail.list().get(mail).cloned() else {
            return;
        };
        self.write();
        self.draft.set_recipients(MailField::To, vec![line.who]);
        let subject = line.subject.trim_start_matches("Re: ");
        self.draft.set_subject(format!("Re: {subject}"));
        // A short text is within every limit.
        let _ = self.draft.set_quote(Some(body(mail)));
    }

    fn act(&mut self, action: &str, mails: &[Id]) {
        let count = match mails.len() {
            1 => "1 message".into(),
            many => format!("{many} messages"),
        };
        match (action, mails) {
            ("reply", [mail]) => self.reply(mail),
            ("assign", _) => {
                self.change(mails, |mail| {
                    let ines = MailLabel::new("Ines").tone(MailLabelTone::Success);
                    if !mail.labels.contains(&ines) {
                        mail.labels.push(ines);
                    }
                });
                self.said = format!("{count} assigned to Ines Falk.");
            }
            _ => {
                let said = match action {
                    "done" => "marked as done",
                    "snooze" => "put off until tomorrow",
                    _ => "moved to the archive",
                };
                self.mail.remove(mails);
                self.said = format!("{count} {said}.");
            }
        }
    }

    fn link(&mut self, target: &LinkTarget) {
        self.said = match target {
            LinkTarget::Address(address) => {
                format!("The host would ask before it opens {address}")
            }
            LinkTarget::Relative(place) | LinkTarget::Anchor(place) => {
                format!("The host would look for {place}")
            }
            _ => "The host would ask before it opens this link".into(),
        };
    }

    fn event(&mut self, event: MailEvent) {
        match event {
            MailEvent::Opened(mail) => {
                self.writing = false;
                self.letter(&mail);
            }
            MailEvent::Action { action, mails } => self.act(action.as_str(), &mails),
            MailEvent::Flagged { mails, on } => self.change(&mails, |mail| mail.flagged = on),
            MailEvent::Read { mails, on } => self.change(&mails, |mail| mail.unread = !on),
            MailEvent::PicturesAllowed { .. } => {
                self.said = "A real host would load the pictures now.".into();
            }
            MailEvent::Link { target, .. } => self.link(&target),
            MailEvent::FileOpened { file, .. } | MailEvent::FileSaved { file, .. } => {
                self.said = format!("The host would fetch the file \u{201c}{file}\u{201d}.");
            }
            _ => {}
        }
    }

    fn wrote(&mut self, event: MailDraftEvent) {
        match event {
            MailDraftEvent::Changed(version) | MailDraftEvent::Save(version) => {
                // An answer that comes at once is never late.
                let _ = self.draft.saved(version, Some(before(0)));
            }
            MailDraftEvent::SuggestionsWanted { request, query } => {
                let query = query.to_lowercase();
                let fits = |who: &MailAddress| who.to_string().to_lowercase().contains(&query);
                let fitting = (0..PEOPLE.len()).map(person).filter(fits).collect();
                // An answer that comes at once is never late.
                let _ = self.draft.suggest(request, fitting);
            }
            MailDraftEvent::Attach => {
                self.files += 1;
                let name = format!("notes-{}.txt", self.files);
                let file = Attachment::new(name.clone(), name).detail("made up");
                self.draft.attach(file);
            }
            MailDraftEvent::FileRemoved(file) => self.draft.detach(&file),
            MailDraftEvent::Send(draft) => {
                let all = draft.to.len() + draft.cc.len() + draft.bcc.len();
                self.writing = false;
                self.said = format!("The host would send the message now. Recipients: {all}.");
            }
            MailDraftEvent::Discard => {
                self.writing = false;
                self.said = "The draft is thrown away.".into();
            }
            MailDraftEvent::Link(target) => self.link(&target),
            _ => {}
        }
    }
}

/// The body of the page; menus and suggestions go to `layer`.
pub(super) fn page(state: &Gallery, k: &Kit, layer: &mut Vec<El>) -> El {
    let post = &state.post;
    let small = phone::compact(k).on || state.room.get() < super::space::NARROW;
    let write = button(k, "mailbox-write", "Write a message", |s| s.post.write());
    let choice = (!small).then(|| {
        let choice = SegmentedControl::new(&["Beside", "Below"], Some(usize::from(post.below)))
            .label("Open message")
            .key("mailbox-layout");
        layout::choice(k, choice, LAYOUT_WIDE)
            .segment_key(0, "mailbox-layout/0")
            .segment_key(1, "mailbox-layout/1")
            .on_pick(|g: &mut Gallery, at, _| g.post.below = at == 1)
            .build(k)
    });
    let controls = layout::controls(k, [write].into_iter().chain(choice));
    let composer = post.writing.then(|| {
        MailComposer::new(
            |s: &Gallery| &s.post.draft,
            |s: &mut Gallery| &mut s.post.draft,
            |s: &Gallery| s.post.draft.text(),
            |s: &mut Gallery| s.post.draft.text_mut(),
        )
        .attaches(true)
        .on_event(|s, event, _: &mut Tx| s.post.wrote(event))
        .build(state, k, layer)
    });
    let picture = post.picture.clone();
    let main = MailboxView::new(
        |s: &Gallery| &s.post.mail,
        |s: &mut Gallery| &mut s.post.mail,
    )
    .actions(actions())
    .layout(match (small, post.below) {
        (true, _) => MailLayout::Single,
        (_, true) => MailLayout::Below,
        _ => MailLayout::Beside,
    })
    .images(move |place| (place == "cid:plan").then(|| picture.clone()))
    .pane(composer)
    .on_event(|s, event, _| s.post.event(event))
    .build(state, k, layer);
    let said = layout::status(k, "mailbox-said", &post.said);
    layout::told(k, Some(controls), said, main, None)
}
