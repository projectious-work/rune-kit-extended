//! `ChannelList`: the channels and talks with what is unread in them.

use std::rc::Rc;

use rune::{El, GrowthSpec, ScrollSpec, TextEdit, Tx, TxHandler, col, icon, row, text};
use rune_kit::{Kit, TextInput, glyphs};

use super::message::badge;
use super::parts::{Clock, named, portrait, quiet};
use super::signs::{CHANNEL, GROUP};
use crate::model::base::{Id, ModelError, Person};
use crate::model::talk::{Talk, TalkKind, TalkSection};
use crate::model::time::{Instant, Zone};
use crate::view::messages::{TalkMessages, Written, fill};
use crate::view::tokens::{Readable, measures};

/// The most channels and talks of one list.
const TALKS: usize = 10_000;
/// The most letters of the filter.
const FILTER: usize = 200;

/// What the user wants in the list.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ChannelEvent {
    /// Show this channel or talk. It is the chosen one already.
    Open(Id),
    /// A section was folded or opened. The host can keep that for the next start.
    Fold {
        /// The section.
        section: Id,
        /// Whether only its title is there now.
        folded: bool,
    },
}

/// One line of the list: a section, or a talk of one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Line {
    Section(usize),
    Talk(usize, usize),
}

/// The channels and talks, which of them is open, and the filter.
pub struct ChannelsState {
    key: String,
    zone: Zone,
    now: Instant,
    sections: Vec<TalkSection>,
    folded: Vec<Id>,
    chosen: Option<Id>,
    filter: TextEdit,
    lines: Vec<Line>,
}

impl ChannelsState {
    /// An empty list, whose times are written for `zone`. `key` starts the keys of the elements.
    pub fn new(key: impl Into<String>, zone: Zone) -> ChannelsState {
        ChannelsState {
            key: key.into(),
            zone,
            now: Instant::EPOCH,
            sections: Vec::new(),
            folded: Vec::new(),
            chosen: None,
            filter: TextEdit::new(""),
            lines: Vec::new(),
        }
    }

    /// Tells the present time, so that the list can say "today". The library does not read it.
    pub fn set_now(&mut self, now: Instant) {
        self.now = now;
    }

    /// Shows these sections. What is folded, chosen and filtered stays.
    ///
    /// # Errors
    ///
    /// [`ModelError::LimitExceeded`] for more than 10,000 channels and talks, and
    /// [`ModelError::DuplicateId`] for an identity that comes twice. Nothing changes then.
    pub fn set_sections(&mut self, sections: Vec<TalkSection>) -> Result<(), ModelError> {
        let talks = || sections.iter().flat_map(|section| &section.talks);
        if talks().count() + sections.len() > TALKS {
            return Err(ModelError::LimitExceeded { limit: "talks" });
        }
        let mut known = std::collections::HashSet::new();
        let twice = talks().map(|talk| &talk.id).find(|id| !known.insert(*id));
        let mut named = std::collections::HashSet::new();
        let ids = sections.iter().map(|section| &section.id);
        let twice = twice.or_else(|| ids.into_iter().find(|id| !named.insert(*id)));
        if let Some(id) = twice {
            return Err(ModelError::DuplicateId { id: id.clone() });
        }
        self.sections = sections;
        self.arrange();
        Ok(())
    }

    /// The sections.
    pub fn sections(&self) -> &[TalkSection] {
        &self.sections
    }

    /// The channel or talk with this identity.
    pub fn talk(&self, id: &Id) -> Option<&Talk> {
        let mut talks = self.sections.iter().flat_map(|section| &section.talks);
        talks.find(|talk| talk.id == *id)
    }

    /// The same, to change the number of its unread messages or its last words.
    pub fn talk_mut(&mut self, id: &Id) -> Option<&mut Talk> {
        let mut talks = self.sections.iter_mut().flat_map(|s| &mut s.talks);
        talks.find(|talk| talk.id == *id)
    }

    /// The channel or talk that is open.
    pub fn chosen(&self) -> Option<&Id> {
        self.chosen.as_ref()
    }

    /// Marks a channel or talk as the open one.
    pub fn choose(&mut self, id: Option<Id>) {
        self.chosen = id;
    }

