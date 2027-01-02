//! What shows while a user edits a hierarchy, a network or a topology: the line of buttons, what is
//! held and where it lands, the box for a name and the choice of a target.

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{Color, El, Key, KeyEvent, TextEdit, Tx, col, el, row, text};
use rune_kit::{Button, ButtonVariant, Kit, TextInput, glyphs};

use super::board::Board;
use super::editing::{
    Carried, Choosing, Doing, Edited, Hand, Landing, Naming, Purpose, Spot, Subject, Tool, handle,
    keep_short, reach,
};
use super::listing::{PAGE, columns, pages, quiet};
use super::pane;
use crate::model::base::{Id, effort};
use crate::view::messages::{GraphMessages, fill};
use crate::view::patterns::{Act, FoldedLine, ToolItem};
use crate::view::render::{Mark, marks};
use crate::view::tokens::{Design, GraphTokens, caption, measures};

/// How much of a part shows at its old place while the pointer holds it.
pub(super) const LEFT_BEHIND: f32 = 0.4;

/// The color of what says that something can land here. Not the accent: that of a brand may be red,
/// which would say the opposite.
fn landing_ink(kit: &Kit) -> Color {
    kit.c.info.icon
}

/// The line of buttons that change the drawing.
pub(super) fn line<S: 'static, H: Hand<S>>(
    state: &H::State,
    hand: &H,
    kit: &Kit,
    layer: &mut Vec<El>,
) -> El {
    let words = kit.ext::<GraphMessages>();
    let folds = hand.clone();
    let key = format!("{}/edit", state.key());
    let mut line = FoldedLine::new(&key, words.edit.clone(), move |s: &mut S| {
        &mut folds.state(s).edits_mut().tools
    });
    for (part, name, redo) in [("undo", &words.undo, false), ("redo", &words.redo, true)] {
        let hand = hand.clone();
        let act: Act<S> = Rc::new(move |s, tx| hand.step(s, redo, tx));
        let item = ToolItem::action(Id::new(part), name)
            .keep(if redo { 4 } else { 6 })
            .ended(!state.edits().steps[usize::from(redo)]);
        line.add(item, act);
    }
    for Tool {
        part,
        label,
        doing,
        keep,
    } in state.tools(&words)
    {
        let item = ToolItem::action(Id::new(part), label);
        let item = match keep {
            Some(keep) => item.keep(keep),
            None => item.in_menu(),
        };
        let item = if part.starts_with("add") {
            item.icon(&glyphs::PLUS)
        } else {
            item
        };
        let item = item.disabled(doing.is_none());
        let hand = hand.clone();
        let act: Act<S> = match doing {
            None => Rc::new(|_, _| {}),
            Some(Doing::Name(subject)) => {
                Rc::new(move |s, tx| hand.act(s, Doing::Name(subject.clone()), tx))
            }
            Some(Doing::Choose(purpose)) => {
                Rc::new(move |s, tx| hand.act(s, Doing::Choose(purpose), tx))
            }
            Some(Doing::Change(change, said)) => Rc::new(move |s, tx| {
                hand.act(s, Doing::Change(change.clone(), said.clone()), tx);
            }),
        };
        line.add(item, act);
    }
    let keys = hand.clone();
    let line = line.build(&state.edits().tools, kit, layer);
    line.on_key(move |s: &mut S, event: &KeyEvent, tx: &mut Tx| {
        keys.step_key(s, event, tx).unwrap_or(false)
    })
}

/// Puts the drawing into `frame`, with the line of buttons where editing is on: above it, or on a phone
/// below it, near the thumb, so that the drawing begins higher.
pub(super) fn framed(frame: El, line: Option<El>, pane: El, key: &str, kit: &Kit) -> El {
    if pane::narrow(&format!("{key}/pane"), kit) {
        // What stands below it on a phone must not press the drawing flat; the page scrolls.
        let least = pane::least_height(kit) * 2.0 / 3.0;
        frame.child(pane.min_h(least)).children(line)
    } else {
        frame.children(line).child(pane)
    }
}

/// What lies over the drawing: the handle for a link, what is held, and the box for a name.
pub(super) fn over<S: 'static, H: Hand<S>>(
    state: &H::State,
    hand: &H,
    viewport: [f32; 2],
    kit: &Kit,
) -> Vec<El> {
    let edits = state.edits();
    let mut out = Vec::new();
    match edits.carried.as_ref().filter(|c| c.moved) {
        Some(carried) => out.extend(held(state, carried, viewport, kit)),
        None => out.extend(handle(state, kit).map(|at| grip(state.key(), at, kit))),
    }
    if let Some(naming) = &edits.naming {
        out.push(name_box(state, naming, hand, viewport, kit));
    }
    out
}

