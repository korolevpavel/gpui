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
    let (shift,scroll,s)=if mode==4 {(0.,dx,1.)} else {(0.,0.,1.)};
    for i in 0..13 {
        let x=40.+shift;
        let y=4.+i as f32*64.-scroll;
        scene.insert_primitive(Quad{bounds:bounds(x,y,1088.,60.),content_mask:mask,background:rgba(0xfefeffff).into(),corner_radii:Corners::all(ScaledPixels(10.)),..Quad::default()});
        let len=170;
        for j in 0..len {
            let changed=match mode {0=>j==69 && (i==1 || i==11),1=>j==69 && i%3==0,2=>j>=65 && j<=69 && i%4==0,3=>j==70 && i==6,4=>false,_=>i==5 || i==8};
            let delta=if changed {k}else{0};
            scene.insert_primitive(MonochromeSprite{order:0,animation:Default::default(),tile:glyphs[(i*7+j+delta)%glyphs.len()],bounds:bounds(x+10.+(j%100) as f32*8.*s,y+12.+(j/100) as f32*22.*s,7.*s,12.*s),content_mask:mask,color:rgba(0x222222ff).into(),transformation:TransformationMatrix::unit()});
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
