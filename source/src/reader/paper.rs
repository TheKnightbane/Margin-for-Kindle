use super::*;
pub fn illustrate(book:&mut Epub,ink:&epub::Marks,lines:&mut Vec<Line>,heading:bool,width:i32){
 let mut budget=1_400_000;
 for (pos,name) in ink.pictures.iter().take(8){
  let Ok(raw)=book.image(name)else{continue};
  let Ok((w,h,px))=art::gray(&raw,width.min(910)as u16,500)else{continue};
  if w<45||h<40||px.len()>budget{continue}
  budget-=px.len();
  let mut n=lines.partition_point(|l|l.at<*pos).max(heading as usize);
  if n==lines.len()&&n>0&&*pos<=lines[n-1].at{n-=1}
  lines.insert(n,Line{at:*pos,text:String::new(),indent:false,last:true,picture:Some((w,h,px)),dash:false});
 }
 for pos in ink.scenes.iter().take(128){
  let n=lines.partition_point(|l|l.at<*pos);
  if n>0&&n<lines.len(){lines.insert(n,Line{at:*pos,text:"⁂".into(),indent:false,last:true,picture:None,dash:false})}
 }
}
pub fn line(s:&Reader,c:&mut Canvas,font:&Font,l:&Line,x:i32,base:i32,opening:bool){
 let n=s.size as f32;let max=1236-s.pad-x;
 let mut fi=s.ink.faces.partition_point(|v|v.1<=l.at);
 let cap=s.caps&&opening;
 let has_style=s.ink.faces.get(fi).is_some_and(|v|v.0<l.at+l.text.len());
 let links=s.ink.notes.iter().any(|(a,b,_)|*a<l.at+l.text.len()&&*b>l.at);
 if !has_style&&!links&&!cap&&!l.dash{return draw_line(c,font,&l.text,s.size,x,base,max,s.justify&&!l.last)}
 let count=l.text.split_whitespace().count()as i32;
 let extra=max-ui::width(font,n,&l.text);
 let gap=if s.justify&&!l.last&&!l.dash&&count>=4&&extra>0&&extra*3<(count-1)*s.size{extra as f32/(count-1)as f32}else{0.};
 let mut pen=x as f32;
 for(i,ch)in l.text.char_indices(){
 let at=l.at+i;
 while s.ink.faces.get(fi).is_some_and(|v|v.1<=at){fi+=1}
 let style=s.ink.faces.get(fi).filter(|v|v.0<=at).map_or(0,|v|v.2);
 let adv=font.metrics(ch,n).advance_width;
 let size=if cap&&i==0{n*1.85}else{n};
 let left=pen.round()as i32-(font.metrics(ch,size).advance_width-adv).round()as i32;
 c.styled(font,size,left,base,0,ch.encode_utf8(&mut [0;4]),style);
 if links && s.ink.notes.iter().any(|(a,b,_)|*a<=at&&*b>at){c.fill(r(left,base+6,adv.ceil()as i32,2),70)}
 pen+=adv+if ch==' '{gap}else{0.};
 }
 if l.dash{c.text(font,n,pen.round()as i32,base,0,"-");}
}
// Only keep two adjacent bitmaps. Drop both after navigation, settings or annotations.
#[derive(Default)]
pub struct Cache{frames:Vec<(usize,usize,Canvas)>,pub turns:usize,pub next:Option<Reader>}
impl Cache{
 pub fn clear(&mut self){self.frames.clear();self.next=None}
 pub fn take(&mut self,s:&Reader)->Option<Canvas>{
 let i=self.frames.iter().position(|v|(v.0,v.1)==(s.sec,s.page))?;
 Some(self.frames.swap_remove(i).2)
 }
 pub fn keep(&mut self,sec:usize,pg:usize,c:Canvas){
 self.frames.retain(|v|(v.0,v.1)!=(sec,pg));
 if self.frames.len()>=2{self.frames.remove(0);}
 self.frames.push((sec,pg,c))
 }
 pub fn prime(&mut self,s:&mut Reader,f:&Fonts,font:&Font,b:&Book,p:&Value){
 if s.page+1<s.pages(){
 if self.frames.iter().any(|v|(v.0,v.1)==(s.sec,s.page+1)){return}
 let mut c=Canvas::new(1236,1648);s.page+=1;
 s.paint(&mut c,f,font,b,p["quiet"]==true,"");
 self.keep(s.sec,s.page,c);s.page-=1;
 }else if self.next.is_none() && s.sec+1<s.book.count() && s.book.section_bytes(s.sec+1)<400_000{
 let Ok(copy)=Epub::open(&b.path)else{return};
 let mut t=Reader::new(copy,p,&Value::Null);
 if !matches!(t.load(s.sec+1,0,false,font),Ok(true)){return}
 t.marks=s.marks.clone();t.pace=s.pace;t.highlights=s.highlights.clone();
 let mut c=Canvas::new(1236,1648);t.paint(&mut c,f,font,b,p["quiet"]==true,"");
 self.keep(t.sec,0,c);self.next=Some(t);
 }
 }
 pub fn turn(&mut self,s:&mut Reader,forward:bool,font:&Font)->Res<bool>{
 if forward&&s.page+1==s.pages(){
 if let Some(mut t)=self.next.take(){
 t.book.seen=std::mem::take(&mut s.book.seen);t.pace=s.pace;
 *s=t;return Ok(true)
 }}
 self.next=None;s.turn(forward,font)
 }
}
#[test]fn pages()->Res<()>{
 let path=Path::new(env!("CARGO_MANIFEST_DIR")).join("src/reader/sample.epub");
 let b=shelf::book(path.clone());let f=load_fonts()?;let mut t=Reader::new(Epub::open(&path)?,&Value::Null,&Value::Null);
 t.load(0,0,false,&f.regular)?;let mut cache=Cache::default();cache.prime(&mut t,&f,&f.regular,&b,&Value::Null);
 assert_eq!(t.page,0);cache.turn(&mut t,true,&f.regular)?;
 let cached=cache.take(&t).unwrap();let mut actual=Canvas::new(1236,1648);
 t.paint(&mut actual,&f,&f.regular,&b,false,"");assert_eq!(cached.px,actual.px);
 t.book.visit(0,0,12);t.book.visit(0,30,41);assert_eq!(t.book.visited(0,30)?[12..].trim(),"");
 t.book.visit(0,11,32);assert_eq!(t.book.ranges(0),[(0,41)]);
 Ok(())
}

