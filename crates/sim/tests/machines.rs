//! Shapes, joints, figures, vehicles and copies of worlds along the journeys of `physics@v2`.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "physics-2d", feature = "physics-3d"))]

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, FRAC_PI_6};
use std::time::Duration;

use rune_kit_extended_sim::physics::{MAX_WHEELS, d2, d3};
use rune_kit_extended_sim::{Digest, Random};

use d3::{Body, Driving, Form, Joint, Motor, Search, Shape, Walker, Wheel};

const STEP: Duration = Duration::from_micros(16_667);
const SECOND: usize = 60;
const BALL: Shape = Shape::Ball { radius: 0.5 };

fn cuboid(x: f32, y: f32, z: f32) -> Shape {
    Shape::Box {
        half: [x / 2.0, y / 2.0, z / 2.0],
    }
}

/// A floor of 200 m whose top is at the height 0.
fn room() -> d3::World<&'static str> {
    let mut world = d3::World::new([0.0, -9.81, 0.0], STEP).unwrap();
    let floor = Body::fixed(cuboid(200.0, 1.0, 200.0)).at([0.0, -0.5, 0.0]);
    world.insert("floor", floor).unwrap();
    world
}

fn run<K: Clone + Ord>(world: &mut d3::World<K>, steps: usize) {
    for _ in 0..steps {
        world.step();
    }
}

fn digest<K: Clone + Ord>(world: &d3::World<K>) -> u64 {
    let mut digest = Digest::default();
    world.digest(&mut digest);
    digest.value()
}

#[test]
fn phy005_bodies_touch_by_layers() {
    let mut world = room();
    let ball = Body::dynamic(BALL).at([0.0, 1.0, 0.0]);
    world.insert("ghost", ball.layers(2, 4)).unwrap();
    let solid = ball.at([5.0, 1.0, 0.0]).layers(2, 1);
    world.insert("solid", solid).unwrap();
    run(&mut world, SECOND);
    assert!(world.placement(&"ghost").unwrap().at[1] < -3.0);
    assert!(world.placement(&"solid").unwrap().at[1] > 0.4);
}

#[test]
fn phy006_gravity_drag_and_spin_belong_to_a_body() {
    let mut world = room();
    let ball = |x: f32| Body::dynamic(BALL).at([x, 50.0, 0.0]);
    world
        .insert("floats", ball(0.0).gravity(0.0).spin([0.0, 2.0, 0.0]))
        .unwrap();
    world.insert("rises", ball(5.0).gravity(-1.0)).unwrap();
    world.insert("slow", ball(10.0).drag(5.0, 0.0)).unwrap();
    world.insert("falls", ball(15.0)).unwrap();
    run(&mut world, SECOND);
    let height = |id| world.placement(&id).unwrap().at[1];
    assert_eq!(height("floats"), 50.0);
    assert!(height("rises") > 54.0 && height("falls") < 46.0);
    assert!(height("slow") > 47.0 && height("slow") < 50.0);
    assert!((world.spin(&"floats").unwrap()[1] - 2.0).abs() < 1e-3);
    world.set_spin(&"floats", [1.0, 0.0, 0.0]).unwrap();
    world
        .push_at(&"floats", [0.0, 0.0, 1.0], [0.5, 50.0, 0.0])
        .unwrap();
    assert!(
        world.spin(&"floats").unwrap()[1] < 0.0,
        "pushed at its right side"
    );
    assert!((world.mass(&"floats").unwrap() - FRAC_PI_6).abs() < 1e-3);
    assert_eq!(world.mass(&"floor"), Some(0.0));
}

fn tetrahedron() -> [[f32; 3]; 4] {
    [
        [0.0, 1.0, 0.0],
        [-1.0, -0.5, -1.0],
        [1.0, -0.5, -1.0],
        [0.0, -0.5, 1.0],
    ]
}