/// The round handle beside a part. It is no button: the line of buttons does the same.
fn grip(key: &str, [x, y]: [f32; 2], kit: &Kit) -> El {
    let layout = measures(kit);
    let tokens = kit.ext::<GraphTokens>();
    let side = layout.icon.regular + layout.space.control;
    let half = reach(kit).max(side / 2.0);
    el().key(format!("{key}/link-handle"))
        .a11y_hidden()
        .absolute(x - half, y - half)
        .size(2.0 * half, 2.0 * half)
        .items_center()
        .justify_center()
        .child(
            el().size(side, side)
                .items_center()
                .justify_center()
                .radius(layout.shape.full)
                .fill(kit.c.bg_base)
                .border(layout.shape.line_strong, tokens.highlight)
                .child(rune::icon(&glyphs::ARROW_RIGHT, layout.icon.small).color(kit.c.text_base)),
        )
}

fn on_pane(board: &Board, [x, y, w, h]: [f32; 4]) -> [f32; 4] {
    let ([a, b], [c, d]) = (board.place([x, y]), board.place([x + w, y + h]));
    [a, b, c - a, d - b]
}

/// What the pointer holds and where it would land.
fn held<T: Edited>(state: &T, carried: &Carried, viewport: [f32; 2], kit: &Kit) -> Vec<El> {
    let layout = measures(kit);
    let ink = landing_ink(kit);
    let board = state.board();
    let pointer = board.place(carried.at);
    let mut drawn = Vec::new();
    let landing = carried.landing.as_ref();
    if let Some(place) = landing.filter(|l| l.fits).and_then(|l| l.mark) {
        let [x, y, w, h] = on_pane(board, place);
        // A place between two parts is a bar, a part gets a frame around it.
        if matches!(landing.map(|l| &l.spot), Some(Spot::Between(..))) {
            let line = layout.shape.line_strong * 2.0;
            let (w, h) = (w.max(line), h.max(line));
            drawn.push(Mark::Filled(
                [x - line / 2.0, y - line / 2.0, w, h],
                line / 2.0,
                ink,
            ));
        } else {
            let out = layout.space.hairline;
            let frame = [x - out, y - out, w + 2.0 * out, h + 2.0 * out];
            drawn.push(Mark::Filled(frame, layout.shape.control, ink.alpha(0.12)));
            drawn.push(Mark::Frame(frame, layout.shape.line_strong, ink));
        }
    }
    let room = state.room(&Subject::Part(carried.id.clone()));
    if carried.link
        && let Some([x, y, w, h]) = room.map(|room| on_pane(board, room))
    {
        let from = [x + w / 2.0, y + h / 2.0];
        drawn.push(Mark::Line([from, pointer], layout.shape.line_strong, ink));
        let dot = layout.space.related;
        let end = [pointer[0] - dot / 2.0, pointer[1] - dot / 2.0, dot, dot];
        drawn.push(Mark::Filled(end, dot / 2.0, ink));
    }
    let mut out = vec![marks(format!("{}/landing", state.key()), drawn)];
    let free = matches!(landing.map(|l| &l.spot), Some(Spot::At(_)));
    if !carried.link && !free {
        out.push(ghost(&state.name_of(&carried.id), pointer, kit));
    }
    if let Some(landing) = landing.filter(|l| !l.said.is_empty()) {
        out.push(pill(landing, pointer, viewport, kit));
    }
    out
}

/// The name of what is held, at the pointer.
fn ghost(name: &str, [x, y]: [f32; 2], kit: &Kit) -> El {
    let layout = measures(kit);
    let plate = el()
        .absolute(x + layout.space.related, y + layout.space.related)
        .a11y_hidden()
        // It goes along with the pointer, so nobody can select it.
        .selection_enabled(false)
        .max_w(layout.size.touch * 4.0)
        .px(layout.space.group)
        .py(layout.space.control)
        .radius(layout.shape.control)
        .fill(kit.c.bg_base)
        .border(layout.shape.line, kit.ext::<GraphTokens>().node_border)
        .child(
            text(effort::name(name))
                .font(kit.ty.ui_medium)
                .color(kit.c.text_base)
                .truncate(),
        );
    kit.elevate(plate, &kit.ext::<Design>().level[2].shadow)
}

