//! A list on a canvas: what its acts do, and how the pointer and the keys reach it.

#![allow(clippy::unwrap_used)]

use rune::{El, Env, Key, KeyEvent, Mods, Runtime};
use rune_kit::Kit;

use super::act::{Act, Open, RecordsState, Spot, What, Words};
use super::plan::{Item, Part, Plan, Sizes, View};
use super::pointer::{Hold, dragged, grown};
use crate::model::base::Id;
use crate::model::canvas::{
    Canvas, Element, FieldKind, Form, Hue, Layout, Object, RecordChoice, RecordField, RecordValue,
    Records, TimeScale, day_of,
};
use crate::view::canvas::{CanvasState, CanvasView};
use crate::view::messages::{CanvasRecordsMessages, german};

const SIZE: [f32; 2] = [900.0, 480.0];

fn id(text: &str) -> Id {
    Id::new(text)
}

fn choice(text: &str) -> RecordValue {
    RecordValue::Choice(id(text))
}

/// The plan of a small fair, as an application would fill it.
pub(super) fn fair(layout: Layout) -> Records {
    let states = vec![
        RecordChoice::new("open", "To do", Hue::Gray),
        RecordChoice::new("doing", "In progress", Hue::Blue),
        RecordChoice::new("wait", "Waiting", Hue::Orange),
        RecordChoice::new("done", "Done", Hue::Green),
    ];
    let areas = vec![
        RecordChoice::new("stand", "Stand", Hue::Violet),
        RecordChoice::new("press", "Press", Hue::Teal),
    ];
    let mut list = Records::new(
        "Trade fair in May",
        vec![
            RecordField::new("task", "Task", FieldKind::Text),
            RecordField::new("state", "Status", FieldKind::Choice(states)),
            RecordField::new("who", "Person", FieldKind::Person),
            RecordField::new("area", "Area", FieldKind::Choice(areas)),
            RecordField::new("start", "Start", FieldKind::Date),
            RecordField::new("end", "End", FieldKind::Date),
            RecordField::new("cost", "Cost", FieldKind::Number),
            RecordField::new("paid", "Paid", FieldKind::Check),
        ],
    )
    .unwrap();
    for (name, state, who, area, days, cost, paid) in [
        (
            "Book the stand",
            "done",
            "Ada",
            "stand",
            Some((2, 5)),
            4200.0,
            true,
        ),
        (
            "Order the wall with the new pictures",
            "doing",
            "Bo",
            "stand",
            Some((6, 17)),
            1850.5,
            false,
        ),
        (
            "Write the press kit",
            "doing",
            "Cem",
            "press",
            Some((9, 20)),
            0.0,
            false,
        ),
        (
            "Invite the papers",
            "open",
            "Cem",
            "press",
            Some((23, 27)),
            120.0,
            false,
        ),
        (
            "Rent the chairs",
            "wait",
            "Ada",
            "stand",
            Some((19, 19)),
            310.0,
            false,
        ),
        (
            "Plan the evening for the guests",
            "open",
            "",
            "",
            None,
            0.0,
            false,
        ),
    ] {
        let record = list.add(name, None).unwrap();
        let mut set = |field: &str, value| list.set(&record, &id(field), Some(value)).unwrap();
        set("state", choice(state));
        set("who", RecordValue::Person(who.into()));
        if !area.is_empty() {
            set("area", choice(area));
        }
        if cost > 0.0 {
            set("cost", RecordValue::Number(cost));
        }
        set("paid", RecordValue::Check(paid));
        if let Some((from, to)) = days {
            let day = |day| day_of(2026, 3, day).unwrap();
            list.set_days(&record, [day(from), day(to)]).unwrap();
        }
    }
    list.layout = layout;
    list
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

struct App {
    canvas: CanvasState,
    dark: bool,
    german: bool,
}

impl App {
    fn kit(&self) -> Kit {
        let kit = Kit::neutral(self.dark);
        if self.german { german(kit) } else { kit }
    }

    fn list(&self) -> &Records {
        let element = self.canvas.canvas().elements().next().unwrap();
        match &element.form {
            Form::Object(object) => match &**object {
                Object::Records(list) => list,
                _ => panic!("another object"),
            },
            _ => panic!("no object"),
        }
    }
}

fn app(app: &App, _: &mut rune::Cx<App>) -> El {
    let kit = app.kit();
    let view = CanvasView::new(
        "c",
        "Test",
        |a: &App| &a.canvas,
        |a: &mut App| &mut a.canvas,
    );
    rune::col()
        .grow(1.0)
        .fill(kit.c.page)
        .child(view.without_toolbar().build(app, &kit))
}

/// A canvas with this list, which the user has gone into.
fn open(list: Records, size: [f32; 2], window: (f32, f32), dark: bool) -> Runtime<App> {
    let mut canvas = Canvas::new();
    let form = Form::Object(Box::new(Object::Records(list)));
    let area = [0.0, 0.0, size[0], size[1]];
    canvas.add(Element::new(id("list"), form, area)).unwrap();
    let mut state = CanvasState::new(canvas);
    state.choose([id("list")]);
    let app_state = App {
        canvas: state,
        dark,
        german: false,
    };
    let mut rt = Runtime::new(app_state, app, window, Env::new(dark, 2.0));
    rt.set_srgb_blend(true);
    rune::render::cpu_boot::attach_text(&mut rt.text.atlas);
    settle(&mut rt);
    // A press chooses the list and gives the canvas the focus.
    rt.pointer_move(window.0 / 2.0, window.1 / 2.0);
    rt.pointer_down(window.0 / 2.0, window.1 / 2.0);
    rt.pointer_up(window.0 / 2.0, window.1 / 2.0);
    settle(&mut rt);
    press(&mut rt, Key::Enter);
    rt
}

fn settle(rt: &mut Runtime<App>) {
    rt.invalidate();
    for dt in [1.0 / 60.0, 1.0 / 60.0, 1.0, 1.0, 1.0 / 60.0] {
        rt.frame(dt);
    }
}

fn press(rt: &mut Runtime<App>, key: Key) {
    press_with(rt, key, Mods::default());
}

fn press_with(rt: &mut Runtime<App>, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

fn write(rt: &mut Runtime<App>, text: &str) {
    for letter in text.chars() {
        press(rt, Key::Text(letter.to_string()));
    }
}

const LIVE: &str = "c/object/list/live";

fn click(rt: &mut Runtime<App>, part: &str) {
    let key = format!("{LIVE}/{part}");
    assert!(rt.find(&key).is_some(), "{key} is not there");
    rt.click(&key);
    settle(rt);
}

fn drag(rt: &mut Runtime<App>, from: [f32; 2], to: [f32; 2], drop: bool) {
    rt.pointer_move(from[0], from[1]);
    rt.pointer_down(from[0], from[1]);
    for step in 1..=6_u8 {
        let share = f32::from(step) / 6.0;
        let at = [0, 1].map(|i| from[i] + (to[i] - from[i]) * share);
        rt.pointer_move(at[0], at[1]);
        settle(rt);
    }
    if drop {
        rt.pointer_up(to[0], to[1]);
        settle(rt);
    }
}

// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn save(rt: &mut Runtime<App>, points: (f32, f32), name: &str) {
    use rune::render::cpu_boot::{CpuPainter, Scene, Target};
    let size = (points.0 as u32 * 2, points.1 as u32 * 2);
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let atlas = &rt.text.atlas;
    let scene = Scene::new(&rt.instances, atlas, &rt.images, size, rt.clear_color())
        .srgb_blend(true)
        .fade_stops(rt.fade_stops())
        .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (size.0 * size.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, size.0, size.1));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/target/gallery/canvas-records");
    let png = rune::image::encode_png_rgba8(size.0, size.1, &pixels).unwrap();
    std::fs::create_dir_all(folder).unwrap();
    std::fs::write(format!("{folder}/{name}.png"), png).unwrap();
}

