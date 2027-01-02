//! The parts of the panel before the cards are shown.

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{Align, El, Icon, Tx, col, el, icon, row, text};
use rune_kit::headless::{RadioGroup, RadioItem};
use rune_kit::{Button, ButtonVariant, IconButton, IconButtonVariant, Kit, TextInput, glyphs};

use super::super::state::CanvasState;
use super::super::view::Link;
use super::LETTERS;
use crate::model::base::{Id, Person};
use crate::model::canvas::{Poker, PokerCard, PokerRound, PokerSet, PokerSubject};
use crate::view::messages::{CanvasPokerMessages, fill};
use crate::view::tokens::{CanvasTokens, caption, measures, text_roles};

/// The least width and the height of a card, in points.
const CARD: [f32; 2] = [44.0, 60.0];
/// The most people that are listed.
pub(super) const LISTED: usize = 60;

/// A cup.
static CUP: Icon = Icon {
    name: "canvas-poker-pause",
    view: 16.0,
    body: r#"<path d="M3 6.4H11V10A3 3 0 0 1 8 13H6A3 3 0 0 1 3 10ZM11 7.4H12A1.6 1.6 0 0 1 12 10.6H11M5.4 4.2V2.8M8.6 4.2V2.8" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

/// The middle of a target.
static AIM: Icon = Icon {
    name: "canvas-poker-show",
    view: 16.0,
    body: r#"<path d="M8 1.8V4.4M8 11.6V14.2M1.8 8H4.4M11.6 8H14.2M8 4.4A3.6 3.6 0 1 1 8 11.6A3.6 3.6 0 1 1 8 4.4Z" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" fill="none"/>"#,
};

/// What draws the parts.
pub(super) struct Draw<'a, S> {
    pub(super) link: &'a Link<S>,
    pub(super) state: &'a CanvasState,
    pub(super) kit: &'a Kit,
    pub(super) words: &'a Rc<CanvasPokerMessages>,
    pub(super) width: f32,
}

/// One card or another choice: a part of its key, its name, and what it looks like.
pub(super) struct Choice {
    pub(super) part: String,
    pub(super) name: String,
    pub(super) face: El,
}

impl<S: 'static> Draw<'_, S> {
    pub(super) fn label(&self, words: &str) -> El {
        text(words.to_owned())
            .readable(self.kit)
            .font(caption(self.kit))
            .color(self.kit.c.text_muted)
            .wrap()
            .w_full()
    }

    pub(super) fn heading(&self, words: &str) -> El {
        let roles = text_roles(self.kit);
        text(words.to_owned())
            .readable(self.kit)
            .role("heading")
            .font(roles.style(roles.h5))
            .color(self.kit.c.text_base)
            .wrap()
            .w_full()
    }

    pub(super) fn body(&self, words: &str) -> El {
        let roles = text_roles(self.kit);
        text(words.to_owned())
            .readable(self.kit)
            .font(roles.style(roles.body))
            .color(self.kit.c.text_base)
            .wrap()
    }

    pub(super) fn button(
        &self,
        part: &str,
        words: &str,
        variant: ButtonVariant,
        press: impl Fn(&Link<S>, &mut S, &mut Tx) + 'static,
    ) -> El {
        let link = self.link.clone();
        Button::new(words.to_owned())
            .variant(variant)
            .press_on_return(true)
            .on_press(move |s: &mut S, tx: &mut Tx| press(&link, s, tx))
            .build(self.kit)
            .min_h(measures(self.kit).target)
            .key(self.link.poker(part))
    }

    /// What a card is called.
    pub(super) fn called(&self, card: &PokerCard) -> String {
        match card {
            PokerCard::Value(text) => text.clone(),
            PokerCard::Unsure => self.words.unsure.clone(),
            PokerCard::Pause => self.words.pause.clone(),
        }
    }

