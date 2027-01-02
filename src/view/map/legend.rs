//! The legend: the classes of values with their colors, and what a circle and a line stand for.

use crate::view::tokens::Readable;
use rune::{El, el, row, text};
use rune_kit::Kit;

use super::draw::{circle, class_color};
use super::state::MapState;
use super::text::Words;
use crate::model::base::effort::name;
use crate::view::tokens::{MapTokens, caption, measures, overline};

/// The width and height of a sign.
const SIGN: [f32; 2] = [16.0, 12.0];

fn words_of(kit: &Kit, said: String) -> El {
    text(name(&said))
        .readable(kit)
        .font(caption(kit))
        .color(kit.c.text_muted)
        .single_line()
}

fn heading(kit: &Kit, said: &str) -> El {
    text(name(said))
        .readable(kit)
        .font(overline(kit))
        .color(kit.c.text_base)
        .single_line()
}

fn entry(kit: &Kit, sign: El, said: String) -> El {
    row()
        .items_center()
        .gap(measures(kit).space.control)
        .child(sign)
        .child(words_of(kit, said))
}

fn part(kit: &Kit, title: &str, entries: Vec<El>) -> El {
    row()
        .flex_wrap()
        .max_w_full()
        .items_center()
        .gap(measures(kit).space.related)
        .child(heading(kit, title))
        .children(entries)
}

/// The legend; `None` for a map whose shapes say everything.
pub(super) fn legend(state: &MapState, words: &Words<'_>, kit: &Kit) -> Option<El> {
    let tokens = kit.ext::<MapTokens>();
    let layout = measures(kit);
    let spec = state.spec();
    let [value, place, link] = words.titles();
    let mut parts = Vec::new();
    if !spec.values.is_empty() {
        let sign = |color| {
            el().size(SIGN[0], SIGN[1])
                .radius(layout.shape.small)
                .fill(color)
                .border(layout.shape.line, kit.c.border_muted)
        };
        let any = spec.values.iter().any(|(_, value)| value.is_some());
        let classes = (0..state.classes.count()).filter(|_| any);
        let mut entries: Vec<El> = classes
            .map(|class| {
                entry(
                    kit,
                    sign(class_color(state, class, kit)),
                    words.class(class),
                )
            })
            .collect();
        if state.values.iter().any(|value| value.flatten().is_none()) {
            entries.push(entry(
                kit,
                sign(tokens.land),
                words.messages.no_value.clone(),
            ));
        }
        parts.push(part(kit, value, entries));
    }
    if state.largest[0] > 0.0 {
        let [most, plain] = circle(kit);
        let largest = state.largest[0];
        let sizes = [largest / 4.0, largest];
        let entries = sizes.map(|value| {
            let radius = state.radius(Some(value), most, plain);
            let sign = el()
                .size(2.0 * radius, 2.0 * radius)
                .radius(radius)
                .fill(tokens.place);
            entry(kit, sign, words.place_value(value))
        });
        parts.push(part(kit, place, entries.into()));
    }
    if !spec.links.is_empty() {
        let sign = el()
            .size(SIGN[0], tokens.link_width / 2.0)
            .fill(tokens.link);
        parts.push(entry(kit, sign, link.to_owned()));
    }
    (!parts.is_empty()).then(|| {
        row()
            .key(format!("{}/legend", state.key))
            .role("group")
            .label(words.messages.legend.clone())
            .self_stretch()
            .flex_wrap()
            .items_center()
            .gap(layout.space.group)
            .children(parts)
    })
}
