//! `Presentation`: one frame after the other over the whole window.

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{
    Color, Drag, El, Icon, Key, KeyEvent, LiveRegion, Phase, ScrollSpec, Tx, col, el, row, text,
};
use rune_kit::{Kit, glyphs};

use super::super::overview::say_stop;
use super::{DrawPart, Link, Show, SlidesEvent, SlidesState, fitting, framed, sign_button};
use crate::model::base::Id;
use crate::model::base::effort::{Room, brief};
use crate::model::canvas::{Deck, Slide, Way};
use crate::view::messages::CanvasSlidesMessages;
use crate::view::patterns::{Motion, StatePanel};
use crate::view::render::{pointed_at, trail};
use crate::view::tokens::{CanvasTokens, Design, caption, measures, overline, text_roles};

/// How far a finger or pointer moves sideways before another slide comes, in points.
const SWIPE: f32 = 40.0;
/// How far a press may move and still be one, in points.
const PRESS: f32 = 6.0;
/// The part of the slide, from the left, where a press goes back.
const BACK: f32 = 1.0 / 3.0;
/// How long the trail of the pointer stays, in seconds.
const TRAIL: f64 = 0.5;
/// The most points of a trail.
const TRAIL_POINTS: usize = 240;
/// The size of the dot of the pointer, in points.
const DOT: f32 = 12.0;
/// The width of the notes beside a slide, in points.
const NOTES: f32 = 320.0;
/// The share of the height that the notes below a slide have.
const NOTES_SHARE: f32 = 0.35;
/// The most letters of a slide that a screen reader says at once.
const SPOKEN: usize = 2_000;

/// A point that throws light.
static LASER: Icon = Icon {
    name: "canvas-laser",
    view: 16.0,
    body: r#"<g stroke="currentColor" fill="none" stroke-width="1.3" stroke-linecap="round"><circle cx="8" cy="8" r="2.2" fill="currentColor" stroke="none"/><path d="M8 1.8v2M8 12.2v2M1.8 8h2M12.2 8h2M3.6 3.6l1.4 1.4M11 11l1.4 1.4M3.6 12.4 5 11M11 5l1.4-1.4"/></g>"#,
};
/// A sheet with lines beside a slide.
static NOTE: Icon = Icon {
    name: "canvas-speaker-notes",
    view: 16.0,
    body: r#"<g stroke="currentColor" fill="none" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"><rect x="2.6" y="2" width="10.8" height="12" rx="1.6"/><path d="M5.4 5.4h5.2M5.4 8h5.2M5.4 10.6h3"/></g>"#,
};
/// Four corners that move apart.
static FULL: Icon = Icon {
    name: "canvas-full-screen",
    view: 16.0,
    body: r#"<path d="M2.4 6V2.4H6M10 2.4h3.6V6M13.6 10v3.6H10M6 13.6H2.4V10" stroke="currentColor" fill="none" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

/// The frames of a canvas one after the other over the whole window, with keys, a pointer to show
/// things with, and the notes of the speaker. [`SlidesState::start`] starts it.
///
/// The right arrow, the lower one, Page Down, Space and Enter go on, as a press on the slide does; the
/// left and the upper arrow, Page Up and Backspace go back, as a press on the left third does. Home and End go
/// to the first and the last slide. L turns the pointer on, N the notes, F the full screen, and
/// Escape ends the presentation.
#[must_use = "build adds the presentation to the layer"]
pub struct Presentation<'a, S> {
    link: Link<S>,
    deck: &'a Deck,
    slides: Vec<Slide>,
    way: Rc<Way>,
    draw: DrawPart<S>,
    ground: Option<Color>,
}

/// Where the presentation is among the slides that it shows.
struct Place {
    slides: Vec<Slide>,
    at: usize,
    messages: CanvasSlidesMessages,
}

impl Place {
    fn here(&self) -> Option<&Slide> {
        self.slides.get(self.at)
    }

    fn next(&self) -> Option<&Slide> {
        self.slides.get(self.at + 1)
    }

