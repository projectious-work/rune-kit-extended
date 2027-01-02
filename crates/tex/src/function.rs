//! Functions of PDF files, which give colours.

use crate::canvas::Objects;
use crate::filter::whole;
use crate::pdf_file::{Dict, Reader, Value};
use crate::work;

/// How deep functions may lie in each other.
const NESTED: usize = 6;
/// The most commands that one value may take, and the most numbers at a time.
const MOST_STEPS: usize = 100_000;
const MOST_NUMBERS: usize = 200;

pub(crate) struct Function {
    kind: Kind,
    domain: Vec<f64>,
    range: Vec<f64>,
}

enum Kind {
    Power {
        from: Vec<f64>,
        to: Vec<f64>,
        power: f64,
    },
    Parts {
        list: Vec<Function>,
        bounds: Vec<f64>,
        encode: Vec<f64>,
    },
    /// Values at equal distances, with how many there are in each direction.
    Samples {
        sizes: Vec<usize>,
        encode: Vec<f64>,
        values: Vec<f64>,
        parts: usize,
    },
    Program(Vec<Op>),
}

enum Op {
    Number(f64),
    Word(String),
    /// What is done if the number before is not 0, and otherwise.
    If(Vec<Op>, Vec<Op>),
}

fn between(a: f64, b: f64, t: f64) -> f64 {
    a + t * (b - a)
}

fn share(x: f64, low: f64, high: f64) -> f64 {
    if high > low {
        (x - low) / (high - low)
    } else {
        0.0
    }
}

impl Function {
    pub fn read(value: &Value, objects: &dyn Objects) -> Option<Function> {
        Function::read_deep(value, objects, 0)
    }

    fn read_deep(value: &Value, objects: &dyn Objects, deep: usize) -> Option<Function> {
        if deep > NESTED {
            return None;
        }
        let number = if let Value::Ref(n) = value { *n } else { 0 };
        let value = objects.followed(value)?;
        let dict = value.dict()?;
        let numbers = |name: &str| objects.entry(dict, name).and_then(|v| v.numbers());
        let kind = objects.entry(dict, "FunctionType")?.number()?;
        let domain = numbers("Domain").filter(|d| d.len() >= 2);
        let domain = domain.unwrap_or(vec![0.0, 1.0]);
        let range = numbers("Range").unwrap_or_default();
        let kind = if kind == 2.0 {
            Kind::Power {
                from: numbers("C0").unwrap_or(vec![0.0]),
                to: numbers("C1").unwrap_or(vec![1.0]),
                power: objects.entry(dict, "N")?.number()?,
            }
        } else if kind == 3.0 {
            let Value::Array(list) = objects.entry(dict, "Functions")? else {
                return None;
            };
            let list: Option<Vec<Function>> = list
                .iter()
                .take(256)
                .map(|f| Function::read_deep(f, objects, deep + 1))
                .collect();
            Kind::Parts {
                list: list?,
                bounds: numbers("Bounds")?,
                encode: numbers("Encode")?,
            }
        } else if kind == 0.0 {
            samples(dict, &domain, &range, &objects.data(number)?, objects)?
        } else if kind == 4.0 {
            let data = objects.data(number)?;
            let mut reader = Reader::new(&data, 0);
            if reader.next()? != Value::Word("{".to_string()) {
                return None;
            }
            Kind::Program(program(&mut reader, 0)?)
        } else {
            return None;
        };
        Some(Function {
            kind,
            domain,
            range,
        })
    }

