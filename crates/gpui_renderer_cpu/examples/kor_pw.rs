use gpui::*;
use gpui_renderer_cpu::{Canvas, CpuRenderer};
use std::{borrow::Cow, cell::RefCell, io::Write, rc::Rc, time::Instant};

#[derive(Default)]
struct Stats {
    pixels: Vec<u32>,
    draws: Vec<(usize, u128, usize)>,
}
struct Probe {
    cpu: CpuRenderer,
    stats: Rc<RefCell<Stats>>,
}
impl PlatformHeadlessRenderer for Probe {
    fn render_scene_to_image(
        &mut self,
        scene: &Scene,
        size: Size<DevicePixels>,
    ) -> anyhow::Result<BgraImage> {
        self.render_scene(scene, size)?;
        let bytes = self
            .stats
            .borrow()
            .pixels
            .iter()
            .flat_map(|x| x.to_le_bytes())
            .collect();
        BgraImage::from_bgra(size.width.0 as u32, size.height.0 as u32, bytes)
    }
    fn render_scene(&mut self, scene: &Scene, size: Size<DevicePixels>) -> anyhow::Result<()> {
        let (w, h) = (size.width.0 as usize, size.height.0 as usize);
        let mut stats = self.stats.borrow_mut();
        stats.pixels.resize(w * h, 0);
        let t = Instant::now();
        let regions = self
            .cpu
            .draw(scene, Canvas::new(&mut stats.pixels, w, h), 1);
        let elapsed = t.elapsed().as_nanos();
        stats
            .draws
            .push((scene.polychrome_sprites.len(), elapsed, regions.len()));
        Ok(())
    }
    fn sprite_atlas(&self) -> Rc<dyn PlatformAtlas> {
        self.cpu.sprite_atlas().clone()
    }
    fn supports_backdrop_effects(&self) -> bool {
        false
    }
}
struct Messages {
    image: std::sync::Arc<Vec<std::sync::Arc<RenderImage>>>,
    frame: usize,
    mode: usize,
}
impl Render for Messages {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let k = self.frame % 16;
        let mode = self.mode;
        let image = self.image.clone();
        canvas(
            |_, _, _| (),
            move |_, _, window, _| {
                let (cols, rows, step) = [
                    (6, 3, 54.),
                    (14, 5, 48.),
                    (15, 10, 48.),
                    (30, 20, 32.),
                    (15, 10, 48.),
                    (30, 20, 32.),
                ][mode];
                for i in 0..cols * rows {
                    let moving = i == cols * rows / 2 || (mode == 3 && i % 115 == 0);
                    let offset = if mode >= 4 { k as f32 * 0.5 } else { 0. };
                    let side = step - 10.;
                    let b = Bounds::new(
                        point(
                            px(18. + (i % cols) as f32 * step),
                            px(18. + (i / cols) as f32 * step - offset),
                        ),
                        size(px(side), px(side)),
                    );
                    let opacity = if mode < 4 && moving {
                        0.2 + k as f32 / 20.
                    } else {
                        1.
                    };
                    window.with_element_opacity(Some(opacity), |window| {
                        window
                            .paint_image(
                                b,
                                b,
                                Corners::all(px(side / 2.)),
                                image[i].clone(),
                                0,
                                false,
                            )
                            .unwrap()
                    });
                }
            },
        )
        .size_full()
    }
}
fn main() {
    let mut out = std::env::var("OUT_PIXELS")
        .ok()
        .map(|p| std::io::BufWriter::new(std::fs::File::create(p).unwrap()));
    let stats = Rc::new(RefCell::new(Stats::default()));
    let shared = stats.clone();
    let mut cx = TestAppContext::builder()
        .with_text_system(gpui_platform::current_text_system())
        .with_renderer_factory(move || {
            Ok(Some(Box::new(Probe {
                cpu: CpuRenderer::default(),
                stats: shared.clone(),
            })))
        })
        .build();
    cx.update(|cx: &mut App| {
        cx.text_system()
            .add_fonts(vec![Cow::Borrowed(include_bytes!(
                "../../../assets/fonts/ibm-plex-sans/IBMPlexSans-Regular.ttf"
            ))])
    })
    .unwrap();
    let image = std::sync::Arc::new(
        (0..600u32)
            .map(|id| {
                let bytes = (0..80u32 * 80)
                    .flat_map(|i| {
                        ((i + id * 23451).wrapping_mul(2654435761) | 0xff000000).to_le_bytes()
                    })
                    .collect::<Vec<_>>();
                let frame =
                    ImageFrame::from_bgra(80, 80, bytes, std::time::Duration::ZERO).unwrap();
                std::sync::Arc::new(RenderImage::from_frames([frame]))
            })
            .collect(),
    );
    let window = cx.open_window(size(px(1200.), px(800.)), move |_, _| Messages {
        image,
        frame: 0,
        mode: 0,
    });
    cx.run_until_parked_with_frame();
    for mode in 0..6 {
        for k in 0..if out.is_some() { 20 } else { 64 } {
            stats.borrow_mut().draws.clear();
            window
                .update(&mut cx, |this, _, cx| {
                    this.mode = mode;
                    this.frame = k;
                    cx.notify();
                })
                .unwrap();
            cx.run_until_parked_with_frame();
            let stats = stats.borrow();
            if k >= 16 {
                assert_eq!(stats.draws.len(), 1);
                let (images, ns, regions) = stats.draws[0];
                assert!(images > 0 && regions > 0);
                if let Some(writer) = &mut out {
                    for pixel in &stats.pixels {
                        writer.write_all(&pixel.to_le_bytes()).unwrap();
                    }
                }
                println!("{mode} {k} {images} {ns} {regions} {}", stats.pixels.len());
            }
        }
    }
}