const WINDOW: (f32, f32) = (980.0, 560.0);

#[test]
fn cnv240_all_layouts_show_light_dark_and_narrow() {
    for (layout, name) in [
        (Layout::Table, "table"),
        (Layout::Columns, "board"),
        (Layout::Timeline, "timeline"),
    ] {
        for (dark, size, window, look) in [
            (false, SIZE, WINDOW, "light"),
            (true, SIZE, WINDOW, "dark"),
            (false, [340.0, 480.0], (360.0, 620.0), "narrow"),
        ] {
            let mut rt = open(fair(layout), size, window, dark);
            let tree = rt.accessibility_json().to_string();
            assert!(tree.contains("Write the press kit"), "{tree}");
            save(&mut rt, window, &format!("{name}-{look}"));
        }
        let mut list = fair(layout);
        list.sections = Some(id("area"));
        list.scale = TimeScale::Days;
        let mut rt = open(list, SIZE, WINDOW, false);
        save(&mut rt, WINDOW, &format!("{name}-sections"));
        // As it looks to those who have not gone in.
        press(&mut rt, Key::Escape);
        assert!(rt.find(&format!("{LIVE}/view")).is_none());
        save(&mut rt, WINDOW, &format!("{name}-idle"));
    }
}

#[test]
fn cnv245_the_pointer_moves_a_card_as_one_step() {
    let mut rt = open(fair(Layout::Columns), SIZE, WINDOW, false);
    let place = |rt: &Runtime<App>, record: &str| {
        let (x, y) = rt.find(&format!("{LIVE}/record/{record}")).unwrap();
        [x, y]
    };
    let from = place(&rt, "record-1");
    let to = place(&rt, "record-4");
    drag(&mut rt, from, to, false);
    save(&mut rt, WINDOW, "board-drag");
    assert_eq!(state_of(rt.state.list(), 0), "done");
    rt.pointer_up(to[0], to[1]);
    settle(&mut rt);
    let list = rt.state.list();
    let at = list.records().iter().position(|r| r.id == id("record-1"));
    assert_eq!(state_of(list, at.unwrap()), "open");
    assert_eq!(rt.state.canvas.revision(), 1);
    assert!(rt.state.canvas.undo());
    assert_eq!(state_of(rt.state.list(), 0), "done");
}

