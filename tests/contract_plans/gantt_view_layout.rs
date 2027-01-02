//! `gantt-view@v2`: what the layout draws. Each test looks at which role is the upper one at a place,
//! so it does not depend on the shapes that make a mark.
//!
//! The frame starts on Sunday, 1 March 2026, has 12 points a day and rows of 40 points.

use std::collections::BTreeSet;

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::plan::{
    Baseline, Constraint, ConstraintKind, Critical, DependencyKind, Frame, Look, Plan, Planned,
    Scheduled, Task, Timing, constraint_mark, deadline_mark, detail_marks, draw, line_of,
};
use rune_kit_extended::model::plot::{PaintRole, Primitive, StrokePattern};
use rune_kit_extended::model::time::{DAY_MS, Unit, WorkCalendar, Zone};

use crate::common::{
    at, column, has_role_at, id, link, march, plan, reach, role_of, tall, task, top_role, week,
};

const DAY: f32 = 12.0;
const ROW: f32 = 40.0;

fn frame(per_day: f32) -> Frame {
    Frame {
        left_ms: at(1) as f64,
        ms_per_point: DAY_MS as f64 / f64::from(per_day),
        width: 600.0,
        height: 400.0,
        top: 0.0,
        row_height: ROW,
        bar_height: 20.0,
    }
}

/// Where a moment of March stands, in days with a fraction.
fn x(day: f32) -> f32 {
    (day - 1.0) * DAY
}

/// A row without its outer 2 points, where the line between two rows is.
fn band(row: usize) -> [f32; 2] {
    [row as f32 * ROW + 2.0, (row + 1) as f32 * ROW - 2.0]
}

fn mid(row: usize) -> f32 {
    (row as f32 + 0.5) * ROW
}

static NONE: BTreeSet<Id> = BTreeSet::new();

struct Drawing {
    plan: Plan,
    schedule: Vec<Scheduled>,
    rows: Vec<usize>,
    row_of: Vec<Option<usize>>,
}

impl Drawing {
    fn new(plan: Plan) -> Self {
        let rows: Vec<usize> = plan.order().to_vec();
        let mut row_of = vec![None; rows.len()];
        for (row, task) in rows.iter().enumerate() {
            row_of[*task] = Some(row);
        }
        Self {
            schedule: plan.schedule(&Zone::utc()),
            plan,
            rows,
            row_of,
        }
    }

    fn draw<'a>(&self, change: impl FnOnce(&mut Look<'a>)) -> Vec<Primitive> {
        self.draw_in(&frame(DAY), change)
    }

    fn draw_in<'a>(&self, frame: &Frame, change: impl FnOnce(&mut Look<'a>)) -> Vec<Primitive> {
        let mut look = Look::new(Unit::Week, &NONE);
        change(&mut look);
        let (rows, row_of) = (&self.rows, &self.row_of);
        draw(&self.plan, &self.schedule, rows, row_of, frame, &look)
    }
}

fn marks(roles: &[Option<PaintRole>]) -> Vec<PaintRole> {
    let ground = [
        PaintRole::Grid,
        PaintRole::NonWorking,
        PaintRole::Background,
        PaintRole::Annotation,
    ];
    let found = roles.iter().flatten().copied();
    found.filter(|role| !ground.contains(role)).collect()
}

/// `GNT-021`, J1.1: of 10 days, half done, the first 5 have the full color and the rest the pale one
/// within an edge of the full color. Nothing stands outside the dates.
#[test]
fn gnt021_a_bar_has_a_full_finished_part_and_a_pale_rest_with_an_edge() {
    let drawing = Drawing::new(plan(vec![task("a", 2, 12).progress(0.5)], vec![]));
    let shapes = drawing.draw(|_| {});
    assert_eq!(top_role(&shapes, x(4.5), mid(0)), Some(PaintRole::Task));
    assert_eq!(top_role(&shapes, x(6.7), mid(0)), Some(PaintRole::Task));
    assert_eq!(top_role(&shapes, x(7.3), mid(0)), Some(PaintRole::Open));
    assert_eq!(top_role(&shapes, x(11.0), mid(0)), Some(PaintRole::Open));
    let open = marks(&column(&shapes, x(10.0), band(0)));
    assert_eq!(open.first(), Some(&PaintRole::Task), "the upper edge");
    assert_eq!(open.last(), Some(&PaintRole::Task), "the lower edge");
    for outside in [x(1.5), x(12.3)] {
        assert!(marks(&column(&shapes, outside, band(0))).is_empty());
    }
}

