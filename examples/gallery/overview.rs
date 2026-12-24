//! The page `overview` (`GAL-003`) and the pages of areas without a component (`GAL-007`).

use super::pages::Planned;
use super::{platform, space};
use rune::{Cx, El, col, row, text};
use rune_kit::{Callout, Kit};

fn value(k: &Kit, name: &'static str, value: String) -> El {
    row()
        .py(space::S)
        .gap(space::L)
        .border_sides([0.0, 0.0, 1.0, 0.0], k.c.border_muted)
        .child(text(name).font(k.ty.ui).color(k.c.text_muted).w(240.0))
        .child(
            text(value)
                .font(k.ty.ui_medium)
                .color(k.c.text_base)
                .wrap()
                .grow(1.0),
        )
}

/// The values of `overview`.
pub fn overview(k: &Kit, cx: &mut Cx<super::Gallery>) -> El {
    let drawing = platform::drawing(cx.renderer_kind(), cx.gpu_adapter_info());
    let system = if platform::BROWSER {
        "Browser".to_owned()
    } else {
        platform::platform()
    };
    col()
        .max_w(640.0)
        .child(value(
            k,
            "Crate version",
            platform::CRATE_VERSION.to_owned(),
        ))
        .child(value(k, "Rune revision", platform::RUNE_REV.to_owned()))
        .child(value(k, "Platform", system))
        .child(value(k, "Drawing", drawing.to_owned()))
        .child(value(k, "Build", platform::PROFILE.to_owned()))
}

/// The notice of `planned_notice`; no placeholder component.
pub fn planned(k: &Kit, page: &Planned) -> El {
    col().max_w(640.0).child(
        Callout::neutral()
            .title("Not built yet")
            .description(format!("Planned: {}.", page.roadmap))
            .build(k),
    )
}
