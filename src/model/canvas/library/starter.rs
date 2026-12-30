//! The drawings that come with this crate. All of them are drawn here, from simple shapes.

use std::f32::consts::TAU;

use crate::model::base::Id;
use crate::model::canvas::element::{CanvasColor, Connector, Course, Element, Form, Hatch, Hue};

/// A drawing of [`Library::starter`](super::Library::starter).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Starter {
    /// A sticky note with a folded corner.
    Note,
    /// A sheet of paper with lines.
    Document,
    /// A folder for files.
    Folder,
    /// A list with check marks.
    Checklist,
    /// An envelope.
    Envelope,
    /// The head and shoulders of a person.
    Person,
    /// Three people.
    Team,
    /// A drum, as databases are drawn.
    Database,
    /// Three servers on top of each other.
    Server,
    /// A cloud.
    Cloud,
    /// The window of a browser.
    Browser,
    /// A phone.
    Phone,
    /// A laptop.
    Laptop,
    /// A padlock.
    Lock,
    /// A light bulb.
    Idea,
    /// A clock.
    Clock,
    /// A triangle with an exclamation mark.
    Warning,
    /// A flag on its pole.
    Flag,
}

impl Starter {
    /// All of them, in the order in which they are shown.
    pub const ALL: [Starter; 18] = [
        Starter::Note,
        Starter::Document,
        Starter::Folder,
        Starter::Checklist,
        Starter::Envelope,
        Starter::Person,
        Starter::Team,
        Starter::Database,
        Starter::Server,
        Starter::Cloud,
        Starter::Browser,
        Starter::Phone,
        Starter::Laptop,
        Starter::Lock,
        Starter::Idea,
        Starter::Clock,
        Starter::Warning,
        Starter::Flag,
    ];

    /// Its English name.
    pub fn name(self) -> &'static str {
        match self {
            Starter::Note => "Sticky note",
            Starter::Document => "Document",
            Starter::Folder => "Folder",
            Starter::Checklist => "Checklist",
            Starter::Envelope => "Message",
            Starter::Person => "Person",
            Starter::Team => "Team",
            Starter::Database => "Database",
            Starter::Server => "Server",
            Starter::Cloud => "Cloud",
            Starter::Browser => "Browser window",
            Starter::Phone => "Phone",
            Starter::Laptop => "Laptop",
            Starter::Lock => "Padlock",
            Starter::Idea => "Idea",
            Starter::Clock => "Clock",
            Starter::Warning => "Warning",
            Starter::Flag => "Flag",
        }
    }

    /// Its elements, which belong to one group.
    pub(super) fn elements(self) -> Vec<Element> {
        let mut pen = Pen::default();
        match self {
            Starter::Note => note(&mut pen),
            Starter::Document => document(&mut pen),
            Starter::Folder => folder(&mut pen),
            Starter::Checklist => checklist(&mut pen),
            Starter::Envelope => envelope(&mut pen),
            Starter::Person => person(&mut pen, [0.0, 0.0], 1.0, Hue::Blue),
            Starter::Team => {
                person(&mut pen, [0.0, 14.0], 0.8, Hue::Teal);
                person(&mut pen, [124.0, 14.0], 0.8, Hue::Teal);
                person(&mut pen, [52.0, 0.0], 1.0, Hue::Blue);
            }
            Starter::Database => database(&mut pen),
            Starter::Server => server(&mut pen),
            Starter::Cloud => cloud(&mut pen),
            Starter::Browser => browser(&mut pen),
            Starter::Phone => phone(&mut pen),
            Starter::Laptop => laptop(&mut pen),
            Starter::Lock => lock(&mut pen),
            Starter::Idea => idea(&mut pen),
            Starter::Clock => clock(&mut pen),
            Starter::Warning => warning(&mut pen),
            Starter::Flag => flag(&mut pen),
        }
        let group = Id::new("drawing");
        if pen.0.len() > 1 {
            for element in &mut pen.0 {
                element.groups = vec![group.clone()];
            }
        }
        pen.0
    }
}

/// Collects elements.
#[derive(Default)]
struct Pen(Vec<Element>);

impl Pen {
    fn add(&mut self, form: Form, area: [f32; 4], fill: Option<Hue>) -> &mut Element {
        let id = Id::new(format!("part-{}", self.0.len() + 1));
        let mut element = Element::new(id, form, area);
        element.look.fill = fill.map(CanvasColor::Named);
        element.look.hatch = Hatch::Solid;
        self.0.push(element);
        // It was just added.
        let last = self.0.len() - 1;
        &mut self.0[last]
    }

    fn block(&mut self, area: [f32; 4], fill: Option<Hue>) -> &mut Element {
        self.add(Form::Rectangle, area, fill)
    }

    fn round(&mut self, area: [f32; 4], fill: Option<Hue>) -> &mut Element {
        self.add(Form::Ellipse, area, fill)
    }