/// `GNT-021`, `GNT-043`, J1.1: a summary is thinner than a task and has a point at each end; its
/// color is its own.
#[test]
fn gnt021_a_summary_is_a_thin_bar_with_a_point_at_each_end() {
    let drawing = Drawing::new(plan(
        vec![
            Task::group(id("top"), "Top"),
            task("a", 2, 12).parent(id("top")).progress(1.0),
        ],
        vec![],
    ));
    let shapes = drawing.draw(|_| {});
    let middle = tall(&shapes, x(7.0), band(0), PaintRole::Summary);
    let bar = tall(&shapes, x(7.0), band(1), PaintRole::Task);
    assert!(middle > 0.0 && middle < bar, "{middle} against {bar}");
    for end in [[x(2.0), x(3.0)], [x(11.0), x(12.0)]] {
        let steps = (0..48).map(|step| end[0] + step as f32 / 4.0);
        let most = steps
            .map(|at| tall(&shapes, at, band(0), PaintRole::Summary))
            .fold(0.0, f32::max);
        assert!(most > middle, "a point at {end:?}: {most} against {middle}");
    }
}

/// `GNT-021`: a milestone is a diamond around its start: highest there and lower to both sides.
#[test]
fn gnt021_a_milestone_is_a_diamond_at_its_start() {
    let stone = Task::milestone(id("m"), "M", march(10));
    let shapes = Drawing::new(plan(vec![stone], vec![])).draw(|_| {});
    let role = PaintRole::Milestone;
    let high = tall(&shapes, x(10.0), band(0), role);
    assert!(high > 4.0, "{high}");
    for part in [0.25, 0.4] {
        let side = [-part, part].map(|part| tall(&shapes, x(10.0) + part * high, band(0), role));
        assert!(side[0] > 0.0 && side[0] < high, "{side:?} of {high}");
        assert!((side[0] - side[1]).abs() <= 1.0, "{side:?}");
    }
}

/// `GNT-021`: a task without a time has no mark.
#[test]
fn gnt021_a_task_without_a_time_has_no_mark() {
    let idea = Task::group(id("idea"), "Idea");
    let shapes = Drawing::new(plan(vec![idea, task("a", 2, 4)], vec![])).draw(|_| {});
    for step in 0..120 {
        let found = marks(&column(&shapes, step as f32 * 5.0, band(0)));
        assert!(found.is_empty(), "{found:?}");
    }
}

fn line(drawing: &Drawing, kind: DependencyKind) -> Vec<[f32; 2]> {
    let ends = drawing.plan.links()[0];
    line_of(&drawing.schedule, &drawing.row_of, ends, kind, &frame(DAY)).unwrap()
}

fn is_square(points: &[[f32; 2]]) -> bool {
    let straight = |two: &[[f32; 2]]| {
        (two[0][0] - two[1][0]).abs() < 0.01 || (two[0][1] - two[1][1]).abs() < 0.01
    };
    points.len() >= 2 && points.windows(2).all(straight)
}

