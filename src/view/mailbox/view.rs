//! `MailboxView`: the list of messages and the open one.

use std::rc::Rc;

use rune::{El, Image, Tx, col, row};
use rune_kit::{Checkbox, Kit};

use super::action::{MailAction, MailEvent};
use super::letter::{Pane, Pictures, own_tools, tool};
use super::list::List;
use super::parts::{Times, quiet};
use super::rows::Rows;
use super::state::{MailboxState, Meant, scroll_key};
use crate::model::base::Id;
use crate::view::messages::{MailMessages, Written, fill};
use crate::view::patterns::{FoldedLine, StatePanel, ToolItem};
use crate::view::tokens::measures;

type Handler<S> = Rc<dyn Fn(&mut S, MailEvent, &mut Tx)>;

/// Finds the state in the host and tells the host what the user wants.
pub(super) struct Link<S> {
    pub(super) get: fn(&S) -> &MailboxState,
    pub(super) get_mut: fn(&mut S) -> &mut MailboxState,
    emit: Option<Handler<S>>,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Self {
        Link {
            get: self.get,
            get_mut: self.get_mut,
            emit: self.emit.clone(),
        }
    }
}

impl<S: 'static> Link<S> {
    pub(super) fn tell(&self, s: &mut S, event: MailEvent, tx: &mut Tx) {
        if let Some(emit) = &self.emit {
            emit(s, event, tx);
        }
    }

    pub(super) fn act(&self, s: &mut S, action: &Id, mails: Vec<Id>, tx: &mut Tx) {
        let action = action.clone();
        let reads = (self.get)(s).opened().is_some();
        self.tell(s, MailEvent::Action { action, mails }, tx);
        let state = (self.get_mut)(s);
        // The button of a message that is gone had the keys.
        if reads && std::mem::take(&mut state.lost) {
            tx.focus(scroll_key(&state.key), false);
            state.scroll_to_cursor(tx);
        }
    }
}

/// Where an open message shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MailLayout {
    /// Beside the list.
    #[default]
    Beside,
    /// Below the list, whose rows have one line then.
    Below,
    /// In place of the list, for a phone. A button leads back to the same row.
    Single,
}

/// A mailbox: the messages by day, with threads that open and close, and the open message beside them.
/// It fills the room that its parent gives it.
///
/// The host owns the messages. The view reports what the user wants, and changes only what is open and
/// selected. Pictures from outside stay blocked until the user allows them; before that, not even the
/// host hears of them.
///
/// ```
/// # use rune_kit_extended::model::mailbox::{MailAddress, MailSummary};
/// # use rune_kit_extended::model::time::{Instant, Zone};
/// # use rune_kit_extended::view::mailbox::{MailAction, MailEvent, MailboxState, MailboxView};
/// # use rune_kit_extended::rune_kit::Kit;
/// struct App {
///     mail: MailboxState,
/// }
/// let mut app = App { mail: MailboxState::new("mail", Zone::utc()) };
/// let at = Instant::parse("2027-01-02T09:30:00Z").unwrap();
/// let mira = MailAddress::new("mira@bakery.example").named("Mira Vale");
/// app.mail.put([MailSummary::new("1", mira, "Rye bread", at).unread(true)]);
/// let element = MailboxView::new(|app: &App| &app.mail, |app: &mut App| &mut app.mail)
///     .actions(vec![MailAction::new("archive", "Archive").keys("e")])
///     .on_event(|app: &mut App, event, _| {
///         // The host asks its server, and passes on what came of it.
///         if let MailEvent::Action { mails, .. } = event {
///             app.mail.remove(&mails);
///         }
///     })
///     .build(&app, &Kit::neutral(false), &mut Vec::new());
/// ```
#[must_use = "build gives the element"]
pub struct MailboxView<S> {
    link: Link<S>,
    actions: Vec<MailAction>,
    layout: MailLayout,
    pictures: Option<Pictures>,
    pane: Option<El>,
    still: bool,
}

