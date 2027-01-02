//! `RecordPicker`: a list with columns that opens, to choose a record by several of its values
//! (`record-picker`).

use crate::view::tokens::Readable;
use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

use rune::{
    El, GrowthSpec, Key, KeyEvent, ScrollSpec, TextEdit, Tx, TxHandler, col, icon, row, text,
};
use rune_kit::{
    ControlSize, IconButton, IconButtonVariant, Kit, Placement, Popover, Select, SelectAppearance,
    TextInput,
};

use super::super::field_frame::{Frame, frame_setters};
use crate::model::base::{Id, effort};
use crate::model::form::{Record, RecordList};
use crate::view::messages::{InputMessages, Messages, fill};
use crate::view::tokens::{caption, measures};

/// The rows that the list shows at once; a count, not a size.
const ROWS_SHOWN: usize = 7;
/// The rows that PageUp and PageDown move by.
const PAGE: isize = 7;
/// How many columns share the width of reading text at least; with less room each record stacks
/// its values.
const COLUMNS_ACROSS: f32 = 6.0;

/// The records that one search has found.
#[derive(Clone)]
struct Found {
    list: Rc<RecordList>,
    query: String,
    places: Rc<[usize]>,
}

/// What the user is looking for in one picker, and whether it is open. The host keeps it. Its
/// debug output does not contain the text.
#[derive(Clone, Default)]
pub struct RecordDraft {
    search: TextEdit,
    open: bool,
    /// The place of the current record among those found.
    active: usize,
    /// The last search, so that a frame does not repeat it.
    found: RefCell<Option<Found>>,
}

impl fmt::Debug for RecordDraft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RecordDraft")
            .field("open", &self.open)
            .finish_non_exhaustive()
    }
}

impl RecordDraft {
    /// Whether the list is open.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// The text of the search.
    pub fn query(&self) -> &str {
        &self.search.text
    }

    /// Closes the list and empties the search.
    pub fn close(&mut self) {
        *self = RecordDraft::default();
    }

    fn found(&self, list: &Rc<RecordList>) -> Rc<[usize]> {
        let mut last = self.found.borrow_mut();
        let query = &self.search.text;
        let same = |found: &&Found| Rc::ptr_eq(&found.list, list) && found.query == *query;
        if let Some(found) = last.as_ref().filter(same) {
            return Rc::clone(&found.places);
        }
        let places: Rc<[usize]> = list.search(query).into();
        *last = Some(Found {
            list: Rc::clone(list),
            query: query.clone(),
            places: Rc::clone(&places),
        });
        places
    }
}

/// What the user did.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RecordEvent {
    /// The search changed. A host that searches itself gives a new list; others ignore it.
    Searched(String),
    /// Take this record, or none.
    Chose(Option<Id>),
}

type Handler<S> = Rc<dyn Fn(&mut S, RecordEvent, &mut Tx)>;

/// What the handlers and the rows need of the frame.
struct Parts {
    key: String,
    list: Rc<RecordList>,
    chosen: Option<Id>,
}

impl Parts {
    fn trigger(&self) -> String {
        format!("{}-trigger", self.key)
    }

    fn row(&self, at: usize) -> String {
        let record = self.list.records().get(at);
        let id = record.map(|r| r.id.key_part().into_owned());
        format!("{}/record/{}", self.key, id.unwrap_or_default())
    }
}

/// A row of the list, made from the place of its record.
type RowOf = Rc<dyn Fn(usize) -> El>;

/// Connects the picker to the host, whose type it does not name.
trait Wire {
    fn trigger(&self, trigger: El, parts: &Rc<Parts>) -> El;
    fn popover(&self, popover: Popover) -> Popover;
    fn search(&self, input: TextInput, parts: &Rc<Parts>) -> TextInput;
    fn clear(&self, parts: &Rc<Parts>) -> TxHandler;
    /// Makes the handler that takes the record at a place.
    fn chooser(&self, parts: &Rc<Parts>) -> Rc<dyn Fn(usize) -> TxHandler>;
    fn rows(&self, lines: El, found: Rc<[usize]>, height: f32, parts: &Rc<Parts>, row: RowOf)
    -> El;
}

