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
        stats.draws.push((
            scene.monochrome_sprites.len() + scene.subpixel_sprites.len(),
            elapsed,
            regions.len(),
        ));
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
        let mut root = div()
            .size_full()
            .bg(rgb(0xedeff2))
            .font_family("IBM Plex Sans")
            .text_size(px(13.))
            .text_color(rgb(0x202122));
        for row in 0..14 {
            let at = match mode {
                1 => 12,
                2 => 6,
                _ => 0,
            };
            let mut first = String::from(
                "Project team   We moved the video meeting to Friday at noon. Please review the notes.",
            );
            let mut second = String::from("Did the updated version work on your computer?");
            if mode < 3 && row == at && k % 2 != 0 {
                second.push('!');
            }
            if (mode != 4 && row == if mode == 1 { 0 } else { 12 })
                || ((mode == 2 || mode == 3) && row == 0)
            {
                first = format!(
                    "New messages today   {}   Delivery is expected between one and three.",
                    100 + k
                );
            }
            let y = 4. + row as f32 * 58. - if mode == 4 { k as f32 } else { 0. };
            root = root.child(
                div()
                    .absolute()
                    .left(px(14.))
                    .top(px(y))
                    .w(px(750.))
                    .h(px(54.))
                    .bg(rgb(0xffffff))
                    .rounded(px(9.))
                    .px(px(12.))
                    .py(px(4.))
                    .child(div().child(first))
                    .child(div().child(second)),
            );
        }
        root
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
    for mode in 0..5 {
        for k in 0..if out.is_some() { 32 } else { 112 } {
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
                let (glyphs, ns, regions) = stats.draws[0];
                assert!(glyphs > 900 && regions > 0);
                if let Some(writer) = &mut out {
                    for pixel in &stats.pixels {
                        writer.write_all(&pixel.to_le_bytes()).unwrap();
                    }
                }
                println!("{mode} {k} {glyphs} {ns} {regions} {}", stats.pixels.len());
            }
        }
    }
}
