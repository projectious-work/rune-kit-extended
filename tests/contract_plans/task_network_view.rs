//! `task-network@v2`: reading, walking, zooming and the critical links.

use rune_kit_extended::model::base::Loadable;
use rune_kit_extended::model::plan::{DependencyKind, Plan, Task};
use rune_kit_extended::rune::{Key, Mods};
use rune_kit_extended::view::planning::{NetworkEvent, NetworkItem};

use crate::common::{
    Picture, SHIFT, apart, drag, enlarged, ground, hold, hush, id, letter, link, march, middle,
    picture, plan, press_at, redrawn, says, task, texts_in, title,
};
use crate::network_host::{
    WIDE, Window, box_of, box_words, critical, find_box, focus_net, fork, host, of_link, of_task,
    offers, open, push, spoken,
};
use crate::support::{press, press_with, settle};

const ZOOMS: [f32; 7] = [0.25, 0.4, 0.6, 0.8, 1.0, 1.25, 1.5];

fn pair(link_of: rune_kit_extended::model::plan::Dependency) -> Plan {
    plan(vec![task("a", 2, 5), task("b", 9, 12)], vec![link_of])
}

/// The space between the boxes of two tasks that stand beside each other.
fn gap(rt: &Window, from: &str, to: &str) -> [f32; 4] {
    let (a, b) = (box_of(rt, from), box_of(rt, to));
    let left = a[0] + a[2] + 2.0;
    let top = a[1].min(b[1]);
    let bottom = (a[1] + a[3]).max(b[1] + b[3]);
    [left, top, b[0] - 2.0 - left, bottom - top]
}

fn gap_picture(rt: &mut Window, from: &str, to: &str) -> Vec<[u8; 3]> {
    rt.pointer_move(2.0, 2.0);
    settle(rt);
    let area = gap(rt, from, to);
    let image: Picture = picture(rt);
    image.part(area)
}

fn selected(rt: &Window) -> Option<NetworkItem> {
    rt.state.net.selected().cloned()
}

fn inside(rt: &Window, name: &str) -> bool {
    let (wide, high) = rt.viewport();
    find_box(rt, name).is_some_and(|(_, [x, y, width, height])| {
        x >= 0.0 && y >= 0.0 && x + width <= wide && y + height <= high
    })
}

/// `TNW-020`, `TNW-010`, J1.1: the boxes stand in layers from left to right, each with title, dates
/// and progress; a summary without a dependency has none.
#[test]
fn tnw020_boxes_show_title_dates_and_progress() {
    let mut tasks = fork().tasks().to_vec();
    tasks.push(Task::group(id("sum"), title("sum")));
    tasks.push(task("in", 2, 4).parent(id("sum")));
    let given = plan(tasks, fork().dependencies().to_vec());
    let rt = open(host(given), WIDE);
    let [a, b, c, d] = ["a", "b", "c", "d"].map(|name| box_of(&rt, name));
    assert!(a[0] + a[2] <= b[0] && a[0] + a[2] <= c[0]);
    assert!(b[0] + b[2] <= d[0] && c[0] + c[2] <= d[0]);
    let texts = texts_in(&rt, a).into_iter().map(|(text, _)| text);
    let words = texts.collect::<Vec<String>>().join(" ");
    for part in [title("a").as_str(), "2 Mar", "4 Mar", "40"] {
        assert!(words.contains(part), "{part} in {words}");
    }
    let sum = rt.elements().into_iter().filter_map(|one| one.text);
    let boxes = sum.filter(|text| *text == title("sum")).count();
    assert_eq!(boxes, 0, "a summary without a dependency has no box");
}

/// `TNW-020`, `TNW-050`: a milestone and a summary are not only told by color: their names say it.
#[test]
fn tnw020_kinds_differ_by_name() {
    let given = plan(
        vec![
            task("a", 2, 5),
            Task::milestone(id("fair"), title("fair"), march(5)),
            Task::group(id("sum"), "Same"),
            task("in", 2, 5).parent(id("sum")),
            Task::days(id("like"), "Same", march(2), march(5)),
        ],
        vec![link("s-f", "sum", "fair"), link("l-f", "like", "fair")],
    );
    let rt = open(host(given), WIDE);
    assert!(box_words(&rt, "fair").contains("[[milestone]]"));
    assert!(!box_words(&rt, "a").contains("[[milestone]]"));
    let all = rt.elements();
    let mut same: Vec<String> = all
        .iter()
        .filter(|one| !one.exiting)
        .filter_map(|one| one.accessible_name.clone())
        .filter(|name| name.starts_with("Same"))
        .collect();
    same.sort();
    same.dedup();
    assert_eq!(same.len(), 2, "summary and task have other names: {same:?}");
}

