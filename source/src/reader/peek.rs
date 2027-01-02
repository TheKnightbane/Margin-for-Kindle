use super::*;
use std::time::{Duration,Instant};
fn earlier(s:&mut Reader,n:usize)->String{
 let mut parts=Vec::new();let mut left=0;
 for i in (0..=s.sec).rev().skip(n).take(8){
 let cut=if i==s.sec{s.pos()}else{usize::MAX};
 let text=s.book.visited(i,cut).unwrap_or_default();
 if !text.trim().is_empty(){
 let tail=text.split_whitespace().rev().take(160).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join(" ");
 left+=tail.len();parts.push(tail);if left>=800{break}
 }}
 parts.reverse();let content=parts.join("  •  ");
 let mut words=Vec::new();let mut used=0;
 for word in content.split_whitespace().rev(){
 let n=word.chars().count()+1;
 if used+n>490{words.push("…");break}
 words.push(word);used+=n
 }
 words.reverse();words.join(" ")
}
fn sheet(s:&mut Reader,f:&Fonts,b:&Book,db:Option<&Value>,tab:usize)->Canvas{
 let mut c=Canvas::new(1236,1648);
 let face=serif().unwrap_or(&f.regular);
 center(&mut c,&f.bold,"M A R G I N     /     P E E K",31.,40,110,1156,70);
 let names=["Where you left off","Earlier chapter","People","Highlights","Illustration"];
 center(&mut c,face,names[tab],65.,60,251,1116,5);design::divider(&mut c,319);
 let mut text=String::new();let mut picture=false;
 if tab<2{text=earlier(s,tab)}
 else if tab==4{
 if let Some((_,_,px))=s.lines[..s.end()].iter().rev().find_map(|l|l.picture.as_ref()){
 let (w,h,_)=s.lines[..s.end()].iter().rev().find_map(|l|l.picture.as_ref()).unwrap();
 for (j,row)in px.chunks_exact(*w).enumerate(){let i=(825-h/2+j)*1236+(1236-w)/2;c.px[i..i+w].copy_from_slice(row)}
 picture=true
 }
 }else if let Some(db)=db{
 let kind=if tab==2{"Character"}else{"Highlight"};
 for n in db["notes"].as_array().into_iter().flatten().rev().filter(|n|{
 n["kind"]==kind&&companion::journal::visible(db,n,key(b),(s.sec,s.pos()),false)
 }).take(5){
 if tab==2{text.push_str(n["name"].as_str().unwrap_or_default());text.push_str(" — ")}
 text.push_str(n["text"].as_str().unwrap_or_default());text.push_str("   •   ");
 }}
 if !picture{
 if text.is_empty(){text="Nothing here yet. Lift your finger to return to your page.".into()}
 for(i,l)in ui::wrap(face,42.,&text,1040,15).iter().enumerate(){c.text(face,42.,98,424+59*i as i32,0,l);}
 }
 center(&mut c,&f.regular,"Slide along the bottom to browse. Lift to return.",33.,45,1412,1146,60);
 for(i,t)in ["Last page","Chapter","People","Quotes","Map"].iter().enumerate(){
 design::control(&mut c,f,r(24+239*i as i32,1475,228,121),t,33.,i==tab);
 }
 if s.night{for v in &mut c.px{*v=255-*v}}c
}
pub fn hold(d:&Display,f:&Fonts,s:&mut Reader,b:&Book,db:Option<&Value>,original:&Canvas)->Res<Option<x11rb::protocol::xproto::ButtonReleaseEvent>>{
 let start=Instant::now();let mut tab=0;let mut painted=None;
 loop{
 let event=d.poll_for_event()?;let idle=event.is_none();
 match event{
 Some(Event::ButtonRelease(e))=>{if painted.is_some(){d.show_all(original)?;return Ok(None)}return Ok(Some(e))},
 Some(Event::MotionNotify(e)) if painted.is_some()=>{tab=(e.event_x.max(0)as usize*5/1236).min(4)},
 Some(Event::DestroyNotify(_))=>return Err("Closed".into()),
 Some(Event::Expose(_))=>painted=None,
 _=>{}
 }
 if start.elapsed()>Duration::from_millis(440)&&painted!=Some(tab){
 d.show_all(&sheet(s,f,b,db,tab))?;painted=Some(tab);
 }
 if start.elapsed()>Duration::from_secs(45){d.show_all(original)?;return Ok(None)}
 if idle{std::thread::sleep(Duration::from_millis(16))}
 }
}
#[test]fn preview()->Res<()>{
 let b=shelf::book(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/reader/sample.epub"));
 let f=load_fonts()?;let mut s=Reader::new(Epub::open(&b.path)?,&Value::Null,&Value::Null);
 s.load(0,0,false,&f.regular)?;s.turn(true,&f.regular)?;s.book.visit(0,0,s.pos());
 let anchor=s.anchor;for i in 0..5{let c=sheet(&mut s,&f,&b,None,i);if i==0{companion::tests::snapshot("MarginPeek",&c.px)}}
 assert_eq!(s.anchor,anchor);Ok(())
}
