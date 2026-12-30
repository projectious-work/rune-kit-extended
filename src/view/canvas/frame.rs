//! What stands over the drawing: the frame and the handles of what is chosen, and guides.

use rune::{Color, El};
use rune_kit::Kit;

use super::camera::Camera;
use super::gesture::Doing;
use super::grip::{Around, Grip, ROOM, middle};
use super::paint::Colors;
use super::state::CanvasState;
use crate::model::canvas::{Element, Form, Guide, Object, outline, turned};
use crate::view::render::{Over, over};
use crate::view::tokens::measures;

/// How much of the color of the choice the band to choose with has.
const BAND: f32 = 0.12;

/// The corners of a box in the view, `room` around it, turned.
fn corners(Around { area, angle }: Around, camera: &Camera, room: f32) -> Vec<[f32; 2]> {
    let [cx, cy] = camera.place(middle(area));
    let [w, h] = [2, 3].map(|i| area[i] * camera.scale / 2.0 + room);
    [[-w, -h], [w, -h], [w, h], [-w, h]]
        .map(|[x, y]| turned([cx + x, cy + y], [cx, cy], angle))
        .into()
}

fn around(element: &Element) -> Around {
    Around {
        area: element.area,
        angle: element.angle,
    }
}

/// The corners of the box of an element in the view, `room` around it.
pub(super) fn boxed(element: &Element, camera: &Camera, room: f32) -> Vec<[f32; 2]> {
    corners(around(element), camera, room)
}

pub(super) fn frame(
    state: &CanvasState,
    camera: &Camera,
    colors: &Colors,
    kit: &Kit,
    key: &str,
) -> El {
    let layout = measures(kit);
    let (line, strong) = (layout.shape.line, layout.shape.line_strong);
    let chosen = colors.tokens.chosen;
    let mut all = Vec::new();
    let picked = state.picked();
    let moves = matches!(
        state.doing,
        Some(Doing::Move { moved: true, .. } | Doing::Shape { .. } | Doing::Line { .. })
    );
    // A table that the user is in shows its own frames.
    let in_table = |element: &Element| {
        state.live.as_ref() == Some(&element.id)
            && matches!(&element.form, Form::Object(o) if matches!(**o, Object::Table(_)))
    };
    let line_only = matches!(picked.as_slice(), [e] if matches!(e.form, Form::Line(_)));
    for element in &picked {
        if !line_only && !in_table(element) {
            let room = if picked.len() == 1 { ROOM } else { 0.0 };
            all.push(Over::Line(
                corners(around(element), camera, room),
                true,
                line,
                chosen,
            ));
        }
    }
    if picked.len() > 1
        && let Some(whole) = state.around()
    {
        all.push(Over::Line(corners(whole, camera, ROOM), true, line, chosen));
    }
    if !moves {
        let radius = layout.icon.small / 3.0;
        for (grip, at) in state.grips(camera) {
            let small = matches!(grip, Grip::Between(_));
            let (radius, fill): (f32, Color) = if small {
                (radius * 0.75, chosen)
            } else {
                (radius, colors.ground)
            };
            all.push(Over::Round(at, radius, fill, strong, chosen));
        }
    }
    if let Some(aim) = state.aim.as_ref().and_then(|id| state.canvas.get(id)) {
        let (points, closed) = outline(aim);
        let points = points.into_iter().map(|p| camera.place(p)).collect();
        all.push(Over::Line(points, closed, 2.0 * strong, chosen));
    }
    if let Some(Doing::Band { from, to, .. }) = &state.doing {
        let ([x0, y0], [x1, y1]) = (camera.place(*from), camera.place(*to));
        let box_ = vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
        all.push(Over::Area(box_.clone(), chosen.alpha(BAND)));
        all.push(Over::Line(box_, true, line, chosen));
    }
    for guide in &state.guides {
        let (Guide::Line(from, to) | Guide::Gap(from, to)) = guide;
        let ends = vec![camera.place(*from), camera.place(*to)];
        all.push(Over::Line(ends.clone(), false, line, colors.tokens.guide));
        if matches!(guide, Guide::Gap(..)) {
            // Short lines across the ends say that this is a distance.
            let across = if from[1] == to[1] {
                [0.0, 4.0]
            } else {
                [4.0, 0.0]
            };
            for [x, y] in ends {
                let mark = vec![
                    [x - across[0], y - across[1]],
                    [x + across[0], y + across[1]],
                ];
                all.push(Over::Line(mark, false, line, colors.tokens.guide));
            }
        }
    }
    if state.trail.len() > 1 {
        let count = state.trail.len() as f32;
        for (at, part) in state.trail.windows(2).enumerate() {
            let ends = vec![camera.place(part[0].0), camera.place(part[1].0)];
            // The trail gets thinner towards its end.
            let width = 4.0 * strong * (at + 1) as f32 / count;
            all.push(Over::Line(ends, false, width, colors.tokens.pointer));
        }
    }
    over(format!("{key}/over"), all)
}
