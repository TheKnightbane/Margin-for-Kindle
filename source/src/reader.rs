use super::*;
use fontdue::Font;
use epub::Epub;
mod drawer;
mod paper;
mod peek;
use companion::{activity,gestures};
struct Line{picture:Option<(usize,usize,Vec<u8>)>,dash:bool,at:usize,text:String,indent:bool,last:bool}
struct Reader{ink:epub::Marks,caps:bool,inline:bool,pace:usize,remaining:Vec<usize>,later_words:usize,highlights:Vec<(usize,usize,usize)>,heading:bool,spaced:bool,strong:bool,book:Epub,sec:usize,lines:Vec<Line>,page:usize,starts:Vec<usize>,step:i32,pad:i32,size:i32,night:bool,space:i32,marks:Vec<places::Mark>,justify:bool,anchor:usize,sans:bool}
// Keep offsets in normalized UTF-8 bytes, as in earlier Margin releases.
fn ornament(text:&str)->bool {
    matches!(text.trim(),"***"|"* * *"|"⁂"|"• • •")
}

fn layout(text:&str,font:&Font,size:i32,width:i32,heading:bool,spaced:bool,breaks:&[usize])->Vec<Line>{
    let mut lines=Vec::new();
    let mut after_break=true;
    let space=font.metrics(' ',size as f32).advance_width;
    let mut offset=0;
    for (index,para) in text.lines().enumerate(){
        if (heading && index==0) || ornament(para){
            lines.push(Line{picture:None,dash:false,at:offset,text:para.into(),indent:false,last:true});
            offset+=para.len()+1;
            after_break=true;
            continue
        }
        let mut indent=!spaced && !after_break;
        after_break=false;
        let mut line=String::new();
        let mut pen=0.;
        let mut start=offset;
        for mut word in para.split_whitespace(){
            let mut limit=(width-if indent{size}else{0}) as f32;
            let mut word_width=word.chars().map(|ch|font.metrics(ch,size as f32).advance_width).sum::<f32>();
            if !line.is_empty() && pen+space+word_width>limit {
                // Split only at a publisher's discretionary break. The dash is paint-only.
                let mut dash=false;
                if let Some(n)=breaks.iter().rev().copied().filter_map(|p|p.checked_sub(offset)).find(|&n|{
                    n>=2 && n+2<=word.len() && word.is_char_boundary(n) && pen+space+(ui::width(font,size as f32,&word[..n])+ui::width(font,size as f32,"-"))as f32<=limit
                }){
                    line.push(' ');line.push_str(&word[..n]);word=&word[n..];offset+=n;dash=true;
                    word_width=word.chars().map(|ch|font.metrics(ch,size as f32).advance_width).sum();
                }
                lines.push(Line{picture:None,dash,at:start,text:std::mem::take(&mut line),indent,last:false});
                indent=false;
                start=offset;
                pen=0.;
                limit=width as f32;
            }
            if !line.is_empty(){line.push(' ');pen+=space;}
            if word_width<=limit {
                line.push_str(word);
                pen+=word_width;
                offset+=word.len();
            } else {
                for ch in word.chars(){
                    let advance=font.metrics(ch,size as f32).advance_width;
                    if pen+advance>limit && !line.is_empty(){
                        lines.push(Line{picture:None,dash:false,at:start,text:std::mem::take(&mut line),indent,last:false});
                        indent=false;
                        limit=width as f32;
                        start=offset;
                        pen=0.;
                    }
                    line.push(ch);
                    pen+=advance;
                    offset+=ch.len_utf8();
                }
            }
            offset+=1;
        }
        if !line.is_empty(){lines.push(Line{picture:None,dash:false,at:start,text:line,indent,last:true})}
    }
    lines
}

const TOP:i32=119;
const CHAPTER_TOP:i32=386;
const BOTTOM:i32=1504;

fn line_advance(line:&Line,step:i32,spaced:bool)->i32{
    if let Some((_,h,_))=&line.picture{return *h as i32+32}
    step+if line.last&&spaced {step/3}else{0}
}

// The same geometry is used for pagination and ink, including chapter openers.
fn page_starts(lines:&[Line],size:i32,step:i32,heading:bool,spaced:bool)->Vec<usize>{
    let mut starts=vec![0];
    let mut start=0;
    while start<lines.len(){
        let opener=start==0 && heading;
        let first=start+usize::from(opener);
        let mut baseline=if opener{CHAPTER_TOP}else{TOP}+size;
        let mut end=first;
        while end<lines.len() && baseline+size/4<=BOTTOM {
            if lines[end].picture.is_some() && baseline-size+line_advance(&lines[end],step,spaced)>BOTTOM{break}
            baseline+=line_advance(&lines[end],step,spaced);
            end+=1;
        }
        if end==lines.len(){break}
        if end>first+3 {
            // Keep the first and last two lines of a paragraph together where possible.
            if ornament(&lines[end-1].text) || (lines[end-2].last && !lines[end-1].last){
                end-=1;
            } else if !lines[end-1].last && lines[end].last {
                end-=if lines[end-3].last{2}else{1};
            } else if end+1==lines.len(){end-=1;}
        }
        start=end.max(start+1);
        starts.push(start);
    }
    starts
}

