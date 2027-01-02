//! `gallery-application@v7`: the pages of the group of the library itself: values of the build, the plot
//! trial and the video.

use rune_kit_extended::model::plot::IntervalItem;

use crate::app::{Gallery, Move, Scene};
use crate::common::{Window, at, day, drag, get, is_named, page_words, push, words_in};
use crate::recording::{events, stop};
use crate::support::settle;

/// `GAL-003`, J1.3: the values of the build and of the computer. Without a window nothing is known about
/// how frames are drawn.
#[test]
#[allow(clippy::disallowed_methods)]
fn gal003_the_overview_shows_the_build() {
    let rt = at("#overview");
    let words = page_words(&rt);
    for label in [
        "Crate version",
        "Rune revision",
        "Platform",
        "Drawing",
        "Build",
    ] {
        assert!(words.contains(label), "{label} is missing");
    }
    assert!(words.contains(env!("CARGO_PKG_VERSION")));
    let lock = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.lock")).unwrap();
    let rune = lock
        .split("[[package]]")
        .find(|p| p.contains("name = \"rune\"\n"))
        .expect("no crate rune");
    let source = rune
        .lines()
        .find(|l| l.starts_with("source"))
        .expect("rune has no source");
    let revision = source.rsplit('#').next().unwrap();
    assert!(
        words.contains(&revision[..12]),
        "not the revision {revision}"
    );
    assert!(words.contains(std::env::consts::ARCH), "{words}");
    assert!(
        words.contains("Unknown"),
        "the drawing is not Unknown without a window"
    );
    assert!(words.contains(if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    }));
}

/// `GAL-004`: the four scenes, each with the five buttons, and the four of the Gantt bars.
#[test]
fn gal004_each_scene_has_its_buttons() {
    let titles = [
        ("mixed", "Line, bars and points"),
        ("large", "100,000 samples"),
        ("candles", "Candles"),
        ("gantt", "Gantt bars"),
    ];
    let found: Vec<_> = Scene::ALL.iter().map(|s| (s.id(), s.title())).collect();
    assert_eq!(found, titles);
    let labels: Vec<_> = Move::ALL.iter().map(|m| m.label()).collect();
    assert_eq!(labels, ["Zoom in", "Zoom out", "Earlier", "Later", "Reset"]);
    let rt = at("#plot");
    for (id, title) in titles {
        assert!(page_words(&rt).contains(title));
        get(&rt, &format!("plot/{id}"));
        for label in labels.iter() {
            let button = get(&rt, &format!("control/{id}/{label}"));
            assert!(button.focusable, "{id}: {label} has no keyboard");
        }
    }
    for label in [
        "Previous task",
        "Next task",
        "Move one day earlier",
        "Move one day later",
    ] {
        get(&rt, &format!("control/gantt/{label}"));
    }
}

/// The x window of a scene after the steps, with the one of all data before.
fn windows(rt: &mut Window, scene: &str, steps: &[&str]) -> Vec<[f64; 2]> {
    let mut out = Vec::new();
    for step in steps {
        rt.state.start_recording(false, None);
        push(rt, &format!("control/{scene}/{step}"));
        stop(rt);
        let all = events(rt, "viewport");
        let last = all
            .iter()
            .rfind(|d| d["scene"] == scene)
            .expect("no viewport")
            .clone();
        out.push([
            last["x"][0].as_f64().unwrap(),
            last["x"][1].as_f64().unwrap(),
        ]);
    }
    out
}

