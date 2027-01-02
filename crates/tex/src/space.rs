//! The colour systems of PDF files. All colours become red, green and blue.

use crate::canvas::Objects;
use crate::function::Function;
use crate::pdf_file::{Dict, Value};
use std::rc::Rc;

const NESTED: usize = 6;

pub(crate) type Color = [f32; 3];

/// How the numbers of a colour are meant.
#[derive(Clone)]
pub(crate) enum Space {
    /// Grey, red-green-blue or the four inks, by how many numbers there are.
    Plain(usize),
    /// Lightness and two colour axes with their limits. Colours are seen under their own white.
    Lab([f64; 4]),
    /// A number into a table of colours.
    Table(Rc<Vec<Color>>),
    /// Inks of their own with a function that gives a usual colour.
    Inks(usize, Rc<(Function, Space)>),
}

/// A colour from its numbers by how many there are.
pub(crate) fn rgb(parts: &[f64]) -> Option<Color> {
    #[expect(clippy::cast_possible_truncation, reason = "colours are from 0 to 1")]
    let part = |n: f64| n.clamp(0.0, 1.0) as f32;
    Some(match parts {
        [g] => [part(*g); 3],
        [r, g, b] => [part(*r), part(*g), part(*b)],
        [c, m, y, k] => of_inks([*c, *m, *y, *k].map(|n| n.clamp(0.0, 1.0))),
        _ => return None,
    })
}

/// Printed inks as they look on paper: a mix of the colours that whole areas of them have alone
/// and on each other (H. Neugebauer, 1937). Black darkens all of them.
fn of_inks([c, m, y, k]: [f64; 4]) -> Color {
    // Paper, cyan, magenta, both, and the same with yellow.
    const AREAS: [[f64; 3]; 8] = [
        [255.0, 255.0, 255.0],
        [0.0, 174.0, 239.0],
        [236.0, 0.0, 140.0],
        [46.0, 49.0, 146.0],
        [255.0, 242.0, 0.0],
        [0.0, 166.0, 81.0],
        [237.0, 28.0, 36.0],
        [54.0, 54.0, 57.0],
    ];
    let mut out = [0.0; 3];
    for (i, area) in AREAS.iter().enumerate() {
        let share = |ink: f64, bit: usize| if i >> bit & 1 == 1 { ink } else { 1.0 - ink };
        let weight = share(c, 0) * share(m, 1) * share(y, 2) * (1.0 - k) / 255.0;
        for (o, a) in out.iter_mut().zip(area) {
            *o += weight * a;
        }
    }
    #[expect(clippy::cast_possible_truncation, reason = "colours are from 0 to 1")]
    out.map(|n| n as f32)
}

impl Space {
    /// A space by its value in a drawing; `resources` know the names.
    pub fn read(value: &Value, resources: &Dict, objects: &dyn Objects) -> Option<Space> {
        Space::read_deep(value, resources, objects, 0)
    }

    fn read_deep(
        value: &Value,
        resources: &Dict,
        objects: &dyn Objects,
        deep: usize,
    ) -> Option<Space> {
        if deep > NESTED {
            return None;
        }
        match objects.followed(value)? {
            Value::Name(name) => match name.as_str() {
                "DeviceGray" | "CalGray" | "G" => Some(Space::Plain(1)),
                "DeviceRGB" | "CalRGB" | "RGB" => Some(Space::Plain(3)),
                "DeviceCMYK" | "CMYK" => Some(Space::Plain(4)),
                "Pattern" => None,
                _ => {
                    let list = objects.entry(resources, "ColorSpace")?;
                    let value = list.dict()?.get(&name)?;
                    // A name that stands for itself ends at the depth.
                    Space::read_deep(value, resources, objects, deep + 1)
                }
            },
            Value::Array(list) => Space::of_list(&list, resources, objects, deep),
            _ => None,
        }
    }

