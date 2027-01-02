//! The trial run: the choice of an example, and what the host says the rule would do (`rule-editor`,
//! RUL-050 to RUL-052).

use std::rc::Rc;

use rune::{Color, El, Icon, Tx, col, icon, row, text};
use rune_kit::{Button, ButtonVariant, Select, SelectAppearance, SelectOption, glyphs};

use super::link::Link;
use super::{Draw, RuleEvent, Trying, card, line};
use crate::model::base::{Loadable, effort};
use crate::model::rule::{RuleBranch, RuleStep, StepOutcome, TestOutcome, Trial};
use crate::view::messages::fill;
use crate::view::patterns::conditions::{Marks, mistake};
use crate::view::patterns::joined::width;
use crate::view::tokens::{Readable, caption, measures};

impl Draw<'_> {
    /// A result with a sign, so that the color is not the only difference.
    fn mark(&self, key: String, sign: &'static Icon, color: Color, words: String) -> El {
        let layout = measures(self.kit);
        let style = caption(self.kit);
        let words = text(words)
            .readable(self.kit)
            .font(style)
            .color(self.kit.c.text_base)
            .wrap()
            .grow(1.0)
            .min_w(0.0);
        row()
            .key(key)
            .w_full()
            .items_start()
            .gap(layout.space.control)
            .child(icon(sign, style.line_height.max(layout.icon.small)).color(color))
            .child(words)
    }

    fn outcome(&self, key: String, outcome: &TestOutcome) -> El {
        let words = &self.words;
        let was = outcome.was.clone().map(|was| self.room.text(was));
        let (sign, color, alone, with) = if outcome.held {
            (
                &glyphs::CHECK,
                self.kit.c.success.icon,
                &words.held,
                &words.held_with,
            )
        } else {
            (
                &glyphs::CLOSE,
                self.kit.c.icon_muted,
                &words.failed,
                &words.failed_with,
            )
        };
        let says = was.map_or_else(|| alone.clone(), |was| fill(with, &[("value", &was)]));
        self.mark(key, sign, color, says)
    }

    /// What the trial says about the tests of a branch.
    pub(super) fn test_marks(&self, key: &str, number: u32, branch: &RuleBranch) -> Marks {
        let Some(trial) = self.trial else {
            return Marks::new();
        };
        let tests = branch.conditions.root().tests();
        let marks = tests.into_iter().filter_map(|test| {
            let outcome = trial.test_outcome(number, test.number)?;
            let key = format!("{key}/{}/tried", test.number);
            Some((test.number, self.outcome(key, outcome)))
        });
        marks.collect()
    }

    /// Whether the conditions of a branch held.
    pub(super) fn branch_mark(&self, key: String, number: u32) -> Option<El> {
        let held = self.trial?.branch_held(number)?;
        // Without a condition there is nothing to say.
        if self.rule.branch(number)?.conditions.is_empty() {
            return None;
        }
        let (words, colors) = (&self.words, &self.kit.c);
        Some(if held {
            let says = words.branch_held.clone();
            self.mark(key, &glyphs::CHECK, colors.success.icon, says)
        } else {
            let says = words.branch_failed.clone();
            self.mark(key, &glyphs::CLOSE, colors.icon_muted, says)
        })
    }

    /// What a step would do.
    pub(super) fn step_mark(&self, key: String, step: &RuleStep) -> Option<El> {
        let trial = self.trial?;
        let (words, colors) = (&self.words, &self.kit.c);
        Some(match trial.step_outcome(step.number) {
            Some(StepOutcome::Would(deed)) => {
                let deed = self.room.text(deed.clone());
                let says = fill(&words.would, &[("deed", &deed)]);
                self.mark(key, &glyphs::CHECK, colors.success.icon, says)
            }
            Some(StepOutcome::Fails(reason)) => {
                let reason = self.room.text(reason.clone());
                let says = fill(&words.cannot, &[("reason", &reason)]);
                self.mark(key, &glyphs::WARNING, colors.danger.icon, says)
            }
            // A branch that was reached says so at its conditions.
            None if trial.branch_held(step.number).is_some() => return None,
            None => {
                let says = words.not_reached.clone();
                self.mark(key, &glyphs::DASH, colors.icon_muted, says)
            }
        })
    }
}

