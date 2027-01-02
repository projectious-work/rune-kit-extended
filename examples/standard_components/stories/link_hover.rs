//! Inline link hover preview card anchored to `Markdown::on_link_hover` (`rune-markdown--link-hover`).

use super::*;

const LINK_HOVER_MD: &str = "Rest the pointer over [@alex](mention:alex), inspect [issue #867](https://github.com/anomalyco/rune/issues/867), or hover [a longer wrapped link that continues onto a second line inside the column](https://rune.dev/docs/links) to anchor a URL preview card to the hit line box.";

fn preview_copy(url: &str) -> (&'static str, &'static str) {
    match url {
        "mention:alex" => ("@alex", "Maintainer · Online — hover card anchored to inline mention"),
        "https://github.com/anomalyco/rune/issues/867" => ("Issue #867", "Markdown link hover callback with hovered URL and rect"),
        "https://rune.dev/docs/links" => ("Wrapped link", "Anchored to whichever line box of the wrapped link the pointer entered"),
        _ => ("Link preview", "Hovered inline link"),
    }
}

pub(super) fn markdown_link_hover(s: &G, k: &Kit, layer: &mut Vec<El>) -> El {
    if let Some((url, rect)) = &s.link_hover {
        let (title, summary) = preview_copy(url);
        let coords = format!(
            "rect: [{:.1}, {:.1}, {:.1}, {:.1}]",
            rect[0], rect[1], rect[2], rect[3]
        );
        layer.push(
            el().key("link-hover-anchor")
                .absolute(rect[0], rect[1])
                .size(rect[2], rect[3])
                .a11y_hidden(),
        );
        let card = popover::raised(
            k,
            col()
                .w(260.0)
                .padding(12.0)
                .gap(4.0)
                .child(text(title).selectable(true).selection_color(k.selection()).font(k.ty.ui_medium).color(k.c.text_strong))
                .child(text(summary).selectable(true).selection_color(k.selection()).font(k.ty.small).color(k.c.text_base).wrap())
                .child(text(url.clone()).selectable(true).selection_color(k.selection()).key("link-hover-url").font(k.ty.small.mono()).color(k.c.text_weak).truncate())
                .child(text(coords).selectable(true).selection_color(k.selection()).key("link-hover-coords").font(k.ty.small.mono()).color(k.c.text_weak)),
            k.radius.md,
        )
        .key("link-hover-card")
        .hover_passes_below();
        layer.push(popover::anchored(
            k,
            card,
            "link-hover-anchor",
            Placement::BottomStart,
            6.0,
        ));
    }

    let status = match &s.link_hover {
        Some((url, r)) => format!("Hover: {url} at [{:.0}, {:.0}, {:.0}, {:.0}]", r[0], r[1], r[2], r[3]),
        None => "Move the pointer over any link to preview its URL and rect.".to_owned(),
    };

    col()
        .w(380.0)
        .gap(12.0)
        .child(text("Link hover preview (Markdown::on_link_hover)").selectable(true).selection_color(k.selection()).font(k.ty.ui_medium).color(k.c.text_strong))
        .child(
            Markdown::new(LINK_HOVER_MD)
                .selectable(true)
                .on_link_hover(|s: &mut G, url, rect, tx| {
                    if tx.pressing() {
                        s.link_hover = None;
                        return;
                    }
                    s.link_hover = url.zip(rect).map(|(u, r)| (u.to_owned(), r));
                })
                .build(k),
        )
        .child(text(status).selectable(true).selection_color(k.selection()).key("link-hover-status").font(k.ty.small).color(k.c.text_weak))
}

