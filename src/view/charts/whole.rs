//! What the charts of items that are always shown whole have in common: the donut, the slope chart
//! and the calendar. Each has one tab stop, a current item, a readout, a table and the key T.

use std::rc::Rc;

use rune::{El, Key, KeyEvent, LiveRegion, Tx, col, el};
use rune_kit::Kit;

use super::chart::{TITLE, TOOLBAR};
use super::head::{Bar, Tool, head, tool};
use super::parts::{Line, card};
use super::table::{data_row, frame, header_row};
use crate::model::base::Loadable;
use crate::model::plot::PlotInput;
use crate::view::patterns::loadable;
use crate::view::render::{clipped, listening};
use crate::view::tokens::measures;

/// What every such chart keeps beside its data.
#[derive(Clone, Debug)]
pub(super) struct Frame {
    pub(super) key: String,
    pub(super) title: String,
    table_shown: bool,
    pub(super) current: Option<usize>,
    /// What is under the pointer.
    pub(super) hovered: Option<usize>,
    pressed: Option<usize>,
    /// The size of the chart, and of the area that it draws in, as last laid out.
    size: [f32; 2],
    pub(super) area: [f32; 2],
    /// The least height of what a finger or pointer hits, of the last input.
    pub(super) target: f32,
}

impl Frame {
    pub(super) fn new(key: String, title: String) -> Frame {
        Frame {
            key,
            title,
            table_shown: false,
            current: None,
            hovered: None,
            pressed: None,
            size: [0.0, 0.0],
            area: [0.0, 0.0],
            target: 0.0,
        }
    }

    /// Whether the table takes the place of the drawing.
    pub(super) fn shows_table(&self) -> bool {
        self.table_shown
    }

    pub(super) fn set_table(&mut self, on: bool) {
        self.table_shown = on;
        self.hovered = None;
    }

    /// The item that the readout is about: the pointer wins.
    pub(super) fn told(&self) -> Option<usize> {
        self.hovered.or(self.current)
    }

    /// Lets go of items that new data do not have.
    pub(super) fn renew(&mut self, current: Option<usize>) {
        self.current = current;
        self.hovered = None;
        self.pressed = None;
    }

    #[cfg(feature = "stories")]
    pub(super) fn sized(&mut self, area: [f32; 2]) {
        self.area = area;
    }
}

/// What a kind of chart says and draws. `at` is the position of an item.
pub(super) trait Whole: 'static {
    fn frame(&self) -> &Frame;
    fn frame_mut(&mut self) -> &mut Frame;
    /// The item at a place of the area.
    fn under(&self, at: [f32; 2]) -> Option<usize>;
    /// Where a key goes from the current item; `None` for a key that is not of the chart.
    fn step(&self, from: Option<usize>, key: &Key) -> Option<usize>;
    /// The description of the chart.
    fn summary(&self, kit: &Kit) -> String;
    /// What is said about an item.
    fn said(&self, at: usize, kit: &Kit) -> String;
    /// The title and the lines of the readout of an item, and where it points.
    fn readout(&self, at: usize, kit: &Kit) -> Option<(String, Vec<Line>, [f32; 2])>;
    /// The drawing, whose children stand at places of the area.
    fn drawing(&self, kit: &Kit) -> Vec<El>;
    /// What stands above the drawing, such as a legend.
    fn above(&self, _: &Kit) -> Option<El> {
        None
    }
    /// The headers of the table and the number of its rows.
    fn table(&self, kit: &Kit) -> (Vec<String>, usize);
    fn row(&self, at: usize, kit: &Kit) -> Vec<String>;
}

/// What the user did, with the position of an item.
pub(super) enum Did {
    Chose(usize),
    ToggledTable(bool),
}

type Handler<S> = Rc<dyn Fn(&mut S, Did, &mut Tx)>;

/// The builder of such a chart, which the public ones wrap.
pub(super) struct WholeView<S, T> {
    pub(super) get: Rc<dyn Fn(&S) -> &T>,
    pub(super) get_mut: Rc<dyn Fn(&mut S) -> &mut T>,
    pub(super) emit: Option<Handler<S>>,
    pub(super) data: Loadable<()>,
    pub(super) toolbar: bool,
    pub(super) title: bool,
}

impl<S, T> Clone for WholeView<S, T> {
    fn clone(&self) -> Self {
        WholeView {
            get: Rc::clone(&self.get),
            get_mut: Rc::clone(&self.get_mut),
            emit: self.emit.clone(),
            data: self.data.clone(),
            toolbar: self.toolbar,
            title: self.title,
        }
    }
}

