//! What stands around the source: the buttons, the quick look and the list of problems.

use rune::{El, ScrollSpec, Tx, col, icon, row, text as words};
use rune_kit::{Button, ButtonVariant, Kit, glyphs};

use super::{LatexEvent, LatexState, Link};
use crate::model::base::effort::{Room, name};
use crate::model::latex::{LatexNote, LatexNoteKind, LatexPieceKind};
use crate::view::math::MathView;
use crate::view::messages::{LatexMessages, MathMessages, fill};
use crate::view::tokens::{Readable, caption, measures, whole_copy};

/// The most problems that the list shows.
const MOST_ROWS: usize = 200;
/// How high the quick look and the list become before they scroll, in points.
const HIGH: f32 = 180.0;

pub(super) fn bar<S: 'static>(
    link: &Link<S>,
    state: &LatexState,
    texts: &LatexMessages,
    kit: &Kit,
) -> El {
    let layout = measures(kit);
    let (builds, shows) = (link.clone(), link.clone());
    let building = state.is_building();
    let (mut build, mut show) = (
        Button::new(if building {
            texts.building.clone()
        } else {
            texts.build.clone()
        })
        .variant(ButtonVariant::Contrast)
        .press_on_return(true),
        Button::new(texts.show.clone())
            .variant(ButtonVariant::Outline)
            .press_on_return(true),
    );
    if !link.still {
        build = build.on_press(move |s: &mut S, tx: &mut Tx| builds.build(s, tx));
        show = show.on_press(move |s: &mut S, tx: &mut Tx| shows.show(s, tx));
    }
    let build = build.build(kit).key(format!("{}/build", link.key));
    let show = show.build(kit).key(format!("{}/show", link.key));
    let old = state.is_old() && !building;
    let note = old.then(|| {
        words(texts.old.clone())
            .readable(kit)
            .font(caption(kit))
            .color(kit.c.text_muted)
            .wrap()
            .grow(1.0)
            .min_w(0.0)
    });
    row()
        .key(format!("{}/bar", link.key))
        .role("toolbar")
        .label(texts.tools.clone())
        .focus_group()
        .self_stretch()
        .items_center()
        .gap(layout.space.related)
        .child(build)
        .children(state.is_built().then_some(show))
        .children(note)
}

/// A named part below the source.
fn panel(key: String, title: String, kit: &Kit) -> El {
    let layout = measures(kit);
    col()
        .key(key)
        .role("group")
        .label(title.clone())
        .self_stretch()
        .gap(layout.space.related)
        .child(
            words(title)
                .readable(kit)
                .font(kit.ty.ui_medium)
                .color(kit.c.text_strong)
                .wrap(),
        )
}

/// The formula or drawing at the caret as it will look.
pub(super) fn preview<S: 'static>(
    link: &Link<S>,
    state: &LatexState,
    draws: Option<&super::Draw>,
    texts: &LatexMessages,
    kit: &Kit,
) -> Option<El> {
    let (piece, formula) = state.piece()?;
    let layout = measures(kit);
    let quiet = |line: String| {
        words(line)
            .readable(kit)
            .font(caption(kit))
            .color(kit.c.text_muted)
            .wrap()
    };
    // What is left out stands below the picture, where nothing has to be scrolled.
    let mut less = Vec::new();
    let shown = match (piece.kind, formula) {
        (LatexPieceKind::Drawing, _) => match draws.and_then(|draws| draws(&piece.code, kit)) {
            Some(own) => own,
            None => {
                less = left_out(state, texts, kit);
                sketch(link, state, texts, kit).unwrap_or_else(quiet)
            }
        },
        (_, Some(Ok(formula))) => {
            MathView::new(formula).build(format!("{}/formula", link.key), kit)
        }
        (_, Some(Err(error))) => quiet(fill(
            &texts.formula_later,
            &[("reason", &kit.ext::<MathMessages>().fault(error))],
        )),
        (_, None) => return None,
    };
    let shown = col()
        .key(format!("{}/look", link.key))
        .self_stretch()
        .max_h(HIGH)
        .padding(layout.space.control)
        .radius(layout.shape.control)
        .fill(kit.c.layer_01)
        .scroll(ScrollSpec::default())
        .child(shown);
    let panel = panel(format!("{}/preview", link.key), texts.preview.clone(), kit);
    Some(panel.child(shown).children(less.into_iter().map(quiet)))
}

