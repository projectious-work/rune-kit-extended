//! The page `canvas`: a drawing of how an order is handled, to go on with.

mod others;
mod players;

pub(super) use players::people;

use std::time::Duration;

use rune::{El, Pixels, SvgRasterOptions, Tx, col, svg_rgba_with_options};
use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::model::canvas::{
    Attachment, Canvas, CanvasColor, CanvasImage, Course, Element, Form, Hand, Hatch, Head, Hue,
    Look, Object, RemarkAct, RemarkNote, RemarkSpot, Remarks, Slot, TextAlign, Words,
};
use rune_kit_extended::model::chart::{AxisKind, AxisSpec, ChartSpec, Mark, Series};
use rune_kit_extended::model::plot::Sample;
use rune_kit_extended::model::time::Instant;
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::canvas::{CanvasEvent, CanvasState, CanvasView};
use rune_kit_extended::view::charts::{ChartState, ChartView};

use super::{Gallery, export, layout};

/// The picture that this example puts in. An application lets the user choose a file.
const HOUSE: &[u8] = include_bytes!("assets/house-garden.svg");
/// The longer side of the picture in pixels.
const SIDE: u32 = 1_200;

/// The state of the page.
pub struct Sketch {
    state: CanvasState,
    others: others::Others,
    /// Missing only when the chart above were wrong.
    chart: Option<ChartState>,
    players: players::Players,
}

/// Orders of eight weeks, which the drawing shows as a chart.
fn weekly() -> ChartSpec {
    let orders = [42.0, 48.0, 45.0, 51.0, 58.0, 55.0, 63.0, 70.0];
    let samples: Vec<Sample> = (1..)
        .zip(orders)
        .map(|(week, orders)| Sample {
            x: f64::from(week),
            y: Some(orders),
        })
        .collect();
    let series = Series::new(Id::new("orders"), "Orders", Mark::Bars, samples);
    ChartSpec::new(
        "Orders per week",
        AxisSpec::new("Week", AxisKind::Linear),
        AxisSpec::new("Orders", AxisKind::Linear),
    )
    .series(series)
}

fn house() -> Option<(CanvasImage, Pixels, (u32, u32))> {
    let (w, h, rgba) = svg_rgba_with_options(HOUSE, &SvgRasterOptions::new(SIDE)).ok()?;
    let image = CanvasImage {
        mime: "image/svg+xml".into(),
        bytes: HOUSE.into(),
    };
    Some((image, Pixels::from_rgba(w, h, rgba), (w, h)))
}

fn shape(id: &str, form: Form, area: [f32; 4], words: &str, color: Hue) -> Element {
    let mut element = Element::new(Id::new(id), form, area);
    element.look = Look {
        ink: CanvasColor::Named(color),
        fill: Some(CanvasColor::Named(color)),
        hatch: Hatch::Solid,
        ..Look::default()
    };
    element.label = Some(Words::new(words));
    element
}

fn written(id: &str, at: [f32; 2], size: f32, words: &str) -> Element {
    let words = Words {
        size,
        align: TextAlign::Left,
        ..Words::new(words)
    };
    let lines = words.text.lines().count() as f32;
    let wide = words.text.lines().map(|l| l.chars().count()).max();
    let area = [
        at[0],
        at[1],
        wide.unwrap_or_default() as f32 * size * 0.6,
        lines * size * 1.25,
    ];
    Element::new(Id::new(id), Form::Text(words), area)
}

fn arrow(id: &str, points: &[[f32; 2]], ends: [&str; 2], words: Option<&str>) -> Element {
    let mut element = Element::line(Id::new(id), points, [Head::None, Head::Arrow]);
    if let Form::Line(line) = &mut element.form {
        line.course = Course::Curved;
        line.ends = ends.map(|to| {
            Some(Attachment {
                to: Id::new(to),
                at: [0.5, 0.5],
                gap: 6.0,
            })
        });
    }
    element.label = words.map(|words| Words {
        size: 16.0,
        ..Words::new(words)
    });
    element
}

