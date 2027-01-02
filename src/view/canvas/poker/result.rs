//! The parts of the panel once the cards are shown, and the rounds before.

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{El, col, el, row, text};
use rune_kit::ButtonVariant;

use super::draw::{Choice, Draw, Who};
use super::{Place, place_of};
use crate::model::base::Id;
use crate::model::canvas::{Poker, PokerCard, PokerRound, PokerSummary};
use crate::view::messages::{Written, fill};
use crate::view::tokens::{CanvasTokens, caption, measures};

/// The width of the card and of the count beside a bar, in points.
const BESIDE: [f32; 2] = [40.0, 24.0];
/// The height of a bar, in points.
const BAR: f32 = 12.0;
/// The most names in one line.
const NAMES: usize = 8;
/// The most rounds that are listed.
const ROUNDS: usize = 30;

impl<S: 'static> Draw<'_, S> {
    /// The shown cards, their middle, and what the group agrees on.
    pub(super) fn result(&self, round: &PokerRound) -> Vec<El> {
        let words = self.words;
        let space = measures(self.kit).space;
        let summary = round.summary();
        let people = self.everyone(round);
        let mut lines = vec![self.says(&summary)];
        if summary.ends.is_some() {
            lines.push(self.label(&words.talk));
        }
        lines.extend(self.bars(&summary, &people));
        let shown = |who: &&Who| !round.cards().any(|(id, _)| *id == who.id);
        let without: Vec<&str> = people
            .iter()
            .filter(shown)
            .map(|w| w.name.as_str())
            .collect();
        if !without.is_empty() {
            let names = self.names(&without);
            lines.push(self.label(&fill(&words.without, &[("names", &names)])));
        }
        let cards = col().w_full().gap(space.related).children(lines);
        let mut parts = vec![self.about(round.subject(), &words.subject), cards];
        parts.extend(self.agree(round, &summary));
        parts
    }

    /// The outcome in one line.
    fn says(&self, summary: &PokerSummary) -> El {
        let words = self.words;
        let line = match (&summary.middle, summary.median) {
            (None, _) => words.no_estimate.clone(),
            (Some(card), _) if summary.agreed => {
                fill(&words.agreed, &[("value", &self.called(card))])
            }
            (_, Some(median)) => {
                // Half of the sum of two cards has few places.
                let rounded = (median * 100.0).round() / 100.0;
                let median = Written::of(self.kit).number(&rounded.to_string());
                fill(&words.median, &[("value", &median)])
            }
            (Some(card), None) => fill(&words.middle, &[("value", &self.called(card))]),
        };
        self.heading(&line)
            .role("status")
            .key(self.link.poker("outcome"))
            .focusable(true)
    }

    fn names(&self, all: &[&str]) -> String {
        let more = all.len().saturating_sub(NAMES);
        let mut names = all[..all.len() - more].join(", ");
        if more > 0 {
            names.push(' ');
            names.push_str(&fill(&self.words.more, &[("count", &more.to_string())]));
        }
        names
    }