/// `GNT-022`, J1.1: a line leaves and reaches the sides that its type names, by horizontal and
/// vertical parts. The first task is 4 to 9 March, the second 16 to 21 March.
#[test]
fn gnt022_a_line_joins_the_sides_that_its_type_names() {
    let kinds = [
        (DependencyKind::FinishToStart, 9.0, 16.0),
        (DependencyKind::StartToStart, 4.0, 16.0),
        (DependencyKind::FinishToFinish, 9.0, 21.0),
        (DependencyKind::StartToFinish, 4.0, 21.0),
    ];
    for (kind, from, to) in kinds {
        let drawing = Drawing::new(plan(
            vec![task("a", 4, 9), task("b", 16, 21)],
            vec![link("l", "a", "b").kind(kind)],
        ));
        let points = line(&drawing, kind);
        assert!(is_square(&points), "{kind:?}: {points:?}");
        let [first, last] = [points[0], points[points.len() - 1]];
        // "Just behind its start" is within the first day of the bar.
        assert!((first[0] - x(from)).abs() <= 2.0, "{kind:?}: {points:?}");
        assert!((last[0] - x(to)).abs() <= DAY, "{kind:?}: {points:?}");
        assert!(first[1] >= band(0)[0] && first[1] <= band(0)[1]);
        assert!(last[1] >= band(1)[0] && last[1] <= band(1)[1]);
    }
}

/// `GNT-022`: to a later task there is at most one bend, and the line comes from above or below just
/// behind the start; a bar of a quarter of a day (3 points) is reached in its middle.
#[test]
fn gnt022_a_line_to_a_later_task_has_one_bend_and_comes_from_above() {
    let kind = DependencyKind::FinishToStart;
    for names in [["a", "b"], ["b", "a"]] {
        let days = |name: &str| {
            if name == "a" {
                task(name, 4, 9)
            } else {
                task(name, 16, 21)
            }
        };
        let drawing = Drawing::new(plan(names.map(days).to_vec(), vec![link("l", "a", "b")]));
        let points = line(&drawing, kind);
        assert!(points.len() <= 3, "{points:?}");
        let [before, last] = [points[points.len() - 2], points[points.len() - 1]];
        assert!((before[0] - last[0]).abs() < 0.01, "upright: {points:?}");
        assert!(last[0] > x(16.0) && last[0] < x(17.0), "{points:?}");
    }
    let hour = |hour: i64| {
        let ms = at(16) + hour * 3_600_000;
        rune_kit_extended::model::time::Instant::from_millis(ms).unwrap()
    };
    let short = Task::timed(id("b"), "B", hour(0), hour(6));
    let drawing = Drawing::new(plan(
        vec![task("a", 4, 9), short],
        vec![link("l", "a", "b")],
    ));
    let last = *line(&drawing, kind).last().unwrap();
    assert!(
        (last[0] - x(16.125)).abs() <= 0.5,
        "the middle of 3 points: {last:?}"
    );
}

/// `GNT-022`, J2.2: without a row for one end there is no line, and nothing of it is drawn.
#[test]
fn gnt022_a_dependency_with_a_hidden_end_is_not_drawn() {
    let tasks = vec![task("a", 4, 9), task("b", 16, 21)];
    let mut drawing = Drawing::new(plan(tasks, vec![link("l", "a", "b")]));
    let is_line = |shape: &Primitive| role_of(shape) == Some(PaintRole::Dependency);
    assert!(drawing.draw(|_| {}).iter().any(is_line));
    drawing.rows = vec![0];
    drawing.row_of = vec![Some(0), None];
    assert!(!drawing.draw(|_| {}).iter().any(is_line));
    let ends = drawing.plan.links()[0];
    let kind = DependencyKind::FinishToStart;
    assert!(line_of(&drawing.schedule, &drawing.row_of, ends, kind, &frame(DAY)).is_none());
}

