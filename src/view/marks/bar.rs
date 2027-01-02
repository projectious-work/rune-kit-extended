//! The line with the tools.

use std::rc::Rc;

use rune::{El, Icon, Tx, el, row};
use rune_kit::{Kit, TextInput};

use super::layer::Link;
use super::state::MarksState;
use crate::model::base::Id;
use crate::model::marks::{MARK_TINTS, MarkChange, MarkKind};
use crate::view::messages::{MarkMessages, fill};
use crate::view::patterns::{FoldedLine, ToolChoice, ToolItem};
use crate::view::tokens::{MarkTokens, measures};

static PIN: Icon = Icon {
    name: "mark-point",
    view: 16.0,
    body: r#"<path d="M8 14S12.5 9.6 12.5 6.5A4.5 4.5 0 0 0 3.5 6.5C3.5 9.6 8 14 8 14Z" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round" fill="none"/><circle cx="8" cy="6.5" r="1.5" fill="currentColor"/>"#,
};

static CIRCLE: Icon = Icon {
    name: "mark-circle",
    view: 16.0,
    body: r#"<path d="M4.5 4.2C7.5 2.2 13.5 3 13.7 7.4C13.9 11.6 8.6 13.4 5.2 12.2C1.8 11 1.6 6.9 4.4 5C5.6 4.2 7.2 3.8 9 3.9" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" fill="none"/>"#,
};

static UNDERLINE: Icon = Icon {
    name: "mark-underline",
    view: 16.0,
    body: r#"<path d="M4.5 2.8V7A3.5 3.5 0 0 0 11.5 7V2.8M3.5 13.2H12.5" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" fill="none"/>"#,
};

static HIGHLIGHT: Icon = Icon {
    name: "mark-highlight",
    view: 16.0,
    body: r#"<path d="M9.8 2.8L13.2 6.2L7.6 11.8H4.2V8.4ZM8 4.6L11.4 8" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round" fill="none"/><path d="M2.5 14H13.5" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" fill="none"/>"#,
};

static FRAME: Icon = Icon {
    name: "mark-frame",
    view: 16.0,
    body: r#"<rect x="2.5" y="3.5" width="11" height="9" rx="1" stroke="currentColor" stroke-width="1.3" fill="none"/><path d="M5 10C6.2 7.5 7 7.5 7 9.2C7 10.6 8.4 8.2 9 8.8C9.5 9.4 10 9.6 11 9.2" stroke="currentColor" stroke-width="1.1" stroke-linecap="round" fill="none"/>"#,
};

static COLOR: Icon = Icon {
    name: "mark-color",
    view: 16.0,
    body: r#"<path d="M8 2.5C8 2.5 12.3 7 12.3 9.6A4.3 4.3 0 0 1 3.7 9.6C3.7 7 8 2.5 8 2.5Z" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round" fill="none"/>"#,
};

static SHOW: Icon = Icon {
    name: "mark-show",
    view: 16.0,
    body: r#"<path d="M1.8 8S4 3.8 8 3.8S14.2 8 14.2 8S12 12.2 8 12.2S1.8 8 1.8 8Z" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round" fill="none"/><circle cx="8" cy="8" r="1.9" stroke="currentColor" stroke-width="1.3" fill="none"/>"#,
};

static LIST: Icon = Icon {
    name: "mark-comments",
    view: 16.0,
    body: r#"<path d="M2.8 3.5H13.2V10.8H8L5 13.3V10.8H2.8Z" stroke="currentColor" stroke-width="1.3" stroke-linejoin="round" fill="none"/>"#,
};

