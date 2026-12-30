//! `CreatePanel`: shapes, objects and templates to put on a canvas.

mod item;
mod picture;
#[cfg(test)]
mod tests;

use std::rc::Rc;

use rune::{El, Key, KeyEvent, ScrollSpec, TextEdit, Tx, TxHandler, col, row, text};
use rune_kit::{Kit, SegmentedControl, TextInput};

pub use item::{CreateItem, CreateKind};

use crate::model::canvas::TemplateWords;
use crate::view::messages::{CanvasCreateMessages, fill};
use crate::view::patterns::StatePanel;
use crate::view::tokens::{caption, measures, scrolling, segments};

/// The most letters that are searched for.
const LETTERS: usize = 100;
/// The width of a panel beside a canvas, in points.
const WIDTH: f32 = 300.0;
/// The least width of a tile, and of that of a template, in points.
const TILE: [f32; 2] = [80.0, 124.0];
/// The height of a picture, and of that of a template, in points.
const PICTURE: [f32; 2] = [36.0, 80.0];

/// The state of a [`CreatePanel`], which the host stores.
#[derive(Debug)]
pub struct CreateState {
    key: String,
    query: TextEdit,
    kind: CreateKind,
    current: Option<CreateItem>,
}

impl Default for CreateState {
    fn default() -> CreateState {
        CreateState::new("create")
    }
}

impl CreateState {
    pub(super) fn set_key(&mut self, key: String) {
        self.key = key;
    }

    /// A panel that shows the shapes. `key` starts the keys of its elements.
    pub fn new(key: impl Into<String>) -> CreateState {
        CreateState {
            key: key.into(),
            query: TextEdit::new(""),
            kind: CreateKind::default(),
            current: None,
        }
    }

    /// The kind that shows while nothing is searched for.
    pub fn kind(&self) -> CreateKind {
        self.kind
    }

    /// Shows this kind and ends a search.
    pub fn set_kind(&mut self, kind: CreateKind) {
        self.kind = kind;
        self.current = None;
        self.set_query("");
    }

    /// Searches among all kinds.
    pub fn set_query(&mut self, query: impl Into<String>) {
        self.query = TextEdit::new(query.into());
        self.current = None;
    }

    fn tile(&self, item: CreateItem) -> String {
        format!("{}/item/{}", self.key, item.part())
    }

    fn list(&self) -> String {
        format!("{}/list", self.key)
    }

    /// What shows, in groups with their headings, without empty ones.
    fn shown<'a>(&self, messages: &'a CanvasCreateMessages) -> Vec<Group<'a>> {
        let query = self.query.text.trim();
        if query.is_empty() {
            return self.kind.groups(messages);
        }
        let all = CreateKind::ALL.into_iter().flat_map(|kind| {
            let groups = kind.groups(messages).into_iter();
            groups.map(move |(name, items)| (Some(name.unwrap_or(kind.name(messages))), items))
        });
        let found = all.map(|(name, items)| {
            let items = items.into_iter().filter(|i| i.matches(query, messages));
            (name, items.collect::<Vec<_>>())
        });
        found.filter(|(_, items)| !items.is_empty()).collect()
    }
}

type Group<'a> = (Option<&'a str>, Vec<CreateItem>);

/// How the tiles stand: those of templates are larger.
#[derive(Clone, Copy)]
struct Tiles {
    width: f32,
    gap: f32,
}

impl Tiles {
    /// How many stand beside each other, and how wide each is.
    fn fit(self, item: CreateItem) -> (usize, f32) {
        let least = TILE[usize::from(large(item))];
        let mut count = 1_usize;
        let mut each = self.width;
        // Counted, as the numbers are small.
        for more in 2..=12_u8 {
            let own = (self.width + self.gap) / f32::from(more) - self.gap;
            if own < least {
                break;
            }
            count += 1;
            each = own;
        }
        (count, each.floor())
    }

