//! `TreePicker`: a search and a large hierarchy to choose from (`advanced-inputs`).

use crate::view::tokens::Readable;
use std::fmt;
use std::rc::Rc;

use rune::{
    El, GrowthSpec, Key, KeyEvent, ScrollSpec, TextEdit, Tx, TxHandler, col, icon, row, text,
};
use rune_kit::{Kit, TextInput};

use super::field_frame::{Frame, frame_setters};
use crate::model::base::Id;
use crate::model::form::{Cursor, TreeEvent, TreeNode, TreeRow, TreeState};
use crate::view::messages::{Messages, fill};
use crate::view::tokens::{Measures, measures};

/// The rows that the tree shows at once; a count, not a size.
const ROWS_SHOWN: f32 = 8.0;
/// The rows that PageUp and PageDown move by.
const PAGE: isize = 8;

/// The search text of one tree. The host keeps it next to its [`TreeState`]. Its debug output does
/// not contain the text.
#[derive(Clone, Default)]
pub struct TreeEdits {
    search: TextEdit,
    /// Whether the tree has the focus.
    focused: bool,
}

impl fmt::Debug for TreeEdits {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TreeEdits").finish_non_exhaustive()
    }
}

type Handler<S> = Rc<dyn Fn(&mut S, TreeEvent, &mut Tx)>;

/// The functions through which the handlers reach the host.
struct Link<S> {
    key: Rc<str>,
    state: fn(&S) -> &TreeState,
    edits: fn(&S) -> &TreeEdits,
    edits_mut: fn(&mut S) -> &mut TreeEdits,
    emit: Option<Handler<S>>,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Link<S> {
        Link {
            key: Rc::clone(&self.key),
            emit: self.emit.clone(),
            ..*self
        }
    }
}

fn row_key(key: &str, state: &TreeState, at: usize) -> String {
    match state.row(at) {
        Some(TreeRow::Node { node, .. }) => format!("{key}/node/{}", node.id.key_part()),
        Some(TreeRow::Loading { parent, .. } | TreeRow::Failed { parent, .. }) => {
            let parent = parent.map(Id::key_part).unwrap_or_default();
            format!("{key}/status/{parent}")
        }
        None => format!("{key}/gone/{at}"),
    }
}

/// What the current row can do.
enum Current {
    Node {
        id: Id,
        depth: usize,
        branch: bool,
        open: bool,
        disabled: bool,
    },
    Failed(Option<Id>),
    Other,
}

fn current(state: &TreeState) -> Current {
    match state.row(state.cursor()) {
        Some(TreeRow::Node { node, depth, open }) => Current::Node {
            id: node.id.clone(),
            depth,
            branch: node.has_children,
            open,
            disabled: node.disabled,
        },
        Some(TreeRow::Failed { parent, .. }) => Current::Failed(parent.cloned()),
        _ => Current::Other,
    }
}

