//! [`PivotView`]: the table of a pivot. Both headers stay in place while the values scroll, and only
//! what is near the shown part is built.

use crate::view::tokens::Readable;
use std::ops::Range;
use std::rc::Rc;

use rune::{El, KeyEvent, LiveRegion, ScrollPos, Tx, TxHandler, col, el, text};
use rune_kit::Kit;

use super::super::words::{Format, Words};
use super::cells::{self, Look, Sizes, boxed};
use super::keys::{self, Ask};
use super::state::{PivotEvent, PivotState, Spot};
use super::widths::{Sides, sides};
use crate::model::base::Id;
use crate::model::base::effort::Room;
use crate::model::grid::{CellValue, PivotAggregate, PivotAxis, RowSource, WriteOptions};
use crate::view::messages::{Messages, fill};
use crate::view::patterns::StatePanel;
use crate::view::patterns::columns::{COLUMN, Edge, Resize};
use crate::view::tokens::{Design, GridTokens, measures};

type Get<S> = Rc<dyn Fn(&S) -> &PivotState>;
type GetMut<S> = Rc<dyn Fn(&mut S) -> &mut PivotState>;
type Emit<S> = Rc<dyn Fn(&mut S, PivotEvent, &mut Tx)>;

/// What ties an element of a pivot to the host's state.
pub(super) struct Link<S, R> {
    pub(super) get: Get<S>,
    pub(super) get_mut: GetMut<S>,
    pub(super) source: Rc<dyn Fn(&S) -> &R>,
    pub(super) emit: Option<Emit<S>>,
}

impl<S, R> Clone for Link<S, R> {
    fn clone(&self) -> Link<S, R> {
        Link {
            get: self.get.clone(),
            get_mut: self.get_mut.clone(),
            source: self.source.clone(),
            emit: self.emit.clone(),
        }
    }
}

impl<S: 'static, R: RowSource + 'static> Link<S, R> {
    pub(super) fn new(
        get: impl Fn(&S) -> &PivotState + 'static,
        get_mut: impl Fn(&mut S) -> &mut PivotState + 'static,
        source: impl Fn(&S) -> &R + 'static,
    ) -> Link<S, R> {
        Link {
            get: Rc::new(get),
            get_mut: Rc::new(get_mut),
            source: Rc::new(source),
            emit: None,
        }
    }

    pub(super) fn send(&self, s: &mut S, event: PivotEvent, tx: &mut Tx) {
        if let Some(emit) = &self.emit {
            emit(s, event, tx);
        }
    }
}

/// The shown lines of `count`, one more than in view at each end: the first that is in
/// view, and the range to build.
fn window(offset: f32, view: f32, size: f32, count: usize) -> (usize, Range<usize>) {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a count of lines on screen"
    )]
    #[expect(clippy::cast_sign_loss, reason = "an offset is not negative")]
    let whole = |points: f32| (points / size.max(1.0)).max(0.0) as usize;
    let first = whole(offset).min(count.saturating_sub(1));
    let last = (whole(offset + view) + 2).min(count);
    (first, first.saturating_sub(1)..last)
}

/// The part of the table that is built.
struct Part {
    lines: Range<usize>,
    first_column: usize,
    columns: Range<usize>,
}

fn part(
    state: &PivotState,
    sizes: Sizes,
    offset: [f32; 2],
    view: [f32; 2],
    room: [f32; 2],
) -> Part {
    // Before the first report of the viewport a page of the design layer is taken.
    let view = [0, 1].map(|at| if view[at] > 0.0 { view[at] } else { room[at] });
    let (_, lines) = window(offset[1], view[1], sizes.line, state.rows.nodes.len());
    let (first_column, columns) = state.value_window(offset[0], view[0], sizes);
    Part {
        lines,
        first_column,
        columns,
    }
}

/// A pivot of the host's rows that the user can read, fold, drill into and copy.
///
/// Give it room to grow into: it takes the size its parent gives it.
#[must_use = "build gives the element"]
pub struct PivotView<S, R> {
    pub(super) link: Link<S, R>,
    name: String,
    format: Option<Format>,
    shared: bool,
    live: bool,
}