    /// The value at a place.
    pub fn at(&self, place: &[f64]) -> Vec<f64> {
        let limited = |(i, x): (usize, &f64)| {
            let low = self.domain.get(2 * i).copied().unwrap_or(f64::MIN);
            let high = self.domain.get(2 * i + 1).copied().unwrap_or(f64::MAX);
            x.min(high).max(low)
        };
        let place: Vec<f64> = place.iter().enumerate().map(limited).collect();
        let x = place.first().copied().unwrap_or(0.0);
        let mut out = match &self.kind {
            Kind::Power { from, to, power } => {
                let t = x.max(0.0).powf(*power);
                from.iter()
                    .zip(to)
                    .map(|(a, b)| between(*a, *b, t))
                    .collect()
            }
            Kind::Parts {
                list,
                bounds,
                encode,
            } => {
                let i = bounds.iter().take_while(|b| x >= **b).count();
                let i = i.min(list.len().saturating_sub(1));
                let low = if i == 0 {
                    self.domain[0]
                } else {
                    bounds[i - 1]
                };
                let high = bounds.get(i).copied().unwrap_or(self.domain[1]);
                let a = encode.get(2 * i).copied().unwrap_or(0.0);
                let b = encode.get(2 * i + 1).copied().unwrap_or(1.0);
                let x = between(a, b, share(x, low, high));
                list.get(i).map_or(Vec::new(), |f| f.at(&[x]))
            }
            Kind::Samples {
                sizes,
                encode,
                values,
                parts,
            } => self.sampled(&place, sizes, encode, values, *parts),
            Kind::Program(ops) => {
                let mut stack = place;
                let mut steps = 0;
                let _ = run(ops, &mut stack, &mut steps);
                let keep = self.range.len() / 2;
                stack.split_off(stack.len().saturating_sub(keep))
            }
        };
        for (v, r) in out.iter_mut().zip(self.range.as_chunks::<2>().0) {
            *v = v.min(r[1]).max(r[0]);
        }
        out
    }

    /// A value between the samples around a place.
    fn sampled(
        &self,
        place: &[f64],
        sizes: &[usize],
        encode: &[f64],
        values: &[f64],
        parts: usize,
    ) -> Vec<f64> {
        let mut out = vec![0.0; parts];
        let mut steps = Vec::new();
        for (i, size) in sizes.iter().enumerate() {
            let x = place.get(i).copied().unwrap_or(0.0);
            let last = (size - 1) as f64;
            let t = share(x, self.domain[2 * i], self.domain[2 * i + 1]);
            let low = encode.get(2 * i).copied().unwrap_or(0.0);
            let high = encode.get(2 * i + 1).copied().unwrap_or(last);
            steps.push(between(low, high, t).max(0.0).min(last));
        }
        for corner in 0..1_usize << sizes.len() {
            let (mut weight, mut index, mut row) = (1.0, 0, 1);
            for (i, size) in sizes.iter().enumerate() {
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "it lies between 0 and the number of samples"
                )]
                let low = steps[i].floor() as usize;
                let part = steps[i].fract();
                let upper = corner >> i & 1;
                weight *= if upper == 1 { part } else { 1.0 - part };
                index += (low + upper).min(size - 1) * row;
                row *= size;
            }
            if weight > 0.0 {
                for (i, v) in out.iter_mut().enumerate() {
                    *v += weight * values.get(index * parts + i).copied().unwrap_or(0.0);
                }
            }
        }
        out
    }

    /// The places where the values have to be known so that straight steps between them do.
    pub fn stops(&self, domain: [f64; 2], out: &mut Vec<f64>) {
        let straight = |f: &Function| matches!(&f.kind, Kind::Power { power, .. } if *power == 1.0);
        match &self.kind {
            _ if straight(self) => {}
            Kind::Parts { bounds, list, .. } => {
                out.extend(bounds);
                if !list.iter().all(straight) {
                    even(domain, out);
                }
            }
            _ => even(domain, out),
        }
    }
}

fn even(domain: [f64; 2], out: &mut Vec<f64>) {
    for i in 1..32 {
        out.push(between(domain[0], domain[1], f64::from(i) / 32.0));
    }
}

fn samples(
    dict: &Dict,
    domain: &[f64],
    range: &[f64],
    data: &[u8],
    objects: &dyn Objects,
) -> Option<Kind> {
    let numbers = |name: &str| objects.entry(dict, name).and_then(|v| v.numbers());
    let inputs = domain.len() / 2;
    let parts = range.len() / 2;
    let sizes = numbers("Size")?;
    let sizes: Option<Vec<usize>> = sizes
        .iter()
        .map(|n| {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "it is compared first"
            )]
            (1.0..=65_536.0).contains(n).then_some(*n as usize)
        })
        .collect();
    let sizes = sizes?;
    let count = sizes.iter().try_fold(parts, |n, s| n.checked_mul(*s))?;
    if parts == 0 || sizes.len() != inputs || inputs > 4 || count > 4_000_000 {
        return None;
    }
    let decode = numbers("Decode").unwrap_or(range.to_vec());
    let bits = whole(dict, "BitsPerSample").filter(|b| (1..=32).contains(b))?;
    let most = (1_u64 << bits) as f64 - 1.0;
    let mut reader = BitReader::new(data);
    let mut values = Vec::with_capacity(count);
    for i in 0..count {
        let n = f64::from(reader.take(bits).unwrap_or(0)) / most;
        let low = decode.get(2 * (i % parts)).copied().unwrap_or(0.0);
        let high = decode.get(2 * (i % parts) + 1).copied().unwrap_or(1.0);
        values.push(between(low, high, n));
    }
    Some(Kind::Samples {
        sizes,
        encode: numbers("Encode").unwrap_or_default(),
        values,
        parts,
    })
}

