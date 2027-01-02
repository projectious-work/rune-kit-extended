//! Arithmetic of TeX on sizes in units of 1/65536 pt, with the same rounding on every machine.

/// A size in units of 1/65536 pt.
pub(crate) type Scaled = i32;

/// One point.
pub(crate) const UNITY: Scaled = 65_536;
/// The largest size.
pub(crate) const MAX_DIMEN: Scaled = 0x3FFF_FFFF;
/// The largest whole number.
pub(crate) const INFINITY: i32 = 0x7FFF_FFFF;

/// A space that can grow and shrink.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Glue {
    pub width: Scaled,
    pub stretch: Scaled,
    pub shrink: Scaled,
    /// 0 for finite, 1 to 3 for `fil`, `fill` and `filll`.
    pub stretch_order: u8,
    /// As `stretch_order`.
    pub shrink_order: u8,
}

impl Glue {
    pub fn is_zero(&self) -> bool {
        self.width == 0 && self.stretch == 0 && self.shrink == 0
    }
}

/// A decimal fraction, given by its digits, in units of 1/65536.
pub(crate) fn round_decimals(digits: &[u8]) -> Scaled {
    let mut a = 0_i32;
    for d in digits.iter().rev() {
        a = (a + i32::from(*d) * 131_072) / 10;
    }
    (a + 1) / 2
}

/// The text of a size without its unit, short enough to read back as the same size.
pub(crate) fn scaled_text(size: Scaled) -> String {
    let mut out = String::new();
    let mut s = i64::from(size);
    if s < 0 {
        out.push('-');
        s = -s;
    }
    let unity = i64::from(UNITY);
    out.push_str(&(s / unity).to_string());
    out.push('.');
    s = 10 * (s % unity) + 5;
    let mut delta = 10;
    loop {
        if delta > unity {
            s += 0o100_000 - 50_000;
        }
        out.push(char::from(b'0' + u8::try_from(s / unity).unwrap_or(0)));
        s = 10 * (s % unity);
        delta *= 10;
        if s <= delta {
            return out;
        }
    }
}

/// `n * x + y`, or nothing if it is larger than `most`.
pub(crate) fn mult_and_add(n: i32, x: i32, y: i32, most: i32) -> Option<i32> {
    let value = i64::from(n) * i64::from(x) + i64::from(y);
    if value.abs() <= i64::from(most) {
        i32::try_from(value).ok()
    } else {
        None
    }
}

/// `x / n`, rounded towards zero, or nothing for a division by zero.
pub(crate) fn x_over_n(x: i32, n: i32) -> Option<i32> {
    i32::try_from(i64::from(x).checked_div(i64::from(n))?).ok()
}

/// `x * n / d`, rounded towards zero, with the rest; nothing if it is too large.
pub(crate) fn xn_over_d(x: Scaled, n: i32, d: i32) -> Option<(Scaled, i32)> {
    let product = i64::from(x) * i64::from(n);
    let quotient = product.checked_div(i64::from(d))?;
    if quotient.abs() >= 0x4000_0000 {
        return None;
    }
    let rest = product % i64::from(d);
    Some((i32::try_from(quotient).ok()?, i32::try_from(rest).ok()?))
}

/// `x / n`, rounded to the nearest number, as `\numexpr` divides.
pub(crate) fn round_quotient(x: i32, n: i32, most: i32) -> Option<i32> {
    round_fraction(x, 1, n, most)
}

/// `x * n / d`, rounded to the nearest number, as `\numexpr` scales.
pub(crate) fn round_fraction(x: i32, n: i32, d: i32, most: i32) -> Option<i32> {
    if d == 0 {
        return None;
    }
    let product = i64::from(x) * i64::from(n);
    let divisor = i64::from(d).abs();
    let size = (product.abs() + divisor / 2 + (divisor & 1)) / divisor;
    // Halves go away from zero; an odd divisor has none.
    let size = if 2 * (size * divisor - product.abs()) > divisor {
        size - 1
    } else {
        size
    };
    let value = if (product < 0) == (d < 0) {
        size
    } else {
        -size
    };
    if value.abs() > i64::from(most) {
        return None;
    }
    i32::try_from(value).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_read_back_as_themselves() {
        assert_eq!(scaled_text(UNITY), "1.0");
        assert_eq!(scaled_text(-UNITY / 2), "-0.5");
        assert_eq!(scaled_text(1), "0.00002");
        assert_eq!(scaled_text(MAX_DIMEN), "16383.99998");
        assert_eq!(round_decimals(&[3, 3, 3, 3, 3]), 21_845);
    }

    #[test]
    fn quotients_round_away_from_zero() {
        assert_eq!(round_quotient(7, 2, INFINITY), Some(4));
        assert_eq!(round_quotient(-7, 2, INFINITY), Some(-4));
        assert_eq!(round_quotient(7, 3, INFINITY), Some(2));
        assert_eq!(round_quotient(8, 3, INFINITY), Some(3));
        assert_eq!(round_quotient(8, 0, INFINITY), None);
        assert_eq!(round_fraction(1 << 30, 4, 8, INFINITY), Some(1 << 29));
    }
}
