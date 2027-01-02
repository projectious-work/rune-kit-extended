//! Strokes and heads (`CNV-012`, `CNV-100` to `CNV-116`).

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::canvas::{
    CanvasColor, Connector, Course, Dashes, Element, Form, Hand, Hatch, Head, Hue, Outline, Paint,
    PenLine, Stroke, inside, moved, outline, strokes,
};

use crate::board::{
    assert_near, connector, drawing, id, line, near, outlined, plain_look, shape, way_of,
};

const RED: CanvasColor = CanvasColor::Named(Hue::Red);

fn points(stroke: &Stroke) -> &[[f32; 2]] {
    match stroke {
        Stroke::Area { points, .. } | Stroke::Line { points, .. } => points,
    }
}

fn of_paint(all: &[Stroke], wanted: Paint) -> Vec<&Stroke> {
    let same = |s: &&Stroke| match s {
        Stroke::Area { paint, .. } | Stroke::Line { paint, .. } => *paint == wanted,
    };
    all.iter().filter(same).collect()
}

fn bounds(points: impl IntoIterator<Item = [f32; 2]>) -> [f32; 4] {
    points
        .into_iter()
        .fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, [x, y]| {
            [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)]
        })
}

fn all_points(strokes: &[Stroke]) -> Vec<[f32; 2]> {
    strokes.iter().flat_map(points).copied().collect()
}

/// The strokes with the left top corner of the element's box as origin. The contract does not say where
/// they count from, so a rectangle with a ruler in the same box tells it.
fn local(element: &Element) -> Vec<Stroke> {
    let mut probe = shape("probe", element.area);
    probe.look = plain_look();
    let [x, y, ..] = bounds(all_points(&strokes(&probe)));
    let back = |points: &[[f32; 2]]| points.iter().map(|p| [p[0] - x, p[1] - y]).collect();
    let all = strokes(element).into_iter().map(|stroke| match stroke {
        Stroke::Area { points, paint } => Stroke::Area {
            points: back(&points),
            paint,
        },
        Stroke::Line {
            points,
            paint,
            width,
            dashes,
        } => Stroke::Line {
            points: back(&points),
            paint,
            width,
            dashes,
        },
    });
    all.collect()
}

fn length(points: &[[f32; 2]]) -> f32 {
    points
        .windows(2)
        .map(|p| (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]))
        .sum()
}

fn ink_length(all: &[Stroke]) -> f32 {
    of_paint(all, Paint::Ink)
        .iter()
        .map(|s| length(points(s)))
        .sum()
}

/// How far a point is from the nearest part of a way.
fn distance([x, y]: [f32; 2], way: &[[f32; 2]]) -> f32 {
    let parts = way.windows(2).map(|p| {
        let (dx, dy) = (p[1][0] - p[0][0], p[1][1] - p[0][1]);
        let square = dx * dx + dy * dy;
        let share = if square == 0.0 {
            0.0
        } else {
            ((x - p[0][0]) * dx + (y - p[0][1]) * dy) / square
        };
        let share = share.clamp(0.0, 1.0);
        (x - p[0][0] - dx * share).hypot(y - p[0][1] - dy * share)
    });
    parts.fold(f32::MAX, f32::min)
}

/// Places every two points along the parts, so that a part that leaves a shape between two of its points
/// is seen.
fn along(way: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let mut out = Vec::new();
    for p in way.windows(2) {
        let steps = (length(p) / 2.0).ceil().max(1.0);
        let mut step = 0.0;
        while step <= steps {
            let part = step / steps;
            out.push([
                p[0][0] + (p[1][0] - p[0][0]) * part,
                p[0][1] + (p[1][1] - p[0][1]) * part,
            ]);
            step += 1.0;
        }
    }
    out
}

fn square(w: f32, h: f32) -> Vec<[f32; 2]> {
    vec![[0.0, 0.0], [w, 0.0], [w, h], [0.0, h], [0.0, 0.0]]
}

/// Two parts cross within both, not only at their ends.
fn cross(a: [f32; 2], b: [f32; 2], c: [f32; 2], d: [f32; 2]) -> bool {
    let side = |p: [f32; 2], q: [f32; 2], r: [f32; 2]| {
        (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])
    };
    let small = 1e-2;
    let (first, second) = (side(a, b, c), side(a, b, d));
    let (third, fourth) = (side(c, d, a), side(c, d, b));
    let apart = |x: f32, y: f32| (x > small && y < -small) || (x < -small && y > small);
    apart(first, second) && apart(third, fourth)
}

