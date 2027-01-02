//! `mind-map@v1`.

use rune_kit_extended::model::drawing::{Area, Drawing, MOST_CONCEPTS, Mark, Mindmap, Paint, Tone};
use rune_kit_extended::model::graph::TreeItem;

use crate::pen::{self, code, drawn, id, part, texts};
use crate::support;
use crate::window;

/// Concepts from pairs of an identity and the one above it; the name is the identity.
fn items(pairs: &[(&str, &str)]) -> Vec<TreeItem> {
    let item = |(name, above): &(&str, &str)| {
        let item = TreeItem::new(*name, *name);
        if above.is_empty() {
            item
        } else {
            item.below(*above)
        }
    };
    pairs.iter().map(item).collect()
}

fn map(items: Vec<TreeItem>) -> Mindmap {
    Mindmap::new(items).unwrap()
}

/// Middle and radius of a concept.
fn circle(drawing: &Drawing, name: &str) -> ([f32; 2], f32) {
    match part(drawing, name).area {
        Area::Disc(at, radius) => (at, radius),
        ref other => {
            let rect = other.bounds();
            (pen::middle(rect), rect[2] / 2.0)
        }
    }
}

/// From the top clockwise, from 0 to 360.
fn direction(from: [f32; 2], to: [f32; 2]) -> f32 {
    let turn = (to[0] - from[0]).atan2(from[1] - to[1]).to_degrees();
    turn.rem_euclid(360.0)
}

/// One deep branch, one wide one with long names, one without anything.
fn uneven() -> Vec<TreeItem> {
    let mut all = items(&[
        ("m", ""),
        ("deep", "m"),
        ("wide", "m"),
        ("bare", "m"),
        ("d1", "deep"),
        ("d2", "d1"),
        ("d3", "d2"),
        ("d4", "d3"),
    ]);
    for n in 0..14 {
        let name = "International cooperation of many".to_owned();
        all.push(TreeItem::new(format!("w{n}"), name).below("wide"));
    }
    for n in 0..5 {
        all.push(TreeItem::new(format!("v{n}"), "v").below("w3"));
    }
    all
}

/// 500 concepts: each hangs on one of the earlier ones.
fn largest(count: usize) -> Vec<TreeItem> {
    (0..count)
        .map(|n| {
            let item = TreeItem::new(n.to_string(), format!("Idea {n}"));
            if n == 0 {
                item
            } else {
                item.below(((n - 1) / 4).to_string())
            }
        })
        .collect()
}

/// Half the width of a bar, measured across its middle in steps of a quarter of a point, so never more than
/// it is.
fn half_width(drawing: &Drawing, [from, to]: [[f32; 2]; 2], ends: [f32; 2]) -> f32 {
    let long = pen::distance(from, to);
    let along = [(to[0] - from[0]) / long, (to[1] - from[1]) / long];
    let middle = f32::midpoint(ends[0], long - ends[1]) + 0.013;
    let at = |across: f32| {
        [
            from[0] + along[0] * middle - along[1] * across,
            from[1] + along[1] * middle + along[0] * across,
        ]
    };
    let shape = pen::shape_around(drawing, at(0.0));
    let within = |way: f32| {
        (1_u8..80)
            .map(|n| f32::from(n) * 0.25)
            .take_while(|by| pen::inside(at(by * way), &shape))
            .last()
            .unwrap_or(0.0)
    };
    within(1.0).min(within(-1.0))
}