/// `GAL-004`, `GAL-012`: the steps of `plot_controls`: by the factor 2 about the centre, by a quarter of what
/// is visible, and back to all data.
#[test]
fn gal004_the_buttons_change_the_viewport() {
    let mut rt = at("#plot");
    for scene in ["mixed", "large", "candles", "gantt"] {
        let steps = [
            "Zoom in", "Reset", "Zoom in", "Zoom in", "Earlier", "Later", "Zoom out", "Reset",
        ];
        let found = windows(&mut rt, scene, &steps);
        let all = found[1];
        let (middle, width) = ((all[0] + all[1]) / 2.0, all[1] - all[0]);
        let about = |w: f64| [middle - w / 2.0, middle + w / 2.0];
        let quarter = about(width / 4.0);
        // A quarter of the visible width / 4 is width / 16.
        let earlier = quarter.map(|x| x - width / 16.0);
        let half = about(width / 2.0);
        let wanted = [half, all, half, quarter, earlier, quarter, half, all];
        for ((step, found), wanted) in steps.iter().zip(&found).zip(wanted) {
            for (f, w) in found.iter().zip(wanted) {
                assert!(
                    (f - w).abs() < width * 1e-4,
                    "{scene}, {step}: {found:?} and not {wanted:?}"
                );
            }
        }
    }
}

fn center(rt: &mut Window, key: &str) -> [f32; 4] {
    let wanted = key.to_owned();
    rt.update(move |_, tx| tx.scroll_into_view(wanted));
    settle(rt);
    get(rt, key).rect
}

/// `GAL-004`: a drag pans a plot and the wheel zooms it, as the plot view of the rendering trial does.
#[test]
fn gal004_drag_and_wheel_work_on_a_plot() {
    let mut rt = at("#plot");
    let before = windows(&mut rt, "large", &["Zoom in"])[0];
    let [left, top, width, height] = center(&mut rt, "plot/large");
    let (x, y) = (left + width / 2.0, top + height / 2.0);
    rt.state.start_recording(false, None);
    drag(&mut rt, (x, y), (x + 100.0, y));
    stop(&mut rt);
    let all = events(&rt, "viewport");
    let moved = all
        .iter()
        .rfind(|d| d["scene"] == "large")
        .expect("the drag moves nothing");
    let span = |d: &serde_json::Value| [d["x"][0].as_f64().unwrap(), d["x"][1].as_f64().unwrap()];
    let after = span(moved);
    assert!(
        after[0] < before[0],
        "a drag to the right shows earlier data: {before:?}, {after:?}"
    );
    let widths = (before[1] - before[0], after[1] - after[0]);
    assert!(
        (widths.0 - widths.1).abs() < widths.0 * 1e-4,
        "the drag zooms"
    );
    rt.state.start_recording(false, None);
    crate::common::wheel(&mut rt, (x, y), 0.0, 120.0);
    stop(&mut rt);
    let zoomed = events(&rt, "viewport")
        .iter()
        .rfind(|d| d["scene"] == "large")
        .map(span);
    let zoomed = zoomed.expect("the wheel does nothing on a plot");
    assert!(
        (zoomed[1] - zoomed[0] - widths.1).abs() > widths.1 * 0.01,
        "the wheel does not zoom"
    );
}

/// The first bar that the pointer finds, as the left end, the right end and the height in the window.
fn a_bar(rt: &mut Window) -> (f32, f32, f32) {
    let [left, top, width, height] = center(rt, "plot/gantt");
    for row in 1..40_u8 {
        let y = top + height * f32::from(row) / 40.0;
        let mut run: Option<(f32, f32)> = None;
        let mut x = left + 4.0;
        while x < left + width - 4.0 {
            rt.pointer_move(x, y);
            rt.frame(1.0 / 60.0);
            if rt.state.plots().hovered_layer(Scene::Gantt).is_some() {
                run = Some((run.map_or(x, |r| r.0), x));
            } else if run.is_some() {
                break;
            }
            x += 6.0;
        }
        if let Some((from, to)) = run.filter(|r| r.1 - r.0 >= 24.0) {
            return (from, to, y);
        }
    }
    panic!("the pointer finds no bar");
}

