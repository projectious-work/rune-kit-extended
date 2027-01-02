//! Tiles and sparks as triangles.

use super::{Place, Sheet};
use crate::draw::bytes;
use crate::flat::{Sparks, Tiles, corners};

/// The least side of a drawn cell in points. Smaller ones are drawn larger, and some are left out.
const CELL_LEAST: f32 = 4.0;
/// How far a tile stays away from the edges of its part, in pixels, so that it never shows its
/// neighbour.
const WITHIN: f32 = 0.01;

impl Sheet {
    pub(super) fn tiles(&mut self, tiles: &Tiles, place: Place) {
        let seen = corners(self.room).map(|at| place.back(at));
        let around = seen.iter().fold(
            [
                f32::INFINITY,
                f32::INFINITY,
                f32::NEG_INFINITY,
                f32::NEG_INFINITY,
            ],
            |b, [x, y]| [b[0].min(*x), b[1].min(*y), b[2].max(*x), b[3].max(*y)],
        );
        let [columns, rows] = tiles.range(around);
        let all = tiles.range([
            f32::NEG_INFINITY,
            f32::NEG_INFINITY,
            f32::INFINITY,
            f32::INFINITY,
        ]);
        self.whole &= [&columns, &rows] == [&all[0], &all[1]];
        let cell = tiles.cell();
        let least = cell[0].min(cell[1]) * place.zoom;
        let step = (CELL_LEAST / least).ceil().clamp(1.0, 65_536.0) as i64;
        let part = tiles.tile().map(|n| n as f32);
        // Whole steps from the corner, so that the chosen cells stay the same when the camera moves.
        let from = |start: i64| (start / step * step) as usize;
        for y in (from(rows.start) as i64..rows.end).step_by(step as usize) {
            for x in (from(columns.start) as i64..columns.end).step_by(step as usize) {
                let Some(lies) = tiles.lies([x, y]) else {
                    continue;
                };
                let corner = |across: i64, down: i64| {
                    let at = [(x + across * step) as f32, (y + down * step) as f32];
                    let (mut u, mut v) = (across as f32, down as f32);
                    if lies.mirrored {
                        u = 1.0 - u;
                    }
                    if lies.upside_down {
                        v = 1.0 - v;
                    }
                    if lies.swapped {
                        (u, v) = (v, u);
                    }
                    let within = |part: f32, size: f32, first: u32| {
                        first as f32 + (part * size).clamp(WITHIN, size - WITHIN)
                    };
                    let uv = [
                        within(u, part[0], lies.part[0]),
                        within(v, part[1], lies.part[1]),
                    ];
                    (place.at([at[0] * cell[0], at[1] * cell[1]]), uv)
                };
                let corners = [corner(0, 0), corner(1, 0), corner(1, 1), corner(0, 1)];
                self.quad(Some(tiles.picture()), corners, [255; 4]);
            }
        }
    }

    pub(super) fn sparks(&mut self, sparks: &Sparks, place: Place) {
        if sparks.adds {
            // What shines is not darker in the dark.
            (self.look.adds, self.look.own) = (255, 255);
        }
        let picture = sparks.picture.as_ref();
        if picture.is_none() {
            self.look.round = 1 + (sparks.softness * 254.0) as u8;
        }
        let (left, top, right, bottom) = match picture {
            Some((_, [x, y, wide, high])) => (
                *x as f32 + WITHIN,
                *y as f32 + WITHIN,
                (x + wide) as f32 - WITHIN,
                (y + high) as f32 - WITHIN,
            ),
            None => (-1.0, -1.0, 1.0, 1.0),
        };
        let uv = corners([left, top, right, bottom]);
        for spark in &sparks.all {
            let [x, y] = place.at(spark.at);
            let half = spark.size * place.zoom / 2.0;
            let far = half * 1.5;
            if half <= 0.0 || !self.reaches([x, y], far) {
                continue;
            }
            let (sin, cos) = if picture.is_some() {
                let (sin, cos) = spark.turn.sin_cos();
                // The turn of the object comes on top.
                let (s, c) = place.turn;
                (sin * c + cos * s, cos * c - sin * s)
            } else {
                (0.0, 1.0)
            };
            let around = corners([-half, -half, half, half])
                .map(|[dx, dy]| [x + dx * cos - dy * sin, y + dx * sin + dy * cos]);
            let [a, b, c, d] = around;
            let [ua, ub, uc, ud] = uv;
            let quad = [(a, ua), (b, ub), (c, uc), (d, ud)];
            self.quad(picture.map(|(p, _)| p), quad, bytes(spark.color));
        }
    }
}
