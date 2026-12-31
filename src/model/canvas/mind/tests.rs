use super::edit::without;
use super::*;
use crate::model::base::Id;
use crate::model::canvas::{Canvas, Element, Form, Object};

const TEXT: &str = "Trip\n\tWhere\n\t\tSea\n\t\tHills\n\tWhen\n\tWho\n\t\tAnna\n\tWhat\n";

fn mind(flow: MindFlow) -> Mind {
    let mut mind = Mind::from_outline(TEXT).unwrap();
    mind.flow = flow;
    mind
}

fn sized(topic: &Topic, level: usize) -> [f32; 2] {
    let lines = 1 + topic.text.len() / 20;
    let wide = 20.0 + 8.0 * topic.text.len().min(20) as f32;
    [
        wide,
        16.0 * lines as f32 + if level == 0 { 24.0 } else { 8.0 },
    ]
}

fn places(mind: &Mind) -> MindPlaces {
    mind.places(&mut sized, [40.0, 12.0])
}

fn texts(mind: &Mind) -> String {
    mind.root.outline()
}

/// Numbers that look random and are always the same.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695);
        (self.0 >> 33) as usize % sides
    }
}

fn wild(seed: u64, count: usize) -> Mind {
    let mut dice = Dice(seed);
    let mut mind = Mind::new(Topic::new("middle"));
    mind.flow = MindFlow::ALL[dice.roll(3)];
    let mut ways = vec![Vec::new()];
    for i in 0..count {
        let below = ways[dice.roll(ways.len())].clone();
        let long = dice.roll(70);
        let topic = Topic::new(format!("{i} {}", "x".repeat(long)));
        // Later ones can stand beside each other; a limit of levels is not reached here.
        if let Ok(way) = mind.add_below(&below, topic) {
            ways.push(way);
        }
    }
    mind
}

#[test]
fn cnv260_topics_never_overlap_and_stand_away_from_the_middle() {
    for seed in 0..60 {
        let mind = wild(seed, 60);
        let places = places(&mind);
        assert_eq!(places.spots.len(), 61);
        for (i, a) in places.spots.iter().enumerate() {
            let [x, y, w, h] = a.area;
            let inside = x >= -0.01 && y >= -0.01;
            assert!(inside && x + w <= places.size[0] + 0.01 && y + h <= places.size[1] + 0.01);
            for b in &places.spots[i + 1..] {
                let [bx, by, bw, bh] = b.area;
                let apart = x + w <= bx || bx + bw <= x || y + h <= by || by + bh <= y;
                assert!(apart, "{seed}: {:?} {:?}", a, b);
            }
            let Some(before) = a.before.map(|at| &places.spots[at]) else {
                continue;
            };
            let [px, py, pw, ph] = before.area;
            assert!(match (mind.flow, a.left) {
                (MindFlow::Down, _) => y >= py + ph,
                (_, true) => x + w <= px,
                (_, false) => x >= px + pw,
            });
        }
    }
}

#[test]
fn cnv261_both_sides_are_about_even_and_stay_as_topics_come() {
    let mut mind = mind(MindFlow::Both);
    assert_eq!(mind.sides(), [false, false, true, true]);
    let way = mind.add_below(&[], Topic::new("Money")).unwrap();
    assert_eq!(way, [4]);
    assert_eq!(mind.sides(), [false, false, true, true, true]);
    let way = mind.add_beside(&[0], Topic::new("How")).unwrap();
    assert_eq!(way, [1]);
    assert_eq!(mind.sides(), [false, false, false, true, true, true]);
    // The other flows have one side.
    mind.flow = MindFlow::Right;
    assert!(mind.sides().iter().all(|left| !left));
}

#[test]
fn cnv262_each_branch_keeps_its_color() {
    let mut mind = mind(MindFlow::Right);
    let when = mind.color(&[1]);
    assert_ne!(mind.color(&[0]), when);
    assert_eq!(mind.color(&[0, 1]), mind.color(&[0]));
    mind.remove(&[0]).unwrap();
    assert_eq!(mind.color(&[0]), when);
    let red = Some(CanvasColor::Named(Hue::Red));
    mind.paint(&[1], red);
    assert_eq!(mind.color(&[1, 0]), red);
    mind.paint(&[1, 0], when);
    assert_eq!(mind.color(&[1, 0]), when);
    mind.paint(&[1, 0], None);
    assert_eq!(mind.color(&[1, 0]), red);
    assert_eq!(mind.color(&[]), None);
}

