//! What both views share: the steps of zoom and pan, their keys and buttons, and the pane.

use rune::{El, Key, KeyEvent, Tx, TxHandler, row, text};
use rune_kit::zoom_pan::{
    DEFAULT_MAX_SCALE, ZOOM_STEP, ZoomPan, ZoomPanKeyAction, decode_zoom_pan_key,
};
use rune_kit::{Button, IconButton, Kit, glyphs};

use crate::view::messages::{Messages, fill};
use crate::view::tokens::{caption, measures};

/// The smallest scale: low enough to fit a long diagram, high enough to bound what a graph builds.
pub(super) const MIN_SCALE: f32 = 0.05;
/// The largest scale.
pub(super) const MAX_SCALE: f32 = DEFAULT_MAX_SCALE;

/// One step of zoom or pan.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Move {
    ZoomIn,
    ZoomOut,
    Fit,
    Natural,
    /// Where the look moves, in points of the pane.
    Pan([f32; 2]),
}

/// Applies a step about the middle of the pane.
pub(super) fn apply(zoom: &mut ZoomPan, step: Move, tx: &mut Tx) {
    match step {
        Move::ZoomIn => zoom.zoom_by(ZOOM_STEP, tx),
        Move::ZoomOut => zoom.zoom_by(1.0 / ZOOM_STEP, tx),
        Move::Fit => zoom.fit(tx),
        Move::Natural => {
            let scale = zoom.scale();
            if scale > 0.0 {
                zoom.zoom_by(1.0 / scale, tx);
            }
        }
        // The content moves against the look.
        Move::Pan([x, y]) => {
            zoom.pan_by([-x, -y], tx);
        }
    }
}

/// The step of a key. Where arrows walk, only those with Shift pan, by `by` points.
pub(super) fn step_of(event: &KeyEvent, by: f32, arrows_walk: bool) -> Option<Move> {
    if let Some(action) = decode_zoom_pan_key(event) {
        return Some(match action {
            ZoomPanKeyAction::ZoomIn => Move::ZoomIn,
            ZoomPanKeyAction::ZoomOut => Move::ZoomOut,
            ZoomPanKeyAction::Fit => Move::Fit,
        });
    }
    let mods = event.mods;
    if mods.ctrl || mods.cmd || mods.alt {
        return None;
    }
    if arrows_walk && !mods.shift && !matches!(event.key, Key::Text(_)) {
        return None;
    }
    Some(match &event.key {
        Key::Left => Move::Pan([-by, 0.0]),
        Key::Right => Move::Pan([by, 0.0]),
        Key::Up => Move::Pan([0.0, -by]),
        Key::Down => Move::Pan([0.0, by]),
        Key::Text(t) if t == "1" => Move::Natural,
        _ => return None,
    })
}

/// How far one arrow key pans.
pub(super) fn pan_step(kit: &Kit) -> f32 {
    measures(kit).size.touch
}

/// The size of the pane `key` as last laid out, or what it is likely to be.
pub(super) fn viewport(key: &str, kit: &Kit) -> [f32; 2] {
    let size = measures(kit).size;
    rune::memo::layout_size(key)
        .filter(|[w, h]| *w > 0.0 && *h > 0.0)
        .unwrap_or([size.content, size.reading / 2.0])
}

/// The height below which a pane does not shrink, so that it shows within a page.
pub(super) fn least_height(kit: &Kit) -> f32 {
    measures(kit).size.reading / 2.0
}

/// Makes the handler of a button from its step.
pub(super) type Press<'a> = &'a dyn Fn(Move) -> TxHandler;

/// The buttons that zoom, with the scale. Without `press` they do nothing, for the stories.
pub(super) fn toolbar(key: &str, scale: f32, kit: &Kit, press: Press<'_>) -> El {
    let messages = kit.ext::<Messages>();
    let percent = format!("{:.0}", scale * 100.0);
    let icon = |part: &str, glyph, name: &str, step| {
        IconButton::new(glyph)
            .help(name)
            .press_on_return(true)
            .on_press(press(step))
            .build(kit)
            .key(format!("{key}/{part}"))
            .label(name.to_owned())
    };
    let word = |part: &str, name: &str, step| {
        Button::new(name.to_owned())
            .press_on_return(true)
            .on_press(press(step))
            .build(kit)
            .key(format!("{key}/{part}"))
    };
    let shown = fill(&messages.diagram_scale, &[("percent", &percent)]);
    row()
        .key(format!("{key}/zoom"))
        .role("toolbar")
        .label(messages.diagram_zoom.clone())
        .flex_wrap()
        .max_w_full()
        .gap(measures(kit).space.related)
        .items_center()
        .child(icon(
            "out",
            &glyphs::MINUS,
            &messages.diagram_zoom_out,
            Move::ZoomOut,
        ))
        .child(
            text(shown)
                .key(format!("{key}/scale"))
                .font(caption(kit))
                .color(kit.c.text_muted)
                .role("status"),
        )
        .child(icon(
            "in",
            &glyphs::PLUS,
            &messages.diagram_zoom_in,
            Move::ZoomIn,
        ))
        .child(word("fit", &messages.diagram_fit, Move::Fit))
        .child(word("natural", &messages.diagram_natural, Move::Natural))
}

#[cfg(test)]
mod tests {
    use rune::{Key, KeyEvent, Mods};

    use super::{Move, step_of};

    fn key(key: Key, shift: bool) -> KeyEvent {
        let mods = Mods {
            shift,
            ..Mods::default()
        };
        KeyEvent { key, mods }
    }

    #[test]
    fn dgm002_the_keys_of_both_views() {
        let text = |t: &str| key(Key::Text(t.into()), false);
        assert_eq!(step_of(&text("+"), 9.0, true), Some(Move::ZoomIn));
        assert_eq!(step_of(&text("-"), 9.0, false), Some(Move::ZoomOut));
        assert_eq!(step_of(&text("0"), 9.0, false), Some(Move::Fit));
        assert_eq!(step_of(&text("1"), 9.0, true), Some(Move::Natural));
        assert_eq!(
            step_of(&key(Key::Left, false), 9.0, false),
            Some(Move::Pan([-9.0, 0.0]))
        );
        assert_eq!(step_of(&key(Key::Left, false), 9.0, true), None);
        assert_eq!(
            step_of(&key(Key::Down, true), 9.0, true),
            Some(Move::Pan([0.0, 9.0]))
        );
        assert_eq!(step_of(&text("x"), 9.0, false), None);
    }
}
