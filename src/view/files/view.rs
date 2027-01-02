//! `FileManager`: the path, the buttons and the entries of a folder.

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{
    DragPayload, El, GrowthSpec, Icon, Key, KeyEvent, LiveRegion, Mods, PayloadHover,
    PayloadHoverPhase, Pixels, PointerEvent, ScrollSpec, SurfaceFit, Tx, TxHandler, col, el, icon,
    row, text,
};
use rune_kit::{Kit, SegmentedControl, glyphs};

use super::dialogs;
use super::state::{Asking, FileManagerEvent, FileManagerState};
use crate::model::base::effort::{brief, name};
use crate::model::base::unseen::revealed_name;
use crate::model::base::{Id, Loadable};
use crate::model::viewers::{FileEntry, FileList, FileOrder};
use crate::view::messages::{FileManagerMessages, Locale, fill};
use crate::view::patterns::columns::{Edge, Resize};
use crate::view::patterns::people;
use crate::view::patterns::{Act, BreadcrumbEvent, Breadcrumbs, FoldedLine, StatePanel, ToolItem};
use crate::view::tokens::{Measures, ViewerTokens, caption, measures, segments};

/// The width below which the rows have no columns, in points.
const NARROW: f32 = 600.0;
/// The widths of the columns for the size and the time, in points.
const COLUMNS: [f32; 2] = [88.0, 152.0];
/// The least width of a tile and the height of its picture, in points.
const TILE: [f32; 2] = [136.0, 88.0];
/// The rows that PageUp and PageDown move by.
const PAGE: usize = 10;

type Handler<S> = Rc<dyn Fn(&mut S, FileManagerEvent, &mut Tx)>;
type Picture<S> = for<'a> fn(&'a S, &Id) -> Option<&'a Pixels>;

/// The functions through which the handlers reach the host.
pub(super) struct Link<S> {
    pub(super) key: Rc<str>,
    pub(super) get: fn(&S) -> &FileManagerState,
    pub(super) get_mut: fn(&mut S) -> &mut FileManagerState,
    emit: Option<Handler<S>>,
    picture: Option<Picture<S>>,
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

/// What a drag of entries carries.
struct Dragged {
    manager: String,
    entries: Vec<Id>,
}

impl<S: 'static> Link<S> {
    fn entry_key(&self, id: &Id) -> String {
        format!("{}/entry/{}", self.key, id.key_part())
    }

    /// Gives the focus back to the entries.
    pub(super) fn back(&self, tx: &mut Tx) {
        tx.focus(format!("{}/list", self.key), true);
    }

    /// Changes the state and reports what follows from it.
    pub(super) fn act(
        &self,
        s: &mut S,
        tx: &mut Tx,
        f: impl FnOnce(&mut FileManagerState) -> Option<FileManagerEvent>,
    ) {
        if let (Some(event), Some(emit)) = (f((self.get_mut)(s)), &self.emit) {
            emit(s, event, tx);
        }
    }

    pub(super) fn take_name(&self, s: &mut S, tx: &mut Tx) {
        self.act(s, tx, FileManagerState::take_name);
        if matches!((self.get)(s).asking, Asking::Nothing) {
            self.back(tx);
        }
    }

    /// Asks for a name; the field has the focus then.
    fn ask_name(&self, s: &mut S, new: bool, tx: &mut Tx) {
        if (self.get_mut)(s).ask_name(new) {
            tx.focus(format!("{}/ask/name", self.key), true);
        }
    }

    /// Changes the list, and brings the current entry into view.
    fn list(&self, s: &mut S, tx: &mut Tx, f: impl FnOnce(&mut FileList)) {
        let Some(list) = (self.get_mut)(s).list_mut() else {
            return;
        };
        f(list);
        if let Some(entry) = list.current() {
            let key = self.entry_key(&entry.id);
            tx.scroll_into_view_in(format!("{}/list", self.key), key);
        }
    }

    fn open_current(&self, s: &mut S, tx: &mut Tx) {
        self.act(s, tx, |state| {
            let id = state.list()?.current()?.id.clone();
            state.enter(&id)
        });
    }

    fn go_up(&self, s: &mut S, tx: &mut Tx) {
        self.act(s, tx, FileManagerState::go_up);
    }

    /// The keys of the entries, which stand in `columns`. `true` if the key was one of them.
    fn key(&self, s: &mut S, event: &KeyEvent, columns: usize, tx: &mut Tx) -> bool {
        let mods = event.mods;
        if event.is_command('a') {
            self.list(s, tx, FileList::choose_all);
        } else if event.is_command('x') {
            (self.get_mut)(s).take_along();
        } else if event.is_command('v') {
            self.act(s, tx, FileManagerState::put);
        } else if mods.alt && event.key == Key::Up {
            self.go_up(s, tx);
        } else if mods.alt {
            return false;
        } else {
            return self.plain_key(s, event, columns, tx);
        }
        true
    }

