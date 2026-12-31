use super::*;

const SIZE: [f32; 2] = [640.0, 320.0];

fn mind() -> Mind {
    Mind::from_outline("Trip\n\tWhere\n\t\tSea\n\tWhen\n\tWho\n\tWhat").unwrap()
}

fn gauge() -> Gauge {
    Gauge::new(&Kit::neutral(false))
}

/// Where the topic in the middle is, seen from the first left top corner.
fn middle(state: &MindState, mind: &Mind, size: [f32; 2], corner: [f32; 2]) -> [f32; 2] {
    let shown = state.shown(mind, &gauge(), size);
    let [x, y, w, h] = shown.places.spots[0].area;
    [
        corner[0] + shown.off[0] + (x + w / 2.0) * shown.scale,
        corner[1] + shown.off[1] + (y + h / 2.0) * shown.scale,
    ]
}

#[test]
fn cnv272_the_middle_stays_where_it_is_as_the_map_grows() {
    let gauge = gauge();
    let mut state = MindState::default();
    let (mut now, mut size, mut corner) = (mind(), SIZE, [0.0; 2]);
    let first = middle(&state, &now, size, corner);
    let at = [vec![2], vec![0], vec![0, 0], vec![1]];
    for (step, way) in at.into_iter().enumerate() {
        state.act(&now, Act::Choose(way), &gauge, size);
        let long = Act::Type(format!("A rather long topic with the number {step}"));
        for (act, text) in [(long, ""), (Act::Below, "another"), (Act::Done, "")] {
            if let Some(change) = state.act(&now, act, &gauge, size).change {
                (now, size) = (change.mind, change.size);
                corner = [0, 1].map(|i| corner[i] + change.shift[i]);
            }
            if let Some(writing) = state.writing.as_mut().filter(|_| !text.is_empty()) {
                writing.edit.text = text.into();
                state.typed();
            }
            let here = middle(&state, &now, size, corner);
            let far = (here[0] - first[0]).hypot(here[1] - first[1]);
            assert!(far < 0.1, "{step}: {here:?} {first:?}");
        }
    }
    assert_eq!(now.root.count(), 10);
}

#[test]
fn cnv273_a_new_topic_without_a_text_goes_away() {
    let gauge = gauge();
    let mut state = MindState::default();
    let map = mind();
    state.act(&map, Act::Choose(vec![0]), &gauge, SIZE);
    assert!(state.act(&map, Act::Beside, &gauge, SIZE).change.is_none());
    assert!(state.writing.is_some());
    assert_eq!(state.at, [1]);
    // A press on the topic behind the new one still means that one.
    let shown = state.shown(&map, &gauge, SIZE);
    let [x, y, w, h] = shown.places.spot(&[2]).unwrap().area;
    let at = [x + w / 2.0, y + h / 2.0];
    let at = [0, 1].map(|i| shown.off[i] + at[i] * shown.scale);
    let (held, act) = state.pressed(&map, at, 1, &gauge, SIZE);
    assert_eq!(held, Some(vec![1]));
    assert!(state.act(&map, act, &gauge, SIZE).change.is_none());
    assert_eq!(map.get(&state.at).unwrap().text, "When");
    // Leaving the object gives what was written so far, and nothing for what was not.
    state.act(&map, Act::Below, &gauge, SIZE);
    assert_eq!(state.finish(&map), None);
    state.act(&map, Act::Type("Where to?".into()), &gauge, SIZE);
    let (left, size) = state.finish(&map).unwrap();
    assert_eq!(left.root.topics[1].text, "Where to?");
    assert!(size.is_some());
}

#[test]
fn cnv264_the_direction_of_a_key_is_that_on_the_screen() {
    let gauge = gauge();
    let mut state = MindState::default();
    let map = mind();
    let mut go = |map: &Mind, way: &[usize], step| {
        state.act(map, Act::Choose(way.to_vec()), &gauge, SIZE);
        let done = state.act(map, Act::Move(step), &gauge, SIZE);
        (done.change.is_some(), state.at.clone())
    };
    // On the left the middle is to the right.
    assert_eq!(go(&map, &[3], MindStep::Left), (true, vec![2, 0]));
    assert_eq!(go(&map, &[3], MindStep::Right), (false, vec![3]));
    assert_eq!(go(&map, &[1], MindStep::Right), (true, vec![0, 1]));
    assert_eq!(go(&map, &[0, 0], MindStep::Left), (true, vec![1]));
    assert_eq!(go(&map, &[1], MindStep::Up), (true, vec![0]));
}

#[test]
fn cnv268_a_full_map_says_so() {
    let topics = vec![crate::model::canvas::Topic::new("x"); crate::model::canvas::TOPICS - 1];
    let mut map = Mind::default();
    map.root.topics = topics;
    let mut state = MindState::default();
    let done = state.act(&map, Act::Below, &gauge(), SIZE);
    assert!(done.refused && done.change.is_none() && state.writing.is_none());
    let done = state.act(&map, Act::Paste("a\nb".into()), &gauge(), SIZE);
    assert!(done.refused && done.change.is_none());
}
