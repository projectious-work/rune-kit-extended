//! What a path and its nodes look like: the options between brackets, styles and colors.

use std::collections::BTreeMap;
use std::rc::Rc;

use super::bit::{Bit, Walk};
use super::calc::{self, CM};
use super::place::{Form, Matrix, Point, compass, polar};
use super::run::Machine;
use super::words::Font;
use super::{DEEPEST, Fault, SIZE};
use crate::model::drawing::{Dash, Ink, Tip, Tone, Weight};

const OPTION: &str = "This option is not known here and was left out.";
const SHAPE: &str = "This shape is not known here; a rectangle stands for it.";
const TURNED: &str = "Texts are not turned here.";
const COLOR: &str = "This color is not known here.";
const STYLES: &str = "These styles lie too deep within each other.";
/// The styles that the reader applies by itself.
const EVERY: [&str; 10] = [
    "every picture",
    "every scope",
    "every path",
    "every node",
    "every edge",
    "every loop",
    "every label",
    "every state",
    "every place",
    "every transition",
];
/// The most labels of one node.
const MOST_LABELS: usize = 20;
const LABELS: &str = "A node takes no more labels than 20.";
const WITH_VALUES: &str = "Styles with values are not known here.";

/// The line of the code that says how wide a line is, in points of TeX, to the steps of the library.
fn weight(points: f64) -> Weight {
    match points {
        ..0.3 => Weight::Help,
        ..0.5 => Weight::Line,
        ..0.7 => Weight::Outline,
        ..1.0 => Weight::Data,
        _ => Weight::Strong,
    }
}

/// A color and how much of it there is; the rest is the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Hue {
    pub(super) tone: Tone,
    pub(super) share: f64,
}

impl Hue {
    pub(super) const INK: Hue = Hue {
        tone: Tone::Ink,
        share: 1.0,
    };

    /// The color of a line or a text, which is never so pale that it cannot be seen.
    pub(super) fn strong(self) -> Tone {
        match self.tone {
            Tone::Ink if self.share < 0.35 => Tone::Faint,
            Tone::Ink if self.share < 0.75 => Tone::Quiet,
            tone => tone,
        }
    }

    pub(super) fn ink(self, opacity: f64) -> Ink {
        Ink {
            tone: self.tone,
            share: (self.share * opacity).clamp(0.0, 1.0) as f32,
            clear: opacity < 1.0,
        }
    }

    /// A color of the theme for one that code mixes from red, green and blue.
    fn nearest([r, g, b]: [f64; 3]) -> Hue {
        let (most, least) = (r.max(g).max(b), r.min(g).min(b));
        let full = |tone: Tone| Hue { tone, share: 1.0 };
        if most - least < 0.12 {
            let light = f64::midpoint(most, least);
            return if light > 0.97 {
                full(Tone::Ground)
            } else {
                Hue {
                    tone: Tone::Ink,
                    share: 1.0 - light,
                }
            };
        }
        let part = (most - least).max(f64::MIN_POSITIVE);
        let hue = if most == r {
            60.0 * ((g - b) / part).rem_euclid(6.0)
        } else if most == g {
            60.0 * ((b - r) / part + 2.0)
        } else {
            60.0 * ((r - g) / part + 4.0)
        };
        let tone = match hue {
            ..15.0 | 345.0.. => Tone::Bad,
            ..42.0 => Tone::Series(1),
            ..70.0 => Tone::Warning,
            ..160.0 => Tone::Good,
            ..195.0 => Tone::Series(2),
            ..250.0 => Tone::Series(0),
            ..290.0 => Tone::Series(3),
            _ => Tone::Series(4),
        };
        // A pale color is little of a full one.
        let share = ((most - least) / most.max(f64::MIN_POSITIVE)).clamp(0.1, 1.0);
        Hue {
            tone,
            share: if share > 0.6 { 1.0 } else { share },
        }
    }
}

/// The colors that LaTeX and `xcolor` name.
pub(super) const COLORS: [&str; 19] = [
    "black",
    "blue",
    "brown",
    "cyan",
    "darkgray",
    "gray",
    "green",
    "lightgray",
    "lime",
    "magenta",
    "olive",
    "orange",
    "pink",
    "purple",
    "red",
    "teal",
    "violet",
    "white",
    "yellow",
];