struct Host<S> {
    draft: fn(&mut S) -> &mut RecordDraft,
    handler: Handler<S>,
}

/// Takes a record, closes the list and gives the focus back.
fn take<S>(
    s: &mut S,
    draft: fn(&mut S) -> &mut RecordDraft,
    handler: &Handler<S>,
    parts: &Parts,
    at: usize,
    tx: &mut Tx,
) {
    let record = parts.list.records().get(at).filter(|r| !r.disabled);
    let Some(record) = record else { return };
    draft(s).close();
    tx.focus(parts.trigger(), true);
    if parts.chosen.as_ref() != Some(&record.id) {
        handler(s, RecordEvent::Chose(Some(record.id.clone())), tx);
    }
}

impl<S: 'static> Host<S> {
    fn key(&self, parts: &Rc<Parts>) -> impl Fn(&mut S, &KeyEvent, &mut Tx) -> bool + 'static {
        let (draft, handler, parts) = (self.draft, Rc::clone(&self.handler), Rc::clone(parts));
        move |s, event, tx| {
            let mods = event.mods;
            if mods.cmd || mods.ctrl || mods.alt || mods.shift {
                return false;
            }
            let own = draft(s);
            let found = own.found(&parts.list);
            let last = found.len().saturating_sub(1);
            let at = own.active.min(last);
            let to = match event.key {
                Key::Up => at.saturating_sub(1),
                Key::Down => (at + 1).min(last),
                Key::PageUp => at.saturating_add_signed(-PAGE),
                Key::PageDown => at.saturating_add_signed(PAGE).min(last),
                Key::Enter => {
                    if let Some(at) = found.get(at) {
                        take(s, draft, &handler, &parts, *at, tx);
                    }
                    return true;
                }
                Key::Escape => {
                    own.close();
                    tx.focus(parts.trigger(), true);
                    return true;
                }
                _ => return false,
            };
            own.active = to;
            if let Some(at) = found.get(to) {
                tx.scroll_into_view_in(format!("{}/list", parts.key), parts.row(*at));
            }
            true
        }
    }
}

impl<S: 'static> Wire for Host<S> {
    fn trigger(&self, trigger: El, parts: &Rc<Parts>) -> El {
        let (draft, search) = (self.draft, format!("{}/search", parts.key));
        trigger.on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            let own = draft(s);
            let open = !own.open;
            own.close();
            own.open = open;
            if open {
                tx.focus(search.clone(), true);
            }
        }))
    }

    fn popover(&self, popover: Popover) -> Popover {
        let draft = self.draft;
        popover.on_close(move |s: &mut S| draft(s).close())
    }

    fn search(&self, input: TextInput, parts: &Rc<Parts>) -> TextInput {
        let (draft, handler) = (self.draft, Rc::clone(&self.handler));
        let list = format!("{}/list", parts.key);
        input
            .on_edit(move |s: &mut S| &mut draft(s).search)
            .on_change(move |s: &mut S, tx: &mut Tx| {
                let own = draft(s);
                own.active = 0;
                let query = own.search.text.clone();
                tx.scroll_to_instant(list.clone(), 0.0, 0.0);
                handler(s, RecordEvent::Searched(query), tx);
            })
            .on_key_preview(self.key(parts))
    }

    fn clear(&self, parts: &Rc<Parts>) -> TxHandler {
        let (handler, trigger) = (Rc::clone(&self.handler), parts.trigger());
        TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            handler(s, RecordEvent::Chose(None), tx);
            tx.focus(trigger.clone(), true);
        })
    }

    fn chooser(&self, parts: &Rc<Parts>) -> Rc<dyn Fn(usize) -> TxHandler> {
        let (draft, handler, parts) = (self.draft, Rc::clone(&self.handler), Rc::clone(parts));
        Rc::new(move |at| {
            let (handler, parts) = (Rc::clone(&handler), Rc::clone(&parts));
            TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                take(s, draft, &handler, &parts, at, tx);
            })
        })
    }

    fn rows(
        &self,
        lines: El,
        found: Rc<[usize]>,
        height: f32,
        parts: &Rc<Parts>,
        row: RowOf,
    ) -> El {
        let (parts, places) = (Rc::clone(parts), Rc::clone(&found));
        lines.growth(GrowthSpec::default()).virtual_rows(
            found.len(),
            height,
            move |_: &S, at| {
                parts
                    .row(places.get(at).copied().unwrap_or(usize::MAX))
                    .into()
            },
            move |_: &S, at| found.get(at).map_or_else(col, |place| row(*place)),
        )
    }
}

