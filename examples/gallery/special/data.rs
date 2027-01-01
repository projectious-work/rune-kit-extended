//! The made-up data of the pages of special charts.

use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::chart::{
    AxisKind, BoxGroup, Detail, Distribution, Dumbbell, Dumbbells, EventRow, Events, Field, Flow,
    Formula, Funnel, Gauge, Goal, GoalBand, Goals, Hexbin, Horizon, Marimekko, Polar, PolarMark,
    PolarSeries, Quality, Radar, RadarAxis, Record, Records, Shade, Smith, SmithPoint, SmithSeries,
    SpecialSeries, SpecialSpec, Stage, Tally, TallyGroup, TallyTone, Ternary, TernaryPoint,
    Variable, Xy, XyAxis, XyMark, XySeries, spectrogram,
};

type Made = Result<SpecialSpec, ModelError>;

/// The same row of random numbers on every start.
struct Dice(u64);

impl Dice {
    /// From 0 to 1.
    fn even(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963);
        (self.0 >> 33) as f64 / f64::from(1_u32 << 31)
    }

    /// Around a middle, as measurements scatter.
    fn around(&mut self, middle: f64, spread: f64) -> f64 {
        let sum: f64 = (0..12).map(|_| self.even()).sum();
        middle + (sum - 6.0) * spread
    }
}

fn round(value: f64, places: i32) -> f64 {
    let by = 10_f64.powi(places);
    (value * by).round() / by
}

fn bands(ends: [f64; 3], names: [&str; 3]) -> Vec<GoalBand> {
    let good = [Quality::Poor, Quality::Fair, Quality::Good];
    let all = names.into_iter().zip(ends).zip(good);
    all.map(|((name, to), quality)| GoalBand::new(name, to, quality))
        .collect()
}

/// How much of a hall is in use.
pub fn gauge() -> Made {
    let goal = Goal::new("hall", "Use of the hall", Some(72.0), [0.0, 100.0])
        .target(85.0)
        .bands(bands([50.0, 80.0, 100.0], ["Low", "Fair", "Good"]));
    Ok(SpecialSpec::new("Use of the hall", Gauge::new(goal)?).unit("%"))
}

/// Four figures of a plant against their targets.
pub fn goals() -> Made {
    let names = ["Low", "Fair", "Good"];
    let goal = |id: &str, title: &str, value, to: f64, target| {
        Goal::new(id, title, value, [0.0, to])
            .target(target)
            .bands(bands([to * 0.5, to * 0.75, to], names))
    };
    let goals = vec![
        goal("output", "Output", Some(268.0), 300.0, 250.0),
        goal("yield", "First pass", Some(181.0), 240.0, 210.0),
        goal("orders", "New orders", Some(97.0), 160.0, 120.0),
        goal("audit", "Audits", None, 40.0, 30.0),
    ];
    Ok(SpecialSpec::new("Figures of the week", Goals::new(goals)?))
}

/// The way from a visit to an order.
pub fn funnel() -> Made {
    let stage = |id: &str, title: &str, value| Stage::new(id, title, Some(value));
    let stages = vec![
        stage("visit", "Visits", 12_400.0),
        stage("product", "Product page", 7_850.0),
        stage("cart", "Cart", 2_310.0),
        stage("address", "Address", 1_640.0),
        stage("order", "Order", 1_190.0),
    ];
    Ok(SpecialSpec::new(
        "From a visit to an order",
        Funnel::new(stages)?,
    ))
}

/// Three tools compared on six properties.
pub fn radar() -> Made {
    let axes = [
        "Speed",
        "Reach",
        "Accuracy",
        "Payload",
        "Ease of use",
        "Price",
    ];
    let axes = axes.map(|a| RadarAxis::new(a).scale(0.0, 10.0)).to_vec();
    let tool = |id: &str, title: &str, values: [Option<f64>; 6]| {
        SpecialSeries::new(id, title, values.to_vec())
    };
    let series = vec![
        tool("a", "Arm A", [8.0, 6.5, 9.0, 4.0, 7.0, 3.5].map(Some)),
        tool("b", "Arm B", [5.5, 9.0, 6.0, 8.5, 5.0, 6.0].map(Some)),
        tool(
            "c",
            "Arm C",
            [Some(6.5), Some(4.0), None, Some(6.0), Some(9.0), Some(9.0)],
        ),
    ];
    Ok(SpecialSpec::new("Three arms compared", Radar::new(axes, series)?).unit("points"))
}

