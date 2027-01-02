//! The form as an outline: its pages and sections with a line for each field, which the pointer and
//! the keys move.

use std::rc::Rc;

use rune::{
    Cursor, DragPayload, El, Icon, Key, KeyEvent, PayloadDragOutcome, PayloadHover,
    PayloadHoverPhase, PointerEvent, Tx, TxHandler, col, el, icon, row, text,
};
use rune_kit::{Button, IconButton, IconButtonVariant, Kit, Menu, MenuItem, Placement, glyphs};

use super::link::{Link, handle};
use super::{Aim, Draw, Held, words};
use crate::model::base::Id;
use crate::model::form::{
    DesignField, DesignGroup, DesignPage, DesignPart, DesignPlace, DesignSection,
};
use crate::view::messages::fill;
use crate::view::patterns::signs;
use crate::view::tokens::{Design, Readable, caption, measures, text_roles};

/// What a drag carries, and from which designer.
struct Carried {
    designer: String,
    held: Held,
    /// Whether it is a group, which cannot go into another one.
    group: bool,
}

/// What a line of the outline says.
struct Line<'a> {
    id: &'a Id,
    /// Its name, or what stands for it.
    name: String,
    /// What else there is to say of it.
    details: Vec<String>,
    sign: Option<&'static Icon>,
    size: Level,
    /// Whether it can be copied and carried.
    part: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Level {
    Page,
    Section,
    Part,
}

pub(super) fn view<S: 'static>(link: &Link<S>, draw: &Draw<'_>) -> El {
    let kit = &draw.kit;
    let space = measures(kit).space;
    let pages = draw.design.pages().iter().enumerate();
    let adds = link.clone();
    let add = Button::new(draw.texts.add_page.clone())
        .press_on_return(true)
        .on_press(move |s: &mut S, tx: &mut Tx| adds.add_page(s, tx))
        .build(kit)
        .key(draw.key("add-page"));
    col()
        .key(draw.key("form"))
        .role("group")
        .label(draw.texts.design.clone())
        .w_full()
        .gap(space.group)
        .items_start()
        .child(whole(link, draw))
        .children(pages.map(|(at, design)| page(link, draw, at, design)))
        .child(add)
}

fn page<S: 'static>(link: &Link<S>, draw: &Draw<'_>, at: usize, page: &DesignPage) -> El {
    let (kit, texts, layout) = (&draw.kit, &draw.texts, measures(&draw.kit));
    let number = fill(&texts.page, &[("place", &(at + 1).to_string())]);
    let name = draw.name(&page.title, &number);
    let adds = link.clone();
    let id = page.id.clone();
    let add = Button::new(texts.add_section_short.clone())
        .press_on_return(true)
        .on_press(move |s: &mut S, tx: &mut Tx| adds.add_section(s, &id, tx))
        .build(kit)
        .key(draw.key(&format!("add-section/{}", page.id.key_part())))
        .label(fill(&texts.add_section, &[("page", &name)]));
    let line = Line {
        id: &page.id,
        details: if page.title.trim().is_empty() {
            Vec::new()
        } else {
            vec![number]
        },
        name,
        sign: None,
        size: Level::Page,
        part: false,
    };
    let sections = page.sections.iter().enumerate();
    col()
        .key(draw.key(&format!("page/{}", page.id.key_part())))
        .w_full()
        .gap(layout.space.related)
        .padding(layout.space.related)
        .radius(layout.shape.panel)
        .fill(kit.c.layer_01)
        .border(layout.shape.line, kit.c.border_muted)
        .items_start()
        .child(shown(link, draw, line))
        .children(sections.map(|(at, design)| section(link, draw, at, design)))
        .child(add)
}

