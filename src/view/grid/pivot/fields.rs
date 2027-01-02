//! [`PivotFields`]: the lists of fields on rows, columns and values, by pointer and keyboard.

use crate::view::tokens::Readable;
use std::cell::RefCell;
use std::rc::Rc;

use rune::{
    DragPayload, El, PayloadHover, PayloadHoverPhase, PointerEvent, Tx, TxHandler, col, el, row,
    text,
};
use rune_kit::{IconButton, IconButtonVariant, Kit, glyphs};

use super::cells::measure_title;
use super::state::{Aim, Held, PivotEvent, PivotState};
use super::surface::Link;
use crate::model::base::effort::Room;
use crate::model::base::{Id, ModelError};
use crate::model::grid::{
    Aggregate, Editor, Filter, PivotAggregate, PivotAxis, PivotLayout, PivotOrder, PivotPlace,
    RowSource,
};
use crate::view::messages::{GridTexts, Messages, fill};
use crate::view::patterns::signs;
use crate::view::tokens::{GridTokens, caption, measures, text_roles};

/// What a drag carries, and from which pivot.
pub(super) struct Dragged {
    pub(super) pivot: String,
    pub(super) held: Held,
}

/// The lists that arrange a [`super::PivotView`] of the same state: every change is possible by
/// dragging and by a menu.
#[must_use = "build gives the element"]
pub struct PivotFields<S, R> {
    pub(super) link: Link<S, R>,
    foldable: bool,
}

/// What building the lists needs.
pub(super) struct Draw<'a> {
    pub(super) state: &'a PivotState,
    /// Shared with what draws a field that the pointer carries.
    pub(super) kit: Rc<Kit>,
    pub(super) messages: Messages,
    pub(super) texts: GridTexts,
    room: Room,
    /// The open menu, which stands above the lists.
    pub(super) layer: RefCell<Vec<El>>,
}

