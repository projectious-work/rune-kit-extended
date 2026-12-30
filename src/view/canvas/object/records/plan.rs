//! Where the parts of a list stand: one plan for drawing them and for finding what a pointer meets.
//! Nothing here draws.

use rune_kit::Kit;

use crate::model::base::Id;
use crate::model::canvas::{
    FieldKind, Layout, Record, RecordField, RecordGroup, Records, TimeScale,
};
use crate::view::tokens::{caption, measures};

/// The least and the greatest width of a column of cards.
pub(super) const COLUMN: [f32; 2] = [216.0, 360.0];
/// The width of the names beside a time line, and the most of the view that they take.
const NAMES: (f32, f32) = (200.0, 0.4);
/// The day at which a time line without any day starts, unless the canvas says what day it is:
/// 1 January 2026.
pub(super) const START: i64 = 20_454;
/// How far beside its end a bar can still be taken to make it longer.
const GRIP: f32 = 6.0;
/// How far beside the edge of a column in a table it can be taken.
const EDGE: f32 = 5.0;

/// The heights and distances of this theme.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::view::canvas) struct Sizes {
    /// A line of a table or a time line.
    pub(super) row: f32,
    /// The room between the edge and what stands inside.
    pub(super) pad: f32,
    /// The room between things that belong together.
    pub(super) gap: f32,
    /// The room between a sign and its word.
    pub(super) small: f32,
    /// The line of a title.
    pub(super) title: f32,
    /// The line of a caption.
    pub(super) caption: f32,
    /// The room at the left of a table, where a line is taken to move it.
    pub(super) gutter: f32,
}

impl Sizes {
    pub(in crate::view::canvas) fn of(kit: &Kit) -> Sizes {
        let layout = measures(kit);
        Sizes {
            row: layout.size.row,
            pad: layout.space.panel,
            gap: layout.space.related,
            small: layout.space.control,
            title: kit.ty.ui_medium.line_height,
            caption: caption(kit).line_height,
            gutter: (layout.space.group + layout.space.related).max(layout.target),
        }
    }

    /// The height of the line with the title and the buttons.
    pub(super) fn head(&self) -> f32 {
        self.row + 2.0 * self.gap
    }

    /// The height of the heads of the columns of cards, with room for two lines of a rule.
    pub(super) fn heads(&self, rules: bool) -> f32 {
        let rules = if rules {
            2.0 * self.caption + self.gap
        } else {
            0.0
        };
        self.row + rules
    }

    /// The room inside a card.
    pub(super) fn inside(&self) -> f32 {
        self.gap + self.small
    }

    /// The height of a card, with room for two lines of its name.
    pub(super) fn card(&self, facts: bool) -> f32 {
        let facts = if facts {
            self.gap + self.caption + self.small
        } else {
            0.0
        };
        2.0 * self.title + facts + 2.0 * self.inside()
    }
}

/// What stands at a place.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Part {
    /// The heading of a section, by its place.
    Section(usize),
    /// The name of a field over its column.
    Field(Id),
    /// The edge of the column of a field, to make it wider.
    Edge(Id),
    /// The button that adds a field.
    AddField,
    /// Where a line of a table is taken to move it.
    Handle(Id),
    /// A field of a record.
    Cell(Id, Id),
    /// The button that adds a record to a section and a column of cards.
    Add(usize, usize),
    /// The heading of a column of cards.
    Column(usize),
    /// The ground of a column of cards in a section.
    Ground(usize, usize),
    /// A card.
    Card(Id),
    /// The name of a record beside its time.
    Name(Id),
    /// The line of a record in the time line.
    Track(Id),
    /// The bar of a record.
    Bar(Id),
    /// A stretch of the upper line of the time axis, which begins with this day.
    Era(i64),
    /// A stretch of the lower line.
    Time(i64),
}

/// What moves with a part when the view scrolls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Layer {
    /// It scrolls.
    Base,
    /// It stays at the top.
    Head,
    /// It stays at the left.
    Side,
    /// It stays in the corner.
    Corner,
}

/// A part with its place: left, top, width and height.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Item {
    pub(super) part: Part,
    pub(super) area: [f32; 4],
    pub(super) layer: Layer,
}

