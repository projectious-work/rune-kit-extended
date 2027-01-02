//! Moving the projects of a portfolio (`portfolio-views`, `PFV-050` to `PFV-058`): the preview with
//! its overload, the open proposals, the keys, the drag of a bar and the line of buttons.

use crate::view::tokens::Readable;
use std::rc::Rc;

use rune::{El, Icon, Key, KeyEvent, LiveRegion, Phase, Tx, col, row, text};
use rune_kit::{Kit, glyphs};

use super::common::{Link, sign_button};
use super::edit::{Notice, Refusal};
use super::parts::button;
use super::portfolio_rows::Ties;
use super::portfolio_state::{PortfolioEvent, PortfolioItem, PortfolioMode, PortfolioState};
use super::words;
use crate::model::base::effort::brief;
use crate::model::base::{Applied, Id};
use crate::model::plan::Overview;
use crate::view::messages::fill;
use crate::view::patterns::{Fold, FoldedLine, ToolItem};
use crate::view::render::Pull;
use crate::view::tokens::{caption, measures};

/// How far a pointer moves before a press is a drag.
const SLOP: f32 = 4.0;
/// The days of a step and of a page of the keys.
const STEPS: [i64; 2] = [1, 7];
/// The most tasks of a portfolio whose figures follow each step of a preview.
const MOST_LIVE: usize = 2_000;

/// A project that the user wants at another time, in the shown scenario. The host answers with
/// [`PortfolioState::accept`] or [`PortfolioState::reject`]; the portfolio that it takes over is
/// [`Portfolio::moved`](crate::model::plan::Portfolio::moved).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct PortfolioProposal {
    /// Its number, for the answer.
    pub number: u64,
    /// The scenario whose project moves.
    pub scenario: Id,
    /// The project.
    pub project: Id,
    /// By how many days it is later; below zero it is earlier.
    pub days: i64,
}

/// A project that is being moved.
#[derive(Clone, Debug)]
pub(super) struct Trip {
    pub(super) project: Id,
    pub(super) days: i64,
    /// The figures that follow from it.
    figures: Option<Overview>,
}

/// What a portfolio view keeps of moving its projects.
#[derive(Clone, Debug, Default)]
pub(super) struct PortfolioEdit {
    pub(super) trip: Option<Trip>,
    /// The project that a pointer holds, where it pressed and whether it moved.
    grab: Option<(Id, f32, bool)>,
    pub(super) notice: Option<Notice>,
    proposals: Vec<PortfolioProposal>,
    made: u64,
    /// What has room in the line of buttons.
    tools: Fold,
}

impl PortfolioState {
    /// The proposals that the host has not answered, the oldest first.
    pub fn proposals(&self) -> &[PortfolioProposal] {
        &self.edit.proposals
    }

    fn take(&mut self, number: u64) -> Option<PortfolioProposal> {
        let mut all = self.edit.proposals.iter();
        let at = all.position(|p| p.number == number)?;
        self.revision += 1;
        Some(self.edit.proposals.remove(at))
    }

    /// Ends the pending state of a proposal that the host took over. The host sets the new
    /// scenarios with [`PortfolioState::set_scenarios`].
    pub fn accept(&mut self, number: u64) -> Applied {
        match self.take(number) {
            Some(_) => Applied::Accepted,
            None => Applied::Stale,
        }
    }

    /// Ends the pending state of a proposal that the host refused, and shows `reason`.
    pub fn reject(&mut self, number: u64, reason: impl Into<String>) -> Applied {
        let Some(proposal) = self.take(number) else {
            return Applied::Stale;
        };
        self.edit.notice = Some(Notice::Rejected {
            task: Some(proposal.project.clone()),
            title: self.title(&proposal.project),
            reason: reason.into(),
        });
        Applied::Accepted
    }

    /// Whether a project of the shown scenario waits for an answer.
    pub(super) fn waits(&self, project: &Id) -> bool {
        let shown = self.scenario().map(|s| &s.id);
        let mut all = self.edit.proposals.iter();
        all.any(|p| p.project == *project && Some(&p.scenario) == shown)
    }

