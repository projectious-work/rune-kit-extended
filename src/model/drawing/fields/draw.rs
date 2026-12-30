//! Puts [`BitFields`] on the sheet.

use super::super::lines::corners;
use super::super::sketch::{Anchor, Area, Ink, Paint, Picture, Sketch, Stroke, Tone, Type, Weight};
use super::{BitFields, Field, Long};

/// The least width of a bit, and up to which width a bit grows for a name.
const BIT: [f32; 2] = [20.0, 30.0];
/// How many rows show of a field that fills many.
const SHOWN: u32 = 3;
/// The most letters that stand below each other in a narrow field.
const STACKED: usize = 4;
/// Up to so many rows show a line for each bit.
const TICKED: usize = 100;
/// The most bits of all fields with a value that show their digits.
const DIGITS: u64 = 20_000;
/// How much of gray the area of a reserved field has.
const RESERVED: f32 = 0.14;

/// A piece of a field within one block of rows.
struct Chunk {
    field: usize,
    /// The bits of the field in it, from the first to the one after the last.
    bits: [u32; 2],
    /// Its columns from the left, from the first to the one after the last.
    columns: [u32; 2],
    /// The value whose digits it shows.
    digits: Option<u64>,
}

/// One or more rows of the same division, which are drawn as one.
struct Block {
    /// Its first row, counted in the order of the bits.
    first: u32,
    rows: u32,
    open: bool,
    chunks: Vec<Chunk>,
}

/// Where the name of a chunk stands.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Way {
    /// Nothing to say, or it is said elsewhere.
    None,
    Within,
    /// Letter by letter downwards, as in the documents of the Internet's protocols.
    Down,
    /// Below the row, at a line that leads there.
    Below,
}

/// The heights of one block, in points.
struct Tall {
    /// The top of the boxes and their height.
    top: f32,
    boxes: f32,
    ways: Vec<Way>,
    /// How many names stand below the row.
    below: usize,
}

fn border() -> Stroke {
    Stroke::new(Tone::Ink, Weight::Outline)
}

impl BitFields {
    fn is_open(&self, field: usize) -> bool {
        self.fields[field].long == Long::Open
    }

    /// The value of each field that shows its digits: not one with broken sides, and none if there
    /// are too many.
    fn digits(&self) -> Vec<Option<u64>> {
        let own = self.fields.iter().zip(&self.places);
        let valued = own.clone().filter(|(field, _)| field.value.is_some());
        let all: u64 = valued.map(|(_, [from, to])| u64::from(to - from)).sum();
        let shown = own.map(|(field, [from, to])| {
            let whole = to.saturating_sub(from.next_multiple_of(self.width)) / self.width;
            field.value.filter(|_| all <= DIGITS && whole <= SHOWN)
        });
        shown.collect()
    }

    /// The rows of the diagram from top to bottom.
    fn blocks(&self) -> Vec<Block> {
        let width = self.width;
        let digits = self.digits();
        let mut blocks: Vec<Block> = Vec::new();
        for (field, [from, to]) in self.places.iter().copied().enumerate() {
            let mut at = from;
            while at < to {
                let (row, column) = (at / width, at % width);
                let whole = (to - at) / width;
                let (rows, end) = if column == 0 && whole > 0 {
                    // Digits need rows of their own.
                    let rows = if digits[field].is_some() { 1 } else { whole };
                    (rows, at + rows * width)
                } else {
                    (1, to.min((row + 1) * width))
                };
                let last = if rows > 1 { width } else { end - row * width };
                let columns = if self.packet {
                    [column, last]
                } else {
                    [width - last, width - column]
                };
                let chunk = Chunk {
                    field,
                    bits: [at, end],
                    columns,
                    digits: digits[field],
                };
                match blocks.last_mut().filter(|b| b.first == row) {
                    Some(block) => block.chunks.push(chunk),
                    None => blocks.push(Block {
                        first: row,
                        rows,
                        open: rows > SHOWN || (self.is_open(field) && column == 0),
                        chunks: vec![chunk],
                    }),
                }
                at = end;
            }
        }
        if !self.packet {
            blocks.reverse();
            for block in &mut blocks {
                block.chunks.reverse();
            }
        }
        blocks
    }

    /// The name that a field shows.
    fn name(&self, field: &Field, pen: &Sketch<'_>) -> String {
        if field.reserved && field.name.is_empty() {
            pen.words("reserved", &[])
        } else {
            field.name.clone()
        }
    }

