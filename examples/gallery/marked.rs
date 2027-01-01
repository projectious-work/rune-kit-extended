//! The page `marks`: points, circles, lines and highlights with words on a page, a chart and any
//! other content (`marks@v1`). The gallery is the host: it keeps the marks of each in memory.

use rune::{El, col, text};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::chart::{AxisKind, AxisSpec, ChartSpec, Mark as Line, Series};
use rune_kit_extended::model::marks::{
    Mark, MarkAnchor, MarkBook, MarkKind, MarkNote, MarkSpot, MarkWords,
};
use rune_kit_extended::model::plot::Sample;
use rune_kit_extended::model::time::Instant;
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{ChartState, ChartView};
use rune_kit_extended::view::marks::{ChartMarks, MarkEvent, MarkLayer, MarksState, PageMarks};
use rune_kit_extended::view::viewers::{PageView, PageViewState};

use super::patterns::button;
use super::viewers::{Leaf, choice};
use super::{Gallery, layout, space};

/// What can be marked here: its key and its name.
const THINGS: [(&str, &str); 3] = [
    ("page", "Document"),
    ("chart", "Chart"),
    ("note", "Any content"),
];
const PAGE: usize = 0;
const CHART: usize = 1;

/// Who marks in the gallery, and when the marks at the start were made.
const ME: &str = "You";
const WHEN: &str = "2027-01-04T09:12:00Z";

/// Visitors of the library in a year, for each month.
const VISITORS: [f64; 12] = [
    412.0, 438.0, 455.0, 431.0, 420.0, 388.0, 196.0, 342.0, 467.0, 489.0, 502.0, 398.0,
];

/// The plain note, and the line that comes to it later, when the one about the tent is gone.
const LINES: [&str; 5] = [
    "Plan for the summer fair",
    "The fair opens on 4 July at ten.",
    "We need eight tables from the parish hall.",
    "The band plays in the small tent.",
    "The entrance is free.",
];
const ADDED: &str = "We expect about 300 guests, and twice as many if the sun shines.";

/// The state of the page.
pub struct Marked {
    shown: usize,
    marks: [MarksState; 3],
    leaf: Leaf,
    pages: PageViewState,
    chart: ChartState,
    /// Whether the plain note is the later one.
    changed: bool,
}

impl Marked {
    pub fn new() -> Marked {
        // The file of the page is part of the gallery.
        let leaf = Leaf::prices().unwrap_or_else(|| unreachable!());
        let text = leaf.text();
        let marks = [
            vec![
                made(
                    1,
                    MarkKind::Circle,
                    words(MarkAnchor::Page(0), &text, "16,744.49"),
                )
                .noted(note("Ada Lind", "This is within the budget.")),
                made(
                    2,
                    MarkKind::Underline,
                    words(MarkAnchor::Page(0), &text, "The attic stays as it is"),
                )
                .noted(note(
                    "Ben Okafor",
                    "Can they insulate it for an extra price?",
                )),
                made(
                    3,
                    MarkKind::Highlight,
                    words(MarkAnchor::Page(0), &text, "Clay tiles, natural red"),
                )
                .tinted(1),
            ],
            vec![
                made(1, MarkKind::Pin, value(6))
                    .noted(note("Ada Lind", "The library was closed for two weeks.")),
                made(
                    2,
                    MarkKind::Circle,
                    value(10).area([-0.6, -40.0, 1.2, 80.0]),
                )
                .noted(note("Ben Okafor", "The best month so far.")),
            ],
            vec![
                made(
                    1,
                    MarkKind::Highlight,
                    words(line(2), LINES[2], "eight tables"),
                )
                .noted(note("Ada Lind", "The parish hall has only six.")),
                made(
                    2,
                    MarkKind::Underline,
                    words(line(3), LINES[3], "the small tent"),
                )
                .noted(note("Ben Okafor", "It is torn.")),
            ],
        ];
        let mut n = 0;
        let marks = marks.map(|marks| {
            let mut state = MarksState::new(format!("marks/{}", THINGS[n].0));
            n += 1;
            state.set_user(Id::new("me"), ME);
            state.set_now(Instant::parse(WHEN));
            state.set_marks(MarkBook::of(marks).unwrap_or_else(|_| unreachable!()));
            state
        });
        Marked {
            shown: PAGE,
            marks,
            pages: leaf.open().unwrap_or_else(|| unreachable!()),
            leaf,
            chart: ChartState::new("marks/chart/view", visitors())
                .unwrap_or_else(|_| unreachable!()),
            changed: false,
        }
    }