/// `TNW-021`: a type other than finish to start and its lag are written on the arrow: the picture
/// between the boxes differs with the type and again with the lag.
#[test]
fn tnw021_the_type_and_the_lag_stand_on_the_link() {
    let base = || link("a-b", "a", "b");
    let pictures = [
        base(),
        base().kind(DependencyKind::StartToStart),
        base().kind(DependencyKind::StartToStart).lag_minutes(4_320),
        base().kind(DependencyKind::FinishToFinish),
    ]
    .map(|one| gap_picture(&mut open(host(pair(one)), WIDE), "a", "b"));
    for (index, one) in pictures.iter().enumerate() {
        for other in &pictures[index + 1..] {
            assert_ne!(one, other, "picture {index} is like a later one");
        }
    }
}

/// `TNW-021`: while a task is selected the lines that are not its own step back.
#[test]
fn tnw021_other_lines_step_back() {
    let given = plan(
        ["a", "b", "c", "d"].map(|name| task(name, 2, 5)).to_vec(),
        vec![link("a-b", "a", "b"), link("c-d", "c", "d")],
    );
    let mut rt = open(host(given), WIDE);
    let calm = gap_picture(&mut rt, "c", "d");
    assert!(rt.state.net.select(Some(of_task("a"))));
    settle(&mut rt);
    assert_ne!(gap_picture(&mut rt, "c", "d"), calm);
}

/// `TNW-022`, `TNW-026`, `TNW-040`, J4.2: a small network stands at full size. Plus and minus go
/// through the levels, by key and by button, each reported once; at the ends nothing happens.
#[test]
fn tnw022_zoom_goes_through_the_levels() {
    for by_key in [true, false] {
        let mut rt = open(host(fork()), WIDE);
        focus_net(&mut rt);
        assert!((rt.state.net.zoom() - 1.0).abs() < 0.001, "never above 1");
        let step = |rt: &mut Window, larger: bool, want: f32, events: usize| {
            rt.state.events.clear();
            match (by_key, larger) {
                (true, true) => letter(rt, "+"),
                (true, false) => letter(rt, "-"),
                (false, true) => push(rt, "Tool in"),
                (false, false) => push(rt, "Tool out"),
            }
            assert!((rt.state.net.zoom() - want).abs() < 0.001, "{want}");
            let all = vec![NetworkEvent::ViewChanged; events];
            assert_eq!(rt.state.events, all, "at {want}");
        };
        step(&mut rt, true, 1.25, 1);
        step(&mut rt, true, 1.5, 1);
        if by_key {
            step(&mut rt, true, 1.5, 0);
        }
        for zoom in ZOOMS.iter().rev().skip(1) {
            step(&mut rt, false, *zoom, 1);
        }
        if by_key {
            step(&mut rt, false, 0.25, 0);
            rt.state.events.clear();
            letter(&mut rt, "f");
        } else {
            rt.state.events.clear();
            push(&mut rt, "Tool fit");
        }
        assert!((rt.state.net.zoom() - 1.0).abs() < 0.001, "fitted again");
        assert_eq!(rt.state.events, [NetworkEvent::ViewChanged]);
    }
}