    fn plain_key(&self, s: &mut S, event: &KeyEvent, columns: usize, tx: &mut Tx) -> bool {
        let mods = event.mods;
        let command = mods.cmd || mods.ctrl;
        let state = (self.get)(s);
        let at = state.list().map_or(0, FileList::cursor);
        let to = match &event.key {
            Key::Up => at.checked_sub(columns).unwrap_or(at),
            Key::Down => at + columns,
            Key::Left if columns > 1 => at.saturating_sub(1),
            Key::Right if columns > 1 => at + 1,
            Key::PageUp => at.saturating_sub(PAGE * columns),
            Key::PageDown => at + PAGE * columns,
            Key::Home => 0,
            Key::End => usize::MAX,
            Key::Text(t) if t == " " => {
                self.list(s, tx, |list| list.toggle(at));
                return true;
            }
            Key::Text(t) if !command => {
                let Some(next) = state.list().and_then(|list| list.next_with(t)) else {
                    return false;
                };
                next
            }
            Key::Enter => {
                self.open_current(s, tx);
                return true;
            }
            Key::Backspace => {
                self.go_up(s, tx);
                return true;
            }
            Key::Function(2) => {
                self.ask_name(s, false, tx);
                return true;
            }
            Key::Delete => return (self.get_mut)(s).ask_delete(),
            Key::Escape => {
                let state = (self.get_mut)(s);
                let chosen = state.list().is_some_and(|l| !l.chosen().is_empty());
                if state.waiting.take().is_some() {
                    return true;
                }
                if chosen && let Some(list) = state.list_mut() {
                    list.choose_none();
                }
                return chosen;
            }
            _ => return false,
        };
        // Shift makes a range with the arrows; with a letter it is only a capital.
        let range = mods.shift && !matches!(event.key, Key::Text(_));
        self.list(s, tx, |list| match (range, command) {
            (true, _) => list.choose_to(to),
            // The keys go on without a change of what is chosen.
            (false, true) => list.go(to),
            (false, false) => list.choose(to),
        });
        true
    }
}

/// A file manager on the files that the host gives: a path, rows or tiles, choosing several
/// entries, and the wishes to open, rename, move and delete them. The host does what is wished.
///
/// ```
/// # use rune_kit_extended::model::base::{Id, Loadable};
/// # use rune_kit_extended::model::viewers::FileEntry;
/// # use rune_kit_extended::rune_kit::Kit;
/// # use rune_kit_extended::view::files::{FileManager, FileManagerEvent, FileManagerState};
/// # use rune_kit_extended::view::patterns::Crumb;
/// struct App {
///     files: FileManagerState,
/// }
/// let root = Crumb { id: Id::new("root"), label: "Project".into() };
/// let entries = vec![FileEntry::folder("1", "Plans"), FileEntry::file("2", "Offer.pdf", 48_000)];
/// let app = App { files: FileManagerState::new(root, Loadable::Ready(entries))? };
/// let mut layer = Vec::new();
/// let element = FileManager::new(
///     "files",
///     "Files of the project",
///     |app: &App| &app.files,
///     |app: &mut App| &mut app.files,
/// )
/// .on_event(|app, event, _| {
///     if let FileManagerEvent::OpenFolder { request, .. } = event {
///         // An application asks its server here and answers later.
///         let _applied = app.files.show(request, Loadable::Empty);
///     }
/// })
/// .build(&app, &Kit::neutral(false), &mut layer);
/// # Ok::<(), rune_kit_extended::model::base::ModelError>(())
/// ```
#[must_use = "build gives the element"]
pub struct FileManager<S> {
    link: Link<S>,
    label: String,
}

