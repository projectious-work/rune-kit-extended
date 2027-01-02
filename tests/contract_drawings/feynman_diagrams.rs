//! `feynman-diagrams@v1`: particles, their lines and the points where they meet.

use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::drawing::{
    Drawing, FARTHEST_VERTEX, FeynmanDiagram, FeynmanLine, FeynmanVertex, MOST_PARTICLES,
    MOST_VERTICES, Mark, Particle, VertexLook,
};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::math::math_line_words;

use crate::pen::{self, Point, area, code, drawn, id, said, texts, way};
use crate::support;
use crate::window;

/// One column and one row in the neutral design.
const STEP: f32 = 96.0;

fn bare(name: &str, column: f32, row: f32) -> FeynmanVertex {
    FeynmanVertex::new(name)
        .look(VertexLook::Bare)
        .at(column, row)
}

fn line(name: &str, particle: Particle, from: &str, to: &str) -> FeynmanLine {
    FeynmanLine::new(name, particle, from, to)
}

fn diagram(vertices: Vec<FeynmanVertex>, lines: Vec<FeynmanLine>) -> FeynmanDiagram {
    FeynmanDiagram::new(vertices, lines).unwrap()
}

/// Two places side by side, two columns apart, joined by one line.
fn joined(line: FeynmanLine) -> FeynmanDiagram {
    diagram(vec![bare("A", 0.0, 0.0), bare("B", 2.0, 0.0)], vec![line])
}

fn two_in_two_out() -> Vec<FeynmanVertex> {
    vec![
        FeynmanVertex::incoming("in1", "e1"),
        FeynmanVertex::incoming("in2", "e2"),
        FeynmanVertex::outgoing("out1", "m1"),
        FeynmanVertex::outgoing("out2", "m2"),
        FeynmanVertex::new("a"),
        FeynmanVertex::new("b"),
    ]
}

/// An electron and a positron become a muon and an antimuon.
fn annihilation() -> FeynmanDiagram {
    let lines = vec![
        line("l1", Particle::Fermion, "in1", "a"),
        line("l2", Particle::Fermion, "a", "in2"),
        line("l3", Particle::Photon, "a", "b")
            .named("gam")
            .momentum("kk"),
        line("l4", Particle::Fermion, "b", "out1"),
        line("l5", Particle::Fermion, "out2", "b"),
    ];
    diagram(two_in_two_out(), lines)
}

/// Two electrons exchange a photon and fly on.
fn exchange() -> FeynmanDiagram {
    let lines = vec![
        line("l1", Particle::Fermion, "in1", "a"),
        line("l2", Particle::Fermion, "a", "out1"),
        line("l3", Particle::Photon, "a", "b"),
        line("l4", Particle::Fermion, "in2", "b"),
        line("l5", Particle::Fermion, "b", "out2"),
    ];
    diagram(two_in_two_out(), lines)
}

/// Four points in a ring, each with one particle from outside.
fn square() -> FeynmanDiagram {
    let mut vertices = two_in_two_out();
    vertices.extend([FeynmanVertex::new("c"), FeynmanVertex::new("d")]);
    let lines = vec![
        line("l1", Particle::Photon, "in1", "a"),
        line("l2", Particle::Photon, "in2", "b"),
        line("l3", Particle::Photon, "c", "out1"),
        line("l4", Particle::Photon, "d", "out2"),
        line("l5", Particle::Fermion, "a", "c"),
        line("l6", Particle::Fermion, "c", "d"),
        line("l7", Particle::Fermion, "d", "b"),
        line("l8", Particle::Fermion, "b", "a"),
    ];
    diagram(vertices, lines)
}

/// An electron gives off a photon, then another one, and takes them back in turn.
fn nested() -> FeynmanDiagram {
    let mut vertices = vec![
        FeynmanVertex::incoming("in1", "e1"),
        FeynmanVertex::outgoing("out1", "e2"),
    ];
    vertices.extend(["a", "b", "c", "d"].map(FeynmanVertex::new));
    let way = ["in1", "a", "b", "c", "d", "out1"];
    let mut lines: Vec<_> = way
        .windows(2)
        .map(|pair| {
            line(
                &format!("{}{}", pair[0], pair[1]),
                Particle::Fermion,
                pair[0],
                pair[1],
            )
        })
        .collect();
    lines.push(line("outer", Particle::Photon, "a", "d"));
    lines.push(line("inner", Particle::Photon, "b", "c"));
    diagram(vertices, lines)
}