#[test]
fn phy007_forms_carry_and_fall() {
    let mut world = room();
    let none = d3::UPRIGHT;
    let leg = || Form::simple(cuboid(0.2, 1.0, 0.2)).unwrap();
    let top = Form::simple(cuboid(2.0, 0.2, 2.0)).unwrap();
    let table = [
        (top, [0.0, 0.6, 0.0], none),
        (leg(), [-0.8, 0.0, 0.0], none),
        (leg(), [0.8, 0.0, 0.0], none),
    ];
    let slope = [
        [-2.0, 2.0, -2.0],
        [-2.0, 2.0, 2.0],
        [2.0, 2.0, 2.0],
        [2.0, 2.0, -2.0],
    ];
    let hills: Vec<f32> = (0..25)
        .map(|n| if n % 5 == 2 { 0.0 } else { 1.0 })
        .collect();
    let forms = [
        ("hull", Form::hull(&tetrahedron()), true),
        ("cylinder", Form::cylinder(0.5, 0.4), true),
        ("cone", Form::cone(0.5, 0.4), true),
        ("table", Form::group(&table), true),
        ("mesh", Form::mesh(&slope, &[[0, 1, 2], [0, 2, 3]]), false),
        ("heights", Form::heights(5, &hills, [4.0, 2.0, 4.0]), false),
        ("plane", Form::plane([0.0, 3.0, 0.0]), false),
    ];
    for (at, (name, form, solid)) in forms.into_iter().enumerate() {
        let form = form.unwrap();
        assert_eq!(form.is_solid(), solid, "{name}");
        let x = 10.0 * at as f32 - 30.0;
        let shape = world.shape(form).unwrap();
        if solid {
            let body = Body::dynamic(shape).at([x, 2.0, 20.0]);
            world.insert(name, body).unwrap();
        } else {
            let refused = world.insert(name, Body::dynamic(shape)).unwrap_err();
            assert_eq!(refused.code(), "invalid_shape");
            world
                .insert(name, Body::fixed(shape).at([x, 1.0, 20.0]))
                .unwrap();
        }
        world.forget_shape(shape).unwrap();
        let gone = world.insert("late", Body::fixed(shape)).unwrap_err();
        assert_eq!(gone.code(), "unknown_id");
        assert_eq!(world.forget_shape(shape).unwrap_err().code(), "unknown_id");
    }
    let drop = |name, x| {
        (
            name,
            Body::dynamic(Shape::Ball { radius: 0.2 }).at([x, 5.0, 20.0]),
        )
    };
    for (name, ball) in [
        drop("on mesh", 10.0),
        drop("on heights", 20.0),
        drop("on plane", 30.0),
    ] {
        world.insert(name, ball).unwrap();
    }
    run(&mut world, 5 * SECOND);
    let height = |id| world.placement(&id).unwrap().at[1];
    assert!(
        (height("on mesh") - 3.2).abs() < 0.03,
        "{}",
        height("on mesh")
    );
    assert!(
        (height("on heights") - 1.447).abs() < 0.03,
        "it lies in the valley: {}",
        height("on heights")
    );
    assert!(
        (height("on plane") - 1.2).abs() < 0.03,
        "{}",
        height("on plane")
    );
    // The plane has no end, so they all lie on it.
    for name in ["hull", "cylinder", "cone", "table"] {
        assert!(
            (1.2..2.0).contains(&height(name)),
            "{name}: {}",
            height(name)
        );
    }
}

#[test]
fn phy007_two_dimensions_have_forms_too() {
    let mut world = d2::World::new([0.0, -9.81], STEP).unwrap();
    let line = d2::Form::mesh(&[[-5.0, 1.0], [0.0, 0.0], [5.0, 1.0]], &[[0, 1], [1, 2]]);
    let hills = d2::Form::heights(1, &[1.0, 0.0, 1.0], [10.0, 1.0]);
    let wedge = d2::Form::hull(&[[0.0, 0.5], [-0.5, -0.5], [0.5, -0.5], [0.0, 0.0]]);
    for (x, form) in [(0.0, line), (20.0, hills)] {
        let shape = world.shape(form.unwrap()).unwrap();
        world
            .insert(x as i32, d2::Body::fixed(shape).at([x, 0.0]))
            .unwrap();
        let ball = d2::Body::dynamic(d2::Shape::Ball { radius: 0.2 }).drag(0.0, 2.0);
        world.insert(x as i32 + 1, ball.at([x - 2.0, 3.0])).unwrap();
    }
    let wedge = world.shape(wedge.unwrap()).unwrap();
    world
        .insert(50, d2::Body::dynamic(wedge).at([50.0, 0.0]))
        .unwrap();
    for _ in 0..30 * SECOND {
        world.step();
    }
    for (x, id) in [(0.0, 1), (20.0, 21)] {
        let [at, height] = world.placement(&id).unwrap().at;
        assert!((at - x).abs() < 0.2 && height < 0.3, "{id}: {at} {height}");
    }
    assert!(world.placement(&50).unwrap().at[1] < -100.0);
    assert!(d2::Form::heights(2, &[0.0; 4], [1.0; 2]).is_err());
    assert!(
        d2::Form::hull(&[[0.0; 2], [1.0; 2], [2.0; 2]]).is_err(),
        "a line"
    );
}

#[test]
fn phy012_searches_choose_by_layer_and_sweep() {
    let mut world = room();
    let ball = |x: f32| Body::dynamic(BALL).at([x, 1.0, 0.0]).gravity(0.0);
    world.insert("me", ball(0.0)).unwrap();
    world.insert("zone", ball(2.0).zone()).unwrap();
    world.insert("friend", ball(4.0).layers(2, 0)).unwrap();
    world.insert("wall", ball(8.0)).unwrap();
    world.step();
    let ray = |search| {
        let hit = world.cast_ray_for([0.0, 1.0, 0.0], [1.0, 0.0, 0.0], 99.0, &search);
        hit.map(|hit| hit.body)
    };
    assert_eq!(ray(Search::new()), Some("me"));
    assert_eq!(ray(Search::new().except("me")), Some("friend"));
    assert_eq!(ray(Search::new().except("me").zones()), Some("zone"));
    assert_eq!(ray(Search::new().except("me").layers(1)), Some("wall"));
    assert_eq!(ray(Search::new().layers(4)), None);
    let search = Search::new().except("me").layers(1);
    let cast = |reach| world.cast_shape(BALL, [0.0, 1.0, 0.0], [2.0, 0.0, 0.0], reach, &search);
    let hit = cast(99.0).unwrap().unwrap();
    assert_eq!(hit.body, "wall");
    assert!((hit.distance - 7.0).abs() < 0.01, "{hit:?}");
    assert!(
        (hit.at[0] - 7.5).abs() < 0.01 && hit.normal[0] < -0.99,
        "{hit:?}"
    );
    assert_eq!(cast(5.0), Ok(None));
    let near = world.touching_for(BALL, [3.0, 1.0, 0.0], &Search::new());
    assert_eq!(near.unwrap(), ["friend"]);
}

