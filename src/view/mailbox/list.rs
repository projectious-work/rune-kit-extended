//! The list of messages, of which only those in view are built.

use std::hash::{DefaultHasher, Hash, Hasher};

use rune::{Chord, El, GrowthSpec, Key, KeyEvent, Mods, ScrollSpec, Tx, TxHandler, col, icon, row};
use rune_kit::{Kit, SwipeAction, SwipeActionTone, SwipeRow, glyphs};

use super::action::{MailAction, MailEvent, MailSwipe};
use super::rows::{Line, Rows, Standing};
use super::state::{MailboxState, Meant, place_key, scroll_key};
use super::view::Link;
use crate::model::base::Id;
use crate::model::mailbox::{MailColleague, MailPlace, MailRow};
use crate::view::tokens::{ink_on, measures};

/// The width of the place that selects a row, in rows.
const SELECT: f32 = 0.8;

/// How many rows a page key moves.
const PAGE: isize = 10;

/// The list with what it offers.
pub(super) struct List<'v, S> {
    pub(super) link: &'v Link<S>,
    pub(super) actions: &'v [MailAction],
    pub(super) rows: Rows,
    /// An open message takes the place of the list.
    pub(super) single: bool,
    /// Every row is built at once and nothing takes input: a story has no host.
    pub(super) still: bool,
}

impl<S: 'static> List<'_, S> {
    pub(super) fn build(self, s: &S) -> El {
        let state = (self.link.get)(s);
        let kit = self.rows.kit.clone();
        let layout = measures(&kit);
        let count = state.list().rows().len();
        let (height, day) = (self.rows.height(), self.rows.day_height());
        let label = self.rows.messages.messages.clone();
        let (link, still) = (self.link.clone(), self.still);
        let keyed = self.link.clone();
        let (sides, swipes) = (self.swipes(), self.swipes().is_some());
        let (actions, single) = (self.actions.to_vec(), self.single);
        let one = Builder {
            link: self.link.clone(),
            rows: self.rows,
            sides,
            single,
        };
        let content = if still {
            col()
                .w_full()
                .children((0..count).map(|at| one.still(state, at)))
        } else {
            let mut version = DefaultHasher::new();
            (state.list().revision(), height.to_bits(), day.to_bits()).hash(&mut version);
            let mut names = DefaultHasher::new();
            (state.list().revision(), &state.key, swipes).hash(&mut names);
            col()
                .w_full()
                .growth(GrowthSpec::default())
                .virtual_rows_version(names.finish())
                .virtual_rows(
                    count,
                    height,
                    move |s: &S, at| row_key((keyed.get)(s), at, swipes).into(),
                    move |s: &S, at| one.live(s, at),
                )
                .virtual_row_heights({
                    let link = self.link.clone();
                    move |s: &S, at| match (link.get)(s).list().rows().get(at) {
                        Some(MailRow::Day(_)) => day,
                        _ => height,
                    }
                })
                .virtual_row_heights_version(version.finish())
        };
        let mut list = col()
            .key(scroll_key(&state.key))
            .role("listbox")
            .label(label)
            .multiselectable(true)
            .focusable(true)
            .grow(1.0)
            .min_h(0.0)
            .self_stretch()
            .radius(layout.shape.panel)
            .fill(kit.c.bg_base)
            .border(layout.shape.line, kit.c.border_base)
            .padding(layout.space.hairline)
            .scroll(ScrollSpec::default())
            .child(content);
        if single && !still {
            let link = self.link.clone();
            // The open message is gone, and with it what had the keys.
            list = list.on_mount(move |s: &mut S, tx: &mut Tx| {
                let state = (link.get_mut)(s);
                if std::mem::take(&mut state.lost) {
                    tx.focus(scroll_key(&state.key), false);
                    state.scroll_to_cursor(tx);
                }
            });
        }
        if !still {
            list =
                list.on_key(move |s: &mut S, event, tx| key(&link, &actions, single, s, event, tx));
        }
        if let Some(place) = state.cursor_row().and_then(|row| state.list().place(row)) {
            list = list.active_descendant(place_key(&state.key, &place));
        }
        list
    }

    /// What a swipe offers, if anything.
    fn swipes(&self) -> Option<[Vec<MailAction>; 2]> {
        let side = |side| {
            let all = self.actions.iter().filter(|a| a.swipe == Some(side));
            all.cloned().collect::<Vec<_>>()
        };
        let sides = [side(MailSwipe::Start), side(MailSwipe::End)];
        let touch = self.single || self.rows.kit.touch_controls();
        (touch && !self.still && sides.iter().any(|side| !side.is_empty())).then_some(sides)
    }
}

