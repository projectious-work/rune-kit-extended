//! `SlideList`: the frames of a canvas in their order, with what one does with each of them.

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{Cursor, Drag, El, Key, KeyEvent, LiveRegion, Phase, TextEdit, Tx, col, el, row, text};
use rune::{GrowthSpec, ScrollSpec};
use rune_kit::{ButtonVariant, Kit, TextArea, glyphs};

use super::{DrawPart, Link, SlidesEvent, SlidesState, fitting, framed, sign_button, word_button};
use crate::model::base::Id;
use crate::model::base::effort::{Room, brief};
use crate::model::canvas::{Deck, DeckChange, Slide};
use crate::view::messages::CanvasSlidesMessages;
use crate::view::patterns::StatePanel;
use crate::view::tokens::{caption, measures, overline, text_roles};

/// The size of the small picture of a slide, in points.
const SMALL: [f32; 2] = [96.0, 54.0];
/// The room for the number of a slide, in points.
const NUMBER: f32 = 20.0;
/// How far a press moves before it drags the slide, in points.
const DRAG: f32 = 4.0;
/// The least and the most lines of the field for notes.
const LINES: (usize, usize) = (3, 8);

/// The frames of a canvas as slides: choosing one shows it on the canvas, dragging one or Alt with
/// an arrow key moves it, and below the list stand the notes and the actions of the chosen one. It fills the
/// room that its parent gives it.
#[must_use = "build gives the element"]
pub struct SlideList<'a, S> {
    link: Link<S>,
    deck: &'a Deck,
    slides: Vec<Slide>,
    draw: DrawPart<S>,
    titled: bool,
}

