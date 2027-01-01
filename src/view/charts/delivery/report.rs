//! The report of the records as lines of text (`DLV-044`).

use rune::{El, col};
use rune_kit::Kit;

use crate::model::base::Id;
use crate::model::base::effort::{Room, brief, name};
use crate::model::chart::{Audit, Fault};
use crate::view::charts::texts::Texts;
use crate::view::messages::{Messages, fill};
use crate::view::tokens::{caption, measures, shortened};

/// The most identities that one line names.
const NAMED: usize = 10;

/// A line of the report: all of it, and what is drawn in its place where names in it are too long.
struct Line {
    words: String,
    shown: Option<String>,
}

impl Line {
    fn of(words: String) -> Line {
        Line { words, shown: None }
    }

    /// The line that `write` gives for the names of these records.
    fn naming<'a>(
        ids: impl ExactSizeIterator<Item = &'a Id>,
        messages: &Texts<Messages>,
        write: impl Fn(&str) -> String,
    ) -> Line {
        let more = ids.len().saturating_sub(NAMED);
        let ids: Vec<&str> = ids.take(NAMED).map(Id::as_str).collect();
        let line = |names: &str| match more {
            0 => write(names),
            more => write(&fill(
                &messages.stat_more,
                &[("shown", names), ("count", &messages.numbers.count(more))],
            )),
        };
        let words = line(&ids.join(", "));
        let short: Vec<_> = ids.iter().map(|id| name(id)).collect();
        let shown = line(&short.join(", "));
        Line {
            shown: (shown != words).then_some(shown),
            words,
        }
    }

    /// What is drawn. All lines of a report share the room.
    fn draw(self, room: &Room) -> (El, String) {
        let drawn = self.shown.as_ref().unwrap_or(&self.words);
        let shown = if room.takes(drawn) {
            self.shown
        } else {
            Some(brief(drawn.clone()))
        };
        let label = shown.as_ref().unwrap_or(&self.words).clone();
        (shortened(self.words, shown), label)
    }
}

fn lines(audit: &Audit, messages: &Texts<Messages>) -> Vec<Line> {
    let count = |template: &str, n: usize| fill(template, &[("count", &messages.numbers.count(n))]);
    let mut out = vec![Line::of(count(&messages.delivery_counted, audit.counted))];
    if audit.later > 0 {
        out.push(Line::of(count(&messages.delivery_later, audit.later)));
    }
    let reasons = [
        (
            Fault::StartedBeforeCreated,
            &messages.delivery_started_early,
        ),
        (
            Fault::FinishedBeforeCreated,
            &messages.delivery_finished_early,
        ),
        (Fault::FinishedBeforeStarted, &messages.delivery_wrong_order),
        (
            Fault::RemovedBeforeCreated,
            &messages.delivery_removed_early,
        ),
        (Fault::WorkedAfterRemoval, &messages.delivery_worked_after),
        (Fault::BadPoints, &messages.delivery_bad_points),
    ];
    for (fault, reason) in reasons {
        let ids: Vec<&Id> = audit
            .left_out
            .iter()
            .filter(|(_, f)| *f == fault)
            .map(|(id, _)| id)
            .collect();
        if !ids.is_empty() {
            out.push(Line::naming(ids.into_iter(), messages, |items| {
                let parts = [("reason", reason.as_str()), ("items", items)];
                fill(&messages.delivery_left_out, &parts)
            }));
        }
    }
    for (template, ids) in [
        (&messages.delivery_reopened, &audit.reopened),
        (&messages.delivery_without_start, &audit.without_start),
        (&messages.delivery_without_points, &audit.without_points),
    ] {
        if !ids.is_empty() {
            out.push(Line::naming(ids.iter(), messages, |items| {
                fill(template, &[("items", items)])
            }));
        }
    }
    out
}

/// What the charts counted and what they left out, to show beside them. Its parts have keys
/// under `key`.
pub fn delivery_notes(key: impl Into<String>, audit: &Audit, kit: &Kit) -> El {
    let key = key.into();
    let messages = Texts::<Messages>::of(kit);
    let room = Room::new();
    let entries = (0..)
        .zip(lines(audit, &messages))
        .map(|(i, line): (usize, _)| {
            let (words, label) = line.draw(&room);
            words
                .key(format!("{key}/{i}"))
                .role("list-item")
                .label(label)
                .font(caption(kit))
                .color(kit.c.text_muted)
                .selectable(true)
                .selection_color(kit.selection())
        });
    col()
        .selection_group(true)
        .key(key.clone())
        .role("list")
        .label(messages.delivery_report.clone())
        .self_stretch()
        .gap(measures(kit).space.hairline)
        .children(entries.collect::<Vec<_>>())
}
