//! The formulas of a document: `$…$`, `$$…$$` and fences of `math` (`document-viewer@v4`).
//!
//! Rune's reader finds them and keeps their source as it was written (`RKA-042`), so `$5 to $10`
//! stays text here exactly where it does there. This module sets them and says where they stand.

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::ops::Range;
use std::rc::Rc;

use rune::{Color, El, InlineBox, Tx, col, row};
use rune_kit::markdown::{Block, Inline, Rendered, Style, Table, parse_cached_with};
use rune_kit::{FenceContext, InlineBoxItem, InlineDecorations, Kit, Markdown, MarkdownRenderers};

use super::state::{WHOLE, dialect};
use crate::model::math::{Formula, MathStyle};
use crate::view::math::{MathView, math, math_inline};

/// The most formulas that are laid out together, and the most bytes of them. Above that all stay
/// source, so that a document of a stranger does not stop the application.
const TOGETHER: usize = 2_000;
const TOGETHER_BYTES: usize = 65_536;

/// The most formulas that are kept after they were read.
const KEPT: usize = 4_096;

/// A formula in a line that is wider than its column becomes this much smaller at most; a still wider
/// one scrolls.
const SMALLEST: f32 = 0.7;

/// The step of a list or quote, in the size of the text around it. Rune does not tell it.
const STEP: f32 = 2.25;

/// A formula in a source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::view) struct Place {
    /// Its bytes in each line that it stands in: with the signs around it in a line, and only the
    /// TeX if it stands by itself.
    pub(in crate::view) parts: Vec<Range<usize>>,
    /// Whether it stands by itself.
    pub(in crate::view) display: bool,
}

impl Place {
    /// All its bytes, from the first line to the last.
    pub(super) fn range(&self) -> Range<usize> {
        let ends = self.parts.first().zip(self.parts.last());
        ends.map_or(0..0, |(first, last)| first.start..last.end)
    }
}

/// Whether a source can hold a formula.
fn may(source: &str) -> bool {
    ["$", "\\(", "\\[", "```", "~~~"]
        .iter()
        .any(|sign| source.contains(sign))
}

/// The formula between the signs of a line, and how it is set.
fn bare(source: &str) -> Option<(&str, MathStyle)> {
    let between = |open: &str, close: &str| {
        let inner = source.strip_prefix(open)?.strip_suffix(close)?;
        (!inner.trim().is_empty()).then_some(inner)
    };
    between("$$", "$$")
        .or_else(|| between("\\[", "\\]"))
        .map(|tex| (tex, MathStyle::Display))
        .or_else(|| {
            between("$", "$")
                .or_else(|| between("\\(", "\\)"))
                .map(|tex| (tex, MathStyle::Text))
        })
}

fn is_formula(style: Style) -> bool {
    matches!(style, Style::Math)
}

/// The ranges of the formulas in the text of a line, with their signs.
pub(super) fn in_line(inline: &Inline) -> impl Iterator<Item = Range<usize>> {
    let all = inline.spans.iter();
    all.filter(|(_, _, style)| is_formula(*style))
        .map(|&(from, to, _)| from as usize..to as usize)
}

/// Whether the code that begins at `start` stands between the signs of a formula, or in a fence for
/// one, and not in another one.
fn stands_alone(source: &str, start: usize) -> bool {
    let Some(before) = source.get(..start) else {
        return false;
    };
    let line_start = |text: &str| text.rfind(['\n', '\r']).map_or(0, |at| at + 1);
    let here = before[line_start(before)..].trim_end_matches([' ', '\t']);
    // `$$x$$` as a paragraph.
    if here.ends_with("$$") || here.ends_with("\\[") {
        return true;
    }
    let above = &before[..line_start(before)];
    let above = above.strip_suffix('\n').unwrap_or(above);
    let above = above.strip_suffix('\r').unwrap_or(above);
    let line = above[line_start(above)..].trim_end();
    let Some(fence) = line.rfind("```").or_else(|| line.rfind("~~~")) else {
        // Before the sign that opens a formula stand only those of lists and quotes.
        let signs = |c: char| c.is_ascii_digit() || " \t>-*+.)[]xX".contains(c);
        return matches!(line.trim_start_matches(signs), "$$" | "$" | "\\[");
    };
    let word = line[fence + 3..].trim_start();
    let word = word.split(|c: char| c.is_whitespace() || c == ',').next();
    word.is_some_and(|w| {
        ["math", "latex"]
            .iter()
            .any(|own| w.eq_ignore_ascii_case(own))
    })
}

