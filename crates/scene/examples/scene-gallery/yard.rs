//! The yard of the playground: a figure, a car, a bridge, doors and things to knock over. The scene tree
//! says what belongs together, and the physics moves it.

use std::time::Duration;

use rune_kit_extended_sim::physics::d3::{
    Body, Driving, Form, Joint, Motor, Placement, Point, Shape, Turn, UPRIGHT, Walker, Wheel, World,
};
use rune_kit_extended_sim::tree::{Matrix3, Node, NodeId, Place3, Tree, TreeFrame};
use rune_kit_extended_sim::{Digest, Model, SimError, Step};

pub const STEP: Duration = Duration::from_nanos(16_666_667);
const SECONDS: f32 = 1.0 / 60.0;
const SPEED: f32 = 4.0;
const JUMP: f32 = 5.0;
const START: Point = [0.0, 0.95, 5.0];
/// From where the figure reaches the car.
const REACH: f32 = 3.5;
/// Where it sits in the car, and where it stands when it gets out.
const SEAT: Point = [0.0, 0.75, -0.3];
const BESIDE: Point = [1.7, 0.6, 0.0];
/// How many points the hills have along each side, their width and where they are.
pub const HILLS: u16 = 25;
pub const WIDE: f32 = 18.0;
const HILLS_AT: Point = [19.0, -0.02, -4.0];
/// The height of the bridge.
const HIGH: f32 = 1.2;

/// What a part looks like. Its size is that of the mesh, not of its node, so that no child grows with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Box,
    Ball,
    Drum,
    Hills,
}

/// What a part means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paint {
    Ground,
    Hill,
    Wood,
    Person,
    Skin,
    Car,
    Dark,
    Heavy,
    Brick,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub kind: Kind,
    pub size: Point,
    pub paint: Paint,
}

/// What the player does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    /// On foot the way over the ground, along x and z; in the car steering to the left and driving.
    Go([f32; 2]),
    Jump,
    Brake(bool),
    /// Gets into the car or out of it.
    Switch,
}

/// What the view needs of a moment.
#[derive(Clone, Debug)]
pub struct Moment {
    pub frame: TreeFrame,
    pub drives: bool,
    /// Whether the car is near enough to get in.
    pub near: bool,
    pub speed: f32,
}

#[derive(Clone, Debug)]
pub struct Yard {
    pub tree: Tree<Option<Look>>,
    world: World<NodeId>,
    pub figure: NodeId,
    pub car: NodeId,
    wheels: Vec<NodeId>,
    /// Two arms and two legs, by where they turn.
    limbs: Vec<NodeId>,
    drives: bool,
    brakes: bool,
    way: [f32; 2],
    fall: f32,
    grounded: bool,
    stride: f32,
}

/// A turn about an axis by its sine and cosine, without functions that differ between computers.
fn turn(axis: Point, sin: f32, cos: f32) -> Turn {
    let w = ((1.0 + cos) / 2.0).max(0.0).sqrt();
    let part = if w < 1.0e-3 { 1.0 } else { sin / (2.0 * w) };
    let [x, y, z] = axis.map(|n| n * part);
    [x, y, z, w]
}

/// The height of the hills at a place from -1 to 1 along each side; 0 at the edge.
pub fn height(u: f32, v: f32) -> f32 {
    let (u, v) = (u * u, v * v);
    let wave = |n: f32| 8.0 * n * n - 8.0 * n + 1.0;
    (1.0 - u) * (1.0 - v) * (1.0 + 0.8 * wave(u) * wave(v)) * 1.1
}

fn look(kind: Kind, size: Point, paint: Paint) -> Node<Option<Look>> {
    Node::new(Some(Look { kind, size, paint }))
}

fn figure() -> Body {
    Body::moved(Shape::Capsule {
        half_height: 0.5,
        radius: 0.35,
    })
}