impl<S: 'static> FileManager<S> {
    /// The file manager of the host's state. `label` names the files to assistive technology.
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        state: fn(&S) -> &FileManagerState,
        state_mut: fn(&mut S) -> &mut FileManagerState,
    ) -> FileManager<S> {
        FileManager {
            link: Link {
                key: key.into().into(),
                get: state,
                get_mut: state_mut,
                emit: None,
                picture: None,
            },
            label: label.into(),
        }
    }

    /// Reports what the user wants.
    pub fn on_event(
        mut self,
        f: impl Fn(&mut S, FileManagerEvent, &mut Tx) + 'static,
    ) -> FileManager<S> {
        self.link.emit = Some(Rc::new(f));
        self
    }

    /// Small pictures of files for the tiles, for those that have one.
    pub fn pictures(mut self, picture: for<'a> fn(&'a S, &Id) -> Option<&'a Pixels>) -> Self {
        self.link.picture = Some(picture);
        self
    }

    /// The element, which takes the size its parent gives it. Its questions go to `layer`, which
    /// the host adds to its root.
    pub fn build(self, s: &S, kit: &Kit, layer: &mut Vec<El>) -> El {
        let link = &self.link;
        let messages = kit.ext::<FileManagerMessages>().into_owned();
        let layout = measures(kit);
        let state = (link.get)(s);
        dialogs::ask(link, s, kit, layer);
        let width = rune::memo::layout_size(&link.key).map_or(layout.size.content, |[w, _]| w);
        let shape = Arrangement::new(&layout, width, state.tiles, state.widths);
        let mut parts = vec![top(link, state, kit, &messages)];
        parts.push(actions(link, state, (kit, layer), &messages));
        parts.extend(notice(&link.key, state, kit, &messages));
        let entries = match &state.entries {
            Loadable::Ready(list) => {
                let list = entries(link, self.label, list, kit, &messages, shape);
                let orders = orders(link, state, kit, &messages, shape);
                let line = layout.shape.line;
                let place = col()
                    .key(format!("{}/entries", link.key))
                    .grow(1.0)
                    .min_h(0.0)
                    .self_stretch();
                if shape.columns_named() {
                    // The names of the columns belong to the table, so one edge goes round both.
                    place
                        .radius(layout.shape.panel)
                        .padding(line)
                        .fill(kit.c.bg_base)
                        .border(line, kit.c.border_muted)
                        .child(orders.border_sides([0.0, 0.0, line, 0.0], kit.c.border_muted))
                        .child(list.radius(layout.shape.panel))
                } else {
                    place
                        .gap(layout.space.related)
                        .child(orders)
                        .child(framed(list, kit))
                }
            }
            _ => around(link, state, kit, &messages, self.label),
        };
        parts.push(entries);
        parts.push(status(link, state, kit, &messages));
        col()
            .key(link.key.to_string())
            .grow(1.0)
            .min_w(0.0)
            .min_h(0.0)
            .self_stretch()
            .gap(layout.space.related)
            .children(parts)
    }
}

/// The edge of the entries where nothing else has one.
fn framed(list: El, kit: &Kit) -> El {
    let shape = measures(kit).shape;
    list.radius(shape.panel)
        .fill(kit.c.bg_base)
        .border(shape.line, kit.c.border_muted)
}

/// How the entries stand.
#[derive(Clone, Copy)]
struct Arrangement {
    tiles: bool,
    narrow: bool,
    columns: usize,
    height: f32,
    /// The widths of the names, the sizes and the times.
    widths: [f32; 3],
}

/// The least widths of these columns.
const LEAST: [f32; 3] = [120.0, 56.0, 56.0];

/// The room before the names: the mark and the sign, without the gap to the names.
fn signs_width(layout: &Measures) -> f32 {
    mark_width(layout) + layout.icon.regular + 2.0 * layout.space.related - layout.space.group
}

impl Arrangement {
    /// Whether the entries are lines of a table below the names of its columns.
    fn columns_named(self) -> bool {
        !self.tiles && !self.narrow
    }

    fn new(layout: &Measures, width: f32, tiles: bool, own: Option<[f32; 2]>) -> Arrangement {
        let narrow = width < NARROW;
        let gap = layout.space.related;
        let room = (width - 2.0 * gap + gap) / (TILE[0] + gap);
        // What is left for the three columns within the edge, beside the signs and the gaps.
        let outside = 2.0 * (layout.shape.line + layout.space.related);
        let rest = width - outside - signs_width(layout) - 3.0 * layout.space.group;
        // What the user chose holds as long as the names keep some room.
        let own = own.filter(|[a, b]| rest - a - b >= LEAST[0]);
        let [size, changed] = own.unwrap_or(COLUMNS);
        Arrangement {
            widths: [rest - size - changed, size, changed],
            tiles,
            narrow,
            columns: if tiles {
                (room.floor() as usize).max(1)
            } else {
                1
            },
            height: match (tiles, narrow) {
                (true, _) => TILE[1] + layout.size.row + 2.0 * gap,
                // Two lines of text need the height of a touch target.
                (_, true) => layout.size.touch.max(layout.size.row),
                _ => layout.size.row,
            },
        }
    }
}

/// The path and the choice between rows and tiles.
fn top<S: 'static>(
    link: &Link<S>,
    state: &FileManagerState,
    kit: &Kit,
    messages: &FileManagerMessages,
) -> El {
    let (goes, tiles) = (link.clone(), link.get_mut);
    let (drops, over, ring) = (link.clone(), state.over.clone(), kit.c.border_focus);
    let (hover, edge) = (kit.c.hover, measures(kit).shape.line_strong);
    let path = Breadcrumbs::new(format!("{}/path", link.key), state.path())
        .each(move |crumb, id| {
            let crumb = target(&drops, crumb, id);
            if over.as_ref() == Some(id) {
                crumb.fill(hover).border(edge, ring)
            } else {
                crumb
            }
        })
        .expanded(state.whole_path)
        .on_event(move |s: &mut S, event, tx| match event {
            BreadcrumbEvent::Expanded => (goes.get_mut)(s).whole_path = true,
            BreadcrumbEvent::Selected(id) => goes.act(s, tx, |state| state.go_to(&id)),
        })
        .build(kit);
    let layouts = [&messages.layout_rows, &messages.layout_tiles];
    let layouts = SegmentedControl::new(&layouts, Some(usize::from(state.tiles)))
        .key(format!("{}/layout", link.key))
        .segment_key(0, format!("{}/layout/rows", link.key))
        .segment_key(1, format!("{}/layout/tiles", link.key))
        .label(messages.layout.clone())
        .fit()
        .on_pick(move |s: &mut S, at, _| tiles(s).tiles = at == 1)
        .build(&segments(kit));
    row()
        .key(format!("{}/top", link.key))
        .w_full()
        .items_center()
        .gap(measures(kit).space.related)
        // A long path scrolls instead of pushing the choice out of the window.
        .child(row().grow(1.0).w(0.0).min_w(0.0).scroll_x().child(path))
        .child(layouts)
}

