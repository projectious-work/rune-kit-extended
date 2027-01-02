//! Gamepads as data. Reading them is the work of the host.

use super::Input;

/// A button of a gamepad by its place, because its label differs between makers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum PadButton {
    /// The lower one of the four on the right: A on Xbox, a cross on PlayStation, B on Nintendo.
    South,
    /// The right one of the four.
    East,
    /// The left one of the four.
    West,
    /// The upper one of the four.
    North,
    /// The upper one at the left front.
    LeftShoulder,
    /// The upper one at the right front.
    RightShoulder,
    /// The lower one at the left front, pressed far.
    LeftTrigger,
    /// The lower one at the right front, pressed far.
    RightTrigger,
    /// The small one left of the middle.
    Select,
    /// The small one right of the middle.
    Start,
    /// The one with the sign of the maker.
    Guide,
    /// The left stick, pressed down.
    LeftStick,
    /// The right stick, pressed down.
    RightStick,
    /// Up on the cross.
    Up,
    /// Down on the cross.
    Down,
    /// Left on the cross.
    Left,
    /// Right on the cross.
    Right,
}

/// One of the two sticks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Stick {
    /// The left one.
    Left,
    /// The right one.
    Right,
}

/// One of the two triggers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Trigger {
    /// The left one.
    Left,
    /// The right one.
    Right,
}

/// Where a stick is pushed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Way {
    /// Away from the player.
    Up,
    /// Towards the player.
    Down,
    /// To the left.
    Left,
    /// To the right.
    Right,
}

/// A gamepad. One that comes back may get another number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PadId(pub u32);

/// What happened on a gamepad.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum PadEvent {
    /// It is there, with the name that its maker gave it.
    Connected(PadId, String),
    /// It is gone. Everything that it held counts as released.
    Gone(PadId),
    /// A button was pressed.
    Pressed(PadId, PadButton),
    /// A button was released.
    Released(PadId, PadButton),
    /// A stick moved: right and up from -1 to 1, as the device gives it.
    Moved(PadId, Stick, [f32; 2]),
    /// A trigger moved, from 0 to 1.
    Pulled(PadId, Trigger, f32),
}

/// What a stick gives where it should give nothing, because no stick rests exactly in its middle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DeadZone {
    /// Up to here it counts as not moved.
    pub inner: f32,
    /// From here on it counts as pushed fully.
    pub outer: f32,
}

impl Default for DeadZone {
    fn default() -> DeadZone {
        DeadZone {
            inner: 0.18,
            outer: 0.96,
        }
    }
}

impl DeadZone {
    /// The push of a stick, with a length from 0 to 1 that grows evenly between the two ends. The
    /// zone is round, so that the direction does not change. In steps of 1/127, so that it can be
    /// recorded as a command.
    pub fn apply(&self, [x, y]: [f32; 2]) -> [f32; 2] {
        let long = (x * x + y * y).sqrt();
        if !long.is_finite() || long <= self.inner.max(0.0) {
            return [0.0; 2];
        }
        let range = (self.outer - self.inner).max(0.01);
        let wanted = ((long - self.inner) / range).clamp(0.0, 1.0);
        [x, y].map(|n| (n / long * wanted * 127.0).round() / 127.0)
    }
}

/// Turns the pushes of sticks into presses and releases, for menus and for actions that know only on
/// and off. Between the two there is a gap, so that a stick at the border does not flicker.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tilts {
    held: Vec<(Stick, Way)>,
}

const PRESS: f32 = 0.55;
const RELEASE: f32 = 0.4;

impl Tilts {
    /// A stick moved. What was released comes first, then what was pressed with `true`.
    pub fn moved(&mut self, stick: Stick, [x, y]: [f32; 2]) -> Vec<(Input, bool)> {
        let pushes = [
            (Way::Left, -x),
            (Way::Right, x),
            (Way::Up, y),
            (Way::Down, -y),
        ];
        let mut changes = Vec::new();
        for (way, push) in pushes {
            let at = self.held.iter().position(|own| *own == (stick, way));
            match at {
                // A number that is none releases too.
                Some(at) if push.is_nan() || push < RELEASE => {
                    self.held.remove(at);
                    changes.insert(0, (Input::Tilt(stick, way), false));
                }
                None if push >= PRESS => {
                    self.held.push((stick, way));
                    changes.push((Input::Tilt(stick, way), true));
                }
                _ => {}
            }
        }
        changes
    }

    /// Releases everything, such as when the gamepad is gone.
    pub fn release_all(&mut self) -> Vec<Input> {
        let held = std::mem::take(&mut self.held);
        held.into_iter()
            .map(|(stick, way)| Input::Tilt(stick, way))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gdv001_a_stick_near_its_middle_gives_nothing_and_then_grows_evenly() {
        let zone = DeadZone::default();
        assert_eq!(zone.apply([0.1, -0.1]), [0.0; 2]);
        assert_eq!(zone.apply([1.0, 0.0]), [1.0, 0.0]);
        assert_eq!(zone.apply([f32::NAN, 1.0]), [0.0; 2]);
        let [x, y] = zone.apply([1.0, 1.0]);
        assert!((x - y).abs() < 1.0e-6 && (x.hypot(y) - 1.0).abs() < 0.01);
        let [half, _] = zone.apply([0.57, 0.0]);
        assert!((half - 0.5).abs() < 0.01, "{half}");
    }

    #[test]
    fn gdv002_a_stick_at_the_border_does_not_flicker() {
        let mut tilts = Tilts::default();
        let right = Input::Tilt(Stick::Left, Way::Right);
        assert_eq!(tilts.moved(Stick::Left, [0.5, 0.0]), []);
        assert_eq!(
            tilts.moved(Stick::Left, [0.6, 0.0]),
            [(right.clone(), true)]
        );
        assert_eq!(tilts.moved(Stick::Left, [0.5, 0.1]), []);
        let up = Input::Tilt(Stick::Left, Way::Up);
        let changes = tilts.moved(Stick::Left, [0.1, 0.9]);
        assert_eq!(changes, [(right, false), (up.clone(), true)]);
        assert_eq!(tilts.moved(Stick::Right, [0.0, 0.0]), []);
        assert_eq!(tilts.release_all(), [up]);
        assert_eq!(tilts.release_all(), []);
    }
}