/// The time that four lines take for a piece.
pub fn cycle_times() -> Made {
    let mut dice = Dice(7);
    let mut group = |id: &str, title: &str, make: &mut dyn FnMut(&mut Dice, usize) -> f64| {
        let values = (0..140).map(|i| Some(round(make(&mut dice, i), 1)));
        BoxGroup {
            id: Id::new(id),
            title: title.into(),
            values: values.collect(),
        }
    };
    let groups = vec![
        group("a", "Line A", &mut |d, _| d.around(42.0, 2.2)),
        group("b", "Line B", &mut |d, i| {
            d.around(if i % 3 == 0 { 58.0 } else { 47.0 }, 1.6)
        }),
        group("c", "Line C", &mut |d, _| {
            38.0 + 14.0 * d.even().powi(3) + d.around(0.0, 0.6)
        }),
        group("d", "Line D", &mut |d, _| d.around(52.0, 4.0)),
    ];
    let spec = SpecialSpec::new("Time for a piece", Distribution::new(groups)?);
    Ok(spec.unit("s"))
}

/// Sales by region and kind of product.
pub fn sales() -> Made {
    let regions = ["North", "South", "East", "West"]
        .map(String::from)
        .to_vec();
    let part = |id: &str, title: &str, values: [f64; 4]| {
        SpecialSeries::new(id, title, values.map(Some).to_vec())
    };
    let parts = vec![
        part("pumps", "Pumps", [420.0, 180.0, 90.0, 210.0]),
        part("valves", "Valves", [260.0, 240.0, 130.0, 60.0]),
        part("service", "Service", [130.0, 150.0, 60.0, 90.0]),
    ];
    let spec = SpecialSpec::new("Sales by region", Marimekko::new(regions, parts)?);
    Ok(spec.unit("T€"))
}

/// The deviation of six machines from their temperature over two days.
pub fn temperatures() -> Made {
    let start = 1_767_225_600_000.0;
    let times: Vec<f64> = (0..192).map(|i| start + f64::from(i) * 900_000.0).collect();
    let names = ["Mill 1", "Mill 2", "Lathe", "Press", "Saw", "Washer"];
    let mut dice = Dice(21);
    let series = names.iter().enumerate().map(|(n, name)| {
        let (n, mut held) = (n as f64, 0.0);
        let values = (0..192).map(|i| {
            let i = f64::from(i);
            held = held * 0.86 + dice.around(0.0, 0.55);
            let day = 4.2 * (i / 96.0 * std::f64::consts::TAU + n * 1.1).sin();
            let gone = n == 3.0 && (70.0..86.0).contains(&i);
            (!gone).then(|| round(day * (0.6 + 0.12 * n) + held, 2))
        });
        SpecialSeries::new(name.to_lowercase(), *name, values.collect::<Vec<_>>())
    });
    let horizon = Horizon::new(times, AxisKind::Time, series.collect())?.bands(3)?;
    let spec = SpecialSpec::new("Deviation from the set temperature", horizon);
    Ok(spec.unit("K"))
}

