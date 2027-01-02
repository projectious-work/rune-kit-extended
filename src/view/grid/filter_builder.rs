//! `FilterBuilder`: conditions joined by and and or, and what each of them leaves (`filter-groups`).

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{El, Tx, col, row, text};
use rune_kit::{
    Button, ButtonVariant, IconButton, IconButtonVariant, Kit, Select, SelectAppearance,
    SelectOption, TextInput, glyphs,
};

use super::conditions::{Entry, Group, Node, Op, Part, Test};
use super::link::Link;
use super::state::{DataGridEvent, DataGridState};
use super::words::Words;
use crate::model::base::{Id, effort};
use crate::model::grid::{CONDITION_DEPTH, Editor, FilterSpec, Join, RowSource};
use crate::view::messages::{GridTexts, fill};
use crate::view::tokens::{caption, measures};

/// How wide the choices and the value are at least, in sizes of the text, so that two stand beside
/// each other on a phone. The value takes the room that is left.
const CHOICE: f32 = 11.0;

/// Builds the conditions of a grid. Conditions that are not complete yet have no effect. Each says
/// how many rows it would leave by itself, and below them stands what is shown and why.
#[must_use = "build gives the element"]
pub struct FilterBuilder<S, R> {
    link: Link<S, R>,
}

impl<S: 'static, R: RowSource + 'static> FilterBuilder<S, R> {
    /// The conditions of the grid whose state and rows these functions find.
    pub fn new(
        get: impl Fn(&S) -> &DataGridState + 'static,
        get_mut: impl Fn(&mut S) -> &mut DataGridState + 'static,
        source: impl Fn(&S) -> &R + 'static,
    ) -> FilterBuilder<S, R> {
        FilterBuilder {
            link: Link::new(get, get_mut, source),
        }
    }

    /// Reports each change, as the grid does.
    pub fn on_event(mut self, f: impl Fn(&mut S, DataGridEvent, &mut Tx) + 'static) -> Self {
        self.link.emit = Some(Rc::new(f));
        self
    }

    /// The element. The open lists go to `layer`, which the host draws above everything else. For a
    /// provider that cannot filter there is nothing to build, so the element is empty.
    pub fn build(self, s: &S, kit: &Kit, layer: &mut Vec<El>) -> El {
        let state = (self.link.get)(s);
        let texts = &*kit.ext::<GridTexts>();
        let root = col()
            .key(format!("{}/conditions", state.key))
            .role("group")
            .label(texts.conditions.clone())
            .w_full()
            .gap(measures(kit).space.group);
        if !state.can.filter {
            return root;
        }
        let group = self.group(s, kit, layer, &state.conditions.root, 1);
        root.child(group).child(self.result(s, kit))
    }

    fn key(state: &DataGridState, id: u64, part: &str) -> String {
        format!("{}/conditions/{id}/{part}", state.key)
    }

    /// Changes what the user built, and the arrangement with it.
    fn change(
        link: &Link<S, R>,
        s: &mut S,
        tx: &mut Tx,
        step: impl FnOnce(&mut DataGridState, &R),
    ) {
        let condition = link.with(s, |state, source| {
            step(state, source);
            state.conditions.write()
        });
        link.arrange(s, tx, |config| config.condition = condition);
    }

    fn group(&self, s: &S, kit: &Kit, layer: &mut Vec<El>, group: &Group, depth: usize) -> El {
        let state = (self.link.get)(s);
        let texts = &*kit.ext::<GridTexts>();
        let space = measures(kit).space;
        let outer = depth == 1;
        let mut head = row().w_full().flex_wrap().items_center().gap(space.related);
        // Whether one or all have to be true is no question for a single condition.
        if group.parts.len() > 1 || !outer {
            head = head.child(self.join(state, kit, layer, group));
        }
        if !outer {
            head =
                head.child(self.remove(state, kit, group.id, texts.condition_remove_group.clone()));
        }
        let mut all = col().w_full().gap(space.group);
        if group.parts.len() > 1 || !outer {
            all = all.child(head);
        }
        for part in &group.parts {
            all = all.child(match part {
                Node::Test(test) => self.test(s, kit, layer, test),
                Node::Group(inner) => self.group(s, kit, layer, inner, depth + 1),
            });
        }
        all = all.child(self.adds(state, kit, group.id, depth));
        if outer {
            return all;
        }
        let shape = measures(kit).shape;
        all.key(Self::key(state, group.id, "group"))
            .role("group")
            .label(join_words(group.join, texts).to_owned())
            .padding(space.panel)
            .radius(shape.panel)
            .fill(kit.c.bg_base)
            .border(shape.line, kit.c.border_muted)
    }