fn named(name: &str) -> Option<Hue> {
    let full = |tone| Hue { tone, share: 1.0 };
    let gray = |share| Hue {
        tone: Tone::Ink,
        share,
    };
    Some(match name {
        "black" => Hue::INK,
        "white" => full(Tone::Ground),
        "darkgray" => gray(0.75),
        "gray" | "grey" => gray(0.5),
        "lightgray" => gray(0.25),
        "red" => full(Tone::Bad),
        "green" | "lime" => full(Tone::Good),
        "yellow" => full(Tone::Warning),
        "blue" => full(Tone::Series(0)),
        "orange" => full(Tone::Series(1)),
        "teal" | "cyan" => full(Tone::Series(2)),
        "violet" | "purple" => full(Tone::Series(3)),
        "magenta" => full(Tone::Series(4)),
        "pink" => Hue {
            tone: Tone::Series(4),
            share: 0.5,
        },
        "brown" => full(Tone::Toward { series: 1, ink: 40 }),
        "olive" => full(Tone::Toward { series: 2, ink: 40 }),
        _ => return None,
    })
}

/// What is mixed from two colors: so much of the first.
fn mixed(a: Hue, part: f64, b: Hue) -> Hue {
    if b.tone == Tone::Ground {
        return Hue {
            share: a.share * part,
            ..a
        };
    }
    match (a.tone, b.tone) {
        (Tone::Ground, _) => Hue {
            share: b.share * (1.0 - part),
            ..b
        },
        (Tone::Series(series), Tone::Ink) => Hue {
            tone: Tone::Toward {
                series,
                ink: (100.0 * (1.0 - part)).round() as u8,
            },
            share: a.share,
        },
        // Of two others the theme has no color between them: the stronger one stands for both.
        _ if part >= 0.5 => a,
        _ => b,
    }
}

/// How a node is placed by a word such as `right`.
#[derive(Clone)]
pub(super) struct Placing {
    /// To the right and upwards, each -1, 0 or 1.
    pub(super) way: Point,
    /// How far upwards and to the side; the distance of the style if it is not said.
    pub(super) far: Option<Point>,
    /// The node or place beside which it stands.
    pub(super) of: Option<Bit>,
    /// Whether it counts from middle to middle, as `right of=a` does.
    pub(super) middles: bool,
}

/// How a line from one place to another is led.
#[derive(Clone, Copy, Debug)]
pub(super) struct Lead {
    /// The angles at which it leaves and arrives.
    pub(super) ends: [Option<f64>; 2],
    /// Whether they count from the straight way.
    pub(super) relative: bool,
    pub(super) looseness: [f64; 2],
    pub(super) looped: bool,
}

/// All that options can say. A node takes what belongs to letters and lines from its path.
#[derive(Clone)]
pub(super) struct Style {
    pub(super) matrix: Matrix,
    /// Where one step to the right and one upwards lead.
    pub(super) units: [Point; 2],
    pub(super) styles: Rc<BTreeMap<String, Vec<Bit>>>,
    pub(super) color: Hue,
    /// Whether it is drawn, and in which color if not in its own one.
    pub(super) draw: Option<Option<Hue>>,
    pub(super) fill: Option<Option<Hue>>,
    pub(super) text: Option<Hue>,
    pub(super) weight: Weight,
    pub(super) dash: Dash,
    pub(super) tips: [Tip; 2],
    pub(super) shorten: [f64; 2],
    pub(super) opacity: [f64; 2],
    pub(super) rounded: f64,
    pub(super) even_odd: bool,
    pub(super) help: bool,
    /// Where the radius to the right and the one upwards lead.
    pub(super) radius: [Point; 2],
    pub(super) arc: [Option<f64>; 3],
    pub(super) step: Point,
    /// The color of lines, if `draw` named one.
    pub(super) line: Option<Hue>,
    /// The color of areas, if `fill` named one.
    pub(super) area: Option<Hue>,
    pub(super) domain: [f64; 2],
    pub(super) samples: usize,
    pub(super) variable: String,
    pub(super) smooth: bool,
    pub(super) lead: Lead,
    pub(super) distance: Point,
    /// Whether the distance says both ways by itself.
    pub(super) both: bool,
    pub(super) on_grid: bool,
    // What only nodes have.
    pub(super) shape: Form,
    pub(super) least: Point,
    pub(super) inner: Point,
    pub(super) wide: Option<f64>,
    /// How its lines stand to each other: -1 for the same left edge, 1 for the same right one.
    pub(super) align: Option<i8>,
    /// Whether it grows and turns with its path.
    pub(super) turns: bool,
    pub(super) font: Font,
    pub(super) anchor: Option<Point>,
    pub(super) placing: Option<Placing>,
    pub(super) share: Option<f64>,
    pub(super) beside: bool,
    pub(super) swap: bool,
    pub(super) double: bool,
    pub(super) initial: Option<Point>,
    pub(super) initial_text: Option<Bit>,
    pub(super) labels: Vec<Bit>,
    pub(super) quotes: Vec<Bit>,
    pub(super) name: Option<Bit>,
    pub(super) at: Option<Bit>,
}