impl<'a, S: 'static> SlideList<'a, S> {
    /// The list of these slides, which `Deck::slides` gives; `reach` finds its state, and `draw` draws the small
    /// pictures.
    pub fn new(
        key: impl Into<String>,
        deck: &'a Deck,
        slides: Vec<Slide>,
        reach: impl Fn(&mut S) -> &mut SlidesState + 'static,
        draw: DrawPart<S>,
    ) -> SlideList<'a, S> {
        SlideList {
            link: Link::new(key, reach),
            deck,
            slides,
            draw,
            titled: true,
        }
    }

    /// Leaves out the heading, for a panel that has one.
    pub fn untitled(mut self) -> SlideList<'a, S> {
        self.titled = false;
        self
    }

    /// Reports what the user chooses and changes.
    pub fn on_event(
        mut self,
        f: impl Fn(&mut S, SlidesEvent, &mut Tx) + 'static,
    ) -> SlideList<'a, S> {
        self.link.emit = Some(Rc::new(f));
        self
    }

    /// The element.
    pub fn build(self, state: &SlidesState, kit: &Kit) -> El {
        let messages = kit.ext::<CanvasSlidesMessages>();
        let layout = measures(kit);
        let link = &self.link;
        let frame = col()
            .key(link.key.to_string())
            .role("region")
            .label(messages.slides.clone())
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .gap(layout.space.group);
        if self.slides.is_empty() {
            let none = StatePanel::empty(link.part("none"))
                .title(messages.no_slides.clone())
                .detail(messages.no_slides_detail.clone());
            return frame.child(none.build(kit));
        }
        let chosen = state.chosen.as_ref();
        let chosen = chosen.and_then(|id| self.slides.iter().position(|slide| slide.id == *id));
        let known = Rc::new(Known {
            slides: self.slides.clone(),
            messages: (*messages).clone(),
        });
        let (starts, slides) = (link.clone(), Rc::clone(&known));
        let none = self.slides.iter().all(|slide| slide.left_out);
        let present = word_button(
            link.part("present"),
            &messages.present,
            ButtonVariant::Contrast,
            none,
            move |s: &mut S, tx: &mut Tx| {
                (starts.reach)(s).start(&slides.slides, None, tx);
            },
            kit,
        );
        let roles = text_roles(kit);
        let title = text(messages.slides.clone())
            .readable(kit)
            .role("heading")
            .font(roles.style(roles.h5))
            .color(kit.c.text_base);
        let head = row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(layout.space.related)
            .children(self.titled.then_some(title))
            .child(present);
        frame
            .child(head)
            .child(self.rows(state, &known, chosen, kit))
            .children(chosen.map(|at| self.details(state, &known, at, kit)))
    }

    /// The height of a row.
    fn height(kit: &Kit) -> f32 {
        SMALL[1] + 2.0 * measures(kit).space.control
    }

    fn rows(&self, state: &SlidesState, known: &Rc<Known>, chosen: Option<usize>, kit: &Kit) -> El {
        let link = &self.link;
        let messages = kit.ext::<CanvasSlidesMessages>();
        // A held slide shows where it would go.
        let mut shown: Vec<usize> = (0..self.slides.len()).collect();
        let held = state.held.as_ref();
        let held = held.and_then(|(id, to)| Some((self.place(id)?, *to)));
        if let Some((from, to)) = held {
            let moved = shown.remove(from);
            shown.insert(to.min(shown.len()), moved);
        }
        let shown: Rc<[usize]> = shown.into();
        let texts = Rc::new(Room::new());
        let one = Rc::new(Row {
            link: link.clone(),
            known: Rc::clone(known),
            draw: Rc::clone(&self.draw),
            chosen,
            held: held.map(|(from, _)| from),
            noted: self
                .slides
                .iter()
                .map(|slide| !self.deck.notes(&slide.id).is_empty())
                .collect(),
            height: Self::height(kit),
            texts,
            kit: kit.clone(),
        });
        let (keys, places) = (Rc::clone(&one), Rc::clone(&shown));
        let (pressed, slides) = (link.clone(), Rc::clone(known));
        let active = chosen.map_or(String::new(), |at| one.key(at));
        let rows = col().w_full().growth(GrowthSpec::default()).virtual_rows(
            shown.len(),
            Self::height(kit),
            move |_: &S, at| keys.key(places.get(at).copied().unwrap_or(at)).into(),
            move |s: &S, at| {
                shown
                    .get(at)
                    .map_or_else(el, |slide| one.build(s, *slide, at))
            },
        );
        col()
            .key(link.part("list"))
            .role("listbox")
            .label(messages.slides.clone())
            .w_full()
            .shrink()
            .min_h(Self::height(kit))
            .scroll(ScrollSpec::default())
            .focusable(true)
            .active_descendant(active)
            .on_key(move |s: &mut S, event: &KeyEvent, tx| {
                pressed.list_key(s, event, &slides, chosen, tx)
            })
            .child(rows)
    }

    fn place(&self, id: &Id) -> Option<usize> {
        self.slides.iter().position(|slide| slide.id == *id)
    }

    /// The notes and the actions of the chosen slide.
    fn details(&self, state: &SlidesState, known: &Rc<Known>, at: usize, kit: &Kit) -> El {
        let messages = kit.ext::<CanvasSlidesMessages>();
        let layout = measures(kit);
        let link = &self.link;
        let slide = &self.slides[at];
        let moves = [(at.checked_sub(1), true), (Some(at + 1), false)].map(|(to, up)| {
            let to = to.filter(|to| *to < self.slides.len());
            let (link, slides) = (link.clone(), Rc::clone(known));
            let (part, sign, name) = if up {
                ("up", &glyphs::CHEVRON_UP, &messages.move_up)
            } else {
                ("down", &glyphs::CHEVRON_DOWN, &messages.move_down)
            };
            let press = move |s: &mut S, tx: &mut Tx| {
                if let Some(to) = to {
                    link.move_to(s, &slides, at, to, tx);
                }
            };
            sign_button(
                self.link.part(part),
                sign,
                name,
                (None, to.is_none()),
                press,
                kit,
            )
        });
        let (outs, id, out) = (link.clone(), slide.id.clone(), !slide.left_out);
        let name = if out {
            &messages.leave_out
        } else {
            &messages.take_in
        };
        let leave = word_button(
            link.part("leave-out"),
            name,
            ButtonVariant::Neutral,
            false,
            move |s: &mut S, tx: &mut Tx| {
                let change = DeckChange::LeftOut(id.clone(), out);
                outs.send(s, SlidesEvent::Changed(change), tx);
            },
            kit,
        );
        let (starts, slides, id) = (link.clone(), Rc::clone(known), slide.id.clone());
        let here = word_button(
            link.part("present-here"),
            &messages.present_here,
            ButtonVariant::Neutral,
            false,
            move |s: &mut S, tx: &mut Tx| {
                (starts.reach)(s).start(&slides.slides, Some(&id), tx);
            },
            kit,
        );
        let actions = row()
            .w_full()
            .flex_wrap()
            .items_center()
            .gap(layout.space.related)
            .children(moves)
            .child(leave)
            .child(here);
        col()
            .key(link.part("chosen"))
            .w_full()
            .gap(layout.space.related)
            .child(actions)
            .child(self.notes(state, slide, kit))
    }

    /// The field for the notes. They are reported when the user leaves it.
    fn notes(&self, state: &SlidesState, slide: &Slide, kit: &Kit) -> El {
        let messages = kit.ext::<CanvasSlidesMessages>();
        let kept: Rc<str> = self.deck.notes(&slide.id).into();
        let of_host;
        let edit = if state.drafts(&slide.id, &kept) {
            &state.draft
        } else {
            of_host = TextEdit::new(kept.to_string());
            &of_host
        };
        let field = TextArea::new(edit)
            .label(messages.notes.clone())
            .placeholder(messages.no_notes.clone())
            .auto_grow(LINES.0, LINES.1)
            .width(None);
        let (edits, id) = (self.link.clone(), slide.id.clone());
        let field = field
            .on_edit(move |s: &mut S| {
                let state = (edits.reach)(s);
                if !state.drafts(&id, &kept) {
                    state.draft = TextEdit::new(kept.to_string());
                    state.draft_of = Some((id.clone(), kept.to_string()));
                }
                &mut state.draft
            })
            .build(kit)
            .key(self.link.part("notes"));
        let leaves = self.link.clone();
        col()
            .key(format!(
                "{}/{}",
                self.link.part("notes-of"),
                slide.id.key_part()
            ))
            .w_full()
            .gap(measures(kit).space.control)
            .on_focus_within_change(move |s: &mut S, inside, tx: &mut Tx| {
                if !inside {
                    leaves.keep_notes(s, tx);
                }
            })
            .child(
                text(messages.notes.clone())
                    .readable(kit)
                    .font(overline(kit))
                    .color(kit.c.text_muted)
                    .a11y_hidden(),
            )
            .child(field)
    }
}

