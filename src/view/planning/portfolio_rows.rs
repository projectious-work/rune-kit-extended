//! The lines of a portfolio view and what stands below them (`PFV-010` to `PFV-032`).

use crate::view::tokens::Readable;
use rune::{Color, Cursor, El, TxHandler, col, el, icon, row, text};
use rune_kit::{Kit, glyphs};

use super::common::{Link, amount, some_titles, waiting_outline, with_edge};
use super::desk_line::{self, FADED};
use super::parts::{month_name, words};
use super::portfolio::pick;
use super::portfolio_axis::Axis;
use super::portfolio_state::{PortfolioEvent, PortfolioItem, PortfolioMode, PortfolioState};
use crate::model::base::Id;
use crate::model::base::effort;
use crate::model::plan::{Conflict, Period, ProjectFigures, end_shift};
use crate::model::time::Date;
use crate::view::messages::{Messages, PortfolioMessages, fill};
use crate::view::patterns::columns::COLUMN;
use crate::view::render::{clip, pulled};
use crate::view::tokens::{Design, PlanningTokens, caption, measures};

pub(super) type Ties<S> = Link<S, PortfolioState, PortfolioEvent>;

/// The widths of the names and of the remarks beside the axis.
pub(super) const NAMES: f32 = 256.0;
const REMARKS: f32 = 160.0;
/// The least width of the column of a scenario.
const SCENARIO: f32 = 148.0;
/// The heights of the thin bars: the first scenario, an overload and the load of a period.
const THIN: f32 = 4.0;
/// How far the open part of a bar stands within it.
const INSET: f32 = 3.0;
/// The most entries below the list.
const MOST_SHOWN: usize = 5;

/// What the lines are made with.
pub(super) struct Says<'a, S> {
    pub(super) link: &'a Ties<S>,
    pub(super) state: &'a PortfolioState,
    pub(super) kit: &'a Kit,
    pub(super) texts: &'a PortfolioMessages,
}

/// How the view is laid out in its width.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Plot {
    /// Whether everything of a line stands below its name.
    pub(super) narrow: bool,
    /// The height of a line.
    pub(super) high: f32,
    pub(super) wide: f32,
    /// The common axis; `None` without a date and before the first layout.
    pub(super) axis: Option<Axis>,
    /// The height of a bar with what stands above and below it: a finger can hold one that moves.
    bar: f32,
    /// The width of the names beside the axis.
    names: f32,
    /// The widths of the names and of each scenario, where these stand side by side.
    columns: Vec<f32>,
}

/// The least width of the axis beside the names and the remarks.
const AXIS: f32 = 160.0;

impl Plot {
    pub(super) fn new(state: &PortfolioState, kit: &Kit, first: u8, moves: bool) -> Plot {
        let layout = measures(kit);
        let space = layout.space;
        let wide = state.wide;
        let count = state.scenarios().len();
        let columns = scenario_columns(count);
        let narrow = wide > 0.0
            && match state.mode() {
                PortfolioMode::Scenarios => wide < columns.iter().sum(),
                _ => wide < kit.ext::<Design>().breakpoint.medium,
            };
        let (title, small) = (kit.ty.ui_medium.line_height, caption(kit).line_height);
        let bar = kit.ext::<PlanningTokens>().bar_height + 2.0 * (THIN + space.hairline);
        let bar = bar.max(if moves { layout.target } else { 0.0 });
        let high = match state.mode() {
            _ if !narrow => (2.0 * layout.size.row).max(title + small + 2.0 * space.related),
            PortfolioMode::Projects => title + 2.0 * small + bar + 4.0 * space.related,
            PortfolioMode::Scenarios => title + count as f32 * small + 2.0 * space.related,
            PortfolioMode::Capacity => title + 2.0 * small + THIN + 4.0 * space.related,
        };
        let names = state.names.width(NAMES, REMARKS + AXIS);
        // What the user chose holds as long as it has room.
        let kept = state.widths.kept(columns.len());
        let kept = kept.filter(|kept| kept.iter().sum::<f32>() <= wide);
        let columns = kept.map_or(columns, <[f32]>::to_vec);
        let room = match (narrow, state.mode()) {
            (true, _) => wide - 2.0 * space.related,
            (false, _) => wide - names - REMARKS,
        };
        let axis = state.extent().filter(|_| wide > 0.0 && room > 0.0);
        Plot {
            narrow,
            high,
            wide,
            axis: axis.map(|days| Axis::new(days, room, first)),
            bar,
            names,
            columns,
        }
    }
}