/// What can be done with the chosen entries.
fn actions<S: 'static>(
    link: &Link<S>,
    state: &FileManagerState,
    (kit, layer): (&Kit, &mut Vec<El>),
    messages: &FileManagerMessages,
) -> El {
    let chosen = state.list().map_or(0, |list| list.chosen().len());
    let can = state.can_change();
    let changeable = if can { state.changeable().len() } else { 0 };
    let get_mut = link.get_mut;
    let mut line = FoldedLine::actions(&link.key, kit, move |s: &mut S| &mut get_mut(s).tools);
    let mut add = |part: &str, name: &str, rank, on: bool, press: fn(&Link<S>, &mut S, &mut Tx)| {
        let link = link.clone();
        // What cannot be used now gives way first.
        let item = ToolItem::action(Id::new(part), name).keep(if on { rank } else { 0 });
        let act: Act<S> = Rc::new(move |s, tx| press(&link, s, tx));
        line.add(item.disabled(!on), act);
    };
    add("new", &messages.new_folder, 2, can, |link, s, tx| {
        link.ask_name(s, true, tx);
    });
    add("open", &messages.open, 3, chosen == 1, |link, s, tx| {
        link.act(s, tx, |state| {
            let id = state.list()?.chosen().first()?.id.clone();
            state.enter(&id)
        });
    });
    let one = changeable == 1 && chosen == 1;
    add("rename", &messages.rename, 1, one, |link, s, tx| {
        link.ask_name(s, false, tx);
    });
    if state.waiting.is_some() {
        add("put", &messages.put, 5, state.can_put(), |link, s, tx| {
            link.act(s, tx, FileManagerState::put);
        });
        add("cancel", &messages.cancel, 4, true, |link, s, _| {
            (link.get_mut)(s).waiting = None;
        });
    } else {
        add("take", &messages.take, 1, changeable > 0, |link, s, tx| {
            (link.get_mut)(s).take_along();
            // This button is gone now. The next one would be the one that deletes.
            tx.focus(format!("{}/cancel", link.key), tx.by_keys());
        });
    }
    add(
        "delete",
        &messages.delete,
        1,
        changeable > 0,
        |link, s, _| {
            (link.get_mut)(s).ask_delete();
        },
    );
    line.build(&state.tools, kit, layer)
}

/// What went wrong with the last change.
fn notice(
    key: &str,
    state: &FileManagerState,
    kit: &Kit,
    messages: &FileManagerMessages,
) -> Option<El> {
    let layout = measures(kit);
    let (role, sign, color, words) = if let Some(reason) = &state.trouble {
        ("alert", &glyphs::WARNING, kit.c.danger.icon, reason.clone())
    } else {
        let waiting = state.waiting.as_ref()?;
        let count = waiting.entries.len().to_string();
        (
            "status",
            &glyphs::INFO,
            kit.c.icon_muted,
            fill(&messages.waiting, &[("count", &count)]),
        )
    };
    Some(
        row()
            .key(format!("{key}/notice"))
            .role(role)
            .label(words.clone())
            .w_full()
            .items_center()
            .gap(layout.space.related)
            .child(icon(sign, layout.icon.regular).color(color))
            .child(
                text(words)
                    .readable(kit)
                    .font(kit.ty.body)
                    .color(kit.c.text_base)
                    .wrap()
                    .grow(1.0)
                    .w(0.0)
                    .min_w(0.0),
            ),
    )
}

/// The place of the entries while there are none to show. It keeps the keys to go up.
fn around<S: 'static>(
    link: &Link<S>,
    state: &FileManagerState,
    kit: &Kit,
    messages: &FileManagerMessages,
    label: String,
) -> El {
    let layout = measures(kit);
    let key = format!("{}/state", link.key);
    let panel = match &state.entries {
        Loadable::Failed(reason) => {
            let again = link.clone();
            StatePanel::failed(key).detail(reason).action(
                messages.again.clone(),
                move |s: &mut S, tx: &mut Tx| {
                    again.act(s, tx, |state| {
                        let folder = state.folder().clone();
                        state.go_to(&folder)
                    });
                },
            )
        }
        Loadable::Loading => StatePanel::loading(key),
        _ => StatePanel::empty(key).title(messages.empty.clone()),
    };
    let keys = link.clone();
    col()
        .key(format!("{}/list", link.key))
        .role("group")
        .label(label)
        .focusable(true)
        .on_key(move |s: &mut S, event, tx| keys.key(s, event, 1, tx))
        .grow(1.0)
        .min_h(0.0)
        .self_stretch()
        .items_center()
        .justify_center()
        .radius(layout.shape.panel)
        .fill(kit.c.bg_base)
        .border(layout.shape.line, kit.c.border_muted)
        .child(panel.build(kit))
}