#[test]
fn phy021_impossible_forms_are_refused() {
    let code = |form: Result<Form, rune_kit_extended_sim::SimError>| form.unwrap_err().code();
    let flat = [[0.0; 3], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 1.0]];
    assert_eq!(code(Form::hull(&flat)), "invalid_shape");
    assert_eq!(code(Form::hull(&[])), "invalid_shape");
    assert_eq!(code(Form::hull(&[[1.0; 3]; 9])), "invalid_shape");
    assert_eq!(code(Form::hull(&[[f32::NAN; 3]; 9])), "invalid_number");
    assert_eq!(code(Form::hull(&vec![[0.0; 3]; 10_001])), "limit_exceeded");
    assert_eq!(code(Form::mesh(&flat, &[])), "invalid_shape");
    assert_eq!(code(Form::mesh(&flat, &[[0, 1, 4]])), "invalid_shape");
    assert_eq!(code(Form::mesh(&flat, &[[1, 1, 1]])), "invalid_shape");
    assert_eq!(code(Form::heights(3, &[0.0; 8], [1.0; 3])), "invalid_shape");
    assert_eq!(code(Form::heights(0, &[], [1.0; 3])), "invalid_shape");
    assert_eq!(
        code(Form::heights(2, &[f32::INFINITY; 4], [1.0; 3])),
        "invalid_number"
    );
    assert_eq!(code(Form::plane([0.0; 3])), "invalid_number");
    assert_eq!(code(Form::group(&[])), "invalid_shape");
    let plane = (Form::plane([0.0, 1.0, 0.0]).unwrap(), [0.0; 3], d3::UPRIGHT);
    assert_eq!(code(Form::group(&[plane])), "invalid_shape");
    // Whatever points come, a form is made or refused, and a world goes on.
    let mut random = Random::new(5);
    for round in 0..400 {
        let coarse = [0.0, 1.0, 1e-3, 1e5][round % 4];
        let count = random.below(40) as usize;
        let point = |random: &mut Random| {
            [(); 3].map(|()| {
                let n = random.range(-2.0, 2.0);
                let n = if round % 3 == 0 { n.round() } else { n };
                (if coarse == 0.0 { n } else { n * coarse }) as f32
            })
        };
        let points: Vec<_> = (0..count).map(|_| point(&mut random)).collect();
        let corner = |random: &mut Random| random.below(count as u64) as u32;
        let faces: Vec<_> = (0..count)
            .map(|_| [(); 3].map(|()| corner(&mut random)))
            .collect();
        let (hull, mesh) = (Form::hull(&points), Form::mesh(&points, &faces));
        let mut world = room();
        if let Ok(mesh) = mesh {
            let shape = world.shape(mesh).unwrap();
            world.insert("mesh", Body::fixed(shape)).unwrap();
        }
        if let Ok(hull) = hull {
            let shape = world.shape(hull).unwrap();
            world
                .insert("hull", Body::dynamic(shape).at([0.0, 2.0, 0.0]))
                .unwrap();
        }
        run(&mut world, 3);
    }
}

