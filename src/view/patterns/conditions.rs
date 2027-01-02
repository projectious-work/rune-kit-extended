//! `ConditionEditor`: conditions on values that the host names, without a table (`rule-editor`).
//!
//! It looks and works like the conditions of a table, but the host owns the [`Conditions`]: each
//! change is a proposal, and the editor shows what the host has.

use std::collections::BTreeMap;
use std::fmt;
use std::rc::Rc;

use rune::{El, Tx, TxHandler, col, row};
use rune_kit::{Kit, Select, SelectAppearance, SelectOption};

mod control;
mod drafts;
mod words;

#[cfg(feature = "rule-editor")]
pub(in crate::view) use control::insert;
pub(in crate::view) use control::{Shown, Wire, control, mistake, unread};
pub(in crate::view) use drafts::Drafts;
pub(in crate::view) use words::Speech;
pub use words::condition_words;

use super::joined::{JoinWords, group_frame, join_select, quiet_button, remove_button, width};
use crate::model::base::{Join, effort};
use crate::model::form::{
    Conditions, Fact, FactField, FactKind, FieldTest, TEST_DEPTH, TEST_LIMIT, TestFault, TestGroup,
    TestOp, TestPart, first_value,
};
use crate::view::messages::{ConditionMessages, fill};
use crate::view::tokens::measures;

/// What the user is typing and which list is open. The host keeps it beside its [`Conditions`]; it is
/// not to be stored. Its debug output does not contain the typed texts.
#[derive(Default)]
pub struct ConditionEditorState {
    pub(in crate::view) drafts: Drafts,
}

impl fmt::Debug for ConditionEditorState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("ConditionEditorState")
            .field(&self.drafts)
            .finish()
    }
}

/// What the user wants.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub enum ConditionEvent {
    /// Other conditions. They show once the host gives them back to the editor.
    Changed {
        /// All of the new conditions.
        conditions: Conditions,
        /// Whether the change goes on with the one before, because the user types on in the same
        /// field. One step of undo then takes back both.
        joins: bool,
    },
}

type Get<S> = Rc<dyn Fn(&S) -> Conditions>;
type GetState<S> = Rc<dyn Fn(&S) -> &Drafts>;
pub(in crate::view) type Propose<S> = Rc<dyn Fn(&mut S, Conditions, bool, &mut Tx)>;

/// How the parts of the editor reach the host.
struct Link<S> {
    key: Rc<str>,
    get: Get<S>,
    drafts: GetState<S>,
    drafts_mut: control::Find<S>,
    propose: Option<Propose<S>>,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Link<S> {
        Link {
            key: Rc::clone(&self.key),
            get: Rc::clone(&self.get),
            drafts: Rc::clone(&self.drafts),
            drafts_mut: Rc::clone(&self.drafts_mut),
            propose: self.propose.clone(),
        }
    }
}

impl<S: 'static> Link<S> {
    fn part(&self, number: u32, part: &str) -> String {
        format!("{}/{number}/{part}", self.key)
    }

    /// Changes the conditions that the host has now and proposes the result. A change that has no
    /// effect, or that is over a limit, is none. Says whether there was one.
    fn change(
        &self,
        s: &mut S,
        typed: Option<&str>,
        tx: &mut Tx,
        step: impl FnOnce(&mut TestGroup),
    ) -> bool {
        let Some(propose) = self.propose.clone() else {
            return false;
        };
        let before = (self.get)(s);
        let mut root = before.clone().into_root();
        step(&mut root);
        let Some(after) = Conditions::new(root).ok().filter(|after| *after != before) else {
            return false;
        };
        let joins = (self.drafts_mut)(s).goes_on(typed);
        propose(s, after, joins, tx);
        true
    }

    fn press(&self, act: impl Fn(&Link<S>, &mut S, &mut Tx) + 'static) -> Option<TxHandler> {
        self.propose.as_ref()?;
        let link = self.clone();
        Some(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            act(&link, s, tx)
        }))
    }
}

/// What a trial says about the tests, by their number, with the words for it.
pub(in crate::view) type Marks = BTreeMap<u32, El>;