/// What building the boxes needs.
struct Draw<'a> {
    state: &'a PivotState,
    kit: &'a Kit,
    messages: Messages,
    sizes: Sizes,
    part: Part,
    /// The width of the row headers and the height of the column headers.
    head: [f32; 2],
    sides: Sides,
    format: Option<Format>,
    words: Words,
    /// What the texts of all boxes in view may cost.
    room: Room,
}

impl Draw<'_> {
    fn path(&self, axis: PivotAxis, node: usize) -> String {
        let path = self.state.pivot().path(axis, node);
        if path.is_empty() {
            return self.messages.pivot_total.clone();
        }
        let members = path
            .iter()
            .map(|(column, value)| self.member(column, value));
        members.collect::<Vec<_>>().join(", ")
    }

    fn member(&self, column: &Id, value: &CellValue) -> String {
        cells::member(
            &self.messages,
            (&self.words, self.format.as_ref()),
            column,
            value,
        )
    }

    fn title(&self, column: &Id) -> &str {
        let spec = self.state.columns().iter().find(|c| c.id == *column);
        spec.map_or("", |c| &c.title)
    }

    fn measure(&self, at: usize) -> Option<(&Id, PivotAggregate)> {
        let measure = self.state.layout().measures.get(at)?;
        Some((&measure.column, measure.aggregate))
    }

    /// The words of a member's header, and whether it is folded if it can be.
    fn header(&self, axis: PivotAxis, node: usize) -> (String, Option<bool>) {
        let found = self.state.pivot().node(axis, node);
        let words = found
            .and_then(|n| {
                let fields = self.state.pivot().fields(axis);
                let column = fields.get(n.depth.checked_sub(1)?)?;
                Some(self.member(column, &n.value))
            })
            .unwrap_or_else(|| self.messages.pivot_total.clone());
        (words, self.state.folding(axis, node))
    }

    fn name_of(&self, words: &str, folded: Option<bool>) -> String {
        if folded == Some(true) {
            fill(&self.messages.pivot_folded, &[("label", words)])
        } else {
            words.to_owned()
        }
    }
}

impl<S: 'static, R: RowSource + 'static> PivotView<S, R> {
    /// The pivot named `name` to assistive technology. `get` and `get_mut` find its state, `source`
    /// the rows.
    pub fn new(
        name: impl Into<String>,
        get: impl Fn(&S) -> &PivotState + 'static,
        get_mut: impl Fn(&mut S) -> &mut PivotState + 'static,
        source: impl Fn(&S) -> &R + 'static,
    ) -> PivotView<S, R> {
        PivotView {
            link: Link::new(get, get_mut, source),
            name: name.into(),
            format: None,
            shared: false,
            live: true,
        }
    }

    /// Reports each completed action.
    pub fn on_event(mut self, f: impl Fn(&mut S, PivotEvent, &mut Tx) + 'static) -> Self {
        self.link.emit = Some(Rc::new(f));
        self
    }

    /// Writes members and values in the host's way, such as with its decimal comma. It is not asked
    /// for counts.
    pub fn format(mut self, f: impl Fn(&Id, &CellValue) -> String + 'static) -> Self {
        self.format = Some(Rc::new(f));
        self
    }

    /// Whether the fields of the rows share one column while the view is narrower than the first
    /// breakpoint of the design layer; off unless turned on. Each level stands further in than the
    /// one above it, and the values keep their room. State and events stay the same.
    pub fn shared_rows(mut self, on: bool) -> Self {
        self.shared = on;
        self
    }

    /// Takes no input: a picture of the pivot, such as for a story.
    pub fn inert(mut self) -> Self {
        self.live = false;
        self
    }

