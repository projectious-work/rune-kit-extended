//! `BulkBar`: actions on the selected rows, each with a look at what it will change (`bulk-actions`).

use crate::view::tokens::Readable;
use std::collections::BTreeSet;
use std::rc::Rc;

use rune::{El, Key, KeyEvent, Tx, col, row, text};
use rune_kit::{Button, ButtonVariant, Kit};

use super::link::Link;
use super::state::{DataGridEvent, DataGridState};
use super::words::Words;
use crate::model::base::Id;
use crate::model::base::effort::brief;
use crate::model::grid::{BulkPlan, CellValue, RowSource};
use crate::view::messages::{GridTexts, Messages, fill};
use crate::view::tokens::{caption, measures};

/// How many changes and removed rows the preview names.
const SHOWN: usize = 12;
/// How many reasons for leaving rows out the preview names.
const REASONS: usize = 5;

/// An action on several rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BulkAction {
    /// Its identity.
    pub id: Id,
    /// What it does, such as "Mark as paid".
    pub label: String,
    /// Whether it does harm that is hard to take back, such as deleting rows.
    pub danger: bool,
}

impl BulkAction {
    /// An action that does no harm.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> BulkAction {
        BulkAction {
            id: Id::new(id),
            label: label.into(),
            danger: false,
        }
    }

    /// The action shows that it does harm.
    #[must_use]
    pub fn danger(mut self) -> BulkAction {
        self.danger = true;
        self
    }
}

/// The preview that is open.
pub(super) struct Preview {
    pub(super) plan: BulkPlan,
    /// Whether the rows changed since.
    outdated: bool,
    /// What the preview names of the changes, read once when it was made.
    lines: Vec<Change>,
}

/// One line of the preview.
enum Change {
    Cell([String; 4]),
    Removed(String),
}

impl DataGridState {
    /// The plan whose preview is open.
    pub fn bulk_plan(&self) -> Option<&BulkPlan> {
        self.bulk.as_ref().map(|preview| &preview.plan)
    }

    /// Closes the preview, such as after the host carried the plan out in another way.
    pub fn close_bulk_plan(&mut self) {
        self.bulk = None;
    }

    fn preview(&mut self, source: &impl RowSource, plan: BulkPlan, missing: &str, way: &Words) {
        let removed = plan.removed.iter().take(SHOWN);
        let changes = plan.changes.iter().take(SHOWN - removed.len());
        let named = plan.changes.iter().take(changes.len()).map(|c| &c.row);
        let wanted: std::collections::BTreeSet<&Id> = named.chain(removed.clone()).collect();
        // One walk over the rows finds the few names.
        let rows = (0..source.len()).filter(|row| source.is_loaded(*row));
        let names: std::collections::BTreeMap<&Id, String> = rows
            .filter(|row| wanted.contains(source.id(*row)))
            .map(|row| {
                (
                    source.id(row),
                    self.row_name(source, row, |_, value| way.value(value)),
                )
            })
            .collect();
        let name = |id: &Id| names.get(id).filter(|n| !n.is_empty());
        let name = |id: &Id| name(id).map_or_else(|| id.to_string(), Clone::clone);
        let value = |value: &CellValue| match value {
            CellValue::Missing => missing.to_owned(),
            value => way.value(value),
        };
        let removed = removed.map(|id| Change::Removed(name(id)));
        let changes = changes.map(|c| {
            let title = self.title_of(&c.column).to_owned();
            Change::Cell([name(&c.row), title, value(&c.before), value(&c.after)])
        });
        let lines = removed.chain(changes).collect();
        self.bulk = Some(Preview {
            plan,
            outdated: false,
            lines,
        });
    }
}

type Plan<S> = Rc<dyn Fn(&S, &Id, &[Id]) -> BulkPlan>;
type Confirm<S> = Rc<dyn Fn(&mut S, BulkPlan, &mut Tx)>;

