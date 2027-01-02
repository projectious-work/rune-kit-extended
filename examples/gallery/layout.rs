//! How a page is laid out. Every page uses these parts, so that all pages have the same edges and the
//! same distances. `stage` draws the head of the page and its margin; a page adds neither.

use super::{Gallery, phone, space};
use rune::{El, ScrollSpec, col, row, text};
use rune_kit::{Button, ControlSize, Kit, SegmentedControl, SegmentedLook};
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
        .selectable(true)
        .selection_color(k.selection())
}

/// `control` as wide as `width`; on a phone it is as wide as its words and scrolls sideways.
pub fn choice(k: &Kit, control: SegmentedControl, width: f32) -> SegmentedControl {
    if phone::compact(k).on {
        slides(k, control)
    } else {
        control.width(Some(width))
    }
}

/// `control` as wide as its words, which scrolls sideways where it has no room. The edge of the
/// chosen segment stands inside it, because the part that scrolls cuts what is outside.
pub fn slides(k: &Kit, control: SegmentedControl) -> SegmentedControl {
    let look = k.metrics.segmented_look;
    let look = look.unwrap_or_else(|| SegmentedLook::kit(k));
    control
        .fit()
        .scrolls(true)
        .look(SegmentedLook { flat: true, ..look })
}

/// The button that shows `name`, what stands beside the component elsewhere, in its place.
pub fn turn(k: &Kit, name: &str, aside: bool) -> El {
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
        .selectable(true)
        .selection_color(k.selection())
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
        // What goes on below the edge fades there.
        .scroll_edge_fade(space::of(k).section)
        .children(blocks)
}

/// The body of a page that fills the window: the controls, then the component with all the room
/// that is left, and the side column at its right. On a phone one of the two is shown, with a
/// button for the other.
pub fn work(k: &Kit, controls: Option<El>, main: El, side: Option<El>) -> El {
    work_with(k, "Options", controls, main, side)
}

/// Like [`work`], with another name for the button on a phone.
pub fn work_with(k: &Kit, name: &str, controls: Option<El>, main: El, side: Option<El>) -> El {
    let phone = phone::compact(k);
    let page = room(phone.aside && side.is_some()).gap(space::of(k).group);
    if let (true, Some(line), Some(_)) = (phone.on, &controls, &side) {
        // One line for all buttons, so that the component begins higher.
        let line = line.clone().child(turn(k, name, phone.aside));
        let shown = if phone.aside { side } else { Some(main) };
        return page.child(line).children(shown.map(El::w_full));
    }
    page.children(controls).child(beside(k, name, main, side))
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

/// A drawing with the table that it is drawn from at its right, or below it where both have no
/// room beside each other.
pub fn with_values(k: &Kit, drawing: El, values: El) -> El {
    let gap = space::of(k).group;
    if phone::compact(k).narrow {
        return col().self_stretch().gap(gap).child(drawing).child(values);
    }
    let drawing = col().w(0.0).grow(1.0).min_w(0.0).child(drawing);
    let values = col().w(space::VALUES).child(values);
    row().self_stretch().gap(gap).child(drawing).child(values)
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

/// All the room that is left. What belongs to a component and has the window of a phone to itself is
/// `long`: as high as it is, because the page scrolls there.
fn room(long: bool) -> El {
    let room = col().w_full();
    if long {
        return room;
    }
    room.grow(1.0).min_h(0.0)
}

/// A component and what belongs to it at its right.
pub fn beside(k: &Kit, name: &str, main: El, side: Option<El>) -> El {
    let phone = phone::compact(k);
    let body = room(phone.aside && side.is_some());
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