    /// The width of a bit.
    fn bit(&self, pen: &Sketch<'_>) -> f32 {
        let space = pen.spacing();
        let highest = self.places.last().map_or(0, |p| p[1]);
        let number = highest.min(if self.packet { self.width } else { u32::MAX });
        let number = pen.measure(&number.to_string(), Type::Small)[0] + space.control;
        let least = BIT[0].max(number);
        let named = self.fields.iter().zip(&self.places);
        let named = named.filter(|(field, _)| !field.reserved);
        let needs = named.map(|(field, [from, to])| {
            let wide = pen.measure(&field.name, Type::Label)[0] + 2.0 * space.control;
            wide / (to - from).min(self.width) as f32
        });
        // One long name does not stretch all other fields.
        let needs = needs.filter(|need| *need <= BIT[1]);
        needs.fold(least, f32::max)
    }

    /// Where the names of a block stand, and how high it is.
    fn tall(&self, block: &Block, bit: f32, pen: &Sketch<'_>) -> Tall {
        let space = pen.spacing();
        let line = pen.measure("0", Type::Label)[1];
        let mut content = line;
        let mut ways = Vec::with_capacity(block.chunks.len());
        for chunk in &block.chunks {
            let field = &self.fields[chunk.field];
            let name = self.name(field, pen);
            let wide = (chunk.columns[1] - chunk.columns[0]) as f32 * bit;
            let letters = name.chars().count();
            let way = if name.is_empty() {
                Way::None
            } else if pen.measure(&name, Type::Label)[0] + 2.0 * space.control <= wide {
                Way::Within
            } else if field.reserved || !self.is_largest(chunk) {
                Way::None
            } else if letters <= STACKED {
                content = content.max(letters as f32 * line * LETTER);
                Way::Down
            } else {
                Way::Below
            };
            ways.push(way);
        }
        // Narrow fields beside each other look alike, also those whose name would just fit.
        if ways.contains(&Way::Down) {
            for (chunk, way) in block.chunks.iter().zip(&mut ways) {
                let letters = self.fields[chunk.field].name.chars().count();
                let narrow = chunk.columns[1] - chunk.columns[0] == 1;
                if *way == Way::Within && narrow && letters > 1 && letters <= STACKED {
                    content = content.max(letters as f32 * line * LETTER);
                    *way = Way::Down;
                }
            }
        }
        let small = pen.measure("0", Type::Small)[1];
        let [noted, valued] = self.extras(block);
        content += small * (f32::from(u8::from(noted)) + f32::from(u8::from(valued)));
        let one = (content + space.group).max(space.node);
        let rows = if block.open && block.rows == 1 {
            2
        } else {
            block.rows.min(SHOWN)
        };
        Tall {
            top: 0.0,
            boxes: one * rows as f32,
            below: ways.iter().filter(|w| **w == Way::Below).count(),
            ways,
        }
    }

    /// Whether no other piece of the field is wider. Of equal ones it is the first.
    fn is_largest(&self, chunk: &Chunk) -> bool {
        let [from, to] = self.places[chunk.field];
        let own = chunk.bits[1] - chunk.bits[0];
        let first = (self.width - from % self.width).min(to - from);
        let largest = if to - from - first >= self.width {
            self.width
        } else {
            first.max((to - from - first) % self.width)
        };
        own >= largest && (chunk.bits[0] == from || first < largest)
    }

    /// Whether a block has notes and values.
    fn extras(&self, block: &Block) -> [bool; 2] {
        let mut chunks = block.chunks.iter();
        let noted = |c: &Chunk| !self.fields[c.field].note.is_empty();
        [
            chunks.clone().any(noted),
            chunks.any(|c| c.digits.is_some()),
        ]
    }

    /// The numbers and lines above all rows of a packet.
    fn scale(&self, bit: f32, pen: &mut Sketch<'_>) {
        let control = pen.spacing().control;
        let every = match self.width {
            0..=8 => 1,
            9..=16 => 4,
            _ => 8,
        };
        let last = self.width - 1;
        for at in 0..self.width {
            let x = (at as f32 + 0.5) * bit;
            // The last bit has its number, and another one does not come too near to it.
            let numbered = at == last || (at % every == 0 && last - at > every / 4);
            let long = if numbered { 6.0 } else { 3.0 };
            let line = [[x, -control], [x, -control - long]];
            pen.line(line, Stroke::new(Tone::Quiet, Weight::Help));
            if numbered {
                let words = at.to_string();
                let y = -control - 6.0;
                pen.text([x, y], Anchor::Above, &words, Type::Small, Tone::Quiet);
            }
        }
    }