/// Trials with three alloys: four variables of each.
pub fn trials(parallel: bool) -> Made {
    let mut dice = Dice(3);
    let groups = ["Steel", "Brass", "Titanium"];
    let records = (0..150).map(|i| {
        let group = i % 3;
        let at = group as f64;
        let speed = dice.around(90.0 + 45.0 * at, 9.0);
        let force = 520.0 - 1.7 * speed + dice.around(60.0 * at, 14.0);
        let wear = 0.08 + 0.0011 * speed + dice.around(0.03 * at, 0.018);
        let rough = dice.around(1.9 - 0.35 * at, 0.16);
        let values = vec![
            Some(round(speed, 0)),
            Some(round(force, 0)),
            (i != 40).then(|| round(wear, 3)),
            Some(round(rough, 2)),
        ];
        Record::new(format!("t{i}"), format!("Trial {}", i + 1), values).group(group)
    });
    let variables = vec![
        Variable::new("Speed").unit("m/min"),
        Variable::new("Force").unit("N"),
        Variable::new("Wear").unit("mm"),
        Variable::new("Roughness").unit("µm"),
    ];
    let groups = groups.map(String::from).to_vec();
    let records = Records::new(variables, groups, records.collect())?;
    let title = if parallel {
        "Trials along their axes"
    } else {
        "Trials, each against each"
    };
    Ok(SpecialSpec::new(title, records))
}

/// The heat in a plate with two sources.
pub fn plate() -> Made {
    let x: Vec<f64> = (0..41).map(|i| f64::from(i) * 5.0).collect();
    let y: Vec<f64> = (0..25).map(|i| f64::from(i) * 5.0).collect();
    let bump = |x: f64, y: f64, at: [f64; 2], wide: f64| {
        let far = ((x - at[0]).powi(2) + (y - at[1]).powi(2)) / (wide * wide);
        (-far).exp()
    };
    let heat = |x: f64, y: f64| {
        22.0 + 58.0 * bump(x, y, [60.0, 70.0], 42.0) + 40.0 * bump(x, y, [150.0, 40.0], 34.0)
    };
    let values = y
        .iter()
        .flat_map(|&y| x.iter().map(move |&x| Some(round(heat(x, y), 1))));
    let field = Field::new(x.clone(), y.clone(), values.collect::<Vec<_>>())?;
    let spec = SpecialSpec::new("Heat in a plate", field);
    Ok(spec.axes("Along, mm", "Across, mm").unit("°C"))
}

/// One tone of a sound: its frequency at the beginning and at the end, when it begins and ends, and how
/// strong it is.
#[derive(Clone, Copy, Debug)]
pub struct Tone {
    pub hertz: [f64; 2],
    pub seconds: [f64; 2],
    pub strength: f64,
}

/// A tone that rises, with a second one that comes and goes.
pub const TONES: [Tone; 2] = [
    Tone {
        hertz: [400.0, 2_800.0],
        seconds: [0.0, 2.0],
        strength: 1.0,
    },
    Tone {
        hertz: [3_000.0, 3_000.0],
        seconds: [0.8, 1.4],
        strength: 0.6,
    },
];

pub fn sound() -> Made {
    heard(&TONES)
}

/// Two seconds with these tones and a little noise.
pub fn heard(tones: &[Tone]) -> Made {
    let rate = 8_000.0;
    let mut dice = Dice(11);
    let samples = (0..16_000).map(|i| {
        let t = f64::from(i) / rate;
        let heard = tones.iter().filter_map(|tone| {
            let [from, to] = tone.seconds;
            let rise = (tone.hertz[1] - tone.hertz[0]) / (to - from);
            let since = t - from;
            let turns = tone.hertz[0] * since + rise * since * since / 2.0;
            let wave = (std::f64::consts::TAU * turns).sin();
            (from..to).contains(&t).then_some(tone.strength * wave)
        });
        heard.sum::<f64>() + dice.around(0.0, 0.02)
    });
    let samples: Vec<f64> = samples.collect();
    let spec = SpecialSpec::new("A rising tone", spectrogram(&samples, rate, 256)?);
    Ok(spec.axes("Seconds", "Hertz").unit("dB"))
}

/// Parts of one kind: how many, their mean length and weight, and how far they scatter.
#[derive(Clone, Copy, Debug)]
pub struct Kind {
    pub count: u32,
    pub length: f64,
    pub weight: f64,
    pub scatter: f64,
}