    fn of_list(
        list: &[Value],
        resources: &Dict,
        objects: &dyn Objects,
        deep: usize,
    ) -> Option<Space> {
        let first = objects.followed(list.first()?)?;
        let other = |i: usize| Space::read_deep(list.get(i)?, resources, objects, deep + 1);
        let settings = || objects.followed(list.get(1)?);
        match first.name()? {
            "ICCBased" => {
                let settings = settings()?;
                let count = objects.entry(settings.dict()?, "N")?.number()?;
                let counts = [1_usize, 3, 4].into_iter();
                counts.map(Space::Plain).find(|s| s.parts() as f64 == count)
            }
            "Lab" => {
                let settings = settings()?;
                let dict = settings.dict()?;
                let range = objects.entry(dict, "Range").and_then(|v| v.numbers());
                let range = range.and_then(|r| r.try_into().ok());
                Some(Space::Lab(range.unwrap_or([-100.0, 100.0, -100.0, 100.0])))
            }
            "Indexed" | "I" => {
                let base = other(1)?;
                let bytes = match list.get(3)? {
                    Value::Ref(n) => match objects.value(*n)? {
                        Value::Text(bytes) => bytes,
                        _ => objects.data(*n)?,
                    },
                    Value::Text(bytes) => bytes.clone(),
                    _ => return None,
                };
                let parts = base.parts();
                let colors = bytes.chunks_exact(parts).take(4096);
                let colors = colors.map(|c| {
                    let limits = base.limits(8);
                    let scaled =
                        |(b, l): (&u8, &[f64; 2])| l[0] + f64::from(*b) / 255.0 * (l[1] - l[0]);
                    let c: Vec<f64> = c.iter().zip(&limits).map(scaled).collect();
                    base.color(&c).unwrap_or_default()
                });
                Some(Space::Table(Rc::new(colors.collect())))
            }
            "Separation" | "DeviceN" => {
                let count = match objects.followed(list.get(1)?)? {
                    Value::Array(names) => names.len(),
                    _ => 1,
                };
                let base = other(2)?;
                let function = Function::read(list.get(3)?, objects)?;
                (1..=32).contains(&count).then_some(())?;
                Some(Space::Inks(count, Rc::new((function, base))))
            }
            "Pattern" => other(1),
            _ => Space::read_deep(&first, resources, objects, deep + 1),
        }
    }

    /// How many numbers a colour has.
    pub fn parts(&self) -> usize {
        match self {
            Space::Plain(n) | Space::Inks(n, _) => *n,
            Space::Lab(_) => 3,
            Space::Table(_) => 1,
        }
    }

    /// The lowest and highest number of each part, for pictures with so many bits.
    pub fn limits(&self, bits: usize) -> Vec<[f64; 2]> {
        match self {
            Space::Lab([a, b, c, d]) => vec![[0.0, 100.0], [*a, *b], [*c, *d]],
            Space::Table(_) => vec![[0.0, (1_u64 << bits.min(32)) as f64 - 1.0]],
            _ => vec![[0.0, 1.0]; self.parts()],
        }
    }

    /// The colour before one is chosen.
    pub fn first(&self) -> Color {
        let whole = match self {
            Space::Plain(4) => return [0.0; 3],
            Space::Inks(..) => 1.0,
            _ => 0.0,
        };
        self.color(&vec![whole; self.parts()]).unwrap_or_default()
    }

    pub fn color(&self, parts: &[f64]) -> Option<Color> {
        if parts.len() != self.parts() {
            return None;
        }
        match self {
            Space::Plain(_) => rgb(parts),
            Space::Lab(_) => Some(of_lab(parts)),
            Space::Table(colors) => {
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "a cast gives the nearest number"
                )]
                let i = parts[0].round() as usize;
                colors.get(i).or(colors.last()).copied()
            }
            Space::Inks(_, way) => way.1.color(&way.0.at(parts)),
        }
    }
}

fn of_lab(parts: &[f64]) -> Color {
    let m = (parts[0] + 16.0) / 116.0;
    let back = |t: f64| {
        if t >= 6.0 / 29.0 {
            t * t * t
        } else {
            108.0 / 841.0 * (t - 4.0 / 29.0)
        }
    };
    let x = 0.9505 * back(m + parts[1] / 500.0);
    let y = back(m);
    let z = 1.089 * back(m - parts[2] / 200.0);
    let light = [
        3.2406 * x - 1.5372 * y - 0.4986 * z,
        -0.9689 * x + 1.8758 * y + 0.0415 * z,
        0.0557 * x - 0.2040 * y + 1.0570 * z,
    ];
    light.map(|n| {
        let n = n.clamp(0.0, 1.0);
        let n = if n <= 0.003_130_8 {
            12.92 * n
        } else {
            1.055 * n.powf(1.0 / 2.4) - 0.055
        };
        #[expect(clippy::cast_possible_truncation, reason = "it is from 0 to 1")]
        (n as f32)
    })
}
