//! Votings in the panel and at the elements of the drawing.

use crate::view::tokens::Readable;
use std::collections::HashMap;

use rune::{El, Icon, LiveRegion, Tx, col, row, text};
use rune_kit::{IconButton, IconButtonVariant, Kit, SegmentedControl, glyphs};

use super::camera::Camera;
use super::paint::kind_and_text;
use super::session::{
    button, buttons, notes, person, person_line, quiet, section as titled, words,
};
use super::state::CanvasState;
use super::timer::MINUTE;
use super::view::Link;
use crate::model::base::Id;
use crate::model::base::effort::brief as brief_text;
use crate::model::canvas::{Choice, Element, SessionChange, Stamp, VOTED, VOTES, Voting, bounds};
use crate::view::messages::{CanvasMessages, CanvasVoteMessages, Written, fill};
use crate::view::tokens::{Design, blend, contrast, measures, scrolling, segments};

/// The minutes that a voting can have; 0 is without an end.
const LENGTHS: [i64; 4] = [0, 3, 5, 10];
/// The most elements that the panel lists while the voting runs, and in the result.
const LISTED: usize = 100;
/// The least width of an element at which buttons stand, in sides of a button.
const FEWEST: f32 = 2.5;
/// The height of a row of votes at an element, as a share of a row of a list.
const LOW: f32 = 0.85;

pub(super) static BALLOT: Icon = Icon {
    name: "canvas-voting",
    view: 16.0,
    body: r#"<path d="M5.6 7.6L7.2 9.2L11 4.2M3.8 9.2L2.4 11.2V13.6H13.6V11.2L12.2 9.2M2.6 11.4H13.4" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

/// How the user wants the next voting to be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Setting {
    each: u32,
    open: bool,
    length: usize,
}

impl Default for Setting {
    fn default() -> Setting {
        Setting {
            each: 3,
            open: false,
            length: 0,
        }
    }
}

impl CanvasState {
    /// What a voting would be about, and whether the user has chosen it.
    fn candidates(&self) -> (Vec<Id>, bool) {
        if self.chosen.is_empty() {
            (notes(&self.canvas).cloned().collect(), false)
        } else {
            (self.chosen.clone(), true)
        }
    }

    fn begin_voting(&mut self) -> bool {
        let Setting { each, open, length } = self.meeting.setting;
        let (mut elements, _) = self.candidates();
        elements.truncate(VOTED);
        let length = LENGTHS.get(length).copied().filter(|length| *length > 0);
        let end = length.and_then(|length| self.millis()?.checked_add(length * MINUTE));
        let votes = &self.session().votes;
        // Refused only where there is nothing to vote on.
        let began = votes.begin(&self.me(), elements, each, open, end).ok();
        let began = began.map(SessionChange::Vote);
        self.meeting.dismissed = None;
        // The frame and the handles of what was chosen would lie over the votes.
        self.chosen.clear();
        self.meet(began)
    }

    /// Ends the voting that the user began.
    pub(super) fn end_voting(&mut self) {
        let ended = self.session().votes.end(&self.me());
        self.meet(ended.map(SessionChange::Vote));
    }

    fn vote(&mut self, element: &Id, more: bool) -> bool {
        if !self.session().votes.is_open(self.millis()) {
            return false;
        }
        let me = self.me();
        let there = |id: &Id| self.canvas.get(id).is_some();
        let votes = &self.session().votes;
        let cast = votes.cast(&me, element, more, there);
        self.meet(cast.map(SessionChange::Vote))
    }

    /// The voting to show, and whether it still runs.
    fn shown_voting(&self) -> Option<(&Voting, bool)> {
        let votes = &self.session().votes;
        let voting = votes.voting()?;
        let runs = votes.is_open(self.millis());
        let seen = runs || self.meeting.dismissed.as_ref() != Some(&voting.stamp);
        seen.then_some((voting, runs))
    }

    fn votes_left(&self) -> u32 {
        let there = |id: &Id| self.canvas.get(id).is_some();
        self.session().votes.left(&self.me(), there)
    }
}

/// Whether the time of a voting of the user is up, and nobody has said so yet.
pub(super) fn is_late(state: &CanvasState) -> bool {
    let votes = &state.session().votes;
    votes.voting().is_some_and(|voting| {
        !votes.is_ended() && !votes.is_open(state.millis()) && voting.stamp.by == state.me()
    })
}

/// The people of the session: those whom the host names, or the user alone, and others who voted.
pub(super) fn present(state: &CanvasState) -> Vec<Id> {
    let people = state.people().all().iter();
    let mut all: Vec<Id> = people.map(|person| person.id().clone()).collect();
    if all.is_empty() {
        all.push(state.me());
    }
    all
}