/// The names of the columns, which order the entries.
fn orders<S: 'static>(
    link: &Link<S>,
    state: &FileManagerState,
    kit: &Kit,
    messages: &FileManagerMessages,
    shape: Arrangement,
) -> El {
    let layout = measures(kit);
    let (now, descending) = state.order();
    let columns = shape.columns_named();
    let one = |order: FileOrder, part: &str, name: &String| {
        let turns = link.get_mut;
        // In columns the names stand above what they order.
        let pad = if columns { 0.0 } else { layout.space.control };
        let mut line = row().items_center().gap(layout.space.control).child(
            text(name.clone())
                .readable(kit)
                .font(caption(kit))
                .color(kit.c.text_muted)
                .single_line(),
        );
        let mut said = fill(&messages.order_by, &[("column", name)]);
        if now == order {
            let (sign, way) = if descending {
                (&glyphs::CHEVRON_DOWN, &messages.descending)
            } else {
                (&glyphs::CHEVRON_UP, &messages.ascending)
            };
            line = line.child(icon(sign, layout.icon.small).color(kit.c.icon_muted));
            said = format!("{said}, {way}");
        }
        line.key(format!("{}/order/{part}", link.key))
            .role("button")
            .selection_enabled(false)
            .label(said)
            .h(layout.size.row)
            .min_w(layout.target)
            .px(pad)
            .radius(layout.shape.small)
            .focusable(true)
            .on_press(TxHandler::new(move |s: &mut S, _: &mut Tx| {
                turns(s).order_by(order);
            }))
    };
    let name = one(FileOrder::Name, "name", &messages.name);
    let size = one(FileOrder::Size, "size", &messages.size);
    let changed = one(FileOrder::Changed, "changed", &messages.changed);
    let line = row().w_full().items_center().gap(layout.space.related);
    if columns {
        let [_, size_width, changed_width] = shape.widths;
        // The edge between two columns gives to the one what it takes from the other, so that
        // they always fill the list.
        let edge = |at: usize, part: &str, label: &str| {
            let (now, next) = (shape.widths[at], shape.widths[at + 1]);
            let edge = Edge {
                key: format!("{}/edge/{part}", link.key),
                label,
                width: now,
                range: [LEAST[at], (now + next - LEAST[at + 1]).max(now)],
                ink: kit.c.border_muted,
            };
            let get_mut = link.get_mut;
            let change = move |s: &mut S, what: Resize, _: &mut Tx| {
                get_mut(s).widths = match what {
                    Resize::To(width) if at == 0 => Some([next + now - width, changed_width]),
                    Resize::To(width) => Some([width, next + now - width]),
                    Resize::Back => None,
                };
            };
            edge.build_beyond(kit, layout.space.group / 2.0, change)
        };
        let signs = signs_width(&layout);
        line.px(layout.space.related)
            .gap(layout.space.group)
            // Above the names, not above their signs.
            .child(row().w(signs))
            .child(row().grow(1.0).w(0.0).min_w(0.0).child(name).child(edge(
                0,
                "name",
                &messages.name,
            )))
            .child(row().w(size_width).justify_end().child(size).child(edge(
                1,
                "size",
                &messages.size,
            )))
            .child(row().w(changed_width).child(changed))
    } else {
        line.child(name).child(size).child(changed)
    }
}

/// The room of the mark that says whether an entry is chosen.
fn mark_width(layout: &Measures) -> f32 {
    (layout.icon.regular + layout.space.control).max(layout.target)
}

/// The entries, of which only those in view are built.
fn entries<S: 'static>(
    link: &Link<S>,
    label: String,
    list: &FileList,
    kit: &Kit,
    messages: &FileManagerMessages,
    shape: Arrangement,
) -> El {
    let layout = measures(kit);
    let rows = list.entries().len().div_ceil(shape.columns);
    let current = list.current().map(|e| link.entry_key(&e.id));
    let (keys, of_keys, of_rows, focus) = (link.clone(), link.clone(), link.clone(), link.get_mut);
    let (kit_of_rows, messages, gap) = (kit.clone(), messages.clone(), layout.space.related);
    let lines = col().w_full().growth(GrowthSpec::default()).virtual_rows(
        rows,
        shape.height,
        move |s: &S, at| {
            let list = (of_keys.get)(s).list();
            match list.and_then(|l| l.entries().get(at * shape.columns)) {
                Some(entry) => format!("{}/row", of_keys.entry_key(&entry.id)).into(),
                None => format!("{}/gone/{at}", of_keys.key).into(),
            }
        },
        move |s: &S, at| {
            let first = at * shape.columns;
            let cells = (first..first + shape.columns)
                .map(|at| cell(&of_rows, s, &kit_of_rows, &messages, shape, at));
            row()
                .w_full()
                .h(shape.height)
                .items_stretch()
                .gap(gap)
                .px(if shape.tiles { gap } else { 0.0 })
                .children(cells)
        },
    );
    col()
        .key(format!("{}/list", link.key))
        .role("listbox")
        .multiselectable(true)
        .label(label)
        .focusable(true)
        .active_descendant(current.unwrap_or_default())
        .grow(1.0)
        .min_h(0.0)
        .self_stretch()
        .scroll(ScrollSpec::default())
        .on_key(move |s: &mut S, event, tx| keys.key(s, event, shape.columns, tx))
        .on_focus_change(move |s: &mut S, focused, _| focus(s).focused = focused)
        .child(lines)
}

