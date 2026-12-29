//! The example `motion` of the page "States and notices": one order whose parts come, unfold and change
//! their place.

use rune::{El, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::patterns::Motion;

use super::patterns::{button, section, words};
use super::{Gallery, layout};

/// The state of the example.
pub struct Steps {
    order: Vec<(&'static str, &'static str)>,
    details: bool,
    notice: bool,
}

impl Steps {
    pub fn new() -> Steps {
        Steps {
            order: vec![
                ("pack", "Pack the order"),
                ("label", "Print the label"),
                ("collect", "Call the courier"),
            ],
            details: true,
            notice: false,
        }
    }
}

fn line(k: &Kit, name: &str) -> El {
    words(k, name).color(k.c.text_base)
}

/// The example `motion`.
pub(super) fn view(state: &Gallery, k: &Kit) -> El {
    let steps = &state.patterns.motion;
    let motion = Motion::of(k);
    let label = if steps.details {
        "Hide details"
    } else {
        "Show details"
    };
    let mut actions = vec![
        button(k, "pat/motion/order", "Move first step to the end", |s| {
            s.patterns.motion.order.rotate_left(1);
        }),
        button(k, "pat/motion/open", label, |s| {
            let steps = &mut s.patterns.motion;
            steps.details = !steps.details;
        }),
        button(k, "pat/motion/save", "Save or undo", |s| {
            let steps = &mut s.patterns.motion;
            steps.notice = !steps.notice;
        }),
    ];
    if steps.notice {
        let notice = layout::status(k, "pat/motion/said", "Order of steps saved");
        actions.push(motion.appear(notice));
    }
    let list = col()
        .self_stretch()
        .key("pat/motion/list")
        .children(steps.order.iter().map(|(id, name)| {
            let row = col().self_stretch().child(line(k, name));
            motion.travel(row.key(format!("pat/motion/step/{id}")))
        }));
    let details = col()
        .self_stretch()
        .key("pat/motion/details")
        .child(words(k, "The courier comes between 14:00 and 16:00."))
        .child(words(k, "The parcel weighs 2.4 kg."));
    let body = col()
        .self_stretch()
        .child(motion.unfold(details, steps.details));
    section(k, vec![layout::controls(k, actions), list, body])
}