fn section<S: 'static>(link: &Link<S>, draw: &Draw<'_>, at: usize, section: &DesignSection) -> El {
    let (kit, texts, layout) = (&draw.kit, &draw.texts, measures(&draw.kit));
    let number = fill(&texts.section, &[("place", &(at + 1).to_string())]);
    let line = Line {
        id: &section.id,
        name: draw.name(&section.title, &number),
        details: section
            .two_columns
            .then(|| texts.set_columns.clone())
            .into_iter()
            .collect(),
        sign: None,
        size: Level::Section,
        part: false,
    };
    let count = section.parts.len();
    let end = DesignPlace::inside(section.id.clone(), count);
    let parts = section.parts.iter().enumerate();
    let parts = parts.map(|(at, part)| {
        let place = DesignPlace::inside(section.id.clone(), at);
        match part {
            DesignPart::Field(field) => self::field(link, draw, place, field),
            DesignPart::Group(group) => self::group(link, draw, place, group),
        }
    });
    let inside = col()
        .w_full()
        .children(parts)
        .child(last(draw, &end, count == 0));
    let card = col()
        .key(draw.key(&format!("section/{}", section.id.key_part())))
        .w_full()
        .padding(layout.space.related)
        .radius(layout.shape.control)
        .fill(kit.c.bg_base)
        .child(shown(link, draw, line))
        .child(inside);
    takes(link, draw, edged(draw, card, &end, true), end, false)
}

fn field<S: 'static>(
    link: &Link<S>,
    draw: &Draw<'_>,
    place: DesignPlace,
    field: &DesignField,
) -> El {
    let texts = &draw.texts;
    let mut details = vec![words::kind(texts, Some(&field.kind))];
    if field.required {
        details.push(texts.required_mark.clone());
    }
    if !field.shown_if.is_empty() {
        details.push(texts.condition_mark.clone());
    }
    let answers = draw.answers_of(&field.id);
    if answers > 0 {
        let count = answers.to_string();
        details.push(fill(&texts.answers_mark, &[("count", &count)]));
    }
    let line = Line {
        id: &field.id,
        name: draw.name(&field.label, &texts.unnamed),
        details,
        sign: Some(words::sign(Some(&field.kind))),
        size: Level::Part,
        part: true,
    };
    stands(link, draw, place, &field.id, shown(link, draw, line))
}

fn group<S: 'static>(
    link: &Link<S>,
    draw: &Draw<'_>,
    place: DesignPlace,
    group: &DesignGroup,
) -> El {
    let (kit, texts, layout) = (&draw.kit, &draw.texts, measures(&draw.kit));
    let mut details = vec![texts.kind_group.clone()];
    if !group.shown_if.is_empty() {
        details.push(texts.condition_mark.clone());
    }
    let line = Line {
        id: &group.id,
        name: draw.name(&group.label, &texts.unnamed),
        details,
        sign: Some(words::sign(None)),
        size: Level::Part,
        part: true,
    };
    let count = group.fields.len();
    let end = DesignPlace::inside(group.id.clone(), count);
    let fields = group.fields.iter().enumerate();
    let fields = fields.map(|(at, design)| {
        let place = DesignPlace::inside(group.id.clone(), at);
        field(link, draw, place, design)
    });
    let inside = col()
        .key(draw.key(&format!("group/{}", group.id.key_part())))
        .w_full()
        .px(layout.space.related)
        .pb(layout.space.related)
        .radius(layout.shape.control)
        .fill(kit.c.layer_01)
        .children(fields)
        .child(last(draw, &end, count == 0));
    let inside = takes(link, draw, edged(draw, inside, &end, false), end, true);
    let card = col()
        .w_full()
        .gap(layout.space.control)
        .child(shown(link, draw, line))
        .child(row().w_full().pl(layout.space.group).child(inside));
    stands(link, draw, place, &group.id, card)
}