    /// Draws the boxes of a block and what stands in them.
    fn block(&self, block: &Block, tall: &Tall, bit: f32, pen: &mut Sketch<'_>) {
        let space = pen.spacing();
        let line = pen.measure("0", Type::Label)[1];
        let small = pen.measure("0", Type::Small)[1];
        let [noted, valued] = self.extras(block);
        let foot = tall.top + tall.boxes;
        let below = small * (f32::from(u8::from(noted)) + f32::from(u8::from(valued)));
        // The names of a row stand on one line, with room for what is below them.
        let mid = tall.top + (tall.boxes - below) / 2.0;
        for (chunk, way) in block.chunks.iter().zip(&tall.ways) {
            let field = &self.fields[chunk.field];
            let [from, to] = chunk.columns.map(|c| c as f32 * bit);
            let paint = if field.reserved {
                let ink = Ink {
                    tone: Tone::Quiet,
                    share: RESERVED,
                    clear: false,
                };
                Paint {
                    fill: Some(ink),
                    outline: None,
                }
            } else {
                field.tone.map_or(Paint::full(Tone::Ground), Paint::node)
            };
            let rect = [from, tall.top, to - from, tall.boxes];
            pen.rect(rect, 0.0, paint.with(border()));
            let x = f32::midpoint(from, to);
            let name = self.name(field, pen);
            let tone = if field.reserved {
                Tone::Quiet
            } else {
                Tone::Ink
            };
            match way {
                Way::Within => {
                    let style = if field.reserved {
                        Type::Small
                    } else {
                        Type::Label
                    };
                    pen.text([x, mid], Anchor::Middle, &name, style, tone);
                }
                Way::Down => {
                    let step = line * LETTER;
                    let count = name.chars().count() as f32;
                    for (at, letter) in name.chars().enumerate() {
                        let y = mid + (at as f32 - (count - 1.0) / 2.0) * step;
                        let letter = letter.to_string();
                        pen.text([x, y], Anchor::Middle, &letter, Type::Label, tone);
                    }
                }
                Way::None | Way::Below => {}
            }
            let last = foot - space.related;
            if let Some(value) = chunk.digits {
                for at in chunk.bits[0]..chunk.bits[1] {
                    let digit = at - self.places[chunk.field][0];
                    let set = digit < 64 && value >> digit & 1 == 1;
                    let column = if self.packet {
                        chunk.columns[0] + at - chunk.bits[0]
                    } else {
                        chunk.columns[1] - 1 - (at - chunk.bits[0])
                    };
                    let at = [(column as f32 + 0.5) * bit, last - small / 2.0];
                    let words = if set { "1" } else { "0" };
                    pen.text(at, Anchor::Middle, words, Type::Code, Tone::Ink);
                }
            }
            let wide = pen.measure(&field.note, Type::Small)[0];
            // A note that has no room stays in the words for the field.
            if !field.note.is_empty() && wide + space.control <= to - from {
                let up = if valued { small } else { 0.0 };
                let at = [x, last - up - small / 2.0];
                pen.text(at, Anchor::Middle, &field.note, Type::Small, Tone::Quiet);
            }
        }
        self.names_below(block, tall, bit, pen);
    }

    /// The names that have no room in their boxes: the last one stands highest, so that no line
    /// crosses a name.
    fn names_below(&self, block: &Block, tall: &Tall, bit: f32, pen: &mut Sketch<'_>) {
        let space = pen.spacing();
        let foot = tall.top + tall.boxes;
        let step = pen.measure("0", Type::Label)[1] + space.control;
        let own = block.chunks.iter().zip(&tall.ways);
        let own = own.filter(|(_, way)| **way == Way::Below);
        for (at, (chunk, _)) in own.rev().enumerate() {
            let x = (chunk.columns[0] + chunk.columns[1]) as f32 / 2.0 * bit;
            let y = foot + step * (at as f32 + 0.75);
            let end = x + space.group * 0.75;
            let line = corners(&[[x, foot], [x, y], [end, y]], 4.0);
            pen.line(line, Stroke::new(Tone::Quiet, Weight::Line));
            let name = &self.fields[chunk.field].name;
            pen.text([end, y], Anchor::Right, name, Type::Label, Tone::Ink);
        }
    }