/// `MMP-010`, MJ2.1: circles keep apart, and the bar between two circles that belong together meets no
/// other circle.
#[test]
fn mmp010_no_concept_touches_another_or_a_foreign_bar() {
    let star: Vec<_> = std::iter::once(TreeItem::new("m", "m"))
        .chain((0..30).map(|n| TreeItem::new(n.to_string(), "x").below("m")))
        .collect();
    for items in [uneven(), star, largest(120)] {
        let drawing = drawn(&map(items.clone()));
        let all: Vec<_> = items
            .iter()
            .map(|i| (i, circle(&drawing, i.id().as_str())))
            .collect();
        for (n, (one, (at, radius))) in all.iter().enumerate() {
            for (other, (place, size)) in &all[n + 1..] {
                let gap = pen::distance(*at, *place) - radius - size;
                assert!(gap > 0.0, "{} touches {}: {gap}", one.id(), other.id());
            }
            let Some(above) = one.parent() else { continue };
            let (top, wide) = circle(&drawing, above.as_str());
            let bar = [*at, top];
            let half = half_width(&drawing, bar, [*radius, wide]);
            for (other, (place, size)) in &all {
                if other.id() != one.id() && other.id() != above {
                    assert!(
                        pen::away(*place, &bar) > *size + half,
                        "the bar of {} touches {}",
                        one.id(),
                        other.id()
                    );
                }
            }
        }
    }
}

/// `MMP-011`: five branches once around clockwise in the order of the application, the first one
/// nearest to the top; a single one at the right.
#[test]
fn mmp011_branches_stand_clockwise_from_the_top() {
    let names = ["a", "b", "c", "d", "e"];
    let pairs: Vec<_> = std::iter::once(("m", ""))
        .chain(names.map(|n| (n, "m")))
        .collect();
    let drawing = drawn(&map(items(&pairs)));
    let (middle, _) = circle(&drawing, "m");
    let turns = names.map(|n| direction(middle, circle(&drawing, n).0));
    let way: f32 = (0..5)
        .map(|n| (turns[(n + 1) % 5] - turns[n]).rem_euclid(360.0))
        .sum();
    assert!((way - 360.0).abs() < 1.0, "not once around: {turns:?}");
    let from_top = turns.map(|turn| turn.min(360.0 - turn));
    assert!(
        from_top[1..].iter().all(|turn| *turn >= from_top[0]),
        "the first branch is not at the top: {turns:?}"
    );

    let drawing = drawn(&map(items(&[("m", ""), ("a", "m")])));
    let turn = direction(circle(&drawing, "m").0, circle(&drawing, "a").0);
    assert!((turn - 90.0).abs() < 1.0, "{turn} degrees from the top");
}

/// `MMP-020`: below `a`, one branch has six levels and the others one.
#[test]
fn mmp020_a_much_deeper_branch_leads_straight_on() {
    let drawing = drawn(&map(items(&[
        ("m", ""),
        ("a", "m"),
        ("z", "m"),
        ("s1", "a"),
        ("d1", "a"),
        ("s2", "a"),
        ("d2", "d1"),
        ("d3", "d2"),
        ("d4", "d3"),
        ("d5", "d4"),
        ("d6", "d5"),
    ])));
    let at = |name: &str| circle(&drawing, name).0;
    let (before, after) = (direction(at("m"), at("a")), direction(at("a"), at("d1")));
    let turn = (after - before + 180.0).rem_euclid(360.0) - 180.0;
    assert!(turn.abs() < 2.0, "a turn of {turn} degrees");
}

/// `MMP-012`: with equal short names, each of the levels is smaller than the one before it, as far as
/// the third; further ones do not grow again.
#[test]
fn mmp012_concepts_get_smaller_outwards() {
    let drawing = drawn(&map(items(&[
        ("m", ""),
        ("a", "m"),
        ("b", "a"),
        ("c", "b"),
        ("d", "c"),
    ])));
    let sizes = ["m", "a", "b", "c", "d"].map(|name| circle(&drawing, name).1);
    assert!(sizes[0] > sizes[1] && sizes[1] > sizes[2], "{sizes:?}");
    assert!(sizes[3] <= sizes[2] && sizes[4] <= sizes[3], "{sizes:?}");
}

/// The lines of letters within a concept, from top to bottom.
fn lines_in(drawing: &Drawing, name: &str) -> Vec<(String, [f32; 4])> {
    let (at, radius) = circle(drawing, name);
    let mut all: Vec<_> = texts(drawing)
        .into_iter()
        .filter(|(_, rect)| pen::distance(pen::middle(*rect), at) < radius)
        .collect();
    all.sort_by(|a, b| a.1[1].total_cmp(&b.1[1]));
    all
}

