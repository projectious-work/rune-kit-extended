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
const HEAD_WAIT_S: f64 = 0.5;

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

#[derive(Clone, Debug)]
struct Session {
    recorder: Recorder,
    begun: Instant,
    started: bool,
    /// One per plot scene.
    viewports: [Throttle; 4],
    hover: Throttle,
    hovered: Option<Value>,
}

impl Session {
    fn t(&self) -> f64 {
        self.begun.elapsed().as_secs_f64()
    }

    /// Writes the events whose wait is over; with `all`, every waiting one.
    fn release(&mut self, t: f64, all: bool) {
        let throttles = self.viewports.iter_mut().map(|x| ("viewport", x));
        for (name, throttle) in throttles.chain([("hover", &mut self.hover)]) {
            let data = if all {
                throttle.take(t)
            } else {
                throttle.due(t)
            };
            if let Some(data) = data {
                self.recorder.event(t, name, data);
            }
        }
    }

    fn event(&mut self, name: &str, data: Value) {
        let t = self.t();
        // The plot's last state belongs before the page or step changes.
        self.release(t, matches!(name, "page" | "step"));
        self.recorder.event(t, name, data);
    }
}

struct Writer {
    out: Box<dyn Write + Send>,
    head: bool,
    written: usize,
}

#[derive(Default)]
struct State {
    session: Option<Session>,
    info: Info,
    start_ms: Option<f64>,
    last_drawn: Option<Instant>,
    writer: Option<Writer>,
    message: Option<String>,
    waker: Option<rune::Waker>,
    /// Whether something arrived outside a frame that the view does not show yet.
    news: bool,
    /// Turns Rune's observation of GPU times on while a recording runs.
    gate: Option<rune::FrameGate>,
}

impl State {
    fn running(&mut self) -> Option<&mut Session> {
        self.session.as_mut().filter(|s| !s.recorder.ended())
    }

    fn observe_gpu(&self, on: bool) {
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

/// A handle to the recording; clones share it.
#[derive(Clone, Default)]
pub struct Log(Arc<Mutex<State>>);

impl Log {
    fn lock(&self) -> MutexGuard<'_, State> {
        // A panic is recorded too, so a poisoned lock is still used.
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Starts a new recording, which replaces the one kept.
    pub fn start(&self, standard_test: bool, host: Option<String>) {
        let mut state = self.lock();
        state.message = None;
        state.observe_gpu(true);
        state.session = Some(Session {
            recorder: Recorder::new(standard_test, host),
            #[allow(clippy::disallowed_methods)] // The clock of the recording.
            begun: Instant::now(),
            started: false,
            viewports: Default::default(),
            hover: Throttle::default(),
            hovered: None,
        });
    }

    /// Ends the running recording and writes its last lines.
    pub fn stop(&self, reason: Reason) {
        let mut state = self.lock();
        let (info, start_ms) = (state.info.clone(), state.start_ms);
        if let Some(session) = state.running() {
            if !std::mem::replace(&mut session.started, true) {
                session.recorder.start(start_values(&info, start_ms));
            }
            let t = session.t();
            session.release(t, true);
            session.recorder.end(t, reason);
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
                session.recorder.event(t, "viewport", data);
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
                session.recorder.event(t, "hover", data);
            }
        }
    }

    /// Takes what the view saw of the window; records a change of it.
    pub fn observe(&self, change: impl FnOnce(&mut Info)) {
        let mut state = self.lock();
        let before = state.info.clone();
        change(&mut state.info);
        let now = state.info.clone();
        if before == now {
            return;
        }
        let Some(session) = state.running() else {
            return;
        };
        let renderer = |i: &Info| (i.drawing, i.adapter.clone(), i.driver.clone());
        if before.drawing.is_some() && renderer(&before) != renderer(&now) {
            session.event(
                "drawing",
                json!({ "drawing": now.drawing, "adapter": now.adapter, "driver": now.driver }),
            );
        }
        let size = |i: &Info| (i.window, i.scale);
        if before.window.is_some() && before.scale.is_some() && size(&before) != size(&now) {
            let (width, height) = now.window.unzip();
            session.event(
                "window",
                json!({ "width": width, "height": height, "scale": now.scale }),
            );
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
            if start_ms.is_some() && !std::mem::replace(&mut session.started, true) {
                session.recorder.start(start_values(&info, start_ms));
            }
            frame.t = started
                .saturating_duration_since(session.begun)
                .as_secs_f64();
            session.recorder.frame(frame);
        }
    }

    /// Records the GPU time of a frame.
    pub fn gpu_time(&self, seq: u64, gpu_ms: f64) {
        if let Some(session) = self.lock().running() {
            let t = session.t();
            session.recorder.gpu_time(t, seq, gpu_ms);
        }
    }

    #[cfg_attr(target_arch = "wasm32", allow(dead_code))] // Native only.
    /// Records the once-a-second line of processor time and memory.
    pub fn sample(&self, cpu_s: Option<f64>, memory_mb: Option<f64>, peak_mb: Option<f64>) {
        if let Some(session) = self.lock().running() {
            let t = session.t();
            session.recorder.sample(t, cpu_s, memory_mb, peak_mb);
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
        if t >= LIMIT_S {
            session.recorder.end(LIMIT_S, Reason::Limit);
        }
    }

    #[cfg_attr(target_arch = "wasm32", allow(dead_code))] // Native only.
    /// Appends each new line of the recording to `out` from now on.
    pub fn write_to(&self, out: Box<dyn Write + Send>) {
        self.lock().writer = Some(Writer {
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
        let mut state = self.lock();
        let State {
            session,
            writer,
            info,
            start_ms,
            ..
        } = &mut *state;
        let (Some(session), Some(writer)) = (session.as_mut(), writer.as_mut()) else {
            return Ok(());
        };
        if !session.started {
            if start_ms.is_none() && session.t() < HEAD_WAIT_S {
                return Ok(());
            }
            session.started = true;
            session.recorder.start(start_values(info, *start_ms));
        }
        let (head, rest) = session.recorder.unwritten(writer.written);
        if !writer.head {
            writer.out.write_all(head.as_bytes())?;
            writer.head = true;
        }
        writer.out.write_all(rest.as_bytes())?;
        writer.written += rest.len();
        writer.out.flush()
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
        let Ok(mut state) = self.0.try_lock() else {
            return;
        };
        if let Some(session) = state.running() {
            session.event("panic", data);
        }
        drop(state);
        let _ = self.try_flush();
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

    /// The message to show.
    pub fn message(&self) -> Option<String> {
        self.lock().message.clone()
    }
}