/// The widths of the names and of each scenario until the user changes one.
fn scenario_columns(count: usize) -> Vec<f32> {
    let scenarios = std::iter::repeat_n(SCENARIO, count);
    std::iter::once(NAMES).chain(scenarios).collect()
}

impl<S: 'static> Says<'_, S> {
    fn messages(&self) -> &Messages {
        &self.link.messages
    }

    /// From one day to the day before another.
    fn when(&self, [from, to]: [i64; 2]) -> String {
        let (start, end) = (self.link.date(from), self.link.date(to - 1));
        if start == end {
            return start;
        }
        let values = [("start", start.as_str()), ("end", end.as_str())];
        fill(&self.messages().gantt_range, &values)
    }

    /// How far an end is from that of the first scenario.
    fn shift(&self, days: i64) -> String {
        let count = days.unsigned_abs().to_string();
        let count = fill(&self.messages().gantt_days, &[("count", &count)]);
        let text = match days.signum() {
            1 => &self.texts.later,
            -1 => &self.texts.earlier,
            _ => return self.texts.same.clone(),
        };
        fill(text, &[("days", &count)])
    }

    /// The end of a project against that in the first scenario, where another one is shown.
    fn shift_of(&self, scenario: usize, project: &Id) -> Option<i64> {
        if scenario == 0 {
            return None;
        }
        let days = |at| self.state.figures(at, project).and_then(|f| f.days);
        end_shift(days(scenario), days(0))
    }

    /// What is wrong with a project.
    fn troubles(&self, figures: &ProjectFigures) -> Vec<String> {
        let mut out = Vec::new();
        let mut add = |text: &str, count: usize| {
            if count > 0 {
                out.push(fill(text, &[("count", &count.to_string())]));
            }
        };
        add(&self.texts.over, figures.over_days as usize);
        add(&self.texts.off, figures.off);
        out
    }

    fn under(&self, figures: &ProjectFigures) -> String {
        let when = match figures.days {
            Some(days) => self.when(days),
            None => self.messages().gantt_no_dates.clone(),
        };
        let done = format!("{:.0}", figures.done * 100.0);
        fill(&self.texts.under, &[("when", &when), ("progress", &done)])
    }

    /// The end of a project in a scenario in words, and its shift.
    fn end_in(&self, scenario: usize, project: &Id) -> (String, Option<i64>) {
        let Some(figures) = self.state.figures(scenario, project) else {
            return (self.texts.missing.clone(), None);
        };
        let end = figures.days.map(|d| self.link.date(d[1] - 1));
        let end = end.unwrap_or_else(|| self.messages().gantt_no_dates.clone());
        (end, self.shift_of(scenario, project))
    }

    /// Everything that a line says, for assistive technology and for an announcement.
    pub(super) fn spoken(&self, item: &PortfolioItem) -> String {
        let mut parts = Vec::new();
        match (self.state.mode(), item) {
            (PortfolioMode::Scenarios, PortfolioItem::Project(id)) => {
                parts.push(self.project_name(id));
                for (at, scenario) in self.state.scenarios().iter().enumerate() {
                    let (end, shift) = self.end_in(at, id);
                    let mut value = if self.state.figures(at, id).is_some() {
                        fill(&self.texts.ends, &[("date", &end)])
                    } else {
                        end
                    };
                    if let Some(shift) = shift {
                        value = format!("{value}, {}", self.shift(shift));
                    }
                    for trouble in self.state.figures(at, id).into_iter() {
                        for trouble in self.troubles(trouble) {
                            value = format!("{value}, {trouble}");
                        }
                    }
                    let values = [
                        ("scenario", &*effort::name(&scenario.name)),
                        ("value", &value),
                    ];
                    parts.push(fill(&self.texts.compared, &values));
                }
            }
            (_, PortfolioItem::Project(id)) => {
                let at = self.state.scenario_at();
                if let Some(figures) = self.state.figures(at, id) {
                    parts.push(effort::name(&figures.name).into_owned());
                    parts.push(self.under(figures));
                    parts.extend(self.shift_of(at, id).map(|days| self.shift(days)));
                    parts.extend(self.troubles(figures));
                    let waits = self.state.waits(id);
                    parts.extend(waits.then(|| self.messages().gantt_pending.clone()));
                }
            }
            (_, PortfolioItem::Resource(_)) => {
                if let Some(at) = self.state.row_of(item) {
                    let (name, used, over) = self.resource(at);
                    parts.push(name);
                    parts.push(used);
                    parts.extend(over);
                }
            }
        }
        parts.join(", ")
    }