impl<S: 'static> MailboxView<S> {
    /// The view of the mailbox that these functions find in the host's state.
    pub fn new(
        state: fn(&S) -> &MailboxState,
        state_mut: fn(&mut S) -> &mut MailboxState,
    ) -> MailboxView<S> {
        MailboxView {
            link: Link {
                get: state,
                get_mut: state_mut,
                emit: None,
            },
            actions: Vec::new(),
            layout: MailLayout::default(),
            pictures: None,
            pane: None,
            still: false,
        }
    }

    /// Reports what the user wants.
    pub fn on_event(mut self, f: impl Fn(&mut S, MailEvent, &mut Tx) + 'static) -> MailboxView<S> {
        self.link.emit = Some(Rc::new(f));
        self
    }

    /// What the host can do with messages, the most important first.
    pub fn actions(mut self, actions: Vec<MailAction>) -> MailboxView<S> {
        self.actions = actions;
        self
    }

    /// Where an open message shows.
    pub fn layout(mut self, layout: MailLayout) -> MailboxView<S> {
        self.layout = layout;
        self
    }

    /// Gives the picture for its place in a message. It is asked for a `cid:` place, which came with
    /// the message, at once, and for every other one after the user allowed it.
    pub fn images(mut self, f: impl Fn(&str) -> Option<Image> + 'static) -> MailboxView<S> {
        self.pictures = Some(Rc::new(f));
        self
    }

    /// Shows this in place of the open message, such as the [`MailComposer`](super::MailComposer).
    pub fn pane(mut self, pane: Option<El>) -> MailboxView<S> {
        self.pane = pane;
        self
    }

    /// Builds every row and takes no input, for a story, which has no host.
    #[cfg(feature = "stories")]
    pub(super) fn still(mut self) -> MailboxView<S> {
        self.still = true;
        self
    }

    /// The element. An open menu goes into `layer`.
    pub fn build(mut self, s: &S, kit: &Kit, layer: &mut Vec<El>) -> El {
        let state = (self.link.get)(s);
        let messages = kit.ext::<MailMessages>().into_owned();
        let times = Times::of(kit, state.list(), state.now);
        let gap = measures(kit).space.related;
        let single = self.layout == MailLayout::Single;
        let given = self.pane.take();
        let side = (!single || given.is_some() || state.opened().is_some()).then(|| {
            given.unwrap_or_else(|| {
                let pane = Pane {
                    link: &self.link,
                    actions: &self.actions,
                    pictures: self.pictures.clone(),
                    kit,
                    messages: &messages,
                    times: &times,
                    single,
                    still: self.still,
                };
                pane.build(state, layer)
            })
        });
        let around = |el: El| {
            el.key(state.key.clone())
                .grow(1.0)
                .min_h(0.0)
                .min_w(0.0)
                .self_stretch()
                .gap(gap)
        };
        if single && let Some(side) = side {
            return around(col()).child(side);
        }
        let list = col()
            .key(format!("{}/messages", state.key))
            .min_h(0.0)
            .min_w(0.0)
            .self_stretch()
            .gap(measures(kit).space.control)
            .child(self.bar(state, kit, &messages, layer))
            .child(self.list(s, kit, messages.clone(), times.clone()));
        let side = side.map(|side| {
            col()
                .key(format!("{}/side", state.key))
                .min_h(0.0)
                .min_w(0.0)
                .self_stretch()
                .child(side)
        });
        // The shares of the list and of the message.
        match self.layout {
            MailLayout::Below => around(col())
                .child(list.h(0.0).grow(2.0))
                .children(side.map(|side| side.h(0.0).grow(3.0))),
            _ => around(row())
                .child(list.w(0.0).grow(2.0))
                .children(side.map(|side| side.w(0.0).grow(3.0))),
        }
    }

    fn list(&self, s: &S, kit: &Kit, messages: MailMessages, times: Times) -> El {
        let state = (self.link.get)(s);
        if state.list().rows().is_empty() {
            let panel = StatePanel::empty(format!("{}/state", state.key));
            return col()
                .key(format!("{}/nothing", state.key))
                .grow(1.0)
                .min_h(0.0)
                .self_stretch()
                .child(panel.title(messages.empty.clone()).build(kit));
        }
        let rows = Rows {
            kit: kit.clone(),
            messages,
            times,
            slim: self.layout == MailLayout::Below,
        };
        let list = List {
            link: &self.link,
            actions: &self.actions,
            rows,
            single: self.layout == MailLayout::Single,
            still: self.still,
        };
        list.build(s)
    }

    /// The box that selects everything, and how many there are or what can be done with the selected.
    fn bar(
        &self,
        state: &MailboxState,
        kit: &Kit,
        words: &MailMessages,
        layer: &mut Vec<El>,
    ) -> El {
        let layout = measures(kit);
        let (chosen, all) = (state.any_selected(), state.list().mails().len());
        let link = self.link.clone();
        let mut every = Checkbox::new(chosen > 0 && chosen == all)
            .indeterminate(chosen > 0 && chosen < all)
            .label(words.select_all.clone())
            .hide_label();
        if !self.still {
            every = every.on_toggle_tx(move |s: &mut S, tx: &mut Tx| {
                let none = (link.get)(s).any_selected() > 0;
                let mails = if none {
                    Vec::new()
                } else {
                    (link.get)(s).all()
                };
                link.select(s, mails, tx);
            });
        }
        let every = every
            .build(kit)
            .min_h(layout.target)
            .min_w(layout.target)
            .justify_center()
            .key(format!("{}/every", state.key));
        let number = Written::of(kit);
        let count = |words: &str, count: usize| {
            fill(words, &[("count", &number.amount(&count.to_string()))])
        };
        let rest = if chosen == 0 {
            let (all, unread) = (count(&words.count, all), state.list().unread());
            let line = if unread == 0 {
                all
            } else {
                format!("{all} · {}", count(&words.count_unread, unread))
            };
            quiet(kit, line)
                .key(format!("{}/count", state.key))
                .single_line()
                .truncate()
                .min_w(0.0)
                .shrink()
        } else {
            self.selection(state, kit, words, count(&words.selected, chosen), layer)
        };
        row()
            .key(format!("{}/bar", state.key))
            .self_stretch()
            .min_h(layout.target.max(layout.size.row))
            .items_center()
            .gap(layout.space.control)
            .child(every)
            .child(rest)
    }

    fn selection(
        &self,
        state: &MailboxState,
        kit: &Kit,
        words: &MailMessages,
        count: String,
        layer: &mut Vec<El>,
    ) -> El {
        let get_mut = self.link.get_mut;
        let mut line = FoldedLine::new(&state.key, words.actions.clone(), move |s: &mut S| {
            &mut get_mut(s).tools
        });
        let note = ToolItem::note(Id::new("mail-count"), count).keep(0);
        line.add(note, Rc::new(|_, _| {}));
        let actions = self.actions.iter();
        let actions = actions.filter(|action| !action.single || state.any_selected() == 1);
        for (rank, action) in (1_u8..).zip(actions) {
            line.add(
                tool(action).keep(rank),
                self.link.acts(&action.id, Meant::Selection),
            );
        }
        for (item, act) in own_tools(&self.link, state, words, &Meant::Selection) {
            line.add(item, act);
        }
        #[cfg(feature = "stories")]
        if self.still {
            line = line.still();
        }
        line.beside(&state.tools, kit, layer)
    }
}