/// `MMP-012`: the corners of each line of a name lie in its circle, and a name breaks between words,
/// after a hyphen and at a soft hyphen (which then shows as a hyphen).
#[test]
fn mmp012_a_name_fits_and_breaks_only_where_it_may() {
    let name = "Well-known inter\u{ad}national cooperation of co-workers";
    let map = map(vec![
        TreeItem::new("m", name),
        TreeItem::new("a", name).below("m"),
        TreeItem::new("b", name).below("a"),
    ]);
    let drawing = drawn(&map);
    let pieces = [
        "Well-",
        "known",
        "inter",
        "national",
        "cooperation",
        "of",
        "co-",
        "workers",
    ];
    for concept in ["m", "a", "b"] {
        let (at, radius) = circle(&drawing, concept);
        let lines = lines_in(&drawing, concept);
        assert!(!lines.is_empty());
        let mut rest = pieces.iter().peekable();
        for (words, rect) in &lines {
            for corner in [
                [rect[0], rect[1]],
                [pen::right(*rect), rect[1]],
                [rect[0], pen::bottom(*rect)],
                [pen::right(*rect), pen::bottom(*rect)],
            ] {
                assert!(
                    pen::distance(corner, at) <= radius + 0.5,
                    "{words:?} leaves the circle of {concept}"
                );
            }
            let mut left = words.replace([' ', '\u{ad}'], "");
            while !left.is_empty() && left != "-" {
                let piece = rest
                    .next()
                    .unwrap_or_else(|| panic!("{words:?} is too much"));
                let shorter = left.strip_prefix(piece);
                left = shorter
                    .unwrap_or_else(|| panic!("{words:?} breaks within {piece:?}"))
                    .to_owned();
            }
        }
        assert!(rest.peek().is_none(), "{concept} loses words: {lines:?}");
    }
}

/// `MMP-012`: 60 characters are shown, 61 are cut; the part keeps them.
#[test]
fn mmp012_a_name_above_60_characters_is_cut() {
    for (count, cut) in [(60_usize, false), (61, true)] {
        // Words of four letters with a space behind each.
        let name: String = "abcd ".repeat(20).chars().take(count - 1).collect();
        let name = format!("{name}x");
        assert_eq!(name.chars().count(), count);
        let drawing = drawn(&map(vec![
            TreeItem::new("m", "m"),
            TreeItem::new("a", name.clone()).below("m"),
        ]));
        assert_eq!(part(&drawing, "a").name, name);
        let shown: String = lines_in(&drawing, "a")
            .into_iter()
            .map(|(w, _)| w)
            .collect();
        assert_eq!(shown.contains('…'), cut, "{shown:?}");
        if cut {
            assert!(shown.ends_with('…') && shown.chars().count() <= 61);
        }
    }
}

fn height_at(drawing: &Drawing, x: f32) -> f32 {
    let mut ends = (f32::MAX, f32::MIN);
    for (polygon, paint) in pen::shapes(drawing) {
        if paint.fill.is_none() {
            continue;
        }
        for piece in pen::closed(&polygon).windows(2) {
            let (a, b) = (piece[0], piece[1]);
            if (a[0] - x) * (b[0] - x) < 0.0 {
                let y = a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0]);
                ends = (ends.0.min(y), ends.1.max(y));
            }
        }
    }
    assert!(ends.0 < ends.1, "nothing is filled at {x}");
    ends.1 - ends.0
}

/// `MMP-013`: a single branch stands at the right, so its bar is level. All that is filled is measured
/// across it: wide at both circles, of one width in between, and narrower from one place to the next
/// without a step.
#[test]
fn mmp013_a_bar_grows_softly_out_of_both_circles() {
    let drawing = drawn(&map(items(&[("m", ""), ("a", "m")])));
    let ((from, radius), (to, size)) = (circle(&drawing, "m"), circle(&drawing, "a"));
    let (left, right) = (from[0] + radius, to[0] - size);
    assert!(right > left + 4.0);
    let across = |part: f32| height_at(&drawing, left + (right - left) * part + 0.013);
    let middle = across(0.5);
    for part in [0.42, 0.46, 0.54, 0.58] {
        assert!((across(part) - middle).abs() < 0.5, "not one width");
    }
    assert!(across(0.02) > middle + 1.0 && across(0.98) > middle + 1.0);
    let steps: Vec<_> = (1_u8..=20).map(|n| across(f32::from(n) * 0.025)).collect();
    for pair in steps.windows(2) {
        assert!(pair[1] <= pair[0] + 0.1, "it grows again: {steps:?}");
    }
}