#[test]
fn phy040_joints_hold_and_leave_their_way_free() {
    let mut world = room();
    let small = Shape::Ball { radius: 0.1 };
    let hangs = |x: f32| Body::dynamic(small).at([x, 9.0, 0.0]).density(200.0);
    world
        .insert(
            "beam",
            Body::fixed(cuboid(20.0, 0.2, 0.2)).at([0.0, 10.0, 0.0]),
        )
        .unwrap();
    for (name, x) in [
        ("glued", -8.0),
        ("hinged", -4.0),
        ("drawer", 0.0),
        ("roped", 4.0),
        ("sprung", 8.0),
    ] {
        world.insert(name, hangs(x)).unwrap();
    }
    let mut join = |name, joint: Joint| world.join(&"beam", &name, joint).unwrap();
    let up = [0.0, 1.0, 0.0];
    let glued = join("glued", Joint::fixed());
    let hinged = join(
        "hinged",
        Joint::hinge([0.0, 0.0, 1.0]).at([-4.0, 0.0, 0.0], up),
    );
    let drawer = join(
        "drawer",
        Joint::slider(up).at([0.0; 3], [0.0; 3]).limits(-3.0, 0.0),
    );
    let roped = join("roped", Joint::rope(4.0).at([4.0, 0.0, 0.0], [0.0; 3]));
    let sprung = join(
        "sprung",
        Joint::spring(1.0, 50.0, 5.0).at([8.0, 0.0, 0.0], [0.0; 3]),
    );
    let mass = world.mass(&"glued").unwrap();
    world.push(&"hinged", [mass, 0.0, 0.0]).unwrap();
    let mut widest = 0.0_f32;
    for _ in 0..20 * SECOND {
        world.step();
        widest = widest.max(world.joint_position(hinged).unwrap());
    }
    // A push of 1 m/s lifts a pendulum of 1 m by 5.1 cm, which is an angle of 0.32.
    assert!((widest - 0.32).abs() < 0.02, "{widest}");
    let place = |id| world.placement(&id).unwrap().at;
    assert!(
        (place("glued")[1] - 9.0).abs() < 0.01,
        "{:?}",
        place("glued")
    );
    assert!(
        (place("drawer")[1] - 7.0).abs() < 0.02,
        "{:?}",
        place("drawer")
    );
    assert!((world.joint_position(drawer).unwrap() + 3.0).abs() < 0.02);
    assert!(
        (place("roped")[1] - 6.0).abs() < 0.02,
        "{:?}",
        place("roped")
    );
    // The weight stretches the spring.
    let stretched = 1.0 + mass * 9.81 / 50.0;
    assert!((world.joint_position(sprung).unwrap() - stretched).abs() < 0.02);
    assert_eq!(world.joint_position(glued), None);
    for joint in [glued, drawer, roped, sprung] {
        let force = world.joint_force(joint).unwrap();
        assert!(
            (force / (mass * 9.81) - 1.0).abs() < 0.05,
            "{joint:?}: {force}, {}",
            mass * 9.81
        );
    }
}

#[test]
fn phy041_motors_drive_hinges_and_sliders() {
    let mut world = room();
    let plate = Body::dynamic(cuboid(1.0, 0.1, 0.1)).gravity(0.0);
    world
        .insert("post", Body::fixed(BALL).at([0.0, 5.0, 0.0]))
        .unwrap();
    world.insert("fan", plate.at([0.0, 6.0, 0.0])).unwrap();
    world.insert("door", plate.at([0.0, 7.0, 0.0])).unwrap();
    world.insert("lift", plate.at([0.0, 8.0, 0.0])).unwrap();
    let up = [0.0, 1.0, 0.0];
    let at = |joint: Joint, height| joint.at([0.0, height, 0.0], [0.0; 3]);
    let fan = at(Joint::hinge(up), 1.0).motor(Motor::Speed {
        speed: 3.0,
        strength: 10.0,
    });
    let fan = world.join(&"post", &"fan", fan).unwrap();
    let to = |target| Motor::Position {
        target,
        stiffness: 100.0,
        damping: 20.0,
    };
    let door = at(Joint::hinge(up), 2.0)
        .limits(0.0, 1.0)
        .motor(to(FRAC_PI_2));
    let door = world.join(&"post", &"door", door).unwrap();
    let lift = at(Joint::slider(up), 3.0).motor(to(2.0));
    let lift = world.join(&"post", &"lift", lift).unwrap();
    run(&mut world, 3 * SECOND);
    assert!(
        (world.spin(&"fan").unwrap()[1] - 3.0).abs() < 0.05,
        "{:?}",
        world.spin(&"fan")
    );
    assert!(
        (world.joint_position(door).unwrap() - 1.0).abs() < 0.05,
        "stopped by its limit"
    );
    assert!((world.joint_position(lift).unwrap() - 2.0).abs() < 0.02);
    world.set_motor(door, to(0.5)).unwrap();
    world.set_motor(fan, Motor::Off).unwrap();
    world
        .set_motor(
            lift,
            Motor::Speed {
                speed: -1.0,
                strength: 50.0,
            },
        )
        .unwrap();
    run(&mut world, SECOND);
    assert!((world.joint_position(door).unwrap() - 0.5).abs() < 0.02);
    assert!((world.joint_position(lift).unwrap() - 1.0).abs() < 0.1);
    assert!(world.spin(&"fan").unwrap()[1] > 2.0, "it goes on by itself");
    let bad = Motor::Speed {
        speed: f32::NAN,
        strength: 1.0,
    };
    assert_eq!(
        world.set_motor(fan, bad).unwrap_err().code(),
        "invalid_number"
    );
}

#[test]
fn phy042_a_joint_breaks_under_load() {
    let mut world = room();
    world
        .insert("hook", Body::fixed(BALL).at([0.0, 9.0, 0.0]))
        .unwrap();
    world
        .insert("load", Body::dynamic(BALL).at([0.0, 6.0, 0.0]))
        .unwrap();
    world
        .insert(
            "more",
            Body::dynamic(BALL).at([0.0, 7.5, 0.0]).density(30.0),
        )
        .unwrap();
    let rope = world
        .join(&"hook", &"load", Joint::rope(3.0).breaks_at(30.0))
        .unwrap();
    run(&mut world, 10);
    assert!(world.holds(rope) && world.broken().is_empty());
    let mut broke = false;
    for _ in 0..2 * SECOND {
        world.step();
        broke |= world.broken() == [rope];
    }
    assert!(broke && !world.holds(rope) && world.broken().is_empty());
    assert!(world.placement(&"load").unwrap().at[1] < 1.5);
}

