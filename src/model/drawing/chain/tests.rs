//! `relations-and-chains@v1`: the checks and the courses.

use super::places::{Heading, Placed, Places};
use super::{
    Chain, ChainBranch, ChainStep, Course, MOST_CHAIN_BRANCHES, MOST_CHAIN_STEPS, StepShape,
    StepState,
};
use crate::model::base::{Id, ModelError};
use crate::model::drawing::tests::{measure, number};
use crate::model::drawing::{Dash, Mark, Picture, Sketch, Spacing, Tip, Weight};
use crate::model::graph::Direction;

const SHAPES: [StepShape; 8] = [
    StepShape::Box,
    StepShape::Round,
    StepShape::Diamond,
    StepShape::Hexagon,
    StepShape::Cylinder,
    StepShape::Document,
    StepShape::Signal,
    StepShape::Arrow,
];

fn pen() -> Sketch<'static> {
    Sketch::new(&measure, &number, Spacing::default())
}

fn steps(name: &str, count: usize) -> Vec<ChainStep> {
    let step = |n: usize| ChainStep::new(format!("{name}{n}"), format!("Step {n}"));
    (0..count).map(step).collect()
}

fn places(course: Course, steps: Vec<ChainStep>, branches: Vec<ChainBranch>) -> Places {
    Places::of(
        &Chain::new(course, steps, branches).expect("a chain"),
        &pen(),
    )
}

fn overlap(a: &Placed, b: &Placed) -> bool {
    (0..2).all(|i| a.rect[i] < b.rect[i] + b.rect[i + 2] && b.rect[i] < a.rect[i] + a.rect[i + 2])
}

fn apart(places: &Places) {
    for (at, a) in places.steps.iter().enumerate() {
        for b in &places.steps[at + 1..] {
            // The point of a band lies in the notch of the next one.
            let bands = [a, b].iter().all(|p| p.shape == StepShape::Signal);
            assert!(bands || !overlap(a, b), "{a:?} {b:?}");
        }
    }
}

#[test]
fn rch_050_wrong_data_is_refused_with_its_reason() {
    let line = Course::default();
    let new = |course, branch| Chain::new(course, steps("a", 3), vec![branch]);
    let id = Id::new("x");
    let unknown = Err(ModelError::UnknownId { id });
    assert_eq!(new(line, ChainBranch::new("x", steps("b", 1))), unknown);
    let back = ChainBranch::new("a1", steps("b", 1)).into("a1");
    assert_eq!(new(line, back), Err(ModelError::InvalidDomain));
    let empty = ChainBranch::new("a1", Vec::new());
    assert_eq!(new(line, empty), Err(ModelError::InvalidDomain));
    let circle = new(Course::Circle, ChainBranch::new("a1", steps("b", 1)));
    assert_eq!(circle, Err(ModelError::InvalidDomain));
    let id = Id::new("a0");
    let twice = Err(ModelError::DuplicateId { id });
    assert_eq!(new(line, ChainBranch::new("a1", steps("a", 1))), twice);
    let rows = Chain::new(Course::Rows(0), steps("a", 3), Vec::new());
    assert_eq!(rows, Err(ModelError::InvalidDomain));
    let many = Chain::new(line, steps("a", MOST_CHAIN_STEPS + 1), Vec::new());
    assert_eq!(many, Err(ModelError::LimitExceeded { limit: "steps" }));
    let branches =
        (0..=MOST_CHAIN_BRANCHES).map(|n| ChainBranch::new("a0", steps(&format!("b{n}-"), 1)));
    let many = Chain::new(line, steps("a", 1), branches.collect());
    assert_eq!(many, Err(ModelError::LimitExceeded { limit: "branches" }));
}

#[test]
fn rch_051_a_line_has_all_steps_on_one_height_in_every_shape() {
    for direction in [Direction::Right, Direction::Down] {
        for a in SHAPES {
            for b in SHAPES {
                let mut all = steps("a", 4);
                all[1] = all[1].clone().shape(a);
                all[2] = all[2].clone().shape(b);
                let places = places(Course::Line(direction), all, Vec::new());
                apart(&places);
                let across = usize::from(direction == Direction::Right);
                for placed in &places.steps {
                    let middle = placed.rect[across] + placed.rect[across + 2] / 2.0;
                    assert!(middle.abs() < 0.1);
                }
            }
        }
    }
}

#[test]
fn rch_052_bands_and_wide_arrows_need_no_arrows_between_them() {
    let bands = steps("a", 5)
        .into_iter()
        .map(|s| s.shape(StepShape::Signal));
    let bands = places(Course::default(), bands.collect(), Vec::new());
    assert_eq!(bands.leads, []);
    let flat: Vec<_> = bands.steps.iter().map(|s| s.flat).collect();
    assert_eq!(flat, [true, false, false, false, false]);
    let mut mixed = steps("a", 3);
    mixed[1] = mixed[1].clone().shape(StepShape::Arrow);
    assert_eq!(places(Course::default(), mixed, Vec::new()).leads, []);
    assert_eq!(
        places(Course::default(), steps("a", 3), Vec::new())
            .leads
            .len(),
        2
    );
}