/// Small and large parts.
pub const KINDS: [Kind; 2] = [
    Kind {
        count: 4_500,
        length: 40.0,
        weight: 48.0,
        scatter: 5.0,
    },
    Kind {
        count: 1_500,
        length: 62.0,
        weight: 49.8,
        scatter: 5.0,
    },
];

pub fn pairs() -> Made {
    measured(&KINDS)
}

/// Many measured pairs of length and weight.
pub fn measured(kinds: &[Kind]) -> Made {
    let mut dice = Dice(5);
    let mut points = Vec::new();
    for kind in kinds {
        points.extend((0..kind.count).map(|_| {
            let off = dice.around(0.0, kind.scatter);
            let weight = kind.weight + 0.9 * off + dice.around(0.0, kind.scatter);
            [kind.length + off, weight]
        }));
    }
    let title = format!("Length and weight of {} parts", points.len());
    let spec = SpecialSpec::new(title, Hexbin::new(&points, 26)?);
    Ok(spec.axes("Length, mm", "Weight, g"))
}

/// Hours of wind by direction.
pub fn wind() -> Made {
    let hours = [310.0, 180.0, 120.0, 95.0, 90.0, 130.0, 240.0, 420.0];
    let hours = hours
        .into_iter()
        .chain([690.0, 910.0, 860.0, 620.0, 510.0, 430.0, 390.0, 350.0]);
    let points = hours.enumerate().map(|(i, h)| (i as f64 * 22.5, Some(h)));
    let wind = PolarSeries::new("wind", "Wind", PolarMark::Sectors, points.collect());
    Ok(SpecialSpec::new("Wind by direction", Polar::new(vec![wind])?).unit("h"))
}

/// The pattern of two antennas in decibels.
pub fn antennas() -> Made {
    let pattern = |narrow: f64, turned: f64| {
        let gain = move |angle: f64| {
            let off = (angle - turned).to_radians();
            let front = f64::midpoint(1.0, off.cos()).powf(narrow);
            let ripple = 0.02 * (1.0 + (off * 7.0).cos());
            (10.0 * (front + ripple).log10()).clamp(-30.0, 0.0)
        };
        let all = (0..=180).map(|i| f64::from(i) * 2.0);
        all.map(|a| (a, Some(round(gain(a), 1))))
            .collect::<Vec<_>>()
    };
    let series = vec![
        PolarSeries::new("dish", "Dish", PolarMark::Line, pattern(9.0, 0.0)),
        PolarSeries::new("panel", "Panel", PolarMark::Line, pattern(3.0, 20.0)),
    ];
    let polar = Polar::new(series)?.scale(-30.0, 0.0)?;
    Ok(SpecialSpec::new("Two antennas", polar).unit("dB"))
}

/// Soils by their parts of clay, silt and sand.
pub fn soils() -> Made {
    let mut dice = Dice(17);
    let sites = [
        ("Valley", [48.0, 38.0, 14.0]),
        ("Slope", [18.0, 32.0, 50.0]),
    ];
    let points = (0..44).map(|i| {
        let (name, parts) = sites[i % 2];
        let clay = round(dice.around(parts[0], 4.5).max(1.0), 1);
        let silt = round(dice.around(parts[1], 4.5).max(1.0), 1);
        let parts = [clay, silt, round(100.0 - clay - silt, 1)];
        TernaryPoint::new(format!("s{i}"), format!("{name} {}", i / 2 + 1), parts).group(i % 2)
    });
    let parts = ["Clay", "Silt", "Sand"].map(String::from);
    let groups = sites.map(|s| s.0.to_owned()).to_vec();
    let soils = Ternary::new(parts, groups, points.collect())?;
    Ok(SpecialSpec::new("Soils of two sites", soils).unit("%"))
}