/// Records under one heading, or all of them.
#[derive(Clone, Debug)]
pub(super) struct Section<'a> {
    pub(super) group: Option<RecordGroup>,
    pub(super) members: Vec<&'a Record>,
}

/// Days on the width of a time line.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Axis {
    pub(super) from: i64,
    pub(super) to: i64,
    /// The width of a day.
    pub(super) day: f32,
    /// Where the first day begins.
    pub(super) left: f32,
}

impl Axis {
    pub(super) fn x(&self, day: i64) -> f32 {
        self.left + (day - self.from) as f32 * self.day
    }

    /// The day at a place.
    pub(super) fn at(&self, x: f32) -> i64 {
        self.from + ((x - self.left) / self.day.max(1.0)).floor() as i64
    }
}

/// Where everything stands.
#[derive(Clone, Debug)]
pub(super) struct Plan<'a> {
    /// The size of all of it, which can be more than what shows.
    pub(super) size: [f32; 2],
    /// The height of what stays at the top, and the width of what stays at the left.
    pub(super) fixed: [f32; 2],
    /// The parts, those that lie above others last.
    pub(super) items: Vec<Item>,
    pub(super) sections: Vec<Section<'a>>,
    /// The columns of cards.
    pub(super) columns: Vec<RecordGroup>,
    pub(super) axis: Axis,
    /// The width of the first field in a table.
    pub(super) first: f32,
}

/// What the plan is made for.
#[derive(Clone, Copy, Debug)]
pub(super) struct View {
    pub(super) sizes: Sizes,
    /// The size of the part below the title.
    pub(super) room: [f32; 2],
    /// The top and the bottom of what shows; parts of lines beyond are left out.
    pub(super) shows: [f32; 2],
    /// The time that shows while a bar is moved, so that the ground stays still.
    pub(super) time: Option<[i64; 2]>,
    /// The day that it is, if the canvas says it.
    pub(super) today: Option<i64>,
}

impl View {
    fn sees(&self, top: f32, high: f32) -> bool {
        top + high >= self.shows[0] && top <= self.shows[1]
    }
}

/// The records under their headings. A heading without records shows only where records can be put.
fn sections(list: &Records) -> Vec<Section<'_>> {
    let all: Vec<&Record> = list.shown().collect();
    let Some(field) = list.section_field() else {
        return vec![Section {
            group: None,
            members: all,
        }];
    };
    let of = |group: RecordGroup| Section {
        members: (all.iter().copied())
            .filter(|record| list.belongs(record, field, &group))
            .collect(),
        group: Some(group),
    };
    list.groups_by(field).into_iter().map(of).collect()
}

/// The fields that a card shows below its name.
pub(super) fn facts(list: &Records) -> impl Iterator<Item = &RecordField> {
    let columns = list.column_field().map(|field| &field.id);
    let sections = list.section_field().map(|field| &field.id);
    (list.fields().iter().skip(1))
        .filter(move |f| Some(&f.id) != columns && Some(&f.id) != sections)
        .filter(|field| field.kind != FieldKind::Check)
}