/// A field or group with the gap above it, which takes what is dropped there.
fn stands<S: 'static>(
    link: &Link<S>,
    draw: &Draw<'_>,
    place: DesignPlace,
    id: &Id,
    card: El,
) -> El {
    let aim = draw.state.aim.as_ref();
    let marked = aim.is_some_and(|aim| aim.to == place);
    let held = draw.state.held.as_ref() == Some(&Held::There(id.clone()));
    let card = if held {
        card.opacity(draw.kit.ext::<Design>().state.disabled_opacity)
    } else {
        card
    };
    let in_group = place
        .inside
        .as_ref()
        .is_some_and(|id| draw.groups.contains_key(id));
    let line = col()
        .key(draw.key(&format!("line/{}", id.key_part())))
        .w_full()
        .child(slot(&draw.kit, marked))
        .child(card);
    takes(link, draw, line, place, in_group)
}

/// The room above a line, with a mark in it where something would go. The room is always there, so
/// nothing moves away below the pointer.
fn slot(kit: &Kit, marked: bool) -> El {
    let layout = measures(kit);
    let room = col().w_full().h(layout.space.related).justify_center();
    if !marked {
        return room;
    }
    let thick = 2.0 * layout.shape.line_strong;
    room.child(el().w_full().h(thick).radius(thick).fill(kit.c.info.icon))
}

/// The end of a list: the last gap, or what an empty list says.
fn last(draw: &Draw<'_>, end: &DesignPlace, empty: bool) -> El {
    let (kit, layout) = (&draw.kit, measures(&draw.kit));
    if !empty {
        let aim = draw.state.aim.as_ref();
        return slot(kit, aim.is_some_and(|aim| aim.to == *end));
    }
    let words = text(draw.texts.drop_here.clone())
        .readable(kit)
        .font(caption(kit))
        .color(kit.c.text_muted)
        .wrap();
    row().items_center().min_h(layout.size.row).child(words)
}

/// A list that stands out while something is carried that it takes, and most below the pointer.
fn edged(draw: &Draw<'_>, list: El, end: &DesignPlace, takes_groups: bool) -> El {
    let (kit, layout, state) = (&draw.kit, measures(&draw.kit), draw.state);
    let fits = state.held.as_ref().is_some_and(|held| {
        takes_groups
            || match held {
                Held::New(kind) => kind.is_some(),
                Held::There(id) => draw.design.field(id).is_some(),
            }
    });
    let aimed = fits && {
        let aim = state.aim.as_ref();
        aim.is_some_and(|aim| aim.to.inside == end.inside)
    };
    match (aimed, fits) {
        (true, _) => list
            .fill(kit.c.info.bg)
            .border(layout.shape.line_strong, kit.c.info.icon),
        (false, true) => list.border(layout.shape.line, kit.c.info.icon),
        (false, false) => list.border(layout.shape.line, kit.c.border_muted),
    }
}

/// Lets an element take what is carried: into the gap above or below the line at `place`, by the half
/// that the pointer is over, or at `place` itself where that is the end of a list.
fn takes<S: 'static>(
    link: &Link<S>,
    draw: &Draw<'_>,
    element: El,
    place: DesignPlace,
    in_group: bool,
) -> El {
    let own = draw.state.key.clone();
    let count = place.inside.as_ref().map_or(0, |id| draw.held_by(id));
    let is_line = place.at < count;
    let by = format!("{:?}/{is_line}", place);
    let gap = move |point: PointerEvent| {
        let mut to = place.clone();
        to.at += usize::from(is_line && point.y > point.h / 2.0);
        to
    };
    let (mine, over, drops) = (own.clone(), link.clone(), link.clone());
    let aims = gap.clone();
    element
        .accepts_payload(move |_: &S, payload: &DragPayload| {
            let carried = payload.downcast_ref::<Carried>();
            carried.is_some_and(|c| c.designer == mine && !(in_group && c.group))
        })
        .on_payload_hover(move |s: &mut S, hover: &PayloadHover, tx: &mut Tx| {
            let state = (over.get_mut)(s);
            let point = hover
                .point()
                .filter(|_| hover.phase() != PayloadHoverPhase::Leave);
            if let Some(point) = point {
                let aim = Some(Aim {
                    by: by.clone(),
                    to: aims(point),
                });
                if aim == state.aim {
                    tx.live_only();
                }
                state.aim = aim;
            } else if state.aim.as_ref().is_some_and(|aim| aim.by == by) {
                // Only while no other list has taken over.
                state.aim = None;
            }
        })
        .on_payload_drop(
            move |s: &mut S, payload: &DragPayload, point: PointerEvent, tx: &mut Tx| {
                let carried = payload.downcast_ref::<Carried>();
                if let Some(carried) = carried.filter(|c| c.designer == own) {
                    drops.drop(s, &carried.held, gap(point), tx);
                }
            },
        )
}