/// `GAL-004`: the values of what is under the pointer are shown as text, or that there is nothing.
#[test]
fn gal004_the_values_under_the_pointer_are_text() {
    let mut rt = at("#plot");
    assert_eq!(rt.state.plots().hover_text(), "Nothing under the pointer");
    assert!(words_in(&rt, "hover-text").contains("Nothing under the pointer"));
    let (from, to, y) = a_bar(&mut rt);
    rt.pointer_move((from + to) / 2.0, y);
    settle(&mut rt);
    let text = rt.state.plots().hover_text();
    assert_ne!(text, "Nothing under the pointer");
    assert!(
        words_in(&rt, "hover-text").contains(&text),
        "the page does not show: {text}"
    );
}

fn spans(rt: &Window) -> Vec<IntervalItem> {
    rt.state.plots().tasks().to_vec()
}

fn said(rt: &Window) -> String {
    let text = rt.state.plots().decision.clone().expect("no decision");
    assert!(
        words_in(rt, "decision-text").contains(&text),
        "the page does not show: {text}"
    );
    text
}

/// Checks `Accepted: <task>, <old start> to <new start>` and gives both starts in days.
fn accepted(rt: &Window) -> (String, i64, i64) {
    let text = said(rt);
    let rest = text
        .strip_prefix("Accepted: ")
        .unwrap_or_else(|| panic!("not accepted: {text}"));
    let (task, dates) = rest.rsplit_once(", ").expect("no dates");
    let (old, new) = dates.split_once(" to ").expect("no two dates");
    assert_eq!((old.len(), new.len()), (10, 10), "{text}");
    (task.to_owned(), day(old), day(new))
}

/// `GAL-005`, `GAL-012`, J1.5: a button proposes one day, and the host accepts or rejects as the switch says.
#[test]
fn gal005_a_button_moves_a_task_by_a_day() {
    let mut rt = at("#plot");
    assert!(is_named(
        &rt,
        "gantt-switch",
        "switch",
        "Host accepts changes"
    ));
    assert!(rt.state.plots().accepts, "the switch is off at start");
    for (label, days) in [("Move one day later", 1), ("Move one day earlier", -1)] {
        let task = rt.state.plots().selected_task();
        push(&mut rt, &format!("control/gantt/{label}"));
        let (said, old, new) = accepted(&rt);
        assert_eq!((said.as_str(), new - old), (task, days), "{label}");
    }
    push(&mut rt, "gantt-switch");
    assert!(!rt.state.plots().accepts);
    let (before, task) = (spans(&rt), rt.state.plots().selected_task());
    push(&mut rt, "control/gantt/Move one day later");
    let text = said(&rt);
    let start = text
        .strip_prefix(&format!("Rejected: {task} stays at "))
        .expect("another text");
    assert_eq!(start.len(), 10, "{text}");
    day(start);
    assert!(before == spans(&rt), "a rejected proposal moves the bar");
}

/// `GAL-005`: the buttons for the task before and after choose which one the others move.
#[test]
fn gal005_the_task_can_be_chosen() {
    let mut rt = at("#plot");
    let first = rt.state.plots().selected_task();
    push(&mut rt, "control/gantt/Next task");
    let second = rt.state.plots().selected_task();
    assert_ne!(first, second);
    push(&mut rt, "control/gantt/Move one day later");
    assert_eq!(accepted(&rt).0, second);
    push(&mut rt, "control/gantt/Previous task");
    assert_eq!(rt.state.plots().selected_task(), first);
}

/// `GAL-005`, `GAL-012`, J1.5: a bar that is dragged stays with an accepting host and jumps back with
/// another.
#[test]
fn gal005_a_bar_can_be_dragged() {
    let mut rt = at("#plot");
    let (from, to, y) = a_bar(&mut rt);
    let x = (from + to) / 2.0;
    let before = spans(&rt);
    drag(&mut rt, (x, y), (x + 60.0, y));
    let (_, old, new) = accepted(&rt);
    assert!(new > old, "a drag to the right makes it later");
    assert!(before != spans(&rt), "the bar did not stay");

    push(&mut rt, "gantt-switch");
    let (from, to, y) = a_bar(&mut rt);
    let x = (from + to) / 2.0;
    let before = spans(&rt);
    drag(&mut rt, (x, y), (x + 60.0, y));
    assert!(said(&rt).starts_with("Rejected: "));
    assert!(before == spans(&rt), "the bar did not jump back");
}

