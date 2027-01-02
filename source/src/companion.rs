pub mod explore;
pub mod tools;
mod story;
// Shared touch surfaces. Reads and edits are explicit. No companion tasks run on page turns.
use super::*;
mod series;
pub mod audit;
pub mod gestures;
pub(crate) mod journal;
pub mod recall;
pub mod activity;
mod pictures;
mod lexicon;
pub use series::{shelves,book_tools,next_book,learn};
pub use journal::{open,word,marks};
pub use pictures::{sleep_image,settings};
pub type Point=(usize,usize);
const DB:&str="companion.json";
pub fn read()->Res<Value>{
 vault::read(DB)
}
fn write(db:&Value)->Res<()>{vault::put(DB,db)}
fn strv<'a>(v:&'a Value,name:&str)->&'a str{v[name].as_str().unwrap_or("")}
fn num(v:&Value,name:&str)->usize{v[name].as_u64().unwrap_or(0) as usize}
fn location(v:&Value)->Point{(num(v,"sec"),num(v,"pos"))}
fn array(v:&Value)->&[Value]{v.as_array().map(Vec::as_slice).unwrap_or_default()}
type Rows=Vec<(String,String)>;
struct Sheet<'a>{c:Canvas,f:&'a Fonts,h:Vec<(Rect,Hit)>}
impl<'a> Sheet<'a>{
 fn new(f:&'a Fonts,title:&str)->Self{
 let mut s=Self{c:Canvas::new(1236,1648),f,h:vec![]};
 s.btn(r(48,38,212,104),"‹  Back",0,false);
 center(&mut s.c,reader::serif().unwrap_or(&f.bold),title,57.,272,111,692,0);
 design::divider(&mut s.c,181);s
 }
 fn btn(&mut self,a:Rect,t:&str,k:usize,on:bool){design::control(&mut self.c,self.f,a,t,35.,on);self.h.push((a,Hit::Row(k)))}
 fn label(&mut self,t:&str,y:i32){center(&mut self.c,&self.f.regular,t,35.,54,y,1128,46)}
 fn body(&mut self,t:&str,y:i32,max:usize){
 let face=reader::serif().unwrap_or(&self.f.regular);
 for(i,l)in ui::wrap(face,43.,t,1080,max).iter().enumerate(){self.c.text(face,43.,78,y+i as i32*59,12,l);}
 }
 fn show(mut self,d:&Display,dark:bool)->Res<Hit>{
 if dark{for p in &mut self.c.px{*p=255-*p}}
 d.show_all(&self.c)?;wait(d,&self.c,&self.h)
 }
 fn pick(self,d:&Display,dark:bool)->Res<usize>{Ok(if let Hit::Row(n)=self.show(d,dark)?{n}else{0})}
}
fn wait(d:&Display,c:&Canvas,h:&[(Rect,Hit)])->Res<Hit>{
 loop{match d.wait_for_event()?{
 Event::ButtonRelease(e)=>if let Some(k)=ui::hit(h,e.event_x.into(),e.event_y.into()){return Ok(k)},
 Event::Expose(e)if e.count==0=>d.show_all(c)?,
 Event::DestroyNotify(_)=>return Err("Closed".into()),_=>{}
 }}
}
fn menu<'a>(f:&'a Fonts,title:&str,sub:&str,rows:&Rows,page:usize,action:&str)->Sheet<'a>{
 let mut s=Sheet::new(f,title);
 if !action.is_empty(){s.btn(r(964,38,221,104),action,1,true)}
 s.label(sub,264);
 for (j,(a,b))in rows.iter().skip(page*7).take(7).enumerate(){
 let y=317+j as i32*158;
 let face=reader::serif().unwrap_or(&f.bold);
 s.c.text(face,45.,65,y+56,0,&ui::fit(face,45.,a,1020));
 s.c.text(&f.regular,32.,66,y+111,60,&ui::fit(&f.regular,32.,b,1020));
 s.c.text(&f.bold,58.,1120,y+92,40,"›");
 s.c.fill(r(54,y+145,1128,2),198);
 s.h.push((r(50,y,1136,148),Hit::Row(10+page*7+j)));
 }
 if rows.is_empty(){s.label("Nothing here yet",795)}
 if page>0{s.btn(r(53,1470,299,118),"‹  Previous",2,false)}
 if (page+1)*7<rows.len(){s.btn(r(886,1470,299,118),"Next  ›",3,true)}
 if rows.len()>7{s.label(&format!("{} / {}",page+1,rows.len().div_ceil(7)),1540)}
 s
}
pub(crate) fn choose(d:&Display,f:&Fonts,dark:bool,title:&str,sub:&str,rows:&Rows,action:&str)->Res<usize>{
 let mut page=0;
 loop{match menu(f,title,sub,rows,page,action).pick(d,dark)?{2=>page-=1,3=>page+=1,n=>return Ok(n)}}
}
pub(crate) fn message(d:&Display,f:&Fonts,dark:bool,title:&str,body:&str,action:&str)->Res<bool>{
 let mut s=Sheet::new(f,title);s.body(body,346,16);
 if !action.is_empty(){s.btn(r(52,1430,1132,130),action,1,true)}
 Ok(s.pick(d,dark)?==1)
}
pub(crate) fn input(d:&Display,f:&Fonts,dark:bool,title:&str,hint:&str,old:&str,limit:usize)->Res<Option<String>>{
 let password=title=="Calibre password";
 let mut value=old.to_owned();let mut upper=value.is_empty()&&!password&&title!="Username";let mut sym=false;
 let mut last:Option<Canvas>=None;
 loop{
 let mut s=Sheet::new(f,title);s.btn(r(975,38,210,104),"Done",1,true);s.label(hint,262);
 let hidden;let mut shown=if password{hidden="•".repeat(value.chars().count());hidden.as_str()}else{value.as_str()};
 while ui::width(&f.regular,42.,shown)>5100{shown=&shown[shown.chars().next().unwrap().len_utf8()..]}
 let mut y=367;let mut x=66;
 for ch in shown.chars().chain(std::iter::once('│')){
 let w=ui::width(&f.regular,42.,&ch.to_string());
 if x+w>1170{y+=58;x=66}
 x+=s.c.text(&f.regular,42.,x,y,0,&ch.to_string());
 }
 design::divider(&mut s.c,657);s.label(&format!("{} / {}",value.chars().count(),limit),717);
 for(j,letters)in (if sym{ui::SYMBOLS}else{ui::LETTERS}).iter().enumerate(){
 let x=(1236-114*letters.len() as i32)/2;
 for(i,mut ch)in letters.chars().enumerate(){
 if upper{ch=ch.to_ascii_uppercase()}
 let a=r(x+i as i32*114,768+j as i32*134,107,121);
 design::control(&mut s.c,f,a,&ch.to_string(),42.,false);s.h.push((a,Hit::Key(ch)));
 }}
 for(i,(t,k))in [("Shift",Hit::Shift),(if sym{"ABC"}else{"#?!"},Hit::Symbols),("Space",Hit::Key(' ')),(".",Hit::Key('.')),("Delete",Hit::Delete)].into_iter().enumerate(){
 let a=r(50+229*i as i32,1320,218,123);design::control(&mut s.c,f,a,t,36.,i==0&&upper);s.h.push((a,k));
 }
 s.btn(r(52,1472,1132,113),"Clear text",2,false);
 if dark{for p in &mut s.c.px{*p=255-*p}}
 if let Some(prev)=&last{d.show(&s.c,&ui::changed(prev,&s.c))?}else{d.show_all(&s.c)?}
 let k=wait(d,&s.c,&s.h)?;last=Some(s.c);
 match k{Hit::Row(0)=>return Ok(None),Hit::Row(1)=>return Ok(Some(if password{value}else{value.trim().into()})),Hit::Row(2)=>value.clear(),
 Hit::Key(c) if value.chars().count()<limit=>{value.push(c);upper=false},Hit::Delete=>{value.pop();},Hit::Shift=>upper=!upper,Hit::Symbols=>sym=!sym,_=>{}}
 }
}