/// `GNT-022`: the line runs behind the bar of the task between, and it is wider at its end, where the
/// arrow head is.
#[test]
fn gnt022_lines_are_behind_the_bars_and_end_with_an_arrow() {
    let drawing = Drawing::new(plan(
        vec![task("a", 4, 9), task("between", 4, 25), task("b", 16, 21)],
        vec![link("l", "a", "b")],
    ));
    let points = line(&drawing, DependencyKind::FinishToStart);
    let last = points[points.len() - 1];
    let shapes = drawing.draw(|_| {});
    let role = PaintRole::Dependency;
    assert!(
        has_role_at(&shapes, last[0], mid(1), role),
        "the line crosses the row"
    );
    assert_eq!(top_role(&shapes, last[0], mid(1)), Some(PaintRole::Open));
    let wide = |y: f32| {
        let steps = (-60..=60).map(|step| last[0] + step as f32 / 4.0);
        steps.filter(|x| has_role_at(&shapes, *x, y, role)).count()
    };
    let head = (1..=24).map(|step| wide(last[1] - step as f32 / 4.0)).max();
    let shaft = wide(mid(1));
    assert!(head.unwrap() > shaft, "{head:?} against {shaft}");
}

/// `GNT-023`, J1.3: Saturday the 7th is shaded and Friday is not; without a calendar nothing is, and
/// neither where a day is less than 6 points wide.
#[test]
fn gnt023_days_off_are_shaded_from_6_points_a_day() {
    let drawing = Drawing::new(plan(vec![task("a", 2, 4)], vec![]));
    let calendar: WorkCalendar = week().holiday(march(12));
    let role = PaintRole::NonWorking;
    let shapes = drawing.draw(|look| look.calendar = Some(&calendar));
    for (day, want) in [(6, false), (7, true), (8, true), (9, false), (12, true)] {
        let shaded = has_role_at(&shapes, x(day as f32 + 0.5), 300.0, role);
        assert_eq!(shaded, want, "{day} March");
    }
    let plain = drawing.draw(|_| {});
    assert!(!plain.iter().any(|shape| role_of(shape) == Some(role)));
    for (per_day, want) in [(6.0, true), (5.9, false)] {
        let shapes = drawing.draw_in(&frame(per_day), |look| look.calendar = Some(&calendar));
        let any = shapes.iter().any(|shape| role_of(shape) == Some(role));
        assert_eq!(any, want, "{per_day} points a day");
    }
}

/// `GNT-024`, J1.3: today has a line in the middle of its day, behind the bars, only where the host
/// names it.
#[test]
fn gnt024_today_is_a_line_in_the_middle_of_the_day_behind_the_bars() {
    let tasks = vec![task("a", 2, 20), task("b", 2, 4)];
    let drawing = Drawing::new(plan(tasks, vec![]));
    let role = PaintRole::Today;
    let shapes = drawing.draw(|look| look.today = Some(march(10)));
    assert!(has_role_at(&shapes, x(10.5), mid(1), role));
    for beside in [10.1, 10.9] {
        assert!(
            !has_role_at(&shapes, x(beside), mid(1), role),
            "a line, no area"
        );
    }
    assert_eq!(top_role(&shapes, x(10.5), mid(0)), Some(PaintRole::Open));
    let none = drawing.draw(|_| {});
    assert!(!none.iter().any(|shape| role_of(shape) == Some(role)));
}

/// `GNT-028`: a pending task has an outline in the pending color, above and below its bar.
#[test]
fn gnt028_a_pending_task_has_an_outline() {
    let drawing = Drawing::new(plan(vec![task("a", 4, 12), task("b", 4, 12)], vec![]));
    let pending: BTreeSet<Id> = [id("b")].into();
    let shapes = drawing.draw(|look| look.pending = &pending);
    let role = PaintRole::Pending;
    // A dashed outline may have a gap at one place, so the whole bar is looked at.
    let any = |row: usize, lower: bool| {
        let half = if lower {
            [mid(row), band(row)[1]]
        } else {
            [band(row)[0], mid(row)]
        };
        (0..90).any(|step| tall(&shapes, x(4.0) + step as f32, half, role) > 0.0)
    };
    assert!(any(1, false) && any(1, true), "above and below");
    assert!(!any(0, false) && !any(0, true), "only the pending one");
}

