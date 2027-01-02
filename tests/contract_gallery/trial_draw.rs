//! `rendering-trial@v2`: the plot in a headless Rune runtime: elements, colors, caching, input, labels and
//! accessibility; and what the repository says about the measuring program.
//!
//! The labels stand inside the plot here, as the trial has them; `plot-engine@v2` keeps that as a choice
//! and takes the colors of the roles from `ChartTokens` and `PlanningTokens` and the texts of labels from its
//! own rules.
#![allow(clippy::disallowed_methods, clippy::float_cmp)]

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::plot::{Axis, Layer, PlotInput, PlotState, Sample, Viewport, Window};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Color, Cx, El, Env, Key, Runtime, WheelEvent, el};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::render::{LabelPlace, PlotSurface};
use rune_kit_extended::view::tokens::{ChartTokens, Design};

use crate::scripts::read;
use crate::support::{press, settle};

const SIZE: (f32, f32) = (400.0, 300.0);

struct Host {
    plot: PlotState,
    got: Vec<PlotInput>,
    dark: bool,
    words: bool,
}

fn kit(dark: bool) -> Kit {
    Design::look(Kit::neutral(dark))
}

fn view(host: &Host, _: &mut Cx<Host>) -> El {
    let mut surface = PlotSurface::new("plot", "Trial", &host.plot)
        .labels(LabelPlace::Inside)
        .on_input(|host: &mut Host, input, _| {
            host.got.push(input);
            host.plot.apply(input);
        });
    if host.words {
        surface = surface.tick_format(|value, step, axis| format!("{value}|{step}|{axis:?}"));
    }
    el().padding(40.0).child(
        el().w(SIZE.0)
            .h(SIZE.1)
            .child(surface.build(&kit(host.dark))),
    )
}

fn bars(at: f64) -> PlotState {
    let window = |a, b| Window::new(a, b).unwrap();
    let all = [(at, 8.0), (30.0, 8.0)].map(|(x, y)| Sample { x, y: Some(y) });
    let viewport = Viewport {
        x: window(0.0, 10.0),
        y: window(0.0, 10.0),
    };
    let mut plot = PlotState::new(Axis::Linear, Axis::Linear, viewport);
    plot.add_layer(Layer::bars(Id::new("a"), all.into(), 4.0).unwrap())
        .unwrap();
    plot
}