impl Draw<'_> {
    pub(super) fn title(&self, column: &Id) -> String {
        let spec = self.state.columns().iter().find(|c| c.id == *column);
        spec.map_or_else(String::new, |c| c.title.clone())
    }

    /// The summary that a column gets as a measure: that of the grid, a sum of numbers, or else a
    /// count.
    pub(super) fn usual(&self, column: &Id) -> PivotAggregate {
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

    pub(super) fn key(&self, part: &str) -> String {
        format!("{}/fields/{part}", self.state.key)
    }

    pub(super) fn measure(&self, at: usize) -> String {
        let measure = self.state.layout().measures.get(at);
        measure.map_or_else(String::new, |m| {
            measure_title(&self.messages, &self.title(&m.column), m.aggregate)
        })
    }

    pub(super) fn order_words(&self, order: PivotOrder) -> String {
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

/// Puts what was dragged into the gap before the entry `gap` of a list, or at its end.
fn put(
    layout: &mut PivotLayout,
    held: &Held,
    to: PivotPlace,
    gap: Option<usize>,
    usual: PivotAggregate,
) -> bool {
    // What leaves a place above the gap moves the gap up by one.
    let without = |from: Option<usize>| match (gap, from) {
        (Some(gap), Some(from)) if from < gap => Some(gap - 1),
        _ => gap,
    };
    let column = match held {
        Held::Field(column) => column,
        Held::Measure(measure) => &measure.column,
    };
    let list = match to {
        PivotPlace::Rows => layout.rows.as_slice(),
        PivotPlace::Columns => layout.columns.as_slice(),
        PivotPlace::Values | PivotPlace::Unused => &[],
    };
    let gap_in_list = without(list.iter().position(|field| field.column == *column));
    let Held::Measure(measure) = held else {
        return layout.place(column, to, gap_in_list, usual);
    };
    // The host can have set another layout since the drag began.
    let Some(from) = layout.measures.iter().position(|m| m == measure) else {
        return false;
    };
    if to == PivotPlace::Values {
        let last = layout.measures.len() - 1;
        layout.move_measure(from, without(Some(from)).unwrap_or(last).min(last))
    } else {
        layout.take_measure(from, to, gap_in_list)
    }
}

impl<S: 'static, R: RowSource + 'static> Link<S, R> {
    /// Changes the layout, computes its pivot and reports it. What the model refuses changes
    /// nothing and reports nothing.
    pub(super) fn change(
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
                    tx.focus(focus, tx.by_keys());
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
            foldable: false,
        }
    }

    /// Reports each change, as the view does.
    pub fn on_event(mut self, f: impl Fn(&mut S, PivotEvent, &mut Tx) + 'static) -> Self {
        self.link.emit = Some(Rc::new(f));
        self
    }

    /// Whether a button folds the lists away, so that the table gets their room; off unless turned
    /// on. Folded, only the button stays: give the lists a width of their own only while
    /// [`PivotState::fields_shown`] says so.
    pub fn foldable(mut self, on: bool) -> Self {
        self.foldable = on;
        self
    }

    /// The element.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let state = (self.link.get)(s);
        let draw = Draw {
            state,
            kit: Rc::new(kit.clone()),
            messages: (*kit.ext::<Messages>()).clone(),
            texts: (*kit.ext::<GridTexts>()).clone(),
            room: Room::new(),
            layer: RefCell::default(),
        };
        let layout = measures(kit);
        let mut root = col()
            .key(draw.key("all"))
            .role("group")
            .label(draw.messages.pivot_fields.clone())
            .gap(layout.space.group);
        if self.foldable {
            root = root.child(self.fold(&draw));
            if !state.fields_shown() {
                return root;
            }
        }
        if let Some(refused) = &state.refused {
            let words = match refused {
                ModelError::Overflow => &draw.messages.pivot_overflow,
                _ => &draw.messages.pivot_limit,
            };
            root = root.child(
                text(words.clone())
                    .readable(kit)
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
        root.children(draw.layer.into_inner())
    }

    /// The title of the lists with the button that folds them away, or the button alone.
    fn fold(&self, draw: &Draw<'_>) -> El {
        let (kit, shown) = (&draw.kit, draw.state.fields_shown());
        let name = if shown {
            &draw.texts.pivot_hide
        } else {
            &draw.texts.pivot_show
        };
        let link = self.link.clone();
        let button = IconButton::new(&signs::SIDE_PANEL)
            .variant(IconButtonVariant::GhostMuted)
            .press_on_return(true)
            .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                (link.get_mut)(s).show_fields(!shown);
                link.send(s, PivotEvent::FieldsShown(!shown), tx);
            }))
            .build(kit)
            .key(draw.key("fold"))
            .label(name.clone())
            .help(name.clone())
            .expanded(shown);
        // The same frame in both states, so that the button keeps the focus.
        let line = row().items_center();
        if !shown {
            return line.child(button);
        }
        let roles = text_roles(kit);
        let title = text(draw.texts.pivot_arrange.clone())
            .readable(kit)
            .font(roles.style(roles.h5))
            .color(kit.c.text_base);
        line.child(title).child(el().grow(1.0)).child(button)
    }

    /// A titled list that takes what is dropped on it. While something is carried, each list that
    /// takes it stands out, and most the one below the pointer.
    fn section(
        &self,
        draw: &Draw<'_>,
        part: &str,
        title: &str,
        place: Option<PivotPlace>,
        lines: Vec<El>,
    ) -> El {
        let (state, kit, layout) = (draw.state, &draw.kit, measures(&draw.kit));
        let count = lines.len();
        let heading = text(title.to_owned())
            .readable(kit)
            .font(caption(kit))
            .color(kit.ext::<GridTokens>().header_text);
        let mut section = col()
            .key(draw.key(part))
            .role("group")
            .label(title.to_owned())
            .padding(layout.space.related)
            .radius(layout.shape.control)
            .child(heading)
            .children(lines);
        let Some(place) = place else {
            return section
                .fill(kit.c.bg_base)
                .border(layout.shape.line, kit.c.border_muted);
        };
        // A field that is not used has nowhere to go in the list of those.
        let ordered = place != PivotPlace::Unused;
        let used = |held: &Held| match held {
            Held::Field(column) => {
                let layout = state.layout();
                let mut all = layout.rows.iter().chain(&layout.columns);
                all.any(|f| f.column == *column)
            }
            Held::Measure(_) => true,
        };
        let takes = state.held.as_ref().is_some_and(|h| ordered || used(h));
        let aim = state.aim.as_ref().filter(|aim| takes && aim.to == place);
        if count == 0 && ordered {
            section = section.child(vacant(draw, aim.is_some()));
        } else {
            let last = aim.is_some_and(|aim| ordered && aim.gap.is_none_or(|gap| gap >= count));
            section = section.child(slot(kit, last));
        }
        let (fill, line, edge) = match (aim, takes) {
            (Some(_), _) => (kit.c.info.bg, layout.shape.line_strong, kit.c.info.icon),
            (None, true) => (kit.c.bg_base, layout.shape.line, kit.c.info.icon),
            (None, false) => (kit.c.bg_base, layout.shape.line, kit.c.border_muted),
        };
        self.takes(
            draw,
            section.fill(fill).border(line, edge),
            part,
            place,
            None,
        )
    }

    /// Lets the element take what is carried into `place`: into the gap above or below the entry
    /// `at`, by the half that the pointer is over, or at the end of the list.
    pub(super) fn takes(
        &self,
        draw: &Draw<'_>,
        element: El,
        part: &str,
        place: PivotPlace,
        at: Option<usize>,
    ) -> El {
        let own = draw.state.key.clone();
        let usual: Vec<(Id, PivotAggregate)> = draw
            .state
            .columns()
            .iter()
            .map(|c| (c.id.clone(), draw.usual(&c.id)))
            .collect();
        let gap = move |point: PointerEvent| at.map(|at| at + usize::from(point.y > point.h / 2.0));
        let (pivot, over, by) = (own.clone(), self.link.clone(), part.to_owned());
        let link = self.link.clone();
        element
            .accepts_payload(move |_: &S, payload: &DragPayload| {
                payload
                    .downcast_ref::<Dragged>()
                    .is_some_and(|d| d.pivot == pivot)
            })
            .on_payload_hover(move |s: &mut S, hover: &PayloadHover, tx: &mut Tx| {
                let state = (over.get_mut)(s);
                let point = hover
                    .point()
                    .filter(|_| hover.phase() != PayloadHoverPhase::Leave);
                if let Some(point) = point {
                    let aim = Some(Aim {
                        by: by.clone(),
                        to: place,
                        gap: gap(point),
                    });
                    if aim == state.aim {
                        tx.live_only();
                    }
                    state.aim = aim;
                } else if state.aim.as_ref().is_some_and(|aim| aim.by == by) {
                    // Only while no other list has taken over.
                    state.aim = None;
                }
            })
            .on_payload_drop(
                move |s: &mut S, payload: &DragPayload, point: PointerEvent, tx: &mut Tx| {
                    let Some(dragged) =
                        payload.downcast_ref::<Dragged>().filter(|d| d.pivot == own)
                    else {
                        return;
                    };
                    let count = match &dragged.held {
                        Held::Field(column) => usual.iter().find(|(id, _)| id == column),
                        Held::Measure(_) => None,
                    };
                    let aggregate = count.map_or(PivotAggregate::Sum, |(_, a)| *a);
                    let (held, to) = (dragged.held.clone(), gap(point));
                    link.change(s, None, |l| put(l, &held, place, to, aggregate), tx);
                },
            )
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
            let link = self.link.clone();
            let button = IconButton::new(&glyphs::CLOSE)
                .variant(IconButtonVariant::GhostMuted)
                .press_on_return(true)
                .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                    let Edit { focus, apply } = &remove;
                    link.change(s, Some(focus.clone()), |l| apply(l), tx);
                }))
                .build(&draw.kit)
                .key(draw.key(&format!("filter/{at}/remove")))
                .label(name.clone())
                .help(name);
            let words = text(draw.room.line(words))
                .readable(&draw.kit)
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