/// `GAL-045`, J5.10: the data of the plots are the same in each gallery.
#[test]
fn gal045_the_tasks_are_the_same_each_time() {
    let (a, b) = (Gallery::new(), Gallery::new());
    assert_eq!(a.plots().tasks().len(), 12, "plot_scene: 12 tasks");
    assert!(a.plots().tasks() == b.plots().tasks());
    assert!(a.plots().tasks().iter().all(|t| t.row < 12));
    assert!(
        a.plots().refused().is_empty(),
        "a scene cannot be drawn: {:?}",
        a.plots().refused()
    );
}

/// `GAL-006`, J1.6: the controls of the clip, or the text of its failure where it cannot be played.
#[test]
fn gal006_the_video_has_its_controls_or_says_why_not() {
    let rt = at("#video");
    if cfg!(target_os = "macos") {
        for name in ["Play", "Pause", "Restart"] {
            assert!(
                !rt.find_all_by_role("button", name).is_empty(),
                "{name} is missing"
            );
        }
    } else {
        assert!(page_words(&rt).contains("This device cannot play the clip."));
    }
}

/// `GAL-006`, `GAL-026`: the clip keeps its limits, is H.264 and has no audio track.
#[test]
#[allow(clippy::disallowed_methods)]
fn gal006_the_clip_is_small_and_silent() {
    let clip = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/examples/gallery/assets/clip.mp4"
    ))
    .unwrap();
    assert!(clip.len() <= 1_000_000, "{} bytes", clip.len());
    let holds = |mark: &[u8]| clip.windows(mark.len()).any(|w| w == mark);
    assert!(holds(b"avc1"), "the clip is not H.264");
    assert!(
        holds(b"vide") && !holds(b"soun"),
        "the clip has an audio track"
    );
    // mvhd, version 0: version and flags, created, changed, units per second, duration; 4 bytes each.
    let at = clip
        .windows(4)
        .position(|w| w == b"mvhd")
        .expect("no movie header")
        + 4;
    assert_eq!(clip[at], 0, "another version of the header");
    let number = |from: usize| u32::from_be_bytes(clip[from..from + 4].try_into().unwrap());
    assert!(
        number(at + 16) <= 10 * number(at + 12),
        "the clip is longer than 10 seconds"
    );
}

/// `GAL-084`, J7.6: the labels of the axes stand beside the plot area (`rendering-trial@v2`: `<key>/base` has
/// the data, `<key>/x-tick-<i>` and `<key>/y-tick-<i>` are labels).
#[test]
fn gal084_labels_cover_no_data() {
    let mut rt = at("#plot");
    for scene in ["mixed", "large", "candles", "gantt"] {
        let key = format!("plot/{scene}");
        center(&mut rt, &key);
        let all = rt.elements();
        let base = all
            .iter()
            .find(|e| e.path.ends_with(&format!("{key}/base")))
            .expect("no plot area")
            .rect;
        let labels: Vec<_> = all
            .iter()
            .filter(|e| e.path.contains(&format!("{key}/")) && e.path.contains("-tick-"))
            .collect();
        assert!(!labels.is_empty(), "{scene} has no labels");
        for label in labels {
            let r = label.rect;
            let wide = (r[0] + r[2]).min(base[0] + base[2]) - r[0].max(base[0]);
            let high = (r[1] + r[3]).min(base[1] + base[3]) - r[1].max(base[1]);
            assert!(
                wide <= 0.5 || high <= 0.5,
                "{scene}: {:?} lies on the data",
                label.text
            );
        }
    }
}
