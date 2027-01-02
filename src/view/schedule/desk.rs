//! What both views share: the schedule, the chosen appointment, the change that the user is making
//! and the proposals that the host has not answered (`CHR-030` to `CHR-037`).

use std::collections::BTreeSet;

use super::words::{MINUTE_MS, Marks};
use crate::model::base::effort::name;
use crate::model::base::{Applied, Id, Person, Presence, Spot};
use crate::model::schedule::{Occurrence, OccurrenceId, Schedule, ScheduleChange, When};
use crate::model::time::{DAY_MS, Instant, Zone};

/// The step of a changed time.
pub(super) const STEP_MS: i64 = 15 * MINUTE_MS;

/// A change that the user asks for. The view draws the schedule of the host all along; the host
/// answers with `accept` or `reject` by the number.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ScheduleProposal {
    /// Names this proposal in the answer.
    pub number: u64,
    /// The change, with the old and the new values.
    pub change: ScheduleChange,
    /// What else uses its resources at the new time. The view of bookings proposes nothing that has
    /// any.
    pub conflicts: Vec<OccurrenceId>,
}

/// Which part of an appointment is changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part {
    Whole,
    Start,
    End,
}

/// The change in progress.
#[derive(Clone, Debug)]
pub(super) struct Draft {
    pub(super) occurrence: Occurrence,
    pub(super) part: Part,
    /// How far the part moved, in wall-clock milliseconds.
    pub(super) by: i64,
    pub(super) after: When,
    /// The resource that it leaves and the one that it goes to, where the view has resources.
    pub(super) from: Option<Id>,
    pub(super) to: Option<Id>,
}

/// A press on an appointment that may become a drag.
#[derive(Clone, Debug)]
pub(super) struct Grab {
    pub(super) id: OccurrenceId,
    pub(super) part: Part,
    pub(super) row: Option<Id>,
    pub(super) moved: bool,
    /// How far the view was scrolled at the press.
    pub(super) scroll: [f32; 2],
}

/// A message that stays until it is dismissed or the next change begins.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Notice {
    Rejected {
        title: String,
        reason: String,
    },
    Locked(String),
    Waiting(String),
    Overlaps {
        title: String,
        resource: Id,
        others: String,
    },
    HasAlready {
        title: String,
        resource: Id,
    },
    Changed,
    /// The host did not take an edit over, for this reason.
    Refused(String),
}

#[derive(Clone, Debug)]
pub(super) struct Desk {
    pub(super) schedule: Schedule,
    pub(super) zone: Zone,
    pub(super) selected: Option<OccurrenceId>,
    pub(super) draft: Option<Draft>,
    pub(super) grab: Option<Grab>,
    pub(super) proposals: Vec<ScheduleProposal>,
    pub(super) notice: Option<Notice>,
    next: u64,
    pub(super) presence: Presence,
}

impl Desk {
    /// The time of a slot. It lasts as long as every slot, also where the clocks change in it.
    pub(super) fn time_of(&self, [start, end]: [i64; 2]) -> Option<When> {
        let long = end - start;
        let start = self.zone.instant_of_wall(start)?;
        let end = Instant::from_millis(start.millis().checked_add(long)?)?;
        Some(When::Times { start, end })
    }

    pub(super) fn new(schedule: Schedule, zone: Zone) -> Desk {
        Desk {
            schedule,
            zone,
            selected: None,
            draft: None,
            grab: None,
            proposals: Vec::new(),
            notice: None,
            next: 1,
            presence: Presence::default(),
        }
    }

    /// The title of an occurrence as it stands in a sentence.
    pub(super) fn title(&self, occurrence: &Occurrence) -> String {
        name(self.schedule.appointments()[occurrence.at].title()).into_owned()
    }

    /// Takes another schedule. What refers to something that is gone goes with it (`CHR-037`).
    pub(super) fn set_schedule(&mut self, schedule: Schedule) {
        self.schedule = schedule;
        let schedule = &self.schedule;
        let there = |id: &OccurrenceId| schedule.occurrence(id).is_some();
        self.selected = self.selected.take().filter(|id| there(id));
        self.grab = self.grab.take().filter(|grab| there(&grab.id));
        self.proposals.retain(|p| there(&p.change.occurrence));
        let Some(draft) = &self.draft else { return };
        let now = schedule.occurrence(&draft.occurrence.id);
        let same = now.is_some_and(|now| {
            let resources = schedule.resources_of(&now);
            now.when == draft.occurrence.when
                && draft.from.as_ref().is_none_or(|r| resources.contains(r))
        });
        if same {
            // Its position may be another one now.
            let id = draft.occurrence.id.clone();
            if let (Some(now), Some(draft)) = (schedule.occurrence(&id), &mut self.draft) {
                draft.occurrence = now;
            }
        } else {
            self.draft = None;
            self.grab = None;
            self.notice = Some(Notice::Changed);
        }
    }

    pub(super) fn proposal_of(&self, id: &OccurrenceId) -> Option<&ScheduleProposal> {
        self.proposals.iter().find(|p| p.change.occurrence == *id)
    }

    /// The place of an occurrence: the appointment, and the date of one that repeats.
    fn place(id: &OccurrenceId) -> Spot {
        let item = id.appointment.clone();
        match id.date {
            Some(date) => Spot::at(item).in_part(Id::new(date.to_string())),
            None => Spot::at(item),
        }
    }

    /// Where the user is, for the others: the appointment that they move, or the chosen one.
    pub(super) fn spot(&self) -> Option<Spot> {
        if let Some(draft) = &self.draft {
            return Some(Desk::place(&draft.occurrence.id).writing(true));
        }
        self.selected.as_ref().map(Desk::place)
    }