    /// The name of a project in the first scenario that has it.
    fn project_name(&self, id: &Id) -> String {
        let all = 0..self.state.scenarios().len();
        let mut names = all.filter_map(|at| self.state.figures(at, id));
        names
            .next()
            .map_or_else(String::new, |f| effort::name(&f.name).into_owned())
    }

    /// The name of a resource, its use over the whole time and its overloaded days.
    fn resource(&self, at: usize) -> (String, String, Option<String>) {
        let Some((overview, portfolio)) = self.state.overview().zip(self.state.portfolio()) else {
            return (String::new(), String::new(), None);
        };
        let capacity = overview.capacity();
        let resource = &portfolio.plan().resources()[at];
        let [from, to] = overview.days().unwrap_or([0, 0]);
        // Behind the groups of the rules.
        let line = self.line_of(at);
        let figures = capacity.figures(line, from, to);
        let percent = (figures.permille().unwrap_or(0) / 10).to_string();
        let used = fill(&self.texts.used, &[("percent", &percent)]);
        let days = figures.over_days.to_string();
        let over = (figures.over_days > 0).then(|| fill(&self.texts.over, &[("count", &days)]));
        (effort::name(resource.name()).into_owned(), used, over)
    }

    /// The line of a resource in the capacity analysis, which has the groups first.
    fn line_of(&self, resource: usize) -> usize {
        let lines = self
            .state
            .overview()
            .map_or(&[][..], |o| o.capacity().lines());
        lines.iter().take_while(|l| l.is_group()).count() + resource
    }

    /// A line of text in the small style.
    fn small(&self, value: impl Into<String>, ink: Color) -> El {
        words(self.kit, value).color(ink).truncate().min_w(0.0)
    }

    /// Troubles behind a sign, in one line.
    fn warnings(&self, all: &[String]) -> Option<El> {
        let layout = measures(self.kit);
        (!all.is_empty()).then(|| {
            row()
                .items_center()
                .min_w(0.0)
                .gap(layout.space.control)
                .child(icon(&glyphs::WARNING, layout.icon.small).color(self.kit.c.danger.icon))
                .child(self.small(all.join(", "), self.kit.c.danger.fg))
        })
    }

    fn names(&self, title: &str, under: Option<String>) -> El {
        let title = text(effort::name(title))
            .readable(self.kit)
            .font(self.kit.ty.ui_medium)
            .color(self.kit.c.text_base)
            .single_line()
            .truncate();
        col()
            .min_w(0.0)
            .justify_center()
            .child(title)
            .children(under.map(|under| self.small(under, self.kit.c.text_muted)))
    }

    /// The line of an item.
    pub(super) fn line(&self, plot: &Plot, item: &PortfolioItem) -> El {
        match (self.state.mode(), item) {
            (PortfolioMode::Scenarios, PortfolioItem::Project(id)) => {
                let name = self.project_name(id);
                self.compared(plot, &name, |at| {
                    let (end, shift) = self.end_in(at, id);
                    let figures = self.state.figures(at, id);
                    let over = figures.is_some_and(|f| f.over_days > 0 || f.off > 0);
                    (end, shift, over)
                })
            }
            (_, PortfolioItem::Project(id)) => self.project(plot, id),
            (_, PortfolioItem::Resource(_)) => match self.state.row_of(item) {
                Some(at) => self.shared(plot, at),
                None => el(),
            },
        }
    }

    /// All projects together, above the lines of the scenarios.
    pub(super) fn total(&self, plot: &Plot) -> El {
        let ends = |at: usize| self.state.overviews().get(at).and_then(|o| o.days());
        self.compared(plot, &self.texts.all, |at| {
            let end = ends(at).map(|d| self.link.date(d[1] - 1));
            let end = end.unwrap_or_else(|| self.messages().gantt_no_dates.clone());
            let shift = end_shift(ends(at), ends(0)).filter(|_| at > 0);
            let over = self
                .state
                .overviews()
                .get(at)
                .is_some_and(|o| o.over_days() > 0 || o.projects().iter().any(|p| p.off > 0));
            (end, shift, over)
        })
    }