/// Lets the pointer carry an element to a place in the form.
pub(super) fn carries<S: 'static>(
    link: &Link<S>,
    draw: &Draw<'_>,
    element: El,
    held: Held,
    name: String,
) -> El {
    let group = match &held {
        Held::New(kind) => kind.is_none(),
        Held::There(id) => draw.design.field(id).is_none(),
    };
    let (designer, carried, begun) = (draw.state.key.clone(), held.clone(), held);
    let (start, end) = (link.clone(), link.clone());
    let kit = Rc::clone(&draw.kit);
    element
        .on_drag_payload(move |_: &S| {
            Some(DragPayload::new(Carried {
                designer: designer.clone(),
                held: carried.clone(),
                group,
            }))
        })
        .drag_preview(move |_: &S| preview(&kit, name.clone()))
        .drag_preview_opacity(1.0)
        .on_payload_drag_start(move |s: &mut S, _: &DragPayload, _: &mut Tx| {
            let state = (start.get_mut)(s);
            (state.held, state.menu) = (Some(begun.clone()), None);
        })
        .on_payload_drag_end(move |s: &mut S, _: PayloadDragOutcome, _: &mut Tx| {
            let state = (end.get_mut)(s);
            (state.held, state.aim) = (None, None);
        })
}

/// What the pointer carries: a card above the form.
fn preview(kit: &Kit, name: String) -> El {
    let layout = measures(kit);
    let card = row()
        .w_full()
        .items_center()
        .min_h(layout.size.row)
        .gap(layout.space.control)
        .px(layout.space.control)
        .fill(kit.c.bg_base)
        .radius(layout.shape.control)
        .border(layout.shape.line_strong, kit.c.info.icon)
        .child(icon(&signs::GRIP, layout.icon.small).color(kit.c.icon_muted))
        .child(
            text(name)
                .readable(kit)
                .font(kit.ty.ui)
                .color(kit.c.text_base)
                .single_line()
                .truncate()
                .min_w(0.0),
        );
    kit.elevate(card, &kit.ext::<Design>().level[2].shadow)
}

