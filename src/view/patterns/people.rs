//! Who else works on it (`co-editing`): the people with the button that lists them, and what the
//! components draw where someone else is. All of them take it from here, so that a person looks
//! the same in a table, on a board and in a text.

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{El, Icon, TextStyle, Tx, TxHandler, col, el, icon, row, text};
use rune_kit::{Kit, Placement, Popover, Switch};

use crate::model::base::effort::Room;
use crate::model::base::{Id, Person, Presence, Spot};
use crate::view::messages::{PeopleMessages, fill};
use crate::view::tokens::{PeopleTokens, caption, ink_on, measures};

/// Gives the state of a component the people who are at it. The state has a field `presence`, or one
/// that has it.
macro_rules! with_presence {
    ($state:ty $(, $part:ident)?) => {
        impl $state {
            /// The others who work on it, and where each of them is.
            pub fn presence(&self) -> &$crate::model::base::Presence {
                &self$(.$part)?.presence
            }

            /// Changes who is there and where they are, as the network of the host says.
            pub fn presence_mut(&mut self) -> &mut $crate::model::base::Presence {
                &mut self$(.$part)?.presence
            }
        }
    };
}
pub(in crate::view) use with_presence;

/// The most people that the button shows, and those of a narrow one.
const SHOWN: [usize; 2] = [4, 2];
/// The most people in the list.
const LISTED: usize = 50;
/// The most places at one item whose people have a sign of their own.
const SIGNS: usize = 2;
/// The width of the list, and its most height, in points.
const LIST: [f32; 2] = [280.0, 360.0];
/// The widest name beside a place, in points.
const NAME: f32 = 120.0;

/// A pen: someone changes this now.
static PEN: Icon = Icon {
    name: "people-pen",
    view: 16.0,
    body: r#"<path d="M3 13L3.6 10.2L10.8 3L13 5.2L5.8 12.4ZM9.4 4.4L11.6 6.6" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round" fill="none"/>"#,
};

/// The arrow of the pointer of someone else.
#[allow(dead_code, reason = "only free surfaces show pointers")]
static POINTER: Icon = Icon {
    name: "people-pointer",
    view: 16.0,
    body: r#"<path d="M1.5 1L13.5 7.2L8.2 8.7L5.8 13.8Z" fill="currentColor"/>"#,
};

/// The color of someone.
pub(in crate::view) fn color(kit: &Kit, person: &Person) -> rune::Color {
    let colors = kit.ext::<PeopleTokens>().people;
    colors[person.tint(colors.len())]
}

/// The first letters of the first and the last word of a name.
fn initials(name: &str) -> String {
    let words: Vec<&str> = name.split_whitespace().collect();
    let first = |word: &&str| word.chars().find(|c| c.is_alphanumeric());
    let letters = match &words[..] {
        [] => [None, None],
        [one] => [first(one), None],
        [one, .., last] => [first(one), first(last)],
    };
    let letters: String = letters.into_iter().flatten().collect();
    if letters.is_empty() {
        return "?".into();
    }
    letters.to_uppercase().chars().take(2).collect()
}

/// A round sign with letters.
fn sign(kit: &Kit, letters: String, ground: rune::Color, size: f32) -> El {
    let style = TextStyle {
        size: size * 0.42,
        line_height: size * 0.6,
        ..kit.ty.small_medium
    };
    let half = size / 2.0;
    row()
        .size(size, size)
        .center()
        .radius(half)
        .fill(ground)
        .a11y_hidden()
        .child(
            text(letters)
                .readable(kit)
                .font(style)
                .color(ink_on(kit, ground))
                .single_line(),
        )
}

/// The sign of someone, `size` points wide.
pub(in crate::view) fn disc(kit: &Kit, person: &Person, size: f32) -> El {
    sign(kit, initials(person.name()), color(kit, person), size)
}

/// The size of a sign within a row of text.
pub(in crate::view) fn small(kit: &Kit) -> f32 {
    (caption(kit).line_height + 2.0).max(18.0)
}

/// The name of someone on their color, with a pen if they change something.
pub(in crate::view) fn flag(kit: &Kit, person: &Person, writing: bool) -> El {
    label(kit, person, person.name().to_owned(), writing)
}

