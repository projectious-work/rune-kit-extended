//! `ColumnManager` and `FilterBar`: the arrangement of a grid by pointer and keyboard.

use crate::view::tokens::Readable;
use std::cmp::Ordering;

use rune::{El, Icon, TextEdit, Tx, col, row, text};
use rune_kit::{
    Button, ButtonVariant, Checkbox, ControlSize, IconButton, IconButtonVariant, Kit, TextInput,
    glyphs,
};

use super::link::Link;
use super::state::{DataGridEvent, DataGridState};
use super::words::Words;
use crate::model::base::Id;
use crate::model::base::effort::Room;
use crate::model::grid::{
    CellValue, ColumnView, ConditionGroup, Delimiter, Filter, FilterSpec, RowSource, SortSpec,
    ViewConfig, WriteOptions,
};
use crate::view::messages::{Messages, fill};
use crate::view::patterns::signs;
use crate::view::tokens::{GridTokens, caption, measures};

/// The narrowest and the widest search field, in rows of the grid: beside a table it has a line of
/// its own, and above one it does not run over the whole width.
const SEARCH: [f32; 2] = [7.0, 14.0];

/// The most values that a filter lists.
const VALUES: usize = 100;

/// Shows, hides, moves, freezes, sorts and groups the columns of a grid.
#[must_use = "build gives the element"]
pub struct ColumnManager<S, R> {
    link: Link<S, R>,
}

/// The sign of the order by a column, its place among several, and both in words.
pub(super) fn sort_state(config: &ViewConfig, id: &Id, messages: &Messages) -> (String, String) {
    let place = config.sort.iter().position(|spec| spec.column == *id);
    let number = place.map_or(String::new(), |p| (p + 1).to_string());
    let (sign, status) = match place.map(|p| config.sort[p].descending) {
        None => ("–", &messages.grid_sort_none),
        Some(false) => ("▲", &messages.grid_sort_ascending),
        Some(true) => ("▼", &messages.grid_sort_descending),
    };
    let sign = format!("{sign} {number}").trim_end().to_owned();
    (sign, fill(status, &[("place", &number)]))
}

impl<S: 'static, R: RowSource + 'static> ColumnManager<S, R> {
    /// The manager of the grid whose state and rows these functions find.
    pub fn new(
        get: impl Fn(&S) -> &DataGridState + 'static,
        get_mut: impl Fn(&mut S) -> &mut DataGridState + 'static,
        source: impl Fn(&S) -> &R + 'static,
    ) -> ColumnManager<S, R> {
        ColumnManager {
            link: Link::new(get, get_mut, source),
        }
    }

    /// Reports each change, as the grid does.
    pub fn on_event(mut self, f: impl Fn(&mut S, DataGridEvent, &mut Tx) + 'static) -> Self {
        self.link.emit = Some(std::rc::Rc::new(f));
        self
    }