/// The steps of the order and the ways between them.
fn steps() -> [Element; 10] {
    [
        shape(
            "order",
            Form::Ellipse,
            [0.0, 40.0, 180.0, 100.0],
            "Order arrives",
            Hue::Green,
        ),
        shape(
            "check",
            Form::Diamond,
            [290.0, 10.0, 200.0, 160.0],
            "In stock?",
            Hue::Yellow,
        ),
        shape(
            "pack",
            Form::Rectangle,
            [610.0, 45.0, 190.0, 90.0],
            "Pack the parcel",
            Hue::Blue,
        ),
        shape(
            "buy",
            Form::Rectangle,
            [295.0, 290.0, 190.0, 90.0],
            "Order from the supplier",
            Hue::Red,
        ),
        shape(
            "send",
            Form::Rectangle,
            [610.0, 290.0, 190.0, 90.0],
            "Send it",
            Hue::Violet,
        ),
        arrow(
            "a1",
            &[[186.0, 90.0], [284.0, 90.0]],
            ["order", "check"],
            None,
        ),
        arrow(
            "a2",
            &[[496.0, 90.0], [604.0, 90.0]],
            ["check", "pack"],
            Some("yes"),
        ),
        arrow(
            "a3",
            &[[390.0, 176.0], [390.0, 284.0]],
            ["check", "buy"],
            Some("no"),
        ),
        arrow(
            "a4",
            &[[705.0, 141.0], [705.0, 284.0]],
            ["pack", "send"],
            None,
        ),
        arrow(
            "a5",
            &[[491.0, 320.0], [560.0, 240.0], [640.0, 141.0]],
            ["buy", "pack"],
            None,
        ),
    ]
}

fn drawing() -> Result<Canvas, ModelError> {
    let mut canvas = Canvas::new();
    let frame = Element::new(
        Id::new("frame"),
        Form::Frame("From order to parcel".into()),
        [-40.0, -110.0, 900.0, 560.0],
    );
    let mut line = Element::line(
        Id::new("underline"),
        &[[0.0, -36.0], [90.0, -30.0], [230.0, -38.0], [330.0, -33.0]],
        [Head::None; 2],
    );
    line.look.ink = CanvasColor::Named(Hue::Red);
    line.look.width = 4.0;
    line.look.hand = Hand::Quick;
    if let Form::Line(line) = &mut line.form {
        line.course = Course::Curved;
    }
    let mut plain = written(
        "remark",
        [20.0, 380.0],
        16.0,
        "Ask the warehouse:\nwho packs on Saturday?",
    );
    plain.look.ink = CanvasColor::Named(Hue::Gray);
    let beside = Element::new(
        Id::new("beside"),
        Form::Frame("How it goes".into()),
        [890.0, -110.0, 480.0, 560.0],
    );
    canvas.add_all([
        frame,
        beside,
        written("title", [0.0, -82.0], 32.0, "How an order leaves us"),
        line,
        plain,
        Element::new(
            Id::new("chart"),
            Form::Object(Box::new(Object::Slot(Slot {
                kind: "chart".into(),
                data: "orders".into(),
                name: "Orders per week".into(),
            }))),
            [910.0, -90.0, 440.0, 250.0],
        ),
    ])?;
    canvas.add_all(steps())?;
    let better = Element::new(
        Id::new("better"),
        Form::Frame("What could go better".into()),
        [-40.0, 560.0, 1240.0, 240.0],
    );
    canvas.add(better)?;
    canvas.add_all(others::ideas().map(|mut idea| {
        idea.frame = Some(Id::new("better"));
        idea
    }))?;
    // What a frame holds moves with it, and is read after it.
    let held = ["title", "underline", "remark"].map(Id::new);
    let held: Vec<Id> = held
        .into_iter()
        .chain(steps().map(|step| step.id))
        .collect();
    canvas.change(&held, |element| element.frame = Some(Id::new("frame")));
    if let Some((image, _, (w, h))) = house() {
        let picture = Id::new("house");
        canvas.add_image(picture.clone(), image)?;
        let area = [910.0, 180.0, 375.0, 375.0 * h as f32 / w as f32];
        canvas.add(Element::new(Id::new("photo"), Form::Image(picture), area))?;
    }
    canvas.change(&["chart", "photo"].map(Id::new), |element| {
        element.frame = Some(Id::new("beside"));
    });
    Ok(canvas)
}

/// The user and three others, whom this example plays.
const TEAM: [(&str, &str); 4] = [
    ("you", "Alex Roth"),
    ("ada", "Ada Lind"),
    ("ben", "Ben Okafor"),
    ("mara", "Mara Voss"),
];
/// What they said: who, about which element, where in its box, and the words.
const SAID: [(&str, &str, [f32; 2], &str); 2] = [
    (
        "ada",
        "pack",
        [1.0, 0.0],
        "Do we still have the small boxes?",
    ),
    (
        "ben",
        "buy",
        [1.0, 1.0],
        "The supplier needs three days now.",
    ),
];
/// When the page is looked at, as an application would say it.
const NOW: &str = "2026-07-02T12:05:00Z";

