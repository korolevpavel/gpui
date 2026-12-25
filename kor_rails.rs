use gpui::{Quad, point, size, rgba, Bounds, ContentMask, Scene, linear_gradient, linear_color_stop};
use gpui_renderer_cpu::{CpuRenderer, Canvas};
use std::time::Instant;

fn scene(side: usize, n: usize, angle: f32, frame: usize, translucent: bool) -> Scene {
    let mut scene = Scene::default();
    let bounds=|x:f32,y:f32,w:f32,h:f32| Bounds{origin:point(x.into(),y.into()),size:size(w.into(),h.into())};
    let frame_bounds=bounds(0.,0.,side as f32,800.);
    let mask=ContentMask{bounds:frame_bounds};
    scene.insert_primitive(Quad{bounds:frame_bounds,content_mask:mask,background:rgba(0xfafafaff).into(),..Quad::default()});
    let step = 800.0/n as f32;
    for i in 0..n+1 {
        let y=step*(i as f32)-frame as f32*1.25;
        let alpha=if translucent {0x8c} else {0xff};
        let from=rgba(0x2080fc00|alpha);
        let to=rgba(0x7972deff);
        let background=linear_gradient(angle,linear_color_stop(from,0.07),linear_color_stop(to,0.92));
        scene.insert_primitive(Quad{bounds:bounds(26.25,y+1.,376.5,step-4.),content_mask:mask,background,corner_radii:gpui::Corners::all(7.0.into()),..Quad::default()});
        for j in 0..3 {
            let width=if j==0 {75.}else{125.+(i%5) as f32*20.};
            scene.insert_primitive(Quad{bounds:bounds(46.,y+5.+j as f32*step*0.22,width,3.),content_mask:mask,background:rgba(0xfefeffc1).into(),..Quad::default()});
        }
    }
    scene.finish();
    scene
}

fn main() {
    for (side,n) in [(1200,12),(1200,24),(1200,6)] {
        for len in [2,16] {
            let scenes:Vec<_>=(0..len).map(|k|scene(side,n,90.,k,len==16)).collect();
            let mut r=CpuRenderer::default();
            let mut pixels=vec![0;side*800];
            let mut draw=|i:usize| {
                let d=r.draw(&scenes[i%len],Canvas::new(&mut pixels,side,800),1);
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
