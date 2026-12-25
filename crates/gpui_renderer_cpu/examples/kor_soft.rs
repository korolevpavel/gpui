use gpui::*;
use gpui_renderer_cpu::{Canvas, CpuRenderer};
use std::time::Instant;

fn photo(r: &CpuRenderer, id: usize, w: i32, h: i32) -> AtlasTile {
    let mut pixels = Vec::new();
    for y in 0..h {
        for x in 0..w {
            pixels.extend_from_slice(&[
                (x + y * 2 + id as i32 * 17) as u8,
                (y * 3 + x / 2) as u8,
                ((x ^ y) % 251) as u8,
                255,
            ]);
        }
    }
    let key = AtlasKey::Image(RenderImageParams {
        image_id: ImageId(id),
        frame_index: 0,
    });
    r.sprite_atlas()
        .get_or_insert_with(key, &mut || {
            Ok(Some((
                size(DevicePixels(w), DevicePixels(h)),
                pixels.clone().into(),
            )))
        })
        .unwrap()
        .unwrap()
}

fn scene(mode: usize, k: usize, wallpaper: AtlasTile, aligned: bool) -> Scene {
    let mut scene = Scene::default();
    let bounds = |x: f32, y: f32, w: f32, h: f32| Bounds {
        origin: point(x.into(), y.into()),
        size: size(w.into(), h.into()),
    };
    let frame = bounds(0., 0., 1200., 800.);
    let mask = ContentMask { bounds: frame };
    let image = |tile, bounds, opacity, rad: f32| PolychromeSprite {
        order: 0,
        corner_curve: Default::default(),
        pad: 0,
        tile,
        grayscale: false.into(),
        opacity,
        bounds,
        content_mask: mask,
        corner_radii: Corners::all(rad.into()),
    };
    scene.insert_primitive(image(wallpaper, frame, 1., 0.));
    let dx = k as f32 * if aligned { 1.0 } else { 0.75 };
    let (cols, rows, step, w, h, rad, blur) = match mode {
        0 => (1, 1, 760., 1080., 720., 18., 8.),
        1 => (1, 10, 78., 1050., 64., 12., 5.),
        2 => (4, 3, 252., 268., 222., 20., 12.),
        3 => (1, 1, 760., 1080., 720., 18., 0.),
        4 => (14, 12, 64., 58., 48., 9., 3.),
        _ => (1, 1, 760., 1080., 720., 18., 16.),
    };
    for i in 0..cols * rows {
        let x = 14. + (i % cols) as f32 * (1200. / cols as f32);
        let y = 26. + (i / cols) as f32 * step - dx;
        let mut radii = Corners::all(ScaledPixels(rad));
        if !aligned {
            radii.bottom_left = ScaledPixels(2.);
        }
        let rect = bounds(x, y, w, h);
        scene.insert_primitive(Shadow {
            order: 0,
            blur_radius: ScaledPixels(blur),
            bounds: if mode == 5 {
                rect.dilate(34.0.into())
            } else {
                rect
            },
            corner_radii: radii,
            content_mask: mask,
            color: gpui::black().opacity(0.4),
            shape_bounds: bounds(x + 2., y + 4., w - 6., h - 6.),
            shape_corner_radii: radii.map(|r| ScaledPixels((r.0 - 3.).max(0.))),
            inset: (mode != 5).into(),
            corner_curve: Default::default(),
            pad: 0,
        });
    }
    scene.finish();
    scene
}
fn main() {
    use std::io::Write;
    let mut output = std::env::var("OUT_PIXELS")
        .ok()
        .map(|p| std::io::BufWriter::new(std::fs::File::create(p).unwrap()));
    for n in 0..6 {
        for aligned in [false, true] {
            let mut r = CpuRenderer::default();
            let wallpaper = photo(&r, 0, 1200, 800);
            let len = 16;
            let side = 1200;
            let scenes: Vec<_> = (0..len).map(|k| scene(n, k, wallpaper, aligned)).collect();
            let mut pixels = vec![0; side * 800];
            if let Some(file) = &mut output {
                for frame in &scenes {
                    r.draw(frame, Canvas::new(&mut pixels, side, 800), 1);
                    for p in &pixels {
                        file.write_all(&p.to_le_bytes()).unwrap();
                    }
                }
                file.flush().unwrap();
                continue;
            }
            let mut draw = |i: usize| {
                let d = r.draw(&scenes[i % len], Canvas::new(&mut pixels, side, 800), 1);
                assert!(!d.is_empty());
                std::hint::black_box(&pixels);
            };
            for i in 0..16 {
                draw(i);
            }
            let start = Instant::now();
            for i in 0..48 {
                draw(i);
            }
            println!(
                "{} {} {} {} {}",
                side,
                n,
                aligned as u8,
                start.elapsed().as_micros(),
                pixels
                    .iter()
                    .fold(0u64, |h, p| h.wrapping_mul(65599).wrapping_add(*p as u64))
            );
        }
    }
}