/// The input of an antenna before and after matching, from 2.0 to 3.0 GHz.
pub fn matching() -> Made {
    let sweep = |r: f64, slope: f64, shift: f64| {
        let points = (0..41).map(|i| {
            let at = 2.0 + f64::from(i) * 0.025;
            let off = at - 2.5;
            let ohms = r + 60.0 * off * off;
            SmithPoint::new(
                Some(round(at, 3)),
                round(ohms, 1),
                round(slope * off + shift, 1),
            )
        });
        points.collect::<Vec<_>>()
    };
    let series = vec![
        SmithSeries::new("before", "Before", sweep(28.0, 190.0, 35.0)),
        SmithSeries::new("after", "Matched", sweep(49.0, 80.0, 0.0)),
    ];
    let smith = Smith::new(50.0, series)?;
    Ok(SpecialSpec::new("Input of an antenna", smith).unit("GHz"))
}

const HALF: &str = "Half are faster";
const NEARLY_ALL: &str = "95 of 100 are faster";

fn faster() -> [String; 2] {
    [HALF, NEARLY_ALL].map(String::from)
}

/// How long the slowest requests of a server take.
pub fn requests() -> Made {
    let row = |id: &str, title: &str, half: f64, nearly: f64| {
        Dumbbell::new(id, title, Some(half), Some(nearly))
    };
    let rows = vec![
        row("report", "Monthly report", 1_600.0, 1_800.0),
        row("search", "Search", 200.0, 1_800.0),
        row("import", "Import of a file", 1_000.0, 1_900.0),
        row("order", "Save an order", 400.0, 1_400.0),
        row("prices", "Price list", 400.0, 600.0),
        row("start", "Start page", 200.0, 300.0),
    ];
    let made = Dumbbells::new(rows, faster())?;
    Ok(SpecialSpec::new("Slowest requests", made).unit("ms"))
}

/// One row without a scale, as it stands beside an explanation. All of them share one scale.
pub fn reading(at: usize) -> Made {
    let (title, [half, nearly]) = [
        ("Quick, always", [200.0, 300.0]),
        ("Slow, always", [1_600.0, 1_800.0]),
        ("Mostly quick, now and then slow", [200.0, 1_800.0]),
        ("Never the same", [1_000.0, 1_900.0]),
    ][at.min(3)];
    let row = Dumbbell::new("example", "", Some(half), Some(nearly));
    let made = Dumbbells::new(vec![row], [String::new(), String::new()])?;
    let made = made.scale(0.0, 2_000.0)?.axis(false);
    Ok(SpecialSpec::new(title, made).unit("ms"))
}

/// When machines stopped during a day.
pub fn stops() -> Made {
    const HOUR: f64 = 3_600_000.0;
    // 2 March 2026.
    const DAY: f64 = 1_772_409_600_000.0;
    let mut dice = Dice(41);
    let mut row = |id: &str, title: &str, count: usize, from: f64, to: f64| {
        let at = (0..count)
            .map(|_| DAY + ((from + dice.even() * (to - from)) * 60.0).round() / 60.0 * HOUR);
        EventRow::new(id, title, at.collect())
    };
    let rows = vec![
        row("press", "Press", 24, 6.0, 22.0),
        row("oven", "Oven", 7, 6.0, 22.0),
        row("saw", "Saw", 46, 13.0, 17.0),
        row("paint", "Paint shop", 15, 6.0, 14.0),
        row("pack", "Packing", 31, 8.0, 22.0),
    ];
    let made = Events::new(rows, AxisKind::Time)?;
    Ok(SpecialSpec::new("Stops of the machines", made).axes("Time (UTC)", ""))
}

/// Waves with their axes through zero, and the area below one of them.
pub fn waves() -> Made {
    let series = vec![
        XySeries::function("sin", "sin x", f64::sin).filled(0.0, std::f64::consts::PI),
        XySeries::function("cos", "cos x", f64::cos),
        XySeries::function("fade", "sin x / x", |x| x.sin() / x),
    ];
    let x = XyAxis::default().ends(-7.0, 7.0).in_pi();
    let made = Xy::new(series)?.axes(x, XyAxis::default().ends(-1.4, 1.4))?;
    Ok(SpecialSpec::new("Three waves", made.through_zero()).axes("x", ""))
}

