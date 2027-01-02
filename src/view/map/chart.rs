//! `MapView`: the builder and the parts of a map.

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{Cursor, El, Tx, col, el, text};
use rune_kit::Kit;

use super::draw::{Look, circle, drawings};
use super::labels::labels;
use super::legend::legend;
use super::link::{Link, ZOOM};
use super::moving::PlaceMove;
use super::state::{MapEvent, MapState, Target};
use super::table::table;
use super::text::{Formats, Words, with};
use crate::model::base::Loadable;
use crate::model::plot::PlotInput;
use crate::view::charts::shared::{Bar, Tool, beside, card, grip, head, tool};
use crate::view::messages::{MapMessages, MoveMessages, fill};
use crate::view::patterns::loadable;
use crate::view::render::{Numbers, clipped, map_input};
use crate::view::tokens::{MapTokens, caption, measures};

/// The least height at which a map shows its toolbar and its legend.
const TOOLBAR: f32 = 160.0;
const LEGEND: f32 = 260.0;

/// A map of the host's [`MapState`] with legend, readout, table and keyboard. It takes the size its
/// parent gives it, so that parent needs a height.
///
/// ```
/// use rune_kit_extended::model::map::{MapExtent, MapShapes, MapSpec};
/// use rune_kit_extended::rune::{Cx, El};
/// use rune_kit_extended::rune_kit::Kit;
/// use rune_kit_extended::view::map::{MapState, MapView};
///
/// struct App {
///     sales: MapState,
/// }
///
/// fn view(app: &App, _: &mut Cx<App>) -> El {
///     MapView::new(|a: &App| &a.sales, |a: &mut App| &mut a.sales)
///         .format_value(|v| format!("{v} EUR"))
///         .build(app, &Kit::neutral(false))
/// }
///
/// let spec = MapSpec::new("Sales by country", MapShapes::world())
///     .extent(MapExtent::EUROPE)
///     .values("Sales", [("DE", 420.0), ("FR", 310.0), ("ES", 125.0)]);
/// let app = App { sales: MapState::new("sales", spec)? };
/// assert_eq!(app.sales.viewport().zoom, 1.0);
/// # let _ = view;
/// # Ok::<(), rune_kit_extended::model::map::MapError>(())
/// ```
#[must_use = "build gives the element"]
pub struct MapView<S> {
    link: Link<S>,
    data: Loadable<()>,
    title: bool,
    toolbar: bool,
    legend: bool,
    labels: bool,
    page: bool,
}

