// The experimental build maps both X11 output and touch through the same pixel centers.
use super::*;
static TEST_MODE:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
pub fn enabled()->bool{cfg!(feature="portable") || TEST_MODE.get().copied().unwrap_or(false)}
#[derive(Debug)]
pub struct Map{xs:Vec<usize>,ys:Vec<usize>}
fn axis(n:usize,logical:usize)->Vec<usize>{
 (0..n).map(|i|(2*i+1)*logical/(2*n)).collect()
}
impl Map{
 pub fn new(w:usize,h:usize,bpp:u8,portable:bool)->Res<Self>{
  if !matches!(bpp,8|16|32){return Err("Unsupported X11 pixel format. Expected 8, 16 or 32 bpp.".into())}
  if !portable && (w,h)!=(1236,1648){return Err("Expected PW5 portrait display".into())}
  if !(600..=1920).contains(&w)||h>2400||100*w<70*h||100*w>80*h{
    return Err("Unsupported screen shape. Try portrait mode.".into())
  }
  Ok(Self{xs:axis(w,1236),ys:axis(h,1648)})
 }
 pub fn size(&self)->(usize,usize){(self.xs.len(),self.ys.len())}
 pub fn native(&self)->bool{(self.xs.len(),self.ys.len())==(1236,1648)}
 pub fn rect(&self,a:Rect)->Res<(usize,usize,usize,usize)>{
  if a.x<0||a.y<0||a.w<=0||a.h<=0||a.x+a.w>1236||a.y+a.h>1648{return Err("Invalid redraw region".into())}
  let (w,h)=(self.xs.len(),self.ys.len());
  let x=a.x as usize*w/1236;
  let right=((a.x+a.w)as usize*w).div_ceil(1236);
  Ok((x,right-x,a.y as usize*h/1648,((a.y+a.h)as usize*h).div_ceil(1648)))
 }
 fn point(&self,x:i16,y:i16)->Option<(i16,i16)>{
  Some((*self.xs.get(x as usize)? as i16,*self.ys.get(y as usize)? as i16))
 }
 pub fn row(&self,c:&Canvas,x:usize,y:usize,dst:&mut[u8],bytes:usize){
  let src=&c.px[self.ys[y]*1236..][..1236];
  if self.native()&&bytes==1{dst.copy_from_slice(&src[x..x+dst.len()]);return}
  let xs=&self.xs[x..x+dst.len()/bytes];
  if bytes==1{for (v,&i) in dst.iter_mut().zip(xs){*v=src[i]}}
  else if bytes==2{for(v,&i)in dst.chunks_exact_mut(2).zip(xs){
   let k=src[i]as u16;v.copy_from_slice(&((k>>3)<<11|(k>>2)<<5|(k>>3)).to_le_bytes());
  }}
  else{for (v,&i) in dst.chunks_exact_mut(bytes).zip(xs){v.fill(src[i])}}
 }
}
impl Display{
 fn translate(&self,mut e:Event)->Option<Event>{
  match &mut e{
   Event::MotionNotify(b)=>{(b.event_x,b.event_y)=self.scale.point(b.event_x,b.event_y)?;},
   Event::ButtonPress(b)|Event::ButtonRelease(b)=>{
     (b.event_x,b.event_y)=self.scale.point(b.event_x,b.event_y)?;
   },_=>{}
  }
  Some(e)
 }
 pub fn wait_for_event(&self)->Res<Event>{
  loop{if let Some(e)=self.translate(self.conn.wait_for_event()?){return Ok(e)}}
 }
 pub fn poll_for_event(&self)->Res<Option<Event>>{
  while let Some(e)=self.conn.poll_for_event()?{if let Some(event)=self.translate(e){return Ok(Some(event))}}
  Ok(None)
 }
}
const TARGETS:[Rect;2]=[Rect{x:54,y:70,w:306,h:172},Rect{x:876,y:1406,w:306,h:172}];
pub fn check(d:&Display,f:&Fonts,c:&mut Canvas)->Res<bool>{
 let (w,h)=(d.scale.xs.len(),d.scale.ys.len());
 let stamp=format!("{w}x{h}-{}",d.bytes*8);
 if fs::read_to_string("touch-ok").ok().as_deref()==Some(&stamp){return Ok(true)}
 let cancel=r(380,1110,476,132);
 for (n,&target) in TARGETS.iter().enumerate(){
  c.px.fill(255);
  center(c,&f.bold,"Margin  ·  Screen check",66.,40,515,1156,0);
  center(c,&f.regular,&format!("{w} × {h}   ·   {} bits per pixel",d.bytes*8),40.,40,611,1156,50);
  center(c,&f.bold,if n==0{"Tap 1 at the top left."}else{"Tap 2 at the bottom right."},48.,40,795,1156,0);
  center(c,&f.regular,"This check closes after 30 seconds without a match.",36.,40,909,1156,42);
  design::control(c,f,cancel,"Exit",40.,false);
  design::control(c,f,target,&(n+1).to_string(),68.,true);
  d.show_all(c)?;
  let start=std::time::Instant::now();
  loop{
   if start.elapsed().as_secs()>=30{eprintln!("Touch check timed out");return Ok(false)}
   match d.poll_for_event()?{
    Some(Event::ButtonRelease(e))=>{
     let (x,y)=(e.event_x.into(),e.event_y.into());
     if cancel.contains(x,y){return Ok(false)}
     if target.contains(x,y){break}
    },
    Some(Event::DestroyNotify(_))=>return Ok(false),
    Some(Event::Expose(e)) if e.count==0=>d.show_all(c)?,
    None=>std::thread::sleep(std::time::Duration::from_millis(40)),
    _=>{}
   }
  }
 }
 fs::write("touch-ok",stamp)?;Ok(true)
}

