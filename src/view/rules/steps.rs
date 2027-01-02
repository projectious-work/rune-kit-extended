//! The steps of a branch: cards that the pointer carries to another place, with a menu that does the
//! same by keyboard, touch and assistive technology (`rule-editor`, RUL-043 to RUL-046).

use std::rc::Rc;

use rune::{
    Cursor, DragPayload, El, PayloadDragOutcome, PayloadHover, PayloadHoverPhase, PointerEvent, Tx,
    TxHandler, col, el, icon, row, text,
};
use rune_kit::{IconButton, IconButtonVariant, Kit, glyphs};

use super::link::{Aim, Entry, Link, arm_key};
use super::{Draw, strong};
use crate::model::base::effort;
use crate::model::rule::{
    Arm, BRANCH_DEPTH, RuleBranch, RuleCall, RuleDeed, RuleFault, RulePlace, RuleStep, StepPlace,
};
use crate::view::messages::fill;
use crate::view::patterns::joined::quiet_button;
use crate::view::patterns::signs;
use crate::view::tokens::{Design, Readable, measures};

/// What a drag carries, and from which editor.
struct Carried {
    editor: String,
    number: u32,
}

/// The room above a step, with a mark in it where a dropped one would go. The room is always there,
/// so nothing moves away below the pointer.
fn slot(kit: &Kit, marked: bool) -> El {
    let layout = measures(kit);
    let room = col().w_full().h(layout.space.related).justify_center();
    if !marked {
        return room;
    }
    let thick = 2.0 * layout.shape.line_strong;
    room.child(el().w_full().h(thick).radius(thick).fill(kit.c.info.icon))
}

/// The name of a step with the sign that it can be carried.
fn grip(kit: &Kit, name: String, carries: bool) -> El {
    let layout = measures(kit);
    let sign = carries.then(|| icon(&signs::GRIP, layout.icon.small).color(kit.c.icon_muted));
    let words = text(name)
        .readable(kit)
        .font(strong(kit))
        .color(kit.c.text_base)
        .wrap()
        .shrink()
        .min_w(0.0);
    row()
        .items_center()
        .min_h(layout.size.row)
        .gap(layout.space.control)
        .children(sign)
        .child(words)
}

/// A step that the pointer carries: a card above the rule.
fn carried(kit: &Kit, name: String) -> El {
    let layout = measures(kit);
    let card = grip(kit, name, true)
        .px(layout.space.related)
        .fill(kit.c.bg_base)
        .radius(layout.shape.control)
        .border(layout.shape.line_strong, kit.c.info.icon);
    kit.elevate(card, &kit.ext::<Design>().level[2].shadow)
}

