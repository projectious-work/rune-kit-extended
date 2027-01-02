//! `CommandPalette`: find and run a command by keyboard (`command-palette`).
//!
//! The host owns the commands and keeps a [`CommandPaletteState`]. It binds the key that calls
//! [`CommandPaletteState::open`], puts the layer of [`CommandPalette::build`] over its content and
//! runs what the event names.

use crate::view::tokens::Readable;
use std::collections::HashSet;
use std::rc::Rc;

use rune::{
    El, GrowthSpec, Key, KeyEvent, LiveRegion, ScrollSpec, TextEdit, Tx, TxHandler, col, row, text,
};
use rune_kit::search::{Fold, FoldScratch, FoldSearcher};
use rune_kit::{Dialog, Divider, Keybind, Kit, TextInput};

use super::StatePanel;
use crate::model::base::Id;
use crate::view::messages::{Messages, fill};
use crate::view::tokens::PatternTokens;
use crate::view::tokens::{Design, caption, measures};

/// The width of the palette, in points.
const WIDTH: f32 = 560.0;
/// The height of the list; it stays while the search changes, so that nothing jumps.
const LIST: f32 = 360.0;

/// A command of the host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Command {
    /// What the palette reports; unique among the commands.
    pub id: Id,
    /// The text of the command.
    pub title: String,
    /// The area it belongs to, shown beside the title; may be empty.
    pub group: String,
    /// Further words that find it.
    pub keywords: Vec<String>,
    /// The keys of its shortcut, such as `["Ctrl", "S"]`.
    pub shortcut: Vec<String>,
    /// Why it cannot run now; `None` for a command that runs.
    pub disabled: Option<String>,
}

impl Command {
    /// A command that runs, without group, keywords or shortcut.
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Command {
        Command {
            id: Id::new(id),
            title: title.into(),
            group: String::new(),
            keywords: Vec::new(),
            shortcut: Vec::new(),
            disabled: None,
        }
    }

    /// The area it belongs to.
    pub fn group(mut self, group: impl Into<String>) -> Command {
        self.group = group.into();
        self
    }

    /// Further words that find it.
    pub fn keywords<K: Into<String>>(mut self, words: impl IntoIterator<Item = K>) -> Command {
        self.keywords = words.into_iter().map(Into::into).collect();
        self
    }

    /// The keys of its shortcut. The palette shows them and does not handle them.
    pub fn shortcut<K: Into<String>>(mut self, keys: impl IntoIterator<Item = K>) -> Command {
        self.shortcut = keys.into_iter().map(Into::into).collect();
        self
    }

    /// Why it cannot run now.
    pub fn disabled(mut self, reason: impl Into<String>) -> Command {
        self.disabled = Some(reason.into());
        self
    }
}

/// The places of the commands that match `query`, best first.
///
/// A command matches when every word of the query is in its title, group or keywords, without
/// regard to case; a word without accents also matches accented text (`rune_kit::search`). The
/// order is, by class and within a class that of `commands`: the title starts with the query; a
/// word of the title starts with it; the title contains it; the title contains every word; any
/// other match. An empty query keeps the order of `commands`. A second command with the identity
/// of an earlier one is left out.
pub fn rank(commands: &[Command], query: &str) -> Vec<usize> {
    let mut seen = HashSet::new();
    let unique = commands
        .iter()
        .enumerate()
        .filter(|(_, command)| seen.insert(&command.id));
    let query = query.trim();
    if query.is_empty() {
        return unique.map(|(at, _)| at).collect();
    }
    let fold = Fold::default();
    let whole = FoldSearcher::new(fold, query);
    let words: Vec<_> = query
        .split_whitespace()
        .map(|word| FoldSearcher::new(fold, word))
        .collect();
    let mut scratch = FoldScratch::default();
    let mut found: Vec<(u8, usize)> = unique
        .filter_map(|(at, command)| {
            let texts = || {
                [&command.title, &command.group]
                    .into_iter()
                    .chain(&command.keywords)
            };
            words
                .iter()
                .all(|word| texts().any(|text| word.contains(text, &mut scratch)))
                .then(|| (class(command, &whole, &words, &mut scratch), at))
        })
        .collect();
    // The places are distinct, so the order does not depend on the sort.
    found.sort_unstable();
    found.into_iter().map(|(_, at)| at).collect()
}

fn class(
    command: &Command,
    whole: &FoldSearcher,
    words: &[FoldSearcher],
    scratch: &mut FoldScratch,
) -> u8 {
    let title = command.title.as_str();
    let found = whole.find(title, scratch);
    let starts_word = |at: usize| {
        !title[..at]
            .chars()
            .next_back()
            .is_some_and(char::is_alphanumeric)
    };
    if found.first().is_some_and(|m| m.start == 0) {
        0
    } else if found.iter().any(|m| starts_word(m.start)) {
        1
    } else if !found.is_empty() {
        2
    } else if words.iter().all(|word| word.contains(title, scratch)) {
        3
    } else {
        4
    }
}