#[test]
fn device_preview()->Res<()>{
 let Ok(root)=std::env::var("MARGIN_READ_ONLY")else{return Ok(())};
 let root=Path::new(&root);let f=load_fonts()?;let font=serif().unwrap_or(&f.regular);
 let p:Value=serde_json::from_slice(&fs::read(root.join("extensions/margin/preferences.json"))?)?;
 let mut paths=BTreeSet::new();
 for folder in ["Books","documents"]{scan(&root.join(folder),0,&mut paths)}
 let mut c=Canvas::new(1236,1648);
 let(mut read,mut sections,mut anchors,mut pics,mut spans)=(0,0,0,0,0);
 for (j,path)in paths.iter().enumerate(){
 let b=shelf::book(path.clone());let k=format!("/mnt/us/{}",path.strip_prefix(root)?.display());
 let v=&p["positions"][k.as_str()];let mut t=Reader::new(Epub::open(path)?,&p,v);
 let sec=v["sec"].as_u64().unwrap_or(0)as usize;let pos=v["pos"].as_u64().unwrap_or(0)as usize;
 if !t.load(sec,pos,false,font)?{return Err(format!("Empty at {j}").into())}
 if v.is_object(){assert_eq!(t.anchor,pos);anchors+=1}
 t.paint(&mut c,&f,font,&b,false,"");read+=1;
 for i in 0..t.book.count(){
 let (raw,_,marks)=t.book.decorated(i)?;
 if raw.is_empty(){continue}
 sections+=1;pics+=marks.pictures.len();spans+=marks.faces.len();
 if i%10==0&&t.load(i,0,false,font)?{t.paint(&mut c,&f,font,&b,false,"");}
 }
 }
 println!("Read {read} EPUBs with {sections} sections and {anchors} saved anchors. {pics} pictures, {spans} emphasis spans.");assert!(read>0);Ok(())
}
