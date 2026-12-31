//! Notes, cards and records that come into a list from beside it, and what floats at the pointer then.

use rune::{El, el};
use rune_kit::Kit;

use super::draw::{Face, over_words};
use super::plan::{Part, Plan, Sizes, View, facts};
use super::pointer::{group_name, grown};
use crate::model::base::Id;
use crate::model::canvas::{Card, Layout, Note, Record, RecordValue, Records};
use crate::view::messages::{CanvasRecordsMessages, fill};
use crate::view::tokens::Design;

/// The most cards that show in a pile at the pointer.
const PILE: usize = 3;

/// Something that a list can take in.
#[derive(Clone, Debug)]
pub(in crate::view::canvas) enum Thing {
    Note(Note),
    Card(Card),
    /// A record of another list.
    Record(Box<Records>, Record),
}

/// A list after it has taken things in.
#[derive(Clone, Debug)]
pub(in crate::view::canvas) struct Landed {
    pub(in crate::view::canvas) list: Records,
    /// The new records.
    pub(in crate::view::canvas) records: Vec<Id>,
    /// The size that the list needs, if it is another one.
    pub(in crate::view::canvas) size: Option<[f32; 2]>,
    /// The size of a card in it.
    pub(in crate::view::canvas) card: [f32; 2],
}

/// The values of a place in a list, the record behind it, and its day in the time line.
#[derive(Default)]
struct Spot {
    values: Vec<(Id, Option<RecordValue>)>,
    before: Option<Id>,
    day: Option<i64>,
}

fn spot(list: &Records, plan: &Plan<'_>, at: [f32; 2], row: f32) -> Option<Spot> {
    let section = |at: usize| -> Option<(Id, Option<RecordValue>)> {
        let group = plan.sections.get(at)?.group.as_ref()?;
        Some((list.section_field()?.id.clone(), group.value.clone()))
    };
    if list.layout == Layout::Columns {
        let (at, column, before) = plan.slot(at, None)?;
        let value = plan.columns.get(column)?.value.clone();
        let mut values: Vec<_> = section(at).into_iter().collect();
        values.push((list.column_field()?.id.clone(), value));
        return Some(Spot {
            values,
            before,
            day: None,
        });
    }
    let time = list.layout == Layout::Timeline;
    // The head of the time line has two lines, that of a table one.
    let y = at[1] - if time { row } else { 0.0 };
    let (section_at, before) = plan.gap(y, None, row)?;
    Some(Spot {
        values: section(section_at).into_iter().collect(),
        before,
        day: (time && plan.axis.day > 0.0 && at[0] >= plan.fixed[1]).then(|| plan.axis.at(at[0])),
    })
}

/// The list with these things in it: at a place in the object, or at the end of its first column. `None`
/// where it cannot take them.
pub(in crate::view::canvas) fn land(
    list: &Records,
    size: [f32; 2],
    (sizes, today): (Sizes, Option<i64>),
    at: Option<[f32; 2]>,
    things: &[Thing],
) -> Option<Landed> {
    let view = View {
        sizes,
        room: [size[0], size[1] - sizes.head()],
        shows: [f32::MIN, f32::MAX],
        time: None,
        today,
    };
    let plan = Plan::new(list, &view);
    let spot = at.and_then(|[x, y]| spot(list, &plan, [x, y - sizes.head()], sizes.row));
    let spot = spot.unwrap_or_default();
    let mut new = list.clone();
    let mut records = Vec::new();
    for thing in things {
        let id = match thing {
            Thing::Note(note) => new.take_note(note),
            Thing::Card(card) => new.take_card(card),
            Thing::Record(from, record) => new.take_record(from, record),
        };
        let id = id.ok()?;
        let mut values = spot.values.clone();
        // Whoever gave no place finds the entry in the first column.
        let column = new.column_field().map(|field| field.id.clone());
        let without = |field: &Id| {
            new.record(&id)
                .is_some_and(|r| !r.values.contains_key(field))
        };
        if at.is_none() && column.as_ref().is_some_and(without) {
            let first = plan.columns.first().and_then(|group| group.value.clone());
            values.extend(column.map(|field| (field, first)));
        }
        let free = new.record(&id).is_some_and(|r| new.days_of(r).is_none());
        if let Some(day) = spot.day.filter(|_| free) {
            new.set_days(&id, [day, day]).ok()?;
        }
        new.move_to(&id, &values, spot.before.as_ref()).ok()?;
        records.push(id);
    }
    let size_now = grown(list, &new, size, sizes);
    let after = Plan::new(&new, &view);
    let card = (records.first())
        .and_then(|id| after.place(&Part::Card(id.clone())))
        .map_or_else(
            || card_size(&new, sizes),
            |item| [item.area[2], item.area[3]],
        );
    Some(Landed {
        records,
        size: size_now,
        card,
        list: new,
    })
}

/// The size of a card of a list that shows none.
pub(super) fn card_size(list: &Records, sizes: Sizes) -> [f32; 2] {
    let wide = super::plan::COLUMN[0] - 2.0 * sizes.gap;
    [wide, sizes.card(facts(list).next().is_some())]
}

/// The cards of these records in a pile, as they float at the pointer.
pub(in crate::view::canvas) fn floating(
    list: &Records,
    records: &[Id],
    kit: &Kit,
    [wide, high]: [f32; 2],
) -> El {
    let messages = kit.ext::<CanvasRecordsMessages>();
    let face = Face::new(kit, list, &messages, "floating");
    let shadow = &kit.ext::<Design>().level[2].shadow;
    let step = face.sizes.small;
    let known: Vec<&Record> = records.iter().filter_map(|id| list.record(id)).collect();
    let pile = known
        .iter()
        .take(PILE)
        .enumerate()
        .rev()
        .map(|(at, record)| {
            let by = at as f32 * step;
            let card = face.card(record).size(wide, high);
            el().absolute(by, by)
                .size(wide, high)
                .child(kit.elevate(card, shadow))
        });
    el().size(wide, high).children(pile).a11y_hidden().inert()
}

/// What became of things that a list took in: where the first one is, and which column holds more than
/// it should.
pub(in crate::view::canvas) fn told(
    list: &Records,
    records: &[Id],
    messages: &CanvasRecordsMessages,
) -> Option<String> {
    let first = list.record(records.first()?)?;
    let name = list.name_of(first).trim();
    let name = if name.is_empty() {
        messages.unnamed.as_str()
    } else {
        name
    };
    let title = if list.title.trim().is_empty() {
        messages.untitled.as_str()
    } else {
        list.title.trim()
    };
    let mut out = fill(&messages.landed, &[("name", name), ("list", title)]);
    if list.layout == Layout::Columns
        && let Some(place) = placed(list, first, messages)
    {
        out = place;
    }
    Some(out)
}

/// Where a card of a board is, and whether its column holds too much.
pub(super) fn placed(
    list: &Records,
    record: &Record,
    messages: &CanvasRecordsMessages,
) -> Option<String> {
    let field = list.column_field()?;
    let groups = list.groups_by(field);
    let group = (groups.iter()).find(|group| list.belongs(record, field, group))?;
    let column = group_name(group, &field.name, messages);
    let known = [("name", list.name_of(record)), ("column", &column)];
    let mut out = fill(&messages.moved, &known);
    let load = list.load(field, group);
    if load.is_over() {
        out.push_str(". ");
        out.push_str(&over_words(messages, &column, load.count, load.limit));
    }
    Some(out)
}
