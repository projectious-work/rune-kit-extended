//! `ImageCompare`: two images over each other with a divider to move (`media-views`).

use std::rc::Rc;

use rune::{Cursor, Drag, El, Phase, PixelsWrap, Tx, col, el, icon, row, text};
use rune_kit::{Kit, glyphs};

use super::picture::{MediaItem, whole};
use crate::model::base::Loadable;
use crate::view::messages::{ViewerMessages, fill};
use crate::view::tokens::{ViewerTokens, caption, measures};

/// The share of the width that one arrow key moves.
const STEP: f32 = 0.05;
/// How far two shapes may differ before the view says so; scans of one page differ a little.
const SAME: f32 = 0.02;

/// Where the divider stands. The host keeps it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CompareState {
    at: f32,
}

impl Default for CompareState {
    fn default() -> CompareState {
        CompareState { at: 0.5 }
    }
}

impl CompareState {
    /// The share of the width that shows the first image, from 0 to 1.
    pub fn at(self) -> f32 {
        self.at
    }

    /// Moves the divider. A value that is no number changes nothing.
    pub fn set(&mut self, at: f32) {
        if at.is_finite() {
            self.at = at.clamp(0.0, 1.0);
        }
    }
}

/// Two images of the same thing over each other. The user moves the divider with the pointer, a
/// finger or the arrow keys: at its left the first image shows, at its right the second.
///
/// ```
/// # use rune_kit_extended::rune_kit::Kit;
/// # use rune_kit_extended::view::viewers::{CompareState, ImageCompare, MediaItem};
/// struct App {
///     divider: CompareState,
/// }
/// let app = App { divider: CompareState::default() };
/// let element = ImageCompare::new(
///     "roof",
///     MediaItem::new("before", "The roof in May").caption("May"),
///     MediaItem::new("after", "The roof in June").caption("June"),
///     |app: &App| &app.divider,
///     |app: &mut App| &mut app.divider,
/// )
/// .build(&app, &Kit::neutral(false));
/// ```
#[must_use = "build gives the element"]
pub struct ImageCompare<S> {
    key: Rc<str>,
    images: [MediaItem; 2],
    get: fn(&S) -> &CompareState,
    get_mut: fn(&mut S) -> &mut CompareState,
}

impl<S: 'static> ImageCompare<S> {
    /// The two images. Their captions, or else their descriptions, name the sides.
    pub fn new(
        key: impl Into<String>,
        before: MediaItem,
        after: MediaItem,
        state: fn(&S) -> &CompareState,
        state_mut: fn(&mut S) -> &mut CompareState,
    ) -> ImageCompare<S> {
        ImageCompare {
            key: key.into().into(),
            images: [before, after],
            get: state,
            get_mut: state_mut,
        }
    }

    /// The element. It takes the width that it gets; its height follows from the first image.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let state = (self.get)(s).at;
        let get_mut = self.get_mut;
        let wire = move |images: El| {
            images
                .hit()
                .cursor(Cursor::ResizeEw)
                .touch_drag_axis(true)
                .on_drag(move |s: &mut S, drag: &mut Drag, _| {
                    if drag.phase == Phase::Down {
                        drag.data = get_mut(s).at;
                    }
                    if drag.cancelled() {
                        get_mut(s).set(drag.data);
                    } else if drag.w > 0.0 && drag.phase != Phase::Up {
                        get_mut(s).set(drag.x / drag.w);
                    }
                })
                .on_step(move |s: &mut S, by, _: &mut Tx| {
                    let at = get_mut(s).at + by as f32 * STEP;
                    // Whole steps, so that a way there and back ends where it began.
                    get_mut(s).set((at / STEP).round() * STEP);
                })
                .on_step_limit(move |s: &mut S, end, _: &mut Tx| {
                    get_mut(s).set(if end { 1.0 } else { 0.0 });
                })
                .on_set_value(move |s: &mut S, percent, _: &mut Tx| {
                    get_mut(s).set(percent as f32 / 100.0);
                })
        };
        place(&self.key, &self.images, state, kit, wire).unwrap_or_else(|| {
            // Without both images there is nothing to compare.
            let missing = self.images.iter();
            let missing = missing.filter(|item| !matches!(item.image, Loadable::Ready(_)));
            let missing = missing.take(1).map(|item| whole(&self.key, item, kit));
            el().key(self.key.to_string()).w_full().children(missing)
        })
    }
}