#[cfg(test)]
pub(crate) mod tests{
 use super::*;
 pub(crate) fn snapshot(name:&str,px:&[u8]){
 if let Ok(dir)=std::env::var("UI_OUT"){
 let mut data=b"P5\n1236 1648\n255\n".to_vec();data.extend_from_slice(px);
 fs::write(Path::new(&dir).join(format!("{name}.pgm")),data).unwrap()
 }}
 #[test]fn screens(){
 let f=load_fonts().unwrap();
 let series=vec![("1    North Sea".into(),"Helena Lake   ·   100% read".into()),("1.5    The Ferry".into(),"Helena Lake   ·   42% read".into()),("2    High Tide".into(),"Helena Lake   ·   0% read".into())];
 let entries=vec![("Mara West".into(),"Character   ·   North Sea   ·   Section 1".into()),("The old bookshop".into(),"Place   ·   North Sea   ·   Section 1".into()),("The letter was still inside the atlas.".into(),"Highlight   ·   North Sea   ·   Section 2".into())];
 for(name,title,sub,rows,action)in [
 ("Companion","Companion","Hold a word on the page for lookup and highlights",journal::hub(),"+ New"),
 ("Series","The Island","Open a book or add another volume",series,"+ Add"),
 ("Recap","Previously read","Earlier volumes only  ·  Set book numbers in Book tools",entries,""),
 ("LongList","Journal","Your entries",vec![("A long name".repeat(10),"Recalled".into());15],"+ New")]{
 let s=menu(&f,title,sub,&rows,usize::from(name=="LongList"),action);
 for(i,(a,k))in s.h.iter().enumerate(){
 assert!(a.x>=0&&a.y>=0&&a.x+a.w<=1236&&a.y+a.h<=1648);
 assert_eq!(ui::hit(&s.h,a.x+a.w/2,a.y+a.h/2).as_ref(),Some(k));
 for(b,_)in &s.h[i+1..]{assert!(a.x+a.w<=b.x||b.x+b.w<=a.x||a.y+a.h<=b.y||b.y+b.h<=a.y)}
 }snapshot(name,&s.c.px);
 }
 let px=pictures::quote(&f,&json!({"text":"A single lamp still burned in the window of the old bookshop, and the door stood open.","title":"North Sea"}));
 assert!(px.iter().filter(|&&p|p==0).count()>300);snapshot("SleepQuote",&px);
 }
}