fn crosses_itself(area: &[[f32; 2]]) -> bool {
    let n = area.len();
    (0..n)
        .any(|i| (i + 1..n).any(|k| cross(area[i], area[(i + 1) % n], area[k], area[(k + 1) % n])))
}

fn by_hand(hand: Hand) -> Element {
    let mut e = shape("a", [0.0, 0.0, 200.0, 100.0]);
    e.look.hand = hand;
    e.look.round = false;
    e
}

/// `CNV-100`: the same each time, also when it stands elsewhere or is turned; another seed gives others.
#[test]
fn cnv100_an_element_keeps_its_strokes() {
    for hand in [Hand::Calm, Hand::Quick] {
        let mut e = by_hand(hand);
        e.look.fill = Some(RED);
        e.look.hatch = Hatch::Lines;
        let first = all_points(&local(&e));
        assert_eq!(all_points(&local(&e)), first, "the same each time");
        let away = moved(&e, [64.0, -32.0]);
        assert_near(
            all_points(&local(&away)).as_flattened(),
            first.as_flattened(),
            0.01,
        );
        let mut turned = e.clone();
        turned.angle = 0.7;
        assert_near(
            all_points(&local(&turned)).as_flattened(),
            first.as_flattened(),
            0.01,
        );
        let mut other = e.clone();
        other.seed = e.seed.wrapping_add(1);
        assert_ne!(all_points(&local(&other)), first, "another seed");
    }
}

/// `CNV-101`: twice around the box of 200 by 100 is 1200 points of way; wavering makes it a little longer.
#[test]
fn cnv101_edges_by_hand_are_drawn_twice_and_waver_within_bounds() {
    for (hand, most) in [(Hand::Calm, 3.0), (Hand::Quick, 8.0)] {
        for seed in 1..=20 {
            let mut e = by_hand(hand);
            e.seed = seed;
            let all = local(&e);
            let far: Vec<_> = all.iter().flat_map(|s| along(points(s))).collect();
            let way = square(200.0, 100.0);
            let worst = far.iter().map(|p| distance(*p, &way)).fold(0.0, f32::max);
            assert!(
                worst <= most + 0.01,
                "{hand:?} with seed {seed} is {worst} beside its way"
            );
            assert!(worst > 0.05, "{hand:?} does not waver");
            let twice = ink_length(&all);
            assert!(
                (1100.0..1400.0).contains(&twice),
                "{hand:?}: {twice} points of way"
            );
        }
    }
}

/// `CNV-102`
#[test]
fn cnv102_edges_with_a_ruler_are_exact() {
    let diamond = [
        [100.0, 0.0],
        [200.0, 50.0],
        [100.0, 100.0],
        [0.0, 50.0],
        [100.0, 0.0],
    ];
    for (form, way) in [
        (Form::Rectangle, square(200.0, 100.0)),
        (Form::Diamond, diamond.to_vec()),
    ] {
        let mut e = Element::new(id("a"), form, [0.0, 0.0, 200.0, 100.0]);
        e.look = plain_look();
        let all = local(&e);
        assert!(!all.is_empty());
        for p in all.iter().flat_map(|s| along(points(s))) {
            assert!(distance(p, &way) <= 0.02, "{p:?} is beside the edge");
        }
        // Each corner is on a stroke, so the whole edge is drawn.
        for corner in way {
            let nearest = all
                .iter()
                .map(|s| distance(corner, points(s)))
                .fold(f32::MAX, f32::min);
            assert!(nearest <= 0.02, "the corner {corner:?} is not drawn");
        }
    }
}

