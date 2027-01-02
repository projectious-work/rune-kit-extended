//! Inline link popover anchored to `Tx::link_rect()` on both pointer click and keyboard
//! Enter/Space (`rune-markdown--link-popover`).

use super::*;

const LINK_POPOVER_MD: &str = "Mention [@alex](mention:alex) for review, inspect [#2061](ref:2061), or follow [a longer wrapped reference that spans onto a second line inside the column](ref:wrapped) to anchor a preview card beside the link's first drawn line box.";

fn link_card_copy(url: &str) -> (&'static str, &'static str) {
    match url {
        "mention:alex" => ("@alex", "Maintainer · Online — review ready on dev"),
        "ref:2061" => ("Issue #2061", "Expose Tx::link_rect() for activated inline links"),
        "ref:wrapped" => ("Wrapped reference", "Anchored to the first drawn line box of the link"),
        _ => ("Link", "Activated inline link"),
    }
}

pub(super) fn markdown_link_popover(s: &G, k: &Kit, layer: &mut Vec<El>) -> El {
    if let Some((url, rect)) = &s.link_popover {
        let (title, summary) = link_card_copy(url);
        let coords = format!(
            "rect: [{:.1}, {:.1}, {:.1}, {:.1}]",
            rect[0], rect[1], rect[2], rect[3]
        );
        layer.push(
            el().key("link-popover-anchor")
                .absolute(rect[0], rect[1])
                .size(rect[2], rect[3])
                .a11y_hidden(),
        );
        let card = popover::raised(
            k,
            col()
                .w(260.0)
                .padding(12.0)
                .gap(6.0)
                .child(
                    row()
                        .w_full()
                        .center_y()
                        .justify_between()
                        .child(text(title).selectable(true).selection_color(k.selection()).font(k.ty.ui_medium).color(k.c.text_strong))
                        .child(
                            Button::new("Close")
                                .variant(ButtonVariant::Ghost)
                                .control_size(ControlSize::Small)
                                .on_press(|s: &mut G| s.link_popover = None)
                                .build(k)
                                .key("link-popover-close"),
                        ),
                )
                .child(text(summary).selectable(true).selection_color(k.selection()).font(k.ty.small).color(k.c.text_base).wrap())
                .child(text(coords).selectable(true).selection_color(k.selection()).key("link-popover-coords").font(k.ty.small.mono()).color(k.c.text_weak)),
            k.radius.md,
        )
        .key("link-popover-card")
        .role("dialog")
        .label(format!("{title} preview"))
        .modal(true, |s: &mut G| s.link_popover = None);
        layer.push(popover::anchored(
            k,
            card,
            "link-popover-anchor",
            Placement::BottomStart,
            6.0,
        ));
    }

    let status = match &s.link_popover {
        Some((url, r)) => format!("Open: {url} at [{:.0}, {:.0}, {:.0}, {:.0}]", r[0], r[1], r[2], r[3]),
        None => "Click any link, or Tab to one and press Enter or Space.".to_owned(),
    };

    col()
        .w(380.0)
        .gap(12.0)
        .child(text("Link popover (Tx::link_rect)").selectable(true).selection_color(k.selection()).font(k.ty.ui_medium).color(k.c.text_strong))
        .child(
            Markdown::new(LINK_POPOVER_MD)
                .on_link_tx(|s: &mut G, url, tx| {
                    if let Some(rect) = tx.link_rect() {
                        s.link_popover = Some((url.to_owned(), rect));
                    }
                })
                .build(k),
        )
        .child(text(status).selectable(true).selection_color(k.selection()).key("link-popover-status").font(k.ty.small).color(k.c.text_weak))
        .child(text("Default link menu (right-click or Shift+F10)").selectable(true).selection_color(k.selection()).font(k.ty.ui_medium).color(k.c.text_strong))
        .child(
            Markdown::new("Right-click [Rune docs](https://rune.dev/docs) for Open Link / Copy Link, or try [email](mailto:hi@rune.dev).")
                .selectable(true)
                .on_link_tx(|s: &mut G, url, tx| {
                    if let Some(rect) = tx.link_rect() {
                        s.link_popover = Some((url.to_owned(), rect));
                    }
                })
                .build(k),
        )
        .child(
            text("Opaque key with Link::href vs link_menu(false)")
                .font(k.ty.small)
                .color(k.c.text_base)
                .selectable(true)
                .link(rune::Link::new(16..26, "doc-42").href("https://rune.dev/doc/42"))
                .on_link(|s: &mut G, id, tx| {
                    if let Some(rect) = tx.link_rect() {
                        s.link_popover = Some((id.to_owned(), rect));
                    }
                }),
        )
        .child(
            Markdown::new("Opted out: [plain copy only](https://rune.dev/plain).")
                .selectable(true)
                .link_menu(false)
                .on_link_tx(super::notes::link)
                .build(k),
        )
}