#[test]
fn phy043_joints_go_with_bodies_and_wrong_ones_are_refused() {
    let mut world = room();
    for (name, x) in [("a", 0.0), ("b", 1.0), ("c", 2.0)] {
        world
            .insert(name, Body::dynamic(BALL).at([x, 3.0, 0.0]))
            .unwrap();
    }
    let first = world
        .join(&"a", &"b", Joint::ball().at([1.0, 0.0, 0.0], [0.0; 3]))
        .unwrap();
    let second = world.join(&"b", &"c", Joint::fixed()).unwrap();
    world.step();
    world.remove(&"a").unwrap();
    assert!(!world.holds(first) && world.holds(second));
    assert_eq!(world.unjoin(first).unwrap_err().code(), "unknown_id");
    world.unjoin(second).unwrap();
    let mut code = |a, b, joint| world.join(&a, &b, joint).unwrap_err().code();
    let speed = Motor::Speed {
        speed: 1.0,
        strength: 1.0,
    };
    assert_eq!(code("a", "b", Joint::fixed()), "unknown_id");
    assert_eq!(code("b", "b", Joint::fixed()), "duplicate_id");
    assert_eq!(code("b", "c", Joint::hinge([0.0; 3])), "invalid_number");
    assert_eq!(code("b", "c", Joint::rope(-1.0)), "invalid_number");
    assert_eq!(code("b", "c", Joint::rope(f32::NAN)), "invalid_number");
    assert_eq!(
        code("b", "c", Joint::spring(1.0, f32::INFINITY, 0.0)),
        "invalid_number"
    );
    assert_eq!(
        code("b", "c", Joint::slider([1.0, 0.0, 0.0]).limits(1.0, 0.0)),
        "invalid_number"
    );
    let wide = Joint::hinge([0.0, 1.0, 0.0]).limits(-5.0, 5.0);
    assert_eq!(code("b", "c", wide), "invalid_number");
    assert_eq!(code("b", "c", Joint::fixed().motor(speed)), "wrong_kind");
    assert_eq!(code("b", "c", Joint::ball().limits(0.0, 1.0)), "wrong_kind");
    assert_eq!(
        code("b", "c", Joint::fixed().breaks_at(-1.0)),
        "invalid_number"
    );
    run(&mut world, 10);
}

/// A figure of 1.8 m that walks along +x with 3 m/s for some seconds. Returns where its feet are, and how
/// often it stood on the ground.
fn walk(
    world: &mut d3::World<&'static str>,
    from: [f32; 3],
    seconds: usize,
    walker: &Walker,
) -> ([f32; 3], usize) {
    let figure = Shape::Capsule {
        half_height: 0.6,
        radius: 0.3,
    };
    let start = [from[0], from[1] + 0.91, from[2]];
    world
        .insert("figure", Body::moved(figure).at(start))
        .unwrap();
    world.step();
    let (mut fall, mut stood) = (0.0, 0);
    let seconds_of_step = STEP.as_secs_f32();
    for _ in 0..seconds * SECOND {
        fall -= 9.81 * seconds_of_step;
        let by = [3.0 * seconds_of_step, fall * seconds_of_step, 0.0];
        let walked = world.walk(&"figure", walker, by).unwrap();
        if walked.grounded {
            fall = 0.0;
            stood += 1;
        }
        world.step();
    }
    let [x, y, z] = world.placement(&"figure").unwrap().at;
    world.remove(&"figure").unwrap();
    ([x, y - 0.9, z], stood)
}

#[test]
fn phy050_a_figure_walks_and_stops_at_walls() {
    let mut world = room();
    let (free, stood) = walk(&mut world, [0.0; 3], 2, &Walker::default());
    assert!(
        (free[0] - 6.0).abs() < 0.1 && free[1].abs() < 0.03,
        "{free:?}"
    );
    assert!(stood > 115, "{stood}");
    let wall = Body::fixed(cuboid(1.0, 4.0, 4.0)).at([4.5, 2.0, 0.0]);
    world.insert("wall", wall).unwrap();
    let (stopped, _) = walk(&mut world, [0.0; 3], 3, &Walker::default());
    assert!((stopped[0] - 3.7).abs() < 0.05, "{stopped:?}");
    world
        .turn_to(&"wall", [0.0, 0.382_683_4, 0.0, 0.923_879_5])
        .unwrap();
    let (along, _) = walk(&mut world, [0.0; 3], 3, &Walker::default());
    assert!(
        along[2].abs() > 1.0,
        "it slides along a turned wall: {along:?}"
    );
}