/// `CNV-103`: a quarter of 80 is 20; a quarter of 400 is 100, so the most, 32, counts.
#[test]
fn cnv103_round_corners_have_a_quarter_of_the_shorter_side_and_at_most_32() {
    for (size, radius) in [
        ([200.0, 80.0], 20.0),
        ([60.0, 300.0], 15.0),
        ([400.0, 400.0], 32.0),
        ([500.0, 128.0], 32.0),
    ] {
        let mut e = shape("a", [0.0, 0.0, size[0], size[1]]);
        e.look.round = true;
        let (edge, closed) = outline(&e);
        assert!(closed);
        let level: Vec<f32> = edge
            .iter()
            .filter(|p| p[1].abs() < 0.01)
            .map(|p| p[0])
            .collect();
        let (from, to) = (
            level.iter().copied().fold(f32::MAX, f32::min),
            level.iter().copied().fold(0.0, f32::max),
        );
        assert_near(&[from, to], &[radius, size[0] - radius], 0.5);
        let upright: Vec<f32> = edge
            .iter()
            .filter(|p| p[0].abs() < 0.01)
            .map(|p| p[1])
            .collect();
        let from = upright.iter().copied().fold(f32::MAX, f32::min);
        assert_near(&[from], &[radius], 0.5);
        for [x, y] in edge {
            assert!((-0.01..=size[0] + 0.01).contains(&x) && (-0.01..=size[1] + 0.01).contains(&y));
        }
    }
}

/// `CNV-103`: the round corners of a diamond stay within it, and its points are gone.
#[test]
fn cnv103_round_corners_of_a_diamond_stay_within_it() {
    let mut e = Element::new(id("a"), Form::Diamond, [0.0, 0.0, 200.0, 100.0]);
    e.look.round = true;
    let (edge, _) = outline(&e);
    for [x, y] in &edge {
        let reach = (x - 100.0).abs() / 100.0 + (y - 50.0).abs() / 50.0;
        assert!(reach <= 1.001, "{x}, {y} is outside of the diamond");
    }
    for corner in [[0.0, 50.0], [100.0, 0.0], [200.0, 50.0], [100.0, 100.0]] {
        assert!(
            distance(corner, &edge) > 1.0,
            "the corner {corner:?} is sharp"
        );
    }
}

/// Where the lines of the upper edge stand at this place along it.
fn upper_edge_at(all: &[Stroke], x: f32) -> Vec<f32> {
    let mut heights = Vec::new();
    for stroke in of_paint(all, Paint::Ink) {
        for p in points(stroke).windows(2) {
            let (a, b) = (p[0], p[1]);
            if (a[0] - x) * (b[0] - x) <= 0.0
                && near(a[1], 0.0, 9.0)
                && near(b[1], 0.0, 9.0)
                && a[0] != b[0]
            {
                heights.push(a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0]));
            }
        }
    }
    heights.sort_by(f32::total_cmp);
    heights.dedup_by(|a, b| near(*a, *b, 0.001));
    heights
}

/// `CNV-104`: the waves of the upper edge stand at the same places when the box becomes wider and higher.
#[test]
fn cnv104_waves_stay_where_they_are_while_the_size_changes() {
    let small = by_hand(Hand::Quick);
    let mut large = small.clone();
    large.area = [0.0, 0.0, 208.0, 104.0];
    let (small, large) = (local(&small), local(&large));
    for x in [30.0, 50.0, 70.0, 90.0, 110.0, 130.0, 150.0] {
        let (before, now) = (upper_edge_at(&small, x), upper_edge_at(&large, x));
        assert!(!before.is_empty());
        assert_near(&now, &before, 0.75);
    }
}

/// `CNV-105`: once around the box is 600 points.
#[test]
fn cnv105_dashed_and_dotted_edges_are_drawn_once() {
    for dashes in [Dashes::Dashed, Dashes::Dotted] {
        for hand in [Hand::Ruler, Hand::Calm, Hand::Quick] {
            let mut e = by_hand(hand);
            e.look.dashes = dashes;
            let all = local(&e);
            let once = ink_length(&all);
            assert!(
                (550.0..720.0).contains(&once),
                "{dashes:?} {hand:?}: {once} points of way"
            );
            for stroke in of_paint(&all, Paint::Ink) {
                assert!(matches!(stroke, Stroke::Line { dashes: d, .. } if *d == dashes));
            }
        }
    }
}

/// `CNV-106`: a star has dents; so has a cross.
#[test]
fn cnv106_hatching_stays_within_the_edge() {
    for form in [
        Outline::Star,
        Outline::Cross,
        Outline::ArrowRight,
        Outline::Cloud,
    ] {
        for hatch in [Hatch::Lines, Hatch::Crossed, Hatch::Zigzag] {
            for hand in [Hand::Ruler, Hand::Calm, Hand::Quick] {
                let mut e = outlined("a", form, [0.0, 0.0, 160.0, 120.0]);
                e.look.fill = Some(RED);
                e.look.hatch = hatch;
                e.look.hand = hand;
                let (mut edge, _) = form.edge([160.0, 120.0]);
                let all = local(&e);
                let lines = of_paint(&all, Paint::Fill);
                assert!(!lines.is_empty(), "{form:?} {hatch:?} is not filled");
                let corners = edge.clone();
                edge.push(corners[0]);
                for p in lines.iter().flat_map(|s| along(points(s))) {
                    let within = inside(p, &corners) || distance(p, &edge) <= 0.5;
                    assert!(within, "{form:?} {hatch:?} {hand:?}: {p:?} is outside");
                }
            }
        }
    }
}