    /// What stands on a card.
    pub(super) fn face(&self, card: &PokerCard, width: f32) -> El {
        let (kit, roles) = (self.kit, text_roles(self.kit));
        let words = match card {
            PokerCard::Pause => {
                return icon(&CUP, measures(kit).icon.large).color(kit.c.icon_base);
            }
            PokerCard::Unsure => "?",
            PokerCard::Value(words) => words,
        };
        // Long names of own cards stand in small letters.
        let short = words.chars().count() <= 3;
        let style = if short { roles.h5 } else { roles.caption };
        text(words.to_owned())
            .readable(kit)
            .font(roles.style(style))
            .color(kit.c.text_base)
            .align(Align::Center)
            .wrap()
            .max_lines(2)
            .w(width)
    }

    /// Choices of which one is taken, as tiles of a size, or as wide lines.
    pub(super) fn choices(
        &self,
        (part, name): (&str, &str),
        chosen: Option<usize>,
        size: Option<[f32; 2]>,
        all: Vec<Choice>,
        select: impl Fn(&Link<S>, &mut S, usize, &mut Tx) + 'static,
    ) -> El {
        let (kit, layout) = (self.kit, measures(self.kit));
        let key = self.link.poker(part);
        let count = all.len();
        let items = all.into_iter().enumerate().map(|(at, choice)| {
            let on = chosen == Some(at);
            let (width, edge) = if on {
                (layout.shape.line_strong, kit.c.border_focus)
            } else {
                (layout.shape.line, kit.c.border_base)
            };
            let tile = row()
                .key(format!("{key}/{}", choice.part))
                .items_center()
                .radius(layout.shape.control)
                .border(width, edge)
                .hover_fill(kit.c.hover)
                .focus_ring(layout.focus_width, layout.shape.line, kit.c.border_focus)
                .position_in_set(at + 1, count)
                .child(choice.face);
            let tile = if on { tile.fill(kit.c.hover) } else { tile };
            let tile = match size {
                Some([w, h]) => tile.size(w, h).justify_center(),
                None => tile
                    .w_full()
                    .min_h(layout.target)
                    .px(layout.space.related)
                    .py(layout.space.control),
            };
            RadioItem::new(at.to_string(), choice.name).visual(tile)
        });
        let items: Vec<RadioItem> = items.collect();
        let frame = match size {
            Some(_) => row().flex_wrap(),
            None => col(),
        };
        let link = self.link.clone();
        RadioGroup::new(key)
            .label(name.to_owned())
            .selected_opt(chosen)
            .container(frame.w_full().gap(layout.space.related))
            .items(items)
            .on_select_tx(move |s: &mut S, at, _: &str, tx: &mut Tx| select(&link, s, at, tx))
            .build()
    }

    /// The cards as tiles that fill the lines.
    pub(super) fn cards(
        &self,
        of: (&str, &str),
        chosen: Option<&PokerCard>,
        cards: &[PokerCard],
        select: impl Fn(&Link<S>, &mut S, PokerCard, &mut Tx) + 'static,
    ) -> El {
        let gap = measures(self.kit).space.related;
        let mut width = self.width;
        for count in 2..=12_u8 {
            let each = (self.width + gap) / f32::from(count) - gap;
            if each < CARD[0] {
                break;
            }
            width = each;
        }
        let size = [width.floor().min(2.0 * CARD[0]), CARD[1]];
        let all = cards.iter().enumerate().map(|(at, card)| Choice {
            part: at.to_string(),
            name: self.called(card),
            face: self.face(card, size[0] - 2.0 * measures(self.kit).space.control),
        });
        let chosen = chosen.and_then(|own| cards.iter().position(|card| card == own));
        let cards = cards.to_vec();
        let pick = move |link: &Link<S>, s: &mut S, at: usize, tx: &mut Tx| {
            if let Some(card) = cards.get(at) {
                select(link, s, card.clone(), tx);
            }
        };
        self.choices(of, chosen, Some(size), all.collect(), pick)
    }