impl Yard {
    pub fn new() -> Result<Yard, SimError> {
        let mut tree = Tree::new();
        let mut world = World::new([0.0, -9.81, 0.0], STEP)?;
        let (figure, limbs) = person(&mut tree)?;
        world.insert(figure, self::figure().at(START))?;
        let (car, wheels) = car(&mut tree, &mut world)?;
        let mut yard = Yard {
            tree,
            world,
            figure,
            car,
            wheels,
            limbs,
            drives: false,
            brakes: false,
            way: [0.0; 2],
            fall: 0.0,
            grounded: false,
            stride: 0.0,
        };
        yard.ground()?;
        yard.bridge()?;
        yard.stairs()?;
        yard.wall()?;
        yard.hammer()?;
        yard.door()?;
        yard.carousel()?;
        yard.follow()?;
        Ok(yard)
    }

    /// Puts a part into the tree and its body into the physics.
    fn put(&mut self, name: &str, look: Look, body: Body, at: Point) -> Result<NodeId, SimError> {
        let node = Node::new(Some(look)).named(name).at(at);
        let id = self.tree.insert(None, node)?;
        self.world.insert(id, body.at(at))?;
        Ok(id)
    }

    fn cuboid(
        &mut self,
        (name, paint): (&str, Paint),
        size: Point,
        at: Point,
        body: fn(Shape) -> Body,
    ) -> Result<NodeId, SimError> {
        let (kind, half) = (Kind::Box, size.map(|n| n / 2.0));
        let body = body(Shape::Box { half });
        self.put(name, Look { kind, size, paint }, body, at)
    }

    fn ground(&mut self) -> Result<(), SimError> {
        let plane = self.world.shape(Form::plane([0.0, 1.0, 0.0])?)?;
        let (size, paint) = ([80.0, 0.1, 80.0], Paint::Ground);
        let floor = self.tree.insert(None, Node::new(None).named("Yard"))?;
        self.world.insert(floor, Body::fixed(plane))?;
        let slab = look(Kind::Box, size, paint).at([0.0, -0.06, 0.0]);
        self.tree.insert(Some(floor), slab)?;
        let part = |n: u16| f32::from(n) / f32::from(HILLS - 1) * 2.0 - 1.0;
        let heights = (0..HILLS).flat_map(|z| (0..HILLS).map(move |x| height(part(x), part(z))));
        let heights: Vec<f32> = heights.collect();
        let form = Form::heights(usize::from(HILLS), &heights, [WIDE, 1.0, WIDE])?;
        let hills = Look {
            kind: Kind::Hills,
            size: [1.0; 3],
            paint: Paint::Hill,
        };
        let body = Body::fixed(self.world.shape(form)?);
        self.put("Hills", hills, body, HILLS_AT)?;
        Ok(())
    }

    /// Two ramps and planks that hang on hinges between them.
    fn bridge(&mut self) -> Result<(), SimError> {
        let long = (25.0 + HIGH * HIGH).sqrt();
        for (middle, side) in [(-7.5, 1.0), (-20.5, -1.0)] {
            let size = [3.4, 0.3, long];
            let at = [4.0, HIGH / 2.0 - 0.15, middle];
            let ramp = self.cuboid(("Ramp", Paint::Wood), size, at, Body::fixed)?;
            let leans = turn([side, 0.0, 0.0], HIGH / long, 5.0 / long);
            self.world.turn_to(&ramp, leans)?;
        }
        let mut before = None;
        for n in 0..8_u8 {
            let bank = n == 0 || n == 7;
            let (body, high): (fn(Shape) -> Body, f32) = if bank {
                (Body::fixed, HIGH)
            } else {
                (|shape| Body::dynamic(shape).density(700.0), 0.16)
            };
            let size = [3.4, high, 0.98];
            let at = [4.0, HIGH - high / 2.0, -10.5 - f32::from(n)];
            let name = if bank { "Bank" } else { "Plank" };
            let plank = self.cuboid((name, Paint::Wood), size, at, body)?;
            if let Some((before, was)) = before {
                let (near, far): (f32, f32) = (high / 2.0 - 0.08, was);
                let hinge = Joint::hinge([1.0, 0.0, 0.0]);
                let hinge = hinge.at([0.0, far, -0.5], [0.0, near, 0.5]);
                self.world.join(&before, &plank, hinge)?;
            }
            before = Some((plank, high / 2.0 - 0.08));
        }
        Ok(())
    }