/// `CNV-106`: a rectangle and an ellipse have no dents.
#[test]
fn cnv106_a_zigzag_is_one_line() {
    for form in [Form::Rectangle, Form::Ellipse, Form::Diamond] {
        let mut e = Element::new(id("a"), form, [0.0, 0.0, 200.0, 100.0]);
        e.look.fill = Some(RED);
        e.look.hatch = Hatch::Zigzag;
        let all = local(&e);
        let lines = of_paint(&all, Paint::Fill);
        assert_eq!(lines.len(), 1, "{:?}", e.form);
        assert!(matches!(lines[0], Stroke::Line { .. }));
        let [left, top, right, bottom] = bounds(points(lines[0]).iter().copied());
        assert!(
            right - left > 120.0 && bottom - top > 60.0,
            "it goes through the area"
        );
    }
}

fn filled_line(points: &[[f32; 2]]) -> Element {
    let mut e = line("a", points);
    e.look = plain_look();
    e.look.fill = Some(RED);
    e.look.hatch = Hatch::Solid;
    e
}

/// `CNV-107`: a bow tie, whose edges cross in the middle, consists of two triangles of 2,500 each.
#[test]
fn cnv107_an_area_that_crosses_itself_is_drawn_in_parts() {
    let bow = [
        [0.0, 0.0],
        [100.0, 100.0],
        [100.0, 0.0],
        [0.0, 100.0],
        [0.0, 0.0],
    ];
    let all = local(&filled_line(&bow));
    let parts = of_paint(&all, Paint::Fill);
    assert!(parts.len() >= 2, "{} parts", parts.len());
    let mut sum = 0.0;
    for part in parts {
        assert!(matches!(part, Stroke::Area { .. }));
        assert!(!crosses_itself(points(part)), "{part:?} crosses itself");
        sum += area_of(points(part));
    }
    assert!(near(sum, 5000.0, 50.0), "the parts cover {sum}");
}

fn area_of(points: &[[f32; 2]]) -> f32 {
    let n = points.len();
    let twice: f32 = (0..n)
        .map(|i| {
            let (a, b) = (points[i], points[(i + 1) % n]);
            a[0] * b[1] - b[0] * a[1]
        })
        .sum();
    (twice / 2.0).abs()
}

const HEADS: [Head; 11] = [
    Head::Arrow,
    Head::Triangle,
    Head::TriangleEdge,
    Head::Diamond,
    Head::DiamondEdge,
    Head::Circle,
    Head::Dot,
    Head::Bar,
    Head::One,
    Head::Many,
    Head::OneOrMany,
];

fn headed(points: &[[f32; 2]], heads: [Head; 2]) -> Element {
    let mut e = Element::line(id("a"), points, heads);
    e.look = plain_look();
    e
}

/// The strokes of the line itself and those of its heads, which the same line without heads tells apart.
fn apart(e: &Element) -> (Vec<Stroke>, Vec<Stroke>) {
    let mut bare = e.clone();
    connector(&mut bare).heads = [Head::None, Head::None];
    let count = strokes(&bare).len();
    let way = way_of(e);
    let origin = e.area;
    let way: Vec<_> = way
        .iter()
        .map(|p| [p[0] - origin[0], p[1] - origin[1]])
        .collect();
    let (own, heads): (Vec<_>, Vec<_>) = local(e).into_iter().partition(|s| {
        matches!(s, Stroke::Line { .. })
            && points(s).iter().all(|p| distance(*p, &way) < 0.05)
            && length(points(s)) > length(&way) * 0.3
    });
    assert_eq!(own.len(), count, "the line is drawn as without heads");
    (own, heads)
}