#[test]
fn phy051_a_figure_climbs_steps_and_slopes_as_allowed() {
    let mut world = room();
    for n in 0..5_u8 {
        let height = 0.2 * f32::from(n + 1);
        let step = Body::fixed(cuboid(0.5, height, 4.0));
        let at = [3.0 + 0.5 * f32::from(n), height / 2.0, 0.0];
        world
            .insert(["1", "2", "3", "4", "5"][usize::from(n)], step.at(at))
            .unwrap();
    }
    world
        .insert(
            "top",
            Body::fixed(cuboid(9.0, 1.0, 4.0)).at([9.75, 0.5, 0.0]),
        )
        .unwrap();
    let (up, _) = walk(&mut world, [0.0; 3], 3, &Walker::default());
    assert!((up[1] - 1.0).abs() < 0.03 && up[0] > 6.0, "{up:?}");
    let lame = Walker {
        step: 0.0,
        ..Walker::default()
    };
    let (below, _) = walk(&mut world, [0.0; 3], 3, &lame);
    assert!(below[1] < 0.2 && below[0] < 3.0, "{below:?}");
    // A ramp of 30 degrees.
    let ramp = [0.0, 0.0, 0.258_819_04, 0.965_925_8];
    let plank = Body::fixed(cuboid(12.0, 0.2, 4.0)).turned(ramp);
    world.insert("ramp", plank.at([5.0, 2.0, 20.0])).unwrap();
    let (up, _) = walk(&mut world, [-2.0, 0.0, 20.0], 3, &Walker::default());
    assert!(up[1] > 1.5, "{up:?}");
    let careful = Walker {
        slope: 0.4,
        step: 0.0,
        ..Walker::default()
    };
    let (down, _) = walk(&mut world, [-2.0, 0.0, 20.0], 3, &careful);
    assert!(down[1] < 0.5, "{down:?}");
    // Downhill the figure stays on the ground.
    let [x, y, z, w] = ramp;
    let falls = plank.turned([x, y, -z, w]).at([5.0, 2.0, 40.0]);
    world.insert("falls", falls).unwrap();
    let (down, stood) = walk(&mut world, [1.0, 4.5, 40.0], 2, &Walker::default());
    assert!(down[1] < 2.0, "{down:?}");
    assert!(stood > 105, "{down:?} {stood}");
}

#[test]
fn phy052_a_figure_pushes_light_things_and_only_moved_bodies_walk() {
    let mut world = room();
    let crate_ = Body::dynamic(cuboid(0.8, 0.8, 0.8))
        .at([2.0, 0.4, 0.0])
        .density(20.0);
    world.insert("crate", crate_).unwrap();
    walk(&mut world, [0.0; 3], 2, &Walker::default());
    assert!(world.placement(&"crate").unwrap().at[0] > 2.5);
    let refused = world
        .walk(&"crate", &Walker::default(), [0.0; 3])
        .unwrap_err();
    assert_eq!(refused.code(), "wrong_kind");
    let wrong = Walker {
        slope: f32::NAN,
        ..Walker::default()
    };
    world.insert("lift", Body::moved(BALL)).unwrap();
    assert_eq!(
        world.walk(&"lift", &wrong, [0.0; 3]).unwrap_err().code(),
        "invalid_number"
    );
}

/// A car of 1,200 kg, steered in front and driven behind, whose front is at +z.
fn car(world: &mut d3::World<&'static str>) {
    let body = Body::dynamic(cuboid(1.8, 0.6, 4.0))
        .at([0.0, 1.0, 0.0])
        .density(278.0);
    world.insert("car", body).unwrap();
    let wheel = |x, z| Wheel::new([x, -0.2, z], 0.35);
    let wheels = [
        wheel(0.8, 1.3).steers(),
        wheel(-0.8, 1.3).steers(),
        wheel(0.8, -1.3).driven(),
        wheel(-0.8, -1.3).driven(),
    ];
    world.add_wheels(&"car", &wheels).unwrap();
}

#[test]
fn phy060_a_vehicle_stands_on_its_wheels() {
    let mut world = room();
    car(&mut world);
    run(&mut world, 3 * SECOND);
    let [x, y, z] = world.placement(&"car").unwrap().at;
    // Four springs carry it: 0.2 + 0.3 + 0.35 above the ground, less 2.45 / 40.
    assert!((y - 0.789).abs() < 0.02, "{y}");
    assert!(x.abs() < 0.02 && z.abs() < 0.02, "it stays: {x} {z}");
    for wheel in world.wheels(&"car").unwrap() {
        assert!(
            wheel.grounded && (wheel.at[1] - 0.35).abs() < 0.02,
            "{wheel:?}"
        );
    }
    let many = vec![Wheel::new([0.0; 3], 0.3); MAX_WHEELS + 1];
    assert_eq!(
        world.add_wheels(&"car", &many).unwrap_err().code(),
        "limit_exceeded"
    );
    let flat = [Wheel::new([0.0; 3], 0.0)];
    assert_eq!(
        world.add_wheels(&"car", &flat).unwrap_err().code(),
        "invalid_number"
    );
    let floor = world.add_wheels(&"floor", &[Wheel::new([0.0; 3], 0.3)]);
    assert_eq!(floor.unwrap_err().code(), "wrong_kind");
    world.remove(&"car").unwrap();
    assert!(world.wheels(&"car").is_none());
    assert_eq!(
        world.drive(&"car", Driving::default()).unwrap_err().code(),
        "unknown_id"
    );
}

