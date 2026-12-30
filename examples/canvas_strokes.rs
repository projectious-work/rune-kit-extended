//! Writes a picture of every look of the canvas to the standard output, once light and once dark:
//! `cargo run --example canvas_strokes --features canvas > strokes.svg`.
//!
//! It needs no window and no theme, so that the strokes of two versions can be compared.

use std::f32::consts::TAU;
use std::fmt::Write;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::canvas::{
    CanvasColor, Connector, Course, Dashes, Element, Form, Hand, Hatch, Head, Hue, Outline, Paint,
    PenLine, Stroke, strokes,
};

const SIZE: [f32; 2] = [1200.0, 1520.0];

/// The ground, the ink, the area and the lines in it.
const LOOKS: [[&str; 4]; 2] = [
    ["#ffffff", "#1c2430", "#cfe3fb", "#4d8fd8"],
    ["#14181f", "#e8ecf2", "#1f3a5a", "#5e9ce0"],
];

/// The elements of the sheet, each with a name of its own.
#[derive(Default)]
struct Sheet(Vec<Element>);

impl Sheet {
    fn add(&mut self, form: Form, area: [f32; 4]) -> &mut Element {
        let at = self.0.len();
        self.0
            .push(Element::new(Id::new(format!("{at}")), form, area));
        &mut self.0[at]
    }

    fn line(&mut self, points: &[[f32; 2]], course: Course, heads: [Head; 2]) -> &mut Element {
        let form = Form::Line(Connector {
            course,
            heads,
            ..Connector::default()
        });
        let element = self.add(form, [0.0; 4]);
        element.set_points(points);
        element
    }

    fn pen(&mut self, points: &[[f32; 2]], pressures: Vec<f32>) -> &mut Element {
        let form = Form::Pen(PenLine {
            points: Vec::new(),
            pressures,
        });
        let element = self.add(form, [0.0; 4]);
        element.set_points(points);
        element
    }
}

/// One row for each hand, and the kinds of shapes and hatchings from left to right.
fn shapes(sheet: &mut Sheet) {
    let hatches = [Hatch::Lines, Hatch::Crossed, Hatch::Zigzag, Hatch::Solid];
    for (row, hand) in (0u8..).zip([Hand::Ruler, Hand::Calm, Hand::Quick]) {
        let y = 30.0 + 130.0 * f32::from(row);
        let forms = [
            Form::Rectangle,
            Form::Diamond,
            Form::Ellipse,
            Form::Rectangle,
            Form::Shape(Outline::Parallelogram),
            Form::Shape(Outline::Hexagon),
            Form::Shape(Outline::Triangle),
        ];
        for (column, form) in (0u8..).zip(forms) {
            let x = 30.0 + 165.0 * f32::from(column);
            let element = sheet.add(form, [x, y, 135.0, 95.0]);
            element.look.hand = hand;
            element.look.round = column % 2 == 0;
            if column > 0 {
                element.look.fill = Some(CanvasColor::Named(Hue::Blue));
                element.look.hatch = hatches[usize::from(column - 1) % 4];
            }
        }
    }
}

fn dashes(sheet: &mut Sheet) {
    for (at, dashes) in (0u8..).zip([Dashes::Solid, Dashes::Dashed, Dashes::Dotted]) {
        let x = 30.0 + 165.0 * f32::from(at);
        let element = sheet.add(Form::Rectangle, [x, 430.0, 135.0, 60.0]);
        element.look.dashes = dashes;
        for (step, width) in (0u8..).zip([1.0, 2.0, 4.0]) {
            let y = 440.0 + 20.0 * f32::from(step);
            let points = [[x + 510.0, y], [x + 650.0, y]];
            let line = sheet.line(&points, Course::Sharp, [Head::None; 2]);
            (line.look.dashes, line.look.width) = (dashes, width);
        }
    }
}

fn lines(sheet: &mut Sheet) {
    let heads = [
        Head::Arrow,
        Head::Triangle,
        Head::TriangleEdge,
        Head::Bar,
        Head::Dot,
        Head::Circle,
        Head::Diamond,
        Head::DiamondEdge,
        Head::One,
        Head::Many,
        Head::OneOrMany,
    ];
    for (at, head) in (0u8..).zip(heads) {
        let x = 30.0 + 105.0 * f32::from(at);
        for (row, width) in (0u8..).zip([1.0, 2.0, 4.0]) {
            let y = 530.0 + 35.0 * f32::from(row);
            let line = sheet.line(
                &[[x, y + 10.0], [x + 80.0, y]],
                Course::Sharp,
                [Head::None, head],
            );
            line.look.width = width;
        }
    }
    for (at, course) in (0u8..).zip([Course::Sharp, Course::Curved, Course::Elbow]) {
        let x = 30.0 + 280.0 * f32::from(at);
        let points = if course == Course::Elbow {
            vec![
                [x, 670.0],
                [x + 90.0, 670.0],
                [x + 90.0, 760.0],
                [x + 220.0, 760.0],
            ]
        } else {
            vec![
                [x, 700.0],
                [x + 70.0, 660.0],
                [x + 140.0, 770.0],
                [x + 220.0, 690.0],
            ]
        };
        sheet.line(&points, course, [Head::Dot, Head::Arrow]);
    }
    // Areas with dents, and one whose edge crosses itself.
    for (at, hatch) in (0u8..).zip([Hatch::Lines, Hatch::Zigzag, Hatch::Solid]) {
        let x = 30.0 + 200.0 * f32::from(at);
        let dents = [
            [0.0, 0.0],
            [160.0, 0.0],
            [160.0, 110.0],
            [110.0, 110.0],
            [110.0, 40.0],
            [50.0, 40.0],
            [50.0, 110.0],
            [0.0, 110.0],
            [0.0, 0.0],
        ];
        let star = |i: u8| {
            let (sin, cos) = (f32::from(i % 5) * 0.4 * TAU).sin_cos();
            [x + 660.0 + 60.0 * sin, 865.0 - 60.0 * cos]
        };
        let dents = dents.map(|p| [p[0] + x, p[1] + 810.0]);
        let star: Vec<_> = (0..=5).map(star).collect();
        for points in [dents.as_slice(), &star] {
            let line = sheet.line(points, Course::Sharp, [Head::None; 2]);
            line.look.fill = Some(CanvasColor::Named(Hue::Blue));
            line.look.hatch = hatch;
        }
    }
}

