use super::*;
pub type Mark=(usize,usize,String);
pub fn load(v:&Value,n:usize)->Vec<Mark>{
 let mut list=Vec::new();
 if let Some(a)=v["marks"].as_array(){for x in a.iter().take(500){
 if let (Some(s),Some(p))=(x[0].as_u64(),x[1].as_u64()){
 if s<n as u64&&p<=6000000{list.push((s as usize,p as usize,x[2].as_str().unwrap_or("").chars().take(130).collect()))}
 }}}
 if list.is_empty(){if let(Some(s),Some(p))=(v["mark"][0].as_u64(),v["mark"][1].as_u64()){
 if s<n as u64&&p<=6000000{list.push((s as usize,p as usize,String::new()))}}}
 list
}
fn button(c:&mut Canvas,f:&Fonts,x:i32,y:i32,w:i32,t:&str,on:bool){
 if y==200{design::tab(c,f,r(x,y,w,108),t,on)}else{design::control(c,f,r(x,y,w,108),t,37.,on)}
}
fn draw(c:&mut Canvas,f:&Fonts,names:&[String],sec:usize,marks:&[Mark],saved:bool,start:usize){
 c.px.fill(255);button(c,f,56,42,245,"‹  Back",false);
 center(c,reader::serif().unwrap_or(&f.bold),"Places",64.,319,116,590,0);
 button(c,f,933,42,245,"Current",false);
 button(c,f,56,200,551,"Contents",!saved);button(c,f,628,200,550,&format!("Bookmarks  ·  {}",marks.len()),saved);
 let count=if saved{marks.len()}else{names.len()};
 if count==0{
 center(c,&f.bold,"Save a page",50.,60,780,1116,0);
 center(c,&f.regular,"Tap the top right corner while reading.",40.,65,865,1106,60);
 }
 for i in start..(start+7).min(count){
 let (j,preview)=if saved{(marks[i].0,marks[i].2.as_str())}else{(i,"")};
 let y=354+((i-start)*152)as i32;
 let current=j==sec;
 if current{round(c,r(52,y,1132,146),22,232);round(c,r(52,y+18,9,110),4,0)}
 center(c,&f.bold,&format!("{:02}",j+1),33.,68,y+86,114,55);
 let title=names.get(j).map(|s|s.as_str()).unwrap_or("Saved page");
 let face=reader::serif().unwrap_or(&f.bold);
 c.text(face,43.,211,y+if saved||current{60}else{86},0,&ui::fit(face,43.,title,887));
 let sub=if saved&&!preview.is_empty(){preview}else if current{"Reading now"}else if saved{"Saved page"}else{""};
 c.text(&f.regular,32.,211,y+112,65,&ui::fit(&f.regular,32.,sub,898));
 c.text(&f.bold,52.,1120,y+88,30,"›");c.fill(r(60,y+148,1116,2),200);
 }
 if start>0{button(c,f,56,1470,290,"‹  Earlier",false)}
 if start+7<count{button(c,f,889,1470,290,"Later  ›",false)}
 if count>0{center(c,&f.bold,&format!("{} of {}",start/7+1,count.div_ceil(7)),34.,370,1539,490,0)}
}
pub fn browse(d:&Display,f:&Fonts,names:&[String],sec:usize,marks:&[Mark],mut saved:bool,night:bool)->Res<Option<(usize,usize)>>{
 let mut start=if saved{0}else{sec/7*7};let mut c=Canvas::new(1236,1648);
 loop{
 draw(&mut c,f,names,sec,marks,saved,start);if night{for v in &mut c.px{*v=255-*v}}d.show_all(&c)?;
 let(x,y)=loop{match d.wait_for_event()?{Event::ButtonRelease(e)=>break(e.event_x as usize,e.event_y as usize),Event::Expose(e)if e.count==0=>d.show_all(&c)?,Event::DestroyNotify(_)=>return Err("Closed".into()),_=>{}}};
 let count=if saved{marks.len()}else{names.len()};
 match y{
 32..=165 if x<312=>return Ok(None),
 32..=165 if x>922=>{saved=false;start=sec/7*7},
 189..=322=>{saved=x>618;start=if saved{0}else{sec/7*7}},
 354..=1417=>{let i=start+(y-354)/152;if i<count{return Ok(Some(if saved{(marks[i].0,marks[i].1)}else{(i,0)}))}},
 1460..=1599 if x<360=>start=start.saturating_sub(7),
 1460..=1599 if x>880&&start+7<count=>start+=7,_=>{}
 }}}
#[test]fn legacy(){assert_eq!(load(&json!({"mark":[2,40]}),4),vec![(2,40,"".into())]);assert_eq!(load(&json!({"marks":[[1,2,"test"],[9,0,"bad"]]}),3).len(),1);}
#[test]fn preview_places(){
 let f=load_fonts().unwrap();let mut c=Canvas::new(1236,1648);
 let names=["Leaving Port","On the Sound","The Old Bookshop","A Light in the Window","The Return","High Tide","The Long Way Home","A Letter"].map(String::from);
 let marks=vec![(2,0,"A single lamp still burned in the window.".into()),(1,10,"Across the bay, a ferry waited.".into())];
 for saved in [false,true]{
 draw(&mut c,&f,&names,2,&marks,saved,0);
 assert!(c.px.iter().filter(|x|**x==0).count()>1000);
 if let Ok(dir)=std::env::var("UI_OUT"){let mut bytes=b"P5\n1236 1648\n255\n".to_vec();bytes.extend_from_slice(&c.px);fs::write(format!("{dir}/Places{saved}.pgm"),bytes).unwrap()}
 }}