/// How the voting stands for the user.
pub(super) fn brief(state: &CanvasState, messages: &CanvasVoteMessages) -> Option<String> {
    let (voting, runs) = state.shown_voting()?;
    if !runs {
        return Some(messages.over.clone());
    }
    let mut words = fill(
        &messages.votes_left,
        &[
            ("left", &state.votes_left().to_string()),
            ("count", &voting.each.to_string()),
        ],
    );
    if let (Some(end), Some(now)) = (voting.end, state.millis()) {
        let time = super::timer::clock(end.saturating_sub(now));
        words = format!("{words}, {time}");
    }
    Some(words)
}

/// What an element of a voting is called: its text, or its kind with its place.
fn name(
    state: &CanvasState,
    element: &Element,
    place: usize,
    texts: &CanvasMessages,
    messages: &CanvasVoteMessages,
) -> String {
    let (kind, text) = kind_and_text(element, texts);
    let hidden = state.hides(element);
    let text = text.filter(|text| !hidden && !text.trim().is_empty());
    text.map_or_else(
        || {
            let kind = if hidden { &texts.hidden_note } else { kind };
            let count = (place + 1).to_string();
            fill(&messages.numbered, &[("kind", kind), ("count", &count)])
        },
        |text| {
            brief_text(text)
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        },
    )
}

/// Gives a vote or takes it back, and says how many are left.
fn cast<S: 'static>(
    link: &Link<S>,
    element: &Id,
    more: bool,
    words: &CanvasVoteMessages,
) -> Press<S> {
    let (link, element, words) = (link.clone(), element.clone(), words.votes_left.clone());
    Box::new(move |s: &mut S, tx: &mut Tx| {
        if !link.act(s, tx, |state| state.vote(&element, more)) {
            return;
        }
        let state = (link.get)(s);
        let each = state.session().votes.voting().map_or(0, |v| v.each);
        let left = state.votes_left().to_string();
        let words = fill(&words, &[("left", &left), ("count", &each.to_string())]);
        tx.announce(words, LiveRegion::Polite);
    })
}

type Press<S> = Box<dyn Fn(&mut S, &mut Tx)>;

/// A round button with a sign, `side` points large.
fn sign<S: 'static>(
    icon: &'static Icon,
    name: String,
    off: bool,
    side: f32,
    press: Press<S>,
    kit: &Kit,
) -> El {
    let button = IconButton::new(icon)
        .variant(IconButtonVariant::Ghost)
        .help(name.clone());
    // It stays where it is and keeps the focus when there is no vote left to give.
    let button = if off {
        button.aria_disabled(true)
    } else {
        button
    };
    button
        .on_press(move |s: &mut S, tx: &mut Tx| press(s, tx))
        .build(kit)
        .min_w(side)
        .min_h(side)
        .label(name)
}

/// The votes of an element: less, the number, more.
fn counter<S: 'static>(
    link: &Link<S>,
    state: &CanvasState,
    [key, name]: [&str; 2],
    element: &Id,
    voted: u32,
    side: f32,
    kit: &Kit,
) -> El {
    let messages = kit.ext::<CanvasVoteMessages>();
    let votes = &state.session().votes;
    let own = votes.ballot(&state.me()).map_or(0, |b| b.of(element));
    let open = votes.voting().is_some_and(|voting| voting.open);
    let count = if open { voted } else { own };
    let count = Written::of(kit).number(&count.to_string());
    let own_words = own.to_string();
    let values = [("name", name), ("own", &own_words), ("count", &count)];
    let said = if open {
        &messages.all_votes
    } else {
        &messages.own_votes
    };
    let button = |icon, words: &str, off, more, part: &str| {
        let words = fill(words, &[("name", name)]);
        let press = cast(link, element, more, &messages);
        sign(icon, words, off, side, press, kit).key(format!("{key}/{part}"))
    };
    row()
        .key(key.to_owned())
        .role("group")
        .label(fill(said, &values))
        .items_center()
        .child(button(
            &glyphs::MINUS,
            &messages.unvote,
            own == 0,
            false,
            "less",
        ))
        .child(number(count, own > 0, kit))
        .child(button(
            &glyphs::PLUS,
            &messages.vote,
            state.votes_left() == 0,
            true,
            "more",
        ))
}

