//! [`PivotFields`]: the lists of fields on rows, columns and values, by pointer and keyboard.

use std::rc::Rc;

use rune::{DragPayload, El, Icon, PointerEvent, Tx, TxHandler, col, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, IconButton, IconButtonVariant, Kit, glyphs};

use super::cells::{measure_title, summary};
use super::state::{PivotEvent, PivotState};
use super::surface::Link;
use crate::model::base::effort::Room;
use crate::model::base::{Id, ModelError};
use crate::model::grid::{
    Aggregate, Editor, Filter, PivotAggregate, PivotAxis, PivotLayout, PivotOrder, PivotPlace,
    RowSource,
};
use crate::view::messages::{Messages, fill};
use crate::view::patterns::signs;
use crate::view::tokens::{GridTokens, caption, measures};

/// What a button shows.
enum Face<'a> {
    Sign(&'static Icon),
    Words(&'a str),
}

/// What is dragged: a field or a measure of one pivot.
#[derive(Clone, Debug)]
enum Item {
    Field(Id),
    Measure(usize),
}

struct Dragged {
    pivot: String,
    item: Item,
}

/// The lists that arrange a [`super::PivotView`] of the same state: every change is possible by a
/// button and by dragging.
#[must_use = "build gives the element"]
pub struct PivotFields<S, R> {
    link: Link<S, R>,
}

/// What building the lists needs.
struct Draw<'a> {
    state: &'a PivotState,
    kit: &'a Kit,
    messages: Messages,
    room: Room,
}

impl Draw<'_> {
    fn title(&self, column: &Id) -> String {
        let spec = self.state.columns().iter().find(|c| c.id == *column);
        spec.map_or_else(String::new, |c| c.title.clone())
    }

    /// The summary that a column gets as a measure: that of the grid, a sum of numbers, or else a
    /// count.
    fn usual(&self, column: &Id) -> PivotAggregate {
        let spec = self.state.columns().iter().find(|c| c.id == *column);
        match spec.and_then(|c| c.aggregate) {
            Some(Aggregate::Count) => PivotAggregate::Count,
            Some(Aggregate::Sum) => PivotAggregate::Sum,
            Some(Aggregate::Min) => PivotAggregate::Min,
            Some(Aggregate::Max) => PivotAggregate::Max,
            Some(Aggregate::Mean) => PivotAggregate::Mean,
            None => match spec.and_then(|c| c.editor) {
                Some(Editor::Integer | Editor::Decimal | Editor::Float) => PivotAggregate::Sum,
                _ => PivotAggregate::Count,
            },
        }
    }

    fn key(&self, part: &str) -> String {
        format!("{}/fields/{part}", self.state.key)
    }

    fn measure(&self, at: usize) -> String {
        let measure = self.state.layout().measures.get(at);
        measure.map_or_else(String::new, |m| {
            measure_title(&self.messages, &self.title(&m.column), m.aggregate)
        })
    }

    fn order_words(&self, order: PivotOrder) -> String {
        let way = if order.descending {
            &self.messages.pivot_descending
        } else {
            &self.messages.pivot_ascending
        };
        order.measure.map_or_else(
            || way.clone(),
            |m| {
                let values = [("measure", self.measure(m)), ("order", way.clone())];
                let values = values.each_ref().map(|(k, v)| (*k, v.as_str()));
                fill(&self.messages.pivot_order_by, &values)
            },
        )
    }
}

/// The order after this one: by value up and down, then by each measure up and down.
fn next_order(order: PivotOrder, measures: usize) -> PivotOrder {
    if !order.descending {
        return PivotOrder {
            descending: true,
            ..order
        };
    }
    let next = order.measure.map_or(0, |m| m + 1);
    PivotOrder {
        measure: (next < measures).then_some(next),
        descending: false,
    }
}

/// Puts what was dragged into a list, before the entry at `at` or at its end.
fn put(
    layout: &mut PivotLayout,
    item: &Item,
    to: PivotPlace,
    at: Option<usize>,
    usual: PivotAggregate,
) -> bool {
    match item {
        Item::Field(column) => layout.place(column, to, at, usual),
        Item::Measure(from) if to == PivotPlace::Values => {
            let last = layout.measures.len().saturating_sub(1);
            layout.move_measure(*from, at.unwrap_or(last))
        }
        Item::Measure(from) => layout.take_measure(*from, to, at),
    }
}

