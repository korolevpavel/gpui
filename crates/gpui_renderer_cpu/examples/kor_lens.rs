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
            .push((scene.shadows.len(), elapsed, regions.len()));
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
    frame: usize,
    mode: usize,
}
impl Render for Messages {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let k = self.frame % 16;
        let mode = self.mode;
        canvas(
            |_, _, _| (),
            move |_, _, window, _| {
                let (count, width, height, radius, blur, dy) = match mode {
                    0 => (1, 172., 44., 22., 3., 7.),
                    1 => (1, 94., 44., 22., 3., 7.),
                    2 => (11, 676., 58., 12., 8., 3.),
                    3 => (3, 720., 212., 24., 16., 6.),
                    4 => (1, 648., 590., 24., 14., 7.),
                    5 => (11, 676., 58., 12., 0., 3.),
                    6 => (8, 156., 60., 20., 5., 4.),
                    _ => (1, 320., 56., 28., 3., 7.),
                };
                for i in 0..count {
                    let b = Bounds::new(
                        point(px(30. + k as f32), px(28. + i as f32 * (height + 8.))),
                        size(px(width), px(height)),
                    );
                    let radii = Corners::all(px(radius));
                    window.paint_quad(fill(b, rgb(0xe4e9f1)).corner_radii(px(radius)));
                    let shade = BoxShadow {
                        color: rgba(0x00000010).into(),
                        offset: point(px(0.), px(dy)),
                        blur_radius: px(blur),
                        spread_radius: px(0.),
                        inset: mode != 6,
                    };
                    if mode == 6 {
                        window.paint_drop_shadows(b, radii, &[shade]);
                    } else {
                        window.paint_inset_shadows(b, radii, &[shade]);
                    }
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
    let window = cx.open_window(size(px(800.), px(800.)), |_, _| Messages {
        frame: 0,
        mode: 0,
    });
    cx.run_until_parked_with_frame();
    for mode in 0..8 {
        for k in 0..if out.is_some() { 32 } else { 64 } {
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
                let (shadows, ns, regions) = stats.draws[0];
                assert!(shadows > 0 && regions > 0);
                if let Some(writer) = &mut out {
                    for pixel in &stats.pixels {
                        writer.write_all(&pixel.to_le_bytes()).unwrap();
                    }
                }
                println!("{mode} {k} {shadows} {ns} {regions} {}", stats.pixels.len());
            }
        }
    }
}