    /// The others at an occurrence, also those at all of an appointment that repeats.
    pub(super) fn others<'a>(
        &'a self,
        id: &'a OccurrenceId,
    ) -> impl Iterator<Item = (&'a Person, &'a Spot)> {
        let own = Desk::place(id).part;
        let at = self.presence.at(&id.appointment);
        at.filter(move |(_, spot)| spot.part.is_none() || spot.part == own)
    }

    pub(super) fn marks(&self, id: &OccurrenceId, locked: &BTreeSet<Id>) -> Marks {
        Marks {
            selected: self.selected.as_ref() == Some(id),
            waiting: self.proposal_of(id).is_some(),
            locked: locked.contains(&id.appointment),
            held: self.draft.as_ref().is_some_and(|d| d.occurrence.id == *id),
        }
    }

    /// Begins to change an appointment, or says why it stays.
    pub(super) fn begin(
        &mut self,
        id: &OccurrenceId,
        part: Part,
        row: Option<Id>,
        locked: &BTreeSet<Id>,
    ) -> bool {
        self.draft = None;
        self.notice = None;
        let Some(occurrence) = self.schedule.occurrence(id) else {
            return false;
        };
        if self.proposal_of(id).is_some() {
            self.notice = Some(Notice::Waiting(self.title(&occurrence)));
        } else if locked.contains(&id.appointment) {
            self.notice = Some(Notice::Locked(self.title(&occurrence)));
        } else {
            self.selected = Some(id.clone());
            self.draft = Some(Draft {
                after: occurrence.when,
                occurrence,
                part,
                by: 0,
                from: row.clone(),
                to: row,
            });
            return true;
        }
        false
    }

    /// Moves the held part with a pointer; its new time falls on a full `snap`, such as a quarter
    /// of an hour. A time that the calendar does not have changes nothing.
    pub(super) fn aim(&mut self, by: f64, snap: i64) {
        let Some(draft) = &self.draft else { return };
        let when = draft.occurrence.when;
        let to_whole = |value: f64, step: i64| (value / step as f64).round() as i64 * step;
        let least = if when.is_days() { DAY_MS } else { STEP_MS };
        let by = if when.is_days() {
            to_whole(by, DAY_MS)
        } else if by.abs() < snap as f64 / 2.0 {
            0
        } else {
            let [start, end] = when.wall(&self.zone);
            let from = if draft.part == Part::End { end } else { start };
            to_whole(from as f64 + by, snap) - from
        };
        let after = match draft.part {
            Part::Whole => when.moved(by, &self.zone),
            Part::Start => when.begun(by, least, &self.zone),
            Part::End => when.stretched(by, least, &self.zone),
        };
        if let (Some(after), Some(draft)) = (after, &mut self.draft) {
            draft.after = after;
            draft.by = by;
        }
    }

    /// One step further by keys or buttons.
    pub(super) fn nudge(&mut self, by: i64) {
        let Some(draft) = &mut self.draft else { return };
        let before = draft.occurrence.when;
        let total = draft.by.saturating_add(by);
        let after = match draft.part {
            Part::Whole => before.moved(total, &self.zone),
            part => {
                let least = if before.is_days() { DAY_MS } else { STEP_MS };
                let after = if part == Part::Start {
                    before.begun(total, least, &self.zone)
                } else {
                    before.stretched(total, least, &self.zone)
                };
                // At the shortest length more steps down must not have to be taken back.
                after.filter(|a| *a != draft.after)
            }
        };
        if let Some(after) = after {
            draft.after = after;
            draft.by = total;
        }
    }

    /// What else uses the resources of the held appointment at its new time.
    pub(super) fn conflicts(&self) -> Vec<Occurrence> {
        let Some(draft) = &self.draft else {
            return Vec::new();
        };
        let kept = self.schedule.resources_of(&draft.occurrence).iter();
        let kept = kept.filter(|r| draft.from.as_ref() != Some(r));
        let mut out: Vec<Occurrence> = Vec::new();
        for resource in kept.chain(&draft.to) {
            let id = Some(&draft.occurrence.id);
            for other in self
                .schedule
                .conflicts(resource, &draft.after, id, &self.zone)
            {
                if !out.iter().any(|o| o.id == other.id) {
                    out.push(other);
                }
            }
        }
        out
    }

    /// Ends the change with a proposal, or with none where nothing changed.
    pub(super) fn commit(&mut self) -> Option<ScheduleProposal> {
        let conflicts = self.conflicts().into_iter().map(|o| o.id).collect();
        let draft = self.draft.take()?;
        if draft.after == draft.occurrence.when && draft.from == draft.to {
            return None;
        }
        let same = draft.from == draft.to;
        let proposal = ScheduleProposal {
            number: self.next,
            change: ScheduleChange {
                occurrence: draft.occurrence.id,
                before: draft.occurrence.when,
                after: draft.after,
                from: draft.from.filter(|_| !same),
                to: draft.to.filter(|_| !same),
            },
            conflicts,
        };
        self.next += 1;
        self.proposals.push(proposal.clone());
        Some(proposal)
    }

    fn take(&mut self, number: u64) -> Option<ScheduleProposal> {
        let at = self.proposals.iter().position(|p| p.number == number)?;
        Some(self.proposals.remove(at))
    }

    pub(super) fn accept(&mut self, number: u64) -> Applied {
        match self.take(number) {
            Some(_) => Applied::Accepted,
            None => Applied::Stale,
        }
    }

    pub(super) fn reject(&mut self, number: u64, reason: String) -> Applied {
        let Some(proposal) = self.take(number) else {
            return Applied::Stale;
        };
        let found = self.schedule.occurrence(&proposal.change.occurrence);
        let title = found.map(|o| self.title(&o)).unwrap_or_default();
        self.notice = Some(Notice::Rejected { title, reason });
        Applied::Accepted
    }
}