fn label(kit: &Kit, person: &Person, words: String, writing: bool) -> El {
    let (layout, ground) = (measures(kit), color(kit, person));
    let ink = ink_on(kit, ground);
    let size = layout.icon.small.min(caption(kit).line_height);
    row()
        .h(small(kit))
        .max_w(NAME)
        .items_center()
        .gap(layout.space.hairline)
        .px(layout.space.control)
        .radius(layout.shape.small)
        .fill(ground)
        .a11y_hidden()
        .children(writing.then(|| icon(&PEN, size).color(ink)))
        .child(
            text(Room::new().text(words))
                .readable(kit)
                .font(caption(kit))
                .color(ink)
                .single_line()
                .truncate()
                .min_w(0.0),
        )
}

/// The pointer of someone with their name, for a free surface. `at` is a place on the screen: the
/// pointer keeps its size however large the surface is drawn.
#[allow(dead_code, reason = "only free surfaces show pointers")]
pub(in crate::view) fn pointer(kit: &Kit, person: &Person, at: [f32; 2]) -> El {
    let size = measures(kit).icon.small + 2.0;
    let aside = size * 0.7;
    col()
        .absolute(at[0], at[1])
        .a11y_hidden()
        .inert()
        .child(icon(&POINTER, size).color(color(kit, person)))
        .child(row().ml(aside).child(flag(kit, person, false)))
}

/// What assistive technology hears about the others at a place. `None` if nobody is there.
pub(in crate::view) fn said<'a>(
    kit: &Kit,
    who: impl Iterator<Item = (&'a Person, &'a Spot)>,
) -> Option<String> {
    let messages = kit.ext::<PeopleMessages>();
    let words = who.take(LISTED).map(|(person, spot)| {
        let words = if spot.writing {
            &messages.writing
        } else {
            &messages.at
        };
        fill(words, &[("name", person.name())])
    });
    let words: Vec<String> = words.collect();
    (!words.is_empty()).then(|| words.join(", "))
}

/// A description with what is said about the others behind it.
#[cfg(any(
    feature = "free-canvas",
    feature = "data-grid-base",
    feature = "planning-base",
    feature = "scheduling-base"
))]
pub(in crate::view) fn described(description: String, said: Option<String>) -> String {
    match said {
        None => description,
        Some(said) if description.is_empty() => said,
        Some(said) => format!("{description}, {said}"),
    }
}

/// The signs of the others at a place: the name of one who changes it if there is room, else their
/// initials.
fn signs(kit: &Kit, who: &[(&Person, &Spot)], named: bool) -> El {
    let size = small(kit);
    let mut out = row()
        .items_center()
        .gap(measures(kit).space.hairline)
        .a11y_hidden();
    // Who writes comes first, because nobody else should begin there now.
    let writer = who.iter().find(|(_, spot)| spot.writing);
    let mut left = who.len();
    if let Some((person, _)) = writer {
        let words = if named {
            person.name().to_owned()
        } else {
            initials(person.name())
        };
        out = out.child(label(kit, person, words, true));
        left -= 1;
    }
    let is_writer = |person: &Person| writer.is_some_and(|(w, _)| w.id() == person.id());
    let others = who.iter().filter(|(person, _)| !is_writer(person));
    let room = SIGNS - usize::from(writer.is_some());
    // The sign for the rest takes the place of one of them.
    let shown = if left > room { room - 1 } else { left };
    out = out.children(
        others
            .take(shown)
            .map(|(person, _)| disc(kit, person, size))
            .collect::<Vec<_>>(),
    );
    if left > shown {
        let rest = format!("+{}", left - shown);
        out = out.child(sign(kit, rest, kit.c.text_muted, size));
    }
    out
}

/// The others at a place, drawn over it: an edge in the color of the first one, and their signs at
/// its upper right corner. `None` if nobody is there. The parent is as large as the place.
pub(in crate::view) fn over<'a>(
    kit: &Kit,
    who: impl Iterator<Item = (&'a Person, &'a Spot)>,
    radius: f32,
) -> Option<El> {
    Some(frame(kit, &who.collect::<Vec<_>>(), radius, false)?.a11y_hidden())
}

/// A small place whose text begins above, such as an appointment, with the others at it: its own
/// edge takes the color, and the signs stand at its lower right corner.
#[cfg(feature = "scheduling-base")]
pub(in crate::view) fn small_place<'a>(
    kit: &Kit,
    place: El,
    who: impl Iterator<Item = (&'a Person, &'a Spot)>,
) -> El {
    let Some((signs, edge)) = inline(kit, who) else {
        return place;
    };
    let line = measures(kit).shape.line_strong;
    let signs = signs.pin(None, None, Some(line), Some(line)).inert();
    place.border(line, edge).child(signs)
}