    /// Folds a section or opens it. What the user does is reported.
    pub fn fold(&mut self, section: &Id, folded: bool) {
        self.folded.retain(|known| known != section);
        if folded {
            self.folded.push(section.clone());
        }
        self.arrange();
    }

    fn is_folded(&self, section: &Id) -> bool {
        self.folded.contains(section)
    }

    /// Filters by the letters in the field.
    fn arrange(&mut self) {
        let wanted = self.filter.text.trim().to_lowercase();
        let fits = |talk: &Talk| wanted.is_empty() || talk.name.to_lowercase().contains(&wanted);
        let mut lines = Vec::new();
        for (at, section) in self.sections.iter().enumerate() {
            let found = section.talks.iter().enumerate();
            let found: Vec<_> = found.filter(|(_, talk)| fits(talk)).collect();
            if found.is_empty() && !wanted.is_empty() {
                continue;
            }
            lines.push(Line::Section(at));
            // Who searches wants to find what is folded too.
            if wanted.is_empty() && self.is_folded(&section.id) {
                continue;
            }
            lines.extend(found.iter().map(|(talk, _)| Line::Talk(at, *talk)));
        }
        self.lines = lines;
    }
}

type Handler<S> = Rc<dyn Fn(&mut S, ChannelEvent, &mut Tx)>;

/// The list of channels and talks. The arrow keys move through it, and Enter opens one.
///
/// ```
/// # use rune_kit_extended::model::talk::{Talk, TalkKind, TalkSection};
/// # use rune_kit_extended::model::time::Zone;
/// # use rune_kit_extended::view::talk::{ChannelEvent, ChannelList, ChannelsState};
/// # use rune_kit_extended::rune_kit::Kit;
/// struct App {
///     list: ChannelsState,
/// }
/// let mut app = App { list: ChannelsState::new("list", Zone::utc()) };
/// let sales = Talk::new("sales", "Sales", TalkKind::Channel).unread(3, 1);
/// app.list.set_sections(vec![TalkSection::new("1", "Channels", vec![sales])])?;
/// let element = ChannelList::new(|app: &App| &app.list, |app: &mut App| &mut app.list)
///     .on_event(|_app, event, _| {
///         if let ChannelEvent::Open(_id) = event {
///             // Show the messages of this channel.
///         }
///     })
///     .build(&app, &Kit::neutral(false));
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[must_use = "build gives the element"]
pub struct ChannelList<S> {
    get: fn(&S) -> &ChannelsState,
    get_mut: fn(&mut S) -> &mut ChannelsState,
    emit: Option<Handler<S>>,
    filters: bool,
    still: bool,
}

impl<S> Clone for ChannelList<S> {
    fn clone(&self) -> Self {
        ChannelList {
            get: self.get,
            get_mut: self.get_mut,
            emit: self.emit.clone(),
            filters: self.filters,
            still: self.still,
        }
    }
}

