//! Looking closer without losing the whole: the part of a plane that the host shows a second time,
//! and the magnifier that a user moves over it.

use rune::{El, el};
use rune_kit::Kit;

use super::kind::{Kind, Look};
use super::sheet::{Axes, Inks, Paint, Sheet, Voice, clipped_line};
use super::state::SpecialState;
use super::words::Words;
use crate::model::chart::Detail;
use crate::view::charts::parts::beside;
use crate::view::charts::texts::Texts;
use crate::view::messages::SpecialMessages;
use crate::view::render::{clipped, figures};
use crate::view::tokens::{Design, measures};

/// The least size of the second picture, and of the first beside it.
const LEAST: [f32; 2] = [130.0, 110.0];
/// The share of the first picture beside and above the second one.
const FIRST: [f32; 2] = [0.58, 0.54];
/// The half width of the magnifier, and how much larger it shows things.
const RADIUS: f32 = 64.0;
const LARGER: f32 = 4.0;

/// The pieces of a straight line that lie on none of the texts.
fn around(line: [[f32; 2]; 2], texts: &[[f32; 4]]) -> Vec<[[f32; 2]; 2]> {
    let [a, b] = line;
    let long = (b[0] - a[0]).hypot(b[1] - a[1]).max(f32::MIN_POSITIVE);
    let along = |p: [f32; 2]| (p[0] - a[0]).hypot(p[1] - a[1]) / long;
    let mut covered: Vec<[f32; 2]> = texts
        .iter()
        .flat_map(|&rect| clipped_line(&line, rect))
        .filter_map(|piece| Some([along(*piece.first()?), along(*piece.last()?)]))
        .collect();
    covered.push([1.0, 1.0]);
    covered.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let at = |t: f32| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
    let mut free = Vec::new();
    let mut from = 0.0_f32;
    for [begin, end] in covered {
        if begin > from {
            free.push([at(from), at(begin)]);
        }
        from = from.max(end);
    }
    free
}

/// The part of a rectangle that lies in another.
fn common(a: [f32; 4], b: [f32; 4]) -> Option<[f32; 4]> {
    let (left, top) = (a[0].max(b[0]), a[1].max(b[1]));
    let right = (a[0] + a[2]).min(b[0] + b[2]);
    let end = (a[1] + a[3]).min(b[1] + b[3]);
    (right > left && end > top).then_some([left, top, right - left, end - top])
}

/// The four sides of a rectangle as one line.
fn frame([x, y, w, h]: [f32; 4]) -> Vec<[f32; 2]> {
    // From the middle of a side, so that all corners are joined alike.
    let half = x + w / 2.0;
    vec![
        [half, y],
        [x + w, y],
        [x + w, y + h],
        [x, y + h],
        [x, y],
        [half, y],
    ]
}

/// Draws a chart, and beside or below it the part that the host wants larger. Where there is no
/// room for both, the chart alone is drawn, with the frame around the part.
pub(super) fn draw(
    kind: &dyn Kind,
    look: &Look<'_>,
    detail: Option<&Detail>,
    sheet: &mut Sheet<'_>,
) {
    let Some(detail) = detail else {
        return kind.draw(look, sheet);
    };
    let [wide, high] = sheet.size;
    let gap = 2.0 * sheet.gaps.group;
    let across = wide - gap >= LEAST[0] / (1.0 - FIRST[0]) && wide > high;
    let (first, second, at) = if across {
        let own = ((wide - gap) * FIRST[0]).floor();
        ([own, high], [wide - gap - own, high], [own + gap, 0.0])
    } else {
        let gap = sheet.gaps.group;
        let own = ((high - gap) * FIRST[1]).floor();
        ([wide, own], [wide, high - gap - own], [0.0, own + gap])
    };
    let both = second[0] >= LEAST[0] && second[1] >= LEAST[1];
    let mut whole = sheet.part(if both { first } else { sheet.size });
    kind.draw(look, &mut whole);
    let Some(axes) = whole.picture.plot else {
        sheet.add(whole, [0.0, 0.0]);
        return;
    };
    sheet.picture.plot = Some(axes);
    let mut ends = detail.ends();
    let mut part = sheet.part(second);
    if both {
        if !detail.name().is_empty() {
            part.above = part.gaps.text + part.gaps.control;
        }
        let closer = Look {
            view: Some(ends),
            words: look.words,
            ..*look
        };
        kind.draw(&closer, &mut part);
        if let Some(axes) = part.picture.plot {
            // With equal axes more is shown than was asked for.
            ends = axes.ends();
            let room = second[0] - axes.rect[0];
            let name = part.fitted(detail.name(), Voice::Strong, room);
            part.say(&name, Voice::Strong, [axes.rect[0], 0.0], [0.0, 0.0]);
        }
    }
    let larger = part.picture.plot.filter(|_| both).map(|axes| {
        let mut axes = axes;
        axes.rect[0] += at[0];
        axes.rect[1] += at[1];
        axes
    });
    sheet.add(whole, [0.0, 0.0]);
    if both {
        sheet.add(part, at);
    }
    sheet.picture.part = larger;
    mark(axes, ends, larger, across, sheet);
}

