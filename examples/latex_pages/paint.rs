/// The window as a PNG file, without a graphics card.
fn paint(rt: &mut Runtime<App>, size: [u32; 2]) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let scene = Scene::new(
        &rt.instances,
        &rt.text.atlas,
        &rt.images,
        (size[0], size[1]),
        rt.clear_color(),
    )
    .srgb_blend(true)
    .fade_stops(rt.fade_stops())
    .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (size[0] * size[1] * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, size[0], size[1]));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    Ok(rune_kit_extended::rune::image::encode_png_rgba8(size[0], size[1], &pixels)
        .map_err(|e| format!("{e:?}"))?)
}