    /// The element.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let state = (self.link.get)(s);
        let views = state.views();
        let lines = views
            .iter()
            .enumerate()
            .map(|(at, view)| self.line(state, kit, &views, at, view));
        col()
            .key(format!("{}/columns", state.key))
            .role("group")
            .label(kit.ext::<Messages>().grid_columns.clone())
            .gap(measures(kit).space.group)
            .child(
                col()
                    .gap(measures(kit).space.related)
                    .children(lines.collect::<Vec<_>>()),
            )
            // A provider groups nothing that the grid could show.
            .children((!state.provided).then(|| self.groups(state, kit)))
    }

    /// Changes the views that the grid has when the user acts. Only what the step needs is kept:
    /// a copy of all settings in each button would make a frame grow with their square.
    fn views_step(
        &self,
        id: &Id,
        step: impl Fn(&mut Vec<ColumnView>, usize) + 'static,
    ) -> impl Fn(&mut S, &mut Tx) + 'static {
        #[cfg(test)]
        COPIED.set(COPIED.get() + 1);
        let (link, id) = (self.link.clone(), id.clone());
        move |s: &mut S, tx: &mut Tx| {
            let mut views = (link.get)(s).views();
            let Some(at) = views.iter().position(|v| v.id == id) else {
                return;
            };
            step(&mut views, at);
            link.arrange(s, tx, |config| config.columns = views);
        }
    }

    fn line(
        &self,
        state: &DataGridState,
        kit: &Kit,
        views: &[ColumnView],
        at: usize,
        view: &ColumnView,
    ) -> El {
        let messages = kit.ext::<Messages>();
        let id = view.id.clone();
        let title = state
            .columns()
            .iter()
            .find(|c| c.id == id)
            .map_or("", |c| c.title.as_str());
        let named = |template: &str| fill(template, &[("label", title)]);
        let key = |part: &str| format!("{}/columns/column/{}/{part}", state.key, id.key_part());
        // Frozen columns stay before the others, so a column moves among its own sort.
        let to = |other: Option<usize>| {
            other.filter(|o| views.get(*o).is_some_and(|v| v.frozen == view.frozen))
        };
        let step = |sign: &'static Icon, name: &str, part: &str, target: Option<usize>| {
            let button = IconButton::new(sign)
                .variant(IconButtonVariant::GhostMuted)
                .press_on_return(true);
            let other = target.and_then(|target| views.get(target));
            let button = match other.map(|v| v.id.clone()) {
                Some(other) => button.on_press(self.views_step(&view.id, move |v, at| {
                    if let Some(target) = v.iter().position(|v| v.id == other) {
                        v.swap(at, target);
                    }
                })),
                None => button.disabled(true),
            };
            button.build(kit).key(key(part)).label(named(name))
        };
        let shown = views.iter().filter(|v| v.visible).count();
        let last = view.visible && shown == 1;
        let show = Checkbox::new(view.visible)
            .label(title)
            // A grid without columns could not be read or brought back.
            .disabled(last)
            .on_toggle_tx(self.views_step(&view.id, |v, at| v[at].visible = !v[at].visible));
        let freeze = IconButton::new(&glyphs::LOCK)
            .variant(IconButtonVariant::GhostMuted)
            .label(named(&messages.grid_freeze))
            .pressed(view.frozen)
            .press_on_return(true)
            .on_press(self.views_step(&view.id, |v, at| v[at].frozen = !v[at].frozen));
        let space = measures(kit).space;
        // The buttons of one column stand together, apart from its box.
        let cluster = row()
            .gap(space.control)
            .items_center()
            .children([
                freeze.build(kit).key(key("freeze")),
                step(
                    &signs::UP,
                    &messages.grid_move_earlier,
                    "earlier",
                    to(at.checked_sub(1)),
                ),
                step(
                    &signs::DOWN,
                    &messages.grid_move_later,
                    "later",
                    to(Some(at + 1)),
                ),
            ])
            .children(
                state
                    .can
                    .sort
                    .then(|| self.sort(state, kit, &id, title).key(key("sort"))),
            );
        row()
            .gap(space.related)
            .items_center()
            .child(
                show.build(kit)
                    .key(key("show"))
                    .label(named(&messages.grid_show))
                    .grow(1.0)
                    .min_w(0.0),
            )
            .child(cluster)
    }

    /// The group levels, the outermost first, and a button for each column that is none.
    fn groups(&self, state: &DataGridState, kit: &Kit) -> El {
        let messages = kit.ext::<Messages>();
        let group = &state.config().group;
        let title = |id: &Id| {
            let spec = state.columns().iter().find(|c| c.id == *id);
            spec.map_or("", |c| c.title.as_str()).to_owned()
        };
        let levels = group.iter().enumerate().map(|(at, id)| {
            let name = title(id);
            let key = |part: &str| group_key(state, id, part);
            let step = |sign: &'static Icon, template: &str, part: &str, target: Option<usize>| {
                let button = IconButton::new(sign)
                    .variant(IconButtonVariant::GhostMuted)
                    .press_on_return(true);
                let button = match target {
                    Some(target) => {
                        let link = self.link.clone();
                        button.on_press(move |s: &mut S, tx: &mut Tx| {
                            link.arrange(s, tx, |config| config.group.swap(at, target));
                        })
                    }
                    None => button.disabled(true),
                };
                let label = fill(template, &[("label", &name)]);
                button.build(kit).key(key(part)).label(label)
            };
            let number = text(format!("{}. {name}", at + 1))
                .font(kit.ty.ui)
                .color(kit.c.text_base);
            let inner = Some(at + 1).filter(|&next| next < group.len());
            let space = measures(kit).space;
            let cluster = row().gap(space.control).items_center().children([
                step(
                    &signs::UP,
                    &messages.grid_group_outer,
                    "outer",
                    at.checked_sub(1),
                ),
                step(&signs::DOWN, &messages.grid_group_inner, "inner", inner),
                self.regroup(state, kit, id, &name, false),
            ]);
            row()
                .gap(space.related)
                .items_center()
                .children([number, cluster])
        });
        let free = state.views().into_iter().map(|v| v.id);
        let adds: Vec<El> = free
            .filter(|id| !group.contains(id))
            .map(|id| self.regroup(state, kit, &id, &title(&id), true))
            .collect();
        let heading = text(messages.grid_group_by.clone())
            .readable(kit)
            .font(caption(kit))
            .color(kit.c.text_muted);
        col()
            .key(format!("{}/columns/groups", state.key))
            .role("group")
            .label(messages.grid_group_by.clone())
            .gap(measures(kit).space.control)
            .child(heading)
            .child(
                col()
                    .gap(measures(kit).space.related)
                    .children(levels.collect::<Vec<_>>())
                    .child(
                        row()
                            .flex_wrap()
                            .gap(measures(kit).space.related)
                            .children(adds),
                    ),
            )
    }

    /// The button that adds a column to the groups or takes it out. The focus goes to the button
    /// that undoes it, because this one is gone then.
    fn regroup(&self, state: &DataGridState, kit: &Kit, id: &Id, title: &str, add: bool) -> El {
        let messages = kit.ext::<Messages>();
        let (template, part, other) = if add {
            (&messages.grid_group_add, "add", "remove")
        } else {
            (&messages.grid_group_remove, "remove", "add")
        };
        let label = fill(template, &[("label", title)]);
        let (link, id, next) = (self.link.clone(), id.clone(), group_key(state, id, other));
        let key = group_key(state, &id, part);
        let press = move |s: &mut S, tx: &mut Tx| {
            link.arrange(s, tx, |config| {
                if add {
                    config.group.push(id.clone());
                } else {
                    config.group.retain(|c| *c != id);
                }
            });
            tx.focus_when_shown(next.clone(), true);
        };
        let button = if add {
            let button = Button::new(title.to_owned()).variant(ButtonVariant::Neutral);
            button.press_on_return(true).on_press(press).build(kit)
        } else {
            let button = IconButton::new(&glyphs::CLOSE).variant(IconButtonVariant::GhostMuted);
            button.press_on_return(true).on_press(press).build(kit)
        };
        button.key(key).label(label)
    }

    /// A button that goes from not sorted to ascending, descending and back. Other columns keep their
    /// place, so that this sorts by several columns.
    fn sort(&self, state: &DataGridState, kit: &Kit, id: &Id, title: &str) -> El {
        let messages = kit.ext::<Messages>();
        let (sign, status) = sort_state(state.config(), id, &messages);
        let name = fill(&messages.grid_sort, &[("label", title), ("state", &status)]);
        let sorts = &state.config().sort;
        let glyph = match sorts.iter().find(|spec| spec.column == *id) {
            None => &signs::UNSORTED,
            Some(spec) if spec.descending => &signs::DESCENDING,
            Some(_) => &signs::ASCENDING,
        };
        // Among several orders the place of each one counts, so it stands beside the sign.
        let ranked = sorts.len() > 1 && sorts.iter().any(|spec| spec.column == *id);
        let (link, id) = (self.link.clone(), id.clone());
        let press = move |s: &mut S, tx: &mut Tx| {
            link.arrange(s, tx, |config| next_sort(config, &id));
        };
        let button = if ranked {
            let button = Button::new(sign)
                .variant(ButtonVariant::Ghost)
                .control_size(ControlSize::Small);
            button.press_on_return(true).on_press(press).build(kit)
        } else {
            let button = IconButton::new(glyph).variant(IconButtonVariant::GhostMuted);
            button.press_on_return(true).on_press(press).build(kit)
        };
        button.label(name)
    }
}