/// The signs of the others within a line of text, and the color of the first of them.
pub(in crate::view) fn inline<'a>(
    kit: &Kit,
    who: impl Iterator<Item = (&'a Person, &'a Spot)>,
) -> Option<(El, rune::Color)> {
    let who: Vec<_> = who.collect();
    let first = who.iter().find(|(_, spot)| spot.writing).or(who.first())?;
    Some((signs(kit, &who, false), color(kit, first.0)))
}

/// The width that [`beside`] takes, in points.
#[cfg(feature = "editors-base")]
pub(in crate::view) fn margin(kit: &Kit) -> f32 {
    small(kit) * 1.5 + measures(kit).space.control
}

/// The signs of the others in the margin beside a text: one or two, half over each other. The first
/// is who writes there.
#[cfg(feature = "editors-base")]
pub(in crate::view) fn beside<'a>(
    kit: &Kit,
    who: impl Iterator<Item = (&'a Person, &'a Spot)>,
) -> Option<El> {
    let mut who: Vec<_> = who.collect();
    who.sort_by_key(|(_, spot)| !spot.writing);
    let size = small(kit);
    let mut out = row().items_center().a11y_hidden().inert();
    let (first, others) = who.split_first()?;
    out = out.child(disc(kit, first.0, size));
    let second = match others {
        [] => None,
        [one] => Some(disc(kit, one.0, size)),
        more => Some(sign(
            kit,
            format!("+{}", more.len()),
            kit.c.text_muted,
            size,
        )),
    };
    let over = -size / 2.0;
    Some(out.children(second.map(|second| second.ml(over))))
}

/// Like [`over`], for a place whose text ends at the right edge, such as a number: the signs stand
/// at the left if `left`.
#[cfg(feature = "data-grid-base")]
pub(in crate::view) fn over_cell(kit: &Kit, who: &[(&Person, &Spot)], left: bool) -> Option<El> {
    Some(frame(kit, who, 0.0, left)?.a11y_hidden())
}

/// The others at a field or a panel that has no description of its own: the edge lies a little
/// outside, and assistive technology finds a sign that says who is there.
pub(in crate::view) fn around<'a>(
    kit: &Kit,
    who: impl Iterator<Item = (&'a Person, &'a Spot)>,
) -> Option<El> {
    let who: Vec<_> = who.collect();
    let layout = measures(kit);
    let out = -layout.space.control;
    let words = said(kit, who.iter().copied())?;
    let frame = frame(kit, &who, layout.shape.control, false)?;
    let sign = frame.role("img").label(words);
    Some(sign.pin(Some(out), Some(out), Some(out), Some(out)))
}

fn frame(kit: &Kit, who: &[(&Person, &Spot)], radius: f32, left: bool) -> Option<El> {
    let first = who.iter().find(|(_, spot)| spot.writing).or(who.first())?;
    let layout = measures(kit);
    Some(
        col()
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .inert()
            .radius(radius)
            .border(layout.shape.line_strong, color(kit, first.0))
            .child(
                if left { row() } else { row().justify_end() }
                    .w_full()
                    .padding(layout.shape.line_strong)
                    .child(signs(kit, who, true)),
            ),
    )
}

/// An element of the host with the others who are at it. Use it for anything that does not show them
/// itself, such as a chart builder, an image or a control of the host. `item` is its name in the
/// [`Presence`].
///
/// ```
/// # use rune_kit_extended::model::base::{Id, People, Person, Presence, Spot};
/// # use rune_kit_extended::rune_kit::Kit;
/// # use rune_kit_extended::rune::text;
/// # use rune_kit_extended::view::patterns::attended;
/// let (ann, logo) = (Id::new("2"), Id::new("logo"));
/// let people = People::new(Id::new("1"), vec![Person::new(ann.clone(), "Ann")])?;
/// let mut presence = Presence::new(people);
/// presence.set(&ann, Some(Spot::at(logo.clone()).writing(true)))?;
/// let element = attended(text("Logo"), &presence, &logo, &Kit::neutral(false));
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[must_use]
pub fn attended(element: El, presence: &Presence, item: &Id, kit: &Kit) -> El {
    // The wrapper stays when they leave, so that the element keeps its place and its focus.
    col()
        .w_full()
        .min_w(0.0)
        .child(element)
        .children(around(kit, presence.at(item)))
}

/// What the user did with the people.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PeopleEvent {
    /// Opened or closed the list.
    Opened(bool),
    /// Hides where the others are, or shows it: [`Presence::set_hidden`].
    Hidden(bool),
    /// Wants to go to where this person is. The host moves the component there, such as with
    /// `BoardState::select`.
    Chosen(Id),
}