fn name(item: &MediaItem) -> &str {
    item.caption.as_deref().unwrap_or(&item.alt)
}

/// Both images with the divider, a slider to assistive technology; `None` while one is missing.
fn place(
    key: &str,
    images: &[MediaItem; 2],
    at: f32,
    kit: &Kit,
    wire: impl FnOnce(El) -> El,
) -> Option<El> {
    let [Loadable::Ready(before), Loadable::Ready(after)] = [&images[0].image, &images[1].image]
    else {
        return None;
    };
    let shape = |pixels: &rune::Pixels| {
        let (w, h) = pixels.size();
        (w > 0 && h > 0).then(|| w as f32 / h as f32)
    };
    let (ratio, other) = (shape(before)?, shape(after)?);
    let layout = measures(kit);
    let messages = kit.ext::<ViewerMessages>();
    let names = [name(&images[0]), name(&images[1])];
    let label = fill(
        &messages.compare_divider,
        &[("before", names[0]), ("after", names[1])],
    );
    let own = format!("{key}/images");
    let [w, h] = rune::memo::layout_size(&own)
        .filter(|[w, _]| *w > 0.0)
        .unwrap_or([layout.size.reading, layout.size.reading / ratio]);
    let left = (w * at).round();
    // Each image has the whole place, however much of it shows.
    let cut = |pixels: &rune::Pixels, from: f32, width: f32| {
        el().absolute(from, 0.0).size(width, h).pixels_wrap(
            pixels,
            [-from, 0.0, w, h],
            PixelsWrap::Extend,
        )
    };
    let grip = layout.size.touch.min(h);
    let line = layout.shape.line_strong;
    let divider = el()
        .absolute((left - line / 2.0).clamp(0.0, w - line), 0.0)
        .size(line, h)
        .fill(kit.c.bg_base);
    let handle = col()
        .absolute(
            (left - grip / 2.0).clamp(0.0, (w - grip).max(0.0)),
            (h - grip) / 2.0,
        )
        .size(grip, grip)
        .items_center()
        .justify_center()
        .child(
            row()
                .size(layout.icon.sign, layout.icon.sign)
                .items_center()
                .justify_center()
                .radius(layout.shape.full)
                .fill(kit.c.bg_base)
                .border(layout.shape.line, kit.c.border_strong)
                .children(
                    [&glyphs::CHEVRON_LEFT, &glyphs::CHEVRON_RIGHT]
                        .map(|sign| icon(sign, layout.icon.small).color(kit.c.icon_base)),
                ),
        );
    let images = el()
        .key(own)
        .w_full()
        .aspect_ratio(ratio)
        .clip_soft(0.0)
        .radius(layout.shape.panel)
        .fill(kit.ext::<ViewerTokens>().stage)
        .role("slider")
        .label(label)
        .range_value(f64::from((at * 100.0).round()), 0.0, 100.0)
        .child(cut(after, left, (w - left).max(0.0)))
        .child(cut(before, 0.0, left))
        .child(divider)
        .child(handle);
    let side = |words: &str| {
        text(words.to_owned())
            .font(caption(kit))
            .color(kit.c.text_muted)
            .min_w(0.0)
    };
    let mut whole = col()
        .key(key.to_owned())
        .w_full()
        .gap(layout.space.control)
        .child(wire(images))
        .child(
            rune::row()
                .w_full()
                .justify_between()
                .gap(layout.space.group)
                .children(names.map(side)),
        );
    if (ratio / other - 1.0).abs() > SAME {
        whole = whole.child(
            text(messages.compare_sizes.clone())
                .key(format!("{key}/sizes"))
                .role("status")
                .font(caption(kit))
                .color(kit.c.text_muted)
                .wrap()
                .self_stretch(),
        );
    }
    Some(whole)
}

/// The story: two images of one size with the divider in the first half.
#[cfg(feature = "stories")]
pub(in crate::view) fn story_compare(kit: &Kit) -> El {
    use super::picture::striped;
    let c = &kit.c;
    let images = [
        MediaItem::new("before", "Before").image(striped([360, 200], [c.info.icon, c.info.bg])),
        MediaItem::new("after", "After").image(striped([360, 200], [c.success.icon, c.success.bg])),
    ];
    el().w(STORY_WIDTH)
        .children(place("compare", &images, 0.4, kit, |images| images))
        .inert()
}

#[cfg(feature = "stories")]
const STORY_WIDTH: f32 = 360.0;
