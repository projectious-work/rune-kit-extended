//! The panel for planning poker beside a canvas: a round begins with what is chosen there, and its
//! estimate goes back to it.

mod draw;
mod result;

use rune::{El, LiveRegion, ScrollSpec, TextEdit, Tx, col, row, text};
use rune_kit::{Button, ButtonVariant, IconButton, IconButtonVariant, Kit, glyphs};

use super::panel::CanvasPanel;
use super::state::CanvasState;
use super::view::{CanvasEvent, Link};
use crate::model::base::{Id, ModelError};
use crate::model::canvas::{
    Canvas, Element, Form, Object, Poker, PokerCard, PokerChange, PokerDeck, PokerSet,
    PokerSubject, RoundId, estimate_fields, set_estimate, set_estimate_field,
};
use crate::view::messages::{CanvasPokerMessages, fill};
use crate::view::tokens::{Design, Measures, measures, text_roles};

/// The most letters that somebody types into a field of the panel.
const LETTERS: usize = 500;

/// What the user does in the panel. The rounds themselves are in [`Poker`].
#[derive(Debug, Default)]
pub(super) struct PokerPanel {
    /// The title of something that does not stand on the canvas.
    title: TextEdit,
    /// The cards for the next round; `None` for those that the user types.
    set: Option<PokerSet>,
    own: TextEdit,
    /// Whether the typed cards could not be read.
    wrong: bool,
    /// The estimate that the user would take, and the round that it belongs to.
    pick: Option<(RoundId, PokerCard)>,
    /// The field of a list for it; `Some(None)` for a new one.
    field: Option<Option<Id>>,
    /// Whether the estimate did not get on the canvas.
    lost: bool,
    past: bool,
    /// The round to which the user does not want to be asked.
    declined: Option<RoundId>,
}

impl PokerPanel {
    pub(super) fn new() -> PokerPanel {
        PokerPanel {
            set: Some(PokerSet::default()),
            ..PokerPanel::default()
        }
    }

    fn deck(&self) -> Result<PokerDeck, ModelError> {
        match self.set {
            Some(set) => Ok(set.deck()),
            None => PokerDeck::read(&self.own.text),
        }
    }
}

/// The text of an element that tells what is to be estimated.
fn title_of(element: &Element) -> Option<&str> {
    let text = match &element.form {
        Form::Frame(name) => name,
        Form::Object(object) => match &**object {
            Object::Note(note) => &note.text,
            Object::Card(card) if card.title.trim().is_empty() => &card.text,
            Object::Card(card) => &card.title,
            Object::Mind(mind) => &mind.root.text,
            Object::Slot(slot) => &slot.name,
            Object::Table(_) | Object::Records(_) => return None,
        },
        _ => &element.words()?.text,
    };
    Some(text.as_str())
}

impl CanvasState {
    /// Planning poker on this drawing: the round that goes on, and those before.
    pub fn poker(&self) -> &Poker {
        &self.poker
    }

    /// Takes in what somebody else did in planning poker: the host gives each
    /// [`CanvasEvent::Poker`](super::CanvasEvent::Poker) of the others here, with who sent it. Gives the
    /// answer that the host sends to all others.
    ///
    /// # Errors
    ///
    /// What no one can have done, as in [`Poker::apply`]. Nothing changes then.
    pub fn apply_poker(
        &mut self,
        change: &PokerChange,
        from: &Id,
    ) -> Result<Option<PokerChange>, ModelError> {
        let me = self.player();
        self.poker.apply(change, from, &me)
    }

    /// Takes in all that somebody else knows of planning poker, for a user who comes later. Only for what
    /// comes from whom the host trusts.
    ///
    /// # Errors
    ///
    /// As in [`Poker::catch_up`]. Nothing changes then.
    pub fn catch_up_poker(
        &mut self,
        whole: &PokerChange,
    ) -> Result<Option<PokerChange>, ModelError> {
        let me = self.player();
        self.poker.catch_up(whole, &me)
    }

    /// The user, also one who works alone.
    fn player(&self) -> Id {
        let me = self.people().me().cloned();
        me.unwrap_or_else(|| Id::new("me"))
    }

