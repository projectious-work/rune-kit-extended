//! Particles that live.

use std::time::Duration;

use super::emitter::{Emitter, Shade, over};
use super::space::Space;
use crate::Random;

/// The most particles that live at once in one [`Particles`].
pub const MAX_PARTICLES: usize = 100_000;

/// A particle as it looks now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Particle<S> {
    /// Where its middle is.
    pub at: S,
    /// Its size from edge to edge.
    pub size: f32,
    /// Its turn in radians.
    pub turn: f32,
    /// Its color.
    pub shade: Shade,
}

/// What a particle got at its start.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Born<S> {
    since: Duration,
    life: Duration,
    at: S,
    velocity: S,
    grow: f32,
    turn: f32,
    spin: f32,
    /// Which of the emitters.
    from: usize,
}

/// The particles that live, from any number of emitters. It can be copied, such as into a snapshot.
#[derive(Clone, Debug, PartialEq)]
pub struct Particles<S> {
    random: Random,
    alive: Vec<Born<S>>,
    emitters: Vec<Emitter<S>>,
}

impl<S: Space> Particles<S> {
    /// No particles yet. The same seed and calls give the same ones.
    pub fn new(seed: u64) -> Particles<S> {
        Particles {
            random: Random::new(seed),
            alive: Vec::new(),
            emitters: Vec::new(),
        }
    }

    /// How many are kept. Those at the end of their life leave with the next start of others.
    pub fn len(&self) -> usize {
        self.alive.len()
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.alive.is_empty()
    }

    /// Takes all away.
    pub fn clear(&mut self) {
        self.alive.clear();
        self.emitters.clear();
    }

    /// Starts `count` particles at once, such as for an impact. When there are
    /// [`MAX_PARTICLES`], the oldest make room. `now` is the time of the simulation.
    pub fn burst(&mut self, emitter: &Emitter<S>, count: usize, at: S, now: Duration) {
        self.start(emitter, count.min(MAX_PARTICLES), (at, at), (now, now));
    }

    /// Lets the emitter flow from the time `before` to `now` while it moves from `start` to `end`.
    /// Call it in each step; particles spread evenly over the way and the time.
    pub fn flow(
        &mut self,
        emitter: &Emitter<S>,
        (start, end): (S, S),
        (before, now): (Duration, Duration),
    ) {
        // Counted from the start of the simulation, so that nothing has to be kept between steps and
        // emitters do not disturb each other.
        let until = |time: Duration| (f64::from(emitter.rate) * time.as_secs_f64()).floor();
        let count = ((until(now) - until(before)).max(0.0) as usize).min(MAX_PARTICLES);
        self.start(emitter, count, (start, end), (before, now));
    }

    fn start(
        &mut self,
        emitter: &Emitter<S>,
        count: usize,
        (start, end): (S, S),
        (before, now): (Duration, Duration),
    ) {
        if count == 0
            || !start
                .as_ref()
                .iter()
                .chain(end.as_ref())
                .all(|n| n.is_finite())
        {
            return;
        }
        self.tidy(now, count);
        let from = self.emitters.iter().position(|own| own == emitter);
        let from = from.unwrap_or_else(|| {
            self.emitters.push(emitter.clone());
            self.emitters.len() - 1
        });
        let random = &mut self.random;
        let passed = now.saturating_sub(before);
        for number in 0..count {
            let part = (number + 1) as f32 / count as f32;
            let mut range = |[low, high]: [f32; 2]| {
                let (low, high) = (f64::from(low), f64::from(high));
                random.range(low, high) as f32
            };
            let speed = range(emitter.speed);
            let grow = range(emitter.grow);
            let spin = range(emitter.spin);
            let turn = if emitter.spin == [0.0; 2] {
                0.0
            } else {
                range([0.0, std::f32::consts::TAU])
            };
            let [shortest, longest] = emitter.life;
            let life = shortest + (longest - shortest).mul_f64(random.unit());
            let direction = emitter.direction.near(emitter.spread, random);
            let mut at = start.with(end, |a, b| a + (b - a) * part);
            if emitter.area > 0.0 {
                at = at.with(S::within(random), |at, off| at + off * emitter.area);
            }
            self.alive.push(Born {
                since: before + passed.mul_f32(part),
                life,
                at,
                velocity: direction.with(direction, |n, _| n * speed),
                grow,
                turn,
                spin,
                from,
            });
        }
    }