/// `TNW-022`, `TNW-040`, J4.2: Shift with an arrow and a drag on empty ground move the network,
/// each reported once; a cancelled drag goes back and reports nothing. The wheel moves or zooms.
#[test]
fn tnw022_the_network_is_moved_by_keys_and_drags() {
    let mut rt = open(host(fork()), WIDE);
    focus_net(&mut rt);
    let first = box_of(&rt, "a");
    press_with(&mut rt, Key::Right, SHIFT);
    let moved = box_of(&rt, "a");
    assert!((moved[0] - first[0]).abs() > 5.0, "{moved:?}");
    assert_eq!(rt.state.events, [NetworkEvent::ViewChanged]);
    press_with(&mut rt, Key::Left, SHIFT);
    press_with(&mut rt, Key::Down, SHIFT);
    assert!((box_of(&rt, "a")[1] - first[1]).abs() > 5.0);
    press_with(&mut rt, Key::Up, SHIFT);

    rt.state.events.clear();
    let before = box_of(&rt, "a");
    let empty = empty_place(&rt);
    drag(&mut rt, empty, (empty.0 - 60.0, empty.1 - 40.0));
    let after = box_of(&rt, "a");
    assert!((after[0] - before[0] + 60.0).abs() < 2.0, "{after:?}");
    assert!((after[1] - before[1] + 40.0).abs() < 2.0, "{after:?}");
    assert_eq!(rt.state.events, [NetworkEvent::ViewChanged]);

    rt.state.events.clear();
    let empty = empty_place(&rt);
    hold(&mut rt, empty, (empty.0 - 60.0, empty.1));
    rt.cancel_pointer();
    settle(&mut rt);
    assert!((box_of(&rt, "a")[0] - after[0]).abs() < 1.0, "it is back");
    assert!(rt.state.events.is_empty());

    let (x, y) = empty_place(&rt);
    let (zoom, place) = (rt.state.net.zoom(), box_of(&rt, "a"));
    rt.pointer_move(x, y);
    rt.wheel(x, y, 60.0);
    settle(&mut rt);
    let other = (rt.state.net.zoom() - zoom).abs() > 0.001 || box_of(&rt, "a") != place;
    assert!(other, "the wheel does something");
}

/// A place between the box of `a` and the lower edge, without a box or a line: below the first
/// layer, which holds only `a` and `z`.
fn empty_place(rt: &Window) -> (f32, f32) {
    let all = ["a", "b", "c", "d", "z"].map(|name| box_of(rt, name));
    let low = all.iter().map(|one| one[1] + one[3]).fold(0.0, f32::max);
    (all[0][0] + 100.0, (low + 40.0).min(rt.viewport().1 - 60.0))
}

/// `TNW-023`, `TNW-024`, `TNW-040`, J2.1: Right goes from a task to its first link and on to the
/// task there; Up and Down go through the links of the task left behind; Left goes back. Each step
/// reports one selection.
#[test]
fn tnw023_arrows_walk_along_the_links() {
    let mut rt = open(host(fork()), WIDE);
    focus_net(&mut rt);
    assert!(rt.state.net.select(Some(of_task("a"))));
    settle(&mut rt);
    let step = |rt: &mut Window, key: Key| {
        rt.state.events.clear();
        hush(rt);
        press(rt, key);
        let now = selected(rt).unwrap();
        assert_eq!(rt.state.events, [NetworkEvent::Selected(Some(now.clone()))]);
        now
    };
    let first = step(&mut rt, Key::Right);
    assert!([of_link("a-b"), of_link("a-c")].contains(&first));
    let turn = if step(&mut rt, Key::Down) == first {
        panic!("Down goes to the other link")
    } else {
        selected(&rt).unwrap()
    };
    assert!([of_link("a-b"), of_link("a-c")].contains(&turn));
    assert_eq!(step(&mut rt, Key::Up), first);
    let target = step(&mut rt, Key::Right);
    let want = if first == of_link("a-b") { "b" } else { "c" };
    assert_eq!(target, of_task(want));
    assert!(spoken(&mut rt).contains(&title(want)), "it is told");
    assert_eq!(step(&mut rt, Key::Left), first);
    assert_eq!(step(&mut rt, Key::Left), of_task("a"));
    let (home, end) = (step(&mut rt, Key::End), step(&mut rt, Key::Home));
    assert_ne!(home, end);
    assert!(matches!(
        (home, end),
        (NetworkItem::Task(_), NetworkItem::Task(_))
    ));
}