/// One entry with its handlers, or the room of one after the last.
fn cell<S: 'static>(
    link: &Link<S>,
    s: &S,
    kit: &Kit,
    messages: &FileManagerMessages,
    shape: Arrangement,
    at: usize,
) -> El {
    let state = (link.get)(s);
    let Some((list, entry)) = state.list().and_then(|l| Some((l, l.entries().get(at)?))) else {
        return el().grow(1.0).w(0.0);
    };
    let waits = |w: &super::state::Waiting| w.entries.contains(&entry.id);
    let look = Look {
        chosen: list.is_chosen(&entry.id),
        current: state.focused && at == list.cursor(),
        over: state.over.as_ref() == Some(&entry.id),
        leaving: state.waiting.as_ref().is_some_and(waits),
        picture: link.picture.and_then(|f| f(s, &entry.id)),
    };
    let marks = link.clone();
    let mark = TxHandler::new(move |s: &mut S, tx: &mut Tx| {
        marks.list(s, tx, |list| list.toggle(at));
        marks.back(tx);
    });
    let press = |f: fn(&mut FileList, usize)| {
        let link = link.clone();
        TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            link.list(s, tx, |list| f(list, at));
            link.back(tx);
        })
    };
    let opens = link.clone();
    let element = drawn(&link.key, entry, look, shape, kit, messages, mark)
        .key(link.entry_key(&entry.id))
        .position_in_set(at + 1, list.entries().len())
        .on_press(press(FileList::choose))
        .on_press_with(Mods::SHIFT, press(FileList::choose_to))
        .on_press_with(Mods::CMD, press(FileList::toggle))
        .on_double_press(move |s: &mut S, tx: &mut Tx| opens.open_current(s, tx));
    let others = || state.presence().at(&entry.id);
    let element = match people::said(kit, others()) {
        None => element,
        Some(said) => element.description(said).children(people::over(
            kit,
            others(),
            measures(kit).shape.control,
        )),
    };
    let element = if entry.read_only {
        element
    } else {
        let (own, get, id) = (link.key.to_string(), link.get, entry.id.clone());
        element
            .drag_preview_label(shown_name(entry))
            .on_drag_payload(move |s: &S| {
                Some(DragPayload::new(Dragged {
                    manager: own.clone(),
                    entries: get(s).dragged(&id),
                }))
            })
    };
    if entry.folder {
        target(link, element, &entry.id)
    } else {
        element
    }
}

/// Lets a folder take what is dropped on it.
fn target<S: 'static>(link: &Link<S>, element: El, id: &Id) -> El {
    let (own, folder, over) = (link.key.to_string(), id.clone(), link.get_mut);
    let of = move |payload: &DragPayload| -> Option<Vec<Id>> {
        let dragged = payload.downcast_ref::<Dragged>()?;
        let fits = dragged.manager == own && !dragged.entries.contains(&folder);
        fits.then(|| dragged.entries.clone())
    };
    let accepts = of.clone();
    let (drops, into, hovered) = (link.clone(), id.clone(), id.clone());
    element
        .accepts_payload(move |_: &S, payload: &DragPayload| accepts(payload).is_some())
        .on_payload_hover(move |s: &mut S, hover: &PayloadHover, _: &mut Tx| {
            let state = over(s);
            if hover.phase() != PayloadHoverPhase::Leave {
                state.over = Some(hovered.clone());
            } else if state.over.as_ref() == Some(&hovered) {
                state.over = None;
            }
        })
        .on_payload_drop(
            move |s: &mut S, payload: &DragPayload, _: PointerEvent, tx: &mut Tx| {
                if let Some(entries) = of(payload) {
                    drops.act(s, tx, |state| state.drop_on(&entries, &into));
                }
            },
        )
}

/// How one entry stands.
#[derive(Clone, Copy, Default)]
struct Look<'a> {
    chosen: bool,
    current: bool,
    over: bool,
    leaving: bool,
    picture: Option<&'a Pixels>,
}

/// The name of an entry for one line, with a code for what cannot be seen in it.
fn shown_name(entry: &FileEntry) -> String {
    name(&revealed_name(&entry.name)).into_owned()
}