/// `CNV-108`: a head of a level line is as far above it as below, and nothing of it is beyond the end.
#[test]
fn cnv108_heads_point_along_the_end_of_their_line() {
    for head in HEADS {
        let (_, drawn) = apart(&headed(&[[0.0, 0.0], [200.0, 0.0]], [Head::None, head]));
        assert!(!drawn.is_empty(), "{head:?} is not drawn");
        let [left, top, right, bottom] = bounds(all_points(&drawn));
        assert!(
            near(-top, bottom, 0.1) && bottom > 1.0,
            "{head:?} from {top} to {bottom}"
        );
        assert!(
            left >= 99.0 && right <= 201.0,
            "{head:?} from {left} to {right}"
        );
        if matches!(
            head,
            Head::Arrow | Head::Triangle | Head::TriangleEdge | Head::Diamond | Head::DiamondEdge
        ) {
            // The point of the head is at the end, and there only.
            let tip: Vec<_> = all_points(&drawn)
                .into_iter()
                .filter(|p| near(p[0], right, 0.05))
                .collect();
            assert!(near(right, 200.0, 1.0), "the tip of {head:?} is at {right}");
            assert!(
                tip.iter().all(|p| near(p[1], 0.0, 0.1)),
                "{head:?} points elsewhere: {tip:?}"
            );
        }
        let (_, start) = apart(&headed(&[[0.0, 0.0], [200.0, 0.0]], [head, Head::None]));
        let [back, _, front, _] = bounds(all_points(&start));
        assert_near(&[200.0 - front, 200.0 - back], &[left, right], 0.1);
    }
}

/// `CNV-108`
#[test]
fn cnv108_the_line_stops_before_a_head_with_an_area_or_an_edge() {
    let closed = [
        Head::Triangle,
        Head::TriangleEdge,
        Head::Diamond,
        Head::DiamondEdge,
        Head::Circle,
        Head::Dot,
    ];
    for head in closed {
        let (own, drawn) = apart(&headed(&[[0.0, 0.0], [200.0, 0.0]], [Head::None, head]));
        let end = bounds(all_points(&own))[2];
        let begin = bounds(all_points(&drawn))[0];
        assert!(
            end <= begin + 1.0,
            "{head:?} begins at {begin}, the line ends at {end}"
        );
        assert!(
            end >= begin - 2.0,
            "no gap before {head:?}: {end} and {begin}"
        );
    }
}

/// `CNV-108`
#[test]
fn cnv108_heads_have_no_dashes() {
    for head in HEADS {
        for dashes in [Dashes::Dashed, Dashes::Dotted] {
            let mut e = headed(&[[0.0, 0.0], [200.0, 0.0]], [Head::None, head]);
            e.look.dashes = dashes;
            let (own, drawn) = apart(&e);
            assert!(
                own.iter()
                    .all(|s| matches!(s, Stroke::Line { dashes: d, .. } if *d == dashes))
            );
            for stroke in &drawn {
                if let Stroke::Line { dashes, .. } = stroke {
                    assert_eq!(*dashes, Dashes::Solid, "{head:?}");
                }
            }
        }
    }
}

/// `CNV-109`: after the corner of the elbow the line goes down, so the head does too.
#[test]
fn cnv109_a_head_follows_the_end_of_an_elbow() {
    let mut e = headed(
        &[[0.0, 0.0], [100.0, 0.0], [100.0, 100.0]],
        [Head::None, Head::Triangle],
    );
    connector(&mut e).course = Course::Elbow;
    let (_, drawn) = apart(&e);
    let [left, top, right, bottom] = bounds(all_points(&drawn));
    assert!(
        near(100.0 - left, right - 100.0, 0.1),
        "from {left} to {right}"
    );
    assert!(
        near(bottom, 100.0, 1.0) && top >= 49.0,
        "from {top} to {bottom}"
    );
}

