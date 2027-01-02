//! What both views share: the steps of zoom and pan, their keys and buttons, and the pane.

use std::rc::Rc;

#[cfg(feature = "stories")]
use rune::El;
use rune::{Key, KeyEvent, Tx};
use rune_kit::zoom_pan::{
    DEFAULT_MAX_SCALE, ZOOM_STEP, ZoomPan, ZoomPanKeyAction, decode_zoom_pan_key,
};
use rune_kit::{Kit, glyphs};

use crate::model::base::Id;
use crate::view::messages::{Messages, fill};
use crate::view::patterns::{Act, Fold, FoldedLine, ToolItem};
use crate::view::tokens::measures;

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

/// The width below which a pane is that of a phone.
pub(super) fn phone(kit: &Kit) -> f32 {
    measures(kit).size.touch * 12.0
}

/// The least scale of a first look at a drawing, so that its texts can be read; what does not
/// fit is found by moving. On a phone it is the natural size, so that a finger hits
/// the buttons.
pub(super) fn least(viewport: [f32; 2], kit: &Kit) -> f32 {
    if viewport[0] < phone(kit) { 1.0 } else { 0.85 }
}

/// Whether the pane `key` is that of a phone.
#[cfg(feature = "node-editor-base")]
pub(super) fn narrow(key: &str, kit: &Kit) -> bool {
    viewport(key, kit)[0] < phone(kit)
}

/// The height below which a pane does not shrink, so that it shows within a page.
pub(super) fn least_height(kit: &Kit) -> f32 {
    measures(kit).size.reading / 2.0
}

/// What a button does from its step.
pub(super) type Press<'a, S> = &'a dyn Fn(Move) -> Act<S>;

/// Adds the buttons that zoom, with the scale. Without room the one that shows all stays longest,
/// because fingers and the wheel zoom without a button.
pub(super) fn zooms<S: 'static>(
    line: FoldedLine<S>,
    scale: f32,
    kit: &Kit,
    press: Press<'_, S>,
) -> FoldedLine<S> {
    let messages = kit.ext::<Messages>();
    let percent = format!("{:.0}", scale * 100.0);
    let shown = fill(&messages.diagram_scale, &[("percent", &percent)]);
    let item = |part: &str, name: &str| ToolItem::action(Id::new(part), name);
    line.tool(
        item("out", &messages.diagram_zoom_out)
            .icon_only(&glyphs::MINUS)
            .group(0),
        press(Move::ZoomOut),
    )
    .tool(
        ToolItem::note(Id::new("scale"), shown).group(0),
        Rc::new(|_, _| {}),
    )
    .tool(
        item("in", &messages.diagram_zoom_in)
            .icon_only(&glyphs::PLUS)
            .group(0),
        press(Move::ZoomIn),
    )
    .tool(item("fit", &messages.diagram_fit).keep(2), press(Move::Fit))
    .tool(
        item("natural", &messages.diagram_natural),
        press(Move::Natural),
    )
}

/// The buttons that zoom, of a view that has no others.
pub(super) fn toolbar<S: 'static>(
    key: &str,
    kit: &Kit,
    get_mut: impl Fn(&mut S) -> &mut Fold + 'static,
) -> FoldedLine<S> {
    FoldedLine::new(key, kit.ext::<Messages>().diagram_zoom.clone(), get_mut)
}

/// The buttons that zoom, as a picture without a host.
#[cfg(feature = "stories")]
pub(super) fn story_toolbar(key: &str, kit: &Kit) -> El {
    // The line takes no input, so nothing asks for a state.
    let line = toolbar::<Fold>(key, kit, |fold| fold).still();
    let line = zooms(line, 1.0, kit, &|_| Rc::new(|_, _| {}));
    line.build(&Fold::default(), kit, &mut Vec::new())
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