/// The command that `key` chooses from `active` in a list of `count`; `None` for other keys.
fn step(active: usize, count: usize, key: &Key) -> Option<usize> {
    let last = count.saturating_sub(1);
    let active = active.min(last);
    match key {
        Key::Up => Some(active.saturating_sub(1)),
        Key::Down => Some((active + 1).min(last)),
        Key::Home => Some(0),
        Key::End => Some(last),
        _ => None,
    }
}

/// What the palette remembers between frames. The host keeps it.
#[derive(Debug)]
pub struct CommandPaletteState {
    key: String,
    open: bool,
    search: TextEdit,
    active: usize,
}

impl CommandPaletteState {
    /// A closed palette. `key` starts the keys of its elements.
    pub fn new(key: impl Into<String>) -> CommandPaletteState {
        CommandPaletteState {
            key: key.into(),
            open: false,
            search: TextEdit::new(""),
            active: 0,
        }
    }

    /// Opens with an empty search.
    pub fn open(&mut self) {
        self.open = true;
        self.set_query("");
    }

    /// Closes without an event.
    pub fn close(&mut self) {
        self.open = false;
    }

    /// Whether the palette shows.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// The searched text.
    pub fn query(&self) -> &str {
        &self.search.text
    }

    /// Searches for `query` and chooses the first match.
    pub fn set_query(&mut self, query: impl Into<String>) {
        self.search = TextEdit::new(query.into());
        self.active = 0;
    }

    /// The place of the chosen command among the matches.
    pub fn active(&self) -> usize {
        self.active
    }
}

/// What the user did.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CommandPaletteEvent {
    /// Run this command. The palette has closed.
    Run(Id),
    /// The user left without running one.
    Closed,
}

type Handler<S> = Rc<dyn Fn(&mut S, CommandPaletteEvent, &mut Tx)>;

/// The functions through which the handlers reach the host.
struct Link<S> {
    state: fn(&S) -> &CommandPaletteState,
    state_mut: fn(&mut S) -> &mut CommandPaletteState,
    commands: fn(&S) -> &[Command],
    emit: Option<Handler<S>>,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Link<S> {
        Link {
            emit: self.emit.clone(),
            ..*self
        }
    }
}

impl<S: 'static> Link<S> {
    fn leave(&self, s: &mut S, event: CommandPaletteEvent, tx: &mut Tx) {
        (self.state_mut)(s).close();
        if let Some(emit) = &self.emit {
            emit(s, event, tx);
        }
    }

    /// Runs the command at `at` of the commands, unless it is disabled.
    fn run(&self, s: &mut S, at: usize, tx: &mut Tx) {
        let command = (self.commands)(s).get(at);
        if let Some(command) = command.filter(|c| c.disabled.is_none()) {
            let event = CommandPaletteEvent::Run(command.id.clone());
            self.leave(s, event, tx);
        }
    }

    /// The keys of the search field. `true` keeps the key from the text.
    fn key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        let mods = event.mods;
        if mods.cmd || mods.ctrl || mods.alt || mods.shift {
            return false;
        }
        if event.key == Key::Escape {
            self.leave(s, CommandPaletteEvent::Closed, tx);
            return true;
        }
        let found = rank((self.commands)(s), (self.state)(s).query());
        let active = (self.state)(s).active;
        if event.key == Key::Enter {
            if let Some(&at) = found.get(active.min(found.len().saturating_sub(1))) {
                self.run(s, at, tx);
            }
            return true;
        }
        let Some(next) = step(active, found.len(), &event.key) else {
            return false;
        };
        (self.state_mut)(s).active = next;
        if let Some(command) = found.get(next).and_then(|&at| (self.commands)(s).get(at)) {
            let key = &(self.state)(s).key;
            tx.scroll_into_view_in(format!("{key}/list"), command_key(key, command));
        }
        true
    }

    /// Chooses the first match of a new search and says how many there are.
    fn searched(&self, s: &mut S, template: &str, tx: &mut Tx) {
        (self.state_mut)(s).active = 0;
        let count = rank((self.commands)(s), (self.state)(s).query()).len();
        let count = fill(template, &[("count", &count.to_string())]);
        tx.announce(count, LiveRegion::Polite);
        tx.scroll_to_instant(format!("{}/list", (self.state)(s).key), 0.0, 0.0);
    }
}

fn command_key(palette: &str, command: &Command) -> String {
    format!("{palette}/command/{}", command.id)
}

