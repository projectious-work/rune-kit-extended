//! The recording (`GAL-033`, `GAL-034`, `GAL-037`, `GAL-041`): lines of JSON and their summary.
//! Pure: it reads no clock and no platform, so tests give it frames and events.

mod summary;

use serde_json::{Map, Value, json};
use summary::Summary;

/// `recording.limits`: 15 minutes.
const LIMIT_SECONDS: f64 = 900.0;
/// `recording.limits`: 30 MB of 1,000,000 bytes.
const LIMIT_BYTES: usize = 30_000_000;

/// The fields of the start line that the host fills, in the order of `recording.line`.
const HOST_FIELDS: [&str; 13] = [
    "started_at",
    "crate_version",
    "rune_rev",
    "profile",
    "platform",
    "system",
    "processors",
    "drawing",
    "adapter",
    "driver",
    "window",
    "scale",
    "start_ms",
];

/// One frame report. `t` is seconds since the recording began.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    /// When the frame began.
    pub t: f64,
    /// Rune's frame number.
    pub seq: u64,
    /// What the frame came to.
    pub outcome: Outcome,
    /// Time since the start of the drawn frame before.
    pub gap_ms: Option<f64>,
    /// Time to build and lay out the view.
    pub update_ms: Option<f64>,
    /// Time to encode the frame.
    pub encode_ms: Option<f64>,
    /// Time from the input that caused the frame to the frame.
    pub input_ms: Option<f64>,
    /// The refresh rate of the display.
    pub refresh_hz: Option<f64>,
    /// Why the frame was not drawn.
    pub skipped: Option<String>,
    /// Draw calls of the frame.
    pub draw_calls: Option<u64>,
    /// Render passes of the frame.
    pub passes: Option<u64>,
}

/// What a frame came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Drawn and presented.
    Drawn,
    /// Nothing differed from what was on screen.
    Unchanged,
    /// Not drawn, for example because the window was covered.
    Skipped,
}

impl Outcome {
    fn name(self) -> &'static str {
        match self {
            Outcome::Drawn => "drawn",
            Outcome::Unchanged => "unchanged",
            Outcome::Skipped => "skipped",
        }
    }
}

/// Why a recording ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// The user turned recording off.
    Stopped,
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))] // Native only.
    /// The gallery was closed.
    Closed,
    /// The standard test reached its last step.
    TestComplete,
    /// A limit of `recording.limits` was reached.
    Limit,
}

impl Reason {
    fn name(self) -> &'static str {
        match self {
            Reason::Stopped => "stopped",
            Reason::Closed => "closed",
            Reason::TestComplete => "test-complete",
            Reason::Limit => "limit",
        }
    }
}

/// Replaces every word that contains `/` or `\` by `<path>` (`recording.redaction`), and keeps
/// the space between words as it is.
pub fn redact(text: &str) -> String {
    text.split_inclusive(char::is_whitespace)
        .map(|piece| {
            let word = piece.trim_end_matches(char::is_whitespace);
            if word.contains(['/', '\\']) {
                format!("<path>{}", &piece[word.len()..])
            } else {
                piece.to_owned()
            }
        })
        .collect()
}

/// A number with a fixed count of decimals, or `null` where there is none.
fn number(value: Option<f64>, decimals: usize) -> String {
    match value {
        Some(v) if v.is_finite() => format!("{v:.decimals$}"),
        _ => "null".to_owned(),
    }
}

fn ms(value: Option<f64>) -> String {
    number(value, 3)
}

fn count(value: Option<u64>) -> String {
    value.map_or_else(|| "null".to_owned(), |v| v.to_string())
}

/// One line: `type` and `t` first, so that a person can scan the file.
fn line(kind: &str, t: f64, fields: &[(&str, String)]) -> String {
    let mut out = format!("{{\"type\":\"{kind}\",\"t\":{}", number(Some(t), 4));
    for (key, value) in fields {
        out.push_str(&format!(",\"{key}\":{value}"));
    }
    out.push_str("}\n");
    out
}

/// Keeps the lines of one recording and the figures of its summary.
#[derive(Clone, Debug)]
pub struct Recorder {
    standard_test: bool,
    host: Option<String>,
    values: Map<String, Value>,
    head: String,
    body: String,
    summary: Summary,
    ended: bool,
}

impl Recorder {
    /// An empty recording. `host` is the text of `--host`, written as given.
    pub fn new(standard_test: bool, host: Option<String>) -> Recorder {
        let mut recorder = Recorder {
            standard_test,
            host,
            values: Map::new(),
            head: String::new(),
            body: String::new(),
            summary: Summary::default(),
            ended: false,
        };
        recorder.write_head();
        recorder
    }