/// A number, on the color of the accent if the user has a part in it.
fn number(count: String, own: bool, kit: &Kit) -> El {
    let layout = measures(kit);
    let (ground, ink) = if own {
        (kit.c.bg_accent, on_accent(kit))
    } else {
        (kit.c.layer_02, kit.c.text_base)
    };
    let high = kit.ty.ui_medium.line_px() + 2.0 * layout.space.hairline;
    let round = high / 2.0;
    row()
        .min_w(high)
        .h(high)
        .px(layout.space.control)
        .items_center()
        .justify_center()
        .radius(round)
        .fill(ground)
        .child(
            text(count)
                .readable(kit)
                .font(kit.ty.ui_medium)
                .color(ink)
                .single_line()
                .a11y_hidden(),
        )
}

/// The color of letters on the accent: that of the ground or of the text, which can be read better.
fn on_accent(kit: &Kit) -> rune::Color {
    let accent = blend(kit.c.bg_accent, kit.c.bg_base);
    let [ground, text] = [kit.c.bg_base, kit.c.text_base];
    if contrast(ground, accent) > contrast(text, accent) {
        ground
    } else {
        text
    }
}

/// The votes at the elements that show.
pub(super) fn badges<S: 'static>(
    link: &Link<S>,
    state: &CanvasState,
    camera: &Camera,
    size: [f32; 2],
    kit: &Kit,
) -> Vec<El> {
    let Some((voting, runs)) = state.shown_voting() else {
        return Vec::new();
    };
    let layout = measures(kit);
    let messages = kit.ext::<CanvasVoteMessages>();
    let side = layout.target.max((layout.size.row * LOW).round());
    let result = state.session().votes.result();
    let best = result.first().map_or(0, |choice| choice.votes);
    let design = kit.ext::<Design>();
    let places: HashMap<&Id, usize> = voting.elements.iter().zip(0..).collect();
    let counts: HashMap<&Id, u32> = result.iter().map(|c| (&c.element, c.votes)).collect();
    let mut all = Vec::new();
    for element in state.seen(camera.shown(size)) {
        let Some(place) = places.get(&element.id).copied() else {
            continue;
        };
        let count = counts.get(&element.id).copied().unwrap_or_default();
        let [x, y, w, _] = bounds(element);
        let [right, top] = camera.place([x + w, y]);
        let key = format!("{}/votes/{}", link.key, element.id.key_part());
        let name = name(state, element, place, &link.messages, &messages);
        // Where the drawing is small, the buttons of neighbors would lie on each other. The panel has them.
        let buttons = runs && w * camera.scale >= FEWEST * side;
        let inner = if buttons {
            counter(link, state, [&key, &name], &element.id, count, side, kit)
        } else {
            let own = state.session().votes.ballot(&state.me());
            let own = own.map_or(0, |ballot| ballot.of(&element.id));
            let known = !runs || voting.open;
            let count = if known { count } else { own };
            let strong = if runs {
                own > 0
            } else {
                count > 0 && count == best
            };
            let shown = Written::of(kit).number(&count.to_string());
            let said = [
                ("name", name.as_str()),
                ("count", &shown),
                ("own", &own.to_string()),
            ];
            row()
                .key(key)
                .role("img")
                .label(fill(
                    if known {
                        &messages.all_votes
                    } else {
                        &messages.own_votes
                    },
                    &said,
                ))
                .items_center()
                .padding(layout.space.hairline)
                .child(number(shown.clone(), strong, kit))
        };
        let round = side / 2.0;
        let plate = inner
            .radius(round)
            .border(layout.shape.line, kit.c.border_strong)
            .fill(design.level[1].surface);
        let plate = kit.elevate(plate, &design.level[1].shadow);
        // It hides little of the text: a number stands around the corner, the buttons on the upper edge.
        let wide = 4.0 * side;
        let high = kit.ty.ui_medium.line_px() + 4.0 * layout.space.hairline;
        let [right, up] = if buttons {
            [right, side / 2.0]
        } else {
            [right + high / 2.0, high * 0.75]
        };
        all.push(
            row()
                .absolute(right - wide, top - up)
                .w(wide)
                .justify_end()
                .child(plate),
        );
    }
    all
}

/// The part of the panel.
pub(super) fn section<S: 'static>(
    link: &Link<S>,
    state: &CanvasState,
    messages: &CanvasVoteMessages,
    kit: &Kit,
) -> El {
    let parts = match state.shown_voting() {
        None => setting(link, state, messages, kit),
        Some((voting, true)) => running(link, state, voting, messages, kit),
        Some((voting, false)) => result(link, state, voting, messages, kit),
    };
    titled(&messages.voting, parts, kit)
}

