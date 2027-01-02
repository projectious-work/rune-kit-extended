//! The colors, bars and marks of cells, the columns that belong together and the pinned rows
//! (`grid-formats`).

use crate::view::tokens::Readable;
use std::collections::BTreeMap;

use rune::{Align, Color, El, TextStyle, col, el, icon, row, text};
use rune_kit::{IconButton, IconButtonVariant, Kit, glyphs};

use super::link::Link;
use super::painter::Painter;
use super::state::{DataGridEvent, DataGridState};
use super::surface::align_of;
use super::ticks;
use crate::model::base::{Id, ModelError, effort};
use crate::model::grid::{
    CellValue, FormatRule, Formats, Look, Mark, PlanRow, RowSource, ValueBar,
};
use crate::view::messages::{GridTexts, fill};
use crate::view::tokens::{GridFormatTokens, GridTokens, caption, measures};

/// The most rows that can be pinned: they take the room of the others.
pub const PINNED_ROWS: usize = 10;

/// Columns that belong together, with a title above theirs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColumnGroup {
    /// The title.
    pub title: String,
    /// The columns. The title stands above every run of them, so it repeats when the user moves
    /// another column between them.
    pub columns: Vec<Id>,
}

impl ColumnGroup {
    /// A group of these columns.
    pub fn new(title: impl Into<String>, columns: impl IntoIterator<Item = Id>) -> ColumnGroup {
        ColumnGroup {
            title: title.into(),
            columns: columns.into_iter().collect(),
        }
    }
}

/// What a grid shows besides the values.
#[derive(Default)]
pub(super) struct Looks {
    rules: Vec<FormatRule>,
    formats: Formats,
    groups: Vec<ColumnGroup>,
    /// The group of each column.
    group_of: BTreeMap<Id, usize>,
    pub(super) pinned: Vec<Id>,
    /// The positions of the pinned rows in the source, as of the last plan.
    pinned_at: Vec<usize>,
}

impl DataGridState {
    /// Shows colors, bars and marks that follow the values; [`DataGridState::refresh`] measures them.
    /// They are measured over the shown rows, for a provider over those that are there.
    pub fn set_formats(&mut self, rules: Vec<FormatRule>) {
        self.looks.rules = rules;
    }

    /// The rules that are measured, with the smallest and largest value of their columns, such as for
    /// a legend.
    pub fn formats(&self) -> &Formats {
        &self.looks.formats
    }

    /// Puts titles above columns that belong together.
    ///
    /// # Errors
    ///
    /// [`ModelError::UnknownId`] for a column that the grid does not have, and
    /// [`ModelError::DuplicateId`] for one in two groups.
    pub fn set_column_groups(&mut self, groups: Vec<ColumnGroup>) -> Result<(), ModelError> {
        let mut group_of = BTreeMap::new();
        for (at, group) in groups.iter().enumerate() {
            for id in &group.columns {
                if self.column_spec(id).is_none() {
                    return Err(ModelError::UnknownId { id: id.clone() });
                }
                if group_of.insert(id.clone(), at).is_some() {
                    return Err(ModelError::DuplicateId { id: id.clone() });
                }
            }
        }
        self.looks.groups = groups;
        self.looks.group_of = group_of;
        Ok(())
    }

    /// Keeps these rows below the titles while the others scroll; [`DataGridState::refresh`] applies
    /// it. They also stay in their place. The first [`PINNED_ROWS`] are taken.
    pub fn set_pinned(&mut self, rows: impl IntoIterator<Item = Id>) {
        self.looks.pinned = rows.into_iter().take(PINNED_ROWS).collect();
        let mut seen = std::collections::BTreeSet::new();
        self.looks.pinned.retain(|id| seen.insert(id.clone()));
    }

    /// The rows that stay below the titles.
    pub fn pinned(&self) -> &[Id] {
        &self.looks.pinned
    }