// Strengthen fine strokes on E Ink without changing advances or saved positions.
pub fn darken(c:&mut Canvas,top:i32,bottom:i32){
    for y in top.max(0) as usize..(bottom as usize).min(c.h){
        let row=&mut c.px[y*c.w..(y+1)*c.w];
        for x in (1..row.len()).rev(){row[x]=row[x].min(row[x-1]);}
    }
}
pub fn draw_line(c:&mut Canvas,font:&Font,text:&str,size:i32,x:i32,base:i32,available:i32,justify:bool){
 let words=text.split_whitespace().count()as i32;
 let extra=available-ui::width(font,size as f32,text);
 if justify&&words>=4&&extra>0&&extra*3<(words-1)*size{
 let mut pen=x as f32;let add=extra as f32/(words-1)as f32+font.metrics(' ',size as f32).advance_width;
 for word in text.split_whitespace(){c.text(font,size as f32,pen.round()as i32,base,0,word);
 pen+=word.chars().map(|ch|font.metrics(ch,size as f32).advance_width).sum::<f32>()+add}
 }else{c.text(font,size as f32,x,base,0,text);}
}
fn val(v:&Value,k:&str,default:i32,min:i32,max:i32)->i32{v[k].as_i64().unwrap_or(default as i64).clamp(min as i64,max as i64)as i32}
#[derive(Clone,Debug)]
struct Word{area:Rect,from:usize,to:usize,text:String}
impl Reader{
 fn words(&self,font:&Font)->Vec<Word>{
 let mut result=vec![];
 let opening=self.page==0&&self.heading;
 let mut base=if opening{CHAPTER_TOP}else{TOP}+self.size;
 let size=self.size as f32;
 for line in &self.lines[self.first()+usize::from(opening)..self.end()]{
 let mut x=(self.pad+if line.indent{self.size}else{0}) as f32;
 let count=line.text.split_whitespace().count()as i32;
 let extra=1236-self.pad-x as i32-ui::width(font,size,&line.text);
 let justified=self.justify&&!line.last&&count>=4&&extra>0&&extra*3<(count-1)*self.size;
 let gap=font.metrics(' ',size).advance_width+if justified{extra as f32/(count-1)as f32}else{0.};
 let mut off=line.at;
 if !ornament(&line.text){
 for word in line.text.split_whitespace(){
 let width=word.chars().map(|c|font.metrics(c,size).advance_width).sum::<f32>();
 result.push(Word{area:r(x.round()as i32,base-self.size,width.ceil()as i32,self.size+self.size/5),from:off,to:off+word.len(),text:word.into()});
 x+=width+gap;off+=word.len()+1;
 }}
 base+=line_advance(line,self.step,self.spaced);
 }
 result
 }
 fn selection(&self,font:&Font,start:(i32,i32),end:(i32,i32))->Option<(usize,usize,String)>{
 let words=self.words(font);
 let closest=|(x,y):(i32,i32)|words.iter().enumerate().min_by_key(|(_,w)|{
 let a=w.area;
 (x-x.clamp(a.x,a.x+a.w)).abs()+2*(y-y.clamp(a.y,a.y+a.h)).abs()
 }).map(|(i,_)|i);
 let i=closest(start)?;let j=closest(end)?;
 let a=words[i].area;
 if !r(a.x-30,a.y-25,a.w+60,a.h+50).contains(start.0,start.1){return None}
 let range=&words[i.min(j)..=i.max(j)];
 let mut text=String::new();
 for w in range{if !text.is_empty(){text.push(' ')}text.push_str(&w.text)}
 Some((range[0].from,range.last()?.to,text))
 }
}
impl Reader{
 fn new(mut book:Epub,p:&Value,v:&Value)->Self{
 if v["identity"].as_str().is_none_or(|x|x==book.identity()) && v["seen_ranges"].is_object(){book.seen=v["seen_ranges"].clone();}
 let marks=places::load(v,book.count());Self{ink:Default::default(),caps:p["caps"]==true,inline:p["inline"]!=false,book,marks,pace:activity::rate(p),remaining:vec![],later_words:0,highlights:vec![],heading:false,spaced:p["spaced"]==true,strong:p["strong"]==true,justify:p["ragged"]!=true,anchor:0,sec:0,lines:vec![],page:0,starts:vec![0],step:0,pad:val(p,"pad",85,45,165),size:val(p,"size",46,32,68),space:val(p,"space",135,115,165),night:p["night"]==true,sans:p["sans"]==true}
 }
 fn first(&self)->usize{self.starts[self.page]}
 fn end(&self)->usize{self.starts.get(self.page+1).copied().unwrap_or(self.lines.len())}
 fn pos(&self)->usize{self.lines.get(self.first()).map_or(0,|l|l.at)}
 fn pages(&self)->usize{self.starts.len()}
 fn seek(&mut self,pos:usize){
    let line=self.lines.partition_point(|l|l.at<=pos).saturating_sub(1);
    self.page=self.starts.partition_point(|&i|i<=line).saturating_sub(1);
    self.anchor=if pos==usize::MAX{self.pos()}else{pos};
 }
 fn load(&mut self,mut i:usize,pos:usize,back:bool,font:&Font)->Res<bool>{
 while i<self.book.count(){
 let (text,mut heading,ink)=self.book.decorated(i)?;
 if !text.is_empty(){
 let width=1236-self.pad*2;
 // Leave unusually long titles in normal flow to avoid losing words.
 if heading{
    let title=text.lines().next().unwrap_or("");
    let lines=ui::wrap(font,self.size.min(48) as f32,title,width,2);
    heading=lines.join(" ")==title;
 }
 self.heading=heading;
 let mut lines=layout(&text,font,self.size,width,heading,self.spaced,&ink.breaks);
 if self.inline{paper::illustrate(&mut self.book,&ink,&mut lines,heading,width)}
 self.ink=ink;
 self.step=self.size*self.space/100;
 self.starts=page_starts(&lines,self.size,self.step,heading,self.spaced);
 self.lines=lines;self.sec=i;
 // Count words during layout. No book scans or text tokenization on a page turn.
 let mut counts=vec![0usize;self.pages()+1];
 for pg in (0..self.pages()).rev(){
   let end=self.starts.get(pg+1).copied().unwrap_or(self.lines.len());
   counts[pg]=counts[pg+1]+self.lines[self.starts[pg]..end].iter().map(|l|l.text.split_whitespace().count()).sum::<usize>();
 }
 let following=(i+1..self.book.count()).map(|j|self.book.section_bytes(j)).sum::<u64>();
 self.later_words=((counts[0] as u64).saturating_mul(following)/self.book.section_bytes(i).max(1)).min(100_000_000) as usize;
 self.remaining=counts;
 self.seek(if pos==usize::MAX{pos}else{pos.min(text.len())});
 return Ok(true)}
 if back{if i==0{break}i-=1}else{i+=1}
 }Ok(false)
 }
 fn turn(&mut self,forward:bool,font:&Font)->Res<bool>{
 if forward{if self.page+1<self.pages(){self.page+=1;self.anchor=self.pos();return Ok(true)}
 self.load(self.sec+1,0,false,font)}else if self.page>0{self.page-=1;self.anchor=self.pos();Ok(true)}else if self.sec>0{self.load(self.sec-1,usize::MAX,true,font)}else{Ok(false)}
 }
 fn marked(&self)->Option<usize>{self.marks.iter().position(|&(sec,pos,_)|sec==self.sec&&pos>=self.pos()&&self.lines.get(self.end()).is_none_or(|l|pos<l.at))}
 fn toggle(&mut self)->&'static str{
 if let Some(i)=self.marked(){self.marks.remove(i);return "Bookmark removed"}
 if self.marks.len()>=500{return "Bookmark limit reached"}
 let text=self.lines.iter().skip(self.first()).take(3).map(|l|l.text.as_str()).collect::<Vec<_>>().join(" ");
 self.marks.insert(0,(self.sec,self.pos(),text.chars().take(115).collect()));"Bookmark saved"
 }
 fn record(&self,p:&mut Value,b:&Book){
 let k=key(b);let frac=(self.sec as f64+(self.page+1)as f64/self.pages().max(1)as f64)/self.book.count()as f64;
 p["positions"][k]=json!({"identity":self.book.identity(),"seen_ranges":self.book.seen,"seen":activity::now(),"sec":self.sec,"pos":self.anchor,"progress":frac,"marks":self.marks});
 for (name,v)in [("size",json!(self.size)),("pad",json!(self.pad)),("space",json!(self.space)),("sans",json!(self.sans)),("night",json!(self.night))]{p[name]=v;}
 let mut recent=p["recent"].as_array().cloned().unwrap_or_default();recent.retain(|x|x!=k);recent.insert(0,json!(k));recent.truncate(5);p["recent"]=json!(recent);
 }
 fn progress(&self)->f32{
     (self.sec as f32+(self.page+1)as f32/self.pages()as f32)/self.book.count()as f32
 }
 fn title<'a>(&'a self,b:&'a Book)->&'a str{
     let name=&self.book.names[self.sec];
     if name.starts_with("Section ") || self.page==0 && self.heading {&b.title}else{name}
 }
 fn opening(&self,c:&mut Canvas,font:&Font){
     let title=&self.lines[0].text;
     let width=1236-2*self.pad;
     let mut size=(self.size+20).clamp(60,78);
     while size>self.size.min(48) && ui::width(font,size as f32,title)>width {size-=2}
     let lines=ui::wrap(font,size as f32,title,width,2);
     for (i,l) in lines.iter().enumerate(){
         let y=if lines.len()==1 {251} else {207+i as i32*(size+12)};
         center(c,font,l,size as f32,self.pad,y,width,0);
     }
     flourish(c,335);

 }
 fn paint(&self,c:&mut Canvas,f:&Fonts,font:&Font,b:&Book,quiet:bool,msg:&str){
     c.px.fill(255);
     if !quiet{
         c.text(&f.bold,30.,46,65,50,"‹  Back");
         center(c,&f.regular,self.title(b),32.,174,65,888,52);
         if self.marked().is_none(){
             let a=r(1131,25,33,46);
             c.fill(r(a.x,a.y,a.w,4),60);
             for dx in [0,29]{c.fill(r(a.x+dx,a.y,4,a.h),60)}
             for x in 0..33{c.fill(r(a.x+x,57+(x-16i32).abs()*2/3,1,5),60)}
         }
     }
     if self.marked().is_some(){
         for x in 0..50{c.fill(r(1122+x,0,1,67+(x-25i32).abs()*2/3),0)}
     }
     let opener=self.page==0&&self.heading;
     if opener{self.opening(c,font);}
     let mut base=if opener{CHAPTER_TOP}else{TOP}+self.size;
     for line in &self.lines[self.first()+usize::from(opener)..self.end()]{
         let x=self.pad+if line.indent{self.size}else{0};
         if let Some((w,h,data))=&line.picture{
             let top=(base-self.size+12)as usize;
             for (dy,row)in data.chunks_exact(*w).take(*h).enumerate(){
                 let a=(top+dy)*c.w+(c.w-*w)/2;
                 c.px[a..a+w].copy_from_slice(row)
             }
         }else if ornament(&line.text){flourish(c,base-self.size/3)}
         else{paper::line(self,c,font,line,x,base,opener&&line.at==self.lines[0].text.len()+1)}
         base+=line_advance(line,self.step,self.spaced);
     }
     if self.highlights.iter().any(|&(sec,start,end)|sec==self.sec && end>self.pos() && self.lines.get(self.end()).is_none_or(|l|start<l.at)){
        for w in self.words(font){
            if self.highlights.iter().any(|&(sec,start,end)|sec==self.sec&&w.to>start&&w.from<end){
                let a=w.area;c.fill(r(a.x,a.y+a.h+1,a.w,3),58);
            }
        }
     }
     if self.strong{darken(c,TOP-5,BOTTOM+8)}
     if !quiet && msg.is_empty(){
         let frac=self.progress();
         let w=1236-2*self.pad;
         design::meter(c,r(self.pad,1531,w,5),frac);
         let pct=format!("{:.0}%",100.*frac);
         let remaining=self.pages()-self.page-1;
         let label=match remaining{
             0 if self.sec+1==self.book.count()=>"End of book".into(),
             0=>"End of section".into(),
             _=>{let words=self.remaining[self.page+1];
             format!("~{} section  ·  ~{} book",activity::eta(words,self.pace),activity::eta(words+self.later_words,self.pace))}
         };
         let page=format!("{} / {}",self.page+1,self.pages());
         c.text(&f.bold,29.,self.pad,1600,38,&page);
         center(c,&f.regular,&label,28.,307,1600,622,44);
         c.text(&f.bold,30.,1236-self.pad-ui::width(&f.bold,30.,&pct),1600,38,&pct);
     }
     if !msg.is_empty(){
         round(c,r(157,1528,922,95),24,12);
         center(c,&f.bold,msg,34.,167,1588,902,255);
     }
     if self.night{for pixel in &mut c.px{*pixel=255-*pixel}}
 }
}
fn flourish(c:&mut Canvas,y:i32){
    for x in [473,655]{c.fill(r(x,y-1,108,3),112)}
    for (x,radius) in [(595,4),(618,11),(641,4)]{
        for dy in -radius..=radius{
            let w=radius-i32::abs(dy);
            c.fill(r(x-w,y+dy,w*2+1,1),15)
        }
    }
}
pub fn serif()->Option<&'static Font>{
 static FACE:std::sync::OnceLock<Option<Font>>=std::sync::OnceLock::new();
 FACE.get_or_init(||ui::load_font(&["/usr/java/lib/fonts/Bookerly-Regular.ttf","/mnt/us/fonts/Fast_Serif.ttf","/System/Library/Fonts/Supplemental/Georgia.ttf"])).as_ref()}