impl<S: 'static> Link<S> {
    pub(super) fn trying(&self, draw: &mut Draw<'_>, trying: &Trying) -> El {
        let (kit, layout) = (draw.kit, measures(draw.kit));
        let key = self.part("trial/example");
        let chosen = draw.state.example();
        let examples = trying.examples.iter();
        let options = examples
            .map(|example| SelectOption::new(example.id.key_part(), effort::name(&example.label)))
            .collect::<Vec<_>>();
        let ids: Rc<[_]> = trying.examples.iter().map(|e| e.id.clone()).collect();
        let (link, state, own) = (self.clone(), Rc::clone(&self.state_mut), key.clone());
        let select = Select::options(key.clone(), options)
            .label(draw.words.example.clone())
            .placeholder(draw.words.choose_example.clone())
            .appearance(SelectAppearance::Field)
            .fill()
            .press_on_return(true)
            .current(chosen.map(|id| id.key_part()).as_deref())
            .disabled(self.emit.is_none() || trying.examples.is_empty())
            .open_state(&draw.state.drafts.list(&key), move |s: &mut S| {
                state(s).drafts.list_mut(&own)
            })
            .on_choose(move |s: &mut S, chosen: &str, tx: &mut Tx| {
                if let Some(id) = ids.iter().find(|id| id.key_part() == chosen) {
                    (link.state_mut)(s).example = Some(id.clone());
                    link.try_it(s, tx);
                }
            })
            .build(kit, draw.layer)
            .min_h(layout.target);
        let known = chosen.is_some_and(|id| trying.examples.iter().any(|e| e.id == *id));
        let link = self.clone();
        let press = self
            .press(move |s, tx| link.try_it(s, tx))
            .filter(|_| known);
        let button = Button::new(draw.words.try_it.clone())
            .variant(ButtonVariant::Outline)
            .press_on_return(true)
            .disabled(press.is_none());
        let button = match press {
            Some(press) => button.on_press(press),
            None => button,
        };
        let controls = line(kit)
            .child(
                col()
                    .child(select)
                    .grow(1.0)
                    .flex_basis(width(kit))
                    .min_w(width(kit)),
            )
            .child(button.build(kit).key(self.part("trial/run")));
        let about = draw.note(self.part("trial/about"), draw.words.trial_about.clone());
        let inner = col()
            .w_full()
            .gap(layout.space.related)
            .child(about)
            .child(controls)
            .children(self.result(draw, trying.result.as_ref()));
        let heading = draw.heading(self.part("trial/heading"), &draw.words.trial, false);
        col()
            .key(self.part("trial"))
            .w_full()
            .gap(layout.space.related)
            .child(heading)
            .child(card(kit, 1, inner))
    }

    fn try_it(&self, s: &mut S, tx: &mut Tx) {
        let example = (self.state)(s).example.clone();
        if let (Some(example), Some(emit)) = (example, self.emit.clone()) {
            emit(s, RuleEvent::TrialRequested { example }, tx);
        }
    }

    /// What the run said as a whole. Screen readers hear it when it changes.
    fn result(&self, draw: &Draw<'_>, result: Option<&Loadable<Trial>>) -> Option<El> {
        let words = &draw.words;
        let key = self.part("trial/result");
        let says = match result? {
            Loadable::Empty => return None,
            Loadable::Loading => words.trying.clone(),
            Loadable::Failed(reason) => {
                let reason = draw.room.text(reason.clone());
                return Some(mistake(draw.kit, key, reason));
            }
            Loadable::Ready(_) => match draw.trial {
                None => words.trial_old.clone(),
                Some(trial) => {
                    let (would, fails) = trial.counts();
                    let mut says = match would {
                        0 => words.trial_none.clone(),
                        1 => words.trial_one.clone(),
                        _ => fill(&words.trial_many, &[("count", &would.to_string())]),
                    };
                    if fails > 0 {
                        let fails = fails.to_string();
                        says = format!("{says} {}", fill(&words.trial_fails, &[("count", &fails)]));
                    }
                    if let Some(note) = trial.note() {
                        says = format!("{} {says}", draw.room.text(note.to_owned()));
                    }
                    says
                }
            },
        };
        Some(mistake(draw.kit, key, says).color(draw.kit.c.text_base))
    }
}