    fn line(&mut self, points: &[[f32; 2]], course: Course, fill: Option<Hue>) -> &mut Element {
        let form = Form::Line(Connector {
            course,
            ..Connector::default()
        });
        let element = self.add(form, [0.0; 4], fill);
        element.look.round = course != Course::Sharp;
        element.set_points(points);
        element
    }

    fn way(&mut self, points: &[[f32; 2]]) -> &mut Element {
        self.line(points, Course::Sharp, None)
    }

    /// An area with corners.
    fn sheet(&mut self, corners: &[[f32; 2]], fill: Hue) -> &mut Element {
        let mut points = corners.to_vec();
        points.extend(corners.first().copied());
        self.line(&points, Course::Sharp, Some(fill))
    }
}

/// Points on a part of an ellipse, in shares of a full turn from its right end, with the clock.
fn arc(middle: [f32; 2], radius: [f32; 2], from: f32, to: f32, parts: u8) -> Vec<[f32; 2]> {
    // So many that no corner shows at twice the size.
    let parts = 3 * parts;
    let point = |i: u8| {
        let turn = from + (to - from) * f32::from(i) / f32::from(parts);
        let (sin, cos) = (turn * TAU).sin_cos();
        [middle[0] + radius[0] * cos, middle[1] + radius[1] * sin]
    };
    (0..=parts).map(point).collect()
}

fn note(pen: &mut Pen) {
    let paper = [
        [0.0, 0.0],
        [140.0, 0.0],
        [140.0, 108.0],
        [108.0, 140.0],
        [0.0, 140.0],
    ];
    pen.sheet(&paper, Hue::Yellow);
    pen.way(&[[140.0, 108.0], [108.0, 108.0], [108.0, 140.0]]);
}

fn document(pen: &mut Pen) {
    let paper = [
        [0.0, 0.0],
        [80.0, 0.0],
        [110.0, 30.0],
        [110.0, 145.0],
        [0.0, 145.0],
    ];
    pen.sheet(&paper, Hue::Blue);
    pen.way(&[[80.0, 0.0], [80.0, 30.0], [110.0, 30.0]]);
    for (y, long) in [(56.0, 90.0), (78.0, 90.0), (100.0, 90.0), (122.0, 62.0)] {
        pen.way(&[[20.0, y], [long, y]]);
    }
}

fn folder(pen: &mut Pen) {
    let back = [
        [0.0, 0.0],
        [54.0, 0.0],
        [68.0, 18.0],
        [150.0, 18.0],
        [150.0, 110.0],
        [0.0, 110.0],
    ];
    pen.sheet(&back, Hue::Yellow);
    pen.way(&[[0.0, 38.0], [150.0, 38.0]]);
}

fn checklist(pen: &mut Pen) {
    pen.block([0.0, 0.0, 130.0, 150.0], Some(Hue::Green));
    for (at, y) in [28.0, 66.0, 104.0].into_iter().enumerate() {
        pen.block([18.0, y, 18.0, 18.0], None).look.round = false;
        if at < 2 {
            let mark = [[21.0, y + 8.0], [26.0, y + 14.0], [40.0, y - 5.0]];
            pen.way(&mark).look.width = 3.0;
        }
        pen.way(&[[54.0, y + 9.0], [110.0, y + 9.0]]);
    }
}

fn envelope(pen: &mut Pen) {
    pen.block([0.0, 0.0, 150.0, 100.0], Some(Hue::Violet))
        .look
        .round = false;
    pen.way(&[[0.0, 0.0], [75.0, 58.0], [150.0, 0.0]]);
}

fn person(pen: &mut Pen, [x, y]: [f32; 2], size: f32, color: Hue) {
    let at = |p: [f32; 2]| [x + p[0] * size, y + p[1] * size];
    let mut body = vec![[0.0, 130.0]];
    body.extend(arc([50.0, 108.0], [50.0, 44.0], 0.5, 1.0, 10));
    body.push([100.0, 130.0]);
    let body: Vec<[f32; 2]> = body.into_iter().map(at).collect();
    pen.sheet(&body, color);
    let [left, top] = at([24.0, 0.0]);
    pen.round([left, top, 52.0 * size, 56.0 * size], Some(color));
}

fn database(pen: &mut Pen) {
    let (left, right) = (0.0, 120.0);
    let mut edge = vec![[left, 20.0], [left, 120.0]];
    edge.extend(arc([60.0, 120.0], [60.0, 20.0], 0.5, 0.0, 12));
    edge.push([right, 20.0]);
    pen.sheet(&edge, Hue::Teal);
    for y in [53.0, 86.0] {
        let band = arc([60.0, y], [60.0, 20.0], 0.5, 0.0, 8);
        pen.line(&band, Course::Curved, None);
    }
    pen.round([left, 0.0, right, 40.0], Some(Hue::Teal));
}

