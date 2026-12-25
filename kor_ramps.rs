use gpui::{Quad, point, size, rgba, Bounds, ContentMask, Scene, linear_gradient, linear_color_stop};
use gpui_renderer_cpu::{CpuRenderer, Canvas};
use std::time::Instant;

fn scene(side: usize, n: usize, angle: f32, frame: usize, translucent: bool) -> Scene {
    let mut scene = Scene::default();
    let step = (side/n) as f32;
    for i in 0..n*n {
        let x=(i%n) as f32 *step + 0.125;
        let y=(i/n) as f32 *step + 0.25;
        let bounds=Bounds{origin:point(x.into(),y.into()),size:size((step-0.5).into(),(step-0.5).into())};
        let alpha=if translucent {0x8c} else {0xff};
        let from=rgba((0x2080fc00|alpha)^(((frame%2) as u32)<<16)^((i as u32 & 255)<<8));
        let to=rgba(0xf9b2deff);
        let background=linear_gradient(angle,linear_color_stop(from,0.07),linear_color_stop(to,0.92));
        scene.insert_primitive(Quad{bounds,content_mask:ContentMask{bounds},background,..Quad::default()});
    }
    scene.finish();
    scene
}

fn main() {
    for (side,n) in [(240,10),(360,6),(512,2),(144,1),(504,18)] {
        for len in [2,16] {
            let scenes:Vec<_>=(0..len).map(|k|scene(side,n,47.+k as f32*2.,k,len==16)).collect();
            let mut r=CpuRenderer::default();
            let mut pixels=vec![0;side*side];
            let mut draw=|i:usize| {
                let d=r.draw(&scenes[i%len],Canvas::new(&mut pixels,side,side),1);
                assert!(!d.is_empty());
                std::hint::black_box(&pixels);
            };
            for i in 0..16 {draw(i);}
            let start=Instant::now();
            for i in 0..160 {draw(i);}
            println!("{} {} {} {} {}",side,n,len,start.elapsed().as_micros(),pixels.iter().fold(0u64,|h,p|h.wrapping_mul(65599).wrapping_add(*p as u64)));
        }
    }
}
