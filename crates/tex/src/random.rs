//! Random numbers as METAFONT makes them, which pdfTeX took over: the same start gives the same
//! numbers, and so the same drawing. Written after `mf.web`.

const ONE: i64 = 1 << 28;
const HALF: i64 = 1 << 27;
const FOUR: i64 = 1 << 30;

pub(crate) struct Random {
    values: [i64; 55],
    place: usize,
}

/// `p * q / 2^28`, rounded.
fn take(p: i64, q: i64) -> i64 {
    let n = (p * q).abs();
    (p * q).signum() * ((n + HALF) >> 28)
}

/// `p / q * 2^28`, rounded.
fn make(p: i64, q: i64) -> i64 {
    let n = p.abs() << 29;
    p.signum() * ((n / q + 1) >> 1)
}

/// 2^27 times the logarithms of `2^k / (2^k - 1)`, from `k` = 1 on; later ones are halves.
const LOGS: [i64; 13] = [
    93_032_640, 38_612_034, 17_922_280, 8_662_214, 4_261_238, 2_113_709, 1_052_693, 525_315,
    262_400, 131_136, 65_552, 32_772, 16_385,
];

fn log_part(k: usize) -> i64 {
    match LOGS.get(k - 1) {
        Some(log) => *log,
        None if k < 28 => 1 << (27 - k),
        None => 1,
    }
}

/// 2^24 times the logarithm of `x / 2^16`, for a positive `x`.
fn log(mut x: i64) -> i64 {
    let mut y = 1_302_456_956 + 4 - 100;
    let mut z = 27_595 + 6_553_600;
    while x < FOUR {
        x *= 2;
        y -= 93_032_639;
        z -= 48_782;
    }
    y += z / 65_536;
    let mut k = 2;
    while x > FOUR + 4 && k < 40 {
        z = ((x - 1) >> k) + 1;
        while x < FOUR + z {
            z = (z + 1) / 2;
            k += 1;
        }
        y += log_part(k);
        x -= z;
    }
    y / 8
}

impl Random {
    pub fn new(seed: i32) -> Random {
        let mut j = i64::from(seed).abs();
        while j >= ONE {
            j /= 2;
        }
        let mut values = [0; 55];
        let mut k = 1;
        for i in 0..55 {
            let old = k;
            k = j - k;
            j = old;
            if k < 0 {
                k += ONE;
            }
            values[i * 21 % 55] = j;
        }
        let mut random = Random { values, place: 0 };
        for _ in 0..3 {
            random.renew();
        }
        random
    }

    fn renew(&mut self) {
        for k in 0..55 {
            let other = if k < 24 { k + 31 } else { k - 24 };
            let x = self.values[k] - self.values[other];
            self.values[k] = if x < 0 { x + ONE } else { x };
        }
        self.place = 54;
    }

    fn next(&mut self) -> i64 {
        if self.place == 0 {
            self.renew();
        } else {
            self.place -= 1;
        }
        self.values[self.place]
    }

    /// A number from 0 to `n` without `n`.
    pub fn uniform(&mut self, n: i32) -> i32 {
        let size = i64::from(n).abs();
        let y = take(size, self.next());
        let y = if y == size { 0 } else { y };
        i32::try_from(y * i64::from(n).signum()).unwrap_or(0)
    }

    /// A number around 0, where 65536 is the usual distance.
    pub fn normal(&mut self) -> i32 {
        loop {
            let (x, u) = loop {
                let x = take(112_429, self.next() - HALF);
                let u = self.next();
                if x.abs() < u {
                    break (x, u);
                }
            };
            let x = make(x, u);
            if 1024 * (139_548_960 - log(u)) >= x * x {
                return i32::try_from(x).unwrap_or(0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gives_the_numbers_of_pdftex() {
        let mut random = Random::new(1);
        let uniform = [100, 65_536, 2_000_000_000, -777].map(|n| random.uniform(n));
        assert_eq!(uniform, [71, 6305, 1_084_408_827, -450]);
        let normal = [0; 4].map(|_| random.normal());
        assert_eq!(normal, [11_215, 44_619, 31_254, 25_018]);
        assert_eq!(random.uniform(1_000_000), 612_353);
    }
}