impl<S: 'static> Link<S> {
    fn report(&self, s: &mut S, event: TreeEvent, tx: &mut Tx) {
        if let Some(emit) = &self.emit {
            emit(s, event, tx);
        }
    }

    /// Chooses the node, unless that changes nothing.
    fn choose(&self, s: &mut S, id: Id, tx: &mut Tx) {
        let state = (self.state)(s);
        if state.is_multiple() || !state.is_selected(&id) {
            self.report(s, TreeEvent::Chose(id), tx);
        }
    }

    fn cursor(&self, s: &mut S, to: Cursor, tx: &mut Tx) {
        let state = (self.state)(s);
        let (at, last) = (state.cursor(), state.len().saturating_sub(1));
        let next = match to {
            Cursor::By(by) => at.saturating_add_signed(by).min(last),
            Cursor::First => 0,
            Cursor::Last => last,
        };
        if next == at {
            return;
        }
        self.report(s, TreeEvent::Cursor(to), tx);
        let state = (self.state)(s);
        let row = row_key(&self.key, state, state.cursor());
        tx.scroll_into_view_in(format!("{}/tree", self.key), row);
    }

    /// Right unfolds or goes to the first child; Left folds or goes to the parent.
    fn across(&self, s: &mut S, right: bool, tx: &mut Tx) {
        let state = (self.state)(s);
        let searching = state.is_searching();
        let Current::Node {
            id,
            depth,
            branch,
            open,
            ..
        } = current(state)
        else {
            return;
        };
        if searching {
        } else if right && branch && !open {
            self.report(s, TreeEvent::Expanded(id), tx);
        } else if right && branch {
            self.cursor(s, Cursor::By(1), tx);
        } else if !right && branch && open {
            self.report(s, TreeEvent::Collapsed(id), tx);
        } else if !right && depth > 0 {
            let above = (0..state.cursor()).rev().find(
                |&at| matches!(state.row(at), Some(TreeRow::Node { depth: d, .. }) if d < depth),
            );
            if let Some(above) = above {
                let by = -(state.cursor().saturating_sub(above) as isize);
                self.cursor(s, Cursor::By(by), tx);
            }
        }
    }

    /// The keys of the tree. `true` if the key was one of them.
    fn key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        let mods = event.mods;
        if mods.cmd || mods.ctrl || mods.alt || mods.shift {
            return false;
        }
        match &event.key {
            Key::Up => self.cursor(s, Cursor::By(-1), tx),
            Key::Down => self.cursor(s, Cursor::By(1), tx),
            Key::PageUp => self.cursor(s, Cursor::By(-PAGE), tx),
            Key::PageDown => self.cursor(s, Cursor::By(PAGE), tx),
            Key::Home => self.cursor(s, Cursor::First, tx),
            Key::End => self.cursor(s, Cursor::Last, tx),
            Key::Right => self.across(s, true, tx),
            Key::Left => self.across(s, false, tx),
            key => {
                let enter = *key == Key::Enter;
                if !enter && !matches!(key, Key::Text(t) if t == " ") {
                    return false;
                }
                match current((self.state)(s)) {
                    Current::Node {
                        id,
                        disabled: false,
                        ..
                    } => self.choose(s, id, tx),
                    Current::Failed(parent) => self.report(s, TreeEvent::Retried(parent), tx),
                    _ => {}
                }
            }
        }
        true
    }
}

/// A search field over a tree. Arrow keys move and unfold, Space or Enter chooses.
///
/// ```
/// # use rune_kit_extended::model::form::{TreeNode, TreeState};
/// # use rune_kit_extended::view::patterns::{TreeEdits, TreePicker};
/// # use rune_kit_extended::rune_kit::Kit;
/// struct App {
///     folders: TreeState,
///     edits: TreeEdits,
/// }
/// let mut folders = TreeState::new(false);
/// folders.set_roots(vec![TreeNode::branch("src", "src")])?;
/// let app = App { folders, edits: TreeEdits::default() };
/// let element = TreePicker::new(
///     "folder",
///     "Folder",
///     |app: &App| &app.folders,
///     |app: &App| &app.edits,
///     |app: &mut App| &mut app.edits,
/// )
/// .on_event(|app, event, _| {
///     // Load what the outputs ask for.
///     let _outputs = app.folders.apply(&event);
/// })
/// .build(&app, &Kit::neutral(false));
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[must_use = "build gives the element"]
pub struct TreePicker<S> {
    frame: Frame,
    state: fn(&S) -> &TreeState,
    edits: fn(&S) -> &TreeEdits,
    edits_mut: fn(&mut S) -> &mut TreeEdits,
    emit: Option<Handler<S>>,
}

