//! The state of the gallery and its view (`gallery-application@v1`). `main.rs` runs it in a
//! window; the tests include this file with `#[path]` and drive it headless (`GAL-040`).

// A test build uses a part of what `main.rs` uses.
#![cfg_attr(test, allow(dead_code, unused_imports))]

mod bench_analytics;
mod bench_project;
mod bench_report;
mod benches;
mod charts;
mod data;
mod dates;
mod inspector;
mod live_demo;
mod log;
mod overview;
mod pages;
mod parts;
mod patterns;
mod planning;
mod platform;
mod plot_view;
mod plots;
mod recording;
mod remote;
mod shell;
mod space;
mod standard;
mod statistics;
mod video;
mod video_view;
#[cfg(target_arch = "wasm32")]
mod web;
mod workbench;

use std::time::Duration;

// The names the tests, the window and the browser build use; each uses a part.
#[allow(unused_imports)]
pub use bench_analytics::Analytics;
#[allow(unused_imports)]
pub use bench_project::{Item, Project};
#[allow(unused_imports)]
pub use benches::{Benches, on_key};
#[allow(unused_imports)]
pub use log::{Info, Log, Report};
#[allow(unused_imports)]
pub use pages::{Appearance, PAGES, Page};
#[allow(unused_imports)]
pub use platform::file_name;
pub use plots::{Move, Plots, Scene};
#[allow(unused_imports)]
pub use recording::{Frame, Outcome, Reason, Recorder, redact};
#[allow(unused_imports)]
pub use workbench::{Slot, Workbench};

use plots::Decided;
use rune::time::Instant;
use rune::{Cx, El, ScrollSpec, Tx, col, el, row};
use rune_kit_extended::model::plot::{PlotEvent, PlotInput, Viewport};
use serde_json::json;
use standard::{Does, Motion, Run, STEPS, Step};
use video::{Control, Stop, Video};

/// What a frame clock tick asks of the host.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tick {
    /// When to wake again; `None` to rest.
    pub wake: Option<Duration>,
    /// Whether the standard test has just finished.
    pub finished: bool,
    /// Whether something the view shows has changed.
    pub changed: bool,
}

/// What the view shows that time alone can change.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Shown {
    page: Option<Page>,
    recording: bool,
    saved_ready: bool,
    second: u64,
    clip_failed: bool,
}

/// The whole state of the gallery.
pub struct Gallery {
    page: Page,
    appearance: Appearance,
    plots: Plots,
    parts: parts::Parts,
    patterns: patterns::Patterns,
    charts: Option<charts::Charts>,
    live: Option<live_demo::LiveDemo>,
    planning: planning::Planning,
    workbench: Option<Workbench>,
    benches: Benches,
    video: Video,
    log: Log,
    test: Option<Run>,
    /// The clock of the standard test.
    epoch: Instant,
    shown: Shown,
    /// Whether the standard test moved a plot since the last tick.
    moved: bool,
}

impl Default for Gallery {
    fn default() -> Gallery {
        Gallery::new()
    }
}

impl Gallery {
    /// The gallery as it starts: the overview, in light appearance, recording nothing.
    pub fn new() -> Gallery {
        Gallery {
            page: Page::Overview,
            appearance: Appearance::Light,
            plots: Plots::new(),
            parts: parts::Parts::new(),
            patterns: patterns::Patterns::new(),
            charts: charts::Charts::new(),
            live: live_demo::LiveDemo::new().ok(),
            planning: planning::Planning::new(),
            workbench: Workbench::new(),
            benches: Benches::new(),
            // A unit struct only where Rune has no player.
            #[allow(clippy::default_constructed_unit_structs)]
            video: Video::default(),
            log: Log::default(),
            test: None,
            #[allow(clippy::disallowed_methods)] // The clock of the standard test.
            epoch: Instant::now(),
            shown: Shown::default(),
            moved: false,
        }
    }

    /// Starts a new recording; with `standard_test`, the test starts with the next tick.
    pub fn start_recording(&mut self, standard_test: bool, host: Option<String>) {
        self.log.start(standard_test, host);
        self.test = standard_test.then(Run::default);
        self.log.event("page", json!({ "page": self.page.id() }));
        self.log
            .event("appearance", json!({ "appearance": self.appearance.id() }));
        for code in self.plots.refused() {
            self.log.event("error", json!({ "code": code }));
        }
    }