    /// Ends what no longer fits: a preview of other dates, and proposals about what is gone.
    pub(super) fn drop_edits(&mut self) {
        self.edit.trip = None;
        self.edit.grab = None;
        let notice = self.edit.notice.take();
        self.edit.notice = notice.filter(|n| matches!(n, Notice::Rejected { .. }));
        let mut open = std::mem::take(&mut self.edit.proposals);
        open.retain(|p| {
            let mut all = self.scenarios().iter();
            all.any(|s| s.id == p.scenario && s.portfolio.project(&p.project).is_some())
        });
        self.edit.proposals = open;
    }

    /// The figures of the shown scenario as the preview would have them.
    pub(super) fn previewed(&self) -> Option<&Overview> {
        self.edit.trip.as_ref()?.figures.as_ref()
    }

    /// The days of the project that is being moved, at its new time.
    pub(super) fn goes(&self, project: &Id) -> Option<[i64; 2]> {
        let trip = self.edit.trip.as_ref().filter(|t| t.project == *project)?;
        let days = self.overview()?.project(project)?.days?;
        Some(days.map(|day| day.saturating_add(trip.days)))
    }

    /// Days that the axis has to show beside those of the plans. While a pointer moves the project,
    /// the axis stays under it.
    pub(super) fn away(&self) -> Option<[i64; 2]> {
        let trip = self.edit.trip.as_ref()?;
        self.goes(&trip.project)
            .filter(|_| self.edit.grab.is_none())
    }

    fn title(&self, project: &Id) -> String {
        let found = self.portfolio().and_then(|p| p.project(project));
        found.map_or_else(|| project.to_string(), |p| p.name.clone())
    }

    /// Moves the project of the preview to `days` from its time. `false` for no time in the
    /// calendar.
    fn send_to(&mut self, days: i64) -> bool {
        let Some(project) = self.edit.trip.as_ref().map(|t| t.project.clone()) else {
            return false;
        };
        let Some(portfolio) = self.portfolio() else {
            return false;
        };
        let Ok(moved) = portfolio.moved(&project, days, self.zone()) else {
            return false;
        };
        let live = moved.plan().tasks().len() <= MOST_LIVE;
        let figures = live.then(|| Overview::new(&moved, self.zone(), self.rules()));
        let figures = figures.and_then(Result::ok);
        self.edit.trip = Some(Trip {
            project,
            days,
            figures,
        });
        self.revision += 1;
        true
    }
}

