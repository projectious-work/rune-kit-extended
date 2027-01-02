//! Mind maps on the canvas, `CNV-260` to `CNV-270`: the model.

use rune_kit_extended::model::canvas::{
    Hue, Mind, MindFlow, MindPlaces, MindSpot, MindStep, Topic,
};

use crate::rig::{close, named, overlap};

/// Root with the branches A (A1, A2), B, C (C1).
pub fn sample() -> Mind {
    Mind::from_outline("Root\n\tA\n\t\tA1\n\t\tA2\n\tB\n\tC\n\t\tC1").unwrap()
}

pub fn topic<'a>(mind: &'a Mind, way: &[usize]) -> &'a str {
    &mind.get(way).unwrap().text
}

fn star(count: usize) -> Mind {
    let mut mind = Mind::new(Topic::new("Root"));
    for n in 0..count {
        mind.add_below(&[], Topic::new(format!("T{n}"))).unwrap();
    }
    mind
}

/// Each topic is 80 by 24 points, with 40 points between levels and 10 between neighbors.
fn placed(mind: &Mind) -> MindPlaces {
    mind.places(&mut |_, _| [80.0, 24.0], [40.0, 10.0])
}

fn at<'a>(places: &'a MindPlaces, way: &[usize]) -> &'a MindSpot {
    places
        .spot(way)
        .unwrap_or_else(|| panic!("no place for {way:?}"))
}

fn middle(spot: &MindSpot) -> [f32; 2] {
    let [x, y, w, h] = spot.area;
    [x + w / 2.0, y + h / 2.0]
}

/// `CNV-260`: no two topics overlap, and each stands beyond the one before it.
#[test]
fn cnv260_topics_stand_beyond_the_one_before_without_overlap() {
    for flow in MindFlow::ALL {
        let mut mind = sample();
        mind.flow = flow;
        let places = placed(&mind);
        assert_eq!(places.spots.len(), 7);
        for (n, one) in places.spots.iter().enumerate() {
            for other in &places.spots[n + 1..] {
                assert!(!overlap(one.area, other.area), "{flow:?}");
            }
            let Some((_, before)) = one.way.split_last() else {
                continue;
            };
            let (own, before) = (one.area, at(&places, before).area);
            match flow {
                MindFlow::Down => assert!(own[1] >= before[1] + before[3], "{flow:?}"),
                _ if one.left => assert!(own[0] + own[2] <= before[0], "{flow:?}"),
                _ => assert!(own[0] >= before[0] + before[2], "{flow:?}"),
            }
        }
        let both = places.spots.iter().any(|s| s.left);
        assert_eq!(both, flow == MindFlow::Both, "{flow:?}");
    }
}

/// `CNV-260`: each topic stands in the middle of those below it.
#[test]
fn cnv260_a_topic_stands_in_the_middle_of_those_below() {
    // Each branch has as much below it, so that the middle of the next ones is that of all that follow.
    let even = "Root\n\tA\n\t\tA1\n\t\tA2\n\tB\n\t\tB1\n\t\tB2\n\tC\n\t\tC1\n\t\tC2";
    for (flow, axis) in [(MindFlow::Right, 1), (MindFlow::Down, 0)] {
        let mut mind = Mind::from_outline(even).unwrap();
        mind.flow = flow;
        let places = placed(&mind);
        for spot in &places.spots {
            let below = mind.get(&spot.way).unwrap().topics.len();
            if below == 0 {
                continue;
            }
            let of = |n: usize| {
                let way: Vec<usize> = spot.way.iter().copied().chain([n]).collect();
                middle(at(&places, &way))[axis]
            };
            let between = f32::midpoint(of(0), of(below - 1));
            assert!(
                close(middle(spot)[axis], between, 1.0),
                "{flow:?} {:?}",
                spot.way
            );
        }
    }
}

/// `CNV-261`: both sides have about the same number, and others stay on their side.
#[test]
fn cnv261_the_sides_are_even_and_topics_stay_on_theirs() {
    let mut mind = star(6);
    mind.flow = MindFlow::Both;
    let sides = mind.sides();
    assert_eq!(sides.iter().filter(|left| **left).count(), 3);
    let of = |mind: &Mind| -> Vec<(String, bool)> {
        let all = mind.root.topics.iter().map(|t| t.text.clone());
        all.zip(mind.sides()).collect()
    };
    let check = |mind: &Mind, before: &[(String, bool)]| {
        for (text, side) in of(mind) {
            if let Some(old) = before.iter().find(|b| b.0 == text) {
                assert_eq!(old.1, side, "{text}");
            }
        }
    };
    let before = of(&mind);
    mind.remove(&[1]);
    check(&mind, &before);
    let before = of(&mind);
    mind.add_below(&[], Topic::new("new")).unwrap();
    mind.add(&[], 0, Topic::new("first")).unwrap();
    check(&mind, &before);
    let left = mind.sides().iter().filter(|left| **left).count();
    assert!((3..=4).contains(&left), "{left} of 7");
}

