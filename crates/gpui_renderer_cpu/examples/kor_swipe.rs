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

fn scene(mode: usize, k: usize, wallpaper: AtlasTile, photo: AtlasTile, aligned: bool) -> Scene {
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
    let fade = 1.;
    let dx = k as f32 * 2.
        + if aligned {
            0.
        } else if mode == 0 {
            0.5
        } else {
            0.375
        };
    let mut insert = |b, r| {
        let photo = image(photo, b, fade, r);
        scene.insert_primitive(photo);
    };
    match mode {
        0 => insert(bounds(88. + dx, 16., 1024., 768.), 0.),
        1 => {
            for i in 0..4 {
                insert(
                    bounds(
                        220. + dx + (i % 2) as f32 * 380.,
                        84. + (i / 2) as f32 * 316.,
                        367.,
                        304.,
                    ),
                    12.,
                );
            }
        }
        2 => insert(bounds(197. + dx, 98., 806., 604.), 14.),
        _ => {
            for i in 0..24 {
                insert(
                    bounds(
                        138. + dx + (i % 6) as f32 * 156.,
                        78. + (i / 6) as f32 * 160.,
                        148.,
                        148.,
                    ),
                    6.,
                );
            }
        }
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
            let wallpaper = photo(&r, 0, 1200, 800);
            let (w, h) = [(1024, 768), (367, 304), (1024, 768), (148, 148)][n];

            let tile = photo(&r, 1, w, h);
            let len = 16;
            let side = 1200;
            let scenes: Vec<_> = (0..len)
                .map(|k| scene(n, k, wallpaper, tile, aligned))
                .collect();
            let mut pixels = vec![0; side * 800];
            if let Some(output) = &mut output {
                for frame in &scenes {
                    r.draw(frame, Canvas::new(&mut pixels, side, 800), 1);
                    for pixel in &pixels {
                        output.write_all(&pixel.to_le_bytes()).unwrap();
                    }
                }
                output.flush().unwrap();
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
