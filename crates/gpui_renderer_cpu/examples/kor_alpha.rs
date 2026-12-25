use gpui::*;
use gpui_renderer_cpu::{Canvas, CpuRenderer};
use std::time::Instant;

fn photo(r: &CpuRenderer, id: usize, w: i32, h: i32) -> AtlasTile {
    let mut pixels = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let (dx, dy) = (2 * x + 1 - w, 2 * y + 1 - h);
            let d = ((dx * dx + dy * dy) as f32).sqrt();
            let a = if id == 0 || id == 4 {
                255
            } else if id == 2 {
                ((w as f32 - d) * 128.).clamp(0., 255.) as u8
            } else if id == 3 {
                ((w as f32 - d) * 3.).clamp(0., 192.) as u8
            } else {
                ((w as f32 - d) * 7.).clamp(0., 255.) as u8
            };
            let channel = |v: i32| (v as u8 as u16 * a as u16 / 255) as u8;
            pixels.extend_from_slice(&[
                channel(x + y * 2),
                channel(y * 3 + x / 2),
                channel(x ^ y),
                a,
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

fn scene(mode: usize, k: usize, wallpaper: AtlasTile, photo: AtlasTile, premult: bool) -> Scene {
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
    let opacity = if mode == 4 { 0.63 } else { 1. };
    let (nx, ny, side, gap) = [
        (6, 4, 176, 190),
        (24, 16, 42, 48),
        (1, 1, 740, 750),
        (4, 3, 226, 250),
        (6, 4, 176, 190),
        (6, 4, 176, 190),
    ][mode];
    for y in 0..ny {
        for x in 0..nx {
            let item = image(
                photo,
                bounds(
                    16. + (x * gap) as f32,
                    (y * gap) as f32 + 2. + k as f32,
                    side as f32,
                    side as f32,
                ),
                opacity,
                0.,
            );
            scene.insert_primitive(if premult {
                item.with_premultiplied_alpha()
            } else {
                item
            });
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

    for n in 0..6 {
        for premult in [false, true] {
            let mut r = CpuRenderer::default();
            let wallpaper = photo(&r, 0, 1200, 800);
            let side = [176, 42, 740, 340, 176, 176][n];
            let tile = photo(&r, [1, 2, 3, 1, 1, 4][n], side, side);
            let len = 16;
            let side = 1200;
            let scenes: Vec<_> = (0..len)
                .map(|k| scene(n, k, wallpaper, tile, premult))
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
                premult as u8,
                start.elapsed().as_micros(),
                pixels
                    .iter()
                    .fold(0u64, |h, p| h.wrapping_mul(65599).wrapping_add(*p as u64))
            );
        }
    }
}
