//! `gantt-view@v2`: the plan on the screen, by keyboard, pointer and wheel.

use rune_kit_extended::model::plan::{Plan, Task};
use rune_kit_extended::model::time::DAY_MS;
use rune_kit_extended::rune::{Key, Runtime};
use rune_kit_extended::view::planning::{GanttEvent, Zoom};

use crate::common::{
    Picture, at, built, choose_item, drag, find, focus, get, hold, id, letter, link, march, middle,
    picture, plan, press_at, release, seen, task, texts_in, there, title, told,
};
use crate::gantt_host::{GRID, Host, WIDE, Window, choose, host, open, row_key, spot, x_of, y_of};
use crate::support::{click, focused, press, press_with, rect, settle};

/// Two phases, one within the other, a task without parent and a milestone.
fn phases() -> Plan {
    plan(
        vec![
            Task::group(id("one"), title("one")),
            task("draw", 2, 5).parent(id("one")),
            Task::group(id("inner"), title("inner")).parent(id("one")),
            task("glue", 5, 9).parent(id("inner")),
            task("sell", 9, 12),
            Task::milestone(id("fair"), title("fair"), march(12)),
        ],
        vec![link("d-g", "draw", "glue"), link("g-s", "glue", "sell")],
    )
}

/// As many tasks as asked for, each of two days, all in March and April.
fn many(count: usize) -> Plan {
    let all = (0..count).map(|n| {
        let day = 2 + (n % 40) as i64;
        task(&format!("t{n}"), day, day + 2)
    });
    plan(all.collect(), vec![])
}

fn shown_rows(rt: &Window) -> Vec<String> {
    rt.state.gantt.shown().map(ToString::to_string).collect()
}

/// The events without those of the viewport, which an action may change besides.
fn apart_from_viewport(rt: &Window) -> Vec<GanttEvent> {
    let all = rt.state.events.iter();
    all.filter(|event| !matches!(event, GanttEvent::ViewportChanged(_)))
        .cloned()
        .collect()
}

fn viewport_events(rt: &Window) -> usize {
    rt.state.events.len() - apart_from_viewport(rt).len()
}

fn current(rt: &Window) -> String {
    rt.state
        .gantt
        .current()
        .map(ToString::to_string)
        .unwrap_or_default()
}

/// Whether the row of a task lies within the grid.
fn in_sight(rt: &Window, name: &str) -> bool {
    let key = row_key(name);
    if !there(rt, &key) {
        return false;
    }
    let (row, grid) = (rect(rt, &key), rect(rt, GRID));
    row[1] >= grid[1] - 1.0 && row[1] + row[3] <= grid[1] + grid[3] + 1.0
}

fn start_day(rt: &Window) -> f64 {
    (rt.state.gantt.viewport().x.start() - at(1) as f64) / DAY_MS as f64 + 1.0
}

/// The color in the middle of the row of a task, where a day stands on the axis.
fn color_at(rt: &Window, image: &Picture, name: &str, day: f64) -> [u8; 3] {
    let (x, y) = spot(rt, name, day);
    image.part([x, y, 1.0, 1.0])[0]
}

/// `GNT-020`, J1.1: the rows stand below each other depth first in the order of the host, each
/// with its title and its first and last day in the tree, and the axis lies beside them.
#[test]
fn gnt020_the_tree_shows_titles_and_dates_in_the_order_of_the_host() {
    let rt = open(host(phases()), WIDE);
    let order = ["one", "draw", "inner", "glue", "sell", "fair"];
    assert_eq!(shown_rows(&rt), order);
    let axis = rect(&rt, "plan/axis");
    let mut above = f32::MIN;
    for name in order {
        let row = rect(&rt, &row_key(name));
        assert!(row[1] > above, "{name} stands below the row before it");
        above = row[1];
        let tree = [row[0], row[1], axis[0] - row[0], row[3]];
        let words: Vec<String> = texts_in(&rt, tree).into_iter().map(|(t, _)| t).collect();
        let words = words.join(" ");
        assert!(words.contains(&title(name)), "{name}: {words}");
        if name == "draw" {
            assert!(words.contains("2 Mar"), "the start: {words}");
            assert!(words.contains("4 Mar"), "the last day: {words}");
        }
    }
}

