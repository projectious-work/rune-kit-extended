//! `Digest`, a short number for a whole state.

/// Collects a state into one number, so that two runs can be compared step by step. It finds
/// differences by accident; it is no protection against someone who makes them on purpose.
#[derive(Clone, Debug)]
pub struct Digest(u64);

const START: u64 = 0xcbf2_9ce4_8422_2325;
const PRIME: u64 = 0x0000_0100_0000_01b3;

impl Default for Digest {
    fn default() -> Self {
        Digest(START)
    }
}

impl Digest {
    /// Adds bytes (*FNV-1a*).
    pub fn bytes(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.0 = (self.0 ^ u64::from(*byte)).wrapping_mul(PRIME);
        }
    }

    /// Adds a whole number.
    pub fn u64(&mut self, value: u64) {
        self.bytes(&value.to_le_bytes());
    }

    /// Adds a number by its bits, so that the smallest difference counts.
    pub fn f64(&mut self, value: f64) {
        self.u64(value.to_bits());
    }

    /// Adds a text with its length, so that `"ab", "c"` differs from `"a", "bc"`.
    pub fn text(&mut self, value: &str) {
        self.u64(value.len() as u64);
        self.bytes(value.as_bytes());
    }

    /// The number so far.
    pub fn value(&self) -> u64 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::Digest;

    fn of(f: impl Fn(&mut Digest)) -> u64 {
        let mut d = Digest::default();
        f(&mut d);
        d.value()
    }

    #[test]
    fn hds022_small_differences_and_borders_count() {
        // The published value of FNV-1a for "a".
        assert_eq!(of(|d| d.bytes(b"a")), 0xaf63_dc4c_8601_ec8c);
        assert_ne!(of(|d| d.f64(0.1 + 0.2)), of(|d| d.f64(0.3)));
        let split = |a: &str, b: &str| {
            of(|d| {
                d.text(a);
                d.text(b);
            })
        };
        assert_ne!(split("ab", "c"), split("a", "bc"));
    }
}
