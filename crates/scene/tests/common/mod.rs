//! A window without a window: Rune's runtime, the scenes' painter and a picture of the result.

#![allow(dead_code, clippy::unwrap_used)]

use rune_kit_extended::rune::compose::{Compositor, EffectRegistry, Frame, StatelessCompositor};
use rune_kit_extended::rune::image::encode_png_rgba8;
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::render::{Gpu, OFFSCREEN_FORMAT, Offscreen, Renderer};
use rune_kit_extended::rune::{Cx, El, Env, Runtime};
use rune_kit_extended_scene::{SCENE_MARK, Stage};

/// Draws an app on the GPU. Without a GPU there is none.
pub struct Window<S: 'static> {
    pub rt: Runtime<S>,
    pub gpu: Gpu,
    ui: Renderer,
    off: Offscreen,
    painters: StatelessCompositor<EffectRegistry>,
    size: (u32, u32),
    pub scale: f32,
}

impl<S: 'static> Window<S> {
    /// `None` where the computer has no GPU; the variable `SCENE_TESTS_NEED_GPU` makes that a
    /// failure.
    pub fn new(
        state: S,
        view: fn(&S, &mut Cx<S>) -> El,
        stage: &Stage,
        (width, height): (u32, u32),
        dark: bool,
        scale: f32,
    ) -> Option<Window<S>> {
        let mut painters = EffectRegistry::new();
        stage.install(&mut painters);
        let painters = StatelessCompositor::new(painters);
        let features = Compositor::<S>::features(&painters);
        let gpu = match Gpu::try_with_features(Gpu::instance(), None, features) {
            Ok(gpu) => gpu,
            Err(error) => {
                let needed = std::env::var_os("SCENE_TESTS_NEED_GPU").is_some();
                assert!(!needed, "no GPU: {error:?}");
                return None;
            }
        };
        let points = (width as f32, height as f32);
        let mut rt = Runtime::new(state, view, points, Env::new(dark, scale));
        let ui = Renderer::new(&gpu.device, OFFSCREEN_FORMAT);
        ui.attach_text(&mut rt.text.atlas);
        let size = (
            (width as f32 * scale) as u32,
            (height as f32 * scale) as u32,
        );
        let off = Offscreen::new(&gpu.device, size.0, size.1);
        Some(Window {
            rt,
            gpu,
            ui,
            off,
            painters,
            size,
            scale,
        })
    }

    /// One frame of 1/60 s; gives the pixels as RGBA.
    pub fn frame(&mut self) -> Vec<u8> {
        let dt = 1.0 / 60.0;
        self.rt.invalidate();
        self.rt.frame(dt);
        let mut encoder = self.gpu.device.create_command_encoder(&Default::default());
        let mut frame = Frame {
            device: &self.gpu.device,
            queue: &self.gpu.queue,
            encoder: &mut encoder,
            target: &self.off.view,
            format: OFFSCREEN_FORMAT,
            size: self.size,
            dt,
            update_ms: 0.0,
            rt: &mut self.rt,
            ui: &mut self.ui,
        };
        self.painters.render(&mut frame);
        self.off.copy(&mut encoder);
        self.ui.submit(&self.gpu.queue, encoder);
        self.off.read(&self.gpu.device)
    }

    /// The pixels after layout and transitions came to rest.
    pub fn settled(&mut self) -> Vec<u8> {
        for _ in 0..30 {
            self.rt.invalidate();
            self.rt.frame(1.0 / 60.0);
        }
        self.frame();
        self.frame()
    }

    /// The pixel at a point.
    pub fn at(&self, pixels: &[u8], x: f32, y: f32) -> [u8; 3] {
        let (x, y) = ((x * self.scale) as usize, (y * self.scale) as usize);
        let at = (y * self.size.0 as usize + x) * 4;
        pixels[at..at + 3].try_into().unwrap()
    }

    /// Writes a picture where `SCENE_PICTURES` says, if it does.
    pub fn save(&self, pixels: &[u8], name: &str) {
        save(pixels, self.size, name);
    }
}

#[allow(clippy::disallowed_methods)]
pub fn save(pixels: &[u8], (width, height): (u32, u32), name: &str) {
    if let Some(folder) = std::env::var_os("SCENE_PICTURES") {
        let png = encode_png_rgba8(width, height, pixels).unwrap();
        let folder = std::path::Path::new(&folder);
        std::fs::create_dir_all(folder).unwrap();
        std::fs::write(folder.join(format!("{name}.png")), png).unwrap();
    }
}

/// Two pixels for each point where people look at the pictures, else one, which is faster.
pub fn sharp() -> f32 {
    if std::env::var_os("SCENE_PICTURES").is_some() {
        2.0
    } else {
        1.0
    }
}

/// The last frame, painted on the processor; gives the pixels as RGBA.
pub fn paint_on_cpu<S: 'static>(
    rt: &Runtime<S>,
    painters: &mut EffectRegistry,
    (width, height): (u32, u32),
) -> Vec<u8> {
    let mut pixels = vec![0; (width * height * 4) as usize];
    let clear = [1.0; 4];
    let size = (width, height);
    let scene = Scene::new(&rt.instances, &rt.text.atlas, &rt.images, size, clear);
    let painter = painters.painters.get_mut(&SCENE_MARK).unwrap();
    assert!(painter.supports_cpu());
    let mut target = Target::new(&mut pixels, width, height);
    let mut calls = 0;
    CpuPainter::new(1)
        .paint_with(&scene, &mut target, &mut |site| {
            calls += 1;
            painter.draw_cpu(site);
        })
        .unwrap();
    assert!(calls > 0, "the scene has a place");
    for pixel in pixels.chunks_mut(4) {
        pixel.swap(0, 2);
    }
    pixels
}
