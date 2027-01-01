//! What the cave looks like: the sheet with its pictures, drawn here so that the example needs no
//! file, the fire, and the lamps.

use std::time::Duration;

use rune_kit_extended_scene::SceneError;
use rune_kit_extended_scene::flat::{Light2, Lighting, Picture, Spark, Sparks};
use rune_kit_extended_sim::SimError;
use rune_kit_extended_sim::particles::{Emitter, Particles};

use super::rules::{Cave, FLOORS, Moment, WALL};

pub const SIDE: u32 = 16;
/// Pictures side by side in the sheet, and rows of them.
const ACROSS: u32 = 8;
const DOWN: u32 = 3;
pub const PLAYER: u32 = WALL + 16;
pub const GHOST: u32 = PLAYER + 2;
pub const CRYSTAL: u32 = GHOST + 1;

/// A number from 0 to 255 that looks like chance and is the same every time.
pub fn chance(x: u32, y: u32) -> u32 {
    let mixed = (x.wrapping_mul(374_761_393)).wrapping_add(y.wrapping_mul(668_265_263));
    let mixed = (mixed ^ (mixed >> 13)).wrapping_mul(1_274_126_177);
    (mixed ^ (mixed >> 16)) & 255
}

fn shaded([r, g, b]: [u8; 3], light: i32) -> [u8; 4] {
    let part = |n: u8| (i32::from(n) + light).clamp(0, 255) as u8;
    [part(r), part(g), part(b), 255]
}

fn floor(picture: u32, x: u32, y: u32) -> [u8; 4] {
    let grain = chance(x + picture * 31, y) as i32 / 16 - 8;
    let crack = picture == 2 && x.abs_diff(y + 2) < 1 && (4..13).contains(&x);
    let pebble = picture == 3 && (x.abs_diff(10).pow(2) + y.abs_diff(6).pow(2)) < 6;
    let change = match (crack, pebble) {
        (true, _) => -34,
        (_, true) => 22,
        _ => 0,
    };
    shaded([150, 124, 98], grain + change)
}

/// Rock whose edge is bright where it meets the floor.
fn wall(sides: u32, x: u32, y: u32) -> [u8; 4] {
    let last = SIDE - 1;
    // Above, right, below and left, as in `edges`.
    let away = [y, last - x, last - y, x];
    let open = |bit: usize| sides & (1 << bit) == 0;
    let near = (0..4).filter(|bit| open(*bit)).map(|bit| away[bit]).min();
    let grain = chance(x / 2, y / 2 + sides) as i32 / 12 - 10;
    let edge = match near {
        Some(0) => -50,
        Some(1 | 2) => 46,
        Some(3) => 20,
        _ => 0,
    };
    shaded([96, 98, 116], grain + edge)
}

fn figure(picture: u32, x: u32, y: u32) -> [u8; 4] {
    let (dx, dy) = (x as i32 * 2 - 15, y as i32 * 2 - 15);
    let round = |cx: i32, cy: i32, r: i32| (dx - cx).pow(2) + (dy - cy).pow(2) <= r * r;
    if picture < GHOST {
        // The feet change places while walking.
        let step = if picture == PLAYER { 2 } else { -2 };
        let feet = (12..16).contains(&dy) && (round(-5, 11 + step, 5) || round(5, 11 - step, 5));
        return match () {
            () if round(-3, -5, 1) || round(5, -5, 1) => [40, 36, 48, 255],
            () if round(1, -5, 7) && dy > -9 => [246, 206, 168, 255],
            () if round(0, -6, 9) => [150, 60, 48, 255],
            () if round(0, 6, 10) => [206, 92, 62, 255],
            () if feet => [66, 52, 56, 255],
            () => [0; 4],
        };
    }
    if picture == GHOST {
        let hem = dy < 11 + (x as i32 % 4 - 1) * 2;
        return match () {
            () if round(-5, -3, 2) || round(5, -3, 2) => [30, 24, 60, 255],
            () if (dx.abs() <= 11 && (-3..15).contains(&dy) && hem) || round(0, -3, 11) => {
                [206, 214, 246, 235]
            }
            () => [0; 4],
        };
    }
    let wide = if dy < -3 {
        dy + 15
    } else {
        (14 - dy) * 12 / 17
    };
    match dx {
        _ if dx.abs() > wide => [0; 4],
        _ if dx < -2 => [150, 246, 255, 255],
        _ if dx < 4 => [84, 214, 246, 255],
        _ => [40, 150, 214, 255],
    }
}