#[test]
fn phy061_a_vehicle_drives_steers_and_brakes() {
    let mut world = room();
    car(&mut world);
    run(&mut world, SECOND);
    let drive = |engine, brake, steering| Driving {
        engine,
        brake,
        steering,
    };
    world.drive(&"car", drive(4_800.0, 0.0, 0.0)).unwrap();
    run(&mut world, 2 * SECOND);
    // 4,800 N move 1,200 kg by 4 m/s².
    let speed = world.vehicle_speed(&"car").unwrap();
    assert!((speed - 8.0).abs() < 0.5, "{speed}");
    let at = world.placement(&"car").unwrap().at;
    assert!(at[0].abs() < 0.1 && at[2] > 7.0, "{at:?}");
    let rolled = world.wheels(&"car").unwrap()[0].turn;
    assert!(rolled[0].abs() > 0.01, "the wheels turn: {rolled:?}");
    world.drive(&"car", drive(0.0, 0.0, 0.3)).unwrap();
    run(&mut world, SECOND);
    let turned = world.placement(&"car").unwrap();
    assert!(
        turned.at[0] > 0.5 && world.spin(&"car").unwrap()[1] > 0.1,
        "to the left: {turned:?}"
    );
    world.drive(&"car", drive(0.0, 9_000.0, 0.0)).unwrap();
    run(&mut world, 3 * SECOND);
    assert!(world.vehicle_speed(&"car").unwrap().abs() < 0.1);
    world.drive(&"car", drive(-3_000.0, 0.0, 0.0)).unwrap();
    run(&mut world, SECOND);
    assert!(world.vehicle_speed(&"car").unwrap() < -1.5);
    let wrong = world.drive(&"car", drive(f32::NAN, 0.0, 0.0)).unwrap_err();
    assert_eq!(wrong.code(), "invalid_number");
}

/// Everything at once: piles, fast balls, chains, a fan, a car and a figure.
fn fair() -> d3::World<u32> {
    let mut world = d3::World::new([0.0, -9.81, 0.0], STEP).unwrap();
    let floor = Body::fixed(cuboid(200.0, 1.0, 200.0)).at([0.0, -0.5, 0.0]);
    world.insert(0, floor).unwrap();
    let stone = world.shape(Form::hull(&tetrahedron()).unwrap()).unwrap();
    for n in 1..150_u32 {
        let (x, y, z) = ((n % 7) as f32, (n / 49) as f32, (n / 7 % 7) as f32);
        let at = [x * 0.9 - 3.0, y * 1.2 + 1.0, z * 0.9 - 3.0];
        let shape = [cuboid(0.8, 0.8, 0.8), Shape::Ball { radius: 0.4 }, stone][n as usize % 3];
        world.insert(n, Body::dynamic(shape).at(at)).unwrap();
    }
    for n in 300..320_u32 {
        let at = [(n - 300) as f32 * 0.5 - 20.0, 9.0, 0.0];
        world
            .insert(n, Body::dynamic(Shape::Ball { radius: 0.2 }).at(at))
            .unwrap();
        if n > 300 {
            let link = Joint::ball().at([0.25, 0.0, 0.0], [-0.25, 0.0, 0.0]);
            world.join(&(n - 1), &n, link).unwrap();
        }
    }
    let chassis = Body::dynamic(cuboid(1.8, 0.6, 4.0))
        .at([12.0, 1.0, 0.0])
        .density(278.0);
    world.insert(400, chassis).unwrap();
    let wheel = |x, z| Wheel::new([x, -0.2, z], 0.35).driven().steers();
    world
        .add_wheels(
            &400,
            &[
                wheel(0.8, 1.3),
                wheel(-0.8, 1.3),
                wheel(0.8, -1.3),
                wheel(-0.8, -1.3),
            ],
        )
        .unwrap();
    let driving = Driving {
        engine: 3_000.0,
        brake: 0.0,
        steering: 0.2,
    };
    world.drive(&400, driving).unwrap();
    let figure = Shape::Capsule {
        half_height: 0.6,
        radius: 0.3,
    };
    world
        .insert(500, Body::moved(figure).at([-6.0, 0.95, 0.0]))
        .unwrap();
    world
}

fn play(world: &mut d3::World<u32>, from: u32, steps: u32) {
    for n in from..from + steps {
        world
            .walk(&500, &Walker::default(), [0.03, -0.02, 0.0])
            .unwrap();
        if n % 20 == 0 {
            let shot = Body::dynamic(Shape::Ball { radius: 0.1 })
                .fast()
                .density(50.0);
            let shot = shot.at([-9.0, 1.5, 0.3]).velocity([80.0, 0.0, 0.0]);
            world.insert(1_000 + n, shot).unwrap();
        }
        if n % 50 == 0 {
            world.remove(&(n / 50 + 1)).unwrap();
        }
        world.step();
    }
}