/// Where the contract leaves it open which of two codes fits.
fn refused(result: Result<FeynmanDiagram, ModelError>, name: &str) {
    let code = code(result);
    let fitting = ["invalid_domain", "limit_exceeded"];
    assert!(fitting.contains(&code), "{name}: {code}");
}

/// `FEY-010`, J4.1: each fault by itself.
#[test]
fn fey010_journey_4_wrong_diagrams_are_refused_with_a_code() {
    let new = |vertices, lines| code(FeynmanDiagram::new(vertices, lines));
    let two = || vec![FeynmanVertex::new("A"), FeynmanVertex::new("B")];
    let plain = |name: &str, from: &str, to: &str| line(name, Particle::Plain, from, to);
    assert_eq!(
        new(
            vec![FeynmanVertex::new("A"), FeynmanVertex::new("A")],
            vec![]
        ),
        "duplicate_id"
    );
    assert_eq!(
        new(two(), vec![plain("l", "A", "B"), plain("l", "B", "A")]),
        "duplicate_id"
    );
    assert_eq!(
        new(two(), vec![plain("A", "A", "B")]),
        "duplicate_id",
        "unique together"
    );
    assert_eq!(new(two(), vec![plain("l", "A", "Q")]), "unknown_id");
    assert_eq!(new(two(), vec![plain("l", "Q", "A")]), "unknown_id");
    for bad in [f32::NAN, f32::INFINITY] {
        assert_eq!(new(vec![bare("A", bad, 0.0)], vec![]), "non_finite");
        assert_eq!(new(vec![bare("A", 0.0, bad)], vec![]), "non_finite");
        assert_eq!(
            new(two(), vec![plain("l", "A", "B").bend(bad)]),
            "non_finite"
        );
    }
    for end in [
        FeynmanVertex::incoming("X", "e"),
        FeynmanVertex::outgoing("X", "e"),
    ] {
        let mut all = two();
        all.push(end);
        assert_eq!(
            new(all.clone(), vec![plain("k", "A", "B")]),
            "invalid_domain"
        );
        assert_eq!(new(all.clone(), vec![plain("k", "X", "B")]), "accepted");
        let both = vec![plain("k", "X", "B"), plain("l", "X", "A")];
        assert_eq!(new(all, both), "invalid_domain", "two lines");
    }
}

/// `FEY-010`: 100 columns or rows to each side and 150 degrees to each side.
#[test]
fn fey010_places_and_bends_have_limits() {
    assert!((FARTHEST_VERTEX - 100.0).abs() < f32::EPSILON);
    let at = |column, row| FeynmanDiagram::new(vec![bare("A", column, row)], vec![]);
    for side in [-1.0, 1.0] {
        assert_eq!(code(at(100.0 * side, 0.0)), "accepted");
        assert_eq!(code(at(0.0, 100.0 * side)), "accepted");
        refused(at(101.0 * side, 0.0), "too many columns away");
        refused(at(0.0, 101.0 * side), "too many rows away");
        let bent = |degrees: f32| {
            let vertices = vec![bare("A", 0.0, 0.0), bare("B", 1.0, 0.0)];
            let line = line("l", Particle::Plain, "A", "B").bend(degrees * side);
            FeynmanDiagram::new(vertices, vec![line])
        };
        assert_eq!(code(bent(150.0)), "accepted");
        refused(bent(151.0), "too much of a bend");
    }
}

/// Lines to the next point, then to the one after it.
fn many(points: usize, lines: usize) -> Result<FeynmanDiagram, ModelError> {
    let vertices = (0..points).map(|n| FeynmanVertex::new(format!("v{n}")));
    let lines = (0..lines).map(|n| {
        let to = (n + 1 + n / points) % points;
        line(
            &format!("l{n}"),
            Particle::ALL[n % Particle::ALL.len()],
            &format!("v{}", n % points),
            &format!("v{to}"),
        )
        .named("p")
    });
    FeynmanDiagram::new(vertices.collect(), lines.collect())
}