/// Reads numbers of a few bits, the highest first.
pub(crate) struct BitReader<'a> {
    data: &'a [u8],
    at: usize,
    left: usize,
}

impl BitReader<'_> {
    pub fn new(data: &[u8]) -> BitReader<'_> {
        BitReader {
            data,
            at: 0,
            left: 8,
        }
    }

    pub fn take(&mut self, count: usize) -> Option<u32> {
        let mut out = 0_u64;
        let mut count = count.min(32);
        while count > 0 {
            let b = u64::from(*self.data.get(self.at)?);
            let part = count.min(self.left);
            let bits = b >> (self.left - part) & ((1 << part) - 1);
            out = out << part | bits;
            count -= part;
            self.left -= part;
            if self.left == 0 {
                self.left = 8;
                self.at += 1;
            }
        }
        u32::try_from(out).ok()
    }

    /// Goes to the next whole byte.
    pub fn align(&mut self) {
        if self.left < 8 {
            self.left = 8;
            self.at += 1;
        }
    }
}

fn program(reader: &mut Reader, deep: usize) -> Option<Vec<Op>> {
    if deep > 30 {
        return None;
    }
    let mut out = Vec::new();
    let mut blocks: Vec<Vec<Op>> = Vec::new();
    loop {
        match reader.next()? {
            Value::Number(n) => out.push(Op::Number(n)),
            Value::Word(w) => match w.as_str() {
                "{" => blocks.push(program(reader, deep + 1)?),
                "}" => return Some(out),
                "if" => out.push(Op::If(blocks.pop()?, Vec::new())),
                "ifelse" => {
                    let other = blocks.pop()?;
                    out.push(Op::If(blocks.pop()?, other));
                }
                _ => out.push(Op::Word(w)),
            },
            // `3 0 R` cannot stand here.
            _ => return None,
        }
    }
}

/// Carries out a small program in the language of PostScript; truth is 1 and 0.
fn run(ops: &[Op], stack: &mut Vec<f64>, steps: &mut usize) -> Option<()> {
    for op in ops {
        *steps += 1;
        if steps.is_multiple_of(10) {
            work::spend(1);
        }
        if *steps > MOST_STEPS || work::is_spent() || stack.len() > MOST_NUMBERS {
            return None;
        }
        match op {
            Op::Number(n) => stack.push(*n),
            Op::If(yes, no) => {
                let part = if stack.pop()? == 0.0 { no } else { yes };
                run(part, stack, steps)?;
            }
            Op::Word(w) => word(w, stack)?,
        }
    }
    Some(())
}

