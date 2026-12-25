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
    let edge=ContentMask{bounds:Bounds::new(point(px(0.),px(0.)),size(px(1200.),px(800.)))};
    let text=|scene:&mut Scene,x:f32,y:f32,count:usize| {
        for j in 0..count {
            scene.insert_primitive(MonochromeSprite{order:0,animation:Default::default(),bounds:bounds(x+8.*j as f32,y,7.,12.),content_mask:mask,color:rgba(0x303641ff).into(),tile:glyphs[j%24],transformation:TransformationMatrix::unit()});
        }
    };
    let n=if mode==0 {1}else{4};
    for i in 0..n {
        let w=if n==1 {1136.} else {546.};
        let h=if n==1 {680.} else {302.};
        let dx=32.+(i%2) as f32*586.;
        let dy=70.+(i/2) as f32*384.;
        text(&mut scene,dx,dy-30.,39);
        for line in 0..=4 {
            let y=dy+line as f32*h/4.;
            scene.insert_primitive(Quad{bounds:bounds(dx,y,w,1.),content_mask:mask,background:rgba(0x96a8b83f).into(),..Quad::default()});
        }
        let count=if mode==2 {1} else {3};
        for series in 0..count {
            let mut path=PathBuilder::fill();
            let at=|x:usize,offset:f32|{
                let u=x as f32/160.;
                let t=u*20.+k as f32*0.06+i as f32+series as f32*2.;
                point(px(dx+w*u),px(dy+h*(0.5+0.22*t.sin()+0.09*(t*2.7).cos()+0.023*(t*9.).sin())+offset))
            };
            path.move_to(at(0,0.));
            for x in 1..=160 { path.line_to(at(x,0.)); }
            if mode==2 {
                path.line_to(point(px(dx+w),px(dy+h)));path.line_to(point(px(dx),px(dy+h)));
            } else {
                for x in (0..=160).rev(){path.line_to(at(x,2.));}
            }
            path.close();
            let color=rgba([0x2196f3c8,0x33b568cc,0xf39a3acc][series]);
            scene.insert_primitive(PaintedPath::new(path.build().unwrap(),1.,edge,color.into()));
        }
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
            for i in 0..48 {draw(i);}
            println!("{} {} {} {} {}",side,n,len,start.elapsed().as_micros(),pixels.iter().fold(0u64,|h,p|h.wrapping_mul(65599).wrapping_add(*p as u64)));
    }
}
