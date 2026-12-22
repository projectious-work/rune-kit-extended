//! The recording that is running, shared by the view, the frame hooks and, natively, the thread
//! that writes the file (`GAL-034`, `GAL-036` to `GAL-038`). Nothing is collected while no
//! recording runs.

use super::platform;
use super::recording::{Frame, Outcome, Reason, Recorder};
use rune::time::Instant;
use serde_json::{Map, Value, json};
use std::io::Write;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// `recording.event`: at most 10 viewport and hover events per second.
const EVERY_S: f64 = 0.1;
/// The end of `recording.limits`.
const LIMIT_S: f64 = 900.0;
/// A writer waits this long for the first frame before it writes the start line without it.
const HEAD_WAIT_S: f64 = 0.7;
/// Room kept below the end of the size limit for the events that wait.
const RESERVE: usize = 65_536;
/// A line is held this long before it is final: Rune reports a frame after it was drawn, and
/// what happened meanwhile must follow it. The writer ticks every quarter second, so a line is
/// still written within a second (`GAL-036`).
const HOLD_S: f64 = 0.5;
/// The size of `recording.limits`.
const LIMIT_BYTES: usize = 30_000_000;

/// What the window says about itself.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Info {
    /// The renderer, as on the overview.
    pub drawing: Option<&'static str>,
    /// The name of the graphics adapter.
    pub adapter: Option<String>,
    /// The graphics driver.
    pub driver: Option<String>,
    /// Width and height in points.
    pub window: Option<(f32, f32)>,
    /// Device pixels per point.
    pub scale: Option<f32>,
}

/// One frame as Rune reports it, before it has a time in the recording.
#[derive(Clone, Debug)]
pub struct Report {
    /// When the frame began.
    pub started: Instant,
    /// The other figures; `t` and `gap_ms` are filled in here.
    pub frame: Frame,
}

/// Holds an event back until a tenth of a second has passed, and keeps the last one.
#[derive(Clone, Debug, Default)]
struct Throttle {
    last: Option<f64>,
    waiting: Option<Value>,
}

impl Throttle {
    fn offer(&mut self, t: f64, data: Value) -> Option<Value> {
        self.waiting = Some(data);
        self.due(t)
    }

    fn due(&mut self, t: f64) -> Option<Value> {
        if self.last.is_some_and(|last| t - last < EVERY_S) {
            return None;
        }
        self.take(t)
    }

    fn take(&mut self, t: f64) -> Option<Value> {
        let data = self.waiting.take()?;
        self.last = Some(t);
        Some(data)
    }
}

/// A line that is not final yet.
#[derive(Clone, Debug)]
enum Line {
    Frame(Frame),
    GpuTime(u64, f64),
    Sample(Option<f64>, Option<f64>, Option<f64>),
    Event(String, Value),
}

impl Line {
    /// About as long as the line becomes, for the size limit.
    fn size(&self) -> usize {
        match self {
            Line::Event(_, data) => data.to_string().len() + 100,
            _ => 300,
        }
    }
}

#[derive(Clone, Debug)]
struct Session {
    recorder: Recorder,
    /// The lines that are not final, with their times, and their rough length.
    held: Vec<(f64, Line)>,
    held_bytes: usize,
    begun: Instant,
    started: bool,
    /// One per plot scene.
    viewports: [Throttle; 4],
    hover: Throttle,
    hovered: Option<Value>,
    /// What the start line and the events after it said about the window.
    told: Info,
}

impl Session {
    fn t(&self) -> f64 {
        self.begun.elapsed().as_secs_f64()
    }

    fn hold(&mut self, t: f64, line: Line) {
        self.held_bytes += line.size();
        self.held.push((t, line));
    }

