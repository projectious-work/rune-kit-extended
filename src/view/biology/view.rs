//! `NotationView`: the frame around a notation with tools, search, selection and keyboard.

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{
    El, GrowthSpec, Key, KeyEvent, LiveRegion, ScrollSpec, TextEdit, Tx, TxHandler, col, el, row,
    text,
};
use rune_kit::{Kit, TextInput};

use super::parts::{Base, Extent, Hold, Look, Parts, SIGN, Sheet, Spot, Step, Words};
use crate::model::base::{Id, Loadable, effort};
use crate::view::messages::fill;
use crate::view::patterns::{FoldedLine, loadable};
use crate::view::render::figures;
use crate::view::tokens::{caption, measures};

/// The most letters of a search.
const LETTERS: usize = 100;
/// The width of the search field, and the least height of the pane, in rows.
const SEARCH: f32 = 6.0;
const HEIGHT: f32 = 6.0;

/// What a user did in a [`NotationView`]. The state holds it already.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum NotationEvent<I> {
    /// Another residue, node or person is selected, or none.
    Selected(Option<I>),
    /// The notation is shown in another way: other colors, another form, a branch opened or closed.
    Changed,
}

type Get<S, N> = Rc<dyn Fn(&S) -> &N>;
type GetMut<S, N> = Rc<dyn Fn(&mut S) -> &mut N>;
type Report<S, N> = Rc<dyn Fn(&mut S, NotationEvent<<N as Parts>::Item>, &mut Tx)>;

/// What the handlers of one build share.
struct Hands<S, N: Parts> {
    get: Get<S, N>,
    get_mut: GetMut<S, N>,
    report: Option<Report<S, N>>,
}

impl<S, N: Parts> Clone for Hands<S, N> {
    fn clone(&self) -> Self {
        Hands {
            get: Rc::clone(&self.get),
            get_mut: Rc::clone(&self.get_mut),
            report: self.report.clone(),
        }
    }
}

fn pane_key(key: &str) -> String {
    format!("{key}/pane")
}

fn line_key(key: &str, line: usize) -> String {
    format!("{key}/line/{line}")
}

impl<S: 'static, N: Parts> Hands<S, N> {
    fn tell(&self, s: &mut S, event: NotationEvent<N::Item>, tx: &mut Tx) {
        if let Some(report) = &self.report {
            report(s, event, tx);
        }
    }

    /// Selects for the user, brings the item into view and says what it is.
    fn select(&self, s: &mut S, item: Option<N::Item>, kit: &Kit, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if state.chosen() == item {
            return;
        }
        state.choose(item);
        tx.instant();
        let look = Look::new(kit, state.base());
        let now = state.chosen();
        let said = match &now {
            Some(item) => state.say(item, &look),
            None => state.summary(&look),
        };
        self.show(s, kit, tx);
        tx.announce(said, LiveRegion::Polite);
        self.tell(s, NotationEvent::Selected(now), tx);
    }

    fn show(&self, s: &S, kit: &Kit, tx: &mut Tx) {
        let state = (self.get)(s);
        let Some(item) = state.chosen() else {
            return;
        };
        let (base, look) = (state.base(), Look::new(kit, state.base()));
        let target = match state.extent(&look) {
            Extent::Lines(..) => line_key(&base.key, state.line_of(&item, &look)),
            Extent::Whole(_) => format!("{}/item/{}", base.key, state.part(&item, &look)),
        };
        tx.scroll_center_unless_visible_in(pane_key(&base.key), target);
    }

    fn turn(&self, s: &mut S, tool: &str, kit: &Kit, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        let before = state.chosen();
        if !state.turn(tool) {
            return;
        }
        let now = state.chosen();
        tx.instant();
        self.show(s, kit, tx);
        self.tell(s, NotationEvent::Changed, tx);
        if now != before {
            self.tell(s, NotationEvent::Selected(now), tx);
        }
    }

    fn key(&self, s: &mut S, event: &KeyEvent, kit: &Kit, tx: &mut Tx) -> bool {
        let mods = event.mods;
        if mods.cmd || mods.ctrl || mods.alt || mods.shift {
            return false;
        }
        let state = (self.get_mut)(s);
        let before = state.chosen();
        if event.key == Key::Escape {
            self.select(s, None, kit, tx);
            return before.is_some();
        }
        let look = Look::new(kit, state.base());
        match state.key(&event.key, &look) {
            Some(Step::To(item)) => self.select(s, Some(item), kit, tx),
            Some(Step::Changed) => {
                let now = state.chosen();
                let said = now.as_ref().map(|item| state.say(item, &look));
                tx.instant();
                tx.announce(said.unwrap_or_default(), LiveRegion::Polite);
                self.tell(s, NotationEvent::Changed, tx);
                if now != before {
                    self.tell(s, NotationEvent::Selected(now), tx);
                }
            }
            None => return false,
        }
        true
    }

    /// Goes to the next place that the search finds, or to the one before.
    fn go(&self, s: &mut S, back: bool, kit: &Kit, tx: &mut Tx) {
        let state = (self.get)(s);
        let found = state.found();
        let count = found.len();
        if count == 0 {
            return;
        }
        let chosen = state.chosen();
        let at = found.iter().position(|item| Some(item) == chosen.as_ref());
        let next = match (at, back) {
            (None, false) => 0,
            (None, true) => count - 1,
            (Some(at), false) => (at + 1) % count,
            (Some(at), true) => (at + count - 1) % count,
        };
        self.select(s, Some(found[next].clone()), kit, tx);
    }
}