/// A field that opens a search over records with columns. Every word may stand in another column,
/// so "müller köln" finds the Müller in Köln. Arrow keys move, Enter chooses, Escape closes.
///
/// ```
/// # use std::rc::Rc;
/// # use rune_kit_extended::model::base::Id;
/// # use rune_kit_extended::model::form::{Record, RecordColumn, RecordList};
/// # use rune_kit_extended::view::patterns::{RecordDraft, RecordEvent, RecordPicker};
/// # use rune_kit_extended::rune_kit::Kit;
/// struct App {
///     customers: Rc<RecordList>,
///     customer: Option<Id>,
///     draft: RecordDraft,
/// }
/// let columns = vec![RecordColumn::new("Name").share(2.0), RecordColumn::new("City")];
/// let records = vec![Record::new("4711", ["Müller GmbH", "Köln"])];
/// let app = App {
///     customers: Rc::new(RecordList::new(columns, records)?),
///     customer: None,
///     draft: RecordDraft::default(),
/// };
/// // The open list goes into `layer`, which the host puts over its window with `rune_kit::root`.
/// let mut layer = Vec::new();
/// let element = RecordPicker::new("customer", "Customer", &app.customers, &app.draft)
///     .chosen(app.customer.as_ref())
///     .on_event(
///         |app: &mut App| &mut app.draft,
///         |app, event, _| {
///             if let RecordEvent::Chose(id) = event {
///                 app.customer = id;
///             }
///         },
///     )
///     .build(&Kit::neutral(false), &mut layer);
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[must_use = "build gives the element"]
pub struct RecordPicker<'a> {
    frame: Frame,
    list: &'a Rc<RecordList>,
    draft: &'a RecordDraft,
    chosen: Option<&'a Id>,
    chosen_name: Option<String>,
    status: Option<String>,
    wire: Option<Box<dyn Wire>>,
}