    /// Drops what has lived and, if needed, the oldest, so that `room` more fit.
    fn tidy(&mut self, now: Duration, room: usize) {
        self.alive
            .retain(|own| own.since.saturating_add(own.life) > now);
        let over = (self.alive.len() + room).saturating_sub(MAX_PARTICLES);
        self.alive.drain(..over.min(self.alive.len()));
        // Emitters that nobody uses any more.
        let mut used = vec![false; self.emitters.len()];
        for own in &self.alive {
            if let Some(used) = used.get_mut(own.from) {
                *used = true;
            }
        }
        if used.contains(&false) {
            let mut places = Vec::with_capacity(used.len());
            let mut next = 0;
            for used in &used {
                places.push(next);
                next += usize::from(*used);
            }
            for own in &mut self.alive {
                own.from = places.get(own.from).copied().unwrap_or(0);
            }
            let mut used = used.into_iter();
            self.emitters.retain(|_| used.next().unwrap_or(false));
        }
    }

    /// The particles that live at `time`, in the order in which they were started. A time before their
    /// start shows none.
    pub fn at(&self, time: Duration) -> impl Iterator<Item = Particle<S>> + '_ {
        self.alive.iter().filter_map(move |own| {
            let age = time.checked_sub(own.since).filter(|age| *age < own.life)?;
            let emitter = self.emitters.get(own.from)?;
            Some(own.look(emitter, age))
        })
    }
}