/// The room above a line, with a mark in it where a dropped field would go. The room is always
/// there, so nothing moves away below the pointer.
pub(super) fn slot(kit: &Kit, marked: bool) -> El {
    let layout = measures(kit);
    let room = col().w_full().h(layout.space.related).justify_center();
    if !marked {
        return room;
    }
    let thick = 2.0 * layout.shape.line_strong;
    room.child(el().w_full().h(thick).radius(thick).fill(kit.c.info.icon))
}

/// What an empty list shows: that a field can go there.
fn vacant(draw: &Draw<'_>, aimed: bool) -> El {
    let layout = measures(&draw.kit);
    let color = if aimed {
        draw.kit.c.text_base
    } else {
        draw.kit.c.text_muted
    };
    let words = text(draw.texts.pivot_drop.clone())
        .readable(&draw.kit)
        .font(caption(&draw.kit))
        .color(color);
    row().items_center().min_h(layout.size.row).child(words)
}

/// A change of the layout that a menu makes, and the element to focus after it.
pub(super) struct Edit {
    pub(super) focus: String,
    pub(super) apply: Box<dyn Fn(&mut PivotLayout) -> bool>,
}

impl Edit {
    pub(super) fn new(focus: String, apply: impl Fn(&mut PivotLayout) -> bool + 'static) -> Edit {
        Edit {
            focus,
            apply: Box::new(apply),
        }
    }
}