impl<S: 'static, R: RowSource + 'static> Link<S, R> {
    /// Changes the layout, computes its pivot and reports it. What the model refuses changes
    /// nothing and reports nothing.
    fn change(
        &self,
        s: &mut S,
        focus: Option<String>,
        edit: impl FnOnce(&mut PivotLayout) -> bool,
        tx: &mut Tx,
    ) {
        let state = (self.get)(s);
        let mut layout = state.layout().clone();
        if !edit(&mut layout) {
            return;
        }
        let computed: Result<_, ModelError> = state.compute(&layout, (self.source)(s));
        match computed {
            Ok(pivot) => {
                (self.get_mut)(s).adopt(layout.clone(), pivot);
                if let Some(focus) = focus {
                    tx.focus(focus, true);
                }
                self.send(s, PivotEvent::LayoutChanged(layout), tx);
            }
            Err(error) => (self.get_mut)(s).refused = Some(error),
        }
    }
}

impl<S: 'static, R: RowSource + 'static> PivotFields<S, R> {
    /// The lists of the pivot whose state and rows these functions find.
    pub fn new(
        get: impl Fn(&S) -> &PivotState + 'static,
        get_mut: impl Fn(&mut S) -> &mut PivotState + 'static,
        source: impl Fn(&S) -> &R + 'static,
    ) -> PivotFields<S, R> {
        PivotFields {
            link: Link::new(get, get_mut, source),
        }
    }

    /// Reports each change, as the view does.
    pub fn on_event(mut self, f: impl Fn(&mut S, PivotEvent, &mut Tx) + 'static) -> Self {
        self.link.emit = Some(Rc::new(f));
        self
    }