    /// Measures the values after a plan and finds the pinned rows.
    pub(super) fn measure_looks(&mut self, source: &impl RowSource) {
        let planned = self.plan().rows.iter().filter_map(|row| match row {
            PlanRow::Data { row } => Some(*row),
            PlanRow::Group { .. } => None,
        });
        let there = self.there.keys().copied();
        let rows: Vec<usize> = if self.looks.rules.is_empty() {
            Vec::new()
        } else {
            planned.chain(there).collect()
        };
        self.looks.formats = Formats::measure(self.looks.rules.clone(), source, rows);
        let pinned = self.looks.pinned.iter();
        self.looks.pinned_at = if self.provided {
            pinned
                .filter_map(|id| self.there.iter().find(|(_, there)| *there == id))
                .map(|(row, _)| *row)
                .collect()
        } else if self.looks.pinned.is_empty() {
            Vec::new()
        } else {
            let at: BTreeMap<&Id, usize> =
                (0..source.len()).map(|row| (source.id(row), row)).collect();
            pinned.filter_map(|id| at.get(id).copied()).collect()
        };
    }

    /// The name of a row: the text of its first visible column.
    /// It is written as in its cell.
    pub(super) fn row_name(
        &self,
        source: &impl RowSource,
        row: usize,
        written: impl Fn(&Id, &CellValue) -> String,
    ) -> String {
        let first = self.first_column();
        first.map_or_else(String::new, |id| written(id, &source.value(row, id)))
    }

    /// The group of a column, and how far into the run of its columns this one starts.
    fn group_at(&self, column: &Id) -> Option<(&ColumnGroup, f32)> {
        let group = *self.looks.group_of.get(column)?;
        let views = self.arrangement().iter().filter(|v| v.visible);
        let mut start = 0.0;
        let mut before: Option<(usize, bool)> = None;
        for view in views {
            // A run ends at the edge of the frozen columns, which the others scroll under.
            let this = self.looks.group_of.get(&view.id).map(|g| (*g, view.frozen));
            if this != before {
                start = 0.0;
            }
            if view.id == *column {
                return self.looks.groups.get(group).map(|g| (g, start));
            }
            before = this;
            start += view.width;
        }
        None
    }

    /// Whether titles stand above the titles of the columns.
    pub(super) fn has_groups(&self) -> bool {
        !self.looks.groups.is_empty()
    }

    /// The name of a column to assistive technology, with its group in front.
    pub(super) fn column_name(&self, column: &Id, title: &str) -> String {
        let group = self.looks.group_of.get(column);
        let group = group.and_then(|at| self.looks.groups.get(*at));
        group.map_or_else(|| title.to_owned(), |g| format!("{}, {title}", g.title))
    }
}

/// An opaque color that looks like `top` over `base`.
pub(super) fn over(base: Color, top: Color) -> Color {
    Color {
        a: 1.0,
        ..base.mix(Color { a: 1.0, ..top }, top.a)
    }
}

/// The bar of a cell, below its content.
pub(super) fn bar(bar: ValueBar, width: f32, kit: &Kit) -> El {
    let tokens = kit.ext::<GridFormatTokens>();
    let layout = measures(kit);
    let gap = layout.space.hairline;
    #[expect(clippy::cast_possible_truncation, reason = "a share of a cell")]
    let (from, to) = (bar.from as f32, bar.to as f32);
    let color = if bar.below {
        tokens.bar_below
    } else {
        tokens.bar
    };
    el().key("bar")
        .pin(Some(from * width), Some(gap), None, Some(gap))
        .w((to - from) * width)
        .radius(layout.shape.small)
        .fill(color)
        .a11y_hidden()
}

/// The color of a scale at this strength.
pub(super) fn scale(strength: f64, kit: &Kit) -> Color {
    let tokens = kit.ext::<GridFormatTokens>();
    let color = if strength < 0.0 {
        tokens.scale_below
    } else {
        tokens.scale
    };
    #[expect(clippy::cast_possible_truncation, reason = "the strength of a color")]
    let part = strength.abs() as f32;
    color.alpha(color.a * part)
}

/// The sign of a mark. Its shape tells it from the others, not its color alone.
pub(super) fn sign(mark: Mark, kit: &Kit) -> El {
    let tokens = kit.ext::<GridFormatTokens>();
    let (glyph, color) = match mark {
        Mark::Good => (&glyphs::CIRCLE_CHECK, tokens.good),
        Mark::Attention => (&glyphs::WARNING, tokens.attention),
        Mark::Bad => (&glyphs::CIRCLE_X, tokens.bad),
    };
    icon(glyph, measures(kit).icon.small)
        .color(color)
        .a11y_hidden()
}

