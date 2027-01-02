//! `SavedViews`: arrangements of a grid under a name (`saved-views`). The host keeps the list.

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{El, KeyEvent, TextEdit, Tx, col, row, text};
use rune_kit::{Button, ButtonVariant, Kit, TextInput};

use super::link::Link;
use super::state::{DataGridEvent, DataGridState};
use crate::model::base::Id;
use crate::model::grid::{NameRefusal, RowSource, SavedView, VIEW_NAME, ViewConfig, ViewList};
use crate::view::messages::{GridTexts, fill};
use crate::view::tokens::{GridTokens, caption, measures};

/// How wide the field of a name is, in rows of the grid.
const NAME: [f32; 2] = [7.0, 14.0];

/// What the user did with the saved views. The host changes its [`ViewList`] and stores it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum SavedViewEvent {
    /// The user chose this view; the grid shows it already.
    Chosen(Id),
    /// The user wants a new view. The host gives it an identity, adds it and calls
    /// [`DataGridState::set_view`] with it.
    Added {
        /// The name, which is not taken.
        name: String,
        /// The arrangement.
        config: ViewConfig,
    },
    /// The user wants this view to hold the present arrangement.
    Replaced {
        /// The view.
        id: Id,
        /// The arrangement.
        config: ViewConfig,
    },
    /// The user gave this view another name.
    Renamed {
        /// The view.
        id: Id,
        /// The name, which is not taken.
        name: String,
    },
    /// The user wants this view gone, and confirmed it.
    Removed(Id),
}

/// What the user is about to do.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Step {
    #[default]
    Rest,
    Add,
    Rename,
    Remove,
}

/// What the user has to know about the view.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Note {
    #[default]
    None,
    /// It named columns that the grid does not have.
    Lost,
    /// The grid cannot show it, for example because it is of a newer release.
    Unusable,
}

/// What the grid knows about the saved views.
pub(super) struct Views {
    chosen: Option<Id>,
    step: Step,
    name: TextEdit,
    refused: Option<NameRefusal>,
    note: Note,
}

impl Default for Views {
    fn default() -> Views {
        Views {
            chosen: None,
            step: Step::Rest,
            name: TextEdit::new(""),
            refused: None,
            note: Note::None,
        }
    }
}

impl DataGridState {
    /// The saved view that the user chose last.
    pub fn view(&self) -> Option<&Id> {
        self.saved.chosen.as_ref()
    }

    /// Marks a saved view as the chosen one, such as a new one or the one of the last session, and
    /// changes nothing else.
    pub fn set_view(&mut self, id: Option<Id>) {
        self.saved = Views {
            chosen: id,
            ..Views::default()
        };
    }

    /// Arranges the grid as a view does, without what names columns that the grid does not have, and
    /// marks the view as the chosen one. [`DataGridState::refresh`] applies it to the rows.
    pub fn show_view(&mut self, view: &SavedView) -> Result<(), crate::model::base::ModelError> {
        let known = |id: &Id| self.column_spec(id).is_some();
        let (config, lost) = view.config.clone().fitted(known);
        self.set_config(config)?;
        self.set_view(Some(view.id.clone()));
        self.saved.note = if lost { Note::Lost } else { Note::None };
        Ok(())
    }

    /// Whether the arrangement differs from the one of the view.
    fn differs(&self, view: &SavedView) -> bool {
        let known = |id: &Id| self.column_spec(id).is_some();
        let (mut config, _) = view.config.clone().fitted(known);
        self.within_reach(&mut config);
        !config.same_as(self.config(), self.columns())
    }
}

type ListOf<S> = Rc<dyn Fn(&S) -> &ViewList>;
type OnView<S> = Rc<dyn Fn(&mut S, SavedViewEvent, &mut Tx)>;

/// Shows the saved views of a grid, and saves, updates, renames and removes them. A view that the
/// host marks as fixed can only be chosen.
#[must_use = "build gives the element"]
pub struct SavedViews<S, R> {
    link: Link<S, R>,
    list: ListOf<S>,
    on_view: Option<OnView<S>>,
}

