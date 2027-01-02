//! `JsonTreeView`: structured data as a tree to open, search, copy from and change (`json-tree`).

mod act;
mod drag;
mod field;
mod menu;
mod state;

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{
    El, GrowthSpec, Key, KeyEvent, LiveRegion, PointerPress, ScrollSpec, Tx, TxHandler, col, icon,
    row, text,
};
use rune_kit::{ControlSize, IconButton, IconButtonVariant, Kit, TextInput, glyphs};

use crate::model::base::Id;
use crate::model::base::effort::brief;
use crate::model::viewers::{JsonDocument, JsonKind, JsonRow, JsonTree};
use crate::view::messages::{JsonEditMessages, ViewerMessages, fill};
use crate::view::patterns::signs::{REDO, UNDO};
use crate::view::patterns::{Act, FoldedLine, MORE, ToolItem};
use crate::view::tokens::{Measures, ViewerTokens, caption, measures};
use act::{Back, Deed, Hands, possible};
use state::Part;
pub use state::{JsonTreeEvent, JsonTreeState};

/// The rows that PageUp and PageDown move by.
const PAGE: usize = 10;
/// The most letters of a value that its row shows; copying gives all.
const LETTERS: usize = 400;
/// The levels that indent; deeper rows stand at the last of them.
const INDENTS: usize = 16;
/// The most of a row that a name takes, so that the value stays in view.
const NAME: f32 = 0.5;

/// What a button does.
#[derive(Clone, Copy)]
enum Step {
    Previous,
    Next,
    OpenAll,
    CloseAll,
    Copy,
    CopyPath,
}

struct Link<S> {
    key: Rc<str>,
    get: fn(&S) -> &JsonTreeState,
    get_mut: fn(&mut S) -> &mut JsonTreeState,
    /// How the data is changed; without it the view only shows it.
    hands: Option<Hands<S>>,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Link<S> {
        Link {
            key: Rc::clone(&self.key),
            hands: self.hands.clone(),
            ..*self
        }
    }
}

impl<S: 'static> Link<S> {
    fn row_key(&self, value: usize) -> String {
        format!("{}/value/{value}", self.key)
    }

    /// Brings the current row into view.
    fn show(&self, s: &S, tx: &mut Tx) {
        let tree = &(self.get)(s).tree;
        if let Some(row) = tree.row(tree.cursor()) {
            tx.scroll_into_view_in(format!("{}/tree", self.key), self.row_key(row.value));
        }
    }

    fn step(&self, s: &mut S, step: Step, copied: &str, tx: &mut Tx) {
        self.settle(s, tx);
        let tree = &mut (self.get_mut)(s).tree;
        let copy = |tree: &JsonTree, path: bool| {
            let row = tree.row(tree.cursor())?;
            let document = tree.document();
            Some(match (path, document.kind(row.value)) {
                (true, _) => document.path(row.value),
                (false, Some(JsonKind::Text)) => document.shown(row.value).into_owned(),
                (false, _) => document.raw(row.value).to_owned(),
            })
        };
        let text = match step {
            Step::Previous | Step::Next => {
                tree.step_match(matches!(step, Step::Previous));
                None
            }
            Step::OpenAll => {
                tree.open_levels(usize::MAX);
                None
            }
            Step::CloseAll => {
                tree.open_levels(1);
                None
            }
            Step::Copy => copy(tree, false),
            Step::CopyPath => copy(tree, true),
        };
        if let Some(text) = text {
            tx.copy(text);
            tx.announce(copied.to_owned(), LiveRegion::Polite);
        } else {
            self.show(s, tx);
        }
    }

    fn key(&self, s: &mut S, event: &KeyEvent, copied: &str, tx: &mut Tx) -> bool {
        // A field has its keys for itself. The tree has the focus beside one that is out of view.
        if (self.get)(s).open_field().is_some() {
            if tx.focused() != Some(&*self.tree_key()) {
                return false;
            }
            self.settle(s, tx);
        }
        let note = (self.get_mut)(s).note.take();
        let taken = self.edit_key(s, event, tx) || self.walk(s, event, copied, tx);
        if !taken {
            (self.get_mut)(s).note = note;
        }
        taken
    }

    /// A key that moves, opens, closes or copies.
    fn walk(&self, s: &mut S, event: &KeyEvent, copied: &str, tx: &mut Tx) -> bool {
        let mods = event.mods;
        let command = mods.cmd || mods.ctrl;
        if event.is_command('c') {
            let step = if mods.shift {
                Step::CopyPath
            } else {
                Step::Copy
            };
            self.step(s, step, copied, tx);
            return true;
        }
        if command || mods.alt || mods.shift {
            return false;
        }
        let tree = &mut (self.get_mut)(s).tree;
        let at = tree.cursor();
        let open = tree.row(at).and_then(|row| row.open);
        match &event.key {
            Key::Up => tree.move_to(at.saturating_sub(1)),
            Key::Down => tree.move_to(at + 1),
            Key::PageUp => tree.move_to(at.saturating_sub(PAGE)),
            Key::PageDown => tree.move_to(at + PAGE),
            Key::Home => tree.move_to(0),
            Key::End => tree.move_to(usize::MAX),
            Key::Right if open == Some(true) => tree.move_to(at + 1),
            Key::Right => {
                tree.set_open(at, true);
            }
            Key::Left if open == Some(true) => {
                tree.set_open(at, false);
            }
            Key::Left => {
                if let Some(holder) = tree.holder(at) {
                    tree.move_to(holder);
                }
            }
            Key::Enter => {
                tree.set_open(at, open == Some(false));
            }
            Key::Text(t) if t == " " => {
                tree.set_open(at, open == Some(false));
            }
            _ => return false,
        }
        self.show(s, tx);
        true
    }
}