/// The two lines of a title: the group above, the column below. Each column draws its slice of the
/// title of the group, so that the title stays together while columns scroll and move.
pub(super) fn head(
    state: &DataGridState,
    column: &Id,
    align: Align,
    pad: f32,
    height: f32,
    kit: &Kit,
) -> Option<El> {
    let spec = state.column_spec(column)?;
    let tokens = kit.ext::<GridTokens>();
    let line = measures(kit).shape.line;
    let half = height / 2.0;
    let quiet = |words: &str| {
        text(words.to_owned())
            .readable(kit)
            .font(caption(kit))
            .color(tokens.header_text)
            .single_line()
    };
    let title = quiet(&effort::name(&spec.title)).truncate().min_w(0.0);
    let title = row().h(half).items_center().child(title);
    let title = match align {
        Align::End => title.justify_end(),
        Align::Center => title.justify_center(),
        Align::Start => title,
    };
    let group = state.group_at(column);
    let above = group.map(|(group, start)| {
        let strong = TextStyle {
            weight: 600.0,
            ..caption(kit)
        };
        let name = quiet(&effort::name(&group.title)).font(strong).key("group");
        el().pin(Some(-pad), Some(0.0), Some(-pad), None)
            .h(half)
            .clip_soft(0.0)
            .child(
                row()
                    .key("slice")
                    .pin(Some(pad - start), Some(0.0), None, Some(0.0))
                    .items_center()
                    .child(name),
            )
            .child(
                el().key("line")
                    .pin(Some(0.0), None, Some(0.0), Some(0.0))
                    .h(line)
                    .fill(tokens.line),
            )
    });
    Some(
        col()
            .key("titles")
            .h(height)
            .grow(1.0)
            .min_w(0.0)
            .justify_end()
            .a11y_hidden()
            .children(above)
            .child(title.w_full()),
    )
}

impl<S: 'static, R: RowSource + 'static> Link<S, R> {
    /// Takes a row out of the pinned ones and reports it.
    fn unpin(&self, s: &mut S, row: &Id, tx: &mut rune::Tx) {
        let rows = self.with(s, |state, source| {
            state.looks.pinned.retain(|id| id != row);
            state.measure_looks(source);
            state.looks.pinned.clone()
        });
        let key = (self.get)(s).key.clone();
        tx.focus(key, true);
        self.send(s, DataGridEvent::PinnedChanged(rows), tx);
    }
}

/// One column of the pinned rows: how far from the start, and whether it stays there.
struct Place {
    column: Id,
    width: f32,
    /// Where a column that stays is, from the edge.
    stays: Option<f32>,
}

/// Puts the pinned rows between the titles and the rows of a built table. They have the cells that the
/// titles have, so that they follow every width, order and scroll of the columns.
pub(super) fn with_pinned<S: 'static, R: RowSource + 'static>(
    mut table: El,
    s: &S,
    painter: &Painter<S, R>,
    header: f32,
    kit: &Kit,
) -> El {
    let state = (painter.link.get)(s);
    if state.looks.pinned_at.is_empty() {
        return table;
    }
    let Some(content) = content_of(&mut table) else {
        return table;
    };
    let mounted: Vec<String> = content.children.first().map_or(Vec::new(), |header| {
        let keys = header.children.iter().filter_map(El::key_ref);
        keys.map(str::to_owned).collect()
    });
    let height = kit.text_size(kit.ext::<GridTokens>().row_height);
    let mut rows = std::mem::take(&mut content.children);
    let rest = rows.split_off(rows.len().min(1));
    let places = places(state, kit);
    let mut top = header;
    for &at in &state.looks.pinned_at {
        let line = pinned_row(s, state, painter, at, (&places, &mounted), height, kit);
        // Above the rows and the frozen columns that scroll under it.
        rows.push(line.sticky_top(top));
        top += height;
    }
    rows.extend(rest);
    content.children = rows;
    table
}

/// The part of a built table that holds the titles and the rows.
fn content_of(table: &mut El) -> Option<&mut El> {
    if table.key_ref() == Some("content") {
        return Some(table);
    }
    table.children.iter_mut().find_map(content_of)
}