/// What the picture of a drawing does not show: the first of it, and how much there is more.
#[cfg(feature = "drawings")]
fn left_out(state: &LatexState, texts: &LatexMessages, kit: &Kit) -> Vec<String> {
    use crate::view::messages::DrawingMessages;

    let Some(Ok(sketch)) = state.sketch() else {
        return Vec::new();
    };
    let Some((word, reason, more)) = &sketch.left_out else {
        return Vec::new();
    };
    let mut reason = kit.ext::<DrawingMessages>().say(reason).to_owned();
    if !word.is_empty() {
        reason = fill(&texts.near, &[("words", &reason), ("near", &name(word))]);
    }
    let more = (*more > 0).then(|| fill(&texts.more, &[("count", &more.to_string())]));
    let first = fill(&texts.drawing_part, &[("reason", &reason)]);
    std::iter::once(first).chain(more).collect()
}

#[cfg(not(feature = "drawings"))]
fn left_out(_: &LatexState, _: &LatexMessages, _: &Kit) -> Vec<String> {
    Vec::new()
}

/// A drawing as a whole, or a line that says why it does not show.
#[cfg(feature = "drawings")]
fn sketch<S: 'static>(
    link: &Link<S>,
    state: &LatexState,
    texts: &LatexMessages,
    kit: &Kit,
) -> Result<El, String> {
    use crate::view::messages::DrawingMessages;

    match state.sketch() {
        Some(Ok(sketch)) => {
            let edge = 2.0 * measures(kit).space.control;
            // Before the first layout the width is not known.
            let wide = rune::memo::layout_size(&format!("{}/look", link.key))
                .map_or(HIGH * 2.0, |[wide, _]| wide);
            let room = [(wide - edge).max(1.0), HIGH - edge];
            let picture = crate::view::graph::whole_drawing(&sketch.state, room, kit);
            Ok(picture)
        }
        Some(Err(words)) => {
            let reason = kit.ext::<DrawingMessages>().say(words).to_owned();
            Err(fill(&texts.drawing_fault, &[("reason", &reason)]))
        }
        None => Err(texts.drawing_later.clone()),
    }
}

#[cfg(not(feature = "drawings"))]
fn sketch<S>(_: &Link<S>, _: &LatexState, texts: &LatexMessages, _: &Kit) -> Result<El, String> {
    Err(texts.drawing_later.clone())
}

/// What the last build found.
pub(super) fn problems<S: 'static>(
    link: &Link<S>,
    state: &LatexState,
    texts: &LatexMessages,
    kit: &Kit,
) -> El {
    let count = |kind| {
        let all = state.notes().iter().filter(|note| note.kind == kind);
        all.count()
    };
    let errors = count(LatexNoteKind::Error);
    let title = if !state.is_built() {
        texts.not_built.clone()
    } else if state.notes().is_empty() {
        texts.no_problems.clone()
    } else {
        let others = state.notes().len() - errors;
        fill(
            &texts.problems,
            &[
                ("errors", &errors.to_string()),
                ("warnings", &others.to_string()),
            ],
        )
    };
    let key = format!("{}/problems", link.key);
    // The count is told when a build is done.
    let panel = panel(key.clone(), title.clone(), kit).child(
        row()
            .key(format!("{key}/told"))
            .absolute(0.0, 0.0)
            .role("status")
            .label(title),
    );
    if state.notes().is_empty() {
        return panel;
    }
    let layout = measures(kit);
    let room = Room::new();
    let rows = state.notes().iter().take(MOST_ROWS).enumerate();
    let rows = rows.map(|(at, note)| problem(link, state, (at, note), &room, texts, kit));
    let more = state.notes().len().saturating_sub(MOST_ROWS);
    let more = (more > 0).then(|| {
        words(fill(&texts.more, &[("count", &more.to_string())]))
            .readable(kit)
            .font(caption(kit))
            .color(kit.c.text_muted)
            .wrap()
            .padding(layout.space.control)
    });
    panel.child(
        col()
            .key(format!("{key}/list"))
            .role("list")
            .self_stretch()
            .gap(layout.space.related)
            .max_h(HIGH)
            .radius(layout.shape.control)
            .border(layout.shape.line, kit.c.border_base)
            .scroll(ScrollSpec::default())
            .children(rows.collect::<Vec<_>>())
            .children(more),
    )
}

