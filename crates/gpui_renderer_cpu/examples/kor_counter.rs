use gpui::*;
use gpui_renderer_cpu::{Canvas, CpuRenderer};
use std::time::Instant;

fn glyphs(r: &CpuRenderer, _width: i32, _height: i32) -> Vec<AtlasTile> {
    (0..24)
        .map(|id| {
            let width = 4 + ((id * 7) % 11) as i32;
            let height = 8 + ((id * 13) % 10) as i32;
            let p = RenderGlyphParams {
                font_id: FontId(0),
                glyph_id: GlyphId(id),
                font_size: Pixels::from(14.),
                subpixel_variant: Point::default(),
                scale_factor: 1.,
                is_emoji: false,
                subpixel_rendering: false,
                dilation: 0,
            };
            let pixels: Vec<u8> = (0..(width * height) as u32)
                .map(|k| {
                    if (k % 7 == 1 || k % 7 == 5 || (k / 7 == id % 8 + 2 && k % 7 > 0 && k % 7 < 6))
                        && k / 7 > 0
                        && k / 7 < 11
                    {
                        220
                    } else {
                        0
                    }
                })
                .collect();
            r.sprite_atlas()
                .get_or_insert_with(AtlasKey::Glyph(p), &mut || {
                    Ok(Some((
                        size(DevicePixels(width), DevicePixels(height)),
                        pixels.clone().into(),
                    )))
                })
                .unwrap()
                .unwrap()
        })
        .collect()
}
fn scene(mode: usize, k: usize, glyphs: &[AtlasTile], _width: i32, _height: i32) -> Scene {
    let mut scene = Scene::default();
    let bounds = |x: f32, y: f32, w: f32, h: f32| Bounds {
        origin: point(x.into(), y.into()),
        size: size(w.into(), h.into()),
    };
    let frame = bounds(0., 0., 1200., 800.);
    let mask = ContentMask { bounds: frame };
    scene.insert_primitive(Quad {
        bounds: frame,
        content_mask: mask,
        background: rgba(0xfafafaff).into(),
        ..Quad::default()
    });
    let shift = 0.;
    let s = 1.;
    let scroll = if mode == 4 { k as f32 * 0.75 } else { 0. };
    for i in 0..13 {
        let x = 40. + shift;
        let y = 4. + i as f32 * 60. - scroll;
        scene.insert_primitive(Quad {
            bounds: bounds(x, y, 1088., 60.),
            content_mask: mask,
            background: rgba(0xfefeffff).into(),
            corner_radii: Corners::all(ScaledPixels(10.)),
            ..Quad::default()
        });
        let extra = match mode {
            0 if i == 0 => k % 2,
            1 if i == 12 => k % 2,
            2 if i == 0 => (k % 2) * 5,
            3 if i == 6 => k % 2,
            5 if i == 0 => 10 + k % 2,
            _ => 0,
        };
        let len = 122 + extra;
        let mut advance = 0.;
        for j in 0..len {
            let changes = match mode {
                0 | 2 => i == 12 && j >= 118,
                1 => i == 0 && j >= 118,
                3 => (i == 0 || i == 12) && j >= 118,
                5 => i == 12 && j > 116 || i == 0 && j > 120,
                6 => (i == 0 || i == 12) && j == 118,
                _ => false,
            };
            let tile = glyphs[(i * 7 + j + if changes { k } else { 0 }) % glyphs.len()];
            let width = tile.bounds.size.width.0;
            let height = tile.bounds.size.height.0;
            if j == 72 {
                advance = 0.;
            }
            scene.insert_primitive(MonochromeSprite {
                order: 0,
                animation: Default::default(),
                tile,
                bounds: bounds(
                    x + 10. + advance * s,
                    y + 24. + (j / 72) as f32 * 22. * s - height as f32 * s,
                    width as f32 * s,
                    height as f32 * s,
                ),
                content_mask: mask,
                color: rgba(0x222222ff).into(),
                transformation: TransformationMatrix::unit(),
            });
            advance += (width + 2) as f32;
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
    for (w, h) in [(0, 0)] {
        for n in 0..7 {
            let mut r = CpuRenderer::default();
            let glyphs = glyphs(&r, w, h);
            let len = 16;
            let side = 1200;
            let scenes: Vec<_> = (0..len).map(|k| scene(n, k, &glyphs, w, h)).collect();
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
            for i in 0..120 {
                draw(i);
            }
            println!(
                "{} {} {} {} {}",
                side,
                n,
                w,
                start.elapsed().as_micros(),
                pixels
                    .iter()
                    .fold(0u64, |h, p| h.wrapping_mul(65599).wrapping_add(*p as u64))
            );
        }
    }
}