    /// The element.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let state = (self.link.get)(s);
        let messages = kit.ext::<Messages>();
        let key = state.key.clone();
        let place = format!("{key}/state");
        if state.error().is_some() {
            return StatePanel::failed(place).build(kit);
        }
        if (self.link.source)(s).is_empty() {
            return StatePanel::empty(place).build(kit);
        }
        if state.layout().measures.is_empty() {
            return text(messages.pivot_no_measure.clone())
                .readable(kit)
                .key(place)
                .role("status")
                .font(kit.ty.ui)
                .color(kit.c.text_muted)
                .padding(measures(kit).space.panel);
        }
        if state.pivot().count() == 0 {
            return StatePanel::no_results(place).build(kit);
        }
        self.table(s, kit)
    }

    pub(super) fn sizes(&self, kit: &Kit) -> Sizes {
        let mut sizes = cells::sizes(kit);
        if self.shared {
            sizes.shared_below = kit.ext::<Design>().breakpoint.small;
        }
        sizes
    }

    fn table(self, s: &S, kit: &Kit) -> El {
        let state = (self.link.get)(s);
        let sizes = self.sizes(kit);
        let room = [measures(kit).size.content, measures(kit).size.reading];
        let levels = state.pivot().fields(PivotAxis::Columns).len();
        let sides = sides(state, sizes);
        let head = [sides.across, sizes.line * levels as f32 + sizes.title];
        let draw = Draw {
            state,
            kit,
            messages: (*kit.ext::<Messages>()).clone(),
            sizes,
            part: part(state, sizes, state.offset, state.viewport, room),
            head,
            sides,
            format: self.format.clone(),
            words: Words::of(kit),
            room: Room::new(),
        };
        let size = [
            head[0] + state.value_start(state.value_columns(), sizes),
            head[1] + sizes.line * state.rows.nodes.len() as f32,
        ];
        let content = el()
            .w(size[0])
            .h(size[1])
            // The content keeps its size, so that the viewport scrolls over it.
            .min_w(size[0])
            .min_h(size[1])
            .children(self.lines(&draw, size[0]))
            .child(self.row_headers(&draw, size[1]))
            .child(self.column_headers(&draw, size[0]))
            .child(self.corner(&draw));
        let scroller = col()
            .key(format!("{}/scroll", state.key))
            .scroll_xy()
            .grow(1.0)
            .min_h(0.0)
            .min_w(0.0)
            .self_stretch()
            .items_start()
            .child(content);
        self.shell(&draw, scroller)
    }

    /// The focusable grid around the scrolled table.
    fn shell(self, draw: &Draw<'_>, mut scroller: El) -> El {
        let state = draw.state;
        let mut root = col()
            .key(format!("{}/grid", state.key))
            .role("grid")
            .label(self.name.clone())
            .row_count(state.rows.nodes.len() + state.pivot().fields(PivotAxis::Columns).len() + 1)
            .column_count(
                state.value_columns() + state.pivot().fields(PivotAxis::Rows).len().max(1),
            )
            .fill(draw.kit.c.bg_base)
            .grow(1.0)
            .min_h(0.0)
            .min_w(0.0)
            .self_stretch();
        if self.live {
            let (link, sizes) = (self.link.clone(), draw.sizes);
            let room = [
                measures(draw.kit).size.content,
                measures(draw.kit).size.reading,
            ];
            scroller = scroller.on_scroll_offset_state(move |s: &mut S, at: ScrollPos, tx| {
                let state = (link.get_mut)(s);
                let before = part(state, sizes, state.offset, state.viewport, room);
                let beside = sides(state, sizes);
                let now = part(state, sizes, at.offset, at.viewport, room);
                state.offset = at.offset;
                state.viewport = at.viewport;
                let same = (before.lines, before.first_column, before.columns)
                    == (now.lines, now.first_column, now.columns)
                    && beside == sides(state, sizes);
                if same {
                    tx.live_only();
                }
            });
            let (link, messages) = (self.link.clone(), draw.messages.clone());
            root = root
                .focusable(true)
                .on_key(move |s: &mut S, event, tx| keyed(&link, s, event, &messages, sizes, tx));
        }
        let current = current_key(draw);
        if let Some(current) = current {
            root = root.active_descendant(current);
        }
        root.child(scroller)
    }

    /// Handlers of a box: a press makes it current and folds a member; a double press asks for the
    /// rows behind a value.
    fn pressed(&self, element: El, spot: Spot, fold: Option<(PivotAxis, usize, bool)>) -> El {
        if !self.live {
            return element;
        }
        let link = self.link.clone();
        let element = element.on_press(TxHandler::new(move |s: &mut S, tx| {
            let key = format!("{}/grid", (link.get)(s).key);
            tx.focus(key, false);
            match fold {
                Some((axis, node, shut)) => {
                    let state = (link.get_mut)(s);
                    state.cursor = state.within(spot);
                    fold_and_tell(&link, s, axis, node, !shut, tx);
                }
                None => move_and_tell(&link, s, spot, tx),
            }
        }));
        if !matches!(spot, Spot::Value { .. }) {
            return element;
        }
        let link = self.link.clone();
        element.on_double_press(TxHandler::new(move |s: &mut S, tx| {
            move_and_tell(&link, s, spot, tx);
            drill(&link, s, tx);
        }))
    }

    /// The lines of values near the shown part.
    fn lines(&self, draw: &Draw<'_>, width: f32) -> Vec<El> {
        let state = draw.state;
        let levels = state.pivot().fields(PivotAxis::Columns).len();
        let sides = state.pivot().fields(PivotAxis::Rows).len().max(1);
        let lines = draw.part.lines.clone().map(|line| {
            let node = state.rows.nodes[line];
            let members = draw.path(PivotAxis::Rows, node);
            let values = draw
                .part
                .columns
                .clone()
                .filter_map(|column| self.value(draw, line, column, &members, sides));
            el().key(format!("{}/line/{line}", state.key))
                .role("row")
                .row_index(levels + 2 + line)
                .w(width)
                .h(draw.sizes.line)
                .children(values.collect::<Vec<_>>())
                .absolute(0.0, draw.head[1] + draw.sizes.line * line as f32)
        });
        lines.collect()
    }

    fn value(
        &self,
        draw: &Draw<'_>,
        line: usize,
        column: usize,
        members: &str,
        sides: usize,
    ) -> Option<El> {
        let state = draw.state;
        let node = state.rows.nodes[line];
        let (across, at) = state.column_at(column)?;
        let (source, aggregate) = draw.measure(at)?;
        let value = state.pivot().value(node, across, at);
        let words = value.map_or_else(String::new, |v| {
            cells::amount((&draw.words, draw.format.as_ref()), source, aggregate, v)
        });
        let said = match value {
            None => draw.messages.pivot_empty_cell.as_str(),
            Some(CellValue::Missing) => draw.messages.grid_missing.as_str(),
            Some(_) => &words,
        };
        let measure = cells::measure_title(&draw.messages, draw.title(source), aggregate);
        let name = fill(
            &draw.messages.pivot_cell,
            &[
                ("rows", members),
                ("columns", &draw.path(PivotAxis::Columns, across)),
                ("measure", &measure),
                ("value", said),
            ],
        );
        let part_of_total = |axis, node| {
            let found = state.pivot().node(axis, node);
            node == 0 || found.is_some_and(|n| !n.children.is_empty())
        };
        let spot = Spot::Value { line, column };
        let look = Look {
            total: part_of_total(PivotAxis::Rows, node)
                || part_of_total(PivotAxis::Columns, across),
            current: state.cursor == spot,
            end: true,
            header: false,
        };
        let sizes = draw.sizes;
        let at = [
            draw.head[0] + state.value_start(column, sizes),
            0.0,
            state.value_width(column, sizes),
            sizes.line,
        ];
        let cell = boxed(draw.kit, &draw.room, words, look, at, None)
            .key(format!("{}/cell/{line}/{column}", state.key))
            .role("gridcell")
            .column_index(sides + 1 + column)
            .label(name);
        Some(self.pressed(cell, spot, None))
    }

    fn row_headers(&self, draw: &Draw<'_>, height: f32) -> El {
        let state = draw.state;
        let headers = draw.part.lines.clone().map(|line| {
            let node = state.rows.nodes[line];
            let depth = state.pivot().node(PivotAxis::Rows, node);
            let inner = depth.map_or(0, |n| n.depth).saturating_sub(1);
            let (words, folded) = draw.header(PivotAxis::Rows, node);
            let name = draw.name_of(&words, folded);
            let spot = Spot::Row { line };
            let look = Look {
                header: true,
                total: node == 0 || folded.is_some(),
                current: state.cursor == spot,
                end: false,
            };
            let (start, _) = draw.sides.column(inner);
            let at = [
                start,
                draw.head[1] + draw.sizes.line * line as f32,
                draw.head[0] - start,
                draw.sizes.line,
            ];
            let header = boxed(draw.kit, &draw.room, words, look, at, folded)
                .key(format!("{}/row/{line}", state.key))
                .role("rowheader")
                .label(name);
            self.pressed(header, spot, folded.map(|f| (PivotAxis::Rows, node, f)))
        });
        el().w(draw.head[0])
            .h(height)
            .fill(draw.kit.ext::<GridTokens>().header_bg)
            .children(headers.collect::<Vec<_>>())
            .absolute(0.0, 0.0)
            .sticky_left(0.0)
    }

    fn column_headers(&self, draw: &Draw<'_>, width: f32) -> El {
        let state = draw.state;
        let levels = state.pivot().fields(PivotAxis::Columns).len();
        let mut boxes = Vec::new();
        for level in 0..levels {
            boxes.extend(self.header_line(draw, level));
        }
        let titles = draw.part.columns.clone().filter_map(|column| {
            let (_, at) = state.column_at(column)?;
            let (source, aggregate) = draw.measure(at)?;
            let words = cells::measure_title(&draw.messages, draw.title(source), aggregate);
            let place = [
                draw.head[0] + state.value_start(column, draw.sizes),
                draw.sizes.line * levels as f32,
                state.value_width(column, draw.sizes),
                draw.sizes.title,
            ];
            let function = cells::capital(cells::summary(&draw.messages, aggregate));
            let key = format!("{}/measure/{column}", state.key);
            let parts = (draw.title(source).to_owned(), function);
            let label = self.path_of(draw, column, &words);
            let title = cells::measure_box(draw.kit, &draw.room, &key, parts, place)
                .role("columnheader")
                .label(words);
            let edge = (format!("{}/edge/value/{column}", state.key), label);
            Some(self.edged(draw, title, edge, place[2], move |state, what| {
                state.change_value_width(column, what);
            }))
        });
        boxes.extend(titles);
        el().w(width)
            .h(draw.head[1])
            .fill(draw.kit.ext::<GridTokens>().header_bg)
            .children(boxes)
            .absolute(0.0, 0.0)
            .sticky_top(0.0)
    }

    /// The headers of one level of the columns, each over its member's columns.
    fn header_line(&self, draw: &Draw<'_>, level: usize) -> Vec<El> {
        let state = draw.state;
        let measures = state.pivot().measures();
        let columns = draw.part.columns.clone();
        let mut out = Vec::new();
        let mut line = columns.start / measures.max(1);
        while line * measures < columns.end {
            let Some((start, end)) = state.header(level, line) else {
                line += 1;
                continue;
            };
            // The words stand in the first column in view, also of a header that begins before it.
            let from = (start * measures).max(draw.part.first_column.min(end * measures - 1));
            let to = (end * measures).min(columns.end.max(from + 1));
            let node = state.across.nodes[start];
            let (words, folded) = draw.header(PivotAxis::Columns, node);
            let name = draw.name_of(&words, folded);
            let spot = Spot::Column { level, line: start };
            let here = matches!(state.cursor, Spot::Column { level: l, line: c }
                if l == level && c >= start && c < end);
            let look = Look {
                header: true,
                total: node == 0,
                current: here,
                end: false,
            };
            let left = state.value_start(from, draw.sizes);
            let at = [
                draw.head[0] + left,
                draw.sizes.line * level as f32,
                state.value_start(to, draw.sizes) - left,
                draw.sizes.line,
            ];
            let header = boxed(draw.kit, &draw.room, words, look, at, folded)
                .key(format!("{}/column/{level}/{start}", state.key))
                .role("columnheader")
                .label(name);
            out.push(self.pressed(header, spot, folded.map(|f| (PivotAxis::Columns, node, f))));
            line = end;
        }
        out
    }

    /// What the edge of a column of values is called: its members and its measure.
    fn path_of(&self, draw: &Draw<'_>, column: usize, measure: &str) -> String {
        match draw.state.column_at(column) {
            Some((node, _)) if node != 0 => {
                format!("{}, {measure}", draw.path(PivotAxis::Columns, node))
            }
            _ => measure.to_owned(),
        }
    }

    /// A title with the edge that changes the width of its column.
    fn edged(
        &self,
        draw: &Draw<'_>,
        title: El,
        (key, label): (String, String),
        width: f32,
        change: impl Fn(&mut PivotState, Resize) + Clone + 'static,
    ) -> El {
        if !self.live {
            return title;
        }
        let edge = Edge {
            key,
            label: &label,
            width,
            range: COLUMN,
            ink: draw.kit.ext::<GridTokens>().line,
        };
        let get_mut = self.link.get_mut.clone();
        title.child(edge.build(draw.kit, move |s: &mut S, what, _| {
            change(get_mut(s), what);
        }))
    }

    /// The title of a column of row headers with its edge.
    fn side_edged(
        &self,
        draw: &Draw<'_>,
        title: El,
        (side, field, label): (usize, &Id, String),
        width: f32,
    ) -> El {
        let field = field.clone();
        let edge = (format!("{}/edge/row/{side}", draw.state.key), label);
        self.edged(draw, title, edge, width, move |state, what| {
            state.change_side_width(&field, what);
        })
    }

    /// The titles of the fields, where the headers of both axes meet.
    fn corner(&self, draw: &Draw<'_>) -> El {
        let state = draw.state;
        let columns = state.pivot().fields(PivotAxis::Columns);
        let rows = state.pivot().fields(PivotAxis::Rows);
        let look = Look {
            header: true,
            ..Look::default()
        };
        let title = |id: &Id, key: String, at: [f32; 4]| {
            let words = draw.title(id).to_owned();
            boxed(draw.kit, &draw.room, words.clone(), look, at, None)
                .key(key)
                .role("columnheader")
                .label(words)
        };
        let above = columns.iter().enumerate().map(|(level, id)| {
            let at = [
                0.0,
                draw.sizes.line * level as f32,
                draw.head[0],
                draw.sizes.line,
            ];
            title(id, format!("{}/field/column/{level}", state.key), at)
        });
        if draw.sides.shared {
            // All levels share one column, so its title names them all.
            let words: Vec<&str> = rows.iter().map(|id| draw.title(id)).collect();
            let words = words.join(" / ");
            let place = [
                0.0,
                draw.sizes.line * columns.len() as f32,
                draw.head[0],
                draw.sizes.title,
            ];
            let all = boxed(draw.kit, &draw.room, words.clone(), look, place, None)
                .key(format!("{}/field/row/0", state.key))
                .role("columnheader")
                .label(words.clone());
            let all = match rows.first() {
                Some(first) => self.side_edged(draw, all, (0, first, words), place[2]),
                None => all,
            };
            return corner_box(draw, above.chain([all]).collect());
        }
        let below = rows.iter().enumerate().map(|(side, id)| {
            let (start, wide) = draw.sides.column(side);
            let at = [
                start,
                draw.sizes.line * columns.len() as f32,
                wide,
                draw.sizes.title,
            ];
            let head = title(id, format!("{}/field/row/{side}", state.key), at);
            self.side_edged(draw, head, (side, id, draw.title(id).to_owned()), wide)
        });
        corner_box(draw, above.chain(below).collect())
    }
}