    /// The numbers above the ends of the fields of a register.
    fn ends(&self, block: &Block, top: f32, bit: f32, pen: &mut Sketch<'_>) {
        for chunk in &block.chunks {
            let [low, high] = [chunk.bits[0], chunk.bits[1] - 1];
            let [left, right] = chunk.columns;
            for (bits, column) in [(high, left), (low, right - 1)] {
                let x = (column as f32 + 0.5) * bit;
                let words = bits.to_string();
                pen.text([x, top], Anchor::Above, &words, Type::Small, Tone::Quiet);
                if low == high {
                    break;
                }
            }
        }
    }

    /// Two short lines across the sides of a block that show less than it is.
    fn torn(&self, tall: &Tall, bit: f32, pen: &mut Sketch<'_>) {
        let y = tall.top + tall.boxes / 2.0;
        for x in [0.0, self.width as f32 * bit] {
            let [a, b] = [-2.5, 2.5].map(|dy| [[x - 5.0, y + dy + 2.5], [x + 5.0, y + dy - 2.5]]);
            pen.shape([a[0], a[1], b[1], b[0]], Paint::full(Tone::Ground));
            let stroke = Stroke::new(Tone::Ink, Weight::Line);
            pen.line(a, stroke);
            pen.line(b, stroke);
        }
    }

    /// What there is to say about a field.
    fn say(&self, at: usize, pen: &Sketch<'_>) -> String {
        let field = &self.fields[at];
        let [from, to] = self.places[at];
        let mut said = Vec::new();
        if self.is_open(at) {
            said.push(pen.words("length varies", &[]));
        } else {
            let count = (to - from).to_string();
            let (first, last) = (from.to_string(), (to - 1).to_string());
            // Behind an open field nobody knows the place.
            if at > self.first_open() {
                said.push(pen.words("{count} bits", &[("count", &count)]));
            } else if to - from == 1 {
                said.push(pen.words("bit {from}", &[("from", &first)]));
            } else {
                let values = [("from", first.as_str()), ("to", &last), ("count", &count)];
                said.push(pen.words("bits {from} to {to}, {count} bits", &values));
            }
        }
        if !field.note.is_empty() {
            said.push(field.note.clone());
        }
        if let Some(value) = field.value {
            let hex = format!("0x{value:X}");
            let value = value.to_string();
            let values = [("value", value.as_str()), ("hex", &hex)];
            said.push(pen.words("value {value} ({hex})", &values));
        }
        said.join("; ")
    }

    /// The names at the right, those that share a row beside each other.
    fn sides(&self, blocks: &[Block], talls: &[Tall], left: f32, pen: &mut Sketch<'_>) {
        let space = pen.spacing();
        let mut taken: Vec<([f32; 2], f32)> = Vec::new();
        for group in &self.groups {
            let mut range: Option<[f32; 2]> = None;
            for (block, tall) in blocks.iter().zip(talls) {
                let within = |c: &Chunk| (group.fields[0]..=group.fields[1]).contains(&c.field);
                if block.chunks.iter().any(within) {
                    let own = [tall.top, tall.top + tall.boxes];
                    range = Some(range.map_or(own, |r| [r[0].min(own[0]), r[1].max(own[1])]));
                }
            }
            let Some([top, foot]) = range else {
                continue;
            };
            let over = taken.iter().filter(|([a, b], _)| top < *b && foot > *a);
            let x = over.map(|(_, right)| *right).fold(left, f32::max) + space.related;
            let mid = f32::midpoint(top, foot);
            let stroke = Stroke::new(Tone::Quiet, Weight::Line);
            // A brace, half by half.
            for end in [top + 1.5, foot - 1.5] {
                let half = [[x, end], [x + 5.0, end], [x + 5.0, mid], [x + 10.0, mid]];
                pen.line(corners(&half, 5.0), stroke);
            }
            let at = [x + 10.0, mid];
            let rect = pen.text(at, Anchor::Right, &group.name, Type::Label, Tone::Ink);
            taken.push(([top, foot], rect[0] + rect[2]));
        }
    }
}