fn setting<S: 'static>(
    link: &Link<S>,
    state: &CanvasState,
    messages: &CanvasVoteMessages,
    kit: &Kit,
) -> Vec<El> {
    let layout = measures(kit);
    let set = state.meeting.setting;
    let (elements, chosen) = state.candidates();
    if elements.is_empty() {
        return vec![quiet(messages.about_nothing.clone(), kit)];
    }
    let about = if chosen {
        &messages.about_chosen
    } else {
        &messages.about_notes
    };
    let count = Written::of(kit).number(&elements.len().min(VOTED).to_string());
    let mut parts = vec![words(fill(about, &[("count", &count)]), kit)];
    let side = layout.target.max(layout.size.row);
    let step = |icon, name: &String, to: u32, part: &str| {
        let get_mut = link.get_mut;
        let press: Press<S> = Box::new(move |s: &mut S, tx: &mut Tx| {
            let set = &mut get_mut(s).meeting.setting;
            set.each = to.clamp(1, VOTES);
            tx.announce(set.each.to_string(), LiveRegion::Polite);
        });
        let off = to == 0 || to > VOTES;
        sign(icon, name.clone(), off, side, press, kit).key(format!("{}/session/{part}", link.key))
    };
    let each = row()
        .role("group")
        .label(format!("{}: {}", messages.each, set.each))
        .w_full()
        .items_center()
        .child(words(messages.each.clone(), kit).grow(1.0).min_w(0.0))
        .child(step(&glyphs::MINUS, &messages.fewer, set.each - 1, "fewer"))
        .child(
            text(set.each.to_string())
                .readable(kit)
                .key(format!("{}/session/each", link.key))
                .font(kit.ty.ui_medium)
                .color(kit.c.text_base),
        )
        .child(step(&glyphs::PLUS, &messages.many, set.each + 1, "many"));
    parts.push(each);
    if state.millis().is_some() {
        let names = LENGTHS.map(|length| match length {
            0 => messages.endless.clone(),
            length => length.to_string(),
        });
        let picks = |set: &mut Setting, at| set.length = at;
        let heading = &messages.length;
        parts.push(choice(
            link, "length", heading, &names, set.length, picks, kit,
        ));
    }
    let names = [&messages.secret, &messages.open].map(String::clone);
    let picks = |set: &mut Setting, at| set.open = at == 1;
    let (heading, now) = (&messages.who, usize::from(set.open));
    parts.push(choice(link, "open", heading, &names, now, picks, kit));
    let start = button(link, "vote", &messages.start, true, kit, |link, s, tx| {
        link.meets(s, tx, Some("end"), |state| {
            state.begin_voting();
        });
    });
    parts.push(buttons(vec![start], kit));
    parts
}

/// A choice of the setting with its heading.
fn choice<S: 'static>(
    link: &Link<S>,
    part: &str,
    heading: &str,
    names: &[String],
    now: usize,
    picks: fn(&mut Setting, usize),
    kit: &Kit,
) -> El {
    let get_mut = link.get_mut;
    let key = format!("{}/session/{part}", link.key);
    let mut control = SegmentedControl::new(names, Some(now))
        .key(key.clone())
        .label(heading.to_owned())
        .fit()
        .on_pick(move |s: &mut S, at, _| picks(&mut get_mut(s).meeting.setting, at));
    for at in 0..names.len() {
        control = control.segment_key(at, format!("{key}/{at}"));
    }
    let control = scrolling(kit, control).build(&segments(kit));
    col()
        .w_full()
        .gap(measures(kit).space.control)
        .child(quiet(heading.to_owned(), kit).a11y_hidden())
        .child(row().max_w_full().child(control))
}