    fn said(&self, at: usize) -> String {
        let messages = &self.messages;
        let name = self.slides.get(at).map_or("", |slide| &slide.name);
        let name = brief(messages.slide(name, at));
        messages.at(&messages.shows, at, self.slides.len(), &name)
    }
}

/// What a key or a button does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Back,
    Next,
    First,
    Last,
    Laser,
    Notes,
    Full,
}

impl Step {
    fn of(event: &KeyEvent) -> Option<Step> {
        let mods = event.mods;
        if mods.cmd || mods.ctrl || mods.alt {
            return None;
        }
        Some(match &event.key {
            Key::Right | Key::Down | Key::PageDown | Key::Enter => Step::Next,
            Key::Left | Key::Up | Key::PageUp | Key::Backspace => Step::Back,
            Key::Home => Step::First,
            Key::End => Step::Last,
            Key::Text(typed) => match typed.to_lowercase().as_str() {
                " " => Step::Next,
                "l" => Step::Laser,
                "n" => Step::Notes,
                "f" => Step::Full,
                _ => return None,
            },
            _ => return None,
        })
    }
}

impl<'a, S: 'static> Presentation<'a, S> {
    /// The presentation of these slides, which `Deck::slides` gives; `reach` finds its state, `way` says
    /// to a screen reader what stands on a slide, and `draw` draws it.
    pub fn new(
        key: impl Into<String>,
        deck: &'a Deck,
        slides: Vec<Slide>,
        way: Rc<Way>,
        reach: impl Fn(&mut S) -> &mut SlidesState + 'static,
        draw: DrawPart<S>,
    ) -> Presentation<'a, S> {
        Presentation {
            link: Link::new(key, reach),
            deck,
            slides,
            way,
            draw,
            ground: None,
        }
    }

    /// The color around the slides, which is that of the drawing where it has one of its own.
    pub fn ground(mut self, ground: Color) -> Presentation<'a, S> {
        self.ground = Some(ground);
        self
    }

    /// Reports each slide and the end.
    pub fn on_event(
        mut self,
        f: impl Fn(&mut S, SlidesEvent, &mut Tx) + 'static,
    ) -> Presentation<'a, S> {
        self.link.emit = Some(Rc::new(f));
        self
    }

    /// Puts the presentation into `layer`, which the host mounts over its view. While there is none, it
    /// adds nothing.
    pub fn build(self, s: &S, state: &SlidesState, kit: &Kit, layer: &mut Vec<El>) {
        if let Some(show) = &state.show {
            let window = [
                rune::memo::window_width().unwrap_or(1_280.0),
                rune::memo::window_height().unwrap_or(720.0),
            ];
            layer.push(self.shown(s, show, window, kit));
        }
    }

    /// The presentation in a window of this size.
    fn shown(self, s: &S, show: &Show, window: [f32; 2], kit: &Kit) -> El {
        let link = &self.link;
        let messages = kit.ext::<CanvasSlidesMessages>();
        let shown = |slide: &Slide| !slide.left_out || slide.id == show.at;
        let slides: Vec<Slide> = self.slides.iter().filter(|s| shown(s)).cloned().collect();
        // The first one takes the place of a frame that is gone.
        let at = slides.iter().position(|s| s.id == show.at).unwrap_or(0);
        let place = Rc::new(Place {
            slides,
            at,
            messages: (*messages).clone(),
        });
        let ground = self.ground.unwrap_or(kit.ext::<CanvasTokens>().ground);

        let layout = measures(kit);
        let bar = layout.size.row.max(layout.target) + 2.0 * layout.space.related;
        let [wide, high] = [window[0], (window[1] - bar).max(1.0)];
        let named = kit.ext::<Design>().breakpoint.small <= wide;
        let beside = kit.ext::<Design>().breakpoint.medium <= wide;
        let room = match (show.notes, beside) {
            (false, _) => [wide, high],
            (true, true) => [(wide - NOTES).max(1.0), high],
            (true, false) => [wide, high * (1.0 - NOTES_SHARE)],
        };
        let texts = Room::new();
        let notes = show
            .notes
            .then(|| self.notes(s, &place, beside, &texts, kit));
        let content = if beside { row() } else { col() };
        let content = content
            .w_full()
            .h(high)
            .child(self.stage(s, show, &place, room, kit))
            .children(notes);
        let (keys, ends) = (link.clone(), link.clone());
        let (key_place, end_place) = (Rc::clone(&place), show.at.clone());
        col()
            .key(link.key.to_string())
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .role("dialog")
            .label(messages.presentation.clone())
            .fill(ground)
            .modal_tx(false, move |s: &mut S, tx| ends.end(s, &end_place, tx))
            .on_key(move |s: &mut S, event: &KeyEvent, tx| {
                let Some(step) = Step::of(event) else {
                    return false;
                };
                // Space and Enter belong to the button that has the focus.
                let presses = matches!(&event.key, Key::Enter | Key::Text(_)) && step == Step::Next;
                if presses && tx.focus_within(&keys.part("bar")) {
                    return false;
                }
                keys.step(s, step, &key_place, tx);
                true
            })
            .child(content)
            .child(self.bar(show, &place, named, kit).h(bar))
    }

    /// The slide in the middle of its room, with the pointer over it.
    fn stage(&self, s: &S, show: &Show, place: &Rc<Place>, room: [f32; 2], kit: &Kit) -> El {
        let link = &self.link;
        let messages = kit.ext::<CanvasSlidesMessages>();
        let stage = el()
            .key(link.part("stage"))
            .size(room[0], room[1])
            .clip_soft(0.0)
            .focusable(true)
            .autofocus();
        let Some(slide) = place.here() else {
            let none = StatePanel::empty(link.part("none"))
                .title(messages.no_slides.clone())
                .detail(messages.no_slides_detail.clone());
            return stage.center().child(none.build(kit));
        };
        let size = fitting(slide.area, room);
        let at = [0, 1].map(|i| (room[i] - size[i]) / 2.0);
        let picture = el()
            .key(format!("{}/{}", link.part("slide"), slide.id.key_part()))
            .absolute(at[0], at[1])
            .size(size[0], size[1])
            .clip_soft(0.0)
            .a11y_hidden()
            .child((self.draw)(s, slide.area, size));
        let picture = Motion::of(kit).swap(picture);
        let light = self.light(show, kit);
        let (hover, drags, own) = (link.clone(), link.clone(), Rc::clone(place));
        let stage = stage
            .role("img")
            .label(place.said(place.at))
            .description(brief(self.spoken(&slide.id, &messages)))
            .child(picture)
            .children(light)
            .on_drag(move |s: &mut S, drag: &mut Drag, tx| drags.drag(s, drag, &own, tx));
        if !show.laser {
            return stage;
        }
        pointed_at(stage, move |s: &mut S, at, _: &mut Tx| {
            if let Some(show) = &mut (hover.reach)(s).show {
                show.pointer = at;
            }
        })
    }

    /// The pointer to show things with, and its trail, which fades when the hand lets go.
    fn light(&self, show: &Show, kit: &Kit) -> Option<El> {
        if !show.laser {
            return None;
        }
        let color = kit.ext::<CanvasTokens>().pointer;
        let points: Vec<[f32; 2]> = if show.trail.is_empty() {
            show.pointer.into_iter().collect()
        } else {
            show.trail.iter().map(|(at, _)| *at).collect()
        };
        let part = if show.trail.is_empty() {
            "pointer"
        } else {
            "trail"
        };
        (!points.is_empty())
            .then(|| Motion::of(kit).swap(trail(self.link.part(part), &points, DOT, color)))
    }

    /// What stands on a slide, for a screen reader.
    fn spoken(&self, frame: &Id, messages: &CanvasSlidesMessages) -> String {
        let mut out = String::new();
        for stop in self.way.stops() {
            if stop.inside.as_ref() != Some(frame) || out.len() > SPOKEN {
                continue;
            }
            if !out.is_empty() {
                out.push_str(". ");
            }
            out.push_str(&say_stop(stop, messages));
        }
        out
    }

    /// The notes of the slide, and which one comes next where there is room for it.
    fn notes(&self, s: &S, place: &Place, beside: bool, texts: &Room, kit: &Kit) -> El {
        let messages = kit.ext::<CanvasSlidesMessages>();
        let layout = measures(kit);
        let roles = text_roles(kit);
        let heading = |words: &String| {
            text(words.clone())
                .readable(kit)
                .role("heading")
                .font(overline(kit))
                .color(kit.c.text_muted)
        };
        let quiet = |words: &String| {
            text(words.clone())
                .readable(kit)
                .font(caption(kit))
                .color(kit.c.text_muted)
                .wrap()
                .self_stretch()
        };
        let notes = place.here().map_or("", |slide| self.deck.notes(&slide.id));
        let words = if notes.is_empty() {
            quiet(&messages.no_notes)
        } else {
            text(texts.text(notes.to_owned()))
                .readable(kit)
                .font(roles.style(roles.body_large))
                .color(kit.c.text_base)
                .wrap()
                .self_stretch()
        };
        let words = col()
            .key(self.link.part("notes/text"))
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .scroll(ScrollSpec::default())
            .child(words);
        let panel = col()
            .key(self.link.part("notes"))
            .role("region")
            .label(messages.notes.clone())
            .padding(layout.space.panel)
            .gap(layout.space.related)
            .fill(kit.c.bg_base)
            .min_h(0.0);
        if !beside {
            return panel
                .w_full()
                .grow(1.0)
                .border_sides([layout.shape.line, 0.0, 0.0, 0.0], kit.c.border_muted)
                .child(heading(&messages.notes))
                .child(words);
        }
        let inner = NOTES - 2.0 * layout.space.panel;
        let coming = match place.next() {
            Some(next) => {
                let size = fitting(next.area, [inner, inner]);
                let name = texts.text(messages.slide(&next.name, place.at + 1));
                col()
                    .gap(layout.space.control)
                    .child(framed((self.draw)(s, next.area, size), size, kit))
                    .child(quiet(&name))
            }
            None => col().child(quiet(&messages.last)),
        };
        panel
            .w(NOTES)
            .h_full()
            .border_sides([0.0, 0.0, 0.0, layout.shape.line], kit.c.border_muted)
            .child(heading(&messages.coming))
            .child(coming)
            .child(heading(&messages.notes).pt(layout.space.related))
            .child(words)
    }

    /// The buttons below the slide, with its name where there is room for it.
    fn bar(&self, show: &Show, place: &Rc<Place>, named: bool, kit: &Kit) -> El {
        let link = &self.link;
        let messages = kit.ext::<CanvasSlidesMessages>();
        let layout = measures(kit);
        let button = |part: &str, sign, name: &str, (on, off), step: Step| {
            let (link, place) = (link.clone(), Rc::clone(place));
            let press = move |s: &mut S, tx: &mut Tx| link.step(s, step, &place, tx);
            sign_button(self.link.part(part), sign, name, (on, off), press, kit)
        };
        let count = place.slides.len();
        let (first, last) = (place.at == 0, place.at + 1 >= count);
        let number = messages.at(&messages.place, place.at.min(count), count, "");
        let name = place.here().filter(|_| named).map(|slide| {
            text(brief(messages.slide(&slide.name, place.at)))
                .readable(kit)
                .font(kit.ty.ui_medium)
                .color(kit.c.text_base)
                .truncate()
                .min_w(0.0)
                .shrink()
        });
        let (ends, at) = (link.clone(), show.at.clone());
        let end = sign_button(
            link.part("end"),
            &glyphs::CLOSE,
            &messages.end,
            (None, false),
            move |s: &mut S, tx: &mut Tx| ends.end(s, &at, tx),
            kit,
        );
        let where_ = row()
            .grow(1.0)
            .min_w(0.0)
            .items_center()
            .gap(layout.space.related)
            .child(
                text(number)
                    .readable(kit)
                    .font(caption(kit))
                    .color(kit.c.text_muted)
                    .single_line(),
            )
            .children(name);
        row()
            .key(link.part("bar"))
            .role("toolbar")
            .label(messages.presentation.clone())
            .w_full()
            .items_center()
            .gap(layout.space.control)
            .px(layout.space.panel)
            .fill(kit.c.bg_base)
            .border_sides([layout.shape.line, 0.0, 0.0, 0.0], kit.c.border_muted)
            .child(button(
                "back",
                &glyphs::CHEVRON_LEFT,
                &messages.back,
                (None, first),
                Step::Back,
            ))
            .child(button(
                "next",
                &glyphs::CHEVRON_RIGHT,
                &messages.next,
                (None, last),
                Step::Next,
            ))
            .child(where_)
            .child(button(
                "laser",
                &LASER,
                &messages.laser,
                (Some(show.laser), false),
                Step::Laser,
            ))
            .child(button(
                "speaker",
                &NOTE,
                &messages.notes,
                (Some(show.notes), false),
                Step::Notes,
            ))
            .child(button(
                "full",
                &FULL,
                &messages.full_screen,
                (Some(show.full), false),
                Step::Full,
            ))
            .child(end)
    }
}

