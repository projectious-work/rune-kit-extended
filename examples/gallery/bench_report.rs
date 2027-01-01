//! A report application: a document with an outline, a chart and a plan inside, and a side panel
//! that changes two assumptions; the whole document is made from them (`workbench-examples@v1`).
//!
//! # Parts used
//! `DocumentView`, `DocumentOutline`, the chart and plan blocks of `document-blocks`
//! (`embed_kinds`, `embed_views`).
//!
//! # Where your data go in
//! [`Values`] holds what the side panel changes, and [`Values::markdown`] writes the whole report
//! from them: text, a `rune-chart` block and a `rune-plan` block. Put your figures there. The
//! document holds no data of its own, so it cannot be out of date.
//!
//! # How to copy it
//! Keep a [`Report`] in your state, implement [`Host`] for that state (two methods) and call
//! [`view`] from your view. [`commands`] and [`run`] are only for a command palette. This file
//! needs no other file of the gallery.
//!
//! # Events it answers
//! - The buttons *Less* and *More* of each assumption.
//! - *Copy source* puts the Markdown of the report on the clipboard.
//! - A link in the document is named in the side panel; the application decides what to open.

use rune::{El, ScrollSpec, Tx, col, row, text};
use rune_kit_extended::model::embed::EmbedLimits;
use rune_kit_extended::model::time::Date;
use rune_kit_extended::rune_kit::{Button, ControlSize, Kit};
use rune_kit_extended::view::document::{
    DocumentEvent, DocumentLimits, DocumentOutline, DocumentState, DocumentView,
};
use rune_kit_extended::view::embed::{embed_kinds, embed_views};
use rune_kit_extended::view::patterns::Command;
use rune_kit_extended::view::tokens::Design;

const OUTLINE: f32 = 150.0;
const SIDE: f32 = 180.0;
const MONTHS: [&str; 6] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"];
/// Units sold in January.
const START: f64 = 800.0;
/// Units a month from which the product pays for itself.
const BREAK_EVEN: u64 = 1000;
/// The most that a growth and a delay can be.
const MOST_GROWTH: u32 = 20;
const MOST_DELAY: u32 = 8;

/// The application's state holds one [`Report`].
pub trait Host: 'static {
    /// The report part of the state.
    fn report(&self) -> &Report;
    /// The same, to change it.
    fn report_mut(&mut self) -> &mut Report;
}

/// The assumptions that the report is made from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Values {
    /// Growth of the units from month to month, in percent.
    pub growth: u32,
    /// By how many weeks the launch is late.
    pub delay: u32,
}

impl Values {
    /// The units of each month.
    pub fn units(self) -> [u64; 6] {
        let factor = 1.0 + f64::from(self.growth) / 100.0;
        let mut month = START;
        MONTHS.map(|_| {
            let units = month.round();
            month *= factor;
            units as u64
        })
    }