/// Conditions on values of the host, to build and change. Each test can name one of the `fields`.
///
/// ```
/// # use rune_kit_extended::model::form::{Conditions, FactField, FactKind};
/// # use rune_kit_extended::view::patterns::{ConditionEditor, ConditionEditorState, ConditionEvent};
/// # use rune_kit_extended::rune_kit::Kit;
/// #[derive(Default)]
/// struct App {
///     conditions: Conditions,
///     editor: ConditionEditorState,
/// }
/// let app = App::default();
/// let mut layer = Vec::new();
/// let element = ConditionEditor::new(
///     "audience",
///     |app: &App| app.conditions.clone(),
///     |app: &App| &app.editor,
///     |app: &mut App| &mut app.editor,
/// )
/// .fields([FactField::new("city", "City", FactKind::Text)])
/// .on_event(|app, event, _| {
///     if let ConditionEvent::Changed { conditions, .. } = event {
///         app.conditions = conditions;
///     }
/// })
/// .build(&app, &Kit::neutral(false), &mut layer);
/// ```
#[must_use = "build gives the element"]
pub struct ConditionEditor<S> {
    link: Link<S>,
    fields: Rc<[FactField]>,
    marks: Marks,
    full: bool,
    /// In how many frames the editor stands.
    around: usize,
    label: Option<String>,
}

