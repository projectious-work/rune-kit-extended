//! What connects the views of an app with the painter that the host registers.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use rune::compose::EffectRegistry;

use crate::draw::ScenePainter;
use crate::draw::flat::Drawing2;
use crate::draw::land::Timing;
use crate::draw::solid::Drawing3;
use crate::land::LandTimes;

/// The mark of the effect slots that show scenes. No other painter of the host may use it.
pub const SCENE_MARK: u32 = 0x5343_4e45;

/// How many scenes keep what they show. Those that showed longest ago are dropped first.
const MAX_SLOTS: usize = 64;

/// What one slot shows.
#[derive(Clone, Debug)]
pub(crate) enum Drawing {
    Flat(Rc<Drawing2>),
    Solid(Rc<Drawing3>),
}

pub(crate) struct Slot {
    pub(crate) drawing: Drawing,
    /// Changes with every drawing.
    pub(crate) revision: u32,
    /// What the drawing was made from.
    from: u64,
    shown: u64,
}

#[derive(Default)]
pub(crate) struct Shared {
    pub(crate) slots: BTreeMap<u32, Slot>,
    names: BTreeMap<String, u32>,
    next: u32,
    clock: u64,
    installed: bool,
    /// How many drawings the GPU painted so far, for tests and measurements.
    pub(crate) painted: u64,
    /// The same for pictures of shadows.
    pub(crate) shadows: u64,
    /// How long the steps of landscapes take.
    pub(crate) timing: Rc<RefCell<Timing>>,
}

/// The handle that the host keeps in its state: it gives it to every scene view and registers its
/// painter once with [`Stage::install`].
///
/// ```no_run
/// use rune::compose::EffectRegistry;
/// use rune_kit_extended_scene::Stage;
/// # fn app() -> rune::App<()> { unimplemented!() }
/// let stage = Stage::new();
/// let mut painters = EffectRegistry::new();
/// stage.install(&mut painters);
/// // The state of the app gets `stage.clone()`.
/// app().effect_compositor(painters);
/// ```
#[derive(Clone, Default)]
pub struct Stage(pub(crate) Rc<RefCell<Shared>>);

impl std::fmt::Debug for Stage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Stage({} scenes)", self.0.borrow().slots.len())
    }
}

impl Stage {
    /// A stage without scenes.
    pub fn new() -> Stage {
        Stage::default()
    }

    /// Registers the painter of the scenes. The host gives the registry to its app.
    pub fn install(&self, painters: &mut EffectRegistry) {
        self.0.borrow_mut().installed = true;
        painters.register(SCENE_MARK, ScenePainter::new(self.clone()));
    }

    /// Whether [`Stage::install`] was called.
    pub fn is_installed(&self) -> bool {
        self.0.borrow().installed
    }

    /// How many pictures of shadows were painted anew. One that shows the same as before is not.
    pub fn shadows_painted(&self) -> u64 {
        self.0.borrow().shadows
    }

    /// How many times a scene was painted anew. A scene that did not change is not.
    pub fn painted(&self) -> u64 {
        self.0.borrow().painted
    }

    /// Measures from now on how long the graphics card works on each step of landscapes, or stops
    /// that. Every call begins anew.
    pub fn time_landscapes(&self, on: bool) {
        self.0.borrow().timing.borrow_mut().set(on);
    }

    /// What was measured since [`Stage::time_landscapes`]. Nothing where the graphics card has no
    /// clock for it, as in some browsers, and in the first frames.
    pub fn landscape_times(&self) -> Option<LandTimes> {
        self.0.borrow().timing.borrow().times()
    }