    fn join(&self, state: &DataGridState, kit: &Kit, layer: &mut Vec<El>, group: &Group) -> El {
        let texts = &*kit.ext::<GridTexts>();
        let id = group.id;
        let options = [Join::All, Join::Any]
            .map(|join| SelectOption::new(join_id(join), join_words(join, texts)));
        let (link, opens) = (self.link.clone(), self.link.clone());
        Select::options(Self::key(state, id, "join"), options)
            .label(texts.match_by.clone())
            .current(Some(join_id(group.join)))
            .open_state(&group.open, move |s: &mut S| {
                (opens.get_mut)(s).conditions.join_mut(id)
            })
            .press_on_return(true)
            .on_choose(move |s: &mut S, chosen, tx: &mut Tx| {
                let join = if chosen == join_id(Join::Any) {
                    Join::Any
                } else {
                    Join::All
                };
                Self::change(&link, s, tx, |state, _| {
                    if let Some(group) = state.conditions.root.group_mut(id) {
                        group.join = join;
                    }
                });
            })
            .build(kit, layer)
            .min_h(measures(kit).target)
    }

    fn adds(&self, state: &DataGridState, kit: &Kit, group: u64, depth: usize) -> El {
        let texts = &*kit.ext::<GridTexts>();
        let button = |label: &str| {
            Button::new(label)
                .variant(ButtonVariant::Ghost)
                .press_on_return(true)
                .disabled(state.conditions.is_full())
        };
        let (tests, groups, clears) = (self.link.clone(), self.link.clone(), self.link.clone());
        let add = button(&texts.condition_add)
            .on_press(move |s: &mut S, tx: &mut Tx| {
                let Some(column) = (tests.get)(s).first_column().cloned() else {
                    return;
                };
                let mut added = None;
                Self::change(&tests, s, tx, |state, source| {
                    let kind = state.kind(source, &column);
                    added = state.conditions.add(group, column, kind);
                });
                if let Some(id) = added {
                    let key = Self::key((tests.get)(s), id, "column");
                    tx.focus_when_shown(format!("{key}-trigger"), true);
                }
            })
            .build(kit)
            .key(Self::key(state, group, "add"));
        let mut all = row()
            .flex_wrap()
            .items_center()
            .gap(measures(kit).space.related)
            .child(add);
        if depth < CONDITION_DEPTH {
            let add = button(&texts.condition_add_group)
                .on_press(move |s: &mut S, tx: &mut Tx| {
                    let state = (groups.get_mut)(s);
                    if let Some(id) = state.conditions.add_group(group) {
                        let key = Self::key(state, id, "add");
                        tx.focus_when_shown(key, true);
                    }
                })
                .build(kit)
                .key(Self::key(state, group, "add-group"));
            all = all.child(add);
        }
        if group == 0 && !state.conditions.root.parts.is_empty() {
            let clear = Button::new(texts.condition_clear.clone())
                .variant(ButtonVariant::Ghost)
                .press_on_return(true)
                .on_press(move |s: &mut S, tx: &mut Tx| {
                    Self::change(&clears, s, tx, |state, _| state.conditions.clear());
                    let key = Self::key((clears.get)(s), 0, "add");
                    tx.focus_when_shown(key, true);
                })
                .build(kit)
                .key(Self::key(state, 0, "clear"));
            all = all.child(clear);
        }
        all
    }

    fn remove(&self, state: &DataGridState, kit: &Kit, id: u64, label: String) -> El {
        let link = self.link.clone();
        IconButton::new(&glyphs::CLOSE)
            .variant(IconButtonVariant::Ghost)
            .label(label)
            .press_on_return(true)
            .on_press(move |s: &mut S, tx: &mut Tx| {
                Self::change(&link, s, tx, |state, _| state.conditions.remove(id));
                // The button is gone, and the focus must not be.
                let key = Self::key((link.get)(s), 0, "add");
                tx.focus_when_shown(key, true);
            })
            .build(kit)
            .key(Self::key(state, id, "remove"))
    }