impl<'a> Plan<'a> {
    pub(super) fn new(list: &'a Records, view: &View) -> Plan<'a> {
        let mut plan = Plan {
            size: view.room,
            fixed: [0.0; 2],
            items: Vec::new(),
            sections: sections(list),
            columns: Vec::new(),
            axis: Axis::default(),
            first: 0.0,
        };
        match list.layout {
            Layout::Table => plan.table(list, view),
            Layout::Columns => plan.board(list, view),
            Layout::Timeline => plan.time(list, view),
        }
        plan
    }

    fn put(&mut self, part: Part, layer: Layer, area: [f32; 4]) {
        self.items.push(Item { part, area, layer });
    }

    fn table(&mut self, list: &Records, view: &View) {
        let sizes = view.sizes;
        let own: f32 = list.fields().iter().map(|field| field.width).sum();
        let around = sizes.gutter + sizes.row + sizes.pad;
        // The names get what the other fields leave.
        let more = (view.room[0] - around - own).max(0.0);
        let mut left = sizes.gutter;
        let mut columns = Vec::new();
        for (at, field) in list.fields().iter().enumerate() {
            let wide = field.width + if at == 0 { more } else { 0.0 };
            if at == 0 {
                self.first = wide;
            }
            columns.push((&field.id, left, wide));
            left += wide;
        }
        let wide = own + more + around;
        let mut top = sizes.row;
        for at in 0..self.sections.len() {
            if self.sections[at].group.is_some() {
                let area = [0.0, top, wide, sizes.row];
                self.put(Part::Section(at), Layer::Base, area);
                top += sizes.row;
            }
            let ids: Vec<Id> = (self.sections[at].members.iter())
                .map(|record| record.id.clone())
                .collect();
            for id in ids {
                if view.sees(top, sizes.row) {
                    let area = [0.0, top, sizes.gutter, sizes.row];
                    self.put(Part::Handle(id.clone()), Layer::Base, area);
                    for (field, left, wide) in &columns {
                        let part = Part::Cell(id.clone(), (*field).clone());
                        self.put(part, Layer::Base, [*left, top, *wide, sizes.row]);
                    }
                }
                top += sizes.row;
            }
            let area = [sizes.gutter, top, self.first, sizes.row];
            self.put(Part::Add(at, 0), Layer::Base, area);
            top += sizes.row;
        }
        for (field, left, wide) in &columns {
            let area = [*left, 0.0, *wide, sizes.row];
            self.put(Part::Field((*field).clone()), Layer::Head, area);
        }
        for (field, left, wide) in &columns {
            let area = [left + wide - EDGE, 0.0, 2.0 * EDGE, sizes.row];
            self.put(Part::Edge((*field).clone()), Layer::Head, area);
        }
        let area = [left, 0.0, sizes.row, sizes.row];
        self.put(Part::AddField, Layer::Head, area);
        self.fixed = [sizes.row, 0.0];
        self.size = [wide.max(view.room[0]), (top + sizes.gap).max(view.room[1])];
    }

    /// The cards of each lane by column, and how much room they and what adds one need.
    fn lanes(&self, list: &Records, sizes: Sizes, high: f32) -> Vec<(Vec<Vec<Id>>, f32)> {
        let Some(field) = list.column_field() else {
            return Vec::new();
        };
        let lane = |section: &Section<'_>| {
            let of = |group: &RecordGroup| -> Vec<Id> {
                (section.members.iter())
                    .filter(|record| list.belongs(record, field, group))
                    .map(|record| record.id.clone())
                    .collect()
            };
            let cells: Vec<Vec<Id>> = self.columns.iter().map(of).collect();
            let most = cells.iter().map(Vec::len).max().unwrap_or(0) as f32;
            let tall = most * (high + sizes.gap) + sizes.row + 2.0 * sizes.gap;
            (cells, tall)
        };
        self.sections.iter().map(lane).collect()
    }

    fn board(&mut self, list: &Records, view: &View) {
        let Some(field) = list.column_field() else {
            return;
        };
        self.columns = list.groups_by(field);
        let sizes = view.sizes;
        let count = self.columns.len() as f32;
        let between = sizes.pad;
        let each = (view.room[0] - between) / count - between;
        let wide = each.clamp(COLUMN[0], COLUMN[1]);
        let step = wide + between;
        let high = sizes.card(facts(list).next().is_some());
        let full = between + count * step;
        let head = sizes.heads(field.choices().iter().any(|choice| !choice.rule.is_empty()));
        let mut top = head;
        let lanes = self.lanes(list, sizes, high);
        // What is left of the room goes to all lanes alike, so that there is more to aim at.
        let used: f32 = lanes.iter().map(|(_, tall)| tall + sizes.gap).sum();
        let titled = self.sections.iter().filter(|s| s.group.is_some()).count() as f32;
        let used = top + used + titled * sizes.row - sizes.gap + between;
        // Whole points, so that no rounding makes the board higher than its room.
        let spare = ((view.room[1] - used).max(0.0) / lanes.len().max(1) as f32).floor();
        for (at, (cells, tall)) in lanes.into_iter().enumerate() {
            let tall = tall + spare;
            if self.sections[at].group.is_some() {
                let area = [0.0, top, full, sizes.row];
                self.put(Part::Section(at), Layer::Base, area);
                top += sizes.row;
            }
            for (column, cards) in cells.into_iter().enumerate() {
                let left = between + column as f32 * step;
                self.put(
                    Part::Ground(at, column),
                    Layer::Base,
                    [left, top, wide, tall],
                );
                let mut y = top + sizes.gap;
                let (left, wide) = (left + sizes.gap, wide - 2.0 * sizes.gap);
                for card in cards {
                    if view.sees(y, high) {
                        self.put(Part::Card(card), Layer::Base, [left, y, wide, high]);
                    }
                    y += high + sizes.gap;
                }
                self.put(
                    Part::Add(at, column),
                    Layer::Base,
                    [left, y, wide, sizes.row],
                );
            }
            top += tall + sizes.gap;
        }
        for column in 0..self.columns.len() {
            let area = [between + column as f32 * step, 0.0, wide, head];
            self.put(Part::Column(column), Layer::Head, area);
        }
        self.fixed = [head, 0.0];
        // Columns that share the room fill it, whatever rounding makes of their sum.
        let shared = each >= COLUMN[0];
        self.size = [
            if shared {
                view.room[0]
            } else {
                full.max(view.room[0])
            },
            (top - sizes.gap + between).max(view.room[1]),
        ];
    }

