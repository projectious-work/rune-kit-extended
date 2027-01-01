//! Places relative to a parent, and matrices for where something is in the world.
//!
//! Only additions, multiplications, divisions and square roots are used, which IEEE 754 fixes to the
//! bit; sine and arc tangent come from `libm`, which is the same code everywhere.

use super::MAX_NUMBER;
use crate::{Digest, SimError};

/// Where a node is, relative to its parent, in two dimensions.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Place2 {
    /// Its origin.
    pub at: [f32; 2],
    /// Its turn in radians, counterclockwise.
    pub turn: f32,
    /// How much larger it is along its own axes.
    pub scale: [f32; 2],
}

/// Where a node is, relative to its parent, in three dimensions.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Place3 {
    /// Its origin.
    pub at: [f32; 3],
    /// Its turn as a quaternion `[x, y, z, w]`.
    pub turn: [f32; 4],
    /// How much larger it is along its own axes.
    pub scale: [f32; 3],
}

/// Where something is in the world: its x axis, its y axis and its origin.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(transparent)]
pub struct Matrix2(pub [[f32; 2]; 3]);

/// Where something is in the world: its x, y and z axis and its origin.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(transparent)]
pub struct Matrix3(pub [[f32; 3]; 4]);

mod sealed {
    pub trait Sealed {}
    impl Sealed for super::Place2 {}
    impl Sealed for super::Place3 {}
}

/// A kind of place: [`Place2`] or [`Place3`]. Nobody else can implement it.
pub trait Placing:
    sealed::Sealed + Copy + Default + std::fmt::Debug + PartialEq + Send + Sync + 'static
{
    /// A point or a direction.
    type Point: Copy + std::fmt::Debug + PartialEq + Send + Sync;
    /// A turn.
    type Turn: Copy + std::fmt::Debug + PartialEq + Send + Sync;
    /// Where something is in the world.
    type Matrix: Copy + std::fmt::Debug + PartialEq + Send + Sync;

    /// The matrix that changes nothing.
    const WHOLE: Self::Matrix;
    /// The matrix that makes everything vanish.
    const NOTHING: Self::Matrix;

    /// This place at another point.
    fn at(self, at: Self::Point) -> Self;
    /// This place with another turn.
    fn turned(self, turn: Self::Turn) -> Self;
    /// This place with another size along each axis.
    fn scaled(self, scale: Self::Point) -> Self;
    /// This place with the size of another.
    fn with_size_of(self, other: &Self) -> Self;
    /// The same place with a turn of full length, or the reason why it is none.
    fn checked(self) -> Result<Self, SimError>;
    /// The matrix from the coordinates of a node to those of its parent.
    fn matrix(&self) -> Self::Matrix;
    /// The matrix of something at `inner` of something at `outer`.
    fn join(outer: &Self::Matrix, inner: &Self::Matrix) -> Self::Matrix;
    /// The matrix that leads back, if no axis has the length zero.
    fn inverse(matrix: &Self::Matrix) -> Option<Self::Matrix>;
    /// The place that comes nearest to a matrix. It is exact unless the matrix is skewed, which happens if a
    /// turned node has a parent of unequal size along its axes.
    fn nearest(matrix: &Self::Matrix) -> Self;
    /// Whether all numbers of a matrix are finite.
    fn is_finite(matrix: &Self::Matrix) -> bool;
    /// A matrix on the way from one to another, from 0 to 1. Turns keep their size on the way.
    fn between(from: &Self::Matrix, to: &Self::Matrix, part: f32) -> Self::Matrix;
    /// Adds the place to a digest.
    fn digest(&self, digest: &mut Digest);
}

fn dot<const N: usize>(a: [f32; N], b: [f32; N]) -> f32 {
    a.into_iter().zip(b).fold(0.0, |sum, (a, b)| sum + a * b)
}

fn times<const N: usize>(a: [f32; N], by: f32) -> [f32; N] {
    a.map(|n| n * by)
}