fn running<S: 'static>(
    link: &Link<S>,
    state: &CanvasState,
    voting: &Voting,
    messages: &CanvasVoteMessages,
    kit: &Kit,
) -> Vec<El> {
    let layout = measures(kit);
    let votes = &state.session().votes;
    let mut parts: Vec<El> = brief(state, messages)
        .map(|brief| words(brief, kit))
        .into_iter()
        .collect();
    let side = layout.target.max(layout.size.row);
    let result = votes.result();
    let mut lines = Vec::new();
    for (place, id) in voting.elements.iter().enumerate().take(LISTED) {
        let Some(element) = state.canvas.get(id) else {
            continue;
        };
        let choice = result.iter().find(|choice| choice.element == *id);
        let count = choice.map_or(0, |choice| choice.votes);
        let name = name(state, element, place, &link.messages, messages);
        let key = format!("{}/session/votes/{}", link.key, id.key_part());
        let line = row()
            .w_full()
            .items_center()
            .gap(layout.space.related)
            .child(entry(link, id, &name, kit).grow(1.0))
            .child(counter(link, state, [&key, &name], id, count, side, kit));
        let voters = choice.filter(|_| voting.open);
        let voters = voters.and_then(|choice| voters_of(state, choice, messages, kit));
        lines.push(col().w_full().child(line).children(voters));
    }
    parts.push(col().w_full().children(lines));
    let people = present(state).into_iter().map(|who| {
        let given = votes.ballot(&who).map_or(0, |ballot| ballot.given());
        let count = [
            ("given", &*given.to_string()),
            ("count", &voting.each.to_string()),
        ];
        let name = person(state, &who, messages);
        person_line(name, fill(&messages.given, &count), kit)
    });
    let people: Vec<El> = people.take(LISTED).collect();
    parts.push(
        col()
            .role("group")
            .label(messages.people.clone())
            .w_full()
            .gap(layout.space.control)
            .child(quiet(messages.people.clone(), kit).a11y_hidden())
            .children(people),
    );
    if voting.stamp.by == state.me() {
        let end = button(link, "end", &messages.end, true, kit, |link, s, tx| {
            link.meets(s, tx, Some("close"), CanvasState::end_voting);
        });
        parts.push(buttons(vec![end], kit));
    } else {
        let leader = person(state, &voting.stamp.by, messages);
        parts.push(quiet(fill(&messages.ends_by, &[("name", &leader)]), kit));
    }
    parts
}

/// Who voted for an element.
fn voters_of(
    state: &CanvasState,
    choice: &Choice,
    messages: &CanvasVoteMessages,
    kit: &Kit,
) -> Option<El> {
    let names = choice.voters.iter().take(LISTED).map(|(who, count)| {
        let name = person(state, who, messages);
        let count = count.to_string();
        fill(&messages.voter, &[("name", &name), ("count", &count)])
    });
    let names: Vec<String> = names.collect();
    (!names.is_empty()).then(|| quiet(names.join(", "), kit))
}

/// The name of an element, which shows it on the drawing.
fn entry<S: 'static>(link: &Link<S>, id: &Id, name: &str, kit: &Kit) -> El {
    let (shows, id_) = (link.clone(), id.clone());
    row()
        .key(format!("{}/session/show/{}", link.key, id.key_part()))
        .role("button")
        .selection_enabled(false)
        .label(name.to_owned())
        .focusable(true)
        .min_w(0.0)
        .min_h(measures(kit).target.max(measures(kit).size.row))
        .items_center()
        .radius(measures(kit).shape.control)
        .hover(kit.c.hover)
        .on_press(move |s: &mut S, _: &mut Tx| (shows.get_mut)(s).reveal(&id_))
        .child(
            text(name.to_owned())
                .readable(kit)
                .font(kit.ty.ui)
                .color(kit.c.text_base)
                .single_line()
                .truncate()
                .min_w(0.0),
        )
}

fn result<S: 'static>(
    link: &Link<S>,
    state: &CanvasState,
    voting: &Voting,
    messages: &CanvasVoteMessages,
    kit: &Kit,
) -> Vec<El> {
    let layout = measures(kit);
    let written = Written::of(kit);
    let mut parts = vec![words(messages.over.clone(), kit)];
    let choices = state.session().votes.result();
    let there = choices.iter().filter_map(|choice| {
        let element = state.canvas.get(&choice.element)?;
        let place = voting
            .elements
            .iter()
            .position(|id| *id == choice.element)?;
        let name = name(state, element, place, &link.messages, messages);
        Some((choice, name))
    });
    let lines = there.take(LISTED).map(|(choice, name)| {
        let [rank, count] = [choice.rank.to_string(), choice.votes.to_string()];
        let count = written.number(&count);
        let said = [("rank", &*rank), ("name", &name), ("count", &count)];
        let line = row()
            .w_full()
            .items_center()
            .gap(layout.space.related)
            .child(
                entry(link, &choice.element, &name, kit)
                    .label(fill(&messages.place, &said))
                    .grow(1.0),
            )
            .child(number(count, choice.rank == 1 && choice.votes > 0, kit));
        let voters = voting.open.then(|| voters_of(state, choice, messages, kit));
        col().w_full().child(line).children(voters.flatten())
    });
    let lines: Vec<El> = lines.collect();
    parts.push(
        col()
            .role("group")
            .label(messages.result.clone())
            .w_full()
            .children(lines),
    );
    let stamp: Stamp = voting.stamp.clone();
    let hide = move |state: &mut CanvasState| state.meeting.dismissed = Some(stamp.clone());
    let close = button(
        link,
        "close",
        &messages.close_result,
        false,
        kit,
        move |link, s, tx| {
            link.meets(s, tx, Some("vote"), &hide);
        },
    );
    parts.push(buttons(vec![close], kit));
    parts
}