/// Structured data as a tree. Arrow keys move, open and close; a search goes from match to match;
/// the current value and the path to it can be copied. Only the rows in view are built.
///
/// With [`on_edit`](Self::on_edit) the user also changes it: values, names and kinds in their rows, and
/// by the menu of a row, by keys or by dragging where an entry stands. Each change is an event with the
/// one part of the text that it replaces. The tree shows what the host does with it:
/// [`JsonTreeState::take`] does as the user wants.
///
/// ```
/// # use rune_kit_extended::model::viewers::{JsonDocument, JsonLimits};
/// # use rune_kit_extended::rune_kit::Kit;
/// # use rune_kit_extended::view::viewers::{JsonTreeState, JsonTreeView};
/// struct App {
///     answer: JsonTreeState,
/// }
/// let document = JsonDocument::parse(r#"{"name": "Ada"}"#, &JsonLimits::default())?;
/// let app = App { answer: JsonTreeState::new(document) };
/// let element = JsonTreeView::new(
///     "answer",
///     "Answer of the server",
///     |app: &App| &app.answer,
///     |app: &mut App| &mut app.answer,
/// )
/// .on_edit(|app: &mut App, event, _| {
///     app.answer.take(&event);
/// })
/// .build(&app, &Kit::neutral(false));
/// # Ok::<(), rune_kit_extended::model::viewers::JsonError>(())
/// ```
#[must_use = "build gives the element"]
pub struct JsonTreeView<S> {
    link: Link<S>,
    label: String,
    edit: Option<act::Send<S>>,
    locked: bool,
    steps: Option<[usize; 2]>,
}