    fn time(&mut self, list: &Records, view: &View) {
        if list.span_fields() == [None, None] {
            return;
        }
        let sizes = view.sizes;
        let side = NAMES.0.min(view.room[0] * NAMES.1).round();
        let start = view.today.unwrap_or(START);
        let [from, mut to] = (view.time.or_else(|| list.time_range()))
            .unwrap_or_else(|| list.range_around([start; 2]));
        let day = match list.scale {
            TimeScale::Days => 32.0,
            TimeScale::Weeks => 12.0,
            TimeScale::Months => 4.0,
        };
        let need = ((view.room[0] - side) / day).ceil() as i64;
        to = to.max(from + need.max(1));
        let axis = Axis {
            from,
            to,
            day,
            left: side,
        };
        self.axis = axis;
        let wide = axis.x(to);
        let mut top = 2.0 * sizes.row;
        for at in 0..self.sections.len() {
            if self.sections[at].group.is_some() {
                let area = [0.0, top, side, sizes.row];
                self.put(Part::Section(at), Layer::Side, area);
                top += sizes.row;
            }
            let members: Vec<(Id, Option<[i64; 2]>)> = (self.sections[at].members.iter())
                .map(|record| (record.id.clone(), list.days_of(record)))
                .collect();
            for (id, days) in members {
                if view.sees(top, sizes.row) {
                    let area = [side, top, wide - side, sizes.row];
                    self.put(Part::Track(id.clone()), Layer::Base, area);
                    if let Some([first, last]) = days {
                        // A bar beyond the time that shows waits at its edge.
                        let [x, end] = [first, last + 1].map(|d| axis.x(d.clamp(from, to)));
                        let area = [x, top + sizes.small, end - x, sizes.row - 2.0 * sizes.small];
                        self.put(Part::Bar(id.clone()), Layer::Base, area);
                    }
                    let area = [0.0, top, side, sizes.row];
                    self.put(Part::Name(id), Layer::Side, area);
                }
                top += sizes.row;
            }
            let area = [0.0, top, side, sizes.row];
            self.put(Part::Add(at, 0), Layer::Side, area);
            top += sizes.row;
        }
        for (from, to, upper) in stretches(list.scale, from, to) {
            let (part, y) = if upper {
                (Part::Era(from), 0.0)
            } else {
                (Part::Time(from), sizes.row)
            };
            let x = axis.x(from).max(side);
            let area = [x, y, axis.x(to) - x, sizes.row];
            self.put(part, Layer::Head, area);
        }
        self.fixed = [2.0 * sizes.row, side];
        self.size = [wide.max(view.room[0]), (top + sizes.gap).max(view.room[1])];
    }

