//! What the notations have in common: how a state tells the view what to draw and what a key or a tool
//! does.

use rune::{Color, Key, TextEdit, TextStyle};
use rune_kit::Kit;

use crate::model::biology::ResidueClass;
use crate::model::plot::{MarkerShape, StrokePattern};
use crate::view::messages::{BiologyMessages, Written};
use crate::view::patterns::{Fold, ToolItem};
use crate::view::render::{Figure, measure};
use crate::view::tokens::{ArrowTip, ChartTokens, Measures, caption, measures};

/// The part of a state that all notations share.
#[derive(Clone, Debug)]
pub struct Base {
    pub(super) key: String,
    /// The size of the pane as last laid out.
    pub(super) room: [f32; 2],
    pub(super) tools: Fold,
    pub(super) query: TextEdit,
    /// Where a line of an alignment was pressed, until the finger or the button comes up.
    pub(super) held: Option<[f32; 2]>,
}

impl Base {
    pub(super) fn new(key: impl Into<String>) -> Base {
        Base {
            key: key.into(),
            room: [0.0; 2],
            tools: Fold::default(),
            query: TextEdit::new(""),
            held: None,
        }
    }
}

/// Everything that a drawing depends on besides the state.
#[derive(Clone)]
pub struct Look {
    pub(super) kit: Kit,
    pub(super) words: BiologyMessages,
    pub(super) written: Written,
    pub(super) tokens: ChartTokens,
    pub(super) layout: Measures,
    /// The size that the drawing may take.
    pub(super) room: [f32; 2],
}

impl Look {
    pub(super) fn new(kit: &Kit, base: &Base) -> Look {
        let layout = measures(kit);
        let [width, height] = base.room;
        let edge = 2.0 * layout.space.related;
        Look {
            kit: kit.clone(),
            words: kit.ext::<BiologyMessages>().into_owned(),
            written: Written::of(kit),
            tokens: kit.ext::<ChartTokens>().into_owned(),
            layout,
            // Before the first layout the pane is taken for a usual one.
            room: if width > 0.0 {
                [(width - edge).max(1.0), (height - edge).max(1.0)]
            } else {
                [layout.size.content - edge, layout.size.reading / 2.0]
            },
        }
    }

    pub(super) fn small(&self) -> TextStyle {
        caption(&self.kit)
    }

    /// The height of a line of small text.
    pub(super) fn line(&self) -> f32 {
        self.small().line_height
    }

    pub(super) fn wide(&self, text: &str) -> f32 {
        measure(&self.kit, text).0
    }

    pub(super) fn ink(&self) -> Color {
        self.kit.c.text_base
    }

    pub(super) fn quiet(&self) -> Color {
        self.kit.c.text_muted
    }

    /// What marks a selection, as in the networks and charts.
    pub(super) fn chosen(&self) -> Color {
        self.tokens.selection
    }

    /// The ground of the drawing.
    pub(super) fn ground(&self) -> Color {
        self.tokens.background
    }

    /// The color of a class of residues in full.
    pub(super) fn class(&self, class: Option<ResidueClass>) -> Color {
        let series = self.tokens.series;
        match class {
            Some(ResidueClass::Hydrophobic | ResidueClass::Cytosine) => series[0],
            Some(ResidueClass::Aromatic | ResidueClass::Guanine) => series[1],
            Some(ResidueClass::Basic | ResidueClass::Adenine) => series[2],
            Some(ResidueClass::Polar) => series[3],
            Some(ResidueClass::Acidic | ResidueClass::Thymine) => series[4],
            _ => self.tokens.label,
        }
    }

    /// A number with at most `places` decimal places, as the reader writes it.
    pub(super) fn number(&self, value: f64, places: usize) -> String {
        let text = format!("{value:.places$}");
        let text = if text.contains('.') {
            text.trim_end_matches('0').trim_end_matches('.')
        } else {
            &text
        };
        self.written.number(if text == "-0" { "0" } else { text })
    }