fn planned(drawing: &Drawing) -> Vec<Option<Scheduled>> {
    let entries = vec![
        Planned::days(id("a"), march(2), march(10)),
        Planned::milestone(id("m"), march(20)),
    ];
    let baseline = Baseline::new("First", entries).unwrap();
    baseline.schedule(&drawing.plan, &Zone::utc())
}

/// `GNT-050`, J6.1: behind the bar of a dated task stands a gray one that reaches beyond it above and
/// below; a planned milestone is a gray diamond. All bars are lower meanwhile, and a task without
/// planned dates has no gray.
#[test]
fn gnt050_planned_dates_stand_as_a_higher_gray_bar_behind() {
    let drawing = Drawing::new(plan(
        vec![
            task("a", 4, 12).progress(1.0),
            Task::milestone(id("m"), "M", march(24)),
            task("plain", 4, 12).progress(1.0),
        ],
        vec![],
    ));
    let dates = planned(&drawing);
    let shapes = drawing.draw(|look| look.planned = &dates);
    let without = drawing.draw(|_| {});
    let gray = PaintRole::Baseline;

    assert!(
        tall(&shapes, x(3.0), band(0), gray) > 0.0,
        "planned two days earlier"
    );
    assert!(
        tall(&shapes, x(11.0), band(0), gray).abs() < 0.01,
        "planned up to 10 March"
    );
    let both = marks(&column(&shapes, x(7.0), band(0)));
    assert_eq!(
        [both.first(), both.last()],
        [Some(&gray), Some(&gray)],
        "{both:?}"
    );
    assert!(both.contains(&PaintRole::Task));

    let high = tall(&shapes, x(20.0), band(1), gray);
    let side = tall(&shapes, x(20.0) + high / 4.0, band(1), gray);
    assert!(side > 0.0 && side < high, "a diamond: {side} of {high}");
    for step in 0..120 {
        let found = column(&shapes, step as f32 * 5.0, band(2));
        assert!(!found.contains(&Some(gray)));
    }
    for row in [0, 2] {
        let [now, before] =
            [&shapes, &without].map(|all| tall(all, x(7.0), band(row), PaintRole::Task));
        assert!(
            now > 0.0 && now < before,
            "row {row}: {now} against {before}"
        );
    }
    let any = without.iter().any(|shape| role_of(shape) == Some(gray));
    assert!(!any, "no baseline, no gray");
}

/// `GNT-050`: beside planned dates the open part of a summary bar has an edge.
#[test]
fn gnt050_the_open_part_of_a_summary_has_an_edge_beside_a_baseline() {
    let drawing = Drawing::new(plan(
        vec![
            Task::group(id("top"), "Top"),
            task("a", 4, 12).parent(id("top")),
        ],
        vec![],
    ));
    let dates = planned(&drawing);
    let shapes = drawing.draw(|look| look.planned = &dates);
    let roles = column(&shapes, x(9.0), band(0));
    let open = roles
        .iter()
        .position(|role| *role == Some(PaintRole::SummaryOpen));
    let open = open.expect("the open part of the summary");
    let edge = roles[..open].iter().rev().flatten().next();
    assert_ne!(edge, Some(&PaintRole::Baseline), "{roles:?}");
    assert!(edge.is_some());
}

fn critical() -> Critical {
    Critical {
        tasks: [id("a"), id("b")].into(),
        links: [id("ab")].into(),
    }
}

