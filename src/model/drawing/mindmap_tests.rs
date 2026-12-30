//! `mind-map@v1`: the names, places and bars of the concepts.

use super::mindmap::{Arranged, MOST_CONCEPTS, Mindmap, bar};
use super::mindmap_label::fitted;
use super::{Area, Drawing, Mark, Paint, Picture, Sketch, Spacing, Tone, Type};
use crate::model::base::ModelError;
use crate::model::graph::TreeItem;

fn map(parents: &[usize], name: impl Fn(usize) -> String) -> Mindmap {
    let first = TreeItem::new("0", name(0));
    let others = parents.iter().enumerate();
    let others =
        others.map(|(i, p)| TreeItem::new((i + 1).to_string(), name(i + 1)).below(p.to_string()));
    Mindmap::new(std::iter::once(first).chain(others).collect()).expect("a mind map")
}

fn measure(text: &str, level: usize) -> [f64; 2] {
    let size = [18.0, 14.0, 12.0, 11.0][level.min(3)];
    [text.chars().count() as f64 * size * 0.55, size * 1.3]
}

fn next(seed: &mut u64) -> usize {
    *seed = seed
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    (*seed >> 33) as usize
}

/// How far the point lies from the line between the two ends.
fn off([x, y]: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let way = [b[0] - a[0], b[1] - a[1]];
    let part = ((x - a[0]) * way[0] + (y - a[1]) * way[1]) / (way[0] * way[0] + way[1] * way[1]);
    let part = part.clamp(0.0, 1.0);
    (x - a[0] - part * way[0]).hypot(y - a[1] - part * way[1])
}

/// Checks that no circle touches another one, or a bar that does not belong to it.
fn check(map: &Mindmap) -> Arranged {
    let arranged = map.arranged(measure);
    let (tree, all) = (map.concepts(), &arranged.middles);
    let radius = |at: usize| arranged.names[at].radius;
    for at in 0..all.len() {
        assert!(all[at].iter().all(|v| v.is_finite()));
        for other in 0..at {
            let way = (all[at][0] - all[other][0]).hypot(all[at][1] - all[other][1]);
            let room = way - radius(at) - radius(other);
            assert!(room > 9.5, "{other} and {at} of {}: {room}", all.len());
        }
        let Some(parent) = tree.parent(at) else {
            continue;
        };
        for other in (0..all.len()).filter(|&o| o != at && o != parent) {
            let room = off(all[other], all[at], all[parent]) - radius(other);
            assert!(room > 2.0, "bar {parent} to {at} and {other}: {room}");
        }
    }
    arranged
}

#[test]
fn mmp_010_no_concept_touches_another_one_or_a_foreign_bar() {
    let mut seed = 11;
    for count in 1..70 {
        let parents: Vec<usize> = (0..count).map(|i| next(&mut seed) % (i + 1)).collect();
        let lengths: Vec<usize> = (0..=count).map(|_| next(&mut seed) % 24 + 1).collect();
        check(&map(&parents, |at| "x".repeat(lengths[at])));
    }
}

#[test]
fn mmp_010_wide_and_deep_ones_have_room_too() {
    check(&map(&[0; 200], |at| at.to_string()));
    let chain: Vec<usize> = (0..200).collect();
    check(&map(&chain, |at| at.to_string()));
    // A long branch between short ones.
    check(&map(
        &[0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 5, 5, 5, 5, 5, 5],
        |_| "Concept".into(),
    ));
}

/// A chain of which each concept has `others` more around it, before or after the one that goes on.
fn chain(others: usize, before: bool) -> Vec<usize> {
    let step = others + 1;
    let on = if before { step } else { 1 };
    let of = |i: usize| {
        if i / step == 0 {
            0
        } else {
            (i / step - 1) * step + on
        }
    };
    (0..MOST_CONCEPTS - 1).map(of).collect()
}

#[test]
fn mmp_020_deep_maps_do_not_roll_up() {
    for (others, before) in [(1, true), (2, true), (2, false), (3, true), (5, false)] {
        let map = map(&chain(others, before), |_| {
            "A concept with a long name".into()
        });
        let arranged = map.arranged(measure);
        let far = arranged.middles.iter().flatten();
        let far = far.fold(0.0, |far: f64, v| far.max(v.abs()));
        assert!(far < 60_000.0, "{others} {before}: {far}");
        let drawing = drawn(&map);
        assert!(!drawing.is_cut() && drawing.parts().len() == MOST_CONCEPTS);
    }
    let short = |others, before| chain(others, before)[..120].to_vec();
    check(&self::map(&short(2, true), |at| at.to_string()));
    check(&self::map(&short(3, false), |at| at.to_string()));
}

