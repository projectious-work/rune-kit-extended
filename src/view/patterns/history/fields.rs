//! The fields of two compared records.

use crate::view::tokens::Readable;
use std::rc::Rc;
use std::sync::Arc;

use rune::{El, GrowthSpec, ScrollSpec, col, row, text};
use rune_kit::Kit;

use crate::model::base::effort::Room;
use crate::model::form::{ComparedField, FieldDifference};
use crate::view::messages::{Messages, fill};
use crate::view::tokens::{PatternTokens, caption, measures, whole_copy};

/// The three columns of one line: the name of the field and the two values. In a narrow width
/// (`stacked`) the values stand below the name.
fn columns(kit: &Kit, name: Option<El>, values: [El; 2], stacked: bool) -> El {
    let layout = measures(kit);
    let value = |value: El| col().w(0.0).grow(1.0).min_w(0.0).child(value);
    let values = values.map(value);
    if stacked {
        let values = row()
            .w_full()
            .items_start()
            .gap(layout.space.related)
            .children(values);
        return col()
            .selection_group(true)
            .w_full()
            .gap(layout.space.hairline)
            .px(layout.space.related)
            .py(layout.space.control)
            .children(name)
            .child(values);
    }
    let name = col()
        .w(kit.ext::<PatternTokens>().label_width)
        .min_w(0.0)
        .children(name);
    row()
        .selection_group(true)
        .w_full()
        .items_start()
        .gap(layout.space.group)
        .px(layout.space.panel)
        .py(layout.space.control)
        .child(name)
        .children(values)
}

pub(super) fn head(kit: &Kit, messages: &Messages, stacked: bool) -> El {
    let word = |word: &str| {
        text(word.to_owned())
            .readable(kit)
            .font(caption(kit))
            .color(kit.c.text_muted)
            .wrap()
    };
    columns(
        kit,
        (!stacked).then(|| word(&messages.history_field)),
        [
            word(&messages.history_earlier_value),
            word(&messages.history_present_value),
        ],
        stacked,
    )
    // Each row says in its name which version a value is from.
    .a11y_hidden()
}

/// One field: what is said of it below its name, and its value in each version.
pub(super) fn field_row(
    kit: &Kit,
    messages: &Messages,
    room: &Room,
    field: &ComparedField,
    stacked: bool,
) -> El {
    let layout = measures(kit);
    let or_none = |value: &str| {
        if value.is_empty() {
            messages.history_no_value.clone()
        } else {
            value.to_owned()
        }
    };
    let (state, earlier, present) = match &field.difference {
        FieldDifference::Same(value) => (&messages.history_same, Some(value), Some(value)),
        FieldDifference::Changed { earlier, present } => {
            (&messages.history_changed, Some(earlier), Some(present))
        }
        FieldDifference::OnlyEarlier(value) => (&messages.history_only_earlier, Some(value), None),
        FieldDifference::OnlyPresent(value) => (&messages.history_only_present, None, Some(value)),
    };
    let name = match &field.difference {
        FieldDifference::Changed { earlier, present } => fill(
            &messages.history_changed_field,
            &[
                ("label", &field.label),
                ("earlier", &or_none(earlier)),
                ("present", &or_none(present)),
            ],
        ),
        FieldDifference::Same(value)
        | FieldDifference::OnlyEarlier(value)
        | FieldDifference::OnlyPresent(value) => fill(
            &messages.history_other_field,
            &[
                ("label", &field.label),
                ("value", &or_none(value)),
                ("state", state),
            ],
        ),
    };
    let same = field.is_same();
    let value = |value: Option<&String>, tint: rune::Color| {
        let Some(value) = value else {
            return col();
        };
        let ink = if same {
            kit.c.text_muted
        } else {
            kit.c.text_base
        };
        let words = whole_copy(or_none(value), |words| room.text(words))
            .font(kit.ty.body)
            .color(ink)
            .selectable(true)
            .selection_color(kit.selection())
            .wrap()
            .self_stretch();
        let boxed = col()
            .self_stretch()
            .px(layout.space.control)
            .radius(layout.shape.small)
            .child(words);
        if same { boxed } else { boxed.fill(tint) }
    };
    let label = col()
        .gap(layout.space.hairline)
        .child(
            whole_copy(field.label.clone(), |words| room.text(words))
                .font(kit.ty.ui_medium)
                .color(kit.c.text_base)
                .selectable(true)
                .selection_color(kit.selection())
                .wrap()
                .self_stretch(),
        )
        .child(
            text(state.clone())
                .readable(kit)
                .font(caption(kit))
                .color(kit.c.text_muted)
                .wrap()
                .self_stretch(),
        );
    columns(
        kit,
        Some(label),
        [
            value(earlier, kit.c.danger.bg),
            value(present, kit.c.success.bg),
        ],
        stacked,
    )
    .role("listitem")
    .label(name)
}

/// The fields to show: those with a difference, and the others where they are unfolded.
pub(super) fn chosen_fields(fields: &[ComparedField], unfolded: bool) -> Vec<usize> {
    let all = fields.iter().enumerate();
    all.filter(|(_, field)| unfolded || !field.is_same())
        .map(|(at, _)| at)
        .collect()
}

/// The list of the fields, of which only the rows in view are built.
pub(super) fn fields<S: 'static>(
    key: &str,
    fields: &Arc<[ComparedField]>,
    [unfolded, stacked]: [bool; 2],
    version: u64,
    kit: &Kit,
    messages: &Messages,
) -> El {
    let layout = measures(kit);
    let shown = Rc::new(chosen_fields(fields, unfolded));
    let height = kit.ty.ui_medium.line_height
        + caption(kit).line_height
        + layout.space.hairline
        + 2.0 * layout.space.control
        + if stacked {
            kit.ty.body.line_height + layout.space.hairline
        } else {
            0.0
        };
    let (of_keys, keyed, places) = (key.to_owned(), Arc::clone(fields), Rc::clone(&shown));
    let (rows, kit_of_rows, texts) = (Arc::clone(fields), kit.clone(), messages.clone());
    let room = Room::new();
    let list = col()
        .w_full()
        .growth(GrowthSpec::default())
        .virtual_rows(
            shown.len(),
            height,
            move |_: &S, at| match places.get(at).and_then(|&at| keyed.get(at)) {
                Some(field) => format!("{of_keys}/field/{}", field.id.key_part()).into(),
                None => format!("{of_keys}/gone-field/{at}").into(),
            },
            move |_: &S, at| match shown.get(at).and_then(|&at| rows.get(at)) {
                Some(field) => field_row(&kit_of_rows, &texts, &room, field, stacked),
                None => col(),
            },
        )
        .virtual_rows_version(version);
    let scroll = col()
        .key(format!("{key}/fields"))
        .role("list")
        .label(messages.history.clone())
        .focusable(true)
        .grow(1.0)
        .min_h(0.0)
        .self_stretch()
        .scroll(ScrollSpec::default())
        .child(list);
    col()
        .grow(1.0)
        .min_h(0.0)
        .self_stretch()
        .child(head(kit, messages, stacked))
        .child(scroll)
}