/// A notation of biology with its tools, a search where names or residues can be searched for, one
/// selection and what it is in words below. It takes the size that its parent gives it.
///
/// ```
/// use rune_kit_extended::model::biology::Alignment;
/// use rune_kit_extended::rune_kit::Kit;
/// use rune_kit_extended::view::biology::{AlignmentState, NotationView};
///
/// struct App {
///     globins: AlignmentState,
/// }
/// let globins = Alignment::parse(">human\nVLSPADKT\n>horse\nVLSAADKT\n")?;
/// let app = App { globins: AlignmentState::new("globins", globins) };
/// let element = NotationView::new("Globins", |a: &App| &a.globins, |a: &mut App| &mut a.globins)
///     .build(&app, &Kit::neutral(false));
/// # Ok::<(), rune_kit_extended::model::biology::NotationError>(())
/// ```
#[must_use = "build gives the element"]
pub struct NotationView<S, N: Parts> {
    label: String,
    hands: Hands<S, N>,
    data: Loadable<()>,
    toolbar: bool,
    still: bool,
}

impl<S: 'static, N: Parts> NotationView<S, N> {
    /// A view named `label` of the state that `get` and `get_mut` find: an `AlignmentState`, a
    /// `MembraneState`, a `PhylogenyState` or a `PedigreeState`.
    pub fn new(
        label: impl Into<String>,
        get: impl Fn(&S) -> &N + 'static,
        get_mut: impl Fn(&mut S) -> &mut N + 'static,
    ) -> NotationView<S, N> {
        NotationView {
            label: label.into(),
            hands: Hands {
                get: Rc::new(get),
                get_mut: Rc::new(get_mut),
                report: None,
            },
            data: Loadable::Ready(()),
            toolbar: true,
            still: false,
        }
    }

    /// Reports what the user did.
    pub fn on_event(
        mut self,
        f: impl Fn(&mut S, NotationEvent<N::Item>, &mut Tx) + 'static,
    ) -> Self {
        self.hands.report = Some(Rc::new(f));
        self
    }

    /// Whether the data is there; the view shows the preset for anything but `Ready`.
    pub fn data(mut self, data: Loadable<()>) -> Self {
        self.data = data;
        self
    }

    /// Whether the tools and the search stand above; on unless turned off. The keys work either way.
    pub fn toolbar(mut self, on: bool) -> Self {
        self.toolbar = on;
        self
    }

    /// Takes no input and builds every line, for a story, which has no host.
    #[cfg(feature = "stories")]
    pub(super) fn still(mut self) -> Self {
        self.still = true;
        self
    }

    /// The element. An open menu of its tools is part of it, which a page that scrolls may cut off;
    /// [`Self::build_in`] puts it above all.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let mut layer = Vec::new();
        let view = self.build_in(s, kit, &mut layer);
        view.children(layer)
    }

    /// Like [`Self::build`], with an open menu in `layer`, which the host draws last.
    pub fn build_in(self, s: &S, kit: &Kit, layer: &mut Vec<El>) -> El {
        let state = (self.hands.get)(s);
        let base = state.base();
        let layout = measures(kit);
        let root = col()
            .key(base.key.clone())
            .role("group")
            .label(self.label.clone())
            .grow(1.0)
            .self_stretch()
            .min_w(0.0)
            .min_h(layout.size.row * HEIGHT)
            .gap(layout.space.related);
        if !matches!(self.data, Loadable::Ready(())) {
            let place = format!("{}/state", base.key);
            return root.child(loadable(place, &self.data, kit, |()| col()));
        }
        let look = Look::new(kit, base);
        let head = self.toolbar.then(|| self.head(state, &look, layer));
        root.children(head)
            .child(self.pane(s, state, &look))
            .children(legend(state, &look))
            .child(self.foot(state, &look))
    }

    /// The search and the tools in one line, or in two where it is as narrow as a phone.
    fn head(&self, state: &N, look: &Look, layer: &mut Vec<El>) -> El {
        let (kit, layout) = (&look.kit, &look.layout);
        let base = state.base();
        let get_mut = Rc::clone(&self.hands.get_mut);
        let mut line = FoldedLine::actions(&base.key, kit, move |s: &mut S| {
            &mut get_mut(s).base_mut().tools
        });
        for item in state.tools(look) {
            let (hands, kit) = (self.hands.clone(), kit.clone());
            line = line.menu(item, move |s: &mut S, id: &Id, tx: &mut Tx| {
                hands.turn(s, id.as_str(), &kit, tx);
            });
        }
        #[cfg(feature = "stories")]
        if self.still {
            return line.still().build(&base.tools, kit, layer);
        }
        let Some(name) = state.search(look) else {
            return line.build(&base.tools, kit, layer);
        };
        let narrow = look.room[0] < layout.size.touch * 12.0;
        let search = self.search(state, name, narrow, look);
        if narrow {
            let line = line.build(&base.tools, kit, layer);
            return col()
                .self_stretch()
                .gap(layout.space.related)
                .child(search)
                .child(line);
        }
        row()
            .self_stretch()
            .min_w(0.0)
            .items_center()
            .gap(layout.space.group)
            .child(search)
            .child(line.beside(&base.tools, kit, layer))
    }

    fn search(&self, state: &N, name: &str, narrow: bool, look: &Look) -> El {
        let (kit, layout, base) = (&look.kit, &look.layout, state.base());
        let (edit, typed) = (Rc::clone(&self.hands.get_mut), self.hands.clone());
        let (keys, of) = (self.hands.clone(), kit.clone());
        let width = (!narrow).then_some(layout.size.row * SEARCH);
        let field = TextInput::new(&base.query)
            .label(name.to_owned())
            .placeholder(name.to_owned())
            .width(width)
            .on_edit(move |s: &mut S| &mut edit(s).base_mut().query)
            .on_change(move |s: &mut S, _: &mut Tx| {
                let state = (typed.get_mut)(s);
                shorten(&mut state.base_mut().query);
                state.searched();
            })
            .build(kit)
            .min_h(layout.target)
            .key(format!("{}/query", base.key))
            .on_key_preview(move |s: &mut S, event: &KeyEvent, tx| {
                let enter = event.key == Key::Enter;
                if enter {
                    keys.go(s, event.mods.shift, &of, tx);
                }
                enter
            });
        let field = if narrow { field.grow(1.0) } else { field };
        let line = row()
            .role("search")
            .items_center()
            .gap(layout.space.related)
            .padding(layout.ring())
            .child(field);
        if base.query.text.trim().is_empty() {
            return line;
        }
        let found = state.found();
        let chosen = state.chosen();
        let at = found.iter().position(|item| Some(item) == chosen.as_ref());
        let said = if found.is_empty() {
            look.words.found_nothing.clone()
        } else {
            let place = at.map_or(0, |at| at + 1).to_string();
            let count = found.len().to_string();
            fill(&look.words.found, &[("place", &place), ("count", &count)])
        };
        line.child(
            quiet(said, kit)
                .key(format!("{}/found", base.key))
                .role("status")
                .single_line(),
        )
    }

    /// The drawing, which scrolls where it has no room.
    fn pane(&self, s: &S, state: &N, look: &Look) -> El {
        let (kit, layout, base) = (&look.kit, &look.layout, state.base());
        let shape = layout.shape;
        let said = state.summary(look);
        let pane = col()
            .key(pane_key(&base.key))
            .role("listbox")
            .label(self.label.clone())
            .description(said)
            .grow(1.0)
            .min_h(0.0)
            .min_w(0.0)
            .self_stretch()
            .radius(shape.panel)
            .fill(look.ground())
            .padding(layout.space.related);
        let extent = state.extent(look);
        let draws = Drawer {
            hands: self.hands.clone(),
            look: Rc::new(look.clone()),
            still: self.still,
        };
        let pane = match extent {
            Extent::Whole([width, height]) => {
                let sheet = state.sheet(look, 0);
                let drawn = draws.sheet(&base.key, sheet, 0).size(width, height);
                // Small drawings stand in the middle; large ones begin at their edge.
                let middle = col()
                    .size(width.max(look.room[0]), height.max(look.room[1]))
                    .items_center()
                    .child(drawn);
                if self.still {
                    pane.child(middle)
                } else {
                    pane.scroll_xy().child(middle)
                }
            }
            Extent::Lines(count, height) => {
                let row = {
                    let draws = draws.clone();
                    move |s: &S, at: usize| {
                        let state = (draws.hands.get)(s);
                        let key = &state.base().key;
                        draws
                            .sheet(key, state.sheet(&draws.look, at), at)
                            .key(line_key(key, at))
                            .w_full()
                            .h(height)
                    }
                };
                if self.still {
                    pane.children((0..count).map(|at| row(s, at)))
                } else {
                    let key = base.key.clone();
                    let rows = col().w_full().growth(GrowthSpec::default()).virtual_rows(
                        count,
                        height,
                        move |_: &S, at| line_key(&key, at).into(),
                        row,
                    );
                    // Lines that go on below the edge fade there, above the legend.
                    pane.scroll(ScrollSpec::default())
                        .scroll_edge_fade(layout.space.section)
                        .child(rows)
                }
            }
        };
        if self.still {
            return pane;
        }
        let (keys, sizes, of) = (
            self.hands.clone(),
            Rc::clone(&self.hands.get_mut),
            kit.clone(),
        );
        let mut pane = pane
            .focusable(true)
            .focus_ring(layout.focus_width, 0.0, kit.c.border_focus)
            .on_key(move |s: &mut S, event, tx| keys.key(s, event, &of, tx))
            .on_layout_tx(move |s: &mut S, [_, _, width, height], tx| {
                let base: &mut Base = sizes(s).base_mut();
                if base.room.map(f32::to_bits) == [width, height].map(f32::to_bits) {
                    tx.live_only();
                } else {
                    base.room = [width, height];
                }
            });
        if let Some(item) = state.chosen() {
            pane = pane.active_descendant(format!("{}/item/{}", base.key, state.part(&item, look)));
        }
        pane
    }

    fn foot(&self, state: &N, look: &Look) -> El {
        let said = match state.chosen() {
            Some(item) => state.say(&item, look),
            None => state.summary(look),
        };
        let foot = text(effort::brief(said))
            .readable(&look.kit)
            .key(format!("{}/said", state.base().key))
            .wrap()
            .font(caption(&look.kit))
            .color(look.ink());
        // What is selected is announced by itself.
        if self.still {
            foot
        } else {
            foot.role("status")
        }
    }
}