/// `GNT-020`, J3.2: the wheel over the tree moves the rows and their bars together. Only `t30` has
/// a time; the middle of its row differs from that of its neighbor, before and after.
#[test]
fn gnt020_tree_and_axis_scroll_together() {
    let tasks = (0..60).map(|n| {
        let name = format!("t{n}");
        if n == 30 || n == 8 {
            task(&name, 2, 9)
        } else {
            Task::group(id(&name), title(&name))
        }
    });
    let mut rt = open(host(plan(tasks.collect(), vec![])), WIDE);
    choose(&mut rt, "t0");
    let image = picture(&mut rt);
    assert_ne!(
        color_at(&rt, &image, "t8", 5.0),
        color_at(&rt, &image, "t7", 5.0),
        "the bar stands in its row"
    );
    let before = rect(&rt, &row_key("t8"))[1];
    let (x, y) = middle(rect(&rt, &row_key("t3")));
    rt.pointer_move(x, y);
    rt.wheel(x, y, -40.0);
    settle(&mut rt);
    if there(&rt, &row_key("t8")) && (rect(&rt, &row_key("t8"))[1] - before).abs() < 1.0 {
        rt.wheel(x, y, 80.0);
        settle(&mut rt);
    }
    let row = there(&rt, &row_key("t8")).then(|| rect(&rt, &row_key("t8"))[1]);
    assert!(
        row.is_none_or(|y| (y - before).abs() >= 1.0),
        "the wheel scrolls the rows"
    );
    choose(&mut rt, "t30");
    choose(&mut rt, "t28");
    rt.pointer_move(2.0, 2.0);
    settle(&mut rt);
    let image = picture(&mut rt);
    assert_ne!(
        color_at(&rt, &image, "t30", 5.0),
        color_at(&rt, &image, "t31", 5.0),
        "the bar came along"
    );
    assert_eq!(
        color_at(&rt, &image, "t29", 5.0),
        color_at(&rt, &image, "t31", 5.0),
        "no bar stays behind"
    );
}

/// `GNT-025`, J2.3, J3.3: each level has its points per day, the middle of the shown time stays,
/// and above the rows stand two rows of labels.
#[test]
fn gnt025_zoom_keeps_the_middle_of_the_shown_time() {
    let mut rt = open(host(phases()), WIDE);
    assert_eq!(rt.state.gantt.zoom(), Zoom::Week);
    let middle_ms = |rt: &Window| {
        let x = rt.state.gantt.viewport().x;
        x.start().midpoint(x.end())
    };
    let before = middle_ms(&rt);
    let levels = [
        ("day", Zoom::Day, 32.0),
        ("month", Zoom::Month, 3.5),
        ("quarter", Zoom::Quarter, 1.2),
        ("week", Zoom::Week, 12.0),
    ];
    for (name, zoom, points) in levels {
        rt.state.events.clear();
        click(&mut rt, &format!("plan/toolbar/{name}"));
        assert_eq!(rt.state.gantt.zoom(), zoom);
        assert_eq!(apart_from_viewport(&rt), [GanttEvent::Zoomed(zoom)]);
        assert!(viewport_events(&rt) <= 1, "{:?}", rt.state.events);
        let x = rt.state.gantt.viewport().x;
        let days = (x.end() - x.start()) / DAY_MS as f64;
        let wide = f64::from(rect(&rt, "plan/axis")[2]);
        assert!(
            (wide / days - points).abs() < points / 20.0,
            "{name}: {wide} points for {days} days"
        );
        let moved = (middle_ms(&rt) - before).abs() / DAY_MS as f64;
        assert!(moved * points < 2.0, "{name}: the middle moved by {moved}");
        let (axis, row) = (rect(&rt, "plan/axis"), rect(&rt, &row_key("one")));
        let grid = rect(&rt, GRID);
        let head = [axis[0], grid[1], axis[2], row[1] - grid[1]];
        let mut lines: Vec<i32> = texts_in(&rt, head)
            .into_iter()
            .map(|(_, r)| (r[1] + r[3] / 2.0) as i32)
            .collect();
        lines.sort_unstable();
        lines.dedup_by(|a, b| (*a - *b).abs() <= 2);
        assert_eq!(lines.len(), 2, "{name}: two rows of labels");
    }
}