impl<S: 'static> Link<S> {
    pub(super) fn press(&self, act: impl Fn(&mut S, &mut Tx) + 'static) -> Option<TxHandler> {
        self.emit.is_some().then(|| TxHandler::new(act))
    }

    /// The steps of one list of a branch, with the button that adds one.
    pub(super) fn list(
        &self,
        s: &S,
        draw: &mut Draw<'_>,
        (number, branch): (u32, &RuleBranch),
        arm: Arm,
        depth: usize,
    ) -> El {
        let kit = draw.kit;
        let steps = branch.arm(arm);
        let place = |at| StepPlace {
            branch: number,
            arm,
            at,
        };
        let mut all = col().w_full();
        for (at, step) in steps.iter().enumerate() {
            let marked = draw.aims_at(place(at));
            let card = self.step(s, draw, (at, step), depth);
            let line = col()
                .key(self.of(step.number, "line"))
                .w_full()
                .child(slot(kit, marked))
                .child(card);
            let by = self.of(step.number, "line");
            all = all.child(self.takes(line, by, place(at), true));
        }
        let fault = match arm {
            Arm::Then => RuleFault::NoSteps,
            Arm::Otherwise => RuleFault::NeverReached,
        };
        let here = RulePlace::Branch(number);
        let shown = draw.problems.get(&here);
        let shown = shown.is_some_and(|all| all.iter().any(|one| *one == fault || one.is_host()));
        let key = self.of(number, arm_key(arm, "list"));
        let end = col()
            .key(format!("{key}/end"))
            .w_full()
            .items_start()
            .child(slot(kit, draw.aims_at(place(steps.len()))))
            .children(shown.then(|| draw.faults(&key, &here)).flatten())
            .child(self.adds(draw, number, arm, depth));
        let by = format!("{key}/end");
        all.child(self.takes(end, by, place(steps.len()), false))
    }

    /// The menu with everything that can be done.
    fn adds(&self, draw: &mut Draw<'_>, number: u32, arm: Arm, depth: usize) -> El {
        let kit = draw.kit;
        let key = self.of(number, arm_key(arm, "add"));
        let name = draw.words.add_action.clone();
        let full = draw.full.0;
        let button = |press: Option<TxHandler>| {
            quiet_button(kit, String::new(), &name, press.filter(|_| !full))
        };
        let entries = || {
            let add = |deed: RuleDeed| {
                let link = self.clone();
                Some(Rc::new(move |s: &mut S, tx: &mut Tx| {
                    link.add(s, (number, arm), deed.clone(), tx);
                }) as Rc<_>)
            };
            let actions = draw.catalog.actions().iter().map(|action| Entry {
                key: action.id.key_part().into_owned(),
                words: capital(&effort::name(&action.label)),
                sign: None,
                act: add(RuleDeed::Act(RuleCall::new(action.id.as_str()))),
            });
            let branch = (depth < BRANCH_DEPTH).then(|| Entry {
                // No action can have this key: their identities are escaped.
                key: "branch/".to_owned(),
                words: draw.words.branch.clone(),
                sign: None,
                act: add(RuleDeed::Branch(RuleBranch::default())),
            });
            actions.chain(branch).collect()
        };
        self.menu(draw.state, kit, draw.layer, (key, &name), button, entries)
    }

    fn step(&self, s: &S, draw: &mut Draw<'_>, (at, step): (usize, &RuleStep), depth: usize) -> El {
        let (kit, layout) = (draw.kit, measures(draw.kit));
        let number = step.number;
        let action = match &step.deed {
            RuleDeed::Act(call) => draw.catalog.action(&call.kind),
            RuleDeed::Branch(_) => None,
        };
        let name = match (&step.deed, action) {
            (RuleDeed::Branch(_), _) => draw.words.branch.clone(),
            (_, Some(action)) => capital(&effort::name(&action.label)),
            (RuleDeed::Act(call), None) => draw.gone(&call.kind),
        };
        let place = (at + 1).to_string();
        let values = [("number", place.as_str()), ("label", name.as_str())];
        let said = fill(&draw.words.step, &values);
        let head = row()
            .w_full()
            .items_center()
            .gap(layout.space.related)
            .child(self.handle(kit, number, format!("{place}. {name}")))
            .child(self.more(draw, number, &said));
        let mut card = col()
            .key(self.of(number, "step"))
            .role("group")
            .label(said)
            .w_full()
            .gap(layout.space.related)
            .child(head)
            .children(draw.faults(&self.of(number, "step"), &RulePlace::Step(number)))
            .children(draw.step_mark(self.of(number, "would"), step));
        match &step.deed {
            RuleDeed::Act(call) => {
                let fields = action.map_or(&[][..], |action| &action.fields);
                // Without the action nothing says what its values are.
                if action.is_some() && !(fields.is_empty() && call.values.is_empty()) {
                    let fields = self.fields(draw, Some(number), call, fields);
                    let gap = layout.space.group;
                    card = card.child(col().w_full().gap(gap).children(fields));
                }
            }
            RuleDeed::Branch(branch) => {
                card = card.child(self.branch(s, draw, number, branch, depth + 1));
            }
        }
        if draw.state.held == Some(number) {
            card = card.opacity(kit.ext::<Design>().state.disabled_opacity);
        }
        super::card(kit, depth, card)
    }

    /// The name of a step, which the pointer can carry.
    fn handle(&self, kit: &Kit, number: u32, name: String) -> El {
        let handle = grip(kit, name.clone(), self.emit.is_some())
            .key(self.of(number, "handle"))
            .grow(1.0)
            .shrink()
            .min_w(0.0);
        if self.emit.is_none() {
            return handle;
        }
        let (editor, look) = (Rc::clone(&self.key), Rc::new(kit.clone()));
        let (start, end) = (Rc::clone(&self.state_mut), Rc::clone(&self.state_mut));
        handle
            .cursor(Cursor::Grab)
            .on_drag_payload(move |_: &S| {
                Some(DragPayload::new(Carried {
                    editor: editor.to_string(),
                    number,
                }))
            })
            .drag_preview(move |_: &S| carried(&look, name.clone()))
            .drag_preview_opacity(1.0)
            .on_payload_drag_start(move |s: &mut S, _: &DragPayload, _: &mut Tx| {
                let state = start(s);
                state.held = Some(number);
                state.drafts.menu = None;
            })
            .on_payload_drag_end(move |s: &mut S, _: PayloadDragOutcome, _: &mut Tx| {
                let state = end(s);
                (state.held, state.aim) = (None, None);
            })
    }

    /// The button that opens what can be done with a step.
    fn more(&self, draw: &mut Draw<'_>, number: u32, said: &str) -> El {
        let kit = draw.kit;
        let name = fill(&draw.words.step_options, &[("label", said)]);
        let button = |press: Option<TxHandler>| {
            let button = IconButton::new(&signs::MORE)
                .variant(IconButtonVariant::GhostMuted)
                .press_on_return(true)
                .disabled(press.is_none());
            match press {
                Some(press) => button.on_press(press),
                None => button,
            }
            .build(kit)
        };
        let words = &draw.words;
        let entries = || {
            let act = |act: fn(&Link<S>, &mut S, u32, &mut Tx)| {
                let link = self.clone();
                Rc::new(move |s: &mut S, tx: &mut Tx| act(&link, s, number, tx)) as Rc<_>
            };
            let goes = |up| draw.rule.beside(number, up).is_some();
            let entry = |key: &str, words: &String, sign, act| Entry {
                key: key.to_owned(),
                words: words.clone(),
                sign,
                act,
            };
            let up = goes(true).then(|| act(|link, s, n, tx| link.step_beside(s, n, true, tx)));
            let down = goes(false).then(|| act(|link, s, n, tx| link.step_beside(s, n, false, tx)));
            let copy = (!draw.full.0).then(|| act(Link::copy));
            vec![
                entry("up", &words.move_up, Some(&signs::UP), up),
                entry("down", &words.move_down, Some(&signs::DOWN), down),
                entry("copy", &words.duplicate, Some(&glyphs::COPY), copy),
                entry(
                    "remove",
                    &words.remove,
                    Some(&glyphs::CLOSE),
                    Some(act(Link::remove)),
                ),
            ]
        };
        let key = self.of(number, "more");
        self.menu(draw.state, kit, draw.layer, (key, &name), button, entries)
    }

    /// Lets the element take a carried step: into the gap above or below a step, by the half that the
    /// pointer is over, or at the end of the list.
    fn takes(&self, element: El, by: String, to: StepPlace, halves: bool) -> El {
        if self.emit.is_none() {
            return element;
        }
        let aimed = move |point: PointerEvent| StepPlace {
            at: to.at + usize::from(halves && point.y > point.h / 2.0),
            ..to
        };
        let (own, hovered, dropped) = (Rc::clone(&self.key), self.clone(), self.clone());
        element
            .accepts_payload(move |_: &S, payload: &DragPayload| {
                let carried = payload.downcast_ref::<Carried>();
                carried.is_some_and(|carried| *carried.editor == *own)
            })
            .on_payload_hover(move |s: &mut S, hover: &PayloadHover, tx: &mut Tx| {
                let point = hover.point();
                let point = point.filter(|_| hover.phase() != PayloadHoverPhase::Leave);
                let held = (hovered.state)(s).held;
                let aim = point.zip(held).map(|(point, held)| {
                    let to = aimed(point);
                    // Where the step stands already, or inside itself, is no place to go.
                    let moved = (hovered.rule)(s).with_moved(held, to);
                    moved.map(|_| Aim { by: by.clone(), to })
                });
                let state = (hovered.state_mut)(s);
                match aim {
                    Some(aim) if aim == state.aim => tx.live_only(),
                    Some(aim) => state.aim = aim,
                    // Only while no other step has taken over.
                    None if state.aim.as_ref().is_some_and(|aim| aim.by == by) => state.aim = None,
                    None => {}
                }
            })
            .on_payload_drop(
                move |s: &mut S, payload: &DragPayload, point: PointerEvent, tx: &mut Tx| {
                    let Some(carried) = payload.downcast_ref::<Carried>() else {
                        return;
                    };
                    if *carried.editor == *dropped.key {
                        let after = (dropped.rule)(s).with_moved(carried.number, aimed(point));
                        dropped.change(s, after, None, tx);
                    }
                },
            )
    }
}

impl Draw<'_> {
    fn aims_at(&self, place: StepPlace) -> bool {
        let aim = self.state.aim.as_ref();
        self.state.held.is_some() && aim.is_some_and(|aim| aim.to == place)
    }
}

/// The words with a large first letter, where they stand alone.
pub(super) fn capital(words: &str) -> String {
    let mut letters = words.chars();
    let first = letters.next();
    first.map_or_else(String::new, |c| c.to_uppercase().chain(letters).collect())
}