impl<S: 'static> ChannelList<S> {
    /// The list that these functions find in the host's state.
    pub fn new(
        state: fn(&S) -> &ChannelsState,
        state_mut: fn(&mut S) -> &mut ChannelsState,
    ) -> ChannelList<S> {
        ChannelList {
            get: state,
            get_mut: state_mut,
            emit: None,
            filters: true,
            still: false,
        }
    }

    /// Reports what the user opens and folds.
    pub fn on_event(
        mut self,
        f: impl Fn(&mut S, ChannelEvent, &mut Tx) + 'static,
    ) -> ChannelList<S> {
        self.emit = Some(Rc::new(f));
        self
    }

    /// Whether a field above the list filters it. It does at first.
    pub fn filters(mut self, on: bool) -> ChannelList<S> {
        self.filters = on;
        self
    }

    /// Builds every line and takes no input, for a story, which has no host.
    #[cfg(feature = "stories")]
    pub(super) fn still(mut self) -> ChannelList<S> {
        self.still = true;
        self
    }

    fn does(&self, f: impl Fn(&ChannelList<S>, &mut S, &mut Tx) + 'static) -> TxHandler {
        if self.still {
            return TxHandler::any(|_| {});
        }
        let list = self.clone();
        TxHandler::new(move |s: &mut S, tx: &mut Tx| f(&list, s, tx))
    }

    fn tell(&self, s: &mut S, event: ChannelEvent, tx: &mut Tx) {
        if let Some(emit) = &self.emit {
            emit(s, event, tx);
        }
    }

    /// The element. It fills the room that its parent gives it.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let messages = kit.ext::<TalkMessages>();
        let layout = measures(kit);
        let state = (self.get)(s);
        let filter = self.filters.then(|| self.filter(state, kit, &messages));
        let empty = state.lines.is_empty().then(|| {
            let words = if state.sections.is_empty() {
                &messages.no_talks
            } else {
                &messages.no_match
            };
            let words = quiet(kit, words.clone()).role("status").wrap();
            col()
                .key(format!("{}/none", state.key))
                .padding(layout.space.group)
                .child(words)
        });
        let some = !state.lines.is_empty();
        let list = some.then(|| self.list(s, kit, &messages));
        col()
            .key(state.key.clone())
            .grow(1.0)
            .min_h(0.0)
            .min_w(0.0)
            .self_stretch()
            .gap(layout.space.related)
            .children(filter)
            .children(empty)
            .children(list)
    }

    fn filter(&self, state: &ChannelsState, kit: &Kit, messages: &TalkMessages) -> El {
        let field = TextInput::new(&state.filter)
            .label(messages.filter.clone())
            .placeholder(messages.filter.clone())
            .width(None);
        let field = if self.still {
            field
        } else {
            let (edit, change) = (self.get_mut, self.get_mut);
            field
                .on_edit(move |s: &mut S| &mut edit(s).filter)
                .on_change(move |s: &mut S, _| {
                    let state = change(s);
                    if state.filter.text.chars().count() > FILTER {
                        state.filter.undo();
                    }
                    state.arrange();
                })
        };
        let field = field.build(kit).key(format!("{}/filter", state.key));
        row()
            .self_stretch()
            .padding(measures(kit).ring())
            .child(field.grow(1.0))
    }

    fn list(&self, s: &S, kit: &Kit, messages: &TalkMessages) -> El {
        let layout = measures(kit);
        let state = (self.get)(s);
        let count = state.lines.len();
        let (keys, builds) = (self.get, self.clone());
        let (texts, kit_of_rows) = (messages.clone(), kit.clone());
        let one = move |s: &S, at: usize| {
            let state = (builds.get)(s);
            let (kit, messages) = (&kit_of_rows, &texts);
            match state.lines.get(at) {
                Some(&Line::Section(at)) => builds.section(state, at, kit, messages),
                Some(&Line::Talk(section, at)) => {
                    let talks = state.sections.get(section).map(|section| &section.talks);
                    match talks.and_then(|talks| talks.get(at)) {
                        Some(talk) => builds.talk(state, talk, kit, messages),
                        None => col(),
                    }
                }
                None => col(),
            }
        };
        let rows = col().w_full();
        let rows = if self.still {
            rows.children((0..count).map(|at| one(s, at)))
        } else {
            rows.growth(GrowthSpec::default()).virtual_rows(
                count,
                layout.size.row,
                move |s: &S, at| line_key(keys(s), at).into(),
                one,
            )
        };
        col()
            .key(format!("{}/talks", state.key))
            .role("tree")
            .label(messages.talks.clone())
            .focus_group()
            .focus_group_memory(true)
            .grow(1.0)
            .min_h(0.0)
            .self_stretch()
            .scroll(ScrollSpec::default())
            .child(rows)
    }

    fn section(&self, state: &ChannelsState, at: usize, kit: &Kit, messages: &TalkMessages) -> El {
        let Some(section) = state.sections.get(at) else {
            return col();
        };
        let layout = measures(kit);
        let folded = state.is_folded(&section.id) && state.filter.text.trim().is_empty();
        let name = named(&section.name, false);
        let heard = || section.talks.iter().filter(|talk| !talk.muted);
        let unread: usize = heard().map(|talk| talk.unread).sum();
        let own: usize = heard().map(|talk| talk.mentions).sum();
        // What is folded away still says that something waits in it.
        let waits = (folded && unread > 0).then(|| badge(kit, unread, own > 0));
        let label = if waits.is_some() {
            let count = Written::of(kit).number(&unread.to_string());
            let unread = fill(&messages.talk_unread, &[("count", &count)]);
            format!("{name}, {unread}")
        } else {
            name.clone()
        };
        let sign = if folded {
            &glyphs::CHEVRON_RIGHT
        } else {
            &glyphs::CHEVRON_DOWN
        };
        let id = section.id.clone();
        row()
            .key(format!("{}/section/{}", state.key, section.id.key_part()))
            .role("treeitem")
            .level(1)
            .label(label)
            .expanded(!folded)
            .self_stretch()
            .items_center()
            .gap(layout.space.control)
            .min_h(layout.size.row.max(layout.target))
            .px(layout.space.related)
            .radius(layout.shape.control)
            .focusable(true)
            .press_on_return()
            .hover_fill(kit.c.hover)
            .on_press(self.does(move |list, s, tx| {
                let state = (list.get_mut)(s);
                let folded = !state.is_folded(&id);
                state.fold(&id, folded);
                let section = id.clone();
                list.tell(s, ChannelEvent::Fold { section, folded }, tx);
            }))
            .child(icon(sign, layout.icon.small).color(kit.c.icon_muted))
            .child(
                quiet(kit, name)
                    .single_line()
                    .truncate()
                    .min_w(0.0)
                    .grow(1.0)
                    .shrink(),
            )
            .children(waits)
    }

    fn talk(&self, state: &ChannelsState, talk: &Talk, kit: &Kit, messages: &TalkMessages) -> El {
        let layout = measures(kit);
        let name = named(&talk.name, false);
        let chosen = state.chosen.as_ref() == Some(&talk.id);
        let loud = talk.unread > 0 && !talk.muted;
        let clock = Clock {
            zone: &state.zone,
            now: state.now,
            messages,
            written: Written::of(kit),
        };
        let line = |words: String| {
            text(words)
                .readable(kit)
                .single_line()
                .truncate()
                .min_w(0.0)
                .grow(1.0)
                .shrink()
        };
        let (font, ink) = if loud {
            (kit.ty.ui_medium, kit.c.text_base)
        } else if talk.muted {
            (kit.ty.ui, kit.c.text_muted)
        } else {
            (kit.ty.ui, kit.c.text_base)
        };
        let time = talk
            .last
            .map(|last| quiet(kit, clock.short(last)).single_line());
        let first = row()
            .self_stretch()
            .items_center()
            .gap(layout.space.related)
            .child(line(name.clone()).font(font).color(ink))
            .children(time);
        let count = (talk.unread > 0).then(|| badge(kit, talk.unread, talk.mentions > 0 && loud));
        let detail = named(&talk.detail, false);
        let (first, second) = if detail.is_empty() {
            (first.children(count), None)
        } else {
            let words = line(detail)
                .font(crate::view::tokens::caption(kit))
                .color(kit.c.text_muted);
            let second = row()
                .self_stretch()
                .items_center()
                .gap(layout.space.related)
                .child(words)
                .children(count);
            (first, Some(second))
        };
        let words = col()
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .child(first)
            .children(second);
        let id = talk.id.clone();
        let base = row()
            .key(format!("{}/talk/{}", state.key, talk.id.key_part()))
            .role("treeitem")
            .level(2)
            .a11y_selected(chosen)
            .label(said(talk, name, kit, messages))
            .self_stretch()
            .items_center()
            .gap(layout.space.related)
            .min_h(layout.size.row.max(layout.target))
            .px(layout.space.related)
            .py(layout.space.control)
            .radius(layout.shape.control)
            .focusable(true)
            .press_on_return()
            .on_press(self.does(move |list, s, tx| {
                (list.get_mut)(s).chosen = Some(id.clone());
                list.tell(s, ChannelEvent::Open(id.clone()), tx);
            }))
            .child(sign(talk, kit))
            .child(words);
        if chosen {
            base.fill(kit.c.info.bg).current(rune::Current::Page)
        } else {
            base.hover_fill(kit.c.hover)
        }
    }
}