impl Style {
    pub(super) fn new() -> Style {
        Style {
            matrix: Matrix::SAME,
            units: [[CM, 0.0], [0.0, CM]],
            styles: Rc::default(),
            color: Hue::INK,
            draw: None,
            fill: None,
            text: None,
            weight: Weight::Line,
            dash: Dash::Solid,
            tips: [Tip::None; 2],
            shorten: [0.0; 2],
            opacity: [1.0; 2],
            rounded: 0.0,
            even_odd: false,
            help: false,
            radius: [[CM, 0.0], [0.0, CM]],
            line: None,
            area: None,
            arc: [None; 3],
            step: [CM; 2],
            domain: [-5.0, 5.0],
            samples: 25,
            variable: "x".into(),
            smooth: false,
            lead: Lead {
                ends: [None; 2],
                relative: false,
                looseness: [1.0; 2],
                looped: false,
            },
            distance: [CM; 2],
            both: false,
            on_grid: false,
            shape: Form::Rectangle,
            least: [0.0; 2],
            inner: [3.333 * SIZE; 2],
            wide: None,
            align: None,
            turns: false,
            font: Font::default(),
            anchor: None,
            placing: None,
            share: None,
            beside: false,
            swap: false,
            double: false,
            initial: None,
            initial_text: None,
            labels: Vec::new(),
            quotes: Vec::new(),
            name: None,
            at: None,
        }
    }

    /// What an area is filled with, in its own color if it has one.
    pub(super) fn ground(&self, own: Option<Hue>) -> Ink {
        let hue = own.or(self.area).unwrap_or(self.color);
        hue.ink(self.opacity[1])
    }

    /// What a node of a path with this style begins with. It takes the side on which it stands too.
    pub(super) fn for_node(&self) -> Style {
        Style {
            draw: None,
            fill: None,
            matrix: if self.turns {
                Matrix {
                    shift: [0.0; 2],
                    ..self.matrix
                }
            } else {
                Matrix::SAME
            },
            share: None,
            double: false,
            initial: None,
            initial_text: None,
            labels: Vec::new(),
            quotes: Vec::new(),
            name: None,
            at: None,
            ..self.clone()
        }
    }

    /// The same for a line of its own that begins on the path, such as `edge`.
    pub(super) fn for_edge(&self) -> Style {
        Style {
            fill: None,
            draw: Some(self.draw.flatten()),
            quotes: Vec::new(),
            ..self.clone()
        }
    }
}

/// The direction that words such as `above left` name.
pub(super) fn direction(name: &str) -> Option<Point> {
    Some(match name {
        "above" | "up" => [0.0, 1.0],
        "below" | "down" => [0.0, -1.0],
        "left" => [-1.0, 0.0],
        "right" => [1.0, 0.0],
        "above left" => [-1.0, 1.0],
        "above right" => [1.0, 1.0],
        "below left" => [-1.0, -1.0],
        "below right" => [1.0, -1.0],
        _ => return None,
    })
}

/// The end of a line by its name.
fn tip(name: &str) -> Option<Tip> {
    let name = name.trim();
    let name = name
        .strip_prefix('{')
        .map_or(name, |n| n.trim_end_matches('}'));
    let name = name.split('[').next().unwrap_or(name).trim();
    Some(match name {
        "" => Tip::None,
        ">"
        | "<"
        | ">>"
        | "<<"
        | "stealth"
        | "stealth'"
        | "latex"
        | "latex'"
        | "to"
        | "triangle 45"
        | "triangle 60"
        | "Stealth"
        | "Latex"
        | "LaTeX"
        | "To"
        | "Triangle"
        | "Computer Modern Rightarrow"
        | "Straight Barb"
        | "Kite"
        | "Implies" => Tip::Arrow,
        "|" | "Bar" | "Bracket" | "|<" | ">|" => Tip::Bar,
        "*" | "Circle" | "Square" | "Diamond" => Tip::Dot,
        "o" => Tip::Ring,
        _ => return None,
    })
}

/// Both ends, from `<-`, `-Stealth` and the like.
fn tips(text: &str) -> Option<[Tip; 2]> {
    let bit = text.match_indices('-').map(|(at, _)| at);
    let mut found = bit.filter_map(|at| Some([tip(&text[..at])?, tip(&text[at + 1..])?]));
    found.next()
}