    /// Gives the recorder the lines up to `until`, in the order in which they happened.
    fn settle(&mut self, until: f64) {
        self.held.sort_by(|a, b| a.0.total_cmp(&b.0));
        let ready = self.held.partition_point(|(t, _)| *t <= until);
        for (t, line) in self.held.drain(..ready) {
            self.held_bytes -= line.size();
            match line {
                Line::Frame(frame) => self.recorder.frame(frame),
                Line::GpuTime(seq, ms) => self.recorder.gpu_time(t, seq, ms),
                Line::Sample(cpu, memory, peak) => self.recorder.sample(t, cpu, memory, peak),
                Line::Event(name, data) => self.recorder.event(t, &name, data),
            }
        }
    }

    /// Makes every line final and ends the recording.
    fn end(&mut self, t: f64, reason: Reason) {
        self.release(t, true);
        self.settle(t);
        self.recorder.end(t, reason);
    }

    /// Writes the events whose wait is over; with `all`, every waiting one.
    fn release(&mut self, t: f64, all: bool) {
        let mut released = Vec::new();
        let throttles = self.viewports.iter_mut().map(|x| ("viewport", x));
        for (name, throttle) in throttles.chain([("hover", &mut self.hover)]) {
            let data = if all {
                throttle.take(t)
            } else {
                throttle.due(t)
            };
            if let Some(data) = data {
                released.push((name, data));
            }
        }
        for (name, data) in released {
            self.hold(t, Line::Event(name.to_owned(), data));
        }
    }

    /// Writes the start line, once.
    fn open(&mut self, info: &Info, start_ms: Option<f64>) {
        if !std::mem::replace(&mut self.started, true) {
            self.recorder.start(start_values(info, start_ms));
            self.told = info.clone();
        }
    }

    /// Records as events what `info` says and the start line, already written, does not.
    fn tell(&mut self, info: &Info) {
        if !self.started {
            return;
        }
        let renderer = |i: &Info| (i.drawing, i.adapter.clone(), i.driver.clone());
        if info.drawing.is_some() && renderer(info) != renderer(&self.told) {
            (self.told.drawing, self.told.adapter, self.told.driver) = renderer(info);
            self.event(
                "drawing",
                json!({ "drawing": info.drawing, "adapter": info.adapter, "driver": info.driver }),
            );
        }
        let size = |i: &Info| (i.window, i.scale);
        if info.window.is_some() && info.scale.is_some() && size(info) != size(&self.told) {
            (self.told.window, self.told.scale) = size(info);
            let (width, height) = info.window.unzip();
            self.event(
                "window",
                json!({ "width": width, "height": height, "scale": info.scale }),
            );
        }
    }

    /// Ends a recording that has reached a limit, after the events that wait (`GAL-037`).
    fn check_limits(&mut self) {
        let t = self.t();
        let full = self.recorder.size() + self.held_bytes + RESERVE > LIMIT_BYTES;
        if t >= LIMIT_S || full {
            self.end(t.min(LIMIT_S), Reason::Limit);
        }
    }

    fn event(&mut self, name: &str, data: Value) {
        let t = self.t();
        // The plot's last state belongs before the page or step changes, and before a crash.
        self.release(t, matches!(name, "page" | "step" | "panic"));
        self.hold(t, Line::Event(name.to_owned(), data));
    }
}

struct Writer {
    out: Box<dyn Write + Send>,
    head: bool,
    written: usize,
}

impl Writer {
    fn append(&mut self, head: &str, rest: &str) -> std::io::Result<()> {
        if !self.head {
            self.out.write_all(head.as_bytes())?;
            self.head = true;
        }
        self.out.write_all(rest.as_bytes())?;
        self.written += rest.len();
        self.out.flush()
    }
}

#[derive(Default)]
struct State {
    session: Option<Session>,
    info: Info,
    start_ms: Option<f64>,
    last_drawn: Option<Instant>,
    message: Option<String>,
    waker: Option<rune::Waker>,
    /// Whether something arrived outside a frame that the view does not show yet.
    news: bool,
    /// Turns Rune's observation of GPU times on while a recording runs.
    gate: Option<rune::FrameGate>,
    observing: bool,
}

