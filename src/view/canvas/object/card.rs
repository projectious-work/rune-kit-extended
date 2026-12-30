//! Draws a [`Card`] of a canvas.

use std::rc::Rc;

use rune::{
    Align, El, Icon, Key, KeyEvent, ScrollSpec, TextStyle, Tx, TxHandler, col, el, icon, row, text,
};
use rune_kit::{DateOrder, Kit, glyphs};

use super::note::parts::{self, Act, Face, Fields, Spot, Tagging, Written, sign_button};
use super::note::{NAME, tag_field, tags_told};
use super::{ObjectLink, ObjectState, Setting};
use crate::model::base::effort::brief;
use crate::model::canvas::{Card, CardTask, Look, Object, Progress, TAGS, TEXT, Tag};
use crate::model::time::Date;
use crate::view::messages::{CanvasNoteMessages, DateStyle, Written as Dates, fill};
use crate::view::render::written_size;
use crate::view::tokens::{Design, caption, text_roles};

/// What the user does in it, beside its content.
#[derive(Debug, Default)]
pub(in crate::view) struct CardState {
    fields: Fields,
    /// The field that shows although the card has nothing there.
    adding: Option<Spot>,
    /// Whether the states are offered.
    choosing: bool,
    /// The size that the card needs, where that is more than it has.
    size: Option<[f32; 2]>,
    /// How this kit writes dates.
    dates: DateStyle,
}

impl CardState {
    /// What is written and not taken yet, when the user goes elsewhere: the changed object, with a new
    /// size where it needs one.
    pub(in crate::view) fn finish(&mut self, old: &Card) -> Option<(Card, Option<[f32; 2]>)> {
        let mut new = self.merged(old);
        new.tasks.retain(|task| !task.text.trim().is_empty());
        (new != *old).then_some((new, self.size.take()))
    }

    /// The card with what was typed. A date that cannot be read leaves the old one.
    fn merged(&self, old: &Card) -> Card {
        let mut new = old.clone();
        if let Some(title) = self.fields.text(Spot::Title) {
            title.clone_into(&mut new.title);
        }
        if let Some(text) = self.fields.text(Spot::Text) {
            text.clone_into(&mut new.text);
        }
        if let Some(person) = self.fields.text(Spot::Person) {
            let person = person.trim();
            new.person = (!person.is_empty()).then(|| person.to_owned());
        }
        match self.fields.text(Spot::Due).map(str::trim) {
            Some("") => new.due = None,
            Some(day) => new.due = read_day(day, self.dates).or(new.due),
            None => {}
        }
        for (at, task) in new.tasks.iter_mut().enumerate() {
            if let Some(text) = self.fields.text(Spot::Task(at)) {
                text.clone_into(&mut task.text);
            }
        }
        self.fields.tagged(&mut new.tags);
        new
    }
}

/// A day as a user of this kit writes it, or as `2026-12-30`. A year of two digits is one of this
/// century.
fn read_day(words: &str, style: DateStyle) -> Option<Date> {
    if let Some(day) = Date::parse(words) {
        return Some(day);
    }
    let between = ['.', '/', '-', ' '];
    if words.contains(|c: char| !c.is_ascii_digit() && !between.contains(&c)) {
        return None;
    }
    let parts = words.split(between);
    let parts: Vec<i16> = parts
        .filter(|part| !part.is_empty())
        .map(str::parse)
        .collect::<Result<_, _>>()
        .ok()?;
    let [a, b, c] = parts.try_into().ok()?;
    let (year, month, day) = match style.order {
        DateOrder::Ymd => (a, b, c),
        DateOrder::Dmy => (c, b, a),
        DateOrder::Mdy => (c, a, b),
    };
    let year = if year < 100 { year + 2000 } else { year };
    Date::new(year, i8::try_from(month).ok()?, i8::try_from(day).ok()?)
}

