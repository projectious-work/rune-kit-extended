//! A list on a canvas: what its acts do, and how the pointer and the keys reach it.

#![allow(clippy::unwrap_used)]

use rune_kit::Kit;

use super::act::{Act, Open, RecordsState, Spot, What, Words};
use super::plan::{Item, Part, Plan, Sizes, View};
use super::pointer::{Hold, dragged, grown};
use crate::model::base::Id;
use crate::model::canvas::{
    FieldKind, Hue, Layout, RecordChoice, RecordField, RecordValue, Records, day_of,
};
use crate::view::messages::CanvasRecordsMessages;

mod fair;

use fair::fair;

const SIZE: [f32; 2] = [900.0, 480.0];

fn id(text: &str) -> Id {
    Id::new(text)
}

fn choice(text: &str) -> RecordValue {
    RecordValue::Choice(id(text))
}

fn view() -> View {
    let sizes = Sizes::of(&Kit::neutral(false));
    View {
        sizes,
        room: [SIZE[0], SIZE[1] - sizes.head()],
        shows: [f32::MIN, f32::MAX],
        time: None,
        today: None,
    }
}

fn middle(item: &Item) -> [f32; 2] {
    let [x, y, w, h] = item.area;
    [x + w / 2.0, y + h / 2.0]
}

fn names(list: &Records) -> Vec<&str> {
    list.shown().map(|record| list.name_of(record)).collect()
}

fn state_of(list: &Records, at: usize) -> &str {
    match list.records()[at].values.get(&id("state")) {
        Some(RecordValue::Choice(id)) => id.as_str(),
        _ => "",
    }
}

fn run(state: &mut RecordsState, list: &mut Records, act: Act) {
    let messages = CanvasRecordsMessages::default();
    let words = Words {
        messages: &messages,
        decimal: '.',
        today: None,
    };
    state.act(list, act, &words);
}

fn typed(state: &mut RecordsState, text: &str) {
    state.draft.as_mut().unwrap().edit.replace_text(text);
}

#[test]
fn cnv253_parts_of_a_layout_do_not_lie_on_each_other() {
    for layout in [Layout::Table, Layout::Columns, Layout::Timeline] {
        for sections in [None, Some(id("area"))] {
            let mut list = fair(layout);
            list.sections = sections;
            let plan = Plan::new(&list, &view());
            let alone: Vec<&Item> = plan
                .items
                .iter()
                .filter(|item| {
                    let above = matches!(item.part, Part::Edge(_) | Part::Bar(_));
                    !above && !matches!(item.part, Part::Ground(..))
                })
                .collect();
            for (at, a) in alone.iter().enumerate() {
                for b in &alone[at + 1..] {
                    let apart = |i: usize| {
                        a.area[i] + a.area[i + 2] <= b.area[i] + 0.1
                            || b.area[i] + b.area[i + 2] <= a.area[i] + 0.1
                    };
                    let same = a.layer == b.layer;
                    assert!(!same || apart(0) || apart(1), "{a:?} {b:?}");
                }
            }
            for record in list.records() {
                let shows = plan.items.iter().any(|item| match &item.part {
                    Part::Cell(id, _) | Part::Card(id) | Part::Track(id) => *id == record.id,
                    _ => false,
                });
                assert!(shows, "{layout:?} {}", list.name_of(record));
            }
        }
    }
}

#[test]
fn cnv254_a_dragged_card_goes_to_the_column_and_the_place_under_it() {
    let list = fair(Layout::Columns);
    let plan = Plan::new(&list, &view());
    let first = list.records()[0].id.clone();
    let second = list.records()[1].id.clone();
    let from = middle(plan.place(&Part::Card(first.clone())).unwrap());
    let over = plan.place(&Part::Card(second)).unwrap();
    let hold = Hold::Card(first);
    let above = [middle(over)[0], over.area[1] + 2.0];
    let new = dragged(&list, &view(), &hold, [from, above]).unwrap();
    assert_eq!(state_of(&new, 0), "doing");
    assert_eq!(names(&new)[..2], names(&list)[..2]);
    let below = [middle(over)[0], over.area[1] + over.area[3]];
    let new = dragged(&list, &view(), &hold, [from, below]).unwrap();
    assert_eq!(names(&new)[..2], [names(&list)[1], names(&list)[0]]);
    // Beside the board, the nearest column takes it.
    let new = dragged(&list, &view(), &hold, [from, [-500.0, 90.0]]).unwrap();
    assert_eq!(state_of(&new, new.records().len() - 1), "open");
}

#[test]
fn cnv255_a_bar_is_moved_and_stretched_by_whole_days() {
    let list = fair(Layout::Timeline);
    let record = list.records()[1].id.clone();
    let days = |list: &Records| list.days_of(list.record(&record).unwrap()).unwrap();
    let [from, to] = days(&list);
    let day = Plan::new(&list, &view()).axis.day;
    let pull = |sides, by: f32| {
        let hold = Hold::Bar(record.clone(), sides);
        let way = [[0.0; 2], [by * day, 0.0]];
        days(&dragged(&list, &view(), &hold, way).unwrap())
    };
    assert_eq!(pull([true, true], 2.2), [from + 2, to + 2]);
    assert_eq!(pull([true, false], -3.0), [from - 3, to]);
    assert_eq!(pull([false, true], 4.0), [from, to + 4]);
    assert_eq!(pull([false, true], -90.0), [from, from]);
    assert_eq!(pull([true, false], 90.0), [to, to]);
}