    /// The tiles in their lines, as the arrow keys go through them.
    fn lines(self, groups: &[Group<'_>]) -> Vec<Vec<CreateItem>> {
        let mut out = Vec::new();
        for (_, items) in groups {
            let Some(first) = items.first() else {
                continue;
            };
            out.extend(items.chunks(self.fit(*first).0).map(<[_]>::to_vec));
        }
        out
    }
}

fn large(item: CreateItem) -> bool {
    matches!(item, CreateItem::Template(_))
}

/// The tile that a key leads to.
fn step(lines: &[Vec<CreateItem>], from: Option<CreateItem>, key: &Key) -> Option<CreateItem> {
    let flat = || lines.iter().flatten().copied();
    let there = from.and_then(|item| {
        let find = |line: &Vec<CreateItem>| line.iter().position(|i| *i == item);
        let mut all = lines.iter().enumerate();
        all.find_map(|(row, line)| Some((row, find(line)?)))
    });
    let known = matches!(
        key,
        Key::Home | Key::End | Key::Left | Key::Right | Key::Up | Key::Down
    );
    let Some((row, column)) = there else {
        return if known { flat().next() } else { None };
    };
    let beside = |row: usize| {
        let line = lines.get(row)?;
        line.get(column).or(line.last()).copied()
    };
    match key {
        Key::Home => flat().next(),
        Key::End => flat().last(),
        Key::Left => flat().take_while(|i| Some(*i) != from).last().or(from),
        Key::Right => flat().skip_while(|i| Some(*i) != from).nth(1).or(from),
        Key::Up => row.checked_sub(1).and_then(beside).or(from),
        Key::Down => beside(row + 1).or(from),
        _ => None,
    }
}

type Picked<S> = Rc<dyn Fn(&mut S, CreateItem, &mut Tx)>;

type Get<S> = Rc<dyn Fn(&S) -> &CreateState>;
type GetMut<S> = Rc<dyn Fn(&mut S) -> &mut CreateState>;

struct Link<S> {
    get: Get<S>,
    get_mut: GetMut<S>,
    pick: Picked<S>,
    messages: Rc<CanvasCreateMessages>,
    tiles: Tiles,
}

impl<S> Clone for Link<S> {
    fn clone(&self) -> Link<S> {
        Link {
            get: Rc::clone(&self.get),
            get_mut: Rc::clone(&self.get_mut),
            pick: Rc::clone(&self.pick),
            messages: Rc::clone(&self.messages),
            tiles: self.tiles,
        }
    }
}

impl<S: 'static> Link<S> {
    fn pick(&self, s: &mut S, item: CreateItem, tx: &mut Tx) {
        (self.get_mut)(s).current = Some(item);
        (self.pick)(s, item, tx);
    }

    fn key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        let mods = event.mods;
        if mods.cmd || mods.ctrl || mods.alt || mods.shift {
            return false;
        }
        let state = (self.get)(s);
        let space = matches!(&event.key, Key::Text(text) if text == " ");
        if let (true, Some(item)) = (space || event.key == Key::Enter, state.current) {
            self.pick(s, item, tx);
            return true;
        }
        let lines = self.tiles.lines(&state.shown(&self.messages));
        let Some(next) = step(&lines, state.current, &event.key) else {
            return false;
        };
        tx.scroll_into_view_in(state.list(), state.tile(next));
        (self.get_mut)(s).current = Some(next);
        true
    }

    /// The keys in the search: down goes to the first thing found, Enter takes it.
    fn search_key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        let state = (self.get)(s);
        let first = || {
            let groups = state.shown(&self.messages);
            groups.first().and_then(|(_, items)| items.first()).copied()
        };
        match event.key {
            Key::Down => {
                let (first, list) = (first(), state.list());
                (self.get_mut)(s).current = first;
                tx.focus(list, true);
                true
            }
            Key::Enter if !state.query.text.trim().is_empty() => {
                let Some(item) = first() else {
                    return false;
                };
                self.pick(s, item, tx);
                true
            }
            Key::Escape if !state.query.text.is_empty() => {
                (self.get_mut)(s).set_query("");
                true
            }
            _ => false,
        }
    }
}

