use super::*;
use fontdue::Font;
type Hits=Vec<(Rect,Hit)>;
struct Sheet<'a>{c:&'a mut Canvas,f:&'a Fonts,h:Hits}
impl Sheet<'_>{
 fn label(&mut self,x:i32,y:i32,t:&str,sz:f32){self.c.text(&self.f.bold,sz,x,y,10,t);}
 fn sub(&mut self,x:i32,y:i32,t:&str){self.c.text(&self.f.regular,34.,x,y,60,&ui::fit(&self.f.regular,34.,t,1100));}
 fn key(&mut self,a:Rect,t:&str,id:usize,on:bool){
 if (10..=14).contains(&id) {
 design::tab(self.c,self.f,a,t,on);
 } else if matches!(id,3|27|36|2){
 use design::Icon::*;
 let glyph=match id{3=>Stats,27=>Refresh,36=>Power,_=>Exit};
 design::control(self.c,self.f,a,"",36.,false);
 design::icon(self.c,glyph,a.x+30,a.y+27,10);
 center(self.c,&self.f.bold,t,36.,a.x+108,a.y+72,a.w-124,10);
 } else {
 design::control(self.c,self.f,a,t,if t=="+"||t=="−"{54.}else{38.},on);
 }
 self.h.push((a,Hit::Row(id)));
 }
 fn line(&mut self,y:i32){self.c.fill(r(58,y,1120,2),190)}
 fn group(&mut self,y:i32,t:&str){self.c.text(&self.f.bold,30.,60,y,75,t);let x=86+ui::width(&self.f.bold,30.,t);self.c.fill(r(x,y-11,1176-x,2),165)}
 fn link(&mut self,y:i32,t:&str,sub:&str,id:usize){
 design::icon(self.c,design::Icon::Page,117,y+40,10);
 self.label(260,y+58,t,43.);self.sub(260,y+110,sub);self.label(1118,y+95,"›",68.);
 self.h.push((r(52,y,1132,145),Hit::Row(id)));
 }
 fn pair(&mut self,y:i32,t:&str,names:[&str;2],active:bool,id:usize){
 self.label(63,y+72,t,41.);
 for i in 0..2{let a=r(550+i*314,y,308,112);
 let selected=active==(i==1);
 round(self.c,a,16,if selected{10}else{232});
 let face=if id==40&&i==0{reader::serif().unwrap_or(&self.f.bold)}else{&self.f.bold};
 center(self.c,face,names[i as usize],38.,a.x+6,y+69,296,if selected{255}else{0});
 self.h.push((a,Hit::Row(id+i as usize)))}
 }
 fn step(&mut self,y:i32,t:&str,value:&str,id:usize,amount:i32){
 self.label(64,y+67,t,42.);
 self.key(r(555,y,149,110),"−",id,false);
 center(self.c,&self.f.bold,value,42.,709,y+70,302,12);
 self.key(r(1020,y,155,110),"+",id+1,false);
 round(self.c,r(66,y+98,418,9),4,205);
 let steps=match id{20|22=>24,42=>18,44=>10,_=>6};
 let base=match id{20=>100,22=>130,42=>160,44=>190,_=>220};
 for n in 0..=steps{
 let x=56+438*n/(steps+1);let end=56+438*(n+1)/(steps+1);
 self.h.push((r(x,y+77,end-x,65),Hit::Row((base+n)as usize)));
 }
 round(self.c,r(55+410*amount.clamp(0,100)/100,y+86,33,33),16,12);
 if amount>0{round(self.c,r(66,y+98,418*amount.clamp(1,100)/100,9),4,16)}
 }
 fn lights(&mut self,y:i32,l:[Option<i32>;2]){
 for (i,t)in ["Brightness","Warmth"].iter().enumerate(){let yy=y+156*i as i32;
 if let Some(n)=l[i]{self.step(yy,t,&format!("{n} / 24"),20+i*2,n*100/24)}
 else{self.label(64,yy+68,t,42.);self.sub(848,yy+68,"Unavailable")}}
 }
}
pub fn dashboard(c:&mut Canvas,f:&Fonts,p:&Value,l:[Option<i32>;2])->Hits{
 let mut s=Sheet{c,f,h:vec![]};
 let font=if p["sans"]==true{"Sans serif"}else{"Serif"};
 let size=num(p,"size",46,32,68);
 let theme=if p["night"]==true{"Night"}else{"Day"};
 let advance=if p["left"]==true{"Left"}else{"Right"};
 let turn=if p["swipe"]==true{"Sweep"}else{"Instant"};
 let face=reader::serif().unwrap_or(&f.regular);
 s.group(249,"READING");
 let hero=r(52,288,1132,224);
 round(s.c,hero,30,16);
 center(s.c,face,"Aa",98.,68,422,212,255);
 s.c.text(&f.bold,45.,314,378,255,"Type & layout");
 s.c.text(&f.regular,34.,315,450,228,&format!("{font}   ·   Size {size}   ·   {theme}"));
 s.h.push((r(52,288,831,224),Hit::Row(30)));
 round(s.c,r(899,333,248,132),19,246);
 center(s.c,&f.bold,"Profiles",35.,900,410,246,10);
 s.h.push((r(883,288,301,224),Hit::Row(74)));
 let link=|s:&mut Sheet,y:i32,title:&str,sub:&str,k:usize,glyph:design::Icon|{
 design::icon(s.c,glyph,91,y+38,20);
 s.label(207,y+54,title,40.);
 s.c.text(&s.f.regular,32.,208,y+104,63,&ui::fit(&s.f.regular,32.,sub,850));
 s.label(1117,y+90,"›",56.);
 s.line(y+140);s.h.push((r(54,y,1128,140),Hit::Row(k)))};
 use design::Icon::*;
 link(&mut s,530,"Page turns & focus",&format!("{turn} turns   ·   {advance} tap to advance"),31,Page);
 s.group(742,"DISPLAY");
 let level=|i:usize|l[i].map(|n|n.to_string()).unwrap_or_else(||"—".into());
 link(&mut s,772,"Light & appearance",&format!("Brightness {}   ·   Warmth {}   ·   {} home",level(0),level(1),if p["invert"]==true{"Dark"}else{"Light"}),73,Adjust);
 if portable::enabled(){link(&mut s,921,"Activity & goals","Reading calendar and pace",77,Stats)}else{link(&mut s,921,"Sleep & artwork","Covers, saved quotes and night illustrations",72,Heart)}
 s.group(1130,"LIBRARY");
 s.key(r(52,1163,361,115),"Series",70,false);
 s.key(r(437,1163,361,115),"Insights",3,false);
 s.key(r(822,1163,362,115),"Check books",75,false);
 s.group(1355,"DEVICE");
 s.key(r(52,1387,360,119),if portable::enabled(){"Tap test"}else{"Startup"},36,false);
 s.key(r(437,1387,361,119),"More",76,false);
 s.key(r(822,1387,362,119),"Exit Margin",2,false);
 s.key(r(902,40,282,100),"Quick tour",35,false);
 center(s.c,&f.regular,if portable::enabled(){"Margin Test    /    Local EPUBs    ·    0.14 preview"}else{"Margin    /    Paperwhite 5    ·    0.14 preview"},28.,60,1571,1116,82);
 s.h
}
fn num(v:&Value,k:&str,default:i32,lo:i32,hi:i32)->i32{v[k].as_i64().unwrap_or(default as i64).clamp(lo as i64,hi as i64)as i32}
pub struct Place{pub sec:usize,pub count:usize,pub page:usize,pub pages:usize,pub marked:bool,pub has_mark:bool,pub back:bool}
struct Panel{tab:usize,levels:[Option<i32>;2],msg:String}
fn preview(c:&mut Canvas,font:&Font,p:&Value,sample:&str){
 let size=num(p,"size",46,32,68);
 let pad=num(p,"pad",85,45,165);
 let step=size*num(p,"space",135,115,165)/100;
 let max=((330-size)/step+1).max(2)as usize;
 let pad=pad.max(80);let lines=ui::wrap(font,size as f32,sample,1236-2*pad,max);
 let y=355-((lines.len().saturating_sub(1)as i32)*step)/2+size/3;
 for (j,line)in lines.iter().enumerate(){reader::draw_line(c,font,line,size,pad,y+j as i32*step,1236-2*pad,p["ragged"]!=true&&j+1<lines.len());}
}
const SAMPLE:&str="By the time the ferry reached the island, the rain had stopped. A single lamp still burned in the window of the old bookshop, and the door stood open.";
pub fn style(p:&Value)->Value{
 let mut v=json!({"size":num(p,"size",46,32,68),"space":num(p,"space",135,115,165),"pad":num(p,"pad",85,45,165)});
 for k in ["night","sans","strong","quiet","ragged","spaced","caps","study","bedtime"]{v[k]=json!(p[k]==true)}
 v
}
fn profile(p:&Value,i:usize)->Value{
 let key=i.to_string();let v=&p["reader_profiles"][&key];
 if v.is_object(){return style(v)}
 match i{
 1=>style(&json!({"size":50,"space":145,"bedtime":true,"pad":85,"night":true,"quiet":true})),
 2=>style(&json!({"size":62,"space":145,"pad":65,"strong":true,"ragged":true})),
 3=>style(&json!({"quiet":true,"pad":110})),
 4=>style(&json!({"caps":true,"size":42,"space":130,"pad":102})),
 5=>style(&json!({"study":true,"spaced":true,"ragged":true,"pad":100})),
 _=>style(&json!({}))
 }
}
impl Panel{
 fn draw(&self,c:&mut Canvas,f:&Fonts,p:&Value,sample:&str,place:Option<&Place>)->Hits{
 c.px.fill(255);let mut s=Sheet{c,f,h:vec![]};
 s.key(r(52,34,234,106),if place.is_some(){"Exit book"}else{"‹  Back"},0,false);
 center(s.c,reader::serif().unwrap_or(&f.bold),["Typography","Page layout","Display","Go to","Profiles"][self.tab],58.,299,104,638,0);
 s.key(r(955,34,228,106),"Done",1,true);
 let font=if p["sans"]==true{&f.regular}else{reader::serif().unwrap_or(&f.regular)};
 round(s.c,r(52,166,1132,378),27,240);
 preview(s.c,font,p,sample);
 if p["strong"]==true{reader::darken(s.c,166,543)}

 let tabs:&[(&str,usize)]=if place.is_some(){&[("Type",0),("Page",1),("Light",2),("Profiles",4),("Go to",3)]}else{&[("Type",0),("Page",1),("Light",2),("Profiles",4)]};
 let width=1136/tabs.len()as i32;
 for(i,&(name,n))in tabs.iter().enumerate(){s.key(r(56+i as i32*width,570,width-14,111),name,10+n,n==self.tab)}
 match self.tab{
 0=>{
 let size=num(p,"size",46,32,68);let space=num(p,"space",135,115,165);let pad=num(p,"pad",85,45,165);
 s.pair(722,"Typeface",["Serif","Sans serif"],p["sans"]==true,40);
 s.pair(852,"Weight",["Regular","Heavier"],p["strong"]==true,74);
 s.step(979,"Text size",&size.to_string(),42,(size-32)*100/36);
 s.step(1136,"Line spacing",&format!("{:.2}×",space as f32/100.),44,(space-115)*2);
 s.step(1293,"Side margins",&format!("{pad} px"),46,(pad-45)*100/120);
 for(i,(title,id))in [("Compact",70),("Default",48),("Relaxed",71)].iter().enumerate(){
 let chosen=match id{70=>(size,space,pad)==(40,125,65),71=>(size,space,pad)==(52,150,105),_=>(size,space,pad)==(46,135,85)};
 s.key(r(56+i as i32*380,1460,361,110),title,*id,chosen);
 }
 },
 1=>{
 s.pair(725,"Page color",["Day","Night"],p["night"]==true,50);
 s.pair(864,"Page turns",["Instant","Sweep"],p["swipe"]==true,52);
 s.pair(1003,"Page details",["Show","Focus"],p["quiet"]==true,54);
 s.pair(1142,"Tap to advance",["Right","Left"],p["left"]==true,56);
 s.pair(1281,"Alignment",["Justified","Left"],p["ragged"]==true,72);
 s.pair(1420,"Paragraphs",["Indent","Space"],p["spaced"]==true,76);
 s.sub(64,1593,"To leave Focus, tap the center and choose Show details.");
 },
 2=>{
 s.group(792,"FRONT LIGHT");s.lights(850,self.levels);
 s.group(1224,"APPEARANCE");
 s.pair(1270,"Book pages",["Day","Night"],p["night"]==true,50);
 s.pair(1430,"Home & library",["Light","Dark"],p["invert"]==true,58);
 },
 4=>{
 s.group(750,"MY READING PROFILES");
 for (j,title)in ["Everyday","Bedtime","Comfort","Focus","Paperback","Study"].iter().enumerate(){
 let y=778+j as i32*127;
 let v=profile(p,j);
 let current=style(p)==v;
 let a=r(53,y,837,112);
 round(s.c,a,22,if current{14}else{236});let ink=if current{255}else{10};
 s.c.text(&f.bold,38.,84,y+69,ink,title);
 let summary=format!("{}   ·   {}   ·   {}",if v["sans"]==true{"Sans"}else{"Serif"},v["size"],if v["night"]==true{"Night"}else{"Day"});
 s.c.text(&f.regular,30.,455,y+67,ink,&summary);
 s.h.push((a,Hit::Row(if j<3{80+j}else{300+j})));
 s.key(r(908,y,273,112),"Save here",if j<3{83+j}else{310+j},false);
 }
 s.sub(58,1580,"Tap a mode to apply it. Save here replaces its style.");
 },
 _=>if let Some(v)=place{
 s.group(781,"YOUR PLACE");
 s.label(61,862,&format!("Section {} of {}",v.sec+1,v.count),46.);
 s.sub(64,921,&format!("Page {} of {} in this section",v.page+1,v.pages));
 s.key(r(662,812,513,116),"Contents",66,true);
 s.key(r(55,977,551,110),"‹  Prev section",60,false);
 s.key(r(628,977,550,110),"Next section  ›",61,false);
 s.key(r(55,1113,551,110),if v.marked{"Remove bookmark"}else{"Add bookmark"},62,false);
 s.key(r(628,1113,550,110),"Bookmarks",63,false);
 s.key(r(55,1249,551,110),"First page",64,false);
 s.key(r(628,1249,550,110),"Last page",65,false);
 if v.back{s.key(r(55,1420,1123,118),"Return to previous place",67,true)}
 else{s.sub(64,1469,"Jump to a chapter or bookmark and come back here");s.sub(64,1522,"to return to your previous place.")}
 }}
 if !self.msg.is_empty(){center(s.c,&f.bold,&self.msg,30.,54,1625,1128,0)}
 if p["night"]==true{for x in &mut s.c.px{*x=255-*x}}s.h
 }
 fn change(&mut self,id:usize,p:&mut Value){
 self.msg.clear();
 match id{
 80..=82|303..=305=>{
 let v=profile(p,if id>300{id-300}else{id-80});for(k,x)in v.as_object().unwrap(){p[k]=x.clone()}
 self.msg="Profile applied".into();
 },
 83..=85|313..=315=>{let key=(if id>310{id-310}else{id-83}).to_string();p["reader_profiles"][&key]=style(p);self.msg="Reading profile saved".into()},
 10..=14=>{self.tab=id-10;if self.tab==2{self.levels=LIGHT.map(|k|light(k,None))}},
 100..=124|130..=154=>{let i=if id<130{0}else{1};let target=(id-100-30*i)as i32;
 self.levels[i]=light(LIGHT[i],Some(target));if self.levels[i]!=Some(target){self.msg="Could not confirm light change".into()}},
 160..=178=>p["size"]=json!(32+(id-160)*2),
 190..=200=>p["space"]=json!(115+(id-190)*5),
 220..=226=>p["pad"]=json!(45+(id-220)*20),
 20..=23=>{let i=(id-20)/2;if let Some(n)=self.levels[i]{let target=(n+if id%2==0{-1}else{1}).clamp(0,24);self.levels[i]=light(LIGHT[i],Some(target));if self.levels[i]!=Some(target){self.msg="Could not confirm light change".into()}}},
 42..=47=>{let(k,d,min,max,step)=[("size",46,32,68,2),("space",135,115,165,5),("pad",85,45,165,20)][(id-42)/2];
 p[k]=json!((num(p,k,d,min,max)+if id%2==0{-step}else{step}).clamp(min,max))},
 48|70|71=>{let (size,spacing,pad)=match id{70=>(40,125,65),71=>(52,150,105),_=>(46,135,85)};
 p["size"]=json!(size);p["space"]=json!(spacing);p["pad"]=json!(pad)},
 74|75=>p["strong"]=json!(id==75),
 76|77=>p["spaced"]=json!(id==77),
 72|73=>p["ragged"]=json!(id==73),
 40|41|50..=59=>{let k=match id{40|41=>"sans",50|51=>"night",52|53=>"swipe",54|55=>"quiet",56|57=>"left",_=>"invert"};p[k]=json!(id%2==1)},_=>{}
 }}
}
pub fn open(d:&Display,f:&Fonts,p:&mut Value,sample:&str,place:Option<&Place>,tab:usize)->Res<usize>{
 let mut panel=Panel{tab,levels:if tab==2{LIGHT.map(|k|light(k,None))}else{[None,None]},msg:String::new()};
 let mut last:Option<Canvas>=None;
 loop{let mut c=Canvas::new(1236,1648);let h=panel.draw(&mut c,f,p,sample,place);
 if let Some(old)=last.as_ref(){let areas=ui::changed(old,&c);if areas.len()<=10{d.show(&c,&areas)?}else{d.show_all(&c)?}}else{d.show_all(&c)?}
 let id=loop{match d.wait_for_event()?{Event::ButtonRelease(e)=>if let Some(Hit::Row(k))=ui::hit(&h,e.event_x.into(),e.event_y.into()){break k},Event::Expose(e)if e.count==0=>d.show_all(&c)?,Event::DestroyNotify(_)=>return Err("Display closed".into()),_=>{}}};
 last=Some(c);
 if id<2||(60..=67).contains(&id){save(p)?;return Ok(id)}
 panel.change(id,p);
 if id==81&&!portable::enabled()&&p["bedtime"]==true{
 if let Some(level)=p["bed_warmth"].as_i64(){panel.levels[1]=light(LIGHT[1],Some(level as i32))}
 }
 }}