    /// What is estimated next, the cards for it, and what begins the round.
    pub(super) fn start(&self) -> Vec<El> {
        let words = self.words;
        let space = measures(self.kit).space;
        let about = match self.state.chosen_subject() {
            Some(subject) => self.about(&subject, &words.from_canvas),
            None => col()
                .w_full()
                .gap(space.control)
                .child(self.label(&words.subject).a11y_hidden())
                .child(self.title())
                .child(self.label(&words.choose)),
        };
        let texts = Rc::clone(words);
        let start = self.button("start", &words.start, ButtonVariant::Contrast, {
            move |link, s, tx| link.begin(s, &texts, tx)
        });
        let mut parts = vec![about, self.sets()];
        if self.state.panels.poker.set.is_none() {
            parts.push(self.own_cards());
        }
        parts.push(start);
        parts
    }

    fn title(&self) -> El {
        let edits = self.link.get_mut;
        let (link, words) = (self.link.clone(), Rc::clone(self.words));
        TextInput::new(&self.state.panels.poker.title)
            .label(self.words.subject.clone())
            .placeholder(self.words.subject_empty.clone())
            .max_len(LETTERS)
            .on_edit(move |s: &mut S| &mut edits(s).panels.poker.title)
            .on_submit(move |s: &mut S, tx: &mut Tx| link.begin(s, &words, tx))
            .build(self.kit)
            .min_h(measures(self.kit).target)
            .w_full()
            .key(self.link.poker("title"))
    }

    /// The names of the decks with their first cards.
    fn sets(&self) -> El {
        let (words, kit) = (self.words, self.kit);
        let names = [
            &words.set_fibonacci,
            &words.set_rounded,
            &words.set_shirts,
            &words.set_doubled,
        ];
        let line = |name: &str, cards: String| {
            let roles = text_roles(kit);
            let name = text(name.to_owned())
                .readable(kit)
                .font(roles.style(roles.body))
                .color(kit.c.text_base);
            let cards = (!cards.is_empty()).then(|| {
                text(cards)
                    .readable(kit)
                    .font(caption(kit))
                    .color(kit.c.text_muted)
                    .truncate()
                    .w_full()
            });
            col().grow(1.0).min_w(0.0).child(name).children(cards)
        };
        let mut all: Vec<Choice> = PokerSet::ALL
            .iter()
            .zip(names)
            .enumerate()
            .map(|(at, (set, name))| {
                let deck = set.deck();
                let cards: Vec<String> = deck.estimates().iter().map(|c| self.called(c)).collect();
                Choice {
                    part: at.to_string(),
                    name: name.clone(),
                    face: line(name, cards.join("  ")),
                }
            })
            .collect();
        all.push(Choice {
            part: "own".into(),
            name: words.set_own.clone(),
            face: line(&words.set_own, String::new()),
        });
        let set = self.state.panels.poker.set;
        let chosen = set.map_or(Some(PokerSet::ALL.len()), |set| {
            PokerSet::ALL.iter().position(|other| *other == set)
        });
        let choices = self.choices(("sets", &words.cards), chosen, None, all, {
            |link, s, at, _| {
                let panel = &mut (link.get_mut)(s).panels.poker;
                panel.set = PokerSet::ALL.get(at).copied();
                panel.wrong = false;
            }
        });
        col()
            .w_full()
            .gap(measures(kit).space.control)
            .child(self.label(&words.cards).a11y_hidden())
            .child(choices)
    }

