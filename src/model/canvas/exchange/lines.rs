//! Lines and arrows: their ends, and what they hold on to.

use serde_json::{Value, json};

use super::Losses;
use crate::model::canvas::element::{Attachment, Element, Head};
use crate::model::canvas::geometry::{middle, turned};

/// The widest such room.
const FAR: f32 = 1_000_000.0;
/// The room between an edge and an arrow where a file does not say it.
const GAP: f32 = 6.0;

/// The name of an end. The names of the ends for diagrams of tables are the older ones, which each
/// version of Excalidraw reads.
pub(super) fn head_name(head: Head) -> Option<&'static str> {
    Some(match head {
        Head::None => return None,
        Head::Arrow => "arrow",
        Head::Triangle => "triangle",
        Head::TriangleEdge => "triangle_outline",
        Head::Bar => "bar",
        Head::Dot => "circle",
        Head::Circle => "circle_outline",
        Head::Diamond => "diamond",
        Head::DiamondEdge => "diamond_outline",
        Head::One => "crowfoot_one",
        Head::Many => "crowfoot_many",
        Head::OneOrMany => "crowfoot_one_or_many",
    })
}

pub(super) fn head(value: Option<&Value>, usual: Head, losses: &mut Losses) -> Head {
    let name = match value {
        None => return usual,
        Some(Value::String(name)) => name.as_str(),
        Some(_) => return Head::None,
    };
    match name {
        "arrow" => Head::Arrow,
        "triangle" => Head::Triangle,
        "triangle_outline" => Head::TriangleEdge,
        "bar" => Head::Bar,
        "dot" | "circle" => Head::Dot,
        "circle_outline" => Head::Circle,
        "diamond" => Head::Diamond,
        "diamond_outline" => Head::DiamondEdge,
        "crowfoot_one" | "cardinality_one" => Head::One,
        "crowfoot_many" | "cardinality_many" => Head::Many,
        "crowfoot_one_or_many" | "cardinality_one_or_many" => Head::OneOrMany,
        other => {
            losses.add(other);
            match other {
                "cardinality_exactly_one" | "cardinality_zero_or_one" => Head::One,
                "cardinality_zero_or_many" => Head::Many,
                _ => Head::Arrow,
            }
        }
    }
}

/// What an end holds on to, for the older versions of Excalidraw (`focus`, `gap`) and the newer ones
/// (`fixedPoint`, `mode`).
pub(super) fn write_end(end: Option<&Attachment>) -> Value {
    let Some(end) = end else {
        return Value::Null;
    };
    json!({
        "elementId": end.to.as_str(),
        "focus": 0,
        "gap": super::write::number(end.gap),
        "fixedPoint": end.at.map(super::write::number),
        "mode": "orbit",
    })
}

/// The point that an arrow aims at whose file says only that it holds on to `element`: the one on its
/// last part that is nearest to the middle of the element.
fn aim(element: &Element, [from, to]: [[f32; 2]; 2]) -> [f32; 2] {
    let center = middle(element.area);
    let [from, to] = [from, to].map(|p| turned(p, center, -element.angle));
    let way = [to[0] - from[0], to[1] - from[1]];
    let long = way[0] * way[0] + way[1] * way[1];
    let [x, y, w, h] = element.area;
    if long <= 0.0 || w <= 0.0 || h <= 0.0 {
        return [0.5, 0.5];
    }
    let t = ((center[0] - from[0]) * way[0] + (center[1] - from[1]) * way[1]) / long;
    let share = |at: f32, start: f32, side: f32| {
        let share = (at - start) / side;
        // An arrow that points almost at the middle is meant to point at it.
        if (share - 0.5).abs() < 0.05 {
            0.5
        } else {
            share.clamp(0.0, 1.0)
        }
    };
    [
        share(from[0] + way[0] * t, x, w),
        share(from[1] + way[1] * t, y, h),
    ]
}

/// What an end holds on to. `way` is the last part of the arrow on its way there, in the drawing.
pub(super) fn read_end(value: &Value, element: &Element, way: [[f32; 2]; 2]) -> Attachment {
    let point = value.get("fixedPoint").and_then(Value::as_array);
    let point = point.and_then(|p| match p.as_slice() {
        [x, y] => Some([x.as_f64()? as f32, y.as_f64()? as f32]),
        _ => None,
    });
    // Excalidraw moves the middle a little, so that it is on one side.
    let point = point.map(|p| p.map(|v| if (v - 0.5).abs() < 0.000_2 { 0.5 } else { v }));
    let gap = value.get("gap").and_then(Value::as_f64);
    let inside = value.get("mode").and_then(Value::as_str) == Some("inside");
    Attachment {
        to: element.id.clone(),
        at: point.unwrap_or_else(|| aim(element, way)),
        gap: match gap {
            Some(gap) => (gap as f32).clamp(-FAR, FAR),
            None if inside => 0.0,
            None => GAP,
        },
    }
}