/// The distance of letters below each other, as a share of the height of a line.
const LETTER: f32 = 0.8;

impl Picture for BitFields {
    fn sketch(&self, pen: &mut Sketch<'_>) {
        if self.fields.is_empty() {
            return;
        }
        let space = pen.spacing();
        let bit = self.bit(pen);
        let right = self.width as f32 * bit;
        let small = pen.measure("0", Type::Small)[1];
        let line = pen.measure("0", Type::Label)[1];
        let blocks = self.blocks();
        let numbers = small + space.control;
        let mut y = 0.0;
        let mut talls = Vec::with_capacity(blocks.len());
        for block in &blocks {
            let mut tall = self.tall(block, bit, pen);
            tall.top = y;
            let names = tall.below as f32 * (line + space.control);
            y += tall.boxes + names;
            // The rows of a packet touch each other, those of a register have numbers between them.
            y += match (self.packet, tall.below) {
                (true, 0) => 0.0,
                (true, _) => space.group,
                (false, _) => numbers + space.group,
            };
            talls.push(tall);
        }
        if self.packet {
            self.scale(bit, pen);
        }
        // The areas of the fields, piece by piece.
        let mut areas: Vec<Vec<[f32; 4]>> = vec![Vec::new(); self.fields.len()];
        let mut widest = right;
        for (block, tall) in blocks.iter().zip(&talls) {
            if !self.packet {
                self.ends(block, tall.top, bit, pen);
            }
            self.block(block, tall, bit, pen);
            if block.open {
                self.torn(tall, bit, pen);
            }
            let inner = Stroke::new(Tone::Quiet, Weight::Help);
            for (chunk, way) in block.chunks.iter().zip(&tall.ways) {
                let [from, to] = chunk.columns.map(|c| c as f32 * bit);
                areas[chunk.field].push([from, tall.top, to - from, tall.boxes]);
                if blocks.len() <= TICKED {
                    let foot = tall.top + tall.boxes;
                    for column in chunk.columns[0] + 1..chunk.columns[1] {
                        let x = column as f32 * bit;
                        pen.line([[x, foot - 4.0], [x, foot]], inner);
                    }
                }
                if *way == Way::Below {
                    let name = pen.measure(&self.fields[chunk.field].name, Type::Label)[0];
                    let end = f32::midpoint(from, to) + space.group + space.control + name;
                    widest = widest.max(end);
                }
            }
            let known = blocks.iter().take_while(|b| b.first < block.first);
            let known = !known.flat_map(|b| &b.chunks).any(|c| self.is_open(c.field));
            if self.offsets && known {
                let bytes = u64::from(block.first) * u64::from(self.width) / 8;
                let words = format!("0x{bytes:02X}");
                let at = [-space.control, tall.top + tall.boxes / 2.0];
                pen.text(at, Anchor::Left, &words, Type::Code, Tone::Quiet);
            }
        }
        self.sides(&blocks, &talls, widest, pen);
        for (at, rects) in areas.into_iter().enumerate() {
            let area = match rects.as_slice() {
                [one] => Area::Rect(*one),
                _ => Area::Region(
                    rects
                        .iter()
                        .map(|[x, y, w, h]| {
                            vec![[*x, *y], [x + w, *y], [x + w, y + h], [*x, y + h]]
                        })
                        .collect(),
                ),
            };
            let field = &self.fields[at];
            let detail = self.say(at, pen);
            pen.part(&field.id, self.name(field, pen), detail, area);
        }
        if !self.title.is_empty() {
            let half = pen.measure("0", Type::Strong)[1] / 2.0;
            let up = numbers + space.group;
            let at = [0.0, -up - half];
            pen.text(at, Anchor::Start, &self.title, Type::Strong, Tone::Ink);
        }
        let fields = self.fields.len().to_string();
        let bits = self.places.last().map_or(0, |p| p[1]).to_string();
        let mut said = if self.first_open() < self.fields.len() {
            let values = [("fields", fields.as_str())];
            pen.words("Fields: {fields}, length varies", &values)
        } else {
            let values = [("fields", fields.as_str()), ("bits", &bits)];
            pen.words("Fields: {fields}, bits: {bits}", &values)
        };
        if !self.title.is_empty() {
            said = format!("{}. {said}", self.title);
        }
        pen.summarize(said);
    }
}