    #[allow(dead_code)] // Used by the tests and in a browser.
    /// The recording so far, if one was started.
    pub fn recording_text(&self) -> Option<String> {
        self.log.text()
    }

    /// The handle of the recording, for the hooks of the host.
    pub fn log(&self) -> &Log {
        &self.log
    }

    /// Turns recording on, or ends it.
    pub fn toggle_recording(&mut self) {
        if self.log.running() {
            self.log.stop(Reason::Stopped);
            self.test = None;
        } else {
            self.start_recording(false, None);
        }
    }

    /// The selected page.
    pub fn page(&self) -> Page {
        self.page
    }

    /// Shows a page.
    pub fn set_page(&mut self, page: Page) {
        if page != self.page {
            self.page = page;
            self.log.event("page", json!({ "page": page.id() }));
        }
    }

    /// The selected appearance.
    pub fn appearance(&self) -> Appearance {
        self.appearance
    }

    /// Applies an appearance to every part; the plots keep their viewports.
    pub fn set_appearance(&mut self, appearance: Appearance) {
        if appearance != self.appearance {
            self.appearance = appearance;
            self.log
                .event("appearance", json!({ "appearance": appearance.id() }));
        }
    }

    /// The plots of the page `plot`.
    pub fn plots(&self) -> &Plots {
        &self.plots
    }

    /// The state of the page `workbench`.
    #[allow(dead_code)] // Used by the tests.
    pub fn workbench(&self) -> Option<&Workbench> {
        self.workbench.as_ref()
    }

    /// The other workbenches of the page `workbench`.
    #[allow(dead_code)] // Used by the tests.
    pub fn benches(&self) -> &Benches {
        &self.benches
    }

    fn video(&self) -> &Video {
        &self.video
    }

    fn record_viewport(&self, scene: Scene, view: Viewport) {
        let data = json!({
            "scene": scene.id(),
            "x": [view.x.start(), view.x.end()],
            "y": [view.y.start(), view.y.end()],
        });
        self.log.viewport(scene as usize, data);
    }

    fn record_proposal(&self, decided: &Decided) {
        let p = &decided.proposal;
        self.log.event(
            "proposal",
            json!({
                "scene": Scene::Gantt.id(),
                "item": p.id.as_str(),
                "old": [p.before.start_ms, p.before.end_ms],
                "new": [p.after.start_ms, p.after.end_ms],
                "accepted": decided.accepted,
            }),
        );
    }

    fn record_control(&self, scene: Scene, label: &str) {
        self.log
            .event("control", json!({ "scene": scene.id(), "label": label }));
    }

    /// Passes what happened on a plot to its state.
    pub fn plot_input(&mut self, scene: Scene, input: PlotInput) {
        let (event, decided) = self.plots.input(scene, input);
        match event {
            Some(PlotEvent::Viewport(view)) => self.record_viewport(scene, view),
            Some(PlotEvent::Proposal(_) | PlotEvent::Range(_)) | None => {}
        }
        if let Some(decided) = decided {
            self.record_proposal(&decided);
        }
        if matches!(input, PlotInput::Hover { .. }) && self.log.running() {
            let layer = self.plots.hovered_layer(scene);
            let layer = layer.as_ref().map(|id| id.as_str());
            self.log
                .hover(json!({ "scene": scene.id(), "layer": layer }));
        }
    }

    /// A zoom, pan or reset button of a plot.
    pub fn plot_button(&mut self, scene: Scene, step: Move) {
        self.record_control(scene, step.label());
        if let Some(view) = self.plots.step(scene, step) {
            self.record_viewport(scene, view);
        }
    }

    /// The buttons `Previous task` and `Next task`.
    pub fn task_select(&mut self, label: &str, by: isize) {
        self.record_control(Scene::Gantt, label);
        self.plots.select_task(by);
    }

    /// The buttons that move the selected task by a day.
    pub fn task_move(&mut self, label: &str, days: i64) {
        self.record_control(Scene::Gantt, label);
        if let Some(decided) = self.plots.shift_task(days) {
            self.record_proposal(&decided);
        }
    }

    /// The switch `Host accepts changes`.
    pub fn toggle_accepts(&mut self) {
        self.plots.accepts = !self.plots.accepts;
    }

    /// A button of the page `video`.
    pub fn video_button(&mut self, control: Control) {
        self.video.press(control);
        self.log.event(
            "video",
            json!({ "action": control.action(), "reason": null }),
        );
    }