fn problem<S: 'static>(
    link: &Link<S>,
    state: &LatexState,
    (at, note): (usize, &LatexNote),
    room: &Room,
    texts: &LatexMessages,
    kit: &Kit,
) -> El {
    let layout = measures(kit);
    let (sign, color, kind) = match note.kind {
        LatexNoteKind::Error => (&glyphs::CIRCLE_X, kit.c.danger.icon, &texts.error),
        LatexNoteKind::Warning => (&glyphs::WARNING, kit.c.warning.icon, &texts.warning),
        LatexNoteKind::Layout => (&glyphs::INFO, kit.c.icon_muted, &texts.layout),
    };
    let own = state.is_own(note);
    let line = note.line.map(|line| line.to_string());
    let file = note.file.as_deref().filter(|_| !own);
    let place = |file: Option<&str>| match (file, &line) {
        (Some(file), Some(line)) => fill(&texts.place, &[("file", file), ("line", line)]),
        (Some(file), None) => file.to_owned(),
        (None, Some(line)) => fill(&texts.line, &[("line", line)]),
        (None, None) => String::new(),
    };
    let (whole, place) = (place(file), place(file.map(name).as_deref()));
    let mut said = note.words.clone();
    if let Some(near) = &note.near {
        said = fill(&texts.near, &[("words", &said), ("near", near)]);
    }
    let (all, said) = (said.clone(), room.text(said));
    let part = row()
        .key(format!("{}/problem/{at}", link.key))
        .self_stretch()
        .min_h(layout.target.max(layout.size.row))
        .items_center()
        .gap(layout.space.control)
        .padding(layout.space.control)
        .child(icon(sign, layout.icon.small).color(color))
        .child(
            whole_copy(all, |_| said.clone())
                .readable(kit)
                .font(kit.ty.body)
                .color(kit.c.text_base)
                .wrap()
                .grow(1.0)
                .min_w(0.0),
        );
    let part = if place.is_empty() {
        part
    } else {
        part.child(
            whole_copy(whole, |_| place.clone())
                .readable(kit)
                .font(caption(kit))
                .color(kit.c.text_muted)
                .single_line(),
        )
    };
    let label = format!("{kind}: {said} {place}");
    let label = label.trim_end().to_owned();
    if own && note.line.is_none() {
        return part.role("listitem").label(label);
    }
    let (link, line) = (link.clone(), note.line);
    let file = note.file.clone().filter(|_| !own);
    let part = part
        .role("button")
        .label(label)
        .focusable(true)
        .press_on_return()
        .hover_fill(kit.c.layer_02);
    if link.still {
        return part;
    }
    part.on_press(move |s: &mut S, tx: &mut Tx| match (&file, line) {
        (Some(file), line) => {
            let file = file.clone();
            link.emit(s, LatexEvent::OpenFile { file, line }, tx);
        }
        (None, Some(line)) => (link.get_mut)(s).go_to(line),
        (None, None) => {}
    })
}