impl<S: 'static> MapView<S> {
    /// A map whose state `get` and `get_mut` find.
    pub fn new(get: fn(&S) -> &MapState, get_mut: fn(&mut S) -> &mut MapState) -> MapView<S> {
        MapView {
            link: Link {
                get,
                get_mut,
                emit: None,
                mover: None,
                formats: Formats::default(),
                row: 0.0,
                circle: [0.0, 0.0],
                messages: Rc::default(),
                moves: Rc::default(),
            },
            data: Loadable::Ready(()),
            title: true,
            toolbar: true,
            legend: true,
            labels: true,
            page: true,
        }
    }

    /// Whether the data are there; the map shows the preset for anything but `Ready`.
    pub fn data(mut self, data: Loadable<()>) -> Self {
        self.data = data;
        self
    }

    /// Whether the title stands above the map; on unless turned off.
    pub fn title(mut self, on: bool) -> Self {
        self.title = on;
        self
    }

    /// Whether the map has its buttons; on unless turned off. The keys work either way.
    pub fn toolbar(mut self, on: bool) -> Self {
        self.toolbar = on;
        self
    }

    /// Whether the legend stands below the map; on unless turned off.
    pub fn legend(mut self, on: bool) -> Self {
        self.legend = on;
        self
    }

    /// Whether names stand on the map where they fit; on unless turned off.
    pub fn labels(mut self, on: bool) -> Self {
        self.labels = on;
        self
    }

    /// Whether one finger that starts up or down scrolls the page around the map; on unless turned off.
    /// Off is for a map that fills its window: there one finger moves it in every direction. Two
    /// fingers always move and zoom the map, and a mouse always drags it.
    pub fn scrolls_page(mut self, on: bool) -> Self {
        self.page = on;
        self
    }

    /// Writes the values of regions in the host's way.
    pub fn format_value(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
        self.link.formats.value = Some(Rc::new(f));
        self
    }

    /// Writes the values of places in the host's way.
    pub fn format_place(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
        self.link.formats.place = Some(Rc::new(f));
        self
    }

    /// Writes the values of connections in the host's way.
    pub fn format_link(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
        self.link.formats.link = Some(Rc::new(f));
        self
    }

    /// Reports each completed action.
    pub fn on_event(mut self, f: impl Fn(&mut S, MapEvent, &mut Tx) + 'static) -> Self {
        self.link.emit = Some(Rc::new(f));
        self
    }

    /// Lets the user move the places, and asks for each that they moved (`value-dragging`): with the
    /// mouse at the place, with a finger at the handle of the selected one, and with Alt and the
    /// arrow keys. The map shows where a place on its way would be; afterwards it shows what the
    /// host has put into the state, so a host that refuses does nothing.
    pub fn on_move(mut self, f: impl Fn(&mut S, PlaceMove, &mut Tx) + 'static) -> Self {
        self.link.mover = Some(Rc::new(f));
        self
    }

    /// How the state is reached.
    #[cfg(feature = "marks")]
    #[allow(clippy::type_complexity)] // Two functions, as the host gave them.
    pub(super) fn ways(&self) -> (fn(&S) -> &MapState, fn(&mut S) -> &mut MapState) {
        (self.link.get, self.link.get_mut)
    }

    /// The element.
    pub fn build(self, s: &S, kit: &Kit) -> El {
        let state = (self.link.get)(s);
        self.element(state, kit, true)
    }

    fn element(mut self, state: &MapState, kit: &Kit, live: bool) -> El {
        self.link.formats.numbers = Numbers::of(kit);
        self.link.row = measures(kit).size.row;
        self.link.circle = circle(kit);
        self.link.messages = Rc::new(kit.ext::<MapMessages>().into_owned());
        self.link.moves = Rc::new(kit.ext::<MoveMessages>().into_owned());
        let key = state.key.clone();
        let get_mut = self.link.get_mut;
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
                get_mut(s).size = [width, height];
            });
        }
        if !matches!(self.data, Loadable::Ready(())) {
            let preset = loadable(format!("{key}/state"), &self.data, kit, |()| el());
            return root.child(preset.grow(1.0).self_stretch());
        }
        let height = state.size[1];
        // Before the first layout nothing is known, and everything is shown.
        let room = |least: f32| height <= 0.0 || height >= least;
        with(state, &self.link.formats, kit, |words| {
            let title = self.title.then(|| state.spec().title());
            let tools = (self.toolbar && room(TOOLBAR)).then(|| self.toolbox(state, kit, live));
            let mut children: Vec<El> = head(kit, &key, state.size[0], title, tools);
            children.push(self.plot_box(state, words, kit, live));
            if !state.shows_table() && room(LEGEND) {
                children.extend(self.legend.then(|| legend(state, words, kit)).flatten());
                children.extend(note(state, words, kit));
            }
            root.children(children)
        })
    }

    fn toolbox(&self, state: &MapState, kit: &Kit, live: bool) -> Bar {
        let key = state.key.as_str();
        let table = state.shows_table();
        let button = |which, disabled, pressed, act: fn(&Link<S>, &mut S, &mut Tx)| {
            let link = self.link.clone();
            tool(
                kit,
                key,
                which,
                [live, disabled],
                pressed,
                move |s: &mut S, tx| {
                    act(&link, s, tx);
                },
            )
        };
        let zoom = state.frame.camera.zoom;
        let mut buttons = vec![
            button(
                Tool::ZoomIn,
                table || zoom >= state.frame.most(),
                None,
                |l, s, tx| {
                    l.zoom(s, ZOOM, tx);
                },
            ),
            button(Tool::ZoomOut, table || zoom <= 1.0, None, |l, s, tx| {
                l.zoom(s, 1.0 / ZOOM, tx);
            }),
            button(
                Tool::All,
                table || state.frame.is_home(),
                None,
                |l, s, tx| {
                    l.show_all(s, tx);
                },
            ),
            button(Tool::Table, false, Some(table), |l, s, tx| {
                l.toggle_table(s, tx)
            }),
        ];
        let kept = buttons.split_off(3);
        let get_mut = self.link.get_mut;
        Bar::new(kept).folding(buttons, state.tools, live, move |s: &mut S| {
            let state = get_mut(s);
            state.tools = !state.tools;
        })
    }

    /// The one tab stop of the map: the map with what lies on it, or the table.
    fn plot_box(&self, state: &MapState, words: &Words<'_>, kit: &Kit, live: bool) -> El {
        let layout = measures(kit);
        let shows_table = state.shows_table();
        let moves = live && self.link.mover.is_some() && !state.places.is_empty();
        let summary = match moves {
            true => format!("{} {}", words.summary(), self.link.moves.places),
            false => words.summary(),
        };
        let mut place = col()
            .key(format!("{}/plot", state.key))
            .grow(1.0)
            .self_stretch()
            .min_w(0.0)
            .min_h(0.0)
            .padding(layout.ring())
            .focusable(true)
            .focus_ring(layout.focus_width, -layout.focus_width, kit.c.border_focus)
            .role(if shows_table { "group" } else { "application" })
            .label(state.spec().title().to_owned())
            .description(summary);
        if live {
            let link = self.link.clone();
            let get_mut = self.link.get_mut;
            place = place
                .on_key(move |s: &mut S, event, tx| link.key(s, event, tx))
                .on_layout_tx(move |s: &mut S, [_, _, width, height], _| {
                    get_mut(s).plot_box = [width, height];
                });
        }
        if shows_table {
            return place.child(table(&self.link, words, kit));
        }
        let look = Look::of(state, kit);
        let pointer = state.pointer.filter(|_| !state.is_dragged());
        let [most, plain] = look.circle;
        let hovered = pointer.and_then(|at| state.under(at, most, plain));
        let mut surface = col()
            .key(format!("{}/surface", state.key))
            .grow(1.0)
            .self_stretch()
            .min_w(0.0)
            .min_h(0.0)
            .a11y_hidden();
        if state.layout.edge.is_none() {
            surface = surface.fill(kit.ext::<MapTokens>().sea);
        }
        if live {
            let (link, slide) = (self.link.clone(), self.link.clone());
            let input = move |s: &mut S, input: PlotInput, finger, tx: &mut Tx| {
                link.input(s, input, finger, tx);
            };
            let slide = move |s: &mut S, by, tx: &mut Tx| slide.slide(s, by, tx);
            // A finger that rests here tells the values (`TCH-010`), also on a text.
            surface = surface.selection_enabled(!kit.touch_controls());
            surface = map_input(surface, state.key.clone(), self.page, input, slide);
        }
        if moves {
            let cursor = match hovered {
                _ if state.carried.is_some() => Some(Cursor::Grabbing),
                Some(Target::Place(_)) => Some(Cursor::Grab),
                _ => None,
            };
            surface = cursor
                .into_iter()
                .fold(surface, |surface, cursor| surface.cursor(cursor));
        }
        surface = surface.children(drawings(state, &look, hovered, moves));
        if self.labels {
            surface = surface.children(labels(state, &look, words, kit));
        }
        let told = match (pointer, hovered) {
            (Some(at), Some(target)) => Some((at, target)),
            (Some(_), None) => None,
            (None, _) => state.current().and_then(|t| Some((state.anchor(t)?, t))),
        };
        // Nothing is read out for an item that was moved out of view.
        let [width, height] = state.frame.size;
        let told = told.filter(|([x, y], _)| {
            (0.0..=width).contains(x) && (0.0..=height).contains(y) && !state.is_dragged()
        });
        let carried = state.carried.zip(state.carried_to()).map(|(carried, at)| {
            let lines = vec![(None, self.link.degrees(carried.to))];
            (at, Target::Place(carried.place), lines)
        });
        let told = told.map(|(at, target)| {
            let lines = words.line(target).map(|line| (None, line));
            (at, target, lines.into_iter().collect())
        });
        let grip = (moves && state.finger)
            .then(|| self.grip(state, kit))
            .flatten();
        let readout = carried.or(told).map(|(at, target, lines)| {
            card(kit, &state.key, words.name(target), lines, |size| {
                beside(state.plot_box, [layout.ring(); 2], kit, at, size)
            })
        });
        clipped(place, 0.0)
            .child(clipped(surface, layout.shape.panel))
            .children(grip)
            .children(readout)
    }

    /// What a finger pulls at the selected place.
    fn grip(&self, state: &MapState, kit: &Kit) -> Option<El> {
        // Under way the handle stays under the finger that it follows.
        let at = state.handle()?;
        let (pulls, taps) = (self.link.clone(), self.link.clone());
        Some(grip(
            kit,
            &state.key,
            ([measures(kit).ring(); 2], at),
            move |s: &mut S, pull, tx| pulls.pull(s, pull, tx),
            move |s: &mut S, at, tx| taps.click(s, at, tx),
        ))
    }
}

/// What the map does not show, in words.
fn note(state: &MapState, words: &Words<'_>, kit: &Kit) -> Option<El> {
    let off = state.rows.len() - state.walk().len();
    let said = fill(&words.messages.off_map, &[("count", &off.to_string())]);
    (off > 0).then(|| {
        text(said)
            .readable(kit)
            .key(format!("{}/note", state.key))
            .font(caption(kit))
            .color(kit.c.text_muted)
            .self_stretch()
    })
}

/// A map without handlers, for the stories, whose host has no state.
#[cfg(feature = "stories")]
pub(super) fn picture(state: &MapState, kit: &Kit) -> El {
    MapView::<MapState>::new(|s| s, |s| s).element(state, kit, false)
}