/// `GNT-026`, J4.1: going to a hidden task far away unfolds all above it, makes it current and
/// brings its row and its start into sight.
#[test]
fn gnt026_going_to_a_task_brings_it_into_sight() {
    let mut tasks: Vec<Task> = (0..80).map(|n| task(&format!("t{n}"), 2, 4)).collect();
    tasks.extend([
        Task::group(id("outer"), title("outer")),
        Task::group(id("middle"), title("middle")).parent(id("outer")),
        task("deep", 700, 710).parent(id("middle")),
    ]);
    let mut rt = open(host(plan(tasks, vec![])), WIDE);
    assert!(rt.state.gantt.set_folded(&id("middle"), true));
    assert!(rt.state.gantt.set_folded(&id("outer"), true));
    settle(&mut rt);
    assert!(!shown_rows(&rt).contains(&"deep".to_owned()));
    assert!(rt.state.gantt.go_to(&id("deep")));
    settle(&mut rt);
    settle(&mut rt);
    assert!(!rt.state.gantt.is_folded(&id("outer")));
    assert!(!rt.state.gantt.is_folded(&id("middle")));
    assert_eq!(current(&rt), "deep");
    assert!(in_sight(&rt, "deep"));
    let x = rt.state.gantt.viewport().x;
    let start = at(700) as f64;
    assert!(x.start() <= start && start < x.end(), "the start is shown");
    assert!(!rt.state.gantt.go_to(&id("nobody")), "an unknown task");
}

/// `GNT-027`, J4.1: 10,000 tasks build no more rows than 1,000, and few more than fit; the last
/// one can be gone to.
#[test]
fn gnt027_only_the_rows_near_the_shown_part_are_built() {
    let small = open(host(many(1_000)), WIDE);
    let mut large = open(host(many(10_000)), WIDE);
    let rows = |rt: &Window| built(rt, "plan/row/");
    assert_eq!(rows(&small), rows(&large));
    let high = rect(&large, &row_key("t1"))[1] - rect(&large, &row_key("t0"))[1];
    let fit = (WIDE.1 / high).ceil() as usize;
    assert!(rows(&large) <= 3 * fit, "{} rows built", rows(&large));
    assert!(large.state.gantt.go_to(&id("t9999")));
    settle(&mut large);
    settle(&mut large);
    assert_eq!(current(&large), "t9999");
    assert!(in_sight(&large, "t9999"));
    assert!(rows(&large) <= 3 * fit, "{} rows built", rows(&large));
}

/// `GNT-030`: Tab stops once at the rows, whatever their number, and at each tool of the line.
#[test]
fn gnt030_the_rows_are_one_tab_stop() {
    let mut given = host(phases());
    given.today = Some(march(4));
    let mut rt = open(given, WIDE);
    let mut stops = Vec::new();
    for _ in 0..40 {
        press(&mut rt, Key::Tab);
        let now = focused(&rt);
        if stops.first() == Some(&now) {
            break;
        }
        stops.push(now);
    }
    let rows = stops
        .iter()
        .filter(|key| *key == GRID || key.starts_with("plan/row") || key.starts_with("plan/fold"));
    assert_eq!(rows.count(), 1, "{stops:?}");
    assert!(stops.contains(&GRID.to_owned()), "{stops:?}");
    for tool in ["go", "today"] {
        let key = format!("plan/toolbar/item/{tool}");
        assert!(stops.contains(&key), "{key} is no tab stop: {stops:?}");
    }
}

