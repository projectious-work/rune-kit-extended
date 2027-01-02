//! The lines of [`PivotFields`]: each names a field, which the pointer can carry to another list, with
//! what can be chosen for it and a menu that does the same by keyboard, touch and assistive
//! technology.

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{
    Cursor, DragPayload, El, Icon, PayloadDragOutcome, Tx, TxHandler, col, icon, row, text,
};
use rune_kit::{
    Button, ButtonVariant, ControlSize, IconButton, IconButtonVariant, Kit, Menu, MenuItem,
    Placement, glyphs,
};

use super::cells::{capital, summary};
use super::fields::{Dragged, Draw, Edit, PivotFields, slot};
use super::state::Held;
use crate::model::base::Id;
use crate::model::grid::{
    Measure, PivotAggregate, PivotAxis, PivotField, PivotLayout, PivotOrder, PivotPlace, RowSource,
};
use crate::view::messages::fill;
use crate::view::patterns::{people, signs};
use crate::view::tokens::{Design, measures};

/// A line of a list: the end of its key, its name, what a drag of it carries, and where it stands.
struct Entry {
    part: String,
    name: String,
    held: Held,
    place: PivotPlace,
    at: usize,
}

/// A choice of a menu.
struct Choice {
    /// The end of its key.
    key: String,
    sign: Option<&'static Icon>,
    words: String,
    /// What assistive technology says, where the words alone leave out the field.
    name: Option<String>,
    /// Whether it is the present one of several; none where it is an action.
    present: Option<bool>,
    /// The change; none where it is not possible now.
    edit: Option<Edit>,
}

/// What opens a menu.
enum Face {
    Sign(&'static Icon),
    Words(String),
}

/// The name of a field with the sign that it can be carried.
fn grip(kit: &Kit, name: String) -> El {
    let layout = measures(kit);
    let words = text(name)
        .readable(kit)
        .font(kit.ty.ui)
        .color(kit.c.text_base)
        .single_line()
        .truncate()
        .min_w(0.0);
    row()
        .items_center()
        .min_h(layout.size.row)
        .gap(layout.space.control)
        .px(layout.space.control)
        .child(icon(&signs::GRIP, layout.icon.small).color(kit.c.icon_muted))
        .child(words)
}

/// A field that the pointer carries: a card above the lists.
fn carried(kit: &Kit, name: String) -> El {
    let layout = measures(kit);
    let card = grip(kit, name)
        .w_full()
        .fill(kit.c.bg_base)
        .radius(layout.shape.control)
        .border(layout.shape.line_strong, kit.c.info.icon);
    kit.elevate(card, &kit.ext::<Design>().level[2].shadow)
}

impl<S: 'static, R: RowSource + 'static> PivotFields<S, R> {
    fn line(&self, draw: &Draw<'_>, entry: Entry, controls: Vec<El>) -> El {
        let Entry {
            part,
            name,
            held,
            place,
            at,
        } = entry;
        let (state, kit) = (draw.state, &draw.kit);
        let layout = measures(kit);
        let (pivot, carries) = (state.key.clone(), held.clone());
        let (start, end, begun) = (self.link.clone(), self.link.clone(), held.clone());
        let (look, shown) = (Rc::clone(kit), name.clone());
        let handle = grip(kit, name)
            .key(draw.key(&format!("{part}/handle")))
            .grow(1.0)
            .min_w(0.0)
            .cursor(Cursor::Grab)
            .on_drag_payload(move |_: &S| {
                Some(DragPayload::new(Dragged {
                    pivot: pivot.clone(),
                    held: carries.clone(),
                }))
            })
            .drag_preview(move |_: &S| carried(&look, shown.clone()))
            .drag_preview_opacity(1.0)
            .on_payload_drag_start(move |s: &mut S, _: &DragPayload, _: &mut Tx| {
                let state = (start.get_mut)(s);
                (state.held, state.menu) = (Some(begun.clone()), None);
            })
            .on_payload_drag_end(move |s: &mut S, _: PayloadDragOutcome, _: &mut Tx| {
                let state = (end.get_mut)(s);
                (state.held, state.aim) = (None, None);
            });
        let mut card = row()
            .key(draw.key(&part))
            .w_full()
            .items_center()
            .fill(kit.c.layer_01)
            .radius(layout.shape.control)
            .child(handle)
            .child(
                row()
                    .items_center()
                    .gap(layout.space.related)
                    .children(self.others(draw, &held))
                    .children(controls),
            );
        if state.held.as_ref() == Some(&held) {
            card = card.opacity(kit.ext::<Design>().state.disabled_opacity);
        }
        let ordered = place != PivotPlace::Unused;
        let aim = state.aim.as_ref().filter(|aim| ordered && aim.to == place);
        let marked = aim.is_some_and(|aim| aim.gap == Some(at));
        // The room above belongs to the line, so the pointer is never between two of them.
        let line = col()
            .key(draw.key(&format!("{part}/line")))
            .w_full()
            .child(slot(kit, marked))
            .child(card);
        self.takes(draw, line, &part, place, ordered.then_some(at))
    }

