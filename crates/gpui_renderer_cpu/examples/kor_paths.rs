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
    let (cols, rows, step, width, height, samples) = match mode {
        0 => (1, 1, 720., 1140., 670., 500),
        1 => (2, 6, 125., 540., 90., 80),
        2 => (6, 13, 57., 160., 34., 30),
        3 => (26, 16, 46., 16., 13., 2),
        4 => (1, 10, 76., 1080., 64., 2),
        _ => (2, 6, 125., 540., 90., 80),
    };
    for i in 0..cols * rows {
        let x = 14. + (i % cols) as f32 * (1200. / cols as f32);
        let y = 26. + (i / cols) as f32 * step - dx;
        let mut path = if mode == 4 || mode == 5 {
            PathBuilder::fill()
        } else {
            PathBuilder::stroke(px(2.0))
        };
        let at = |u: f32, v: f32| point(px(x + width * u), px(y + height * v));
        if mode == 3 {
            path.move_to(at(0., 0.55));
            path.line_to(at(0.35, 0.93));
            path.line_to(at(1., 0.07));
        } else if mode == 4 {
            path.move_to(at(0., 0.));
            path.line_to(at(1., 0.));
            path.line_to(at(1., 1.));
            path.line_to(at(0., 1.));
            path.close();
        } else {
            path.move_to(at(0., 0.5));
            for j in 1..=samples {
                let t = j as f32 / samples as f32;
                path.line_to(at(
                    t,
                    0.5 + 0.29 * (t * 14. + i as f32).sin() + 0.123 * (t * 51.).sin(),
                ));
            }
            if mode == 5 {
                path.line_to(at(1., 1.));
                path.line_to(at(0., 1.));
                path.close();
            }
        }
        let color = hsla(0.55, 0.78, 0.57, 0.87);
        let paint = if mode == 5 {
            linear_gradient(
                90.,
                linear_color_stop(color, 0.),
                linear_color_stop(white(), 1.),
            )
        } else {
            color.into()
        };
        scene.insert_primitive(PaintedPath::new(
            path.build().unwrap(),
            1.,
            ContentMask {
                bounds: Bounds {
                    origin: point(px(0.), px(0.)),
                    size: size(px(1200.), px(800.)),
                },
            },
            paint,
        ));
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