/// Where it would land, in words, above the pointer.
fn pill(landing: &Landing, [x, y]: [f32; 2], [wide, _]: [f32; 2], kit: &Kit) -> El {
    let layout = measures(kit);
    let room = layout.size.touch * 5.0;
    let high = layout.size.row;
    // At the right edge it stands on the other side of the pointer.
    let left = (x + layout.space.related).min(wide - room).max(0.0);
    let top = y - high - layout.space.related;
    let top = if top < 0.0 { y + 2.0 * high } else { top };
    let words = text(effort::name(&landing.said))
        .font(caption(kit))
        .color(kit.c.text_base)
        .truncate();
    let ink = if landing.fits {
        landing_ink(kit)
    } else {
        kit.c.border_muted
    };
    let place = row().absolute(left, top).w(room).a11y_hidden();
    place.selection_enabled(false).child(
        row()
            .items_center()
            .max_w_full()
            .h(high)
            .px(layout.space.related)
            .radius(layout.shape.full)
            .fill(kit.c.bg_base)
            .border(layout.shape.line, ink)
            .child(words),
    )
}

/// The box in which a name is typed, at the part or, on a phone, at the top, clear of its keyboard.
fn name_box<S: 'static, H: Hand<S>>(
    state: &H::State,
    naming: &Naming,
    hand: &H,
    viewport: [f32; 2],
    kit: &Kit,
) -> El {
    let words = kit.ext::<GraphMessages>();
    let layout = measures(kit);
    let second = state.second(&naming.subject, &words);
    let labels: Vec<String> = std::iter::once(words.name.clone()).chain(second).collect();
    let fields = labels.iter().zip(&naming.texts).enumerate();
    let fields = fields.map(|(at, (label, edit))| {
        let (edits, takes, keys) = (hand.clone(), hand.clone(), hand.clone());
        let writes = hand.clone();
        TextInput::new(edit)
            .label(label.clone())
            .placeholder(label.clone())
            .width(None)
            .on_edit(move |s: &mut S| text_of(edits.state(s), at))
            .on_change(move |s: &mut S, _: &mut Tx| {
                if let Some(naming) = &mut writes.state(s).edits_mut().naming {
                    naming.write(at);
                }
            })
            .on_submit(move |s: &mut S, tx: &mut Tx| takes.take_name(s, tx))
            .on_key_preview(move |s: &mut S, event: &KeyEvent, tx: &mut Tx| {
                if event.key != Key::Escape {
                    return false;
                }
                keys.drop_name(s, tx);
                true
            })
            .build(kit)
            .key(format!("{}/name/{at}", state.key()))
            .w_full()
    });
    let fields: Vec<El> = fields.collect();
    let button = |part: &str, name: &str, variant, press| {
        Button::new(name.to_owned())
            .variant(variant)
            .press_on_return(true)
            .on_press(press)
            .build(kit)
            .key(format!("{}/name/{part}", state.key()))
    };
    let buttons = row()
        .gap(layout.space.related)
        .child(button(
            "done",
            &words.done,
            ButtonVariant::Contrast,
            hand.press(|hand, s, tx| hand.take_name(s, tx)),
        ))
        .child(button(
            "cancel",
            &words.cancel,
            ButtonVariant::Neutral,
            hand.press(|hand, s, tx| hand.drop_name(s, tx)),
        ));
    let margin = layout.space.related;
    let narrow = viewport[0] < pane::phone(kit);
    let wide = if narrow {
        viewport[0] - 2.0 * margin
    } else {
        layout.size.touch * 6.0
    };
    let row_high = layout.size.row.max(layout.target) + layout.space.related;
    let high = (labels.len() + 1) as f32 * row_high + layout.space.group;
    let at = match &naming.subject {
        Subject::New(near) | Subject::NewGroup(near) => near.clone().map(Subject::Part),
        own => Some(own.clone()),
    };
    let room = at.and_then(|at| state.room(&at));
    let [x, y] = match room.map(|room| on_pane(state.board(), room)) {
        _ if narrow => [margin, margin],
        // Something new comes below what it belongs to.
        Some([x, y, _, h]) if matches!(naming.subject, Subject::New(_) | Subject::NewGroup(_)) => {
            [x, y + h + margin]
        }
        Some([x, y, ..]) => [x, y],
        None => [(viewport[0] - wide) / 2.0, (viewport[1] - high) / 2.0],
    };
    let within = |v: f32, side: f32, far: f32| v.min(far - side - margin).max(margin);
    let plate = col()
        .key(format!("{}/name", state.key()))
        .role("group")
        .label(match &naming.subject {
            Subject::New(_) | Subject::NewGroup(_) => words.palette.clone(),
            _ => words.rename.clone(),
        })
        .absolute(within(x, wide, viewport[0]), within(y, high, viewport[1]))
        .w(wide)
        .gap(layout.space.related)
        .px(layout.space.related)
        .py(layout.space.related)
        .radius(layout.shape.control)
        .fill(kit.ext::<Design>().level[2].surface)
        .border(layout.shape.line, kit.c.border_muted)
        // A press beside the fields is none on the drawing.
        .on_drag(|_: &mut S, _, _| {})
        .children(fields)
        .child(buttons);
    kit.elevate(plate, &kit.ext::<Design>().level[2].shadow)
}