static REMOVE: Icon = Icon {
    name: "mark-delete",
    view: 16.0,
    body: r#"<path d="M3 4.5H13M6.3 4.5V3H9.7V4.5M4.3 4.5L4.9 13H11.1L11.7 4.5M6.8 7V10.7M9.2 7V10.7" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

static MOVE: Icon = Icon {
    name: "mark-move",
    view: 16.0,
    body: r#"<path d="M8 2.5V13.5M2.5 8H13.5M6.3 4.2L8 2.5L9.7 4.2M6.3 11.8L8 13.5L9.7 11.8M4.2 6.3L2.5 8L4.2 9.7M11.8 6.3L13.5 8L11.8 9.7" stroke="currentColor" stroke-width="1.2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

/// The name of a kind of marks.
pub(super) fn named(kind: MarkKind, messages: &MarkMessages) -> &str {
    match kind {
        MarkKind::Pin => &messages.pin,
        MarkKind::Circle => &messages.circle,
        MarkKind::Underline => &messages.underline,
        MarkKind::Highlight => &messages.highlight,
        MarkKind::Frame => &messages.frame,
    }
}

fn icon(kind: MarkKind) -> &'static Icon {
    match kind {
        MarkKind::Pin => &PIN,
        MarkKind::Circle => &CIRCLE,
        MarkKind::Underline => &UNDERLINE,
        MarkKind::Highlight => &HIGHLIGHT,
        MarkKind::Frame => &FRAME,
    }
}

/// The tools, and what can be done with the mark that is chosen.
pub(super) fn bar<S: 'static>(
    link: &Link<S>,
    state: &MarksState,
    kit: &Kit,
    layer: &mut Vec<El>,
) -> El {
    drawn(link, state, kit, layer, true)
}

/// The story: the tools with one of them in use.
#[cfg(feature = "stories")]
pub(in crate::view) fn story_bar(kit: &Kit) -> El {
    let mut state = MarksState::new("story-marks");
    state.set_user(Id::new("ada"), "Ada");
    state.set_tool(Some(MarkKind::Circle));
    drawn(&Link::of_state(), &state, kit, &mut Vec::new(), false)
}

/// A bar that is not `live` does not measure its room, as a story needs it.
fn drawn<S: 'static>(
    link: &Link<S>,
    state: &MarksState,
    kit: &Kit,
    layer: &mut Vec<El>,
    live: bool,
) -> El {
    let messages = kit.ext::<MarkMessages>();
    let layout = measures(kit);
    let folds = link.clone();
    let key = format!("{}/tools", link.key);
    let mut line = FoldedLine::new(&key, messages.tools.clone(), move |s: &mut S| {
        &mut folds.get_mut(s).fold
    });
    debug_assert!(
        live || cfg!(feature = "stories"),
        "only a story is a picture"
    );
    #[cfg(feature = "stories")]
    if !live {
        line = line.still();
    }
    let writes = link.writes(state);
    if writes {
        for (rank, kind) in MarkKind::ALL.into_iter().enumerate() {
            let on = state.tool == Some(kind) && state.moving.is_none();
            let item = ToolItem::switch(Id::new(kind.name()), named(kind, &messages), on);
            let own = link.clone();
            let take = move |s: &mut S, tx: &mut Tx| {
                let state = own.get_mut(s);
                let on = state.tool == Some(kind) && state.moving.is_none();
                state.set_tool((!on).then_some(kind));
                super::tools::taken(&own, s, tx);
            };
            line.add(
                item.icon_only(icon(kind)).keep(1 + rank as u8),
                Rc::new(take),
            );
        }
        line = line.menu(colors(state, &messages), {
            let own = link.clone();
            move |s: &mut S, id: &Id, tx: &mut Tx| {
                if let Ok(tint) = id.as_str().parse() {
                    paint(&own, s, tint, tx);
                }
            }
        });
    }
    let chosen = state.active.as_ref().and_then(|id| state.book.get(id));
    if let Some(mark) = chosen.filter(|_| writes) {
        let (own, id) = (link.clone(), mark.id.clone());
        let item = ToolItem::switch(Id::new("move"), &messages.place, state.moving.is_some());
        let place = move |s: &mut S, tx: &mut Tx| {
            let state = own.get_mut(s);
            let kind = state.book.get(&id).map(|mark| mark.kind);
            let moves = state.moving.is_none();
            state.set_tool(kind.filter(|_| moves));
            state.moving = state.tool.map(|_| id.clone());
            super::tools::taken(&own, s, tx);
        };
        line.add(item.icon_only(&MOVE).keep(8), Rc::new(place));
        let (own, id) = (link.clone(), mark.id.clone());
        let item = ToolItem::action(Id::new("remove"), &messages.remove);
        let remove = move |s: &mut S, tx: &mut Tx| {
            own.send(s, MarkChange::Remove(id.clone()), None, tx);
        };
        line.add(item.icon_only(&REMOVE).keep(7), Rc::new(remove));
    }
    let own = link.clone();
    let item = ToolItem::switch(Id::new("show"), &messages.show, !state.hidden);
    let show = move |s: &mut S, _: &mut Tx| {
        let state = own.get_mut(s);
        state.set_shown(state.hidden);
    };
    line.add(item.icon_only(&SHOW).keep(9), Rc::new(show));
    let own = link.clone();
    let item = ToolItem::switch(Id::new("list"), &messages.list, state.listed);
    let list = move |s: &mut S, _: &mut Tx| {
        let state = own.get_mut(s);
        state.listed = !state.listed;
    };
    line.add(item.icon_only(&LIST).keep(6), Rc::new(list));
    let framed = chosen.filter(|mark| writes && mark.kind == MarkKind::Frame);
    let label = framed.map(|mark| label(link, state, mark.id.clone(), kit, &messages));
    row()
        .key(format!("{}/bar", link.key))
        .self_stretch()
        .items_center()
        .gap(layout.space.related)
        .px(layout.space.related)
        .py(layout.space.control)
        .child(line.beside(&state.fold, kit, layer))
        .children(label)
        .children(writes.then(|| swatch(state, kit)))
}