pub fn run(d:&Display,f:&Fonts,b:&Book,p:&mut Value)->Res<bool>{
 let mut s=Reader::new(Epub::open(&b.path)?,p,&p["positions"][key(b)]);
 let serif=serif();let face=|sans:bool|if sans{&f.regular}else{serif.unwrap_or(&f.regular)};
 let v=&p["positions"][key(b)];let i=val(v,"sec",0,0,s.book.count()as i32-1)as usize;
 if !s.load(i,val(v,"pos",0,0,6000000)as usize,false,face(s.sans))?{return Err("No readable text".into())}
 let mut away=activity::now().saturating_sub(v["seen"].as_u64().unwrap_or(u64::MAX))/86400;
 let session_start=std::time::Instant::now();
 let mut first_draw=true;
 let mut back=None;let mut msg="";
 let mut db=companion::read().ok();
 if let Some(store)=&mut db{
    if let Err(_)=companion::learn(store,b){msg="Could not save series data"}
    s.highlights=companion::marks(store,b);
 }else{msg="Companion file unavailable"}
 let mut pick_word=false;let mut finished=false;
 let mut last_saved=None;
 let mut cache=paper::Cache::default();let mut last_page=None;
 let mut c=Canvas::new(1236,1648);let mut turn=0;
 loop{

 if turn==0{cache.clear()}
 let old=std::mem::replace(&mut c,cache.take(&s).unwrap_or_else(||{
 let mut frame=Canvas::new(1236,1648);s.paint(&mut frame,f,face(s.sans),b,p["quiet"]==true,msg);frame
 }));
 let clean=msg.is_empty();
 if turn!=0{cache.turns+=1}

 if turn!=0&&p["swipe"]==true{
 let x=if turn>0{824}else{0};d.show(&c,&[r(x,0,412,1648)])?;d.conn.sync()?;
 d.show(&c,&[r(412,0,412,1648),r(824-x,0,412,1648)])?;
 }else if turn!=0 && cache.turns%if s.night{5}else{9}!=0{
 let regions=ui::changed(&old,&c);
 if regions.len()>16{d.show_all(&c)?}else{d.show(&c,&regions)?}
 }else{d.show_all(&c)?}
 if turn!=0{if let Some((sec,page))=last_page{cache.keep(sec,page,old)}}
 last_page=clean.then_some((s.sec,s.page));
 turn=0;
 s.book.visit(s.sec,s.pos(),s.lines[s.end()-1].at+s.lines[s.end()-1].text.len());
 let stamp=(s.sec,s.anchor,s.marks.len(),s.night,p["quiet"]==true,s.size,s.space,s.pad,s.sans,s.spaced);
 if last_saved!=Some(stamp){
    s.record(p,b);
    if save(p).is_ok(){last_saved=Some(stamp)}else{
        s.paint(&mut c,f,face(s.sans),b,p["quiet"]==true,"Could not save your place");
        d.show_all(&c)?;
    }
 }
 if first_draw{
    first_draw=false;
    d.conn.get_input_focus()?.reply()?;
    let _=fs::remove_file("resume-pending");
    if std::env::var_os("MARGIN_BOOT").is_some(){let _=fs::remove_file("boot-pending");}
 }
 if away>=3 && p["catch_up"]!=false && (s.sec>0 || s.pos()>0){
    let days=std::mem::take(&mut away);
    if let Some(store)=&db{
      if companion::recall::show(d,f,s.night,store,b,(s.sec,s.pos()),&mut s.book,days,false).is_err(){msg="Recap unavailable"}
      continue
    }
 }
 away=0;
 if clean{let font=face(s.sans);cache.prime(&mut s,f,font,b,p)}
 let started_reading=std::time::Instant::now();
 let released;
 let mut down=None;let (x,y)=loop{match d.wait_for_event()?{
 Event::ButtonPress(e) if e.event_y>=1520&&!pick_word=>{
 if let Some(ev)=peek::hold(d,f,&mut s,b,db.as_ref(),&c)?{released=ev.time;break(ev.event_x as i32,ev.event_y as i32)}
 down=None;
 },
 Event::ButtonPress(e)=>down=Some((e.event_x as i32,e.event_y as i32,e.time)),Event::ButtonRelease(e)=>{released=e.time;break(e.event_x as i32,e.event_y as i32)},Event::Expose(e)if e.count==0=>d.show_all(&c)?,Event::DestroyNotify(_)=>return Err("Closed".into()),_=>{}}};
 msg="";
 let zone=gestures::zone(p,x);
 let side=y>=105 && (y<1520 || p["quiet"]==true) && zone!=0;
 let elapsed=started_reading.elapsed().as_secs();
 if (3..=180).contains(&elapsed){
   let mut forward=side && ((zone>0)!=(p["left"]==true));
   if let Some((sx,sy,start))=down{
     let dx=x-sx;
     if pick_word || (released.wrapping_sub(start)>=450 && sy>=TOP && sy<BOTTOM){forward=false}
     else if dx.abs()>=145&&dx.abs()>2*(y-sy).abs(){forward=gestures::forward(p,dx)==Some(true)}
     else if (y-sy).abs()>=115{forward=false}
   }
   activity::log(p,activity::day(),elapsed,s.remaining[s.page]-s.remaining[s.page+1],forward);
   s.pace=activity::rate(p);last_saved=None;
 }
 if p["bedtime"]==true&&p["bed_minutes"].as_u64().is_some_and(|m|m>0&&session_start.elapsed().as_secs()/60>=m){
 if companion::message(d,f,s.night,"Time for bed","Your place is saved. Exit this book now?","Close book")?{break}
 p["bedtime"]=json!(false);continue
 }
 if let Some((sx,sy,started))=down{
 if !pick_word && (y-sy).abs()>2*(x-sx).abs(){
   if let Some((idx,delta))=gestures::vertical(p,sx,y-sy){
      msg=match light(LIGHT[idx],None).and_then(|v|light(LIGHT[idx],Some(v+delta))){
         Some(_) if idx==0=>"Brightness adjusted",Some(_)=>"Warmth adjusted",None=>"Light control unavailable"
      };continue
   }
 }
 let single=std::mem::take(&mut pick_word);
 if single || (released.wrapping_sub(started)>=450 && sy>=TOP && sy<BOTTOM) {
   if let Some((start,end,text))=s.selection(face(s.sans),(sx,sy),(x,y)){
    if let Some(store)=&mut db{
       let old=s.highlights.len();
       if companion::word(d,f,s.night,store,b,(s.sec,start),end,s.lines[s.end()-1].at+s.lines[s.end()-1].text.len(),&mut s.book,&text).is_err(){msg="Could not save entry"}
       s.highlights=companion::marks(store,b);if s.highlights.len()>old{msg="Highlight saved"}
    }else{msg="Companion file unavailable"}
    continue
   }
   if single{continue}
 }

 let dx=x-sx;
 if dx.abs()>=145&&dx.abs()>2*(y-sy).abs(){
 let Some(forward)=gestures::forward(p,dx)else{continue};
 let font=face(s.sans);match cache.turn(&mut s,forward,font){Ok(true)=>turn=if dx<0{1}else{-1},Ok(false) if forward=>{finished=true;break},Ok(false)=>msg="Beginning of book",Err(_)=>msg="Could not open section"}
 continue}
 if (y-sy).abs()>130{continue}
 }
 if y<105&&x<160{break}
 if y<115&&x>=1060{msg=s.toggle();continue}
 if side || (TOP..BOTTOM).contains(&y){
 if !s.ink.notes.is_empty(){
 if let Some(w)=s.words(face(s.sans)).iter().find(|w|w.area.contains(x,y)){
 if let Some((_,_,href))=s.ink.notes.iter().find(|(a,b,_)|*a<w.to&&*b>w.from){
 if let Some(body)=s.book.popup(s.sec,href){companion::message(d,f,s.night,"Footnote",&body,"Back to page")?;continue}
 }}}}
 if side{
 let forward=(zone>0) != (p["left"]==true);
 let font=face(s.sans);match cache.turn(&mut s,forward,font){Ok(true)=>turn=if zone>0{1}else{-1},Ok(false) if forward=>{finished=true;break},Ok(false)=>msg="Beginning of book",Err(_)=>msg="Could not open section"}
 continue}
 let old=s.anchor;
 let choice=if y<105&&p["study"]==true{drawer::Action::Open(84)}else if y<105 {match p["shortcut"].as_u64(){
 Some(1)=>drawer::Action::Open(63),Some(2)=>drawer::Action::Open(84),
 Some(3)=>drawer::Action::Night,Some(4)=>drawer::Action::Focus,
 Some(5)=>drawer::Action::Open(85),_=>drawer::Action::Open(66)}} else {
     drawer::show(d,f,&s,&c,p["quiet"]==true,back.is_some())?
 };
 let id=match choice{
    drawer::Action::Focus=>{p["quiet"]=json!(p["quiet"]!=true);continue}
    drawer::Action::Night=>{s.night=!s.night;p["night"]=json!(s.night);continue}
    drawer::Action::Go(page)=>{
        back=Some((s.sec,s.anchor));
        s.page=page;s.anchor=s.pos();continue
    }
    drawer::Action::Open(85)=>{
        if let Some(store)=&db{companion::recall::show(d,f,s.night,store,b,(s.sec,s.pos()),&mut s.book,0,false)?}
        else{msg="Companion file unavailable"}continue
    }
    drawer::Action::Open(84)=>{
        let end=s.lines[s.end()-1].at+s.lines[s.end()-1].text.len();
        if let Some(store)=&mut db{
            match companion::open(d,f,s.night,store,b,(s.sec,end),(s.sec,s.pos()),&mut s.book){
                Ok(true)=>{pick_word=true;msg="Tap a word or name on this page"},
                Ok(false)=>{},Err(_)=>msg="Companion unavailable"
            }
            s.highlights=companion::marks(store,b);
        }else{msg="Companion file unavailable"}
        continue
    }
    drawer::Action::Open(n)=>n,
    _=>continue,
 };
 let id=if (80..=83).contains(&id){
 let sample=s.lines.iter().skip(s.first()).take(10).map(|l|l.text.as_str()).collect::<Vec<_>>().join(" ");
 let place=preferences::Place{sec:s.sec,count:s.book.count(),page:s.page,pages:s.pages(),marked:s.marked().is_some(),has_mark:!s.marks.is_empty(),back:back.is_some()};
 preferences::open(d,f,p,&sample,Some(&place),id-80)?
 }else{id};
 if id==0{break}
 let mut target=(s.sec,old,false);
 match id{
 60 if s.sec>0=>target=(s.sec-1,0,true),60=>msg="Beginning of book",
 61=>target=(s.sec+1,0,false),
 62=>msg=s.toggle(),
 63|66=>if let Some((i,pos))=places::browse(d,f,&s.book.names,s.sec,&s.marks,id==63,p["night"]==true)?{target=(i,pos,false)},
 67=>if let Some((i,pos))=back{target=(i,pos,false)},
 64=>target=(0,0,false),65=>target=(s.book.count()-1,usize::MAX,true),_=>{}}
 let next=(val(p,"size",46,32,68),val(p,"space",135,115,165),val(p,"pad",85,45,165),p["sans"]==true,p["spaced"]==true);
 let before=(s.size,s.space,s.pad,s.sans,s.spaced);
 let changed_ink=s.inline!=(p["inline"]!=false);
 s.inline=p["inline"]!=false;s.caps=p["caps"]==true;
 s.strong=p["strong"]==true;s.night=p["night"]==true;s.justify=p["ragged"]!=true;
 if target!=(s.sec,old,false)||before!=next||changed_ink{
 (s.size,s.space,s.pad,s.sans,s.spaced)=next;
 let previous=(s.sec,old);
 let moved=if target.0==s.sec && before==next&&!changed_ink{
    s.seek(target.1);true
 }else{matches!(s.load(target.0,target.1,target.2,face(s.sans)),Ok(true))};
 if !moved{
 msg="Section unavailable";(s.size,s.space,s.pad,s.sans,s.spaced)=before;
 }else if previous!=(s.sec,s.anchor)&&id>=60{back=Some(previous)} }
 }s.record(p,b);save(p)?;Ok(finished)
}
#[test]fn resume_and_turn(){
 if let Ok(dir)=std::env::var("CHECK_COVERS"){
 let catalog=json_file(&format!("{dir}/catalog.json"));
 let key=catalog.as_object().unwrap().keys().next().unwrap().to_owned();
 let mut b=shelf::book(PathBuf::from(key.replacen("/mnt/us","/Volumes/Kindle",1)));
 b.title="The North Passage".into();
 let mut p=json!({});let mut s=Reader::new(Epub::open(&b.path).unwrap(),&p,&p);
 let f=load_fonts().unwrap();let font=serif().unwrap();
 assert!(s.load(0,0,false,&font).unwrap());while s.pages()<3{assert!(s.load(s.sec+1,0,false,&font).unwrap())}
 assert!(s.turn(true,&font).unwrap());let pos=s.pos();assert!(pos>0);
 assert_eq!(s.toggle(),"Bookmark saved");s.record(&mut p,&b);let v=&p["positions"][super::key(&b)];
 let mut t=Reader::new(Epub::open(&b.path).unwrap(),&p,v);
 assert!(t.load(v["sec"].as_u64().unwrap()as usize,v["pos"].as_u64().unwrap()as usize,false,&font).unwrap());
 assert_eq!(s.marks,t.marks);assert!(t.marked().is_some());assert_eq!(pos,t.pos());
 assert!(t.turn(false,&font).unwrap());assert_eq!(t.pos(),0);assert_eq!(t.anchor,0);
 assert!(t.turn(true,&font).unwrap());assert_eq!(t.pos(),pos);
 t.size=54;assert!(t.load(t.sec,pos,false,&font).unwrap());assert!(t.pos()<=pos);assert_eq!(t.anchor,pos);assert!(t.marked().is_some());
 assert!(t.turn(false,&font).unwrap());assert_eq!(t.toggle(),"Bookmark saved");assert_eq!(t.marks.len(),2);assert_eq!(t.toggle(),"Bookmark removed");assert_eq!(t.marks.len(),1);
 t.size=46;assert!(t.load(t.sec,pos,false,&font).unwrap());assert_eq!(t.pos(),pos);
 let mut c=Canvas::new(1236,1648);
 if let Ok(dir)=std::env::var("UI_OUT"){
 t.paint(&mut c,&f,&font,&b,false,"");let mut bytes=b"P5\n1236 1648\n255\n".to_vec();bytes.extend_from_slice(&c.px);fs::write(format!("{dir}/Read07.pgm"),bytes).unwrap();
 }
 for menu in [true,false]{
 t.paint(&mut c,&f,&font,&b,menu,"");
 assert!(c.px.iter().filter(|x|**x==0).count()>3000);

 }
 }}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture()->Reader{
        let path=Path::new(env!("CARGO_MANIFEST_DIR")).join("src/reader/sample.epub");
        Reader::new(Epub::open(&path).unwrap(),&json!({}),&Value::Null)
    }
    fn snapshot(c:&Canvas,name:&str){
        if let Ok(dir)=std::env::var("UI_OUT"){
            let mut bytes=b"P5\n1236 1648\n255\n".to_vec();
            bytes.extend_from_slice(&c.px);
            fs::write(format!("{dir}/{name}.pgm"),bytes).unwrap();
        }
    }
    #[test]
    fn typography_extremes(){
        let f=load_fonts().unwrap();
        let mut s=fixture();
        let face=serif().unwrap_or(&f.regular);
        assert!(s.load(0,0,false,face).unwrap());
        assert!(s.heading && s.pages()>2);
        assert!(s.turn(true,face).unwrap());
        let pos=s.pos();
        assert_eq!(s.toggle(),"Bookmark saved");
        let original=s.book.section(0).unwrap();
        for font in [face,&f.regular]{
            for size in [32,46,68]{
                for (pad,space,spaced) in [(45,115,false),(165,165,true),(85,135,false)]{
                    s.size=size;s.pad=pad;s.space=space;s.spaced=spaced;
                    assert!(s.load(0,pos,false,font).unwrap());
                    assert_eq!(s.anchor,pos);
                    assert!(s.marked().is_some());
                    assert_eq!(s.lines.iter().map(|l|l.text.as_str()).collect::<Vec<_>>().join(" "),original.replace('\n'," "));
                    for page in 0..s.pages(){
                        s.page=page;
                        let opening=s.heading && page==0;
                        let mut y=if opening{CHAPTER_TOP}else{TOP}+size;
                        assert!(s.first()<s.end());
                        for l in &s.lines[s.first()+usize::from(opening)..s.end()]{
                            assert!(y+size/4<=BOTTOM);
                            assert!(ui::width(font,size as f32,&l.text)<=1236-2*pad-if l.indent{size}else{0});
                            y+=line_advance(l,s.step,spaced);
                        }
                    }
                }
            }
        }
        assert!(s.turn(true,face).unwrap());assert!(!s.heading);
        assert!(s.turn(false,face).unwrap());assert!(s.heading);
    }
    #[test]
    fn preview_controls_and_theme(){
        let f=load_fonts().unwrap();
        let face=serif().unwrap_or(&f.regular);
        let mut s=fixture();
        let b=shelf::book("North Sea.epub".into());
        let mut c=Canvas::new(1236,1648);
        assert!(s.load(0,0,false,face).unwrap());
        s.paint(&mut c,&f,face,&b,false,"");snapshot(&c,"Chapter");
        let words=s.words(face);
        let tap=|i:usize|{let a=words[i].area;(a.x+a.w/2,a.y+a.h/2)};
        let (start,end,text)=s.selection(face,tap(3),tap(0)).unwrap();
        assert_eq!(text,"By the time the");
        s.highlights.push((s.sec,start,end));s.paint(&mut c,&f,face,&b,false,"");snapshot(&c,"Highlight");
        s.highlights.clear();
        assert!(s.turn(true,face).unwrap());
        s.paint(&mut c,&f,face,&b,false,"");snapshot(&c,"Page");
        let before=c.px.clone();
        let anchor=s.anchor;
        for (page,name) in [(s.page,"Controls"),(s.pages()-1,"Peek")] {
            let areas=drawer::draw(&mut c,&f,&s,page,false,true);
            for (i,(a,_)) in areas.iter().enumerate(){
                assert!(a.x>=0 && a.y>=0 && a.x+a.w<=1236 && a.y+a.h<=1648);
                for (b,_) in &areas[i+1..] {
                    assert!(a.x+a.w<=b.x || b.x+b.w<=a.x || a.y+a.h<=b.y || b.y+b.h<=a.y);
                }
            }
            assert_eq!(&before[..1236*516],&c.px[..1236*516]);
            snapshot(&c,name);
        }
        assert_eq!(s.anchor,anchor);
        s.seek(usize::MAX);
        assert_eq!(s.page+1,s.pages());
        s.seek(anchor);
        assert_eq!(s.page,1);
        assert_eq!(s.anchor,anchor);
        s.night=true;
        s.paint(&mut c,&f,face,&b,false,"");
        assert!(c.px.iter().zip(before).all(|(a,b)|*a==255-b));
        s.strong=true;s.spaced=true;s.toggle();
        assert!(s.load(0,anchor,false,face).unwrap());
        s.paint(&mut c,&f,face,&b,true,"");snapshot(&c,"Focus");
        assert!(c.px[1520*1236..].iter().all(|v|*v==0));
    }
}
#[test]
#[ignore]
fn speed12(){
 let f=load_fonts().unwrap();let face=serif().unwrap_or(&f.regular);
 let mut s=Reader::new(Epub::open(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/reader/sample.epub")).unwrap(),&json!({}),&Value::Null);
 let b=shelf::book("North Sea.epub".into());let mut c=Canvas::new(1236,1648);
 s.load(0,0,false,face).unwrap();
 let mut app=App::new(true);app.go(Page::Library);
 for mode in 0..2{
 let mut times=vec![];
 for k in 0..330{
 let start=std::time::Instant::now();
 if mode==0{s.page=k%s.pages();s.paint(&mut c,&f,face,&b,false,"");}else{std::hint::black_box(app.paint(&mut c,&f));}
 std::hint::black_box(&c.px);
 if k>=30{times.push(start.elapsed().as_micros())}
 }
 times.sort();println!("RENDER {} median {} us p95 {} us",["page","shelf"][mode],times[150],times[284]);
 }
}