/// The text of a field. Rune asks for it once more when the box has just gone.
fn text_of<T: Edited>(state: &mut T, at: usize) -> &mut TextEdit {
    let edits = state.edits_mut();
    match &mut edits.naming {
        Some(naming) => &mut naming.texts[at],
        None => &mut edits.spare,
    }
}

fn find_of<T: Edited>(state: &mut T) -> &mut TextEdit {
    let edits = state.edits_mut();
    match &mut edits.choosing {
        Some(choosing) => &mut choosing.find,
        None => &mut edits.spare,
    }
}

/// The list in which the target of a link or a move is chosen.
pub(super) fn choice<S: 'static, H: Hand<S>>(
    state: &H::State,
    choosing: &Choosing,
    hand: &H,
    kit: &Kit,
) -> El {
    let words = kit.ext::<GraphMessages>();
    let layout = measures(kit);
    let key = format!("{}/choice", state.key());
    let title = match choosing.purpose {
        Purpose::Link => &words.link_name_with,
        Purpose::Unlink => &words.unlink_name_from,
        Purpose::Place if state.links() => &words.move_name_into,
        Purpose::Place => &words.move_name_below,
    };
    let title = fill(
        title,
        &[("name", &effort::name(&state.name_of(&choosing.from)))],
    );
    let wanted = choosing.find.text.trim().to_lowercase();
    let named = state.targets(choosing.purpose, &choosing.from).into_iter();
    let named = named.map(|to| {
        let name = to.as_ref().map(|to| state.full_name(to, &words));
        let name = name.unwrap_or_else(|| words.top_level.clone());
        (to, name)
    });
    let found =
        named.filter(|(_, name)| wanted.is_empty() || name.to_lowercase().contains(&wanted));
    let found: Vec<_> = found.collect();
    let entries = found.iter().skip(choosing.page * PAGE).take(PAGE);
    let entries = entries.map(|(to, name)| {
        let part = to
            .as_ref()
            .map_or("top".to_owned(), |to| format!("to/{}", to.key_part()));
        let to = to.clone();
        Button::new(effort::name(name).into_owned())
            .variant(ButtonVariant::Ghost)
            .press_on_return(true)
            .on_press(hand.press(move |hand, s, tx| hand.take_choice(s, to.clone(), tx)))
            .build(kit)
            .key(format!("{key}/{part}"))
    });
    let entries: Vec<El> = entries.collect();
    let none = entries
        .is_empty()
        .then(|| quiet(words.nothing_fits.clone(), kit));
    let (edits, typed, keys) = (hand.clone(), hand.clone(), hand.clone());
    let first = found.first().map(|(to, _)| to.clone());
    let field = TextInput::new(&choosing.find)
        .label(words.find.clone())
        .placeholder(words.find.clone())
        .on_edit(move |s: &mut S| find_of(edits.state(s)))
        .on_change(move |s: &mut S, tx: &mut Tx| {
            if let Some(choosing) = &mut typed.state(s).edits_mut().choosing {
                choosing.page = 0;
                keep_short(&mut choosing.find);
            }
            tx.instant();
        })
        .on_key_preview(move |s: &mut S, event: &KeyEvent, tx: &mut Tx| {
            match (&event.key, &first) {
                (Key::Escape, _) => keys.end_choosing(s, tx),
                (Key::Enter, Some(to)) => keys.take_choice(s, to.clone(), tx),
                _ => return false,
            }
            true
        })
        .build(kit)
        .key(format!("{key}/find"));
    let cancel = Button::new(words.cancel.clone())
        .press_on_return(true)
        .on_press(hand.press(|hand, s, tx| hand.end_choosing(s, tx)))
        .build(kit)
        .key(format!("{key}/cancel"));
    let room = pane::viewport(&format!("{}/pane", state.key()), kit)[0];
    let turn = |page: usize| {
        hand.press(move |hand, s, tx| {
            if let Some(choosing) = &mut hand.state(s).edits_mut().choosing {
                choosing.page = page;
            }
            tx.instant();
        })
    };
    col()
        .key(key.clone())
        .role("group")
        .label(title.clone())
        .self_stretch()
        .gap(layout.space.related)
        .child(
            text(title)
                .readable(kit)
                .font(caption(kit))
                .color(kit.c.text_base),
        )
        .child(
            row()
                .items_center()
                .gap(layout.space.related)
                .child(field.w(0.0).grow(1.0).max_w(layout.size.touch * 5.0))
                .child(cancel),
        )
        .children(none)
        .child(columns(entries, 3.9, room, kit))
        .children(pages(&key, choosing.page, found.len(), turn, kit))
}