/// The color that the next mark has.
fn swatch(state: &MarksState, kit: &Kit) -> El {
    let layout = measures(kit);
    let tokens = kit.ext::<MarkTokens>();
    let tint = usize::from(tint(state)).min(tokens.line.len() - 1);
    let side = layout.icon.regular;
    el().size(side, side)
        .radius(layout.shape.full)
        .fill(tokens.line[tint])
        .a11y_hidden()
}

/// The color of the chosen mark, or of the next one.
fn tint(state: &MarksState) -> u8 {
    let chosen = state.active.as_ref().filter(|_| state.tool.is_none());
    let chosen = chosen.and_then(|id| state.book.get(id));
    chosen.map_or_else(|| state.tint(), |mark| mark.tint)
}

fn colors(state: &MarksState, messages: &MarkMessages) -> ToolItem {
    let now = tint(state);
    let choices = (0..MARK_TINTS).map(|tint| {
        let name = fill(&messages.color_of, &[("number", &(tint + 1).to_string())]);
        ToolChoice::of(Id::new(tint.to_string()), name, tint == now)
    });
    let item = ToolItem::menu(Id::new("color"), &messages.color, choices);
    item.icon_only(&COLOR).keep(10)
}

/// Gives the chosen mark a color, or the next one while a tool is used.
fn paint<S: 'static>(link: &Link<S>, s: &mut S, tint: u8, tx: &mut Tx) {
    let state = link.get_mut(s);
    state.set_tint(tint);
    let chosen = state.active.as_ref().filter(|_| state.tool.is_none());
    let Some(mark) = chosen.and_then(|id| state.book.get(id)) else {
        return;
    };
    if mark.tint != state.tint() {
        let change = MarkChange::Style {
            mark: mark.id.clone(),
            label: mark.label.clone(),
            tint: state.tint(),
        };
        link.send(s, change, None, tx);
    }
}

/// The field for the label of a frame. Enter, or leaving it, gives the frame the label.
fn label<S: 'static>(
    link: &Link<S>,
    state: &MarksState,
    mark: Id,
    kit: &Kit,
    messages: &MarkMessages,
) -> El {
    let [edits, sends, leaves] = std::array::from_fn(|_| link.clone());
    let own = mark.clone();
    TextInput::new(&state.label)
        .label(messages.label.clone())
        .placeholder(messages.label.clone())
        .on_edit(move |s: &mut S| &mut edits.get_mut(s).label)
        .on_submit(move |s: &mut S, tx: &mut Tx| name(&sends, s, &mark, tx))
        .on_blur(move |s: &mut S, tx: &mut Tx| name(&leaves, s, &own, tx))
        .build(kit)
        .key(format!("{}/label", link.key))
        .w(measures(kit).size.touch * 4.0)
}

fn name<S: 'static>(link: &Link<S>, s: &mut S, mark: &Id, tx: &mut Tx) {
    let state = link.get_mut(s);
    let label = state.label.text.trim().to_owned();
    let Some(mark) = state.book.get(mark).filter(|mark| mark.label != label) else {
        return;
    };
    let change = MarkChange::Style {
        mark: mark.id.clone(),
        label,
        tint: mark.tint,
    };
    link.send(s, change, None, tx);
}