impl<S: 'static> JsonTreeView<S> {
    /// The view of the host's state. `label` names the data to assistive technology.
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        state: fn(&S) -> &JsonTreeState,
        state_mut: fn(&mut S) -> &mut JsonTreeState,
    ) -> JsonTreeView<S> {
        JsonTreeView {
            link: Link {
                key: key.into().into(),
                get: state,
                get_mut: state_mut,
                hands: None,
            },
            label: label.into(),
            edit: None,
            locked: false,
            steps: None,
        }
    }

    /// Lets the user change the data and reports what they do. The state changes only by what the host
    /// does with the event, usually [`JsonTreeState::take`].
    pub fn on_edit(mut self, f: impl Fn(&mut S, JsonTreeEvent, &mut Tx) + 'static) -> Self {
        self.edit = Some(Rc::new(f));
        self
    }

    /// Whether the data cannot be changed now, because the text it comes from has a mistake.
    pub fn locked(mut self, locked: bool) -> Self {
        self.locked = locked;
        self
    }

    /// How many steps the host can undo and redo, if it keeps them itself.
    pub fn steps(mut self, steps: [usize; 2]) -> Self {
        self.steps = Some(steps);
        self
    }

    /// The element, which takes the size its parent gives it. An open menu of its buttons is part of
    /// it, which a page that scrolls may cut off; [`Self::build_in`] puts it above all.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let mut layer = Vec::new();
        let view = self.build_in(s, kit, &mut layer);
        view.children(layer)
    }

    /// Like [`Self::build`], with an open menu in `layer`, which the host draws last.
    pub fn build_in(mut self, s: &S, kit: &Kit, layer: &mut Vec<El>) -> El {
        self.link.hands = self.edit.take().map(|send| Hands {
            send,
            words: Rc::new(kit.ext::<JsonEditMessages>().into_owned()),
            locked: self.locked,
            steps: self.steps,
        });
        let messages = kit.ext::<ViewerMessages>().into_owned();
        let layout = measures(kit);
        let (keys, focus) = (self.link.clone(), self.link.get_mut);
        let state = (self.link.get)(s);
        if self.locked || self.link.hands.is_none() {
            state.shut_field();
        }
        let tree = &state.tree;
        let copied = messages.data_copied.clone();
        let rows = rows(&self.link, tree, kit, &messages);
        let current = tree.row(tree.cursor()).map(|row| row.value).unwrap_or(0);
        let list = col()
            .key(format!("{}/tree", self.link.key))
            .role("tree")
            .label(self.label)
            .focusable(true)
            .active_descendant(self.link.row_key(current))
            .grow(1.0)
            .min_h(0.0)
            .self_stretch()
            .radius(layout.shape.panel)
            .fill(kit.c.bg_base)
            .border(layout.shape.line, kit.c.border_base)
            .py(layout.space.control)
            .scroll(ScrollSpec::default())
            .on_key(move |s: &mut S, event, tx| keys.key(s, event, &copied, tx))
            .on_focus_change(move |s: &mut S, focused, _| focus(s).focused = focused)
            .child(rows);
        let list = menu::around(list, &self.link, s, (kit, layer), &messages);
        field::dialog(&self.link, s, kit, &messages, layer);
        let said = self.link.hands.as_ref().and_then(|hands| {
            let note = || state.note.map(|note| note.words(&hands.words));
            // That it is locked is no fault.
            let locked = (&hands.words.locked, kit.c.text_muted);
            let fault = || note().map(|note| (note, kit.c.danger.fg));
            hands.locked.then_some(locked).or_else(fault)
        });
        let said = said.map(|(said, ink)| {
            text(said.clone())
                .readable(kit)
                .key(format!("{}/status", self.link.key))
                .role("status")
                .font(caption(kit))
                .color(ink)
                .wrap()
                .self_stretch()
        });
        col()
            .key(self.link.key.to_string())
            .grow(1.0)
            .min_w(0.0)
            .min_h(0.0)
            .self_stretch()
            .gap(layout.space.related)
            .child(tools(&self.link, s, (kit, layer), &messages))
            .child(list)
            .children(said)
    }
}

