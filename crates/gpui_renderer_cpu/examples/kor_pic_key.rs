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

fn scene(
    mode: usize,
    k: usize,
    wallpaper: AtlasTile,
    photos: &[AtlasTile],
    aligned: bool,
) -> Scene {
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

    let (cols, side) = [(20, 48), (40, 24), (6, 48), (11, 96)][mode];
    let w = side as f32;
    for (i, tile) in photos.iter().enumerate() {
        let x = 8. + (i % cols) as f32 * (w + 5.);
        let y = 40. + (i / cols) as f32 * (w + 5.) - if aligned { k as f32 * 2. } else { 0. };
        let opacity = if !aligned && (i == photos.len() / 2 || mode == 1 && i % 128 == 0) {
            0.5 + k as f32 / 32.
        } else {
            1.
        };
        scene.insert_primitive(image(*tile, bounds(x, y, w, w), opacity, 5.));
    }
    scene.finish();
    scene
}
fn main() {
    use std::io::Write;
    let mut output = std::env::var("OUT_PIXELS")
        .ok()
        .map(|path| std::io::BufWriter::new(std::fs::File::create(path).unwrap()));
    for n in 0..4 {
        for aligned in [false, true] {
            let mut r = CpuRenderer::default();
            let scale = 1;
            let wallpaper = photo(&r, 0, 1200, 800);
            let d = [48, 24, 48, 96][n];
            let tiles: Vec<_> = (1..=[240, 1000, 30, 77][n])
                .map(|id| photo(&r, id, d, d))
                .collect();
            let len = 16;
            let side = 1200 * scale as usize;
            let height = 800 * scale as usize;
            let scenes: Vec<_> = (0..len)
                .map(|k| scene(n, k, wallpaper, &tiles, aligned))
                .collect();
            let mut pixels = vec![0; side * height];
            if let Some(output) = &mut output {
                for frame in &scenes {
                    r.draw(frame, Canvas::new(&mut pixels, side, height), 1);
                    for pixel in &pixels {
                        output.write_all(&pixel.to_le_bytes()).unwrap();
                    }
                }
                output.flush().unwrap();
                continue;
            }
            let mut draw = |i: usize| {
                let d = r.draw(&scenes[i % len], Canvas::new(&mut pixels, side, height), 1);
                assert!(!d.is_empty());
                std::hint::black_box(&pixels);
            };
            for i in 0..16 {
                draw(i);
            }
            let start = Instant::now();
            for i in 0..240 {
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