/// The place where the headers of both axes meet, which stays in view.
fn corner_box(draw: &Draw<'_>, titles: Vec<El>) -> El {
    el().w(draw.head[0])
        .h(draw.head[1])
        .fill(draw.kit.ext::<GridTokens>().header_bg)
        .children(titles)
        .absolute(0.0, 0.0)
        .sticky_top(0.0)
        .sticky_left(0.0)
}

/// The key of the box under the cursor, if it is built.
fn current_key(draw: &Draw<'_>) -> Option<String> {
    let (state, key) = (draw.state, &draw.state.key);
    let columns = &draw.part.columns;
    match state.cursor {
        Spot::Value { line, column } => (draw.part.lines.contains(&line)
            && columns.contains(&column))
        .then(|| format!("{key}/cell/{line}/{column}")),
        Spot::Row { line } => draw
            .part
            .lines
            .contains(&line)
            .then(|| format!("{key}/row/{line}")),
        Spot::Column { level, line } => {
            let (start, end) = state.header(level, line)?;
            let measures = state.pivot().measures();
            (start * measures < columns.end && end * measures > columns.start)
                .then(|| format!("{key}/column/{level}/{start}"))
        }
    }
}

fn keyed<S: 'static, R: RowSource + 'static>(
    link: &Link<S, R>,
    s: &mut S,
    event: &KeyEvent,
    messages: &Messages,
    sizes: Sizes,
    tx: &mut Tx,
) -> bool {
    let state = (link.get)(s);
    let Some(ask) = keys::ask(state, event, sizes.line) else {
        return false;
    };
    match ask {
        Ask::Move(to) => {
            move_and_tell(link, s, to, tx);
            reveal((link.get_mut)(s), sizes, tx);
        }
        Ask::Fold(axis, node, shut) => {
            fold_and_tell(link, s, axis, node, shut, tx);
            reveal((link.get_mut)(s), sizes, tx);
        }
        Ask::Drill => drill(link, s, tx),
        Ask::Copy => copy((link.get)(s), messages, tx),
    }
    true
}