fn rows<S: 'static>(link: &Link<S>, tree: &JsonTree, kit: &Kit, messages: &ViewerMessages) -> El {
    let height = measures(kit).size.row;
    let (keys, of_rows, kit, messages) =
        (link.clone(), link.clone(), kit.clone(), messages.clone());
    col().w_full().growth(GrowthSpec::default()).virtual_rows(
        tree.len(),
        height,
        move |s: &S, at| match (keys.get)(s).tree.row(at) {
            Some(row) => keys.row_key(row.value).into(),
            None => format!("{}/gone/{at}", keys.key).into(),
        },
        move |s: &S, at| {
            let state = (of_rows.get)(s);
            let Some(row) = state.tree.row(at) else {
                return col();
            };
            let chosen = at == state.tree.cursor();
            let field = state
                .open_field()
                .filter(|f| f.value == row.value && !f.long);
            let current = chosen && (state.focused || field.is_some());
            let link = of_rows.clone();
            let wide = rune::memo::layout_size(&format!("{}/tree", of_rows.key));
            let most = wide.map_or(SEARCH_WIDTH, |[w, _]| w * NAME);
            let parts = of_rows.parts(state, row, chosen, &kit, &messages);
            let line = line(
                (&kit, &of_rows.key),
                &messages,
                &state.tree,
                row,
                (current, most),
                parts,
            );
            let line = line
                .h(height)
                .key(of_rows.row_key(row.value))
                .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                    let same = link.settle(s, tx);
                    let state = (link.get_mut)(s);
                    state.note = None;
                    if same {
                        state.tree.reveal(row.value);
                        if let Some(open) = row.open {
                            state.tree.set_open(state.tree.cursor(), !open);
                        }
                    }
                    tx.focus(format!("{}/tree", link.key), false);
                }));
            of_rows.handles(line, state, (at, row), &kit, &messages)
        },
    )
}

/// What a row shows in the place of its name or its value, and at its end.
#[derive(Default)]
struct Parts {
    name: Option<El>,
    value: Option<El>,
    end: Option<El>,
}

impl<S: 'static> Link<S> {
    /// The open field and the button of a row.
    fn parts(
        &self,
        state: &JsonTreeState,
        row: JsonRow,
        chosen: bool,
        kit: &Kit,
        messages: &ViewerMessages,
    ) -> Parts {
        let mut parts = Parts::default();
        let Some(hands) = &self.hands else {
            return parts;
        };
        let (name, _) = words(messages, state.tree.document(), row);
        let field = state.open_field();
        if let Some(field) = field.filter(|f| f.value == row.value && !f.long) {
            let input = field::in_row(self, &hands.words, kit, field, &name);
            match field.part {
                Part::Name => parts.name = Some(input),
                Part::Value => parts.value = Some(input),
            }
        } else if chosen {
            let (link, half) = (self.clone(), measures(kit).size.row / 2.0);
            let label = fill(&hands.words.menu, &[("name", &name)]);
            let button = IconButton::new(&MORE)
                .variant(IconButtonVariant::Ghost)
                .control_size(ControlSize::Small)
                .help(label.clone())
                .on_press(move |s: &mut S, tx: &mut Tx| {
                    // Below the pointer, so that a second press hits no entry.
                    if let Some(at) = tx.press_point().map(|point| point.window()) {
                        let at = PointerPress {
                            y: at.y + half,
                            ..at
                        };
                        link.open_menu(s, row.value, at, tx);
                    }
                })
                .build(kit)
                .focusable(false)
                // It would show the focus of the tree, which the row shows already.
                .no_focus_ring()
                .preserve_focus_on_press(true)
                .key(format!("{}/more", self.key))
                .label(label);
            parts.end = Some(button);
        }
        parts
    }

    /// Lets the user change a row with the pointer.
    fn handles(
        &self,
        line: El,
        state: &JsonTreeState,
        (at, row): (usize, JsonRow),
        kit: &Kit,
        messages: &ViewerMessages,
    ) -> El {
        let Some(hands) = &self.hands else {
            return line;
        };
        let (menu, twice, value) = (self.clone(), self.clone(), row.value);
        let mut line = line
            .on_secondary_press(move |s: &mut S, at: PointerPress, tx: &mut Tx| {
                menu.open_menu(s, value, at, tx);
            })
            .on_double_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                twice.press_twice(s, value, tx);
            }));
        if hands.locked {
            return line;
        }
        let (name, _) = words(messages, state.tree.document(), row);
        line = drag::drags(line, self, kit, (at, value), &name);
        if let Some(aim) = state.aim.filter(|(row, _)| *row == value) {
            let layout = measures(kit);
            let inside = usize::from(row.open == Some(true));
            let levels = (row.depth + inside).min(INDENTS) as f32;
            let inset = layout.space.related + levels * layout.space.group;
            line = line.child(drag::mark(&self.key, kit, aim, inset));
        }
        line
    }
}

