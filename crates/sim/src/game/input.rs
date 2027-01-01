//! Keys and buttons as actions of the game.

use std::collections::{BTreeMap, BTreeSet};

use super::pad::{PadButton, Stick, Way};
use crate::SimError;

/// The most bindings of an [`InputMap`].
pub const MAX_BINDINGS: usize = 1_000;

/// Something that a player presses.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum Input {
    /// A key by the name that the host uses, such as `ArrowUp`.
    Key(String),
    /// A button of a pointer or controller by number.
    Button(u16),
    /// A button of a gamepad by its place.
    Pad(PadButton),
    /// A stick of a gamepad that is pushed this way. [`Tilts`](super::Tilts) makes these.
    Tilt(Stick, Way),
}

impl Input {
    /// A key.
    pub fn key(name: impl Into<String>) -> Input {
        Input::Key(name.into())
    }
}

/// Which input means which action. Several inputs may mean the same one. Players can change it, and
/// the host can store it.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct InputMap<A> {
    bindings: Vec<(Input, A)>,
}

impl<A> Default for InputMap<A> {
    fn default() -> Self {
        InputMap {
            bindings: Vec::new(),
        }
    }
}

impl<A: Clone + Ord> InputMap<A> {
    /// Gives an input a meaning and returns the one it had.
    pub fn bind(&mut self, input: Input, action: A) -> Result<Option<A>, SimError> {
        if let Some((_, old)) = self.bindings.iter_mut().find(|(i, _)| *i == input) {
            return Ok(Some(std::mem::replace(old, action)));
        }
        if self.bindings.len() >= MAX_BINDINGS {
            return Err(SimError::LimitExceeded {
                what: "bindings",
                limit: MAX_BINDINGS as u64,
            });
        }
        self.bindings.push((input, action));
        Ok(None)
    }

    /// Takes the meaning of an input away and returns it.
    pub fn unbind(&mut self, input: &Input) -> Option<A> {
        let at = self.bindings.iter().position(|(i, _)| i == input)?;
        Some(self.bindings.remove(at).1)
    }

    /// The action of an input.
    pub fn action(&self, input: &Input) -> Option<&A> {
        let found = self.bindings.iter().find(|(i, _)| i == input);
        found.map(|(_, action)| action)
    }

    /// The inputs of an action, for a page of settings or a hint.
    pub fn inputs<'a>(&'a self, action: &'a A) -> impl Iterator<Item = &'a Input> {
        let same = move |(_, a): &&(Input, A)| a == action;
        self.bindings.iter().filter(same).map(|(input, _)| input)
    }
}

/// An action that began or ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActionEvent<A> {
    /// The first input of the action was pressed.
    Started(A),
    /// Its last input was released.
    Ended(A),
}

/// Turns presses and releases into actions. Maps lie on top of each other, such as a menu over the
/// game, and only the topmost counts.
#[derive(Clone, Debug)]
pub struct Controls<A> {
    base: InputMap<A>,
    above: Vec<InputMap<A>>,
    /// The inputs held for each action.
    held: BTreeMap<A, BTreeSet<Input>>,
}

impl<A: Clone + Ord> Controls<A> {
    /// Controls with one map.
    pub fn new(map: InputMap<A>) -> Controls<A> {
        Controls {
            base: map,
            above: Vec::new(),
            held: BTreeMap::new(),
        }
    }

    /// The map that counts.
    pub fn map(&self) -> &InputMap<A> {
        self.above.last().unwrap_or(&self.base)
    }

    /// Lays a map on top. All actions end, because their keys now mean something else.
    pub fn open(&mut self, map: InputMap<A>) -> Vec<ActionEvent<A>> {
        self.above.push(map);
        self.release_all()
    }

    /// Takes the topmost map off. The first map stays. All actions end.
    pub fn close(&mut self) -> Vec<ActionEvent<A>> {
        match self.above.pop() {
            Some(_) => self.release_all(),
            None => Vec::new(),
        }
    }