fn note(id: Id, by: &str, text: &str) -> RemarkNote {
    let name = TEAM.iter().find(|(id, _)| *id == by);
    RemarkNote {
        id,
        name: name.map(|(_, name)| (*name).to_owned()).unwrap_or_default(),
        when: Instant::parse(NOW),
        text: text.into(),
    }
}

/// Lets the others say something about the drawing.
fn talk(canvas: &Canvas) -> Remarks {
    let mut remarks = Remarks::new();
    for (by, on, [across, down], text) in SAID {
        let Some(element) = canvas.get(&Id::new(on)) else {
            continue;
        };
        let [x, y, w, h] = element.area;
        let spot = RemarkSpot::on(element, [x + across * w, y + down * h]);
        let id = remarks.free_id(&Id::new(by), None);
        let act = RemarkAct::Begin(id.clone(), spot, note(id, by, text));
        // Two short comments are within the limits.
        let _ = remarks.apply(&remarks.change(act), &Id::new(by));
    }
    remarks
}

impl Sketch {
    /// The page as it is first shown.
    pub fn new() -> Sketch {
        let mut state = CanvasState::new(drawing().unwrap_or_default());
        if let Some((_, pixels, _)) = house() {
            state.set_pixels(Id::new("house"), pixels);
        }
        state.set_people(players::people());
        let remarks = talk(state.canvas());
        state.set_remarks(remarks);
        Sketch {
            others: others::Others::join(&mut state),
            state,
            chart: ChartState::new("canvas-chart", weekly()).ok(),
            players: players::Players::new(),
        }
    }

    /// Goes on with the time while the page is shown. Gives whether something else is to be seen, and
    /// when to call again.
    pub fn frame(&mut self, clock: f64) -> (bool, Option<Duration>) {
        self.others.frame(&mut self.state, clock)
    }

    #[allow(dead_code)] // Used by the tests.
    pub(super) fn state_mut(&mut self) -> &mut CanvasState {
        &mut self.state
    }

    fn event(&mut self, event: CanvasEvent) {
        // An application sends it to the others; here one of them answers at once.
        if let CanvasEvent::Remarked(change) = &event
            && let RemarkAct::Begin(thread, ..) = &change.act
        {
            let by = Id::new("ada");
            let remarks = self.state.remarks();
            let answer = note(
                remarks.free_id(&by, None),
                "ada",
                "Good point, I look into it.",
            );
            let answer = remarks.change(RemarkAct::Answer(thread.clone(), answer));
            let _ = self.state.apply_remark(&answer, &by);
        }
        // An application also saves after a change, and decides whether it follows a link.
        match event {
            CanvasEvent::PictureWanted(at) => {
                if let Some((image, pixels, size)) = house() {
                    let _ = self.state.put_image(image, pixels, size, Some(at));
                }
            }
            CanvasEvent::Session(change) => self.others.hear(&change),
            CanvasEvent::Poker(change) => self.players.take(change, &mut self.state),
            _ => {}
        }
    }
}

/// The chart, which asks only while it is there.
fn own(g: &Gallery) -> &ChartState {
    let chart = g.sketch.chart.as_ref();
    chart.unwrap_or_else(|| unreachable!())
}

fn own_mut(g: &mut Gallery) -> &mut ChartState {
    let chart = g.sketch.chart.as_mut();
    chart.unwrap_or_else(|| unreachable!())
}

/// A view of the application on the canvas.
fn slot(state: &Gallery, slot: &Slot, size: [f32; 2], k: &Kit) -> El {
    let chart = match slot.kind.as_str() {
        "chart" => state.sketch.chart.as_ref(),
        _ => None,
    };
    let view = chart.map(|_| {
        ChartView::new(own, own_mut)
            .toolbar(false)
            .legend(false)
            .build(state, k)
    });
    let all = col().size(size[0], size[1]).fill(k.c.bg_base);
    all.child(layout::panel(
        k,
        col().grow(1.0).min_h(0.0).self_stretch().children(view),
    ))
}

/// The page.
pub fn page(state: &Gallery, k: &Kit) -> El {
    let view = CanvasView::new(
        "canvas",
        "How an order leaves us",
        |s: &Gallery| &s.sketch.state,
        |s: &mut Gallery| &mut s.sketch.state,
    )
    .on_event(|s: &mut Gallery, event, _: &mut Tx| s.sketch.event(event))
    .slots(slot);
    let view = view.build_in(state, k, &mut state.standard.layers.borrow_mut());
    let view = export::on(state, k, "canvas", |g| &g.sketch.state, view);
    layout::work(k, None, layout::panel(k, view), None)
}