    /// The names of the classes with their colors.
    pub(super) fn classes(&self, classes: &[ResidueClass]) -> Vec<Entry> {
        let words = &self.words;
        let name = |class: ResidueClass| match class {
            ResidueClass::Hydrophobic => &words.class_hydrophobic,
            ResidueClass::Aromatic => &words.class_aromatic,
            ResidueClass::Basic => &words.class_basic,
            ResidueClass::Acidic => &words.class_acidic,
            ResidueClass::Polar => &words.class_polar,
            ResidueClass::Special => &words.class_special,
            ResidueClass::Adenine => &words.class_adenine,
            ResidueClass::Cytosine => &words.class_cytosine,
            ResidueClass::Guanine => &words.class_guanine,
            ResidueClass::Thymine => &words.class_thymine,
        };
        let entry = |class: &ResidueClass| Entry {
            figures: bead(self, [SIGN / 2.0; 2], SIGN, self.class(Some(*class))),
            name: name(*class).clone(),
        };
        classes.iter().map(entry).collect()
    }
}

/// The texts with the most letters. Only these are measured to find the room for all, and only once: there
/// can be thousands.
pub(super) fn longest(mut texts: Vec<String>) -> Vec<String> {
    texts.sort_by_key(|text| std::cmp::Reverse(text.chars().count()));
    texts.truncate(8);
    texts
}

/// The size of the sign of a legend.
pub(super) const SIGN: f32 = 14.0;

/// One entry of a legend: a drawing of [`SIGN`] by [`SIGN`] points and its name.
#[derive(Clone, Debug)]
pub struct Entry {
    pub(super) figures: Vec<Figure>,
    pub(super) name: String,
}

/// Where a text stands in its box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Hold {
    Left,
    Middle,
    Right,
}

/// A text at its place, `[left, top, width, height]`.
#[derive(Clone, Debug)]
pub(super) struct Words {
    pub(super) text: String,
    pub(super) at: [f32; 4],
    pub(super) hold: Hold,
    pub(super) font: TextStyle,
    pub(super) color: Color,
}

/// Something that can be selected.
#[derive(Clone, Debug)]
pub(super) struct Spot<I> {
    pub(super) at: [f32; 4],
    pub(super) item: I,
    /// The part of its key, as [`Parts::part`] gives it.
    pub(super) part: String,
    pub(super) name: String,
    pub(super) selected: bool,
    /// The width of each of the items that stand side by side in it, or 0 for one.
    pub(super) cell: f32,
}

/// What is drawn: the whole notation, or one line of it.
#[derive(Clone, Debug)]
pub struct Sheet<I> {
    pub(super) figures: Vec<Figure>,
    pub(super) words: Vec<Words>,
    pub(super) spots: Vec<Spot<I>>,
}

impl<I> Default for Sheet<I> {
    fn default() -> Sheet<I> {
        Sheet {
            figures: Vec::new(),
            words: Vec::new(),
            spots: Vec::new(),
        }
    }
}

impl<I> Sheet<I> {
    pub(super) fn line(&mut self, points: Vec<[f32; 2]>, width: f32, color: Color) {
        self.figures
            .push(Figure::Line(points, width, StrokePattern::Solid, color));
    }

    pub(super) fn rect(&mut self, at: [f32; 4], color: Color) {
        self.figures.push(Figure::Rect(at, color));
    }

    pub(super) fn text(
        &mut self,
        look: &Look,
        text: String,
        at: [f32; 4],
        hold: Hold,
        color: Color,
    ) {
        self.words.push(Words {
            text,
            at,
            hold,
            font: look.small(),
            color,
        });
    }
}

/// How large a notation is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Extent {
    /// One drawing of this size.
    Whole([f32; 2]),
    /// Lines of the same height, of which only those in view are drawn.
    Lines(usize, f32),
}

/// What a key does.
pub enum Step<I> {
    /// It selects.
    To(I),
    /// It changed what is shown.
    Changed,
}