#[test]
fn rch_053_branches_stand_beside_the_chain_and_come_back() {
    for direction in [Direction::Right, Direction::Down] {
        let branches = vec![
            ChainBranch::new("a0", steps("b", 3)).into("a3"),
            ChainBranch::new("a1", steps("c", 1)).into("a2"),
            ChainBranch::new("a1", steps("d", 2)).other_side(),
            ChainBranch::new("a3", steps("e", 1)),
        ];
        let places = places(Course::Line(direction), steps("a", 5), branches);
        apart(&places);
        let along = usize::from(direction == Direction::Down);
        let start = |at: usize| places.steps[at].rect[along];
        let end = |at: usize| start(at) + places.steps[at].rect[along + 2];
        // The step waits for the branch that comes back to it.
        assert!(start(3) + places.steps[3].rect[along + 2] / 2.0 > end(7));
        let across = |at: usize| places.steps[at].rect[1 - along];
        assert!(
            across(8) > across(0) && across(5) > across(8),
            "the short one is nearer"
        );
        assert!(across(9) < across(0), "on the other side");
        // Four arrows in the chain, three in the branches, four out and two back.
        assert_eq!(places.leads.len(), 13);
    }
}

#[test]
fn rch_054_rows_turn_at_their_ends() {
    let places = places(Course::Rows(3), steps("a", 8), Vec::new());
    apart(&places);
    let left = |at: usize| places.steps[at].rect[0];
    assert_eq!(
        [left(2), left(3)],
        [left(2); 2],
        "the next row begins below"
    );
    assert!(left(4) < left(3) && left(7) > left(6));
    assert_eq!(places.steps[4].heading, Heading::Left);
    assert_eq!(places.leads.len(), 7);
}

#[test]
fn rch_055_a_circle_leads_back_to_its_first_step() {
    for count in 1..25 {
        let places = places(Course::Circle, steps("a", count), Vec::new());
        apart(&places);
        assert_eq!(places.leads.len(), if count > 1 { count } else { 0 });
        for lead in &places.leads {
            for step in &places.steps {
                let [x, y, w, h] = step.rect;
                let middle = lead.points[lead.points.len() / 2];
                let inside =
                    middle[0] > x && middle[0] < x + w && middle[1] > y && middle[1] < y + h;
                assert!(!inside, "{count}");
            }
        }
    }
}

#[test]
fn rch_056_every_step_can_be_selected_and_read() {
    let mut all = steps("a", 3);
    all[1] = all[1].clone().detail("Sales").state(StepState::Done);
    let chain = Chain::new(
        Course::default(),
        all,
        vec![ChainBranch::new("a0", steps("b", 1))],
    );
    let mut pen = pen();
    chain.expect("a chain").sketch(&mut pen);
    let drawing = pen.finish();
    let read: Vec<_> = drawing.parts().iter().map(|p| p.name.as_str()).collect();
    assert_eq!(read, ["Step 0", "ChainStep 1", "ChainStep 2", "Step 0"]);
    assert_eq!(drawing.parts()[1].detail, "Sales; done; then ChainStep 2");
    assert_eq!(drawing.parts()[0].detail, "then ChainStep 1, ChainStep 0");
    assert_eq!(drawing.summary(), "4 steps");
    let arrows = drawing
        .marks()
        .iter()
        .filter(|m| matches!(m, Mark::Line { stroke, .. } if stroke.tips[1] == Tip::Arrow));
    assert_eq!(arrows.count(), 3);
}

#[test]
fn rch_057_long_names_break_and_the_longest_chain_is_drawn() {
    let long = "word ".repeat(2_000) + &"W".repeat(2_000);
    let all = (0..MOST_CHAIN_STEPS).map(|n| {
        let step = ChainStep::new(n.to_string(), long.as_str()).detail(long.as_str());
        step.via(long.as_str()).shape(SHAPES[n % SHAPES.len()])
    });
    let all: Vec<_> = all.collect();
    let courses = [Course::default(), Course::Rows(7), Course::Circle];
    for course in courses {
        let chain = Chain::new(course, all.clone(), Vec::new()).expect("a chain");
        let mut pen = pen();
        chain.sketch(&mut pen);
        let drawing = pen.finish();
        assert!(!drawing.is_cut());
        assert_eq!(drawing.parts().len(), MOST_CHAIN_STEPS);
    }
    let one = places(Course::default(), all[..1].to_vec(), Vec::new());
    assert_eq!(one.steps[0].words.lines.len(), 3);
    let none = Chain::new(Course::Circle, Vec::new(), Vec::new()).expect("a chain");
    let mut pen = pen();
    none.sketch(&mut pen);
    assert_eq!(pen.finish().size(), [0.0, 0.0]);
}

#[test]
fn rch_058_every_state_has_a_sign() {
    let look = |state: StepState| {
        let step = ChainStep::new("a", "A").state(state);
        let chain = Chain::new(Course::default(), vec![step], Vec::new());
        let mut pen = pen();
        chain.expect("a chain").sketch(&mut pen);
        let drawing = pen.finish();
        let outline = drawing.marks().iter().find_map(|mark| match mark {
            Mark::Box { paint, .. } => paint.outline,
            _ => None,
        });
        let check = drawing
            .marks()
            .iter()
            .any(|m| matches!(m, Mark::Line { .. }));
        (outline.map(|o| (o.weight, o.dash)), check)
    };
    let done = Some((Weight::Outline, Dash::Solid));
    assert_eq!(look(StepState::Done), (done, true));
    let current = Some((Weight::Strong, Dash::Solid));
    assert_eq!(look(StepState::Current), (current, false));
    let ahead = Some((Weight::Outline, Dash::Dashed));
    assert_eq!(look(StepState::Ahead), (ahead, false));
}
