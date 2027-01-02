use super::*;
#[derive(Default)]
struct Guide{step:usize,page:usize,notice:&'static str,marked:bool}
impl Guide{
 fn tap(&mut self,x:i32,y:i32,left:bool)->bool{
 if y<165&&x>920{return true}
 if (1430..1600).contains(&y){
 if x>=445||self.step==0{if self.step==2{return true}self.step+=1;self.notice=""}
 else if x>45&&self.step>0{self.step-=1;self.notice=""}
 }else if self.step==1&&(465..1110).contains(&y)&&(85..1151).contains(&x){
 self.notice=if (440..796).contains(&x){"Center opens your reading controls."}
 else if (x>=796)!=left{self.page+=1;"Next page. Try the other side."}
 else{self.page=self.page.saturating_sub(1);"Previous page. Your book is unchanged."};
 }else if self.step==2&&(467..1135).contains(&y)&&(72..1164).contains(&x){
 self.notice=if y<678&&x>783{self.marked=!self.marked;if self.marked{"Bookmark saved in this demo."}else{"Demo bookmark removed."}}
 else if y<678&&x<442{"Back closes the book and saves your place."}
 else if y<678{"Contents lists chapters and bookmarks."}
 else if y>932{"Drag the slider to preview a page."}
 else{"Open Companion for your reading journal."};
 }
 false
 }
 fn draw(&self,c:&mut Canvas,f:&Fonts,left:bool,dark:bool){
 c.px.fill(255);let face=reader::serif().unwrap_or(&f.regular);
 design::icon(c,design::Icon::Book,63,51,0);
 c.text(face,71.,148,110,0,"Margin");
 center(c,&f.bold,"Skip tour",37.,916,106,260,35);
 for i in 0..3{round(c,r(64+374*i,182,357,10),5,if i<=self.step as i32{14}else{211})}
 let titles=["Welcome to Margin","Try a page turn","Find your way"];
 center(c,face,titles[self.step],83.,42,328,1152,0);
 center(c,&f.regular,["Your books and your place, together.","Tap a side of the sample page below.","Tap a zone to see what it does."][self.step],40.,50,410,1136,50);
 let tile=|c:&mut Canvas,a:Rect,t:&str,on:bool|{
 design::control(c,f,a,t,40.,on)};
 match self.step{
 0=>{
 round(c,r(81,482,1074,633),32,22);
 let mut book=shelf::book("North Sea.epub".into());book.author="Helena Lake".into();
 shelf::cover(c,r(141,558,293,420),&book,face);
 c.text(&f.bold,28.,497,623,226,"CONTINUE READING");
 c.text(face,70.,497,735,255,"North Sea");
 c.text(&f.regular,38.,497,812,222,"Helena Lake");
 round(c,r(498,889,465,14),7,102);round(c,r(498,889,190,14),7,244);
 c.text(&f.bold,34.,980,910,248,"41%");
 center(c,&f.bold,"Sample shelf",30.,100,1062,1036,200);
 },
 1=>{
 round(c,r(86,476,1064,626),36,224);round(c,r(92,482,1052,614),31,255);
 let page=self.page;
 center(c,&f.bold,&format!("PRACTICE    /    PAGE {}",page+1),30.,132,565,972,75);
 let text=["A small boat slipped out of the harbor. Beyond the breakwater, a pale line of sunlight touched the sea.","The lighthouse stood at the edge of the island. From the water it seemed no taller than a candle.","At the foot of the hill, a path led through the long grass toward an open gate."][page%3];
 for(i,l)in ui::wrap(face,48.,text,900,5).iter().enumerate(){c.text(face,48.,168,665+i as i32*67,0,l);}
 for(i,t)in (if left{["Next","Controls","Previous"]}else{["Previous","Controls","Next"]}).iter().enumerate(){tile(c,r(104+346*i as i32,925,336,146),t,*t=="Next")}
 },
 _=>{
 for(i,t)in ["Back","Contents",if self.marked{"Marked"}else{"Bookmark"}].iter().enumerate(){tile(c,r(78+363*i as i32,483,352,181),t,i==2&&self.marked)}
 tile(c,r(78,684,1078,233),"Reading controls",true);
 tile(c,r(78,937,1078,188),"Page preview  ·  progress",false);
 }}
 let captions=[("Open Library and choose a book to start.","Tap Resume on Home to pick up where you left off."),("Tap the middle for reading controls.","Switch sides in Settings → Page turns & focus."),("Tap the top right corner to save a page.","Hold a word for definitions, notes or highlights.")];
 let (a,b)=captions[self.step];
 center(c,&f.bold,if self.notice.is_empty(){a}else{self.notice},40.,52,1240,1132,0);
 center(c,&f.regular,b,36.,52,1312,1132,55);
 if self.step>0{tile(c,r(56,1440,360,139),"Back",false)}
 let x=if self.step==0{56}else{447};
 tile(c,r(x,1440,1180-x,139),["Show me how","Next","Start reading"][self.step],true);
 if dark{for px in &mut c.px{*px=255-*px}}
 }
}
pub fn needed(p:&Value)->bool{p["tour_seen"]!=true}
pub fn show(d:&Display,f:&Fonts,p:&mut Value)->Res<()>{
 let mut g=Guide::default();let mut c=Canvas::new(1236,1648);let left=p["left"]==true;
 loop{g.draw(&mut c,f,left,p["invert"]==true);d.show_all(&c)?;
 loop{match d.wait_for_event()?{
 Event::ButtonRelease(e)=>{if g.tap(e.event_x.into(),e.event_y.into(),left){p["tour_seen"]=json!(true);return save(p)}break},
 Event::Expose(e)if e.count==0=>d.show_all(&c)?,Event::DestroyNotify(_)=>return Err("Closed".into()),_=>{}}}}
}
#[test]fn navigation(){
 let mut g=Guide::default();let f=load_fonts().unwrap();let mut c=Canvas::new(1236,1648);
 assert!(needed(&json!({})));assert!(!needed(&json!({"tour_seen":true})));
 for i in 0..3{g.step=i;g.draw(&mut c,&f,false,false);
 if let Ok(dir)=std::env::var("UI_OUT"){let mut bytes=b"P5\n1236 1648\n255\n".to_vec();bytes.extend_from_slice(&c.px);fs::write(format!("{dir}/Tour{i}.pgm"),bytes).unwrap()}}
 assert!(g.tap(670,1510,false));g=Guide::default();assert!(g.tap(1060,100,false));assert!(!g.tap(188,1510,false));assert_eq!(g.step,1);
 g.tap(1000,740,false);assert_eq!(g.page,1);g.tap(1000,740,true);assert_eq!(g.page,0);
 g.tap(760,1510,false);g.tap(910,560,false);assert!(g.marked);g.tap(100,1510,false);assert_eq!(g.step,1);
}
