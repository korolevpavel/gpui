use gpui::{px, point, size, rgba, Bounds, ContentMask, PathBuilder, PaintedPath, Scene};
use gpui_renderer_cpu::{CpuRenderer, Canvas};
use std::time::Instant;

fn scene(side: usize, n: usize, dy: f32, frame: usize) -> Scene {
    let mut scene = Scene::default();
    let bounds = Bounds::new(point(px(0.),px(0.)),size(px(side as f32),px(side as f32)));
    let step = (side/n) as f32;
    for i in 0..n*n {
        let x=(i%n) as f32 *step + 0.125;
        let y=(i/n) as f32 *step + dy;
        let at=|u:f32,v:f32|point(px(x+step*u),px(y+step*v));
        let mut path=PathBuilder::fill();
        path.move_to(at(0.05,0.43));
        path.line_to(at(0.92,0.09));
        path.curve_to(at(0.96,0.17),at(0.99,0.05));
        path.line_to(at(0.82,0.87));
        path.curve_to(at(0.75,0.92),at(0.81,0.97));
        path.line_to(at(0.40,0.66));
        path.line_to(at(0.77,0.28));
        path.line_to(at(0.29,0.56));
        path.line_to(at(0.05,0.49));
        path.close();
        let path=PaintedPath::new(path.build().unwrap(),1.,ContentMask{bounds},rgba(0x6080ffdb ^ (((frame%2) as u32)<<16)).into());
        if i==0 && frame==0 {eprintln!("{} {} {} {:?}",side,path.tile_count(),path.curves().len(),path.tiles().iter().map(|t|t.curve_count).take(4).collect::<Vec<_>>());}
        scene.insert_primitive(path);
    }
    scene.finish();
    scene
}

fn main() {
    for (side,n) in [(240,10),(360,6),(512,2),(144,1),(504,18)] {
        let scenes:Vec<_>=(0..16).map(|k|scene(side,n,if k < 2 {0.}else{k as f32*0.25}, k)).collect();
        for len in [2,16] {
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