fn drawn(
    key: &str,
    entry: &FileEntry,
    look: Look<'_>,
    shape: Arrangement,
    kit: &Kit,
    messages: &FileManagerMessages,
    mark: TxHandler,
) -> El {
    let layout = measures(kit);
    let size = entry
        .size
        .map(|size| size_text(messages, kit.ext::<Locale>().decimal, size));
    let changed = entry.changed.as_ref().map(|(_, text)| brief(text.clone()));
    let kind = entry.folder.then(|| messages.folder.clone());
    let locked = entry.read_only.then(|| messages.read_only.clone());
    let said =
        [Some(shown_name(entry)), kind]
            .into_iter()
            .chain([size.clone(), changed.clone(), locked]);
    let said: Vec<String> = said.flatten().collect();
    let name = text(shown_name(entry))
        .readable(kit)
        .font(kit.ty.body)
        .color(kit.c.text_base)
        .truncate()
        .min_w(0.0);
    let lock = entry
        .read_only
        .then(|| icon(&glyphs::LOCK, layout.icon.small).color(kit.c.icon_muted));
    let mark = chosen_mark(kit, &layout, look.chosen)
        .key(format!("{key}/mark/{}", entry.id.key_part()))
        .role("none")
        .focusable(false)
        .preserve_focus_on_press(true)
        .on_press(mark);
    let parts = Parts { mark, name, lock };
    let element = if shape.tiles {
        tile(kit, &layout, entry, look.picture, parts)
    } else {
        let facts = [size, changed];
        let quiet = |words: String| {
            text(words)
                .readable(kit)
                .font(caption(kit))
                .color(kit.c.text_muted)
                .truncate()
                .min_w(0.0)
        };
        let sign = sign(kit, entry, layout.icon.regular);
        line(&layout, shape, sign, facts, parts, quiet)
    };
    let mut element = element
        .grow(1.0)
        .w(0.0)
        .min_w(0.0)
        .role("option")
        .label(said.join(", "))
        .checked(look.chosen)
        .radius(layout.shape.control)
        .focusable(false)
        .preserve_focus_on_press(true);
    if look.chosen || look.over {
        element = element.fill(kit.c.hover);
    }
    if look.leaving {
        // The line and the sentence above say the same as the paler text.
        element = element.opacity(LEAVING);
    }
    if look.current || look.over {
        element = element.border(layout.shape.line_strong, kit.c.border_focus);
    }
    element
}

/// What a tile and a row have in common.
struct Parts {
    mark: El,
    name: El,
    lock: Option<El>,
}

/// An entry with its picture above its name.
fn tile(
    kit: &Kit,
    layout: &Measures,
    entry: &FileEntry,
    picture: Option<&Pixels>,
    parts: Parts,
) -> El {
    let picture = match picture {
        Some(pixels) => el()
            .w_full()
            .h(TILE[1])
            .radius(layout.shape.small)
            .clip_soft(0.0)
            .pixels_fit(pixels, SurfaceFit::Fit),
        None => col()
            .w_full()
            .h(TILE[1])
            .items_center()
            .justify_center()
            .child(sign(kit, entry, layout.icon.sign)),
    };
    let below = row()
        .w_full()
        .grow(1.0)
        .items_center()
        .gap(layout.space.control)
        .child(parts.mark)
        .child(parts.name.grow(1.0).w(0.0))
        .children(parts.lock);
    col()
        .py(layout.space.control)
        .px(layout.space.control)
        .gap(layout.space.hairline)
        .child(picture)
        .child(below)
}

/// An entry as a row: with its size and time in columns, or below its name where it is narrow.
fn line(
    layout: &Measures,
    shape: Arrangement,
    sign: El,
    facts: [Option<String>; 2],
    parts: Parts,
    quiet: impl Fn(String) -> El,
) -> El {
    let line = row()
        .items_center()
        .gap(layout.space.related)
        .px(layout.space.related)
        .child(parts.mark)
        .child(sign);
    let wide = || row().grow(1.0).w(0.0).min_w(0.0).items_center();
    if shape.narrow {
        let facts: Vec<String> = facts.into_iter().flatten().collect();
        let facts = (!facts.is_empty()).then(|| quiet(facts.join(" · ")));
        let words = col().grow(1.0).w(0.0).min_w(0.0).child(parts.name);
        return line.child(words.children(facts)).children(parts.lock);
    }
    let [size, changed] = facts.map(|fact| fact.map(&quiet));
    let named = wide()
        .gap(layout.space.control)
        .child(parts.name)
        .children(parts.lock);
    line.child(
        wide()
            .gap(layout.space.group)
            .child(named)
            .child(row().w(shape.widths[1]).justify_end().children(size))
            .child(row().w(shape.widths[2]).children(changed)),
    )
}

/// How strongly an entry shows that waits to move.
const LEAVING: f32 = 0.55;