/// `MMP-015`: one long name makes its neighbours around the same concept as large.
#[test]
fn mmp015_concepts_around_one_concept_have_one_size() {
    let long = "A very much longer name than all the others";
    let drawing = drawn(&map(vec![
        TreeItem::new("m", "m"),
        TreeItem::new("a", "a").below("m"),
        TreeItem::new("b", long).below("m"),
        TreeItem::new("c", "c").below("m"),
        TreeItem::new("a1", "x").below("a"),
        TreeItem::new("a2", long).below("a"),
    ]));
    let size = |name: &str| circle(&drawing, name).1;
    for (one, other) in [("a", "b"), ("b", "c"), ("a1", "a2")] {
        assert!((size(one) - size(other)).abs() < 0.1, "{one} and {other}");
    }
}

/// The paint of the filled mark that is the circle of a concept.
fn paint(drawing: &Drawing, name: &str) -> Paint {
    let (at, radius) = circle(drawing, name);
    let found = pen::shapes(drawing).into_iter().find(|(points, paint)| {
        let rect = pen::bounds(points);
        paint.fill.is_some()
            && pen::distance(pen::middle(rect), at) < 1.0
            && (rect[2] / 2.0 - radius).abs() < 1.5
    });
    found.unwrap_or_else(|| panic!("no circle for {name}")).1
}

fn colored() -> Mindmap {
    map(items(&[
        ("m", ""),
        ("a", "m"),
        ("b", "m"),
        ("a1", "a"),
        ("b1", "b"),
        ("b2", "b1"),
    ]))
    .quiet("b1")
}

/// `MMP-016`: the middle has the color of text, each branch one of the series; a quiet concept and what
/// hangs on it are pale with an outline in the color of their branch.
#[test]
fn mmp016_colors_tell_branches_and_quiet_concepts_are_pale() {
    let drawing = drawn(&colored());
    let series = |name: &str| match paint(&drawing, name).fill.expect("a fill").tone {
        Tone::Series(n) => n,
        other => panic!("{name} has {other:?}"),
    };
    let middle = paint(&drawing, "m").fill.expect("a fill");
    assert!(matches!(middle.tone, Tone::Ink), "{middle:?}");
    assert_eq!(series("a"), series("a1"));
    assert_ne!(series("a"), series("b"));
    let full = paint(&drawing, "b").fill.expect("a fill").share;
    for name in ["b1", "b2"] {
        let paint = paint(&drawing, name);
        let outline = paint.outline.expect("an outline");
        assert!(
            matches!(outline.tone, Tone::Series(n) if n == series("b")),
            "{outline:?}"
        );
        assert!(
            paint.fill.expect("a fill").share < full,
            "{name} is not pale"
        );
    }
}

/// `MMP-019`: colors between that of text and a series exist only on the bars that leave the middle, so
/// never farther away from it than the middle of a branch. They have less of the color of text farther out.
#[test]
fn mmp019_only_the_color_of_the_middle_runs_out() {
    let drawing = drawn(&colored());
    let (middle, _) = circle(&drawing, "m");
    let farthest = ["a", "b"]
        .map(|n| pen::distance(middle, circle(&drawing, n).0))
        .into_iter()
        .fold(0.0, f32::max);
    let mut mixed = Vec::new();
    for mark in drawing.marks() {
        let (paint, points) = match mark {
            Mark::Outline { points, paint } => (paint, points.clone()),
            Mark::Region { rings, paint } => (paint, rings.concat()),
            Mark::Box { rect, paint, .. } => (
                paint,
                vec![[rect[0], rect[1]], [pen::right(*rect), pen::bottom(*rect)]],
            ),
            _ => continue,
        };
        if let Some(fill) = paint.fill
            && let Tone::Toward { series, ink } = fill.tone
        {
            let away = pen::distance(pen::middle(pen::bounds(&points)), middle);
            assert!(away < farthest, "a mixed color far outside");
            mixed.push((series, away, ink));
        }
    }
    assert!(
        !mixed.is_empty(),
        "the color of the middle does not run out"
    );
    mixed.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    for pair in mixed.windows(2) {
        assert!(
            pair[0].0 != pair[1].0 || pair[1].2 <= pair[0].2,
            "{pair:?} gets darker again"
        );
    }
}

