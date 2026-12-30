//! How a drawing that is laid out once is looked at. The first look can be read: it is not smaller
//! than a least scale and shows where the drawing begins, until the user zooms, moves or asks for all.

use std::cell::Cell;

use rune::{Drag, El, MagnifyEvent, Phase, Tx, WheelEvent};
use rune_kit::Kit;
use rune_kit::zoom_pan::{Canvas, ZoomPan, ZoomPanGeom, ZoomPanView};

use super::pane::{self, MAX_SCALE, MIN_SCALE, Move};
use crate::view::render::zoomed;
use crate::view::tokens::measures;

/// The zoom of a drawing, and whether the user asked for all of it.
#[derive(Debug, Default)]
pub(super) struct Look {
    zoom: ZoomPan,
    whole: bool,
    /// Where the drawing begins, as shares of its width and height.
    begins: Cell<[f32; 2]>,
}

impl Look {
    /// Takes where the drawing begins, as shares of its width and height.
    pub(super) fn begin(&self, begins: [f32; 2]) {
        self.begins.set(begins);
    }

    #[cfg(test)]
    pub(super) fn begins(&self) -> [f32; 2] {
        self.begins.get()
    }

    pub(super) fn scale(&self) -> f32 {
        self.zoom.scale()
    }

    /// Whether the user has neither zoomed nor moved nor asked for all.
    pub(super) fn first(&self) -> bool {
        self.zoom.fitted() && !self.whole
    }

    /// How far the first look is moved to show where the drawing begins.
    fn shift(&self) -> [f32; 2] {
        let geom = self.zoom.geom();
        let (scale, begins) = (self.zoom.scale(), self.begins.get());
        [0, 1].map(|i| {
            let room = geom.viewport[i] - 2.0 * geom.padding;
            let over = (geom.content[i] * scale - room).max(0.0);
            over * (0.5 - begins[i])
        })
    }

    /// Lets the user zoom or move. The first look becomes the user's own only if something changed.
    fn by_user<R>(&mut self, tx: &mut Tx, act: impl FnOnce(&mut ZoomPan, &mut Tx) -> R) -> R {
        if !self.first() {
            let done = act(&mut self.zoom, tx);
            self.whole |= self.zoom.fitted();
            return done;
        }
        let (geom, pan) = (self.zoom.geom(), self.shift());
        let scale = self.zoom.scale();
        let same = ZoomPanView::Held { scale, pan };
        self.zoom.set_view(same, tx);
        self.zoom.measure(ZoomPanGeom {
            min_scale: MIN_SCALE,
            ..geom
        });
        let done = act(&mut self.zoom, tx);
        if self.zoom.view() == same {
            self.zoom.set_view(ZoomPanView::Fit, tx);
            self.zoom.measure(geom);
            self.zoom.pan_live_binding().set(pan);
        } else {
            self.whole = self.zoom.fitted();
        }
        done
    }

    pub(super) fn step(&mut self, step: Move, tx: &mut Tx) {
        self.by_user(tx, |zoom, tx| pane::apply(zoom, step, tx));
    }

    fn drag(&mut self, drag: &Drag, tx: &mut Tx) {
        if drag.phase == Phase::Down || drag.cancelled() {
            // What a cancelled drag goes back to is what was there when it began.
            self.zoom.handle_drag(drag, tx);
        } else {
            self.by_user(tx, |zoom, tx| zoom.handle_drag(drag, tx));
        }
    }

    fn wheel(&mut self, event: WheelEvent, tx: &mut Tx) -> bool {
        self.by_user(tx, |zoom, tx| zoom.handle_wheel(event, tx))
    }

    fn magnify(&mut self, event: MagnifyEvent, tx: &mut Tx) -> bool {
        self.by_user(tx, |zoom, tx| zoom.handle_magnify(event, tx))
    }

    /// The pane `key` with `content`, which is laid out at `size`.
    pub(super) fn pane<S: 'static>(
        &self,
        (key, label): (&str, &str),
        size: [f32; 2],
        content: El,
        reach: impl Fn(&mut S) -> &mut Look + Clone + 'static,
        kit: &Kit,
    ) -> El {
        let viewport = pane::viewport(key, kit);
        let least = if self.first() {
            pane::least(viewport, kit)
        } else {
            MIN_SCALE
        };
        let zoom = reach.clone();
        let view = Canvas::new(move |s: &mut S| &mut zoom(s).zoom, size, content)
            .key(key.to_owned())
            .label(label.to_owned())
            .padding(measures(kit).space.group)
            .min_scale(least)
            .max_scale(MAX_SCALE)
            .build(&self.zoom, viewport);
        if self.first() {
            self.zoom.pan_live_binding().set(self.shift());
        }
        let (own, by) = (key.to_owned(), pane::pan_step(kit));
        let (drags, wheels, pinches) = (reach.clone(), reach.clone(), reach.clone());
        let view = zoomed(
            view,
            move |s: &mut S, event, tx| wheels(s).wheel(event, tx),
            move |s: &mut S, event, tx| pinches(s).magnify(event, tx),
        );
        view.on_drag(move |s: &mut S, drag, tx| {
            if drag.phase == Phase::Down {
                tx.focus(own.clone(), false);
            }
            drags(s).drag(drag, tx);
        })
        .on_key(move |s: &mut S, event, tx| {
            let Some(step) = pane::step_of(event, by, false) else {
                return false;
            };
            reach(s).step(step, tx);
            true
        })
    }
}