    /// Each card with how many chose it, and who.
    fn bars(&self, summary: &PokerSummary, people: &[Who]) -> Vec<El> {
        let (kit, layout) = (self.kit, measures(self.kit));
        let space = layout.space;
        // The accent of a theme can be red, which would look like an error.
        let [_, gray, _, _, _, _, _, blue, _] = kit.ext::<CanvasTokens>().ink;
        let most = summary.counts.iter().map(|(_, who)| who.len()).max();
        let most = small(most.unwrap_or(1));
        let room = self.width - BESIDE[0] - BESIDE[1] - 2.0 * space.related;
        let line = |(card, who): &(PokerCard, Vec<Id>)| {
            let name = |id: &Id| people.iter().find(|p| p.id == *id).map(|p| p.name.as_str());
            let who: Vec<&str> = who.iter().filter_map(name).collect();
            let names = self.names(&who);
            let end = summary.ends.as_ref().and_then(|[low, high]| {
                let end = [(low, &self.words.lowest), (high, &self.words.highest)];
                end.into_iter().find(|(other, _)| *other == card)
            });
            let below = match end {
                Some((_, end)) => format!("{names} · {end}"),
                None => names,
            };
            let count = who.len().to_string();
            let value = self.called(card);
            let parts = [
                ("card", value.as_str()),
                ("count", &count),
                ("names", &below),
            ];
            let label = fill(&self.words.counted, &parts);
            let bar = el()
                .size((room * small(who.len()) / most).max(layout.shape.line), BAR)
                .radius(layout.shape.small)
                .fill(if matches!(card, PokerCard::Value(_)) {
                    blue
                } else {
                    gray
                });
            let face = row()
                .w(BESIDE[0])
                .min_h(BESIDE[0])
                .items_center()
                .justify_center()
                .radius(layout.shape.control)
                .border(layout.shape.line, kit.c.border_base)
                .child(self.face(card, BESIDE[0] - space.control));
            let count = text(count)
                .readable(kit)
                .font(caption(kit))
                .color(kit.c.text_base);
            let bar = row()
                .items_center()
                .gap(space.related)
                .child(bar)
                .child(count);
            let below = text(below)
                .readable(kit)
                .font(caption(kit))
                .color(if end.is_some() {
                    kit.c.text_base
                } else {
                    kit.c.text_muted
                })
                .wrap()
                .w_full();
            row()
                .role("listitem")
                .label(label)
                .w_full()
                .items_center()
                .gap(space.related)
                .child(face)
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(space.hairline)
                        .child(bar)
                        .child(below),
                )
        };
        summary.counts.iter().map(line).collect()
    }

    /// The choice of the estimate, and what takes it.
    fn agree(&self, round: &PokerRound, summary: &PokerSummary) -> Vec<El> {
        let words = self.words;
        let space = measures(self.kit).space;
        let panel = &self.state.panels.poker;
        let picked = panel.pick.as_ref();
        let picked = picked
            .filter(|(id, _)| id == round.id())
            .map(|(_, card)| card);
        let card = picked.or(round.estimate()).or(summary.middle.as_ref());
        let id = round.id().clone();
        let cards = round.deck().estimates();
        let cards = self.cards(("estimate", &words.estimate), card, cards, {
            move |link, s, card, _| {
                (link.get_mut)(s).panels.poker.pick = Some((id.clone(), card));
            }
        });
        let choice = col()
            .w_full()
            .gap(space.control)
            .child(self.label(&words.estimate).a11y_hidden())
            .child(cards);
        let mut parts = vec![choice];
        let done = round.estimate().filter(|own| Some(*own) == card);
        if let Some(card) = card.filter(|_| done.is_none()) {
            let place = place_of(self.state, round.subject(), card);
            parts.extend(self.take(card, place));
        }
        if let Some(card) = done {
            let value = self.called(card);
            let line = self.body(&fill(&words.taken, &[("value", &value)]));
            parts.push(line.role("status").key(self.link.poker("taken")));
            if panel.lost {
                let color = self.kit.c.danger.fg;
                parts.push(self.label(&words.not_put).color(color).role("alert"));
            }
        }
        let (next, variant) = if done.is_some() {
            (&words.next, ButtonVariant::Contrast)
        } else {
            (&words.end, ButtonVariant::Neutral)
        };
        let again = self.button(
            "again",
            &words.again,
            ButtonVariant::Neutral,
            |link, s, tx| {
                link.play(s, tx, Poker::again);
                tx.focus(link.poker("hand"), true);
            },
        );
        let end = self.end(next, variant);
        let ends = if done.is_some() {
            [end, again]
        } else {
            [again, end]
        };
        parts.push(row().w_full().flex_wrap().gap(space.related).children(ends));
        parts
    }

    /// The field for the estimate, if it goes into a list, and the button that takes it.
    fn take(&self, card: &PokerCard, place: Place) -> Vec<El> {
        let words = self.words;
        let mut parts = Vec::new();
        let mut field = None;
        if let Place::Field(fields) = &place {
            // The one with the usual name is meant, not any number such as a price.
            let usual = fields.iter().find(|(_, name)| *name == words.estimate);
            let usual = usual.map(|(id, _)| id.clone());
            let chosen = self.state.panels.poker.field.clone().unwrap_or(usual);
            field = chosen.filter(|id| fields.iter().any(|(own, _)| own == id));
            parts.push(self.fields(fields, field.as_ref()));
        }
        let value = self.called(card);
        let name = if place == Place::Nowhere {
            &words.take
        } else {
            &words.put
        };
        let name = fill(name, &[("value", &value)]);
        let (card, texts) = (card.clone(), Rc::clone(words));
        parts.push(self.button(
            "take",
            &name,
            ButtonVariant::Contrast,
            move |link, s, tx| {
                let what = (card.clone(), &place, field.clone());
                link.settle(s, what, &texts, tx);
            },
        ));
        parts
    }

    fn fields(&self, fields: &[(Id, String)], chosen: Option<&Id>) -> El {
        let words = self.words;
        let line = |part: String, name: String| Choice {
            part,
            face: self.body(&name).truncate().grow(1.0).min_w(0.0),
            name,
        };
        let mut all: Vec<Choice> = fields
            .iter()
            .map(|(id, name)| line(id.key_part().to_string(), name.clone()))
            .collect();
        let new = fill(&words.new_field, &[("name", &words.estimate)]);
        all.push(line("new".into(), new));
        let at = chosen.and_then(|id| fields.iter().position(|(own, _)| own == id));
        let at = at.unwrap_or(fields.len());
        let ids: Vec<Id> = fields.iter().map(|(id, _)| id.clone()).collect();
        let choices = self.choices(("fields", &words.field), Some(at), None, all, {
            move |link, s, at, _| {
                (link.get_mut)(s).panels.poker.field = Some(ids.get(at).cloned());
            }
        });
        col()
            .w_full()
            .gap(measures(self.kit).space.control)
            .child(self.label(&words.field).a11y_hidden())
            .child(choices)
    }

    /// The rounds that are over, the last one first.
    pub(super) fn past(&self) -> Option<El> {
        let words = self.words;
        let past = self.state.poker.past();
        if past.is_empty() {
            return None;
        }
        let open = self.state.panels.poker.past;
        let name = fill(&words.past, &[("count", &past.len().to_string())]);
        let head = self
            .button("past", &name, ButtonVariant::Neutral, |link, s, _| {
                let panel = &mut (link.get_mut)(s).panels.poker;
                panel.past = !panel.past;
            })
            .expanded(open);
        let space = measures(self.kit).space;
        let rounds = past
            .iter()
            .rev()
            .take(ROUNDS)
            .filter(|_| open)
            .map(|round| {
                let title = match round.subject().title.as_str() {
                    "" => &words.untitled,
                    title => title,
                };
                let estimate = round.estimate().map(|card| self.called(card));
                let estimate = estimate.unwrap_or_else(|| words.no_agreement.clone());
                row()
                    .role("listitem")
                    .w_full()
                    .gap(space.related)
                    .child(self.body(title).truncate().grow(1.0).min_w(0.0))
                    .child(self.body(&estimate))
            });
        let list = open.then(|| {
            col()
                .w_full()
                .role("list")
                .label(name.clone())
                .gap(space.related)
                .children(rounds)
        });
        Some(
            col()
                .key(self.link.poker("rounds"))
                .w_full()
                .gap(space.related)
                .child(row().child(head))
                .children(list),
        )
    }
}

/// A count of people, of whom there are few enough for this.
fn small(count: usize) -> f32 {
    f32::from(u16::try_from(count).unwrap_or(u16::MAX))
}
