use gpui::*;
use gpui_renderer_cpu::{CpuRenderer, Canvas};
use std::time::Instant;

fn glyphs(r:&CpuRenderer,width:i32,height:i32)->Vec<AtlasTile> {
    (0..24).map(|id|{
        let p=RenderGlyphParams{font_id:FontId(0),glyph_id:GlyphId(id),font_size:Pixels::from(14.),subpixel_variant:Point::default(),scale_factor:1.,is_emoji:false,subpixel_rendering:false,dilation:0};
        let pixels: Vec<u8> = (0..(width*height) as u32).map(|k|if (k%7==1 || k%7==5 || (k/7==id%8+2 && k%7>0 && k%7<6)) && k/7 > 0 && k/7 < 11 {220} else {0}).collect();
        r.sprite_atlas().get_or_insert_with(AtlasKey::Glyph(p),&mut || Ok(Some((size(DevicePixels(width),DevicePixels(height)),pixels.clone().into())))).unwrap().unwrap()
    }).collect()
}
fn scene(mode: usize, k:usize, glyphs:&[AtlasTile],width:i32,height:i32) -> Scene {
    let mut scene = Scene::default();
    let bounds=|x:f32,y:f32,w:f32,h:f32| Bounds{origin:point(x.into(),y.into()),size:size(w.into(),h.into())};
    let frame=bounds(0.,0.,1200.,800.);
    let mask=ContentMask{bounds:frame};
    scene.insert_primitive(Quad{bounds:frame,content_mask:mask,background:rgba(0xfafafaff).into(),..Quad::default()});
    let dx=k as f32*0.75;
    let (shift,scroll,s)=match mode {0=>(0.,dx,1.),1=>(dx,0.,1.),2=>(dx,dx*0.5,1.),3=>(0.,dx,1.+dx*0.01),_=>(0.,k as f32,1.)};
    for i in 0..13 {
        let x=40.+shift;
        let y=4.+i as f32*64.-scroll;
        scene.insert_primitive(Quad{bounds:bounds(x,y,1088.,60.),content_mask:mask,background:rgba(0xfefeffff).into(),corner_radii:Corners::all(ScaledPixels(10.)),..Quad::default()});
        let len=if width==7 {170}else{60};
        for j in 0..len {
            scene.insert_primitive(MonochromeSprite{order:0,animation:Default::default(),tile:glyphs[(i*7+j)%glyphs.len()],bounds:bounds(x+10.+(j%100) as f32*(width+1) as f32*s,y+12.+(j/100) as f32*22.*s,width as f32*s,height as f32*s),content_mask:mask,color:rgba(0x222222ff).into(),transformation:TransformationMatrix::unit()});
        }
    }
    scene.finish();
    scene
}
fn main(){
 for (w,h) in [(7,12),(14,24),(16,32),(20,32)] { for n in 0..5 {
    let mut r=CpuRenderer::default();
    let glyphs=glyphs(&r,w,h);
    let len=16;
    let side=1200;
    let scenes:Vec<_>=(0..len).map(|k|scene(n,k,&glyphs,w,h)).collect();
            let mut pixels=vec![0;side*800];
            let mut draw=|i:usize| {
                let d=r.draw(&scenes[i%len],Canvas::new(&mut pixels,side,800),1);
                assert!(!d.is_empty());
                std::hint::black_box(&pixels);
            };
            for i in 0..16 {draw(i);}
            let start=Instant::now();
            for i in 0..48 {draw(i);}
            println!("{} {} {} {} {}",side,n,w,start.elapsed().as_micros(),pixels.iter().fold(0u64,|h,p|h.wrapping_mul(65599).wrapping_add(*p as u64)));
    }
}}
