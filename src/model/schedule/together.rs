//! A [`Schedule`] that several people change at the same time (`co-editing`).

use super::{Appointment, Schedule, ScheduleChange};
use crate::model::base::{Edit, Id, Joint};

/// The work of building one appointment anew, as [`Joint::cost`] counts it.
const COST: usize = 50;

impl Schedule {
    /// The schedule with other appointments, checked like a new one.
    fn with(&mut self, change: impl FnOnce(&mut Vec<Appointment>)) -> bool {
        let mut all = self.appointments().to_vec();
        change(&mut all);
        match Schedule::new(all) {
            Ok(next) => {
                *self = next;
                true
            }
            Err(_) => false,
        }
    }
}

/// An appointment that is put again gets all of its contents anew, its time too.
impl Joint for Schedule {
    type Change = Edit<ScheduleChange, Appointment>;

    fn apply(&mut self, change: &Self::Change) -> bool {
        match change {
            Edit::Change(change) => match self.applied(change) {
                Ok(next) => {
                    *self = next;
                    true
                }
                Err(_) => false,
            },
            Edit::Put { record, before } => self.with(|all| {
                let at = |id: &Id| all.iter().position(|a| a.id() == id);
                if let Some(at) = at(record.id()) {
                    all[at] = record.clone();
                } else {
                    let at = before.as_ref().and_then(at).unwrap_or(all.len());
                    all.insert(at, record.clone());
                }
            }),
            Edit::Take(id) => {
                self.appointment(id).is_some() && self.with(|all| all.retain(|a| a.id() != id))
            }
        }
    }

    /// Each change builds the schedule anew.
    fn cost(&self, changes: &[Self::Change]) -> usize {
        let all = self.appointments().len() + changes.len();
        all.saturating_mul(COST).saturating_mul(changes.len())
    }

    fn inverse(&self, change: &Self::Change) -> Option<Self::Change> {
        let id = match change {
            Edit::Change(change) => &change.occurrence.appointment,
            Edit::Put { record, .. } => record.id(),
            Edit::Take(id) => id,
        };
        let all = self.appointments();
        let Some(at) = all.iter().position(|a| a.id() == id) else {
            return matches!(change, Edit::Put { .. }).then(|| Edit::Take(id.clone()));
        };
        if let Edit::Change(change) = change {
            // What it is now, which need not be what the user saw.
            let now = self.occurrence(&change.occurrence)?;
            let mut back = change.inverse();
            back.after = now.when;
            return Some(Edit::Change(back));
        }
        Some(Edit::Put {
            record: all[at].clone(),
            before: all.get(at + 1).map(|a| a.id().clone()),
        })
    }

    fn same(change: &Self::Change, other: &Self::Change) -> bool {
        match (change, other) {
            (Edit::Change(own), Edit::Change(theirs)) => own.occurrence == theirs.occurrence,
            (Edit::Put { record, .. }, Edit::Change(theirs)) => {
                *record.id() == theirs.occurrence.appointment
            }
            (Edit::Put { record, .. }, Edit::Put { record: theirs, .. }) => {
                record.id() == theirs.id()
            }
            (Edit::Take(own), Edit::Change(theirs)) => *own == theirs.occurrence.appointment,
            (Edit::Take(own), Edit::Put { record, .. }) => own == record.id(),
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::base::{Received, Sent, Shared};
    use crate::model::schedule::{OccurrenceId, When};
    use crate::model::time::Date;

    fn day(day: i8) -> When {
        let date = |day| Date::new(2026, 3, day).unwrap();
        When::Days {
            start: date(day),
            end: date(day + 1),
        }
    }

    #[test]
    fn coe016_every_change_of_a_schedule_has_a_way_back() {
        let item = |id: &str, at| Appointment::new(id, id, day(at));
        let all = vec![item("a", 2), item("b", 3)];
        let schedule = Schedule::new(all).unwrap();
        let moved = ScheduleChange {
            occurrence: OccurrenceId::single("a"),
            // Someone else moved it since.
            before: day(9),
            after: day(5),
            from: None,
            to: None,
        };
        let put = |record| Edit::Put {
            record,
            before: Some(Id::new("b")),
        };
        for change in [
            Edit::Change(moved),
            put(item("c", 7)),
            put(item("a", 8)),
            Edit::Take(Id::new("a")),
        ] {
            let mut now = schedule.clone();
            let back = schedule.inverse(&change).unwrap();
            assert!(now.apply(&change));
            assert_ne!(now, schedule);
            assert!(now.apply(&back));
            assert_eq!(now, schedule, "{change:?}");
        }
        assert!(!schedule.clone().apply(&Edit::Take(Id::new("gone"))));
    }

    #[test]
    fn coe038_very_much_for_a_large_schedule_goes_in_several_messages() {
        let start = large();
        let mut ann = Shared::new(Id::new("ann"), start.clone());
        let mut ben = Shared::new(Id::new("ben"), start);
        for at in 0..200 {
            assert!(ann.change(put(at), false));
        }
        let message = ann.outgoing().unwrap();
        assert!(message.changes.len() < 200);
        // All of them at once would hold the window of the others.
        let all = (0..200).map(put).collect();
        let all = Sent {
            site: Id::new("cat"),
            number: 1,
            base: 0,
            changes: all,
        };
        assert_eq!(ben.receive(all), Received::Late);
        let mut next = Some(message);
        while let Some(message) = next {
            ann.receive(message.clone());
            assert!(matches!(ben.receive(message), Received::Others(_)));
            next = ann.outgoing();
        }
        assert_eq!(ann.data().appointments(), ben.data().appointments());
    }

    fn large() -> Schedule {
        let item = |at: usize| Appointment::new(format!("t{at}"), "old", day(2));
        Schedule::new((0..4_000).map(item).collect()).unwrap()
    }

    fn put(at: usize) -> Edit<ScheduleChange, Appointment> {
        Edit::Put {
            record: Appointment::new(format!("t{at}"), "new", day(3)),
            before: None,
        }
    }
}