/// `GNT-065`, J7.1: critical tasks are drawn in the critical color with a thicker edge; a critical
/// line is wider and above the others.
#[test]
fn gnt065_critical_tasks_and_lines_have_their_color_and_a_second_sign() {
    let drawing = Drawing::new(plan(
        vec![
            task("a", 2, 7).progress(0.2),
            task("c", 2, 7),
            task("b", 9, 14),
        ],
        vec![link("ab", "a", "b"), link("cb", "c", "b")],
    ));
    let critical = critical();
    let shapes = drawing.draw(|look| look.critical = Some(&critical));
    assert_eq!(top_role(&shapes, x(2.5), mid(0)), Some(PaintRole::Critical));
    assert_eq!(
        top_role(&shapes, x(6.0), mid(0)),
        Some(PaintRole::CriticalOpen)
    );
    assert_eq!(top_role(&shapes, x(6.0), mid(1)), Some(PaintRole::Open));
    let edge = [
        tall(&shapes, x(6.0), band(0), PaintRole::Critical),
        tall(&shapes, x(6.0), band(1), PaintRole::Task),
    ];
    assert!(edge[0] > edge[1] && edge[1] > 0.0, "{edge:?}");

    let line = |role: PaintRole| -> Vec<(usize, f32)> {
        let all = shapes.iter().enumerate();
        // Only what crosses the gap between the bars of 7 and 9 March is a line between tasks.
        let all = all
            .filter(|(_, shape)| reach([*shape]).is_some_and(|[a, b]| a <= x(7.5) && b >= x(8.5)));
        let wide = all.filter_map(|(at, shape)| match shape {
            Primitive::Polyline {
                width, role: own, ..
            }
            | Primitive::Segment {
                width, role: own, ..
            } if *own == role => Some((at, *width)),
            _ => None,
        });
        wide.collect()
    };
    let usual = line(PaintRole::Dependency);
    let red = line(PaintRole::Critical);
    assert!(!usual.is_empty() && !red.is_empty());
    let above = red
        .iter()
        .filter(|(at, _)| usual.iter().all(|(other, _)| at > other));
    assert!(
        above.clone().any(|(_, width)| *width > usual[0].1),
        "{red:?} {usual:?}"
    );
}

/// `GNT-065`, J7.1: a task with slack has a dotted line from its end to the latest time, with a stop
/// there. The task ends on 7 March and has to be finished by 14 March.
#[test]
fn gnt065_slack_is_a_dotted_line_with_a_stop() {
    let drawing = Drawing::new(plan(vec![task("c", 2, 7), task("d", 2, 7)], vec![]));
    let latest = [Some(at(14)), None];
    let critical = Critical::default();
    let shapes = drawing.draw(|look| {
        look.critical = Some(&critical);
        look.latest = &latest;
    });
    let dotted = |shape: &&Primitive| {
        matches!(
            shape,
            Primitive::Polyline {
                pattern: StrokePattern::Dotted,
                ..
            }
        )
    };
    let [from, to] = reach(shapes.iter().filter(dotted)).expect("a dotted line");
    assert!(
        (from - x(7.0)).abs() <= 3.0 && (to - x(14.0)).abs() <= 3.0,
        "{from} to {to}"
    );
    let high = |at: f32| marks(&column(&shapes, at, band(0))).len();
    let stop = (-8..=8).map(|step| high(x(14.0) + step as f32 / 4.0)).max();
    let between = (0..20).map(|step| high(x(10.0) + step as f32 / 4.0)).max();
    assert!(
        stop > between,
        "the stop is higher than the line: {stop:?} {between:?}"
    );
    assert!(marks(&column(&shapes, x(10.0), band(1))).is_empty());
    let none = drawing.draw(|_| {});
    assert!(!none.iter().any(|shape| dotted(&shape)));
}

fn reach_of(day: i64, kind: Option<ConstraintKind>) -> [f32; 2] {
    let role = PaintRole::Critical;
    let of = rune_kit_extended::model::plan::Kind::Task;
    let date = march(day);
    let shapes = match kind {
        Some(kind) => constraint_mark(Constraint { kind, date }, of, 0, &frame(DAY), role),
        None => deadline_mark(date, of, 0, &frame(DAY), role),
    };
    assert!(shapes.iter().all(|shape| role_of(shape) == Some(role)));
    reach(&shapes).expect("a mark")
}