fn row_key(state: &MailboxState, at: usize, swipes: bool) -> String {
    match (state.list().place(at), state.list().rows().get(at)) {
        (Some(place), _) if swipes => format!("{}/swipe", place_key(&state.key, &place)),
        (Some(place), _) => place_key(&state.key, &place),
        (None, Some(MailRow::Day(day))) => format!("{}/day/{day}", state.key),
        (None, _) => format!("{}/gone/{at}", state.key),
    }
}

/// Builds the rows that are in view.
struct Builder<S> {
    link: Link<S>,
    rows: Rows,
    sides: Option<[Vec<MailAction>; 2]>,
    single: bool,
}

impl<S: 'static> Builder<S> {
    /// A row, and the message or thread in it.
    fn row(
        &self,
        state: &MailboxState,
        at: usize,
        select: impl FnOnce(&Kit, usize, usize) -> El,
    ) -> (El, Option<MailPlace>) {
        let (list, kit) = (state.list(), &self.rows.kit);
        let Some(row) = list.rows().get(at).copied() else {
            return (col(), None);
        };
        let (number, inner) = match row {
            MailRow::Day(day) => {
                let key = format!("{}/day/{day}", state.key);
                return (self.rows.day(day).key(key), None);
            }
            MailRow::Thread(number) => (number, false),
            MailRow::Mail { number, inner } => (number, inner),
        };
        let (Some(place), Some(mail)) = (list.place(at), list.mails().get(number)) else {
            return (col(), None);
        };
        let thread = match &place {
            MailPlace::Thread(id) => list.thread(id),
            MailPlace::Mail(_) => None,
        };
        let one = [number];
        let members: &[usize] = thread.map_or(&one, |thread| &thread.members);
        let expanded = matches!(&place, MailPlace::Thread(id) if list.is_open(id));
        let line = Line {
            mail,
            thread,
            place: &place,
            inner,
            expanded,
            colleagues: colleagues(state, members),
        };
        let chosen = state.selected_of(members.iter().copied());
        let opened = state.opened().is_some_and(|id| {
            // An open thread shows the open message itself.
            !expanded && members.iter().any(|&at| list.mails()[at].id == *id)
        });
        let standing = Standing {
            selected: chosen == members.len(),
            open: opened,
            cursor: state.cursor_row() == Some(at),
        };
        let select = select(kit, chosen, members.len());
        let count = list.rows().len();
        let row = self
            .rows
            .row(&line, standing, state, select)
            .key(place_key(&state.key, &place))
            .position_in_set(at + 1, count);
        (row, Some(place))
    }

    fn still(&self, state: &MailboxState, at: usize) -> El {
        self.row(state, at, select_box).0
    }

    fn live(&self, s: &S, at: usize) -> El {
        let state = (self.link.get)(s);
        let (boxed, place) = (self.link.clone(), state.list().place(at));
        let select = move |kit: &Kit, chosen: usize, all: usize| {
            let layout = measures(kit);
            let wide = layout.target.max(layout.size.row * SELECT);
            let key = place.as_ref().map(|place| place_key(&state.key, place));
            let mut around = row()
                .key(format!("{}/select", key.unwrap_or_default()))
                .size(wide, wide.min(select_height(kit)))
                .center()
                .a11y_hidden()
                .preserve_focus_on_press(true)
                .child(select_box(kit, chosen, all));
            if let Some(place) = place {
                around = around.on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                    boxed.toggle(s, &place, tx);
                }));
            }
            around
        };
        let (row, Some(place)) = self.row(state, at, select) else {
            return self.still(state, at);
        };
        let (pressed, toggled, reached) = (self.link.clone(), self.link.clone(), self.link.clone());
        let (press, toggle, reach) = (place.clone(), place.clone(), place.clone());
        let single = self.single;
        let row = row
            .focusable(false)
            .preserve_focus_on_press(true)
            .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                pressed.press(s, &press, single, tx);
            }))
            .on_press_with(
                Mods::CMD,
                TxHandler::new(move |s: &mut S, tx: &mut Tx| toggled.toggle(s, &toggle, tx)),
            )
            .on_press_with(
                Mods::SHIFT,
                TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                    let row = (reached.get)(s).list().row(&reach);
                    if let Some(row) = row {
                        reached.reach(s, row, tx);
                    }
                }),
            );
        match &self.sides {
            Some(sides) => self.swiped(state, place, row, sides),
            None => row,
        }
    }

    /// The row with what a finger uncovers at its sides.
    fn swiped(
        &self,
        state: &MailboxState,
        place: MailPlace,
        row: El,
        [start, end]: &[Vec<MailAction>; 2],
    ) -> El {
        let kit = &self.rows.kit;
        let key = format!("{}/swipe", place_key(&state.key, &place));
        let offer = |action: &MailAction| {
            let (link, id, place) = (self.link.clone(), action.id.clone(), place.clone());
            let mut offer = SwipeAction::new(action.id.key_part(), action.label.clone())
                .tone(if action.danger {
                    SwipeActionTone::Danger
                } else {
                    SwipeActionTone::Info
                })
                .on_trigger_tx(move |s: &mut S, tx: &mut Tx| {
                    let mails = (link.get)(s).list().members(&place);
                    link.act(s, &id, mails, tx);
                });
            if let Some(icon) = action.icon {
                offer = offer.icon(icon);
            }
            offer
        };
        let get_mut = self.link.get_mut;
        SwipeRow::new(key, place.clone(), &state.swipe, row)
            .leading_actions(start.iter().map(offer))
            .trailing_actions(end.iter().map(offer))
            .surface_fill(kit.c.bg_base)
            .context_menu(false)
            .bind(move |s: &mut S| &mut get_mut(s).swipe)
            .build(kit)
    }
}

