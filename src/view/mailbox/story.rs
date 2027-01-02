//! The pictures of this module for the catalogue of stories. They take no input: a handler of a view
//! expects the state in the host, which a story has not.

use rune::{El, col};
use rune_kit::Kit;

use super::{MailComposer, MailDraftState, MailDraftStatus, MailField, MailboxState, MailboxView};
use crate::model::base::Id;
use crate::model::form::Attachment;
use crate::model::mailbox::{
    MailAddress, MailBody, MailColleague, MailLabel, MailLabelTone, MailLetter, MailSummary,
};
use crate::model::time::{Instant, Zone};
use crate::view::tokens::measures;

/// Room for a view that fills its place, in rows.
const HEIGHT: f32 = 16.0;

/// The time of a story: 2 January 2027, 10:00.
const NOW: i64 = 1_798_884_000_000;

fn before(minutes: i64) -> Instant {
    let moment = NOW - minutes * 60_000;
    // The moment stands well within the range of time.
    Instant::from_millis(moment).unwrap_or_else(|| unreachable!())
}

fn mira() -> MailAddress {
    MailAddress::new("mira.vale@bakery.example").named("Mira Vale")
}

fn mails() -> Vec<MailSummary> {
    vec![
        MailSummary::new("bread", mira(), "Rye bread for the weekend", before(30))
            .unread(true)
            .attachments(true)
            .preview("Twelve loaves are fine.")
            .label(MailLabel::new("Orders").tone(MailLabelTone::Info)),
        MailSummary::new(
            "bill",
            MailAddress::new("billing@power.example"),
            "Your bill for December",
            before(1_500),
        )
        .flagged(true)
        .preview("The amount is due on 15 January."),
    ]
}

/// A list of two messages with the first one open.
pub(in crate::view) fn story_mailbox(kit: &Kit) -> El {
    let mut state = MailboxState::new("story-mailbox", Zone::utc());
    // Two short messages are within every limit.
    let _ = state.set(mails());
    state.set_now(before(0));
    state.set_colleagues(&Id::new("bread"), vec![MailColleague::reading("Ines Falk")]);
    state.open(&Id::new("bread"));
    let body = MailBody::Markdown("Hello,\n\n**twelve** loaves are fine.".into());
    let letter = MailLetter::new(
        "bread",
        mira(),
        "Rye bread for the weekend",
        before(30),
        body,
    )
    .to([MailAddress::new("orders@bakery.example")])
    .attachments([Attachment::new("order", "order.pdf").detail("240 KB")]);
    state.show(letter);
    let view = MailboxView::new(|s: &MailboxState| s, |s: &mut MailboxState| s).still();
    framed(kit, view.build(&state, kit, &mut Vec::new()))
}

/// A message that the user writes, without the field for its text, which is a part of its own.
pub(in crate::view) fn story_mail_composer(kit: &Kit) -> El {
    let mut state = MailDraftState::new("story-mail", Zone::utc());
    state.set_recipients(MailField::To, vec![mira()]);
    state.set_subject("Re: Rye bread for the weekend");
    state.attach(Attachment::new("order", "order.pdf").detail("240 KB"));
    state.set_status(MailDraftStatus::Saved(Some(before(5))));
    let view = MailComposer::new(
        |s: &MailDraftState| s,
        |s: &mut MailDraftState| s,
        |s: &MailDraftState| s.text(),
        |s: &mut MailDraftState| s.text_mut(),
    )
    .still();
    framed(kit, view.build(&state, kit, &mut Vec::new()))
}

fn framed(kit: &Kit, view: El) -> El {
    col()
        .w_full()
        .h(measures(kit).size.row * HEIGHT)
        .child(view)
        .inert()
}