fn quiet(words: String, kit: &Kit) -> El {
    text(words)
        .readable(kit)
        .font(caption(kit))
        .color(kit.c.text_muted)
}

/// Keeps the first letters of what was typed: a pasted book could stop the window.
fn shorten(edit: &mut TextEdit) {
    if let Some((end, _)) = edit.text.char_indices().nth(LETTERS) {
        let start = edit.text[..end].to_owned();
        edit.replace_text(start);
        edit.set_selection(end, end);
    }
}

fn legend<N: Parts>(state: &N, look: &Look) -> Option<El> {
    let entries = state.legend(look);
    let key = format!("{}/legend", state.base().key);
    let layout = &look.layout;
    let shown = entries.into_iter().enumerate().map(|(at, entry)| {
        let sign = el()
            .size(SIGN, SIGN)
            .child(figures(format!("{key}/{at}"), entry.figures))
            .a11y_hidden();
        row()
            .items_center()
            .gap(layout.space.control)
            .child(sign)
            .child(quiet(entry.name, &look.kit).single_line())
    });
    let shown: Vec<El> = shown.collect();
    (!shown.is_empty()).then(|| {
        row()
            .key(key)
            .self_stretch()
            .flex_wrap()
            .gap(layout.space.group)
            .children(shown)
    })
}

