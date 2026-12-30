//! Tests of `feynman-diagrams@v1`.

use super::super::sketch::{Drawing, Mark, Sketch, Spacing, Type};
use super::*;

fn sketched(diagram: &FeynmanDiagram) -> Drawing {
    let measure = |words: &str, _: Type| [words.chars().count() as f32 * 7.0, 16.0];
    let number = |value: f64, _: usize| value.to_string();
    let mut pen = Sketch::new(&measure, &number, Spacing::default());
    diagram.sketch(&mut pen);
    pen.finish()
}

fn incoming(id: &str) -> FeynmanVertex {
    FeynmanVertex::incoming(id, id)
}

fn outgoing(id: &str) -> FeynmanVertex {
    FeynmanVertex::outgoing(id, id)
}

fn vertex(id: &str) -> FeynmanVertex {
    FeynmanVertex::new(id)
}

fn line(particle: Particle, from: &str, to: &str) -> FeynmanLine {
    FeynmanLine::new(format!("{from}>{to}"), particle, from, to).named("x")
}

/// Fermions along pairs of points.
fn diagram(points: Vec<FeynmanVertex>, pairs: &[[&str; 2]]) -> FeynmanDiagram {
    let lines = pairs.iter().enumerate().map(|(n, [from, to])| {
        FeynmanLine::new(format!("line {n}"), Particle::Fermion, *from, *to).named("x")
    });
    FeynmanDiagram::new(points, lines.collect()).unwrap()
}

fn annihilation() -> FeynmanDiagram {
    let points = vec![
        incoming("a"),
        incoming("b"),
        vertex("v"),
        vertex("w"),
        outgoing("c"),
        outgoing("d"),
    ];
    let pairs = [["a", "v"], ["v", "b"], ["v", "w"], ["w", "c"], ["d", "w"]];
    diagram(points, &pairs)
}

fn exchange() -> FeynmanDiagram {
    let points = vec![
        incoming("a"),
        incoming("b"),
        vertex("v"),
        vertex("w"),
        outgoing("c"),
        outgoing("d"),
    ];
    let pairs = [["a", "v"], ["v", "c"], ["v", "w"], ["b", "w"], ["w", "d"]];
    diagram(points, &pairs)
}

/// Two quarks and two bosons in a box.
fn square() -> FeynmanDiagram {
    let points = vec![
        incoming("a"),
        incoming("b"),
        vertex("1"),
        vertex("2"),
        vertex("3"),
        vertex("4"),
        outgoing("c"),
        outgoing("d"),
    ];
    let pairs = [
        ["a", "1"],
        ["1", "2"],
        ["2", "c"],
        ["b", "3"],
        ["3", "4"],
        ["4", "d"],
        ["1", "3"],
        ["2", "4"],
    ];
    diagram(points, &pairs)
}

/// Two loops within each other between one particle in and one out.
fn nested() -> FeynmanDiagram {
    let points = vec![
        incoming("a"),
        vertex("1"),
        vertex("2"),
        vertex("3"),
        vertex("4"),
        outgoing("c"),
    ];
    let pairs = [
        ["a", "1"],
        ["1", "2"],
        ["1", "3"],
        ["2", "3"],
        ["2", "4"],
        ["3", "4"],
        ["4", "c"],
    ];
    diagram(points, &pairs)
}

fn at(diagram: &FeynmanDiagram, id: &str) -> [f32; 2] {
    diagram.place(&Id::new(id)).unwrap()
}