pub fn settings(d:&Display,f:&Fonts,p:&mut Value,tab:usize)->Res<()>{open(d,f,p,SAMPLE,None,tab)?;Ok(())}
#[test]fn controls(){
 let f=load_fonts().unwrap();let mut c=Canvas::new(1236,1648);
 let mut v=json!({"recent":["sample"],"night":false});
 let place=Place{sec:4,count:76,page:3,pages:14,marked:false,has_mark:true,back:true};
 let mut panel=Panel{tab:0,levels:[Some(14),Some(6)],msg:String::new()};
 for tab in 0..5{panel.tab=tab;
 let hits=panel.draw(&mut c,&f,&v,SAMPLE,Some(&place));
 for (i,(a,k))in hits.iter().enumerate(){
 assert!(a.x>=0&&a.y>=0&&a.x+a.w<=1236&&a.y+a.h<=1648);
 assert_eq!(ui::hit(&hits,a.x+a.w/2,a.y+a.h/2),Some(k.clone()));
 for (b,_) in &hits[i+1..]{assert!(a.x+a.w<=b.x||b.x+b.w<=a.x||a.y+a.h<=b.y||b.y+b.h<=a.y)}
 }
 if let Ok(dir)=std::env::var("UI_OUT"){let mut bytes=b"P5\n1236 1648\n255\n".to_vec();bytes.extend_from_slice(&c.px);fs::write(format!("{dir}/Panel{tab}.pgm"),bytes).unwrap()}
 }
 v["left"]=json!(true);v["size"]=json!(54);panel.change(83,&mut v);panel.change(81,&mut v);assert!(v["night"]==true && v["quiet"]==true);panel.change(80,&mut v);
 assert_eq!(v["size"],54);assert_eq!(v["left"],true);assert_eq!(v["night"],false);
 panel.change(166,&mut v);assert_eq!(v["size"],44);for _ in 0..60{for id in [43,44,47]{panel.change(id,&mut v)}}
 assert_eq!(v["size"],68);assert_eq!(v["space"],115);assert_eq!(v["pad"],165);
 for id in [41,51,53,55,57,59,48]{panel.change(id,&mut v)}
 for key in ["night","swipe","quiet","left","invert"]{assert_eq!(v[key],true)}
 assert_eq!(v["recent"][0],"sample");assert_eq!(num(&v,"size",46,32,68),46)
}