    /// Shows a drawing in the slot of the view `key` and gives the data of the slot. `make` runs
    /// only when `from`, the fingerprint of everything that the drawing needs, changed; it gets the
    /// drawing before.
    pub(crate) fn show(
        &self,
        key: &str,
        from: u64,
        make: impl FnOnce(Option<Drawing>) -> Drawing,
    ) -> [f32; 4] {
        let shared = &mut *self.0.borrow_mut();
        shared.clock += 1;
        let number = if let Some(number) = shared.names.get(key) {
            *number
        } else {
            shared.next += 1;
            shared.names.insert(key.to_owned(), shared.next);
            shared.next
        };
        let clock = shared.clock;
        let slot = match shared.slots.entry(number) {
            std::collections::btree_map::Entry::Occupied(slot) => {
                let slot = slot.into_mut();
                if slot.from != from {
                    let nothing = Drawing::Flat(Rc::default());
                    let old = std::mem::replace(&mut slot.drawing, nothing);
                    slot.drawing = make(Some(old));
                    slot.revision = slot.revision.wrapping_add(1);
                    slot.from = from;
                }
                slot
            }
            std::collections::btree_map::Entry::Vacant(place) => place.insert(Slot {
                drawing: make(None),
                revision: 0,
                from,
                shown: clock,
            }),
        };
        slot.shown = clock;
        let revision = slot.revision;
        if shared.slots.len() > MAX_SLOTS {
            let oldest = shared.slots.iter().min_by_key(|(_, slot)| slot.shown);
            if let Some(oldest) = oldest.map(|(number, _)| *number) {
                shared.slots.remove(&oldest);
                shared.names.retain(|_, number| *number != oldest);
            }
        }
        [f32::from_bits(number), f32::from_bits(revision), 0.0, 0.0]
    }

    /// The drawing and its revision for the data of a slot.
    pub(crate) fn drawing(&self, data: [f32; 4]) -> Option<(Drawing, u32)> {
        let shared = self.0.borrow();
        let slot = shared.slots.get(&data[0].to_bits())?;
        Some((slot.drawing.clone(), slot.revision))
    }
}

/// Mixes numbers into a fingerprint.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Print(u64);

impl Print {
    pub(crate) fn new() -> Print {
        Print(0xcbf2_9ce4_8422_2325)
    }

    pub(crate) fn number(mut self, number: u64) -> Print {
        for byte in number.to_le_bytes() {
            self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
        }
        self
    }

    pub(crate) fn floats(self, numbers: &[f32]) -> Print {
        let bits = |print: Print, n: &f32| print.number(u64::from(n.to_bits()));
        numbers.iter().fold(self, bits)
    }

    pub(crate) fn text(self, text: &str) -> Print {
        let bytes = |print: Print, byte: u8| print.number(u64::from(byte));
        text.bytes().fold(self.number(text.len() as u64), bytes)
    }

    pub(crate) fn end(self) -> u64 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use super::{Drawing, MAX_SLOTS, Print, Stage};
    use crate::draw::flat::Drawing2;

    fn drawing(_: Option<Drawing>) -> Drawing {
        Drawing::Flat(Rc::new(Drawing2::default()))
    }

    #[test]
    fn scv003_a_drawing_is_made_only_when_something_changed() {
        let stage = Stage::new();
        let first = stage.show("a", 1, drawing);
        let again = stage.show("a", 1, |_| unreachable!("nothing changed"));
        let bits = |data: [f32; 4]| data.map(f32::to_bits);
        assert_eq!(bits(first), bits(again));
        assert_ne!(bits(first), bits(stage.show("a", 2, drawing)));
        assert_eq!(stage.drawing(first).unwrap().1, 1);
    }

    #[test]
    fn scv003_the_scenes_that_showed_longest_ago_are_dropped() {
        let stage = Stage::new();
        let first = stage.show("first", 0, drawing);
        let kept = stage.show("kept", 0, drawing);
        for i in 0..MAX_SLOTS * 2 {
            stage.show("kept", 0, drawing);
            stage.show(&i.to_string(), 0, drawing);
        }
        assert!(stage.drawing(first).is_none());
        assert!(stage.drawing(kept).is_some());
        assert_eq!(stage.0.borrow().names.len(), MAX_SLOTS);
    }

    #[test]
    fn scv003_prints_tell_texts_apart() {
        let print = |a: &str, b: &str| Print::new().text(a).text(b).end();
        assert_ne!(print("ab", "c"), print("a", "bc"));
        assert_ne!(
            Print::new().floats(&[0.0]).end(),
            Print::new().floats(&[-0.0]).end()
        );
    }
}