impl<S: 'static> TreePicker<S> {
    /// The tree of the host's state.
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        state: fn(&S) -> &TreeState,
        edits: fn(&S) -> &TreeEdits,
        edits_mut: fn(&mut S) -> &mut TreeEdits,
    ) -> TreePicker<S> {
        TreePicker {
            frame: Frame::new(key, label),
            state,
            edits,
            edits_mut,
            emit: None,
        }
    }

    frame_setters!();

    /// Reports what the user does. The host applies it with [`TreeState::apply`] and loads what
    /// that asks for. Without it the tree is disabled.
    pub fn on_event(mut self, f: impl Fn(&mut S, TreeEvent, &mut Tx) + 'static) -> Self {
        self.emit = Some(Rc::new(f));
        self
    }

    /// The element.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let messages = Rc::new(kit.ext::<Messages>().into_owned());
        let link = Link {
            key: self.frame.key.as_str().into(),
            state: self.state,
            edits: self.edits,
            edits_mut: self.edits_mut,
            emit: self.emit.filter(|_| !self.frame.disabled),
        };
        let state = (link.state)(s);
        let label = self.frame.shown_label(&messages);
        let input = TextInput::new(&(self.edits)(s).search)
            .width(None)
            .leading_icon(kit.glyph.search)
            .label(messages.tree_search.clone())
            .placeholder(messages.tree_search.clone());
        let input = search_wired(input, &link);
        let mut control = col()
            .w_full()
            .gap(measures(kit).space.control)
            .items_start()
            .child(input.build(kit).key(format!("{}/search", link.key)))
            .child(tree(s, kit, &messages, &link, label));
        if state.is_multiple() {
            let count = state.selected().len().to_string();
            let said = fill(&messages.tree_selected, &[("count", &count)]);
            control = control.child(
                text(said)
                    .readable(kit)
                    .key(format!("{}/count", link.key))
                    .font(kit.ty.small)
                    .color(kit.c.text_muted),
            );
        }
        self.frame.wrap(kit, &messages, None, control)
    }
}

fn search_wired<S: 'static>(input: TextInput, link: &Link<S>) -> TextInput {
    if link.emit.is_none() {
        return input.disabled(true);
    }
    let (edits, changes) = (link.edits_mut, link.clone());
    input
        .on_edit(move |s: &mut S| &mut edits(s).search)
        .on_change(move |s: &mut S, tx: &mut Tx| {
            let query = edits(s).search.text.clone();
            changes.report(s, TreeEvent::Searched(query), tx);
            tx.scroll_to_instant(format!("{}/tree", changes.key), 0.0, 0.0);
        })
}

fn row_height<S>(s: &S, kit: &Kit, link: &Link<S>) -> f32 {
    let layout = measures(kit);
    let one = layout.size.row;
    if (link.state)(s).is_searching() {
        // A second line for the path.
        one.max(kit.ty.body.line_height + kit.ty.small.line_height + 2.0 * layout.space.hairline)
    } else {
        one
    }
}

/// The tree, of which only the rows in view are built.
fn tree<S: 'static>(
    s: &S,
    kit: &Kit,
    messages: &Rc<Messages>,
    link: &Link<S>,
    label: String,
) -> El {
    let layout = measures(kit);
    let state = (link.state)(s);
    let height = row_height(s, kit, link);
    let count = state.len();
    let (keys, rows) = (link.clone(), link.clone());
    let (kit_of_rows, said) = (kit.clone(), Rc::clone(messages));
    // Rows in view are built from the state of the window's host, which a story does not have. What
    // fits without scrolling and takes no input needs no such rows.
    let whole = link.emit.is_none() && count as f32 <= ROWS_SHOWN;
    let lines = col().w_full();
    let lines = if whole {
        lines.children((0..count).map(|at| line(s, kit, messages, link, at).h(height)))
    } else {
        lines.growth(GrowthSpec::default()).virtual_rows(
            count,
            height,
            move |s: &S, at| row_key(&keys.key, (keys.state)(s), at).into(),
            move |s: &S, at| line(s, &kit_of_rows, &said, &rows, at).h(height),
        )
    };
    let cursor = (count > 0).then(|| row_key(&link.key, state, state.cursor()));
    let shown = ROWS_SHOWN * layout.size.row;
    let mut tree = col()
        .key(format!("{}/tree", link.key))
        .role("tree")
        .label(label)
        .multiselectable(state.is_multiple())
        .h(shown)
        .self_stretch()
        .radius(layout.shape.panel)
        .fill(kit.c.bg_base)
        .border(layout.shape.line, kit.c.border_base)
        .scroll(ScrollSpec {
            stick_bottom: false,
        });
    if count == 0 {
        let none = if state.is_searching() {
            &messages.no_results
        } else {
            &messages.empty
        };
        let none = text(none.clone())
            .readable(kit)
            .font(kit.ty.body)
            .color(kit.c.text_muted);
        tree = tree.child(none.key(format!("{}/none", link.key)));
    } else {
        tree = tree.child(lines);
    }
    if link.emit.is_none() {
        return tree.disabled(true);
    }
    let keys = link.clone();
    let edits_mut = link.edits_mut;
    tree.focusable(true)
        .active_descendant(cursor.unwrap_or_default())
        .on_key(move |s: &mut S, event, tx| keys.key(s, event, tx))
        .on_focus_change(move |s: &mut S, focused, _| (edits_mut)(s).focused = focused)
}