impl<S: 'static> ConditionEditor<S> {
    /// The editor of the conditions that `get` gives. `key` starts the keys of its elements.
    pub fn new(
        key: impl Into<String>,
        get: impl Fn(&S) -> Conditions + 'static,
        state: impl Fn(&S) -> &ConditionEditorState + 'static,
        state_mut: impl Fn(&mut S) -> &mut ConditionEditorState + 'static,
    ) -> ConditionEditor<S> {
        ConditionEditor::within(
            key.into(),
            Rc::new(get),
            Rc::new(move |s| &state(s).drafts),
            Rc::new(move |s| &mut state_mut(s).drafts),
        )
    }

    /// The editor within another one, which has the drafts.
    pub(in crate::view) fn within(
        key: String,
        get: Get<S>,
        drafts: GetState<S>,
        drafts_mut: control::Find<S>,
    ) -> ConditionEditor<S> {
        let link = Link {
            key: key.into(),
            get,
            drafts,
            drafts_mut,
            propose: None,
        };
        ConditionEditor {
            link,
            fields: Rc::new([]),
            marks: Marks::new(),
            full: false,
            around: 0,
            label: None,
        }
    }

    /// What the tests can name. A test of another field stays and says that it is gone.
    pub fn fields(mut self, fields: impl Into<Rc<[FactField]>>) -> Self {
        self.fields = fields.into();
        self
    }

    /// The name for screen readers, instead of the supplied one.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Reports each change. Without it every control is disabled.
    pub fn on_event(mut self, handler: impl Fn(&mut S, ConditionEvent, &mut Tx) + 'static) -> Self {
        self.link.propose = Some(Rc::new(move |s, conditions, joins, tx| {
            handler(s, ConditionEvent::Changed { conditions, joins }, tx);
        }));
        self
    }

    #[cfg(feature = "rule-editor")]
    pub(in crate::view) fn proposing(mut self, propose: Option<Propose<S>>) -> Self {
        self.link.propose = propose;
        self
    }

    /// What stands below the tests, such as the result of a trial.
    #[cfg(feature = "rule-editor")]
    pub(in crate::view) fn marks(mut self, marks: Marks) -> Self {
        self.marks = marks;
        self
    }

    /// Whether no more tests fit, because of others outside of this editor.
    #[cfg(feature = "rule-editor")]
    pub(in crate::view) fn full(mut self, full: bool) -> Self {
        self.full = full;
        self
    }

    /// In how many frames the editor stands.
    #[cfg(feature = "rule-editor")]
    pub(in crate::view) fn around(mut self, frames: usize) -> Self {
        self.around = frames;
        self
    }

    /// The element. The open lists go to `layer`, which the host draws above everything else.
    pub fn build(mut self, s: &S, kit: &Kit, layer: &mut Vec<El>) -> El {
        let conditions = (self.link.get)(s);
        let marks = std::mem::take(&mut self.marks);
        let speech = Speech::of(kit);
        let mut draw = Draw {
            kit,
            speech: &speech,
            drafts: (self.link.drafts)(s),
            full: self.full || count(conditions.root()) >= TEST_LIMIT,
            layer,
            marks,
        };
        let group = self.group(&mut draw, conditions.root(), 1);
        let label = self.label.as_ref().unwrap_or(&speech.words.conditions);
        col()
            .key(self.link.key.to_string())
            .role("group")
            .label(label.clone())
            .w_full()
            .child(group)
    }

    fn group(&self, draw: &mut Draw<'_>, group: &TestGroup, depth: usize) -> El {
        let (kit, words) = (draw.kit, &draw.speech.words);
        let layout = measures(kit);
        let outer = depth == 1;
        let number = group.number;
        let mut all = col().w_full().gap(layout.space.group);
        // Whether one or all have to hold is no question for a single test.
        if group.parts.len() > 1 || !outer {
            let mut head = row()
                .w_full()
                .flex_wrap()
                .items_center()
                .gap(layout.space.related)
                .child(self.join(draw, group));
            if !outer {
                let key = self.link.part(number, "remove");
                let press = self
                    .link
                    .press(move |link, s, tx| link.remove(s, number, tx));
                head = head.child(remove_button(kit, key, words.remove_group.clone(), press));
            }
            all = all.child(head);
        }
        for part in &group.parts {
            all = all.child(match part {
                TestPart::Test(test) => self.test(draw, test),
                TestPart::Group(inner) => self.group(draw, inner, depth + 1),
            });
        }
        all = all.child(self.adds(draw, number, depth));
        if outer {
            return all;
        }
        let key = self.link.part(number, "group");
        let name = join_words(words).of(group.join);
        // The outermost group has no frame.
        group_frame(kit, (key, name), self.around + depth - 1, all)
    }

    fn join(&self, draw: &mut Draw<'_>, group: &TestGroup) -> El {
        let number = group.number;
        let key = self.link.part(number, "join");
        let (find, own) = (Rc::clone(&self.link.drafts_mut), key.clone());
        let link = self.link.clone();
        let choose = move |s: &mut S, join: Join, tx: &mut Tx| {
            link.change(s, None, tx, |root| {
                if let Some(group) = root.group_mut(number) {
                    group.join = join;
                }
            });
        };
        join_select(
            draw.kit,
            draw.layer,
            key.clone(),
            (group.join, &join_words(&draw.speech.words)),
            &draw.drafts.list(&key),
            move |s: &mut S| find(s).list_mut(&own),
            self.link.propose.is_some().then_some(choose),
        )
    }

    fn adds(&self, draw: &Draw<'_>, group: u32, depth: usize) -> El {
        let (kit, words) = (draw.kit, &draw.speech.words);
        let first = self.fields.first().cloned().filter(|_| !draw.full);
        let add = first.and_then(|field| {
            self.link.press(move |link, s, tx| {
                let number = (link.get)(s).free_number();
                let test = FieldTest {
                    number,
                    field: field.id.clone(),
                    op: TestOp::of(&field.kind)[0],
                    value: first_value(&field.kind),
                };
                if link.push(s, group, TestPart::Test(test), tx) {
                    let key = link.part(number, "field");
                    tx.focus_when_shown(format!("{key}-trigger"), true);
                }
            })
        });
        let mut all = row()
            .flex_wrap()
            .items_center()
            .gap(measures(kit).space.related)
            .child(quiet_button(
                kit,
                self.link.part(group, "add"),
                &words.add,
                add,
            ));
        if depth < TEST_DEPTH {
            let add = self.link.press(move |link, s, tx| {
                let conditions = (link.get)(s);
                let number = conditions.free_number();
                let mut root = conditions.into_root();
                // The other way than the group around it: that is what a group is for.
                let join = match root.group_mut(group).map(|g| g.join) {
                    Some(Join::All) => Join::Any,
                    _ => Join::All,
                };
                let parts = Vec::new();
                let inner = TestPart::Group(TestGroup {
                    number,
                    join,
                    parts,
                });
                if link.push(s, group, inner, tx) {
                    tx.focus_when_shown(link.part(number, "add"), true);
                }
            });
            let key = self.link.part(group, "add-group");
            let add = add.filter(|_| !draw.full);
            all = all.child(quiet_button(kit, key, &words.add_group, add));
        }
        all
    }

    fn test(&self, draw: &mut Draw<'_>, test: &FieldTest) -> El {
        let (kit, words) = (draw.kit, &draw.speech.words);
        let layout = measures(kit);
        let number = test.number;
        let field = self.fields.iter().find(|f| f.id == test.field);
        let fault = test.fault(field);
        let name = draw.speech.test(test, field);
        let mut line = row()
            .w_full()
            .flex_wrap()
            .items_center()
            .gap(layout.space.related)
            .child(part(kit, self.field(draw, test, fault.as_ref())));
        let mut says = fault.as_ref().map(|fault| match fault {
            TestFault::UnknownField => {
                let id = effort::name(test.field.as_str());
                fill(&words.unknown_field, &[("label", &id)])
            }
            TestFault::UnfitOp => words.unfit_operator.clone(),
            TestFault::NoValue => words.no_value.clone(),
            TestFault::UnfitValue => words.unfit_value.clone(),
        });
        let mut wrong_value = false;
        if let Some(field) = field {
            line = line.child(part(kit, self.op(draw, test, field, fault.as_ref())));
            if test.op.takes_value() {
                let invalid = matches!(fault, Some(TestFault::UnfitValue));
                let (value, wrong) = self.value(draw, test, field, invalid);
                line = line.child(part(kit, value));
                wrong_value = wrong.is_some();
                says = wrong.or(says);
            }
        }
        let label = fill(&words.remove, &[("label", &name)]);
        let press = self
            .link
            .press(move |link, s, tx| link.remove(s, number, tx));
        let key = self.link.part(number, "remove");
        line = line.child(remove_button(kit, key, label, press));
        // A value that is still missing is no mistake of the user, only not done yet.
        let open = matches!(fault, Some(TestFault::NoValue)) && !wrong_value;
        let ink = if open {
            kit.c.text_muted
        } else {
            kit.c.danger.fg
        };
        let says = says.map(|says| mistake(kit, self.link.part(number, "says"), says).color(ink));
        col()
            .key(self.link.part(number, "test"))
            .role("group")
            .label(name)
            .w_full()
            .gap(layout.space.control)
            .child(line)
            .children(says)
            .children(draw.marks.remove(&number))
    }

    fn field(&self, draw: &mut Draw<'_>, test: &FieldTest, fault: Option<&TestFault>) -> El {
        let number = test.number;
        let key = self.link.part(number, "field");
        let words = &draw.speech.words;
        // Only an open list needs all of them.
        let open = draw.drafts.is_open(&key);
        let shown = self.fields.iter().filter(|f| open || f.id == test.field);
        let mut options: Vec<SelectOption> = shown
            .map(|f| SelectOption::new(f.id.key_part(), effort::name(&f.label)))
            .collect();
        let gone = matches!(fault, Some(TestFault::UnknownField));
        if gone {
            let name = effort::name(test.field.as_str());
            let name = fill(&words.gone, &[("label", &name)]);
            options.push(SelectOption::new(test.field.key_part(), name));
        }
        let (fields, link) = (Rc::clone(&self.fields), self.link.clone());
        self.choice(draw, key, &words.field, options, gone)
            .current(Some(&*test.field.key_part()))
            .on_choose(move |s: &mut S, chosen: &str, tx: &mut Tx| {
                let Some(field) = fields.iter().find(|f| f.id.key_part() == chosen) else {
                    return;
                };
                let changed = link.change(s, None, tx, |root| {
                    if let Some(test) = root.test_mut(number).filter(|t| t.field != field.id) {
                        test.choose(field);
                    }
                });
                if changed {
                    // What was typed for the field before says nothing about this one.
                    (link.drafts_mut)(s).drop_entry(&link.part(number, "value"));
                }
            })
            .build(draw.kit, draw.layer)
            .min_h(measures(draw.kit).target)
    }

    fn op(
        &self,
        draw: &mut Draw<'_>,
        test: &FieldTest,
        field: &FactField,
        fault: Option<&TestFault>,
    ) -> El {
        let number = test.number;
        let key = self.link.part(number, "operator");
        let unfit = matches!(fault, Some(TestFault::UnfitOp));
        let ops = TestOp::of(&field.kind).iter().copied();
        let ops = ops.chain(unfit.then_some(test.op));
        let name = |op: TestOp| SelectOption::new(op.id(), draw.speech.op(op, Some(&field.kind)));
        let options = ops.map(name).collect();
        let (link, kind) = (self.link.clone(), field.kind.clone());
        self.choice(draw, key, &draw.speech.words.operator, options, unfit)
            .current(Some(test.op.id()))
            .on_choose(move |s: &mut S, chosen: &str, tx: &mut Tx| {
                let Some(op) = TestOp::from_id(chosen) else {
                    return;
                };
                link.change(s, None, tx, |root| {
                    if let Some(test) = root.test_mut(number) {
                        test.op = op;
                        if !op.takes_value() {
                            test.value = None;
                        } else if test.value.is_none() {
                            test.value = first_value(&kind);
                        }
                    }
                });
                if !op.takes_value() {
                    (link.drafts_mut)(s).drop_entry(&link.part(number, "value"));
                }
            })
            .build(draw.kit, draw.layer)
            .min_h(measures(draw.kit).target)
    }

    /// The control of the value, and why what is entered is none.
    fn value(
        &self,
        draw: &mut Draw<'_>,
        test: &FieldTest,
        field: &FactField,
        invalid: bool,
    ) -> (El, Option<String>) {
        let number = test.number;
        let mut shown = Shown {
            key: self.link.part(number, "value"),
            label: draw.speech.words.value.clone(),
            // A test compares one line.
            kind: match &field.kind {
                FactKind::Lines => &FactKind::Text,
                kind => kind,
            },
            value: test.value.as_ref(),
            invalid,
            optional: false,
        };
        let wrong = unread(draw.kit, draw.drafts, &shown);
        shown.invalid |= wrong.is_some();
        let link = self.link.clone();
        let take = move |s: &mut S, value: Option<Fact>, typed: Option<&str>, tx: &mut Tx| {
            link.change(s, typed, tx, |root| {
                if let Some(test) = root.test_mut(number) {
                    test.value = value;
                }
            });
        };
        let get = Rc::clone(&self.link.get);
        let now = move |s: &S| {
            let conditions = get(s);
            conditions.root().test(number).and_then(|t| t.value.clone())
        };
        let wire = self.link.propose.is_some().then(|| Wire {
            now: Rc::new(now),
            drafts: Rc::clone(&self.link.drafts_mut),
            take: Rc::new(take),
            plain: None,
        });
        let value = control(draw.kit, draw.drafts, &shown, wire, draw.layer);
        (value, wrong)
    }

    /// A list to choose from that fills its place.
    fn choice(
        &self,
        draw: &Draw<'_>,
        key: String,
        label: &str,
        options: Vec<SelectOption>,
        invalid: bool,
    ) -> Select {
        let opens = draw.drafts.list(&key);
        let find = Rc::clone(&self.link.drafts_mut);
        Select::options(key.clone(), options)
            .label(label)
            .appearance(SelectAppearance::Field)
            .fill()
            .press_on_return(true)
            .invalid(invalid)
            .disabled(self.link.propose.is_none())
            .open_state(&opens, move |s: &mut S| find(s).list_mut(&key))
    }
}

