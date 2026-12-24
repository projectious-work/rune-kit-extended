//! Lanes and rows of a roadmap (`PLV-040`, `PLV-041`).

use std::cmp::Reverse;
use std::collections::{BTreeSet, BinaryHeap};

use super::{Kind, Plan, Scheduled};
use crate::model::base::Id;

/// A named group of tasks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lane {
    /// The title; empty for the tasks below no summary task.
    pub title: String,
    /// The tasks and milestones in it.
    pub tasks: Vec<Id>,
}

/// One task or milestone where a row draws it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mark {
    /// The position of the task.
    pub task: usize,
    /// Where it starts, in wall-clock milliseconds.
    pub start_ms: i64,
    /// Where the room it takes ends.
    pub end_ms: i64,
}

/// One row of a lane. Its marks are by start and do not overlap.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoadRow {
    /// The position of its lane.
    pub lane: usize,
    /// Its number within the lane, from 0.
    pub number: usize,
    /// What it shows.
    pub marks: Vec<Mark>,
}

/// A lane for each top-level summary task, with what has no parts below it, and after them one
/// without a title for the rest.
pub fn default_lanes(plan: &Plan) -> Vec<Lane> {
    let mut lanes: Vec<Lane> = Vec::new();
    let mut rest = Vec::new();
    let mut within = false;
    for &at in plan.order() {
        let task = &plan.tasks()[at];
        let leaf = plan.children_of(at).is_empty();
        if plan.depth_of(at) == 0 {
            within = !leaf;
            if within {
                lanes.push(Lane {
                    title: task.title().to_owned(),
                    tasks: Vec::new(),
                });
            }
        }
        if leaf {
            match lanes.last_mut().filter(|_| within) {
                Some(lane) => lane.tasks.push(task.id().clone()),
                None => rest.push(task.id().clone()),
            }
        }
    }
    if !rest.is_empty() {
        lanes.push(Lane {
            title: String::new(),
            tasks: rest,
        });
    }
    lanes
}

/// The rows of the lanes. A task takes at least `least_ms` of the axis, a milestone
/// `milestone_ms`. Each lane has one row or more.
pub fn pack(
    plan: &Plan,
    schedule: &[Scheduled],
    lanes: &[Lane],
    [least_ms, milestone_ms]: [i64; 2],
) -> Vec<RoadRow> {
    let mut out = Vec::new();
    for (lane, group) in lanes.iter().enumerate() {
        let mut marks: Vec<Mark> = group
            .tasks
            .iter()
            .filter_map(|id| {
                let task = plan.position(id)?;
                let shown = schedule.get(task)?;
                let span = shown.span?;
                let room = if shown.kind == Kind::Milestone {
                    milestone_ms
                } else {
                    least_ms
                };
                Some(Mark {
                    task,
                    start_ms: span.start_ms,
                    end_ms: span.end_ms.max(span.start_ms + room),
                })
            })
            .collect();
        marks.sort_by_key(|m| (m.start_ms, m.end_ms, m.task));
        for (number, marks) in rows_of(marks).into_iter().enumerate() {
            out.push(RoadRow {
                lane,
                number,
                marks,
            });
        }
    }
    out
}

/// Each mark in the first row that is free at its start, taken in the order given.
fn rows_of(marks: Vec<Mark>) -> Vec<Vec<Mark>> {
    let mut rows: Vec<Vec<Mark>> = vec![Vec::new()];
    let mut free = BTreeSet::from([0]);
    let mut busy: BinaryHeap<Reverse<(i64, usize)>> = BinaryHeap::new();
    for mark in marks {
        while let Some(&Reverse((end, row))) = busy.peek() {
            if end > mark.start_ms {
                break;
            }
            busy.pop();
            free.insert(row);
        }
        let row = free.pop_first().unwrap_or_else(|| {
            rows.push(Vec::new());
            rows.len() - 1
        });
        rows[row].push(mark);
        busy.push(Reverse((mark.end_ms, row)));
    }
    rows
}