    /// The field in which the user types cards of their own.
    fn own_cards(&self) -> El {
        let words = self.words;
        let panel = &self.state.panels.poker;
        let (edits, changes) = (self.link.get_mut, self.link.get_mut);
        let (link, texts) = (self.link.clone(), Rc::clone(words));
        let field = TextInput::new(&panel.own)
            .label(words.own.clone())
            .placeholder(words.own_empty.clone())
            .max_len(LETTERS)
            .on_edit(move |s: &mut S| &mut edits(s).panels.poker.own)
            .on_change(move |s: &mut S, _: &mut Tx| changes(s).panels.poker.wrong = false)
            .on_submit(move |s: &mut S, tx: &mut Tx| link.begin(s, &texts, tx))
            .build(self.kit)
            .min_h(measures(self.kit).target)
            .w_full()
            .invalid(panel.wrong)
            .key(self.link.poker("own"));
        let note = if panel.wrong {
            self.label(&words.own_wrong)
                .color(self.kit.c.danger.fg)
                .role("alert")
        } else {
            self.label(&words.own)
        };
        col()
            .w_full()
            .gap(measures(self.kit).space.control)
            .child(field)
            .child(note)
    }

    /// What is estimated, with the way to it if it stands on the canvas.
    pub(super) fn about(&self, subject: &PokerSubject, note: &str) -> El {
        let (kit, layout) = (self.kit, measures(self.kit));
        let title = if subject.title.is_empty() {
            &self.words.untitled
        } else {
            &subject.title
        };
        let there = subject.element.as_ref();
        let there = there.filter(|id| self.state.canvas.get(id).is_some());
        let there = there.filter(|_| self.state.poker.round().is_some());
        let show = there.map(|id| {
            let (link, id) = (self.link.clone(), id.clone());
            IconButton::new(&AIM)
                .variant(IconButtonVariant::GhostMuted)
                .help(self.words.show.clone())
                .press_on_return(true)
                .on_press(move |s: &mut S, tx: &mut Tx| {
                    link.act(s, tx, |state| {
                        // The entry of a list stays chosen while the user is in it.
                        if state.live.as_ref() != Some(&id) {
                            state.choose([id.clone()]);
                        }
                        state.reveal(&id);
                    });
                })
                .build(kit)
                .min_w(layout.target)
                .min_h(layout.target)
                .key(self.link.poker("show"))
                .label(self.words.show.clone())
        });
        let title = self.heading(title).max_lines(4).grow(1.0).min_w(0.0);
        let line = row()
            .w_full()
            .items_center()
            .gap(layout.space.related)
            .child(title)
            .children(show);
        col()
            .w_full()
            .gap(layout.space.control)
            .child(self.label(note))
            .child(line)
    }

    /// The own cards, who has chosen, and what shows the cards.
    pub(super) fn choice(&self, round: &PokerRound) -> Vec<El> {
        let words = self.words;
        let space = measures(self.kit).space;
        let hand = self.state.poker.hand();
        let cards = self.cards(("hand", &words.hand), hand, round.deck().cards(), {
            |link, s, card, tx| {
                link.play(s, tx, |poker, me| poker.choose(me, Some(card)));
            }
        });
        let back = hand.is_some().then(|| {
            self.button("take-back", &words.take_back, ButtonVariant::Neutral, {
                |link, s, tx| {
                    link.play(s, tx, |poker, me| poker.choose(me, None));
                    tx.focus(link.poker("hand"), true);
                }
            })
        });
        let hand = col()
            .w_full()
            .gap(space.control)
            .child(self.label(&words.hand).a11y_hidden())
            .child(cards)
            .children(back.map(|back| row().pt(space.control).child(back)));
        let ready = round.chosen().count();
        let people = self.everyone(round);
        let waiting = people.iter().any(|who| !round.has_chosen(&who.id));
        let progress = if ready > 0 && !waiting {
            words.everyone.clone()
        } else {
            let numbers = [ready, people.len()].map(|n| n.to_string());
            fill(
                &words.progress,
                &[("count", &numbers[0]), ("all", &numbers[1])],
            )
        };
        let progress = self
            .body(&progress)
            .role("status")
            .key(self.link.poker("progress"));
        let variant = if waiting {
            ButtonVariant::Neutral
        } else {
            ButtonVariant::Contrast
        };
        let show = (ready > 0).then(|| {
            self.button("reveal", &words.reveal, variant, |link, s, tx| {
                link.play(s, tx, Poker::reveal);
                tx.focus(link.poker("outcome"), false);
            })
        });
        let end = self.end(&words.end, ButtonVariant::Neutral);
        let buttons = row()
            .w_full()
            .flex_wrap()
            .gap(space.related)
            .children(show)
            .child(end);
        let who = people.iter().take(LISTED).map(|who| {
            let done = round.has_chosen(&who.id);
            self.person(who, done)
        });
        let more = people.len().saturating_sub(LISTED);
        let list = col()
            .w_full()
            .role("list")
            .label(words.people.clone())
            .gap(space.control)
            .children(who);
        let people = col()
            .w_full()
            .gap(space.related)
            .child(progress)
            .child(list)
            .children((more > 0).then(|| {
                let count = more.to_string();
                self.label(&fill(&words.more, &[("count", &count)]))
            }));
        let about = self.about(round.subject(), &words.subject);
        vec![about, hand, people, buttons]
    }

