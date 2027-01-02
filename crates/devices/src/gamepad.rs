//! Reading gamepads.

use gilrs::{Axis, Button, EventType, Gilrs};
use rune_kit_extended_sim::game::{PadButton, PadEvent, PadId, Stick, Trigger};

use crate::DeviceError;

/// The most events of one [`Gamepads::read`]. The rest comes with the next one.
const MAX_EVENTS: usize = 4_096;

/// All gamepads of the computer.
pub struct Gamepads {
    source: Gilrs,
    /// Those that were there at the start and have not been told yet.
    first: Vec<PadEvent>,
}

impl std::fmt::Debug for Gamepads {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Gamepads({})", self.source.gamepads().count())
    }
}

fn id(own: gilrs::GamepadId) -> PadId {
    PadId(u32::try_from(usize::from(own)).unwrap_or(u32::MAX))
}

fn button(own: Button) -> Option<PadButton> {
    Some(match own {
        Button::South => PadButton::South,
        Button::East => PadButton::East,
        Button::North => PadButton::North,
        Button::West => PadButton::West,
        Button::LeftTrigger => PadButton::LeftShoulder,
        Button::RightTrigger => PadButton::RightShoulder,
        Button::LeftTrigger2 => PadButton::LeftTrigger,
        Button::RightTrigger2 => PadButton::RightTrigger,
        Button::Select => PadButton::Select,
        Button::Start => PadButton::Start,
        Button::Mode => PadButton::Guide,
        Button::LeftThumb => PadButton::LeftStick,
        Button::RightThumb => PadButton::RightStick,
        Button::DPadUp => PadButton::Up,
        Button::DPadDown => PadButton::Down,
        Button::DPadLeft => PadButton::Left,
        Button::DPadRight => PadButton::Right,
        Button::C | Button::Z | Button::Unknown => return None,
    })
}

/// Whether these events say that the gamepad is there. It may have come, gone and come again.
fn is_told(events: &[PadEvent], pad: PadId) -> bool {
    let of_it = events.iter().rev().find_map(|event| match event {
        PadEvent::Connected(own, _) if *own == pad => Some(true),
        PadEvent::Gone(own) if *own == pad => Some(false),
        _ => None,
    });
    of_it.unwrap_or(false)
}

impl Gamepads {
    /// Starts to look for gamepads. Without access to them it says so, as on iOS and Android. A
    /// browser names a gamepad only after one of its buttons was pressed.
    pub fn open() -> Result<Gamepads, DeviceError> {
        let source = Gilrs::new().map_err(|_| DeviceError::Unavailable)?;
        let first = source
            .gamepads()
            .map(|(own, pad)| PadEvent::Connected(id(own), pad.name().to_owned()))
            .collect();
        Ok(Gamepads { source, first })
    }

    /// What happened since the last call, in order. Call it once in each frame; it never waits.
    pub fn read(&mut self) -> Vec<PadEvent> {
        let mut events = std::mem::take(&mut self.first);
        while events.len() < MAX_EVENTS {
            let Some(event) = self.source.next_event() else {
                break;
            };
            let pad = id(event.id);
            let gamepad = self.source.gamepad(event.id);
            let own = match event.event {
                EventType::Connected => (!is_told(&events, pad))
                    .then(|| PadEvent::Connected(pad, gamepad.name().to_owned())),
                EventType::Disconnected => Some(PadEvent::Gone(pad)),
                EventType::ButtonPressed(own, _) => {
                    button(own).map(|own| PadEvent::Pressed(pad, own))
                }
                EventType::ButtonReleased(own, _) => {
                    button(own).map(|own| PadEvent::Released(pad, own))
                }
                EventType::ButtonChanged(own, value, _) => match own {
                    Button::LeftTrigger2 => Some(PadEvent::Pulled(pad, Trigger::Left, value)),
                    Button::RightTrigger2 => Some(PadEvent::Pulled(pad, Trigger::Right, value)),
                    _ => None,
                },
                EventType::AxisChanged(axis, ..) => {
                    let both = |x, y| [gamepad.value(x), gamepad.value(y)];
                    match axis {
                        Axis::LeftStickX | Axis::LeftStickY => {
                            let at = both(Axis::LeftStickX, Axis::LeftStickY);
                            Some(PadEvent::Moved(pad, Stick::Left, at))
                        }
                        Axis::RightStickX | Axis::RightStickY => {
                            let at = both(Axis::RightStickX, Axis::RightStickY);
                            Some(PadEvent::Moved(pad, Stick::Right, at))
                        }
                        _ => None,
                    }
                }
                _ => None,
            };
            events.extend(own);
        }
        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gdv040_a_computer_without_a_gamepad_works_too() {
        // A container may or may not give access to devices. Neither may fail or wait.
        match Gamepads::open() {
            Ok(mut pads) => {
                let events = pads.read();
                assert!(events.len() < MAX_EVENTS);
            }
            Err(error) => assert_eq!(error.code(), "unavailable"),
        }
    }

    #[test]
    fn gdv040_a_gamepad_that_comes_back_is_told_again() {
        let pad = PadId(3);
        let come = || PadEvent::Connected(pad, String::new());
        assert!(!is_told(&[], pad));
        assert!(is_told(&[come()], pad));
        assert!(!is_told(&[come(), PadEvent::Gone(pad)], pad));
        assert!(is_told(
            &[
                come(),
                PadEvent::Gone(pad),
                come(),
                PadEvent::Gone(PadId(1))
            ],
            pad
        ));
    }

    #[test]
    fn gdv041_buttons_are_named_by_their_place() {
        assert_eq!(button(Button::South), Some(PadButton::South));
        assert_eq!(button(Button::LeftTrigger), Some(PadButton::LeftShoulder));
        assert_eq!(button(Button::LeftTrigger2), Some(PadButton::LeftTrigger));
        assert_eq!(button(Button::Unknown), None);
    }
}