    /// The element.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let state = (self.link.get)(s);
        let draw = Draw {
            state,
            kit,
            messages: (*kit.ext::<Messages>()).clone(),
            room: Room::new(),
        };
        let layout = measures(kit);
        let mut root = col()
            .key(draw.key("all"))
            .role("group")
            .label(draw.messages.pivot_fields.clone())
            .gap(layout.space.group);
        if let Some(refused) = &state.refused {
            let words = match refused {
                ModelError::Overflow => &draw.messages.pivot_overflow,
                _ => &draw.messages.pivot_limit,
            };
            root = root.child(
                text(words.clone())
                    .key(draw.key("notice"))
                    .role("alert")
                    .font(caption(kit))
                    .color(kit.c.danger.fg),
            );
        }
        let messages = &draw.messages;
        let rows = self.axis(&draw, PivotAxis::Rows);
        let columns = self.axis(&draw, PivotAxis::Columns);
        let parts = [
            ("rows", &messages.pivot_rows, Some(PivotPlace::Rows), rows),
            (
                "columns",
                &messages.pivot_columns,
                Some(PivotPlace::Columns),
                columns,
            ),
            (
                "values",
                &messages.pivot_values,
                Some(PivotPlace::Values),
                self.values(&draw),
            ),
            (
                "unused",
                &messages.pivot_fields,
                Some(PivotPlace::Unused),
                self.unused(&draw),
            ),
        ];
        for (part, title, place, lines) in parts {
            root = root.child(self.section(&draw, part, title, place, lines));
        }
        let filters = self.filters(&draw);
        if !filters.is_empty() {
            let title = &messages.pivot_filters;
            root = root.child(self.section(&draw, "filters", title, None, filters));
        }
        root
    }

    /// A titled list that takes what is dropped on it.
    fn section(
        &self,
        draw: &Draw<'_>,
        part: &str,
        title: &str,
        place: Option<PivotPlace>,
        lines: Vec<El>,
    ) -> El {
        let layout = measures(draw.kit);
        let heading = text(title.to_owned())
            .font(caption(draw.kit))
            .color(draw.kit.ext::<GridTokens>().header_text);
        let section = col()
            .key(draw.key(part))
            .role("group")
            .label(title.to_owned())
            .gap(layout.space.control)
            .padding(layout.space.related)
            .fill(draw.kit.c.bg_base)
            .border(layout.shape.line, draw.kit.c.border_muted)
            .radius(layout.shape.control)
            .child(heading)
            .children(lines);
        match place {
            Some(place) => self.takes(draw, section, place, None),
            None => section,
        }
    }

    /// Lets the element take a dragged field or measure into `place`, before the entry at `at`.
    fn takes(&self, draw: &Draw<'_>, element: El, place: PivotPlace, at: Option<usize>) -> El {
        let link = self.link.clone();
        let own = draw.state.key.clone();
        let usual: Vec<(Id, PivotAggregate)> = draw
            .state
            .columns()
            .iter()
            .map(|c| (c.id.clone(), draw.usual(&c.id)))
            .collect();
        let pivot = own.clone();
        element
            .accepts_payload(move |_: &S, payload: &DragPayload| {
                payload
                    .downcast_ref::<Dragged>()
                    .is_some_and(|d| d.pivot == pivot)
            })
            .on_payload_drop(
                move |s: &mut S, payload: &DragPayload, _: PointerEvent, tx: &mut Tx| {
                    let Some(dragged) =
                        payload.downcast_ref::<Dragged>().filter(|d| d.pivot == own)
                    else {
                        return;
                    };
                    let count = match &dragged.item {
                        Item::Field(column) => usual.iter().find(|(id, _)| id == column),
                        Item::Measure(_) => None,
                    };
                    let aggregate = count.map_or(PivotAggregate::Sum, |(_, a)| *a);
                    let item = dragged.item.clone();
                    link.change(s, None, |l| put(l, &item, place, at, aggregate), tx);
                },
            )
    }

    /// A button of a line: its sign, its name and the change it makes. Disabled without one.
    fn button(
        &self,
        draw: &Draw<'_>,
        face: Face<'_>,
        name: String,
        key: String,
        edit: Option<Edit>,
    ) -> El {
        let press = edit.map(|Edit { focus, apply }| {
            let link = self.link.clone();
            TxHandler::new(move |s: &mut S, tx| {
                link.change(s, Some(focus.clone()), |l| apply(l), tx);
            })
        });
        let button = match face {
            Face::Sign(sign) => {
                let button = IconButton::new(sign)
                    .variant(IconButtonVariant::GhostMuted)
                    .press_on_return(true);
                match press {
                    Some(press) => button.on_press(press),
                    None => button.disabled(true),
                }
                .build(draw.kit)
            }
            Face::Words(words) => {
                let button = Button::new(words)
                    .variant(ButtonVariant::Ghost)
                    .control_size(ControlSize::Small)
                    .press_on_return(true);
                match press {
                    Some(press) => button.on_press(press),
                    None => button.disabled(true),
                }
                .build(draw.kit)
            }
        };
        button.key(key).label(name)
    }

    /// A line with the name of a field, which can be dragged, and its buttons.
    fn line(&self, draw: &Draw<'_>, key: &str, name: String, item: Item, buttons: Vec<El>) -> El {
        let layout = measures(draw.kit);
        let pivot = draw.state.key.clone();
        let words = text(name.clone())
            .font(draw.kit.ty.ui)
            .color(draw.kit.c.text_base)
            .single_line()
            .truncate()
            .min_w(0.0);
        let handle = row()
            .key(draw.key(&format!("{key}/handle")))
            .items_center()
            .h(layout.size.row)
            .px(layout.space.control)
            .grow(1.0)
            .min_w(0.0)
            .fill(draw.kit.c.layer_01)
            .radius(layout.shape.control)
            .drag_preview_label(name)
            .on_drag_payload(move |_: &S| {
                Some(DragPayload::new(Dragged {
                    pivot: pivot.clone(),
                    item: item.clone(),
                }))
            })
            .child(words);
        row()
            .key(draw.key(key))
            .items_center()
            .gap(layout.space.control)
            .child(handle)
            .child(
                row()
                    .items_center()
                    .gap(layout.space.related)
                    .children(buttons),
            )
    }

    fn axis(&self, draw: &Draw<'_>, axis: PivotAxis) -> Vec<El> {
        let fields = draw.state.layout().fields(axis);
        let measures = draw.state.layout().measures.len();
        let (place, other, sign) = match axis {
            PivotAxis::Rows => (PivotPlace::Rows, PivotPlace::Columns, &signs::RIGHT),
            PivotAxis::Columns => (PivotPlace::Columns, PivotPlace::Rows, &signs::LEFT),
        };
        let lines = fields.iter().enumerate().map(|(at, field)| {
            let column = field.column.clone();
            let title = draw.title(&column);
            let part = format!("field/{}", column.key_part());
            let key = |button: &str| draw.key(&format!("{part}/{button}"));
            let named = |template: &str| fill(template, &[("label", &title)]);
            let step = |to: Option<usize>, focus: &str| {
                to.map(|to| Edit::new(key(focus), move |l| l.move_field(axis, at, to)))
            };
            let order = next_order(field.order, measures);
            let order_name = fill(
                &draw.messages.pivot_order,
                &[("label", &title), ("order", &draw.order_words(field.order))],
            );
            let sort = Edit::new(key("order"), move |l: &mut PivotLayout| {
                let list = match axis {
                    PivotAxis::Rows => &mut l.rows,
                    PivotAxis::Columns => &mut l.columns,
                };
                list.get_mut(at).map(|f| f.order = order).is_some()
            });
            let across_name = if axis == PivotAxis::Rows {
                named(&draw.messages.pivot_to_columns)
            } else {
                named(&draw.messages.pivot_to_rows)
            };
            let id = column.clone();
            let across = Edit::new(key("across"), move |l| {
                l.place(&id, other, None, PivotAggregate::Count)
            });
            let id = column.clone();
            let gone = draw.key(&format!("{part}/rows"));
            let remove = Edit::new(gone, move |l| {
                l.place(&id, PivotPlace::Unused, None, PivotAggregate::Count)
            });
            let way = if field.order.descending {
                &signs::DESCENDING
            } else {
                &signs::ASCENDING
            };
            let buttons = vec![
                self.button(draw, Face::Sign(way), order_name, key("order"), Some(sort)),
                self.button(
                    draw,
                    Face::Sign(&signs::UP),
                    named(&draw.messages.grid_move_earlier),
                    key("earlier"),
                    step(at.checked_sub(1), "earlier"),
                ),
                self.button(
                    draw,
                    Face::Sign(&signs::DOWN),
                    named(&draw.messages.grid_move_later),
                    key("later"),
                    step(Some(at + 1).filter(|&n| n < fields.len()), "later"),
                ),
                self.button(
                    draw,
                    Face::Sign(sign),
                    across_name,
                    key("across"),
                    Some(across),
                ),
                self.button(
                    draw,
                    Face::Sign(&glyphs::CLOSE),
                    named(&draw.messages.pivot_remove),
                    key("remove"),
                    Some(remove),
                ),
            ];
            let line = self.line(draw, &part, title.clone(), Item::Field(column), buttons);
            self.takes(draw, line, place, Some(at))
        });
        lines.collect()
    }

    fn values(&self, draw: &Draw<'_>) -> Vec<El> {
        let all = &draw.state.layout().measures;
        let lines = all.iter().enumerate().map(|(at, measure)| {
            let title = draw.title(&measure.column);
            let name = draw.measure(at);
            let part = format!("value/{at}");
            let key = |button: &str| draw.key(&format!("{part}/{button}"));
            let step = |to: Option<usize>, button: &str| {
                let focus = to.map(|to| draw.key(&format!("value/{to}/{button}")));
                to.zip(focus)
                    .map(|(to, focus)| Edit::new(focus, move |l| l.move_measure(at, to)))
            };
            let named = |template: &str| fill(template, &[("label", &name)]);
            // The next summary of this column that no other measure shows.
            let mut next = measure.aggregate.next();
            while all
                .iter()
                .any(|m| m.column == measure.column && m.aggregate == next)
                && next != measure.aggregate
            {
                next = next.next();
            }
            let change = Edit::new(key("aggregate"), move |l: &mut PivotLayout| {
                let found = l.measures.get_mut(at).filter(|m| m.aggregate != next);
                found.map(|m| m.aggregate = next).is_some()
            });
            let change_name = fill(
                &draw.messages.pivot_aggregate,
                &[
                    ("label", &title),
                    ("aggregate", summary(&draw.messages, measure.aggregate)),
                ],
            );
            let gone = draw.key(&format!("field/{}/values", measure.column.key_part()));
            let remove = Edit::new(gone, move |l| l.take_measure(at, PivotPlace::Unused, None));
            let buttons = vec![
                self.button(
                    draw,
                    Face::Sign(&signs::SUM),
                    change_name,
                    key("aggregate"),
                    Some(change),
                ),
                self.button(
                    draw,
                    Face::Sign(&signs::UP),
                    named(&draw.messages.grid_move_earlier),
                    key("earlier"),
                    step(at.checked_sub(1), "earlier"),
                ),
                self.button(
                    draw,
                    Face::Sign(&signs::DOWN),
                    named(&draw.messages.grid_move_later),
                    key("later"),
                    step(Some(at + 1).filter(|&n| n < all.len()), "later"),
                ),
                self.button(
                    draw,
                    Face::Sign(&glyphs::CLOSE),
                    named(&draw.messages.pivot_remove),
                    key("remove"),
                    Some(remove),
                ),
            ];
            let line = self.line(draw, &part, name.clone(), Item::Measure(at), buttons);
            self.takes(draw, line, PivotPlace::Values, Some(at))
        });
        lines.collect()
    }

    /// The columns that are on neither axis, with a button for each place they can go to.
    fn unused(&self, draw: &Draw<'_>) -> Vec<El> {
        let layout = draw.state.layout();
        let placed = |id: &Id| {
            let mut fields = layout.rows.iter().chain(&layout.columns);
            fields.any(|f| f.column == *id)
        };
        let free = draw.state.columns().iter().filter(|c| !placed(&c.id));
        let lines = free.map(|spec| {
            let column = spec.id.clone();
            let usual = draw.usual(&column);
            let part = format!("field/{}", column.key_part());
            let to = |place: PivotPlace, button: &str, face: Face<'_>, template: &str| {
                let key = draw.key(&format!("{part}/{button}"));
                let focus = match place {
                    PivotPlace::Values => key.clone(),
                    _ => draw.key(&format!("{part}/across")),
                };
                let id = column.clone();
                let edit = Edit::new(focus, move |l| l.place(&id, place, None, usual));
                let name = fill(template, &[("label", &spec.title)]);
                self.button(draw, face, name, key, Some(edit))
            };
            let buttons = vec![
                to(
                    PivotPlace::Rows,
                    "rows",
                    Face::Words(&draw.messages.pivot_rows),
                    &draw.messages.pivot_to_rows,
                ),
                to(
                    PivotPlace::Columns,
                    "columns",
                    Face::Words(&draw.messages.pivot_columns),
                    &draw.messages.pivot_to_columns,
                ),
                to(
                    PivotPlace::Values,
                    "values",
                    Face::Sign(&signs::SUM),
                    &draw.messages.pivot_to_values,
                ),
            ];
            let item = Item::Field(column.clone());
            self.line(draw, &part, spec.title.clone(), item, buttons)
        });
        lines.collect()
    }

    fn filters(&self, draw: &Draw<'_>) -> Vec<El> {
        let filters = draw.state.layout().filters.iter().enumerate();
        let lines = filters.map(|(at, spec)| {
            let title = draw.title(&spec.column);
            let words = match &spec.filter {
                Filter::Is(all) => {
                    let all: Vec<String> = all.iter().map(ToString::to_string).collect();
                    format!("{title}: {}", all.join(", "))
                }
                _ => title.clone(),
            };
            let remove = Edit::new(draw.key("all"), move |l: &mut PivotLayout| {
                let there = at < l.filters.len();
                if there {
                    l.filters.remove(at);
                }
                there
            });
            let name = fill(&draw.messages.pivot_remove_filter, &[("label", &title)]);
            let button = self.button(
                draw,
                Face::Sign(&glyphs::CLOSE),
                name,
                draw.key(&format!("filter/{at}/remove")),
                Some(remove),
            );
            let words = text(draw.room.line(words))
                .font(draw.kit.ty.ui)
                .color(draw.kit.c.text_base)
                .single_line()
                .truncate()
                .grow(1.0)
                .min_w(0.0);
            row()
                .key(draw.key(&format!("filter/{at}")))
                .items_center()
                .child(words)
                .child(button)
        });
        lines.collect()
    }
}

/// A change of the layout that a button makes, and the element to focus after it.
struct Edit {
    focus: String,
    apply: Box<dyn Fn(&mut PivotLayout) -> bool>,
}

impl Edit {
    fn new(focus: String, apply: impl Fn(&mut PivotLayout) -> bool + 'static) -> Edit {
        Edit {
            focus,
            apply: Box::new(apply),
        }
    }
}
