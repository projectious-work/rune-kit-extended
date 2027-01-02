//! The live chart of the page `charts` (`live-charts@v1`): two made-up series that grow while
//! the user lets them. Time comes from the frames that Rune draws; the gallery reads no clock
//! and starts no thread for it.

use rune::{El, col, row};
use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::chart::{AxisKind, AxisSpec, ChartSpec, Live, Mark, Series};
use rune_kit_extended::model::plot::Sample;
use rune_kit_extended::rune_kit::{Button, ControlSize, Kit, SegmentedControl};
use rune_kit_extended::view::charts::{ChartState, ChartView};

use super::{Gallery, export, layout, space};

const HEIGHT: f32 = 380.0;
/// The rates that the user chooses from, in samples of each series a second.
const RATES: [u32; 3] = [10, 60, 600];
const RATE_LABELS: [&str; 3] = ["10 a second", "60 a second", "600 a second"];
/// Ten seconds at the highest rate.
const HISTORY: usize = 6_000;
/// The seconds in view while the chart follows.
const SPAN: f64 = 10.0;
/// The most time that one frame makes up for: a window that was hidden does not catch up.
const LONGEST_STEP: f64 = 0.25;
/// How far behind the newest sample a late one belongs, in seconds.
const LATE_BY: f64 = 2.0;
const SERIES: [(&str, &str); 2] = [("pressure", "Pressure"), ("flow", "Flow")];

/// The chart and where its data stand.
#[derive(Debug)]
pub struct LiveDemo {
    chart: ChartState,
    /// Which of [`RATES`].
    rate: usize,
    running: bool,
    /// The clock of the last frame that made samples.
    clock: Option<f64>,
    /// The part of a sample that the time so far has earned.
    due: f64,
    /// The x of the newest sample, in seconds.
    end: f64,
}

/// The made-up value of a series at a time.
fn value(series: usize, x: f64) -> f64 {
    let (base, slow, fast) = [(60.0, 2.3, 0.21), (35.0, 3.7, 0.34)][series];
    base + 9.0 * (x / slow).sin() + 2.0 * (x / fast).sin()
}

fn sample(series: usize, x: f64) -> Sample {
    Sample {
        x,
        y: Some(value(series, x)),
    }
}

impl LiveDemo {
    /// Stopped, with the first ten seconds there.
    pub fn new() -> Result<LiveDemo, ModelError> {
        let spec = SERIES.iter().fold(
            ChartSpec::new(
                "Live measurements",
                AxisSpec::new("Seconds", AxisKind::Linear),
                AxisSpec::new("Made-up units", AxisKind::Linear),
            ),
            |spec, &(id, title)| {
                spec.series(Series::new(Id::new(id), title, Mark::Line, Vec::new()))
            },
        );
        let mut chart = ChartState::new("chart-live", spec)?;
        chart.go_live(Live::new().history(HISTORY).span(SPAN))?;
        let mut demo = LiveDemo {
            chart,
            rate: 1,
            running: false,
            clock: None,
            due: 0.0,
            end: 0.0,
        };
        demo.make(600);
        Ok(demo)
    }

    /// Appends `count` samples to each series at the chosen rate.
    fn make(&mut self, count: u32) {
        let step = 1.0 / f64::from(RATES[self.rate]);
        let from = self.end;
        let batch: Vec<(Id, Vec<Sample>)> = SERIES
            .iter()
            .enumerate()
            .map(|(number, &(id, _))| {
                let samples = (1..=count)
                    .map(|i| sample(number, from + f64::from(i) * step))
                    .collect();
                (Id::new(id), samples)
            })
            .collect();
        self.end = from + f64::from(count) * step;
        self.append(&batch);
    }

    fn append(&mut self, batch: &[(Id, Vec<Sample>)]) {
        let batch: Vec<(Id, &[Sample])> = batch
            .iter()
            .map(|(id, samples)| (id.clone(), samples.as_slice()))
            .collect();
        // The series are those of the chart and every value is finite.
        let _ = self.chart.append_batch(&batch);
    }

