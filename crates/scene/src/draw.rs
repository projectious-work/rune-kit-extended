//! From a scene to what a renderer paints, and the painter for Rune's effect slots.

pub(crate) mod bodies;
pub(crate) mod clouds;
pub(crate) mod flat;
mod gpu;
pub(crate) mod land;
mod light;
mod painter;
mod raster;
pub(crate) mod solid;
mod wgsl;

pub(crate) use painter::ScenePainter;

/// A color in sRGB as bytes, not multiplied by its opacity.
pub(crate) fn bytes(color: [f32; 4]) -> [u8; 4] {
    color.map(|part| (part.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// Distances of grid lines that stay readable: the base distance or a larger one, at least `least`
/// points apart.
pub(crate) fn grid_step(distance: f32, zoom: f32, least: f32) -> f32 {
    let mut step = distance;
    // From the smallest zoom to the largest distance it takes fewer steps than this.
    for _ in 0..24 {
        if step * zoom >= least {
            break;
        }
        step *= 5.0;
    }
    step
}