    /// What is chosen on the canvas, if it can be estimated: an element with a text, or an entry of the
    /// list that the user is in.
    fn chosen_subject(&self) -> Option<PokerSubject> {
        let picked = self.picked();
        let [only] = picked.as_slice() else {
            return None;
        };
        if let Form::Object(object) = &only.form
            && let Object::Records(list) = &**object
        {
            let inside = self.live.as_ref() == Some(&only.id);
            let at = inside.then(|| self.inner.records.chosen()).flatten()?;
            let title = list.name_of(list.record(at)?);
            return Some(PokerSubject::new(title).at(only.id.clone(), Some(at.clone())));
        }
        let title = title_of(only).filter(|title| !title.trim().is_empty())?;
        Some(PokerSubject::new(title).at(only.id.clone(), None))
    }

    /// Changes the drawing in one step. A list that the user is in stays open.
    fn put_estimate(
        &mut self,
        f: impl FnOnce(&mut Canvas) -> Result<bool, ModelError>,
    ) -> Result<bool, ModelError> {
        let lists = |element: &Element| matches!(&element.form, Form::Object(object) if matches!(&**object, Object::Records(_)));
        let live = self.live.as_ref().and_then(|id| self.canvas.get(id));
        if !live.is_some_and(lists) {
            self.stop();
        }
        let before = self.canvas.clone();
        let done = f(&mut self.canvas);
        self.commit(before);
        done
    }
}

/// Where an estimate can go on the canvas.
#[derive(Clone, Debug, PartialEq)]
enum Place {
    /// Nowhere: the element is gone or locked, or can hold none.
    Nowhere,
    /// On a note or a card.
    Tag(Id),
    /// Into one of these fields of a list, or a new one.
    Field(Vec<(Id, String)>),
}

fn place_of(state: &CanvasState, subject: &PokerSubject, card: &PokerCard) -> Place {
    let element = subject.element.as_ref().filter(|_| !state.reads);
    let Some(element) = element.and_then(|id| state.canvas.get(id)) else {
        return Place::Nowhere;
    };
    let Form::Object(object) = &element.form else {
        return Place::Nowhere;
    };
    match &**object {
        _ if element.locked || !matches!(card, PokerCard::Value(_)) => Place::Nowhere,
        Object::Note(_) | Object::Card(_) => Place::Tag(element.id.clone()),
        Object::Records(list)
            if subject
                .record
                .as_ref()
                .is_some_and(|id| list.record(id).is_some()) =>
        {
            let fields = estimate_fields(&state.canvas, subject, card).into_iter();
            Place::Field(fields.map(|f| (f.id.clone(), f.name.clone())).collect())
        }
        _ => Place::Nowhere,
    }
}

impl<S: 'static> Link<S> {
    fn poker(&self, part: &str) -> String {
        format!("{}/poker/{part}", self.key)
    }

    /// Does something in the game, and tells the host what the others are to know.
    fn play<C: IntoIterator<Item = PokerChange>>(
        &self,
        s: &mut S,
        tx: &mut Tx,
        f: impl FnOnce(&mut Poker, &Id) -> C,
    ) -> bool {
        let state = (self.get_mut)(s);
        let me = state.player();
        let mut did = false;
        for change in f(&mut state.poker, &me) {
            did = true;
            if let Some(emit) = &self.emit {
                emit(s, CanvasEvent::Poker(change), tx);
            }
        }
        did
    }

    fn begin(&self, s: &mut S, words: &CanvasPokerMessages, tx: &mut Tx) {
        let state = (self.get)(s);
        let title = || PokerSubject::new(&state.panels.poker.title.text);
        let subject = state.chosen_subject().unwrap_or_else(title);
        let Ok(deck) = state.panels.poker.deck() else {
            (self.get_mut)(s).panels.poker.wrong = true;
            tx.announce(words.own_wrong.clone(), LiveRegion::Assertive);
            tx.focus(self.poker("own"), true);
            return;
        };
        if self.play(s, tx, |poker, me| poker.begin(me, subject, deck).ok()) {
            let panel = &mut (self.get_mut)(s).panels.poker;
            panel.title = TextEdit::new("");
            panel.lost = false;
            tx.focus(self.poker("hand"), true);
        }
    }

    /// Agrees on an estimate, and puts it on the canvas if it has a place there.
    fn settle(
        &self,
        s: &mut S,
        (card, place, field): (PokerCard, &Place, Option<Id>),
        words: &CanvasPokerMessages,
        tx: &mut Tx,
    ) {
        let Some(round) = (self.get)(s).poker.round() else {
            return;
        };
        let subject = round.subject().clone();
        let agreed = card.clone();
        self.play(s, tx, |poker, me| poker.settle(me, agreed));
        let put = self.act(s, tx, |state| match place {
            Place::Nowhere => Ok(false),
            Place::Tag(id) => {
                state.put_estimate(|canvas| set_estimate(canvas, id, &card, &words.tag))
            }
            Place::Field(_) => state.put_estimate(|canvas| {
                set_estimate_field(canvas, &subject, &card, field.as_ref(), &words.estimate)
            }),
        });
        let panel = &mut (self.get_mut)(s).panels.poker;
        panel.lost = put.is_err();
        panel.field = None;
        tx.focus(self.poker("next"), true);
    }
}