/// `GNT-076`, J8.1: a flag stands at the end of its day; a bracket at its date is open to the side
/// that is allowed: later for "no earlier", earlier for "no later".
#[test]
fn gnt076_a_flag_ends_its_day_and_a_bracket_opens_to_the_allowed_side() {
    let flag = reach_of(18, None);
    let end = x(19.0);
    assert!(
        flag[0] <= end + 2.0 && flag[1] >= end - 2.0,
        "{flag:?} at {end}"
    );

    // A start is at the beginning of its day, a finish at the end of its day.
    let cases = [
        (ConstraintKind::StartNoEarlier, x(18.0), true),
        (ConstraintKind::StartNoLater, x(18.0), false),
        (ConstraintKind::FinishNoEarlier, x(19.0), true),
        (ConstraintKind::FinishNoLater, x(19.0), false),
    ];
    for (kind, date, later) in cases {
        let [left, right] = reach_of(18, Some(kind));
        let [before, behind] = [date - left, right - date];
        assert!(
            before >= -2.0 && behind >= -2.0,
            "{kind:?} stands at its date"
        );
        assert_eq!(
            behind > before,
            later,
            "{kind:?}: {left} to {right} at {date}"
        );
    }
}

/// `GNT-076`: what is not kept is drawn in the critical color, what is kept is not.
#[test]
fn gnt076_only_what_is_not_kept_is_critical() {
    let broken = Constraint {
        kind: ConstraintKind::StartNoLater,
        date: march(3),
    };
    let kept = Constraint {
        kind: ConstraintKind::StartNoEarlier,
        date: march(3),
    };
    let tasks = vec![
        task("late", 5, 12).deadline(march(8)),
        task("good", 5, 12).deadline(march(20)),
        task("broken", 5, 12).constraint(broken),
        task("kept", 5, 12).constraint(kept),
        task("plain", 5, 12),
    ];
    let drawing = Drawing::new(plan(tasks, vec![]));
    for (row, want) in [
        (0, Some(true)),
        (1, Some(false)),
        (2, Some(true)),
        (3, Some(false)),
        (4, None),
    ] {
        let shapes = detail_marks(&drawing.plan, &drawing.schedule, &[row], &frame(DAY));
        let red = (!shapes.is_empty()).then(|| {
            shapes
                .iter()
                .any(|shape| role_of(shape) == Some(PaintRole::Critical))
        });
        assert_eq!(red, want, "row {row}");
    }
}

/// `GNT-076`, J8.1: work on 2 to 4 and 7 to 11 March is 8 days; half of it fills the first part and
/// one day of the second. The gap has a dotted line and no bar.
#[test]
fn gnt076_a_split_task_has_parts_joined_by_dots_and_fills_them_in_order() {
    let pause = Timing::Days {
        start: march(5),
        end: march(7),
    };
    let one = task("a", 2, 12).pauses([pause]).progress(0.5);
    let drawing = Drawing::new(plan(vec![one], vec![]));
    let pauses = drawing.plan.pauses(&Zone::utc());
    let shapes = drawing.draw(|look| look.pauses = &pauses);
    let at = |day: f32| top_role(&shapes, x(day), mid(0));
    for day in [2.5, 4.7, 7.5] {
        assert_eq!(at(day), Some(PaintRole::Task), "{day}");
    }
    for day in [8.4, 11.5] {
        assert_eq!(at(day), Some(PaintRole::Open), "{day}");
    }
    let bar = tall(&shapes, x(4.0), band(0), PaintRole::Task);
    for step in 1..24 {
        let gap = marks(&column(&shapes, x(5.0) + 1.0 + step as f32 * 0.9, band(0)));
        assert!((gap.len() as f32 / 4.0) < bar / 2.0, "no bar in the pause");
    }
    let joins = shapes.iter().any(|shape| {
        let across = reach([shape]).is_some_and(|[a, b]| a <= x(5.5) && b >= x(6.5));
        across
            && matches!(
                shape,
                Primitive::Polyline {
                    pattern: StrokePattern::Dotted,
                    ..
                }
            )
    });
    assert!(joins, "a dotted line joins the parts");
}