fn places(state: &DataGridState, kit: &Kit) -> Vec<Place> {
    let mut left = ticks::lead(state, kit);
    let views = state.arrangement().iter().filter(|v| v.visible);
    views
        .map(|view| {
            let stays = view.frozen.then_some(left);
            left += view.width;
            Place {
                column: view.id.clone(),
                width: view.width,
                stays,
            }
        })
        .collect()
}

fn pinned_row<S: 'static, R: RowSource + 'static>(
    s: &S,
    state: &DataGridState,
    painter: &Painter<S, R>,
    at: usize,
    (places, mounted): (&[Place], &[String]),
    height: f32,
    kit: &Kit,
) -> El {
    let source = (painter.link.source)(s);
    let id = source.id(at);
    let tokens = kit.ext::<GridTokens>();
    let layout = measures(kit);
    let texts = kit.ext::<GridTexts>();
    let name = state.row_name(source, at, |id, value| painter.text(id, value));
    let base = over(kit.c.bg_base, tokens.total_bg);
    let pad = rune_kit::TableStyle::from_kit(kit).cell_pad;
    let unpin = {
        let key = format!("{}/unpin/{}", state.key, id.key_part());
        let (link, id) = (painter.link.clone(), id.clone());
        IconButton::new(&glyphs::CLOSE)
            .variant(IconButtonVariant::Ghost)
            .label(fill(&texts.unpin, &[("label", &name)]))
            .press_on_return(true)
            .on_press(move |s: &mut S, tx: &mut rune::Tx| link.unpin(s, &id, tx))
            .build(kit)
            .key(key)
    };
    let mut unpin = Some(unpin);
    let mut line = row()
        .key(format!("pinned/{id}"))
        .role("row")
        .label(fill(&texts.pinned, &[("label", &name)]))
        .w_full()
        .h(height)
        .items_center()
        .fill(base)
        .border_sides([0.0, 0.0, layout.shape.line, 0.0], tokens.line);
    if state.ticks.on {
        let lead = ticks::lead(state, kit);
        let room = el().w(lead).min_w(lead).h_full();
        line = line.child(room.sticky_left(0.0).fill(base));
    }
    let mut skipped = 0.0;
    for place in places {
        if !mounted.iter().any(|key| key == place.column.as_str()) {
            skipped += place.width;
            continue;
        }
        if skipped > 0.0 {
            line = line.child(el().w(skipped).min_w(skipped));
            skipped = 0.0;
        }
        let (content, label) = painter.value(s, at, &place.column);
        let content = content.unwrap_or_else(|| painter.label(label.clone()).truncate());
        let look = state.look(&place.column, &source.value(at, &place.column));
        let first = state.first_column() == Some(&place.column);
        let mut cell = row()
            .key(place.column.as_str())
            .role("gridcell")
            .label(label)
            .w(place.width)
            .min_w(place.width)
            .h_full()
            .px(pad)
            .gap(layout.space.control)
            .items_center()
            .clip_soft(0.0);
        if align_of(state, &place.column) == Align::End {
            cell = cell.justify_end();
        }
        cell = dress(cell, look.as_ref(), base, place.width, kit);
        cell = cell.child(content.shrink().min_w(0.0));
        if first {
            cell = cell.child(el().grow(1.0)).children(unpin.take());
        }
        if let Some(left) = place.stays {
            cell = cell.fill(base).sticky_left(left);
        }
        line = line.child(cell);
    }
    line
}

/// Puts the color and the bar of a value into its cell.
pub(super) fn dress(cell: El, look: Option<&Look>, base: Color, width: f32, kit: &Kit) -> El {
    let Some(look) = look else { return cell };
    let cell = match look.scale {
        Some(strength) => cell.fill(over(base, scale(strength, kit))),
        None => cell,
    };
    match look.bar {
        Some(value) => {
            let mut cell = cell;
            let content = std::mem::take(&mut cell.children);
            cell.child(bar(value, width, kit)).children(content)
        }
        None => cell,
    }
}

impl DataGridState {
    /// What a cell shows besides its value.
    pub(super) fn look(&self, column: &Id, value: &crate::model::grid::CellValue) -> Option<Look> {
        self.looks.formats.look(column, value)
    }
}
