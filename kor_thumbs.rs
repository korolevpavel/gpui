use gpui::*;
use gpui_renderer_cpu::{CpuRenderer, Canvas};
use std::time::Instant;

fn photo(r:&CpuRenderer,id:usize,w:i32,h:i32)->AtlasTile{
 let mut pixels=Vec::new();
 for y in 0..h{
   for x in 0..w{
     pixels.extend_from_slice(&[(x+y*2+id as i32*17) as u8,(y*3+x/2) as u8,((x^y)%251) as u8,255]);
   }
 }
 let key=AtlasKey::Image(RenderImageParams{image_id:ImageId(id),frame_index:0});
 r.sprite_atlas().get_or_insert_with(key,&mut || Ok(Some((size(DevicePixels(w),DevicePixels(h)),pixels.clone().into())))).unwrap().unwrap()
}

fn scene(mode: usize, k:usize, wallpaper:AtlasTile, tiles:&[AtlasTile],round:bool) -> Scene {
    let mut scene = Scene::default();
    let bounds=|x:f32,y:f32,w:f32,h:f32| Bounds{origin:point(x.into(),y.into()),size:size(w.into(),h.into())};
    let frame=bounds(0.,0.,1200.,800.);
    let mask=ContentMask{bounds:frame};
    let image=|tile,bounds,opacity,rad:f32| PolychromeSprite{order:0,corner_curve:Default::default(),pad:0,tile,grayscale:false.into(),opacity,bounds,content_mask:mask,corner_radii:Corners::all(rad.into())};
    scene.insert_primitive(image(wallpaper,frame,1.,0.));
    let (cols,count,side,gap)=match mode {0=>(8,48,124,9),1=>(10,80,96,5),2=>(12,120,88,7),3=>(16,192,64,7),_=>(20,300,48,8)};
    let start=(1200-cols*(side+gap))/2;
    let dy=k as i32*4;
    for i in 0..count {
        let b=bounds((start+i%cols*(side+gap)) as f32,(i/cols*(side+gap)-dy) as f32,side as f32,side as f32);
        scene.insert_primitive(image(tiles[i as usize],b,1.,if round {8.}else{0.}));
    }
    scene.finish();
    scene
}
fn main(){
 for n in 0..5 {
    for premult in [false,true]{
    let mut r=CpuRenderer::default();
    let wallpaper=photo(&r,0,1200,800);
    let tiles:Vec<_>=(1..=[48,80,120,192,300][n]).map(|id| photo(&r,id,183,183)).collect();
    let len=16;
    let side=1200;
    let scenes:Vec<_>=(0..len).map(|k|scene(n,k,wallpaper,&tiles,premult)).collect();
            let mut pixels=vec![0;side*800];
            let mut draw=|i:usize| {
                let d=r.draw(&scenes[i%len],Canvas::new(&mut pixels,side,800),1);
                assert!(!d.is_empty());
                std::hint::black_box(&pixels);
            };
            for i in 0..16 {draw(i);}
            let start=Instant::now();
            for i in 0..48 {draw(i);}
            println!("{} {} {} {} {}",side,n,premult as u8,start.elapsed().as_micros(),pixels.iter().fold(0u64,|h,p|h.wrapping_mul(65599).wrapping_add(*p as u64)));
        }
    }
}