#[test]
fn cnv263_a_topic_moves_with_what_follows_from_it() {
    let mut mind = mind(MindFlow::Both);
    // Below another one, where it gets the color of its new branch.
    let way = mind.shift(&[0], &[2], usize::MAX, None).unwrap();
    assert_eq!(way, [1, 1]);
    assert_eq!(
        texts(&mind),
        "Trip\n\tWhen\n\tWho\n\t\tAnna\n\t\tWhere\n\t\t\tSea\n\t\t\tHills\n\tWhat\n"
    );
    assert_eq!(mind.color(&way), mind.color(&[1]));
    // Never below itself, and the middle stays.
    assert_eq!(mind.shift(&[1], &[1, 1], 0, None), None);
    assert_eq!(mind.shift(&[], &[1], 0, None), None);
    // Where it is already nothing changes.
    let before = mind.clone();
    assert_eq!(mind.shift(&[1, 0], &[1], 0, None), None);
    assert_eq!(mind.shift(&[1, 0], &[1], 1, None), None);
    assert_eq!(mind, before);
    // To the other side of the middle.
    let way = mind.shift(&[0], &[], 0, Some(true)).unwrap();
    assert_eq!((way, mind.sides()[0]), (vec![0], true));
}

#[test]
fn cnv264_keys_move_a_topic_among_the_others() {
    let mut mind = mind(MindFlow::Right);
    assert_eq!(mind.nudge(&[0], true), Some(vec![1]));
    assert_eq!(mind.nudge(&[0], false), None);
    assert_eq!(mind.nudge(&[1], false), Some(vec![0]));
    assert_eq!(texts(&mind), TEXT);
    assert_eq!(mind.lower(&[1]), Some(vec![0, 2]));
    assert_eq!(mind.raise(&[0, 2]), Some(vec![1]));
    assert_eq!(texts(&mind), TEXT);
    assert_eq!(mind.raise(&[1]), None);
    assert_eq!(mind.lower(&[0]), None);
    // With two sides it goes over those of the other side.
    mind.flow = MindFlow::Both;
    assert_eq!(mind.nudge(&[1], true), None);
    assert_eq!(mind.nudge(&[2], true), Some(vec![3]));
}

#[test]
fn cnv265_removing_goes_on_beside_it() {
    let mut mind = mind(MindFlow::Right);
    assert_eq!(mind.remove(&[0, 1]), Some(vec![0, 0]));
    assert_eq!(mind.remove(&[0, 0]), Some(vec![0]));
    assert_eq!(mind.remove(&[3]), Some(vec![2]));
    assert_eq!(mind.remove(&[]), None);
    assert_eq!(mind.remove(&[9]), None);
    assert_eq!(without(&[2, 1], &[1]), Some(vec![1, 1]));
    assert_eq!(without(&[1, 1], &[1]), None);
    assert_eq!(without(&[0, 3], &[1]), Some(vec![0, 3]));
    assert_eq!(without(&[0], &[0, 1]), Some(vec![0]));
}

#[test]
fn cnv266_what_is_folded_takes_no_room() {
    let mut mind = mind(MindFlow::Right);
    let open = places(&mind);
    assert!(mind.fold(&[0], true));
    assert!(!mind.fold(&[1], true), "nothing follows from it");
    let folded = places(&mind);
    assert_eq!(folded.spots.len() + 2, open.spots.len());
    assert_eq!(folded.spot(&[0]).unwrap().hidden, 2);
    assert!(folded.size[1] < open.size[1]);
    // A new topic below opens it.
    mind.add_below(&[0], Topic::new("Lake")).unwrap();
    assert_eq!(places(&mind).spots.len(), open.spots.len() + 1);
}

#[test]
fn cnv267_indented_text_becomes_a_map_and_back() {
    for seed in 0..40 {
        let mind = wild(seed, 50);
        let text = texts(&mind);
        let back = Mind::from_outline(&text).unwrap();
        assert_eq!(texts(&back), text);
    }
    let signs = "- Trip\n  * Where\n\n      • Sea\n    + Hills\n  – When";
    let read = Mind::from_outline(signs).unwrap();
    assert_eq!(texts(&read), "Trip\n\tWhere\n\t\tSea\n\t\tHills\n\tWhen\n");
    let two = Mind::from_outline("One\nTwo").unwrap();
    assert_eq!((two.root.text.as_str(), two.root.topics.len()), ("", 2));
    assert_eq!(Mind::from_outline("").unwrap(), Mind::default());
}