    /// Makes the samples that are due at the time of a frame. Whether there were any.
    pub fn frame(&mut self, clock: f64) -> bool {
        if !self.running {
            return false;
        }
        let passed = self.clock.map_or(0.0, |was| clock - was);
        self.clock = Some(clock);
        self.due += passed.clamp(0.0, LONGEST_STEP) * f64::from(RATES[self.rate]);
        let count = self.due.floor();
        self.due -= count;
        // At most a quarter of a second of the highest rate.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let count = count as u32;
        if count > 0 {
            self.make(count);
        }
        count > 0
    }

    /// Forgets the time of the last frame, so that no time passes while nobody looks.
    pub fn rest(&mut self) {
        self.clock = None;
    }

    pub fn running(&self) -> bool {
        self.running
    }

    fn toggle(&mut self) {
        self.running = !self.running;
        self.rest();
    }

    /// A sample with a high value for a time that has passed.
    fn send_late(&mut self) {
        let step = 1.0 / f64::from(RATES[self.rate]);
        // Between two samples, so that it replaces none.
        let x = self.end - LATE_BY + step / 2.0;
        let late = Sample {
            x,
            y: Some(value(0, x) + 15.0),
        };
        self.append(&[(Id::new(SERIES[0].0), vec![late])]);
    }

    /// A missing value in each series, where the lines break (`RKE-034`).
    fn break_line(&mut self) {
        let step = 1.0 / f64::from(RATES[self.rate]);
        // A tenth of a second, which can be seen.
        self.end += 0.1_f64.max(step);
        let gap = Sample {
            x: self.end,
            y: None,
        };
        let batch: Vec<(Id, Vec<Sample>)> = SERIES
            .iter()
            .map(|&(id, _)| (Id::new(id), vec![gap]))
            .collect();
        self.append(&batch);
        self.end += 0.4;
        self.make(1);
    }
}

/// The demo. The page asks only while it is there.
fn get(g: &Gallery) -> &LiveDemo {
    g.live.as_ref().unwrap_or_else(|| unreachable!())
}

fn get_mut(g: &mut Gallery) -> &mut LiveDemo {
    g.live.as_mut().unwrap_or_else(|| unreachable!())
}

fn button(label: &str, key: &str, k: &Kit, press: fn(&mut LiveDemo)) -> El {
    Button::new(label)
        .control_size(ControlSize::Small)
        .on_press(move |s: &mut Gallery| press(get_mut(s)))
        .build(k)
        .key(key.to_owned())
}

fn controls(demo: &LiveDemo, k: &Kit) -> El {
    let rate = SegmentedControl::new(&RATE_LABELS, Some(demo.rate));
    let rate = layout::slides(k, rate)
        .label("Samples of each series")
        .key("live/rate")
        .segment_key(0, "live/rate/10".to_owned())
        .segment_key(1, "live/rate/60".to_owned())
        .segment_key(2, "live/rate/600".to_owned())
        .on_pick(|s: &mut Gallery, i, _| get_mut(s).rate = i)
        .build(k);
    let start = if demo.running {
        "Stop data"
    } else {
        "Start data"
    };
    row()
        .flex_wrap()
        .gap(space::of(k).related)
        .items_center()
        .children([
            button(start, "live/start", k, LiveDemo::toggle),
            row().max_w_full().child(rate),
            button("Send late sample", "live/late", k, LiveDemo::send_late),
            button("Break the line", "live/gap", k, LiveDemo::break_line),
        ])
}

/// The controls and the chart.
pub fn view(state: &Gallery, k: &Kit) -> El {
    if state.live.is_none() {
        return col();
    }
    let chart = ChartView::new(
        |g: &Gallery| &get(g).chart,
        |g: &mut Gallery| &mut get_mut(g).chart,
    )
    .format_x(|x| format!("{} s", (x * 100.0).round() / 100.0))
    .format_value(|_, v| format!("{v:.1}"));
    let chart = chart.build(state, k);
    let chart = export::on(state, k, "live", |g| &get(g).chart, chart);
    col().gap(space::of(k).group).self_stretch().children([
        controls(get(state), k),
        col().h(HEIGHT).self_stretch().child(chart),
    ])
}