    /// The signs of the others who are at a line.
    fn others(&self, draw: &Draw<'_>, held: &Held) -> Option<El> {
        let state = draw.state;
        let (column, measure) = match held {
            Held::Field(id) => (id, false),
            Held::Measure(measure) => (&measure.column, true),
        };
        let who = || state.others_at(column, measure);
        let (signs, _) = people::inline(&draw.kit, who())?;
        let said = people::said(&draw.kit, who())?;
        Some(row().role("img").label(said).child(signs))
    }

    /// A button named `name` with a menu of choices.
    fn menu(&self, draw: &Draw<'_>, face: Face, part: &str, name: &str, all: Vec<Choice>) -> El {
        let (kit, key) = (&draw.kit, draw.key(part));
        let open = draw.state.menu.as_ref() == Some(&key);
        let (toggle, close, own) = (self.link.clone(), self.link.clone(), key.clone());
        let press = TxHandler::new(move |s: &mut S, _: &mut Tx| {
            let state = (toggle.get_mut)(s);
            let open = state.menu.as_ref() == Some(&own);
            state.menu = (!open).then(|| own.clone());
        });
        let button = match face {
            Face::Sign(sign) => IconButton::new(sign)
                .variant(IconButtonVariant::GhostMuted)
                .press_on_return(true)
                .on_press(press)
                .build(kit),
            Face::Words(words) => {
                let size = measures(kit).icon.small;
                Button::new(words)
                    .variant(ButtonVariant::Ghost)
                    .control_size(ControlSize::Small)
                    .trailing_with(move |color| icon(&glyphs::CHEVRON_DOWN, size).color(color))
                    .press_on_return(true)
                    .on_press(press)
                    .build(kit)
            }
        };
        let mut menu = Menu::new(format!("{key}-menu"))
            .label(name)
            .trigger(button.key(key.clone()).label(name).help(name))
            .placement(Placement::BottomEnd)
            .focus_return(key.clone())
            .open(open)
            .on_close_tx(move |s: &mut S, _| (close.get_mut)(s).menu = None);
        if open {
            for choice in all {
                menu = menu.item(self.choice(&key, choice));
            }
        }
        menu.build(kit, &mut draw.layer.borrow_mut())
    }

    fn choice(&self, menu: &str, choice: Choice) -> MenuItem {
        let mut item = MenuItem::new(choice.words)
            .key(format!("{menu}/{}", choice.key))
            .aria_disabled(choice.edit.is_none());
        if let Some(sign) = choice.sign {
            item = item.icon(sign);
        }
        if let Some(name) = choice.name {
            item = item.a11y_label(name);
        }
        if let Some(on) = choice.present {
            item = item.radio(on);
        }
        let Some(Edit { focus, apply }) = choice.edit else {
            return item;
        };
        let link = self.link.clone();
        item.on_select_tx(move |s: &mut S, tx: &mut Tx| {
            (link.get_mut)(s).menu = None;
            link.change(s, Some(focus.clone()), |l| apply(l), tx);
        })
    }

    pub(super) fn axis(&self, draw: &Draw<'_>, axis: PivotAxis) -> Vec<El> {
        let fields = draw.state.layout().fields(axis);
        let place = match axis {
            PivotAxis::Rows => PivotPlace::Rows,
            PivotAxis::Columns => PivotPlace::Columns,
        };
        let lines = fields.iter().enumerate().map(|(at, field)| {
            let title = draw.title(&field.column);
            let part = format!("field/{}", field.column.key_part());
            let controls = vec![
                self.order(draw, axis, (at, field), &title, &part),
                self.moves(draw, axis, (at, fields.len()), field, &title, &part),
            ];
            let entry = Entry {
                part,
                name: title,
                held: Held::Field(field.column.clone()),
                place,
                at,
            };
            self.line(draw, entry, controls)
        });
        lines.collect()
    }