    fn stairs(&mut self) -> Result<(), SimError> {
        for n in 1..=6_u8 {
            let (n, last) = (f32::from(n), n == 6);
            let (high, deep) = (n * 0.22, if last { 3.0 } else { 0.5 });
            let back = if last { 1.25 } else { 0.0 };
            let at = [-4.0, high / 2.0, -3.0 - n * 0.5 - back];
            self.cuboid(("Step", Paint::Wood), [3.0, high, deep], at, Body::fixed)?;
        }
        Ok(())
    }

    /// Bricks that hold to each other until something hits them hard.
    fn wall(&mut self) -> Result<(), SimError> {
        let mut bricks = Vec::new();
        for n in 0..24_u8 {
            let (x, y) = (f32::from(n % 6), f32::from(n / 6));
            let at = [8.5 + x * 0.8, 0.25 + y * 0.5, 9.0];
            let brick = |shape| Body::dynamic(shape).density(250.0);
            let size = [0.8, 0.5, 0.5];
            bricks.push(self.cuboid(("Brick", Paint::Brick), size, at, brick)?);
        }
        for (n, brick) in bricks.iter().enumerate() {
            let beside = (n % 6 > 0).then(|| bricks.get(n - 1)).flatten();
            let below = n.checked_sub(6).and_then(|n| bricks.get(n));
            for other in [beside, below].into_iter().flatten() {
                let mortar = Joint::fixed().breaks_at(2_500.0).touching();
                self.world.join(other, brick, mortar)?;
            }
        }
        Ok(())
    }

    /// A heavy ball on a chain beside a tower of crates.
    fn hammer(&mut self) -> Result<(), SimError> {
        let (x, z) = (-10.0, -7.0);
        let bar = ("Crane", Paint::Dark);
        self.cuboid(bar, [0.3, 5.0, 0.3], [x, 2.5, z - 2.0], Body::fixed)?;
        let arm = [x, 4.85, z - 0.8];
        let mut before = self.cuboid(bar, [0.3, 0.3, 2.7], arm, Body::fixed)?;
        let mut hangs = [0.0, -0.15, 0.8];
        // Pulled to the side, so that it swings at once.
        for n in 0..6_u8 {
            let last = n == 5;
            let at = [x - 0.3 - 0.6 * f32::from(n), 4.7, z];
            let (size, paint) = if last {
                ([1.1; 3], Paint::Heavy)
            } else {
                ([0.16; 3], Paint::Dark)
            };
            let kind = Kind::Ball;
            let radius = size[0] / 2.0;
            let density = if last { 2_000.0 } else { 20_000.0 };
            let body = Body::dynamic(Shape::Ball { radius }).density(density);
            let name = if last { "Hammer" } else { "Chain" };
            let link = self.put(name, Look { kind, size, paint }, body, at)?;
            let half = if n == 0 { 0.3 } else { 0.6 };
            let joint = Joint::ball().at(hangs, [half, 0.0, 0.0]);
            self.world.join(&before, &link, joint)?;
            (before, hangs) = (link, [0.0; 3]);
        }
        for n in 0..12_u8 {
            let (layer, n) = (n / 4, n % 4);
            let at = [
                x + 1.1 + 0.85 * f32::from(n % 2),
                0.4 + 0.8 * f32::from(layer),
                z - 0.43 + 0.85 * f32::from(n / 2),
            ];
            let crate_ = |shape| Body::dynamic(shape).density(80.0);
            self.cuboid(("Crate", Paint::Wood), [0.8; 3], at, crate_)?;
        }
        Ok(())
    }