impl<'a> RecordPicker<'a> {
    /// A field with this label for the records of the host.
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        list: &'a Rc<RecordList>,
        draft: &'a RecordDraft,
    ) -> RecordPicker<'a> {
        RecordPicker {
            frame: Frame::new(key, label),
            list,
            draft,
            chosen: None,
            chosen_name: None,
            status: None,
            wire: None,
        }
    }

    frame_setters!();

    /// The chosen record.
    pub fn chosen(mut self, id: Option<&'a Id>) -> Self {
        self.chosen = id;
        self
    }

    /// The name of the chosen record, for a host that searches itself and whose list may not hold
    /// it.
    pub fn chosen_name(mut self, name: impl Into<String>) -> Self {
        self.chosen_name = Some(name.into());
        self
    }

    /// A line of the host in the open list instead of the count, such as "Searching…" or why a
    /// search failed.
    pub fn status(mut self, text: Option<impl Into<String>>) -> Self {
        self.status = text.map(Into::into);
        self
    }

    /// Reports what the user does; `draft` finds the [`RecordDraft`] in the host. Without it the
    /// field is disabled.
    pub fn on_event<S: 'static>(
        mut self,
        draft: fn(&mut S) -> &mut RecordDraft,
        handler: impl Fn(&mut S, RecordEvent, &mut Tx) + 'static,
    ) -> Self {
        self.wire = Some(Box::new(Host {
            draft,
            handler: Rc::new(handler),
        }));
        self
    }

    /// The element; the open list goes into `layer`.
    pub fn build(mut self, kit: &Kit, layer: &mut Vec<El>) -> El {
        let messages = kit.ext::<Messages>();
        let texts = kit.ext::<InputMessages>();
        let wire = self.wire.take().filter(|_| !self.frame.disabled);
        let label = self.frame.shown_label(&messages);
        let parts = Rc::new(Parts {
            key: self.frame.key.clone(),
            list: Rc::clone(self.list),
            chosen: self.chosen.cloned(),
        });
        let open = self.draft.open && wire.is_some();
        let name = self.name().map(|own| effort::name(&own).into_owned());
        let trigger = Select::new::<&str>(format!("{}-value", parts.key), &[])
            .current(name.as_deref())
            .placeholder(texts.list_placeholder.clone())
            .label(label.clone())
            .appearance(SelectAppearance::Field)
            .fill()
            .press_on_return(true)
            .invalid(self.frame.error.is_some())
            .disabled(wire.is_none())
            .trigger(kit);
        let mut popover = Popover::new(parts.key.clone())
            .label(label)
            .placement(Placement::BottomStart)
            .padding(0.0)
            .open(open);
        let trigger = match &wire {
            Some(wire) => wire.trigger(trigger, &parts).expanded(open),
            None => trigger,
        };
        popover = popover.trigger(trigger.w_full());
        if let Some(wire) = wire.as_deref().filter(|_| open) {
            let width = width(kit, self.list.columns().len());
            let body = self.body(kit, &texts, &parts, wire, width);
            popover = wire.popover(popover).width(width.0).child(body);
        }
        let mut control = row()
            .w_full()
            .items_center()
            .gap(measures(kit).space.control)
            .child(col().grow(1.0).min_w(0.0).child(popover.build(kit, layer)));
        if let (Some(wire), Some(name), false) = (&wire, name, self.frame.required) {
            let help = fill(&messages.tag_remove, &[("tag", &name)]);
            let clear = IconButton::new(kit.glyph.close)
                .variant(IconButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .help(help)
                .press_on_return(true)
                .on_press(wire.clear(&parts));
            control = control.child(clear.build(kit).key(format!("{}/clear", parts.key)));
        }
        self.frame.wrap(kit, &messages, None, control)
    }

    /// What the closed field shows: the first value of the record with the second beside it.
    fn name(&self) -> Option<String> {
        let id = self.chosen?;
        self.chosen_name.clone().or_else(|| {
            let record = self.list.record(id)?;
            let values = record.values.iter().take(2);
            let values: Vec<&str> = values
                .map(String::as_str)
                .filter(|v| !v.is_empty())
                .collect();
            Some(values.join(", "))
        })
    }

    /// The search, the headings, the records and the count.
    fn body(
        &self,
        kit: &Kit,
        texts: &InputMessages,
        parts: &Rc<Parts>,
        wire: &dyn Wire,
        (_, stacked): (f32, bool),
    ) -> El {
        let layout = measures(kit);
        let found = self.draft.found(self.list);
        let active = found.get(self.draft.active.min(found.len().saturating_sub(1)));
        let active = active.copied();
        let input = TextInput::new(&self.draft.search)
            .width(None)
            .leading_icon(kit.glyph.search)
            .label(texts.record_search.clone())
            .placeholder(texts.record_search.clone())
            .active_descendant(active.map(|at| parts.row(at)));
        let input = wire.search(input, parts).build(kit);
        let line = Line {
            stacked,
            height: line_height(kit, stacked),
        };
        let mut body = col()
            .w_full()
            .gap(layout.space.control)
            .padding(layout.space.related);
        body = body.child(input.key(format!("{}/search", parts.key)));
        if !stacked {
            body = body.child(headings(kit, self.list).pt(measures(kit).space.control));
        }
        body = body.child(self.records(kit, texts, parts, wire, &found, active, line));
        let counts = [
            ("count", &*found.len().to_string()),
            ("total", &*self.list.total().to_string()),
        ];
        let count = self.status.clone();
        let count = count.unwrap_or_else(|| fill(&texts.record_count, &counts));
        body.child(
            text(count)
                .readable(kit)
                .key(format!("{}/count", parts.key))
                .role("status")
                .font(caption(kit))
                .color(kit.c.text_muted)
                .px(layout.space.related),
        )
    }

    #[allow(clippy::too_many_arguments, reason = "the parts of one open list")]
    fn records(
        &self,
        kit: &Kit,
        texts: &InputMessages,
        parts: &Rc<Parts>,
        wire: &dyn Wire,
        found: &Rc<[usize]>,
        active: Option<usize>,
        line: Line,
    ) -> El {
        let shown = found.len().clamp(1, ROWS_SHOWN);
        let list = col()
            .key(format!("{}/list", parts.key))
            .role("listbox")
            .label(self.frame.label.clone())
            .w_full()
            .h(line.height * shown as f32)
            .scroll(ScrollSpec {
                stick_bottom: false,
            });
        if found.is_empty() {
            let none = text(texts.record_none.clone())
                .readable(kit)
                .font(kit.ty.body)
                .color(kit.c.text_muted);
            return list
                .items_center()
                .justify_center()
                .child(none.key(format!("{}/none", parts.key)));
        }
        let presses = wire.chooser(parts);
        let (kit_of_rows, own) = (kit.clone(), Rc::clone(parts));
        let row: RowOf = Rc::new(move |at| {
            let Some(record) = own.list.records().get(at) else {
                return col();
            };
            let marks = Marks {
                active: active == Some(at),
                chosen: own.chosen.as_ref() == Some(&record.id),
            };
            let el = record_line(&kit_of_rows, &own.list, record, marks, line);
            let el = el.key(own.row(at));
            if record.disabled {
                el.disabled(true)
            } else {
                el.on_press(presses(at))
            }
        });
        list.child(wire.rows(col().w_full(), Rc::clone(found), line.height, parts, row))
    }
}