    /// The menu for the order of the members of a field: by value, or by a measure.
    fn order(
        &self,
        draw: &Draw<'_>,
        axis: PivotAxis,
        (at, field): (usize, &PivotField),
        title: &str,
        part: &str,
    ) -> El {
        let part = format!("{part}/order");
        let measures = draw.state.layout().measures.len();
        let by = std::iter::once(None).chain((0..measures).map(Some));
        let all = by.flat_map(|measure| {
            [false, true].map(|descending| PivotOrder {
                measure,
                descending,
            })
        });
        let all = all.map(|order| {
            let way = if order.descending {
                "descending"
            } else {
                "ascending"
            };
            let edit = Edit::new(draw.key(&part), move |l: &mut PivotLayout| {
                let list = match axis {
                    PivotAxis::Rows => &mut l.rows,
                    PivotAxis::Columns => &mut l.columns,
                };
                let found = list.get_mut(at).filter(|f| f.order != order);
                found.map(|f| f.order = order).is_some()
            });
            Choice {
                key: order
                    .measure
                    .map_or_else(|| way.to_owned(), |m| format!("{m}/{way}")),
                sign: None,
                words: capital(&draw.order_words(order)),
                name: None,
                present: Some(field.order == order),
                edit: Some(edit),
            }
        });
        let sign = if field.order.descending {
            &signs::DESCENDING
        } else {
            &signs::ASCENDING
        };
        let name = fill(
            &draw.messages.pivot_order,
            &[("label", title), ("order", &draw.order_words(field.order))],
        );
        self.menu(draw, Face::Sign(sign), &part, &name, all.collect())
    }

    /// The menu that moves a field of an axis.
    fn moves(
        &self,
        draw: &Draw<'_>,
        axis: PivotAxis,
        (at, count): (usize, usize),
        field: &PivotField,
        title: &str,
        part: &str,
    ) -> El {
        let key = draw.key(&format!("{part}/more"));
        let mut all = Vec::from(steps(draw, title, (at, count), |to| {
            Edit::new(key.clone(), move |l| l.move_field(axis, at, to))
        }));
        let (other, sign, words, name) = match axis {
            PivotAxis::Rows => (
                PivotPlace::Columns,
                &signs::RIGHT,
                &draw.texts.pivot_across,
                &draw.messages.pivot_to_columns,
            ),
            PivotAxis::Columns => (
                PivotPlace::Rows,
                &signs::LEFT,
                &draw.texts.pivot_back,
                &draw.messages.pivot_to_rows,
            ),
        };
        let (id, gone) = (field.column.clone(), field.column.clone());
        all.push(Choice {
            key: "across".into(),
            sign: Some(sign),
            words: words.clone(),
            name: Some(fill(name, &[("label", title)])),
            present: None,
            edit: Some(Edit::new(key.clone(), move |l| {
                l.place(&id, other, None, PivotAggregate::Count)
            })),
        });
        let focus = draw.key(&format!("{part}/add"));
        let edit = Edit::new(focus, move |l: &mut PivotLayout| {
            l.place(&gone, PivotPlace::Unused, None, PivotAggregate::Count)
        });
        all.push(removal(draw, title, edit));
        self.more(draw, &format!("{part}/more"), title, all)
    }

    /// The button that opens what can be done with a line.
    fn more(&self, draw: &Draw<'_>, part: &str, title: &str, all: Vec<Choice>) -> El {
        let name = fill(&draw.texts.pivot_options, &[("label", title)]);
        self.menu(draw, Face::Sign(&signs::MORE), part, &name, all)
    }

    pub(super) fn values(&self, draw: &Draw<'_>) -> Vec<El> {
        let layout = draw.state.layout();
        let all = &layout.measures;
        let lines = all.iter().enumerate().map(|(at, measure)| {
            let (title, name) = (draw.title(&measure.column), draw.measure(at));
            let part = format!("value/{at}");
            let mut moves = Vec::from(steps(draw, &name, (at, all.len()), |to| {
                let focus = draw.key(&format!("value/{to}/more"));
                Edit::new(focus, move |l| l.move_measure(at, to))
            }));
            // Without the measure the focus goes to where its column still stands.
            let placed = layout.rows.iter().chain(&layout.columns);
            let end = if placed.clone().any(|f| f.column == measure.column) {
                "more"
            } else {
                "add"
            };
            let focus = draw.key(&format!("field/{}/{end}", measure.column.key_part()));
            let edit = Edit::new(focus, move |l: &mut PivotLayout| {
                l.take_measure(at, PivotPlace::Unused, None)
            });
            moves.push(removal(draw, &name, edit));
            let controls = vec![
                self.functions(draw, (at, measure), &title, &part),
                self.more(draw, &format!("{part}/more"), &name, moves),
            ];
            let entry = Entry {
                part,
                name: title,
                held: Held::Measure(measure.clone()),
                place: PivotPlace::Values,
                at,
            };
            self.line(draw, entry, controls)
        });
        lines.collect()
    }

