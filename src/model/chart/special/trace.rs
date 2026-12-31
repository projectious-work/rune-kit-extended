//! From a rule to lines on a screen: as many points as its bends need, and gaps where it has no
//! value or jumps.

/// How far apart the first points are, in points of the screen.
const APART: f64 = 2.0;
/// How often a piece is halved.
const HALVED: usize = 14;
/// How far a line may be from the rule, in points of the screen.
const OFF: f32 = 0.25;
/// Two neighbours after the last halving that are further apart than this are a jump.
const JUMP: f32 = 1.0;
/// The same where nobody may ask any more what lies between them.
const DOUBT: f32 = 16.0;
/// The most values of a rule that one piece asks for beyond its ends, and all pieces of a picture
/// together; a rule may always ask for the last number.
const EACH: usize = 240;
const ALL: usize = 200_000;
const LEAST: usize = 500;
/// Farther outside than this no screen reaches, and larger numbers would lose their places.
const FARTHEST: f32 = 1e6;

/// Asks a rule for places on the screen.
struct Tracer<'a> {
    rule: &'a dyn Fn(f64) -> Option<[f32; 2]>,
    /// The size of the screen.
    size: [f32; 2],
    /// How often the rule may still be asked for the piece at hand.
    left: usize,
    /// How often it may still be asked for all pieces. What a smooth piece leaves is there for others.
    pot: usize,
    lines: Vec<Vec<[f32; 2]>>,
}

type Place = (f64, Option<[f32; 2]>);

impl Tracer<'_> {
    fn at(&mut self, t: f64) -> Place {
        self.left = self.left.saturating_sub(1);
        self.pot = self.pot.saturating_sub(1);
        let place = (self.rule)(t).filter(|p| p.iter().all(|v| !v.is_nan()));
        (t, place.map(|p| p.map(|v| v.clamp(-FARTHEST, FARTHEST))))
    }

    /// Whether both places are on the same side outside of the screen, where nothing is seen of
    /// what lies between them.
    fn hidden(&self, a: [f32; 2], b: [f32; 2]) -> bool {
        (0..2).any(|i| (a[i] < 0.0 && b[i] < 0.0) || (a[i] > self.size[i] && b[i] > self.size[i]))
    }

    fn put(&mut self, at: [f32; 2]) {
        match self.lines.last_mut() {
            Some(line) => line.push(at),
            None => self.lines.push(vec![at]),
        }
    }

    fn cut(&mut self) {
        if self.lines.last().is_none_or(|l| !l.is_empty()) {
            self.lines.push(Vec::new());
        }
    }

    /// Draws from `a`, which is drawn already, to `b`.
    fn go(&mut self, a: Place, b: Place, depth: usize) {
        let done = depth >= HALVED || self.left == 0 || self.pot == 0;
        match (a.1, b.1) {
            (None, None) => {}
            (Some(_), None) | (None, Some(_)) if !done => self.halve(a, b, depth),
            (Some(_), None) => self.cut(),
            (None, Some(b)) => {
                self.cut();
                self.put(b);
            }
            (Some(from), Some(to)) => {
                if self.hidden(from, to) {
                    self.put(to);
                } else if done {
                    // A piece that used up its own values is wild, not broken.
                    let most = match (self.pot, self.left) {
                        (0, _) => DOUBT,
                        (_, 0) => f32::INFINITY,
                        _ => JUMP,
                    };
                    if far(from, to) > most {
                        self.cut();
                    }
                    self.put(to);
                } else {
                    let middle = self.at(f64::midpoint(a.0, b.0));
                    let half = [0, 1].map(|i| f32::midpoint(from[i], to[i]));
                    let near =
                        |at: Place, there: [f32; 2]| at.1.is_some_and(|m| far(m, there) <= OFF);
                    // A jump exactly in the middle may have its value half way, so a long piece is
                    // looked at in one more place.
                    let straight = near(middle, half)
                        && (far(from, to) <= 2.0 * JUMP || {
                            let quarter = self.at(f64::midpoint(a.0, middle.0));
                            near(quarter, [0, 1].map(|i| f32::midpoint(from[i], half[i])))
                        });
                    if straight {
                        self.put(to);
                    } else {
                        self.go(a, middle, depth + 1);
                        self.go(middle, b, depth + 1);
                    }
                }
            }
        }
    }

    fn halve(&mut self, a: Place, b: Place, depth: usize) {
        let middle = self.at(f64::midpoint(a.0, b.0));
        self.go(a, middle, depth + 1);
        self.go(middle, b, depth + 1);
    }
}

fn far(a: [f32; 2], b: [f32; 2]) -> f32 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