    /// A project on the axis.
    fn project(&self, plot: &Plot, id: &Id) -> El {
        let at = self.state.scenario_at();
        let Some(figures) = self.state.figures(at, id) else {
            return el();
        };
        let space = measures(self.kit).space;
        let name = self.names(&figures.name, Some(self.under(figures)));
        let shift = self.shift_of(at, id);
        let shift = shift.map(|days| self.small(self.shift(days), self.ink_of(days)));
        let warnings = self.warnings(&self.troubles(figures));
        let bar = self.bar(plot, id, figures);
        if plot.narrow {
            let remarks = row().gap(space.group).min_w(0.0);
            return col()
                .justify_center()
                .gap(space.related)
                .child(name)
                .children(bar)
                .child(remarks.children(shift).children(warnings));
        }
        row()
            .items_center()
            .child(name.w(plot.names).px(space.related))
            .child(el().w(plot.wide - plot.names - REMARKS).children(bar))
            .child(
                col()
                    .w(REMARKS)
                    .px(space.related)
                    .children(shift)
                    .children(warnings),
            )
    }

    fn ink_of(&self, days: i64) -> Color {
        match days.signum() {
            1 => self.kit.c.danger.fg,
            -1 => self.kit.c.success.fg,
            _ => self.kit.c.text_muted,
        }
    }

    /// The bar of a project: its time with the finished part, below it its time in the first
    /// scenario, and above it the days with too much work. One that is being moved stays pale where
    /// it was.
    fn bar(&self, plot: &Plot, id: &Id, figures: &ProjectFigures) -> Option<El> {
        let axis = plot.axis.as_ref()?;
        let tokens = self.kit.ext::<PlanningTokens>();
        let layout = measures(self.kit);
        let gap = layout.space.hairline;
        let high = tokens.bar_height;
        let top = (plot.bar - high) / 2.0;
        let goes = self.state.goes(id);
        let place = |[from, to]: [i64; 2], y: f32, high: f32| {
            let (a, b) = (axis.x(from), axis.x(to));
            el().absolute(a, y).w((b - a).max(2.0)).h(high)
        };
        let mut out: Vec<El> = axis.columns[1..]
            .iter()
            .map(|column| {
                let rule = el().w(layout.shape.line).h(plot.bar);
                rule.absolute(axis.x(column[0]), 0.0)
                    .fill(self.kit.c.border_muted)
            })
            .collect();
        let own = self.state.overview().and_then(|o| o.project(id)?.days);
        let days = goes.and(own).or(figures.days);
        if let Some(days) = days {
            let faded = if goes.is_some() { FADED } else { 1.0 };
            let (a, b) = (axis.x(days[0]), axis.x(days[1]));
            let mut bar = place(days, top, high)
                .fill(tokens.task)
                .radius(layout.shape.small)
                .opacity(faded);
            let left = ((b - a) * figures.done as f32).max(INSET);
            if b - a - left > INSET {
                bar = bar.child(
                    el().absolute(left, INSET)
                        .w(b - a - left - INSET)
                        .h(high - 2.0 * INSET)
                        .fill(tokens.open),
                );
            }
            if self.state.waits(id) {
                bar = bar.child(waiting_outline(self.kit));
            }
            out.push(bar);
        }
        let first = self.state.figures(0, id).and_then(|f| f.days);
        if let Some(days) = first.filter(|_| self.state.scenario_at() > 0) {
            out.push(place(days, top + high + gap, THIN).fill(tokens.baseline));
        }
        for conflict in self.conflicts_of(self.state.scenario_at(), id) {
            let days = [conflict.from, conflict.to];
            out.push(place(days, top - gap - THIN, THIN).fill(tokens.conflict));
        }
        if let Some(days) = goes {
            let wide = axis.x(days[1]) - axis.x(days[0]);
            let ghost = desk_line::goes(self.kit).key(format!("{}/goes", self.state.key));
            let ghost = ghost.absolute(axis.x(days[0]), top).w(wide.max(2.0));
            out.push(ghost.h(high).radius(layout.shape.small));
        }
        out.extend(days.and_then(|days| self.handle(plot, axis, id, days)));
        let room = el().w(axis.width).h(plot.bar);
        Some(clip(room.children(out)))
    }