/// A day in the way in which it can be typed.
fn typed_day(day: Date, style: DateStyle) -> String {
    let (y, m, d) = (day.year(), day.month(), day.day());
    let sign = style.separator;
    match style.order {
        DateOrder::Ymd => format!("{y:04}{sign}{m:02}{sign}{d:02}"),
        DateOrder::Dmy => format!("{d:02}{sign}{m:02}{sign}{y:04}"),
        DateOrder::Mdy => format!("{m:02}{sign}{d:02}{sign}{y:04}"),
    }
}

fn day_words(day: Date, kit: &Kit) -> String {
    let [month, of] = [day.month(), day.day()].map(|v| u8::try_from(v).unwrap_or(1));
    Dates::of(kit).day(i32::from(day.year()), month, of)
}

fn progress_sign(progress: Progress) -> &'static Icon {
    match progress {
        Progress::Open => &parts::OPEN,
        Progress::Doing => &parts::DOING,
        Progress::Blocked => &parts::BLOCKED,
        Progress::Done => &parts::DONE,
    }
}

fn progress_name(progress: Progress, messages: &CanvasNoteMessages) -> &str {
    match progress {
        Progress::Open => &messages.open,
        Progress::Doing => &messages.doing,
        Progress::Blocked => &messages.blocked,
        Progress::Done => &messages.done,
    }
}

/// The styles of the title and of the text.
fn styles(kit: &Kit) -> [TextStyle; 2] {
    let roles = text_roles(kit);
    [kit.ty.ui_medium, roles.style(roles.body)]
}

/// The room between the edge and the content.
fn pad(face: &Face<'_>) -> f32 {
    face.layout.space.group
}

/// The width beside the sign of a step.
fn beside(face: &Face<'_>, wide: f32) -> f32 {
    (wide - face.layout.icon.regular - face.layout.space.related).max(1.0)
}

/// The size that a card needs so that all of it shows, where it has less.
fn grown(card: &Card, [w, h]: [f32; 2], kit: &Kit, today: Option<i64>) -> Option<[f32; 2]> {
    let face = Face::new(kit, Look::default(), None);
    let messages = kit.ext::<CanvasNoteMessages>();
    let [title, body] = styles(kit);
    let wide = (w - 2.0 * pad(&face)).max(1.0);
    let high = |words: &str, style: TextStyle, wide: f32| {
        written_size(&brief(words.to_owned()), style, Some(wide))[1]
    };
    let mut parts = Vec::new();
    if !card.title.is_empty() {
        parts.push(high(&card.title, title, wide));
    }
    if !card.text.is_empty() {
        parts.push(high(&card.text, body, wide));
    }
    let gap = face.layout.space.control;
    if !card.tasks.is_empty() {
        let one = |task: &CardTask| high(&task.text, body, beside(&face, wide)) + gap;
        parts.push(card.tasks.iter().map(one).sum::<f32>() - gap);
    }
    if !card.tags.is_empty() {
        parts.push(face.tags_high(&card.tags, wide));
    }
    let facts = facts(card, &messages, kit, today);
    if !facts.is_empty() {
        let sign = face.layout.icon.small + gap - 2.0 * face.layout.space.related;
        let widths = facts.iter().map(|(_, words)| face.chip_wide(words, sign));
        let widths: Vec<f32> = widths.map(|w| w + face.layout.space.related).collect();
        parts.push(face.rows(&widths, wide));
    }
    let between = face.layout.space.related * parts.len().saturating_sub(1) as f32;
    let need = parts.iter().sum::<f32>() + between + 2.0 * pad(&face);
    (need > h).then_some([w, need.ceil()])
}

/// Whether the day of a card is over and the card is not done.
fn late(card: &Card, today: Option<i64>) -> bool {
    let over = card
        .due
        .zip(today)
        .is_some_and(|(due, today)| due.day_number() < today);
    over && card.progress != Some(Progress::Done)
}