/// Bends a line to its left by so many degrees.
/// Keeps a label; each node and each pass of a loop copies them.
fn kept(all: &mut Vec<Bit>, own: &Bit) -> Result<(), Fault> {
    if all.len() >= MOST_LABELS {
        return Err(Fault::new(own.place(), LABELS));
    }
    all.push(own.clone());
    Ok(())
}

/// Takes a color for all, also for what had its own one before.
fn colored(style: &mut Style, hue: Hue) {
    (style.color, style.line, style.area) = (hue, None, None);
    style.draw = style.draw.map(|_| None);
    style.fill = style.fill.map(|_| None);
}

/// Lets nodes stand beside lines, and no longer where a word such as `above` said.
fn beside(style: &mut Style, beside: bool, swap: bool) {
    (style.beside, style.swap) = (beside, swap);
    if beside {
        (style.anchor, style.placing) = (None, None);
    }
}

/// Leads a line back to where it begins.
fn looped(style: &mut Style, name: &str) {
    let (middle, way) = match name {
        "loop below" => (270.0, [0.0, -1.0]),
        "loop left" => (180.0, [-1.0, 0.0]),
        "loop right" => (0.0, [1.0, 0.0]),
        _ => (90.0, [0.0, 1.0]),
    };
    if name != "loop" {
        // Its names stand on the same side.
        style.anchor = None;
        style.placing = Some(Placing {
            way,
            far: Some([0.0; 2]),
            of: None,
            middles: false,
        });
    }
    style.lead.looped = true;
    style.lead.relative = false;
    style.lead.ends = [Some(middle + 15.0), Some(middle - 15.0)];
    style.tips = [Tip::None, Tip::Arrow];
}

fn bent(style: &mut Style, turn: f64) {
    style.lead.relative = true;
    style.lead.ends = [Some(turn), Some(180.0 - turn)];
}

/// Where on a line a word puts a node.
fn share_of(name: &str) -> Option<f64> {
    Some(match name {
        "midway" => 0.5,
        "near start" => 0.25,
        "near end" => 0.75,
        "very near start" => 0.125,
        "very near end" => 0.875,
        "at start" => 0.0,
        "at end" => 1.0,
        _ => return None,
    })
}

/// Takes an option that says how a line or an area looks.
fn lined(style: &mut Style, name: &str) -> bool {
    match name {
        "draw" => style.draw = Some(None),
        "fill" => style.fill = Some(None),
        "ultra thin" | "very thin" => style.weight = Weight::Help,
        "thin" => style.weight = Weight::Line,
        "semithick" => style.weight = Weight::Outline,
        "thick" => style.weight = Weight::Data,
        "very thick" | "ultra thick" => style.weight = Weight::Strong,
        "solid" => style.dash = Dash::Solid,
        "dashed" | "densely dashed" | "loosely dashed" | "dash dot" | "dashdotted"
        | "densely dashdotted" | "loosely dashdotted" => style.dash = Dash::Dashed,
        "dotted" | "densely dotted" | "loosely dotted" => style.dash = Dash::Dotted,
        "help lines" => {
            style.help = true;
            style.weight = Weight::Help;
            style.color = Hue {
                tone: Tone::Ink,
                share: 0.25,
            };
        }
        "rounded corners" => style.rounded = 4.0 * SIZE,
        "sharp corners" => style.rounded = 0.0,
        "even odd rule" => style.even_odd = true,
        "nonzero rule" => style.even_odd = false,
        _ => return false,
    }
    true
}

/// Takes the name of a shape.
fn shaped(style: &mut Style, name: &str) -> bool {
    match name {
        "rectangle" => style.shape = Form::Rectangle,
        "rounded rectangle" => {
            style.shape = Form::Rectangle;
            style.rounded = 1e6;
        }
        "circle" => style.shape = Form::Circle,
        "ellipse" => style.shape = Form::Ellipse,
        "diamond" => style.shape = Form::Diamond,
        "coordinate" => style.shape = Form::Point,
        _ => return false,
    }
    true
}