/// `TNW-024`, `TNW-040`, J2.2: a press selects a box or a line, a second one activates it, one on an
/// empty place or Escape clears the selection.
#[test]
fn tnw024_presses_select_activate_and_clear() {
    let mut rt = open(host(pair(link("a-b", "a", "b"))), WIDE);
    let centre = middle(box_of(&rt, "a"));
    let (a, b) = (box_of(&rt, "a"), box_of(&rt, "b"));
    // Two boxes alone stand in one row, so their link is a straight line between their middles.
    let line = (f32::midpoint(a[0] + a[2], b[0]), middle(a).1);
    for (place, item) in [(centre, of_task("a")), (line, of_link("a-b"))] {
        rt.state.events.clear();
        press_at(&mut rt, place);
        assert_eq!(
            rt.state.events,
            [NetworkEvent::Selected(Some(item.clone()))]
        );
        assert_eq!(selected(&rt), Some(item.clone()));
        rt.state.events.clear();
        press_at(&mut rt, place);
        assert_eq!(rt.state.events, [NetworkEvent::Activated(item)]);
    }
    rt.state.events.clear();
    press_at(&mut rt, (a[0] + 40.0, a[1] + a[3] + 60.0));
    assert_eq!(rt.state.events, [NetworkEvent::Selected(None)]);
    focus_net(&mut rt);
    press(&mut rt, Key::Home);
    rt.state.events.clear();
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.events, [NetworkEvent::Activated(of_task("a"))]);
    rt.state.events.clear();
    press(&mut rt, Key::Escape);
    assert_eq!(rt.state.events, [NetworkEvent::Selected(None)]);
}

/// Layers of twenty tasks, each linked to the one beside it.
fn grid(count: usize) -> Plan {
    let all = (0..count).map(|n| task(&format!("t{n}"), 2, 5)).collect();
    let links =
        (20..count).map(|n| link(&format!("l{n}"), &format!("t{}", n - 20), &format!("t{n}")));
    plan(all, links.collect())
}

/// `TNW-025`, J5.1: a network of 2,000 tasks builds no more than one of 1,000, since the same part
/// of both is shown.
#[test]
fn tnw025_only_the_shown_part_is_built() {
    let count = |tasks: usize| open(host(grid(tasks)), WIDE).elements().len();
    let (half, full) = (count(1_000), count(2_000));
    assert!(full <= half + half / 5, "{half} and {full} elements");
}

/// `TNW-026`, J4.1: until the user moves it a network is fitted into its pane, never above full
/// size, anew when the pane changes, without an event; afterwards it stays.
#[test]
fn tnw026_a_new_view_is_fitted() {
    let names = ["a", "b", "c", "d", "z"];
    let mut rt = open(host(fork()), (900.0, 600.0));
    assert!(names.iter().all(|name| inside(&rt, name)));
    let wide = rt.state.net.zoom();
    assert!(wide <= 1.0);
    rt.set_viewport((700.0, 500.0), 1.0);
    settle(&mut rt);
    settle(&mut rt);
    assert!(rt.state.net.zoom() <= wide);
    assert!(rt.state.net.zoom() >= 0.6);
    assert!(inside(&rt, "a"), "the start is shown");
    assert!(rt.state.events.is_empty(), "{:?}", rt.state.events);
    focus_net(&mut rt);
    letter(&mut rt, "-");
    let chosen = rt.state.net.zoom();
    rt.set_viewport((1_200.0, 700.0), 1.0);
    settle(&mut rt);
    settle(&mut rt);
    assert!((rt.state.net.zoom() - chosen).abs() < 0.001, "it stays");
}

/// `TNW-026`: where fitting needs a zoom below 0.6, the start stands there at 0.6; `fit` and the
/// button show the whole at any zoom.
#[test]
fn tnw026_a_large_network_shows_its_start() {
    let all: Vec<Task> = (0..14).map(|n| task(&format!("t{n}"), 2, 5)).collect();
    let links = (1..14).map(|n| link(&format!("l{n}"), &format!("t{}", n - 1), &format!("t{n}")));
    let mut rt = open(host(plan(all, links.collect())), (900.0, 600.0));
    assert!((rt.state.net.zoom() - 0.6).abs() < 0.001);
    assert!(inside(&rt, "t0"));
    assert!(!inside(&rt, "t13"));
    assert!(rt.state.net.fit());
    settle(&mut rt);
    settle(&mut rt);
    assert!(rt.state.net.zoom() < 0.6);
    assert!(inside(&rt, "t0") && inside(&rt, "t13"));
    assert!(rt.state.events.is_empty(), "the host called it");
}