/// The state, the person, the day and the number of steps that are done, with their signs.
fn facts(
    card: &Card,
    messages: &CanvasNoteMessages,
    kit: &Kit,
    today: Option<i64>,
) -> Vec<(&'static Icon, String)> {
    let progress = card.progress.map(|progress| {
        let name = progress_name(progress, messages);
        (progress_sign(progress), name.to_owned())
    });
    let steps = (!card.tasks.is_empty()).then(|| {
        let words = format!("{}/{}", card.done(), card.tasks.len());
        (&parts::STEPS, words)
    });
    let person = card.person.clone().map(|name| (&parts::PERSON, name));
    let due = card.due.map(|day| {
        let words = day_words(day, kit);
        if late(card, today) {
            return (
                &glyphs::WARNING,
                fill(&messages.overdue, &[("day", &words)]),
            );
        }
        (&glyphs::CALENDAR, words)
    });
    [progress, steps, person, due]
        .into_iter()
        .flatten()
        .collect()
}

/// Changes the live card, with what was typed, as one step.
fn act<S: 'static>(setting: &Setting<'_>, link: &ObjectLink<S>) -> Act<S, Card> {
    let (link, kit, size) = (link.clone(), setting.kit.clone(), setting.size);
    let today = setting.today;
    Rc::new(move |s, change, tx| {
        let Some(Object::Card(old)) = (link.object)(s) else {
            return;
        };
        let state = &mut (link.state_mut)(s).card;
        let mut new = state.merged(&old);
        state.fields.settle();
        change(&mut new);
        let size = grown(&new, size, &kit, today);
        (link.change)(s, Object::Card(new), size, tx);
    })
}

fn fields(state: &mut ObjectState) -> &mut Fields {
    &mut state.card.fields
}

fn tags_of(card: &mut Card) -> &mut Vec<Tag> {
    &mut card.tags
}

type Press<S> = Box<dyn Fn(&mut S, &mut Tx)>;

/// What is drawn of a card.
struct Drawing<'a, S> {
    card: &'a Card,
    setting: &'a Setting<'a>,
    link: &'a ObjectLink<S>,
    face: Face<'a>,
    messages: CanvasNoteMessages,
    dates: DateStyle,
    act: Act<S, Card>,
}

/// The object at its own size. Only what is `live` in the setting takes input.
pub(in crate::view) fn view<S: 'static>(
    object: &Card,
    setting: &Setting<'_>,
    link: &ObjectLink<S>,
) -> El {
    let kit = setting.kit;
    let drawing = Drawing {
        card: object,
        setting,
        link,
        face: Face::new(kit, setting.look, setting.look.fill),
        messages: kit.ext::<CanvasNoteMessages>().into_owned(),
        dates: *kit.ext::<DateStyle>(),
        act: act(setting, link),
    };
    let parts = if setting.live {
        drawing.fields()
    } else {
        drawing.still()
    };
    drawing.sheet(parts)
}

impl<S: 'static> Drawing<'_, S> {
    fn sheet(&self, parts: Vec<El>) -> El {
        let face = &self.face;
        let [w, h] = self.setting.size;
        let gap = face.layout.space.related;
        let body = col()
            .size(w, h)
            .padding(pad(face))
            .gap(gap)
            .radius(face.layout.shape.panel)
            .fill(face.area)
            .border(face.layout.shape.line, face.area.mix(face.ink, 0.3))
            .clip_soft(0.0);
        let body = if self.setting.live {
            // More fields than have a place can be reached, and what adds one always shows.
            let fields = col()
                .key(self.list())
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .gap(gap)
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .children(parts);
            body.child(fields).child(self.adders())
        } else {
            body.children(parts)
        };
        let shadow = &face.kit.ext::<Design>().level[1].shadow;
        face.kit.elevate(body, shadow)
    }

    /// The key of what scrolls while the card is written.
    fn list(&self) -> String {
        format!("{}/fields", self.setting.key)
    }