fn more_rows(p:&Value)->Rows{
 vec![
 ("Touch controls".into(),"Tap zones, swipe direction, light and shortcuts".into()),
 ("Open last book".into(),if p["resume"]==false{"Off   ·   Start on Home"}else{"On   ·   Resume your last unfinished book"}.into()),
 ("Catch me up".into(),if p["catch_up"]==false{"Manual only   ·   Open from Companion"}else{"On   ·   After three days away from a book"}.into()),
 ("Activity & goals".into(),"Calendar, reading streak and personal pace".into()),
 ("Refresh library".into(),"Find new books and refresh your shelf".into()),
 ("Tools & backup".into(),"Phone transfer, reading options, import and recovery".into()),
 ("About Margin".into(),"0.14 preview   ·   Manual updates via GitHub".into())]
}
pub fn more(d:&Display,f:&Fonts,p:&mut Value)->Res<bool>{
 let dark=p["invert"]==true;
 loop{
 match choose(d,f,dark,"More settings","Reading, shortcuts and software",&more_rows(p),"")?{
 10=>gestures::show(d,f,p)?,
 i@(11|12)=>{let key=if i==11{"resume"}else{"catch_up"};p[key]=json!(p[key]==false);save(p)?},
 13=>activity::show(d,f,p)?,
 14=>return Ok(true),
 15=>return tools::open(d,f,p),16=>{message(d,f,dark,"Margin 0.14","Updates are manual. Download the latest Kindle ZIP from GitHub on your computer. Back up extensions/margin before merging files. If startup was on, refresh it after testing the new version.\n\ngithub.com/TheKnightbane/Margin-for-Kindle","Done")?;},
 _=>return Ok(false)
 }
 }
}
#[test]fn more_preview(){
 let f=load_fonts().unwrap();let s=menu(&f,"More settings","Reading, shortcuts and software",&more_rows(&json!({})),0,"");tests::snapshot("More",&s.c.px)
}