/// The line for a page, section, group or field: a press shows its settings, the keys move it, and a
/// menu has the same.
fn shown<S: 'static>(link: &Link<S>, draw: &Draw<'_>, line: Line<'_>) -> El {
    let (kit, layout) = (&draw.kit, measures(&draw.kit));
    let chosen = draw.chosen.as_ref() == Some(line.id);
    let faults = draw.problems.iter().filter(|p| p.at == *line.id);
    let faults: Vec<String> = faults.map(|p| words::fault(&draw.texts, p.fault)).collect();
    let (id, name) = (line.id, line.name.clone());
    let mut said = vec![line.name.clone()];
    said.extend(line.details.iter().chain(&faults).cloned());
    let (chooses, keys) = (link.clone(), link.clone());
    let (chosen_id, key_id) = (id.clone(), id.clone());
    let mut face = row()
        .key(handle(&draw.state.key, id))
        .role("button")
        .label(said.join(", "))
        .description(draw.texts.keys_hint.clone())
        .a11y_selected(chosen)
        .focusable(true)
        .grow(1.0)
        .min_w(0.0)
        .min_h(layout.size.row)
        .items_center()
        .gap(layout.space.related)
        .px(layout.space.control)
        .radius(layout.shape.control)
        .on_press(TxHandler::new(move |s: &mut S, tx| {
            chooses.choose(s, Some(chosen_id.clone()), tx);
        }))
        .on_key(move |s: &mut S, event: &KeyEvent, tx| key(&keys, s, &key_id, event, tx));
    if line.part {
        face = face
            .cursor(Cursor::Grab)
            .child(icon(&signs::GRIP, layout.icon.small).color(kit.c.icon_muted));
        let held = Held::There(id.clone());
        face = carries(link, draw, face, held, name.clone());
    }
    if let Some(sign) = line.sign {
        face = face.child(icon(sign, layout.icon.regular).color(kit.c.icon_muted));
    }
    face = face.child(words_of(kit, &line, &faults));
    let card = row()
        .w_full()
        .items_center()
        .gap(layout.space.related)
        .radius(layout.shape.control)
        .child(face)
        .child(more(link, draw, id, &name, line.part));
    let edge = if chosen {
        kit.c.info.icon
    } else {
        kit.c.border_muted
    };
    let card = match (line.size, chosen) {
        (Level::Part, true) => card
            .fill(kit.c.info.bg)
            .border(layout.shape.line_strong, edge),
        (Level::Part, false) => card.fill(kit.c.bg_base).border(layout.shape.line, edge),
        (_, true) => card
            .fill(kit.c.info.bg)
            .border(layout.shape.line_strong, edge),
        (_, false) => card,
    };
    if !(chosen && draw.narrow) {
        return card;
    }
    // Without room beside it the settings stand below what they belong to.
    col()
        .w_full()
        .gap(layout.space.related)
        .child(card)
        .children(draw.settings.take())
}

/// The line for the form itself, whose settings show while nothing else is chosen.
fn whole<S: 'static>(link: &Link<S>, draw: &Draw<'_>) -> El {
    let (kit, texts, layout) = (&draw.kit, &draw.texts, measures(&draw.kit));
    let chosen = draw.chosen.is_none();
    let name = draw.name(draw.design.title(), &texts.unnamed);
    let roles = text_roles(kit);
    let chooses = link.clone();
    let line = row()
        .key(draw.key("whole"))
        .role("button")
        .label(format!("{name}, {}", texts.settings_form))
        .a11y_selected(chosen)
        .focusable(true)
        .w_full()
        .min_h(layout.size.row)
        .px(layout.space.related)
        .py(layout.space.control)
        .items_center()
        .radius(layout.shape.control)
        .on_press(TxHandler::new(move |s: &mut S, tx| {
            chooses.choose(s, None, tx);
        }))
        .child(
            text(name)
                .readable(kit)
                .font(roles.style(roles.h3))
                .color(kit.c.text_base)
                .wrap()
                .w_full()
                .min_w(0.0)
                .a11y_hidden(),
        );
    let line = if chosen {
        line.fill(kit.c.info.bg)
            .border(layout.shape.line_strong, kit.c.info.icon)
    } else {
        line
    };
    let below = (chosen && draw.narrow)
        .then(|| draw.settings.take())
        .flatten();
    col()
        .w_full()
        .gap(layout.space.related)
        .child(line)
        .children(below)
}

/// The name of a line with its details and faults below.
fn words_of(kit: &Kit, line: &Line<'_>, faults: &[String]) -> El {
    let roles = text_roles(kit);
    let style = match line.size {
        Level::Page => roles.style(roles.h4),
        Level::Section => roles.style(roles.h5),
        Level::Part => kit.ty.ui_medium,
    };
    let small = |words: String, color| {
        text(words)
            .readable(kit)
            .font(caption(kit))
            .color(color)
            .wrap()
            .a11y_hidden()
    };
    let mut words = col()
        .grow(1.0)
        .min_w(0.0)
        .py(measures(kit).space.control)
        .child(
            text(line.name.clone())
                .readable(kit)
                .font(style)
                .color(kit.c.text_base)
                .wrap()
                .a11y_hidden(),
        );
    if !line.details.is_empty() {
        words = words.child(small(line.details.join(" · "), kit.c.text_muted));
    }
    let faults = faults.iter().cloned();
    words.children(faults.map(|fault| small(fault, kit.c.danger.fg)))
}