/// The slides, and the words to say where one goes.
struct Known {
    slides: Vec<Slide>,
    messages: CanvasSlidesMessages,
}

/// What the rows of the list are made from.
struct Row<S> {
    link: Link<S>,
    known: Rc<Known>,
    draw: DrawPart<S>,
    chosen: Option<usize>,
    held: Option<usize>,
    noted: Vec<bool>,
    height: f32,
    texts: Rc<Room>,
    kit: Kit,
}

impl<S: 'static> Row<S> {
    fn key(&self, slide: usize) -> String {
        let id = self
            .known
            .slides
            .get(slide)
            .map(|slide| slide.id.key_part());
        format!("{}/{}", self.link.part("slide"), id.unwrap_or_default())
    }

    /// The row of a slide, which stands at `at` now.
    fn build(&self, s: &S, place: usize, at: usize) -> El {
        let kit = &self.kit;
        let layout = measures(kit);
        let messages = kit.ext::<CanvasSlidesMessages>();
        let Some(slide) = self.known.slides.get(place) else {
            return el();
        };
        let (chosen, held) = (self.chosen == Some(place), self.held == Some(place));
        let name = self.texts.text(messages.slide(&slide.name, at));
        let mut marks: Vec<&str> = Vec::new();
        if slide.left_out {
            marks.push(&messages.left_out);
        }
        if self.noted.get(place) == Some(&true) {
            marks.push(&messages.has_notes);
        }
        let marks = marks.join(" · ");
        let ink = if slide.left_out {
            kit.c.text_muted
        } else {
            kit.c.text_base
        };
        let quiet = |words: String| {
            text(words)
                .readable(kit)
                .font(caption(kit))
                .color(kit.c.text_muted)
        };
        let words = col()
            .grow(1.0)
            .min_w(0.0)
            .gap(layout.space.hairline)
            .child(
                text(name.clone())
                    .readable(kit)
                    .font(kit.ty.ui_medium)
                    .color(ink)
                    .truncate(),
            )
            .children((!marks.is_empty()).then(|| quiet(marks.clone()).truncate()));
        let size = fitting(slide.area, SMALL);
        let picture = framed((self.draw)(s, slide.area, size), size, kit);
        // As wide for a slide of any shape, so that the names stand below each other.
        let picture = col()
            .size(SMALL[0], SMALL[1])
            .center()
            .opacity(if slide.left_out { FADED } else { 1.0 })
            .child(picture);
        let number = row()
            .w(NUMBER)
            .justify_end()
            .a11y_hidden()
            .child(quiet((at + 1).to_string()));
        let line = row()
            .key(self.key(place))
            .role("option")
            .label(name)
            .description(marks)
            .focus_selected(chosen)
            .position_in_set(at + 1, self.known.slides.len())
            .w_full()
            .h(self.height)
            .items_center()
            .gap(layout.space.related)
            .px(layout.space.control)
            .radius(layout.shape.control)
            .child(number)
            .child(picture)
            .child(words);
        let line = if held {
            line.fill(kit.c.layer_02).cursor(Cursor::Grabbing)
        } else if chosen {
            line.fill(kit.c.layer_02)
        } else {
            line
        };
        self.wire(line, place)
    }

    fn wire(&self, line: El, place: usize) -> El {
        let (link, slides, height) = (self.link.clone(), Rc::clone(&self.known), self.height);
        // A finger on the list scrolls it; it moves a slide with the buttons.
        if self.kit.touch_controls() {
            return line.on_press(move |s: &mut S, tx: &mut Tx| {
                link.choose(s, &slides, place, tx);
            });
        }
        line.on_drag(move |s: &mut S, drag: &mut Drag, tx| {
            link.drag_row(s, drag, (&slides, place), height, tx);
        })
    }
}