    /// The card as it is read.
    fn still(&self) -> Vec<El> {
        let (face, card) = (&self.face, self.card);
        let [title, body] = styles(face.kit);
        let words = |words: &str, style: TextStyle, ink| {
            text(brief(words.to_owned()))
                .font(style)
                .color(ink)
                .wrap()
                .w_full()
        };
        let mut out = Vec::new();
        if card.title.is_empty() && card.text.is_empty() {
            out.push(words(&self.messages.title, title, face.quiet));
        }
        if !card.title.is_empty() {
            out.push(words(&card.title, title, face.ink));
        }
        if !card.text.is_empty() {
            out.push(words(&card.text, body, face.quiet));
        }
        if !card.tasks.is_empty() {
            let steps = card.tasks.iter().map(|task| self.step(task, body));
            let steps: Vec<El> = steps.collect();
            let list = col().w_full().gap(face.layout.space.control);
            out.push(list.children(steps));
        }
        if !card.tags.is_empty() {
            let tags: Vec<El> = card.tags.iter().map(|tag| face.tag(tag)).collect();
            out.push(face.line().children(tags));
        }
        let facts = facts(card, &self.messages, face.kit, self.setting.today);
        if !facts.is_empty() {
            let facts = facts.iter().map(|(sign, words)| {
                let progress = card
                    .progress
                    .filter(|p| std::ptr::eq(progress_sign(*p), *sign));
                let ink = match progress {
                    Some(progress) => self.progress_ink(progress),
                    None if std::ptr::eq(*sign, &glyphs::WARNING) => face.danger(),
                    None => face.quiet,
                };
                face.fact(sign, words, ink).pr(face.layout.space.related)
            });
            // At the lower edge, where the card has room.
            out.push(el().grow(1.0).min_h(0.0).mt(-face.layout.space.related));
            out.push(face.line().children(facts.collect::<Vec<_>>()));
        }
        out
    }

    fn progress_ink(&self, progress: Progress) -> rune::Color {
        self.face.named(progress.hue())
    }

    fn step(&self, task: &CardTask, style: TextStyle) -> El {
        let face = &self.face;
        let (sign, ink) = if task.done {
            (&parts::TICKED, face.quiet)
        } else {
            (&parts::BOX, face.ink)
        };
        let words = brief(task.text.clone());
        let long = words.len();
        let words = text(words).font(style).color(ink).wrap();
        let words = if task.done {
            words.strike(0, long, None)
        } else {
            words
        };
        let sign = icon(sign, face.layout.icon.regular).color(ink);
        row()
            .w_full()
            .items_start()
            .gap(face.layout.space.related)
            .child(col().h(style.line_height).justify_center().child(sign))
            .child(words.grow(1.0).w(0.0).min_w(0.0))
    }

    /// The card while it is written.
    fn fields(&self) -> Vec<El> {
        let [title, body] = styles(self.face.kit);
        let mut out = vec![self.title(title), self.text(body)];
        // What changes most often stands where it is seen without scrolling.
        out.extend(self.states());
        let steps = self.card.tasks.iter().enumerate();
        out.extend(steps.map(|(at, task)| self.step_field(at, task, body)));
        out.extend(self.tags());
        out.extend(self.person());
        out.extend(self.due());
        out
    }