impl State {
    /// The session that still records. Every use passes here, so a limit is noticed before
    /// the next line.
    fn running(&mut self) -> Option<&mut Session> {
        if let Some(session) = self.session.as_mut().filter(|s| !s.recorder.ended()) {
            session.check_limits();
        }
        if self.observing && self.session.as_ref().is_none_or(|s| s.recorder.ended()) {
            self.observe_gpu(false);
        }
        self.session.as_mut().filter(|s| !s.recorder.ended())
    }

    fn observe_gpu(&mut self, on: bool) {
        self.observing = on;
        if let Some(gate) = &self.gate {
            gate.set_enabled(on);
        }
    }
}

fn start_values(info: &Info, start_ms: Option<f64>) -> Map<String, Value> {
    let window = info
        .window
        .map(|(width, height)| json!({ "width": width, "height": height }));
    let values = [
        ("started_at", json!(platform::utc_now())),
        ("crate_version", json!(platform::CRATE_VERSION)),
        ("rune_rev", json!(platform::RUNE_REV)),
        ("profile", json!(platform::PROFILE)),
        ("platform", json!(platform::platform())),
        ("system", json!(platform::system())),
        ("processors", json!(platform::processors())),
        ("drawing", json!(info.drawing)),
        ("adapter", json!(info.adapter)),
        ("driver", json!(info.driver)),
        ("window", json!(window)),
        ("scale", json!(info.scale)),
        (
            "start_ms",
            json!(start_ms.map(|ms| (ms * 1000.0).round() / 1000.0)),
        ),
    ];
    values.into_iter().map(|(k, v)| (k.to_owned(), v)).collect()
}

/// The start line and the lines after the first `written` bytes, unless the start line is still
/// waiting for the first frame.
fn new_lines(state: &mut State, written: usize) -> Option<(String, String)> {
    let session = state.session.as_mut()?;
    if !session.started {
        if state.start_ms.is_none() && session.t() < HEAD_WAIT_S {
            return None;
        }
        session.open(&state.info, state.start_ms);
    }
    let (head, rest) = session.recorder.unwritten(written);
    Some((head.to_owned(), rest.to_owned()))
}

/// A handle to the recording; clones share it.
#[derive(Clone, Default)]
pub struct Log {
    state: Arc<Mutex<State>>,
    /// Apart from the state, so that a slow file does not hold up the window. Locked before
    /// the state, which keeps the lines in order.
    writer: Arc<Mutex<Option<Writer>>>,
}

impl Log {
    fn lock(&self) -> MutexGuard<'_, State> {
        // A panic is recorded too, so a poisoned lock is still used.
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Starts a new recording, which replaces the one kept.
    pub fn start(&self, standard_test: bool, host: Option<String>) {
        let mut state = self.lock();
        state.message = None;
        state.observe_gpu(true);
        state.session = Some(Session {
            recorder: Recorder::new(standard_test, host),
            held: Vec::new(),
            held_bytes: 0,
            #[allow(clippy::disallowed_methods)] // The clock of the recording.
            begun: Instant::now(),
            started: false,
            viewports: Default::default(),
            hover: Throttle::default(),
            hovered: None,
            told: Info::default(),
        });
    }

    /// Ends the running recording and writes its last lines.
    pub fn stop(&self, reason: Reason) {
        let mut state = self.lock();
        let (info, start_ms) = (state.info.clone(), state.start_ms);
        if let Some(session) = state.running() {
            session.open(&info, start_ms);
            session.end(session.t(), reason);
        }
        state.observe_gpu(false);
        drop(state);
        self.flush();
    }

    /// Whether a recording runs.
    pub fn running(&self) -> bool {
        self.lock().running().is_some()
    }

    /// Seconds since the running recording began.
    pub fn elapsed(&self) -> Option<f64> {
        self.lock().running().map(|s| s.t())
    }