/// How strongly the picture of a slide shows that presentations leave out.
const FADED: f32 = 0.45;

impl<S: 'static> Link<S> {
    fn choose(&self, s: &mut S, known: &Known, place: usize, tx: &mut Tx) {
        let Some(slide) = known.slides.get(place) else {
            return;
        };
        self.keep_notes(s, tx);
        (self.reach)(s).chosen = Some(slide.id.clone());
        tx.focus(self.part("list"), false);
        let row = format!("{}/{}", self.part("slide"), slide.id.key_part());
        tx.scroll_into_view_in(self.part("list"), row);
        self.send(s, SlidesEvent::Chosen(slide.clone()), tx);
    }

    fn move_to(&self, s: &mut S, known: &Known, from: usize, to: usize, tx: &mut Tx) {
        let Some(slide) = known.slides.get(from).filter(|_| from != to) else {
            return;
        };
        let change = DeckChange::Moved(slide.id.clone(), to);
        let row = format!("{}/{}", self.part("slide"), slide.id.key_part());
        self.send(s, SlidesEvent::Changed(change), tx);
        tx.scroll_into_view_in(self.part("list"), row);
        let messages = &known.messages;
        let name = brief(messages.slide(&slide.name, from));
        let said = messages.at(&messages.moved, to, known.slides.len(), &name);
        tx.announce(said, LiveRegion::Polite);
    }

    /// Reports the notes, if the user changed them.
    fn keep_notes(&self, s: &mut S, tx: &mut Tx) {
        let state = (self.reach)(s);
        let Some((id, from)) = &mut state.draft_of else {
            return;
        };
        if state.draft.text == *from {
            return;
        }
        from.clone_from(&state.draft.text);
        let change = DeckChange::Notes(id.clone(), from.clone());
        self.send(s, SlidesEvent::Changed(change), tx);
    }

    fn list_key(
        &self,
        s: &mut S,
        event: &KeyEvent,
        known: &Known,
        chosen: Option<usize>,
        tx: &mut Tx,
    ) -> bool {
        let mods = event.mods;
        if mods.cmd || mods.ctrl || mods.shift {
            return false;
        }
        let last = known.slides.len().saturating_sub(1);
        let to = match event.key {
            Key::Up => chosen.map_or(last, |at| at.saturating_sub(1)),
            Key::Down => chosen.map_or(0, |at| (at + 1).min(last)),
            Key::Home => 0,
            Key::End => last,
            _ => return false,
        };
        match chosen {
            Some(from) if mods.alt => self.move_to(s, known, from, to, tx),
            _ if mods.alt => return false,
            _ => self.choose(s, known, to, tx),
        }
        true
    }

    /// A press chooses the slide; a drag moves it while it goes.
    fn drag_row(
        &self,
        s: &mut S,
        drag: &Drag,
        (known, place): (&Known, usize),
        height: f32,
        tx: &mut Tx,
    ) {
        let Some(slide) = known.slides.get(place) else {
            return;
        };
        let to = place as f32 + (drag.dy / height).round();
        let to = (to.max(0.0) as usize).min(known.slides.len().saturating_sub(1));
        let state = (self.reach)(s);
        match drag.phase {
            Phase::Down => {}
            Phase::Move if state.held.is_some() || drag.dy.abs() >= DRAG => {
                state.held = Some((slide.id.clone(), to));
            }
            Phase::Move => {}
            Phase::Up => {
                let held = state.held.take().is_some();
                if drag.cancelled() {
                    return;
                }
                if held {
                    self.move_to(s, known, place, to, tx);
                } else {
                    self.choose(s, known, place, tx);
                }
            }
        }
    }
}
