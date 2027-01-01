//! Names around a circle, each beside its part.

use crate::view::charts::special::sheet::{Paint, Sheet, Voice, outward, polar};

/// The least radius of a circle with names around it; below it they stand in a list.
pub(super) const NAMED: f32 = 64.0;
/// The most radius: a larger circle says no more.
pub(super) const LARGEST: f32 = 150.0;
/// By how much a circle gets smaller until its names have room.
const LESS: f32 = 4.0;
/// The most lines of text that a name moves away from its part.
const MOVED: f32 = 3.0;

/// The lines of a name.
pub(super) type Lines = Vec<(String, Voice)>;

/// A name around the circle: its words, its place, and where its part is.
pub(super) struct Name {
    lines: Lines,
    /// `[left, top, width, height]`.
    pub(super) rect: [f32; 4],
    turn: f32,
    /// How far it had to move from its part.
    moved: f32,
}

/// How far above its place a name begins: at the top of the circle it stands above, at the bottom
/// below.
fn height_of(turn: f32, high: f32, y: f32) -> f32 {
    y - high * outward(turn)[1]
}

/// The names around a circle of this radius, each given with its width and the turn of its part;
/// `None` where one has no room.
fn around(all: &[(Lines, f32, f32)], radius: f32, sheet: &Sheet<'_>) -> Option<Vec<Name>> {
    let gaps = sheet.gaps;
    let [wide, high] = sheet.size;
    let middle = [wide / 2.0, high / 2.0];
    let away = radius + gaps.related;
    let mut names: Vec<Name> = Vec::with_capacity(all.len());
    for &(ref lines, width, turn) in all {
        let height = lines.len() as f32 * gaps.text;
        let y = height_of(turn, height, polar(middle, away, turn)[1]);
        let rect = [0.0, y, width, height];
        names.push(Name {
            lines: lines.clone(),
            rect,
            turn,
            moved: 0.0,
        });
    }
    // Each side goes from the top to the bottom, and no name stands on the one before it.
    for right in [true, false] {
        let mut side: Vec<&mut Name> = names
            .iter_mut()
            .filter(|n| (n.turn < 0.5) == right)
            .collect();
        if !right {
            side.reverse();
        }
        let step = gaps.hairline;
        let mut top = 0.0_f32;
        for name in &mut side {
            let y = name.rect[1].max(top);
            name.moved = y - name.rect[1];
            name.rect[1] = y;
            top = y + name.rect[3] + step;
        }
        let mut end = high;
        for name in side.iter_mut().rev() {
            let y = name.rect[1].min(end - name.rect[3]);
            name.moved += y - name.rect[1];
            name.rect[1] = y;
            end = y - step;
        }
        if side
            .iter()
            .any(|n| n.rect[1] < 0.0 || n.moved.abs() > MOVED * gaps.text)
        {
            return None;
        }
    }
    for name in &mut names {
        let [_, y, width, height] = name.rect;
        // The ring is this wide where the name is nearest to its middle line.
        let near = (y - middle[1]).max(middle[1] - y - height).max(0.0);
        let clear = (away * away - near * near).max(0.0).sqrt();
        let place = polar(middle, away, name.turn);
        let left = place[0] - width * outward(name.turn)[0];
        let left = match (near < away, name.turn < 0.5) {
            (true, true) => left.max(middle[0] + clear),
            (true, false) => left.min(middle[0] - clear - width),
            _ => left,
        };
        if left < 0.0 || left + width > wide {
            return None;
        }
        name.rect[0] = left;
    }
    let touch = |a: &Name, b: &Name| {
        let ([x, y, w, h], [u, v, p, q]) = (a.rect, b.rect);
        x < u + p + gaps.related && u < x + w + gaps.related && y < v + q && v < y + h
    };
    let apart = names
        .iter()
        .enumerate()
        .all(|(i, a)| names[..i].iter().all(|b| !touch(a, b)));
    apart.then_some(names)
}

/// The largest circle in the middle of the sheet whose names all have room around it. A name is
/// given in one line, in two, and with the turn of its part. `reach` is how far from the middle the
/// parts go, in radii.
pub(super) fn named_circle(
    names: &[([Lines; 2], f32)],
    reach: f32,
    sheet: &Sheet<'_>,
) -> Option<(f32, Vec<Name>)> {
    let [wide, high] = sheet.size;
    let most = ((wide.min(high) / 2.0 - sheet.gaps.hairline) / reach).min(LARGEST);
    // Names in two lines take less room beside the circle, but the eye reads one line faster.
    [0, 1].into_iter().find_map(|two| {
        let widest = |lines: &Lines| {
            let widths = lines.iter().map(|(w, v)| sheet.width(w, *v));
            widths.fold(0.0, f32::max)
        };
        let name = |(lines, turn): &([Lines; 2], f32)| {
            let width = widest(&lines[two]);
            // One that is wider than everything has no room beside any circle.
            (width <= wide).then(|| (lines[two].clone(), width, *turn))
        };
        let all: Vec<_> = names.iter().map(name).collect::<Option<_>>()?;
        let mut radius = most;
        while radius >= NAMED {
            if let Some(names) = around(&all, radius * reach, sheet) {
                return Some((radius, names));
            }
            radius -= LESS;
        }
        None
    })
}

impl Name {
    /// Writes the name, with a line to its part at `radius` where it had to move.
    pub(super) fn write(&self, middle: [f32; 2], radius: f32, sheet: &mut Sheet<'_>) {
        let gaps = sheet.gaps;
        let [left, top, width, height] = self.rect;
        let align = outward(self.turn)[0];
        for (i, (words, voice)) in self.lines.iter().enumerate() {
            let y = top + i as f32 * gaps.text;
            sheet.say(words, *voice, [left + width * align, y], [align, 0.0]);
        }
        if self.moved.abs() > gaps.text {
            let from = polar(middle, radius + gaps.hairline, self.turn);
            let side = if self.turn < 0.5 { left } else { left + width };
            let toward = if self.turn < 0.5 { -1.0 } else { 1.0 };
            let to = [side + toward * gaps.hairline, top + height / 2.0];
            sheet.line(vec![from, to], gaps.axis, Paint::Axis);
        }
    }
}