    /// What a pointer or a finger holds to move a project, over its bar.
    fn handle(&self, plot: &Plot, axis: &Axis, id: &Id, days: [i64; 2]) -> Option<El> {
        let item = PortfolioItem::Project(id.clone());
        // A finger scrolls the lines, so it moves only the project that it chose before.
        let ready = !self.link.touch || self.state.current() == Some(&item);
        let moves = self.link.live && self.link.moves(self.state) && ready;
        moves.then(|| {
            let least = measures(self.kit).target;
            let (a, b) = (axis.x(days[0]), axis.x(days[1]));
            let wide = (b - a).max(least);
            let left = (a + b - wide) / 2.0;
            let day = axis.width / (axis.to - axis.from).max(1) as f32;
            let handle = el()
                .key(format!("{}/bar/{}", self.state.key, id.key_part()))
                .absolute(left.clamp(0.0, (axis.width - wide).max(0.0)), 0.0)
                .w(wide)
                .h(plot.bar)
                .cursor(Cursor::Grab);
            let (link, id) = (self.link.clone(), id.clone());
            let (chooses, texts) = (link.clone(), self.texts.clone());
            pulled(handle, self.link.touch, move |s: &mut S, pull, tx| {
                link.pull_bar(s, &id, day, pull, tx);
            })
            .on_press(TxHandler::new(move |s: &mut S, tx| {
                pick(&chooses, s, &item, &texts, tx);
            }))
        })
    }

    /// The conflicts of a project in the scenario at a position.
    fn conflicts_of(&self, scenario: usize, id: &Id) -> impl Iterator<Item = &Conflict> {
        let portfolio = self.state.scenarios().get(scenario).map(|s| &s.portfolio);
        let projects = portfolio.map_or(&[][..], |p| p.projects());
        let at = projects.iter().position(|p| p.id == *id);
        let overview = self.state.seen(scenario);
        let all = overview.map_or(&[][..], |o| o.conflicts());
        all.iter()
            .filter(move |c| at.is_some_and(|at| c.projects.contains(&at)))
    }

    /// A line with a value for each scenario.
    fn compared(
        &self,
        plot: &Plot,
        name: &str,
        value: impl Fn(usize) -> (String, Option<i64>, bool),
    ) -> El {
        let layout = measures(self.kit);
        let space = layout.space;
        let sign = |over: bool| {
            over.then(|| icon(&glyphs::WARNING, layout.icon.small).color(self.kit.c.danger.icon))
        };
        let cells = self
            .state
            .scenarios()
            .iter()
            .enumerate()
            .map(|(at, scenario)| {
                let (end, shift, over) = value(at);
                let shift = shift.map(|days| self.small(self.shift(days), self.ink_of(days)));
                if plot.narrow {
                    return row()
                        .items_center()
                        .gap(space.related)
                        .child(
                            self.small(scenario.name.clone(), self.kit.c.text_muted)
                                .grow(1.0),
                        )
                        .children(sign(over))
                        .children(shift)
                        .child(self.small(end, self.kit.c.text_base));
                }
                let end = row()
                    .items_center()
                    .gap(space.control)
                    .child(self.small(end, self.kit.c.text_base))
                    .children(sign(over));
                col()
                    .w(plot.columns[at + 1])
                    .px(space.related)
                    .justify_center()
                    .child(end)
                    .children(shift)
            });
        let cells: Vec<El> = cells.collect();
        if plot.narrow {
            return col()
                .justify_center()
                .child(self.names(name, None))
                .children(cells);
        }
        let name = self.names(name, None).w(plot.columns[0]).px(space.related);
        row().items_center().child(name).children(cells)
    }

    /// A resource with its load over time.
    fn shared(&self, plot: &Plot, at: usize) -> El {
        let space = measures(self.kit).space;
        let (name, used, over) = self.resource(at);
        let name = self.names(&name, Some(used));
        let warnings = self.warnings(&over.into_iter().collect::<Vec<_>>());
        let loads = plot.axis.as_ref().map(|axis| self.loads(axis, at));
        if plot.narrow {
            return col()
                .justify_center()
                .gap(space.related)
                .child(row().child(name.grow(1.0)).children(warnings))
                .children(loads);
        }
        row()
            .items_center()
            .child(name.w(plot.names).px(space.related))
            .child(el().w(plot.wide - plot.names - REMARKS).children(loads))
            .child(col().w(REMARKS).px(space.related).children(warnings))
    }

