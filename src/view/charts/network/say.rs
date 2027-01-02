//! What both charts say about values.

use crate::model::chart::Amount;
use crate::view::charts::texts::Texts;
use crate::view::messages::{Messages, fill};
use crate::view::render::Numbers;

/// The text of a given value: in full, or what it is (`HRC-050`).
pub(super) fn amount_text(amount: Amount, messages: &Texts<Messages>) -> String {
    match amount {
        Amount::Value(v) => messages.numbers.number(v),
        Amount::Missing => messages.net_missing.clone(),
        Amount::Negative(v) => fill(
            &messages.net_negative,
            &[("value", &messages.numbers.number(v))],
        ),
        Amount::NotFinite => messages.net_not_finite.clone(),
    }
}

/// A share of a total in percent, to one decimal.
pub(super) fn share_text(value: f64, total: f64, messages: &Texts<Messages>) -> String {
    if total <= 0.0 {
        return String::new();
    }
    let percent = (value / total * 1000.0).round() / 10.0;
    fill(
        &messages.net_percent,
        &[("value", &messages.numbers.number(percent))],
    )
}

/// One sentence for each count that is not zero.
pub(super) fn counted(counts: &[(&String, usize)], numbers: &Numbers) -> String {
    let said = counts.iter().filter(|c| c.1 > 0);
    let said: Vec<String> = said
        .map(|(template, count)| fill(template, &[("count", &numbers.count(*count))]))
        .collect();
    said.join(" ")
}