/// One command of the list, without its handler.
pub(in crate::view) fn command_row(kit: &Kit, command: &Command, active: bool) -> El {
    let disabled = command.disabled.is_some();
    let ink = if disabled {
        kit.c.text_muted
    } else {
        kit.c.text_base
    };
    let mut name = col().grow(1.0).shrink().min_w(0.0).child(
        text(command.title.clone())
            .readable(kit)
            .font(kit.ty.body)
            .color(ink),
    );
    if let Some(reason) = &command.disabled {
        name = name.child(
            text(reason.clone())
                .readable(kit)
                .font(caption(kit))
                .color(kit.c.text_muted),
        );
    }
    let group = text(command.group.clone())
        .readable(kit)
        .font(caption(kit))
        .color(kit.ext::<PatternTokens>().section_label);
    let layout = measures(kit);
    let mut line = row()
        .w_full()
        .items_center()
        .min_h(layout.target)
        .gap(layout.space.group)
        .px(layout.space.panel)
        .py(layout.space.hairline)
        .radius(layout.shape.control)
        .children([name, group]);
    if !command.shortcut.is_empty() {
        line = line.child(Keybind::new(&command.shortcut).build(kit));
    }
    if active {
        // The fill alone is too faint in a dark kit to show which command Enter runs.
        line = line
            .fill(kit.c.hover)
            .border(layout.shape.line, kit.c.icon_accent);
    }
    let detail: Vec<_> = command
        .disabled
        .iter()
        .cloned()
        .chain((!command.shortcut.is_empty()).then(|| command.shortcut.join("+")))
        .collect();
    line.role("option")
        .label(command.title.clone())
        .description(detail.join(", "))
        .focus_selected(active)
        .disabled(disabled)
}

/// The height of a row: room for a title and a reason, and never less than a target for touch.
fn row_height(kit: &Kit) -> f32 {
    let layout = measures(kit);
    let lines = kit.ty.body.line_height + caption(kit).line_height;
    (lines + 2.0 * layout.space.hairline).max(layout.target)
}

/// The search field above the list or what stands in its place.
pub(in crate::view) fn panel(kit: &Kit, field: El, list: El) -> El {
    let line = Divider::horizontal().build(kit);
    let space = measures(kit).space;
    col()
        .w_full()
        .padding(space.panel)
        .gap(space.related)
        .children([field, line, list])
}

/// The command palette as a modal overlay. Escape and a press outside close it, and the focus goes
/// back to where it was.
#[must_use = "build adds the elements to the layer"]
pub struct CommandPalette<S> {
    link: Link<S>,
}

