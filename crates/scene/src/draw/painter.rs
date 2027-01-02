//! The painter for Rune's effect slots.

use std::collections::HashMap;
use std::rc::Rc;

use rune::compose::{CpuPaintFrame, DeviceKey, EffectPainter, PaintFrame};
use rune::render::EffectSite;
use rune::render::cpu_boot::CpuEffectSite;
use rune::wgpu;

use super::gpu::{Gpu, Wanted};
use super::raster::{self, Pixels};
use crate::stage::{Drawing, SCENE_MARK, Stage};

/// Paints all scenes of a [`Stage`].
pub(crate) struct ScenePainter {
    stage: Stage,
    gpu: Option<(DeviceKey, Gpu)>,
    /// What was painted on the CPU, by slot, with its revision and size.
    pixels: HashMap<u32, ((u32, [usize; 2]), Pixels)>,
}

impl ScenePainter {
    pub(crate) fn new(stage: Stage) -> ScenePainter {
        ScenePainter {
            stage,
            gpu: None,
            pixels: HashMap::new(),
        }
    }
}

impl EffectPainter for ScenePainter {
    fn prepare(&mut self, f: &mut PaintFrame<'_>) {
        let wanted: Vec<Wanted> = f
            .effect_slots()
            .filter(|slot| slot.mark == SCENE_MARK)
            .filter_map(|slot| {
                let (drawing, revision) = self.stage.drawing(slot.data)?;
                Some(Wanted {
                    slot: slot.data[0].to_bits(),
                    drawing,
                    revision,
                    pixels: [slot.rect[2], slot.rect[3]].map(|n| n.round().max(0.0) as u32),
                })
            })
            .collect();
        if wanted.is_empty() {
            return;
        }
        let key = f.device_key();
        if self.gpu.as_ref().is_none_or(|(own, _)| *own != key) {
            let timing = Rc::clone(&self.stage.0.borrow().timing);
            self.gpu = Some((key, Gpu::new(f.device, f.queue, timing)));
        }
        if let Some((_, gpu)) = &mut self.gpu {
            let [painted, shadows] = gpu.paint(f, &wanted);
            let mut stage = self.stage.0.borrow_mut();
            stage.painted += painted;
            stage.shadows += shadows;
        }
    }

    fn draw(&mut self, pass: &mut wgpu::RenderPass<'_>, site: &EffectSite<'_>) {
        if let Some((_, gpu)) = &mut self.gpu {
            gpu.place(pass, site);
        }
    }

    fn supports_cpu(&self) -> bool {
        true
    }

    fn prepare_cpu(&mut self, _: &mut CpuPaintFrame<'_>) {
        let shared = self.stage.0.borrow();
        self.pixels
            .retain(|slot, _| shared.slots.contains_key(slot));
    }

    fn draw_cpu(&mut self, site: &mut CpuEffectSite<'_>) {
        let Some((Drawing::Flat(drawing), revision)) = self.stage.drawing(site.data) else {
            // A 3D scene has no picture here; its view says so.
            site.paint_fallback();
            return;
        };
        let [left, top, wide, high] = site.instance.rect;
        let size = [wide, high].map(|n| n.round().max(0.0) as usize);
        let slot = site.data[0].to_bits();
        let scale = wide / drawing.size[0].max(1.0);
        let own = (revision, size);
        if self.pixels.get(&slot).is_none_or(|(old, _)| *old != own) {
            let pixels = raster::paint(&drawing, size[0], size[1], scale);
            self.pixels.insert(slot, (own, pixels));
        }
        let Some((_, pixels)) = self.pixels.get(&slot) else {
            return;
        };
        let (x0, y0) = (
            (left - site.origin[0]).round() as i64,
            (top - site.origin[1]).round() as i64,
        );
        let [sx, sy, sw, sh] = site.scissor;
        let inside = |from: i64, size: usize, low: u32, count: u32| {
            let first = i64::from(low).max(from);
            let last = i64::from(low + count).min(from + size as i64);
            first..last
        };
        for y in inside(y0, pixels.height, sy, sh) {
            for x in inside(x0, pixels.width, sx, sw) {
                let color = pixels.at((x - x0) as usize, (y - y0) as usize);
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let cover = site.box_coverage([px + site.origin[0], py + site.origin[1]]);
                let color = color.map(|part| part * site.opacity * cover);
                site.target.blend_over_rgba(x as u32, y as u32, color);
            }
        }
    }

    fn release_gpu(&mut self) {
        self.gpu = None;
    }

    fn trim_caches(&mut self, _: rune::compose::CacheTrim) -> bool {
        let dropped = !self.pixels.is_empty();
        self.pixels.clear();
        dropped | self.gpu.as_mut().is_some_and(|(_, gpu)| gpu.trim())
    }
}