fn window_with(plot: PlotState) -> Runtime<Host> {
    let host = Host {
        plot,
        got: Vec::new(),
        dark: false,
        words: false,
    };
    let mut rt = Runtime::new(host, view, (480.0, 380.0), Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

/// The pixels of the window at scale 1, painted on the processor: red, green, blue from 0 to 255.
fn pixels(rt: &mut Runtime<Host>) -> impl Fn(f32, f32) -> [u8; 3] + use<> {
    let (width, height) = (480_u32, 380_u32);
    let mut painter = CpuPainter::new(1);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let clear = rt.clear_color();
    let scene = Scene::new(
        &rt.instances,
        &rt.text.atlas,
        &rt.images,
        (width, height),
        clear,
    )
    .srgb_blend(true)
    .fade_stops(rt.fade_stops())
    .spatial_nodes(rt.spatial_nodes());
    let mut all = vec![0_u8; (width * height * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut all, width, height));
    drop(scene);
    // The painter writes blue, green, red, alpha, one pixel for each point.
    move |x, y| {
        let at = (y as usize * width as usize + x as usize) * 4;
        [all[at + 2], all[at + 1], all[at]]
    }
}

/// A linear color as the screen gets it.
fn screen(color: Color) -> [u8; 3] {
    [color.r, color.g, color.b].map(|v| {
        let v = if v <= 0.003_130_8 {
            v * 12.92
        } else {
            1.055 * v.powf(1.0 / 2.4) - 0.055
        };
        (v * 255.0).round().clamp(0.0, 255.0) as u8
    })
}

fn alike(a: [u8; 3], b: [u8; 3]) -> bool {
    a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 3)
}

/// `RTR-042`, J4.1: the elements of the plot, which takes the size that its parent gives.
#[test]
fn rtr042_the_surface_has_its_elements() {
    let rt = window_with(bars(5.0));
    let of = |key: &str| {
        let all = rt.elements();
        let found = all
            .iter()
            .find(|e| e.key.as_deref() == Some(key) || e.path.ends_with(&format!("/{key}")));
        found.unwrap_or_else(|| panic!("no element {key}")).rect
    };
    assert_eq!(of("plot"), [40.0, 40.0, 400.0, 300.0]);
    for key in ["plot/base", "plot/overlay"] {
        assert_eq!(of(key), of("plot"), "{key}");
    }
    assert_eq!(rt.state.plot.scene().size(), SIZE);
    of("plot/x-tick-1");
    of("plot/y-tick-1");
}

/// `RTR-042`, J4.1: the primitives have the colors of their roles in the `Kit`, in light and dark, and
/// nothing is painted outside of the element.
#[test]
fn rtr042_the_primitives_have_the_colors_of_the_kit() {
    for dark in [false, true] {
        // The bar covers 9 to 13 of 10: it goes on beyond the right edge.
        let mut rt = window_with(bars(11.0));
        let outside = pixels(&mut rt)(470.0, 300.0);
        rt.state.dark = dark;
        settle(&mut rt);
        let at = pixels(&mut rt);
        let tokens = kit(dark).ext::<ChartTokens>().into_owned();
        // x = 9.5 of 10: 40 + 380; y = 5 of 10: 40 + 150. The values 3.3 and 9.1 lie between the lines.
        let (bar, ground) = (at(422.0, 183.0), at(172.0, 67.0));
        assert!(
            alike(bar, screen(tokens.series[0])),
            "dark {dark}: {bar:?} and {:?}",
            screen(tokens.series[0])
        );
        assert!(
            alike(ground, screen(tokens.background)),
            "dark {dark}: {ground:?}"
        );
        for (x, y) in [
            (442.0, 183.0),
            (470.0, 183.0),
            (422.0, 345.0),
            (30.0, 183.0),
        ] {
            assert!(
                alike(at(x, y), outside),
                "dark {dark}: something is painted at {x}, {y}"
            );
        }
    }
}

/// How often something that is cached was built again in the next frame.
fn built(rt: &mut Runtime<Host>) -> u64 {
    rt.frame(1.0 / 60.0);
    u64::from(rt.frame_cache_counts().memo_misses)
}

/// `RTR-044`, J4.2: after a hover the base is kept; after a zoom, a change to dark and another plot it is
/// built again.
#[test]
fn rtr044_the_base_is_kept_while_only_the_overlay_changes() {
    let mut rt = window_with(bars(5.0));
    rt.pointer_move(200.0, 200.0);
    assert_eq!(built(&mut rt), 0, "a hover builds the base again");
    assert!(rt.state.plot.hover().is_some() && !rt.state.plot.overlay().is_empty());
    settle(&mut rt);
    rt.wheel_event(WheelEvent::new(0.0, 50.0).at(200.0, 200.0));
    assert!(built(&mut rt) > 0, "a zoom keeps the old base");
    settle(&mut rt);
    rt.update(|host, _| host.dark = true);
    assert!(built(&mut rt) > 0, "another Kit keeps the old base");
    settle(&mut rt);
    rt.update(|host, _| {
        host.plot = bars(3.0);
        host.plot.apply(PlotInput::Resize {
            width: SIZE.0,
            height: SIZE.1,
            scale: 1.0,
        });
    });
    assert!(built(&mut rt) > 0, "another plot keeps the old base");
}

/// `RTR-045`, J4.3: size, hover, wheel and drag arrive as `surface_input` says, in points of the plot.
#[test]
fn rtr045_input_arrives_in_points_of_the_plot() {
    let mut rt = window_with(bars(5.0));
    assert_eq!(
        rt.state.got,
        [PlotInput::Resize {
            width: 400.0,
            height: 300.0,
            scale: 1.0
        }]
    );
    let take = |rt: &mut Runtime<Host>| {
        settle(rt);
        std::mem::take(&mut rt.state.got)
    };
    take(&mut rt);
    rt.pointer_move(140.0, 90.0);
    assert_eq!(
        take(&mut rt),
        [PlotInput::Hover {
            at: Some([100.0, 50.0])
        }]
    );
    rt.wheel_event(WheelEvent::new(3.0, 20.0).at(140.0, 90.0));
    assert_eq!(
        take(&mut rt),
        [PlotInput::Wheel {
            at: [100.0, 50.0],
            dx: 3.0,
            dy: 20.0
        }]
    );

    rt.pointer_down(140.0, 90.0);
    rt.pointer_move(160.0, 95.0);
    rt.pointer_up(160.0, 95.0);
    let got = take(&mut rt);
    assert_eq!(
        got.first(),
        Some(&PlotInput::Press { at: [100.0, 50.0] }),
        "{got:?}"
    );
    assert!(
        got.contains(&PlotInput::Drag { at: [120.0, 55.0] }),
        "{got:?}"
    );
    assert!(
        got.contains(&PlotInput::Release { at: [120.0, 55.0] }),
        "{got:?}"
    );
    assert!(!got.contains(&PlotInput::Cancel));

    rt.pointer_leave();
    assert_eq!(take(&mut rt).last(), Some(&PlotInput::Hover { at: None }));
}

/// `RTR-045`, J4.3: Escape and a pointer that the system takes away cancel a drag.
#[test]
fn rtr045_a_drag_can_be_cancelled() {
    for escape in [true, false] {
        let mut rt = window_with(bars(5.0));
        rt.pointer_move(140.0, 90.0);
        rt.pointer_down(140.0, 90.0);
        rt.pointer_move(180.0, 90.0);
        rt.frame(1.0 / 60.0);
        rt.state.got.clear();
        if escape {
            press(&mut rt, Key::Escape);
        } else {
            rt.cancel_pointer();
            settle(&mut rt);
        }
        let got = &rt.state.got;
        assert!(got.contains(&PlotInput::Cancel), "Escape {escape}: {got:?}");
        assert!(
            !got.iter().any(|i| matches!(i, PlotInput::Release { .. })),
            "{got:?}"
        );
    }
}

/// The texts of the labels of an axis, by their number.
fn labels(rt: &Runtime<Host>, axis: &str) -> Vec<(usize, String, [f32; 4])> {
    let mark = format!("plot/{axis}-tick-");
    let mut out = Vec::new();
    for e in rt.elements() {
        let Some((_, number)) = e.path.rsplit_once(&mark) else {
            continue;
        };
        let number = number.split('/').next().unwrap().parse().unwrap();
        if let Some(text) = e.text {
            out.push((number, text, e.rect));
        }
    }
    out.sort_by_key(|l| l.0);
    out
}

/// `RTR-046`, J4.4: the text of `tick_format` is used; labels keep 4 points apart, inside the plot and at
/// their ticks.
#[test]
fn rtr046_labels_have_the_given_text_and_their_place() {
    let mut rt = window_with(bars(5.0));
    rt.state.words = true;
    settle(&mut rt);
    let found = labels(&rt, "x");
    assert!(found.len() > 1);
    let ticks = rt.state.plot.scene().x_ticks().to_vec();
    let step = ticks[1].1 - ticks[0].1;
    for (i, text, rect) in &found {
        assert_eq!(*text, format!("{}|{step}|Linear", ticks[*i].1));
        let middle = rect[0] + rect[2] / 2.0 - 40.0;
        let free = rect[0] > 41.0 && rect[0] + rect[2] < 439.0;
        assert!(
            !free || (middle - ticks[*i].0).abs() < 2.5,
            "label {i} is not at its tick"
        );
        assert!(
            rect[0] >= 39.5 && rect[0] + rect[2] <= 440.5 && rect[1] + rect[3] <= 340.5,
            "{rect:?}"
        );
    }
    for pair in found.windows(2) {
        assert!(
            pair[1].2[0] - pair[0].2[0] - pair[0].2[2] >= 3.5,
            "{pair:?}"
        );
    }
}

/// `RTR-046`, `plot-engine@v2` `PLE-008`: a number has the decimals of its step.
#[test]
fn rtr046_numbers_have_the_decimals_of_the_step() {
    let mut plot = bars(0.5);
    let window = |a, b| Window::new(a, b).unwrap();
    assert!(plot.set_viewport(Viewport {
        x: window(0.0, 1.0),
        y: window(0.0, 10.0)
    }));
    let rt = window_with(plot);
    // 400 / 80 = 5 or 400 / 56 = 7 ticks at most: the step is 0.2, with one decimal.
    let texts: Vec<String> = labels(&rt, "x").into_iter().map(|l| l.1).collect();
    assert!(
        texts.contains(&"0.4".to_owned()) && !texts.contains(&"0.40".to_owned()),
        "{texts:?}"
    );
    let texts: Vec<String> = labels(&rt, "y").into_iter().map(|l| l.1).collect();
    // 300 / 40 = 7: raw = 1.43, step 2.
    assert!(texts.contains(&"4".to_owned()), "{texts:?}");
}

/// `RTR-047`, J4.5: a screen reader gets one picture with the name, and neither canvases nor labels.
#[test]
fn rtr047_a_screen_reader_gets_one_picture() {
    let rt = window_with(bars(5.0));
    let tree: serde_json::Value =
        serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
    let mut all = Vec::new();
    fn walk(at: &serde_json::Value, out: &mut Vec<(String, String, String)>) {
        let text = |field: &str| at[field].as_str().unwrap_or_default().to_owned();
        out.push((text("key"), text("role"), text("name")));
        at["children"]
            .as_array()
            .into_iter()
            .flatten()
            .for_each(|c| walk(c, out));
    }
    walk(&tree, &mut all);
    let pictures = all
        .iter()
        .filter(|(_, role, name)| role == "image" && name == "Trial");
    assert_eq!(pictures.count(), 1, "{all:?}");
    for part in ["plot/base", "plot/overlay", "-tick-"] {
        assert!(
            !all.iter().any(|(key, ..)| key.contains(part)),
            "{part}: {all:?}"
        );
    }
}

/// `RTR-049`, J5.1: the trial is a workspace of its own on the same revision of Rune, which the root leaves
/// out, and it draws only through the surface of the library.
#[test]
fn rtr049_the_trial_stands_apart() {
    let (manifest, root) = (read("trial/Cargo.toml"), read("Cargo.toml"));
    assert!(
        manifest.lines().any(|l| l.trim().starts_with("[workspace")),
        "no workspace of its own"
    );
    assert!(
        manifest.contains("name = \"rendering-trial\"") && manifest.contains("publish = false")
    );
    let exclude = root
        .split("exclude = [")
        .skip(1)
        .map(|e| e.split(']').next().unwrap());
    assert!(
        exclude.into_iter().any(|e| e.contains("\"trial\"")),
        "the root does not exclude trial"
    );
    let commits = |lock: &str| {
        let sources = lock
            .lines()
            .filter(|l| l.starts_with("source") && l.contains("/rune"));
        let mut all: Vec<String> = sources
            .map(|l| l.rsplit('#').next().unwrap().to_owned())
            .collect();
        all.sort();
        all.dedup();
        all
    };
    let package = |lock: &str| {
        let rune = lock
            .split("[[package]]")
            .find(|p| p.contains("name = \"rune\"\n"))
            .expect("no crate rune");
        commits(rune)
    };
    assert_eq!(
        package(&read("trial/Cargo.lock")),
        package(&read("Cargo.lock"))
    );

    let mut folders = vec![crate::scripts::root().join("trial/src")];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap();
            let words: Vec<&str> = text
                .split(|c: char| !c.is_alphanumeric() && c != '_')
                .collect();
            assert!(
                !words.contains(&"canvas") && !words.contains(&"Shape"),
                "{} draws itself",
                path.display()
            );
        }
    }
}