impl Machine<'_> {
    /// Takes options. A wrong one is named and left out, so that the others still count.
    pub(super) fn apply(
        &mut self,
        style: &mut Style,
        options: &Bit,
        depth: usize,
    ) -> Result<(), Fault> {
        if depth > DEEPEST {
            return Err(Fault::ends(options.place(), STYLES));
        }
        self.work
            .spend(options.text().len() + 1, || options.place())?;
        for option in options.split(',') {
            let option = option.trim();
            if option.is_empty() {
                continue;
            }
            let taken = self.deeper(&option, |own| own.option(style, &option, depth));
            if let Err(fault) = taken {
                self.leave_out(fault)?;
            }
        }
        Ok(())
    }

    /// Takes a style that the code may have defined, such as `every node`.
    pub(super) fn apply_named(
        &mut self,
        style: &mut Style,
        name: &str,
        depth: usize,
    ) -> Result<bool, Fault> {
        let Some(all) = style.styles.get(name).cloned() else {
            return Ok(false);
        };
        for options in &all {
            self.apply(style, options, depth + 1)?;
        }
        Ok(true)
    }

    /// Keeps a style for later.
    pub(super) fn define(
        &mut self,
        style: &mut Style,
        name: &str,
        options: Bit,
        more: bool,
    ) -> Result<(), Fault> {
        let place = options.place();
        // Shared styles are copied before they change.
        let shared = Rc::strong_count(&style.styles) > 1;
        let cost = if shared { 32 * style.styles.len() } else { 1 };
        self.work.spend(cost + name.len(), || options.place())?;
        let all = Rc::make_mut(&mut style.styles);
        let own = all.entry(name.to_owned()).or_default();
        if !more {
            own.clear();
        }
        own.push(options);
        if name.starts_with("every ") && !EVERY.contains(&name) {
            return Err(Fault::new(place, OPTION));
        }
        Ok(())
    }

    fn option(&mut self, style: &mut Style, option: &Bit, depth: usize) -> Result<(), Fault> {
        if option.text().starts_with('"') {
            return kept(&mut style.quotes, option);
        }
        let (key, value) = match option.cut("=") {
            Some((key, value)) => (key.trim(), Some(value.bare())),
            None => (option.clone(), None),
        };
        let name = key.text().strip_prefix("/tikz/").unwrap_or(key.text());
        if let Some((style_name, how)) = name.split_once("/.") {
            let value = value.ok_or_else(|| Fault::new(option.place(), OPTION))?;
            let more = match how.trim() {
                "style" => false,
                "append style" => true,
                "style args" | "style n args" | "default" => {
                    return Err(Fault::new(option.place(), WITH_VALUES));
                }
                _ => return Err(Fault::new(option.place(), OPTION)),
            };
            if value.text().contains('#') {
                return Err(Fault::new(option.place(), WITH_VALUES));
            }
            return self.define(style, style_name.trim(), value, more);
        }
        // What the code defines goes before what the library knows.
        if value.is_none() && self.apply_named(style, name, depth)? {
            return Ok(());
        }
        match value {
            Some(value) => self.with_value(style, option, name, &value, depth),
            None => self.without_value(style, option, name, depth),
        }
    }

    fn without_value(
        &mut self,
        style: &mut Style,
        option: &Bit,
        name: &str,
        depth: usize,
    ) -> Result<(), Fault> {
        if let Some(way) = direction(name) {
            style.anchor = None;
            style.placing = Some(Placing {
                way,
                far: Some([0.0; 2]),
                of: None,
                middles: false,
            });
            return Ok(());
        }
        if let Some(share) = share_of(name) {
            style.share = Some(share);
            return Ok(());
        }
        if lined(style, name) || shaped(style, name) {
            return Ok(());
        }
        match name {
            "circle split"
            | "trapezium"
            | "regular polygon"
            | "star"
            | "cylinder"
            | "cloud"
            | "semicircle"
            | "isosceles triangle"
            | "kite"
            | "dart"
            | "tape"
            | "single arrow"
            | "double arrow"
            | "cross out"
            | "strike out"
            | "rectangle split"
            | "starburst"
            | "chamfered rectangle"
            | "ellipse split"
            | "circular sector" => {
                return Err(Fault::new(option.place(), SHAPE));
            }
            "auto" => beside(style, true, false),
            "swap" | "'" => style.swap = !style.swap,
            "centered" => style.anchor = Some([0.0; 2]),
            "sloped" => return Err(Fault::new(option.place(), TURNED)),
            "bend left" | "bend right" => {
                bent(style, if name == "bend left" { 30.0 } else { -30.0 });
            }
            "loop" | "loop above" | "loop below" | "loop left" | "loop right" => {
                looped(style, name);
                self.apply_named(style, "every loop", depth)?;
            }
            "transform shape" => style.turns = true,
            "smooth" => style.smooth = true,
            "sharp plot" => style.smooth = false,
            "on grid" => style.on_grid = true,
            "double" => style.double = true,
            "state" => {
                style.shape = Form::Circle;
                style.draw = Some(None);
                style.least = [25.0 * SIZE; 2];
                self.apply_named(style, "every state", depth)?;
            }
            "place" | "transition" => {
                let place = name == "place";
                style.shape = if place { Form::Circle } else { Form::Rectangle };
                style.draw = Some(None);
                style.least = [CM * if place { 0.6 } else { 0.4 }; 2];
                self.apply_named(style, &format!("every {name}"), depth)?;
            }
            "accepting" | "accepting by double" => style.double = true,
            "initial" | "initial by arrow" | "initial left" => style.initial = Some([-1.0, 0.0]),
            "initial right" => style.initial = Some([1.0, 0.0]),
            "initial above" => style.initial = Some([0.0, 1.0]),
            "initial below" => style.initial = Some([0.0, -1.0]),
            // They change nothing here: the library rounds ends, and a page has its own line.
            "overlay" | "remember picture" | "baseline" | "line cap" | "every edge"
            | "behind path" => {}
            _ => {
                if let Some(ends) = tips(name) {
                    style.tips = ends;
                } else if let Some(hue) = self.color(name) {
                    colored(style, hue);
                } else if name.starts_with("->") || name.contains('!') {
                    return Err(Fault::new(option.place(), COLOR));
                } else {
                    return Err(Fault::new(option.place(), OPTION));
                }
            }
        }
        Ok(())
    }

    fn with_value(
        &mut self,
        style: &mut Style,
        option: &Bit,
        name: &str,
        value: &Bit,
        depth: usize,
    ) -> Result<(), Fault> {
        if let Some(way) = direction(name) {
            return self.placed(style, way, value);
        }
        if let Some(way) = name.strip_suffix(" of").and_then(direction) {
            style.anchor = None;
            style.placing = Some(Placing {
                way,
                far: None,
                of: Some(value.clone()),
                middles: true,
            });
            return Ok(());
        }
        if self.of_node(style, option, name, value)? || self.of_way(style, name, value)? {
            return Ok(());
        }
        let text = value.text();
        match name {
            "draw" | "fill" if text == "none" => {
                let own = if name == "draw" {
                    &mut style.draw
                } else {
                    &mut style.fill
                };
                *own = None;
            }
            "draw" => {
                style.line = Some(self.hue(value)?);
                style.draw = Some(style.line);
            }
            "fill" | "top color" | "left color" | "ball color" | "inner color" => {
                style.area = Some(self.hue(value)?);
                style.fill = Some(style.area);
            }
            "color" => colored(style, self.hue(value)?),
            "text" => style.text = Some(self.hue(value)?),
            "line width" => style.weight = weight(self.long(value, SIZE)? / SIZE),
            "opacity" => style.opacity = [self.number(value)?.clamp(0.0, 1.0); 2],
            "fill opacity" => style.opacity[1] = self.number(value)?.clamp(0.0, 1.0),
            "rounded corners" => style.rounded = self.long(value, SIZE)?.max(0.0),
            "shape" => return self.without_value(style, option, text, depth),
            "style" => {
                if !self.apply_named(style, text, depth)? {
                    self.apply(style, value, depth + 1)?;
                }
            }
            "arrows" => {
                style.tips = tips(text).ok_or_else(|| Fault::new(option.place(), OPTION))?;
            }
            "shorten >" => style.shorten[1] = self.long(value, SIZE)?,
            "shorten <" => style.shorten[0] = self.long(value, SIZE)?,
            "x" | "y" => {
                let axis = usize::from(name == "y");
                style.units[axis] = self.unit(value, style, axis)?;
            }
            "scale" | "xscale" | "yscale" => {
                let by = self.number(value)?;
                let x = if name == "yscale" { 1.0 } else { by };
                let y = if name == "xscale" { 1.0 } else { by };
                style.matrix.within([[x, 0.0], [0.0, y]]);
            }
            "rotate" => {
                let turn = self.number(value)?;
                style
                    .matrix
                    .within([polar(turn, 1.0), polar(turn + 90.0, 1.0)]);
            }
            "xshift" => {
                let by = self.long(value, SIZE)?;
                style.matrix.moved([by, 0.0]);
            }
            "yshift" => {
                let by = self.long(value, SIZE)?;
                style.matrix.moved([0.0, by]);
            }
            "shift" => {
                let text = value.text().trim();
                let inner = text.strip_prefix('(').and_then(|t| t.strip_suffix(')'));
                let inner = inner.ok_or_else(|| Fault::new(value.place(), OPTION))?;
                let by = self.local(
                    &value.trim().part(1..1 + inner.len()),
                    &Style {
                        matrix: Matrix::SAME,
                        ..style.clone()
                    },
                )?;
                style.matrix.moved(by);
            }
            // They change nothing here: a ground has one color, and its first one counts.
            ">" | "<" | "line cap" | "line join" | "miter limit" | "baseline" | "outer sep"
            | "outer xsep" | "outer ysep" | "text height" | "text depth" | "trim left"
            | "trim right" | "bottom color" | "right color" | "outer color" | "double distance" => {
            }
            _ => return Err(Fault::new(option.place(), OPTION)),
        }
        Ok(())
    }

    /// Where one step along an axis leads.
    fn unit(&mut self, value: &Bit, style: &Style, axis: usize) -> Result<Point, Fault> {
        let inner = value.text().strip_prefix('(');
        if let Some(inner) = inner.and_then(|t| t.strip_suffix(')')) {
            return self.local(&value.part(1..1 + inner.len()), style);
        }
        let long = self.long(value, SIZE)?;
        Ok(if axis == 0 { [long, 0.0] } else { [0.0, long] })
    }

    /// Takes what only nodes have.
    fn of_node(
        &mut self,
        style: &mut Style,
        option: &Bit,
        name: &str,
        value: &Bit,
    ) -> Result<bool, Fault> {
        let text = value.text();
        match name {
            "minimum size" => style.least = [self.long(value, SIZE)?; 2],
            "minimum width" => style.least[0] = self.long(value, SIZE)?,
            "minimum height" => style.least[1] = self.long(value, SIZE)?,
            "inner sep" => style.inner = [self.long(value, SIZE)?; 2],
            "inner xsep" => style.inner[0] = self.long(value, SIZE)?,
            "inner ysep" => style.inner[1] = self.long(value, SIZE)?,
            "text width" => {
                let wide = self.long(value, SIZE)?;
                self.check_number(value, wide > 0.0)?;
                style.wide = Some(wide);
            }
            "align" => {
                style.align = match text {
                    "left" | "flush left" | "justify" => Some(-1),
                    "right" | "flush right" => Some(1),
                    "none" => None,
                    _ => Some(0),
                }
            }
            "font" | "node font" => {
                let mut walk = Walk::new(value.clone());
                while walk.takes("\\") {
                    let word = walk.word().to_owned();
                    if word.is_empty() || !style.font.takes(&word) {
                        return Err(Fault::new(option.place(), OPTION));
                    }
                    walk.at += word.len();
                }
            }
            "anchor" => {
                let way = if text == "center" {
                    Some([0.0; 2])
                } else {
                    compass(text)
                };
                style.anchor = Some(way.ok_or_else(|| Fault::new(option.place(), OPTION))?);
            }
            "pos" => style.share = Some(self.number(value)?.clamp(0.0, 1.0)),
            "auto" => beside(style, text != "false", text == "right"),
            "label" => kept(&mut style.labels, value)?,
            "name" => style.name = Some(value.clone()),
            "at" => style.at = Some(value.clone()),
            "node distance" => {
                style.distance = self.far(value, style)?;
                style.both = value.cut(" and ").is_some();
            }
            "on grid" => style.on_grid = text != "false",
            "initial text" => style.initial_text = Some(value.clone()),
            "initial where" => style.initial = direction(text),
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Takes what says how a curve runs.
    fn of_way(&mut self, style: &mut Style, name: &str, value: &Bit) -> Result<bool, Fault> {
        let text = value.text();
        match name {
            "radius" => style.radius = self.pair_along(value, style, [0, 1])?,
            "x radius" => style.radius[0] = self.along(value, style, 0)?,
            "y radius" => style.radius[1] = self.along(value, style, 1)?,
            "start angle" => style.arc[0] = Some(self.number(value)?),
            "end angle" => style.arc[1] = Some(self.number(value)?),
            "delta angle" => style.arc[2] = Some(self.number(value)?),
            "step" => {
                let [x, y] = self.pair_along(value, style, [0, 1])?;
                style.step = [x[0], y[1]];
            }
            "xstep" => style.step[0] = self.along(value, style, 0)?[0],
            "ystep" => style.step[1] = self.along(value, style, 1)?[1],
            "domain" => {
                let (a, b) = value
                    .cut(":")
                    .ok_or_else(|| Fault::new(value.place(), "Write it as: domain=0:5"))?;
                style.domain = [self.number(&a)?, self.number(&b)?];
            }
            "samples" => {
                let count = self.number(value)?;
                self.check_number(value, (1.0..=2_000.0).contains(&count))?;
                style.samples = count as usize;
            }
            "variable" => {
                let name = text.trim_start_matches('\\');
                if name.len() > 40 {
                    return Err(Fault::new(value.place(), OPTION));
                }
                name.clone_into(&mut style.variable);
            }
            "bend left" | "bend right" => {
                let turn = self.number(value)?;
                bent(style, if name == "bend left" { turn } else { -turn });
            }
            "out" | "in" => {
                // Angles of their own end what `bend` said before.
                if style.lead.relative {
                    style.lead.ends = [None; 2];
                    style.lead.relative = false;
                }
                style.lead.ends[usize::from(name == "in")] = Some(self.number(value)?);
            }
            "looseness" => style.lead.looseness = [self.number(value)?; 2],
            "out looseness" => style.lead.looseness[0] = self.number(value)?,
            "in looseness" => style.lead.looseness[1] = self.number(value)?,
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// A distance upwards and one to the side.
    fn far(&mut self, bit: &Bit, style: &Style) -> Result<Point, Fault> {
        let [up, side] = self.pair_along(bit, style, [1, 0])?;
        Ok([up[1], side[0]])
    }

    /// `right=1cm of a`, `above=2pt` and the like.
    fn placed(&mut self, style: &mut Style, way: Point, value: &Bit) -> Result<(), Fault> {
        let text = value.text();
        let (far, of) = if let Some(of) = text.strip_prefix("of ") {
            let from = text.len() - of.len();
            (None, Some(value.part(from..text.len())))
        } else if let Some((far, of)) = value.cut(" of ") {
            (Some(far), Some(of))
        } else {
            (Some(value.clone()), None)
        };
        let far = far.filter(|far| !far.is_empty());
        let far = match far {
            // One length on a slant is the length of the slant.
            Some(far) if far.cut(" and ").is_none() && way[0] != 0.0 && way[1] != 0.0 => {
                let far = self.far(&far, style)?;
                Some(far.map(|long| long * std::f64::consts::FRAC_1_SQRT_2))
            }
            Some(far) => Some(self.far(&far, style)?),
            None => None,
        };
        style.anchor = None;
        style.placing = Some(Placing {
            way,
            far,
            of: of.map(|of| of.trim()),
            middles: false,
        });
        Ok(())
    }

    fn hue(&mut self, bit: &Bit) -> Result<Hue, Fault> {
        self.work.spend(bit.text().len(), || bit.place())?;
        self.color(bit.text().trim())
            .ok_or_else(|| Fault::new(bit.place(), COLOR))
    }

    /// A color such as `blue!20` or `red!50!black`.
    fn color(&self, text: &str) -> Option<Hue> {
        let find = |name: &str| self.colors.get(name).copied().or_else(|| named(name));
        let mut parts = text.split('!').map(str::trim);
        let mut hue = find(parts.next()?)?;
        while let Some(part) = parts.next() {
            let share = calc::plain(part).ok()?;
            let share = (share / 100.0).clamp(0.0, 1.0);
            let with = match parts.next() {
                Some(name) if !name.is_empty() => find(name)?,
                _ => Hue {
                    tone: Tone::Ground,
                    share: 1.0,
                },
            };
            hue = mixed(hue, share, with);
        }
        Some(hue)
    }

    /// `\definecolor{name}{RGB}{1,2,3}`.
    pub(super) fn define_color(&mut self, parts: &[Bit]) -> Result<(), Fault> {
        // `\colorlet{name}{blue!20}` mixes a color from others.
        if let [name, from] = parts {
            let hue = self.hue(from)?;
            self.colors.insert(name.text().trim().to_owned(), hue);
            return Ok(());
        }
        let [name, model, value] = parts else {
            return Ok(());
        };
        let (model, text) = (model.text().trim(), value.text().trim());
        let wrong = || Fault::new(value.place(), COLOR);
        let numbers: Option<Vec<f64>> = text.split(',').map(|v| v.trim().parse().ok()).collect();
        let parts = match model {
            "HTML" => {
                let all = u32::from_str_radix(text, 16).map_err(|_| wrong())?;
                [16, 8, 0].map(|by| f64::from(all >> by & 0xff) / 255.0)
            }
            "rgb" | "RGB" => {
                let all = numbers.ok_or_else(wrong)?;
                let full = if model == "RGB" { 255.0 } else { 1.0 };
                let [r, g, b] = all.try_into().map_err(|_| wrong())?;
                [r, g, b].map(|v: f64| (v / full).clamp(0.0, 1.0))
            }
            "gray" => [numbers.and_then(|n| n.first().copied()).ok_or_else(wrong)?; 3],
            _ => return Err(wrong()),
        };
        if parts.iter().any(|v| v.is_nan()) {
            return Err(wrong());
        }
        self.colors
            .insert(name.text().trim().to_owned(), Hue::nearest(parts));
        Ok(())
    }
}