    /// Two wings that swing both ways and close by themselves.
    fn door(&mut self) -> Result<(), SimError> {
        for side in [-1.0, 1.0] {
            let post = [side * 1.15, 1.1, 0.0];
            let post = self.cuboid(("Post", Paint::Dark), [0.2, 2.2, 0.2], post, Body::fixed)?;
            let wing = |shape| Body::dynamic(shape).density(60.0);
            let at = [side * 0.52, 1.1, 0.0];
            let wing = self.cuboid(("Door", Paint::Wood), [1.0, 1.9, 0.08], at, wing)?;
            let closer = Motor::Position {
                target: 0.0,
                stiffness: 8.0,
                damping: 2.0,
            };
            let hinge = Joint::hinge([0.0, 1.0, 0.0]);
            let hinge = hinge.at([-side * 0.13, 0.0, 0.0], [side * 0.5, 0.0, 0.0]);
            self.world
                .join(&post, &wing, hinge.limits(-1.5, 1.5).motor(closer))?;
        }
        Ok(())
    }

    /// A disc that a motor turns, with balls on it.
    fn carousel(&mut self) -> Result<(), SimError> {
        let at = [-10.0, 0.5, 4.0];
        let drum = |size, paint| Look {
            kind: Kind::Drum,
            size,
            paint,
        };
        let foot = self.world.shape(Form::cylinder(0.2, 0.5)?)?;
        let size = [1.0, 0.4, 1.0];
        let foot = self.put(
            "Foot",
            drum(size, Paint::Dark),
            Body::fixed(foot),
            [at[0], 0.2, at[2]],
        )?;
        let disc = self.world.shape(Form::cylinder(0.1, 2.0)?)?;
        let size = [4.0, 0.2, 4.0];
        let body = Body::dynamic(disc).density(200.0);
        let disc = self.put("Carousel", drum(size, Paint::Wood), body, at)?;
        let motor = Motor::Speed {
            speed: 1.2,
            strength: 20_000.0,
        };
        let hinge = Joint::hinge([0.0, 1.0, 0.0]).at([0.0, 0.3, 0.0], [0.0; 3]);
        self.world.join(&foot, &disc, hinge.motor(motor))?;
        for (x, z) in [(1.2, 0.0), (-1.2, 0.0), (0.0, 1.2), (0.0, -1.2)] {
            let at = [at[0] + x, 1.0, at[2] + z];
            let crate_ = |shape| Body::dynamic(shape).density(80.0).friction(0.9);
            self.cuboid(("Crate", Paint::Brick), [0.6; 3], at, crate_)?;
        }
        Ok(())
    }

    fn turn(&mut self, commands: &[Command]) -> Result<(), SimError> {
        let mut jumps = false;
        for command in commands {
            match command {
                Command::Go(way) => self.way = way.map(|n| n.clamp(-1.0, 1.0)),
                Command::Jump => jumps = true,
                Command::Brake(brakes) => self.brakes = *brakes,
                Command::Switch => self.switch()?,
            }
        }
        if self.drives {
            self.drive()?;
        } else {
            self.world.drive(&self.car, PARKED)?;
            self.walk(jumps)?;
        }
        self.world.step();
        self.follow()
    }

    fn drive(&mut self) -> Result<(), SimError> {
        let [left, ahead] = self.way;
        let speed = self.world.vehicle_speed(&self.car).unwrap_or(0.0);
        // Who drives against the way of the car brakes first.
        let against = ahead * speed < -0.5;
        let brake = if self.brakes || against {
            9_000.0
        } else if ahead == 0.0 {
            500.0
        } else {
            0.0
        };
        let driving = Driving {
            engine: ahead * 5_500.0 * (1.0 - speed.abs() / 18.0).max(0.0),
            brake,
            steering: left * 0.55 / (1.0 + speed.abs() * 0.12),
        };
        self.world.drive(&self.car, driving)
    }