/// `TNW-031`, `TNW-030`, J3.1: the names of critical tasks and links say so, and only theirs; the
/// picture of a critical link is another one. The box has a sign more, and the line is wider.
#[test]
fn tnw031_critical_ones_say_so() {
    let mut plain = open(host(pair(link("a-b", "a", "b"))), WIDE);
    let calm = gap_picture(&mut plain, "a", "b");
    let mut given = host(pair(link("a-b", "a", "b")));
    given.net.set_critical(critical(&["a"], &["a-b"])).unwrap();
    let mut rt = open(given, WIDE);
    assert!(box_words(&rt, "a").contains("[[critical]]"));
    assert!(!box_words(&rt, "b").contains("[[critical]]"));
    assert_ne!(gap_picture(&mut rt, "a", "b"), calm);
    let inner = |rt: &mut Window| {
        let [x, y, width, height] = box_of(rt, "a");
        picture(rt).part([x + 5.0, y + 5.0, width - 10.0, height - 10.0])
    };
    let more = redrawn(&inner(&mut plain), &inner(&mut rt));
    assert!(more >= 8, "a sign on the box, not only a color: {more}");
    // Four pixels for a point; the two boxes stand in one row, so the line is level between them.
    let width = |rt: &mut Window| {
        let [x, y, wide, high] = gap(rt, "a", "b").map(|edge| edge * 4.0);
        let column = enlarged(rt, 4).part([x + wide / 2.0, y, 1.0, high]);
        let back = ground(&column);
        let most = column.iter().map(|one| apart(*one, back)).max().unwrap();
        column
            .iter()
            .filter(|one| apart(**one, back) > most / 2)
            .count()
    };
    let (thin, wide) = (width(&mut plain), width(&mut rt));
    assert!(thin > 0 && wide > thin, "{wide} and {thin} quarters");
    for (window, want) in [(&mut rt, true), (&mut plain, false)] {
        focus_net(window);
        assert!(window.state.net.select(Some(of_task("b"))));
        settle(window);
        hush(window);
        press(window, Key::Left);
        assert_eq!(selected(window), Some(of_link("a-b")));
        assert_eq!(spoken(window).contains("[[critical]]"), want);
    }
}

/// `TNW-032`, `TNW-040`, J3.2: the switch and its key show the critical ones only, reported once.
#[test]
fn tnw032_the_user_shows_the_critical_ones_only() {
    for by_key in [true, false] {
        let mut given = host(fork());
        given.net.set_critical(critical(&["z"], &["a-b"])).unwrap();
        let mut rt = open(given, WIDE);
        focus_net(&mut rt);
        for only in [true, false] {
            rt.state.events.clear();
            if by_key {
                letter(&mut rt, "o");
            } else {
                push(&mut rt, "Tool only");
            }
            assert_eq!(rt.state.events, [NetworkEvent::FilterChanged(only)]);
            assert_eq!(rt.state.net.critical_only(), only);
            for (name, stays) in [("a", true), ("b", true), ("z", true), ("d", false)] {
                let titles = rt.elements().into_iter().filter_map(|one| one.text);
                let there = titles.into_iter().any(|text| text == title(name));
                assert_eq!(there, stays || !only, "{name}, only: {only}");
            }
        }
    }
}

/// `TNW-033`, `TNW-040`, J3.2: N and P, or the buttons, go through the critical tasks and links
/// from the first layer to the last and back.
#[test]
fn tnw033_steps_go_through_the_critical_ones() {
    let order = [of_task("a"), of_link("a-b"), of_task("b"), of_link("b-d")];
    for by_key in [true, false] {
        let mut given = host(fork());
        given
            .net
            .set_critical(critical(&["a", "b"], &["a-b", "b-d"]))
            .unwrap();
        let mut rt = open(given, WIDE);
        focus_net(&mut rt);
        let go = |rt: &mut Window, forward: bool, want: &NetworkItem| {
            rt.state.events.clear();
            match (by_key, forward) {
                (true, true) => letter(rt, "n"),
                (true, false) => letter(rt, "p"),
                (false, true) => push(rt, "Tool next"),
                (false, false) => push(rt, "Tool previous"),
            }
            assert_eq!(selected(rt).as_ref(), Some(want));
            assert_eq!(
                rt.state.events,
                [NetworkEvent::Selected(Some(want.clone()))]
            );
        };
        for want in &order {
            go(&mut rt, true, want);
        }
        for want in order.iter().rev().skip(1) {
            go(&mut rt, false, want);
        }
    }
}