    /// The first month that reaches break-even.
    pub fn break_even(self) -> Option<&'static str> {
        let units = self.units();
        let at = units.iter().position(|&u| u >= BREAK_EVEN)?;
        MONTHS.get(at).copied()
    }

    /// A day of the plan: `days` after 2 March 2026, moved by the delay.
    fn date(self, days: i64) -> String {
        self.day(days).map_or_else(String::new, |d| d.to_string())
    }

    fn day(self, days: i64) -> Option<Date> {
        let days = days + i64::from(self.delay) * 7;
        Date::from_day_number(Date::new(2026, 3, 2)?.day_number() + days)
    }

    /// The day of the launch as people write it.
    fn launch_day(self) -> String {
        const NAMES: &str = "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec";
        self.day(28).map_or_else(String::new, |d| {
            let name = NAMES.split(' ').nth(d.month() as usize - 1);
            format!("{} {} {}", d.day(), name.unwrap_or_default(), d.year())
        })
    }

    /// The report as Markdown.
    pub fn markdown(self) -> String {
        let units = self.units();
        let total: u64 = units.iter().sum();
        let even = self.break_even().map_or_else(
            || "Break-even is not reached in the first half year.".to_owned(),
            |month| {
                format!(
                    "Break-even of {} units a month is reached in **{month}**.",
                    grouped(BREAK_EVEN)
                )
            },
        );
        let months: Vec<String> = MONTHS.iter().map(|m| format!("\"{m}\"")).collect();
        let values: Vec<String> = units.iter().map(u64::to_string).collect();
        let (growth, late) = (self.growth, weeks(self.delay));
        let (start, test, launch) = (self.date(0), self.date(14), self.date(28));
        let (total, day) = (grouped(total), self.launch_day());
        format!(
            "# Launch report\n\nAll figures are made up.\n\n## Summary\n\n\
             With a growth of **{growth} %** a month, the first half year sells **{total} units**. \
             {even} The launch is on **{day}**, {late} late.\n\n\
             ## Sales\n\n\
             ```rune-chart\n{{\"schema\": \"rune-kit-extended/chart\", \"version\": 1, \
             \"title\": \"Units a month\", \"x\": {{\"kind\": \"categories\", \"categories\": [{months}]}}, \
             \"y\": {{\"kind\": \"linear\", \"title\": \"Units\"}}, \
             \"series\": [{{\"id\": \"units\", \"title\": \"Units\", \"mark\": \"bars\", \"values\": [{values}]}}], \
             \"references\": [{{\"id\": \"even\", \"label\": \"Break-even\", \"along\": \"y\", \
             \"from\": {BREAK_EVEN}, \"to\": {BREAK_EVEN}}}]}}\n```\n\n\
             ## Plan\n\nThe plan moves as a whole with the delay.\n\n\
             ```rune-plan\n{{\"schema\": \"rune-kit-extended/plan\", \"version\": 1, \
             \"title\": \"Launch plan\", \"tasks\": [\
             {{\"id\": \"build\", \"title\": \"Build\", \"start\": \"{start}\", \"end\": \"{test}\"}}, \
             {{\"id\": \"test\", \"title\": \"Test\", \"start\": \"{test}\", \"end\": \"{launch}\"}}, \
             {{\"id\": \"launch\", \"title\": \"Launch\", \"milestone\": \"{launch}\"}}], \
             \"dependencies\": [{{\"id\": \"1\", \"from\": \"build\", \"to\": \"test\"}}, \
             {{\"id\": \"2\", \"from\": \"test\", \"to\": \"launch\"}}]}}\n```\n\n\
             ## Figures\n\n| Month | Units |\n|---|---:|\n{rows}\n\n\
             ## Next step\n\nAgree the launch date with the sales team.\n",
            months = months.join(", "),
            values = values.join(", "),
            rows = MONTHS
                .iter()
                .zip(units)
                .map(|(m, u)| format!("| {m} | {u} |"))
                .collect::<Vec<_>>()
                .join("\n"),
        )
    }
}

fn weeks(count: u32) -> String {
    let unit = if count == 1 { "week" } else { "weeks" };
    format!("{count} {unit}")
}

/// The state of the report application.
pub struct Report {
    values: Values,
    document: DocumentState,
    said: String,
}

impl Report {
    /// The report with its first assumptions.
    pub fn new() -> Report {
        let mut document = DocumentState::new("report-document");
        document.set_kinds(embed_kinds(EmbedLimits::default()));
        let mut report = Report {
            values: Values {
                growth: 8,
                delay: 0,
            },
            document,
            said: "Change an assumption and the report follows".into(),
        };
        report.write();
        report
    }

    /// The assumptions.
    #[allow(dead_code)] // Used by the tests.
    pub fn values(&self) -> Values {
        self.values
    }

    /// The document, made from the assumptions.
    #[allow(dead_code)] // Used by the tests.
    pub fn document(&self) -> &DocumentState {
        &self.document
    }

    /// Writes the document anew.
    fn write(&mut self) {
        // The text is far below the limits; a refusal would keep the one before.
        let markdown = self.values.markdown();
        if self
            .document
            .set_source(markdown, &DocumentLimits::default())
            .is_err()
        {
            self.said = "The report is too long to show".into();
        }
    }

    fn change(&mut self, growth: i32, delay: i32) {
        let new = Values {
            growth: self
                .values
                .growth
                .saturating_add_signed(growth)
                .min(MOST_GROWTH),
            delay: self
                .values
                .delay
                .saturating_add_signed(delay)
                .min(MOST_DELAY),
        };
        if new != self.values {
            self.values = new;
            self.write();
            self.said = "Report updated".into();
        }
    }
}

fn document<S: Host>(s: &S) -> &DocumentState {
    &s.report().document
}

fn document_mut<S: Host>(s: &mut S) -> &mut DocumentState {
    &mut s.report_mut().document
}

fn button<S: Host>(k: &Kit, id: &'static str, title: &str, name: &str, enabled: bool) -> El {
    Button::new(title.to_owned())
        .control_size(ControlSize::Small)
        .press_on_return(true)
        .disabled(!enabled)
        .on_press(move |s: &mut S, tx: &mut Tx| run(s.report_mut(), id, tx))
        .build(k)
        .key(format!("report/{id}"))
        .label(name.to_owned())
}