impl<S: 'static> Ties<S> {
    /// Whether the shown lines move.
    pub(super) fn moves(&self, state: &PortfolioState) -> bool {
        self.editable && state.mode() == PortfolioMode::Projects
    }

    /// Where the moved project would be and what that does to its overloaded days.
    fn trip_said(&self, state: &PortfolioState) -> Option<String> {
        let trip = state.edit.trip.as_ref()?;
        let title = brief(state.title(&trip.project));
        let [from, to] = state.goes(&trip.project)?;
        let (start, end) = (self.date(from), self.date(to - 1));
        let ends = [("start", start.as_str()), ("end", end.as_str())];
        let when = fill(&self.messages.gantt_range, &ends);
        let count = trip.days.unsigned_abs().to_string();
        let days = fill(&self.messages.gantt_days, &[("count", &count)]);
        let text = match trip.days.signum() {
            1 => &self.folio.later,
            -1 => &self.folio.earlier,
            _ => &self.folio.stays,
        };
        let values = [("title", title.as_str()), ("when", &when), ("days", &days)];
        let said = fill(text, &values);
        let over = |all: &Overview| all.project(&trip.project).map(|p| p.over_days);
        let before = state.overview().and_then(over);
        let after = trip.figures.as_ref().and_then(over);
        let Some((before, after)) = before.zip(after).filter(|(b, a)| b != a) else {
            return Some(said);
        };
        let counts = [before, after].map(|days| days.to_string());
        let counts = [("before", counts[0].as_str()), ("after", &counts[1])];
        Some(format!("{said}, {}", fill(&self.folio.over, &counts)))
    }

    fn say_trip(&self, s: &S, text: &str, tx: &mut Tx) {
        if let Some(value) = self.trip_said((self.get)(s)) {
            tx.announce(fill(text, &[("value", &value)]), LiveRegion::Polite);
        }
    }

    fn notice_of(&self, state: &PortfolioState) -> Option<String> {
        let title = |id: &Id| brief(state.title(id));
        Some(match state.edit.notice.as_ref()? {
            Notice::Rejected { title, reason, .. } => {
                let (title, reason) = (brief(title.clone()), brief(reason.clone()));
                let values = [("title", title.as_str()), ("reason", &reason)];
                fill(&self.messages.gantt_rejected, &values)
            }
            Notice::Refused(refusal) => words::refused(title, refusal, &self.row_text()),
        })
    }

    fn refuses_project(&self, state: &PortfolioState, project: &Id) -> Option<Refusal> {
        let id = project.clone();
        if state.waits(project) {
            Some(Refusal::Waiting(id))
        } else if self.locked.contains(project) {
            Some(Refusal::Locked(id))
        } else {
            let days = state.overview().and_then(|o| o.project(project)?.days);
            days.is_none().then_some(Refusal::Undated(id))
        }
    }

    /// Starts to move a project. `false`, with a message, where it cannot.
    fn start(&self, s: &mut S, project: &Id, tx: &mut Tx) -> bool {
        let state = (self.get_mut)(s);
        state.edit.notice = self.refuses_project(state, project).map(Notice::Refused);
        if let Some(said) = self.notice_of(state) {
            tx.announce(said, LiveRegion::Assertive);
            return false;
        }
        state.edit.trip = Some(Trip {
            project: project.clone(),
            days: 0,
            figures: None,
        });
        state.revision += 1;
        true
    }

    fn to_list(&self, s: &S, tx: &mut Tx) {
        tx.focus(format!("{}/list", (self.get)(s).key), false);
    }

    /// Starts to move the current project, by a key or a button.
    fn begin_trip(&self, s: &mut S, tx: &mut Tx) {
        self.to_list(s, tx);
        let Some(PortfolioItem::Project(project)) = (self.get)(s).current().cloned() else {
            return;
        };
        if self.start(s, &project, tx) {
            self.say_trip(s, &self.messages.gantt_mode, tx);
        }
    }

    fn step_trip(&self, s: &mut S, days: i64, tx: &mut Tx) {
        let state = (self.get_mut)(s);
        if let Some(at) = state.edit.trip.as_ref().map(|t| t.days) {
            state.send_to(at.saturating_add(days));
            self.say_trip(s, "{value}", tx);
        }
    }

    /// Ends the preview, with one proposal if it is applied and changes something.
    pub(super) fn end_trip(&self, s: &mut S, apply: bool, tx: &mut Tx) -> bool {
        let state = (self.get_mut)(s);
        let said = self.trip_said(state);
        state.edit.grab = None;
        let Some(trip) = state.edit.trip.take() else {
            return false;
        };
        state.revision += 1;
        let scenario = state.scenario().map(|s| s.id.clone());
        self.to_list(s, tx);
        let state = (self.get_mut)(s);
        match scenario.filter(|_| apply && trip.days != 0) {
            Some(scenario) => {
                state.edit.made += 1;
                let proposal = PortfolioProposal {
                    number: state.edit.made,
                    scenario,
                    project: trip.project,
                    days: trip.days,
                };
                state.edit.proposals.push(proposal.clone());
                let value = [("value", said.as_deref().unwrap_or_default())];
                let said = fill(&self.messages.gantt_proposed, &value);
                tx.announce(said, LiveRegion::Polite);
                if let Some(asks) = &self.trips {
                    asks(s, proposal, tx);
                }
            }
            None if !apply => {
                tx.announce(self.messages.gantt_cancelled.clone(), LiveRegion::Polite);
            }
            None => {}
        }
        true
    }

    /// The keys of moving a project; those of the lines come after it.
    pub(super) fn trip_key(&self, s: &mut S, event: &KeyEvent, tx: &mut Tx) -> bool {
        let state = (self.get_mut)(s);
        if !self.moves(state) || event.mods.shift {
            return false;
        }
        if state.edit.trip.is_none() {
            match &event.key {
                Key::Escape => return state.edit.notice.take().is_some(),
                Key::Text(c) if c.eq_ignore_ascii_case("m") && state.current().is_some() => {
                    self.begin_trip(s, tx);
                    return true;
                }
                _ => return false,
            }
        }
        if state.edit.grab.is_some() && event.key != Key::Escape {
            // The pointer has it.
            return true;
        }
        match &event.key {
            Key::Escape => {
                self.end_trip(s, false, tx);
            }
            Key::Enter => {
                self.end_trip(s, true, tx);
            }
            Key::Left => self.step_trip(s, -STEPS[0], tx),
            Key::Right => self.step_trip(s, STEPS[0], tx),
            Key::PageUp => self.step_trip(s, -STEPS[1], tx),
            Key::PageDown => self.step_trip(s, STEPS[1], tx),
            Key::Tab | Key::Function(_) => return false,
            // The keys of the lines would lead away from the preview.
            _ => {}
        }
        true
    }

    /// A drag of the bar of a project, on an axis where a day is `day` points wide.
    pub(super) fn pull_bar(&self, s: &mut S, project: &Id, day: f32, pull: Pull, tx: &mut Tx) {
        match pull.phase {
            Phase::Down => {
                self.end_trip(s, false, tx);
                (self.get_mut)(s).edit.grab = Some((project.clone(), pull.at[0], false));
            }
            Phase::Move => {
                let state = (self.get_mut)(s);
                let Some((_, from, moved)) = &mut state.edit.grab else {
                    return;
                };
                if !*moved {
                    if pull.by.iter().all(|by| by.abs() <= SLOP) {
                        return;
                    }
                    *moved = true;
                    // A finger is here only after it has gone some way.
                    *from = pull.at[0] - pull.by[0];
                    let item = PortfolioItem::Project(project.clone());
                    if state.current() != Some(&item) {
                        state.select(&item);
                        self.send(s, PortfolioEvent::CurrentChanged(item), tx);
                    }
                    if !self.start(s, project, tx) {
                        (self.get_mut)(s).edit.grab = None;
                        return;
                    }
                }
                tx.instant();
                let state = (self.get_mut)(s);
                let Some(from) = state.edit.grab.as_ref().map(|(_, from, _)| *from) else {
                    return;
                };
                let days = ((pull.at[0] - from) / day.max(f32::EPSILON)).round() as i64;
                if state.edit.trip.as_ref().is_some_and(|t| t.days != days) {
                    state.send_to(days);
                }
            }
            Phase::Up => {
                let grab = (self.get_mut)(s).edit.grab.take();
                if grab.is_some_and(|(_, _, moved)| moved) {
                    self.end_trip(s, !pull.cancelled, tx);
                }
            }
        }
    }

    /// The line of buttons: how to begin, or the steps and the preview of a move.
    pub(super) fn trip_line(
        &self,
        state: &PortfolioState,
        kit: &Kit,
        narrow: bool,
        layer: &mut Vec<El>,
    ) -> El {
        let layout = measures(kit);
        let messages = &self.messages;
        let line = row()
            .key(format!("{}/edit/line", state.key))
            .self_stretch()
            // The same with and without buttons, so that the lines do not move.
            .min_h(layout.size.row.max(layout.target))
            .items_center()
            .gap(layout.space.related);
        let small = |value: String| {
            text(value)
                .readable(kit)
                .font(caption(kit))
                .wrap()
                .min_w(0.0)
        };
        let buttons = |all: Vec<El>| {
            row()
                .key(format!("{}/edit", state.key))
                .role("toolbar")
                .label(messages.gantt_edit_bar.clone())
                .items_center()
                .gap(layout.space.related)
                .children(all)
        };
        let Some(said) = self.trip_said(state) else {
            if state.current().is_none() {
                let choose = small(self.folio.choose.clone()).color(kit.c.text_muted);
                let choose = choose.px(layout.space.related);
                return line.child(choose);
            }
            let get_mut = self.get_mut;
            let mut tools = FoldedLine::new(
                &format!("{}/edit", state.key),
                messages.gantt_edit_bar.clone(),
                move |s: &mut S| &mut get_mut(s).edit.tools,
            );
            let begins = self.clone();
            let begin = ToolItem::action(Id::new("move"), &messages.gantt_move);
            tools.add(begin, Rc::new(move |s, tx| begins.begin_trip(s, tx)));
            return line.child(tools.beside(&state.edit.tools, kit, layer));
        };
        let said = small(said)
            .key(format!("{}/preview", state.key))
            .px(layout.space.related)
            .color(kit.c.text_base);
        if state.edit.grab.is_some() {
            // A drag has no buttons: nobody can press them.
            return line.child(said.grow(1.0));
        }
        let less = ("less", messages.gantt_earlier.as_str());
        let more = ("more", messages.gantt_later.as_str());
        let apply = ("apply", messages.gantt_apply.as_str());
        let cancel = ("cancel", messages.gantt_cancel.as_str());
        let all = buttons(vec![
            self.sign(
                state,
                kit,
                less,
                &glyphs::CHEVRON_LEFT,
                |link, s: &mut S, tx| link.step_trip(s, -STEPS[0], tx),
            ),
            self.sign(
                state,
                kit,
                more,
                &glyphs::CHEVRON_RIGHT,
                |link, s: &mut S, tx| link.step_trip(s, STEPS[0], tx),
            ),
            self.plain(state, kit, apply, Some(true), |link, s: &mut S, tx| {
                link.end_trip(s, true, tx);
            }),
            self.plain(state, kit, cancel, None, |link, s: &mut S, tx| {
                link.end_trip(s, false, tx);
            }),
        ]);
        let escape = self.clone();
        let all = all.on_key(move |s: &mut S, event, tx| {
            event.key == Key::Escape && escape.end_trip(s, false, tx)
        });
        if narrow {
            let both = col().gap(layout.space.related).grow(1.0).min_w(0.0);
            line.child(both.child(said).child(all))
        } else {
            line.child(all).child(said.grow(1.0))
        }
    }

    fn plain(
        &self,
        state: &PortfolioState,
        kit: &Kit,
        (name, label): (&str, &str),
        strong: Option<bool>,
        press: fn(&Ties<S>, &mut S, &mut Tx),
    ) -> El {
        let (link, key) = (self.clone(), format!("{}/edit/{name}", state.key));
        let press = move |s: &mut S, tx: &mut Tx| press(&link, s, tx);
        button(kit, label, key, strong, true, press)
    }

    fn sign(
        &self,
        state: &PortfolioState,
        kit: &Kit,
        (name, label): (&str, &str),
        icon: &'static Icon,
        press: fn(&Ties<S>, &mut S, &mut Tx),
    ) -> El {
        let (link, key) = (self.clone(), format!("{}/edit/{name}", state.key));
        let press = move |s: &mut S, tx: &mut Tx| press(&link, s, tx);
        sign_button(kit, icon, label, key, true, press)
    }

    /// Why a project was not moved, until it is dismissed.
    pub(super) fn trip_notice(&self, state: &PortfolioState, kit: &Kit) -> Option<El> {
        let said = self.notice_of(state)?;
        let link: Link<S, PortfolioState, PortfolioEvent> = self.clone();
        let dismiss = move |s: &mut S, tx: &mut Tx| {
            (link.get_mut)(s).edit.notice = None;
            link.to_list(s, tx);
        };
        Some(self.notice_line(&state.key, said, kit, dismiss))
    }
}