impl<S: 'static> Link<S> {
    fn end(&self, s: &mut S, at: &Id, tx: &mut Tx) {
        (self.reach)(s).stop(tx);
        self.send(s, SlidesEvent::Ended(at.clone()), tx);
    }

    fn step(&self, s: &mut S, step: Step, place: &Place, tx: &mut Tx) {
        let Some(show) = &mut (self.reach)(s).show else {
            return;
        };
        let last = place.slides.len().saturating_sub(1);
        let to = match step {
            Step::Back => place.at.saturating_sub(1),
            Step::Next => (place.at + 1).min(last),
            Step::First => 0,
            Step::Last => last,
            Step::Laser => {
                show.laser = !show.laser;
                (show.pointer, show.trail) = (None, Vec::new());
                return;
            }
            Step::Notes => return show.notes = !show.notes,
            Step::Full => {
                show.full = !show.full;
                return tx.set_full_screen(show.full);
            }
        };
        let Some(slide) = place.slides.get(to).filter(|_| to != place.at) else {
            return;
        };
        show.at = slide.id.clone();
        show.trail.clear();
        tx.announce(place.said(to), LiveRegion::Polite);
        self.send(s, SlidesEvent::Shown(slide.id.clone()), tx);
    }

    /// Follows a press on the slide: it draws a trail, or goes to another slide.
    fn drag(&self, s: &mut S, drag: &Drag, place: &Place, tx: &mut Tx) {
        let Some(show) = &mut (self.reach)(s).show else {
            return;
        };
        if show.laser {
            if drag.phase == Phase::Up {
                show.trail.clear();
                show.pointer = (!drag.touch()).then_some([drag.x, drag.y]);
                return;
            }
            let now = tx.clock();
            show.trail.push(([drag.x, drag.y], now));
            show.trail.retain(|(_, then)| now - then <= TRAIL);
            let over = show.trail.len().saturating_sub(TRAIL_POINTS);
            show.trail.drain(..over);
            // The trail goes on to fade while the hand rests.
            tx.drag_repeat_next_frame();
            return;
        }
        if drag.phase != Phase::Up || drag.cancelled() {
            return;
        }
        let step = if drag.dx.abs() >= SWIPE && drag.dx.abs() > drag.dy.abs() {
            if drag.dx > 0.0 {
                Step::Back
            } else {
                Step::Next
            }
        } else if drag.dx.hypot(drag.dy) > PRESS {
            return;
        } else if drag.x < drag.w * BACK {
            Step::Back
        } else {
            Step::Next
        };
        self.step(s, step, place, tx);
    }
}
