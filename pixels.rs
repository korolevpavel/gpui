
#[test]
fn export_cpu_frames() {
    use std::io::Write;
    let mut out = std::io::BufWriter::new(std::fs::File::create(std::env::var("OUT_PIXELS").unwrap()).unwrap());
    let mut r = CpuRenderer::default();
    let mut pixels = vec![0; SIDE as usize * SIDE as usize];
    let tiles:Vec<_> = (0..5).map(|id| {
        let w=[256,290,344,222,308][id];
        let h=286-id as i32;
        let key = AtlasKey::Image(RenderImageParams{image_id:ImageId(id),frame_index:0});
        let data:Vec<u8> = (0..w*h).flat_map(|i| [i as u8,(i>>5) as u8,(i/37) as u8,if id==4 { (i/7) as u8 }else{255}]).collect();
        r.sprite_atlas().get_or_insert_with(key,&mut || Ok(Some((size(DevicePixels(w),DevicePixels(h)),data.clone().into())))).unwrap().unwrap()
    }).collect();
    for seed in 1..=2000 {
        let mut scene = Scene::default();
        let mut random = Random::new(seed);
        let full = scaled([0.,0.],[160.,160.],1.);
        scene.insert_primitive(Quad{bounds:full,content_mask:ContentMask{bounds:full},background:random.color().into(),..Quad::default()});
        for i in 0..=seed % 4 {
            let tile = tiles[random.below(5) as usize];
            let top = random.eighths(80);
            let factor = if seed%2==0 {0.5} else {1.}; let aligned = scaled([random.eighths(120).floor()-40.+random.pick(&[0.,0.25,-0.5,0.125,-0.25]),top.floor()-18.],[tile.bounds.size.width.0 as f32*factor, tile.bounds.size.height.0 as f32*factor],1.);
            let mut sprite=PolychromeSprite {
                order:0,corner_curve:Default::default(),pad:0,tile,grayscale:random.chance(7).into(),
                opacity: if i==0 {random.below(65536) as f32/65536.} else {random.pick(&[0.,0.00001,0.5,0.875,0.999999,1.])},
                bounds: if i==0 {aligned} else {random.bounds(1.)},
                content_mask: if i==0 {ContentMask{bounds:full}} else {random.mask(1.)},
                corner_radii: if random.chance(2){Corners::default()}else{random.radii(1.)}
            };
            if random.chance(2) {sprite=sprite.with_premultiplied_alpha();}
            scene.insert_primitive(sprite);
        }
        scene.finish();
        r.forget();
        r.draw(&scene, Canvas::new(&mut pixels,SIDE as usize,SIDE as usize),1);
        for pixel in &pixels { out.write_all(&pixel.to_le_bytes()).unwrap(); }
    }
    out.flush().unwrap();
}
