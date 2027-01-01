use std::f64::consts::PI;

use super::*;
use crate::model::drawing::{Drawing, Mark, Picture, Sketch, Spacing, Type};

fn sets(count: usize) -> Vec<SetItem> {
    let names = ["A", "B", "C", "D", "E"];
    names
        .iter()
        .take(count)
        .map(|n| SetItem::new(*n, *n))
        .collect()
}

fn pair(only_a: f64, only_b: f64, both: f64) -> Result<Sets, ModelError> {
    let regions = vec![
        SetRegion::new(&["A"]).value(only_a),
        SetRegion::new(&["B"]).value(only_b),
        SetRegion::new(&["B", "A"]).value(both),
    ];
    Sets::in_proportion(sets(2), regions)
}

fn area(sets: &Sets, mask: usize) -> f64 {
    let found = sets.places().find(|(m, _)| *m == mask);
    found.map_or(0.0, |(_, region)| region.area)
}

#[test]
fn gmf_030_every_combination_has_a_region() {
    for count in 1..=MOST_SETS {
        let diagram = Sets::new(sets(count), Vec::new()).unwrap();
        assert_eq!(diagram.places().count(), (1 << count) - 1, "{count} sets");
        for (mask, region) in diagram.places() {
            assert!(region.room > 8.0, "{mask:b} has room {}", region.room);
            assert!(region.holds(region.middle));
            for (at, outline) in diagram.outlines().iter().enumerate() {
                let inside = outline.outside(region.middle) < 0.0;
                assert_eq!(inside, mask & (1 << at) != 0, "{mask:b} and set {at}");
            }
        }
    }
}

#[test]
fn gmf_031_the_regions_of_a_set_add_up_to_it() {
    for count in 1..=MOST_SETS {
        let diagram = Sets::new(sets(count), Vec::new()).unwrap();
        for (at, outline) in diagram.outlines().iter().enumerate() {
            let own = diagram.places().filter(|(mask, _)| mask & (1 << at) != 0);
            let sum: f64 = own.map(|(_, region)| region.area).sum();
            let whole = PI * outline.radii[0] * outline.radii[1];
            assert!((sum / whole - 1.0).abs() < 0.002, "{sum} of {whole}");
        }
    }
}

#[test]
fn gmf_032_areas_are_in_proportion() {
    for (a, b, both) in [(30.0, 20.0, 10.0), (100.0, 1.0, 1.0), (5.0, 70.0, 3.0)] {
        let diagram = pair(a, b, both).unwrap();
        let all: f64 = (1..=3).map(|mask| area(&diagram, mask)).sum();
        for (mask, value) in [(1, a), (2, b), (3, both)] {
            let share = area(&diagram, mask) / all;
            assert!(
                (share - value / (a + b + both)).abs() < 0.003,
                "{mask}: {share}"
            );
        }
    }
}

#[test]
fn gmf_033_sets_stand_inside_or_beside_each_other() {
    let inside = pair(30.0, 0.0, 10.0).unwrap();
    assert_eq!(inside.places().map(|(m, _)| m).collect::<Vec<_>>(), [1, 3]);
    // A ring has two edges, and its middle is not in the hole.
    let (_, ring) = inside.places().next().unwrap();
    assert_eq!(ring.edges.len(), 2);
    assert!(inside.name_place(0).is_some() && inside.name_place(1).is_none());
    let beside = pair(30.0, 10.0, 0.0).unwrap();
    assert_eq!(beside.places().map(|(m, _)| m).collect::<Vec<_>>(), [1, 2]);
    let same = pair(0.0, 0.0, 5.0).unwrap();
    assert_eq!(same.places().map(|(m, _)| m).collect::<Vec<_>>(), [3]);
}

#[test]
fn gmf_034_wrong_data_are_refused_with_a_code() {
    let code = |items, regions| Sets::new(items, regions).unwrap_err().code();
    assert_eq!(code(sets(0), vec![]), "limit_exceeded");
    assert_eq!(code(sets(5), vec![]), "limit_exceeded");
    let twice = vec![SetItem::new("A", "One"), SetItem::new("A", "Two")];
    assert_eq!(code(twice, vec![]), "duplicate_id");
    assert_eq!(code(sets(2), vec![SetRegion::new(&["Z"])]), "unknown_id");
    assert_eq!(
        code(sets(2), vec![SetRegion::new(&["A", "A"])]),
        "duplicate_id"
    );
    let both = vec![SetRegion::new(&["A", "B"]), SetRegion::new(&["B", "A"])];
    assert_eq!(code(sets(2), both), "duplicate_id");
    let bad = SetRegion::new(&["A"]).value(f64::INFINITY);
    assert_eq!(code(sets(2), vec![bad]), "non_finite");
    let long = SetRegion::new(&["A"]).entries(&["x"; MOST_SET_ENTRIES + 1]);
    assert_eq!(code(sets(2), vec![long]), "limit_exceeded");
    for (a, b, both) in [
        (-1.0, 2.0, 3.0),
        (0.0, 0.0, 0.0),
        (1.0, 0.0, 0.0),
        (f64::MAX, 1.0, f64::MAX),
        (1e9, 1.0, 1.0),
        // The third region has a value, but is too small to be seen.
        (1e6, 1e6, 10.0),
        (10.0, 1e6, 1e6),
        (1e6, 10.0, 1e6),
    ] {
        assert_eq!(pair(a, b, both).unwrap_err().code(), "invalid_domain");
    }
    let three = Sets::in_proportion(sets(3), vec![]);
    assert_eq!(three.unwrap_err().code(), "invalid_domain");
}