impl<S: 'static> Link<S> {
    fn push(&self, s: &mut S, group: u32, part: TestPart, tx: &mut Tx) -> bool {
        // A number that was used before must not bring its old drafts back.
        let prefix = format!("{}/{}/", self.key, part.number());
        (self.drafts_mut)(s).forget(&prefix);
        self.change(s, None, tx, |root| {
            if let Some(group) = root.group_mut(group) {
                group.parts.push(part);
            }
        })
    }

    fn remove(&self, s: &mut S, number: u32, tx: &mut Tx) {
        self.change(s, None, tx, |root| root.remove(number));
        // The button is gone, and the focus must not be.
        tx.focus_when_shown(self.part(0, "add"), true);
    }
}

/// What the parts of the editor draw with.
struct Draw<'a> {
    kit: &'a Kit,
    speech: &'a Speech,
    drafts: &'a Drafts,
    /// Whether there are as many tests as fit.
    full: bool,
    layer: &'a mut Vec<El>,
    marks: Marks,
}

/// The place of a control in a line: a part of the width, and a whole line where it has no room
/// beside the others.
fn part(kit: &Kit, control: El) -> El {
    col()
        .child(control)
        .grow(1.0)
        .flex_basis(width(kit))
        .min_w(width(kit))
}

fn count(group: &TestGroup) -> usize {
    let parts = group.parts.iter().map(|part| match part {
        TestPart::Test(_) => 1,
        TestPart::Group(group) => 1 + count(group),
    });
    parts.sum()
}

fn join_words(words: &ConditionMessages) -> JoinWords<'_> {
    JoinWords {
        label: &words.match_by,
        all: &words.match_all,
        any: &words.match_any,
    }
}