fn word(word: &str, stack: &mut Vec<f64>) -> Option<()> {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a cast gives the nearest number"
    )]
    let int = |n: f64| n as i64;
    let truth = |b: bool| if b { 1.0 } else { 0.0 };
    let one: Option<fn(f64) -> f64> = match word {
        "abs" => Some(f64::abs),
        "ceiling" => Some(f64::ceil),
        "floor" => Some(f64::floor),
        "round" => Some(|n| (n + 0.5).floor()),
        "truncate" | "cvi" => Some(f64::trunc),
        "cvr" => Some(|n| n),
        "neg" => Some(|n| -n),
        "sqrt" => Some(|n| n.max(0.0).sqrt()),
        "sin" => Some(|n| n.to_radians().sin()),
        "cos" => Some(|n| n.to_radians().cos()),
        "ln" => Some(f64::ln),
        "log" => Some(f64::log10),
        // Truth is a number here; a whole number turned round is hardly ever wanted.
        "not" => Some(|n| if n == 0.0 { 1.0 } else { 0.0 }),
        _ => None,
    };
    if let Some(f) = one {
        let n = stack.pop()?;
        stack.push(f(n));
        return Some(());
    }
    match word {
        "true" => stack.push(1.0),
        "false" => stack.push(0.0),
        "pop" => {
            stack.pop()?;
        }
        "dup" => stack.push(*stack.last()?),
        "exch" => {
            let (b, a) = (stack.pop()?, stack.pop()?);
            stack.extend([b, a]);
        }
        "copy" => {
            let n = usize::try_from(int(stack.pop()?)).ok()?;
            let from = stack.len().checked_sub(n)?;
            stack.extend_from_within(from..);
        }
        "index" => {
            let n = usize::try_from(int(stack.pop()?)).ok()?;
            let at = stack.len().checked_sub(n)?.checked_sub(1)?;
            stack.push(stack[at]);
        }
        "roll" => {
            let (by, n) = (int(stack.pop()?), int(stack.pop()?));
            let n = usize::try_from(n).ok()?;
            let from = stack.len().checked_sub(n)?;
            if n > 0 {
                let by = by.rem_euclid(i64::try_from(n).ok()?);
                stack[from..].rotate_right(usize::try_from(by).ok()?);
            }
        }
        _ => {
            let (b, a) = (stack.pop()?, stack.pop()?);
            stack.push(match word {
                "add" => a + b,
                "sub" => a - b,
                "mul" => a * b,
                "div" => a / b,
                "idiv" => (a / b).trunc(),
                "mod" => a % b,
                "exp" => a.powf(b),
                "atan" => a.atan2(b).to_degrees().rem_euclid(360.0),
                "eq" => truth(a == b),
                "ne" => truth(a != b),
                "gt" => truth(a > b),
                "ge" => truth(a >= b),
                "lt" => truth(a < b),
                "le" => truth(a <= b),
                "and" => (int(a) & int(b)) as f64,
                "or" => (int(a) | int(b)) as f64,
                "xor" => (int(a) ^ int(b)) as f64,
                "bitshift" => {
                    let by = u32::try_from(int(b).unsigned_abs()).ok()?;
                    let n = int(a);
                    (if b >= 0.0 {
                        n.checked_shl(by)
                    } else {
                        n.checked_shr(by)
                    })? as f64
                }
                _ => return None,
            });
        }
    }
    let good = stack.last().is_none_or(|n| n.is_finite());
    if !good {
        *stack.last_mut()? = 0.0;
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pdf_file::read_dict;

    struct One(&'static str, Vec<u8>);
    impl Objects for One {
        fn value(&self, _: i32) -> Option<Value> {
            Some(Value::Dict(read_dict(self.0)))
        }
        fn data(&self, _: i32) -> Option<Vec<u8>> {
            Some(self.1.clone())
        }
    }

    fn value(dict: &'static str, data: &[u8], at: &[f64]) -> Vec<f64> {
        let objects = One(dict, data.to_vec());
        Function::read(&Value::Ref(1), &objects).unwrap().at(at)
    }

    #[test]
    fn programs_calculate() {
        let dict = "/FunctionType 4/Domain[-10 10 -10 10]/Range[0 1 0 100]";
        let run = |text: &str| value(dict, text.as_bytes(), &[3.0, 4.0]);
        assert_eq!(run("{ 2 copy mul 3 1 roll add 7 eq exch }"), [1.0, 12.0]);
        assert_eq!(run("{ lt { 0.5 } { 0.25 } ifelse 9 }"), [0.5, 9.0]);
        assert_eq!(run("{ pop pop 0 1 1 atan }"), [0.0, 45.0]);
    }

    #[test]
    fn samples_are_mixed() {
        let dict = "/FunctionType 0/Domain[0 1 0 1]/Range[0 1]/Size[2 2]/BitsPerSample 8";
        let at = |x, y| value(dict, &[0, 255, 0, 255], &[x, y])[0];
        assert!((at(0.25, 0.5) - 0.25).abs() < 1e-9);
        assert!((at(1.0, 0.0) - 1.0).abs() < 1e-9);
    }
}