/// Makes elements of a [`Sheet`].
struct Drawer<S, N: Parts> {
    hands: Hands<S, N>,
    look: Rc<Look>,
    still: bool,
}

impl<S, N: Parts> Clone for Drawer<S, N> {
    fn clone(&self) -> Self {
        Drawer {
            hands: self.hands.clone(),
            look: Rc::clone(&self.look),
            still: self.still,
        }
    }
}

impl<S: 'static, N: Parts> Drawer<S, N> {
    fn sheet(&self, key: &str, sheet: Sheet<N::Item>, line: usize) -> El {
        let drawn = figures(format!("{key}/figures/{line}"), sheet.figures);
        // A text stands in the topmost thing that covers it, so that a press on it chooses that thing
        // and a drag selects the text.
        let mut inside: Vec<Vec<Words>> = sheet.spots.iter().map(|_| Vec::new()).collect();
        let mut free = Vec::new();
        for mut words in sheet.words {
            let [x, y, width, height] = words.at;
            let middle = [x + width / 2.0, y + height / 2.0];
            let over = sheet.spots.iter().rposition(|spot| {
                let [x, y, width, height] = spot.at;
                (x..x + width).contains(&middle[0]) && (y..y + height).contains(&middle[1])
            });
            match over.and_then(|at| Some((sheet.spots.get(at)?, inside.get_mut(at)?))) {
                Some((spot, of)) => {
                    words.at = [x - spot.at[0], y - spot.at[1], width, height];
                    of.push(words);
                }
                None => free.push(self::words(words)),
            }
        }
        let spots = sheet.spots.into_iter().zip(inside);
        let spots = spots.map(|(spot, words)| self.spot(key, spot, words));
        el().child(drawn)
            .children(free)
            .children(spots.collect::<Vec<_>>())
    }

    fn spot(&self, key: &str, spot: Spot<N::Item>, inside: Vec<Words>) -> El {
        let [x, y, width, height] = spot.at;
        let element = el()
            .key(format!("{key}/item/{}", spot.part))
            .absolute(x, y)
            .size(width, height)
            .role("option")
            .label(effort::brief(spot.name))
            .checked(spot.selected)
            .selection_group(true)
            .children(inside.into_iter().map(words).collect::<Vec<_>>());
        // The letters of a sequence are copied as it is written, without anything between them.
        let element = if spot.cell > 0.0 {
            element.selection_copy(|chosen| Some(chosen.texts().iter().map(|t| t.text()).collect()))
        } else {
            element
        };
        if self.still {
            return element;
        }
        let (hands, look, item) = (self.hands.clone(), Rc::clone(&self.look), spot.item);
        let press = move |s: &mut S, at: usize, tx: &mut Tx| {
            let state = (hands.get)(s);
            // The keys go on from what was pressed.
            tx.focus(pane_key(&state.base().key), false);
            let item = state.after(&item, at);
            let again = state.chosen().as_ref() == Some(&item);
            hands.select(s, (!again).then_some(item), &look.kit, tx);
        };
        let cell = spot.cell;
        element
            .focusable(false)
            .preserve_focus_on_press(true)
            .on_press(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                // In a sequence the place says which letter it is.
                let along = tx.press_point().filter(|_| cell > 0.0);
                let at = along.map_or(0, |point| (point.x / cell).max(0.0) as usize);
                press(s, at, tx);
            }))
    }
}

fn words(words: Words) -> El {
    let [x, y, width, height] = words.at;
    let holder = row()
        .absolute(x, y)
        .size(width, height)
        .items_center()
        .a11y_hidden();
    let holder = match words.hold {
        Hold::Left => holder,
        Hold::Middle => holder.justify_center(),
        Hold::Right => holder.justify_end(),
    };
    // Room for what rounding adds, so that no text is cut.
    holder.child(
        text(words.text)
            .readable_by(words.color)
            .font(words.font)
            .color(words.color)
            .single_line(),
    )
}