/// Shows how many rows are selected and what can be done with all of them. An action first shows what
/// it will change; only a second press carries it out.
#[must_use = "build gives the element"]
pub struct BulkBar<S, R> {
    link: Link<S, R>,
    actions: Vec<BulkAction>,
    plan: Plan<S>,
    confirm: Confirm<S>,
}

impl<S: 'static, R: RowSource + 'static> BulkBar<S, R> {
    /// The bar of the grid whose state and rows these functions find. `plan` says what an action would
    /// do to these rows, and changes nothing; `confirm` gets the plan that the user agreed to, after the
    /// bar made sure that the rows are still the ones the user saw.
    pub fn new(
        get: impl Fn(&S) -> &DataGridState + 'static,
        get_mut: impl Fn(&mut S) -> &mut DataGridState + 'static,
        source: impl Fn(&S) -> &R + 'static,
        plan: impl Fn(&S, &Id, &[Id]) -> BulkPlan + 'static,
        confirm: impl Fn(&mut S, BulkPlan, &mut Tx) + 'static,
    ) -> BulkBar<S, R> {
        BulkBar {
            link: Link::new(get, get_mut, source),
            actions: Vec::new(),
            plan: Rc::new(plan),
            confirm: Rc::new(confirm),
        }
    }

    /// The actions in order.
    pub fn actions(mut self, actions: impl IntoIterator<Item = BulkAction>) -> Self {
        self.actions = actions.into_iter().collect();
        self
    }

    /// Reports when the user empties the selection, as the grid does.
    pub fn on_event(mut self, f: impl Fn(&mut S, DataGridEvent, &mut Tx) + 'static) -> Self {
        self.link.emit = Some(Rc::new(f));
        self
    }