#[test]
fn phy032_a_copy_of_a_world_goes_on_like_the_original() {
    let mut world = fair();
    for from in [0, 60, 120] {
        play(&mut world, from, 60);
        let mut copy = world.clone();
        assert_eq!(digest(&copy), digest(&world));
        let mut original = world.clone();
        for n in from + 60..from + 120 {
            play(&mut copy, n, 1);
            play(&mut original, n, 1);
            assert_eq!(digest(&copy), digest(&original), "step {n}");
        }
        // The world itself was not copied when it went on.
        let mut undisturbed = fair();
        play(&mut undisturbed, 0, from + 120);
        assert_eq!(digest(&copy), digest(&undisturbed), "after {from}");
    }
}

#[cfg(feature = "physics-threads")]
#[test]
fn phy033_several_threads_give_the_same_result() {
    use std::num::NonZeroUsize;
    let of = |threads: usize| {
        let mut world = fair();
        world
            .set_threads(NonZeroUsize::new(threads).unwrap())
            .unwrap();
        play(&mut world, 0, 120);
        digest(&world)
    };
    let one = of(1);
    assert_eq!(of(2), one);
    assert_eq!(of(4), one);
    let mut world = fair();
    let many = world.set_threads(NonZeroUsize::new(1_000).unwrap());
    assert_eq!(many.unwrap_err().code(), "limit_exceeded");
}

#[test]
fn phy034_angles_of_hinges_agree_in_two_dimensions() {
    let mut world = d2::World::new([0.0, 0.0], STEP).unwrap();
    let bar = d2::Shape::Box { half: [0.5, 0.1] };
    world.insert(1, d2::Body::fixed(bar)).unwrap();
    world.insert(2, d2::Body::dynamic(bar)).unwrap();
    let motor = d2::Motor::Position {
        target: FRAC_PI_4,
        stiffness: 100.0,
        damping: 20.0,
    };
    let hinge = world.join(&1, &2, d2::Joint::hinge().motor(motor)).unwrap();
    for _ in 0..3 * SECOND {
        world.step();
    }
    assert!((world.joint_position(hinge).unwrap() - FRAC_PI_4).abs() < 0.01);
    assert!((world.placement(&2).unwrap().turn - FRAC_PI_4).abs() < 0.01);
}

/// A world that was written as text and read again.
#[cfg(feature = "serde")]
fn read_again<K>(world: &d3::World<K>) -> d3::World<K>
where
    K: Clone + Ord + std::hash::Hash + serde::Serialize + serde::de::DeserializeOwned,
{
    serde_json::from_str(&serde_json::to_string(world).unwrap()).unwrap()
}

#[cfg(feature = "serde")]
#[test]
fn phy035_a_stored_world_goes_on_like_the_original() {
    let mut world = fair();
    play(&mut world, 0, 101);
    let mut read = read_again(&world);
    assert_eq!(read.len(), world.len());
    for n in 101..221 {
        play(&mut world, n, 1);
        play(&mut read, n, 1);
        assert_eq!(digest(&read), digest(&world), "step {n}");
    }
    // What was taken out just before still ends its contacts afterwards, and ids are not used again.
    world.remove(&500).unwrap();
    let mut read = read_again(&world);
    assert_eq!(read.step(), world.step());
    let joints = [&mut world, &mut read].map(|w| w.join(&400, &301, Joint::ball()).unwrap());
    assert_eq!(joints[0], joints[1]);
}

#[cfg(feature = "serde")]
#[test]
fn phy036_a_stored_world_that_does_not_fit_is_refused() {
    let mut world = d3::World::new([0.0, -9.81, 0.0], STEP).unwrap();
    for id in 0..2_u32 {
        let at = [f32::from(id as u8) * 3.0, 1.0, 0.0];
        world.insert(id, Body::dynamic(BALL).at(at)).unwrap();
    }
    world.join(&0, &1, Joint::rope(5.0)).unwrap();
    world.add_wheels(&0, &[Wheel::new([0.0; 3], 0.3)]).unwrap();
    let good = serde_json::to_value(&world).unwrap();
    let read = |change: fn(&mut serde_json::Value)| {
        let mut value = good.clone();
        change(&mut value);
        serde_json::from_value::<d3::World<u32>>(value).map_err(|e| e.to_string())
    };
    assert!(read(|_| {}).is_ok());
    assert!(
        read(|v| v["version"] = 9.into())
            .unwrap_err()
            .contains("version 9")
    );
    let many = read(|v| {
        let wheels = &mut v["vehicles"][0][1]["wheels"];
        *wheels = vec![wheels[0].clone(); MAX_WHEELS + 1].into();
    });
    assert!(many.unwrap_err().contains("wheels: more than 64"));
    let changes: [fn(&mut serde_json::Value); 6] = [
        |v| v["bodies"][1] = v["bodies"][0].clone(),
        |v| v["bodies"] = serde_json::json!([]),
        |v| v["bodies"][0][1] = v["bodies"][1][1].clone(),
        |v| v["joints"] = serde_json::json!([]),
        |v| v["next_joint"] = 0.into(),
        |v| v["vehicles"][0][0] = 1.into(),
    ];
    for (n, change) in changes.into_iter().enumerate() {
        let refused = read(change).unwrap_err();
        assert!(refused.contains("do not fit"), "{n}: {refused}");
    }
}