    fn walk(&mut self, jumps: bool) -> Result<(), SimError> {
        if self.grounded {
            self.fall = if jumps { JUMP } else { 0.0 };
        }
        self.fall -= 9.81 * SECONDS;
        let [x, z] = self.way;
        let length = (x * x + z * z).sqrt();
        let pace = SPEED * SECONDS / length.max(1.0);
        let by = [x * pace, self.fall * SECONDS, z * pace];
        let walked = self.world.walk(&self.figure, &Walker::default(), by)?;
        self.grounded = walked.grounded;
        if length > 0.1 {
            let faces = turn([0.0, 1.0, 0.0], x / length, z / length);
            self.world.turn_to(&self.figure, faces)?;
            self.stride += pace * length * 2.4;
        } else {
            self.stride = 0.0;
        }
        // Only for the eye: nothing in the physics depends on it.
        let swing = self.stride.sin() * 0.7;
        for (limb, way) in self.limbs.iter().zip([-1.0, 1.0, 1.0, -1.0]) {
            let place = self.tree.place(*limb).unwrap_or_default();
            let (sin, cos) = (swing * way).sin_cos();
            let turn = turn([1.0, 0.0, 0.0], sin, cos);
            self.tree.set_place(*limb, Place3 { turn, ..place })?;
        }
        Ok(())
    }

    fn near(&self) -> bool {
        let at = |id| self.world.placement(id).map(|p: Placement| p.at);
        at(&self.figure).zip(at(&self.car)).is_some_and(|(a, b)| {
            let far: f32 = a.iter().zip(b).map(|(a, b)| (a - b) * (a - b)).sum();
            far < REACH * REACH
        })
    }

    /// Gets into the car, where the figure becomes a part of it, or out of it.
    fn switch(&mut self) -> Result<(), SimError> {
        if self.drives {
            let car = self.tree.matrix(self.car);
            let at = car.map_or(START, |car: Matrix3| car.point(BESIDE));
            self.world.insert(self.figure, figure().at(at))?;
            self.tree.hand_to(self.figure, None)?;
        } else if self.near() {
            self.world.remove(&self.figure)?;
            self.tree.move_under(self.figure, Some(self.car))?;
            let seat = Place3 {
                at: SEAT,
                turn: UPRIGHT,
                scale: [1.0; 3],
            };
            self.tree.set_place(self.figure, seat)?;
            // It sits: the arms to the wheel, the legs ahead.
            for (limb, sin) in self.limbs.iter().zip([-0.9_f32, -0.9, -1.0, -1.0]) {
                let place = self.tree.place(*limb).unwrap_or_default();
                let turn = turn([1.0, 0.0, 0.0], sin, (1.0 - sin * sin).sqrt());
                self.tree.set_place(*limb, Place3 { turn, ..place })?;
            }
        } else {
            return Ok(());
        }
        self.drives = !self.drives;
        (self.way, self.brakes, self.fall) = ([0.0; 2], false, 0.0);
        self.grounded = false;
        Ok(())
    }

    /// Takes the places of the bodies and of the wheels over into the tree.
    fn follow(&mut self) -> Result<(), SimError> {
        let bodies = self.world.placements().map(|(id, p)| (*id, p.at, p.turn));
        let wheels = self.world.wheels(&self.car).unwrap_or_default();
        let wheels = self.wheels.iter().zip(wheels);
        let wheels = wheels.map(|(id, wheel)| (*id, wheel.at, wheel.turn));
        self.tree.follow(bodies.chain(wheels))
    }
}

const PARKED: Driving = Driving {
    engine: 0.0,
    brake: 4_000.0,
    steering: 0.0,
};