/// `CNV-109`: the tip is at the end of the curve, and the middle of the head lies behind it on the way.
#[test]
fn cnv109_a_head_follows_the_end_of_a_curve() {
    let mut e = headed(
        &[[0.0, 0.0], [120.0, 0.0], [160.0, 120.0]],
        [Head::None, Head::Triangle],
    );
    connector(&mut e).course = Course::Curved;
    let way = way_of(&e);
    let all = local(&e);
    let origin = e.area;
    let end = [
        way[way.len() - 1][0] - origin[0],
        way[way.len() - 1][1] - origin[1],
    ];
    let head = of_paint(&all, Paint::Ink)
        .into_iter()
        .filter(|s| matches!(s, Stroke::Area { .. }));
    let corners: Vec<_> = head.flat_map(points).copied().collect();
    assert!(!corners.is_empty(), "the head is an area");
    assert!(
        corners
            .iter()
            .any(|p| (p[0] - end[0]).hypot(p[1] - end[1]) < 1.0),
        "the tip is at the end"
    );
    let back: Vec<_> = corners
        .iter()
        .filter(|p| (p[0] - end[0]).hypot(p[1] - end[1]) >= 1.0)
        .collect();
    let count = f32::from(u16::try_from(back.len()).unwrap());
    let sum = back
        .iter()
        .fold([0.0, 0.0], |s, p| [s[0] + p[0], s[1] + p[1]]);
    let way: Vec<_> = way
        .iter()
        .map(|p| [p[0] - origin[0], p[1] - origin[1]])
        .collect();
    let behind = distance([sum[0] / count, sum[1] / count], &way);
    assert!(
        behind < 2.0,
        "the back of the head is {behind} beside the line"
    );
}

/// `CNV-109`: of a line of 10 points a head takes at most 5, and where there are two, 4 each.
#[test]
fn cnv109_heads_leave_room_for_a_short_line() {
    for head in HEADS {
        let (_, one) = apart_short([Head::None, head]);
        let [left, ..] = bounds(all_points(&one));
        assert!(left >= 5.0 - 0.1, "{head:?} begins at {left} of 10");
        let (_, two) = apart_short([head, head]);
        for p in all_points(&two) {
            assert!(p[0] <= 4.1 || p[0] >= 5.9, "two of {head:?} reach {}", p[0]);
        }
    }
}

/// The part of a short line within which no head may stand is all that counts, so the line itself, which
/// lies on the axis, is told apart by its height.
fn apart_short(heads: [Head; 2]) -> (Vec<Stroke>, Vec<Stroke>) {
    let all = local(&headed(&[[0.0, 0.0], [10.0, 0.0]], heads));
    all.into_iter()
        .partition(|s| points(s).iter().all(|p| near(p[1], 0.0, 0.01)))
}

fn pen(points: &[[f32; 2]], pressures: &[f32]) -> Element {
    let [left, top, right, bottom] = bounds(points.iter().copied());
    let form = Form::Pen(PenLine {
        points: points.to_vec(),
        pressures: pressures.to_vec(),
    });
    let mut e = Element::new(id("a"), form, [left, top, right - left, bottom - top]);
    e.look.width = 4.0;
    e
}

/// How high the ink of a level pen line is at this place.
fn height_at(all: &[Stroke], x: f32) -> f32 {
    let mut heights = Vec::new();
    for stroke in of_paint(all, Paint::Ink) {
        let p = points(stroke);
        let half = if let Stroke::Line { width, .. } = stroke {
            width / 2.0
        } else {
            0.0
        };
        let round = if matches!(stroke, Stroke::Area { .. }) {
            p.len()
        } else {
            p.len() - 1
        };
        for i in 0..round {
            let (a, b) = (p[i], p[(i + 1) % p.len()]);
            if (a[0] - x) * (b[0] - x) <= 0.0 && a[0] != b[0] {
                let y = a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0]);
                heights.extend([y - half, y + half]);
            }
        }
    }
    let high = heights.iter().copied().fold(f32::MIN, f32::max);
    let low = heights.iter().copied().fold(f32::MAX, f32::min);
    assert!(high >= low, "no ink at {x}");
    high - low
}

fn level(from: u16, to: u16, step: usize) -> Vec<[f32; 2]> {
    (from..=to)
        .step_by(step)
        .map(|x| [f32::from(x), 0.0])
        .collect()
}

/// `CNV-110`: pressed softly in the left half, hard in the right one.
#[test]
fn cnv110_a_pen_line_is_wider_where_it_is_pressed_harder() {
    let way = level(0, 200, 4);
    let soft_hard: Vec<f32> = way
        .iter()
        .map(|p| if p[0] < 100.0 { 0.2 } else { 0.9 })
        .collect();
    let all = local(&pen(&way, &soft_hard));
    let (soft, hard) = (height_at(&all, 50.0), height_at(&all, 150.0));
    assert!(hard > soft * 1.2, "{soft} where soft, {hard} where hard");
}