    /// The function of a measure, which its button shows, and all the others in its menu.
    fn functions(
        &self,
        draw: &Draw<'_>,
        (at, measure): (usize, &Measure),
        title: &str,
        part: &str,
    ) -> El {
        let part = format!("{part}/aggregate");
        let all = PivotAggregate::ALL.into_iter().map(|aggregate| {
            // A second measure of the column shows this function already.
            let taken = draw.state.layout().measures.iter().enumerate();
            let taken = taken
                .filter(|(other, _)| *other != at)
                .any(|(_, m)| m.column == measure.column && m.aggregate == aggregate);
            let edit = Edit::new(draw.key(&part), move |l: &mut PivotLayout| {
                let found = l.measures.get_mut(at);
                let found = found.filter(|m| m.aggregate != aggregate);
                found.map(|m| m.aggregate = aggregate).is_some()
            });
            Choice {
                key: format!("{aggregate:?}").to_lowercase(),
                sign: None,
                words: capital(summary(&draw.messages, aggregate)),
                name: None,
                present: Some(measure.aggregate == aggregate),
                edit: (!taken).then_some(edit),
            }
        });
        let words = summary(&draw.messages, measure.aggregate);
        let name = fill(
            &draw.messages.pivot_aggregate,
            &[("label", title), ("aggregate", words)],
        );
        let face = Face::Words(capital(words));
        self.menu(draw, face, &part, &name, all.collect())
    }

    /// The columns that are on neither axis, with a menu of the places they can go to.
    pub(super) fn unused(&self, draw: &Draw<'_>) -> Vec<El> {
        let layout = draw.state.layout();
        let placed = |id: &Id| {
            let mut fields = layout.rows.iter().chain(&layout.columns);
            fields.any(|f| f.column == *id)
        };
        let free = draw.state.columns().iter().filter(|c| !placed(&c.id));
        let lines = free.enumerate().map(|(at, spec)| {
            let usual = draw.usual(&spec.id);
            let part = format!("field/{}", spec.id.key_part());
            let to = |place: PivotPlace, end: &str, words: &str, name: &str| {
                // On an axis the field has another menu; for the values it stays here too.
                let focus = if place == PivotPlace::Values {
                    "add"
                } else {
                    "more"
                };
                let id = spec.id.clone();
                let edit = Edit::new(draw.key(&format!("{part}/{focus}")), move |l| {
                    l.place(&id, place, None, usual)
                });
                Choice {
                    key: end.into(),
                    sign: None,
                    words: words.to_owned(),
                    name: Some(fill(name, &[("label", &spec.title)])),
                    present: None,
                    edit: Some(edit),
                }
            };
            let (words, names) = (&draw.texts, &draw.messages);
            let all = vec![
                to(
                    PivotPlace::Rows,
                    "rows",
                    &words.pivot_add_rows,
                    &names.pivot_to_rows,
                ),
                to(
                    PivotPlace::Columns,
                    "columns",
                    &words.pivot_add_columns,
                    &names.pivot_to_columns,
                ),
                to(
                    PivotPlace::Values,
                    "values",
                    &words.pivot_add_values,
                    &names.pivot_to_values,
                ),
            ];
            let name = fill(&draw.texts.pivot_add, &[("label", &spec.title)]);
            let face = Face::Sign(&glyphs::PLUS);
            let add = self.menu(draw, face, &format!("{part}/add"), &name, all);
            let entry = Entry {
                part,
                name: spec.title.clone(),
                held: Held::Field(spec.id.clone()),
                place: PivotPlace::Unused,
                at,
            };
            self.line(draw, entry, vec![add])
        });
        lines.collect()
    }
}

/// The choices that move an entry up and down in its list.
fn steps(
    draw: &Draw<'_>,
    name: &str,
    (at, count): (usize, usize),
    edit: impl Fn(usize) -> Edit,
) -> [Choice; 2] {
    let step = |key: &str, sign, words: &str, template: &str, to: Option<usize>| Choice {
        key: key.into(),
        sign: Some(sign),
        words: words.to_owned(),
        name: Some(fill(template, &[("label", name)])),
        present: None,
        edit: to.filter(|to| *to < count).map(&edit),
    };
    let (texts, messages) = (&draw.texts, &draw.messages);
    [
        step(
            "earlier",
            &signs::UP,
            &texts.pivot_earlier,
            &messages.grid_move_earlier,
            at.checked_sub(1),
        ),
        step(
            "later",
            &signs::DOWN,
            &texts.pivot_later,
            &messages.grid_move_later,
            Some(at + 1),
        ),
    ]
}

/// The choice that takes an entry out of its list.
fn removal(draw: &Draw<'_>, name: &str, edit: Edit) -> Choice {
    Choice {
        key: "remove".into(),
        sign: Some(&glyphs::CLOSE),
        words: draw.texts.pivot_leave.clone(),
        name: Some(fill(&draw.messages.pivot_remove, &[("label", name)])),
        present: None,
        edit: Some(edit),
    }
}