/// A text in one line that is quick to lay out, with signs for the ends of lines.
fn short(words: &str) -> String {
    let mut out: String = words
        .chars()
        .take(LETTERS)
        .map(|c| match c {
            '\n' => '↵',
            c if c.is_control() => ' ',
            c => c,
        })
        .collect();
    if words.chars().nth(LETTERS).is_some() {
        out.push('…');
    }
    brief(out)
}

/// The name of a row and what it holds, in words.
fn words(messages: &ViewerMessages, document: &JsonDocument, row: JsonRow) -> (String, String) {
    let name = match (document.name(row.value), row.place) {
        (Some(name), _) => short(&name),
        (None, Some(place)) => place.to_string(),
        (None, None) => messages.data_whole.clone(),
    };
    let count = document.count(row.value).to_string();
    let value = match document.kind(row.value) {
        Some(JsonKind::Object) => fill(&messages.data_object, &[("count", &count)]),
        Some(JsonKind::List) => fill(&messages.data_list, &[("count", &count)]),
        Some(JsonKind::Text) => format!("\"{}\"", short(&document.shown(row.value))),
        _ => short(document.raw(row.value)),
    };
    (name, value)
}

fn line(
    (kit, key): (&Kit, &str),
    messages: &ViewerMessages,
    tree: &JsonTree,
    row_of: JsonRow,
    (current, most): (bool, f32),
    parts: Parts,
) -> El {
    let layout = measures(kit);
    let tokens = kit.ext::<ViewerTokens>();
    let document = tree.document();
    let (name, value) = words(messages, document, row_of);
    let ink = match document.kind(row_of.value) {
        Some(JsonKind::Text) => tokens.data_text,
        Some(JsonKind::Number) => tokens.data_number,
        Some(JsonKind::Bool | JsonKind::Null) => tokens.data_word,
        _ => kit.c.text_muted,
    };
    let said = match row_of.place {
        Some(place) => fill(&messages.data_item, &[("place", &place.to_string())]),
        None => name.clone(),
    };
    let named = if row_of.place.is_some() {
        kit.c.text_muted
    } else {
        tokens.data_name
    };
    let mut line = row()
        .w_full()
        .items_center()
        .gap(layout.space.related)
        .px(layout.space.related)
        .focusable(false)
        .preserve_focus_on_press(true)
        .child(indent(&layout, row_of.depth))
        .child(fold(kit, &layout, row_of.open))
        .child(parts.name.unwrap_or_else(|| {
            text(name)
                .readable(kit)
                .key(format!("{key}/name/{}", row_of.value))
                .font(kit.ty.mono)
                .color(named)
                .truncate()
                .max_w(most)
        }))
        .child(parts.value.unwrap_or_else(|| {
            text(value.clone())
                .readable(kit)
                .key(format!("{key}/text/{}", row_of.value))
                .font(kit.ty.mono)
                .color(ink)
                .truncate()
                .min_w(0.0)
        }))
        .children(
            parts
                .end
                .map(|end| row().grow(1.0).justify_end().child(end)),
        );
    if tree.is_match(row_of.value) {
        line = line.fill(tokens.search_match);
    }
    if current {
        line = line
            .radius(layout.shape.control)
            .border(layout.shape.line_strong, kit.c.border_focus);
    }
    line = line
        .role("treeitem")
        .label(format!("{said}: {value}"))
        .level(row_of.depth as u32 + 1);
    match row_of.open {
        Some(open) => line.expanded(open),
        None => line,
    }
}

fn indent(layout: &Measures, depth: usize) -> El {
    row().w(depth.min(INDENTS) as f32 * layout.space.group)
}