    fn field(&self, spot: Spot, name: &str, text: String, style: TextStyle) -> Written<'_, S> {
        let state = Rc::clone(&self.link.state_mut);
        let object = Rc::clone(&self.link.object);
        let today = self.setting.today;
        let (kit, size, dates) = (self.face.kit.clone(), self.setting.size, self.dates);
        Written {
            key: self.setting.key,
            spot,
            fields: &self.setting.state.card.fields,
            of: fields,
            link: self.link,
            text,
            name: name.to_owned(),
            empty: name.to_owned(),
            style,
            align: Align::Start,
            ink: self.face.ink,
            quiet: self.face.quiet,
            lines: false,
            most: NAME,
            pressed: None,
            typed: Some(Rc::new(move |s, _| {
                if let Some(Object::Card(old)) = object(s) {
                    let state = &mut state(s).card;
                    state.dates = dates;
                    state.size = grown(&state.merged(&old), size, &kit, today);
                }
            })),
        }
    }

    /// The key of a part of the card.
    fn part(&self, name: &str) -> String {
        format!("{}/part/{name}", self.setting.key)
    }

    fn title(&self, style: TextStyle) -> El {
        let next = Spot::Text.key(self.setting.key);
        let field = self.field(
            Spot::Title,
            &self.messages.title,
            self.card.title.clone(),
            style,
        );
        let field = Written {
            most: TEXT,
            pressed: Some(Rc::new(move |_, event: &KeyEvent, tx| {
                let enters = event.key == Key::Enter;
                if enters {
                    tx.focus(next.clone(), true);
                }
                enters
            })),
            ..field
        };
        let key = Spot::Title.key(self.setting.key);
        parts::first(field.build(), key, fields, self.link)
    }

    fn text(&self, style: TextStyle) -> El {
        let field = self.field(
            Spot::Text,
            &self.messages.text,
            self.card.text.clone(),
            style,
        );
        Written {
            most: TEXT,
            lines: true,
            ..field
        }
        .build()
    }

    fn step_field(&self, at: usize, task: &CardTask, style: TextStyle) -> El {
        let (face, key) = (&self.face, self.setting.key);
        let [toggles, removes, keys] = std::array::from_fn(|_| Rc::clone(&self.act));
        let state = Rc::clone(&self.link.state_mut);
        let own = key.to_owned();
        let empty = self.setting.state.card.fields.text(Spot::Task(at));
        let empty = empty.unwrap_or(&task.text).is_empty();
        let field = Written {
            most: TEXT,
            pressed: Some(Rc::new(move |s, event: &KeyEvent, tx| {
                let to = match event.key {
                    Key::Enter => {
                        keys(s, &mut |card| put_step(card, at + 1), tx);
                        Spot::Task(at + 1)
                    }
                    Key::Backspace if empty => {
                        keys(s, &mut |card| take_step(card, at), tx);
                        at.checked_sub(1).map_or(Spot::Text, Spot::Task)
                    }
                    _ => return false,
                };
                // The field for a new step takes the place of the next one.
                state(s).card.adding = None;
                tx.focus(to.key(&own), true);
                true
            })),
            ..self.field(
                Spot::Task(at),
                &self.messages.task,
                task.text.clone(),
                style,
            )
        };
        let named = if task.text.is_empty() {
            self.messages.task.clone()
        } else {
            brief(task.text.clone())
        };
        // The same sign as in the card at rest, whose edge can be seen on every ground.
        let sign = if task.done {
            &parts::TICKED
        } else {
            &parts::BOX
        };
        let side = face.layout.icon.regular.max(face.layout.target);
        let boxed = row()
            .key(format!("{key}/task/{at}/done"))
            .size(side, side)
            .items_center()
            .justify_center()
            .role("checkbox")
            .label(named)
            .checked(task.done)
            .focusable(true)
            .radius(face.layout.shape.small)
            .hover_fill(face.area.mix(face.ink, 0.08))
            .focus_ring(face.layout.focus_width, 0.0, face.kit.c.border_focus)
            .child(icon(sign, face.layout.icon.regular).color(face.ink))
            .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                toggles(
                    s,
                    &mut |card| {
                        if let Some(task) = card.tasks.get_mut(at) {
                            task.done = !task.done;
                        }
                    },
                    tx,
                );
            }));
        let name = fill(&self.messages.task_remove, &[("text", &task.text)]);
        let remove = sign_button(
            face.kit,
            format!("{key}/task/{at}/remove"),
            face.kit.glyph.close,
            brief(name),
            move |s: &mut S, tx| removes(s, &mut |card| take_step(card, at), tx),
        );
        row()
            .key(self.part(&format!("task-{at}")))
            .w_full()
            .items_center()
            .gap(face.layout.space.related)
            .child(boxed)
            .child(el().grow(1.0).w(0.0).min_w(0.0).child(field.build()))
            .child(remove)
    }

    fn tags(&self) -> Option<El> {
        let state = &self.setting.state.card;
        let shows = state.adding == Some(Spot::Tag) && self.card.tags.len() < TAGS;
        let field = shows.then(|| {
            let add = Rc::clone(&self.act);
            let field = tag_field(
                self.setting.key,
                &state.fields,
                fields,
                self.link,
                &self.face,
            );
            Written {
                name: self.messages.tag.clone(),
                empty: self.messages.tag.clone(),
                pressed: Some(Rc::new(move |s, event: &KeyEvent, tx| {
                    let enters = event.key == Key::Enter;
                    if enters {
                        // What was typed becomes part of the card with every change.
                        add(s, &mut |_| {}, tx);
                    }
                    enters
                })),
                ..field
            }
        });
        Tagging {
            face: &self.face,
            key: self.setting.key,
            messages: &self.messages,
            act: Rc::clone(&self.act),
            tags_of,
            field,
        }
        .build(&self.card.tags)
    }

    /// A field with a sign before it.
    fn signed(&self, sign: &'static Icon, field: El) -> El {
        let face = &self.face;
        row()
            .w_full()
            .min_h(face.chip())
            .items_center()
            .gap(face.layout.space.related)
            .child(icon(sign, face.layout.icon.small).color(face.quiet))
            .child(el().grow(1.0).w(0.0).min_w(0.0).child(field))
    }

    fn person(&self) -> Option<El> {
        let shows = self.setting.state.card.adding == Some(Spot::Person);
        let name = self.card.person.clone();
        if name.is_none() && !shows {
            return None;
        }
        let style = caption(self.face.kit);
        let text = name.unwrap_or_default();
        let field = self.field(Spot::Person, &self.messages.person, text, style);
        let line = self.signed(&parts::PERSON, field.build());
        Some(line.key(self.part("person")))
    }

    fn due(&self) -> Option<El> {
        let state = &self.setting.state.card;
        if self.card.due.is_none() && state.adding != Some(Spot::Due) {
            return None;
        }
        let face = &self.face;
        let style = caption(face.kit);
        let text = self.card.due.map(|day| typed_day(day, self.dates));
        let typed = state.fields.text(Spot::Due).unwrap_or_default().trim();
        let wrong = !typed.is_empty() && read_day(typed, self.dates).is_none();
        let field = Written {
            ink: if wrong { face.danger() } else { face.ink },
            ..self.field(
                Spot::Due,
                &self.messages.due,
                text.unwrap_or_default(),
                style,
            )
        };
        let line = self.signed(&glyphs::CALENDAR, field.build());
        let hint = wrong.then(|| {
            let day = Date::new(2026, 12, 31).map(|day| typed_day(day, self.dates));
            let words = fill(
                &self.messages.due_wrong,
                &[("example", &day.unwrap_or_default())],
            );
            rune::text(words)
                .font(style)
                .color(face.danger())
                .wrap()
                .w_full()
                .role("status")
        });
        let part = col().key(self.part("due")).w_full();
        Some(part.child(line).children(hint))
    }

    /// The states to choose from, or the one that is chosen.
    fn states(&self) -> Option<El> {
        let face = &self.face;
        if !self.setting.state.card.choosing {
            let progress = self.card.progress?;
            let state = Rc::clone(&self.link.state_mut);
            let (list, line) = (self.list(), self.part("states"));
            let button = self.state_button(progress, false, move |s, tx| {
                state(s).card.choosing = true;
                tx.scroll_into_view_in(list.clone(), line.clone());
            });
            return Some(face.line().key(self.part("states")).child(button));
        }
        let all = Progress::ALL.map(|progress| {
            let (act, state) = (Rc::clone(&self.act), Rc::clone(&self.link.state_mut));
            let chosen = self.card.progress == Some(progress);
            self.state_button(progress, chosen, move |s, tx| {
                // The chosen one again takes the state away.
                let new = (!chosen).then_some(progress);
                act(s, &mut |card| card.progress = new, tx);
                state(s).card.choosing = false;
            })
        });
        let line = face
            .line()
            .key(self.part("states"))
            .role("group")
            .label(self.messages.progress.clone());
        Some(line.children(all))
    }

    fn state_button(
        &self,
        progress: Progress,
        chosen: bool,
        press: impl Fn(&mut S, &mut Tx) + 'static,
    ) -> El {
        let face = &self.face;
        let ink = self.progress_ink(progress);
        let name = progress_name(progress, &self.messages);
        let edge = if chosen { ink } else { face.kit.c.border_base };
        face.fact(progress_sign(progress), name, ink)
            .px(face.layout.space.related)
            .radius(face.layout.shape.small)
            .border(face.layout.shape.line, edge)
            .key(format!("{}/state/{progress:?}", self.setting.key))
            .role("button")
            .label(format!("{}: {name}", self.messages.progress))
            .checked(chosen)
            .focusable(true)
            .press_on_return()
            .hover_fill(face.area.mix(face.ink, 0.08))
            .focus_ring(face.layout.focus_width, 0.0, face.kit.c.border_focus)
            .on_press(TxHandler::new(press))
    }

    /// The buttons for what the card does not have yet.
    fn adders(&self) -> El {
        let (face, card, key) = (&self.face, self.card, self.setting.key);
        let messages = &self.messages;
        let shows = |spot: Spot| {
            let state = Rc::clone(&self.link.state_mut);
            let field = spot.key(key);
            move |s: &mut S, tx: &mut Tx| {
                state(s).card.adding = Some(spot);
                tx.focus(field.clone(), true);
            }
        };
        let button = |id: &str, sign, name: &str, press: Press<S>| {
            sign_button(
                face.kit,
                format!("{key}/add/{id}"),
                sign,
                name.to_owned(),
                press,
            )
        };
        let (act, end) = (Rc::clone(&self.act), card.tasks.len());
        let field = Spot::Task(end).key(key);
        let step = button(
            "task",
            &parts::STEPS,
            &messages.task_add,
            Box::new(move |s, tx| {
                act(s, &mut |card| put_step(card, end), tx);
                tx.focus(field.clone(), true);
            }),
        );
        let mut all = vec![step];
        if card.tags.len() < TAGS {
            let press = Box::new(shows(Spot::Tag));
            all.push(button("tag", &parts::LABEL, &messages.tag_add, press));
        }
        if card.person.is_none() {
            let press = Box::new(shows(Spot::Person));
            all.push(button("person", &parts::PERSON, &messages.person, press));
        }
        if card.due.is_none() {
            let press = Box::new(shows(Spot::Due));
            all.push(button("due", &glyphs::CALENDAR, &messages.due, press));
        }
        if card.progress.is_none() {
            let state = Rc::clone(&self.link.state_mut);
            let (list, line) = (self.list(), self.part("states"));
            let press = Box::new(move |s: &mut S, tx: &mut Tx| {
                let card = &mut state(s).card;
                card.choosing = !card.choosing;
                tx.scroll_into_view_in(list.clone(), line.clone());
            });
            all.push(button("state", &parts::OPEN, &messages.progress, press));
        }
        face.line().key(self.part("add")).children(all)
    }
}