/// What the view needs of a state. The module is private, so only this library has notations.
pub trait Parts: Sized + 'static {
    /// What can be selected.
    type Item: Clone + PartialEq + std::fmt::Debug + 'static;

    fn base(&self) -> &Base;
    fn base_mut(&mut self) -> &mut Base;
    fn chosen(&self) -> Option<Self::Item>;
    fn choose(&mut self, item: Option<Self::Item>);
    /// The buttons, switches and menus.
    fn tools(&self, look: &Look) -> Vec<ToolItem>;
    /// A tool was used. Whether it is known.
    fn turn(&mut self, tool: &str) -> bool;
    fn key(&mut self, key: &Key, look: &Look) -> Option<Step<Self::Item>>;
    fn extent(&self, look: &Look) -> Extent;
    fn sheet(&self, look: &Look, line: usize) -> Sheet<Self::Item>;
    /// The line in which an item stands.
    fn line_of(&self, item: &Self::Item, look: &Look) -> usize;
    /// The item that stands so many places after another one.
    fn after(&self, item: &Self::Item, places: usize) -> Self::Item {
        let _ = places;
        item.clone()
    }
    /// What tells the element with an item from the others.
    fn part(&self, item: &Self::Item, look: &Look) -> String;
    fn say(&self, item: &Self::Item, look: &Look) -> String;
    fn summary(&self, look: &Look) -> String;
    fn legend(&self, look: &Look) -> Vec<Entry>;
    /// The name of the search field, if there is one.
    fn search<'a>(&self, look: &'a Look) -> Option<&'a str> {
        let _ = look;
        None
    }
    /// All places where the search finds something.
    fn found(&self) -> Vec<Self::Item> {
        Vec::new()
    }
    /// What was typed is another text now.
    fn searched(&mut self) {}
}

/// A round bead: a light area with an edge in full color, on a ground that hides what is below.
pub(super) fn bead(look: &Look, at: [f32; 2], size: f32, color: Color) -> Vec<Figure> {
    let inner = size - 2.0 * look.tokens.outline_width;
    let sign = |size, color| Figure::Sign(at, size, MarkerShape::Circle, color);
    vec![
        sign(size, color),
        sign(inner, look.ground().alpha(1.0)),
        sign(inner, color.alpha(color.a * look.tokens.area_share)),
    ]
}

/// A circle as a line, or a part of it, by angles in turns from the top, clockwise.
pub(super) fn circle(at: [f32; 2], radius: f32, from: f32, to: f32) -> Vec<[f32; 2]> {
    // Pieces short enough that nobody sees them.
    let count = ((to - from).abs() * (radius * 2.0).clamp(24.0, 240.0))
        .ceil()
        .max(1.0) as usize;
    (0..=count)
        .map(|n| on_circle(at, radius, from + (to - from) * n as f32 / count as f32))
        .collect()
}

pub(super) fn on_circle(at: [f32; 2], radius: f32, turn: f32) -> [f32; 2] {
    let angle = turn * std::f32::consts::TAU;
    [at[0] + radius * angle.sin(), at[1] - radius * angle.cos()]
}

/// The end of the line of an arrow, and its head as triangles with a notch.
pub(super) fn arrow_head(from: [f32; 2], tip: [f32; 2], width: f32) -> ([f32; 2], Vec<[f32; 2]>) {
    let tip_of = ArrowTip::of(width);
    let whole = (tip[0] - from[0]).hypot(tip[1] - from[1]).max(1e-3);
    let way = [(tip[0] - from[0]) / whole, (tip[1] - from[1]) / whole];
    let back = |along: f32, side: f32| {
        [
            tip[0] - way[0] * along - way[1] * side,
            tip[1] - way[1] * along + way[0] * side,
        ]
    };
    let notch = back(tip_of.length - tip_of.notch, 0.0);
    let half = tip_of.breadth / 2.0;
    let head = vec![
        tip,
        back(tip_of.length, half),
        notch,
        tip,
        notch,
        back(tip_of.length, -half),
    ];
    (notch, head)
}