    /// Whether an ended recording is kept and can be saved.
    pub fn saved_ready(&self) -> bool {
        let state = self.lock();
        state.session.as_ref().is_some_and(|s| s.recorder.ended())
    }

    #[allow(dead_code)] // Used by the tests and in a browser.
    /// The whole recording so far, if there ever was one.
    pub fn text(&self) -> Option<String> {
        let state = self.lock();
        let mut session = state.session.clone()?;
        if !std::mem::replace(&mut session.started, true) {
            session
                .recorder
                .start(start_values(&state.info, state.start_ms));
        }
        if !session.recorder.ended() {
            let t = session.t();
            session.release(t, true);
            session.settle(t);
        }
        Some(session.recorder.text())
    }

    /// Records an event of `recording.event`.
    pub fn event(&self, name: &str, data: Value) {
        if let Some(session) = self.lock().running() {
            session.event(name, data);
        }
    }

    /// Records a new viewport of the scene at `scene` in the list of scenes.
    pub fn viewport(&self, scene: usize, data: Value) {
        if let Some(session) = self.lock().running() {
            let t = session.t();
            if let Some(throttle) = session.viewports.get_mut(scene)
                && let Some(data) = throttle.offer(t, data)
            {
                session.hold(t, Line::Event("viewport".to_owned(), data));
            }
        }
    }

    /// Records what is under the pointer, when that changes.
    pub fn hover(&self, data: Value) {
        if let Some(session) = self.lock().running()
            && session.hovered.as_ref() != Some(&data)
        {
            session.hovered = Some(data.clone());
            let t = session.t();
            if let Some(data) = session.hover.offer(t, data) {
                session.hold(t, Line::Event("hover".to_owned(), data));
            }
        }
    }

    /// Takes what the view saw of the window; records what the recording does not say yet.
    pub fn observe(&self, change: impl FnOnce(&mut Info)) {
        let mut state = self.lock();
        change(&mut state.info);
        let info = state.info.clone();
        if let Some(session) = state.running() {
            session.tell(&info);
        }
    }

    /// Takes a frame report of Rune. `main_start` gives `start_ms` at the first drawn frame.
    pub fn frame(&self, report: Report, main_start: Instant) {
        let mut state = self.lock();
        let Report { started, mut frame } = report;
        if frame.outcome == Outcome::Drawn {
            state.start_ms.get_or_insert_with(|| {
                started.saturating_duration_since(main_start).as_secs_f64() * 1000.0
            });
            let before = state.last_drawn.replace(started);
            frame.gap_ms =
                before.map(|b| started.saturating_duration_since(b).as_secs_f64() * 1000.0);
        }
        let (info, start_ms) = (state.info.clone(), state.start_ms);
        if let Some(session) = state.running() {
            if start_ms.is_some() {
                session.open(&info, start_ms);
            }
            frame.t = started
                .saturating_duration_since(session.begun)
                .as_secs_f64();
            session.hold(frame.t, Line::Frame(frame));
        }
    }

    /// Records the GPU time of a frame.
    pub fn gpu_time(&self, seq: u64, gpu_ms: f64) {
        if let Some(session) = self.lock().running() {
            let t = session.t();
            session.hold(t, Line::GpuTime(seq, gpu_ms));
        }
    }

    #[cfg_attr(target_arch = "wasm32", allow(dead_code))] // Native only.
    /// Records the once-a-second line of processor time and memory.
    pub fn sample(&self, cpu_s: Option<f64>, memory_mb: Option<f64>, peak_mb: Option<f64>) {
        if let Some(session) = self.lock().running() {
            let t = session.t();
            session.hold(t, Line::Sample(cpu_s, memory_mb, peak_mb));
        }
    }

    /// Writes waiting events and ends a recording that has run too long.
    pub fn tick(&self) {
        let mut state = self.lock();
        let Some(session) = state.running() else {
            return;
        };
        let t = session.t();
        session.release(t, false);
        session.settle(t - HOLD_S);
    }