    fn test(&self, s: &S, kit: &Kit, layer: &mut Vec<El>, test: &Test) -> El {
        let state = (self.link.get)(s);
        let texts = &*kit.ext::<GridTexts>();
        let way = Words::of(kit);
        let space = measures(kit).space;
        let entry = test.entry();
        let name = match &entry {
            Entry::Whole(filter) => state.test_words(
                &FilterSpec {
                    column: test.column.clone(),
                    filter: filter.clone(),
                },
                texts,
                &way,
            ),
            _ => state.title_of(&test.column).to_owned(),
        };
        let mut line = row()
            .w_full()
            .flex_wrap()
            .items_center()
            .gap(space.related)
            .child(self.column(state, kit, layer, test));
        if test.kept.is_some() {
            line = line.child(
                text(name.clone())
                    .readable(kit)
                    .font(kit.ty.ui)
                    .color(kit.c.text_base)
                    .grow(1.0)
                    .min_w(0.0),
            );
        } else {
            line = line.child(self.op(s, kit, layer, test));
            if test.op.takes_value() {
                line = line.child(self.value(state, kit, layer, test, &entry));
            }
        }
        let label = fill(&texts.condition_remove, &[("label", &name)]);
        line = line.child(self.remove(state, kit, test.id, label));
        let source = (self.link.source)(s);
        let left = state.left_by(source, test);
        let (says, color) = match entry {
            Entry::Open => (texts.condition_open.clone(), kit.c.text_muted),
            Entry::Unread => (texts.condition_unread.clone(), kit.c.danger.fg),
            Entry::Whole(_) => {
                let count = left.map(|n| counted(&way, &texts.condition_rows, n, source.len()));
                (count.unwrap_or_default(), kit.c.text_muted)
            }
        };
        let says = (!says.is_empty()).then(|| {
            text(says)
                .readable(kit)
                .key(Self::key(state, test.id, "says"))
                .font(caption(kit))
                .color(color)
        });
        col()
            .key(Self::key(state, test.id, "test"))
            .role("group")
            .label(name)
            .w_full()
            .gap(space.control)
            .child(line)
            .children(says)
    }

    /// A list to choose from, as wide as the others.
    fn choice(
        &self,
        state: &DataGridState,
        kit: &Kit,
        (test, part): (&Test, Part),
        name: &str,
        options: Vec<SelectOption>,
    ) -> Select {
        let (id, opens) = (test.id, self.link.clone());
        let key = match part {
            Part::Column => "column",
            Part::Op => "operator",
            Part::Value => "value",
        };
        Select::options(Self::key(state, id, key), options)
            .label(name)
            .appearance(SelectAppearance::Field)
            .width(width(kit))
            .press_on_return(true)
            .open_state(&test.opens[part as usize], move |s: &mut S| {
                (opens.get_mut)(s).conditions.open_mut(id, part)
            })
    }

    fn column(&self, state: &DataGridState, kit: &Kit, layer: &mut Vec<El>, test: &Test) -> El {
        let texts = &*kit.ext::<GridTexts>();
        let columns = state.columns().iter();
        let options = columns.map(|c| SelectOption::new(c.id.as_str(), effort::name(&c.title)));
        let (link, id) = (self.link.clone(), test.id);
        let part = (test, Part::Column);
        self.choice(state, kit, part, &texts.condition_column, options.collect())
            .current(Some(test.column.as_str()))
            .on_choose(move |s: &mut S, chosen, tx: &mut Tx| {
                let column = Id::new(chosen);
                Self::change(&link, s, tx, |state, source| {
                    let kind = state.kind(source, &column);
                    if let Some(test) = state.conditions.root.test_mut(id) {
                        test.choose_column(column, kind);
                    }
                });
            })
            .build(kit, layer)
            .min_h(measures(kit).target)
    }

