//! `JsonTreeView`: structured data as a tree to open, search and copy from (`json-tree`).

use crate::view::tokens::Readable;
use std::fmt;
use std::rc::Rc;

use rune::{
    El, GrowthSpec, Key, KeyEvent, LiveRegion, ScrollSpec, TextEdit, Tx, TxHandler, col, icon, row,
    text,
};
use rune_kit::{Kit, TextInput, glyphs};

use crate::model::base::Id;
use crate::model::base::effort::brief;
use crate::model::viewers::{JsonDocument, JsonKind, JsonRow, JsonTree};
use crate::view::messages::{ViewerMessages, fill};
use crate::view::patterns::{Act, Fold, FoldedLine, ToolItem};
use crate::view::tokens::{Measures, ViewerTokens, measures};

/// The rows that PageUp and PageDown move by.
const PAGE: usize = 10;
/// The most letters of a value that its row shows; copying gives all.
const LETTERS: usize = 400;
/// The levels that indent; deeper rows stand at the last of them.
const INDENTS: usize = 16;
/// The most of a row that a name takes, so that the value stays in view.
const NAME: f32 = 0.5;

/// The tree and the search of one view. The host keeps it. Its debug output holds no content.
#[derive(Clone)]
pub struct JsonTreeState {
    tree: JsonTree,
    search: TextEdit,
    focused: bool,
    /// The line of buttons.
    tools: Fold,
}

impl fmt::Debug for JsonTreeState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("JsonTreeState")
            .field("tree", &self.tree)
            .finish_non_exhaustive()
    }
}

impl JsonTreeState {
    /// The state for a document, with its first level open.
    pub fn new(document: JsonDocument) -> JsonTreeState {
        JsonTreeState {
            tree: JsonTree::new(document),
            search: TextEdit::default(),
            focused: false,
            tools: Fold::default(),
        }
    }

    /// What shows of the document.
    pub fn tree(&self) -> &JsonTree {
        &self.tree
    }

    /// The same to change, such as to open some levels.
    pub fn tree_mut(&mut self) -> &mut JsonTree {
        &mut self.tree
    }
}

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
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Link<S> {
        Link {
            key: Rc::clone(&self.key),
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
/// .build(&app, &Kit::neutral(false));
/// # Ok::<(), rune_kit_extended::model::viewers::JsonError>(())
/// ```
#[must_use = "build gives the element"]
pub struct JsonTreeView<S> {
    link: Link<S>,
    label: String,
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
            },
            label: label.into(),
        }
    }

    /// The element, which takes the size its parent gives it. An open menu of its buttons is part of
    /// it, which a page that scrolls may cut off; [`Self::build_in`] puts it above all.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let mut layer = Vec::new();
        let view = self.build_in(s, kit, &mut layer);
        view.children(layer)
    }

    /// Like [`Self::build`], with an open menu in `layer`, which the host draws last.
    pub fn build_in(self, s: &S, kit: &Kit, layer: &mut Vec<El>) -> El {
        let messages = kit.ext::<ViewerMessages>().into_owned();
        let layout = measures(kit);
        let (keys, focus) = (self.link.clone(), self.link.get_mut);
        let tree = &(self.link.get)(s).tree;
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
        col()
            .key(self.link.key.to_string())
            .grow(1.0)
            .min_w(0.0)
            .min_h(0.0)
            .self_stretch()
            .gap(layout.space.related)
            .child(tools(&self.link, s, (kit, layer), &messages))
            .child(list)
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
            let current = state.focused && at == state.tree.cursor();
            let link = of_rows.clone();
            let wide = rune::memo::layout_size(&format!("{}/tree", of_rows.key));
            let most = wide.map_or(SEARCH_WIDTH, |[w, _]| w * NAME);
            line(&kit, &messages, &state.tree, row, current, most)
                .h(height)
                .key(of_rows.row_key(row.value))
                .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                    let tree = &mut (link.get_mut)(s).tree;
                    tree.move_to(at);
                    if let Some(open) = row.open {
                        tree.set_open(at, !open);
                    }
                    tx.focus(format!("{}/tree", link.key), false);
                }))
        },
    )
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
    kit: &Kit,
    messages: &ViewerMessages,
    tree: &JsonTree,
    row_of: JsonRow,
    current: bool,
    most: f32,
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
        .child(
            text(name)
                .readable(kit)
                .font(kit.ty.mono)
                .color(named)
                .truncate()
                .max_w(most),
        )
        .child(
            text(value.clone())
                .readable(kit)
                .font(kit.ty.mono)
                .color(ink)
                .truncate()
                .min_w(0.0),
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
    let (edits, changes, enter) = (link.get_mut, link.clone(), pressed(Step::Next));
    let search = TextInput::new(&state.search)
        .width(None)
        .leading_icon(kit.glyph.search)
        .label(messages.data_search.clone())
        .placeholder(messages.data_search.clone())
        .on_edit(move |s: &mut S| &mut edits(s).search)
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

/// The width of the search field, in points.
const SEARCH_WIDTH: f32 = 240.0;

/// The story: each kind of value, with a match.
#[cfg(feature = "stories")]
pub(in crate::view) fn story_json(kit: &Kit) -> El {
    use crate::model::viewers::JsonLimits;
    let text = r#"{"order": 2048, "customer": "Hill Bakery", "paid": false,
        "lines": [{"item": "Flour", "amount": 12.50}, {"item": "Salt", "amount": 0.80}], "note": null}"#;
    let Ok(document) = JsonDocument::parse(text, &JsonLimits::default()) else {
        return col();
    };
    let mut tree = JsonTree::new(document);
    tree.open_levels(3);
    tree.search("flour");
    let messages = kit.ext::<ViewerMessages>();
    let height = measures(kit).size.row;
    let rows = (0..tree.len()).filter_map(|at| {
        let row = tree.row(at)?;
        let current = at == tree.cursor();
        Some(line(kit, &messages, &tree, row, current, STORY_WIDTH * NAME).h(height))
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
