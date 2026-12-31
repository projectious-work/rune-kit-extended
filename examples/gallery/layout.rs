//! How a page is laid out. Every page uses these parts, so that all pages have the same edges and the
//! same distances. `stage` draws the head of the page and its margin; a page adds neither.

use super::{Gallery, phone, space};
use rune::{El, ScrollSpec, col, row, text};
use rune_kit::{Button, ControlSize, Kit, SegmentedControl};
use rune_kit_extended::view::tokens::Design;

/// One line of controls that wraps where the window is narrow: the choices first, then the actions.
pub fn controls(k: &Kit, items: impl IntoIterator<Item = El>) -> El {
    row()
        .w_full()
        .flex_wrap()
        .gap(space::of(k).group)
        .items_center()
        .children(items)
}

/// What happened last, as quiet text. It stands at the end of the controls, or below an example.
pub fn status(k: &Kit, key: &str, words: &str) -> El {
    text(words.to_owned())
        .key(key.to_owned())
        .role("status")
        .font(k.ty.small)
        .color(k.c.text_muted)
        .wrap()
        .max_w_full()
}

/// `control` as wide as `width`; on a phone it is as wide as its words and scrolls sideways.
pub fn choice(k: &Kit, control: SegmentedControl, width: f32) -> SegmentedControl {
    if phone::compact(k).on {
        control.fit().scrolls(true)
    } else {
        control.width(Some(width))
    }
}

/// The button that shows `name`, what stands beside the component elsewhere, in its place.
fn turn(k: &Kit, name: &str, aside: bool) -> El {
    let words = if aside { "Back to the view" } else { name };
    let button = Button::new(words)
        .control_size(ControlSize::Small)
        .press_on_return(true)
        .on_press(|s: &mut Gallery| s.phone.aside = !s.phone.aside)
        .build(k)
        .key("phone/aside");
    row().child(button)
}

/// The heading of a part of a page, such as a block of the side column.
pub fn heading(k: &Kit, words: &str) -> El {
    text(words.to_owned())
        .role("heading")
        .font(k.ty.body_medium)
        .color(k.c.text_base)
        .single_line()
}

/// A named block of the side column.
pub fn block(k: &Kit, title: &str, body: El) -> El {
    col()
        .self_stretch()
        .gap(space::of(k).related)
        .child(heading(k, title))
        .child(body)
}

/// The side column: settings of the component beside it, which scroll where the window is low.
pub fn side(k: &Kit, key: &str, blocks: impl IntoIterator<Item = El>) -> El {
    // The focus rings need the room at the side of what scrolls.
    col()
        .key(key.to_owned())
        .w(space::SIDE)
        .min_h(0.0)
        .padding(space::ring(k))
        .gap(space::of(k).section)
        .scroll(ScrollSpec::default())
        .children(blocks)
}

/// The body of a page that fills the window: the controls, then the component with all the room
/// that is left, and the side column at its right. On a phone one of the two is shown, with a
/// button for the other.
pub fn work(k: &Kit, controls: Option<El>, main: El, side: Option<El>) -> El {
    col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .gap(space::of(k).group)
        .children(controls)
        .child(beside(k, "Options", main, side))
}

/// Like [`work`], with what happened last. It stands at the end of the controls, on a phone below
/// the component, so that the component begins higher.
pub fn told(k: &Kit, controls: Option<El>, said: El, main: El, side: Option<El>) -> El {
    if phone::compact(k).on {
        return work(k, controls, main, side).child(said);
    }
    let line = controls.unwrap_or_else(|| self::controls(k, []));
    work(k, Some(line.child(said)), main, side)
}

/// The surface below a component that has none of its own, such as a table: it reaches the edge, which
/// cuts it round. On a phone the component has the window to itself.
pub fn card(k: &Kit, body: El) -> El {
    if phone::compact(k).on {
        return body;
    }
    let line = k.ext::<Design>().shape.line;
    surface(k)
        .padding(line)
        .clip_rounded(k.radius.xl)
        .child(body)
}

/// Like [`card`], with room around the component, for a view with controls or text at its edge.
pub fn panel(k: &Kit, body: El) -> El {
    if phone::compact(k).on {
        return body;
    }
    surface(k).padding(space::of(k).panel).child(body)
}

fn surface(k: &Kit) -> El {
    col()
        .grow(1.0)
        .min_h(0.0)
        .min_w(0.0)
        .self_stretch()
        .radius(k.radius.xl)
        .fill(k.c.bg_base)
        .border(k.ext::<Design>().shape.line, k.c.border_muted)
}

/// A component and what belongs to it at its right.
pub fn beside(k: &Kit, name: &str, main: El, side: Option<El>) -> El {
    let phone = phone::compact(k);
    let body = col().w_full().grow(1.0).min_h(0.0);
    if phone.on {
        let Some(side) = side else {
            return body.child(main);
        };
        let shown = if phone.aside { side.w_full() } else { main };
        return body
            .gap(space::of(k).group)
            .child(turn(k, name, phone.aside))
            .child(shown);
    }
    let main = col()
        .w(0.0)
        .grow(1.0)
        .min_w(0.0)
        .min_h(0.0)
        .self_stretch()
        .child(main);
    row()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .gap(space::of(k).section)
        .items_stretch()
        .child(main)
        .children(side)
}