    fn op(&self, s: &S, kit: &Kit, layer: &mut Vec<El>, test: &Test) -> El {
        let state = (self.link.get)(s);
        let texts = &*kit.ext::<GridTexts>();
        let kind = state.kind((self.link.source)(s), &test.column);
        let options = Op::of(kind).iter();
        let options = options.map(|op| SelectOption::new(op.id(), op.words(kind, texts)));
        let (link, id) = (self.link.clone(), test.id);
        let part = (test, Part::Op);
        self.choice(
            state,
            kit,
            part,
            &texts.condition_operator,
            options.collect(),
        )
        .current(Some(test.op.id()))
        .on_choose(move |s: &mut S, chosen, tx: &mut Tx| {
            let Some(op) = Op::of(kind).iter().find(|op| op.id() == chosen) else {
                return;
            };
            Self::change(&link, s, tx, |state, _| {
                if let Some(test) = state.conditions.root.test_mut(id) {
                    test.op = *op;
                    test.adopt(kind);
                }
            });
        })
        .build(kit, layer)
        .min_h(measures(kit).target)
    }

    fn value(
        &self,
        state: &DataGridState,
        kit: &Kit,
        layer: &mut Vec<El>,
        test: &Test,
        entry: &Entry,
    ) -> El {
        let texts = &*kit.ext::<GridTexts>();
        let (link, edits, id) = (self.link.clone(), self.link.clone(), test.id);
        if test.kind == Some(Editor::Boolean) {
            // The words are the ones that the cells show.
            let options = [("true", &texts.yes), ("false", &texts.no)];
            let options = options.map(|(id, name)| SelectOption::new(id, name));
            let part = (test, Part::Value);
            return self
                .choice(state, kit, part, &texts.condition_value, options.into())
                .current(Some(&test.text.text))
                .on_choose(move |s: &mut S, chosen, tx: &mut Tx| {
                    let chosen = rune::TextEdit::new(chosen);
                    Self::change(&link, s, tx, |state, _| {
                        *state.conditions.text_mut(id) = chosen;
                    });
                })
                .build(kit, layer)
                .min_h(measures(kit).target);
        }
        let column = test.column.clone();
        let hint = match test.kind {
            Some(Editor::Date) => "2026-01-31",
            _ => "",
        };
        TextInput::new(&test.text)
            .label(texts.condition_value.clone())
            .placeholder(hint)
            .invalid(*entry == Entry::Unread)
            .on_edit(move |s: &mut S| (edits.get_mut)(s).conditions.text_mut(id))
            .on_change(move |s: &mut S, tx: &mut Tx| {
                Self::change(&link, s, tx, |state, source| {
                    let kind = state.kind(source, &column);
                    if let Some(test) = state.conditions.root.test_mut(id) {
                        test.widen(kind);
                    }
                });
            })
            .build(kit)
            .key(Self::key(state, id, "value"))
            .grow(1.0)
            .min_w(width(kit))
            .max_w(width(kit) * 2.0)
            .min_h(measures(kit).target)
    }

    /// What is shown now, and the conditions as a sentence.
    fn result(&self, s: &S, kit: &Kit) -> El {
        let state = (self.link.get)(s);
        let texts = &*kit.ext::<GridTexts>();
        let all = (self.link.source)(s).len();
        let shown = counted(
            &Words::of(kit),
            &texts.condition_result,
            state.plan().count,
            all,
        );
        // A provider alone knows how many rows there would be without conditions.
        let shown = (!state.provided).then(|| {
            text(shown)
                .readable(kit)
                .key(format!("{}/conditions/result", state.key))
                .role("status")
                .font(kit.ty.ui_medium)
                .color(kit.c.text_base)
        });
        let words = state.condition_words(texts, &Words::of(kit));
        let words = words.unwrap_or_else(|| texts.condition_none.clone());
        let words = text(words)
            .readable(kit)
            .key(format!("{}/conditions/words", state.key))
            .w_full()
            .font(caption(kit))
            .color(kit.c.text_muted)
            .wrap();
        col()
            .w_full()
            .gap(measures(kit).space.control)
            .children(shown)
            .child(words)
    }
}

fn width(kit: &Kit) -> f32 {
    kit.ty.ui.size * CHOICE
}

fn counted(way: &Words, template: &str, count: usize, all: usize) -> String {
    let (count, all) = (way.count(count), way.count(all));
    fill(template, &[("count", &count), ("all", &all)])
}

fn join_id(join: Join) -> &'static str {
    match join {
        Join::All => "all",
        Join::Any => "any",
    }
}

fn join_words(join: Join, texts: &GridTexts) -> &str {
    match join {
        Join::All => &texts.match_all,
        Join::Any => &texts.match_any,
    }
}