fn server(pen: &mut Pen) {
    for y in [0.0, 50.0, 100.0] {
        pen.block([0.0, y, 140.0, 42.0], Some(Hue::Gray));
        pen.round([16.0, y + 15.0, 12.0, 12.0], Some(Hue::Green));
        pen.way(&[[80.0, y + 21.0], [122.0, y + 21.0]]);
    }
}

fn cloud(pen: &mut Pen) {
    let mut edge = Vec::new();
    // Four arcs, each from where the one before meets it.
    edge.extend(arc([34.0, 70.0], [34.0, 30.0], 0.25, 0.72, 8));
    edge.extend(arc([70.0, 40.0], [38.0, 40.0], 0.53, 0.86, 7));
    edge.extend(arc([116.0, 50.0], [28.0, 28.0], 0.68, 1.0, 6));
    edge.extend(arc([136.0, 76.0], [28.0, 24.0], 0.8, 1.25, 8));
    pen.sheet(&edge, Hue::Blue);
}

fn browser(pen: &mut Pen) {
    pen.block([0.0, 0.0, 200.0, 140.0], None);
    pen.way(&[[0.0, 32.0], [200.0, 32.0]]);
    for (x, color) in [(12.0, Hue::Red), (28.0, Hue::Yellow), (44.0, Hue::Green)] {
        pen.round([x, 11.0, 10.0, 10.0], Some(color));
    }
    pen.block([68.0, 8.0, 120.0, 16.0], Some(Hue::Gray));
}

fn phone(pen: &mut Pen) {
    pen.block([0.0, 0.0, 86.0, 160.0], Some(Hue::Gray));
    pen.block([9.0, 18.0, 68.0, 118.0], Some(Hue::Blue))
        .look
        .round = false;
    pen.way(&[[34.0, 9.0], [52.0, 9.0]]);
    pen.way(&[[30.0, 148.0], [56.0, 148.0]]);
}

fn laptop(pen: &mut Pen) {
    pen.block([24.0, 0.0, 142.0, 96.0], Some(Hue::Gray));
    pen.block([34.0, 10.0, 122.0, 76.0], Some(Hue::Blue))
        .look
        .round = false;
    let base = [[14.0, 96.0], [176.0, 96.0], [190.0, 114.0], [0.0, 114.0]];
    pen.sheet(&base, Hue::Gray);
}

fn lock(pen: &mut Pen) {
    let mut bow = vec![[24.0, 62.0]];
    bow.extend(arc([50.0, 34.0], [26.0, 32.0], 0.5, 1.0, 10));
    bow.push([76.0, 62.0]);
    pen.way(&bow).look.width = 4.0;
    pen.block([0.0, 60.0, 100.0, 76.0], Some(Hue::Orange));
    pen.round([41.0, 80.0, 18.0, 18.0], Some(Hue::Ink));
    pen.way(&[[50.0, 98.0], [50.0, 116.0]]).look.width = 4.0;
}

fn idea(pen: &mut Pen) {
    let mut glass = vec![[34.0, 104.0]];
    glass.extend(arc([50.0, 48.0], [48.0, 48.0], 0.35, 1.15, 16));
    glass.push([66.0, 104.0]);
    pen.sheet(&glass, Hue::Yellow);
    for y in [112.0, 121.0] {
        pen.way(&[[36.0, y], [64.0, y]]);
    }
    pen.way(&[[44.0, 130.0], [56.0, 130.0]]);
    pen.way(&[
        [42.0, 102.0],
        [38.0, 62.0],
        [50.0, 72.0],
        [62.0, 62.0],
        [58.0, 102.0],
    ]);
}

fn clock(pen: &mut Pen) {
    pen.round([0.0, 0.0, 120.0, 120.0], Some(Hue::Green));
    let ticks = [
        [[60.0, 8.0], [60.0, 18.0]],
        [[112.0, 60.0], [102.0, 60.0]],
        [[60.0, 112.0], [60.0, 102.0]],
        [[8.0, 60.0], [18.0, 60.0]],
    ];
    for tick in ticks {
        pen.way(&tick);
    }
    let hands = [[60.0, 28.0], [60.0, 60.0], [84.0, 74.0]];
    pen.way(&hands).look.width = 4.0;
}

fn warning(pen: &mut Pen) {
    pen.sheet(&[[70.0, 0.0], [140.0, 122.0], [0.0, 122.0]], Hue::Orange);
    pen.way(&[[70.0, 44.0], [70.0, 82.0]]).look.width = 6.0;
    let dot = pen.round([65.0, 94.0, 10.0, 10.0], Some(Hue::Ink));
    dot.look.width = 4.0;
}

fn flag(pen: &mut Pen) {
    let mut cloth = vec![[0.0, 6.0]];
    cloth.extend([[28.0, 0.0], [62.0, 12.0], [100.0, 4.0]]);
    cloth.extend([[100.0, 64.0], [62.0, 72.0], [28.0, 60.0], [0.0, 66.0]]);
    pen.sheet(&cloth, Hue::Red);
    pen.way(&[[0.0, 0.0], [0.0, 150.0]]).look.width = 4.0;
}