    fn watch_video(&mut self) {
        match self.video.stopped() {
            Some(Stop::Ended) => {
                self.log
                    .event("video", json!({ "action": "ended", "reason": null }));
            }
            Some(Stop::Failed(reason)) => {
                let reason = redact(&reason);
                self.log
                    .event("video", json!({ "action": "failed", "reason": reason }));
                self.log.event("error", json!({ "code": "clip_failed" }));
            }
            None => {}
        }
    }

    fn enter_step(&mut self, step: Step) {
        self.log.event("step", json!({ "step": step.id }));
        if let Some(page) = Page::from_id(step.page) {
            self.set_page(page);
        }
        self.plots.reset_all();
        self.moved = true;
        if step.does == Does::Video {
            // Every run plays the same part of the clip.
            self.video.rewind();
            self.video_button(Control::Play);
        }
    }

    fn move_plot(&mut self, scene: Scene, seconds: f64) {
        let Ok(plot) = self.plots.get(scene) else {
            return;
        };
        let (width, height) = plot.state.scene().size();
        match standard::motion(plot.full, seconds) {
            Some(Motion::Show(view)) => {
                if self.plots.show(scene, view) {
                    self.record_viewport(scene, view);
                    self.moved = true;
                }
            }
            Some(Motion::Hover(share)) => {
                let at = Some([share * width, height / 2.0]);
                self.plot_input(scene, PlotInput::Hover { at });
                // The crosshair follows the pointer.
                self.moved = true;
            }
            None => {}
        }
    }

    /// Advances the standard test to `now` on its clock; the result is when it wants the next
    /// tick, or `None` when it has just ended.
    fn play(&mut self, mut run: Run, now: f64) -> Option<Duration> {
        let steps = STEPS
            .iter()
            .filter(|s| Video::SUPPORTED || s.does != Does::Video)
            .count();
        let next = match run.step {
            None => {
                run.since = now;
                Some(0)
            }
            Some(i) if now - run.since >= f64::from(STEPS[i].seconds) => {
                run.since += f64::from(STEPS[i].seconds);
                Some(i + 1)
            }
            Some(_) => None,
        };
        if let Some(i) = next {
            if i >= steps {
                return None;
            }
            run.step = Some(i);
            self.enter_step(STEPS[i]);
        }
        self.test = Some(run);
        let step = STEPS[run.step.unwrap_or(0)];
        let seconds = (now - run.since).max(0.0);
        if let Does::Moves(scene) = step.does {
            self.move_plot(scene, seconds);
        }
        let left = (f64::from(step.seconds) - seconds).max(0.0);
        Some(match step.does {
            // At rest the gallery draws nothing until the step ends.
            Does::Rest => Duration::from_secs_f64(left),
            Does::Moves(_) | Does::Video => Duration::ZERO,
        })
    }

    /// Grows the live chart while it runs and is shown, and asks for the next frame then. In
    /// every other case it asks for nothing, so that the gallery rests.
    fn live_frame(&mut self, clock: f64, tx: &mut Tx) -> bool {
        let shown = self.page == Page::Charts;
        let Some(live) = self.live.as_mut() else {
            return false;
        };
        if !shown || !live.running() {
            live.rest();
            return false;
        }
        tx.wake_after(Duration::ZERO);
        live.frame(clock)
    }

    /// What has to happen with time: called once per frame and at each wake.
    pub fn tick(&mut self) -> Tick {
        self.log.tick();
        self.watch_video();
        if !self.log.running() {
            self.test = None;
        }
        let mut finished = false;
        let mut wake = None;
        if let Some(run) = self.test {
            wake = self.play(run, self.epoch.elapsed().as_secs_f64());
            if wake.is_none() {
                finished = true;
                self.test = None;
                if Video::SUPPORTED {
                    self.video.press(Control::Pause);
                }
                self.log.stop(Reason::TestComplete);
            }
        }
        // The indicator changes at each whole second; waiting events are released sooner.
        let second = self
            .log
            .elapsed()
            .map(|t| Duration::from_secs_f64((1.0 - t.fract()).max(0.01)));
        let clip = self.video.active().then(|| Duration::from_millis(250));
        let wake = [wake, second, clip].into_iter().flatten().min();
        let shown = Shown {
            page: Some(self.page),
            recording: self.log.running(),
            saved_ready: self.log.saved_ready(),
            second: self.log.elapsed().map_or(0, |t| t as u64),
            clip_failed: self.video.failure().is_some(),
        };
        let changed = std::mem::replace(&mut self.moved, false) || shown != self.shown;
        self.shown = shown;
        Tick {
            wake,
            finished,
            changed,
        }
    }
}