impl<S: Space> Born<S> {
    fn look(&self, emitter: &Emitter<S>, age: Duration) -> Particle<S> {
        let part = age.as_secs_f32() / self.life.as_secs_f32();
        let t = age.as_secs_f32();
        let drag = emitter.drag;
        // How far the first speed and the pull have brought it. With drag both are sums of a power;
        // with little of it the exact form loses its digits, and a series takes its place.
        let (by_speed, by_pull) = if drag * t < 0.01 {
            let slowed = 1.0 - drag * t / 2.0;
            (t * slowed, t * t / 2.0 * (1.0 - drag * t / 3.0))
        } else {
            let left = -(-drag * t).exp_m1() / drag;
            (left, (t - left) / drag)
        };
        let moved = self
            .velocity
            .with(emitter.pull, |v, a| v * by_speed + a * by_pull);
        let size = over(&emitter.sizes, part, |a, b, part| a + (b - a) * part);
        let shade = over(&emitter.shades, part, |a, b, part| {
            let [r, g, blue, o] = a;
            let [r2, g2, b2, o2] = b;
            let mix = |a: f32, b: f32| a + (b - a) * part;
            [mix(r, r2), mix(g, g2), mix(blue, b2), mix(o, o2)]
        });
        Particle {
            at: self.at.with(moved, |at, moved| at + moved),
            size: size.unwrap_or(0.0) * self.grow,
            turn: self.turn + self.spin * t,
            shade: shade.unwrap_or([1.0; 4]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    fn up() -> Emitter<[f32; 2]> {
        Emitter::new([0.0, -3.0], ms(1_000)).unwrap()
    }

    #[test]
    fn spk001_a_particle_flies_by_the_laws_of_motion() {
        let emitter = up().speed(10.0, 10.0).unwrap().pull([0.0, 4.0]).unwrap();
        let mut all = Particles::new(1);
        all.burst(&emitter, 1, [5.0, 5.0], ms(2_000));
        assert_eq!(all.at(ms(1_999)).count(), 0, "not born");
        let now = all.at(ms(2_500)).next().unwrap();
        assert_eq!(now.at, [5.0, 5.0 - 5.0 + 0.5]);
        assert_eq!(all.at(ms(3_000)).count(), 0, "its life is over");
        // With drag, against small steps.
        for drag in [0.005, 0.5, 6.0] {
            let emitter = emitter.clone().drag(drag).unwrap();
            let mut all = Particles::new(1);
            all.burst(&emitter, 1, [0.0; 2], ms(0));
            let (mut at, mut speed) = (0.0_f64, -10.0_f64);
            for _ in 0..90_000 {
                speed += (4.0 - f64::from(drag) * speed) * 1.0e-5;
                at += speed * 1.0e-5;
            }
            let exact = f64::from(all.at(ms(900)).next().unwrap().at[1]);
            assert!((at - exact).abs() < 1.0e-3, "{drag}: {at} {exact}");
        }
    }

    #[test]
    fn spk003_sizes_and_colors_change_evenly() {
        let emitter = up()
            .sizes(&[2.0, 6.0, 0.0], [0.5, 0.5])
            .unwrap()
            .shades(&[[1.0, 0.0, 0.0, 1.0], [0.0, 0.0, 1.0, 0.0]])
            .unwrap();
        let mut all = Particles::new(1);
        all.burst(&emitter, 1, [0.0; 2], ms(0));
        let look = |at| all.at(ms(at)).next().unwrap();
        assert_eq!(
            (look(0).size, look(500).size, look(750).size),
            (1.0, 3.0, 1.5)
        );
        assert_eq!(look(250).shade, [0.75, 0.0, 0.25, 0.75]);
    }

    #[test]
    fn spk004_a_flow_gives_the_same_number_in_steps_of_any_length() {
        let emitter = up().rate(37.0).unwrap();
        let count = |step: u64| {
            let mut all = Particles::new(1);
            let mut at = 0;
            while at < 900 {
                let next = (at + step).min(900);
                let way = ([at as f32, 0.0], [next as f32, 0.0]);
                all.flow(&emitter, way, (ms(at), ms(next)));
                at = next;
            }
            let places: Vec<_> = all.at(ms(900)).map(|p| p.at[0]).collect();
            assert!(places.is_sorted());
            places.len()
        };
        assert_eq!((count(900), count(16), count(1)), (33, 33, 33));
    }

    #[test]
    fn spk004_two_flows_at_once_give_each_its_own() {
        let side = |way: f32| Emitter::new([way, 0.0], ms(100_000)).and_then(|e| e.rate(1.0));
        let both = [side(1.0).unwrap(), side(-1.0).unwrap()];
        let mut all = Particles::new(1);
        for step in 0..100 {
            for (emitter, x) in both.iter().zip([10.0, -10.0]) {
                let time = (ms(step * 500), ms(step * 500 + 500));
                all.flow(emitter, ([x, 0.0], [x, 0.0]), time);
            }
        }
        let right = all.at(ms(50_000)).filter(|p| p.at[0] > 0.0).count();
        assert_eq!((right, all.len()), (50, 100));
    }

    #[test]
    fn spk005_the_same_seed_gives_the_same_particles() {
        let emitter = Emitter::new([1.0, 0.0, 0.0], ms(500))
            .and_then(|e| e.spread(1.0)?.speed(1.0, 9.0)?.spin(-2.0, 2.0)?.area(3.0))
            .unwrap();
        let run = |seed| {
            let mut all = Particles::new(seed);
            all.burst(&emitter, 20, [0.0; 3], ms(0));
            all.at(ms(300)).collect::<Vec<_>>()
        };
        assert_eq!(run(5), run(5));
        assert_ne!(run(5), run(6));
    }

    #[test]
    fn spk006_the_oldest_make_room_and_old_emitters_leave() {
        let mut all = Particles::new(1);
        all.burst(&up(), usize::MAX, [1.0, 0.0], ms(0));
        assert_eq!(all.len(), MAX_PARTICLES);
        let other = up().speed(1.0, 1.0).unwrap();
        all.burst(&other, 10, [2.0, 0.0], ms(1));
        assert_eq!(all.len(), MAX_PARTICLES);
        assert_eq!(all.at(ms(1)).filter(|p| p.at[0] == 2.0).count(), 10);
        all.burst(&other, 1, [3.0, 0.0], ms(1_000));
        assert_eq!((all.len(), all.emitters.len()), (11, 1));
        assert_eq!(all.at(ms(1_000)).count(), 11);
        all.burst(&other, 1, [f32::NAN, 0.0], ms(1_000));
        assert_eq!(all.len(), 11);
        all.clear();
        assert!(all.is_empty());
    }

    #[test]
    fn spk007_numbers_that_make_no_sense_are_refused() {
        assert!(Emitter::new([0.0, 0.0], ms(1)).is_err());
        assert!(Emitter::new([f32::NAN, 0.0], ms(1)).is_err());
        assert!(Emitter::new([1.0, 0.0], ms(0)).is_err());
        for refused in [
            up().life(ms(5), ms(2)),
            up().speed(3.0, 1.0),
            up().speed(f32::NEG_INFINITY, 0.0),
            up().spread(-0.1),
            up().drag(f32::NAN),
            up().sizes(&[], [1.0, 1.0]),
            up().sizes(&[-1.0], [1.0, 1.0]),
            up().shades(&[[2.0; 4]]),
            up().rate(-1.0),
            up().pull([f32::INFINITY, 0.0]),
        ] {
            assert_eq!(refused.unwrap_err().code(), "invalid_number");
        }
    }
}