#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn unsupported(){
  for (w,h,b) in [(0,0,8),(800,600,8),(1236,1648,24),(480,640,8),(600,2100,8),(1920,2600,32)]{assert!(Map::new(w,h,b,true).is_err())}
  assert!(Map::new(1072,1448,8,false).is_err());
 }
 #[test]fn touch_and_partial_redraw(){
  let mut c=Canvas::new(1236,1648);
  for (i,v) in c.px.iter_mut().enumerate(){*v=(i%251)as u8}
  for (w,h) in [(600,800),(758,1024),(768,1024),(800,1072),(1072,1448),(1236,1648),(1264,1680),(1440,1920),(1648,2200),(1860,2325),(1920,2400)]{
   for bytes in [1,2,4]{
    let m=Map::new(w,h,(bytes*8)as u8,true).unwrap();
    assert_eq!(m.point(-1,0),None);assert_eq!(m.point(w as i16,0),None);
    assert_eq!(m.rect(r(0,0,1236,1648)).unwrap(),(0,w,0,h));
    for a in TARGETS.into_iter().chain([r(413,0,411,1648),r(1235,1647,1,1),r(0,0,1,1),r(0,1531,1236,5)]){
     let (x,len,top,end)=m.rect(a).unwrap();
     assert!(x+len<=w&&len>0&&end<=h&&end>top);
     if a.w>5&&a.h>5{let (u,v)=m.point((x+len/2) as i16,((top+end)/2)as i16).unwrap();assert!(a.contains(u.into(),v.into()))}
     for row in [top,end-1]{
      let mut line=vec![0;len*bytes];m.row(&c,x,row,&mut line,bytes);
      for (i,px)in line.chunks_exact(bytes).enumerate(){
       let (u,v)=m.point((x+i)as i16,row as i16).unwrap();
       if bytes==2{assert_eq!(px[0]&31,c.px[v as usize*1236+u as usize]>>3)}else{assert!(px.iter().all(|&k|k==c.px[v as usize*1236+u as usize]));}
      }
     }
     for (i,&col) in m.xs.iter().enumerate(){if (a.x..a.x+a.w).contains(&(col as i32)){assert!((x..x+len).contains(&i))}}
     for (i,&row) in m.ys.iter().enumerate(){if (a.y..a.y+a.h).contains(&(row as i32)){assert!((top..end).contains(&i))}}
    }
   }
  }
 }
}