#[test]
fn fey010_faults_are_refused_with_a_code() {
    let two = || vec![incoming("a"), outgoing("b")];
    let made = |points, lines| FeynmanDiagram::new(points, lines);
    let one = || line(Particle::Photon, "a", "b");
    let twice = made(vec![vertex("a"), vertex("a")], vec![]);
    assert!(matches!(twice, Err(ModelError::DuplicateId { .. })));
    let shared = FeynmanLine::new("a", Particle::Photon, "a", "b");
    let shared = made(two(), vec![shared]);
    assert!(matches!(shared, Err(ModelError::DuplicateId { .. })));
    // The identity of a line is no point.
    let lost = made(two(), vec![one(), line(Particle::Photon, "a", "a>b")]);
    assert!(matches!(lost, Err(ModelError::UnknownId { .. })));
    let nowhere = made(vec![vertex("a").at(f32::NAN, 0.0)], vec![]);
    assert!(matches!(nowhere, Err(ModelError::NonFinite { index: 0 })));
    let far = |column| made(vec![vertex("a").at(column, 0.0)], vec![]);
    assert!(far(FARTHEST_VERTEX).is_ok());
    assert!(matches!(far(-1e9), Err(ModelError::InvalidDomain)));
    let bent = made(two(), vec![one().bend(f32::INFINITY)]);
    assert!(matches!(bent, Err(ModelError::NonFinite { index: 2 })));
    // A particle that comes in or goes out has one line.
    assert!(matches!(
        made(two(), vec![]),
        Err(ModelError::InvalidDomain)
    ));
    let loose = made(two(), vec![one(), line(Particle::Photon, "b", "a")]);
    assert!(matches!(loose, Err(ModelError::InvalidDomain)));
    let many = (0..=MOST_VERTICES).map(|n| vertex(&n.to_string()));
    let many = made(many.collect(), vec![]);
    assert!(matches!(many, Err(ModelError::LimitExceeded { .. })));
    let many =
        (0..=MOST_PARTICLES).map(|n| FeynmanLine::new(n.to_string(), Particle::Plain, "v", "v"));
    let many = made(vec![vertex("v")], many.collect());
    assert!(matches!(many, Err(ModelError::LimitExceeded { .. })));
    assert!(sketched(&made(vec![], vec![]).unwrap()).marks().is_empty());
}

#[test]
fn fey011_loops_are_counted() {
    assert_eq!(annihilation().loops(), 0);
    assert_eq!(square().loops(), 1);
    assert_eq!(nested().loops(), 2);
    let tadpole = diagram(vec![vertex("v")], &[["v", "v"]]);
    assert_eq!(tadpole.loops(), 1);
}

#[test]
fn fey020_time_runs_from_left_to_right() {
    for diagram in [annihilation(), exchange(), square(), nested()] {
        let x = |role: Role| {
            let own = diagram.vertices.iter().zip(&diagram.places);
            let own = own.filter(move |(v, _)| v.role == role);
            own.map(|(_, place)| place[0]).collect::<Vec<_>>()
        };
        let left = x(Role::Incoming)[0];
        let right = x(Role::Outgoing)[0];
        assert!(x(Role::Incoming).iter().all(|x| *x == left));
        assert!(x(Role::Outgoing).iter().all(|x| *x == right));
        assert!(x(Role::Inner).iter().all(|x| left < *x && *x < right));
    }
    // The order of the host, from above.
    let pair = annihilation();
    assert!(at(&pair, "a")[1] < at(&pair, "b")[1] && at(&pair, "c")[1] < at(&pair, "d")[1]);
    // One vertex after the other, and one above the other.
    assert!(at(&pair, "v")[1] == at(&pair, "w")[1] && at(&pair, "v")[0] < at(&pair, "w")[0]);
    let swap = exchange();
    assert!(at(&swap, "v")[0] == at(&swap, "w")[0] && at(&swap, "v")[1] < at(&swap, "w")[1]);
}

