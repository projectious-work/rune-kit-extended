//! The report of the records as lines of text (`DLV-044`).

use rune::{El, col, text};
use rune_kit::Kit;

use crate::model::base::Id;
use crate::model::chart::{Audit, Fault};
use crate::view::charts::texts::Texts;
use crate::view::messages::{Messages, fill};
use crate::view::tokens::{caption, measures};

/// The most identities that one line names.
const NAMED: usize = 10;

fn named<'a>(ids: impl ExactSizeIterator<Item = &'a Id>, messages: &Texts<Messages>) -> String {
    let count = ids.len();
    let shown: Vec<&str> = ids.take(NAMED).map(Id::as_str).collect();
    let shown = shown.join(", ");
    match count.saturating_sub(NAMED) {
        0 => shown,
        more => fill(
            &messages.stat_more,
            &[("shown", &shown), ("count", &messages.numbers.count(more))],
        ),
    }
}

fn lines(audit: &Audit, messages: &Texts<Messages>) -> Vec<String> {
    let count = |template: &str, n: usize| fill(template, &[("count", &messages.numbers.count(n))]);
    let mut out = vec![count(&messages.delivery_counted, audit.counted)];
    if audit.later > 0 {
        out.push(count(&messages.delivery_later, audit.later));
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
            let items = named(ids.into_iter(), messages);
            out.push(fill(
                &messages.delivery_left_out,
                &[("reason", reason), ("items", &items)],
            ));
        }
    }
    for (template, ids) in [
        (&messages.delivery_reopened, &audit.reopened),
        (&messages.delivery_without_start, &audit.without_start),
        (&messages.delivery_without_points, &audit.without_points),
    ] {
        if !ids.is_empty() {
            let items = named(ids.iter(), messages);
            out.push(fill(template, &[("items", &items)]));
        }
    }
    out
}

/// What the charts counted and what they left out, to show beside them. Its parts have keys
/// under `key`.
pub fn delivery_notes(key: impl Into<String>, audit: &Audit, kit: &Kit) -> El {
    let key = key.into();
    let messages = Texts::<Messages>::of(kit);
    let entries = (0..)
        .zip(lines(audit, &messages))
        .map(|(i, line): (usize, _)| {
            text(line.clone())
                .key(format!("{key}/{i}"))
                .role("list-item")
                .label(line)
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