    #[cfg_attr(target_arch = "wasm32", allow(dead_code))] // Native only.
    /// Appends each new line of the recording to `out` from now on.
    pub fn write_to(&self, out: Box<dyn Write + Send>) {
        *self.writer.lock().unwrap_or_else(PoisonError::into_inner) = Some(Writer {
            out,
            head: false,
            written: 0,
        });
    }

    /// Writes what is not yet written (`GAL-036`).
    ///
    /// # Errors
    ///
    /// The error of the file.
    pub fn try_flush(&self) -> std::io::Result<()> {
        let mut writer = self.writer.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(writer) = writer.as_mut() else {
            return Ok(());
        };
        // Copied under the lock of the state, written without it.
        let new = new_lines(&mut self.lock(), writer.written);
        new.map_or(Ok(()), |(head, rest)| writer.append(&head, &rest))
    }

    /// Writes what is not yet written; a file that cannot be written ends the gallery with 1.
    pub fn flush(&self) {
        if let Err(error) = self.try_flush() {
            // A recording that silently loses lines would mislead whoever reads it.
            let _ = writeln!(
                std::io::stderr(),
                "gallery: cannot write the recording: {error}"
            );
            std::process::exit(1);
        }
    }

    #[allow(dead_code)] // Used by the tests and in a browser.
    /// Keeps a message for the view, for example that saving failed.
    pub fn set_message(&self, message: Option<String>) {
        let mut state = self.lock();
        state.message = message;
        state.news = true;
    }

    /// Whether something arrived since the last call that the view does not show yet.
    pub fn take_news(&self) -> bool {
        std::mem::take(&mut self.lock().news)
    }

    /// The gate of Rune's frame observation.
    pub fn set_gate(&self, gate: rune::FrameGate) {
        self.lock().gate = Some(gate);
    }

    #[cfg_attr(target_arch = "wasm32", allow(dead_code))] // Native only.
    /// Records a panic and writes the file. It does not wait for the lock: the panicking thread
    /// may hold it.
    pub fn panic(&self, data: Value) {
        let Ok(mut state) = self.state.try_lock() else {
            return;
        };
        let (info, start_ms) = (state.info.clone(), state.start_ms);
        if let Some(session) = state.running() {
            // Before the first frame too: a file without its start line says nothing.
            session.open(&info, start_ms);
            session.event("panic", data);
            // There may be no later moment to make the lines final.
            session.settle(f64::INFINITY);
        }
        drop(state);
        // The panic may have struck while the file was being written.
        let Ok(mut writer) = self.writer.try_lock() else {
            return;
        };
        let Some(writer) = writer.as_mut() else {
            return;
        };
        let new = self
            .state
            .try_lock()
            .ok()
            .and_then(|mut state| new_lines(&mut state, writer.written));
        if let Some((head, rest)) = new {
            let _ = writer.append(&head, &rest);
        }
    }

    /// Keeps the waker of the window, for results that arrive outside a frame.
    pub fn set_waker(&self, waker: rune::Waker) {
        self.lock().waker = Some(waker);
    }

    #[allow(dead_code)] // Used by the tests and in a browser.
    /// Asks for a frame.
    pub fn wake(&self) {
        if let Some(waker) = &self.lock().waker {
            waker();
        }
    }

    /// Whether Rune is asked for GPU times.
    #[cfg(test)]
    pub fn observing(&self) -> bool {
        self.lock().observing
    }

    /// Makes the running recording look `by` older than it is.
    #[cfg(test)]
    pub fn backdate(&self, by: std::time::Duration) {
        if let Some(session) = self.lock().session.as_mut()
            && let Some(earlier) = session.begun.checked_sub(by)
        {
            session.begun = earlier;
        }
    }

    /// The message to show.
    pub fn message(&self) -> Option<String> {
        self.lock().message.clone()
    }
}
