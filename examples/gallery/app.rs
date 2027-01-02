//! The state of the gallery and its view (`gallery-application@v6`). `main.rs` runs it in a
//! window; the tests include this file with `#[path]` and drive it headless (`GAL-040`).

// A test build uses a part of what `main.rs` uses.
#![cfg_attr(test, allow(dead_code, unused_imports))]

mod access;
mod algorithms;
mod appointments;
mod approval;
mod bench_analytics;
mod bench_project;
mod bench_report;
mod benches;
mod biology;
mod board;
mod bookings;
mod brought;
mod browser;
mod budget;
mod canvas;
pub mod catalog;
mod charts;
mod chemistry;
mod chess;
mod chords;
mod compare;
mod conversation;
mod data;
mod dates;
mod delivery;
mod diagrams;
mod docking;
mod drawings;
mod editors;
mod entries;
mod exchange;
mod export;
mod file_manager;
mod files;
mod folio;
mod form_design;
mod formula_input;
mod formulas;
mod graphs;
mod inputs;
mod inspector;
mod kit;
mod later;
mod latex;
mod layout;
mod live_demo;
pub mod loading;
mod log;
mod logs;
mod mailbox;
mod maps;
mod marked;
mod motion;
pub mod near;
mod network;
mod notices;
mod overview;
mod pages;
mod parts;
mod patterns;
mod phone;
mod phones;
mod pivot;
mod planning;
mod platform;
mod plot_view;
mod plots;
mod printing;
mod programs;
mod recording;
mod references;
mod remote;
mod ribbon;
mod rules;
mod services;
mod shared_plan;
mod shares;
mod shell;
mod signs;
mod space;
mod special;
mod spreadsheet;
mod stage;
mod standard;
#[path = "../standard_components/mod.rs"]
mod standard_components;
mod statistics;
mod tabled;
mod tables;
mod talks;
mod task_list;
mod themes;
mod tours;
mod trends;
mod values;
mod versions;
mod video;
mod video_view;
mod viewers;
#[cfg(target_arch = "wasm32")]
mod web;
mod whiteboard;
mod wired;
mod workbench;
mod workload;
mod works;
mod written;

use rune_kit_extended::view::canvas::CanvasState;
use rune_kit_extended::view::export::ExportState;
use std::cell::{Cell, RefCell};
use std::time::Duration;

// The names the tests, the window and the browser build use; each uses a part.
#[allow(unused_imports)]
pub use bench_analytics::Analytics;
#[allow(unused_imports)]
pub use bench_project::Project;
#[allow(unused_imports)]
pub use benches::Benches;
#[allow(unused_imports)]
pub use log::{Info, Log, Report};
#[allow(unused_imports)]
pub use pages::{Appearance, Choice, PAGES, Page};
#[allow(unused_imports)]
pub use platform::file_name;
pub use plots::{Move, Plots, Scene};
#[allow(unused_imports)]
pub use recording::{Frame, Outcome, Reason, Recorder, redact};
#[allow(unused_imports)]
pub use space::BAR;
#[allow(unused_imports)]
pub use standard_components::{decode_pictures, hooks};
#[allow(unused_imports)]
pub use themes::Theme;
#[allow(unused_imports)]
pub use workbench::{Slot, Workbench};