/// `GNT-030`, `GNT-032`, `GNT-042`, J2.1: the keys move the current row, each once reported and
/// told to a screen reader.
#[test]
fn gnt030_keys_move_the_current_row() {
    let mut rt = open(host(many(100)), WIDE);
    choose(&mut rt, "t0");
    focus(&mut rt, GRID);
    let steps = [
        (Key::Down, "t1"),
        (Key::Down, "t2"),
        (Key::Up, "t1"),
        (Key::End, "t99"),
        (Key::Home, "t0"),
    ];
    for (key, want) in steps {
        rt.state.events.clear();
        crate::common::hush(&mut rt);
        press(&mut rt, key.clone());
        assert_eq!(current(&rt), want, "{key:?}");
        assert!(in_sight(&rt, want), "{want} is in sight");
        assert_eq!(
            apart_from_viewport(&rt),
            [GanttEvent::CurrentChanged(id(want))]
        );
        assert!(
            told(&mut rt, GRID, &row_key(want), &title(want)),
            "{want} is announced"
        );
    }
    rt.state.events.clear();
    press(&mut rt, Key::PageDown);
    let there = current(&rt)[1..].parse::<usize>().unwrap();
    assert!((2..40).contains(&there), "a page further: {there}");
    press(&mut rt, Key::PageUp);
    assert_eq!(current(&rt), "t0");
}

/// `GNT-030`, `GNT-032`, J2.2: Left folds, then goes to the parent; Right opens, then goes to the
/// first child; Space does both. Each change of a fold is reported once.
#[test]
fn gnt030_keys_fold_and_unfold() {
    let mut rt = open(host(phases()), WIDE);
    choose(&mut rt, "one");
    focus(&mut rt, GRID);
    let folded = |folded: bool| GanttEvent::Folded {
        task: id("one"),
        folded,
    };
    press(&mut rt, Key::Left);
    assert_eq!(shown_rows(&rt), ["one", "sell", "fair"]);
    assert!(!there(&rt, &row_key("draw")), "its rows go");
    assert_eq!(apart_from_viewport(&rt), [folded(true)]);
    rt.state.events.clear();
    press(&mut rt, Key::Right);
    assert_eq!(shown_rows(&rt).len(), 6);
    assert_eq!(apart_from_viewport(&rt), [folded(false)]);
    rt.state.events.clear();
    letter(&mut rt, " ");
    assert!(rt.state.gantt.is_folded(&id("one")));
    letter(&mut rt, " ");
    assert!(!rt.state.gantt.is_folded(&id("one")));
    assert_eq!(apart_from_viewport(&rt), [folded(true), folded(false)]);
    press(&mut rt, Key::Right);
    assert_eq!(current(&rt), "draw", "the first child");
    press(&mut rt, Key::Left);
    assert_eq!(current(&rt), "one", "the parent");
    assert!(!rt.state.gantt.is_folded(&id("one")));
}

/// `GNT-031`, `GNT-032`, J2.3: plus and minus zoom, Shift with an arrow pans by a quarter of the
/// width, Enter goes to the task and activates it, T goes to today.
#[test]
fn gnt031_keys_zoom_pan_and_go() {
    let mut given = host(phases());
    given.today = Some(march(300));
    let mut rt = open(given, WIDE);
    choose(&mut rt, "draw");
    focus(&mut rt, GRID);
    letter(&mut rt, "+");
    assert_eq!(rt.state.gantt.zoom(), Zoom::Day);
    assert_eq!(apart_from_viewport(&rt), [GanttEvent::Zoomed(Zoom::Day)]);
    letter(&mut rt, "-");
    letter(&mut rt, "-");
    assert_eq!(rt.state.gantt.zoom(), Zoom::Month);
    letter(&mut rt, "+");
    for (key, sign) in [(Key::Right, 1.0), (Key::Left, -1.0)] {
        rt.state.events.clear();
        let before = rt.state.gantt.viewport().x;
        press_with(&mut rt, key, crate::common::SHIFT);
        let after = rt.state.gantt.viewport().x;
        let moved = (after.start() - before.start()) / (before.end() - before.start());
        assert!((moved - 0.25 * sign).abs() < 0.02, "moved by {moved}");
        assert!(apart_from_viewport(&rt).is_empty());
        assert_eq!(viewport_events(&rt), 1, "{:?}", rt.state.events);
    }
    rt.state.events.clear();
    letter(&mut rt, "t");
    let x = rt.state.gantt.viewport().x;
    let noon = (at(300) + DAY_MS / 2) as f64;
    assert!(x.start() < noon && noon < x.end(), "today is shown");
    rt.state.events.clear();
    press(&mut rt, Key::Enter);
    let x = rt.state.gantt.viewport().x;
    assert!(x.start() <= at(2) as f64 && (at(2) as f64) < x.end());
    assert_eq!(
        apart_from_viewport(&rt),
        [GanttEvent::Activated(id("draw"))]
    );
}