/// `FEY-010` and `FEY-040`: 200 points and 400 lines are arranged and drawn whole, one more is refused.
/// `FEY-027` keeps the names of so many lines at their first place.
#[test]
fn fey040_the_largest_diagram_is_drawn_whole() {
    assert_eq!((MOST_VERTICES, MOST_PARTICLES), (200, 400));
    let drawing = drawn(&many(200, 400).unwrap());
    pen::assert_whole(&drawing, 600);
    let names = texts(&drawing)
        .iter()
        .filter(|(words, _)| words == "p")
        .count();
    assert_eq!(names, 400);
    assert_eq!(code(many(201, 0)), "limit_exceeded");
    assert_eq!(code(many(200, 401)), "limit_exceeded");
}

/// `FEY-011`: the number of lines less that of the points, and one for each connected piece.
#[test]
fn fey011_independent_loops_are_counted() {
    assert_eq!(annihilation().loops(), 0);
    assert_eq!(exchange().loops(), 0);
    assert_eq!(square().loops(), 1);
    assert_eq!(nested().loops(), 2);
    let around = joined(line("l", Particle::Gluon, "A", "A"));
    assert_eq!(around.loops(), 1, "a line back to its own point");
    let names = ["A", "B", "C", "D"];
    let lines = [
        ("1", "A", "B"),
        ("2", "A", "B"),
        ("3", "C", "D"),
        ("4", "D", "C"),
        ("5", "C", "D"),
    ]
    .map(|(name, from, to)| line(name, Particle::Scalar, from, to));
    let apart = diagram(names.map(FeynmanVertex::new).to_vec(), lines.to_vec());
    assert_eq!(apart.loops(), 1 + 2, "two pieces");
}

fn at(drawing: &Drawing, name: &str) -> Point {
    pen::middle(area(drawing, name))
}

/// `FEY-020`, J1.1: three come in and two go out, named in an order of their own.
#[test]
fn fey020_journey_1_a_diagram_arranges_itself() {
    let vertices = vec![
        FeynmanVertex::outgoing("o2", "o2"),
        FeynmanVertex::new("a"),
        FeynmanVertex::incoming("i3", "i3"),
        FeynmanVertex::incoming("i1", "i1"),
        FeynmanVertex::new("b"),
        FeynmanVertex::incoming("i2", "i2"),
        FeynmanVertex::outgoing("o1", "o1"),
    ];
    let lines = [
        ("1", "i3", "a"),
        ("2", "i1", "a"),
        ("3", "i2", "b"),
        ("4", "a", "b"),
        ("5", "b", "o1"),
        ("6", "a", "o2"),
    ]
    .map(|(name, from, to)| line(name, Particle::Fermion, from, to));
    for (drawing, ins, outs) in [
        (
            drawn(&diagram(vertices, lines.to_vec())),
            vec!["i3", "i1", "i2"],
            vec!["o2", "o1"],
        ),
        (
            drawn(&annihilation()),
            vec!["in1", "in2"],
            vec!["out1", "out2"],
        ),
        (drawn(&exchange()), vec!["in1", "in2"], vec!["out1", "out2"]),
    ] {
        for inner in ["a", "b"] {
            let x = at(&drawing, inner)[0];
            assert!(ins.iter().all(|name| at(&drawing, name)[0] < x), "{inner}");
            assert!(outs.iter().all(|name| at(&drawing, name)[0] > x), "{inner}");
        }
        for side in [ins, outs] {
            for pair in side.windows(2) {
                let down = at(&drawing, pair[1])[1] - at(&drawing, pair[0])[1];
                assert!(down > 1.0, "{pair:?} are not in their order");
            }
        }
    }
}

/// `FEY-020`: one place alone is not enough, so the library arranges all.
#[test]
fn fey020_a_diagram_with_some_places_is_arranged() {
    let vertices = vec![
        FeynmanVertex::incoming("i", "i").at(9.0, 0.0),
        FeynmanVertex::new("a"),
        FeynmanVertex::outgoing("o", "o"),
    ];
    let lines = vec![
        line("1", Particle::Fermion, "i", "a"),
        line("2", Particle::Fermion, "a", "o"),
    ];
    let drawing = drawn(&diagram(vertices, lines));
    let [i, a, o] = ["i", "a", "o"].map(|name| at(&drawing, name)[0]);
    assert!(i < a && a < o, "{i}, {a}, {o}");
}

