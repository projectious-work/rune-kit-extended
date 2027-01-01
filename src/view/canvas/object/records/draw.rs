//! What the parts of a list look like.

use rune::{Align, Color, Cursor, El, TextStyle, col, el, icon, row, text};
use rune_kit::{Kit, glyphs};

use super::act::Spot;
use super::plan::{Item, Layer, Part, Plan, Sizes, facts};
use super::pointer::group_name;
use crate::model::base::Id;
use crate::model::base::effort;
use crate::model::canvas::{
    CardTask, FieldKind, Hue, Layout, Record, RecordField, RecordGroup, RecordValue, Records,
    TimeScale, date_of, weekday_of,
};
use crate::view::messages::{CanvasRecordsMessages, InputMessages, Written, fill};
use crate::view::tokens::{CanvasTokens, Design, Measures, blend, caption, measures};

/// How much of the accent the ground of what is chosen has.
const TINT: f32 = 0.08;
/// The least width of a bar that says its days.
const SAYS: f32 = 112.0;

/// What parts are drawn with.
pub(super) struct Face<'a> {
    pub(super) kit: &'a Kit,
    pub(super) tokens: CanvasTokens,
    pub(super) layout: Measures,
    pub(super) sizes: Sizes,
    pub(super) messages: &'a CanvasRecordsMessages,
    pub(super) written: Written,
    pub(super) list: &'a Records,
    pub(super) key: &'a str,
    /// The chosen field, if the user is in the list.
    pub(super) at: Option<&'a Spot>,
    /// The records that a pointer drags, or that would come from beside the list.
    pub(super) held: &'a [Id],
    /// Whether what is held has left the list, which then shows only where it was.
    pub(super) out: bool,
    /// Whether the user is in the list, so that it shows what can be done.
    pub(super) live: bool,
    pub(super) today: Option<i64>,
}