/// `GNT-031`, `GNT-032`, J3.1, J3.3: pressing a row or a bar makes it current, the triangle folds,
/// and the tools go to the task and to today.
#[test]
fn gnt031_the_pointer_chooses_folds_and_goes() {
    let mut given = host(phases());
    given.today = Some(march(300));
    let mut rt = open(given, WIDE);
    choose(&mut rt, "one");
    let name = rect(&rt, &row_key("sell"));
    let inside = (name[0] + 60.0, y_of(&rt, "sell"));
    press_at(&mut rt, inside);
    assert_eq!(current(&rt), "sell");
    assert_eq!(
        apart_from_viewport(&rt),
        [GanttEvent::CurrentChanged(id("sell"))]
    );
    rt.state.events.clear();
    let bar = spot(&rt, "glue", 7.0);
    press_at(&mut rt, bar);
    assert_eq!(current(&rt), "glue", "the bar was pressed");
    assert_eq!(
        apart_from_viewport(&rt),
        [GanttEvent::CurrentChanged(id("glue"))]
    );
    rt.state.events.clear();
    click(&mut rt, "plan/fold/one");
    assert!(rt.state.gantt.is_folded(&id("one")));
    let folds = rt.state.events.iter();
    let folds = folds.filter(|event| matches!(event, GanttEvent::Folded { .. }));
    assert_eq!(folds.count(), 1, "{:?}", rt.state.events);
    click(&mut rt, "plan/toolbar/item/today");
    let x = rt.state.gantt.viewport().x;
    assert!(x.start() < at(301) as f64 && (at(300) as f64) < x.end());
    choose(&mut rt, "sell");
    click(&mut rt, "plan/toolbar/item/today");
    click(&mut rt, "plan/toolbar/item/go");
    let x = rt.state.gantt.viewport().x;
    assert!(x.start() <= at(9) as f64 && (at(9) as f64) < x.end());
}

/// `GNT-031`, `GNT-032`, J3.2: dragging the axis by 120 points to the left moves the shown time by
/// 120 / 12 = 10 days; it is reported once, at the end.
#[test]
fn gnt031_dragging_the_axis_pans_it() {
    let mut rt = open(host(many(5)), WIDE);
    choose(&mut rt, "t0");
    let axis = rect(&rt, "plan/axis");
    let from = (axis[0] + axis[2] * 0.7, axis[1] + axis[3] * 0.8);
    let before = start_day(&rt);
    hold(&mut rt, from, (from.0 - 120.0, from.1));
    assert!(rt.state.events.is_empty(), "nothing while it is dragged");
    release(&mut rt, (from.0 - 120.0, from.1));
    let moved = start_day(&rt) - before;
    assert!((moved - 10.0).abs() < 0.5, "moved by {moved} days");
    assert_eq!(viewport_events(&rt), 1);
    assert!(apart_from_viewport(&rt).is_empty());
}

/// `GNT-031`, `GNT-032`: the thumb scrolls the rows and reports once at the end; a cancelled drag
/// goes back and reports nothing.
#[test]
fn gnt032_a_cancelled_drag_of_the_thumb_goes_back() {
    let mut rt = open(host(many(300)), WIDE);
    choose(&mut rt, "t0");
    let first = rect(&rt, &row_key("t3"))[1];
    let from = middle(rect(&rt, "plan/thumb"));
    let to = (from.0, from.1 + 150.0);
    hold(&mut rt, from, to);
    let gone = |rt: &Window| {
        !there(rt, &row_key("t3")) || (rect(rt, &row_key("t3"))[1] - first).abs() > 20.0
    };
    assert!(gone(&rt), "the rows follow the thumb");
    rt.cancel_pointer();
    settle(&mut rt);
    settle(&mut rt);
    assert!(!gone(&rt), "the rows are back");
    assert!(rt.state.events.is_empty(), "{:?}", rt.state.events);
    let from = middle(rect(&rt, "plan/thumb"));
    drag(&mut rt, from, to);
    assert!(gone(&rt));
    assert_eq!(viewport_events(&rt), 1);
    assert!(apart_from_viewport(&rt).is_empty());
}