fn line_key(state: &ChannelsState, at: usize) -> String {
    let key = &state.key;
    let section = |at: usize| state.sections.get(at);
    match state.lines.get(at) {
        Some(&Line::Section(at)) => section(at)
            .map(|section| format!("{key}/section/{}", section.id.key_part()))
            .unwrap_or_default(),
        Some(&Line::Talk(of, at)) => section(of)
            .and_then(|section| section.talks.get(at))
            .map(|talk| format!("{key}/talk/{}", talk.id.key_part()))
            .unwrap_or_default(),
        None => format!("{key}/gone/{at}"),
    }
}

/// Everything about a talk that a screen reader says.
fn said(talk: &Talk, name: String, kit: &Kit, messages: &TalkMessages) -> String {
    let number = |count: usize| Written::of(kit).number(&count.to_string());
    let counted =
        |words: &str, count: usize| (count > 0).then(|| fill(words, &[("count", &number(count))]));
    let online = match talk.online {
        Some(true) => Some(messages.online.clone()),
        Some(false) => Some(messages.offline.clone()),
        None => None,
    };
    let private = matches!(talk.kind, TalkKind::Private).then(|| messages.talk_private.clone());
    let all = [
        Some(name),
        private,
        online,
        counted(&messages.talk_unread, talk.unread),
        counted(&messages.talk_mentions, talk.mentions),
        talk.muted.then(|| messages.talk_muted.clone()),
    ];
    all.into_iter().flatten().collect::<Vec<_>>().join(", ")
}