/// `CNV-262`: each branch has a color, which topics below share and which stays.
#[test]
fn cnv262_a_branch_keeps_its_color() {
    let mut mind = sample();
    let branch = |mind: &Mind, text: &str| {
        let at = mind.root.topics.iter().position(|t| t.text == text);
        mind.color(&[at.unwrap()])
    };
    let colors = ["A", "B", "C"].map(|text| branch(&mind, text));
    assert!(colors.iter().all(Option::is_some));
    assert_eq!(mind.color(&[0, 1]), colors[0]);
    assert_eq!(mind.color(&[2, 0]), colors[2]);
    mind.add(&[], 0, Topic::new("N")).unwrap();
    assert_eq!(["A", "B", "C"].map(|text| branch(&mind, text)), colors);
    mind.shift(&[3], &[], 0, None).expect("C moves");
    assert_eq!(["A", "B", "C"].map(|text| branch(&mind, text)), colors);
    let gone = mind.root.topics.iter().position(|t| t.text == "A").unwrap();
    mind.remove(&[gone]);
    assert_eq!(["B", "C"].map(|text| branch(&mind, text)), colors[1..]);
}

/// `CNV-262`: a color that the user gives goes to what follows from the topic.
#[test]
fn cnv262_a_given_color_goes_to_what_follows() {
    let mut mind = sample();
    let red = Some(named(Hue::Red));
    mind.paint(&[0], red);
    for way in [&[0][..], &[0, 0], &[0, 1]] {
        assert_eq!(mind.color(way), red);
    }
    mind.add_below(&[0, 0], Topic::new("A11")).unwrap();
    assert_eq!(mind.color(&[0, 0, 0]), red);
    let blue = Some(named(Hue::Blue));
    mind.paint(&[0, 0], blue);
    assert_eq!(mind.color(&[0, 0, 0]), blue);
    assert_eq!(mind.color(&[0, 1]), red);
}

/// `CNV-263`: what follows from a topic moves with it; some moves are refused.
#[test]
fn cnv263_a_branch_moves_as_a_whole() {
    let mut mind = sample();
    let now = mind.shift(&[0], &[1], 0, None).expect("A goes below B");
    assert_eq!(topic(&mind, &now), "A");
    assert_eq!(
        mind.root.outline().trim_end(),
        "Root\n\tB\n\t\tA\n\t\t\tA1\n\t\t\tA2\n\tC\n\t\tC1"
    );
    let before = mind.clone();
    assert_eq!(mind.shift(&[0], &[0, 0], 0, None), None);
    assert_eq!(mind.shift(&[0], &[0], 0, None), None);
    assert_eq!(mind.shift(&[], &[1], 0, None), None);
    assert_eq!(mind, before);
}

/// `CNV-264`: the steps of a topic among its neighbors, below the one before it, and beside the one above.
#[test]
fn cnv264_a_topic_goes_one_step() {
    let mut mind = sample();
    let now = mind.nudge(&[0], true).expect("A goes on");
    assert_eq!((topic(&mind, &now), now.as_slice()), ("A", &[1][..]));
    let now = mind.lower(&[1]).expect("A goes below B");
    assert_eq!((topic(&mind, &now), now.as_slice()), ("A", &[0, 0][..]));
    let now = mind.raise(&[0, 0]).expect("A goes beside B");
    assert_eq!((topic(&mind, &now), now.as_slice()), ("A", &[1][..]));
    assert_eq!(mind.nudge(&[0], false), None);
    assert_eq!(mind.lower(&[0]), None);
}

/// `CNV-265`: after a removal the topic beside it is chosen, or the one before it.
#[test]
fn cnv265_a_neighbor_is_chosen_after_a_removal() {
    let mut mind = sample();
    let now = mind.remove(&[1]).expect("B goes");
    assert_eq!(now.len(), 1);
    assert!(mind.get(&now).is_some());
    assert_eq!(mind.remove(&[1]), Some(vec![0]), "C was the last one");
    assert_eq!(mind.remove(&[0, 1]), Some(vec![0, 0]));
    assert_eq!(mind.remove(&[0, 0]), Some(vec![0]));
    assert_eq!(mind.remove(&[]), None, "the middle stays");
}

/// `CNV-266`: a folded topic hides what follows and gives its room to the others.
#[test]
fn cnv266_a_folded_topic_hides_what_follows() {
    let mut mind = Mind::from_outline("Root\n\tA\n\t\tA1\n\t\t\tA11\n\t\tA2\n\t\tA3\n\tB").unwrap();
    mind.flow = MindFlow::Right;
    let open = placed(&mind);
    assert!(mind.fold(&[0], true));
    let folded = placed(&mind);
    assert_eq!(folded.spots.len(), 3);
    assert!(folded.spot(&[0, 0]).is_none());
    // A1, A11, A2 and A3.
    assert_eq!(at(&folded, &[0]).hidden, 4);
    assert_eq!(at(&folded, &[1]).hidden, 0);
    assert!(folded.size[1] < open.size[1]);
    mind.add_below(&[0], Topic::new("A4")).unwrap();
    assert!(!mind.get(&[0]).unwrap().folded);
    assert!(placed(&mind).spot(&[0, 3]).is_some());
}