/// `RTR-069`, J6.3: the record has its headings and columns, keeps rehearsals apart, and a row
/// that is beyond the target has the sentence about ADR-0004.
#[test]
fn rtr069_the_record_has_its_entries() {
    let text = read("docs/performance.md");
    for heading in [
        "## Reference desktop",
        "## Frame-time harness",
        "## Frame times",
        "### Rehearsals in the container, not evidence",
    ] {
        assert!(
            text.lines().any(|l| l.starts_with(heading)),
            "no heading {heading}"
        );
    }
    let columns = "| date | Rune revision | workload | frames/s | p50 ms | p95 ms | p99 ms | CPU % | memory MB | cold start ms | warm start ms | within target |";
    assert!(text.contains(columns), "the table has other columns");
    for name in ["MacBook Air", "Apple M2", "trial/", "frame-profile"] {
        assert!(text.contains(name), "{name} is missing");
    }
    for verdict in text
        .lines()
        .filter(|l| l.trim_start().starts_with("Verdict "))
    {
        assert!(
            verdict.contains("within target: ") && verdict.contains("no target: chart-history"),
            "{verdict}"
        );
        let not = verdict
            .split("not within target: ")
            .nth(1)
            .expect("no list of what is not within");
        let reopen = text.contains("ADR-0004 is to be reopened before F-10 starts.");
        assert!(not.starts_with("none") || reopen, "{verdict}");
    }
}

/// `RTR-065`, J6.4: a session that stands as evidence has its results file, which says `evidence = true`.
#[test]
fn rtr065_only_evidence_counts() {
    let text = read("docs/performance.md");
    let times = text.split("## Frame times").nth(1).expect("no heading");
    let counted = times
        .split("### Rehearsals in the container")
        .next()
        .unwrap();
    // A row of 12 columns has 13 lines between and around them and begins with its date.
    let rows = counted
        .lines()
        .filter(|l| l.starts_with("| 2") && l.matches('|').count() == 13);
    for row in rows {
        let date = row.split('|').nth(1).unwrap().trim();
        let results = read(&format!("docs/performance/rendering-trial-{date}.toml"));
        assert!(
            results.lines().any(|l| l.trim() == "evidence = true"),
            "{date} is no evidence"
        );
    }
}

/// `RTR-049`, `ignored`: Git keeps the results and the build of the trial out.
#[test]
fn rtr049_git_ignores_the_results() {
    let ignore = read(".gitignore");
    for path in ["trial-results", "trial/target"] {
        assert!(
            ignore.lines().any(|l| l.trim_matches('/') == path),
            "{path} is not ignored"
        );
    }
}