#[test]
fn gmf_035_names_stand_outside_at_places_of_their_own() {
    for count in 1..=MOST_SETS {
        let diagram = Sets::new(sets(count), Vec::new()).unwrap();
        let places: Vec<_> = (0..count)
            .map(|at| diagram.name_place(at).unwrap())
            .collect();
        for (at, (place, away)) in places.iter().enumerate() {
            let beside = [place[0] + away[0] * 8.0, place[1] + away[1] * 8.0];
            assert!(diagram.outlines().iter().all(|o| o.outside(beside) > 0.0));
            for (other, _) in &places[at + 1..] {
                let apart = (place[0] - other[0]).hypot(place[1] - other[1]);
                assert!(apart > 60.0, "{count} sets: {apart}");
            }
        }
    }
}

#[test]
fn gmf_036_a_text_fits_or_does_not() {
    let diagram = Sets::new(sets(2), Vec::new()).unwrap();
    let (_, both) = diagram.places().find(|(mask, _)| *mask == 3).unwrap();
    assert!(both.fits([50.0, 40.0]));
    assert!(!both.fits([120.0, 20.0]));
}

fn drawn(sets: &Sets) -> Drawing {
    let measure = |words: &str, _: Type| [words.chars().count() as f32 * 7.0, 16.0];
    let number = |value: f64, digits: usize| format!("{value:.digits$}");
    let mut pen = Sketch::new(&measure, &number, Spacing::default());
    sets.sketch(&mut pen);
    pen.finish()
}

fn texts(drawing: &Drawing) -> Vec<(String, [f32; 4])> {
    let text = |mark: &Mark| match mark {
        Mark::Text { words, rect, .. } => Some((words.clone(), *rect)),
        _ => None,
    };
    drawing.marks().iter().filter_map(text).collect()
}

/// Every combination of some sets with entries that do not fit into the small regions.
fn crowded(count: usize) -> Sets {
    let names = ["A", "B", "C", "D"];
    let region = |mask: usize| {
        let inside = (0..count).filter(|at| mask & (1 << at) != 0);
        let inside: Vec<&str> = inside.map(|at| names[at]).collect();
        SetRegion::new(&inside).entries(&["Something long", "More"])
    };
    let regions = (0..1 << count).map(region).collect();
    Sets::new(sets(count), regions).unwrap().around("All")
}

#[test]
fn gmf_040_no_text_covers_another_one() {
    for diagram in [
        crowded(1),
        crowded(2),
        crowded(3),
        pair(9.0, 0.0, 0.5).unwrap(),
    ] {
        let drawing = drawn(&diagram);
        let texts = texts(&drawing);
        for (at, (name, a)) in texts.iter().enumerate() {
            for (other, b) in &texts[at + 1..] {
                let apart = a[0] + a[2] <= b[0] + 0.01
                    || b[0] + b[2] <= a[0] + 0.01
                    || a[1] + a[3] <= b[1] + 0.01
                    || b[1] + b[3] <= a[1] + 0.01;
                assert!(apart, "{name} {a:?} covers {other} {b:?}");
            }
        }
    }
}

#[test]
fn gmf_041_every_region_says_what_it_is() {
    let drawing = drawn(&crowded(3));
    let part = |id: &str| {
        let found = drawing.parts().iter().find(|p| p.id == Id::new(id));
        let part = found.unwrap();
        (part.name.as_str(), part.detail.as_str())
    };
    let regions = drawing.parts().iter();
    let regions = regions.filter(|p| p.id.as_str().starts_with("region/"));
    assert_eq!(regions.count(), 8);
    // Each entry is a part too, which can go to each other region.
    assert_eq!(part("entry/More\n4").1, "A ∩ B \\ C");
    let id = Id::new("entry/More\n4");
    assert_eq!(drawing.targets(&id).count(), 7);
    assert!(drawing.targets(&id).all(|to| to.as_str() != "region/3"));
    assert_eq!(part("region/7").0, "A ∩ B ∩ C");
    assert_eq!(part("region/3"), ("A ∩ B \\ C", "Something long, More"));
    assert_eq!(part("region/1").0, "A \\ (B ∪ C)");
    assert_eq!(part("region/0").0, "All \\ (A ∪ B ∪ C)");
}

#[test]
fn gmf_042_the_frame_holds_everything() {
    for diagram in [crowded(2), crowded(3), crowded(4)] {
        let drawing = drawn(&diagram);
        let frame = drawing.marks().iter().find_map(|mark| match mark {
            Mark::Box { rect, .. } => Some(*rect),
            _ => None,
        });
        // Nothing lies beyond the frame, so the drawing is as large as it is.
        assert_eq!(frame.map(|f| [f[2], f[3]]), Some(drawing.size()));
    }
}

#[test]
fn gmf_043_equal_sets_share_one_name() {
    let drawing = drawn(&pair(0.0, 0.0, 5.0).unwrap());
    let texts: Vec<String> = texts(&drawing).into_iter().map(|t| t.0).collect();
    assert_eq!(texts, ["A = B", "5"]);
}