/// A formula that somebody wrote, or the first one if it cannot be read.
pub fn plotted(formula: Formula) -> Made {
    let made = Xy::new(vec![XySeries::formula("own", formula)])?;
    Ok(SpecialSpec::new("Your function", made.through_zero()).axes("x", "y"))
}

/// How strongly a spring pulls, as measured and as computed.
pub fn spring() -> Made {
    let mut dice = Dice(8);
    let point = |i: i32| {
        let x = f64::from(i) * 2.0;
        (x, Some(round(dice.around(0.42 * x + 1.5, 0.45), 2)))
    };
    let series = vec![
        XySeries::new(
            "measured",
            "Measured",
            (0..=25).map(point).collect::<Vec<_>>(),
        ),
        XySeries::function("law", "0.42 x + 1.5", |x| 0.42 * x + 1.5),
    ];
    let spec = SpecialSpec::new("Force of a spring", Xy::new(series)?);
    Ok(spec.axes("Travel in millimeters", "Force in newtons"))
}

/// A circle, and a curve that crosses itself, on equal axes.
pub fn courses() -> Made {
    let turn = [0.0, std::f64::consts::TAU];
    let series = vec![
        XySeries::course("circle", "Circle", turn, |t| [t.cos(), t.sin()]),
        XySeries::course("knot", "Lissajous figure", turn, |t| {
            [(3.0 * t).sin(), (2.0 * t).sin()]
        }),
    ];
    let made = Xy::new(series)?.equal()?;
    Ok(SpecialSpec::new("Curves by angle", made).axes("x", "y"))
}

/// The answer of a filter on logarithmic axes.
pub fn filter() -> Made {
    let gain = |f: f64, limit: f64| 1.0 / (1.0 + (f / limit).powi(4)).sqrt();
    let series = vec![
        XySeries::function("low", "Limit 100 Hz", move |f| gain(f, 100.0)),
        XySeries::function("high", "Limit 1 kHz", move |f| gain(f, 1_000.0)),
    ];
    let axis = XyAxis::default().log();
    let made = Xy::new(series)?.axes(axis.ends(10.0, 10_000.0), axis.ends(0.001, 2.0))?;
    Ok(SpecialSpec::new("Two low-pass filters", made).axes("Frequency in hertz", "Gain"))
}

/// How much of all orders was sent within so many days.
pub fn sent() -> Made {
    let [north, south] = sent_after();
    shares_sent([&north, &south])
}

/// After how many days each order was sent, in the north and in the south.
pub fn sent_after() -> [Vec<Option<f64>>; 2] {
    let mut dice = Dice(12);
    [(3.0, 0.8), (5.0, 1.6)].map(|(middle, spread)| {
        let at = |_| Some(round(dice.around(middle, spread).abs(), 1));
        (0..60).map(at).collect()
    })
}

/// How much of all orders was sent within each of these numbers of days.
pub fn shares_sent([north, south]: [&[Option<f64>]; 2]) -> Made {
    let series = vec![
        XySeries::cumulative("north", "North", north),
        XySeries::cumulative("south", "South", south),
    ];
    let spec = SpecialSpec::new("Share of orders sent", Xy::new(series)?);
    Ok(spec.axes("Days since the order", "Share"))
}

/// The answer of a system to a short push, one value after the other.
pub fn push() -> Made {
    let at = |i: i32| {
        let t = f64::from(i);
        (t, Some(round((-t / 9.0).exp() * (t * 0.6).cos(), 3)))
    };
    let series = XySeries::new("answer", "Answer", (0..=40).map(at).collect::<Vec<_>>());
    let made = Xy::new(vec![series.mark(XyMark::Stems)])?;
    Ok(SpecialSpec::new("Answer to a push", made).axes("Step", "Value"))
}