fn group_key(state: &DataGridState, id: &Id, part: &str) -> String {
    format!("{}/columns/groups/{}/{part}", state.key, id.key_part())
}

pub(super) fn next_sort(config: &mut ViewConfig, id: &Id) {
    match config.sort.iter().position(|spec| spec.column == *id) {
        None => config.sort.push(SortSpec {
            column: id.clone(),
            descending: false,
        }),
        Some(at) if config.sort[at].descending => {
            config.sort.remove(at);
        }
        Some(at) => config.sort[at].descending = true,
    }
}

/// The search field of a grid and lists of values to filter by.
#[must_use = "build gives the element"]
pub struct FilterBar<S, R> {
    link: Link<S, R>,
    columns: Vec<Id>,
    export: Option<Delimiter>,
    cleared: Option<Cleared<S>>,
}

/// The host's part of the clear button: whether it has something to clear, and what clears it.
type Cleared<S> = (fn(&S) -> bool, fn(&mut S, &mut Tx));

impl<S: 'static, R: RowSource + 'static> FilterBar<S, R> {
    /// The filter bar of the grid whose state and rows these functions find.
    pub fn new(
        get: impl Fn(&S) -> &DataGridState + 'static,
        get_mut: impl Fn(&mut S) -> &mut DataGridState + 'static,
        source: impl Fn(&S) -> &R + 'static,
    ) -> FilterBar<S, R> {
        FilterBar {
            link: Link::new(get, get_mut, source),
            columns: Vec::new(),
            export: None,
            cleared: None,
        }
    }