/// Whether two lines between points cross, without those that share a point.
fn crossings(diagram: &FeynmanDiagram) -> usize {
    let side = |a: [f32; 2], b: [f32; 2], p: [f32; 2]| {
        (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
    };
    let mut count = 0;
    for (n, one) in diagram.ends.iter().enumerate() {
        for other in &diagram.ends[n + 1..] {
            if one.iter().any(|end| other.contains(end)) {
                continue;
            }
            let [a, b] = one.map(|n| diagram.places[n]);
            let [c, d] = other.map(|n| diagram.places[n]);
            let split = side(a, b, c) * side(a, b, d) < 0.0;
            count += usize::from(split && side(c, d, a) * side(c, d, b) < 0.0);
        }
    }
    count
}

#[test]
fn fey021_plain_diagrams_have_no_crossings_and_stay_the_same() {
    for make in [annihilation, exchange, square, nested] {
        let diagram = make();
        assert_eq!(crossings(&diagram), 0);
        assert_eq!(diagram.places, make().places);
        for (n, a) in diagram.places.iter().enumerate() {
            for b in &diagram.places[n + 1..] {
                assert!((a[0] - b[0]).hypot(a[1] - b[1]) > 0.5, "{a:?} {b:?}");
            }
        }
    }
}

#[test]
fn fey022_given_places_are_kept() {
    let points = vec![vertex("v").at(0.0, 0.0), vertex("w").at(2.0, 1.0)];
    let given = diagram(points, &[["v", "w"]]);
    assert_eq!(at(&given, "w"), [2.0, 1.0]);
    // One without a place: all are arranged.
    let points = vec![vertex("v").at(7.0, 7.0), vertex("w")];
    assert_ne!(at(&diagram(points, &[["v", "w"]]), "v"), [7.0, 7.0]);
}

/// The way of each line, which is where it is hit.
fn ways(drawing: &Drawing, id: &str) -> Vec<[f32; 2]> {
    let part = drawing.parts().iter().find(|p| p.id.as_str() == id);
    match &part.unwrap().area {
        super::super::Area::Along(points) => points.clone(),
        other => panic!("{other:?}"),
    }
}

fn middle(points: &[[f32; 2]]) -> [f32; 2] {
    super::super::middle(points).0
}

#[test]
fn fey023_lines_between_the_same_points_bend_apart() {
    let points = || vec![vertex("v").at(0.0, 0.0), vertex("w").at(1.0, 0.0)];
    let of = |kinds: &[(Particle, bool)]| {
        let lines = kinds.iter().enumerate().map(|(n, (kind, back))| {
            let [from, to] = if *back { ["w", "v"] } else { ["v", "w"] };
            FeynmanLine::new(n.to_string(), *kind, from, to)
        });
        let made = FeynmanDiagram::new(points(), lines.collect()).unwrap();
        let drawing = sketched(&made);
        let ends = ways(&drawing, "0")[0][1];
        let heights = (0..kinds.len()).map(|n| ends - middle(&ways(&drawing, &n.to_string()))[1]);
        heights.map(f32::round).collect::<Vec<_>>()
    };
    // A pair makes a circle, whichever way its lines run.
    let (matter, light) = ((Particle::Fermion, false), (Particle::Photon, false));
    assert_eq!(of(&[matter, (Particle::Fermion, true)]), [48.0, -48.0]);
    // Matter goes straight on below what it gives off.
    assert_eq!(of(&[matter, light]), [0.0, 48.0]);
    assert_eq!(of(&[light, light, matter]), [48.0, -48.0, 0.0]);
    let many = of(&[light; 5]);
    assert!(many.windows(2).all(|pair| pair[0] > pair[1]), "{many:?}");
}

#[test]
fn fey024_a_line_back_to_its_point_is_a_circle() {
    let points = vec![incoming("a"), vertex("v"), outgoing("b")];
    let made = diagram(points, &[["a", "v"], ["v", "b"], ["v", "v"]]);
    let drawing = sketched(&made);
    let way = ways(&drawing, "line 2");
    let (first, last) = (way[0], way[way.len() - 1]);
    assert!((first[0] - last[0]).hypot(first[1] - last[1]) < 0.1);
    // It lies above the line, where there is room.
    assert!(middle(&way)[1] < first[1] - 40.0);
}

#[test]
fn fey025_every_line_runs_from_point_to_point() {
    for particle in Particle::ALL {
        for bend in [0.0, 60.0, -90.0, 150.0, 1_000.0] {
            let points = vec![vertex("v").at(0.0, 0.0), vertex("w").at(1.0, 0.5)];
            let line = line(particle, "v", "w").bend(bend);
            let drawing = sketched(&FeynmanDiagram::new(points, vec![line]).unwrap());
            let way = ways(&drawing, "v>w");
            let drawn = drawing.marks().iter().filter_map(|mark| match mark {
                Mark::Line { points, .. } => Some(points),
                _ => None,
            });
            let mut count = 0;
            for points in drawn {
                count += 1;
                for (own, end) in [
                    (points[0], way[0]),
                    (points[points.len() - 1], way[way.len() - 1]),
                ] {
                    let off = (own[0] - end[0]).hypot(own[1] - end[1]);
                    // The two waves of a graviton run at both sides of its line.
                    let twin = particle == Particle::Graviton;
                    let most = if twin { 3.0 } else { 2.0 };
                    assert!(off < most, "{particle:?} {bend}: {off}");
                }
            }
            assert!(count > 0, "{particle:?}");
        }
    }
}

/// The tip of an arrow is its first corner, and its back is behind it.
#[test]
fn fey026_the_arrow_points_along_the_line() {
    let points = vec![vertex("v").at(0.0, 0.0), vertex("w").at(1.0, 0.0)];
    for (from, to, right) in [("v", "w", true), ("w", "v", false)] {
        let line = line(Particle::Fermion, from, to);
        let made = FeynmanDiagram::new(points.clone(), vec![line]).unwrap();
        let drawing = sketched(&made);
        let heads: Vec<_> = drawing
            .marks()
            .iter()
            .filter_map(|mark| match mark {
                Mark::Outline { points, .. } => Some(points[0][0] > points[1][0]),
                _ => None,
            })
            .collect();
        assert_eq!(heads, [right]);
    }
}

#[test]
fn fey027_names_keep_clear_of_each_other_and_of_lines() {
    for diagram in [annihilation(), exchange(), square(), nested()] {
        let drawing = sketched(&diagram);
        let texts: Vec<[f32; 4]> = drawing
            .marks()
            .iter()
            .filter_map(|mark| match mark {
                Mark::Text { rect, .. } => Some(*rect),
                _ => None,
            })
            .collect();
        let named = diagram.vertices.iter().filter(|v| !v.name.is_empty());
        assert_eq!(texts.len(), named.count() + diagram.lines.len());
        for (n, [x, y, w, h]) in texts.iter().enumerate() {
            for [x2, y2, w2, h2] in &texts[n + 1..] {
                let apart = x + w <= *x2 || x2 + w2 <= *x || y + h <= *y2 || y2 + h2 <= *y;
                assert!(apart);
            }
            for l in 0..diagram.lines.len() {
                let way = ways(&drawing, &format!("line {l}"));
                for step in 0..=50 {
                    let share = step as f32 / 50.0;
                    let ([px, py], _) = super::super::lines::part_way(&way, share);
                    let inside = px > *x && px < x + w && py > *y && py < y + h;
                    assert!(!inside, "a name lies on line {l}");
                }
            }
        }
    }
}

#[test]
fn fey028_a_large_vertex_is_not_crossed_by_its_lines() {
    for look in [VertexLook::Blob, VertexLook::Crossed] {
        let points = vec![incoming("a"), vertex("v").look(look), outgoing("b")];
        let drawing = sketched(&diagram(points, &[["a", "v"], ["v", "b"]]));
        let end = ways(&drawing, "line 0").last().copied().unwrap();
        let start = ways(&drawing, "line 1")[0];
        assert!(start[0] - end[0] > 10.0, "{look:?}");
    }
}

/// As many and as long lines as a diagram can have.
#[test]
fn fey040_the_longest_lines_stay_small() {
    let far = FARTHEST_VERTEX;
    let points = vec![vertex("v").at(-far, -far), vertex("w").at(far, far)];
    let lines = (0..MOST_PARTICLES).map(|n| {
        let particle = Particle::ALL[n % Particle::ALL.len()];
        FeynmanLine::new(n.to_string(), particle, "v", "w").bend(150.0)
    });
    let made = FeynmanDiagram::new(points, lines.collect()).unwrap();
    let drawing = sketched(&made);
    let counts = drawing.marks().iter().map(|mark| match mark {
        Mark::Line { points, .. } => points.len(),
        _ => 0,
    });
    assert!(!drawing.is_cut() && counts.sum::<usize>() < 3_000_000);
}

/// Beside its line, on one side, in the direction of the momentum.
#[test]
fn fey029_a_momentum_has_an_arrow_of_its_own() {
    use super::super::sketch::Tip;
    let points = vec![vertex("v").at(0.0, 0.0), vertex("w").at(1.0, 0.0)];
    for (back, right) in [(false, true), (true, false)] {
        let line = line(Particle::Gluon, "v", "w");
        let line = if back {
            line.momentum_back("p")
        } else {
            line.momentum("p")
        };
        let drawing = sketched(&FeynmanDiagram::new(points.clone(), vec![line]).unwrap());
        let axis = ways(&drawing, "v>w")[0][1];
        let arrows: Vec<_> = drawing
            .marks()
            .iter()
            .filter_map(|mark| match mark {
                Mark::Line { points, stroke } if stroke.tips[1] == Tip::Arrow => Some(points),
                _ => None,
            })
            .collect();
        let [arrow] = arrows.as_slice() else {
            panic!("{arrows:?}");
        };
        assert_eq!(arrow[0][0] < arrow[arrow.len() - 1][0], right);
        assert!(arrow.iter().all(|p| (p[1] - axis).abs() > 5.0));
    }
}

/// The largest diagram, in which all lines cross each other, still gets places and is drawn whole.
#[test]
fn fey040_the_largest_diagram_is_drawn_whole() {
    let points = (0..MOST_VERTICES).map(|n| vertex(&n.to_string()));
    let lines = (0..MOST_PARTICLES).map(|n| {
        let (from, to) = (n % MOST_VERTICES, (n * 7 + 1) % MOST_VERTICES);
        let id = format!("line {n}");
        FeynmanLine::new(id, Particle::Gluon, from.to_string(), to.to_string()).named("g")
    });
    let made = FeynmanDiagram::new(points.collect(), lines.collect()).unwrap();
    let drawing = sketched(&made);
    assert!(!drawing.is_cut());
    assert_eq!(drawing.parts().len(), MOST_VERTICES + MOST_PARTICLES);
}