/// Copies the shown pivot; the numbers are exact, not as the host writes them on screen.
fn copy(state: &PivotState, messages: &Messages, tx: &mut Tx) {
    let titles = state.layout().measures.iter().map(|m| {
        let spec = state.columns().iter().find(|c| c.id == m.column);
        let label = spec.map_or("", |c| &c.title);
        cells::measure_title(messages, label, m.aggregate)
    });
    let words = cells::words(messages, titles.collect());
    let text = state.pivot().text(
        &state.rows.nodes,
        &state.across.nodes,
        &words,
        WriteOptions::default(),
    );
    tx.copy(text);
    tx.announce(messages.pivot_copied.clone(), LiveRegion::Polite);
}

fn move_and_tell<S: 'static, R: RowSource + 'static>(
    link: &Link<S, R>,
    s: &mut S,
    to: Spot,
    tx: &mut Tx,
) {
    let state = (link.get_mut)(s);
    let to = state.within(to);
    if to == state.cursor {
        return;
    }
    state.cursor = to;
    let target = state.target(to);
    link.send(s, PivotEvent::CursorChanged(target), tx);
}

fn fold_and_tell<S: 'static, R: RowSource + 'static>(
    link: &Link<S, R>,
    s: &mut S,
    axis: PivotAxis,
    node: usize,
    shut: bool,
    tx: &mut Tx,
) {
    let state = (link.get_mut)(s);
    if !state.fold(axis, node, shut) {
        return;
    }
    let (rows, columns) = state.folded();
    link.send(s, PivotEvent::FoldChanged { rows, columns }, tx);
}