/// One assumption with its two buttons.
fn assumption<S: Host>(
    k: &Kit,
    label: &str,
    value: String,
    ids: [&'static str; 2],
    room: [bool; 2],
) -> El {
    let space = k.ext::<Design>().spacing();
    let shown = text(value)
        .key(format!("report/value/{}", ids[0]))
        .font(k.ty.body_medium)
        .color(k.c.text_base)
        .selectable(true)
        .selection_color(k.selection());
    let name = |word: &str| format!("{word}: {label}");
    let buttons = row().gap(space.related).items_center().children([
        button::<S>(k, ids[0], "Less", &name("Less"), room[0]),
        button::<S>(k, ids[1], "More", &name("More"), room[1]),
    ]);
    let label = text(label.to_owned())
        .font(k.ty.small)
        .color(k.c.text_muted)
        .selectable(true)
        .selection_color(k.selection());
    col()
        .gap(space.related)
        .children([col().gap(space.hairline).children([label, shown]), buttons])
}

fn panel<S: Host>(k: &Kit, own: &Report) -> El {
    let v = own.values;
    let growth = assumption::<S>(
        k,
        "Growth a month",
        format!("{} %", v.growth),
        ["growth-less", "growth-more"],
        [v.growth > 0, v.growth < MOST_GROWTH],
    );
    let delay = assumption::<S>(
        k,
        "Delay of the launch",
        weeks(v.delay),
        ["delay-less", "delay-more"],
        [v.delay > 0, v.delay < MOST_DELAY],
    );
    let copy = button::<S>(k, "copy", "Copy source", "Copy source of the report", true);
    let said = text(own.said.clone())
        .wrap()
        .key("report/said")
        .role("status")
        .font(k.ty.small)
        .color(k.c.text_muted)
        .selectable(true)
        .selection_color(k.selection());
    col()
        .key("report/assumptions")
        .role("group")
        .label("Assumptions")
        .w(SIDE)
        .min_h(0.0)
        // A part that scrolls clips: without this the borders of the buttons would be cut.
        .px(k.ext::<Design>().spacing().panel)
        .gap(k.ext::<Design>().spacing().group)
        .scroll(ScrollSpec::default())
        .children([growth, delay, row().child(copy), said])
}

/// The whole application.
pub fn view<S: Host>(state: &S, k: &Kit, narrow: bool) -> El {
    let own = state.report();
    let blocks = embed_views(document::<S>, document_mut::<S>);
    let body = DocumentView::new()
        .blocks(blocks)
        .on_event(|s: &mut S, event, _| {
            if let DocumentEvent::Link(target) = event {
                s.report_mut().said = format!("Asked to open: {target:?}");
            }
        })
        .build(&own.document, k);
    if narrow {
        // The document has no room beside the assumptions, which are what the page is about.
        return col()
            .grow(1.0)
            .self_stretch()
            .min_h(0.0)
            .gap(k.ext::<Design>().spacing().group)
            .child(panel::<S>(k, own).w_full())
            .child(col().w_full().grow(1.0).min_h(0.0).child(body));
    }
    let outline = DocumentOutline::new(document_mut::<S>).build(&own.document, k);
    row()
        .grow(1.0)
        .self_stretch()
        .min_h(0.0)
        .gap(k.ext::<Design>().spacing().group)
        .items_stretch()
        .children([
            col().w(OUTLINE).min_h(0.0).child(outline),
            col()
                .grow(1.0)
                .min_w(0.0)
                .shrink()
                .min_h(0.0)
                .self_stretch()
                .radius(k.radius.xl)
                .fill(k.c.bg_base)
                .border(k.ext::<Design>().shape.line, k.c.border_muted)
                .padding(k.ext::<Design>().shape.line)
                .clip_rounded(k.radius.xl)
                .child(body),
            panel::<S>(k, own),
        ])
}

/// The main actions, for a command palette.
pub fn commands() -> Vec<Command> {
    let of = |id: &str, title: &str| Command::new(id, title).group("Report");
    vec![
        of("growth-more", "More growth"),
        of("growth-less", "Less growth"),
        of("delay-more", "Delay the launch by a week"),
        of("delay-less", "Bring the launch a week forward"),
        of("copy", "Copy the source of the report"),
    ]
}

/// Runs a command of [`commands`].
pub fn run(own: &mut Report, id: &str, tx: &mut Tx) {
    match id {
        "growth-more" => own.change(1, 0),
        "growth-less" => own.change(-1, 0),
        "delay-more" => own.change(0, 1),
        "delay-less" => own.change(0, -1),
        "copy" => {
            tx.copy(own.document.source().to_owned());
            own.said = "Source copied".into();
        }
        _ => {}
    }
}

/// `5,868`: an amount below a million as people read it.
fn grouped(amount: u64) -> String {
    match (amount / 1000, amount % 1000) {
        (0, rest) => rest.to_string(),
        (thousands, rest) => format!("{thousands},{rest:03}"),
    }
}