/// The people who are there, as one button. It opens the list of their names, in which the user goes
/// to where someone is and hides where the others are. It fits into a toolbar of a phone.
///
/// ```
/// # use rune_kit_extended::model::base::{Id, People, Person, Presence};
/// # use rune_kit_extended::rune_kit::Kit;
/// # use rune_kit_extended::view::patterns::{PeopleBar, PeopleEvent};
/// struct App {
///     presence: Presence,
///     open: bool,
/// }
/// let all = vec![Person::new(Id::new("1"), "Ann"), Person::new(Id::new("2"), "Blue Heron")];
/// let presence = Presence::new(People::new(Id::new("1"), all)?);
/// let app = App { presence, open: false };
/// let mut layer = Vec::new();
/// let element = PeopleBar::new("people", &app.presence)
///     .open(app.open)
///     .on_event(|app: &mut App, event, _| match event {
///         PeopleEvent::Opened(open) => app.open = open,
///         PeopleEvent::Hidden(hidden) => app.presence.set_hidden(hidden),
///         PeopleEvent::Chosen(_) => {}
///         _ => {}
///     })
///     .build(&Kit::neutral(false), &mut layer);
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[must_use = "build gives the element"]
pub struct PeopleBar<'a, S> {
    key: String,
    presence: &'a Presence,
    open: bool,
    narrow: bool,
    emit: Report<S>,
}

/// What the host does with an event.
type Report<S> = Option<Rc<dyn Fn(&mut S, PeopleEvent, &mut Tx)>>;

