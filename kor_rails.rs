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
    let stops=[0x4ca1f4ff,0xd78de9ff,0x68cc80ff,0xfa8579ff,0xeb9561ff,0x36cee3ff,0x8897ebff];
    for i in 0..14 {
        let y=64.*(i as f32)-k as f32*3.25;
        let ix=if mode==0 {0}else{i%7};
        let gradient=linear_gradient(90.,linear_color_stop(rgba(stops[ix]),0.),linear_color_stop(rgba(stops[(ix+2)%7]),1.));
        let quad=|b,rad:f32,background| Quad{bounds:b,content_mask:mask,background,corner_radii:Corners::all(rad.into()),..Quad::default()};
        if mode==2 {
            scene.insert_primitive(quad(bounds(14.,y+4.,344.,56.),12.,gradient));
        }
        scene.insert_primitive(quad(bounds(22.,y+8.,48.,48.),24.,if mode==2{rgba(0x288bd4ff).into()}else{gradient}));
        for (x,top,n,c) in [(39.,26.,2,0xffffffff),(84.,13.,13,0x304050ff),(84.,34.,27,0x8190a0ff),(304.,13.,5,0xa0a0a0ff)] {
            for j in 0..n {
                scene.insert_primitive(MonochromeSprite{order:0,animation:Default::default(),tile:glyphs[(i*7+j)%glyphs.len()],bounds:bounds(x+j as f32*8.,y+top,7.,12.),content_mask:mask,color:rgba(c).into(),transformation:TransformationMatrix::unit()});
            }
        }
        if i%2==0 {scene.insert_primitive(quad(bounds(320.,y+33.,18.,18.),9.,rgba(0x2196f3ff).into()));}
    }
    scene.finish();
    scene
}
fn main(){
 for n in 0..3 {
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
            for i in 0..160 {draw(i);}
            println!("{} {} {} {} {}",side,n,len,start.elapsed().as_micros(),pixels.iter().fold(0u64,|h,p|h.wrapping_mul(65599).wrapping_add(*p as u64)));
    }
}