fn plus<const N: usize>(a: [f32; N], b: [f32; N]) -> [f32; N] {
    std::array::from_fn(|i| a[i] + b[i])
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn length<const N: usize>(a: [f32; N]) -> f32 {
    dot(a, a).sqrt()
}

/// The direction of `a`, or `other` if it has none.
fn direction<const N: usize>(a: [f32; N], other: [f32; N]) -> [f32; N] {
    let length = length(a);
    if length > 1.0e-12 {
        times(a, 1.0 / length)
    } else {
        other
    }
}

fn check(numbers: &[f32]) -> Result<(), SimError> {
    let fits = numbers.iter().all(|n| n.abs() <= MAX_NUMBER);
    fits.then_some(())
        .ok_or(SimError::InvalidNumber { what: "place" })
}

/// A column between two others: its direction turns, and its length goes evenly.
fn column<const N: usize>(from: [f32; N], to: [f32; N], part: f32) -> [f32; N] {
    let mixed = plus(times(from, 1.0 - part), times(to, part));
    let wanted = length(from) * (1.0 - part) + length(to) * part;
    let have = length(mixed);
    if have > wanted * 1.0e-3 {
        times(mixed, wanted / have)
    } else {
        // Half a turn has no middle.
        to
    }
}

fn add_all(numbers: &[f32], digest: &mut Digest) {
    for number in numbers {
        digest.f64(f64::from(*number));
    }
}

impl Default for Place2 {
    fn default() -> Self {
        Place2 {
            at: [0.0; 2],
            turn: 0.0,
            scale: [1.0; 2],
        }
    }
}

impl Default for Place3 {
    fn default() -> Self {
        Place3 {
            at: [0.0; 3],
            turn: [0.0, 0.0, 0.0, 1.0],
            scale: [1.0; 3],
        }
    }
}

impl Matrix2 {
    /// Where the origin is.
    pub fn origin(&self) -> [f32; 2] {
        self.0[2]
    }

    /// Where a point of the node is in the world.
    pub fn point(&self, at: [f32; 2]) -> [f32; 2] {
        plus(self.direction(at), self.0[2])
    }

    /// A direction of the node in the world.
    pub fn direction(&self, d: [f32; 2]) -> [f32; 2] {
        plus(times(self.0[0], d[0]), times(self.0[1], d[1]))
    }
}

impl Matrix3 {
    /// Where the origin is.
    pub fn origin(&self) -> [f32; 3] {
        self.0[3]
    }

    /// Where a point of the node is in the world.
    pub fn point(&self, at: [f32; 3]) -> [f32; 3] {
        plus(self.direction(at), self.0[3])
    }

    /// A direction of the node in the world.
    pub fn direction(&self, d: [f32; 3]) -> [f32; 3] {
        let [x, y, z, _] = self.0;
        plus(plus(times(x, d[0]), times(y, d[1])), times(z, d[2]))
    }
}

impl Placing for Place2 {
    type Point = [f32; 2];
    type Turn = f32;
    type Matrix = Matrix2;

    const WHOLE: Matrix2 = Matrix2([[1.0, 0.0], [0.0, 1.0], [0.0; 2]]);
    const NOTHING: Matrix2 = Matrix2([[0.0; 2]; 3]);

    fn at(self, at: [f32; 2]) -> Self {
        Place2 { at, ..self }
    }

    fn turned(self, turn: f32) -> Self {
        Place2 { turn, ..self }
    }

    fn scaled(self, scale: [f32; 2]) -> Self {
        Place2 { scale, ..self }
    }

    fn with_size_of(self, other: &Self) -> Self {
        self.scaled(other.scale)
    }

    fn checked(self) -> Result<Self, SimError> {
        check(&self.at)?;
        check(&[self.turn])?;
        check(&self.scale)?;
        Ok(self)
    }

    fn matrix(&self) -> Matrix2 {
        let (sin, cos) = libm::sincosf(self.turn);
        let [x, y] = self.scale;
        Matrix2([[cos * x, sin * x], [-sin * y, cos * y], self.at])
    }

    fn join(outer: &Matrix2, inner: &Matrix2) -> Matrix2 {
        let [x, y, at] = inner.0;
        Matrix2([outer.direction(x), outer.direction(y), outer.point(at)])
    }

    fn inverse(matrix: &Matrix2) -> Option<Matrix2> {
        let [x, y, at] = matrix.0;
        let over = 1.0 / (x[0] * y[1] - x[1] * y[0]);
        let back = Matrix2([
            [y[1] * over, -x[1] * over],
            [-y[0] * over, x[0] * over],
            [0.0; 2],
        ]);
        let [x, y, _] = back.0;
        let back = Matrix2([x, y, times(back.direction(at), -1.0)]);
        Self::is_finite(&back).then_some(back)
    }

    fn nearest(matrix: &Matrix2) -> Self {
        let [x, y, at] = matrix.0;
        let mirrored = x[0] * y[1] - x[1] * y[0] < 0.0;
        let sign = if mirrored { -1.0 } else { 1.0 };
        let axis = direction(x, [1.0, 0.0]);
        Place2 {
            at,
            turn: libm::atan2f(axis[1], axis[0]),
            scale: [length(x), length(y) * sign],
        }
    }

    fn is_finite(matrix: &Matrix2) -> bool {
        matrix.0.as_flattened().iter().all(|n| n.is_finite())
    }

    fn between(from: &Matrix2, to: &Matrix2, part: f32) -> Matrix2 {
        let at = plus(times(from.0[2], 1.0 - part), times(to.0[2], part));
        let axis = |i: usize| column(from.0[i], to.0[i], part);
        Matrix2([axis(0), axis(1), at])
    }

    fn digest(&self, digest: &mut Digest) {
        add_all(&self.at, digest);
        add_all(&[self.turn], digest);
        add_all(&self.scale, digest);
    }
}

impl Placing for Place3 {
    type Point = [f32; 3];
    type Turn = [f32; 4];
    type Matrix = Matrix3;

    const WHOLE: Matrix3 = Matrix3([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.0; 3]]);
    const NOTHING: Matrix3 = Matrix3([[0.0; 3]; 4]);

    fn at(self, at: [f32; 3]) -> Self {
        Place3 { at, ..self }
    }

    fn turned(self, turn: [f32; 4]) -> Self {
        Place3 { turn, ..self }
    }

    fn scaled(self, scale: [f32; 3]) -> Self {
        Place3 { scale, ..self }
    }

    fn with_size_of(self, other: &Self) -> Self {
        self.scaled(other.scale)
    }

    fn checked(mut self) -> Result<Self, SimError> {
        check(&self.at)?;
        check(&self.turn)?;
        check(&self.scale)?;
        let length = length(self.turn);
        if length < 1.0e-3 {
            return Err(SimError::InvalidNumber { what: "turn" });
        }
        // A turn that is right already keeps its bits.
        if (length - 1.0).abs() > 1.0e-6 {
            self.turn = times(self.turn, 1.0 / length);
        }
        Ok(self)
    }

    fn matrix(&self) -> Matrix3 {
        let [x, y, z, w] = self.turn;
        let [sx, sy, sz] = self.scale;
        Matrix3([
            times(
                [
                    1.0 - 2.0 * (y * y + z * z),
                    2.0 * (x * y + w * z),
                    2.0 * (x * z - w * y),
                ],
                sx,
            ),
            times(
                [
                    2.0 * (x * y - w * z),
                    1.0 - 2.0 * (x * x + z * z),
                    2.0 * (y * z + w * x),
                ],
                sy,
            ),
            times(
                [
                    2.0 * (x * z + w * y),
                    2.0 * (y * z - w * x),
                    1.0 - 2.0 * (x * x + y * y),
                ],
                sz,
            ),
            self.at,
        ])
    }

    fn join(outer: &Matrix3, inner: &Matrix3) -> Matrix3 {
        let [x, y, z, at] = inner.0;
        let d = |axis| outer.direction(axis);
        Matrix3([d(x), d(y), d(z), outer.point(at)])
    }

    fn inverse(matrix: &Matrix3) -> Option<Matrix3> {
        let [x, y, z, at] = matrix.0;
        let over = 1.0 / dot(x, cross(y, z));
        // The rows of the way back; a matrix here holds columns.
        let rows = [cross(y, z), cross(z, x), cross(x, y)].map(|row| times(row, over));
        let axis = |i: usize| rows.map(|row| row[i]);
        let back = Matrix3([axis(0), axis(1), axis(2), rows.map(|row| -dot(row, at))]);
        Self::is_finite(&back).then_some(back)
    }

    fn nearest(matrix: &Matrix3) -> Self {
        let [x, y, z, at] = matrix.0;
        let mirrored = dot(x, cross(y, z)) < 0.0;
        let scale = [
            length(x) * if mirrored { -1.0 } else { 1.0 },
            length(y),
            length(z),
        ];
        let x = if mirrored { times(x, -1.0) } else { x };
        // Right angles again, starting from y and z, so that a skewed figure stays upright.
        let y = direction(y, [0.0, 1.0, 0.0]);
        let z = plus(z, times(y, -dot(z, y)));
        let z = direction(z, direction(cross(x, y), [0.0, 0.0, 1.0]));
        let x = direction(cross(y, z), [1.0, 0.0, 0.0]);
        Place3 {
            at,
            turn: quaternion(x, y, z),
            scale,
        }
    }

    fn is_finite(matrix: &Matrix3) -> bool {
        matrix.0.as_flattened().iter().all(|n| n.is_finite())
    }

    fn between(from: &Matrix3, to: &Matrix3, part: f32) -> Matrix3 {
        let at = plus(times(from.0[3], 1.0 - part), times(to.0[3], part));
        let axis = |i: usize| column(from.0[i], to.0[i], part);
        Matrix3([axis(0), axis(1), axis(2), at])
    }

    fn digest(&self, digest: &mut Digest) {
        add_all(&self.at, digest);
        add_all(&self.turn, digest);
        add_all(&self.scale, digest);
    }
}

/// The turn that leads to three axes at right angles, by its largest part, which keeps it exact.
fn quaternion(x: [f32; 3], y: [f32; 3], z: [f32; 3]) -> [f32; 4] {
    let parts = [
        1.0 + x[0] - y[1] - z[2],
        1.0 - x[0] + y[1] - z[2],
        1.0 - x[0] - y[1] + z[2],
        1.0 + x[0] + y[1] + z[2],
    ];
    let largest = (1..4).fold(0, |best, i| if parts[i] > parts[best] { i } else { best });
    let turn = match largest {
        0 => [parts[0], x[1] + y[0], x[2] + z[0], y[2] - z[1]],
        1 => [x[1] + y[0], parts[1], y[2] + z[1], z[0] - x[2]],
        2 => [x[2] + z[0], y[2] + z[1], parts[2], x[1] - y[0]],
        _ => [y[2] - z[1], z[0] - x[2], x[1] - y[0], parts[3]],
    };
    direction(turn, [0.0, 0.0, 0.0, 1.0])
}