/// `CNV-267`: text with tabs, spaces or signs of lists becomes a map, which is written with tabs.
#[test]
fn cnv267_a_map_is_read_from_indented_text() {
    let wanted = "Root\n\tA\n\t\tA1\n\tB";
    for text in [
        wanted,
        "Root\n  A\n    A1\n  B",
        "- Root\n  - A\n    - A1\n  - B",
        "* Root\n    * A\n        * A1\n    * B\n",
    ] {
        let mind = Mind::from_outline(text).unwrap();
        assert_eq!(mind.root.outline().trim_end(), wanted, "{text:?}");
    }
    let several = Topic::from_outline("One\n\tTwo\nThree").unwrap();
    assert_eq!(several.len(), 2);
    assert_eq!(several[1].text, "Three");
}

/// `CNV-268`: at most 1,000 topics, 40 levels below the middle and 2,000 bytes in a topic.
#[test]
fn cnv268_a_change_beyond_a_limit_is_refused() {
    let mut mind = star(999);
    let before = mind.clone();
    assert!(mind.add_below(&[], Topic::new("one more")).is_err());
    assert!(mind.add_beside(&[0], Topic::new("one more")).is_err());
    assert_eq!(mind, before);
    let deep = |levels: usize| -> String {
        let lines = (0..=levels).map(|n| format!("{}t{n}", "\t".repeat(n)));
        lines.collect::<Vec<_>>().join("\n")
    };
    let mut mind = Mind::from_outline(&deep(40)).unwrap();
    let before = mind.clone();
    assert!(mind.add_below(&[0; 40], Topic::new("x")).is_err());
    assert_eq!(mind, before);
    assert!(Mind::from_outline(&deep(41)).is_err());
    let mut mind = sample();
    mind.write(&[0], &"x".repeat(2_000)).unwrap();
    let before = mind.clone();
    assert!(mind.write(&[1], &"x".repeat(2_001)).is_err());
    assert!(mind.add_below(&[1], Topic::new("x".repeat(2_001))).is_err());
    assert_eq!(mind, before);
}

/// `CNV-269`: an arrow key leads to the next topic in its direction.
#[test]
fn cnv269_a_step_leads_to_the_next_topic() {
    let mut mind = sample();
    mind.flow = MindFlow::Right;
    let places = placed(&mind);
    let next = |way: &[usize], step| places.next(way, step).map(|s| s.way.clone());
    assert_eq!(next(&[], MindStep::Right).unwrap().len(), 1);
    assert_eq!(next(&[], MindStep::Left), None);
    assert_eq!(next(&[0], MindStep::Down), Some(vec![1]));
    assert_eq!(next(&[1], MindStep::Up), Some(vec![0]));
    assert_eq!(next(&[1], MindStep::Left), Some(vec![]));
    assert_eq!(next(&[2], MindStep::Right), Some(vec![2, 0]));
    mind.flow = MindFlow::Down;
    let places = placed(&mind);
    let next = |way: &[usize], step| places.next(way, step).map(|s| s.way.clone());
    assert_eq!(next(&[0], MindStep::Right), Some(vec![1]));
    assert_eq!(next(&[1], MindStep::Up), Some(vec![]));
}

/// `CNV-270`: a topic is dropped below the nearest one, or before or after it at its edges.
#[test]
fn cnv270_a_drop_goes_below_before_or_after() {
    for (flow, axis) in [(MindFlow::Right, 1), (MindFlow::Down, 0)] {
        let mut mind = star(4);
        mind.flow = flow;
        let places = placed(&mind);
        let area = at(&places, &[1]).area;
        let point = |share: f32| {
            let mut at = [area[0] + area[2] / 2.0, area[1] + area[3] / 2.0];
            at[axis] = area[axis] + area[axis + 2] * share;
            at
        };
        let drop = |share: f32| {
            let found = places.drop_at(point(share), &[3]).expect("a place");
            (found.below, found.at)
        };
        assert_eq!(drop(0.5), (vec![1], 0), "{flow:?}");
        assert_eq!(drop(0.03), (vec![], 1), "{flow:?}");
        assert_eq!(drop(0.97), (vec![], 2), "{flow:?}");
        let far = [places.size[0] + 1_000.0, 0.0];
        assert!(places.drop_at(far, &[3]).is_none());
    }
}

/// `CNV-270`: farther than 60 points from all topics nothing changes.
#[test]
fn cnv270_a_drop_far_from_all_topics_changes_nothing() {
    let mut mind = star(2);
    mind.flow = MindFlow::Right;
    let places = placed(&mind);
    let right = places.spots.iter().map(|s| s.area[0] + s.area[2]);
    let right = right.fold(f32::MIN, f32::max);
    let y = middle(at(&places, &[0]))[1];
    assert!(places.drop_at([right + 55.0, y], &[1]).is_some());
    assert!(places.drop_at([right + 65.0, y], &[1]).is_none());
}