/// A row without its content: indented to its level, with the edge of the current row.
fn frame_line(kit: &Kit, layout: &Measures, depth: usize, current: bool) -> El {
    let mut line = row()
        .w_full()
        .items_center()
        .gap(layout.space.related)
        .px(layout.space.related)
        .radius(layout.shape.control)
        .focusable(false)
        .preserve_focus_on_press(true);
    // Indentation stops where the rows would have no room for their text.
    for _ in 0..depth.min(12) {
        line = line.child(row().w(layout.space.section).h(layout.space.hairline));
    }
    if current {
        line = line.border(layout.shape.line, kit.c.icon_accent);
    }
    line
}

/// The room of what stands before a label: the fold sign, and in a multiple choice the mark. A
/// status then stands where the labels of its level do.
fn lead(layout: &Measures, multiple: bool) -> Vec<El> {
    let mut lead = vec![row().w(layout.size.row)];
    lead.extend(multiple.then(|| row().w(layout.icon.regular)));
    lead
}

fn line<S: 'static>(s: &S, kit: &Kit, messages: &Messages, link: &Link<S>, at: usize) -> El {
    let layout = measures(kit);
    let state = (link.state)(s);
    // Only a tree with the focus shows where its keys act.
    let current = at == state.cursor() && (link.edits)(s).focused;
    let key = row_key(&link.key, state, at);
    match state.row(at) {
        Some(TreeRow::Node { node, depth, open }) => {
            let depth = if state.is_searching() { 0 } else { depth };
            let line = frame_line(kit, &layout, depth, current);
            node_line(kit, &layout, link, state, line, node, open)
                .key(key)
                .level(depth as u32 + 1)
        }
        Some(TreeRow::Loading { depth, .. }) => {
            let said = text(messages.tree_loading.clone())
                .readable(kit)
                .font(kit.ty.small)
                .color(kit.c.text_muted);
            frame_line(kit, &layout, depth, current)
                .key(key)
                .role("status")
                .children(lead(&layout, state.is_multiple()))
                .child(said)
        }
        Some(TreeRow::Failed {
            depth,
            reason,
            parent,
        }) => {
            let said = fill(&messages.tree_failed, &[("reason", reason)]);
            let mut line = frame_line(kit, &layout, depth, current)
                .key(key)
                .role("treeitem")
                .label(format!("{said}. {}", messages.retry))
                .children(lead(&layout, state.is_multiple()))
                .child(
                    text(said)
                        .readable(kit)
                        .font(kit.ty.small)
                        .color(kit.c.danger.fg),
                )
                .child(
                    text(messages.retry.clone())
                        .readable(kit)
                        .font(kit.ty.small_medium)
                        .color(kit.c.text_base),
                );
            if link.emit.is_some() {
                let (link, parent) = (link.clone(), parent.cloned());
                line = line.on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                    link.report(s, TreeEvent::Retried(parent.clone()), tx);
                }));
            }
            line
        }
        None => col(),
    }
}