/// What stands before the name: the person of a direct talk, or the kind of a channel.
fn sign(talk: &Talk, kit: &Kit) -> El {
    let layout = measures(kit);
    let size = layout.icon.large;
    let drawn = |sign| icon(sign, layout.icon.regular).color(kit.c.icon_muted);
    let person = |person: &Person| {
        let dot = talk.online.map(|online| {
            let dot = layout.space.related;
            let (fill, line) = if online {
                (kit.c.success.icon, kit.c.success.icon)
            } else {
                (kit.c.bg_base, kit.c.icon_muted)
            };
            col()
                .size(dot, dot)
                .radius(layout.shape.full)
                .fill(fill)
                .border(layout.shape.line, line)
                .absolute(size - dot, size - dot)
        });
        col().child(portrait(kit, person, size, None)).children(dot)
    };
    let inner = match &talk.kind {
        TalkKind::Channel => drawn(&CHANNEL),
        TalkKind::Private => drawn(&glyphs::LOCK),
        TalkKind::Direct(who) => person(who),
        TalkKind::Group => drawn(&GROUP),
    };
    row().size(size, size).center().a11y_hidden().child(inner)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> ChannelsState {
        let talk = |id: &str| Talk::new(id, format!("Talk {id}"), TalkKind::Channel);
        let sections = vec![
            TalkSection::new("s", "First", vec![talk("a"), talk("b")]),
            TalkSection::new("t", "Second", vec![talk("c")]),
        ];
        let mut state = ChannelsState::new("l", Zone::utc());
        assert!(state.set_sections(sections).is_ok());
        state
    }

    #[test]
    fn tlk071_a_filter_finds_what_is_folded() {
        use Line::{Section, Talk};
        let mut state = state();
        state.fold(&Id::new("s"), true);
        assert_eq!(state.lines, [Section(0), Section(1), Talk(1, 0)]);
        state.filter = TextEdit::new(" TALK B ");
        state.arrange();
        assert_eq!(state.lines, [Section(0), Talk(0, 1)]);
        state.filter = TextEdit::new("none");
        state.arrange();
        assert!(state.lines.is_empty());
    }

    #[test]
    fn tlk070_a_talk_that_comes_twice_changes_nothing() {
        let mut state = state();
        let talk = || Talk::new("x", "X", TalkKind::Group);
        let twice = vec![
            TalkSection::new("u", "U", vec![talk()]),
            TalkSection::new("v", "V", vec![talk()]),
        ];
        assert!(state.set_sections(twice).is_err());
        assert_eq!(state.sections().len(), 2);
        assert!(state.talk(&Id::new("c")).is_some());
    }
}