/// `GNT-033`, `GNT-014`: after keys, presses and drags on the bars the tasks are as the host gave
/// them.
#[test]
fn gnt033_the_view_changes_no_task() {
    let given = phases();
    let mut rt = open(host(given.clone()), WIDE);
    choose(&mut rt, "draw");
    let (from, to) = (spot(&rt, "draw", 3.5), spot(&rt, "draw", 9.5));
    drag(&mut rt, from, to);
    focus(&mut rt, GRID);
    for key in [
        Key::Delete,
        Key::Insert,
        Key::Function(2),
        Key::Enter,
        Key::Right,
    ] {
        press(&mut rt, key);
    }
    for sign in ["m", "s", "e", "p", "l"] {
        letter(&mut rt, sign);
    }
    assert_eq!(rt.state.gantt.plan().tasks(), given.tasks());
    assert_eq!(rt.state.gantt.plan().dependencies(), given.dependencies());
    let proposed = rt.state.events.iter();
    let proposed = proposed.filter(|event| matches!(event, GanttEvent::Proposed(_)));
    assert_eq!(proposed.count(), 0, "a view that is not editable");
}

/// `GNT-024`: with today given the picture has a line in the middle of that day; without it not.
/// Day 20 is a Friday without a bar: its middle differs from its quarter only by the line.
#[test]
fn gnt024_today_has_a_line_only_where_the_host_gives_it() {
    for today in [None, Some(march(20))] {
        let mut given = host(phases());
        given.today = today;
        let mut rt = open(given, WIDE);
        choose(&mut rt, "one");
        rt.pointer_move(2.0, 2.0);
        settle(&mut rt);
        let (x, y) = (x_of(&rt, at(20) + DAY_MS / 2), y_of(&rt, "sell"));
        let image = picture(&mut rt);
        let line = image.part([x - 2.0, y, 4.0, 1.0]);
        let beside = image.part([x - 4.0, y, 1.0, 1.0])[0];
        let differs = line.iter().any(|pixel| *pixel != beside);
        assert_eq!(differs, today.is_some(), "{today:?}");
    }
}

/// `GNT-075`, J8.3: below the breakpoint the tree takes at most 40 percent, but at least 120
/// points: 390 leave the axis 60 percent, 250 · 0.4 = 100 give way to the 120.
#[test]
fn gnt075_a_narrow_view_leaves_room_for_the_axis() {
    let rt = open(host(phases()), (390.0, 700.0));
    let axis = rect(&rt, "plan/axis");
    assert!(axis[2] >= 0.6 * 390.0 - 1.0, "{axis:?}");
    let rt = open(host(phases()), (250.0, 700.0));
    let (axis, grid) = (rect(&rt, "plan/axis"), rect(&rt, GRID));
    let tree = axis[0] - grid[0];
    assert!((119.0..=135.0).contains(&tree), "the tree: {tree}");
}

/// `GNT-077`: on a desk the levels stand in the line as one control and the tools beside them; at
/// 360 points everything is in the menu of one line, and works from there.
#[test]
fn gnt077_the_tools_move_into_a_menu_where_there_is_no_room() {
    let tools = |given: &mut Host| given.today = Some(march(4));
    let mut given = host(phases());
    tools(&mut given);
    let rt = open(given, WIDE);
    let levels: Vec<[f32; 4]> = ["day", "week", "month", "quarter"]
        .map(|name| rect(&rt, &format!("plan/toolbar/{name}")))
        .to_vec();
    for two in levels.windows(2) {
        assert!((two[0][1] - two[1][1]).abs() < 1.0, "in one line");
        let gap = two[1][0] - (two[0][0] + two[0][2]);
        assert!(gap.abs() <= 8.0, "segments of one control: gap {gap}");
    }
    let today = rect(&rt, "plan/toolbar/item/today");
    assert!((middle(today).1 - middle(levels[0]).1).abs() < 4.0);

    let mut given = host(phases());
    tools(&mut given);
    let go = given_words(&given).gantt_go_to;
    let mut rt = open(given, (360.0, 700.0));
    for name in ["day", "week", "month", "quarter", "item/today", "item/go"] {
        let key = format!("plan/toolbar/{name}");
        assert!(!there(&rt, &key), "{key} stands in the line");
    }
    choose(&mut rt, "sell");
    click(&mut rt, "plan/toolbar/more");
    choose_item(&mut rt, &go);
    let x = rt.state.gantt.viewport().x;
    assert!(x.start() <= at(9) as f64 && (at(9) as f64) < x.end());
}

