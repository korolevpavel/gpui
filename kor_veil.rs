use gpui::*;
use gpui_renderer_cpu::{CpuRenderer, Canvas};
use std::time::Instant;

fn glyphs(r:&CpuRenderer)->Vec<AtlasTile> {
    (0..24).map(|id|{
        let p=RenderGlyphParams{font_id:FontId(0),glyph_id:GlyphId(id),font_size:Pixels::from(14.),subpixel_variant:Point::default(),scale_factor:1.,is_emoji:false,subpixel_rendering:false,dilation:0};
        let pixels: Vec<u8> = (0..84).map(|k|if (k%7==1 || k%7==5 || (k/7==id%8+2 && k%7>0 && k%7<6)) && k/7 > 0 && k/7 < 11 {220} else {0}).collect();
        r.sprite_atlas().get_or_insert_with(AtlasKey::Glyph(p),&mut || Ok(Some((size(DevicePixels(7),DevicePixels(12)),pixels.clone().into())))).unwrap().unwrap()
    }).collect()
}
fn scene(mode: usize, k:usize, glyphs:&[AtlasTile]) -> Scene {
    let mut scene = Scene::default();
    let bounds=|x:f32,y:f32,w:f32,h:f32| Bounds{origin:point(x.into(),y.into()),size:size(w.into(),h.into())};
    let frame=bounds(0.,0.,1200.,800.);
    let mask=ContentMask{bounds:frame};
    scene.insert_primitive(Quad{bounds:frame,content_mask:mask,background:rgba(0xfafafaff).into(),..Quad::default()});
    let dx=k as f32*0.75;
    for i in 0..13 {
        let x=22.;let y=12.+i as f32*61.;
        scene.insert_primitive(Quad{bounds:bounds(x,y,1084.,53.),content_mask:mask,background:rgba(0xfafbfaff).into(),corner_radii:Corners::all(ScaledPixels(12.)),..Quad::default()});
        for j in 0..96 {
            scene.insert_primitive(MonochromeSprite{order:0,animation:Default::default(),tile:glyphs[(i*7+j)%glyphs.len()],bounds:bounds(x+10.+j as f32*8.,y+18.,7.,12.),content_mask:mask,color:rgba(0x222222ff).into(),transformation:TransformationMatrix::unit()});
        }
    }
    let veil=0x12152400|((k as u32+1)*8);
    scene.insert_primitive(Quad{bounds:frame,content_mask:mask,background:rgba(veil).into(),..Quad::default()});
    let (w,h) = match mode {0=>(940.,700.),1=>(680.,540.),2=>(410.,340.),3=>(1100.,760.),4=>(0.,0.),_=>(580.,690.)};
    if w>0. {
        let x=(1200.-w)*0.5;
        let y=(800.-h)*0.5+dx;
        let fill=if mode==5 {0xfefefecc} else {0xfefefeff};
        scene.insert_primitive(Quad{bounds:bounds(x,y,w,h),content_mask:mask,background:rgba(fill).into(),corner_radii:Corners::all(ScaledPixels(16.)),..Quad::default()});
        for i in 0..12 {
            for j in 0..36 {
                scene.insert_primitive(MonochromeSprite{order:0,animation:Default::default(),tile:glyphs[(i*7+j)%glyphs.len()],bounds:bounds(x+12.+j as f32*8.,y+12.+i as f32*23.,7.,12.),content_mask:mask,color:rgba(0x232422ff).into(),transformation:TransformationMatrix::unit()});
            }
        }
    }
    scene.finish();
    scene
}
fn main(){
 for n in 0..6 {
    let mut r=CpuRenderer::default();
    let glyphs=glyphs(&r);
    let len=16;
    let side=1200;
    let scenes:Vec<_>=(0..len).map(|k|scene(n,k,&glyphs)).collect();
            let mut pixels=vec![0;side*800];
            let mut draw=|i:usize| {
                let d=r.draw(&scenes[i%len],Canvas::new(&mut pixels,side,800),1);
                assert!(!d.is_empty());
                std::hint::black_box(&pixels);
            };
            for i in 0..16 {draw(i);}
            let start=Instant::now();
            for i in 0..48 {draw(i);}
            println!("{} {} {} {} {}",side,n,len,start.elapsed().as_micros(),pixels.iter().fold(0u64,|h,p|h.wrapping_mul(65599).wrapping_add(*p as u64)));
    }
}