#[test]
fn mmp_011_branches_go_around_the_middle_clockwise_from_the_top() {
    let four = check(&map(&[0; 4], |_| "Concept".into()));
    let sides: Vec<[bool; 2]> = four.middles[1..]
        .iter()
        .map(|p| p.map(|v| v > 0.0))
        .collect();
    assert_eq!(
        sides,
        [[true, false], [true, true], [false, true], [false, false]]
    );
    assert_eq!(four.middles[0], [0.0; 2]);
    let one = check(&map(&[0], |_| "Concept".into()));
    assert!(one.middles[1][0] > 0.0 && one.middles[1][1].abs() < 1.0e-9);
}

#[test]
fn mmp_012_concepts_get_smaller_outwards_and_hold_their_names() {
    let arranged = check(&map(&[0, 1, 2, 3, 4], |_| "A".into()));
    let radii: Vec<f64> = arranged.names.iter().map(|n| n.radius).collect();
    assert!(radii.windows(2).take(3).all(|r| r[0] > r[1]), "{radii:?}");
    assert_eq!(radii[3..], [radii[3]; 3]);
    let long = fitted("Binary decision diagrams", 10.0, 14.0, |t| {
        t.len() as f64 * 6.0
    });
    assert_eq!(long.lines, ["Binary", "decision", "diagrams"]);
    for (i, line) in long.lines.iter().enumerate() {
        let edge = (i as f64 - 1.0).abs().mul_add(14.0, 7.0 - 2.8);
        assert!((line.len() as f64 * 3.0).hypot(edge) <= long.radius);
    }
}

#[test]
fn mmp_012_names_without_an_end_are_cut() {
    let name = "word ".repeat(400);
    let cut = fitted(&name, 10.0, 14.0, |t| t.chars().count() as f64 * 6.0);
    let shown = cut.lines.join(" ");
    assert!(
        shown.ends_with('\u{2026}') && shown.chars().count() <= 60,
        "{shown}"
    );
    assert!(fitted("", 10.0, 14.0, |_| 0.0).lines.is_empty());
}

#[test]
fn mmp_012_names_break_at_hyphens_and_where_the_host_allows_it() {
    let lines = |name: &str| fitted(name, 10.0, 14.0, |t| t.chars().count() as f64 * 6.0).lines;
    assert_eq!(
        lines("Random-Access Machines"),
        ["Random-", "Access", "Machines"]
    );
    assert_eq!(lines("Randomi\u{AD}sierung"), ["Randomi-", "sierung"]);
    let wide = fitted("Auto\u{AD}bahn", 99.0, 14.0, |t| t.len() as f64);
    assert_eq!(wide.lines, ["Autobahn"]);
}

#[test]
fn mmp_012_a_name_is_measured_in_few_pieces() {
    let name = ["a"; 30].join(" ");
    let measured = std::cell::Cell::new(0);
    let fit = fitted(&name, 10.0, 14.0, |t| {
        measured.set(measured.get() + 1);
        t.chars().count() as f64 * 6.0
    });
    assert!(fit.lines.len() > 3 && measured.get() < 60, "{measured:?}");
}

#[test]
fn mmp_017_the_name_above_is_told_as_far_as_it_is_shown() {
    let long = "x".repeat(10_000);
    let drawing = drawn(&map(&[0, 0], |at| {
        if at == 0 { long.clone() } else { "A".into() }
    }));
    let parts = drawing.parts();
    assert_eq!(parts[0].name, long);
    assert!(parts[1].detail.chars().count() <= 60, "{}", parts[1].detail);
}

#[test]
fn mmp_015_concepts_around_one_have_one_size() {
    let names = ["Middle", "A", "Communication", "B", "C"];
    let arranged = check(&map(&[0, 0, 1, 1], |at| names[at].into()));
    let radius = |at: usize| arranged.names[at].radius;
    assert!(radius(1) > 45.0 && radius(1) == radius(2) && radius(3) == radius(4));
}

#[test]
fn mmp_013_bars_grow_out_of_both_circles() {
    let outline = bar([10.0, 20.0], [10.0, 120.0], [30.0, 20.0]);
    let away = |p: [f64; 2], q: [f64; 2]| (p[0] - q[0]).hypot(p[1] - q[1]);
    let last = outline.len() / 2 - 1;
    assert!((away(outline[0], [10.0, 20.0]) - 30.0).abs() < 1.0e-6);
    assert!((away(outline[last], [10.0, 120.0]) - 20.0).abs() < 1.0e-6);
    let thin = outline
        .iter()
        .map(|p| (p[0] - 10.0).abs())
        .fold(99.0, f64::min);
    assert!((thin - 1.75).abs() < 1.0e-6, "{thin}");
    assert!(bar([0.0; 2], [30.0, 0.0], [20.0, 20.0]).is_empty());
}