/// Runs once per frame and at each wake: the standard test, the indicator and the live chart
/// live on it.
pub fn poll(state: &mut Gallery, clock: f64, tx: &mut Tx) -> bool {
    let tick = state.tick();
    if let Some(wake) = tick.wake {
        tx.wake_after(wake);
    }
    // In a browser the page stays; a native standard test ends the application (GAL-035).
    if tick.finished && !cfg!(target_arch = "wasm32") {
        tx.quit();
    }
    let grown = state.live_frame(clock, tx);
    // A frame that is only wanted by the clock was asked for with `wake_after`; `true` would
    // rebuild the view on each and distort `update_ms`.
    let news = state.log().take_news();
    tick.changed || grown || news
}

fn content(state: &Gallery, cx: &mut Cx<Gallery>, k: &rune_kit::Kit) -> El {
    let page = state.page();
    let inner = match page {
        Page::Overview => overview::overview(k, cx),
        Page::Plot => plot_view::page(state, k),
        Page::Video => video_view::page(state, k),
        Page::Patterns => patterns::page(state, k),
        Page::DataGrid => parts::grid_page(state, k),
        Page::Documents => parts::document_page(state, k),
        Page::Charts => charts::page(state, k),
        Page::Planning => planning::page(state, k),
        Page::Workbench => benches::page(state, k, cx.window_size().0),
        Page::Planned(planned) => overview::planned(k, planned),
    };
    let region = col()
        .key(format!("page/{}", page.id()))
        .role("region")
        .label(page.title())
        .focusable(true)
        .grow(1.0)
        .min_h(0.0)
        .padding(space::L)
        .child(inner);
    // These scroll by themselves and need the height of the window.
    let region = match page {
        Page::DataGrid | Page::Documents | Page::Planning | Page::Workbench => region,
        _ => region.scroll(ScrollSpec::default()),
    };
    region.focus_ring(2.0, -2.0, k.c.border_focus)
}

/// The view of the gallery.
pub fn view(state: &Gallery, cx: &mut Cx<Gallery>) -> El {
    // A browser's users expect Enter to press a button; a desktop keeps its own convention.
    if platform::BROWSER {
        cx.press_on_return();
    }
    let k = state.appearance().kit();
    let drawing = platform::drawing(cx.renderer_kind(), cx.gpu_adapter_info());
    let adapter = cx
        .gpu_adapter_info()
        .map(|a| (a.name.clone(), a.driver.clone()));
    let size = cx.window_size();
    state.log().observe(|info| {
        let named = |s: String| (!s.is_empty()).then_some(s);
        info.drawing = Some(drawing);
        info.adapter = adapter.as_ref().and_then(|(n, _)| named(n.clone()));
        info.driver = adapter.and_then(|(_, d)| named(d));
        info.window = Some(size);
    });
    let mut main = col()
        .grow(1.0)
        .min_w(0.0)
        .self_stretch()
        .child(shell::header(state, &k))
        .child(content(state, cx, &k));
    if let Some(footer) = shell::footer(state, cx, &k) {
        main = main.child(footer);
    }
    // An element of no size, whose layout tells the device pixels per point.
    let probe = el()
        .size(1.0, 1.0)
        .absolute(0.0, 0.0)
        .a11y_hidden()
        .on_layout_tx(|s: &mut Gallery, _, tx| {
            let scale = tx.scale();
            s.log().observe(|info| info.scale = Some(scale));
        });
    row()
        .w_full()
        .h_full()
        .items_stretch()
        .fill(k.c.bg_base)
        // Rune gives pasted text to the root alone; a grid gets it from here.
        .on_paste(|s: &mut Gallery, text, tx| match s.page() {
            Page::DataGrid => parts::paste(s, text, tx),
            Page::Workbench => benches::paste(s, text, tx),
            _ => {}
        })
        .child(shell::navigation(state, &k))
        .child(main)
        .child(probe)
        .children(patterns::palette(state, &k))
        .children(benches::palette(state, &k))
}