/// All pictures in one.
pub fn sheet() -> Result<Picture, SceneError> {
    let pixels = (0..SIDE * DOWN).flat_map(|y| (0..SIDE * ACROSS).map(move |x| (x, y)));
    let pixels = pixels.flat_map(|(x, y)| {
        let picture = y / SIDE * ACROSS + x / SIDE;
        let (x, y) = (x % SIDE, y % SIDE);
        match picture {
            _ if picture < FLOORS => floor(picture, x, y),
            _ if picture < PLAYER => wall(picture - WALL, x, y),
            _ => figure(picture, x, y),
        }
    });
    Picture::new(SIDE * ACROSS, SIDE * DOWN, pixels.collect())
}

/// Where a picture is in the sheet.
pub fn part(picture: u32) -> [u32; 4] {
    let (x, y) = (picture % ACROSS, picture / ACROSS);
    [x * SIDE, y * SIDE, SIDE, SIDE]
}

/// The fire of the torches and what flies from a crystal.
pub struct Fire {
    flame: Emitter<[f32; 2]>,
    splinters: Emitter<[f32; 2]>,
    /// One for each torch, so that each burns evenly, and one for the splinters.
    torches: Vec<Particles<[f32; 2]>>,
    flying: Particles<[f32; 2]>,
    last: Duration,
}

impl Fire {
    pub fn new(torches: usize) -> Result<Fire, SimError> {
        let life = Duration::from_millis(350);
        let flame = Emitter::new([0.0, -1.0], life)?
            .life(life, life * 2)?
            .spread(0.35)?
            .speed(0.5, 1.3)?
            .area(0.1)?
            .pull([0.0, -0.9])?
            .sizes(&[0.34, 0.26, 0.04], [0.7, 1.2])?
            .shades(&[
                [1.0, 0.72, 0.28, 0.5],
                [1.0, 0.38, 0.08, 0.4],
                [0.5, 0.1, 0.05, 0.0],
            ])?
            .rate(45.0)?;
        let splinters = Emitter::new([0.0, -1.0], life * 2)?
            .life(life, life * 3)?
            .spread(std::f32::consts::PI)?
            .speed(1.0, 4.5)?
            .drag(2.5)?
            .sizes(&[0.16, 0.02], [0.6, 1.4])?
            .shades(&[[0.5, 0.95, 1.0, 0.9], [0.2, 0.5, 1.0, 0.0]])?;
        let seeds = 1..=torches as u64;
        Ok(Fire {
            flame,
            splinters,
            torches: seeds.map(Particles::new).collect(),
            flying: Particles::new(0),
            last: Duration::ZERO,
        })
    }

    /// Lets everything burn from the last call up to `now`. A time before that starts again.
    pub fn burn(&mut self, torches: &[[f32; 2]], now: Duration) {
        if now < self.last {
            self.torches.iter_mut().for_each(Particles::clear);
            self.flying.clear();
            self.last = now;
        }
        for (own, at) in self.torches.iter_mut().zip(torches) {
            let at = [at[0], at[1] - 0.1];
            own.flow(&self.flame, (at, at), (self.last, now));
        }
        self.last = now;
    }

    pub fn shatter(&mut self, at: [f32; 2]) {
        self.flying.burst(&self.splinters, 70, at, self.last);
    }

    pub fn sparks(&self) -> Result<Sparks, SceneError> {
        let all = self.torches.iter().chain([&self.flying]);
        let all = all.flat_map(|own| own.at(self.last)).map(|own| Spark {
            at: own.at,
            size: own.size,
            turn: own.turn,
            color: own.shade,
        });
        Ok(Sparks::new(all.collect())?.soft(1.0).adding())
    }
}

/// The torches, the crystals, and the one that the player carries.
pub fn lighting(
    cave: &Cave,
    now: &Moment,
    player: [f32; 2],
    time: f32,
) -> Result<Lighting, SceneError> {
    let fire = [1.0, 0.74, 0.44];
    let flicker = |own: usize| {
        let t = time + own as f32 * 2.1;
        0.9 + 0.06 * (t * 9.0).sin() + 0.04 * (t * 23.0).sin()
    };
    let mut lights = vec![Light2::new(player, 6.5).color(fire).strength(flicker(0))];
    let torches = cave.torches.iter().zip(1..);
    lights.extend(torches.map(|(at, own)| {
        let light = Light2::new(*at, 5.0 + flicker(own)).color(fire);
        light.strength(flicker(own) * 0.9)
    }));
    let crystals = now.left.iter().filter_map(|own| cave.crystals.get(*own));
    lights.extend(crystals.map(|at| {
        let light = Light2::new(*at, 2.4).color([0.35, 0.85, 1.0]);
        light.strength(0.55)
    }));
    Lighting::new([0.09, 0.1, 0.17], lights)
}