/// `FEY-021`: no line crosses another one.
#[test]
fn fey021_common_processes_have_no_crossings() {
    for (name, diagram) in [
        ("one particle becomes two", annihilation()),
        ("an exchange", exchange()),
        ("a box", square()),
        ("two nested loops", nested()),
    ] {
        let drawing = drawn(&diagram);
        let ways: Vec<_> = diagram
            .lines()
            .iter()
            .map(|line| (line.id().as_str(), way(&drawing, line.id().as_str())))
            .collect();
        for (n, (one, a)) in ways.iter().enumerate() {
            for (other, b) in &ways[n + 1..] {
                assert!(!pen::lines_cross(a, b), "{name}: {one} crosses {other}");
            }
        }
    }
}

/// `FEY-021`.
#[test]
fn fey021_the_same_diagram_gets_the_same_places() {
    for make in [annihilation, exchange, square, nested] {
        let (one, other) = (make(), make());
        for vertex in one.vertices() {
            let place = one.place(vertex.id());
            assert!(place.is_some());
            assert_eq!(place, other.place(vertex.id()));
        }
        assert_eq!(drawn(&one).marks(), drawn(&other).marks());
    }
}

/// `FEY-022`: one column is 96 points wide and one row 96 points high.
#[test]
fn fey022_given_places_are_kept() {
    let places = [("A", 0.0, 0.0), ("B", 2.5, 1.0), ("C", -1.0, 3.0)];
    let vertices = places.map(|(name, column, row)| bare(name, column, row));
    let lines = vec![
        line("1", Particle::Plain, "A", "B"),
        line("2", Particle::Plain, "B", "C"),
    ];
    let diagram = diagram(vertices.to_vec(), lines);
    let drawing = drawn(&diagram);
    let start = at(&drawing, "A");
    for (name, column, row) in places {
        assert_eq!(diagram.place(&id(name)), Some([column, row]));
        let [x, y] = at(&drawing, name);
        let moved = [x - start[0], y - start[1]];
        let wanted = [column * STEP, row * STEP];
        assert!(pen::distance(moved, wanted) < 1.0, "{name}: {moved:?}");
    }
    assert!(diagram.place(&id("Q")).is_none());
}

/// How far a line leaves the straight way between its ends; above it is less than zero.
fn bow(drawing: &Drawing, name: &str) -> f32 {
    let way = way(drawing, name);
    let (from, to) = (at(drawing, "A"), at(drawing, "B"));
    assert!((from[1] - to[1]).abs() < 0.5, "the two points are level");
    let all = way.iter().map(|p| p[1] - from[1]);
    all.fold(
        0.0,
        |most: f32, v| if v.abs() > most.abs() { v } else { most },
    )
}

/// `FEY-023`, J2.1: the electron goes straight on, the photon around it.
#[test]
fn fey023_journey_2_lines_between_the_same_points_bend_apart() {
    let of = |particles: &[Particle]| {
        let lines = particles.iter().enumerate().map(|(n, particle)| {
            let (from, to) = if n % 2 == 0 { ("A", "B") } else { ("B", "A") };
            line(&n.to_string(), *particle, from, to)
        });
        let vertices = vec![bare("A", 0.0, 0.0), bare("B", 2.0, 0.0)];
        let drawing = drawn(&diagram(vertices, lines.collect()));
        let bows = (0..particles.len()).map(|n| bow(&drawing, &n.to_string()));
        bows.collect::<Vec<_>>()
    };
    let (photon, fermion) = (Particle::Photon, Particle::Fermion);
    for (particles, straight) in [
        (vec![photon, photon], None),
        (vec![fermion, fermion], None),
        (vec![fermion, photon], Some(0)),
        (vec![photon, fermion], Some(1)),
        (vec![photon, fermion, photon], Some(1)),
        (vec![fermion, photon, photon], Some(0)),
        (vec![photon; 4], None),
    ] {
        let bows = of(&particles);
        for (n, one) in bows.iter().enumerate() {
            for other in &bows[n + 1..] {
                assert!((one - other).abs() > 3.0, "{particles:?}: {bows:?}");
            }
        }
        if let Some(n) = straight {
            assert!(bows[n].abs() < 0.5, "{particles:?}: {bows:?}");
        }
    }
}

