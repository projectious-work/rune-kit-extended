//! Baselines (`GNT-011` to `GNT-014`, `GNT-050`): worked examples, and properties over made-up data with a
//! fixed seed.

use std::collections::BTreeSet;

use super::{
    Baseline, Frame, Look, MOST_PLANNED, Plan, Planned, Task, baseline_marks, deviation, draw,
};
use crate::model::base::{Id, ModelError};
use crate::model::plot::{PaintRole, Primitive};
use crate::model::time::{DAY_MS, Date, Unit, Zone};

fn id(n: u64) -> Id {
    Id::new(n.to_string())
}

fn date(day: i64) -> Date {
    Date::from_day_number(day).unwrap()
}

fn march(day: i8) -> Date {
    Date::new(2026, 3, day).unwrap()
}

#[test]
fn gnt011_a_baseline_is_checked() {
    let entry = |n, from, to| Planned::days(id(n), march(from), march(to));
    let twice = Baseline::new("b", vec![entry(1, 2, 3), entry(1, 4, 5)]);
    assert_eq!(twice, Err(ModelError::DuplicateId { id: id(1) }));
    let reversed = Baseline::new("b", vec![entry(1, 2, 3), entry(2, 5, 4)]);
    assert_eq!(reversed, Err(ModelError::InvalidInterval { index: 1 }));
    let empty = Baseline::new("b", vec![entry(1, 5, 5)]);
    assert_eq!(empty, Err(ModelError::InvalidInterval { index: 0 }));
    assert!(Baseline::new("b", vec![Planned::milestone(id(1), march(5))]).is_ok());
    let many = (0..=MOST_PLANNED as u64).map(|n| entry(n, 2, 3)).collect();
    let limit = ModelError::LimitExceeded {
        limit: "baseline_tasks",
    };
    assert_eq!(Baseline::new("b", many), Err(limit));
}

struct Random(u64);