#[derive(Clone, Copy)]
struct Line {
    /// Whether the values of a record stand below each other.
    stacked: bool,
    height: f32,
}

#[derive(Clone, Copy)]
struct Marks {
    /// The keys act on it.
    active: bool,
    chosen: bool,
}

/// The width of the open list for so many columns, and whether that is too narrow for them.
fn width(kit: &Kit, columns: usize) -> (f32, bool) {
    let layout = measures(kit);
    let least = layout.size.reading / COLUMNS_ACROSS;
    let wanted = (least * columns as f32).clamp(layout.size.reading / 2.0, layout.size.reading);
    let window = rune::memo::window_size().map_or(f32::INFINITY, |(w, _)| w);
    let room = window - 2.0 * layout.size.gutter;
    (wanted.min(room), least * columns as f32 > room)
}

fn line_height(kit: &Kit, stacked: bool) -> f32 {
    let layout = measures(kit);
    let mut lines = kit.ty.body.line_height;
    if stacked {
        lines += kit.ty.small.line_height;
    }
    layout.size.row.max(lines + 2.0 * layout.space.control)
}

/// A place in a row with the width of its column.
fn cell(share: f32) -> El {
    col().w(0.0).grow(share).min_w(0.0)
}

fn line_frame(kit: &Kit) -> El {
    let layout = measures(kit);
    row()
        .w_full()
        .items_center()
        .gap(layout.space.related)
        .px(layout.space.related)
}

/// The place of the mark of the chosen record, empty in other rows and in the headings.
fn mark(kit: &Kit, chosen: bool) -> El {
    let size = measures(kit).icon.regular;
    let mark = row().w(size).h(size);
    if chosen {
        mark.child(icon(kit.glyph.check, size).color(kit.c.icon_accent))
    } else {
        mark
    }
}

