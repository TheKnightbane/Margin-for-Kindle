use super::*;
use std::path::PathBuf;
use std::fs::read_to_string;
#[derive(Clone,Debug)] pub struct Book { pub path:PathBuf, pub title:String, pub author:String, pub progress:Option<f32> }
pub fn book(path:PathBuf)->Book{
 let title=path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
 Book{path,title,author:String::new(),progress:None}
}
pub fn load(demo:bool,p:&Value)->Vec<Book>{
 if demo{return [("North Sea","Helena Lake",0.42),("High Tide","Ellis Reed",0.36),("Firelight","L. Palmer",0.81),("The Crossing","Jon Fields",0.13),("Solstice","Mira Bell",0.23)].map(|(a,b,p)|Book{path:PathBuf::new(),title:a.into(),author:b.into(),progress:Some(p)}).into_iter().collect()}
 let meta=json_file("catalog.json");
 let mut seen=std::collections::HashSet::new();
 let local=meta.as_object().into_iter().flat_map(|o|o.keys()).map(String::as_str);
 let saved=p["recent"].as_array().into_iter().flatten().filter_map(|k|k.as_str());
 saved.chain(local).map(PathBuf::from)
 .filter(|k|k.starts_with("/mnt/us")&&!k.components().any(|c|c==std::path::Component::ParentDir)&&seen.insert(k.clone())&&k.is_file()).take(13)
 .map(|path|{let mut b=book(path);enrich(&mut b,p,&meta);b}).collect()
}
pub fn r(x:i32,y:i32,w:i32,h:i32)->Rect{Rect{x,y,w,h}}
use fontdue::Font;
pub fn round(c:&mut Canvas,a:Rect,radius:i32,v:u8){
 for y in 0..a.h{let d=(radius-y.min(a.h-1-y)).max(0);let dx=radius-(((radius*radius-d*d)as f32).sqrt().round()as i32);c.fill(r(a.x+dx,a.y+y,a.w-2*dx,1),v)}
}
pub fn center(c:&mut Canvas,f:&Font,t:&str,s:f32,x:i32,y:i32,w:i32,v:u8){
 let l=ui::fit(f,s,t,w);c.text(f,s,x+(w-ui::width(f,s,&l))/2,y,v,&l);
}
pub fn cover(c:&mut Canvas,a:Rect,b:&Book,f:&Font){
 if super::thumb(c,a,b){return}
 // Tiny LRU of the rendered fallback artwork. New real covers always win.
 thread_local! {static PLATES:std::cell::RefCell<std::collections::VecDeque<((String,String,i32,i32),Vec<u8>)>>=Default::default();}
 let k=(b.title.clone(),b.author.clone(),a.w,a.h);
 if PLATES.with(|q|{
 let q=q.borrow();
 if let Some((_,px))=q.iter().find(|(id,_)|*id==k){
 for(y,src)in px.chunks_exact(a.w as usize).enumerate(){
 let i=(a.y as usize+y)*c.w+a.x as usize;c.px[i..i+src.len()].copy_from_slice(src)
 }true}else{false}
 }){return}
 paint_plate(c,a,b,f);
 let mut pixels=Vec::with_capacity((a.w*a.h)as usize);
 for y in a.y..a.y+a.h{let i=y as usize*c.w+a.x as usize;pixels.extend_from_slice(&c.px[i..i+a.w as usize]);}
 PLATES.with(|q|{let mut q=q.borrow_mut();if q.len()>=10{q.pop_front();}q.push_back((k,pixels));});
}
fn paint_plate(c:&mut Canvas,a:Rect,b:&Book,f:&Font){
 let seed=b.title.bytes().fold(0u32,|n,x|n.wrapping_mul(31).wrapping_add(x as u32));
 let phase=(seed%99)as f32;
 let variant=((seed>>2) ^ (seed>>19))%5;
 // Bookplates keep missing artwork easy to distinguish at thumbnail size.
 if variant>=3 {
    let (paper,print)=if variant==3{(240,16)}else{(38,250)};
    c.fill(a,paper);
    let margin=a.w/18;
    c.frame(r(a.x+margin,a.y+margin,a.w-2*margin,a.h-2*margin),2,print);
    let sz=a.w as f32*0.125;
    let lines=ui::wrap(f,sz,&b.title,a.w-4*margin,2);
    for(j,l) in lines.iter().enumerate(){
        center(c,f,l,sz,a.x+margin,a.y+a.h/5+(sz*1.12)as i32*j as i32,a.w-2*margin,print);
    }
    let mid=a.x+a.w/2;
    let base=a.y+a.h*56/100;
    let radius=a.w*29/100;
    if variant==3{
        round(c,r(mid-radius,base-radius,2*radius,2*radius),radius,print);
        for j in 0..7{
            let y=base+j*radius/7;
            for x in -radius..=radius{
                let wave=((x as f32*6./radius as f32+j as f32*0.48).sin()*radius as f32*0.071)as i32;
                c.fill(r(mid+x,y+wave,1,2+j*radius/84),paper);
            }
        }
    }else{
        for i in 0..5{
            let edge=radius-i*radius/6;
            for j in 0..edge {
                for k in [-1,1] {
                    c.fill(r(mid+k*j,base-edge+j,3,4),print);
                    c.fill(r(mid+k*j,base+edge-j,3,4),print);
                }
            }
        }
    }
    center(c,f,&b.author.to_uppercase(),(a.w as f32*0.074).min(24.),a.x+2*margin,a.y+a.h*89/100,a.w-4*margin,print);
    return
 }
 let ink=[12,35,54][variant as usize];
 c.fill(a,ink);
 let mid=a.x+a.w/2;
 let rad=a.w/6;
 let sun=mid+((seed>>8)%5)as i32*a.w/13-2*a.w/13;
 let horizon=a.y+a.h*55/100;
 for y in a.h/3..a.h*4/5{
 let shade=(ink as i32+((y-a.h/3)*420/a.h)).min(221) as u8;
 c.fill(r(a.x,a.y+y,a.w,1),shade);
 }
 round(c,r(sun-rad,horizon-rad,rad*2,rad*2),rad,249);
 for x in 0..a.w{
 let t=x as f32/a.w as f32;
 for k in 0..3{
 let p=phase+2.4*k as f32;
 let curve=match variant{
 0=>0.12*(t*4.+p).sin()+0.018*(t*33.).cos(),
 1=>0.22*((t*3.+p).fract()-0.5).abs()-0.08,
 _=>0.03*(t*9.+p).sin()+0.016*(t*21.).sin()
 };
 let y=(a.h as f32*(0.57+0.082*k as f32+curve))as i32;
 c.fill(r(a.x+x,a.y+y,1,a.h-y-10),[146,73,ink][k]);
 if variant==2&&k>0&&x%12==6{for n in 0..6{c.fill(r(a.x+x-n,a.y+y-23+n*4,2*n+1,5),[146,73,ink][k])}}
 }}
 let title=(a.w as f32*0.125).min(34.);
 for(i,l)in ui::wrap(f,title,&b.title,a.w-22,2).iter().enumerate(){center(c,f,l,title,a.x+6,a.y+a.h/8+(title*1.08)as i32*i as i32,a.w-12,255)}
 c.fill(r(mid-a.w/9,a.y+a.h*31/100,2*a.w/9,2),210);
 center(c,f,&b.author.to_uppercase(),(a.w as f32*0.077).min(20.),a.x+7,a.y+a.h-a.h/15,a.w-14,255);
}
// The final pass in App::paint flips ink and paper. Protect only the artwork.
pub fn jacket(c:&mut Canvas,a:Rect,b:&Book,face:&Font,dark:bool){
    cover(c,a,b,face);
    if dark {
        for y in a.y..a.y+a.h {
            let start=y as usize*c.w+a.x as usize;
            for p in &mut c.px[start..start+a.w as usize]{*p=255-*p}
        }
    }
}
pub fn draw(c:&mut Canvas,f:&Fonts,msg:&str,b:&[Book],dark:bool)->Vec<(Rect,Hit)>{
    use design::{icon,Icon,meter};
    let face=reader::serif().unwrap_or(&f.bold);
    let mut h=Vec::new();
    wallpaper::paint(c,dark);
    icon(c,Icon::Book,54,44,0);
    c.text(face,83.,142,102,0,"Margin");
    let charge=read_to_string("/sys/class/power_supply/bd71827_bat/capacity").ok()
        .and_then(|v|v.trim().parse::<u8>().ok()).filter(|n|*n<=100);
    if let Some(n)=charge {
            center(c,&f.bold,"Quick tour",34.,740,88,248,25);
            h.push((r(740,21,248,108),Hit::Row(35)));
            c.fill(r(992,49,2,54),150);
            center(c,&f.bold,&format!("{n}%"),34.,1000,88,115,0);
            c.frame(r(1119,58,59,34),4,0);
            c.fill(r(1180,68,5,14),0);
            c.fill(r(1126,65,n as i32*45/100,20),0)
    } else {
        center(c,&f.bold,"Quick tour   ›",34.,918,88,266,10);
        h.push((r(918,21,266,108),Hit::Row(35)));
    }
    let card=r(50,365,1136,509);
    if let Some(v)=b.first(){
        let a=r(67,412,322,446);
        c.fill(r(65,409,339,462),150);
        c.fill(r(57,402,342,464),255);
        jacket(c,a,v,face,dark);
        c.frame(a,2,50);
        let p=v.progress.unwrap_or(0.);
        let started=p>0.;
        c.text(&f.bold,28.,460,536,55,if started{"CONTINUE READING"}else{"FROM YOUR LIBRARY"});
        let size=if ui::width(face,70.,&v.title)<=716 {70.}else{51.};
        let lines=ui::wrap(face,size,&v.title,718,2);
        for (i,l) in lines.iter().enumerate(){c.text(face,size,457,if size>60.{624}else{595+i as i32*55},0,l);}
        c.text(&f.regular,36.,460,697,50,&ui::fit(&f.regular,36.,&v.author,711));
        if started {
            meter(c,r(460,728,586,12),p);
            center(c,&f.bold,&format!("{:.0}%",p*100.),32.,1058,747,120,0);
        }
        design::control(c,f,r(459,770,719,98),if started{"Resume   ›"}else{"Start reading   ›"},39.,true);
        h.push((card,Hit::Book(0)));
    } else {
        center(c,face,"Welcome to Margin",68.,52,590,1132,0);
        center(c,&f.regular,"Choose a book to start reading.",40.,52,685,1132,55);
        design::control(c,f,r(255,740,726,115),"Open library   ›",39.,true);
        h.push((card,Hit::Row(1)));
    }
    c.text(face,55.,52,967,0,"On your shelf");
    if b.len()>5{
        for (x,label,hit) in [(923,"‹",Hit::Prev),(1060,"›",Hit::Next)]{
            let a=r(x,895,124,94);
            design::control(c,f,a,label,53.,false);
            h.push((a,hit));
        }
    } else {
        center(c,&f.bold,"All books   ›",33.,919,961,268,10);
        h.push((r(908,894,280,98),Hit::Row(1)));
    }
    if b.len()<=1{
        icon(c,Icon::Shelf,586,1090,65);
        center(c,face,"Room for more",54.,52,1235,1132,0);
        center(c,&f.regular,if portable::enabled(){"Copy EPUBs to Books or documents over USB."}else{"Add EPUBs by USB or connect to Calibre below."},36.,52,1305,1132,45);
    }
    for (i,v) in b.iter().enumerate().skip(1).take(4){
        let x=52+(i as i32-1)*290;
        jacket(c,r(x+17,1010,226,307),v,face,dark);
        center(c,&f.bold,&v.title,32.,x,1362,262,0);
        center(c,&f.regular,&v.author,28.,x,1401,262,55);
        if let Some(p)=v.progress{meter(c,r(x+18,1423,224,8),p)}
        h.push((r(x,1000,262,443),Hit::Book(i)));
    }
    c.fill(r(0,1472,1236,176),245);
    c.fill(r(0,1472,1236,3),55);
    let items=if portable::enabled(){[(Icon::Shelf,"Library",1),(Icon::Book,"Series",70),(Icon::Stats,"Activity",77),(Icon::Adjust,"Settings",4)]}else{[(Icon::Shelf,"Library",1),(Icon::Cloud,"Calibre",26),(Icon::Search,"Z-Library",37),(Icon::Adjust,"Settings",4)]};
    for (j,(glyph,label,id)) in items.into_iter().enumerate(){
        let x=309*j as i32;
        icon(c,glyph,x+122,1501,0);
        center(c,&f.bold,label,33.,x,1613,309,0);
        h.push((r(x,1472,309,176),Hit::Row(id)));
    }
    if !msg.is_empty(){
        round(c,r(54,1360,1128,97),22,8);
        center(c,&f.bold,msg,32.,72,1420,1092,255);
    }
    h
}