impl<S: 'static, R: RowSource + 'static> SavedViews<S, R> {
    /// The views that `list` finds, for the grid whose state and rows the other functions find.
    pub fn new(
        get: impl Fn(&S) -> &DataGridState + 'static,
        get_mut: impl Fn(&mut S) -> &mut DataGridState + 'static,
        source: impl Fn(&S) -> &R + 'static,
        list: impl Fn(&S) -> &ViewList + 'static,
    ) -> SavedViews<S, R> {
        SavedViews {
            link: Link::new(get, get_mut, source),
            list: Rc::new(list),
            on_view: None,
        }
    }

    /// Reports each change of the arrangement, as the grid does.
    pub fn on_event(mut self, f: impl Fn(&mut S, DataGridEvent, &mut Tx) + 'static) -> Self {
        self.link.emit = Some(Rc::new(f));
        self
    }

    /// Reports what the user did with the views. Without it they can only be chosen.
    pub fn on_view(mut self, f: impl Fn(&mut S, SavedViewEvent, &mut Tx) + 'static) -> Self {
        self.on_view = Some(Rc::new(f));
        self
    }

    /// The element.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let state = (self.link.get)(s);
        let texts = &*kit.ext::<GridTexts>();
        let space = measures(kit).space;
        let list = (self.list)(s);
        let chosen = state.view().and_then(|id| list.get(id));
        let changed = chosen.is_some_and(|view| state.differs(view));
        let choices = list.views().iter().map(|view| {
            let here = chosen.is_some_and(|c| c.id == view.id);
            self.choice(state, kit, view, here, here && changed)
        });
        let choices = row()
            .key(format!("{}/views/list", state.key))
            .role("group")
            .label(texts.views.clone())
            .w_full()
            .flex_wrap()
            .items_center()
            .gap(space.related)
            .children(choices.collect::<Vec<_>>());
        let note = match state.saved.note {
            Note::None => None,
            Note::Lost => Some(&texts.view_lost),
            Note::Unusable => Some(&texts.view_unusable),
        };
        let note = note.map(|words| {
            text(words.clone())
                .readable(kit)
                .key(format!("{}/views/lost", state.key))
                .role("status")
                .font(caption(kit))
                .color(kit.c.text_muted)
                .wrap()
        });
        let below = match state.saved.step {
            _ if self.on_view.is_none() => None,
            Step::Rest => Some(self.actions(state, kit, chosen, changed)),
            Step::Remove => chosen.map(|view| self.sure(state, kit, view)),
            Step::Add | Step::Rename => Some(self.name(state, kit)),
        };
        col()
            .key(format!("{}/views", state.key))
            .w_full()
            .gap(space.group)
            .child(choices)
            .children(note)
            .children(below)
    }

    fn choice(
        &self,
        state: &DataGridState,
        kit: &Kit,
        view: &SavedView,
        here: bool,
        changed: bool,
    ) -> El {
        let texts = &*kit.ext::<GridTexts>();
        let label = if changed {
            fill(&texts.view_changed, &[("label", &view.name)])
        } else {
            view.name.clone()
        };
        let (link, list, id) = (self.link.clone(), Rc::clone(&self.list), view.id.clone());
        let report = self.on_view.clone();
        // The mark stands for the words, which would make the button jump.
        let mark = if changed { " •" } else { "" };
        Button::new(format!("{}{mark}", view.name))
            .variant(if here {
                ButtonVariant::Neutral
            } else {
                ButtonVariant::Ghost
            })
            .pressed(here)
            .press_on_return(true)
            .on_press(move |s: &mut S, tx: &mut Tx| {
                let shown = show(&link, &list, s, &id, tx);
                if let Some(report) = report.as_ref().filter(|_| shown) {
                    report(s, SavedViewEvent::Chosen(id.clone()), tx);
                }
            })
            .build(kit)
            .key(format!("{}/views/view/{}", state.key, view.id.key_part()))
            .label(label)
    }

    fn button(
        &self,
        state: &DataGridState,
        kit: &Kit,
        part: &str,
        label: String,
        press: impl Fn(&mut S, &mut Tx) + 'static,
    ) -> El {
        Button::new(label)
            .variant(ButtonVariant::Ghost)
            .press_on_return(true)
            .on_press(press)
            .build(kit)
            .key(format!("{}/views/{part}", state.key))
    }

    /// What can be done with the arrangement and the chosen view.
    fn actions(
        &self,
        state: &DataGridState,
        kit: &Kit,
        chosen: Option<&SavedView>,
        changed: bool,
    ) -> El {
        let texts = &*kit.ext::<GridTexts>();
        let mut all = Vec::new();
        let own = chosen.filter(|view| !view.fixed);
        if let Some(view) = own.filter(|_| changed) {
            let label = fill(&texts.view_replace, &[("label", &view.name)]);
            let (link, report, id) = (self.link.clone(), self.on_view.clone(), view.id.clone());
            all.push(self.button(state, kit, "replace", label, move |s, tx| {
                let config = (link.get)(s).config().clone();
                (link.get_mut)(s).saved.note = Note::None;
                if let Some(report) = &report {
                    let id = id.clone();
                    report(s, SavedViewEvent::Replaced { id, config }, tx);
                }
            }));
        }
        let add = self.start(state, kit, "add", texts.view_save.clone(), Step::Add, "");
        all.push(add);
        if let Some(view) = chosen.filter(|_| changed) {
            let (link, list, id) = (self.link.clone(), Rc::clone(&self.list), view.id.clone());
            let label = texts.view_reset.clone();
            all.push(self.button(state, kit, "reset", label, move |s, tx| {
                show(&link, &list, s, &id, tx);
            }));
        }
        if let Some(view) = own {
            let label = |template: &str| fill(template, &[("label", &view.name)]);
            let rename = label(&texts.view_rename);
            all.push(self.start(state, kit, "rename", rename, Step::Rename, &view.name));
            let remove = label(&texts.view_remove);
            all.push(self.start(state, kit, "remove", remove, Step::Remove, ""));
        }
        row()
            .w_full()
            .flex_wrap()
            .items_center()
            .gap(measures(kit).space.related)
            .children(all)
    }

    /// The button that begins a step, which has a control of its own to go on with.
    fn start(
        &self,
        state: &DataGridState,
        kit: &Kit,
        part: &str,
        label: String,
        step: Step,
        name: &str,
    ) -> El {
        let (link, name) = (self.link.clone(), name.to_owned());
        self.button(state, kit, part, label, move |s, tx| {
            let state = (link.get_mut)(s);
            state.saved.step = step;
            state.saved.name = TextEdit::new(name.clone());
            state.saved.refused = None;
            // The answer that does no harm has the focus.
            let next = if step == Step::Remove {
                "cancel"
            } else {
                "name"
            };
            tx.focus_when_shown(format!("{}/views/{next}", state.key), true);
        })
    }

    fn cancel(&self, state: &DataGridState, kit: &Kit) -> El {
        let link = self.link.clone();
        let label = kit.ext::<GridTexts>().view_cancel.clone();
        self.button(state, kit, "cancel", label, move |s, tx| rest(&link, s, tx))
    }

    /// Asks before a view is gone.
    fn sure(&self, state: &DataGridState, kit: &Kit, view: &SavedView) -> El {
        let texts = &*kit.ext::<GridTexts>();
        let label = fill(&texts.view_remove_sure, &[("label", &view.name)]);
        let (link, report, id) = (self.link.clone(), self.on_view.clone(), view.id.clone());
        let sure = Button::new(label)
            .variant(ButtonVariant::Danger)
            .press_on_return(true)
            .on_press(move |s: &mut S, tx: &mut Tx| {
                (link.get_mut)(s).set_view(None);
                rest(&link, s, tx);
                if let Some(report) = &report {
                    report(s, SavedViewEvent::Removed(id.clone()), tx);
                }
            })
            .build(kit)
            .key(format!("{}/views/sure", state.key));
        self.closing(state, kit)
            .children([sure, self.cancel(state, kit)])
    }

    /// A line that the escape key closes.
    fn closing(&self, state: &DataGridState, kit: &Kit) -> El {
        let link = self.link.clone();
        row()
            .key(format!("{}/views/step", state.key))
            .role("group")
            .label(kit.ext::<GridTexts>().views.clone())
            .w_full()
            .flex_wrap()
            .items_center()
            .gap(measures(kit).space.related)
            .on_key_preview(move |s: &mut S, event: &KeyEvent, tx: &mut Tx| {
                let escape = event.key == rune::Key::Escape;
                if escape {
                    rest(&link, s, tx);
                }
                escape
            })
    }

    /// The field for the name of a new or renamed view.
    fn name(&self, state: &DataGridState, kit: &Kit) -> El {
        let texts = &*kit.ext::<GridTexts>();
        let row_height = kit.text_size(kit.ext::<GridTokens>().row_height);
        let (edits, changes) = (self.link.clone(), self.link.clone());
        let (submits, keeps) = (self.keep(), self.keep());
        let field = TextInput::new(&state.saved.name)
            .label(texts.view_name.clone())
            .placeholder(texts.view_name.clone())
            .invalid(state.saved.refused.is_some())
            .on_edit(move |s: &mut S| &mut (edits.get_mut)(s).saved.name)
            .on_change(move |s: &mut S, _: &mut Tx| (changes.get_mut)(s).saved.refused = None)
            .on_submit(move |s: &mut S, tx: &mut Tx| submits(s, tx))
            .build(kit)
            .key(format!("{}/views/name", state.key))
            .grow(1.0)
            .min_w(row_height * NAME[0])
            .max_w(row_height * NAME[1])
            .min_h(measures(kit).target);
        let keep = Button::new(texts.view_keep.clone())
            .variant(ButtonVariant::Contrast)
            .press_on_return(true)
            .on_press(move |s: &mut S, tx: &mut Tx| keeps(s, tx))
            .build(kit)
            .key(format!("{}/views/keep", state.key));
        let refused = state.saved.refused.map(|why| {
            text(match why {
                NameRefusal::Empty => texts.view_name_empty.clone(),
                NameRefusal::TooLong => texts.view_name_long.clone(),
                NameRefusal::Taken => texts.view_name_taken.clone(),
            })
            .readable(kit)
            .key(format!("{}/views/refused", state.key))
            .role("alert")
            .font(caption(kit))
            .color(kit.c.danger.fg)
        });
        col()
            .w_full()
            .gap(measures(kit).space.control)
            .child(
                self.closing(state, kit)
                    .children([field, keep, self.cancel(state, kit)]),
            )
            .children(refused)
    }

    /// Keeps the name, or says why it is none.
    fn keep(&self) -> impl Fn(&mut S, &mut Tx) + 'static {
        let (link, list) = (self.link.clone(), Rc::clone(&self.list));
        let report = self.on_view.clone();
        move |s: &mut S, tx: &mut Tx| {
            let saved = &(link.get)(s).saved;
            let renames = saved.step == Step::Rename;
            let of = saved.chosen.clone().filter(|_| renames);
            // A name that is far too long is not read to its end.
            let typed: String = saved.name.text.chars().take(VIEW_NAME * 4).collect();
            let name = match list(s).name(&typed, of.as_ref()) {
                Ok(name) => name,
                Err(why) => {
                    let state = (link.get_mut)(s);
                    state.saved.refused = Some(why);
                    tx.focus(format!("{}/views/name", state.key), true);
                    return;
                }
            };
            let event = match of {
                Some(id) => SavedViewEvent::Renamed { id, name },
                None => SavedViewEvent::Added {
                    name,
                    config: (link.get)(s).config().clone(),
                },
            };
            rest(&link, s, tx);
            if let Some(report) = &report {
                report(s, event, tx);
            }
        }
    }
}

/// Shows a view and reports the arrangement if it is another one. Whether the grid can show it.
fn show<S: 'static, R: RowSource + 'static>(
    link: &Link<S, R>,
    list: &ListOf<S>,
    s: &mut S,
    id: &Id,
    tx: &mut Tx,
) -> bool {
    let Some(view) = list(s).get(id).cloned() else {
        return false;
    };
    let state = (link.get_mut)(s);
    let before = state.config().clone();
    // A view from a newer release stays unused, and the grid as it is.
    if state.show_view(&view).is_err() {
        state.saved.note = Note::Unusable;
        return false;
    }
    if *state.config() != before {
        link.arranged(s, tx);
    }
    true
}

/// Ends the step, and brings the focus back to a button that is there again.
fn rest<S: 'static, R: RowSource + 'static>(link: &Link<S, R>, s: &mut S, tx: &mut Tx) {
    let state = (link.get_mut)(s);
    state.saved.step = Step::Rest;
    state.saved.refused = None;
    tx.focus_when_shown(format!("{}/views/add", state.key), true);
}