/// The height of the place that selects a row.
fn select_height(kit: &Kit) -> f32 {
    (2.0 * kit.ty.ui.line_height).max(measures(kit).target)
}

/// The box of a row. It is only drawn: a reader hears the row, and the keys select it.
fn select_box(kit: &Kit, chosen: usize, all: usize) -> El {
    let (layout, c) = (measures(kit), &kit.c);
    let glyph = if chosen == all {
        &glyphs::CHECK_SMALL
    } else {
        &glyphs::MINUS
    };
    let around = row()
        .size(layout.icon.regular, layout.icon.regular)
        .center()
        .radius(layout.shape.small)
        .a11y_hidden();
    if chosen == 0 {
        return around.border(layout.shape.line, c.border_strong);
    }
    let sign = icon(glyph, layout.icon.small).color(ink_on(kit, c.icon_accent));
    around.fill(c.icon_accent).child(sign)
}

fn colleagues<'s>(state: &'s MailboxState, members: &[usize]) -> Vec<&'s MailColleague> {
    let mails = state.list().mails();
    let of = |at: &usize| state.colleagues(&mails[*at].id).iter();
    members.iter().flat_map(of).collect()
}

fn key<S: 'static>(
    link: &Link<S>,
    actions: &[MailAction],
    single: bool,
    s: &mut S,
    event: &KeyEvent,
    tx: &mut Tx,
) -> bool {
    if act_by_key(link, actions, s, event, tx) {
        return true;
    }
    let mods = event.mods;
    if event.is_command('a') && !mods.shift && !mods.alt {
        let all = (link.get)(s).all();
        link.select(s, all, tx);
        return true;
    }
    if mods.cmd || mods.ctrl || mods.alt {
        return false;
    }
    if let Some(row) = moved((link.get)(s), &event.key) {
        if mods.shift {
            link.reach(s, row, tx);
        } else {
            link.go(s, row, tx);
        }
        return true;
    }
    if mods.shift {
        return false;
    }
    let state = (link.get)(s);
    let place = state.cursor_row().and_then(|row| state.list().place(row));
    match (&event.key, place) {
        (Key::Escape, _) if state.any_selected() > 0 => link.select(s, Vec::new(), tx),
        (Key::Enter, Some(place)) => link.enter(s, &place, single, tx),
        (Key::Right, Some(place)) => return link.unfold(s, &place, tx),
        (Key::Left, Some(place)) => return link.fold(s, &place, tx),
        (Key::Text(text), Some(place)) => match text.as_str() {
            " " => link.toggle(s, &place, tx),
            "f" | "F" => {
                let meant = (link.get)(s).meant();
                link.flag(s, &meant, tx);
            }
            "u" | "U" => {
                let meant = (link.get)(s).meant();
                link.read(s, &meant, tx);
            }
            _ => return false,
        },
        _ => return false,
    }
    true
}

/// The row that a key leads to.
fn moved(state: &MailboxState, key: &Key) -> Option<usize> {
    let end = isize::try_from(state.list().rows().len()).unwrap_or(isize::MAX);
    match key {
        Key::Up => state.step(-1),
        Key::Down => state.step(1),
        Key::PageUp => state.step(-PAGE),
        Key::PageDown => state.step(PAGE),
        Key::Home => state.step(-end),
        Key::End => state.step(end),
        _ => None,
    }
}

fn act_by_key<S: 'static>(
    link: &Link<S>,
    actions: &[MailAction],
    s: &mut S,
    event: &KeyEvent,
    tx: &mut Tx,
) -> bool {
    let hit = actions.iter().find(|action| {
        let keys = action.keys.as_deref().map(Chord::parse);
        matches!(keys, Some(Ok(keys)) if keys.matches_tx(event, tx))
    });
    let Some(action) = hit else { return false };
    let state = (link.get)(s);
    let mails = state.ids(&state.meant());
    if mails.is_empty() || (action.single && mails.len() > 1) {
        return false;
    }
    link.act(s, &action.id, mails, tx);
    true
}