/// `FEY-024`: the only other line leaves to the right, then to the left, so the room is on the other side.
#[test]
fn fey024_a_line_back_to_its_point_is_a_circle_where_there_is_room() {
    for side in [-1.0, 1.0] {
        let vertices = vec![bare("A", 0.0, 0.0), bare("B", side, 0.0)];
        let lines = vec![
            line("1", Particle::Plain, "A", "B"),
            line("2", Particle::Plain, "A", "A"),
        ];
        let drawing = drawn(&diagram(vertices, lines));
        let (way, point) = (way(&drawing, "2"), at(&drawing, "A"));
        assert!(pen::distance(way[0], point) < 2.0);
        assert!(pen::distance(way[way.len() - 1], point) < 2.0);
        let middle = pen::middle(pen::bounds(&way));
        let radius = pen::distance(middle, point);
        assert!(radius > 4.0 && way.len() > 8);
        for at in &way {
            let far = pen::distance(*at, middle);
            assert!(
                (far - radius).abs() < radius * 0.05 + 1.0,
                "{far}, {radius}"
            );
        }
        assert!(
            (middle[0] - point[0]) * side < -2.0,
            "the circle is on the line"
        );
    }
}

/// `FEY-025`: the line of every kind, drawn straight and with bends up to the limit, reaches both points.
#[test]
fn fey025_every_line_begins_and_ends_at_its_points() {
    for particle in Particle::ALL {
        for bend in [0.0, 40.0, -40.0, 150.0, -150.0] {
            let drawing = drawn(&joined(line("l", particle, "A", "B").bend(bend)));
            let drawn: Vec<Point> = pen::strokes(&drawing)
                .into_iter()
                .flat_map(|(points, _)| [points[0], points[points.len() - 1]])
                .collect();
            let way = way(&drawing, "l");
            for (name, end) in [("A", way[0]), ("B", way[way.len() - 1])] {
                let point = at(&drawing, name);
                let far = drawn.iter().map(|p| pen::distance(*p, point));
                let far = far.fold(f32::MAX, f32::min);
                assert!(far < 3.0, "{particle:?}, {bend}: {far} from {name}");
                assert!(pen::distance(end, point) < 3.0, "{particle:?}, {bend}");
            }
        }
    }
}

/// `FEY-025`: thirteen kinds, compared without their colors.
#[test]
fn fey025_every_kind_has_a_form_of_its_own() {
    assert_eq!(Particle::ALL.len(), 13);
    let mut all: Vec<(Vec<String>, Particle)> = Vec::new();
    for particle in Particle::ALL {
        let drawing = drawn(&joined(line("l", particle, "A", "B")));
        let [wide, high] = drawing.size();
        let form = pen::form(&drawing, [-50.0, -50.0, wide + 100.0, high + 100.0]);
        for (other, kind) in &all {
            assert_ne!(&form, other, "{particle:?} looks as {kind:?}");
        }
        all.push((form, particle));
    }
}

/// The arrow heads in a drawing with level lines: where each is, and 1 if it points to the right, else -1.
/// A head is the tip of a line, or a small closed shape, whose tip is narrower than its back.
fn heads(drawing: &Drawing) -> Vec<(Point, f32)> {
    let mut all = Vec::new();
    for arrow in pen::arrows(drawing) {
        let (before, tip) = (arrow[arrow.len() - 2], arrow[arrow.len() - 1]);
        all.push((tip, (tip[0] - before[0]).signum()));
    }
    for mark in drawing.marks() {
        let Mark::Outline { points, paint } = mark else {
            continue;
        };
        let rect = pen::bounds(points);
        if paint.fill.is_none() || rect[2] > 24.0 || points.len() > 6 {
            continue;
        }
        let spread = |x: f32| {
            let end: Vec<_> = points
                .iter()
                .filter(|p| (p[0] - x).abs() < 0.5)
                .copied()
                .collect();
            pen::bounds(&end)[3]
        };
        let right = spread(pen::right(rect)) < spread(rect[0]);
        all.push((pen::middle(rect), if right { 1.0 } else { -1.0 }));
    }
    all
}

/// `FEY-026`: from A at the left to B at the right, and back.
#[test]
fn fey026_arrows_point_from_the_first_to_the_last_point() {
    assert!(Particle::Fermion.is_directed() && !Particle::Photon.is_directed());
    let directed = Particle::ALL.into_iter().filter(|p| p.is_directed());
    for particle in directed {
        for (from, to, wanted) in [("A", "B", 1.0), ("B", "A", -1.0)] {
            let heads = heads(&drawn(&joined(line("l", particle, from, to))));
            assert!(!heads.is_empty(), "{particle:?} has no arrow");
            for (_, turn) in heads {
                assert!((turn - wanted).abs() < 0.1, "{particle:?} from {from}");
            }
        }
    }
    let photon = drawn(&joined(line("l", Particle::Photon, "A", "B")));
    assert!(heads(&photon).is_empty());
}

