//! Scans of real ground and bark for the page Forest, which `scripts/scene-gallery.sh run` loads
//! from Poly Haven (CC0). Without them the landscape makes its own pictures.

#[cfg(not(target_family = "wasm"))]
mod files {
    use std::path::{Path, PathBuf};

    use rune_kit_extended_scene::land::{LandPart, LandScan, LandScans};
    use zune_jpeg::JpegDecoder;
    use zune_jpeg::zune_core::bytestream::ZCursor;

    /// A scan, what it is used for, its metres and its depth, and how its colors are changed so that
    /// all fit to one wood: how bright it gets, and how much of its color stays.
    struct Use {
        name: &'static str,
        part: LandPart,
        metres: f32,
        depth: f32,
        light: [f32; 3],
        color: f32,
    }

    const fn of(
        name: &'static str,
        part: LandPart,
        [metres, depth]: [f32; 2],
        light: [f32; 3],
        color: f32,
    ) -> Use {
        Use {
            name,
            part,
            metres,
            depth,
            light,
            color,
        }
    }

    const USES: [Use; 10] = [
        of(
            "forest_leaves_04",
            LandPart::Needles,
            [1.5, 0.05],
            [0.72, 0.74, 0.76],
            0.7,
        ),
        of(
            "leaves_forest_ground",
            LandPart::Leaves,
            [1.26, 0.05],
            [0.66, 0.64, 0.62],
            0.7,
        ),
        of(
            "forrest_ground_01",
            LandPart::Turf,
            [2.0, 0.04],
            [0.7, 0.74, 0.6],
            0.9,
        ),
        of(
            "rocky_trail",
            LandPart::Path,
            [2.0, 0.06],
            [0.85, 0.84, 0.82],
            0.9,
        ),
        of("mossy_rock", LandPart::Rock, [3.0, 0.12], [1.0; 3], 0.8),
        of(
            "brown_mud_rocks_01",
            LandPart::Shore,
            [1.3, 0.05],
            [1.0; 3],
            1.0,
        ),
        of(
            "bark_brown_02",
            LandPart::SpruceBark,
            [1.0, 0.05],
            [0.95; 3],
            0.8,
        ),
        of("pine_bark", LandPart::PineBark, [1.1, 0.05], [1.0; 3], 0.9),
        of(
            "tree_bark_03",
            LandPart::BeechBark,
            [1.0, 0.03],
            [0.68, 0.7, 0.72],
            0.5,
        ),
        of("mossy_rock", LandPart::Stone, [1.5, 0.04], [1.0; 3], 0.6),
    ];

    fn folder() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/scene-gallery/scans")
    }

    /// The pixels of a picture, three bytes each, and its side.
    #[allow(clippy::disallowed_methods)]
    fn picture(name: &str, kind: &str) -> Option<(u32, Vec<[u8; 3]>)> {
        let bytes = std::fs::read(folder().join(format!("{name}-{kind}.jpg"))).ok()?;
        let mut decoder = JpegDecoder::new(ZCursor::new(&bytes));
        let pixels = decoder.decode().ok()?;
        let (wide, high) = decoder.dimensions()?;
        let parts = pixels.len() / (wide * high).max(1);
        if wide != high || parts == 0 {
            return None;
        }
        let pixel = |own: &[u8]| std::array::from_fn(|at| own[at.min(parts - 1)]);
        let all = pixels.chunks_exact(parts).map(pixel).collect();
        Some((u32::try_from(wide).ok()?, all))
    }

    impl Use {
        fn scan(&self) -> Option<LandScan> {
            let (side, color) = picture(self.name, "color")?;
            let all = ["way", "high", "rest"].map(|kind| picture(self.name, kind));
            let [(_, way), (_, high), (_, rest)] = all.map(Option::unwrap_or_default);
            let gray = |own: &[u8; 3]| own.iter().map(|n| f32::from(*n)).sum::<f32>() / 3.0;
            let color = color.iter().zip(&rest).map(|(own, rest)| {
                let gray = gray(own);
                let [r, g, b] = std::array::from_fn(|at| {
                    let own = gray + (f32::from(own[at]) - gray) * self.color;
                    (own * self.light[at]).clamp(0.0, 255.0) as u8
                });
                [r, g, b, rest[0]]
            });
            // The heights use the whole room from 0 to 255.
            let (low, most) = high.iter().fold((255, 0), |(low, most), own| {
                (own[0].min(low), own[0].max(most))
            });
            let room = f32::from(most.saturating_sub(low).max(1)) / 255.0;
            let surface = way.iter().zip(&high).zip(&rest).map(|((way, high), rest)| {
                let high = f32::from(high[0] - low) / room;
                // The scans count directions upwards in the picture.
                [way[0], 255 - way[1], high as u8, rest[1]]
            });
            LandScan::new(
                side,
                self.metres,
                self.depth,
                color.collect(),
                surface.collect(),
            )
            .ok()
        }
    }

    /// All scans that are there.
    #[allow(clippy::disallowed_methods)]
    pub fn load() -> LandScans {
        let all = std::thread::scope(|threads| {
            let all = USES
                .each_ref()
                .map(|own| (own.part, threads.spawn(|| own.scan())));
            all.map(|(part, thread)| (part, thread.join().ok().flatten()))
        });
        all.into_iter()
            .fold(LandScans::new(), |scans, (part, scan)| match scan {
                Some(scan) => scans.with(part, scan),
                None => scans,
            })
    }
}

#[cfg(not(target_family = "wasm"))]
pub use files::load;

/// A browser has no files, so the landscape makes its own pictures.
#[cfg(target_family = "wasm")]
pub fn load() -> rune_kit_extended_scene::land::LandScans {
    rune_kit_extended_scene::land::LandScans::new()
}