    /// The element. Without a selection its buttons are disabled, so that the rows do not jump when the
    /// first one is selected.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let state = (self.link.get)(s);
        let texts = &*kit.ext::<GridTexts>();
        let space = measures(kit).space;
        let count = state.selected_count();
        let way = Words::of(kit);
        let selected = text(fill(&texts.bulk_selected, &[("count", &way.count(count))]))
            .readable(kit)
            .key(format!("{}/bulk/count", state.key))
            .role("status")
            .font(kit.ty.ui_medium)
            .color(if count == 0 {
                kit.c.text_muted
            } else {
                kit.c.text_base
            });
        let open = state.bulk.as_ref();
        let actions = self.actions.iter().map(|action| {
            let here = open.is_some_and(|p| p.plan.action == action.id);
            self.action(state, kit, action, here, count == 0)
        });
        let link = self.link.clone();
        let none = Button::new(texts.bulk_none.clone())
            .variant(ButtonVariant::Ghost)
            .press_on_return(true)
            .disabled(count == 0)
            .on_press(move |s: &mut S, tx: &mut Tx| {
                let state = (link.get_mut)(s);
                state.clear_selection();
                state.bulk = None;
                let key = state.key.clone();
                link.send(s, DataGridEvent::SelectionChanged(Vec::new()), tx);
                tx.focus(key, true);
            })
            .build(kit)
            .key(format!("{}/bulk/none", state.key));
        let bar = row()
            .key(format!("{}/bulk/actions", state.key))
            .role("toolbar")
            .label(texts.bulk_actions.clone())
            .w_full()
            .flex_wrap()
            .items_center()
            .gap(space.related)
            .child(selected)
            .children(actions.collect::<Vec<_>>())
            .child(none);
        col()
            .key(format!("{}/bulk", state.key))
            .w_full()
            .gap(space.group)
            .child(bar)
            .children(open.map(|preview| self.preview(state, kit, preview)))
    }

    /// Makes the plan and opens its preview.
    fn ask(&self, kit: &Kit) -> impl Fn(&mut S, &Id, &str, &mut Tx) + 'static {
        let (link, plan, way) = (self.link.clone(), Rc::clone(&self.plan), Words::of(kit));
        move |s, action, missing, tx| {
            let rows = (link.get)(s).selection();
            let mut plan = plan(s, action, &rows);
            // The preview speaks about these rows and this action, whatever the host wrote.
            plan.action = action.clone();
            plan.rows = rows;
            link.with(s, |state, source| {
                state.preview(source, plan, missing, &way)
            });
            // The answer that does no harm has the focus.
            let key = format!("{}/bulk/cancel", (link.get)(s).key);
            tx.focus_when_shown(key, true);
        }
    }

    fn action(
        &self,
        state: &DataGridState,
        kit: &Kit,
        action: &BulkAction,
        here: bool,
        none: bool,
    ) -> El {
        let (ask, id) = (self.ask(kit), action.id.clone());
        let missing = kit.ext::<Messages>().grid_missing.clone();
        let button = Button::new(action.label.clone())
            .variant(if action.danger {
                ButtonVariant::Danger
            } else {
                ButtonVariant::Neutral
            })
            .pressed(here)
            .press_on_return(true)
            .disabled(none)
            .on_press(move |s: &mut S, tx: &mut Tx| ask(s, &id, &missing, tx));
        let key = action.id.key_part();
        button
            .build(kit)
            .key(format!("{}/bulk/action/{key}", state.key))
    }

    fn preview(&self, state: &DataGridState, kit: &Kit, preview: &Preview) -> El {
        let texts = &*kit.ext::<GridTexts>();
        let m = measures(kit);
        let plan = &preview.plan;
        let action = self.actions.iter().find(|a| a.id == plan.action);
        let label = action.map_or("", |a| a.label.as_str());
        let title = fill(&texts.bulk_preview, &[("label", label)]);
        let link = self.link.clone();
        let way = Words::of(kit);
        let quiet = |words: String| {
            text(words)
                .readable(kit)
                .font(caption(kit))
                .color(kit.c.text_muted)
        };
        let all = plan.changes.len() + plan.removed.len();
        let more = all - preview.lines.len();
        let more =
            (more > 0).then(|| quiet(fill(&texts.bulk_more, &[("count", &way.count(more))])));
        let lines = preview.lines.iter().map(|change| {
            let words = match change {
                Change::Cell([row, column, before, after]) => fill(
                    &texts.bulk_change,
                    &[
                        ("row", row),
                        ("column", column),
                        ("before", before),
                        ("after", after),
                    ],
                ),
                Change::Removed(row) => fill(&texts.bulk_remove, &[("row", row)]),
            };
            text(words)
                .readable(kit)
                .font(kit.ty.ui)
                .color(kit.c.text_base)
        });
        let reasons = plan.reasons();
        let left = reasons.iter().take(REASONS).map(|(reason, count)| {
            let count = way.count(*count);
            let reason = brief((*reason).to_owned());
            let words = [("count", count.as_str()), ("reason", reason.as_str())];
            quiet(fill(&texts.bulk_left_out, &words))
        });
        let summary = summary(plan, texts, &way).into_iter().map(|words| {
            text(words)
                .readable(kit)
                .font(kit.ty.ui_medium)
                .color(kit.c.text_base)
        });
        let outdated = preview.outdated.then(|| {
            text(texts.bulk_outdated.clone())
                .readable(kit)
                .key(format!("{}/bulk/outdated", state.key))
                .role("alert")
                .font(kit.ty.ui)
                .color(kit.c.danger.fg)
        });
        col()
            .key(format!("{}/bulk/preview", state.key))
            .role("group")
            .label(title.clone())
            .w_full()
            .padding(m.space.panel)
            .gap(m.space.group)
            .radius(m.shape.panel)
            .border(m.shape.line, kit.c.border_muted)
            .child(
                text(title)
                    .readable(kit)
                    .font(kit.ty.ui_medium)
                    .color(kit.c.text_base),
            )
            .child(
                col()
                    .gap(m.space.control)
                    .children(summary.collect::<Vec<_>>())
                    .children(left.collect::<Vec<_>>()),
            )
            .child(
                col()
                    .gap(m.space.control)
                    .children(lines.collect::<Vec<_>>())
                    .children(more),
            )
            .children(outdated)
            .child(self.answers(state, kit, preview, action))
            .on_key_preview(move |s: &mut S, event: &KeyEvent, tx: &mut Tx| {
                let escape = event.key == Key::Escape;
                if escape {
                    close(&link, s, tx);
                }
                escape
            })
    }

    fn answers(
        &self,
        state: &DataGridState,
        kit: &Kit,
        preview: &Preview,
        action: Option<&BulkAction>,
    ) -> El {
        let texts = &*kit.ext::<GridTexts>();
        let (link, id) = (self.link.clone(), preview.plan.action.clone());
        let key = |part: &str| format!("{}/bulk/{part}", state.key);
        let count = Words::of(kit).count(preview.plan.touched());
        let label = action.map_or("", |a| a.label.as_str());
        let go = if preview.outdated {
            let ask = self.ask(kit);
            let missing = kit.ext::<Messages>().grid_missing.clone();
            Button::new(texts.bulk_again.clone())
                .on_press(move |s: &mut S, tx: &mut Tx| ask(s, &id, &missing, tx))
                .press_on_return(true)
                .build(kit)
                .key(key("again"))
        } else {
            let words = [("label", label), ("count", count.as_str())];
            let confirm = self.confirming();
            Button::new(fill(&texts.bulk_confirm, &words))
                .variant(if action.is_some_and(|a| a.danger) {
                    ButtonVariant::Danger
                } else {
                    ButtonVariant::Contrast
                })
                .disabled(preview.plan.is_empty())
                .press_on_return(true)
                .on_press(confirm)
                .build(kit)
                .key(key("confirm"))
        };
        let cancel = Button::new(texts.bulk_cancel.clone())
            .variant(ButtonVariant::Ghost)
            .press_on_return(true)
            .on_press(move |s: &mut S, tx: &mut Tx| close(&link, s, tx))
            .build(kit)
            .key(key("cancel"));
        row()
            .flex_wrap()
            .gap(measures(kit).space.related)
            .children([go, cancel])
    }

    /// Gives the plan to the host, unless the rows or the selection are others than in the preview.
    fn confirming(&self) -> impl Fn(&mut S, &mut Tx) + 'static {
        let (link, confirm) = (self.link.clone(), Rc::clone(&self.confirm));
        move |s: &mut S, tx: &mut Tx| {
            let plan = link.with(s, |state, source| {
                let mut selection = state.selection();
                let preview = state.bulk.as_mut()?;
                let mut rows = preview.plan.rows.clone();
                // Another order of the rows is no other selection.
                rows.sort_unstable();
                selection.sort_unstable();
                if rows == selection && preview.plan.is_current(source) {
                    return state.bulk.take().map(|p| p.plan);
                }
                preview.outdated = true;
                None
            });
            let Some(plan) = plan else {
                let key = format!("{}/bulk/again", (link.get)(s).key);
                tx.focus_when_shown(key, true);
                return;
            };
            confirm(s, plan, tx);
            let key = (link.get)(s).key.clone();
            tx.focus(key, true);
        }
    }
}

fn close<S: 'static, R: RowSource + 'static>(link: &Link<S, R>, s: &mut S, tx: &mut Tx) {
    let state = (link.get_mut)(s);
    state.bulk = None;
    tx.focus(state.key.clone(), true);
}

/// What the plan does, in numbers.
fn summary(plan: &BulkPlan, texts: &GridTexts, way: &Words) -> Vec<String> {
    if plan.is_empty() {
        return vec![texts.bulk_nothing.clone()];
    }
    let all = way.count(plan.rows.len());
    let counted = |template: &str, count: usize| {
        let count = way.count(count);
        fill(
            template,
            &[("count", count.as_str()), ("all", all.as_str())],
        )
    };
    // A row counts once, however often the host names it.
    let removed = plan.removed.iter().collect::<BTreeSet<_>>().len();
    let changed = plan.touched() - removed;
    let mut lines = Vec::new();
    if changed > 0 {
        lines.push(counted(&texts.bulk_changed, changed));
    }
    if removed > 0 {
        lines.push(counted(&texts.bulk_removed, removed));
    }
    lines
}