impl<S: 'static> Link<S> {
    /// A press on a row: opens the message, or shows and hides those of a thread.
    fn press(&self, s: &mut S, place: &MailPlace, single: bool, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        // The keys go on from the row that was pressed.
        tx.focus(scroll_key(&state.key), false);
        state.cursor = Some(place.clone());
        state.anchor = None;
        self.enter(s, place, single, tx);
    }

    fn enter(&self, s: &mut S, place: &MailPlace, single: bool, tx: &mut Tx) {
        match place {
            MailPlace::Mail(id) => self.open(s, id, single, tx),
            MailPlace::Thread(thread) => {
                let state = (self.get_mut)(s);
                let open = !state.list().is_open(thread);
                let newest = state.list().members(place).into_iter().next();
                state.set_open(thread, open);
                // Beside the list there is room for the newest message at once.
                if let Some(newest) = newest.filter(|_| open && !single) {
                    self.open(s, &newest, single, tx);
                    (self.get_mut)(s).cursor = Some(place.clone());
                }
            }
        }
    }

    fn unfold(&self, s: &mut S, place: &MailPlace, tx: &mut Tx) -> bool {
        let MailPlace::Thread(thread) = place else {
            return false;
        };
        let state = (self.get_mut)(s);
        if !state.list().is_open(thread) {
            state.set_open(thread, true);
        } else if let Some(row) = state.step(1) {
            self.go(s, row, tx);
        }
        true
    }

    fn fold(&self, s: &mut S, place: &MailPlace, tx: &mut Tx) -> bool {
        let state = (self.get_mut)(s);
        let thread = match place {
            MailPlace::Thread(thread) => thread.clone(),
            MailPlace::Mail(id) => {
                let thread = state.list().get(id).and_then(|mail| mail.thread.clone());
                match thread.filter(|thread| state.list().thread(thread).is_some()) {
                    Some(thread) => thread,
                    None => return false,
                }
            }
        };
        if matches!(place, MailPlace::Thread(_)) {
            let open = state.list().is_open(&thread);
            state.set_open(&thread, false);
            return open;
        }
        if let Some(row) = state.list().row(&MailPlace::Thread(thread)) {
            self.go(s, row, tx);
        }
        true
    }

    /// Moves the keys to a row.
    fn go(&self, s: &mut S, row: usize, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        state.cursor = state.list().place(row);
        state.anchor = None;
        state.scroll_to_cursor(tx);
    }

    /// Selects all from where the selection began to a row.
    fn reach(&self, s: &mut S, row: usize, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if state.anchor.is_none() {
            state.anchor = state.cursor.clone().or_else(|| state.list().place(row));
        }
        let from = state.anchor.as_ref().and_then(|at| state.list().row(at));
        state.cursor = state.list().place(row);
        state.select_rows(from.unwrap_or(row), row);
        state.scroll_to_cursor(tx);
        self.tell(s, MailEvent::Selected, tx);
    }

    fn toggle(&self, s: &mut S, place: &MailPlace, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        state.cursor = Some(place.clone());
        state.anchor = Some(place.clone());
        state.toggle(place);
        tx.focus(scroll_key(&state.key), false);
        self.tell(s, MailEvent::Selected, tx);
    }

    pub(super) fn select(&self, s: &mut S, mails: Vec<Id>, tx: &mut Tx) {
        (self.get_mut)(s).select(mails);
        self.tell(s, MailEvent::Selected, tx);
    }

    /// Flags these, or takes the flag away if all of them have one.
    pub(super) fn flag(&self, s: &mut S, meant: &Meant, tx: &mut Tx) {
        let state = (self.get)(s);
        let (mails, on) = (state.ids(meant), !state.all_flagged(meant));
        if !mails.is_empty() {
            self.tell(s, MailEvent::Flagged { mails, on }, tx);
        }
    }

    /// Counts these as read, or as not read if all of them are.
    pub(super) fn read(&self, s: &mut S, meant: &Meant, tx: &mut Tx) {
        let state = (self.get)(s);
        let (mails, on) = (state.ids(meant), state.any_unread(meant));
        if !mails.is_empty() {
            self.tell(s, MailEvent::Read { mails, on }, tx);
        }
    }
}

impl MailboxState {
    pub(super) fn scroll_to_cursor(&self, tx: &mut Tx) {
        let place = self.cursor_row().and_then(|row| self.list().place(row));
        if let Some(place) = place {
            let key = place_key(&self.key, &place);
            // A row that can be swiped is a row in a row; only one of the two exists.
            let swiped = format!("{key}/swipe");
            for key in [key, swiped] {
                tx.scroll_center_unless_visible_in(scroll_key(&self.key), key);
            }
        }
    }
}