    /// The part at a place of the content, which has been scrolled this far.
    pub(super) fn at(&self, at: [f32; 2], scrolled: [f32; 2]) -> Option<&Item> {
        let fixed = [at[0] - scrolled[0], at[1] - scrolled[1]];
        let head = fixed[1] < self.fixed[0];
        let side = fixed[0] < self.fixed[1];
        let (layer, at) = match (head, side) {
            (true, true) => (Layer::Corner, fixed),
            (true, false) => (Layer::Head, [at[0], fixed[1]]),
            (false, true) => (Layer::Side, [fixed[0], at[1]]),
            (false, false) => (Layer::Base, at),
        };
        let within = |item: &&Item| {
            let [x, y, w, h] = item.area;
            // The ends of a bar reach a little beyond it.
            let more = if matches!(item.part, Part::Bar(_)) {
                GRIP
            } else {
                0.0
            };
            at[0] >= x - more && at[0] < x + w + more && at[1] >= y && at[1] < y + h
        };
        let mut found = self.items.iter().rev().filter(|item| item.layer == layer);
        found.find(within)
    }

    /// The place of a part.
    pub(super) fn place(&self, part: &Part) -> Option<&Item> {
        self.items.iter().find(|item| item.part == *part)
    }

    /// Where a card goes that is held with its middle at a place: the section, the column and the card
    /// that it comes before.
    pub(super) fn slot(
        &self,
        at: [f32; 2],
        held: Option<&Id>,
    ) -> Option<(usize, usize, Option<Id>)> {
        let far = |area: [f32; 4]| {
            let beside = |i: usize| {
                (area[i] - at[i])
                    .max(at[i] - area[i] - area[i + 2])
                    .max(0.0)
            };
            beside(0) + beside(1)
        };
        let grounds = self.items.iter().filter_map(|item| match item.part {
            Part::Ground(section, column) => Some((section, column, item.area)),
            _ => None,
        });
        let (section, column, ground) = grounds.min_by(|a, b| far(a.2).total_cmp(&far(b.2)))?;
        let below = self.items.iter().find_map(|item| match &item.part {
            Part::Card(card) => {
                let [x, y, w, h] = item.area;
                let inside = x >= ground[0]
                    && x + w <= ground[0] + ground[2]
                    && y >= ground[1]
                    && y + h <= ground[1] + ground[3];
                (Some(card) != held && inside && at[1] < y + h / 2.0).then(|| card.clone())
            }
            _ => None,
        });
        Some((section, column, below))
    }

    /// Where a line of a table goes that is held at a height: the section and the record that it comes
    /// before.
    pub(super) fn gap(&self, y: f32, held: Option<&Id>, row: f32) -> Option<(usize, Option<Id>)> {
        let mut top = row;
        for (at, section) in self.sections.iter().enumerate() {
            if section.group.is_some() {
                top += row;
            }
            for record in &section.members {
                if y < top + row / 2.0 && Some(&record.id) != held {
                    return Some((at, Some(record.id.clone())));
                }
                top += row;
            }
            // The line that adds a record ends the section.
            top += row;
            if y < top {
                return Some((at, None));
            }
        }
        Some((self.sections.len().checked_sub(1)?, None))
    }
}

/// The stretches of the two lines of the time axis: their first day, the day after their last one and
/// whether they stand in the upper line.
fn stretches(scale: TimeScale, from: i64, to: i64) -> Vec<(i64, i64, bool)> {
    use crate::model::canvas::{date_of, month_from, weekday_of};
    let mut out = Vec::new();
    let mut cut = |upper: bool, next: &dyn Fn(i64) -> i64| {
        let mut at = from;
        while at < to {
            let end = next(at).max(at + 1).min(to);
            out.push((at, end, upper));
            at = end;
        }
    };
    let month = |day: i64| month_from(day, 1);
    let year = |day: i64| {
        let left = date_of(day).map_or(1, |(_, month, _)| 13 - i64::from(month));
        month_from(day, left)
    };
    match scale {
        TimeScale::Days => {
            cut(true, &month);
            cut(false, &|day| day + 1);
        }
        TimeScale::Weeks => {
            cut(true, &month);
            cut(false, &|day| day + 7 - i64::from(weekday_of(day)));
        }
        TimeScale::Months => {
            cut(true, &year);
            cut(false, &month);
        }
    }
    out
}