/// The frames around the part and around its larger picture, and the lines that join them.
fn mark(
    axes: Axes,
    [x, y]: [[f64; 2]; 2],
    larger: Option<Axes>,
    across: bool,
    sheet: &mut Sheet<'_>,
) {
    let gaps = sheet.gaps;
    let [left, top] = [axes.x(x[0]), axes.y(y[1])];
    let source = [left, top, axes.x(x[1]) - left, axes.y(y[0]) - top];
    // The user may have moved the part out of view.
    let source = common(source, axes.rect);
    if let Some((source, larger)) = source.zip(larger) {
        let [x, y, w, h] = source;
        let [u, v, p, _] = larger.rect;
        let joints = if across {
            let far = v + larger.rect[3];
            [[[x + w, y], [u, v]], [[x + w, y + h], [u, far]]]
        } else {
            [[[x, y + h], [u, v]], [[x + w, y + h], [u + p, v]]]
        };
        let air = gaps.control;
        let roomy = |[x, y, w, h]: [f32; 4]| [x - air, y, w + 2.0 * air, h];
        let texts: Vec<[f32; 4]> = sheet
            .picture
            .captions
            .iter()
            .map(|c| roomy(c.rect))
            .collect();
        // On the axis, a line would look like the axis going on through the gap.
        let base = axes.rect[1] + axes.rect[3];
        let on_axis = |line: &[[f32; 2]; 2]| line.iter().all(|end| (end[1] - base).abs() < 1.0);
        let joints = joints.into_iter().filter(|line| !on_axis(line));
        for piece in joints.flat_map(|line| around(line, &texts)) {
            sheet.line(piece.to_vec(), gaps.axis, Paint::Axis);
        }
    }
    for rect in source.into_iter().chain(larger.map(|l| l.rect)) {
        sheet.line(frame(rect), gaps.strong, Paint::Axis);
    }
}

impl SpecialState {
    /// Whether the magnifier is on, which shows what is at the pointer or the current item larger.
    pub fn magnifies(&self) -> bool {
        self.glass
    }

    /// Turns the magnifier on or off. Whether the chart has one: it zooms.
    pub fn set_magnifier(&mut self, on: bool) -> bool {
        let there = self.kind().home().is_some();
        self.glass = on && there;
        self.let_go(false);
        there
    }

    /// The place that the magnifier shows: the pointer, the current item, or the middle.
    fn looked_at(&self) -> Option<([f32; 2], Axes)> {
        let picture = self.drawn()?;
        let axes = picture.plot?;
        let [left, top, wide, high] = axes.rect;
        let current = || self.current.and_then(|item| picture.anchor(item));
        let at = self.pointer.or_else(current);
        let at = at.unwrap_or([left + wide / 2.0, top + high / 2.0]);
        let axes = picture.axes_at(at).filter(|axes| axes.holds(at))?;
        Some((at, axes))
    }
}

/// Where the magnifier stands and what it shows, as the middle of its circle and its radius.
struct Glass {
    middle: [f32; 2],
    radius: f32,
}

impl Glass {
    fn of(state: &SpecialState, at: [f32; 2], kit: &Kit) -> Glass {
        let [wide, high] = state.area;
        let radius = RADIUS.min(wide / 3.0).min(high / 3.0);
        // A finger covers what is below it, so there the circle stands above.
        let finger = measures(kit).target;
        let lifted = if finger > 0.0 && state.pointer.is_some() {
            radius + finger / 2.0
        } else {
            0.0
        };
        // Whole at the edges too, where the place is not in the middle of the circle on the chart,
        // but still in the middle of what it shows.
        let inside = |v: f32, long: f32| v.clamp(radius, (long - radius).max(radius));
        Glass {
            middle: [inside(at[0], wide), inside(at[1] - lifted, high)],
            radius,
        }
    }
}