/// What can be put on a canvas: shapes, objects and templates, each with a picture and its name, and a
/// search among all of them. It fills the height that its parent gives it. The host puts what the user
/// takes on its canvas with [`CanvasState::create`](super::CanvasState::create).
///
/// ```
/// # use rune_kit_extended::model::canvas::TemplateWords;
/// # use rune_kit_extended::rune_kit::Kit;
/// # use rune_kit_extended::view::canvas::{CanvasState, CreatePanel, CreateState};
/// struct App {
///     sketch: CanvasState,
///     create: CreateState,
/// }
/// let app = App {
///     sketch: CanvasState::new(Default::default()),
///     create: CreateState::new("create"),
/// };
/// let element = CreatePanel::new(
///     |app: &App| &app.create,
///     |app: &mut App| &mut app.create,
///     |app, item, _| {
///         // Refused only where the drawing is full or can only be read.
///         let _ = app.sketch.create(item, &TemplateWords::default(), None);
///     },
/// )
/// .build(&app, &Kit::neutral(false));
/// ```
#[must_use = "build gives the element"]
pub struct CreatePanel<S> {
    get: Get<S>,
    get_mut: GetMut<S>,
    pick: Picked<S>,
    width: f32,
    named: bool,
}

impl<S: 'static> CreatePanel<S> {
    /// The panel of the host's state. `pick` takes what the user chose.
    pub fn new(
        state: impl Fn(&S) -> &CreateState + 'static,
        state_mut: impl Fn(&mut S) -> &mut CreateState + 'static,
        pick: impl Fn(&mut S, CreateItem, &mut Tx) + 'static,
    ) -> CreatePanel<S> {
        CreatePanel {
            get: Rc::new(state),
            get_mut: Rc::new(state_mut),
            pick: Rc::new(pick),
            width: WIDTH,
            named: true,
        }
    }

    /// Is no region with a name of its own, for a panel that is one.
    pub fn untitled(mut self) -> CreatePanel<S> {
        self.named = false;
        self
    }

    /// Another width in points than that of a panel beside a canvas, such as that of a sheet on a
    /// phone. The tiles fill it.
    pub fn width(mut self, width: f32) -> CreatePanel<S> {
        self.width = width;
        self
    }

    /// The element.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let layout = measures(kit);
        // The bar of a list that scrolls stands beside the tiles.
        let inner = (self.width - layout.space.group).max(TILE[0]);
        let link = Link {
            get: Rc::clone(&self.get),
            get_mut: self.get_mut,
            pick: self.pick,
            messages: Rc::new(kit.ext::<CanvasCreateMessages>().into_owned()),
            tiles: Tiles {
                width: inner,
                gap: layout.space.related,
            },
        };
        let state = (link.get)(s);
        let groups = state.shown(&link.messages);
        let searches = !state.query.text.trim().is_empty();
        let below = if searches {
            let count: usize = groups.iter().map(|(_, items)| items.len()).sum();
            let words = fill(&link.messages.found, &[("count", &count.to_string())]);
            text(words)
                .font(caption(kit))
                .color(kit.c.text_muted)
                .role("status")
                .key(format!("{}/found", state.key))
        } else {
            kinds(&link, state, kit)
        };
        let main = if groups.is_empty() {
            let get_mut = Rc::clone(&link.get_mut);
            StatePanel::no_results(format!("{}/state", state.key))
                .title(link.messages.nothing.clone())
                .action(link.messages.reset.clone(), move |s: &mut S, _| {
                    get_mut(s).set_query("");
                })
                .build(kit)
        } else {
            list(&link, state, &groups, kit)
        };
        let all = col().key(state.key.clone());
        let all = if self.named {
            all.role("region").label(link.messages.title.clone())
        } else {
            all
        };
        all.w(self.width)
            .grow(1.0)
            .min_h(0.0)
            .gap(layout.space.group)
            .child(search(&link, state, kit))
            .child(below)
            .child(main)
    }
}

fn search<S: 'static>(link: &Link<S>, state: &CreateState, kit: &Kit) -> El {
    let (get_mut, edits) = (Rc::clone(&link.get_mut), Rc::clone(&link.get_mut));
    let keys = link.clone();
    TextInput::new(&state.query)
        .label(link.messages.search.clone())
        .placeholder(link.messages.search.clone())
        .on_edit(move |s: &mut S| &mut edits(s).query)
        .on_change(move |s: &mut S, _: &mut Tx| {
            let state = get_mut(s);
            state.current = None;
            // A pasted book is not searched for.
            if let Some((end, _)) = state.query.text.char_indices().nth(LETTERS) {
                let start = state.query.text[..end].to_owned();
                state.query.replace_text(start);
                state.query.set_selection(end, end);
            }
        })
        .on_key_preview(move |s: &mut S, event: &KeyEvent, tx| keys.search_key(s, event, tx))
        .build(kit)
        .min_h(measures(kit).target)
        .w_full()
        .key(format!("{}/query", state.key))
}