/// The sign that folds a branch, the label and in a search the path. The mark of a chosen node
/// stands before the label in a multiple choice, and at the end of the row in a single one, so
/// that no empty place parts the sign from the label.
fn node_line<S: 'static>(
    kit: &Kit,
    layout: &Measures,
    link: &Link<S>,
    state: &TreeState,
    mut line: El,
    node: &TreeNode,
    open: bool,
) -> El {
    let searching = state.is_searching();
    let chosen = state.is_selected(&node.id);
    if !searching {
        line = line.child(toggle(kit, layout, link, node, open));
    }
    let mut mark = row().w(layout.icon.regular).h(layout.icon.regular);
    if chosen {
        mark = mark.child(icon(kit.glyph.check, layout.icon.regular).color(kit.c.icon_accent));
    }
    let ink = if node.disabled {
        kit.c.text_muted
    } else {
        kit.c.text_base
    };
    let mut name = col().grow(1.0).shrink().min_w(0.0).child(
        text(node.label.clone())
            .readable(kit)
            .font(kit.ty.body)
            .color(ink),
    );
    let path = searching.then(|| state.path(&node.id).join(" / "));
    if let Some(path) = path.as_ref().filter(|p| !p.is_empty()) {
        name = name.child(
            text(path.clone())
                .readable(kit)
                .font(kit.ty.small)
                .color(kit.c.text_muted),
        );
    }
    let line = if state.is_multiple() {
        line.child(mark).child(name)
    } else {
        line.child(name).child(mark)
    };
    let mut line = line
        .role("treeitem")
        .label(node.label.clone())
        .description(path.unwrap_or_default())
        .checked(chosen)
        .disabled(node.disabled && !node.has_children);
    if node.has_children && !searching {
        line = line.expanded(open);
    }
    if chosen {
        line = line.fill(kit.c.hover);
    }
    if link.emit.is_some() && !node.disabled {
        let (link, id) = (link.clone(), node.id.clone());
        line = line.on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            tx.focus(format!("{}/tree", link.key), false);
            link.choose(s, id.clone(), tx);
        }));
    }
    line
}

/// The sign of a branch, pressed to fold or unfold it; empty space for a leaf.
fn toggle<S: 'static>(
    kit: &Kit,
    layout: &Measures,
    link: &Link<S>,
    node: &TreeNode,
    open: bool,
) -> El {
    let mut toggle = row()
        .w(layout.size.row)
        .h(layout.size.row)
        .items_center()
        .justify_center()
        .focusable(false)
        .preserve_focus_on_press(true);
    if !node.has_children {
        return toggle;
    }
    let sign = if open {
        kit.glyph.chevron_down
    } else {
        &rune_kit::glyphs::CHEVRON_RIGHT
    };
    toggle = toggle
        .key(format!("{}/toggle/{}", link.key, node.id.key_part()))
        .a11y_hidden()
        .child(icon(sign, layout.icon.regular).color(kit.c.icon_muted));
    if link.emit.is_some() {
        let (link, id) = (link.clone(), node.id.clone());
        toggle = toggle.on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            tx.focus(format!("{}/tree", link.key), false);
            let event = if open {
                TreeEvent::Collapsed(id.clone())
            } else {
                TreeEvent::Expanded(id.clone())
            };
            link.report(s, event, tx);
        }));
    }
    toggle
}

/// The story: a search with the paths of its matches.
#[cfg(feature = "stories")]
pub(in crate::view) fn story_tree(kit: &Kit) -> El {
    struct Story {
        state: TreeState,
        edits: TreeEdits,
    }
    let mut state = TreeState::new(false);
    let _ = state.set_roots(vec![TreeNode::branch("src", "src")]);
    let files = vec![
        TreeNode::leaf("lib", "lib.rs"),
        TreeNode::leaf("main", "main.rs"),
    ];
    let _ = state.set_children(&Id::new("src"), files);
    state.select(&[Id::new("lib")]);
    state.apply(&TreeEvent::Searched("rs".into()));
    let story = Story {
        state,
        edits: TreeEdits {
            search: TextEdit::new("rs"),
            ..TreeEdits::default()
        },
    };
    TreePicker::new(
        "tree",
        "File",
        |s: &Story| &s.state,
        |s: &Story| &s.edits,
        |s: &mut Story| &mut s.edits,
    )
    .build(&story, kit)
    .inert()
}