/// The magnifier over the chart: a circle in which the data are drawn again, four times as large.
/// Lines and signs keep their size, so that what lay on each other comes apart.
pub(super) fn magnifier(state: &SpecialState, kit: &Kit) -> Option<El> {
    if !state.glass || state.shows_table() || state.grip.is_some_and(|g| g.moved) {
        return None;
    }
    let (at, axes) = state.looked_at()?;
    let Glass { middle, radius } = Glass::of(state, at, kit);
    let reach = radius / LARGER;
    let [left, end] = axes.value([at[0] - reach, at[1] + reach]);
    let [right, top] = axes.value([at[0] + reach, at[1] - reach]);
    let texts = Texts::<SpecialMessages>::of(kit);
    let look = state.look(&texts);
    let mut sheet = Sheet::new(kit, [2.0 * radius; 2]);
    sheet.bare = true;
    let closer = Look {
        view: Some([[left, right], [end, top]]),
        words: Words { ..look.words },
        ..look
    };
    state.kind().draw(&closer, &mut sheet);
    let inks = Inks::of(kit);
    // A small cross says which place it is, also where nothing is drawn.
    let arm = sheet.gaps.control;
    for [dx, dy] in [[arm, 0.0], [0.0, arm]] {
        let ends = [[radius - dx, radius - dy], [radius + dx, radius + dy]];
        sheet.line(ends.to_vec(), sheet.gaps.axis, Paint::Axis);
    }
    let marks = sheet.finish().marks;
    let drawn = marks.iter().map(|m| m.figure(&inks)).collect();
    let edge = 2.0 * measures(kit).shape.line;
    let key = format!("{}/magnifier", state.key);
    let [_, _, floating, _] = kit.ext::<Design>().level.clone();
    let circle = el()
        .absolute(middle[0] - radius, middle[1] - radius)
        .size(2.0 * radius, 2.0 * radius)
        .radius(radius)
        .fill(inks.color(Paint::Ground))
        .key(key.clone())
        .a11y_hidden();
    let circle = floating.shadow.into_iter().fold(circle, El::box_shadow);
    let inside = clipped(
        el().absolute(0.0, 0.0).size(2.0 * radius, 2.0 * radius),
        radius,
    );
    let ring = el()
        .absolute(0.0, 0.0)
        .size(2.0 * radius, 2.0 * radius)
        .radius(radius)
        .border(edge, inks.color(Paint::Text));
    Some(
        circle
            .child(inside.child(figures(format!("{key}/marks"), drawn)))
            .child(ring),
    )
}

/// Where a readout of `size` goes: beside its place and, while the magnifier is on, beside that.
pub(super) fn readout_place(
    state: &SpecialState,
    kit: &Kit,
    at: [f32; 2],
    size: [f32; 2],
) -> [f32; 2] {
    let start = [measures(kit).ring(); 2];
    let shown = state.glass && state.looked_at().is_some();
    if !shown {
        return beside(state.plot_box, start, kit, at, size);
    }
    let Glass { middle, radius } = Glass::of(state, at, kit);
    let right = beside(
        state.plot_box,
        start,
        kit,
        [middle[0] + radius, at[1]],
        size,
    );
    if right[0] >= start[0] + middle[0] + radius {
        return right;
    }
    let left = beside(
        state.plot_box,
        start,
        kit,
        [middle[0] - radius, at[1]],
        size,
    );
    if left[0] + size[0] <= start[0] + middle[0] - radius {
        return left;
    }
    // On a phone neither side has room, but above or below the circle there is some.
    let below = start[1] + middle[1] + radius + measures(kit).space.related;
    let above = start[1] + middle[1] - radius - measures(kit).space.related - size[1];
    let fits = below + size[1] <= state.plot_box[1] || above < 0.0;
    let y = if fits { below } else { above };
    let x = (start[0] + at[0] - size[0] / 2.0).clamp(0.0, (state.plot_box[0] - size[0]).max(0.0));
    [x, y.min((state.plot_box[1] - size[1]).max(0.0))]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tal_a_line_leaves_out_the_texts_on_its_way() {
        let line = [[0.0, 5.0], [100.0, 5.0]];
        let free = around(line, &[[20.0, 0.0, 10.0, 10.0], [25.0, 0.0, 15.0, 10.0]]);
        assert_eq!(
            free,
            [[[0.0, 5.0], [20.0, 5.0]], [[40.0, 5.0], [100.0, 5.0]]]
        );
        assert_eq!(around(line, &[]), [line]);
        assert!(around(line, &[[-1.0, 0.0, 200.0, 10.0]]).is_empty());
    }

    #[test]
    fn tal_a_part_out_of_view_has_no_frame() {
        let plot = [0.0, 0.0, 10.0, 10.0];
        assert_eq!(
            common([8.0, 8.0, 5.0, 5.0], plot),
            Some([8.0, 8.0, 2.0, 2.0])
        );
        assert_eq!(common([12.0, 0.0, 5.0, 5.0], plot), None);
    }
}