    /// Adds a button that reports the shown rows and columns as text for a file.
    pub fn export(mut self, delimiter: Delimiter) -> Self {
        self.export = Some(delimiter);
        self
    }

    /// How the text of the export is written.
    pub fn export_options(mut self, options: WriteOptions) -> Self {
        self.link.options = options;
        self
    }

    /// Lists the values of these columns with their counts, at most 100 each. Without effect where a
    /// provider gives the rows, because the grid does not know them all.
    pub fn values_of(mut self, columns: impl IntoIterator<Item = Id>) -> Self {
        self.columns = columns.into_iter().collect();
        self
    }

    /// Reports each change, as the grid does.
    pub fn on_event(mut self, f: impl Fn(&mut S, DataGridEvent, &mut Tx) + 'static) -> Self {
        self.link.emit = Some(std::rc::Rc::new(f));
        self
    }

    /// Lets the clear button also clear something of the host's, such as the selection: it can
    /// be pressed while `any` says that there is something, and it runs `clear` after it has
    /// removed the search and the filters.
    pub fn on_clear(mut self, any: fn(&S) -> bool, clear: fn(&mut S, &mut Tx)) -> Self {
        self.cleared = Some((any, clear));
        self
    }

    /// The element.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let state = (self.link.get)(s);
        let messages = kit.ext::<Messages>();
        let (edits, changes, clears) = (self.link.clone(), self.link.clone(), self.link.clone());
        let row_height = kit.text_size(kit.ext::<GridTokens>().row_height);
        let search = TextInput::new(&state.search)
            .label(messages.grid_search.clone())
            .placeholder(messages.grid_search.clone())
            .on_edit(move |s: &mut S| &mut (edits.get_mut)(s).search)
            .on_change(move |s: &mut S, tx: &mut Tx| {
                let text = (changes.get)(s).search.text.clone();
                changes.arrange(s, tx, |config| config.search = text);
            })
            .build(kit)
            .key(format!("{}/search", state.key))
            // On a narrow phone it has a line of its own, no wider than that.
            .flex_basis(row_height * SEARCH[0])
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .max_w(row_height * SEARCH[1]);
        let config = state.config();
        let more = self.cleared.is_some_and(|(any, _)| any(s));
        let none = !config.is_filtered() && !more;
        let cleared = self.cleared.map(|(_, clear)| clear);
        let clear = Button::new(messages.grid_clear_filters.clone())
            .press_on_return(true)
            .disabled(none)
            .on_press(move |s: &mut S, tx: &mut Tx| {
                (clears.get_mut)(s).search = TextEdit::new("");
                clears.arrange(s, tx, |config| {
                    config.search.clear();
                    config.filters.clear();
                    config.condition = ConditionGroup::default();
                });
                if let Some(clear) = cleared {
                    clear(s, tx);
                }
            })
            .build(kit)
            .key(format!("{}/clear", state.key));
        let export = self.export.map(|delimiter| {
            let link = self.link.clone();
            Button::new(messages.grid_export.clone())
                .press_on_return(true)
                .on_press(move |s: &mut S, tx: &mut Tx| {
                    let options = link.options;
                    let text = link.with(s, |state, rows| state.export(rows, delimiter, options));
                    link.send(s, DataGridEvent::Export { text }, tx);
                })
                .build(kit)
                .key(format!("{}/export", state.key))
        });
        let shown = self.columns.iter().filter(|_| !state.provided);
        let lists = shown.filter_map(|id| self.list(s, state, kit, id));
        let lists: Vec<El> = lists.collect();
        col()
            .gap(measures(kit).space.group)
            .child(
                row()
                    .flex_wrap()
                    .gap(measures(kit).space.related)
                    .items_center()
                    .children(state.can.search.then_some(search))
                    .children((state.can.search || state.can.filter).then_some(clear))
                    .children(export),
            )
            .children(lists)
    }

    fn list(&self, s: &S, state: &DataGridState, kit: &Kit, id: &Id) -> Option<El> {
        let messages = kit.ext::<Messages>();
        let spec = state.columns().iter().find(|c| c.id == *id)?;
        let all = state.values_of((self.link.source)(s), id, VALUES)?;
        let chosen = chosen(state.config(), id);
        let words = Words::of(kit);
        let room = Room::new();
        let boxes = all.iter().enumerate().map(|(at, facet)| {
            let label = match &facet.value {
                CellValue::Missing => messages.grid_missing.clone(),
                value => room.line(words.value(value)),
            };
            let count = words.count(facet.count);
            let name = fill(
                &messages.grid_filter_value,
                &[("label", &label), ("count", &count)],
            );
            let key = format!("{}/filter/{}/{at}", state.key, id.key_part());
            let (link, id, value) = (self.link.clone(), id.clone(), facet.value.clone());
            Checkbox::new(chosen.iter().any(|v| same(v, &facet.value)))
                .label(name)
                .on_toggle_tx(move |s: &mut S, tx: &mut Tx| {
                    link.arrange(s, tx, |config| toggle(config, &id, &value));
                })
                .build(kit)
                .key(key)
        });
        let title = text(spec.title.clone())
            .readable(kit)
            .font(caption(kit))
            .color(kit.c.text_muted);
        let group = col()
            .key(format!("{}/filter/{}", state.key, id.key_part()))
            .role("group")
            .label(spec.title.clone())
            .gap(measures(kit).space.control)
            .child(title);
        Some(group.children(boxes.collect::<Vec<_>>()))
    }
}