/// One text of a document as Rune's reader numbers them.
enum Text<'a> {
    Line(&'a Inline),
    Code(&'a str),
}

fn texts<'a>(blocks: &'a [Block], out: &mut Vec<Text<'a>>) {
    for block in blocks {
        match block {
            Block::Para(inline) | Block::Heading(_, inline) => out.push(Text::Line(inline)),
            Block::Code(code) => out.push(Text::Code(code)),
            Block::Quote(inner) => texts(inner, out),
            Block::List { items, .. } => items.iter().for_each(|item| texts(item, out)),
            Block::Table(table) => out.extend(cells(table).map(Text::Line)),
            _ => {}
        }
    }
}

fn cells(table: &Table) -> impl Iterator<Item = &Inline> {
    table.head.iter().chain(table.rows.iter().flatten())
}

/// The room that Rune puts around code in the text of a line.
fn pads(inline: &Inline) -> impl Iterator<Item = Range<usize>> {
    let pads = inline.spans.iter();
    pads.filter(|(_, _, style)| matches!(style, Style::CodePad))
        .map(|&(from, to, _)| from as usize..to as usize)
}

/// The formulas of a line in its text without that room.
fn unpadded_formulas(inline: &Inline) -> impl Iterator<Item = Range<usize>> {
    let mut pads = pads(inline).peekable();
    let mut before = 0;
    in_line(inline).map(move |formula| {
        while let Some(pad) = pads.next_if(|pad| pad.end <= formula.start) {
            before += pad.len();
        }
        formula.start - before..formula.end - before
    })
}

/// The text of a line without it, as Rune gives it for a search.
fn unpadded(inline: &Inline) -> Cow<'_, str> {
    let text = inline.text.as_str();
    if pads(inline).next().is_none() {
        return Cow::Borrowed(text);
    }
    let (mut out, mut from) = (String::with_capacity(text.len()), 0);
    for pad in pads(inline) {
        out.push_str(&text[from..pad.start]);
        from = pad.end;
    }
    out.push_str(&text[from..]);
    Cow::Owned(out)
}

/// How many further texts are looked at for one of the parsed ones. Rune leaves some out.
const AHEAD: usize = 64;

/// The formulas of a source in their order.
pub(in crate::view) fn places(source: &str) -> Vec<Place> {
    let mut out = Vec::new();
    if !may(source) {
        return out;
    }
    let blocks = parse_cached_with(source, dialect());
    let mut parsed = Vec::new();
    texts(&blocks, &mut parsed);
    let rendered = Rendered::new_with(source, dialect());
    let drawn: Vec<&str> = rendered.texts().collect();
    let mut next = 0;
    for text in parsed {
        let words = match &text {
            Text::Line(inline) => unpadded(inline),
            // Rune keeps the lines of code one behind the other, without their breaks.
            Text::Code(code) => Cow::Owned(code.replace('\n', "")),
        };
        let ahead = drawn.iter().skip(next).take(AHEAD);
        let Some(at) = ahead.clone().position(|drawn| *drawn == &*words) else {
            continue;
        };
        let at = next + at;
        next = at + 1;
        let place = |range: Range<usize>| {
            let parts = rendered.source_ranges(source, at, range);
            (!parts.is_empty()).then_some(parts)
        };
        match text {
            Text::Line(inline) => out.extend(unpadded_formulas(inline).filter_map(|range| {
                Some(Place {
                    parts: place(range)?,
                    display: false,
                })
            })),
            Text::Code(_) => {
                let parts = place(0..words.len()).filter(|p| stands_alone(source, p[0].start));
                out.extend(parts.map(|parts| Place {
                    parts,
                    display: true,
                }));
            }
        }
    }
    out
}