    /// An input was pressed. The repeats that a held key sends change nothing.
    pub fn press(&mut self, input: Input) -> Option<ActionEvent<A>> {
        let action = self.map().action(&input)?.clone();
        let inputs = self.held.entry(action.clone()).or_default();
        let first = inputs.is_empty();
        inputs.insert(input);
        first.then_some(ActionEvent::Started(action))
    }

    /// An input was released.
    pub fn release(&mut self, input: &Input) -> Option<ActionEvent<A>> {
        // By what is held, not by the map, which may have changed since the press.
        let (action, inputs) = self.held.iter_mut().find(|(_, i)| i.contains(input))?;
        inputs.remove(input);
        if !inputs.is_empty() {
            return None;
        }
        let action = action.clone();
        self.held.remove(&action);
        Some(ActionEvent::Ended(action))
    }

    /// Ends all actions. Call it when the window loses the focus, because no releases come then.
    pub fn release_all(&mut self) -> Vec<ActionEvent<A>> {
        let held = std::mem::take(&mut self.held);
        held.into_keys().map(ActionEvent::Ended).collect()
    }

    /// Whether an action goes on.
    pub fn is_held(&self, action: &A) -> bool {
        self.held.contains_key(action)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
    enum Act {
        Left,
        Jump,
        Confirm,
    }

    fn map(pairs: &[(&str, Act)]) -> InputMap<Act> {
        let mut map = InputMap::default();
        for (key, act) in pairs {
            map.bind(Input::key(*key), *act).unwrap();
        }
        map
    }

    #[test]
    fn gbl001_two_keys_of_one_action_start_and_end_it_once() {
        let mut c = Controls::new(map(&[("a", Act::Left), ("ArrowLeft", Act::Left)]));
        let started = Some(ActionEvent::Started(Act::Left));
        assert_eq!(c.press(Input::key("a")), started);
        assert_eq!(c.press(Input::key("a")), None, "a repeat");
        assert_eq!(c.press(Input::key("ArrowLeft")), None);
        assert_eq!(c.release(&Input::key("a")), None);
        assert!(c.is_held(&Act::Left));
        let ended = Some(ActionEvent::Ended(Act::Left));
        assert_eq!(c.release(&Input::key("ArrowLeft")), ended);
        assert_eq!(c.release(&Input::key("ArrowLeft")), None);
        assert_eq!(c.press(Input::Button(1)), None, "without a meaning");
    }

    #[test]
    fn gbl002_a_menu_on_top_takes_the_keys_and_ends_what_was_held() {
        let mut c = Controls::new(map(&[("Space", Act::Jump)]));
        c.press(Input::key("Space"));
        let ended = vec![ActionEvent::Ended(Act::Jump)];
        assert_eq!(c.open(map(&[("Space", Act::Confirm)])), ended);
        let confirm = Some(ActionEvent::Started(Act::Confirm));
        assert_eq!(c.press(Input::key("Space")), confirm);
        assert_eq!(c.close(), vec![ActionEvent::Ended(Act::Confirm)]);
        assert_eq!(c.close(), vec![], "the first map stays");
        assert_eq!(c.map().action(&Input::key("Space")), Some(&Act::Jump));
    }

    #[test]
    fn gbl003_a_player_changes_a_key() {
        let mut m = map(&[("a", Act::Left)]);
        let had = m.bind(Input::key("a"), Act::Jump).unwrap();
        assert_eq!(had, Some(Act::Left));
        m.bind(Input::Button(3), Act::Jump).unwrap();
        assert_eq!(m.inputs(&Act::Jump).count(), 2);
        assert_eq!(m.unbind(&Input::key("a")), Some(Act::Jump));
        assert_eq!(m.unbind(&Input::key("a")), None);
        for n in 0..MAX_BINDINGS {
            m.bind(Input::key(format!("{n}")), Act::Left).ok();
        }
        let full = m.bind(Input::key("one more"), Act::Left);
        assert_eq!(full.unwrap_err().code(), "limit_exceeded");
    }
}
