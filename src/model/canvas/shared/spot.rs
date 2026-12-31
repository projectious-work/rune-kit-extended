//! Where someone is on a canvas, as a value for the network of the host.

use serde_json::{Value, json};

use super::text::{NAME, Read, VERSION, name, number, root, too_long};
use crate::model::base::{Id, ModelError};

/// The most elements of which others see that someone has chosen them.
const CHOSEN: usize = 200;
/// The farthest place from the origin, in points.
const FAR: f32 = 1e8;

/// Where someone is on a canvas and what they do there, for the others.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CanvasSpot {
    /// Their pointer, a point of the drawing. `None` on a device without one.
    pub pointer: Option<[f32; 2]>,
    /// What they have chosen.
    pub chosen: Vec<Id>,
    /// Whether they write or draw at it right now.
    pub writing: bool,
    /// The part of the drawing that they see: left, top, width and height.
    pub shown: [f32; 4],
    /// How often they have called the others to where they are.
    pub calls: u64,
}

impl CanvasSpot {
    /// With as much as the others take.
    pub(crate) fn short(mut self) -> CanvasSpot {
        self.chosen.truncate(CHOSEN);
        self
    }

    /// Refuses numbers and lists that are no place on a canvas.
    ///
    /// # Errors
    ///
    /// `non_finite` or `limit_exceeded`.
    pub fn check(&self) -> Result<(), ModelError> {
        let numbers = self.pointer.iter().flatten().chain(&self.shown);
        for number in numbers {
            if !number.is_finite() {
                return Err(ModelError::NonFinite { index: 0 });
            }
            if number.abs() > FAR {
                return Err(too_long());
            }
        }
        let long = self.chosen.iter().any(|id| id.as_str().len() > NAME);
        if long || self.chosen.len() > CHOSEN {
            return Err(too_long());
        }
        Ok(())
    }
}

/// Writes where someone is.
pub fn write_spot(spot: &CanvasSpot) -> String {
    let chosen: Vec<&str> = spot.chosen.iter().map(Id::as_str).collect();
    json!({
        "canvas": VERSION,
        "pointer": spot.pointer,
        "chosen": chosen,
        "writing": spot.writing,
        "shown": spot.shown,
        "calls": spot.calls,
    })
    .to_string()
}

/// Reads what [`write_spot`] wrote.
///
/// # Errors
///
/// As [`read_message`](super::read_message).
pub fn read_spot(text: &str) -> Result<CanvasSpot, ModelError> {
    if text.len() > CHOSEN * 2 * NAME {
        return Err(too_long());
    }
    let root = root(text)?;
    let chosen = root["chosen"].as_array().ok_or(ModelError::InvalidDomain)?;
    let spot = CanvasSpot {
        pointer: match &root["pointer"] {
            Value::Null => None,
            pointer => Some(numbers(pointer)?),
        },
        chosen: chosen.iter().map(name).collect::<Read<_>>()?,
        writing: root["writing"] == true,
        shown: numbers(&root["shown"])?,
        calls: number(&root["calls"])?,
    };
    spot.check()?;
    Ok(spot)
}

fn numbers<const N: usize>(value: &Value) -> Read<[f32; N]> {
    let all = value.as_array().ok_or(ModelError::InvalidDomain)?;
    let all = all.iter().filter_map(Value::as_f64).map(|v| v as f32);
    let all: Vec<f32> = all.collect();
    all.try_into().map_err(|_| ModelError::InvalidDomain)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn cnv306_a_place_reads_back_and_a_broken_one_is_refused() {
        let spot = CanvasSpot {
            pointer: Some([1.5, -2.0]),
            chosen: vec![Id::new("a"), Id::new("b")],
            writing: true,
            shown: [0.0, 0.0, 800.0, 600.5],
            calls: 3,
        };
        let text = write_spot(&spot);
        assert_eq!(read_spot(&text), Ok(spot));
        let none = CanvasSpot::default();
        assert_eq!(read_spot(&write_spot(&none)), Ok(none));
        for (good, bad) in [
            ("1.5", "1e300"),
            ("-2.0", "\"x\""),
            ("[1.5,", "[1,1.5,"),
            ("800.0", "9e20"),
            ("\"a\"", "7"),
            ("3", "-3"),
        ] {
            assert!(text.contains(good), "{text}");
            assert!(read_spot(&text.replace(good, bad)).is_err(), "{bad}");
        }
        let many = CanvasSpot {
            chosen: vec![Id::new("a"); 201],
            ..CanvasSpot::default()
        };
        assert!(many.check().is_err() && many.short().check().is_ok());
    }
}