#[test]
fn cnv255_the_pointer_moves_a_bar() {
    let mut rt = open(fair(Layout::Timeline), SIZE, WINDOW, false);
    let before = rt.state.list().days_of(&rt.state.list().records()[1]);
    // The line speaks for the record, and the bar is on it.
    let plan_x = {
        let list = rt.state.list();
        let plan = Plan::new(list, &view());
        middle(plan.place(&Part::Bar(id("record-2"))).unwrap())[0]
    };
    let (_, y) = rt.find(&format!("{LIVE}/record/record-2")).unwrap();
    let origin = (WINDOW.0 - SIZE[0]) / 2.0;
    let from = [origin + plan_x, y];
    drag(&mut rt, from, [from[0] + 48.0, from[1]], true);
    let after = rt.state.list().days_of(&rt.state.list().records()[1]);
    assert_eq!(after, before.map(|[a, b]| [a + 4, b + 4]));
}

#[test]
fn cnv258_the_keys_write_choose_and_move() {
    let mut rt = open(fair(Layout::Table), SIZE, WINDOW, false);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Enter);
    write(&mut rt, "Pay the stand");
    press(&mut rt, Key::Enter);
    assert_eq!(names(rt.state.list())[0], "Pay the stand");
    let alt = Mods {
        alt: true,
        ..Mods::default()
    };
    // The keys go on in the line below.
    press_with(&mut rt, Key::Up, alt);
    assert_eq!(names(rt.state.list())[1], "Pay the stand");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    save(&mut rt, WINDOW, "table-choices");
    click(&mut rt, "pick/3");
    assert_eq!(state_of(rt.state.list(), 0), "done");
    for _ in 0..3 {
        press(&mut rt, Key::Right);
    }
    press(&mut rt, Key::Enter);
    save(&mut rt, WINDOW, "table-days");
    click(&mut rt, "day/30");
    let start = rt.state.list().records()[0].values.get(&id("start"));
    assert_eq!(
        start,
        Some(&RecordValue::Date(day_of(2026, 3, 30).unwrap()))
    );
}

