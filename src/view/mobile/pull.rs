//! Loading again by pulling the content down.

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{El, Icon, ScrollPos, ScrollSource, Tx, col, icon, row, text};
use rune_kit::{Kit, Spinner, glyphs};

use super::shell::{MobileEvent, MobileShell, MobileShellState};
use crate::view::messages::MobileMessages;
use crate::view::tokens::{caption, measures};

/// Whether the content was pulled far enough.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Pull {
    armed: bool,
}

/// What a movement of the content does to a pull.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Nothing,
    /// The hint has to change.
    Drawn,
    /// The finger let go of content that was pulled far enough.
    Released,
}

impl Pull {
    /// Forgets that the content was pulled. Returns whether the hint has to change.
    pub(super) fn forget(&mut self) -> bool {
        std::mem::take(&mut self.armed)
    }

    /// The content stands at `offset`, moved by `source`; `far` is how far it has to be pulled.
    fn moved(&mut self, offset: f32, source: ScrollSource, far: f32) -> Step {
        match source {
            ScrollSource::Direct => {
                let armed = offset <= -far;
                if armed == self.armed {
                    return Step::Nothing;
                }
                self.armed = armed;
                Step::Drawn
            }
            ScrollSource::EdgeReturn if self.armed => {
                self.armed = false;
                Step::Released
            }
            _ => Step::Nothing,
        }
    }
}

impl<S: 'static> MobileShell<S> {
    /// The content `body` that can be pulled, below what says that it loads.
    pub(super) fn pulled(&self, state: &MobileShellState, kit: &Kit, body: El, busy: bool) -> El {
        let messages = kit.ext::<MobileMessages>();
        let far = measures(kit).size.touch;
        let (get_mut, report) = (Rc::clone(&self.get_mut), Rc::clone(&self.report));
        let placed = Rc::clone(&self.get_mut);
        // Another place, or the line that says it loads, gives the content a new box: what was
        // pulled before does not count for it.
        let body = body.on_layout_tx(move |s: &mut S, _, tx: &mut Tx| {
            if !placed(s).pull.forget() {
                tx.live_only();
            }
        });
        let body = body.always_bounce_y(true).on_scroll_offset_state(
            move |s: &mut S, at: ScrollPos, tx: &mut Tx| {
                if busy {
                    return tx.live_only();
                }
                match get_mut(s).pull.moved(at.offset[1], at.source, far) {
                    Step::Nothing => tx.live_only(),
                    Step::Drawn => {}
                    Step::Released => report(s, MobileEvent::Refresh, tx),
                }
            },
        );
        let key = format!("{}/refreshing", state.key);
        let line = busy.then(|| {
            let sign = Spinner::new().size(measures(kit).icon.regular).build(kit);
            hint(kit, sign, &messages.refreshing).key(key)
        });
        // Pulled content leaves the room at the top in which this stands.
        let release = (state.pull.armed && !busy).then(|| {
            let sign = sign(kit, &glyphs::CHEVRON_UP);
            hint(kit, sign, &messages.release)
                .key(format!("{}/release", state.key))
                .absolute(0.0, 0.0)
        });
        col()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .children(line)
            .child(body)
            .children(release)
    }
}

fn sign(kit: &Kit, sign: &'static Icon) -> El {
    icon(sign, measures(kit).icon.regular).color(kit.c.icon_muted)
}

fn hint(kit: &Kit, sign: El, words: &str) -> El {
    let layout = measures(kit);
    row()
        .role("status")
        .label(words.to_owned())
        .w_full()
        .min_h(layout.size.touch)
        .items_center()
        .justify_center()
        .gap(layout.space.related)
        .child(sign)
        .child(
            text(words.to_owned())
                .readable(kit)
                .font(caption(kit))
                .color(kit.c.text_muted),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mos020_only_content_pulled_far_enough_loads_again() {
        let mut pull = Pull::default();
        let direct = ScrollSource::Direct;
        assert_eq!(pull.moved(-20.0, direct, 44.0), Step::Nothing);
        assert_eq!(
            pull.moved(-20.0, ScrollSource::EdgeReturn, 44.0),
            Step::Nothing
        );
        assert_eq!(pull.moved(-50.0, direct, 44.0), Step::Drawn);
        assert_eq!(pull.moved(-60.0, direct, 44.0), Step::Nothing);
        // The finger goes back up: no loading.
        assert_eq!(pull.moved(-10.0, direct, 44.0), Step::Drawn);
        assert_eq!(
            pull.moved(-10.0, ScrollSource::EdgeReturn, 44.0),
            Step::Nothing
        );
        assert_eq!(pull.moved(-50.0, direct, 44.0), Step::Drawn);
        assert_eq!(
            pull.moved(-49.0, ScrollSource::EdgeReturn, 44.0),
            Step::Released
        );
        assert_eq!(
            pull.moved(-30.0, ScrollSource::EdgeReturn, 44.0),
            Step::Nothing
        );
    }
}