/// A box with a check in it, large enough to press.
fn chosen_mark(kit: &Kit, layout: &Measures, chosen: bool) -> El {
    let side = layout.icon.regular;
    let mut sign = row()
        .size(side, side)
        .items_center()
        .justify_center()
        .radius(layout.shape.small)
        .border(layout.shape.line, kit.c.border_strong);
    if chosen {
        sign = sign.child(icon(kit.glyph.check, layout.icon.small).color(kit.c.icon_accent));
    }
    row()
        .w(mark_width(layout))
        .self_stretch()
        .items_center()
        .child(sign)
}

fn sign(kit: &Kit, entry: &FileEntry, size: f32) -> El {
    let ending = entry.name.rsplit_once('.').map(|(_, ending)| ending);
    let glyph: &'static Icon = match ending.map(str::to_lowercase).as_deref() {
        _ if entry.folder => &glyphs::FOLDER,
        Some("png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "avif" | "heic") => {
            &glyphs::FILE_IMAGE
        }
        Some("txt" | "md" | "pdf" | "doc" | "docx" | "odt" | "rtf") => &glyphs::FILE_TEXT,
        Some("json" | "xml" | "html" | "css" | "js" | "ts" | "rs" | "py" | "sh" | "toml") => {
            &glyphs::FILE_CODE
        }
        _ => &glyphs::FILE,
    };
    let color = if entry.folder {
        kit.ext::<ViewerTokens>().folder
    } else {
        kit.c.icon_muted
    };
    icon(glyph, size).color(color)
}

/// A size in the unit that suits it, with one decimal place below ten.
fn size_text(messages: &FileManagerMessages, decimal: char, bytes: u64) -> String {
    // From half a step below, so that no size reads as 1000 of the smaller unit.
    let (template, unit) = match bytes {
        0..1_000 => (&messages.bytes, 1),
        1_000..999_500 => (&messages.kilobytes, 1_000),
        999_500..999_500_000 => (&messages.megabytes, 1_000_000),
        _ => (&messages.gigabytes, 1_000_000_000),
    };
    let tenths = (bytes + unit / 20) / (unit / 10).max(1);
    let count = if unit > 1 && tenths < 100 && !tenths.is_multiple_of(10) {
        format!("{}{decimal}{}", tenths / 10, tenths % 10)
    } else {
        ((bytes + unit / 2) / unit).to_string()
    };
    fill(template, &[("count", &count)])
}

/// How many entries there are and how many are chosen, or that the host works.
fn status<S>(
    link: &Link<S>,
    state: &FileManagerState,
    kit: &Kit,
    messages: &FileManagerMessages,
) -> El {
    let count = state.list().map_or(0, |list| list.entries().len());
    let chosen = state.list().map_or(0, |list| list.chosen().len());
    let words = if state.is_changing() {
        messages.changing.clone()
    } else if chosen > 0 {
        fill(
            &messages.chosen,
            &[
                ("chosen", &chosen.to_string()),
                ("count", &count.to_string()),
            ],
        )
    } else {
        fill(&messages.count, &[("count", &count.to_string())])
    };
    text(words)
        .readable(kit)
        .key(format!("{}/status", link.key))
        .role("status")
        .live_region(LiveRegion::Polite)
        .font(caption(kit))
        .color(kit.c.text_muted)
}

/// The story: a folder and three files, of which one is chosen and one is read only.
#[cfg(feature = "stories")]
pub(in crate::view) fn story_files(kit: &Kit) -> El {
    let messages = kit.ext::<FileManagerMessages>();
    let layout = measures(kit);
    let shape = Arrangement::new(&layout, NARROW, false, None);
    let entries = [
        FileEntry::folder("1", "Drawings").changed(4, "12 May 2026"),
        FileEntry::file("2", "Offer.pdf", 48_200).changed(3, "11 May 2026"),
        FileEntry::file("3", "Site.jpg", 2_400_000).changed(2, "9 May 2026"),
        FileEntry::file("4", "Contract.pdf", 812_000)
            .changed(1, "2 April 2026")
            .read_only(),
    ];
    let rows = entries.iter().enumerate().map(|(at, entry)| {
        let look = Look {
            chosen: at == 1,
            current: at == 1,
            ..Look::default()
        };
        let nothing = TxHandler::any(|_| {});
        let cell = drawn("files", entry, look, shape, kit, &messages, nothing);
        row().w_full().h(shape.height).items_stretch().child(cell)
    });
    col()
        .role("listbox")
        .label(messages.files.clone())
        .w(NARROW)
        .children(rows)
        .inert()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fj_sizes_read_in_a_unit_that_suits_them() {
        let messages = FileManagerMessages::default();
        let shown = |bytes| size_text(&messages, ',', bytes);
        let all = [
            0,
            999,
            1_000,
            1_240,
            48_200,
            999_499,
            999_500,
            3_120_000,
            12_400_000,
            2_600_000_000,
        ];
        assert_eq!(
            all.map(shown),
            [
                "0 B", "999 B", "1 kB", "1,2 kB", "48 kB", "999 kB", "1 MB", "3,1 MB", "12 MB",
                "2,6 GB"
            ]
        );
    }
}