fn kinds<S: 'static>(link: &Link<S>, state: &CreateState, kit: &Kit) -> El {
    let names = CreateKind::ALL.map(|kind| kind.name(&link.messages));
    let chosen = CreateKind::ALL.iter().position(|k| *k == state.kind);
    let get_mut = Rc::clone(&link.get_mut);
    let mut control = SegmentedControl::new(&names, chosen)
        .key(format!("{}/kind", state.key))
        .label(link.messages.kinds.clone())
        .fit()
        .on_pick(move |s: &mut S, at, _| {
            if let Some(kind) = CreateKind::ALL.get(at) {
                get_mut(s).set_kind(*kind);
            }
        });
    for at in 0..names.len() {
        control = control.segment_key(at, format!("{}/kind/{at}", state.key));
    }
    let control = scrolling(kit, control);
    row().max_w_full().child(control.build(&segments(kit)))
}

fn list<S: 'static>(link: &Link<S>, state: &CreateState, groups: &[Group<'_>], kit: &Kit) -> El {
    let space = measures(kit).space;
    let words = kit.ext::<TemplateWords>();
    let count: usize = groups.iter().map(|(_, items)| items.len()).sum();
    let mut place = 0;
    let mut parts = Vec::new();
    for (at, (heading, items)) in groups.iter().enumerate() {
        let tiles: Vec<El> = items
            .iter()
            .map(|item| {
                place += 1;
                let tile = tile(link, state, *item, kit, &words);
                tile.position_in_set(place, count)
            })
            .collect();
        let tiles = row()
            .key(format!("{}/tiles/{at}", state.key))
            .w_full()
            .flex_wrap()
            .gap(space.related)
            .children(tiles);
        let heading = heading.map(|name| {
            text(name.to_owned())
                .font(kit.ty.ui_medium)
                .color(kit.c.text_base)
        });
        let mut group = col()
            .key(format!("{}/group/{at}", state.key))
            .w_full()
            .gap(space.related)
            .children(heading)
            .child(tiles);
        if let (Some(name), _) = &groups[at] {
            group = group.role("group").label((*name).to_owned());
        }
        parts.push(group);
    }
    let keys = link.clone();
    let mut list = col()
        .key(state.list())
        .role("listbox")
        .label(link.messages.title.clone())
        .focusable(true)
        .grow(1.0)
        .min_h(0.0)
        .self_stretch()
        .scroll(ScrollSpec::default())
        .on_key(move |s: &mut S, event, tx| keys.key(s, event, tx))
        .child(col().w(link.tiles.width).gap(space.section).children(parts));
    if let Some(item) = state.current {
        list = list.active_descendant(state.tile(item));
    }
    list
}

fn tile<S: 'static>(
    link: &Link<S>,
    state: &CreateState,
    item: CreateItem,
    kit: &Kit,
    words: &TemplateWords,
) -> El {
    let layout = measures(kit);
    let (_, width) = link.tiles.fit(item);
    let large = large(item);
    let high = PICTURE[usize::from(large)];
    let style = caption(kit);
    let pad = layout.space.control;
    let key = state.tile(item);
    let name = item.name(&link.messages).to_owned();
    let size = [width - 2.0 * pad, high];
    let chosen = state.current == Some(item);
    let own = link.clone();
    let mut tile = col()
        .key(key.clone())
        .w(width)
        .min_h(
            layout
                .target
                .max(high + 2.0 * style.line_height + 3.0 * pad),
        )
        .padding(pad)
        .gap(pad)
        .items_center()
        .radius(layout.shape.control)
        .border(layout.shape.line, rune::Color::TRANSPARENT)
        .hover(kit.c.hover)
        .child(picture::picture(&key, item, size, kit, words))
        .child(
            text(name.clone())
                .font(style)
                .color(kit.c.text_base)
                .align(rune::Align::Center)
                .wrap()
                .w(size[0]),
        );
    if chosen {
        tile = tile
            .fill(kit.c.hover)
            .border(layout.shape.line, kit.c.icon_accent);
    }
    tile.role("option")
        .label(name)
        .focus_selected(chosen)
        .focusable(false)
        .preserve_focus_on_press(true)
        .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            own.pick(s, item, tx);
        }))
}