/// `TNW-041`, `TNW-024`, J2.2: the host reads and sets the selection by identity without an event;
/// what the plan does not have is not selected.
#[test]
fn tnw041_the_host_sets_the_selection() {
    let mut rt = open(host(fork()), WIDE);
    for item in [of_task("c"), of_link("c-d")] {
        assert!(rt.state.net.select(Some(item.clone())));
        settle(&mut rt);
        assert_eq!(selected(&rt), Some(item));
    }
    assert!(!rt.state.net.select(Some(of_task("nobody"))));
    assert_eq!(selected(&rt), Some(of_link("c-d")));
    assert!(rt.state.net.select(None));
    assert_eq!(selected(&rt), None);
    assert!(rt.state.net.go_to(&id("d")));
    settle(&mut rt);
    assert_eq!(rt.state.net.current(), Some(&id("d")));
    assert!(!rt.state.net.go_to(&id("nobody")));
    assert!(rt.state.events.is_empty(), "{:?}", rt.state.events);
}

/// `TNW-050`, J1.2: the name of a task gives title, dates, progress, the task it is part of, and the
/// tasks before and behind it with the type of their dependencies.
#[test]
fn tnw050_a_name_tells_all_about_a_task() {
    let given = |kind: DependencyKind, parent: bool| {
        let middle = task("mid", 2, 5).progress(0.4);
        let middle = if parent {
            middle.parent(id("sum"))
        } else {
            middle
        };
        let plan = plan(
            vec![
                Task::group(id("sum"), title("sum")),
                task("other", 2, 4).parent(id("sum")),
                middle,
                task("pre", 2, 4),
                task("post", 9, 12),
            ],
            vec![
                link("p-m", "pre", "mid").kind(kind),
                link("m-p", "mid", "post"),
            ],
        );
        box_words(&open(host(plan), WIDE), "mid")
    };
    let name = given(DependencyKind::FinishToStart, true);
    for part in ["mid", "pre", "post", "sum"] {
        assert!(name.contains(&title(part)), "{part} in {name}");
    }
    for part in ["2 Mar 2026", "4 Mar 2026", "40"] {
        assert!(name.contains(part), "{part} in {name}");
    }
    assert!(!given(DependencyKind::FinishToStart, false).contains(&title("sum")));
    let mut names = vec![name];
    for kind in [
        DependencyKind::StartToStart,
        DependencyKind::FinishToFinish,
        DependencyKind::StartToFinish,
    ] {
        let name = given(kind, true);
        assert!(!names.contains(&name), "{kind:?} is told");
        names.push(name);
    }
}

/// Which of the tasks `t0` to `t11` stand in the list now.
fn listed(rt: &Window) -> Vec<usize> {
    let texts: Vec<String> = rt
        .elements()
        .into_iter()
        .filter(|one| !one.exiting)
        .filter_map(|one| one.text)
        .collect();
    (0..12)
        .filter(|n| texts.iter().any(|text| *text == title(&format!("t{n}"))))
        .collect()
}