    fn event(&mut self, event: MarkEvent) {
        // The layer has made the change already; this host keeps nothing else.
        if let MarkEvent::Change { request, .. } = event {
            let _ = self.marks[self.shown].done(request);
        }
    }
}

fn made(n: u32, kind: MarkKind, spot: MarkSpot) -> Mark {
    Mark::new(Id::new(format!("start-{n}")), kind, spot).labelled(n.to_string())
}

fn note(who: &str, text: &str) -> MarkNote {
    let note = MarkNote::new(Id::new("first"), Id::new(who), who, text);
    match Instant::parse(WHEN) {
        Some(when) => note.at(when),
        None => note,
    }
}

/// The place of some words in the text of a thing.
fn words(anchor: MarkAnchor, text: &str, quote: &str) -> MarkSpot {
    let spot = MarkSpot::new(anchor).reading(quote);
    let from = text.find(quote).unwrap_or_else(|| unreachable!());
    match MarkWords::new(text, from..from + quote.len()) {
        Some(words) => spot.words(words),
        None => spot,
    }
}

fn line(n: usize) -> MarkAnchor {
    MarkAnchor::Element(format!("marks/note/line/{n}"))
}

fn value(month: usize) -> MarkSpot {
    MarkSpot::new(MarkAnchor::Value {
        series: Id::new("visitors"),
        at: month as f64 + 1.0,
    })
}

fn visitors() -> ChartSpec {
    let samples = VISITORS.iter().enumerate();
    let samples = samples.map(|(n, y)| Sample {
        x: n as f64 + 1.0,
        y: Some(*y),
    });
    let line = Series::new(
        Id::new("visitors"),
        "Visitors",
        Line::Line,
        samples.collect::<Vec<_>>(),
    );
    ChartSpec::new(
        "Visitors of the library",
        AxisSpec::new("Month", AxisKind::Linear),
        AxisSpec::new("Visitors", AxisKind::Linear),
    )
    .series(line)
}

/// A note of plain texts, which knows nothing of marks.
fn plain(k: &Kit, changed: bool) -> El {
    let line = |n: usize, words: &str| {
        let font = if n == 0 { k.ty.body_medium } else { k.ty.body };
        text(words.to_owned())
            .key(format!("marks/note/line/{n}"))
            .font(font)
            .color(k.c.text_base)
            .wrap()
            .max_w_full()
    };
    let mut lines: Vec<El> = LINES
        .iter()
        .enumerate()
        .map(|(n, words)| line(n, words))
        .collect();
    if changed {
        lines.remove(3);
        lines.insert(1, line(LINES.len(), ADDED));
    }
    col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .padding(space::of(k).section)
        .gap(space::of(k).group)
        .children(lines)
}

/// The page `marks`.
pub fn page(state: &Gallery, k: &Kit) -> El {
    let here = &state.marked;
    let pick = choice(
        k,
        "marks/choice",
        "What to mark",
        &THINGS,
        here.shown,
        |s, i| {
            s.marked.shown = i;
        },
    );
    let change = button(k, "marks/change", "Change the text", |s| {
        s.marked.changed = !s.marked.changed;
    });
    let change = (here.shown > CHART).then_some(change);
    let marks = MarkLayer::new(
        |s: &Gallery| &s.marked.marks[s.marked.shown],
        |s: &mut Gallery| {
            let here = &mut *s.marked;
            &mut here.marks[here.shown]
        },
    )
    .on_event(|s: &mut Gallery, event, _| s.marked.event(event));
    let layers = &mut state.layers.borrow_mut();
    let marks = match here.shown {
        PAGE => {
            let view = PageView::new(
                "marks/page/view",
                "Offer, page with the prices",
                |s: &Gallery| &s.marked.pages,
                |s: &mut Gallery| &mut s.marked.pages,
            )
            .on_event(|s: &mut Gallery, event, _| {
                let here = &mut *s.marked;
                here.leaf.answer(&mut here.pages, event);
            });
            let map = PageMarks::new(&view);
            marks.map(map).over(view.build_in(state, k, layers))
        }
        CHART => {
            let view = ChartView::new(
                |s: &Gallery| &s.marked.chart,
                |s: &mut Gallery| &mut s.marked.chart,
            );
            let map = ChartMarks::new(&view, state, k);
            marks.map(map).over(view.build(state, k))
        }
        _ => marks.over(plain(k, here.changed)),
    };
    let main = layout::panel(k, marks.build(state, k, layers));
    layout::work(
        k,
        Some(layout::controls(k, [pick].into_iter().chain(change))),
        main,
        None,
    )
}