impl Random {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

#[test]
fn gnt012_gnt013_gnt014_dates_match_by_identity_and_shifts_are_the_deviation() {
    let mut random = Random(0x6a09_e667_f3bc_c908);
    let first = march(1).day_number();
    let zone = Zone::new("Europe/Berlin").unwrap();
    for round in 0..200 {
        // Tasks of days and milestones, each dated by the baseline some days off, or not.
        let count = 1 + random.below(20);
        let (mut tasks, mut planned, mut shifts) = (Vec::new(), Vec::new(), Vec::new());
        for n in 0..count {
            let from = first + random.below(60) as i64;
            let long = 1 + random.below(10) as i64;
            let milestone = random.below(4) == 0;
            tasks.push(if milestone {
                Task::milestone(id(n), "m", date(from))
            } else {
                Task::days(id(n), "t", date(from), date(from + long))
            });
            let shift = [random.below(21) as i64 - 10, random.below(21) as i64 - 10];
            let dated = random.below(3) > 0;
            shifts.push(dated.then_some(if milestone { [shift[0]; 2] } else { shift }));
            if !dated {
                continue;
            }
            let start = from - shift[0];
            planned.push(if milestone {
                Planned::milestone(id(n), date(start))
            } else {
                let end = (from + long - shift[1]).max(start + 1);
                shifts[n as usize] = Some([shift[0], from + long - end]);
                Planned::days(id(n), date(start), date(end))
            });
        }
        let gone = random.below(3);
        for n in 0..gone {
            planned.push(Planned::milestone(id(1_000 + n), march(5)));
        }
        let plan = Plan::new(tasks, Vec::new()).unwrap();
        let baseline = Baseline::new("b", planned).unwrap();
        assert_eq!(baseline.unknown(&plan), gone as usize, "round {round}");
        let current = plan.schedule(&zone);
        let found: Vec<_> = baseline
            .schedule(&plan, &zone)
            .iter()
            .zip(&current)
            .map(|(p, c)| p.as_ref().and_then(|p| deviation(c, p)))
            .collect();
        assert_eq!(found, shifts, "round {round}");
    }
}

#[test]
fn gnt050_planned_marks_lie_behind_the_bars_and_beyond_them() {
    let tasks = vec![
        Task::days(id(0), "a", march(2), march(6)),
        Task::milestone(id(1), "m", march(9)),
        Task::days(id(2), "b", march(2), march(6)),
    ];
    let plan = Plan::new(tasks, Vec::new()).unwrap();
    let planned = vec![
        Planned::days(id(0), march(3), march(5)),
        Planned::milestone(id(1), march(8)),
    ];
    let baseline = Baseline::new("b", planned).unwrap();
    let frame = Frame {
        left_ms: (march(2).day_number() * DAY_MS) as f64,
        ms_per_point: DAY_MS as f64 / 10.0,
        width: 200.0,
        height: 100.0,
        top: 0.0,
        row_height: 24.0,
        bar_height: 16.0,
    };
    let marks = baseline_marks(&[0, 1, 2], &baseline.schedule(&plan, &Zone::utc()), &frame);
    // The task without planned dates has none.
    let [bar, diamond] = marks.as_slice() else {
        panic!("{marks:?}");
    };
    let &Primitive::Rect { rect, role } = bar else {
        panic!("{bar:?}");
    };
    assert_eq!((rect, role), ([10.0, 1.0, 20.0, 22.0], PaintRole::Baseline));
    let &Primitive::Marker { at, .. } = diamond else {
        panic!("{diamond:?}");
    };
    assert_eq!(at, [60.0, 36.0]);
    // They come before the bars and the lines between tasks, so that these cover them.
    let schedule = plan.schedule(&Zone::utc());
    let look = Look {
        grid: Unit::Week,
        first_day: 0,
        calendar: None,
        today: None,
        current: None,
        pending: &BTreeSet::new(),
        critical: None,
        latest: &[],
        pauses: &[],
        planned: &baseline.schedule(&plan, &Zone::utc()),
    };
    let row_of = [Some(0), Some(1), Some(2)];
    let all = draw(&plan, &schedule, &[0, 1, 2], &row_of, &frame, &look);
    let first = |wanted: PaintRole| {
        let has = |p: &Primitive| matches!(p, Primitive::Rect { role, .. } if *role == wanted);
        all.iter().position(has).unwrap()
    };
    assert!(first(PaintRole::Baseline) < first(PaintRole::Task));
}

#[test]
fn gnt050_the_open_part_of_a_summary_has_an_edge_on_its_planned_dates() {
    let tasks = vec![
        Task::group(id(0), "g"),
        Task::days(id(1), "a", march(2), march(12)).parent(id(0)),
    ];
    let plan = Plan::new(tasks, Vec::new()).unwrap();
    let schedule = plan.schedule(&Zone::utc());
    let frame = Frame {
        left_ms: (march(2).day_number() * DAY_MS) as f64,
        ms_per_point: DAY_MS as f64 / 10.0,
        width: 200.0,
        height: 24.0,
        top: 0.0,
        row_height: 24.0,
        bar_height: 16.0,
    };
    let summary = |planned: Vec<Planned>| -> Vec<([f32; 4], PaintRole)> {
        let planned = Baseline::new("b", planned).unwrap();
        let look = Look {
            grid: Unit::Week,
            first_day: 0,
            calendar: None,
            today: None,
            current: None,
            pending: &BTreeSet::new(),
            critical: None,
            latest: &[],
            pauses: &[],
            planned: &planned.schedule(&plan, &Zone::utc()),
        };
        let all = draw(&plan, &schedule, &[0], &[Some(0), None], &frame, &look);
        let of = |p: &Primitive| match *p {
            Primitive::Rect { rect, role } => Some((rect, role)),
            _ => None,
        };
        let own = |(_, role): &([f32; 4], PaintRole)| {
            matches!(role, PaintRole::Summary | PaintRole::SummaryOpen)
        };
        all.iter().filter_map(of).filter(own).collect()
    };
    let (whole, inside) = ([0.0, 7.0, 100.0, 5.0], [1.0, 8.0, 98.0, 3.0]);
    assert_eq!(summary(Vec::new()), [(whole, PaintRole::SummaryOpen)]);
    let dated = summary(vec![Planned::days(id(0), march(2), march(8))]);
    let wanted = [
        (whole, PaintRole::Summary),
        (inside, PaintRole::SummaryOpen),
    ];
    assert_eq!(dated, wanted);
}