    /// Fills the fields of the start line. The first call counts.
    pub fn start(&mut self, values: Map<String, Value>) {
        if self.values.is_empty() {
            self.values = values;
            self.write_head();
        }
    }

    fn write_head(&mut self) {
        let mut fields = vec![
            ("format", "1".to_owned()),
            ("standard_test", self.standard_test.to_string()),
            ("host", json!(self.host).to_string()),
        ];
        for key in HOST_FIELDS {
            let value = self.values.get(key).unwrap_or(&Value::Null);
            fields.push((key, value.to_string()));
        }
        self.head = line("start", 0.0, &fields);
    }

    /// Adds the line of one frame and counts it in the summary.
    pub fn frame(&mut self, frame: Frame) {
        let skipped = json!(frame.skipped).to_string();
        let fields = [
            ("seq", frame.seq.to_string()),
            ("outcome", format!("\"{}\"", frame.outcome.name())),
            ("skipped", skipped),
            ("gap_ms", ms(frame.gap_ms)),
            ("update_ms", ms(frame.update_ms)),
            ("encode_ms", ms(frame.encode_ms)),
            ("input_ms", ms(frame.input_ms)),
            ("refresh_hz", number(frame.refresh_hz, 3)),
            ("draw_calls", count(frame.draw_calls)),
            ("passes", count(frame.passes)),
        ];
        if self.push(frame.t, &line("frame", frame.t, &fields)) {
            self.summary.frame(&frame);
        }
    }

    #[cfg_attr(target_arch = "wasm32", allow(dead_code))] // Native only.
    /// Adds the once-a-second line of processor time and memory.
    pub fn sample(
        &mut self,
        t: f64,
        cpu_s: Option<f64>,
        memory_mb: Option<f64>,
        memory_peak_mb: Option<f64>,
    ) {
        let fields = [
            ("cpu_s", number(cpu_s, 3)),
            ("memory_mb", number(memory_mb, 3)),
            ("memory_peak_mb", number(memory_peak_mb, 3)),
        ];
        if self.push(t, &line("sample", t, &fields)) {
            let memory = memory_peak_mb.into_iter().chain(memory_mb);
            self.summary.sample(t, cpu_s, memory.reduce(f64::max));
        }
    }

    /// Adds the GPU time of an earlier frame.
    pub fn gpu_time(&mut self, t: f64, seq: u64, gpu_ms: f64) {
        let fields = [("seq", seq.to_string()), ("gpu_ms", ms(Some(gpu_ms)))];
        self.push(t, &line("gpu-time", t, &fields));
    }

    /// Adds an event of `recording.event`.
    pub fn event(&mut self, t: f64, name: &str, data: Value) {
        let fields = [
            ("name", json!(name).to_string()),
            ("data", data.to_string()),
        ];
        if self.push(t, &line("event", t, &fields)) {
            self.summary.event(t, name, &data);
        }
    }

    /// Ends the recording with its summary. Later calls do nothing.
    pub fn end(&mut self, t: f64, reason: Reason) {
        if self.ended {
            return;
        }
        self.ended = true;
        let fields = [
            ("reason", format!("\"{}\"", reason.name())),
            ("summary", self.summary.to_json(t).to_string()),
        ];
        self.body.push_str(&line("end", t, &fields));
    }

    #[allow(dead_code)] // Used by the tests and in a browser.
    /// Everything recorded so far.
    pub fn text(&self) -> String {
        [self.head.as_str(), self.body.as_str()].concat()
    }

    /// Whether the recording has ended.
    pub fn ended(&self) -> bool {
        self.ended
    }

    /// The bytes recorded so far.
    pub(super) fn size(&self) -> usize {
        self.head.len() + self.body.len()
    }

    /// The start line, and the lines after the first `written` bytes of the rest: what a writer
    /// that appends still has to write.
    pub(super) fn unwritten(&self, written: usize) -> (&str, &str) {
        (&self.head, self.body.get(written..).unwrap_or_default())
    }

    /// Appends a line unless the recording has ended or the line would pass a limit; then the
    /// recording ends instead (`GAL-037`).
    fn push(&mut self, t: f64, line: &str) -> bool {
        if self.ended {
            return false;
        }
        let too_long = t > LIMIT_SECONDS;
        let too_large = self.head.len() + self.body.len() + line.len() > LIMIT_BYTES;
        if too_long || too_large {
            self.end(t.min(LIMIT_SECONDS), Reason::Limit);
            return false;
        }
        self.body.push_str(line);
        true
    }
}
