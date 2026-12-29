//! `Motion`: the four movements that help to follow a change (`purposeful-motion`).

use rune::{Anim, Curve, Easing, El, Transition};
use rune_kit::Kit;

use crate::view::tokens::{Design, MotionRoles};

/// Moves elements with the durations and curves of the design layer. Rune turns each movement into
/// a short fade or none while the user asks for reduced motion.
///
/// ```
/// use rune::{El, text};
/// use rune_kit_extended::{rune, rune_kit::Kit, view::patterns::Motion};
///
/// fn details(open: bool, kit: &Kit) -> El {
///     Motion::of(kit).unfold(text("Ordered on 3 May"), open)
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    roles: MotionRoles,
    rise: f32,
}

impl Motion {
    /// The movements of the design layer of `kit`.
    pub fn of(kit: &Kit) -> Motion {
        let design = kit.ext::<Design>();
        Motion {
            roles: design.motion,
            rise: design.spacing().related,
        }
    }

    fn enter(&self, seconds: f32) -> Anim {
        tween(seconds.min(self.roles.page), self.roles.enter)
    }

    fn leave(&self, seconds: f32) -> Anim {
        tween(seconds.min(self.roles.page), self.roles.leave)
    }

    /// What comes rises a little into its place and fades in; what goes fades out. The element needs
    /// a key.
    pub fn appear(&self, el: El) -> El {
        let from_below = Transition::offset(0.0, self.rise).combined(Transition::opacity());
        let movement = Transition::asymmetric(from_below, Transition::opacity());
        self.present(el, movement)
    }

    /// One content takes the place of another: a fade. Each content needs a key of its own.
    pub fn swap(&self, el: El) -> El {
        self.present(el, Transition::opacity())
    }

    fn present(&self, el: El, movement: Transition) -> El {
        el.transition(movement).transition_motion(
            self.enter(self.roles.standard),
            self.leave(self.roles.micro),
        )
    }

    /// What belongs to a line opens and closes below it. The element stays in the view while it is
    /// closed; it has no height then. If the focus can be inside it, the caller moves the focus to the
    /// control that closes it, because nothing inside can keep it.
    pub fn unfold(&self, el: El, open: bool) -> El {
        let curve = if open {
            self.enter(self.roles.expand)
        } else {
            self.leave(self.roles.expand)
        };
        let el = el.animated_height_auto(open, curve);
        // What is closed is still in the view, but nobody can reach it.
        if open { el } else { el.inert().a11y_hidden() }
    }

    /// An element that keeps its key moves from its old place to the new one.
    pub fn travel(&self, el: El) -> El {
        el.frame_motion(self.enter(self.roles.standard))
    }
}

fn tween(seconds: f32, easing: Easing) -> Anim {
    Curve::tween_proportional(seconds, easing)
}
