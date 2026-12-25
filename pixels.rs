
#[test]
fn export_cpu_frames() {
    use std::io::Write;
    let mut out = std::io::BufWriter::new(std::fs::File::create(std::env::var("OUT_PIXELS").unwrap()).unwrap());
    let mut r = CpuRenderer::default();
    let mut pixels = vec![0; SIDE as usize * SIDE as usize];
    for seed in 1..=2000 {
        let mut scene = Scene::default();
        let mut random = Random::new(seed);
        let scale = random.pick(&[1., 1.25, 1.5, 2.]);
        for _ in 0..=seed % 6 {
            let mut first = random.color();
            let mut last = random.color();
            if seed % 2 == 0 {
                first.a = 1.;
                last.a = 1.;
            }
            let angle = random.pick(&[11., 45., 108., 176., 200., 256., 335.]);
            let background = linear_gradient(angle, linear_color_stop(first, 0.1), linear_color_stop(last, 0.92))
                .color_space(random.pick(&[ColorSpace::Srgb, ColorSpace::Oklab]));
            scene.insert_primitive(Quad {
                bounds: random.bounds(scale),
                content_mask: random.mask(scale),
                background,
                corner_radii: random.radii(scale),
                ..Quad::default()
            });
        }
        scene.finish();
        r.forget();
        r.draw(&scene, Canvas::new(&mut pixels, SIDE as usize, SIDE as usize), 1);
        for pixel in &pixels {
            out.write_all(&pixel.to_le_bytes()).unwrap();
        }
    }
    out.flush().unwrap();
}