/// The names of the columns. A screen reader hears them with each record instead.
fn headings(kit: &Kit, list: &RecordList) -> El {
    let cells = list.columns().iter().map(|column| {
        let name = text(effort::name(&column.label))
            .readable(kit)
            .font(caption(kit))
            .color(kit.c.text_muted)
            .truncate();
        let cell = cell(column.share).child(name);
        if column.at_end {
            cell.items_end()
        } else {
            cell
        }
    });
    line_frame(kit)
        .a11y_hidden()
        .children(cells.collect::<Vec<_>>())
        .child(mark(kit, false))
}

/// The values after the first one with the names of their columns.
fn details(list: &RecordList, record: &Record) -> String {
    let named = list.columns().iter().zip(&record.values).skip(1);
    let named = named.filter(|(_, value)| !value.is_empty());
    let named = named.map(|(column, value)| format!("{}: {value}", column.label));
    named.collect::<Vec<_>>().join(", ")
}

fn record_line(kit: &Kit, list: &RecordList, record: &Record, marks: Marks, line: Line) -> El {
    let layout = measures(kit);
    let details = details(list, record);
    let (strong, plain) = if record.disabled {
        (kit.c.text_muted, kit.c.text_muted)
    } else {
        (kit.c.text_strong, kit.c.text_base)
    };
    let mut out = line_frame(kit);
    if line.stacked {
        let name = text(effort::name(record.name()))
            .readable(kit)
            .font(kit.ty.body)
            .color(strong);
        let more = text(effort::name(&details))
            .readable(kit)
            .font(kit.ty.small);
        out = out.child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .child(name.truncate())
                .child(more.color(kit.c.text_muted).truncate()),
        );
    } else {
        for (at, (column, value)) in list.columns().iter().zip(&record.values).enumerate() {
            let ink = if at == 0 { strong } else { plain };
            let value = text(effort::name(value))
                .readable(kit)
                .font(kit.ty.body)
                .color(ink)
                .truncate();
            let cell = cell(column.share).child(value);
            out = out.child(if column.at_end {
                cell.items_end()
            } else {
                cell
            });
        }
    }
    out = out
        .h(line.height)
        .radius(layout.shape.control)
        .role("option")
        .label(record.name().to_owned())
        .description(details)
        .checked(marks.chosen)
        .focusable(false)
        .preserve_focus_on_press(true)
        .child(mark(kit, marks.chosen));
    if marks.active {
        out = out.fill(kit.c.hover);
    }
    out
}

/// The records of the story. They are made here because `view.stories` may not use `model.form`.
#[cfg(feature = "stories")]
pub(in crate::view) fn story_records(kit: &Kit) -> El {
    use crate::model::form::RecordColumn;
    let columns = vec![
        RecordColumn::new("Name").share(2.0),
        RecordColumn::new("City"),
        RecordColumn::new("Number").at_end(),
    ];
    let records = [
        ["Alder Tools", "Bern", "4711"],
        ["Birch Paper", "Oslo", "4712"],
        ["Cedar Homes", "Bern", "4713"],
    ];
    let records = records.map(|values| Record::new(values[2], values));
    let Ok(list) = RecordList::new(columns, records.into()) else {
        return col();
    };
    let line = Line {
        stacked: false,
        height: line_height(kit, false),
    };
    let layout = measures(kit);
    let rows = list.records().iter().enumerate().map(|(at, record)| {
        let marks = Marks {
            active: at == 0,
            chosen: at == 2,
        };
        record_line(kit, &list, record, marks, line)
    });
    let rows = col()
        .role("listbox")
        .label("Customer")
        .w_full()
        .children(rows.collect::<Vec<_>>());
    let open = col()
        .w(layout.size.reading / 2.0)
        .gap(layout.space.control)
        .child(headings(kit, &list))
        .child(rows);
    let chosen = Id::new("4713");
    let list = Rc::new(list);
    let draft = RecordDraft::default();
    let closed = RecordPicker::new("customer", "Customer", &list, &draft).chosen(Some(&chosen));
    col()
        .gap(layout.space.group)
        .child(closed.build(kit, &mut Vec::new()))
        .child(open)
}