/// `CNV-110`: without a pressure the points of a slow hand lie closer together.
#[test]
fn cnv110_a_pen_line_without_pressure_is_wider_where_the_hand_is_slower() {
    let mut way = level(0, 150, 30);
    way.extend(level(151, 250, 1));
    let all = local(&pen(&way, &[]));
    let (fast, slow) = (height_at(&all, 110.0), height_at(&all, 220.0));
    assert!(slow > fast * 1.1, "{fast} where fast, {slow} where slow");
}

/// `CNV-111`: what was drawn before the last points is the same when more points follow. Around the last
/// points themselves the round end of the line stands, so they are left out.
#[test]
fn cnv111_a_pen_line_stays_as_it_is_while_it_is_drawn() {
    let way: Vec<[f32; 2]> = level(0, 300, 5);
    let pressure = |p: &[[f32; 2]]| p.iter().map(|p| 0.3 + p[0] / 600.0).collect::<Vec<_>>();
    for pressed in [true, false] {
        let part = |count: usize| {
            let way = &way[..count];
            local(&pen(way, &if pressed { pressure(way) } else { Vec::new() }))
        };
        let (early, late) = (part(31), part(61));
        for x in [3.0, 20.0, 50.0, 80.0, 110.0, 138.0] {
            assert_near(&[height_at(&late, x)], &[height_at(&early, x)], 0.02);
        }
    }
}

/// `CNV-112`: a line with two loops and a sharp turn.
#[test]
fn cnv112_no_area_of_a_pen_line_crosses_itself() {
    let mut way = Vec::new();
    for step in 0..=120_u8 {
        let turn = f32::from(step) * 0.1;
        way.push([turn * 12.0 + 40.0 * turn.sin(), 40.0 - 40.0 * turn.cos()]);
    }
    way.extend([[60.0, 90.0], [140.0, 92.0], [58.0, 94.0]]);
    let pressures: Vec<f32> = way
        .iter()
        .enumerate()
        .map(|(i, _)| if i % 7 < 3 { 0.2 } else { 0.9 })
        .collect();
    for pressures in [Vec::new(), pressures] {
        let all = local(&pen(&way, &pressures));
        let areas: Vec<_> = of_paint(&all, Paint::Ink)
            .into_iter()
            .filter(|s| matches!(s, Stroke::Area { .. }))
            .collect();
        assert!(!areas.is_empty());
        for area in areas {
            assert!(!crosses_itself(points(area)), "an area crosses itself");
        }
    }
}

/// `CNV-113`: a dot is as wide as it is high, and around the place.
#[test]
fn cnv113_a_press_of_the_pen_is_a_dot() {
    for pressures in [vec![], vec![0.5]] {
        let all = strokes(&pen(&[[0.0, 0.0]], &pressures));
        assert_eq!(of_paint(&all, Paint::Ink).len(), all.len());
        assert!(!all.is_empty(), "a press leaves something");
        for stroke in &all {
            let [left, top, right, bottom] = bounds(points(stroke).iter().copied());
            let round = if let Stroke::Line { width, .. } = stroke {
                *width
            } else {
                0.0
            };
            let (w, h) = (right - left + round, bottom - top + round);
            assert!(w > 0.5 && near(w, h, w * 0.15), "{w} by {h}");
        }
    }
}

/// `CNV-113`
#[test]
fn cnv113_a_dashed_pen_line_has_one_width() {
    let way = level(0, 200, 4);
    let pressures: Vec<f32> = way
        .iter()
        .map(|p| if p[0] < 100.0 { 0.2 } else { 0.9 })
        .collect();
    for dashes in [Dashes::Dashed, Dashes::Dotted] {
        let mut e = pen(&way, &pressures);
        e.look.dashes = dashes;
        let all = local(&e);
        let widths: Vec<f32> = all
            .iter()
            .filter_map(|s| match s {
                Stroke::Line {
                    width, dashes: d, ..
                } if *d == dashes => Some(*width),
                _ => None,
            })
            .collect();
        assert!(!widths.is_empty(), "the line is drawn with {dashes:?}");
        assert!(
            widths.iter().all(|w| near(*w, widths[0], 0.001)),
            "{widths:?}"
        );
        assert_near(&[height_at(&all, 150.0)], &[height_at(&all, 50.0)], 0.01);
    }
}