fn same(a: &CellValue, b: &CellValue) -> bool {
    a.compare(b) == Ordering::Equal
}

/// The values that the list of a column has chosen.
fn chosen<'a>(config: &'a ViewConfig, id: &Id) -> &'a [CellValue] {
    let mut lists = config
        .filters
        .iter()
        .filter(|f| f.column == *id)
        .filter_map(|f| match &f.filter {
            Filter::Is(all) => Some(all.as_slice()),
            _ => None,
        });
    lists.next_back().unwrap_or_default()
}

/// Adds the value to the list of its column, or takes it out; an empty list is no filter.
fn toggle(config: &mut ViewConfig, id: &Id, value: &CellValue) {
    let mut values = chosen(config, id).to_vec();
    match values.iter().position(|v| same(v, value)) {
        Some(at) => {
            values.remove(at);
        }
        None => values.push(value.clone()),
    }
    config
        .filters
        .retain(|f| !(f.column == *id && matches!(f.filter, Filter::Is(_))));
    if !values.is_empty() {
        config.filters.push(FilterSpec {
            column: id.clone(),
            filter: Filter::Is(values),
        });
    }
}

#[cfg(test)]
thread_local! {
    /// How many column settings the buttons of the panel hold, for the test of the work per frame.
    pub(super) static COPIED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
