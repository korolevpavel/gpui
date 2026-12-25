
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
        for i in 0..=seed % 12 {
            let mut first = random.color();
            let mut last = random.color();
            if seed % 2 == 0 {
                first.a = 1.;
                last.a = 1.;
            }
            let angle = if seed % 3 == 0 { 270. } else { 90. };
            if i % 4 != 0 {
                first = hsla(0.15, 0.71, 0.48, if seed % 2 == 0 {1.} else {0.72});
                last = hsla(0.51, 0.89, 0.84, 1.);
            }
            let background = linear_gradient(angle, linear_color_stop(first, 0.1), linear_color_stop(last, 0.92))
                .color_space(random.pick(&[ColorSpace::Srgb, ColorSpace::Oklab]));
            scene.insert_primitive(Quad {
                bounds: scaled([if i % 4 == 0 {random.eighths(4)} else {1.125}, random.eighths(72)], [64., random.eighths(46) + 1.], scale),
                content_mask: if i % 4 == 0 {random.mask(scale)} else {ContentMask{bounds:scaled([0.,0.],[160.,160.],1.)}},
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
