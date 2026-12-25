
#[test]
fn export_cpu_frames() {
    use std::io::Write;
    let mut out = std::io::BufWriter::new(std::fs::File::create(std::env::var("OUT_PIXELS").unwrap()).unwrap());
    let mut r = CpuRenderer::default();
    let mut pixels = vec![0; SIDE as usize * SIDE as usize];
    let tiles = insert_tiles(&**r.sprite_atlas()).unwrap();
    for seed in 1..=2000 {
        let mut scene = Scene::default();
        let mut random = Random::new(seed);
        let scale = random.pick(&[1., 1.25, 1.5, 2.]);
        for _ in 0..=seed % 6 {
            scene.insert_primitive(monochrome(&mut random, scale, &tiles));
            scene.insert_primitive(subpixel(&mut random, scale, &tiles));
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