fn pens(sheet: &mut Sheet) {
    for (at, width) in (0u8..).zip([1.0, 2.0, 4.0]) {
        let x = 30.0 + 390.0 * f32::from(at);
        // Loops, as in handwriting, quick on the way up.
        let mut t = 0.0_f32;
        let mut points = Vec::new();
        while t < 5.0 * TAU {
            points.push([x + t * 9.0 - 26.0 * t.sin(), 1010.0 - 40.0 * t.cos()]);
            t += 0.16 + 0.1 * t.sin();
        }
        sheet.pen(&points, Vec::new()).look.width = width;
        // The same pressure up and down, along a wave and a sharp turn.
        let wave: Vec<_> = (0u8..=60)
            .map(|i| {
                let t = f32::from(i) / 60.0;
                [x + 330.0 * t, 1120.0 + 25.0 * (t * 2.0 * TAU).sin()]
            })
            .collect();
        let presses = (0u8..=60).map(|i| (f32::from(i) / 60.0 * TAU / 2.0).sin());
        sheet.pen(&wave, presses.collect()).look.width = width;
        let zigzag: Vec<_> = (0u8..12)
            .map(|i| {
                [
                    x + 28.0 * f32::from(i),
                    if i % 2 == 0 { 1180.0 } else { 1240.0 },
                ]
            })
            .collect();
        sheet.pen(&zigzag, Vec::new()).look.width = width;
        sheet.pen(&[[x + 345.0, 1240.0]], Vec::new()).look.width = width;
    }
}

/// Every shape with an outline of its own.
fn outlines(sheet: &mut Sheet) {
    for (at, outline) in (0u8..).zip(Outline::ALL) {
        let (column, row) = (f32::from(at % 16), f32::from(at / 16));
        let area = [30.0 + 72.0 * column, 1290.0 + 75.0 * row, 58.0, 58.0];
        let element = sheet.add(Form::Shape(*outline), area);
        element.look.fill = Some(CanvasColor::Named(Hue::Blue));
        element.look.hatch = [Hatch::Lines, Hatch::Solid][usize::from(at % 2)];
        element.look.width = 1.5;
    }
}

fn path(points: &[[f32; 2]], [x, y]: [f32; 2]) -> String {
    let places = points
        .iter()
        .map(|p| format!("{:.1} {:.1}", p[0] + x, p[1] + y));
    format!("M{}", places.collect::<Vec<_>>().join("L"))
}

fn draw(out: &mut String, element: &Element, [_, ink, area, hatch]: [&str; 4]) {
    let at = [element.area[0], element.area[1]];
    for stroke in strokes(element) {
        let _ = match stroke {
            Stroke::Area { points, paint } => {
                let color = if paint == Paint::Ink { ink } else { area };
                writeln!(out, "<path d='{}Z' fill='{color}'/>", path(&points, at))
            }
            Stroke::Line {
                points,
                width,
                dashes,
                paint,
            } => {
                let color = if paint == Paint::Ink { ink } else { hatch };
                let gaps = match dashes {
                    Dashes::Solid => "0".into(),
                    Dashes::Dashed => format!("{} {}", 3.0 * width + 2.0, 3.0 * width),
                    Dashes::Dotted => format!("0.1 {}", 2.5 * width),
                };
                writeln!(
                    out,
                    "<path d='{}' fill='none' stroke='{color}' stroke-width='{width}' \
                     stroke-dasharray='{gaps}' stroke-linecap='round' stroke-linejoin='round'/>",
                    path(&points, at)
                )
            }
        };
    }
}

fn main() {
    let mut sheet = Sheet::default();
    shapes(&mut sheet);
    dashes(&mut sheet);
    lines(&mut sheet);
    pens(&mut sheet);
    outlines(&mut sheet);
    let [wide, high] = SIZE;
    let mut out = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 {} {high}'>\n",
        2.0 * wide
    );
    for (at, look) in (0u8..).zip(LOOKS) {
        let left = wide * f32::from(at);
        let ground = look[0];
        let _ = writeln!(
            out,
            "<g transform='translate({left} 0)'><rect width='{wide}' height='{high}' fill='{ground}'/>"
        );
        for element in &sheet.0 {
            draw(&mut out, element, look);
        }
        out.push_str("</g>\n");
    }
    println!("{out}</svg>");
}