    /// Ends the round, and goes to the start of the next one.
    pub(super) fn end(&self, words: &str, variant: ButtonVariant) -> El {
        self.button("next", words, variant, |link, s, tx| {
            link.play(s, tx, Poker::close);
            let panel = &mut (link.get_mut)(s).panels.poker;
            (panel.pick, panel.field, panel.lost) = (None, None, false);
            tx.focus(link.poker("start"), true);
        })
    }

    /// All who are there, the user first, and those who chose a card and went.
    pub(super) fn everyone(&self, round: &PokerRound) -> Vec<Who> {
        let people = self.state.people();
        let me = self.state.me();
        let mine = people.get(&me).map_or_else(
            || self.words.you.clone(),
            |own| fill(&self.words.me, &[("name", own.name())]),
        );
        let tint = |person: &Person| person.tint(TINTS);
        let mut all = vec![Who {
            tint: people.get(&me).map(tint),
            id: me.clone(),
            name: mine,
        }];
        all.extend(
            people
                .all()
                .iter()
                .filter(|p| *p.id() != me)
                .map(|person| Who {
                    id: person.id().clone(),
                    name: person.name().to_owned(),
                    tint: Some(tint(person)),
                }),
        );
        let gone = round
            .chosen()
            .filter(|id| **id != me && people.get(id).is_none());
        all.extend(gone.map(|id| Who {
            id: id.clone(),
            name: self.words.left.clone(),
            tint: None,
        }));
        all
    }

    /// A spot in the color of a person.
    fn spot(&self, tint: Option<usize>) -> El {
        let tokens = self.kit.ext::<CanvasTokens>();
        let size = measures(self.kit).space.related;
        let color = tint.map_or(self.kit.c.icon_muted, |at| tokens.ink[at + 1]);
        el().size(size, size)
            .radius(measures(self.kit).shape.full)
            .fill(color)
            .a11y_hidden()
    }

    fn person(&self, who: &Who, done: bool) -> El {
        let (kit, layout) = (self.kit, measures(self.kit));
        let words = if done {
            &self.words.ready
        } else {
            &self.words.choosing
        };
        let sign = done.then(|| {
            icon(&glyphs::CHECK, layout.icon.small)
                .color(kit.c.success.fg)
                .a11y_hidden()
        });
        row()
            .role("listitem")
            .label(format!("{}, {words}", who.name))
            .w_full()
            .items_center()
            .gap(layout.space.related)
            .child(self.spot(who.tint))
            .child(self.body(&who.name).truncate().grow(1.0).min_w(0.0))
            .children(sign)
            .child(
                text(words.clone())
                    .readable(kit)
                    .font(caption(kit))
                    .color(kit.c.text_muted),
            )
    }
}

/// How many colors people have: those of a canvas without that of text.
const TINTS: usize = 8;

/// Somebody at the round.
pub(super) struct Who {
    pub(super) id: Id,
    pub(super) name: String,
    tint: Option<usize>,
}