/// The content of the panel.
pub(super) fn panel<S: 'static>(link: &Link<S>, s: &S, width: f32, kit: &Kit) -> El {
    let state = (link.get)(s);
    let words = std::rc::Rc::new(kit.ext::<CanvasPokerMessages>().into_owned());
    let draw = draw::Draw {
        link,
        state,
        kit,
        words: &words,
        width,
    };
    // Each part has a key of its own, so that it begins at its top.
    let (part, body) = match state.poker.round() {
        None => ("begin", draw.start()),
        Some(round) if round.is_revealed() => ("shown", draw.result(round)),
        Some(round) => ("choose", draw.choice(round)),
    };
    let past = draw.past();
    let layout = measures(kit);
    let list = col()
        .key(link.poker(&format!("scroll/{part}")))
        .grow(1.0)
        .min_h(0.0)
        .gap(layout.space.group)
        .scroll(ScrollSpec::default())
        .children(body)
        .children(past);
    // The ring around what has the focus is not cut off.
    Measures::reach_out(list, layout.ring())
}

/// Asks the user to a round of somebody else over the drawing, while the panel is closed.
pub(super) fn invitation<S: 'static>(link: &Link<S>, state: &CanvasState, kit: &Kit) -> Option<El> {
    let round = state.poker.round()?;
    let me = state.player();
    let asks = round.id().by != me && !round.is_revealed() && !round.has_chosen(&me);
    let declined = state.panels.poker.declined.as_ref() == Some(round.id());
    if !asks || declined || state.panel_is_open(CanvasPanel::Poker) {
        return None;
    }
    let words = kit.ext::<CanvasPokerMessages>();
    let layout = measures(kit);
    let least = layout.target;
    let by = &round.id().by;
    let name = state
        .people()
        .get(by)
        .map_or(words.left.as_str(), |who| who.name());
    let title = match round.subject().title.as_str() {
        "" => &words.untitled,
        title => title,
    };
    let ask = fill(&words.invite, &[("name", name), ("title", title)]);
    let joins = link.clone();
    let join = Button::new(words.join.clone())
        .variant(ButtonVariant::Contrast)
        .press_on_return(true)
        .on_press(move |s: &mut S, tx: &mut Tx| {
            (joins.get_mut)(s).set_panel(CanvasPanel::Poker, true);
            tx.focus(joins.poker("hand"), true);
        })
        .build(kit)
        .min_h(least)
        .key(link.poker("join"));
    let (declines, id) = (link.clone(), round.id().clone());
    let decline = IconButton::new(&glyphs::CLOSE)
        .variant(IconButtonVariant::GhostMuted)
        .help(words.decline.clone())
        .on_press(move |s: &mut S, tx: &mut Tx| {
            (declines.get_mut)(s).panels.poker.declined = Some(id.clone());
            tx.focus(declines.stage(), true);
        })
        .build(kit)
        .min_w(least)
        .min_h(least)
        .key(link.poker("decline"))
        .label(words.decline.clone());
    let roles = text_roles(kit);
    let line = text(ask)
        .role("status")
        .font(roles.style(roles.body))
        .color(kit.c.text_base)
        .wrap()
        .max_lines(2)
        .grow(1.0)
        .min_w(0.0);
    let space = layout.space;
    let card = row()
        .key(link.poker("invitation"))
        .role("group")
        .label(words.title.clone())
        .w_full()
        .items_center()
        .gap(space.related)
        .padding(space.related)
        .radius(layout.shape.panel)
        .border(layout.shape.line, kit.c.border_base)
        .fill(kit.c.bg_base)
        .child(line)
        .child(join)
        .child(decline);
    let shadow = &kit.ext::<Design>().level[2].shadow;
    Some(
        row()
            .pin(
                Some(space.related),
                Some(space.related),
                Some(space.related),
                None,
            )
            .justify_center()
            .child(
                col()
                    .w_full()
                    .max_w(WIDEST)
                    .child(kit.elevate(card, shadow)),
            ),
    )
}

/// The greatest width of the invitation, in points.
const WIDEST: f32 = 520.0;