/// The lines of a Mermaid text that say something: without front matter, comments and directives.
fn lines(source: &str) -> impl Iterator<Item = &str> {
    let (mut directive, mut front, mut any) = (false, false, false);
    source.lines().filter_map(move |line| {
        let mut line = line.trim();
        if directive || line.starts_with("%%{") {
            let end = line.split_once("}%%");
            directive = end.is_none();
            line = end?.1.trim();
        }
        if line.is_empty() || line.starts_with("%%") {
            return None;
        }
        if line == "---" && (front || !any) {
            front = !front;
            any = true;
            return None;
        }
        any = true;
        (!front).then_some(line)
    })
}

/// Which way a layered drawing runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    Down,
    Up,
    Right,
    Left,
}

impl Way {
    fn of(word: &str) -> Option<Way> {
        match word.trim_end_matches(';') {
            "TD" | "TB" => Some(Way::Down),
            "BT" => Some(Way::Up),
            "LR" => Some(Way::Right),
            "RL" => Some(Way::Left),
            _ => None,
        }
    }
}

/// The way that the text of a layered drawing asks for; none where it is not layered.
fn way(source: &str) -> Option<Way> {
    let mut lines = lines(source);
    let mut head = lines.next()?.split_whitespace();
    let kind = head.next()?.trim_end_matches(';');
    if matches!(kind, "graph" | "flowchart") {
        return Some(head.next().and_then(Way::of).unwrap_or(Way::Down));
    }
    let layered = ["stateDiagram", "classDiagram", "erDiagram", "requirement"];
    if kind.starts_with("C4") {
        return Some(Way::Down);
    }
    layered.iter().any(|l| kind.starts_with(l)).then(|| {
        let said = lines.find_map(|l| Way::of(l.strip_prefix("direction")?.trim()));
        said.unwrap_or(Way::Down)
    })
}

/// Where the drawing of `source` begins, as shares of its width and height: at the end from which a
/// layered drawing runs, in the middle of a mind map, and otherwise at the top left. `turned` tells
/// whether Rune drew a drawing that runs across from top to bottom, because it was too wide.
pub(super) fn begins(source: &str, turned: impl Fn() -> bool) -> [f32; 2] {
    let Some(way) = way(source) else {
        let middle = lines(source).next().is_some_and(|l| l == "mindmap");
        return if middle { [0.5, 0.5] } else { [0.0, 0.0] };
    };
    match way {
        Way::Down => [0.5, 0.0],
        Way::Up => [0.5, 1.0],
        Way::Right if turned() => [0.5, 0.0],
        Way::Left if turned() => [0.5, 1.0],
        Way::Right => [0.0, 0.5],
        Way::Left => [1.0, 0.5],
    }
}

#[cfg(test)]
mod tests {
    use super::begins;

    #[test]
    fn dgm006_a_drawing_begins_where_its_text_says() {
        for (source, want) in [
            ("flowchart LR\n a-->b", [0.0, 0.5]),
            ("graph RL;\n a-->b", [1.0, 0.5]),
            ("graph TD\n a-->b", [0.5, 0.0]),
            ("flowchart\n a-->b", [0.5, 0.0]),
            ("flowchart BT\n a-->b", [0.5, 1.0]),
            (
                "---\ntitle: graph BT\n---\n%% note\n%%{init: {}}%%\ngraph LR\n a-->b",
                [0.0, 0.5],
            ),
            ("%%{\n init\n}%%\ngraph BT\n a-->b", [0.5, 1.0]),
            ("stateDiagram-v2\n direction LR\n a --> b", [0.0, 0.5]),
            ("classDiagram\n A <|-- B", [0.5, 0.0]),
            ("sequenceDiagram\n A->>B: LR", [0.0, 0.0]),
            ("mindmap\n root", [0.5, 0.5]),
            ("", [0.0, 0.0]),
            ("---\nnever closed", [0.0, 0.0]),
        ] {
            assert_eq!(begins(source, || false), want, "{source}");
        }
        assert_eq!(begins("graph LR\n a-->b", || true), [0.5, 0.0]);
        assert_eq!(begins("graph RL\n a-->b", || true), [0.5, 1.0]);
    }
}