fn key<S: 'static>(link: &Link<S>, s: &mut S, id: &Id, event: &KeyEvent, tx: &mut Tx) -> bool {
    let mods = event.mods;
    if mods.cmd || mods.ctrl || mods.shift {
        return false;
    }
    match (&event.key, mods.alt) {
        (Key::Up, true) => link.shift(s, id, false, tx),
        (Key::Down, true) => link.shift(s, id, true, tx),
        (Key::Up, false) => link.walk(s, id, false, tx),
        (Key::Down, false) => link.walk(s, id, true, tx),
        (Key::Delete | Key::Backspace, false) => link.remove(s, id, tx),
        _ => return false,
    }
    true
}

/// The menu with what can be done with a line.
fn more<S: 'static>(link: &Link<S>, draw: &Draw<'_>, id: &Id, name: &str, part: bool) -> El {
    let (kit, texts) = (&draw.kit, &draw.texts);
    let key = format!("{}/more", handle(&draw.state.key, id));
    let open = draw.state.menu.as_ref() == Some(&key);
    let (toggle, close, own) = (link.clone(), link.clone(), key.clone());
    let button = IconButton::new(&signs::MORE)
        .variant(IconButtonVariant::GhostMuted)
        .press_on_return(true)
        .on_press(TxHandler::new(move |s: &mut S, _: &mut Tx| {
            let state = (toggle.get_mut)(s);
            let open = state.menu.as_ref() == Some(&own);
            state.menu = (!open).then(|| own.clone());
        }))
        .build(kit);
    let name = fill(&texts.more, &[("label", name)]);
    let mut menu = Menu::new(format!("{key}-menu"))
        .label(name.clone())
        .trigger(button.key(key.clone()).label(name.clone()).help(name))
        .placement(Placement::BottomEnd)
        .focus_return(key.clone())
        .open(open)
        .on_close_tx(move |s: &mut S, _| (close.get_mut)(s).menu = None);
    if open {
        type Act<S> = fn(&Link<S>, &mut S, &Id, &mut Tx);
        let item = |end: &str, sign, words: &str, can: bool, act: Act<S>| {
            let (link, id) = (link.clone(), id.clone());
            let item = MenuItem::new(words.to_owned())
                .key(format!("{key}/{end}"))
                .icon(sign)
                .aria_disabled(!can);
            if !can {
                return item;
            }
            item.on_select_tx(move |s: &mut S, tx: &mut Tx| {
                (link.get_mut)(s).menu = None;
                act(&link, s, &id, tx);
            })
        };
        let answered = draw.answers_of(id) > 0 && draw.design.field(id).is_some();
        let can = |forward| {
            let to = if answered {
                draw.design.next_place_beside(id, forward)
            } else {
                draw.design.next_place(id, forward)
            };
            to.is_some()
        };
        menu = menu
            .item(item(
                "up",
                &signs::UP,
                &texts.move_up,
                can(false),
                |link, s, id, tx| link.shift(s, id, false, tx),
            ))
            .item(item(
                "down",
                &signs::DOWN,
                &texts.move_down,
                can(true),
                |link, s, id, tx| link.shift(s, id, true, tx),
            ));
        let across = draw.design.across(id).filter(|_| answered);
        if let Some((_, group)) = across {
            let words = group.map_or_else(
                || texts.move_out.clone(),
                |group| {
                    let name = draw.name(&group.label, &texts.unnamed);
                    fill(&texts.move_into, &[("group", &name)])
                },
            );
            menu = menu.item(item("across", words::sign(None), &words, true, Link::cross));
        }
        if part {
            menu = menu.item(item(
                "duplicate",
                &glyphs::PLUS,
                &texts.duplicate,
                true,
                Link::duplicate,
            ));
        }
        menu = menu.item(item(
            "remove",
            &glyphs::CLOSE,
            &texts.remove,
            true,
            Link::remove,
        ));
    }
    menu.build(kit, &mut draw.layer.borrow_mut())
}