/// The lines of a rule from one place of its parameter to another on a screen of `size`. `rule`
/// gives the place on the screen, or none; `share` of the work of a picture is for this rule.
pub(crate) fn trace(
    rule: &dyn Fn(f64) -> Option<[f32; 2]>,
    [from, to]: [f64; 2],
    size: [f32; 2],
    share: f64,
) -> Vec<Vec<[f32; 2]>> {
    let count = (f64::from(size[0].max(size[1])) / APART).clamp(8.0, 4000.0) as usize;
    let all = (ALL as f64 * share.clamp(0.0, 1.0)) as usize;
    let mut tracer = Tracer {
        rule,
        size,
        left: EACH,
        pot: all.saturating_sub(count).max(LEAST),
        lines: Vec::new(),
    };
    let place = |i: usize| {
        let along = i as f64 / count as f64;
        from * (1.0 - along) + to * along
    };
    let mut before = tracer.at(place(0));
    if let Some(at) = before.1 {
        tracer.put(at);
    }
    for i in 1..=count {
        let pot = tracer.pot;
        let next = tracer.at(place(i));
        // The ends of the pieces are asked for in any case.
        (tracer.left, tracer.pot) = (EACH, pot);
        tracer.go(before, next, 0);
        before = next;
    }
    // One point alone is no line.
    tracer.lines.retain(|l| l.len() > 1);
    tracer.lines
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lines of `f` from -10 to 10, 40 points to one.
    fn drawn(f: &dyn Fn(f64) -> f64) -> Vec<Vec<[f32; 2]>> {
        among(f, 800.0, 1.0)
    }

    /// The same on another width and with a share of the work.
    fn among(f: &dyn Fn(f64) -> f64, wide: f32, share: f64) -> Vec<Vec<[f32; 2]>> {
        let by = f64::from(wide) / 20.0;
        let rule = |x: f64| {
            let y = f(x);
            y.is_finite()
                .then_some([((x + 10.0) * by) as f32, (200.0 - y * 40.0) as f32])
        };
        trace(&rule, [-10.0, 10.0], [wide, 400.0], share)
    }

    #[test]
    fn a_smooth_rule_is_one_line_that_follows_it() {
        let lines = drawn(&f64::sin);
        assert_eq!(lines.len(), 1);
        for pair in lines[0].windows(2) {
            let middle = f32::midpoint(pair[0][0], pair[1][0]);
            let true_y = 200.0 - 40.0 * (f64::from(middle) / 40.0 - 10.0).sin();
            let drawn = f64::from(f32::midpoint(pair[0][1], pair[1][1]));
            assert!((true_y - drawn).abs() < 0.3, "{middle}: {true_y} {drawn}");
        }
        // A straight line needs no more than its first points.
        assert!(drawn(&|x| x)[0].len() <= 402);
    }

    #[test]
    fn a_pole_and_a_jump_part_the_line() {
        // Six poles between -10 and 10.
        assert_eq!(drawn(&f64::tan).len(), 7);
        assert_eq!(drawn(&|x| 1.0 / x).len(), 2);
        assert_eq!(drawn(&|x| 1.0 / (x - 0.013)).len(), 2);
        assert_eq!(drawn(&f64::signum).len(), 2);
        // Steep is no jump.
        assert_eq!(drawn(&|x| (30.0 * x).tanh()).len(), 1);
    }

    #[test]
    fn poles_and_jumps_are_found_beside_many_other_rules() {
        let sign = |x: f64| if x == 0.0 { 0.0 } else { x.signum() };
        for wide in [360.0, 800.0, 802.0, 1600.0] {
            for others in [1.0, 8.0, 20.0, 60.0] {
                let share = 1.0 / others;
                let lines = |f: &dyn Fn(f64) -> f64| among(f, wide, share).len();
                assert_eq!(lines(&f64::tan), 7, "{wide} {others}");
                // From -5 to 5 on the screen, and what lies above and below it.
                assert_eq!(lines(&f64::floor), 13, "{wide} {others}");
                assert_eq!(lines(&sign), 2, "{wide} {others}");
            }
        }
    }

    #[test]
    fn a_line_begins_where_the_rule_does() {
        let lines = drawn(&|x| (x - 0.513).sqrt());
        assert_eq!(lines.len(), 1);
        let first = lines[0][0];
        assert!((first[0] - 420.52).abs() < 0.1, "{first:?}");
        assert!((first[1] - 200.0).abs() < 1.0, "{first:?}");
    }

    #[test]
    fn a_wild_rule_ends() {
        let asked = std::cell::Cell::new(0_usize);
        let wild = |x: f64| {
            asked.set(asked.get() + 1);
            (1.0 / x).sin() * (1e6 * x).cos()
        };
        assert!(!drawn(&wild).is_empty());
        assert!(asked.get() <= ALL + 1000, "{}", asked.get());
        assert!(drawn(&|_| f64::NAN).is_empty());
    }
}