/// `TNW-051`, `TNW-040`, J1.2: L and the button show the tasks as a table of five on a page without
/// the picture; every task can be reached, with its dates, its progress and its neighbors.
#[test]
fn tnw051_the_list_shows_every_task_page_by_page() {
    let given = || {
        let all = (0..12).map(|n| task(&format!("t{n}"), 2, 5).progress(0.4));
        plan(all.collect(), vec![link("l", "t0", "t1")])
    };
    let listing = || {
        let mut rt = open(host(given()), WIDE);
        focus_net(&mut rt);
        letter(&mut rt, "l");
        rt
    };
    let mut rt = listing();
    assert_eq!(rt.state.events, [NetworkEvent::ListChanged(true)]);
    assert!(rt.state.net.listed());
    let first = listed(&rt);
    assert_eq!(first.len(), 5, "{first:?}");
    assert!(says(&mut rt, "2 Mar") && says(&mut rt, "40"));
    // `t0` is before `t1`: each stands in its own line and in the line of the other.
    let texts: Vec<String> = rt
        .elements()
        .into_iter()
        .filter_map(|one| one.text)
        .collect();
    let count = |name: &str| {
        let all = texts.iter().filter(|text| text.contains(&title(name)));
        all.count()
    };
    assert!(count("t0") >= 2 && count("t1") >= 2, "{texts:?}");
    assert_eq!(count("t2"), 1, "{texts:?}");
    push(&mut rt, "Tool list");
    assert!(!rt.state.net.listed());

    // The contract does not name the buttons of the pages, so each button is tried: going on with
    // what shows other tasks has to reach all of them.
    let mut reached = first.clone();
    let places: Vec<(f32, f32)> = listing()
        .elements()
        .into_iter()
        .filter(|one| !one.exiting && one.visible[2] > 0.0 && one.role == "button")
        .map(|one| middle(one.rect))
        .collect();
    for place in places {
        let mut rt = listing();
        for _ in 0..3 {
            press_at(&mut rt, place);
            if !rt.state.net.listed() {
                break;
            }
            let now = listed(&rt);
            assert!(now.len() <= 5, "a page has five: {now:?}");
            reached.extend(now);
        }
    }
    reached.sort_unstable();
    reached.dedup();
    assert_eq!(reached, (0..12).collect::<Vec<usize>>());
}

/// `TNW-003`, J5.1: loading, empty and failed show their presets instead of the network.
#[test]
fn tnw003_presets_stand_for_missing_data() {
    for (data, want) in [
        (Loadable::Loading, "[[loading]]"),
        (Loadable::Empty, "[[empty]]"),
        (Loadable::Failed("No line".into()), "No line"),
    ] {
        let mut given = host(fork());
        given.data = data;
        let mut rt = open(given, WIDE);
        assert!(says(&mut rt, want), "{want}");
        assert!(!says(&mut rt, &title("a")), "no boxes: {want}");
    }
}

/// `TNW-020`: the host writes the dates.
#[test]
fn tnw020_dates_come_from_the_host() {
    let mut given = host(fork());
    given.dates = Some(|date| format!("<{}>", date.day()));
    let rt = open(given, WIDE);
    let name = box_words(&rt, "a");
    assert!(name.contains("<2>") && name.contains("<4>"), "{name}");
    assert!(!name.contains("2026"), "{name}");
}

/// `TNW-066`: where changing is off, its keys, buttons and drags are not there: a drag from a box
/// moves the network or nothing, but proposes nothing.
#[test]
fn tnw066_changing_is_off_at_first() {
    let mut rt = open(host(fork()), WIDE);
    focus_net(&mut rt);
    assert!(rt.state.net.select(Some(of_task("a"))));
    settle(&mut rt);
    for tool in ["link", "unlink", "new", "rename", "delete", "apply"] {
        assert!(!offers(&rt, &format!("Tool {tool}")), "{tool}");
    }
    for sign in ["c", "a", "r"] {
        letter(&mut rt, sign);
    }
    press_with(&mut rt, Key::Delete, Mods::default());
    press(&mut rt, Key::Enter);
    let (from, to) = (middle(box_of(&rt, "a")), middle(box_of(&rt, "z")));
    drag(&mut rt, from, to);
    assert!(rt.state.proposals.is_empty());
}

/// `TNW-020`: a milestone and a summary differ from a task by more than color. Each pair has the
/// same title, dates and progress at the same place, and the boxes differ in what is drawn.
#[test]
fn tnw020_kinds_differ_by_what_is_drawn() {
    let boxed = |first: Task, child: Task| {
        let given = plan(
            vec![first, child, task("end", 16, 19)],
            vec![link("s-e", "sum", "end")],
        );
        let mut rt = open(host(given), WIDE);
        let place = box_of(&rt, "sum");
        picture(&mut rt).part(place)
    };
    let usual = boxed(task("sum", 2, 5), task("in", 2, 5));
    let summary = boxed(
        Task::group(id("sum"), title("sum")),
        task("in", 2, 5).parent(id("sum")),
    );
    assert!(redrawn(&usual, &summary) >= 8, "a summary");
    let usual = boxed(task("sum", 2, 3), task("in", 2, 5));
    let milestone = boxed(
        Task::milestone(id("sum"), title("sum"), march(2)),
        task("in", 2, 5),
    );
    assert!(redrawn(&usual, &milestone) >= 8, "a milestone");
}

