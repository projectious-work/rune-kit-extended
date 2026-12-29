//! Where the card of a step stands.

use rune::Side;

/// The room for the card.
#[derive(Clone, Copy, Debug)]
pub(super) struct Room {
    /// The width and height of the window.
    pub(super) window: [f32; 2],
    /// The width of the card, and the height that it takes with all of its words.
    pub(super) card: [f32; 2],
    /// The height below which a card is of no use, because its words have no room.
    pub(super) least: f32,
    /// The distance to the edges of the window; the target has twice of it.
    pub(super) gap: f32,
}

impl Room {
    /// The side of the target on which the card stands, and the height that it has there. `None`
    /// where the target leaves no room: the card then stands over it.
    ///
    /// The side that the step names comes first, then the one across from it. If the words fit
    /// nowhere, the highest side wins.
    pub(super) fn side(self, target: [f32; 4], wanted: Side) -> Option<(Side, f32)> {
        let [width, height] = self.window;
        let [x, y, w, h] = target;
        let away = 3.0 * self.gap;
        let high = |side: Side| {
            let (wide, high) = match side {
                Side::Top => (width, y - away),
                Side::Bottom => (width, height - y - h - away),
                Side::Left => (x - away, height - 2.0 * self.gap),
                Side::Right => (width - x - w - away, height - 2.0 * self.gap),
            };
            // A card that gets narrower beside a target would get too high.
            (wide >= self.card[0] && high >= self.least).then_some((side, high))
        };
        let across = match wanted {
            Side::Top => Side::Bottom,
            Side::Bottom => Side::Top,
            Side::Left => Side::Right,
            Side::Right => Side::Left,
        };
        let order = [
            wanted,
            across,
            Side::Bottom,
            Side::Top,
            Side::Right,
            Side::Left,
        ];
        let sides = || order.into_iter().filter_map(high);
        let fits = sides().find(|(_, high)| *high >= self.card[1]);
        fits.or_else(|| sides().max_by(|a, b| a.1.total_cmp(&b.1)))
    }
}

/// The part of `target` that is in the window.
pub(super) fn in_window([x, y, w, h]: [f32; 4], [width, height]: [f32; 2]) -> [f32; 4] {
    let (left, top) = (x.clamp(0.0, width), y.clamp(0.0, height));
    let (right, bottom) = ((x + w).clamp(0.0, width), (y + h).clamp(0.0, height));
    [left, top, right - left, bottom - top]
}

#[cfg(test)]
mod tests {
    use super::{Room, Side, in_window};

    const ROOM: Room = Room {
        window: [800.0, 600.0],
        card: [340.0, 200.0],
        least: 150.0,
        gap: 8.0,
    };

    #[test]
    fn gdt002_the_card_stands_where_the_step_says_or_where_there_is_room() {
        let target = [100.0, 100.0, 80.0, 40.0];
        let side = |target, wanted| ROOM.side(target, wanted).map(|(side, _)| side);
        assert_eq!(side(target, Side::Bottom), Some(Side::Bottom));
        assert_eq!(side(target, Side::Right), Some(Side::Right));
        assert_eq!(side(target, Side::Top), Some(Side::Bottom));
        assert_eq!(side(target, Side::Left), Some(Side::Right));
        // Neither above nor below, but beside it.
        let high = [0.0, 0.0, 200.0, 600.0];
        assert_eq!(side(high, Side::Bottom), Some(Side::Right));
        assert_eq!(side([0.0, 0.0, 800.0, 600.0], Side::Bottom), None);
    }

    #[test]
    fn gdt002_words_that_fit_nowhere_stand_on_the_highest_side() {
        let long = Room {
            card: [340.0, 2_000.0],
            ..ROOM
        };
        let found = long.side([0.0, 250.0, 800.0, 40.0], Side::Top);
        assert_eq!(found, Some((Side::Bottom, 286.0)));
    }

    #[test]
    fn gdt002_only_the_part_in_the_window_counts() {
        let window = [800.0, 600.0];
        let part = in_window([-20.0, 500.0, 100.0, 900.0], window);
        assert_eq!(part, [0.0, 500.0, 80.0, 100.0]);
        assert_eq!(
            in_window([0.0, 900.0, 50.0, 50.0], window),
            [0.0, 600.0, 50.0, 0.0]
        );
    }
}