/// Reports the rows behind the place of the cursor, if there are any.
fn drill<S: 'static, R: RowSource + 'static>(link: &Link<S, R>, s: &mut S, tx: &mut Tx) {
    let state = (link.get)(s);
    let spot = state.cursor;
    let pair = match spot {
        Spot::Value { line, column } => {
            let row = state.rows.nodes.get(line).copied();
            row.zip(state.column_at(column).map(|(node, _)| node))
        }
        Spot::Row { .. } => state.member(spot).map(|(_, node)| (node, 0)),
        Spot::Column { .. } => state.member(spot).map(|(_, node)| (0, node)),
    };
    let Some((row, column)) = pair.filter(|&(r, c)| state.pivot().has_rows(r, c)) else {
        return;
    };
    let rows = state.pivot().rows(row, column);
    let target = state.target(spot);
    link.send(s, PivotEvent::Drill { target, rows }, tx);
}

/// Scrolls so that the cursor is in view beside the headers.
pub(super) fn reveal(state: &mut PivotState, sizes: Sizes, tx: &mut Tx) {
    if state.viewport[0] <= 0.0 {
        return;
    }
    let beside = sides(state, sizes).across;
    let levels = state.pivot().fields(PivotAxis::Columns).len();
    let room = [
        state.viewport[0] - beside,
        state.viewport[1] - sizes.line * levels as f32 - sizes.title,
    ];
    let into = |offset: f32, start: f32, size: f32, room: f32| {
        offset.min(start).max(start + size - room.max(size))
    };
    let mut offset = state.offset;
    let line = match state.cursor {
        Spot::Value { line, .. } | Spot::Row { line } => Some(line),
        Spot::Column { .. } => None,
    };
    if let Some(line) = line {
        offset[1] = into(offset[1], sizes.line * line as f32, sizes.line, room[1]);
    }
    let column = match state.cursor {
        Spot::Value { column, .. } => Some(column),
        Spot::Column { line, .. } => Some(line * state.pivot().measures()),
        Spot::Row { .. } => None,
    };
    if let Some(column) = column {
        offset[0] = into(
            offset[0],
            state.value_start(column, sizes),
            state.value_width(column, sizes),
            room[0],
        );
    }
    if offset != state.offset {
        state.offset = offset;
        tx.scroll_to(format!("{}/scroll", state.key), offset[0], offset[1]);
    }
}