/// `TNW-021`: the line of a selected link stands above the others. Two tasks lead to two others, so
/// the line from the upper left box to the lower right one crosses another. It has no gap: each
/// column and each row of pixels between its ends shows its color, which is the strongest there,
/// because the others step back.
#[test]
fn tnw021_the_selected_line_stands_above_the_others() {
    let given = plan(
        vec![
            task("a", 2, 5),
            task("b", 2, 5),
            task("c", 9, 12),
            task("d", 9, 12),
        ],
        vec![
            link("a-c", "a", "c"),
            link("a-d", "a", "d"),
            link("b-c", "b", "c"),
            link("b-d", "b", "d"),
        ],
    );
    let mut rt = open(host(given), WIDE);
    let [a, b, c, d] = ["a", "b", "c", "d"].map(|name| box_of(&rt, name));
    let from = if a[1] < b[1] { "a" } else { "b" };
    let to = if c[1] > d[1] { "c" } else { "d" };
    assert!(rt.state.net.select(Some(of_link(&format!("{from}-{to}")))));
    rt.pointer_move(2.0, 2.0);
    settle(&mut rt);
    let left = (a[0] + a[2]).max(b[0] + b[2]) + 3.0;
    let right = c[0].min(d[0]) - 3.0;
    let (top, bottom) = (a[1].min(b[1]), (c[1] + c[3]).max(d[1] + d[3]));
    let area = [left, top, right - left, bottom - top].map(|edge| (edge * 3.0).floor());
    let pixels = enlarged(&mut rt, 3).part(area);
    let wide = area[2] as usize;
    let back = ground(&pixels);
    let strongest = pixels.iter().copied().max_by_key(|one| apart(*one, back));
    let strongest = strongest.unwrap();
    let near = apart(strongest, back) / 4;
    let own: Vec<(usize, usize)> = (0..pixels.len())
        .filter(|at| apart(pixels[*at], strongest) <= near)
        .map(|at| (at % wide, at / wide))
        .collect();
    let gap = (0..wide).find(|x| !own.iter().any(|(at, _)| at == x));
    assert_eq!(gap, None, "the line is broken in a column");
    let rows = |x: usize| own.iter().filter(move |(at, _)| *at == x).map(|(_, y)| *y);
    let (start, end) = (rows(0).min().unwrap(), rows(wide - 1).max().unwrap());
    let gap = (start..end).find(|y| !own.iter().any(|(_, at)| at == y));
    assert_eq!(gap, None, "the line is broken in a row");
}

fn chain(count: usize) -> Plan {
    let all = (0..count).map(|n| task(&format!("t{n}"), 2, 5)).collect();
    let links =
        (1..count).map(|n| link(&format!("l{n}"), &format!("t{}", n - 1), &format!("t{n}")));
    plan(all, links.collect())
}

/// `TNW-026`, J4.1: another network is fitted anew, as if the view were new, without an event. After
/// the user went to a task out of view nothing is fitted any more.
#[test]
fn tnw026_the_view_is_fitted_until_the_user_goes_away() {
    let size = (900.0, 600.0);
    let fresh = open(host(chain(14)), size);
    let mut rt = open(host(fork()), size);
    rt.state.net.set_plan(chain(14)).unwrap();
    settle(&mut rt);
    settle(&mut rt);
    assert!((rt.state.net.zoom() - fresh.state.net.zoom()).abs() < 0.001);
    let (now, want) = (box_of(&rt, "t0"), box_of(&fresh, "t0"));
    assert!((now[0] - want[0]).abs() < 1.0 && (now[1] - want[1]).abs() < 1.0);
    assert!(rt.state.events.is_empty(), "{:?}", rt.state.events);

    assert!(inside(&rt, "t0") && !inside(&rt, "t13"));
    focus_net(&mut rt);
    press(&mut rt, Key::End);
    settle(&mut rt);
    assert_eq!(selected(&rt), Some(of_task("t13")));
    assert!(inside(&rt, "t13"), "the selected one is in view");
    rt.set_viewport((890.0, 600.0), 1.0);
    settle(&mut rt);
    settle(&mut rt);
    assert!(!inside(&rt, "t0"), "the start does not come back");
}