impl<'a> Face<'a> {
    pub(super) fn new(
        kit: &'a Kit,
        list: &'a Records,
        messages: &'a CanvasRecordsMessages,
        key: &'a str,
    ) -> Face<'a> {
        Face {
            kit,
            tokens: kit.ext::<CanvasTokens>().into_owned(),
            layout: measures(kit),
            sizes: Sizes::of(kit),
            messages,
            written: Written::of(kit),
            list,
            key,
            at: None,
            held: &[],
            out: false,
            live: false,
            today: None,
        }
    }

    fn of(hue: Hue) -> usize {
        Hue::ALL.iter().position(|h| *h == hue).unwrap_or_default()
    }

    pub(super) fn ink(&self, hue: Hue) -> Color {
        self.tokens.ink[Face::of(hue)]
    }

    pub(super) fn area(&self, hue: Hue) -> Color {
        self.tokens.area[Face::of(hue)]
    }

    /// The ground of the list.
    pub(super) fn ground(&self) -> Color {
        blend(self.kit.c.bg_base, self.kit.c.page)
    }

    /// The ground of its heads, a little apart from it.
    fn quiet(&self) -> Color {
        blend(self.kit.c.layer_01, self.ground())
    }

    fn chosen(&self) -> Color {
        self.ground().mix(self.tokens.chosen, TINT)
    }

    /// The key of a record in this layout.
    pub(super) fn record_key(&self, record: &Id) -> String {
        format!("{}/record/{}", self.key, record.key_part())
    }

    pub(super) fn cell_key(&self, spot: &Spot) -> String {
        let field = spot.field.key_part();
        format!("{}/cell/{}/{field}", self.key, spot.record.key_part())
    }

    pub(super) fn line(&self, words: impl Into<String>, style: TextStyle, color: Color) -> El {
        text(effort::name(&words.into()))
            .font(style)
            .color(color)
            .single_line()
            .truncate()
            .min_w(0.0)
    }

    /// A day as people write it.
    pub(super) fn day(&self, day: i64) -> String {
        date_of(day).map_or_else(String::new, |(y, m, d)| self.written.day(y, m, d))
    }

    fn day_short(&self, day: i64) -> String {
        date_of(day).map_or_else(String::new, |(y, m, d)| self.written.day_short(y, m, d))
    }

    /// A value as people read it.
    pub(super) fn words(&self, field: &RecordField, value: &RecordValue) -> String {
        match value {
            RecordValue::Date(day) => self.day(*day),
            RecordValue::Number(number) => self.written.amount(&number.to_string()),
            RecordValue::Check(yes) => {
                let words = if *yes {
                    &self.messages.checked
                } else {
                    &self.messages.unchecked
                };
                fill(words, &[("field", &field.name)])
            }
            RecordValue::Tasks(steps) => self.steps(steps),
            value => field.write(value, '.'),
        }
    }

    /// How many steps are done, in words.
    fn steps(&self, steps: &[CardTask]) -> String {
        let done = steps.iter().filter(|step| step.done).count().to_string();
        let known = [("done", done), ("count", steps.len().to_string())];
        let known = known
            .each_ref()
            .map(|(name, count)| (*name, count.as_str()));
        fill(&self.messages.steps, &known)
    }

    /// How much work something is.
    fn estimate(&self, number: f64) -> El {
        let style = caption(self.kit);
        row()
            .h(style.line_height + self.sizes.small)
            .items_center()
            .px(self.sizes.small)
            .radius(self.layout.shape.small)
            .border(self.layout.shape.line, self.kit.c.border_strong)
            .child(
                text(self.written.amount(&number.to_string()))
                    .font(style)
                    .color(self.kit.c.text_base)
                    .single_line(),
            )
    }

    fn name(&self, record: &Record) -> String {
        let name = self.list.name_of(record).trim();
        if name.is_empty() {
            self.messages.unnamed.clone()
        } else {
            name.replace('\n', " ")
        }
    }

    /// The word of a choice on its color.
    pub(super) fn chip(&self, name: &str, hue: Hue) -> El {
        let style = caption(self.kit);
        row()
            .h(style.line_height + self.sizes.small)
            .items_center()
            .px(self.sizes.gap)
            .radius(self.layout.shape.small)
            .fill(self.area(hue))
            .min_w(0.0)
            .child(self.line(name, style, self.ink(hue)))
    }

    /// What stands in a field.
    pub(super) fn value(&self, field: &RecordField, value: Option<&RecordValue>) -> El {
        let kit = self.kit;
        let body = kit.ty.ui;
        match (&field.kind, value) {
            (FieldKind::Check, value) => self.check(value == Some(&RecordValue::Check(true))),
            (FieldKind::Choice(_), Some(RecordValue::Choice(id))) => match field.choice(id) {
                Some(choice) => self.chip(&choice.name, choice.color),
                None => el(),
            },
            (FieldKind::Number, Some(value)) => self
                .line(self.words(field, value), body, kit.c.text_base)
                .align(Align::End)
                .grow(1.0),
            (_, Some(value)) => {
                let words = self.words(field, value).replace('\n', " ");
                self.line(words, body, kit.c.text_base).grow(1.0)
            }
            (_, None) => el(),
        }
    }

    pub(super) fn check(&self, yes: bool) -> El {
        let side = self.layout.icon.regular;
        let edge = if yes {
            self.ink(Hue::Green)
        } else {
            self.kit.ext::<Design>().state.control_edge
        };
        let sign =
            yes.then(|| icon(&glyphs::CHECK, self.layout.icon.small).color(self.ink(Hue::Green)));
        row()
            .size(side, side)
            .items_center()
            .justify_center()
            .radius(self.layout.shape.small)
            .border(self.layout.shape.line, edge)
            .children(sign)
    }

    /// One part of the plan at its place.
    pub(super) fn part(&self, plan: &Plan<'_>, item: &Item) -> El {
        let [x, y, w, h] = item.area;
        // What stays at the left is drawn in a strip of its own, and so is what stays at the top.
        let part = match &item.part {
            Part::Section(at) => self.section(plan, *at),
            Part::Field(field) => self.field(field),
            Part::Edge(_) => el().cursor(Cursor::ResizeColumn),
            Part::AddField => self.add_field(),
            Part::Handle(record) => self.handle(record),
            Part::Cell(record, field) => self.cell(record, field),
            Part::Add(section, column) => self.add(*section, *column),
            Part::Column(at) => self.column(plan, *at),
            Part::Ground(section, column) => self.column_ground(plan, *section, *column),
            Part::Card(record) => self.card_or_room(record),
            Part::Name(record) => self.beside(record),
            Part::Track(record) => self.track(record),
            Part::Bar(record) => self.bar(record, w),
            Part::Era(day) => self.era(*day, w),
            Part::Time(day) => self.time(*day, w),
        };
        part.absolute(x, y).size(w, h)
    }

    /// The heading of a section.
    fn section(&self, plan: &Plan<'_>, at: usize) -> El {
        let Some(section) = plan.sections.get(at) else {
            return el();
        };
        let Some((group, field)) = section.group.as_ref().zip(self.list.section_field()) else {
            return el();
        };
        let name = group_name(group, &field.name, self.messages);
        let count = section.members.len().to_string();
        row()
            .key(format!("{}/section/{at}", self.key))
            .role("heading")
            .label(format!("{name}, {count}"))
            .items_center()
            .px(self.sizes.pad)
            .gap(self.sizes.gap)
            .child(self.group(group, &name))
            .child(self.line(count, caption(self.kit), self.kit.c.text_muted))
    }

    fn group(&self, group: &RecordGroup, name: &str) -> El {
        match group.color {
            Some(hue) => self.chip(name, hue),
            None => self.line(name, self.kit.ty.ui_medium, self.kit.c.text_base),
        }
    }

    /// The name of a field over its column.
    fn field(&self, id: &Id) -> El {
        let Some(field) = self.list.field(id) else {
            return el();
        };
        let sorted = self.list.sorts.iter().find(|sort| sort.field == *id);
        let sign = sorted.map(|sort| {
            let sign = if sort.falling {
                &glyphs::CHEVRON_DOWN
            } else {
                &glyphs::CHEVRON_UP
            };
            icon(sign, self.layout.icon.small).color(self.kit.c.icon_muted)
        });
        let name = self.line(field.name.clone(), caption(self.kit), self.kit.c.text_muted);
        let mut out = row()
            .key(format!("{}/field/{}", self.key, id.key_part()))
            .role("columnheader")
            .label(field.name.clone())
            .items_center()
            .gap(self.sizes.small)
            .px(self.sizes.gap);
        if field.kind == FieldKind::Number {
            out = out.justify_end();
        }
        out.child(name).children(sign)
    }

    fn add_field(&self) -> El {
        if !self.live {
            return el();
        }
        row()
            .key(format!("{}/add-field", self.key))
            .role("button")
            .label(self.messages.add_field.clone())
            .items_center()
            .justify_center()
            .cursor(Cursor::Pointer)
            .child(icon(&glyphs::PLUS, self.layout.icon.small).color(self.kit.c.icon_muted))
    }

    /// The two short lines by which a line of a table is taken.
    fn handle(&self, record: &Id) -> El {
        let on = self.at.is_some_and(|spot| spot.record == *record);
        let mut out = row().items_center().justify_center();
        if on {
            out = out.fill(self.chosen());
        }
        if !self.live || !self.list.sorts.is_empty() {
            return out;
        }
        let line = || {
            el().size(self.sizes.gap, self.layout.shape.line_strong)
                .radius(self.layout.shape.line)
                .fill(self.kit.c.icon_faint)
        };
        out.cursor(Cursor::Grab).child(
            col()
                .gap(self.layout.shape.line_strong)
                .child(line())
                .child(line()),
        )
    }

    fn cell(&self, record: &Id, field: &Id) -> El {
        let Some((of, record)) = self.list.field(field).zip(self.list.record(record)) else {
            return el();
        };
        let value = record.values.get(field);
        let first = self.list.fields().first().is_some_and(|f| f.id == *field);
        let shown = if first {
            let name = self.list.name_of(record).trim();
            let ink = if name.is_empty() {
                self.kit.c.text_muted
            } else {
                self.kit.c.text_strong
            };
            self.line(self.name(record), self.kit.ty.ui_medium, ink)
        } else {
            self.value(of, value)
        };
        let spot = Spot {
            record: record.id.clone(),
            field: field.clone(),
        };
        let said = value.map_or_else(String::new, |value| self.words(of, value));
        let said = if of.kind == FieldKind::Check {
            said
        } else {
            format!("{}: {said}", of.name)
        };
        let mut out = row()
            .key(self.cell_key(&spot))
            .role("gridcell")
            .label(said)
            .items_center()
            .px(self.sizes.gap)
            .child(shown);
        if self.at.is_some_and(|at| at.record == spot.record) {
            out = out.fill(self.chosen());
        }
        if self.at == Some(&spot) {
            out = out
                .focus_selected(true)
                .border(self.layout.shape.line_strong, self.tokens.chosen);
        }
        if self.held.contains(&spot.record) {
            out = out.fill(self.chosen());
            out = out.opacity(self.kit.ext::<Design>().state.disabled_opacity);
        }
        out
    }

    /// The button that adds a record. It keeps quiet until the user is in the list.
    fn add(&self, section: usize, column: usize) -> El {
        if !self.live {
            return el();
        }
        let ink = self.kit.c.text_muted;
        row()
            .key(format!("{}/add/{section}/{column}", self.key))
            .role("button")
            .label(self.messages.add.clone())
            .items_center()
            .gap(self.sizes.small)
            .px(self.sizes.gap)
            .radius(self.layout.shape.control)
            .cursor(Cursor::Pointer)
            .child(icon(&glyphs::PLUS, self.layout.icon.small).color(self.kit.c.icon_muted))
            .child(self.line(self.messages.add.clone(), caption(self.kit), ink))
    }

    /// The heading of a column of cards with their number.
    fn column(&self, plan: &Plan<'_>, at: usize) -> El {
        let Some((group, field)) = plan.columns.get(at).zip(self.list.column_field()) else {
            return el();
        };
        let name = group_name(group, &field.name, self.messages);
        let load = self.list.load(field, group);
        let count = match load.limit {
            // What a filter hides counts for the limit, too.
            Some(limit) => self.full(load.count, limit),
            None => {
                let all = plan.sections.iter().flat_map(|section| &section.members);
                let count = all.filter(|record| self.list.belongs(record, field, group));
                count.count().to_string()
            }
        };
        let over = load.is_over();
        let ink = if over {
            self.ink(Hue::Red)
        } else {
            self.kit.c.text_muted
        };
        let mut said = vec![if over {
            self.over(&name, load.count, load.limit)
        } else {
            format!("{name}, {count}")
        }];
        // Where nothing is estimated, a zero would say nothing.
        let sum = load.estimate.filter(|sum| *sum != 0.0);
        if let Some(sum) = sum {
            let sum = self.written.amount(&sum.to_string());
            said.push(fill(&self.messages.sum, &[("sum", &sum)]));
        }
        let rule = match &group.value {
            Some(RecordValue::Choice(id)) => field.choice(id).map(|choice| choice.rule.trim()),
            _ => None,
        };
        let rule = rule.filter(|rule| !rule.is_empty());
        said.extend(rule.map(str::to_owned));
        let sign = over.then(|| icon(&glyphs::WARNING, self.layout.icon.small).color(ink));
        let style = caption(self.kit);
        let first = row()
            .h(self.sizes.row)
            .w_full()
            .items_center()
            .gap(self.sizes.gap)
            .child(self.group(group, &name))
            .children(sign)
            .child(text(count).font(style).color(ink).single_line())
            .child(el().grow(1.0))
            .children(sum.map(|sum| self.estimate(sum)));
        let rule = rule.map(|rule| {
            text(effort::name(rule))
                .font(style)
                .color(self.kit.c.text_muted)
                .wrap()
                .max_lines(2)
        });
        col()
            .key(format!("{}/column/{at}", self.key))
            .role("heading")
            .label(said.join(", "))
            .px(self.sizes.gap)
            .child(first)
            .children(rule)
    }

    fn full(&self, count: usize, limit: u32) -> String {
        let known = [("count", count.to_string()), ("limit", limit.to_string())];
        let known = known
            .each_ref()
            .map(|(name, count)| (*name, count.as_str()));
        fill(&self.messages.full, &known)
    }

    fn over(&self, column: &str, count: usize, limit: Option<u32>) -> String {
        over_words(self.messages, column, count, limit)
    }

    /// The color of the column in which a record stands.
    fn hue_of(&self, record: &Id) -> Option<Hue> {
        let field = self.list.column_field()?;
        match self.list.record(record)?.values.get(&field.id)? {
            RecordValue::Choice(id) => field.choice(id).map(|choice| choice.color),
            _ => None,
        }
    }

    /// The ground of a column. Where a card would land, it shows the color of the column; a column with
    /// more than its limit has a red edge.
    fn column_ground(&self, plan: &Plan<'_>, section: usize, column: usize) -> El {
        let ground = el().radius(self.layout.shape.panel).fill(self.quiet());
        let parts = plan.sections.get(section).zip(plan.columns.get(column));
        let Some(((section, group), field)) = parts.zip(self.list.column_field()) else {
            return ground;
        };
        let held = |record: &&Record| self.held.contains(&record.id);
        let mut lands = section.members.iter().copied().filter(held);
        if !self.out && lands.any(|record| self.list.belongs(record, field, group)) {
            let edge = group.color.map_or(self.tokens.chosen, |hue| self.ink(hue));
            return ground.border(self.layout.shape.line_strong, edge);
        }
        if self.list.load(field, group).is_over() {
            return ground.border(self.layout.shape.line, self.ink(Hue::Red));
        }
        ground
    }

    fn card_or_room(&self, record: &Id) -> El {
        if self.held.contains(record) {
            // The room that the held card would take, in the color of its column.
            let hue = self.hue_of(record).filter(|_| !self.out);
            let (ground, edge) = match hue {
                Some(hue) => (self.area(hue), self.ink(hue)),
                None if self.out => (self.quiet(), self.kit.c.border_strong),
                None => (self.chosen(), self.tokens.chosen),
            };
            return el()
                .key(self.record_key(record))
                .radius(self.layout.shape.control)
                .fill(ground)
                .border(self.layout.shape.line, edge);
        }
        self.list
            .record(record)
            .map_or_else(el, |record| self.card(record))
    }

    /// A card: its name and one line with what else is known.
    pub(super) fn card(&self, record: &Record) -> El {
        let on = self.at.is_some_and(|spot| spot.record == record.id);
        let (width, edge) = if on {
            (self.layout.shape.line_strong, self.tokens.chosen)
        } else {
            (self.layout.shape.line, self.kit.c.border_base)
        };
        let style = caption(self.kit);
        let mut said = Vec::new();
        let mut chips = Vec::new();
        let mut words = Vec::new();
        let (mut steps, mut estimate) = (None, None);
        let weighs = self.list.estimate_field().map(|field| &field.id);
        for field in facts(self.list) {
            let Some(value) = record.values.get(&field.id) else {
                continue;
            };
            said.push(format!("{}: {}", field.name, self.words(field, value)));
            match (value, field.choices()) {
                (RecordValue::Choice(id), _) => {
                    chips.extend(field.choice(id).map(|c| self.chip(&c.name, c.color)));
                }
                (RecordValue::Date(_), _) if self.dates(record).is_some() => {}
                (RecordValue::Tasks(all), _) if steps.is_none() => {
                    let done = all.iter().filter(|step| step.done).count();
                    let ink = self.kit.c.text_muted;
                    steps = Some([
                        icon(&glyphs::CHECK, self.layout.icon.small).color(ink),
                        text(format!("{done}/{}", all.len()))
                            .font(style)
                            .color(ink)
                            .single_line(),
                    ]);
                }
                (RecordValue::Number(number), _) if weighs == Some(&field.id) => {
                    estimate = Some(self.estimate(*number));
                }
                (value, _) => words.push(self.words(field, value).replace('\n', " ")),
            }
        }
        if self.dates(record).is_some() {
            // The room is short; the day on which it is due says most.
            words.extend(self.list.days_of(record).map(|[_, to]| self.day_short(to)));
        }
        let has_facts = facts(self.list).next().is_some();
        let facts = has_facts.then(|| {
            row()
                .h(style.line_height + self.sizes.small)
                .items_center()
                .gap(self.sizes.gap)
                .min_w(0.0)
                .children(chips)
                .child(
                    self.line(words.join(" · "), style, self.kit.c.text_muted)
                        .grow(1.0),
                )
                .children(steps.map(|parts| {
                    row()
                        .items_center()
                        .gap(self.layout.shape.line_strong)
                        .children(parts)
                }))
                .children(estimate)
        });
        let name = self.name(record);
        col()
            .key(self.record_key(&record.id))
            .role("option")
            .label(name.clone())
            .description(said.join(", "))
            .focus_selected(on)
            .padding(self.sizes.inside())
            .gap(self.sizes.gap)
            .radius(self.layout.shape.control)
            .fill(self.ground())
            .border(width, edge)
            .cursor(Cursor::Grab)
            .child(
                text(effort::name(&name))
                    .font(self.kit.ty.ui_medium)
                    .color(self.kit.c.text_strong)
                    .wrap()
                    .max_lines(2)
                    .grow(1.0)
                    .a11y_hidden(),
            )
            .children(facts.map(El::a11y_hidden))
    }

    /// The days of a record in short, where its start and end are fields.
    fn dates(&self, record: &Record) -> Option<String> {
        if self.list.span_fields().iter().any(Option::is_none) {
            return None;
        }
        let [from, to] = self.list.days_of(record)?;
        if from == to {
            return Some(self.day_short(from));
        }
        let days = [("from", self.day_short(from)), ("to", self.day_short(to))];
        let days = days.each_ref().map(|(name, day)| (*name, day.as_str()));
        Some(fill(&self.messages.span, &days))
    }

    /// The name of a record beside the time line.
    fn beside(&self, record: &Id) -> El {
        let Some(record) = self.list.record(record) else {
            return el();
        };
        let on = self.at.is_some_and(|spot| spot.record == record.id);
        let ground = if on { self.chosen() } else { self.ground() };
        row()
            .items_center()
            .px(self.sizes.pad)
            .fill(ground)
            .child(self.line(
                self.name(record),
                self.kit.ty.ui_medium,
                self.kit.c.text_strong,
            ))
    }

    /// The line of a record behind its bar. It speaks for the record.
    fn track(&self, record: &Id) -> El {
        let Some(record) = self.list.record(record) else {
            return el();
        };
        let on = self.at.is_some_and(|spot| spot.record == record.id);
        let days = self.list.days_of(record).map_or_else(
            || self.messages.undated.clone(),
            |[from, to]| {
                let (from, to) = (self.day(from), self.day(to));
                fill(&self.messages.span, &[("from", &from), ("to", &to)])
            },
        );
        let mut out = row()
            .key(self.record_key(&record.id))
            .role("option")
            .label(self.name(record))
            .description(days)
            .focus_selected(on)
            .items_center();
        if on {
            out = out.fill(self.chosen());
        }
        out
    }

    fn bar(&self, record: &Id, wide: f32) -> El {
        let Some(record) = self.list.record(record) else {
            return el();
        };
        let on = self.at.is_some_and(|spot| spot.record == record.id);
        let color =
            self.list
                .column_field()
                .and_then(|field| match record.values.get(&field.id)? {
                    RecordValue::Choice(id) => field.choice(id).map(|choice| choice.color),
                    _ => None,
                });
        let hue = color.unwrap_or(Hue::Blue);
        let (width, edge) = if on {
            (self.layout.shape.line_strong, self.tokens.chosen)
        } else {
            (self.layout.shape.line, self.ink(hue))
        };
        let says = (wide >= SAYS).then(|| self.dates(record)).flatten();
        let says = says.map(|days| self.line(days, caption(self.kit), self.ink(hue)));
        row()
            .a11y_hidden()
            .items_center()
            .px(self.sizes.gap)
            .radius(self.layout.shape.control)
            .fill(self.area(hue))
            .border(width, edge)
            .cursor(Cursor::Grab)
            .children(says)
    }

    /// A month or a year over the axis.
    fn era(&self, day: i64, wide: f32) -> El {
        let name = match (self.list.scale, date_of(day)) {
            (TimeScale::Months, Some((year, ..))) => year.to_string(),
            (_, Some((year, month, _))) if wide > 72.0 => self.written.month(year, month),
            (_, Some((_, month, _))) if wide > 32.0 => self.written.month_short(month),
            _ => String::new(),
        };
        row().items_center().px(self.sizes.small).child(self.line(
            name,
            self.kit.ty.ui_medium,
            self.kit.c.text_base,
        ))
    }

    /// A day, a week or a month on the axis.
    fn time(&self, day: i64, wide: f32) -> El {
        let name = match (self.list.scale, date_of(day)) {
            (_, Some((_, month, _))) if self.list.scale == TimeScale::Months => {
                self.written.month_short(month)
            }
            (_, Some((_, _, date))) => date.to_string(),
            _ => String::new(),
        };
        // A stretch that the edge cuts has no room for its name.
        let name = if wide < 22.0 { String::new() } else { name };
        row().items_center().px(self.sizes.small).child(self.line(
            name,
            caption(self.kit),
            self.kit.c.text_muted,
        ))
    }

    /// The fine lines behind the parts, and the ground of free days.
    pub(super) fn rules(&self, plan: &Plan<'_>) -> Vec<El> {
        let line = self.layout.shape.line;
        let mut out = Vec::new();
        let mut put = |[x, y, w, h]: [f32; 4], color: Color| {
            out.push(el().absolute(x, y).size(w, h).fill(color).a11y_hidden());
        };
        let faint = self.kit.c.border_muted;
        let [wide, high] = plan.size;
        // The ground of free days lies below all lines.
        for item in &plan.items {
            let [x, _, w, _] = item.area;
            if let Part::Time(day) = item.part
                && self.list.scale == TimeScale::Days
                && weekday_of(day) > 4
            {
                put([x, plan.fixed[0], w, high - plan.fixed[0]], self.quiet());
            }
        }
        for item in &plan.items {
            let [x, y, w, h] = item.area;
            match &item.part {
                Part::Time(_) => {
                    // The first one would stand beside the edge of the names.
                    if x > plan.fixed[1] {
                        put([x, plan.fixed[0], line, high - plan.fixed[0]], faint);
                    }
                }
                Part::Handle(_) => put([0.0, y + h - line, wide, line], faint),
                Part::Track(_) => put([x, y + h - line, w, line], faint),
                _ => {}
            }
        }
        if let Some(day) = self.today
            && plan.axis.day > 0.0
            && (plan.axis.from..plan.axis.to).contains(&day)
        {
            // In the middle of the day.
            let x = plan.axis.x(day) + plan.axis.day / 2.0;
            let strong = self.layout.shape.line_strong;
            let area = [x, plan.fixed[0], strong, high - plan.fixed[0]];
            put(area, self.ink(Hue::Red));
        }
        out
    }

    /// The ground of what stays at the top or at the left while the rest scrolls.
    pub(super) fn strip(&self, plan: &Plan<'_>, layer: Layer, parts: Vec<El>) -> El {
        let line = self.layout.shape.line;
        let faint = self.kit.c.border_muted;
        let [head, side] = plan.fixed;
        let [wide, high] = plan.size;
        let ([w, h], edge) = match layer {
            Layer::Side => (
                [side, high],
                el().absolute(side - line, 0.0).size(line, high),
            ),
            _ => (
                [wide, head],
                el().absolute(0.0, head - line).size(wide, line),
            ),
        };
        let strip = el()
            .absolute(0.0, 0.0)
            .size(w, h)
            .fill(self.ground())
            .children(parts)
            // The columns of cards have their own ground.
            .children(
                (self.list.layout != Layout::Columns).then(|| edge.fill(faint).a11y_hidden()),
            );
        match layer {
            Layer::Side => strip.sticky_left(0.0),
            _ => strip.sticky_top(0.0),
        }
    }

    /// The weekdays from Monday, in short.
    pub(super) fn weekdays(&self) -> Vec<String> {
        let words = self.kit.ext::<InputMessages>();
        let names = words.date_weekdays_short.split_whitespace();
        names.map(str::to_owned).collect()
    }
}

/// That a column holds more than it should.
pub(super) fn over_words(
    messages: &CanvasRecordsMessages,
    column: &str,
    count: usize,
    limit: Option<u32>,
) -> String {
    let (count, limit) = (count.to_string(), limit.unwrap_or_default().to_string());
    let known = [("column", column), ("count", &count), ("limit", &limit)];
    fill(&messages.over, &known)
}