const FULL:Rect=Rect{x:64,y:762,w:1108,h:160};
const TEST:Rect=Rect{x:64,y:955,w:1108,h:160};
const EXIT:Rect=Rect{x:404,y:1330,w:428,h:120};
fn remember(native:bool,forced:bool,saved:&str)->Option<bool>{
 if !native||forced{return Some(true)}
 match saved.trim(){"pw5-5.17.1.0.3"=>Some(false),"test"=>Some(true),_=>None}
}
fn first_screen(c:&mut Canvas,f:&Fonts){
 c.px.fill(255);
 design::icon(c,design::Icon::Book,60,62,0);
 c.text(&f.bold,45.,145,110,0,"Margin");
 design::divider(c,181);
 center(c,reader::serif().unwrap_or(&f.bold),"Is this a Paperwhite 5?",77.,36,382,1164,0);
 center(c,&f.regular,"11th generation   ·   Firmware 5.17.1.0.3",43.,40,488,1156,20);
 center(c,&f.regular,"Check Device Info in your Kindle settings.",38.,40,601,1156,52);
 design::control(c,f,FULL,"Yes, open the full reader",44.,true);
 design::control(c,f,TEST,"Other or unsure  ·  Try offline mode",40.,false);
 center(c,&f.regular,"Margin remembers this choice. Startup stays optional.",34.,28,1215,1180,48);
 design::control(c,f,EXIT,"Exit",36.,false);
}
pub fn select_mode(d:&Display,f:&Fonts,c:&mut Canvas)->Res<bool>{
 // Never infer the model from the display size alone. No serial numbers are read.
 let saved=fs::read_to_string("reader-mode").unwrap_or_default();
 let test=if let Some(v)=remember(d.scale.native()&&d.bytes!=2,cfg!(feature="portable"),&saved){v}
 else{
   first_screen(c,f);d.show_all(c)?;
   let start=std::time::Instant::now();
   let choice=loop{
     if start.elapsed().as_secs()>=60{return Ok(false)}
     match d.poll_for_event()?{
      Some(Event::ButtonRelease(e))=>{
       let (x,y)=(i32::from(e.event_x),i32::from(e.event_y));
       if FULL.contains(x,y){break false}
       if TEST.contains(x,y){break true}
       if EXIT.contains(x,y){return Ok(false)}
      }
      Some(Event::DestroyNotify(_))=>return Ok(false),
      Some(Event::Expose(e))if e.count==0=>d.show_all(c)?,
      None=>std::thread::sleep(std::time::Duration::from_millis(50)),
      _=>{}
     }
   };
   fs::write("reader-mode",if choice{"test"}else{"pw5-5.17.1.0.3"})?;
   choice
 };
 TEST_MODE.set(test).map_err(|_|"Mode already selected")?;
 Ok(true)
}
#[test]fn first_launch(){
 assert_eq!(remember(false,false,"pw5-5.17.1.0.3"),Some(true));
 assert_eq!(remember(true,true,"pw5-5.17.1.0.3"),Some(true));
 assert_eq!(remember(true,false,""),None);
 assert_eq!(remember(true,false,"corrupt"),None);
 assert_eq!(remember(true,false,"test"),Some(true));
 assert_eq!(remember(true,false,"pw5-5.17.1.0.3"),Some(false));
 let mut c=Canvas::new(1236,1648);first_screen(&mut c,&load_fonts().unwrap());
 if let Ok(dir)=std::env::var("UI_OUT"){
 let mut bytes=b"P5\n1236 1648\n255\n".to_vec();bytes.extend_from_slice(&c.px);
 fs::write(format!("{dir}/Choose.pgm"),bytes).unwrap();
 }
}
