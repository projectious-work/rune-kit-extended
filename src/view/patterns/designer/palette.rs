//! The kinds of field to add: a press puts one behind what is chosen, and the pointer carries one to
//! any place.

use rune::{Cursor, El, TxHandler, col, icon, row, text};

use super::link::Link;
use super::{Draw, Held, canvas, words};
use crate::model::form::DesignKind;
use crate::view::tokens::{Readable, caption, measures};

pub(super) fn view<S: 'static>(link: &Link<S>, draw: &Draw<'_>) -> El {
    let (kit, texts) = (&draw.kit, &draw.texts);
    let space = measures(kit).space;
    let mut list = if draw.narrow {
        row().flex_wrap()
    } else {
        col()
    };
    list = list.w_full().gap(space.related);
    let kinds = DesignKind::ALL.into_iter().map(Some);
    for kind in kinds.chain([None]) {
        list = list.child(entry(link, draw, kind));
    }
    let heading = text(texts.palette.clone())
        .readable(kit)
        .key("heading")
        .role("heading")
        .font(kit.ty.ui_medium)
        .color(kit.c.text_base);
    let hint = text(texts.palette_hint.clone())
        .readable(kit)
        .key("hint")
        .font(caption(kit))
        .color(kit.c.text_muted)
        .wrap();
    col()
        .key(draw.key("palette"))
        .role("group")
        .label(texts.palette.clone())
        .w_full()
        .gap(space.related)
        .child(heading)
        .child(hint)
        .child(list)
}

fn entry<S: 'static>(link: &Link<S>, draw: &Draw<'_>, kind: Option<DesignKind>) -> El {
    let (kit, layout) = (&draw.kit, measures(&draw.kit));
    let name = words::kind(&draw.texts, kind.as_ref());
    let end = kind.as_ref().map_or("group", DesignKind::name);
    let words = text(name.clone())
        .readable(kit)
        .font(kit.ty.ui)
        .color(kit.c.text_base)
        .single_line()
        .a11y_hidden();
    let adds = link.clone();
    let adds_kind = kind.clone();
    let entry = row()
        .key(draw.key(&format!("add/{end}")))
        .role("button")
        .label(name.clone())
        .focusable(true)
        .items_center()
        .min_h(layout.size.row)
        .px(layout.space.related)
        .gap(layout.space.related)
        .radius(layout.shape.control)
        .fill(kit.c.bg_base)
        .hover_fill(kit.c.layer_01)
        .border(layout.shape.line, kit.c.border_muted)
        .cursor(Cursor::Grab)
        .on_press(TxHandler::new(move |s: &mut S, tx| {
            adds.append(s, adds_kind.as_ref(), tx);
        }))
        .child(icon(words::sign(kind.as_ref()), layout.icon.regular).color(kit.c.icon_muted))
        .child(words);
    canvas::carries(link, draw, entry, Held::New(kind), name)
}