#[test]
fn cnv256_a_drag_across_an_empty_line_sets_its_days() {
    let list = fair(Layout::Timeline);
    let record = list.records()[5].id.clone();
    let plan = Plan::new(&list, &view());
    let x = |day| plan.axis.x(day) + 1.0;
    let start = plan.axis.from + 3;
    let hold = Hold::Draw(record.clone());
    let way = [[x(start + 5), 0.0], [x(start), 0.0]];
    let new = dragged(&list, &view(), &hold, way).unwrap();
    let days = new.days_of(new.record(&record).unwrap());
    assert_eq!(days, Some([start, start + 5]));
}

#[test]
fn cnv257_a_line_of_a_table_moves_between_others_and_into_a_section() {
    let mut list = fair(Layout::Table);
    let first = list.records()[0].id.clone();
    let row = view().sizes.row;
    let hold = Hold::Line(first.clone());
    // Below the third line.
    let to = [5.0, row + 3.1 * row];
    let new = dragged(&list, &view(), &hold, [[0.0; 2], to]).unwrap();
    assert_eq!(names(&new)[2], "Book the stand");
    list.sections = Some(id("state"));
    let plan = Plan::new(&list, &view());
    let doing = middle(plan.place(&Part::Section(1)).unwrap());
    let to = [5.0, doing[1] + row * 0.6];
    let new = dragged(&list, &view(), &hold, [[0.0; 2], to]).unwrap();
    let there = new.records().iter().position(|r| r.id == first).unwrap();
    assert_eq!(state_of(&new, there), "doing");
}

#[test]
fn cnv258_a_text_that_does_not_fit_stays_open_and_an_escape_forgets_it() {
    let mut list = fair(Layout::Table);
    let mut state = RecordsState::default();
    let spot = Spot {
        record: list.records()[0].id.clone(),
        field: id("cost"),
    };
    let write = Act::Write(What::Cell(spot.clone()), None);
    run(&mut state, &mut list, write.clone());
    assert_eq!(state.draft.as_ref().unwrap().edit.text.to_string(), "4200");
    typed(&mut state, "a lot");
    let before = list.clone();
    run(&mut state, &mut list, Act::Finish);
    assert!(state.draft.as_ref().unwrap().wrong);
    assert_eq!(list, before);
    run(&mut state, &mut list, Act::Escape);
    assert!(state.draft.is_none() && list == before);
    run(&mut state, &mut list, write);
    typed(&mut state, "4,300.5");
    // Whoever leaves the list keeps what they wrote.
    let (left, _) = state.finish(&list).unwrap();
    let cost = left.records()[0].values.get(&id("cost"));
    assert_eq!(cost, Some(&RecordValue::Number(4300.5)));
    assert!(state.finish(&left).is_none());
}

#[test]
fn cnv258_a_new_choice_is_given_to_the_record_at_once() {
    let mut list = fair(Layout::Table);
    let mut state = RecordsState::default();
    let record = list.records()[5].id.clone();
    let field = id("area");
    let what = What::NewChoice(field.clone(), Some(record.clone()));
    run(&mut state, &mut list, Act::Write(what, None));
    typed(&mut state, "Catering");
    run(&mut state, &mut list, Act::Finish);
    let value = list.record(&record).unwrap().values.get(&field);
    let name = list.field(&field).unwrap().choices().last().unwrap();
    assert_eq!(name.name, "Catering");
    assert_eq!(value, Some(&RecordValue::Choice(name.id.clone())));
}

#[test]
fn cnv259_a_list_grows_with_its_records_unless_it_was_made_smaller() {
    let sizes = view().sizes;
    let mut list = Records::new("", fair(Layout::Table).fields()[..2].to_vec()).unwrap();
    let empty = list.clone();
    for _ in 0..20 {
        list.add("one more", None).unwrap();
    }
    let size = grown(&empty, &list, [600.0, 300.0], sizes).unwrap();
    assert_eq!(size[0], 600.0);
    assert!(size[1] > 21.0 * sizes.row);
    assert_eq!(grown(&list, &empty, size, sizes), None);
    let more = {
        let mut more = list.clone();
        more.add("and more", None).unwrap();
        more
    };
    assert_eq!(grown(&list, &more, [600.0, 300.0], sizes), None);
}

#[test]
fn cnv259_an_empty_list_begins_with_tasks() {
    let mut list = Records::default();
    list.layout = Layout::Columns;
    let mut state = RecordsState::default();
    run(&mut state, &mut list, Act::Start);
    assert_eq!(list.layout, Layout::Columns);
    assert_eq!((list.records().len(), list.fields().len()), (3, 5));
    assert!(list.column_field().is_some());
    run(&mut state, &mut list, Act::RemoveField(id("status")));
    assert!(list.column_field().is_none());
    run(&mut state, &mut list, Act::AddState);
    assert!(list.column_field().is_some());
}

#[test]
fn cnv258_an_escape_closes_what_is_open() {
    let mut list = fair(Layout::Table);
    let mut state = RecordsState {
        open: Some(Open::View),
        ..RecordsState::default()
    };
    run(&mut state, &mut list, Act::Escape);
    assert!(state.open.is_none());
}

#[test]
fn cnv386_the_boards_of_the_templates_show_all_of_their_cards_at_once() {
    use crate::model::canvas::{Form, Object, Template, TemplateWords};
    let mut boards = 0;
    for words in [TemplateWords::default(), TemplateWords::german()] {
        for template in Template::ALL {
            for element in template.canvas(&words).unwrap().elements() {
                let Form::Object(object) = &element.form else {
                    continue;
                };
                let Object::Records(list) = &**object else {
                    continue;
                };
                boards += 1;
                let [_, _, w, h] = element.area;
                let sizes = view().sizes;
                let room = [w, h - sizes.head()];
                let need = Plan::new(list, &View { room, ..view() }).size;
                assert_eq!(need, room, "{template:?}");
                assert!(!list.title.is_empty() && list.column_field().is_some());
            }
        }
    }
    assert_eq!(boards, 2 * 12);
}