fn person(tree: &mut Tree<Option<Look>>) -> Result<(NodeId, Vec<NodeId>), SimError> {
    let figure = tree.insert(None, Node::new(None).named("Figure").at(START))?;
    let body = look(Kind::Box, [0.42, 0.6, 0.24], Paint::Person);
    tree.insert(Some(figure), body.named("Body").at([0.0, 0.2, 0.0]))?;
    let head = look(Kind::Ball, [0.32; 3], Paint::Skin);
    tree.insert(Some(figure), head.named("Head").at([0.0, 0.68, 0.0]))?;
    let mut limbs = Vec::new();
    for (name, x, y, size, paint) in [
        ("Right arm", -0.27, 0.45, [0.12, 0.56, 0.14], Paint::Skin),
        ("Left arm", 0.27, 0.45, [0.12, 0.56, 0.14], Paint::Skin),
        ("Right leg", -0.11, -0.1, [0.17, 0.74, 0.2], Paint::Dark),
        ("Left leg", 0.11, -0.1, [0.17, 0.74, 0.2], Paint::Dark),
    ] {
        // A limb turns at its upper end, and what one sees hangs below.
        let joint = tree.insert(Some(figure), Node::new(None).named(name).at([x, y, 0.0]))?;
        let part = look(Kind::Box, size, paint).at([0.0, -size[1] / 2.0, 0.0]);
        tree.insert(Some(joint), part)?;
        limbs.push(joint);
    }
    Ok((figure, limbs))
}

/// A car of about 1,200 kg whose front is at +z, steered in front and driven behind.
fn car(
    tree: &mut Tree<Option<Look>>,
    world: &mut World<NodeId>,
) -> Result<(NodeId, Vec<NodeId>), SimError> {
    let (at, back) = ([4.0, 0.8, 5.0], turn([0.0, 1.0, 0.0], 0.0, -1.0));
    let car = Node::new(None).named("Car").at(at).turned(back);
    let car = tree.insert(None, car)?;
    for (size, at, paint) in [
        ([1.8, 0.4, 4.0], [0.0, 0.0, 0.0], Paint::Car),
        ([1.7, 0.25, 1.3], [0.0, 0.3, 1.3], Paint::Car),
        ([1.7, 0.25, 0.8], [0.0, 0.3, -1.55], Paint::Car),
        ([1.5, 0.45, 0.08], [0.0, 0.62, 0.7], Paint::Dark),
        ([0.6, 0.6, 0.14], [0.0, 0.5, -0.65], Paint::Dark),
    ] {
        tree.insert(Some(car), look(Kind::Box, size, paint).at(at))?;
    }
    let body = Body::dynamic(Shape::Box {
        half: [0.9, 0.3, 2.0],
    });
    world.insert(car, body.at(at).turned(back).density(278.0))?;
    let wheel = |x, z| Wheel::new([x, -0.1, z], 0.38);
    let places = [(0.85, 1.3), (-0.85, 1.3), (0.85, -1.3), (-0.85, -1.3)];
    let wheels = places.map(|(x, z)| {
        let wheel = wheel(x, z);
        if z > 0.0 {
            wheel.steers()
        } else {
            wheel.driven()
        }
    });
    world.add_wheels(&car, &wheels)?;
    let mut nodes = Vec::new();
    for _ in wheels {
        let node = tree.insert(Some(car), Node::new(None).named("Wheel"))?;
        // A drum stands along y; the axle of a wheel is its x axis.
        let lies = turn([0.0, 0.0, 1.0], 1.0, 0.0);
        let tyre = look(Kind::Drum, [0.76, 0.26, 0.76], Paint::Dark);
        tree.insert(Some(node), tyre.turned(lies))?;
        let hub = look(Kind::Box, [0.28, 0.5, 0.1], Paint::Ground);
        tree.insert(Some(node), hub)?;
        nodes.push(node);
    }
    Ok((car, nodes))
}

impl Model for Yard {
    type Command = Command;
    type State = Moment;

    fn step(&mut self, step: &mut Step<'_, Command>) {
        // Every number and identity is of this file.
        let done = self.turn(step.commands);
        debug_assert!(done.is_ok(), "{done:?}");
    }

    fn state(&self) -> Moment {
        Moment {
            frame: self.tree.frame(),
            drives: self.drives,
            near: self.near(),
            speed: self.world.vehicle_speed(&self.car).unwrap_or(0.0),
        }
    }

    fn digest(&self, digest: &mut Digest) {
        self.world.digest(digest);
        digest.u64(u64::from(self.drives) * 2 + u64::from(self.brakes));
        digest.f64(f64::from(self.fall));
        for way in self.way {
            digest.f64(f64::from(way));
        }
    }
}