/// Adds up formulas that are laid out together.
#[derive(Default)]
struct Count {
    formulas: usize,
    bytes: usize,
    /// Code counts too. Rune does not say which of it is a formula of its own.
    codes: bool,
}

impl Count {
    fn new(codes: bool) -> Count {
        Count {
            codes,
            ..Count::default()
        }
    }

    fn line(&mut self, inline: &Inline) {
        for range in in_line(inline) {
            self.formulas += 1;
            self.bytes += range.len();
        }
    }

    fn add(&mut self, blocks: &[Block]) {
        for block in blocks {
            match block {
                Block::Para(inline) | Block::Heading(_, inline) => self.line(inline),
                Block::Quote(inner) => self.add(inner),
                Block::List { items, .. } => items.iter().for_each(|item| self.add(item)),
                Block::Table(table) => cells(table).for_each(|cell| self.line(cell)),
                Block::Code(code) if self.codes => {
                    self.formulas += 1;
                    self.bytes += code.len();
                }
                _ => {}
            }
        }
    }

    fn is_too_much(&self) -> bool {
        self.formulas > TOGETHER || self.bytes > TOGETHER_BYTES
    }
}

/// Whether formulas that Rune lays out together would stop the application. Of a long document, and
/// of a long table in it, it builds only what is near the view.
fn too_many(blocks: &[Block], codes: bool) -> bool {
    let above = |blocks: &[Block]| {
        let mut count = Count::new(codes);
        count.add(blocks);
        count.is_too_much()
    };
    if blocks.len() <= WHOLE && !blocks.iter().any(is_long_table) {
        return above(blocks);
    }
    blocks.iter().any(|block| match block {
        Block::Table(table) if table.rows.len() > WHOLE => table.rows.chunks(WHOLE).any(|rows| {
            let mut count = Count::default();
            rows.iter().flatten().for_each(|cell| count.line(cell));
            count.is_too_much()
        }),
        block => above(std::slice::from_ref(block)),
    })
}

/// The same for those of their own, which only the source tells from code.
fn too_many_alone(source: &str) -> bool {
    let mut count = Count::default();
    for place in places(source).iter().filter(|place| place.display) {
        count.formulas += 1;
        count.bytes += place.parts.iter().map(Range::len).sum::<usize>();
    }
    count.is_too_much()
}

fn is_long_table(block: &Block) -> bool {
    matches!(block, Block::Table(table) if table.rows.len() > WHOLE)
}

/// What was read, so that each build does not read it again. `None` for what is no formula.
type Read = HashMap<(Box<str>, MathStyle), Option<Formula>>;

/// What a document knows about its formulas.
#[derive(Clone, Default)]
pub(super) struct Formulas {
    /// The host wants the source.
    pub(super) off: bool,
    /// There are more than can be set.
    crowded: bool,
    /// Whether the source can hold one.
    any: bool,
    read: Rc<RefCell<Read>>,
    /// The width of the column when it was last laid out; 0 before that.
    width: Rc<Cell<f32>>,
}

impl Formulas {
    pub(super) fn set(&mut self, source: &str, blocks: &[Block]) {
        self.any = may(source);
        self.crowded = self.any
            && (too_many(blocks, false) || (too_many(blocks, true) && too_many_alone(source)));
    }

    /// Whether formulas are set.
    pub(super) fn shown(&self) -> bool {
        self.any && !self.off && !self.crowded
    }

    fn get(read: &RefCell<Read>, tex: &str, style: MathStyle) -> Option<Formula> {
        let key = (Box::from(tex), style);
        if let Some(known) = read.borrow().get(&key) {
            return known.clone();
        }
        let formula = math(tex, style).ok();
        let mut read = read.borrow_mut();
        if read.len() >= KEPT {
            read.clear();
        }
        read.insert(key, formula.clone());
        formula
    }