/// The sign that says whether a row is open, or its room.
fn fold(kit: &Kit, layout: &Measures, open: Option<bool>) -> El {
    let size = layout.icon.regular;
    let sign = match open {
        Some(true) => kit.glyph.chevron_down,
        Some(false) => &glyphs::CHEVRON_RIGHT,
        None => return row().w(size),
    };
    icon(sign, size).color(kit.c.icon_muted)
}

/// The search and the buttons, in one line.
fn tools<S: 'static>(
    link: &Link<S>,
    s: &S,
    (kit, layer): (&Kit, &mut Vec<El>),
    messages: &ViewerMessages,
) -> El {
    let state = (link.get)(s);
    let layout = measures(kit);
    let pressed = |step: Step| {
        let (link, copied) = (link.clone(), messages.data_copied.clone());
        move |s: &mut S, tx: &mut Tx| link.step(s, step, &copied, tx)
    };
    let (edits, changes, before) = (link.get_mut, link.clone(), link.clone());
    let enter = pressed(Step::Next);
    let search = TextInput::new(&state.search)
        .width(None)
        .leading_icon(kit.glyph.search)
        .label(messages.data_search.clone())
        .placeholder(messages.data_search.clone())
        .on_edit(move |s: &mut S| &mut edits(s).search)
        .on_focus_change(move |s: &mut S, focused, tx: &mut Tx| {
            if focused {
                before.settle(s, tx);
            }
        })
        .on_change(move |s: &mut S, tx: &mut Tx| {
            let state = edits(s);
            let query = state.search.text.clone();
            state.tree.search(&query);
            changes.show(s, tx);
        })
        .on_submit(move |s: &mut S, tx: &mut Tx| enter(s, tx))
        .build(kit)
        .key(format!("{}/search", link.key));
    let found = match state.tree.at_match() {
        Some(at) => fill(
            &messages.data_found,
            &[
                ("at", &at.to_string()),
                ("count", &state.tree.found().to_string()),
            ],
        ),
        None if state.tree.query().is_empty() => String::new(),
        None => messages.data_none.clone(),
    };
    let searches = !found.is_empty();
    let act = |step| -> Act<S> { Rc::new(pressed(step)) };
    let word = |part: &str, name: &str| ToolItem::action(Id::new(part), name);
    let sign = |part: &str, name: &str, glyph| {
        let off = state.tree.found() == 0;
        word(part, name).icon_only(glyph).disabled(off)
    };
    let get_mut = link.get_mut;
    let mut line = FoldedLine::actions(&link.key, kit, move |s: &mut S| &mut get_mut(s).tools);
    // While the user searches, the way through the matches stays longest.
    line = line.tool(
        sign("previous", &messages.data_previous, &glyphs::CHEVRON_UP).finds(searches, 2),
        act(Step::Previous),
    );
    line = line.tool(
        sign("next", &messages.data_next, &glyphs::CHEVRON_DOWN).finds(searches, 3),
        act(Step::Next),
    );
    if searches {
        line = line.tool(
            ToolItem::note(Id::new("found"), found).keep(4),
            Rc::new(|_, _| {}),
        );
    }
    let line = line
        .tool(
            word("open", &messages.data_open_all).keep(1),
            act(Step::OpenAll),
        )
        .tool(word("close", &messages.data_close_all), act(Step::CloseAll))
        .tool(word("copy", &messages.data_copy), act(Step::Copy))
        .tool(
            word("copy-path", &messages.data_copy_path),
            act(Step::CopyPath),
        );
    let line = edit_tools(line, link, s);
    row()
        .w_full()
        .items_center()
        .gap(layout.space.related)
        .child(
            col()
                .w(0.0)
                // The way through the matches needs its half of a phone.
                .grow(if searches { 1.0 } else { 2.0 })
                .max_w(SEARCH_WIDTH)
                .child(search),
        )
        .child(line.beside(&state.tools, kit, layer))
}