/// `FEY-027`: in these diagrams there is room for every name.
#[test]
fn fey027_names_cover_nothing_where_there_is_room() {
    for diagram in [annihilation(), exchange()] {
        let drawing = drawn(&diagram);
        let shown = texts(&drawing);
        assert!(shown.len() >= 4);
        pen::assert_apart(&shown);
        for (words, rect) in &shown {
            for (points, _) in pen::strokes(&drawing) {
                assert!(!pen::enters(points, *rect), "a line runs through {words}");
            }
        }
    }
}

/// `FEY-028`: the line ends where the circle begins, not at its middle.
#[test]
fn fey028_lines_end_at_the_edge_of_a_blob() {
    for look in [VertexLook::Blob, VertexLook::Crossed] {
        let blob = FeynmanVertex::new("B").look(look).at(2.0, 0.0);
        let lines = vec![line("l", Particle::Plain, "A", "B")];
        let drawing = drawn(&diagram(vec![bare("A", 0.0, 0.0), blob], lines));
        let middle = at(&drawing, "B");
        let edge = pen::closed(&pen::shape_around(&drawing, middle));
        let reach = |points: &[Point]| points.iter().map(|p| p[0]).fold(f32::MIN, f32::max);
        // The line from A is the one that begins at the left.
        let start = at(&drawing, "A");
        let (points, _) = pen::strokes(&drawing)
            .into_iter()
            .find(|(points, _)| points.iter().any(|p| pen::distance(*p, start) < 3.0))
            .expect("the line");
        let end = [reach(points), middle[1]];
        assert!(
            pen::distance(end, middle) > 2.0,
            "{look:?}: it goes to the middle"
        );
        assert!(pen::away(end, &edge) < 2.0, "{look:?}: it ends elsewhere");
    }
}

/// `FEY-029`, J1.2: an arrow beside the line, along it or against it.
#[test]
fn fey029_journey_1_a_momentum_has_an_arrow_of_its_own() {
    let photon = || line("l", Particle::Photon, "A", "B");
    for (line, wanted) in [
        (photon().momentum("kk"), 1.0),
        (photon().momentum_back("kk"), -1.0),
    ] {
        let drawing = drawn(&joined(line));
        assert!(pen::shows(&drawing, "kk"));
        let heads = heads(&drawing);
        assert_eq!(heads.len(), 1);
        let (place, turn) = heads[0];
        assert!((turn - wanted).abs() < 0.1);
        assert!(pen::away(place, &way(&drawing, "l")) > 2.0, "on the line");
    }
    assert!(pen::shows(&drawn(&annihilation()), "kk"));
}

/// `FEY-030`, J3.1: name, kind and the points that are joined.
#[test]
fn fey030_journey_3_parts_say_their_name_kind_and_ends() {
    let of = |particle| {
        let vertices = vec![
            FeynmanVertex::new("A").named("Apple"),
            FeynmanVertex::new("B").named("Berry"),
        ];
        let drawing = drawn(&diagram(
            vertices,
            vec![line("l", particle, "A", "B").named("Plum")],
        ));
        said(pen::part(&drawing, "l"))
    };
    let mut all: Vec<(String, Particle)> = Vec::new();
    for particle in Particle::ALL {
        let words = of(particle);
        for name in ["Plum", "Apple", "Berry"] {
            assert!(words.contains(name), "{words} without {name}");
        }
        for (other, kind) in &all {
            assert_ne!(&words, other, "{particle:?} sounds as {kind:?}");
        }
        all.push((words, particle));
    }
    let drawing = drawn(&annihilation());
    for name in ["e1", "e2", "m1", "m2"] {
        assert!(drawing.parts().iter().any(|p| p.name.contains(name)));
    }
    let (into, out) = (pen::part(&drawing, "in1"), pen::part(&drawing, "out1"));
    assert_ne!(
        into.detail, out.detail,
        "coming in and going out sound alike"
    );
    for diagram in [annihilation(), exchange(), square(), nested()] {
        pen::assert_german(&diagram);
    }
}