#[test]
fn cnv268_more_than_the_limits_is_refused() {
    let many = "x\n".repeat(TOPICS + 1);
    assert!(Mind::from_outline(&many).is_err());
    let deep: String = (0..100_000)
        .map(|i| format!("{}x\n", " ".repeat(i % 500)))
        .collect();
    assert!(Mind::from_outline(&deep).is_err());
    assert!(Mind::from_outline(&"x".repeat(TOPIC_TEXT + 1)).is_err());
    let mut mind = Mind::default();
    let mut way = Vec::new();
    for _ in 0..LEVELS {
        way = mind.add_below(&way, Topic::new("x")).unwrap();
    }
    let before = mind.clone();
    assert!(mind.add_below(&way, Topic::new("x")).is_err());
    assert!(mind.write(&way, &"x".repeat(TOPIC_TEXT + 1)).is_err());
    assert_eq!(mind, before);
    // A canvas refuses it as well.
    let topics = vec![Topic::new("x"); TOPICS];
    let wide = Mind::new(Topic {
        topics,
        ..Topic::default()
    });
    let form = Form::Object(Box::new(Object::Mind(wide)));
    let element = Element::new(Id::new("m"), form, [0.0, 0.0, 10.0, 10.0]);
    assert!(Canvas::new().add(element).is_err());
}

#[test]
fn cnv269_steps_go_to_the_nearest_topic() {
    let mind = mind(MindFlow::Both);
    let places = places(&mind);
    let go = |way: &[usize], step| places.next(way, step).map(|s| s.way.clone());
    assert_eq!(go(&[0], MindStep::Left), Some(vec![]));
    assert_eq!(go(&[2], MindStep::Right), Some(vec![]));
    assert_eq!(go(&[0], MindStep::Down), Some(vec![1]));
    assert_eq!(go(&[1], MindStep::Down), None);
    assert_eq!(go(&[2], MindStep::Left), Some(vec![2, 0]));
    assert!(go(&[], MindStep::Left).is_some_and(|way| way[0] >= 2));
    assert!(go(&[], MindStep::Right).is_some_and(|way| way[0] < 2));
    let mut down = mind.clone();
    down.flow = MindFlow::Down;
    let places = super::tests::places(&down);
    let go = |way: &[usize], step| places.next(way, step).map(|s| s.way.clone());
    assert_eq!(go(&[0], MindStep::Up), Some(vec![]));
    assert_eq!(go(&[0], MindStep::Right), Some(vec![1]));
}

#[test]
fn cnv270_a_dragged_topic_goes_below_or_beside_the_nearest_one() {
    let mut mind = mind(MindFlow::Both);
    let places = places(&mind);
    let when = places.spot(&[1]).unwrap().area;
    let on = [when[0] + when[2] / 2.0, when[1] + when[3] / 2.0];
    let drop = places.drop_at(on, &[0]).unwrap();
    assert_eq!((drop.below.as_slice(), drop.mark), (&[1][..], None));
    let above = [on[0], when[1] + 1.0];
    let drop = places.drop_at(above, &[3]).unwrap();
    assert_eq!((drop.below.len(), drop.at, drop.left), (0, 1, Some(false)));
    assert!(drop.mark.is_some());
    let way = mind.shift(&[3], &drop.below, drop.at, drop.left).unwrap();
    assert_eq!(texts(&mind).lines().nth(4), Some("\tWhat"));
    assert!(!mind.sides()[way[0]]);
    // The own branch takes nothing, and far away is nothing.
    let sea = places.spot(&[0, 0]).unwrap().area;
    let drop = places.drop_at([sea[0] + 1.0, sea[1] + 8.0], &[0]);
    assert!(drop.is_none_or(|d| !d.below.starts_with(&[0])));
    assert_eq!(places.drop_at([-500.0, 0.0], &[0]), None);
}

#[test]
fn cnv260_lines_go_from_edge_to_edge() {
    for flow in MindFlow::ALL {
        let mind = mind(flow);
        let places = places(&mind);
        for spot in &places.spots[1..] {
            let before = &places.spots[spot.before.unwrap()];
            let line = mind_link(before, spot, flow);
            for (at, area) in [(line[0], before.area), (line[line.len() - 1], spot.area)] {
                let [x, y, w, h] = area;
                let on = if flow == MindFlow::Down {
                    [y, y + h].iter().any(|e| (at[1] - e).abs() < 0.01)
                } else {
                    [x, x + w].iter().any(|e| (at[0] - e).abs() < 0.01)
                };
                assert!(on, "{flow:?} {at:?} {area:?}");
            }
        }
    }
}

#[test]
fn cnv266_topics_stay_on_their_side_when_one_is_folded() {
    let text = "Trip\n\tA\n\t\t1\n\t\t2\n\t\t3\n\t\t4\n\t\t5\n\tB\n\tC\n";
    let mut mind = Mind::from_outline(text).unwrap();
    let sides = mind.sides();
    assert!(mind.fold(&[0], true));
    assert_eq!(mind.sides(), sides);
    assert!(mind.fold(&[0], false));
    assert_eq!(mind.sides(), sides);
}
