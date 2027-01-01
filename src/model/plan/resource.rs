//! Resources and who works on which task (`PLV-001`, `PLV-002`).

use std::sync::Arc;

use super::{Plan, unique};
use crate::model::base::{Id, ModelError};
use crate::model::time::WorkCalendar;

/// The minutes of a day.
const MOST_CAPACITY: u32 = 24 * 60;
/// The most minutes of work of one assignment: a million hours.
const MOST_WORK: u32 = 60_000_000;
/// Ten times the capacity.
const MOST_SHARE: u32 = 10_000;

/// A person, a machine or a team that does work.
#[derive(Clone, Debug, PartialEq)]
pub struct Resource {
    id: Id,
    name: String,
    capacity: u32,
    calendar: Option<WorkCalendar>,
}

impl Resource {
    /// A resource that can work `minutes_per_day` minutes on each working day.
    pub fn new(id: Id, name: impl Into<String>, minutes_per_day: u32) -> Resource {
        Resource {
            id,
            name: name.into(),
            capacity: minutes_per_day,
            calendar: None,
        }
    }

    /// The same resource with working days of its own, such as with its leave as holidays.
    #[must_use]
    pub fn calendar(mut self, calendar: WorkCalendar) -> Resource {
        self.calendar = Some(calendar);
        self
    }

    /// The identity.
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// The name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The minutes it can work on a working day.
    pub fn capacity(&self) -> u32 {
        self.capacity
    }

    /// Its own working days; `None` where those of the view hold.
    pub fn work_calendar(&self) -> Option<&WorkCalendar> {
        self.calendar.as_ref()
    }
}

/// How much of a resource a task takes (`RKE-063`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Units {
    /// Minutes of work for the whole task, however long it takes.
    Work {
        /// The minutes.
        minutes: u32,
    },
    /// A share of the capacity on each working day of the task, in thousandths.
    Share {
        /// The thousandths: 500 is half of the capacity.
        permille: u32,
    },
}

/// That a resource works on a task.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Assignment {
    id: Id,
    task: Id,
    resource: Id,
    units: Units,
}

impl Assignment {
    /// An amount of work, in minutes.
    pub fn work(id: Id, task: Id, resource: Id, minutes: u32) -> Assignment {
        Assignment {
            id,
            task,
            resource,
            units: Units::Work { minutes },
        }
    }

    /// A share of the capacity, in thousandths.
    pub fn share(id: Id, task: Id, resource: Id, permille: u32) -> Assignment {
        Assignment {
            id,
            task,
            resource,
            units: Units::Share { permille },
        }
    }

    /// The identity.
    pub fn id(&self) -> &Id {
        &self.id
    }

    /// The task.
    pub fn task(&self) -> &Id {
        &self.task
    }

    /// The resource.
    pub fn resource(&self) -> &Id {
        &self.resource
    }

    /// How much.
    pub fn units(&self) -> Units {
        self.units
    }

    /// The same assignment for another resource.
    #[must_use]
    pub fn given_to(mut self, resource: Id) -> Assignment {
        self.resource = resource;
        self
    }

    /// The same assignment with another amount.
    #[must_use]
    pub fn taking(mut self, units: Units) -> Assignment {
        self.units = units;
        self
    }

    /// The same assignment with other identities of its own and of its task.
    pub(super) fn within(&self, name: impl Fn(&Id) -> Id) -> Assignment {
        Assignment {
            id: name(&self.id),
            task: name(&self.task),
            resource: self.resource.clone(),
            units: self.units,
        }
    }

    fn in_range(&self) -> bool {
        match self.units {
            Units::Work { minutes } => (1..=MOST_WORK).contains(&minutes),
            Units::Share { permille } => (1..=MOST_SHARE).contains(&permille),
        }
    }
}

impl Plan {
    /// The plan with these resources and assignments instead of those it had.
    ///
    /// # Errors
    ///
    /// The first of: [`ModelError::DuplicateId`] and [`ModelError::InvalidCapacity`] of the
    /// resources, then [`ModelError::DuplicateId`], [`ModelError::UnknownId`] and
    /// [`ModelError::InvalidUnits`] of the assignments.
    pub fn with_resources(
        mut self,
        resources: Vec<Resource>,
        assignments: Vec<Assignment>,
    ) -> Result<Plan, ModelError> {
        let places = unique(resources.iter().map(|r| &r.id))?;
        let bad = |r: &Resource| !(1..=MOST_CAPACITY).contains(&r.capacity);
        if let Some(index) = resources.iter().position(bad) {
            return Err(ModelError::InvalidCapacity { index });
        }
        unique(assignments.iter().map(|a| &a.id))?;
        let unknown = |id: &Id| ModelError::UnknownId { id: id.clone() };
        let assigned = assignments
            .iter()
            .map(|a| {
                let task = self.position(&a.task).ok_or_else(|| unknown(&a.task))?;
                let resource = places.get(&a.resource).copied();
                Ok([task, resource.ok_or_else(|| unknown(&a.resource))?])
            })
            .collect::<Result<Vec<_>, ModelError>>()?;
        if let Some(index) = assignments.iter().position(|a| !a.in_range()) {
            return Err(ModelError::InvalidUnits { index });
        }
        self.resources = Arc::new(resources);
        self.assignments = Arc::new(assignments);
        self.assigned = assigned;
        Ok(self)
    }

    /// The assignment of this identity.
    pub fn assignment(&self, id: &Id) -> Option<&Assignment> {
        self.assignments.iter().find(|a| a.id == *id)
    }

    /// The resources, as the host gave them.
    pub fn resources(&self) -> &[Resource] {
        &self.resources
    }

    /// The assignments, as the host gave them.
    pub fn assignments(&self) -> &[Assignment] {
        &self.assignments
    }

    /// For each assignment the positions of its task and its resource.
    pub fn assigned(&self) -> &[[usize; 2]] {
        &self.assigned
    }

    /// This plan of the same tasks with the resources of `other`.
    pub(super) fn keeping_resources(mut self, other: &Plan) -> Plan {
        self.resources.clone_from(&other.resources);
        self.assignments.clone_from(&other.assignments);
        self.assigned.clone_from(&other.assigned);
        self
    }
}