/// `CNV-114`: the way around a square ends 8 points before its start, or 9, which is too far.
#[test]
fn cnv114_a_closed_pen_line_with_a_fill_is_filled() {
    let around = |gap: f32| {
        let mut way: Vec<[f32; 2]> = level(0, 100, 10);
        way.extend((1..=10_u8).map(|y| [100.0, f32::from(y) * 10.0]));
        way.extend((0..=9_u8).rev().map(|x| [f32::from(x) * 10.0, 100.0]));
        way.extend((2..=9_u8).rev().map(|y| [0.0, f32::from(y) * 10.0]));
        way.push([0.0, gap]);
        let mut e = pen(&way, &[]);
        e.look.fill = Some(RED);
        e.look.hatch = Hatch::Solid;
        e
    };
    for gap in [0.0, 5.0, 7.9] {
        let all = local(&around(gap));
        let areas = of_paint(&all, Paint::Fill);
        assert!(
            areas.iter().any(|a| inside([50.0, 50.0], points(a))),
            "the middle is empty at {gap}"
        );
    }
    assert!(
        of_paint(&local(&around(9.0)), Paint::Fill).is_empty(),
        "9 points are not within 8"
    );
    let mut empty = around(0.0);
    empty.look.fill = None;
    assert!(
        of_paint(&local(&empty), Paint::Fill).is_empty(),
        "without a fill nothing is filled"
    );
}

/// `CNV-115`: 10,000 points of a line and 1 million points of way are the limits of `CNV-004`.
#[test]
fn cnv115_an_element_at_the_limits_has_a_bounded_number_of_strokes() {
    let jagged: Vec<[f32; 2]> = (0..10_000_u16)
        .map(|i| [f32::from(i), if i % 2 == 0 { 0.0 } else { 90_000.0 }])
        .collect();
    let mut all = Vec::new();
    for hand in [Hand::Ruler, Hand::Quick] {
        for hatch in [Hatch::Lines, Hatch::Crossed, Hatch::Zigzag] {
            for form in [Form::Rectangle, Form::Ellipse, Form::Shape(Outline::Star)] {
                let mut e = Element::new(id("a"), form, [0.0, 0.0, 1e6, 1e6]);
                e.look.fill = Some(RED);
                e.look.hatch = hatch;
                e.look.hand = hand;
                all.push(e);
            }
        }
        let mut e = line("a", &jagged);
        e.look.hand = hand;
        e.look.fill = Some(RED);
        all.push(e.clone());
        connector(&mut e).course = Course::Curved;
        all.push(e);
    }
    let mut e = pen(&jagged, &[]);
    e.look.fill = Some(RED);
    all.push(e);
    for e in all {
        drawing([e.clone()]); // The drawing takes it, so it is within the limits.
        let strokes = strokes(&e);
        let points: usize = strokes.iter().map(|s| points(s).len()).sum();
        assert!(points <= 300_000, "{points} points of {:?}", e.look);
        assert!(
            strokes.len() <= 10_000,
            "{} strokes of {:?}",
            strokes.len(),
            e.look
        );
    }
}

/// `CNV-116`
#[test]
fn cnv116_elements_without_a_size_or_a_finite_place_give_finite_strokes_or_none() {
    let bad = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 0.0, -5.0];
    let empty_line = Form::Line(Connector {
        points: Vec::new(),
        ..Connector::default()
    });
    let mut forms = vec![Form::Rectangle, Form::Diamond, Form::Ellipse, empty_line];
    forms.push(Form::Pen(PenLine {
        points: Vec::new(),
        pressures: Vec::new(),
    }));
    for value in bad {
        let points = vec![[value, 0.0], [10.0, value], [value, value]];
        forms.push(Form::Line(Connector {
            points: points.clone(),
            heads: [Head::Triangle; 2],
            ..Connector::default()
        }));
        forms.push(Form::Pen(PenLine {
            points,
            pressures: vec![value; 3],
        }));
    }
    forms.extend(Outline::ALL.iter().map(|o| Form::Shape(*o)));
    for form in forms {
        for value in bad {
            for area in [[value; 4], [0.0, 0.0, value, 50.0], [0.0, 0.0, 50.0, value]] {
                let mut e = Element::new(Id::new("a"), form.clone(), area);
                e.look.fill = Some(RED);
                e.look.hatch = Hatch::Crossed;
                for p in all_points(&strokes(&e)) {
                    assert!(p[0].is_finite() && p[1].is_finite(), "{form:?} in {area:?}");
                }
            }
        }
    }
}