    /// The use of a resource in each column of the axis: a figure above a bar.
    fn loads(&self, axis: &Axis, resource: usize) -> El {
        let tokens = self.kit.ext::<PlanningTokens>();
        let gap = measures(self.kit).space.control;
        let line = self.line_of(resource);
        let capacity = self.state.overview().map(|o| o.capacity());
        let small = caption(self.kit).line_height;
        let cells = axis.columns.iter().filter_map(|&[from, to]| {
            let figures = capacity?.figures(line, from, to);
            let (a, b) = (axis.x(from), axis.x(to));
            let wide = (b - a - gap).max(0.0);
            let percent = figures.permille().unwrap_or(0) / 10;
            let messages = self.messages();
            let shown = percent.to_string();
            let (said, ink) = if figures.is_over() {
                let said = fill(&messages.capacity_over_cell, &[("percent", &shown)]);
                (said, self.kit.c.danger.fg)
            } else if figures.load == 0 {
                (String::new(), self.kit.c.text_muted)
            } else {
                let said = fill(&messages.capacity_percent, &[("percent", &shown)]);
                (said, self.kit.c.text_base)
            };
            let share = (percent as f32 / 100.0).clamp(0.0, 1.0);
            let full = if figures.is_over() {
                tokens.conflict
            } else {
                tokens.task
            };
            let ground = el().w(wide).h(THIN).fill(self.kit.c.layer_02);
            let bar = ground.child(el().absolute(0.0, 0.0).w(wide * share).h(THIN).fill(full));
            Some(
                col()
                    .absolute(a, 0.0)
                    .w(wide)
                    .child(self.small(said, ink).h(small))
                    .child(bar),
            )
        });
        clip(
            el().w(axis.width)
                .h(small + THIN)
                .children(cells.collect::<Vec<_>>()),
        )
    }

    /// The headings above the lines.
    pub(super) fn heads(&self, plot: &Plot) -> Option<El> {
        let space = measures(self.kit).space;
        let head = |value: &str| self.small(value.to_owned(), self.kit.c.text_muted);
        let mode = self.state.mode();
        if mode == PortfolioMode::Scenarios {
            if plot.narrow {
                return None;
            }
            let scenarios = self.state.scenarios().iter().map(|s| s.name.as_str());
            let names = std::iter::once(self.texts.project.as_str()).chain(scenarios);
            let heads = names.enumerate();
            let heads = heads.map(|(at, name)| self.column_head(plot, at, &effort::name(name)));
            return Some(row().children(heads.collect::<Vec<_>>()));
        }
        let axis = plot.axis.as_ref()?;
        let high = caption(self.kit).line_height;
        let labels = axis.columns.iter().map(|&[from, to]| {
            let wide = axis.x(to) - axis.x(from);
            let label = self.column(axis.period, from);
            head(&label).w(wide).absolute(axis.x(from), 0.0)
        });
        let labels = clip(
            el().w(axis.width)
                .h(high)
                .children(labels.collect::<Vec<_>>()),
        );
        if plot.narrow {
            return Some(row().px(space.related).child(labels));
        }
        let first = if mode == PortfolioMode::Capacity {
            &self.texts.resource
        } else {
            &self.texts.project
        };
        let mut names = row()
            .w(plot.names)
            .px(space.related)
            .child(head(first).shrink());
        if self.link.live {
            let get_mut = self.link.get_mut;
            let range = self.state.names.range(NAMES, REMARKS + AXIS);
            let (place, width) = (
                (self.state.key.as_str(), first.as_str()),
                (plot.names, range),
            );
            names = with_edge(self.kit, names, place, width, move |s: &mut S, what, _| {
                get_mut(s).names.change(what);
            });
        }
        Some(row().child(names).child(labels))
    }

    /// The heading of the names or of a scenario. Together the columns stay in the width of the view.
    fn column_head(&self, plot: &Plot, at: usize, name: &str) -> El {
        let wide = plot.columns[at];
        let head = row()
            .w(wide)
            .px(measures(self.kit).space.related)
            .child(self.small(name, self.kit.c.text_muted).shrink());
        if !self.link.live {
            return head;
        }
        let least = scenario_columns(self.state.scenarios().len());
        let others = plot.columns.iter().sum::<f32>() - wide;
        let range = [COLUMN[0], (plot.wide - others).max(wide)];
        let key = format!("{}/column/{at}", self.state.key);
        let get_mut = self.link.get_mut;
        with_edge(
            self.kit,
            head,
            (&key, name),
            (wide, range),
            move |s: &mut S, what, _| {
                get_mut(s).widths.change(at, what, &least);
            },
        )
    }

