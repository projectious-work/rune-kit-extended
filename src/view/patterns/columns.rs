//! The columns of the tables that the library draws itself: how wide they are, and the line between
//! two of them that the user drags (`table-columns`).

use rune::{Color, Cursor, Direction, Drag, El, Key, KeyEvent, Orientation, Phase, Tx, el, row};
use rune_kit::Kit;

use crate::view::tokens::measures;

/// The least and the most width of a column.
#[cfg(any(
    feature = "charts-base",
    feature = "data-grid-base",
    feature = "editors-base",
    feature = "planning-base"
))]
pub(in crate::view) const COLUMN: [f32; 2] = [40.0, 2_000.0];
/// How far one key moves the edge, and how far with Shift, as in the data grid.
const STEP: f32 = 16.0;
const FAR: f32 = 64.0;
/// How wide the place is where a pointer and a finger take the edge.
const REACH: f32 = 9.0;
const TOUCH: f32 = 24.0;

/// What the user does with the edge of a column.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::view) enum Resize {
    /// The column gets this width.
    To(f32),
    /// The column gets back the width that the view gives it.
    Back,
}

/// The edge at the end of a column. It stands over the end of the title, which is its parent.
pub(in crate::view) struct Edge<'a> {
    pub(in crate::view) key: String,
    /// The title of the column.
    pub(in crate::view) label: &'a str,
    /// The width that the column has now.
    pub(in crate::view) width: f32,
    pub(in crate::view) range: [f32; 2],
    /// The color of the line.
    pub(in crate::view) ink: Color,
}

impl Edge<'_> {
    /// The element. `change` gets what the user does, also while they drag.
    #[cfg(any(
        feature = "charts-base",
        feature = "data-grid-base",
        feature = "editors-base",
        feature = "planning-base"
    ))]
    pub(in crate::view) fn build<S: 'static>(
        self,
        kit: &Kit,
        change: impl Fn(&mut S, Resize, &mut Tx) + Clone + 'static,
    ) -> El {
        self.build_beyond(kit, 0.0, change)
    }

    /// The element as far behind the end of its parent, where the columns stand apart.
    pub(in crate::view) fn build_beyond<S: 'static>(
        self,
        kit: &Kit,
        beyond: f32,
        change: impl Fn(&mut S, Resize, &mut Tx) + Clone + 'static,
    ) -> El {
        let layout = measures(kit);
        let (now, [least, most]) = (self.width, self.range);
        let most = most.max(least);
        let to = move |width: f32| Resize::To(width.clamp(least, most));
        let reach = if layout.target > 0.0 { TOUCH } else { REACH };
        let line = el()
            .w(layout.shape.line)
            .h_full()
            .fill(self.ink)
            .a11y_hidden();
        let (drags, doubles, steps, ends, sets) = (
            change.clone(),
            change.clone(),
            change.clone(),
            change.clone(),
            change.clone(),
        );
        row()
            .key(self.key)
            .role("separator")
            .orientation(Orientation::Vertical)
            .label(rune::labels::label(rune::Label::ResizeColumn(self.label)))
            .description(rune::labels::label(rune::Label::ResizeColumnHint))
            .range_value(f64::from(now), f64::from(least), f64::from(most))
            .range_step(f64::from(STEP))
            .pin(None, Some(0.0), Some(-reach / 2.0 - beyond), Some(0.0))
            .w(reach)
            .justify_center()
            .cursor(Cursor::ResizeColumn)
            .focusable(true)
            .focus_ring(layout.focus_width, -layout.focus_width, kit.c.border_focus)
            .child(line)
            .on_drag(move |s: &mut S, drag: &mut Drag, tx| {
                if drag.phase == Phase::Down {
                    // This handler is made anew while the column changes.
                    drag.data = now;
                }
                let way = if drag.rtl { -drag.dx } else { drag.dx };
                if drag.cancelled() {
                    drags(s, to(drag.data), tx);
                } else if drag.phase == Phase::Move && way != 0.0 {
                    drags(s, to((drag.data + way).round()), tx);
                }
            })
            .on_double_press(rune::TxHandler::new(move |s: &mut S, tx| {
                doubles(s, Resize::Back, tx);
            }))
            .on_step(move |s: &mut S, by, tx| steps(s, to(now + by as f32 * STEP), tx))
            .on_step_limit(move |s: &mut S, end, tx| {
                ends(s, to(if end { most } else { least }), tx);
            })
            .on_set_value(move |s: &mut S, value, tx| {
                if value.is_finite() {
                    sets(s, to(value as f32), tx);
                }
            })
            .on_key(move |s: &mut S, event: &KeyEvent, tx| {
                let mods = event.mods;
                if mods.cmd || mods.ctrl || mods.alt {
                    return false;
                }
                let step = if mods.shift { FAR } else { STEP };
                let rtl = tx.key_direction() == Direction::Rtl;
                let step = if rtl { -step } else { step };
                let what = match &event.key {
                    Key::Left => to(now - step),
                    Key::Right => to(now + step),
                    Key::Home => to(least),
                    Key::Enter => Resize::Back,
                    _ => return false,
                };
                change(s, what, tx);
                true
            })
    }
}

/// The widths of the columns of a table, which its view keeps.
///
/// Until the user changes one, the columns share the room of the table. From then on each keeps the
/// width that it has, and the table scrolls sideways where they do not fit.
#[cfg(any(
    feature = "charts-base",
    feature = "editors-base",
    feature = "planning-base"
))]
#[derive(Clone, Debug, Default, PartialEq)]
pub(in crate::view) struct Widths {
    /// As the columns were laid out last.
    laid: Vec<f32>,
    /// As they stay. Empty while they share the room.
    kept: Vec<f32>,
    /// Which of them the user changed.
    own: Vec<bool>,
}