/// `MMP-017`: each concept is a part with its name, its second line and what it hangs on. The items come
/// mixed; the parts are read branch by branch.
#[test]
fn mmp017_every_concept_is_a_part_and_read_branch_by_branch() {
    let mut all = items(&[
        ("root", ""),
        ("alpha", "root"),
        ("beta", "root"),
        ("beta1", "beta"),
        ("alpha1", "alpha"),
        ("beta2", "beta"),
        ("alpha2", "alpha"),
    ]);
    all.push(
        TreeItem::new("note", "Noted")
            .detail("Second line")
            .below("alpha1"),
    );
    let map = map(all);
    pen::assert_german(&map);
    let drawing = drawn(&map);
    let order: Vec<_> = drawing.parts().iter().map(|p| p.id.as_str()).collect();
    assert_eq!(
        order,
        [
            "root", "alpha", "alpha1", "note", "alpha2", "beta", "beta1", "beta2"
        ]
    );
    let note = part(&drawing, "note");
    assert_eq!(note.name, "Noted");
    assert!(note.detail.contains("Second line") && note.detail.contains("alpha1"));
    assert!(part(&drawing, "beta2").detail.contains("beta"));
}

/// `MMP-014`: the contract names no code for no middle or two; it has to be one of `interfaces.toml`.
#[test]
fn mmp014_wrong_maps_are_refused_with_a_code() {
    let refused = |pairs: &[(&str, &str)]| code(Mindmap::new(items(pairs)));
    let known = [
        "duplicate_id",
        "unknown_id",
        "dependency_cycle",
        "invalid_domain",
        "limit_exceeded",
    ];
    assert_eq!(
        refused(&[("m", ""), ("a", "m"), ("a", "m")]),
        "duplicate_id"
    );
    assert_eq!(refused(&[("m", ""), ("a", "x")]), "unknown_id");
    let ring = [("m", ""), ("a", "b"), ("b", "a")];
    assert_eq!(refused(&ring), "dependency_cycle");
    assert!(known.contains(&refused(&[("m", ""), ("n", "")])));
    assert!(known.contains(&code(Mindmap::new(Vec::new()))));
}

/// `MMP-018` and `MMP-014`: 500 concepts are drawn whole, 501 refused.
#[test]
fn mmp018_the_largest_map_is_drawn_whole() {
    assert_eq!(MOST_CONCEPTS, 500);
    pen::assert_whole(&drawn(&map(largest(500))), 500);
    assert_eq!(code(Mindmap::new(largest(501))), "limit_exceeded");
}

/// MJ1: the user opens the map, selects a concept and reads its name and where it belongs.
#[test]
fn mmp017_journey_1_a_concept_is_selected_and_read() {
    let map = colored();
    assert_eq!(map.concepts().items().len(), 6);
    let mut rt = window::open(map, (1000.0, 800.0));
    for name in ["m", "a", "b", "a1", "b1", "b2"] {
        assert!(window::is_shown(&rt, name), "{name}");
    }
    support::click(&mut rt, &window::key("b2"));
    let words = window::line_below(&rt);
    assert!(words.contains("b2") && words.contains("b1"), "{words:?}");
    rt.state.state.select(Some(&id("a1")));
    support::settle(&mut rt);
    assert!(window::line_below(&rt).contains("a1"));
}