use later::Later;
use plots::Decided;
use rune::time::Instant;
use rune::{ColorScheme, Cx, El, KeyEvent, TextEdit, Tx, col, el, row};
use rune_kit_extended::model::plot::{PlotEvent, PlotInput, Viewport};
use rune_kit_extended::rune_kit::mermaid::web_ready_generation;
use rune_kit_extended::rune_kit::{self, Kit, SegmentedMetrics};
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
    /// The parts of the gallery that are there.
    loading: loading::Loading,
    /// The example that stands alone, if one does.
    example: Option<&'static str>,
    choice: Choice,
    /// Whether the computer or browser asks for dark, as the last view read it.
    system_dark: Cell<bool>,
    /// What Rune had drawn of the diagrams at the last frame.
    diagrams_ready: u64,
    /// Whether only the examples near the visible part are drawn, as in a browser.
    pub near_only: bool,
    /// The Kit of the theme `neutral`.
    kit_of: fn(bool) -> Kit,
    themes: themes::Themes,
    /// `None` until the user shows or hides the navigation: it follows the window's width.
    navigation: Option<bool>,
    /// The frame that takes the place of header and navigation on a phone.
    phone: phone::Phone,
    /// The groups of the navigation that show their pages.
    unfolded: Vec<&'static str>,
    phones: Later<phones::Phones>,
    /// The width beside the navigation.
    room: Cell<f32>,
    zoom: f32,
    less_motion: bool,
    search: TextEdit,
    /// How the last view was drawn (`GAL-003`).
    drawing: Cell<&'static str>,
    /// The address that the browser shows.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    address: RefCell<String>,
    plots: Later<Plots>,
    parts: Later<parts::Parts>,
    patterns: Later<patterns::Patterns>,
    versions: Later<versions::Versions>,
    editors: Later<editors::Editors>,
    viewers: Later<viewers::Viewers>,
    sketch: Later<canvas::Sketch>,
    whiteboard: Later<whiteboard::Whiteboard>,
    file_manager: Later<file_manager::Files>,
    camp: Later<form_design::Camp>,
    charts: Option<Box<charts::Charts>>,
    /// The samples of the sparklines, with what was read from them.
    sparklines: Later<charts::Sparklines>,
    live: Option<Box<live_demo::LiveDemo>>,
    delivery: Option<Box<delivery::DeliveryCharts>>,
    board: Later<board::Sprint>,
    talk: Later<conversation::Talk>,
    rules: Later<rules::Rules>,
    talks: Later<talks::Talks>,
    post: Later<mailbox::Post>,
    logs: Later<logs::Logs>,
    works: Later<works::Works>,
    services: Later<services::Services>,
    diary: Later<appointments::Diary>,
    rooms: Later<bookings::Rooms>,
    network: Option<Box<network::Dependencies>>,
    workload: Option<Box<workload::Workload>>,
    folio: Option<Box<folio::Folio>>,
    totals: Option<Box<pivot::Totals>>,
    /// On the heap: a debug build moves the gallery over its stack several times.
    tables: Option<Box<tables::Tables>>,
    /// The values beside the charts of several pages.
    tabled: tabled::Tabled,
    shares: Option<Box<shares::Shares>>,
    // On the heap: the state of so many charts is large for the stack.
    special: Option<Box<special::Special>>,
    maps: Option<Box<maps::Maps>>,
    formulas: Later<formulas::Formulas>,
    algorithms: Later<algorithms::Algorithms>,
    references: Later<references::Cited>,
    chess: Option<Box<chess::Chess>>,
    chemistry: Option<Box<chemistry::Chemistry>>,
    chords: Option<Box<chords::Chords>>,
    compare: Option<Box<compare::Compare>>,
    spreadsheet: Option<Box<spreadsheet::Spreadsheet>>,
    trends: Option<Box<trends::Trends>>,
    inputs: Later<inputs::Inputs>,
    entries: Later<entries::Entries>,
    diagrams: Later<diagrams::Diagrams>,
    graphs: Later<graphs::Graphs>,
    drawings: Later<drawings::Drawings>,
    docking: Option<Box<docking::Desk>>,
    news: Later<notices::News>,
    counter: Later<tours::Counter>,
    editor: Later<ribbon::Desk>,
    planning: Later<planning::Planning>,
    biology: Option<Box<biology::Biology>>,
    formula_input: Later<formula_input::FormulaInputs>,
    latex: Later<latex::Latex>,
    marked: Later<marked::Marked>,
    export: Option<Box<export::Exports>>,
    exports: ExportState,
    printing: Option<Box<printing::Printing>>,
    exchange: Option<Box<exchange::Exchange>>,
    chosen_files: files::Files,
    workbench: Option<Box<Workbench>>,
    benches: Later<Benches>,
    /// The state of the standard components.
    standard: Later<standard_components::State>,
    /// What the elements of the page and of the header opened above the window, for this frame.
    layers: RefCell<Vec<El>>,
    video: Later<Video>,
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
    /// The gallery as it starts: the start page, in the system's appearance, recording nothing.
    pub fn new() -> Gallery {
        let mut gallery = Gallery::bare();
        loading::start(&mut gallery);
        gallery
    }

    /// The gallery without its parts, as a browser starts it.
    pub fn bare() -> Gallery {
        Gallery {
            page: Page::Start,
            loading: loading::Loading::default(),
            example: None,
            choice: Choice::System,
            system_dark: Cell::new(false),
            diagrams_ready: 0,
            near_only: cfg!(target_arch = "wasm32"),
            kit_of: kit::neutral,
            themes: themes::Themes::default(),
            navigation: None,
            phone: phone::Phone::new(),
            unfolded: vec![pages::PARTS[0].groups[0].id],
            phones: Later::default(),
            room: Cell::new(f32::MAX),
            zoom: space::ZOOM,
            less_motion: false,
            search: TextEdit::new(""),
            drawing: Cell::new("Unknown"),
            address: RefCell::new(String::new()),
            plots: Later::default(),
            parts: Later::default(),
            patterns: Later::default(),
            versions: Later::default(),
            editors: Later::default(),
            viewers: Later::default(),
            file_manager: Later::default(),
            camp: Later::default(),
            sparklines: Later::default(),
            live: None,
            planning: Later::default(),
            export: None,
            exports: ExportState::new("exports"),
            printing: None,
            exchange: None,
            chosen_files: files::Files::default(),
            charts: None,
            delivery: None,
            board: Later::default(),
            talk: Later::default(),
            rules: Later::default(),
            talks: Later::default(),
            post: Later::default(),
            logs: Later::default(),
            services: Later::default(),
            diary: Later::default(),
            rooms: Later::default(),
            network: None,
            workload: None,
            folio: None,
            totals: None,
            tables: None,
            tabled: tabled::Tabled::default(),
            shares: None,
            special: None,
            maps: None,
            compare: None,
            trends: None,
            sketch: Later::default(),
            whiteboard: Later::default(),
            works: Later::default(),
            formulas: Later::default(),
            algorithms: Later::default(),
            references: Later::default(),
            drawings: Later::default(),
            formula_input: Later::default(),
            latex: Later::default(),
            marked: Later::default(),
            chess: None,
            chemistry: None,
            chords: None,
            spreadsheet: None,
            biology: None,
            inputs: Later::default(),
            entries: Later::default(),
            diagrams: Later::default(),
            graphs: Later::default(),
            docking: None,
            news: Later::default(),
            counter: Later::default(),
            editor: Later::default(),
            workbench: None,
            benches: Later::default(),
            standard: Later::default(),
            layers: RefCell::default(),
            video: Later::default(),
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
        self.log_appearance();
        self.log_theme();
        for code in self.plots.there().into_iter().flat_map(Plots::refused) {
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

    /// The canvas of its page.
    #[allow(dead_code)] // Used by the tests.
    pub fn canvas_mut(&mut self) -> &mut CanvasState {
        self.sketch.state_mut()
    }

    /// The canvas of the page `whiteboard`.
    #[allow(dead_code)] // Used by the tests.
    pub fn whiteboard_mut(&mut self) -> &mut CanvasState {
        self.whiteboard.state_mut()
    }

    /// Shows a page.
    pub fn set_page(&mut self, page: Page) {
        self.open(page, None);
    }

    /// Shows a page, or one of its examples alone.
    pub fn open(&mut self, page: Page, example: Option<&'static str>) {
        if page == self.page && example == self.example {
            return;
        }
        let another = page != self.page;
        self.example = example;
        self.page = page;
        for part in self.loading.all() {
            (part.opened)(self, example.unwrap_or(page.id()));
        }
        if another {
            if let Some(group) = page.group()
                && !self.unfolded(group.id)
            {
                // One group at a time keeps the list short.
                self.unfolded = vec![group.id];
            }
            self.log.event("page", json!({ "page": page.id() }));
        }
    }

    /// Whether the navigation shows the pages of this group.
    fn unfolded(&self, group: &str) -> bool {
        self.unfolded.contains(&group)
    }

    /// Shows or hides the pages of a group in the navigation.
    fn fold(&mut self, group: &'static str) {
        if self.unfolded(group) {
            self.unfolded.retain(|id| *id != group);
        } else {
            self.unfolded.push(group);
        }
    }

    /// Shows the pages of every group in the navigation.
    #[allow(dead_code)] // Used by the tests.
    pub fn unfold_all(&mut self) {
        let groups = pages::PARTS.iter().flat_map(|part| part.groups);
        self.unfolded = groups.map(|group| group.id).collect();
    }

    /// The example that stands alone, if one does.
    #[allow(dead_code)] // Used by the tests.
    pub fn example(&self) -> Option<&'static str> {
        self.example
    }

    /// The page and example as the address of a browser names them.
    #[allow(dead_code)] // Used by the tests and in a browser.
    pub fn address(&self) -> String {
        match self.example {
            Some(example) => format!("{}/{example}", self.page.id()),
            None => self.page.id().to_owned(),
        }
    }

    /// Opens what an address names; an unknown one changes nothing.
    #[allow(dead_code)] // Used by the tests and in a browser.
    pub fn open_address(&mut self, address: &str) {
        let (page, example) = address
            .split_once('/')
            .map_or((address, None), |(p, e)| (p, Some(e)));
        if let Some(page) = Page::from_id(page) {
            let found = catalog::examples(page)
                .iter()
                .find(|e| Some(e.id) == example);
            self.open(page, found.map(|e| e.id));
        }
    }

    /// Opens the page that the browser's address names.
    #[cfg(target_arch = "wasm32")]
    pub fn open_browser_address(&mut self) {
        if let Some(address) = browser::fragment() {
            self.open_address(&address);
        }
    }

    /// The appearance that is drawn; some color themes have only one.
    pub fn appearance(&self) -> Appearance {
        self.theme().drawn(self.wanted_appearance())
    }

    /// The appearance that the user or the computer asks for.
    pub fn wanted_appearance(&self) -> Appearance {
        match self.choice {
            Choice::Light => Appearance::Light,
            Choice::Dark => Appearance::Dark,
            Choice::System if self.system_dark.get() => Appearance::Dark,
            Choice::System => Appearance::Light,
        }
    }

    /// What the user chose.
    pub fn choice(&self) -> Choice {
        self.choice
    }

    /// The Kit of the theme and appearance that are drawn.
    #[allow(dead_code)] // Used by some tests.
    pub fn kit(&self) -> Kit {
        self.kit_with(false)
    }

    /// Draws the theme `neutral` with another Kit; the function gets whether it is to be dark.
    #[allow(dead_code)] // For a repository that shows the gallery in its own look.
    pub fn set_kit(&mut self, kit_of: fn(bool) -> Kit) {
        self.kit_of = kit_of;
    }

    pub fn log_appearance(&self) {
        let appearance = self.appearance().id();
        self.log
            .event("appearance", json!({ "appearance": appearance }));
    }

    fn set_choice(&mut self, choice: Choice) {
        let before = self.appearance();
        self.choice = choice;
        if before != self.appearance() {
            self.log_appearance();
        }
    }

    /// Applies an appearance to every part; the plots keep their viewports.
    pub fn set_appearance(&mut self, appearance: Appearance) {
        self.set_choice(match appearance {
            Appearance::Light => Choice::Light,
            Appearance::Dark => Choice::Dark,
        });
    }

    /// The choice of the header, which the window's own parts follow too.
    fn choose(&mut self, choice: Choice, tx: &mut Tx) {
        self.set_choice(choice);
        tx.set_color_scheme(self.color_scheme());
    }

    /// What the window's own parts follow.
    pub fn color_scheme(&self) -> ColorScheme {
        match (self.theme().only(), self.choice) {
            (Some(Appearance::Light), _) | (None, Choice::Light) => ColorScheme::Light,
            (Some(Appearance::Dark), _) | (None, Choice::Dark) => ColorScheme::Dark,
            (None, Choice::System) => ColorScheme::System,
        }
    }

    /// Takes what the computer or browser asks for.
    fn follow_system(&self, dark: bool) {
        let before = self.appearance();
        self.system_dark.set(dark);
        if before != self.appearance() {
            self.log_appearance();
        }
    }

    /// The size of the view, 1 at the start.
    pub fn zoom(&self) -> f32 {
        self.zoom
    }

    fn step_zoom(&mut self, larger: bool) {
        let next = if larger {
            space::ZOOMS.iter().find(|&&z| z > self.zoom + 0.01)
        } else {
            space::ZOOMS.iter().rev().find(|&&z| z < self.zoom - 0.01)
        };
        self.zoom = next.copied().unwrap_or(self.zoom);
    }

    fn reset_zoom(&mut self) {
        self.zoom = space::ZOOM;
    }

    /// The keys of a browser for the size: Cmd or Ctrl with plus, minus and zero.
    fn zoom_key(&mut self, event: &KeyEvent) -> bool {
        if event.is_command('+') || event.is_command('=') {
            self.step_zoom(true);
        } else if event.is_command('-') {
            self.step_zoom(false);
        } else if event.is_command('0') {
            self.reset_zoom();
        } else {
            return false;
        }
        true
    }

    fn navigation_open(&self, width: f32) -> bool {
        self.navigation.unwrap_or(width >= space::NARROW)
    }

    fn show_navigation(&mut self, open: bool) {
        self.navigation = Some(open);
    }

    fn less_motion(&self) -> bool {
        self.less_motion
    }

    fn toggle_motion(&mut self) {
        self.less_motion = !self.less_motion;
    }

    /// The plots of the page `plot`.
    pub fn plots(&self) -> &Plots {
        &self.plots
    }

    /// The state of the page `workbench`, the customers.
    #[allow(dead_code)] // Used by the tests.
    pub fn workbench(&self) -> Option<&Workbench> {
        self.workbench.as_deref()
    }

    /// The state of the other workbenches.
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
        if let Some(PlotEvent::Viewport(view)) = event {
            self.record_viewport(scene, view);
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
        let Some(video) = self.video.there_mut() else {
            return;
        };
        match video.stopped() {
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
        let shown = self.page == Page::Live;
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

    /// The identity of the newest message of the page `conversation`.
    #[allow(dead_code)] // Used by the tests.
    pub fn newest_message(&self) -> Option<String> {
        self.talk.newest().map(ToString::to_string)
    }

    /// Plays the answer that runs and is shown, like [`Self::live_frame`].
    fn talk_frame(&mut self, clock: f64, tx: &mut Tx) -> bool {
        if self.page != Page::Conversation || !self.talk.running() {
            self.talk.rest();
            return false;
        }
        tx.wake_after(Duration::ZERO);
        self.talk.frame(clock)
    }

    /// Lets the lines of the log arrive that runs and is shown, like [`Self::live_frame`].
    fn logs_frame(&mut self, clock: f64, tx: &mut Tx) -> bool {
        if self.page != Page::Logs || !self.logs.running() {
            self.logs.rest();
            return false;
        }
        tx.wake_after(Duration::ZERO);
        self.logs.frame(clock)
    }

    /// Plays the others on the canvas that is shown, like [`Self::live_frame`].
    fn canvas_frame(&mut self, clock: f64, tx: &mut Tx) -> bool {
        match self.page {
            Page::Canvas => {
                let (news, next) = self.sketch.frame(clock);
                if let Some(next) = next {
                    tx.wake_after(next);
                }
                news
            }
            Page::Whiteboard => self.whiteboard.frame(clock).is_some_and(|(new, wait)| {
                tx.wake_after(Duration::from_secs_f64(wait));
                new
            }),
            _ => false,
        }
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
            let now = self.epoch.elapsed().as_secs_f64();
            // All steps are on pages of one group.
            let page = Page::from_id(STEPS[0].page).unwrap_or(self.page);
            wake = match self.loading.of(page) {
                Some(part) => (part.play)(self, run, now),
                None => {
                    // The test begins when its part has come.
                    self.set_page(page);
                    Some(Duration::from_millis(100))
                }
            };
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
        let clip = self
            .video
            .there()
            .is_some_and(Video::active)
            .then(|| Duration::from_millis(250));
        let wake = [wake, second, clip].into_iter().flatten().min();
        let shown = Shown {
            page: Some(self.page),
            recording: self.log.running(),
            saved_ready: self.log.saved_ready(),
            second: self.log.elapsed().map_or(0, |t| t as u64),
            clip_failed: self.video.there().is_some_and(|v| v.failure().is_some()),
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
    let come = loading::frame(state, tx);
    let mut grown = false;
    for part in state.loading.all() {
        grown |= (part.frame)(state, clock, tx);
    }
    // A frame that is only wanted by the clock was asked for with `wake_after`; `true` would
    // rebuild the view on each and distort `update_ms`.
    let news = state.log().take_news() | files::arrived(state);
    // In a browser, Rune loads what draws diagrams later and draws them beside the page.
    let ready = web_ready_generation();
    let drawn = std::mem::replace(&mut state.diagrams_ready, ready) != ready;
    tick.changed || come || grown || news || drawn
}

/// The window's keys: the size, and Ctrl+K or Cmd+K on the pages of the workbenches and of the
/// group "Components".
pub fn on_key(state: &mut Gallery, event: &KeyEvent, tx: &mut Tx) -> bool {
    let part = state.loading.of(state.page());
    state.zoom_key(event)
        || part.is_some_and(|part| (part.key)(state, event, tx))
        || phone::on_key(state, event, tx)
}

/// The view of the gallery.
pub fn view(state: &Gallery, cx: &mut Cx<Gallery>) -> El {
    // A browser's users expect Enter to press a button; a desktop keeps its own convention.
    if platform::BROWSER {
        cx.press_on_return();
    }
    cx.zoom(state.zoom());
    cx.titlebar_height(space::BAR * state.zoom());
    // Only the wish for less: the system's own setting stays as it is.
    if state.less_motion() {
        cx.reduced_motion(true);
    }
    state.follow_system(cx.system_dark());
    let k = state.kit_with(cx.system_increased_contrast());
    let mut k = k.with_touch_controls(cx.touch_controls());
    if cx.touch_controls() {
        // Rune keeps the height of its segments on touch.
        let own = k.metrics.segmented;
        let own = own.unwrap_or_else(|| SegmentedMetrics::kit(&k));
        let height = own.height.max(
            k.ext::<rune_kit_extended::view::tokens::Design>()
                .size
                .touch
                + 2.0 * own.inset,
        );
        k.metrics.segmented = Some(SegmentedMetrics { height, ..own });
    }
    let drawing = platform::drawing(cx.renderer_kind(), cx.gpu_adapter_info());
    state.drawing.set(drawing);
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
    #[cfg(target_arch = "wasm32")]
    {
        let address = state.address();
        if *state.address.borrow() != address {
            browser::show(&address);
            state.address.replace(address);
        }
    }
    if phone::wanted(state, cx, &k) {
        state.room.set(size.0);
        let mut layer = Vec::new();
        let k = k.with_ext(phone::Compact {
            on: true,
            aside: state.phone.aside,
            narrow: true,
        });
        let frame = phone::frame(state, cx, &k, &mut layer);
        let window = window(&k).child(frame);
        return finish(state, &k, window, layer);
    }
    let open = state.navigation_open(size.0);
    let nav = match (open, size.0 >= space::COMPACT) {
        (false, _) => 0.0,
        (true, true) => space::NAV,
        (true, false) => space::NAV_NARROW,
    };
    state.room.set(size.0 - nav);
    let k = k.with_ext(phone::Compact {
        narrow: size.0 - nav < space::NARROW,
        ..phone::Compact::default()
    });
    let mut body = row().w_full().grow(1.0).min_h(0.0).items_stretch();
    if open {
        body = body.child(shell::navigation(state, &k, size.0));
    }
    let main = col()
        .key("main")
        .grow(1.0)
        .min_w(0.0)
        .self_stretch()
        .child(stage::content(state, cx, &k, size.0 - nav));
    let [top, right, bottom, left] = cx.safe_area();
    let insets = cx.chrome_insets();
    let mut window = window(&k)
        // The header stands in the title bar, which a Mac counts as unsafe.
        .pt(if insets.height > 0.0 { insets.top } else { top })
        .pr(right)
        .pb(bottom)
        .pl(left)
        .child(shell::header(state, cx, &k))
        .child(body.child(main));
    if platform::BROWSER && !open {
        window = window.child(shell::footer(state, &k));
    }
    finish(state, &k, window, Vec::new())
}

/// The window without its content.
fn window(k: &Kit) -> El {
    col().w_full().h_full().fill(k.c.page)
}

/// Adds what stands above every page: palettes, questions, menus and `layer`.
fn finish(state: &Gallery, k: &Kit, window: El, layer: Vec<El>) -> El {
    // An element of no size, whose layout tells the device pixels per point.
    let probe = el()
        .size(1.0, 1.0)
        .absolute(0.0, 0.0)
        .a11y_hidden()
        .on_layout_tx(|s: &mut Gallery, _, tx| {
            let scale = tx.scale();
            s.log().observe(|info| info.scale = Some(scale));
        });
    let mut window = window.child(probe);
    if let Some(part) = state.loading.of(state.page()) {
        window = window.children((part.layers)(state, k));
    }
    let mut layers = layer;
    layers.append(&mut state.layers.borrow_mut());
    for part in state.loading.all() {
        layers.extend((part.everywhere)(state, k));
    }
    // Rune gives pasted text to the root alone, which the layers make another element than the window; a
    // grid gets it from here.
    rune_kit::root(window, layers).on_paste(|s: &mut Gallery, text, tx| {
        if let Some(part) = s.loading.of(s.page()) {
            (part.paste)(s, text, tx);
        }
    })
}