impl<S: 'static, T: Whole> WholeView<S, T> {
    pub(super) fn new(get: fn(&S) -> &T, get_mut: fn(&mut S) -> &mut T) -> WholeView<S, T> {
        WholeView::found(Rc::new(get), Rc::new(get_mut))
    }

    /// A chart whose state the closures find, such as one inside another state.
    pub(super) fn found(
        get: Rc<dyn Fn(&S) -> &T>,
        get_mut: Rc<dyn Fn(&mut S) -> &mut T>,
    ) -> WholeView<S, T> {
        WholeView {
            get,
            get_mut,
            emit: None,
            data: Loadable::Ready(()),
            toolbar: true,
            title: true,
        }
    }

    fn send(&self, s: &mut S, did: Did, tx: &mut Tx) {
        if let Some(emit) = &self.emit {
            emit(s, did, tx);
        }
    }

    fn input(&self, s: &mut S, input: PlotInput, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        match input {
            PlotInput::Resize { width, height, .. } => state.frame_mut().area = [width, height],
            PlotInput::Hover { at } => {
                let under = at.and_then(|at| state.under(at));
                state.frame_mut().hovered = under;
            }
            PlotInput::Press { at } => {
                let under = state.under(at);
                let frame = state.frame_mut();
                frame.hovered = None;
                frame.pressed = under;
                frame.current = under.or(frame.current);
                tx.focus(format!("{}/plot", frame.key), false);
            }
            PlotInput::Release { at } => {
                let under = state.under(at);
                let pressed = state.frame_mut().pressed.take();
                if let Some(item) = under.filter(|_| under == pressed) {
                    self.send(s, Did::Chose(item), tx);
                }
            }
            PlotInput::Cancel => state.frame_mut().pressed = None,
            // The chart is always shown whole.
            _ => {}
        }
    }

    fn toggle_table(&self, s: &mut S, tx: &mut Tx) {
        let frame = (self.get_mut)(s).frame_mut();
        let on = !frame.table_shown;
        frame.set_table(on);
        self.send(s, Did::ToggledTable(on), tx);
    }

    fn table_key(&self, s: &mut S, key: &Key, row: f32, tx: &mut Tx) -> bool {
        let rows = format!("{}/table/rows", (self.get)(s).frame().key);
        match key {
            Key::Up => tx.scroll_by_f64(rows, None, Some(-f64::from(row))),
            Key::Down => tx.scroll_by_f64(rows, None, Some(f64::from(row))),
            Key::PageUp => tx.scroll_page(rows, -1),
            Key::PageDown => tx.scroll_page(rows, 1),
            Key::Home => tx.scroll_to(rows, 0.0, 0.0),
            Key::End => tx.scroll_to(rows, 0.0, f32::MAX),
            _ => return false,
        }
        true
    }

    /// The keys of the chart. `true` keeps the key from what is around it.
    fn key(&self, s: &mut S, event: &KeyEvent, kit: &Kit, tx: &mut Tx) -> bool {
        let mods = event.mods;
        if mods.cmd || mods.ctrl || mods.alt {
            return false;
        }
        if let Key::Text(c) = &event.key
            && c.eq_ignore_ascii_case("t")
        {
            self.toggle_table(s, tx);
            return true;
        }
        let state = (self.get_mut)(s);
        if state.frame().table_shown {
            return self.table_key(s, &event.key, measures(kit).size.row, tx);
        }
        let from = state.frame().current;
        match &event.key {
            Key::Enter => {
                if let Some(at) = from {
                    self.send(s, Did::Chose(at), tx);
                }
                true
            }
            // Without anything to clear the key belongs to what is around the chart.
            Key::Escape => state.frame_mut().current.take().is_some(),
            key => {
                let Some(next) = state.step(from, key) else {
                    return false;
                };
                let frame = state.frame_mut();
                frame.hovered = None;
                frame.current = Some(next);
                tx.announce(state.said(next, kit), LiveRegion::Polite);
                true
            }
        }
    }

    pub(super) fn build(&self, s: &S, kit: &Kit) -> El {
        self.element((self.get)(s), kit, true)
    }

    pub(super) fn element(&self, state: &T, kit: &Kit, live: bool) -> El {
        let frame = state.frame();
        let key = frame.key.clone();
        let get_mut = Rc::clone(&self.get_mut);
        let mut root = col()
            .key(key.clone())
            .grow(1.0)
            .self_stretch()
            .min_w(0.0)
            .min_h(0.0)
            .gap(measures(kit).space.related);
        root = clipped(root, 0.0);
        if live {
            root = root.on_layout_tx(move |s: &mut S, [_, _, width, height], _| {
                get_mut(s).frame_mut().size = [width, height];
            });
        }
        if !matches!(self.data, Loadable::Ready(())) {
            let preset = loadable(format!("{key}/state"), &self.data, kit, |()| el());
            return root.child(preset.grow(1.0).self_stretch());
        }
        let [width, height] = frame.size;
        // Before the first layout nothing is known, and everything is shown.
        let room = |least: f32| width <= 0.0 || (width >= least && height >= least);
        let buttons = (self.toolbar && room(TOOLBAR)).then(|| {
            let show = self.clone();
            let press = move |s: &mut S, tx: &mut Tx| show.toggle_table(s, tx);
            let table = tool(
                kit,
                &key,
                Tool::Table,
                [live, false],
                Some(frame.table_shown),
                press,
            );
            Bar::new(vec![table])
        });
        let title = (self.title && room(TITLE)).then_some(frame.title.as_str());
        let mut children: Vec<El> = head(kit, &key, width, title, buttons);
        if !frame.table_shown && room(TOOLBAR) {
            children.extend(state.above(kit));
        }
        children.push(self.plot_box(state, kit, live));
        root.children(children)
    }

    /// The one tab stop of the chart: the drawing with the readout on it, or the table.
    fn plot_box(&self, state: &T, kit: &Kit, live: bool) -> El {
        let frame = state.frame();
        let layout = measures(kit);
        let mut place = col()
            .key(format!("{}/plot", frame.key))
            .grow(1.0)
            .self_stretch()
            .min_w(0.0)
            .min_h(0.0)
            .padding(layout.ring())
            .focusable(true)
            .focus_ring(layout.focus_width, -layout.focus_width, kit.c.border_focus)
            // Arrow keys are the chart's own; around a table they are not.
            .role(if frame.table_shown {
                "group"
            } else {
                "application"
            })
            .label(frame.title.clone())
            .description(state.summary(kit));
        if live {
            let (keys, of) = (self.clone(), kit.clone());
            place = place.on_key(move |s: &mut S, event, tx| keys.key(s, event, &of, tx));
        }
        if frame.table_shown {
            return place.child(self.table(state, kit));
        }
        let mut area = el()
            .key(format!("{}/area", frame.key))
            .grow(1.0)
            .self_stretch()
            .min_w(0.0)
            .min_h(0.0)
            .a11y_hidden();
        if live {
            let link = self.clone();
            let target = layout.target;
            // A finger that rests here tells the values (`TCH-010`), also on a text.
            area = area.selection_enabled(!kit.touch_controls());
            area = listening(area, move |s: &mut S, input, tx| {
                (link.get_mut)(s).frame_mut().target = target;
                link.input(s, input, tx);
            });
        }
        let drawn = frame.area[0] > 0.0 && frame.area[1] > 0.0;
        if drawn {
            area = area.children(state.drawing(kit));
        }
        let told = frame.told().filter(|_| drawn);
        let told = told.and_then(|at| state.readout(at, kit));
        let readout = told.map(|(title, lines, at)| {
            card(kit, &frame.key, title, lines, |size| {
                beside(frame.area, layout.ring(), layout.space.group, at, size)
            })
        });
        clipped(place, 0.0).child(area).children(readout)
    }

    fn table(&self, state: &T, kit: &Kit) -> El {
        let frame_of = state.frame();
        let (titles, count) = state.table(kit);
        let (get, row, of) = (Rc::clone(&self.get), measures(kit).size.row, kit.clone());
        frame(
            &frame_of.key,
            frame_of.title.clone(),
            header_row(kit, &frame_of.key, titles),
            count,
            row,
            move |s: &S, at| {
                let state = get(s);
                let cells = state.row(at, &of).into_iter().map(|t| (t.clone(), t));
                data_row(&of, &state.frame().key, at, row, cells.collect())
            },
        )
    }
}

/// Where a readout of `size` goes: right of the place, else left of it, never beyond the area.
fn beside([wide, high]: [f32; 2], ring: f32, apart: f32, at: [f32; 2], size: [f32; 2]) -> [f32; 2] {
    let x = if at[0] + apart + size[0] <= wide {
        at[0] + apart
    } else if at[0] - apart - size[0] >= 0.0 {
        at[0] - apart - size[0]
    } else {
        (wide - size[0]).max(0.0)
    };
    let y = (at[1] - size[1] / 2.0).min(high - size[1]).max(0.0);
    [ring + x, ring + y]
}

/// The next item of `count` in one line, for the keys that go along it.
pub(super) fn along(from: Option<usize>, count: usize, key: &Key) -> Option<usize> {
    let last = count.checked_sub(1)?;
    Some(match (key, from) {
        (Key::Home, _) | (Key::Right | Key::Down, None) => 0,
        (Key::End, _) | (Key::Left | Key::Up, None) => last,
        (Key::Right | Key::Down, Some(at)) => (at + 1).min(last),
        (Key::Left | Key::Up, Some(at)) => at.saturating_sub(1),
        _ => return None,
    })
}