/// `FEY-030`: six points and five lines.
#[test]
fn fey030_every_part_is_reached_by_keyboard() {
    let parts: Vec<_> = [
        "in1", "in2", "out1", "out2", "a", "b", "l1", "l2", "l3", "l4", "l5",
    ]
    .map(str::to_owned)
    .to_vec();
    let mut rt = window::open(annihilation(), (900.0, 700.0));
    window::assert_all_reached(&mut rt, &parts);
    rt.state.state.select(Some(&id("l3")));
    support::settle(&mut rt);
    assert!(window::line_below(&rt).contains("gam"));
}

/// A line with a name, one across the place `across` of it, and many more far below. The place of the
/// name from the middle of its line.
fn name_beside(across: Option<Point>, lines: usize) -> (Point, Drawing) {
    let mut vertices = vec![bare("A", 0.0, 0.0), bare("B", 4.0, 0.0)];
    let mut all = vec![line("named", Particle::Scalar, "A", "B").named("gam")];
    if let Some([x, y]) = across {
        let (x, y) = (2.0 + x / STEP, y / STEP);
        vertices.extend([bare("C", x - 0.3, y), bare("D", x + 0.3, y)]);
        all.push(line("across", Particle::Scalar, "C", "D"));
    }
    let far = 20_u8;
    vertices.extend(
        (0..far).map(|n| bare(&format!("f{n}"), f32::from(n % 5), 12.0 + f32::from(n / 5))),
    );
    let pairs = (0..far).flat_map(|a| (a + 1..far).map(move |b| (a, b)));
    for (a, b) in pairs.take(lines - all.len()) {
        let (from, to) = (format!("f{a}"), format!("f{b}"));
        all.push(line(&format!("{from}-{to}"), Particle::Scalar, &from, &to));
    }
    assert_eq!(all.len(), lines);
    let drawing = drawn(&diagram(vertices, all));
    let middle = pen::middle(pen::bounds(&way(&drawing, "named")));
    let name = pen::middle(pen::text(&drawing, "gam"));
    ([name[0] - middle[0], name[1] - middle[1]], drawing)
}

/// `FEY-027`: a line across the first place of a name sends it to another one. Above 150 lines it stays at
/// the first.
#[test]
fn fey027_a_name_gives_way_up_to_150_lines() {
    let (first, _) = name_beside(None, 151);
    let (stays, _) = name_beside(Some(first), 151);
    assert!(pen::distance(first, stays) < 0.5, "{first:?}, {stays:?}");
    let (moved, drawing) = name_beside(Some(first), 150);
    assert!(pen::distance(first, moved) > 1.0, "it does not give way");
    let name = pen::text(&drawing, "gam");
    for line in ["named", "across"] {
        assert!(
            !pen::enters(&way(&drawing, line), name),
            "{line} is covered"
        );
    }
}

/// `FEY-032`: with formulas, a voice says what `math_line_words` of `math-typesetting@v1` says.
#[test]
fn fey032_journey_3_names_are_read_as_formulas() {
    const ELECTRON: &str = "$e^-$";
    const PHOTON: &str = "$\\gamma$";
    let diagram = |formulas: bool| {
        let vertices = vec![
            FeynmanVertex::incoming("i", ELECTRON),
            FeynmanVertex::new("a"),
        ];
        let line = line("l", Particle::Photon, "i", "a").named(PHOTON);
        self::diagram(vertices, vec![line]).formulas(formulas)
    };
    let kit = Kit::neutral(false);
    let mut rt = window::open(diagram(true), (900.0, 700.0));
    let entries = window::entries(&mut rt);
    for tex in [ELECTRON, PHOTON] {
        let words = math_line_words(tex, &kit);
        assert!(
            entries.iter().any(|entry| entry.contains(&words)),
            "{words:?} is not in {entries:?}"
        );
    }
    assert!(!window::heard(&mut rt).contains('$'));
    let formulas = |drawing: &Drawing| {
        let marks = drawing.marks().iter();
        marks.filter(|m| matches!(m, Mark::Formula { .. })).count()
    };
    assert_eq!(formulas(&pen::drawn_with_formulas(&diagram(true))), 2);
    let plain = pen::drawn_with_formulas(&diagram(false));
    assert_eq!(formulas(&plain), 0);
    assert!(pen::shows(&plain, ELECTRON), "the text stays as it is");
}