/// Adds the buttons that change the data.
fn edit_tools<S: 'static>(mut line: FoldedLine<S>, link: &Link<S>, s: &S) -> FoldedLine<S> {
    let Some(hands) = &link.hands else {
        return line;
    };
    let own = &hands.words;
    let tree = &(link.get)(s).tree;
    let now = tree.current();
    let deeds = [
        ("add", &own.add, &glyphs::PLUS, Deed::Add),
        ("remove", &own.remove, &glyphs::MINUS, Deed::Remove),
    ];
    for (part, name, glyph, deed) in deeds {
        let link = link.clone();
        let off = hands.locked || !possible(tree.document(), now, deed);
        let item = ToolItem::action(Id::new(part), name).icon_only(glyph);
        line.add(
            item.keep(2).disabled(off),
            Rc::new(move |s: &mut S, tx: &mut Tx| {
                let now = (link.get)(s).tree.current();
                link.act(s, now, deed, Some(part), tx);
            }),
        );
    }
    let [undo, redo] = link.steps(s);
    let steps = [
        ("undo", &own.undo, &UNDO, Back::Undo, undo),
        ("redo", &own.redo, &REDO, Back::Redo, redo),
    ];
    for (part, name, glyph, back, left) in steps {
        let link = link.clone();
        let item = ToolItem::action(Id::new(part), name).icon_only(glyph);
        line.add(
            item.keep(2).disabled(hands.locked || left == 0),
            Rc::new(move |s: &mut S, tx: &mut Tx| link.go_back(s, back, Some(part), tx)),
        );
    }
    line
}

/// The width of the search field, in points.
const SEARCH_WIDTH: f32 = 240.0;

/// The story: each kind of value, with a match.
#[cfg(feature = "stories")]
pub(in crate::view) fn story_json(kit: &Kit) -> El {
    story(kit, |tree| tree.search("flour"), |_, _| {})
}

/// The story: a value in its field, which holds no number.
#[cfg(feature = "stories")]
pub(in crate::view) fn story_json_edit(kit: &Kit) -> El {
    story(
        kit,
        |tree| tree.move_to(1),
        |state, link| {
            link.hands = Some(Hands {
                send: Rc::new(|_, _, _| {}),
                words: Rc::new(kit.ext::<JsonEditMessages>().into_owned()),
                locked: false,
                steps: None,
            });
            state.field = Some(state::Field::story(state.tree.current()));
        },
    )
}

#[cfg(feature = "stories")]
fn story(
    kit: &Kit,
    prepare: impl FnOnce(&mut JsonTree),
    open: impl FnOnce(&mut JsonTreeState, &mut Link<JsonTreeState>),
) -> El {
    use crate::model::viewers::JsonLimits;
    let text = r#"{"order": 2048, "customer": "Hill Bakery", "paid": false,
        "lines": [{"item": "Flour", "amount": 12.50}, {"item": "Salt", "amount": 0.80}], "note": null}"#;
    let Ok(document) = JsonDocument::parse(text, &JsonLimits::default()) else {
        return col();
    };
    let mut state = JsonTreeState::new(document);
    state.tree.open_levels(3);
    prepare(&mut state.tree);
    let mut link = Link {
        key: "order".into(),
        get: |state| state,
        get_mut: |state| state,
        hands: None,
    };
    open(&mut state, &mut link);
    let messages = kit.ext::<ViewerMessages>();
    let (height, tree) = (measures(kit).size.row, &state.tree);
    let rows = (0..tree.len()).filter_map(|at| {
        let row = tree.row(at)?;
        let current = at == tree.cursor();
        let most = STORY_WIDTH * NAME;
        let parts = link.parts(&state, row, current, kit, &messages);
        let line = line((kit, "order"), &messages, tree, row, (current, most), parts);
        Some(line.h(height))
    });
    col()
        .role("tree")
        .label("Order")
        .w(STORY_WIDTH)
        .children(rows)
        .inert()
}

#[cfg(feature = "stories")]
const STORY_WIDTH: f32 = 480.0;