impl<'a, S: 'static> PeopleBar<'a, S> {
    /// The people of this presence. `key` starts the keys of its elements.
    pub fn new(key: impl Into<String>, presence: &'a Presence) -> PeopleBar<'a, S> {
        PeopleBar {
            key: key.into(),
            presence,
            open: false,
            narrow: false,
            emit: None,
        }
    }

    /// Whether the list is open.
    pub fn open(mut self, open: bool) -> PeopleBar<'a, S> {
        self.open = open;
        self
    }

    /// For a narrow place: fewer signs on the button.
    pub fn narrow(mut self, narrow: bool) -> PeopleBar<'a, S> {
        self.narrow = narrow;
        self
    }

    /// Reports what the user did.
    pub fn on_event(
        mut self,
        f: impl Fn(&mut S, PeopleEvent, &mut Tx) + 'static,
    ) -> PeopleBar<'a, S> {
        self.emit = Some(Rc::new(f));
        self
    }

    /// The handler that reports `event`.
    fn report(&self, event: PeopleEvent) -> impl Fn(&mut S, &mut Tx) + use<S> {
        let emit = self.emit.clone();
        move |s, tx| {
            if let Some(emit) = &emit {
                emit(s, event.clone(), tx);
            }
        }
    }

    /// The button. The open list goes into `layer`, which the host mounts over its view.
    pub fn build(self, kit: &Kit, layer: &mut Vec<El>) -> El {
        let messages = kit.ext::<PeopleMessages>();
        let people = self.presence.people();
        let title = fill(
            &messages.here,
            &[("count", &people.all().len().to_string())],
        );
        let mut frame = Popover::new(format!("{}/list", self.key))
            .trigger(self.button(kit, &title))
            .title(title)
            .placement(Placement::BottomEnd)
            .width(LIST[0])
            .open(self.open)
            .close_on_escape(true)
            .on_close_tx(self.report(PeopleEvent::Opened(false)));
        if self.open {
            frame = frame.child(self.list(kit, &messages));
        }
        frame.build(kit, layer)
    }

    fn button(&self, kit: &Kit, title: &str) -> El {
        let layout = measures(kit);
        let people = self.presence.people().all();
        let most = SHOWN[usize::from(self.narrow)];
        let shown = if people.len() > most {
            most - 1
        } else {
            people.len()
        };
        let size = kit.ty.body.line_height.max(layout.icon.small) + layout.space.hairline;
        // The others come first: the user knows that they are there themselves.
        let me = self.presence.people().me();
        let own = people.iter().filter(|p| Some(p.id()) == me);
        let first = self.presence.people().others().chain(own).take(shown);
        let mut signs: Vec<El> = first.map(|person| disc(kit, person, size)).collect();
        if people.len() > shown {
            let rest = format!("+{}", people.len() - shown);
            signs.push(sign(kit, rest, kit.c.text_muted, size));
        }
        let names: Vec<&str> = people.iter().map(Person::name).take(LISTED).collect();
        row()
            .key(self.key.clone())
            .role("button")
            .selection_enabled(false)
            .label(title.to_owned())
            .description(names.join(", "))
            .min_h(layout.size.row)
            .min_w(layout.target)
            .items_center()
            .justify_center()
            .gap(layout.space.hairline)
            .px(layout.space.hairline)
            .radius(layout.shape.control)
            .hover_fill(kit.c.hover)
            .focusable(true)
            .press_on_return()
            .on_press(TxHandler::new(self.report(PeopleEvent::Opened(!self.open))))
            .children(signs)
    }

    fn list(&self, kit: &Kit, messages: &PeopleMessages) -> El {
        let layout = measures(kit);
        let people = self.presence.people();
        let room = Room::new();
        let own = people.all().iter().filter(|p| Some(p.id()) == people.me());
        let rows = people.others().chain(own).take(LISTED);
        let rows: Vec<El> = rows
            .map(|person| self.person(kit, messages, &room, person))
            .collect();
        let quiet = |words: String| {
            text(words)
                .readable(kit)
                .font(caption(kit))
                .color(kit.c.text_muted)
                .wrap()
        };
        let rest = people.all().len().saturating_sub(LISTED);
        let mut list = col()
            .key(format!("{}/people", self.key))
            .role("list")
            .w_full()
            .shrink()
            .min_h(0.0)
            .max_h(LIST[1])
            .scroll(rune::ScrollSpec::default())
            .children(rows);
        if rest > 0 {
            list = list.child(quiet(fill(&messages.more, &[("count", &rest.to_string())])));
        }
        if people.others().next().is_none() {
            return list.child(quiet(messages.alone.clone()));
        }
        let hidden = self.presence.is_hidden();
        let switch = Switch::new(!hidden)
            .key(format!("{}/show", self.key))
            .label(messages.show.clone())
            .on_toggle_tx(self.report(PeopleEvent::Hidden(!hidden)));
        col()
            .w_full()
            .gap(layout.space.group)
            .child(list)
            .child(el().w_full().h(layout.shape.line).fill(kit.c.border_muted))
            .child(switch.build(kit).min_h(layout.target))
    }

    fn person(&self, kit: &Kit, messages: &PeopleMessages, room: &Room, person: &Person) -> El {
        let layout = measures(kit);
        let me = self.presence.people().me() == Some(person.id());
        let spot = self.presence.spot(person.id());
        let does = if me {
            messages.me.clone()
        } else {
            spot.map_or_else(String::new, |spot| {
                if spot.writing {
                    messages.busy.clone()
                } else {
                    messages.looks.clone()
                }
            })
        };
        let size = kit.ty.body.line_height.max(layout.icon.small) + layout.space.hairline;
        let name = person.name().to_owned();
        let words = col()
            .grow(1.0)
            .min_w(0.0)
            .child(
                text(room.text(name.clone()))
                    .readable(kit)
                    .font(kit.ty.body)
                    .color(kit.c.text_base)
                    .single_line()
                    .truncate(),
            )
            .children((!does.is_empty()).then(|| {
                text(does.clone())
                    .readable(kit)
                    .font(caption(kit))
                    .color(kit.c.text_muted)
                    .single_line()
            }));
        let line = row()
            .w_full()
            .min_h(layout.size.row)
            .py(layout.space.hairline)
            .items_center()
            .gap(layout.space.related)
            .child(disc(kit, person, size))
            .child(words);
        let key = format!("{}/person/{}", self.key, person.id().key_part());
        let chosen = PeopleEvent::Chosen(person.id().clone());
        if me || spot.is_none() || self.emit.is_none() {
            return line.key(key).role("listitem").label(name).description(does);
        }
        row().w_full().role("listitem").child(
            line.key(key)
                .role("button")
                .selection_enabled(false)
                .label(fill(&messages.go, &[("name", &name)]))
                .description(does)
                .radius(layout.shape.control)
                .hover_fill(kit.c.hover)
                .focusable(true)
                .press_on_return()
                .on_press(TxHandler::new(self.report(chosen))),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coe031_initials_come_from_the_first_and_the_last_name() {
        for (name, letters) in [
            ("Ann Berg", "AB"),
            ("Blue Heron of the Lake", "BL"),
            ("ändi", "Ä"),
            ("  ", "?"),
            ("", "?"),
            ("ßam", "SS"),
            ("(x) 7", "X7"),
        ] {
            assert_eq!(initials(name), letters, "{name}");
        }
    }
}
