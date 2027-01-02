//! `Feed` and `Mirror`: the things near a player, sent as differences.

use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;

use crate::SimError;

/// The most things that one player sees.
pub const MAX_SHOWN: usize = 20_000;

/// How many states both ends keep: at 20 a second more than a second and a half.
const KEPT: usize = 32;

type Shown<K, V> = Arc<BTreeMap<K, V>>;

/// What changed in what a player sees since a state that the player has.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Changes<K, V> {
    /// The step of the state that this builds on; none for everything anew.
    pub base: Option<u64>,
    /// The step of the state that it leads to.
    pub tick: u64,
    /// What is new or different.
    pub shown: Vec<(K, V)>,
    /// What is no longer there.
    pub gone: Vec<K>,
}

/// What the server shows one player. It sends only the differences from the last state that the player
/// confirmed, so a lost message does no harm.
#[derive(Clone, Debug)]
pub struct Feed<K, V> {
    confirmed: Option<u64>,
    /// The confirmed state and those after it.
    states: VecDeque<(u64, Shown<K, V>)>,
}

impl<K, V> Default for Feed<K, V> {
    fn default() -> Self {
        Feed {
            confirmed: None,
            states: VecDeque::new(),
        }
    }
}

impl<K: Clone + Ord, V: Clone + PartialEq> Feed<K, V> {
    /// A feed for a player who has nothing yet.
    pub fn new() -> Feed<K, V> {
        Feed::default()
    }

    /// Everything that this player may see after the step `tick`, such as what is near. What is left out
    /// never reaches them, so nobody can look behind a wall. Of things with the same key the last one
    /// counts. Steps only go up.
    pub fn show(
        &mut self,
        tick: u64,
        things: impl IntoIterator<Item = (K, V)>,
    ) -> Result<(), SimError> {
        if self.states.back().is_some_and(|(last, _)| *last >= tick) {
            return Err(SimError::InvalidMessage {
                reason: "the steps are not in order",
            });
        }
        let mut shown = BTreeMap::new();
        for (key, value) in things {
            shown.insert(key, value);
            if shown.len() > MAX_SHOWN {
                return Err(SimError::LimitExceeded {
                    what: "things that a player sees",
                    limit: MAX_SHOWN as u64,
                });
            }
        }
        if self.states.len() >= KEPT {
            self.states.pop_front();
            let first = self.states.front().map(|(tick, _)| *tick);
            // The player fell behind what is kept, and gets everything anew.
            self.confirmed = self.confirmed.filter(|c| first.is_some_and(|f| *c >= f));
        }
        self.states.push_back((tick, Arc::new(shown)));
        Ok(())
    }

    /// What to send now: the way from what the player confirmed to the latest state.
    pub fn outgoing(&self) -> Option<Changes<K, V>> {
        let (tick, now) = self.states.back()?;
        let base = self.confirmed.and_then(|c| state(&self.states, c));
        let nothing = BTreeMap::new();
        let before = base.map_or(&nothing, |b| b);
        let changed = now.iter().filter(|(k, v)| before.get(k) != Some(v));
        let gone = before.keys().filter(|k| !now.contains_key(k));
        Some(Changes {
            base: base.and(self.confirmed),
            tick: *tick,
            shown: changed.map(|(k, v)| (k.clone(), v.clone())).collect(),
            gone: gone.cloned().collect(),
        })
    }

    /// The player has the state of this step, by [`Mirror::confirmed`]. Steps that were never shown are
    /// ignored.
    pub fn confirm(&mut self, tick: u64) {
        if self.confirmed.is_none_or(|c| tick > c) && state(&self.states, tick).is_some() {
            self.confirmed = Some(tick);
            self.states.retain(|(t, _)| *t >= tick);
        }
    }
}

fn state<K, V>(states: &VecDeque<(u64, Shown<K, V>)>, tick: u64) -> Option<&Shown<K, V>> {
    states.iter().find(|(t, _)| *t == tick).map(|(_, s)| s)
}

/// The states around a moment, by [`Mirror::around`].
#[derive(Debug)]
pub struct Around<'a, K, V> {
    /// The last state before it.
    pub before: &'a BTreeMap<K, V>,
    /// The next one.
    pub after: &'a BTreeMap<K, V>,
    /// How far it is from the one to the other, from 0 to 1.
    pub part: f32,
}

/// What a player sees of a world that only the server computes.
#[derive(Clone, Debug)]
pub struct Mirror<K, V> {
    states: VecDeque<(u64, Shown<K, V>)>,
}

impl<K, V> Default for Mirror<K, V> {
    fn default() -> Self {
        Mirror {
            states: VecDeque::new(),
        }
    }
}

impl<K: Clone + Ord, V: Clone> Mirror<K, V> {
    /// A mirror that shows nothing yet.
    pub fn new() -> Mirror<K, V> {
        Mirror::default()
    }

    /// Takes a message. Returns false for one that is old or whose base is not here; the next one will
    /// do.
    pub fn receive(&mut self, changes: Changes<K, V>) -> Result<bool, SimError> {
        let limit = SimError::LimitExceeded {
            what: "things that a player sees",
            limit: MAX_SHOWN as u64,
        };
        if changes.shown.len() > MAX_SHOWN || changes.gone.len() > MAX_SHOWN {
            return Err(limit);
        }
        if self.confirmed().is_some_and(|last| changes.tick <= last) {
            return Ok(false);
        }
        let mut next = match changes.base {
            None => BTreeMap::new(),
            Some(base) => match state(&self.states, base) {
                Some(state) => state.as_ref().clone(),
                None => return Ok(false),
            },
        };
        for key in &changes.gone {
            next.remove(key);
        }
        next.extend(changes.shown);
        if next.len() > MAX_SHOWN {
            return Err(limit);
        }
        if self.states.len() >= KEPT {
            self.states.pop_front();
        }
        self.states.push_back((changes.tick, Arc::new(next)));
        Ok(true)
    }

    /// The step of the latest state, to send to [`Feed::confirm`].
    pub fn confirmed(&self) -> Option<u64> {
        self.states.back().map(|(tick, _)| *tick)
    }

    /// The things in the latest state.
    pub fn latest(&self) -> Option<&BTreeMap<K, V>> {
        self.states.back().map(|(_, shown)| shown.as_ref())
    }

    /// The states around a moment. A view asks for a moment
    /// a little in the past, such as 6 steps before the latest, so that there is always a next state to
    /// glide to. There is none for a moment that is no number.
    pub fn around(&self, tick: f64) -> Option<Around<'_, K, V>> {
        if tick.is_nan() {
            return None;
        }
        let after = self.states.iter().position(|(t, _)| *t as f64 >= tick);
        let after = after.unwrap_or(self.states.len().checked_sub(1)?);
        let (to, next) = self.states.get(after)?;
        let (from, last) = self.states.get(after.saturating_sub(1))?;
        let way = to.saturating_sub(*from) as f64;
        let part = if way > 0.0 {
            ((tick - *from as f64) / way).clamp(0.0, 1.0)
        } else {
            1.0
        };
        Some(Around {
            before: last,
            after: next,
            part: part as f32,
        })
    }
}