/// Water around two turning places.
pub fn current() -> Made {
    let around = |x: f64, y: f64, at: [f64; 2], turn: f64| {
        let (dx, dy) = (x - at[0], y - at[1]);
        let by = turn * (-(dx * dx + dy * dy) / 3.0).exp();
        [-dy * by, dx * by]
    };
    let made = Flow::of([0.0, 10.0], [0.0, 6.0], [17, 11], |x, y| {
        let a = around(x, y, [3.0, 3.0], 1.2);
        let b = around(x, y, [7.0, 3.0], -1.2);
        [a[0] + b[0] + 0.25, a[1] + b[1]]
    })?;
    let spec = SpecialSpec::new("Current in a basin", made).unit("m/s");
    Ok(spec.axes("Meters along", "Meters across"))
}

/// What the guests of a canteen answered, one segment for each of them.
pub fn canteen() -> Made {
    let group = |id: &str, title: &str, count, tone| TallyGroup::new(id, title, count).tone(tone);
    let groups = vec![
        group("best", "Very good", 7, TallyTone::Best),
        group("good", "Good", 18, TallyTone::Good),
        group("fair", "Fair", 10, TallyTone::Neutral),
        group("bad", "Poor", 6, TallyTone::Bad),
        group("worst", "Very poor", 2, TallyTone::Worst),
        group("open", "No answer", 17, TallyTone::Open),
    ];
    let made = Tally::new(groups)?.of("guests asked");
    Ok(SpecialSpec::new("How was the new menu?", made))
}

/// The current of a motor after it is switched on: a short ringing at the start of a slow rise.
pub fn motor() -> Made {
    let slow = |t: f64| 8.0 * (1.0 - (-t / 45.0).exp());
    let ring = move |t: f64| slow(t) + 1.6 * (-t / 3.0).exp() * (2.6 * t).sin();
    let series = vec![
        XySeries::function("measured", "With ringing", ring).within(0.0, 200.0),
        XySeries::function("ideal", "Without", slow).within(0.0, 200.0),
    ];
    let y = XyAxis::default().ends(-0.6, 9.0);
    let made = Xy::new(series)?.axes(XyAxis::default().ends(0.0, 200.0), y)?;
    let detail = Detail::new([0.0, 14.0], [-0.6, 3.0])?.title("The first 14 ms");
    let spec = SpecialSpec::new("Switching on a motor", made).detail(detail)?;
    Ok(spec.axes("Milliseconds", "Current in amperes"))
}

/// A lap on a course, whose color is the speed: slow in the bends and fast between them.
pub fn lap() -> Made {
    let place = |i: i32| {
        let t = f64::from(i) / 180.0 * std::f64::consts::TAU;
        let far = 1.0 + 0.28 * (3.0 * t + 0.6).cos();
        [620.0 * far * t.cos(), 380.0 * far * t.sin()]
    };
    let ways: Vec<[f64; 2]> = (-1..=181).map(place).collect();
    let bend = |w: &[[f64; 2]]| {
        let way = |a: [f64; 2], b: [f64; 2]| (b[1] - a[1]).atan2(b[0] - a[0]);
        let turn = way(w[1], w[2]) - way(w[0], w[1]);
        let turn = turn.sin().atan2(turn.cos()).abs();
        turn / (w[2][0] - w[1][0]).hypot(w[2][1] - w[1][1])
    };
    let speeds = ways.windows(3).map(|w| 210.0 / (1.0 + 260.0 * bend(w)));
    let speeds: Vec<Option<f64>> = speeds.map(|v| Some(round(v, 0))).collect();
    let points: Vec<(f64, Option<f64>)> = ways[1..ways.len() - 1]
        .iter()
        .map(|p| (round(p[0], 1), Some(round(p[1], 1))))
        .collect();
    let lap = XySeries::new("lap", "Lap", points)
        .mark(XyMark::Line)
        .shaded(Shade::values("Speed", "km/h", speeds));
    let spec = SpecialSpec::new("Speed along a lap", Xy::new(vec![lap])?.equal()?);
    Ok(spec.axes("Meters east", "Meters north"))
}