pub fn startup(d:&Display,f:&Fonts,dark:bool)->Res<()> {
 let mut canvas=Canvas::new(1236,1648);
 let mut result=None;
 loop{
 canvas.px.fill(255);
 let mut s=Sheet{c:&mut canvas,f,h:vec![]};
 let active=std::path::Path::new("start-on-boot").is_file();
 s.label(60,145,"Start on boot",70.);
 s.group(250,if active{"CONFIGURED"}else{"OFF"});
 s.label(60,372,"Open Margin automatically",52.);
 for(i,line)in ["Margin opens after the Kindle starts up.","You may briefly see the Kindle home screen.","Exit Margin to return to your Kindle.","","Enabling adds a file to the Kindle system","partition. Disabling removes that file.","","To turn it off over USB, delete the file","start-on-boot in extensions/margin."].iter().enumerate(){
 s.sub(60,470+68*i as i32,line);
 }
 if let Some(msg)=result{
 s.label(60,1210,msg,38.);
 s.key(r(56,1430,1124,142),"Done",1,true);
 }else{
 if active{
 s.sub(60,1180,"Updated Margin? Refresh to use this version on startup.");
 s.sub(60,1242,"This rewrites the startup job with the new app checksum.");
 s.key(r(56,1430,338,142),"Cancel",1,false);
 s.key(r(418,1430,344,142),"Disable",2,false);
 s.key(r(786,1430,394,142),"Refresh",3,true);
 }else{
 s.key(r(56,1430,485,142),"Cancel",1,false);
 s.key(r(564,1430,616,142),"Enable",2,true);
 }
 }
 if dark{for p in &mut s.c.px{*p=255-*p}}
 d.show_all(s.c)?;
 loop{match d.wait_for_event()?{
 Event::ButtonRelease(e)=>match ui::hit(&s.h,e.event_x.into(),e.event_y.into()){
 Some(Hit::Row(1))=>return Ok(()),
 Some(Hit::Row(n@(2|3)))=>{
 let disable=active&&n==2;
 let status=std::process::Command::new("/bin/sh").args(["-c",include_str!("boot.sh"),"margin",if disable{"disable"}else{"enable"}]).status()?;
 result=Some(match status.code(){
 Some(0) if disable=>"Automatic startup is off.",
 Some(0)=>"Enabled. Restart your Kindle to test it.",
 Some(12|14)=>"This Kindle lacks the required startup tools.",
 Some(13)=>"Another startup file already uses this name.",
 Some(15)=>"Could not verify the Margin app.",
 Some(17)=>"System already writable. No system edits made.",
 Some(19)=>"Read-only restore failed. Restart your Kindle.",
 _=>"Setup incomplete. Check launch.log over USB."
 });break},
 _=>{}},
 Event::Expose(e)if e.count==0=>d.show_all(s.c)?,
 Event::DestroyNotify(_)=>return Err("Closed".into()),_=>{}}}
 }
}
