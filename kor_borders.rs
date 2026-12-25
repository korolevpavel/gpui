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

fn scene(mode: usize, k:usize, wallpaper:AtlasTile,premult:bool) -> Scene {
    let mut scene = Scene::default();
    let bounds=|x:f32,y:f32,w:f32,h:f32| Bounds{origin:point(x.into(),y.into()),size:size(w.into(),h.into())};
    let frame=bounds(0.,0.,1200.,800.);
    let mask=ContentMask{bounds:frame};
    let image=|tile,bounds,opacity,rad:f32| PolychromeSprite{order:0,corner_curve:Default::default(),pad:0,tile,grayscale:false.into(),opacity,bounds,content_mask:mask,corner_radii:Corners::all(rad.into())};
    scene.insert_primitive(image(wallpaper,frame,1.,0.));
    let alpha = if premult {255}else{(k as u32+1)*14};
    let mut add=|x,y,w,h,rad,ink| {
        scene.insert_primitive(Quad{bounds:bounds(x,y,w,h),content_mask:mask,border_widths:Edges::all(ScaledPixels(1.)),border_color:rgba(0x687ea6bd).into(),background:rgba(ink|alpha).into(),corner_radii:Corners::all(ScaledPixels(rad)),..Quad::default()});
    };
    let dx=k as f32 * 0.75;
    match mode {
        0=>for i in 0..4 {add((i%2)as f32*590.+10.,(i/2)as f32*400.+12.-dx,580.,376.,12.,0x0d215600)},
        1=>for i in 0..14 {add(32.,i as f32*64.-dx,1120.,58.,12.,0x125ffe00);},
        2=>for i in 0..36 {add(235.+dx,10.+i as f32*22.,320.+(i%8)as f32*49.,18.,0.,0x50c83200);},
        _=>for i in 0..350 {add(8.+(i%25)as f32*48.,10.+(i/25)as f32*56.-dx,33.,33.,5.,0x1d6ac200);},
    }
    scene.finish();
    scene
}
fn main(){
 for n in 0..4 {
    for premult in [false,true]{
    let mut r=CpuRenderer::default();
    let wallpaper=photo(&r,0,1200,800);
    let len=16;
    let side=1200;
    let scenes:Vec<_>=(0..len).map(|k|scene(n,k,wallpaper,premult)).collect();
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