/// Puts an empty step at a place.
fn put_step(card: &mut Card, at: usize) {
    let at = at.min(card.tasks.len());
    card.tasks.insert(at, CardTask::default());
}

/// Takes the step at a place away.
fn take_step(card: &mut Card, at: usize) {
    if at < card.tasks.len() {
        card.tasks.remove(at);
    }
}

/// What a card says beside its title, for those who do not see it.
#[allow(dead_code, reason = "the canvas names its elements itself")]
pub(in crate::view::canvas) fn told(
    card: &Card,
    messages: &CanvasNoteMessages,
    kit: &Kit,
) -> Vec<String> {
    let mut out = Vec::new();
    if !card.text.is_empty() {
        out.push(brief(card.text.clone()));
    }
    if let Some(progress) = card.progress {
        let name = progress_name(progress, messages);
        out.push(format!("{}: {name}", messages.progress));
    }
    if !card.tasks.is_empty() {
        let [done, count] = [card.done(), card.tasks.len()].map(|n| n.to_string());
        let values = [("done", done.as_str()), ("count", count.as_str())];
        out.push(fill(&messages.tasks_done, &values));
    }
    if let Some(person) = &card.person {
        out.push(format!("{}: {person}", messages.person));
    }
    if let Some(due) = card.due {
        out.push(format!("{}: {}", messages.due, day_words(due, kit)));
    }
    out.extend(tags_told(&card.tags, messages));
    out
}
