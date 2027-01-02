//! The preview with its buttons, and the stage on which pages are drawn.

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{El, ScrollSpec, Tx, TxHandler, col, el, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, SegmentedControl};

use super::page::page;
use super::state::{PrintEvent, PrintState};
use crate::model::base::Id;
use crate::model::export::{PageSetup, Paper};
use crate::view::export::PictureStage;
use crate::view::messages::{Messages, PrintMessages, fill};
use crate::view::patterns::{FoldedLine, ToolChoice, ToolItem};
use crate::view::render::clipped;
use crate::view::tokens::{caption, measures, segments};

type Report<S> = Rc<dyn Fn(&mut S, PrintEvent, &mut Tx)>;

/// The pages of a document one at a time, with the choice of the paper and the button that prints.
/// It takes the size that its parent gives it.
#[must_use = "build gives the element"]
pub struct PrintView<S> {
    state: fn(&S) -> &PrintState,
    state_mut: fn(&mut S) -> &mut PrintState,
    report: Option<Report<S>>,
    papers: Vec<Paper>,
    paper: Option<Kit>,
}

impl<S: 'static> PrintView<S> {
    /// The view of the state that these functions find.
    pub fn new(
        state: fn(&S) -> &PrintState,
        state_mut: fn(&mut S) -> &mut PrintState,
    ) -> PrintView<S> {
        PrintView {
            state,
            state_mut,
            report: None,
            papers: vec![Paper::A4, Paper::A3, Paper::Letter],
            paper: None,
        }
    }

    /// Reports what happens. Without it nothing can be printed.
    pub fn on_event(mut self, f: impl Fn(&mut S, PrintEvent, &mut Tx) + 'static) -> Self {
        self.report = Some(Rc::new(f));
        self
    }

    /// The papers to choose from: A4, A3 and Letter unless set.
    pub fn papers(mut self, papers: &[Paper]) -> Self {
        self.papers = papers.to_vec();
        self
    }

    /// The look of the pages, for example with the fonts of the host. It should be a light one:
    /// paper is white, and dark grounds need much ink. Without it pages have Rune's neutral light
    /// look, with the texts of the `Kit` of the window.
    pub fn paper_kit(mut self, kit: Kit) -> Self {
        self.paper = Some(kit);
        self
    }

    /// The element. Adds the page that is being drawn to `layer`, which the host puts above the
    /// content of its window; nobody sees it there.
    pub fn build(self, s: &S, kit: &Kit, layer: &mut Vec<El>) -> El {
        let state = (self.state)(s);
        let messages = kit.ext::<PrintMessages>();
        let own = self.paper.clone();
        let paper = own.unwrap_or_else(|| {
            let light = Kit::neutral(false)
                .with_ext(messages.clone().into_owned())
                .with_ext(kit.ext::<Messages>().into_owned());
            #[cfg(feature = "planning-base")]
            let light = light.with_ext(kit.ext::<crate::view::messages::Locale>().into_owned());
            light
        });
        let root = col()
            .key(state.key.clone())
            .w_full()
            .h_full()
            .min_h(0.0)
            .role("group")
            .label(messages.preview.clone());
        let Ok(layout) = state.layout(&paper) else {
            let words = text(messages.too_long.clone())
                .readable(kit)
                .font(kit.ty.body)
                .color(kit.c.text_base);
            return root.child(col().padding(measures(kit).space.section).child(words));
        };
        let pages = layout.pages.len();
        if let Some(at) = state.drawn() {
            let (state_mut, report) = (self.state_mut, self.report.clone());
            let stage = PictureStage::new(move |s: &mut S| &mut state_mut(s).picture)
                .on_picture(move |s: &mut S, event, tx: &mut Tx| {
                    for event in state_mut(s).drew(event) {
                        if let Some(report) = &report {
                            report(s, event, tx);
                        }
                    }
                    tx.request_urgent_frame();
                })
                .build(&state.picture, &paper, |_| {
                    let key = format!("{}/drawn", state.key);
                    page(&paper, &key, &state.document, &state.setup(), &layout, at)
                });
            layer.extend(stage);
        }
        let shown = page(
            &paper,
            &format!("{}/page", state.key),
            &state.document,
            &state.setup(),
            &layout,
            state.shown(),
        );
        root.child(self.bar(state, (kit, layer), pages))
            .child(self.preview(state, kit, shown))
    }

    /// The page, made as small as the width of the room needs.
    fn preview(&self, state: &PrintState, kit: &Kit, shown: El) -> El {
        let layout = measures(kit);
        let edge = layout.space.group;
        let [width, height] = state.setup().points();
        let room = state.room - 2.0 * edge;
        let scale = if room > 0.0 {
            (room / width).min(1.0)
        } else {
            1.0
        };
        let state_mut = self.state_mut;
        let sheet = el()
            .size(width * scale, height * scale)
            .shrink_by(0.0)
            .child(shown.absolute(0.0, 0.0).origin(0.0, 0.0).scale(scale));
        let sheet = clipped(sheet, 0.0);
        let framed = el()
            .border(layout.shape.line, kit.c.border_base)
            .shrink_by(0.0)
            .child(sheet);
        col()
            .key(format!("{}/preview/{}", state.key, state.shown()))
            .grow(1.0)
            .w_full()
            .min_h(0.0)
            .fill(kit.c.layer_01)
            .on_layout_tx(move |s: &mut S, [_, _, width, _], tx| {
                let state = state_mut(s);
                if (state.room - width).abs() > 0.5 {
                    state.room = width;
                    tx.request_urgent_frame();
                }
            })
            .scroll(ScrollSpec::default())
            .items_center()
            .padding(edge)
            .child(framed)
    }

    fn setup(
        &self,
        change: impl Fn(&mut PageSetup, usize) + Clone + 'static,
    ) -> impl Fn(&mut S, usize, &mut Tx) + Clone + 'static {
        let (state_mut, report) = (self.state_mut, self.report.clone());
        move |s: &mut S, at, tx: &mut Tx| {
            let state = state_mut(s);
            let mut setup = state.setup();
            change(&mut setup, at);
            if setup == state.setup() {
                return;
            }
            let stopped = state.printing().is_some();
            state.set_setup(setup);
            if let Some(report) = &report {
                if stopped {
                    report(s, PrintEvent::Cancelled, tx);
                }
                report(s, PrintEvent::SetupChanged(setup), tx);
            }
        }
    }

    fn bar(&self, state: &PrintState, (kit, layer): (&Kit, &mut Vec<El>), pages: usize) -> El {
        let messages = kit.ext::<PrintMessages>();
        let key = |part: &str| format!("{}/{part}", state.key);
        let space = measures(kit).space;
        let setup = state.setup();
        let names: Vec<&str> = self.papers.iter().map(|p| p.name()).collect();
        let chosen = self.papers.iter().position(|p| *p == setup.paper);
        let papers = self.papers.clone();
        let mut paper = SegmentedControl::new(&names, chosen)
            .key(key("paper"))
            .label(messages.paper.clone())
            .fit()
            .on_pick(self.setup(move |setup, at| {
                if let Some(paper) = papers.get(at) {
                    setup.paper = *paper;
                }
            }));
        for (at, name) in names.iter().enumerate() {
            paper = paper.segment_key(at, key(&format!("paper/{name}")));
        }
        let width = rune::memo::layout_size(&state.key).map_or(0.0, |[w, _]| w);
        if width > 0.0 && width < measures(kit).size.touch * 12.0 {
            // While it prints, the paper stays as it is and the line needs the room.
            let more = state.printing().is_none();
            let more = more.then(|| self.folded(state, kit).beside(&state.tools, kit, layer));
            return row()
                .key(key("bar"))
                .w_full()
                .items_center()
                .justify_between()
                .gap(space.related)
                .pb(space.group)
                .child(self.turning(state, kit, pages))
                .children(more)
                .child(self.printing(state, kit, pages));
        }
        let ways = [&*messages.portrait, &*messages.landscape];
        let way = SegmentedControl::new(&ways, Some(usize::from(setup.landscape)))
            .key(key("orientation"))
            .segment_key(0, key("portrait"))
            .segment_key(1, key("landscape"))
            .label(messages.orientation.clone())
            .fit()
            .on_pick(self.setup(|setup, at| setup.landscape = at == 1))
            .build(&segments(kit));
        let mut choices = row()
            .key(key("choices"))
            .flex_wrap()
            .min_w(0.0)
            .shrink()
            .items_center()
            .gap(space.group);
        if names.len() > 1 {
            choices = choices.child(paper.build(&segments(kit)));
        }
        row()
            .key(key("bar"))
            .w_full()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(space.group)
            .pb(space.group)
            .child(choices.child(way))
            .child(self.turning(state, kit, pages))
            .child(self.printing(state, kit, pages))
    }

    /// The choices of the paper in a menu, for a narrow view.
    fn folded(&self, state: &PrintState, kit: &Kit) -> FoldedLine<S> {
        let messages = kit.ext::<PrintMessages>();
        let state_mut = self.state_mut;
        let line = FoldedLine::actions(&state.key, kit, move |s: &mut S| &mut state_mut(s).tools);
        let setup = state.setup();
        let papers = self.papers.iter();
        let choices =
            papers.map(|p| ToolChoice::of(Id::new(p.name()), p.name(), *p == setup.paper));
        let paper = ToolItem::menu(Id::new("paper"), messages.paper.clone(), choices).in_menu();
        let papers = self.papers.clone();
        let choose = self.setup(move |setup, at| {
            if let Some(paper) = papers.get(at) {
                setup.paper = *paper;
            }
        });
        let papers = self.papers.clone();
        let line = line.menu(paper, move |s, id, tx| {
            if let Some(at) = papers.iter().position(|p| p.name() == id.as_str()) {
                choose(s, at, tx);
            }
        });
        let ways = [
            ToolChoice::of(
                Id::new("portrait"),
                messages.portrait.clone(),
                !setup.landscape,
            ),
            ToolChoice::of(
                Id::new("landscape"),
                messages.landscape.clone(),
                setup.landscape,
            ),
        ];
        let name = messages.orientation.clone();
        let way = ToolItem::menu(Id::new("orientation"), name, ways).in_menu();
        let turn = self.setup(|setup, at| setup.landscape = at == 1);
        line.menu(way, move |s, id, tx| {
            turn(s, usize::from(id.as_str() == "landscape"), tx);
        })
    }

    /// The number of the page between the buttons to the ones before and after it.
    fn turning(&self, state: &PrintState, kit: &Kit, pages: usize) -> El {
        let messages = kit.ext::<PrintMessages>();
        let at = state.shown();
        let turn = |part: &str, sign: &str, name: &str, to: Option<usize>| {
            let state_mut = self.state_mut;
            let button = Button::new(sign)
                .control_size(ControlSize::Small)
                .press_on_return(true)
                .disabled(to.is_none());
            let button = button.on_press(TxHandler::new(move |s: &mut S, _| {
                if let Some(to) = to {
                    state_mut(s).show(to);
                }
            }));
            button
                .build(kit)
                .key(format!("{}/{part}", state.key))
                .label(name.to_owned())
        };
        let count = fill(
            &messages.page,
            &[
                ("number", &(at + 1).to_string()),
                ("count", &pages.to_string()),
            ],
        );
        let next = (at + 1 < pages).then_some(at + 2);
        row()
            .key(format!("{}/turning", state.key))
            .items_center()
            .gap(measures(kit).space.related)
            .child(turn(
                "previous",
                "‹",
                &messages.previous,
                (at > 0).then_some(at),
            ))
            .child(
                text(count)
                    .readable(kit)
                    .font(caption(kit))
                    .color(kit.c.text_muted)
                    .single_line()
                    .key(format!("{}/count", state.key))
                    .role("status"),
            )
            .child(turn("next", "›", &messages.next, next))
    }

    /// The button that prints, or how far the print is and the button that stops it.
    fn printing(&self, state: &PrintState, kit: &Kit, pages: usize) -> El {
        let messages = kit.ext::<PrintMessages>();
        let (state_mut, report) = (self.state_mut, self.report.clone());
        let Some(number) = state.printing() else {
            let press = TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                if let (Some(event), Some(report)) = (state_mut(s).print(), &report) {
                    report(s, event, tx);
                }
            });
            return Button::new(&messages.print)
                .control_size(ControlSize::Small)
                .variant(ButtonVariant::Contrast)
                .press_on_return(true)
                .disabled(self.report.is_none())
                .on_press(press)
                .build(kit)
                .key(format!("{}/print", state.key));
        };
        let words = fill(
            &messages.printing,
            &[
                ("number", &number.to_string()),
                ("count", &pages.to_string()),
            ],
        );
        let press = TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            if state_mut(s).cancel() == crate::model::base::Applied::Accepted
                && let Some(report) = &report
            {
                report(s, PrintEvent::Cancelled, tx);
            }
        });
        row()
            .key(format!("{}/running", state.key))
            .items_center()
            .gap(measures(kit).space.related)
            .child(
                text(words)
                    .readable(kit)
                    .font(caption(kit))
                    .color(kit.c.text_muted)
                    .single_line()
                    .role("status"),
            )
            .child(
                Button::new(&messages.cancel)
                    .control_size(ControlSize::Small)
                    .press_on_return(true)
                    .on_press(press)
                    .build(kit)
                    .key(format!("{}/cancel", state.key)),
            )
    }
}