#[test]
fn mmp_014_wrong_maps_are_refused() {
    let new = |items: Vec<TreeItem>| Mindmap::new(items).map(|_| ());
    let item = TreeItem::new;
    assert_eq!(new(vec![]), Err(ModelError::InvalidDomain));
    let two = vec![item("a", "A"), item("b", "B")];
    assert_eq!(new(two), Err(ModelError::InvalidDomain));
    let twice = vec![item("a", "A"), item("a", "B")];
    assert!(matches!(new(twice), Err(ModelError::DuplicateId { .. })));
    let lost = vec![item("a", "A"), item("b", "B").below("c")];
    assert!(matches!(new(lost), Err(ModelError::UnknownId { .. })));
    let many = (0..=MOST_CONCEPTS)
        .map(|i| TreeItem::new(i.to_string(), "A"))
        .collect();
    assert!(matches!(new(many), Err(ModelError::LimitExceeded { .. })));
}

fn drawn(map: &Mindmap) -> Drawing {
    let measure = |text: &str, style: Type| {
        let level = [Type::Strong, Type::Label].iter().position(|s| *s == style);
        measure(text, level.unwrap_or(2)).map(|v| v as f32)
    };
    let number = |value: f64, _: usize| value.to_string();
    let mut pen = Sketch::new(&measure, &number, Spacing::default());
    map.sketch(&mut pen);
    pen.finish()
}

fn circles(drawing: &Drawing) -> Vec<Paint> {
    let boxes = drawing.marks().iter().filter_map(|mark| match mark {
        Mark::Box { paint, .. } => Some(*paint),
        _ => None,
    });
    boxes.collect()
}

#[test]
fn mmp_016_each_branch_has_a_color_and_quiet_ones_are_pale() {
    let map = map(&[0, 0, 1, 2, 4], |at| format!("Concept {at}"))
        .quiet("2")
        .quiet("nobody");
    let paints = circles(&drawn(&map));
    // Read branch by branch: 0, 1, 3, 2, 4, 5.
    let expected = [
        Paint::full(Tone::Ink),
        Paint::full(Tone::Series(0)),
        Paint::full(Tone::Series(0)),
        Paint::node(Tone::Series(1)),
        Paint::node(Tone::Series(1)),
        Paint::node(Tone::Series(1)),
    ];
    assert_eq!(paints, expected);
}

#[test]
fn mmp_017_every_concept_can_be_selected_and_is_read_branch_by_branch() {
    let items = vec![
        TreeItem::new("a", "Trip"),
        TreeItem::new("b", "Über\u{AD}nachtung")
            .below("a")
            .detail("Two nights"),
        TreeItem::new("c", "Sights").below("a"),
        TreeItem::new("d", "Hotel").below("b"),
    ];
    let map = Mindmap::new(items).expect("a mind map");
    let drawing = drawn(&map);
    let said: Vec<[&str; 3]> = drawing
        .parts()
        .iter()
        .map(|p| [p.id.as_str(), &p.name, &p.detail])
        .collect();
    assert_eq!(
        said,
        [
            ["a", "Trip", ""],
            ["b", "Übernachtung", "Two nights, Trip"],
            ["d", "Hotel", "Übernachtung"],
            ["c", "Sights", "Trip"],
        ]
    );
    for (at, part) in drawing.parts().iter().enumerate() {
        let Area::Disc(middle, _) = part.area else {
            panic!("{:?}", part.area);
        };
        assert_eq!(drawing.hit(middle, 0.0), Some(at));
    }
    assert_eq!(drawing.summary(), "Trip");
    assert!(!drawing.is_cut());
}

#[test]
fn mmp_018_the_largest_map_is_drawn_whole() {
    let parents: Vec<usize> = (0..MOST_CONCEPTS - 1).map(|i| i / 5).collect();
    let map = map(&parents, |at| format!("Concept {at}"));
    let drawing = drawn(&map);
    assert_eq!(drawing.parts().len(), MOST_CONCEPTS);
    assert!(!drawing.is_cut());
}

#[test]
fn mmp_019_only_bars_at_the_middle_change_their_color_step_by_step() {
    // How much ink each step has, and the least and greatest place across of it.
    let steps = |map: &Mindmap| -> Vec<(u8, [f32; 2])> {
        let drawing = drawn(map);
        let shapes = drawing.marks().iter().filter_map(|mark| match mark {
            Mark::Outline { points, paint } => match paint.fill?.tone {
                Tone::Toward { series: 0, ink } => {
                    let across = points.iter().map(|p| p[0]);
                    let sides =
                        across.fold([f32::MAX, f32::MIN], |s, x| [s[0].min(x), s[1].max(x)]);
                    Some((ink, sides))
                }
                _ => None,
            },
            _ => None,
        });
        shapes.collect()
    };
    let one = steps(&map(&[0], |_| "A".into()));
    assert!(one.len() > 10 && one[0].0 < 10 && one[one.len() - 1].0 > 90);
    for pair in one.windows(2) {
        let ((ink, far), (more, near)) = (pair[0], pair[1]);
        assert!(more > ink && near[0] < far[0], "{pair:?}");
        // Each one reaches below the one before it.
        assert!(near[1] > far[0], "{pair:?}");
    }
    // What hangs on a branch adds no steps.
    assert_eq!(steps(&map(&[0, 1, 1], |_| "A".into())).len(), one.len());
}