fn given_words(given: &Host) -> rune_kit_extended::view::messages::Messages {
    rune_kit_extended::rune_kit::KitExt::derive(&given.kit)
}

/// `GNT-040`: the grid is one element that takes the focus, with the name of the host and a
/// summary; the rows say level, place in the whole list and whether they are open.
#[test]
fn gnt040_the_rows_are_a_tree_table() {
    let mut rt = open(host(phases()), WIDE);
    let grid = get(&rt, GRID);
    assert!(grid.role.contains("Tree"), "{grid:?}");
    assert!(grid.name.contains("The plan"), "{grid:?}");
    let more = crate::common::words_of(&rt, GRID).replace("The plan", "");
    assert!(more.chars().any(char::is_alphanumeric), "a summary");
    let rows: Vec<_> = ["one", "draw", "inner", "glue", "sell", "fair"]
        .map(|name| get(&rt, &row_key(name)))
        .to_vec();
    let base = rows[0].level.unwrap();
    let levels: Vec<usize> = rows.iter().map(|row| row.level.unwrap() - base).collect();
    assert_eq!(levels, [0, 1, 1, 2, 0, 0]);
    let first = rows[0].place.unwrap();
    for (index, row) in rows.iter().enumerate() {
        assert_eq!(row.place, Some(first + index), "{row:?}");
        assert_eq!(row.count, Some(6), "{row:?}");
    }
    let open: Vec<Option<bool>> = rows.iter().map(|row| row.open).collect();
    assert_eq!(open, [Some(true), None, Some(true), None, None, None]);
    assert!(rt.state.gantt.set_folded(&id("one"), true));
    settle(&mut rt);
    assert_eq!(get(&rt, &row_key("one")).open, Some(false));
    let far = open_far();
    let last = get(&far, &row_key("t9"));
    let start = get(&far, &row_key("t0"));
    assert_eq!(last.count, Some(500), "the whole list, not the built part");
    assert_eq!(last.place.unwrap() - start.place.unwrap(), 9);
}

fn open_far() -> Runtime<Host> {
    open(host(many(500)), WIDE)
}

/// `GNT-029`, J5.2: loading, empty and failed show the preset with its words instead of the plan.
#[test]
fn gnt029_presets_stand_for_missing_data() {
    use rune_kit_extended::model::base::Loadable;
    use rune_kit_extended::view::messages::Messages;
    let words = Messages {
        loading: "[[loading]]".into(),
        empty: "[[empty]]".into(),
        failed: "[[failed]]".into(),
        ..Messages::default()
    };
    let cases = [
        (Loadable::Loading, "[[loading]]"),
        (Loadable::Empty, "[[empty]]"),
        (
            Loadable::Failed("The server is gone".into()),
            "The server is gone",
        ),
    ];
    for (data, want) in cases {
        let mut given = host(phases());
        given.kit = given.kit.with_ext(words.clone());
        given.data = data;
        let mut rt = open(given, WIDE);
        assert!(crate::common::says(&mut rt, want), "{want}");
        assert!(find(&rt, &row_key("one")).is_none(), "no rows: {want}");
        let others = ["[[loading]]", "[[empty]]"].into_iter();
        for other in others.filter(|other| *other != want) {
            assert!(
                !crate::common::says(&mut rt, other),
                "{other} beside {want}"
            );
        }
    }
    let rt = open(host(phases()), WIDE);
    assert!(seen(&rt).iter().any(|node| node.key == row_key("one")));
}