    /// The heading of a column of the axis: a day with its month where one begins.
    fn column(&self, period: Period, from: i64) -> String {
        let Some(date) = Date::from_day_number(from) else {
            return String::new();
        };
        let month = month_name(self.messages(), date.month());
        match period {
            Period::Month if date.month() == 1 => format!("{month} {}", date.year()),
            Period::Month => month,
            Period::Day | Period::Week => format!("{} {month}", date.day()),
        }
    }

    /// One conflict in words.
    fn conflict(&self, scenario: usize, conflict: &Conflict) -> Option<String> {
        let scenario = self.state.scenarios().get(scenario)?;
        let portfolio = &scenario.portfolio;
        let resource = portfolio.plan().resources()[conflict.resource].name();
        let names = conflict.projects.iter();
        let names = names.map(|&at| portfolio.projects()[at].name.as_str());
        let said = fill(
            &self.texts.conflict,
            &[
                ("resource", &effort::name(resource)),
                ("when", &self.when([conflict.from, conflict.to])),
                ("amount", &amount(conflict.excess, self.messages())),
                ("projects", &some_titles(names, self.messages())),
            ],
        );
        // Side by side each scenario has conflicts of its own.
        Some(if self.state.mode() == PortfolioMode::Scenarios {
            let parts = [
                ("scenario", &*effort::name(&scenario.name)),
                ("value", &said),
            ];
            fill(&self.texts.compared, &parts)
        } else {
            said
        })
    }

    /// What the thin line below the bars is.
    pub(super) fn legend(&self) -> Option<El> {
        let first = self.state.scenarios().first()?;
        let shown = self.state.mode() == PortfolioMode::Projects && self.state.scenario_at() > 0;
        let space = measures(self.kit).space;
        shown.then(|| {
            let line = el().w(space.section).h(THIN);
            row()
                .items_center()
                .gap(space.related)
                .px(space.related)
                .child(line.fill(self.kit.ext::<PlanningTokens>().baseline))
                .child(self.small(first.name.clone(), self.kit.c.text_muted))
        })
    }

    /// Where the projects ask too much of a resource, for the current line.
    pub(super) fn below(&self) -> Vec<El> {
        let quiet = |value: &str| {
            let said = words(self.kit, value.to_owned()).wrap().min_w(0.0);
            said.color(self.kit.c.text_muted)
        };
        let Some(item) = self.state.current() else {
            return vec![quiet(&self.texts.choose)];
        };
        let shown = self.state.scenario_at();
        let all: Vec<(usize, &Conflict)> = match item {
            PortfolioItem::Project(id) if self.state.mode() == PortfolioMode::Scenarios => {
                let scenarios = 0..self.state.scenarios().len();
                let each = |at| self.conflicts_of(at, id).map(move |c| (at, c));
                scenarios.flat_map(each).collect()
            }
            PortfolioItem::Project(id) => {
                let own = self.conflicts_of(shown, id);
                own.map(|c| (shown, c)).collect()
            }
            PortfolioItem::Resource(_) => {
                let at = self.state.row_of(item);
                let shown = self.state.seen(shown);
                let all = shown.map_or(&[][..], |o| o.conflicts());
                let own = all.iter().filter(|c| Some(c.resource) == at);
                own.map(|c| (self.state.scenario_at(), c)).collect()
            }
        };
        if all.is_empty() {
            return vec![quiet(&self.texts.no_conflict)];
        }
        let first = all.iter().take(MOST_SHOWN);
        let shown = first.filter_map(|&(at, conflict)| self.conflict(at, conflict));
        let mut out: Vec<El> = shown
            .map(|said| words(self.kit, said).wrap().min_w(0.0))
            .collect();
        if all.len() > MOST_SHOWN {
            let more = (all.len() - MOST_SHOWN).to_string();
            out.push(quiet(&fill(
                &self.messages().plan_and_more,
                &[("count", &more)],
            )));
        }
        out
    }
}