#[cfg(any(
    feature = "charts-base",
    feature = "editors-base",
    feature = "planning-base"
))]
impl Widths {
    /// The widths that the columns keep, if there are as many.
    pub(in crate::view) fn kept(&self, count: usize) -> Option<&[f32]> {
        (count > 0 && self.kept.len() == count).then_some(&self.kept)
    }

    /// The width that a column has on the screen.
    pub(in crate::view) fn now(&self, at: usize, otherwise: f32) -> f32 {
        let kept = self.kept.get(at).or_else(|| self.laid.get(at));
        kept.copied().filter(|w| *w > 0.0).unwrap_or(otherwise)
    }

    /// Takes over how wide a column was laid out. Whether that is new.
    pub(in crate::view) fn lay(&mut self, at: usize, count: usize, width: f32) -> bool {
        if self.laid.len() != count {
            self.laid = vec![0.0; count];
        }
        let Some(laid) = self.laid.get_mut(at) else {
            return false;
        };
        let moved = (*laid - width).abs() > 0.5;
        *laid = width;
        moved
    }

    /// Changes a column. `least` are the widths that the columns need at least.
    pub(in crate::view) fn change(&mut self, at: usize, what: Resize, least: &[f32]) {
        let count = least.len();
        if at >= count {
            return;
        }
        if self.kept(count).is_none() {
            if what == Resize::Back {
                return;
            }
            self.kept = (0..count).map(|i| self.now_laid(i, least[i])).collect();
            self.own = vec![false; count];
        }
        match what {
            Resize::To(width) => (self.kept[at], self.own[at]) = (width, true),
            Resize::Back => (self.kept[at], self.own[at]) = (least[at], false),
        }
        if !self.own.contains(&true) {
            self.kept.clear();
        }
    }

    fn now_laid(&self, at: usize, least: f32) -> f32 {
        let laid = self.laid.get(at).copied();
        laid.filter(|w| *w > 0.0).unwrap_or(least)
    }
}

/// The width of the names beside an axis or a grid of times, which the user can change.
#[cfg(feature = "planning-base")]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(in crate::view) struct Lead {
    own: Option<f32>,
    /// The room of the names and of what stands beside them, zero until it is laid out.
    full: f32,
}

#[cfg(feature = "planning-base")]
impl Lead {
    /// The least width of the names.
    const LEAST: f32 = 60.0;

    /// The width of the names: `otherwise` until the user changes it. At least `rest` stays for what
    /// stands beside them, also when the window got narrower since.
    pub(in crate::view) fn width(self, otherwise: f32, rest: f32) -> f32 {
        self.own.map_or(otherwise, |own| {
            own.min(self.range(otherwise, rest)[1]).max(Lead::LEAST)
        })
    }

    /// How narrow and how wide the names can get.
    pub(in crate::view) fn range(self, otherwise: f32, rest: f32) -> [f32; 2] {
        let most = if self.full > 0.0 {
            (self.full - rest).max(otherwise)
        } else {
            COLUMN[1]
        };
        [Lead::LEAST, most]
    }

    pub(in crate::view) fn lay(&mut self, full: f32) {
        self.full = full;
    }

    pub(in crate::view) fn change(&mut self, what: Resize) {
        self.own = match what {
            Resize::To(width) => Some(width),
            Resize::Back => None,
        };
    }
}

// With `planning` all parts of the module are there.
#[cfg(all(test, feature = "planning-base"))]
mod tests {
    use super::*;

    #[test]
    fn tcw001_the_others_keep_their_width_while_one_changes() {
        let mut widths = Widths::default();
        let least = [50.0, 60.0, 70.0];
        for (at, width) in [100.0, 110.0, 120.0].into_iter().enumerate() {
            assert!(widths.lay(at, 3, width));
        }
        assert_eq!(widths.kept(3), None);
        widths.change(1, Resize::To(200.0), &least);
        assert_eq!(widths.kept(3), Some(&[100.0, 200.0, 120.0][..]));
        // With another number of columns they share the room again.
        assert_eq!(widths.kept(4), None);
    }

    #[test]
    fn tcw002_the_columns_share_the_room_again_when_none_is_changed() {
        let mut widths = Widths::default();
        let least = [50.0, 60.0];
        widths.change(0, Resize::Back, &least);
        assert_eq!(widths, Widths::default());
        widths.change(0, Resize::To(90.0), &least);
        widths.change(1, Resize::To(95.0), &least);
        widths.change(0, Resize::Back, &least);
        assert_eq!(widths.kept(2), Some(&[50.0, 95.0][..]));
        widths.change(1, Resize::Back, &least);
        assert_eq!(widths.kept(2), None);
        // A column that is not there changes nothing.
        widths.change(7, Resize::To(90.0), &least);
        assert_eq!(widths.kept(2), None);
    }

    #[test]
    fn tcw003_names_leave_room_for_what_stands_beside_them() {
        let mut lead = Lead::default();
        assert_eq!(lead.width(168.0, 108.0).to_bits(), 168.0_f32.to_bits());
        lead.lay(500.0);
        lead.change(Resize::To(300.0));
        assert_eq!(lead.width(168.0, 108.0).to_bits(), 300.0_f32.to_bits());
        lead.lay(360.0);
        assert_eq!(lead.width(168.0, 108.0).to_bits(), 252.0_f32.to_bits());
        lead.change(Resize::Back);
        assert_eq!(lead.width(168.0, 108.0).to_bits(), 168.0_f32.to_bits());
    }
}