#[test]
fn cnv258_a_text_is_kept_when_the_user_presses_beside_the_list() {
    let mut rt = open(fair(Layout::Table), SIZE, WINDOW, false);
    press(&mut rt, Key::Down);
    write(&mut rt, "New name");
    let (x, y) = (6.0, 6.0);
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(&mut rt);
    assert_eq!(names(rt.state.list())[0], "New name");
    assert!(rt.find(&format!("{LIVE}/view")).is_none());
}

#[test]
fn cnv243_the_settings_filter_sort_and_group() {
    let mut rt = open(fair(Layout::Table), SIZE, WINDOW, false);
    click(&mut rt, "view");
    click(&mut rt, "sort/cost");
    click(&mut rt, "sort/cost");
    assert_eq!(names(rt.state.list())[0], "Book the stand");
    click(&mut rt, "filter/state");
    click(&mut rt, "allow/1");
    assert_eq!(rt.state.list().shown().len(), 2);
    save(&mut rt, WINDOW, "settings");
    click(&mut rt, "filter-clear");
    assert_eq!(rt.state.list().shown().len(), 6);
    press(&mut rt, Key::Escape);
    assert!(rt.find(&format!("{LIVE}/settings")).is_none());
    click(&mut rt, "layout/board");
    assert_eq!(rt.state.list().layout, Layout::Columns);
    click(&mut rt, "record/record-3");
    click(&mut rt, "record/record-3");
    save(&mut rt, WINDOW, "sheet");
    assert!(rt.find(&format!("{LIVE}/sheet")).is_some());
    // A small list has the layouts in its settings.
    let small = (360.0, 620.0);
    let mut rt = open(fair(Layout::Columns), [340.0, 480.0], small, false);
    click(&mut rt, "view");
    save(&mut rt, small, "settings-narrow");
    click(&mut rt, "layout/timeline");
    assert_eq!(rt.state.list().layout, Layout::Timeline);
}

#[test]
fn cnv246_a_field_is_named_and_gets_its_kind() {
    let mut rt = open(fair(Layout::Table), SIZE, WINDOW, true);
    rt.state.german = true;
    settle(&mut rt);
    click(&mut rt, "field/state");
    save(&mut rt, WINDOW, "field-german");
    click(&mut rt, "choice/0/color");
    let list = rt.state.list();
    let color = list.field(&id("state")).unwrap().choices()[0].color;
    assert_eq!(color, Hue::Red);
    click(&mut rt, "kind/0");
    let kind = &rt.state.list().field(&id("state")).unwrap().kind;
    assert_eq!(*kind, FieldKind::Text);
}

#[test]
fn cnv259_the_buttons_of_an_empty_list_fill_it() {
    let mut rt = open(Records::default(), SIZE, WINDOW, false);
    save(&mut rt, WINDOW, "empty");
    click(&mut rt, "begin");
    assert_eq!(rt.state.list().records().len(), 3);
    click(&mut rt, "add/0/0");
    write(&mut rt, "Fourth");
    press(&mut rt, Key::Enter);
    assert_eq!(names(rt.state.list())[3], "Fourth");
    let mut state = RecordsState {
        open: Some(Open::View),
        ..RecordsState::default()
    };
    let mut list = rt.state.list().clone();
    run(&mut state, &mut list, Act::Escape);
    assert!(state.open.is_none());
}