    /// Sets the formulas of a document, those in the lines and with `renderers` the others.
    pub(super) fn draw(
        &self,
        text: Markdown,
        renderers: MarkdownRenderers,
        key: &str,
        kit: &Kit,
    ) -> Markdown {
        if !self.shown() {
            return text.renderers(renderers);
        }
        let (name, key, look_of) = (key.to_owned(), key.to_owned(), kit.clone());
        let read = Rc::clone(&self.read);
        let renderers = renderers.with_math(move |tex, context| {
            let formula = Formulas::get(&read, tex, MathStyle::Display)?;
            Some(alone(&formula, &key, context, &look_of))
        });
        let (read, own) = (Rc::clone(&self.read), kit.clone());
        let width = self.width.get();
        text.renderers(renderers)
            .on_inline_text_key(look(kit, width))
            .on_inline_text(move |context, words| {
                let mut out = InlineDecorations::new();
                for &(from, to, style) in context.spans() {
                    let range = from as usize..to as usize;
                    let source = is_formula(style).then(|| words.get(range.clone()));
                    let Some((tex, style)) = source.flatten().and_then(bare) else {
                        continue;
                    };
                    let Some(formula) = Formulas::get(&read, tex, style) else {
                        continue;
                    };
                    let size = context.font().size;
                    let steps = context.list_depth() + u32::from(context.in_quote());
                    let room = width - steps as f32 * STEP * size;
                    let room = if width > 0.0 {
                        room.max(size)
                    } else {
                        f32::MAX
                    };
                    let key = format!("{name}/formula/{from}");
                    let face = (size, context.color());
                    let (slot, child) = in_text(&formula, &key, face, room, &own);
                    let item = InlineBoxItem::replace(range, slot, child);
                    // The formula has a name of its own.
                    out.push_inline_box(item.a11y_exclude_replaced(true));
                }
                out
            })
    }

    /// Notes the width of the column, which bounds the formulas in its lines.
    pub(super) fn watch(&self, column: El) -> El {
        if !self.shown() {
            return column;
        }
        let known = Rc::clone(&self.width);
        column.on_layout_any(move |[_, _, width, _], tx: &mut Tx| {
            if (known.replace(width) - width).abs() <= 0.5 {
                tx.live_only();
            }
        })
    }
}

/// What the look of a formula depends on besides the text around it.
fn look(kit: &Kit, width: f32) -> u64 {
    let mut hasher = DefaultHasher::new();
    (
        kit.dark,
        kit.c.text_base,
        kit.c.border_base,
        width.to_bits(),
    )
        .hash(&mut hasher);
    hasher.finish()
}

/// A formula within a line of this size and color, no wider than `room`.
pub(in crate::view) fn in_text(
    formula: &Formula,
    key: &str,
    (size, color): (f32, Color),
    room: f32,
    kit: &Kit,
) -> (InlineBox, El) {
    let (slot, child) = math_inline(formula, size, color, kit);
    if slot.width() <= room {
        return (slot, child);
    }
    let size = size * (room / slot.width()).max(SMALLEST);
    let (slot, child) = math_inline(formula, size, color, kit);
    // What rounding adds is no reason to scroll.
    if slot.width() <= room + 0.5 {
        return (slot, child);
    }
    let baseline = slot.baseline_offset().unwrap_or(slot.height());
    let whole = child.w(slot.width()).h(slot.height()).shrink_by(0.0);
    let view = row().key(key.to_owned()).scroll_x().child(whole);
    let slot = InlineBox::new(room, slot.height()).baseline(baseline);
    (slot, view)
}

/// A formula that stands by itself, in the middle of the column.
fn alone(formula: &Formula, key: &str, context: &FenceContext<'_>, kit: &Kit) -> El {
    let view = MathView::new(formula)
        .size(kit.ty.body.size)
        .color(context.ink)
        .build(format!("{key}/formula/{}", context.index), kit);
    col()
        .w_full()
        .min_w(0.0)
        .items_center()
        .child(view.max_w_full())
}