impl<S: 'static> CommandPalette<S> {
    /// A palette of the host's commands with the state that the host keeps.
    pub fn new(
        state: fn(&S) -> &CommandPaletteState,
        state_mut: fn(&mut S) -> &mut CommandPaletteState,
        commands: fn(&S) -> &[Command],
    ) -> CommandPalette<S> {
        CommandPalette {
            link: Link {
                state,
                state_mut,
                commands,
                emit: None,
            },
        }
    }

    /// Reports what the user did, once for each action.
    pub fn on_event(
        mut self,
        f: impl Fn(&mut S, CommandPaletteEvent, &mut Tx) + 'static,
    ) -> CommandPalette<S> {
        self.link.emit = Some(Rc::new(f));
        self
    }

    /// Adds the palette to `layer` while it is open.
    pub fn build(self, s: &S, kit: &Kit, layer: &mut Vec<El>) {
        let state = (self.link.state)(s);
        if !state.open {
            return;
        }
        let messages = kit.ext::<Messages>();
        let commands = (self.link.commands)(s);
        let found = rank(commands, state.query());
        let active = state.active.min(found.len().saturating_sub(1));
        let chosen = found.get(active).and_then(|&at| commands.get(at));
        let field = self.field(kit, state, chosen);
        let list = if found.is_empty() {
            let key = format!("{}/empty", state.key);
            let preset = if commands.is_empty() {
                StatePanel::empty(key)
            } else {
                StatePanel::no_results(key)
            };
            preset.build(kit).h(LIST)
        } else {
            self.list(kit, &state.key, found, active)
        };
        let close = self.link.clone();
        // The cover behind the palette is a value of its own in the design layer.
        let mut cover = kit.clone();
        cover.c.scrim = kit.ext::<Design>().scrim.palette;
        Dialog::new(state.key.clone(), messages.command_palette.clone())
            .open(true)
            .header(false)
            .body_padded(false)
            .width(WIDTH)
            .fit()
            .on_close_tx(move |s: &mut S, tx: &mut Tx| {
                close.leave(s, CommandPaletteEvent::Closed, tx);
            })
            .child(panel(kit, field, list))
            .build(&cover, layer);
    }

    fn field(&self, kit: &Kit, state: &CommandPaletteState, chosen: Option<&Command>) -> El {
        let messages = kit.ext::<Messages>();
        let (keys, changes, state_mut) =
            (self.link.clone(), self.link.clone(), self.link.state_mut);
        let count = messages.command_count.clone();
        TextInput::new(&state.search)
            .plain()
            .width(None)
            .leading_icon(kit.glyph.search)
            .label(messages.command_search.clone())
            .placeholder(messages.command_search.clone())
            .autofocus()
            .active_descendant(chosen.map(|command| command_key(&state.key, command)))
            .on_edit(move |s: &mut S| &mut state_mut(s).search)
            .on_change(move |s: &mut S, tx: &mut Tx| changes.searched(s, &count, tx))
            .on_key_preview(move |s: &mut S, event, tx| keys.key(s, event, tx))
            .build(kit)
            .key(format!("{}/search", state.key))
    }

    /// The list, of which only the rows in view are built.
    fn list(&self, kit: &Kit, palette: &str, found: Vec<usize>, active: usize) -> El {
        let count = found.len();
        let found = Rc::new(found);
        let (keys, link, kit_of_rows) = (Rc::clone(&found), self.link.clone(), kit.clone());
        let commands = self.link.commands;
        let (of_keys, of_rows) = (palette.to_string(), palette.to_string());
        let rows = col()
            .role("listbox")
            .label(kit.ext::<Messages>().command_list.clone())
            .w_full()
            .growth(GrowthSpec::default())
            .virtual_rows(
                count,
                row_height(kit),
                move |s: &S, i| match keys.get(i).and_then(|&at| commands(s).get(at)) {
                    Some(command) => command_key(&of_keys, command).into(),
                    None => format!("{of_keys}/gone/{i}").into(),
                },
                move |s: &S, i| {
                    let Some((at, command)) = found
                        .get(i)
                        .and_then(|&at| Some((at, commands(s).get(at)?)))
                    else {
                        return col();
                    };
                    let mut line = command_row(&kit_of_rows, command, i == active)
                        .key(command_key(&of_rows, command))
                        .position_in_set(i + 1, count)
                        .focusable(false)
                        .preserve_focus_on_press(true);
                    if command.disabled.is_none() {
                        let link = link.clone();
                        line = line.on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                            link.run(s, at, tx);
                        }));
                    }
                    line
                },
            );
        col()
            .key(format!("{palette}/list"))
            .h(LIST)
            .self_stretch()
            .scroll(ScrollSpec {
                stick_bottom: false,
            })
            .child(rows)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn ids<'a>(commands: &'a [Command], query: &str) -> Vec<&'a str> {
        rank(commands, query)
            .into_iter()
            .map(|at| commands[at].id.as_str())
            .collect()
    }

    fn commands() -> Vec<Command> {
        vec![
            Command::new("keyword", "Preferences").keywords(["open settings"]),
            Command::new("inside", "Reopen tab"),
            Command::new("word", "File: open"),
            Command::new("start", "Open file").group("Datei"),
            Command::new("words", "Open the last file"),
            Command::new("cafe", "Café Łódź"),
        ]
    }

    #[test]
    fn cmd011_classes_then_the_order_of_the_host() {
        let all = commands();
        assert_eq!(
            ids(&all, "OPEN"),
            ["start", "words", "word", "inside", "keyword"]
        );
        assert_eq!(ids(&all, " open file "), ["start", "word", "words"]);
        assert_eq!(ids(&all, "").len(), 6);
        assert_eq!(ids(&all, "  ")[0], "keyword");
    }

    #[test]
    fn cmd010_case_accents_group_and_every_word() {
        let all = commands();
        assert_eq!(ids(&all, "cafe lodz"), ["cafe"]);
        assert_eq!(ids(&all, "CAFÉ"), ["cafe"]);
        assert!(ids(&all, "càfe").is_empty());
        assert_eq!(ids(&all, "datei"), ["start"]);
        assert!(ids(&all, "open zebra").is_empty());
    }

    #[test]
    fn cmd002_a_repeated_identity_is_listed_once() {
        let all = [Command::new("a", "One"), Command::new("a", "Other")];
        assert_eq!(rank(&all, ""), [0]);
        assert!(rank(&all, "other").is_empty());
    }

    #[test]
    fn cmd020_steps_stop_at_the_ends() {
        assert_eq!(step(0, 3, &Key::Up), Some(0));
        assert_eq!(step(2, 3, &Key::Down), Some(2));
        assert_eq!(step(9, 3, &Key::Up), Some(1));
        assert_eq!(step(0, 3, &Key::End), Some(2));
        assert_eq!(step(2, 3, &Key::Home), Some(0));
        assert_eq!(step(0, 0, &Key::Down), Some(0));
        assert_eq!(step(0, 3, &Key::Tab), None);
    }
}
