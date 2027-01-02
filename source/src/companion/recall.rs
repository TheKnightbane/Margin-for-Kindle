// Deliberately extractive. Only inspect normalized text through the supplied byte boundary.
use super::*;
use std::collections::{BTreeMap,VecDeque};
#[derive(Default)]
struct Name{count:usize,first:Point,last:Point,display:String}
#[derive(Default)]
struct Index{names:BTreeMap<String,Name>,lines:VecDeque<(Point,String)>,first:Option<(Point,String)>,partial:bool}
pub(super) fn cleaned(word:&str)->&str{
 let w=word.trim_matches(|c:char|!c.is_alphabetic());
 w.strip_suffix("’s").or_else(||w.strip_suffix("'s")).unwrap_or(w)
}
pub(super) fn candidate(w:&str)->bool{
 w.chars().next().is_some_and(char::is_uppercase)&&w.chars().skip(1).any(char::is_lowercase)&& w.len()<=52 &&
 !matches!(w,"On"|"In"|"It"|"Is"|"To"|"By"|"As"|"At"|"Of"|"Or"|"So"|"If"|"An"|"No"|"My"|"He"|"Me"|"We"|"Up"|"Do"|"Be"|"Go"|"Oh"|"Ah"|"Day"|"Again"|"Wherever"|"Perhaps"|"Finally"|"The"|"This"|"That"|"You"|"They"|"Them"|"She"|"Her"|"His"|"There"|"Their"|"But"|"What"|"When"|"Which"|"Who"|"Where"|"Why"|"Then"|"Now"|"And"|"For"|"Had"|"With"|"Not"|"Yes"|"Yet"|"How"|"Did"|"Are"|"Was"|"Here"|"From"|"After"|"Before"|"One"|"Out"|"Just"|"All"|"Only"|"Into"|"Some"|"Two"|"Chapter"|"Part"|"Book"|"Its"|"Our"|"Can"|"Could"|"Would"|"Still"|"Never"|"Other"|"Well"|"Your"|"About"|"Another"|"Each"|"More"|"Most"|"Sometimes"|"Something"|"Nothing"|"Over"|"Because"|"Even"|"Inside"|"Across"|"Behind"|"Through")
}
impl Index{
 fn feed(&mut self,sec:usize,raw:&str,bound:usize,term:&str){
 let mut limit=bound.min(raw.len());while !raw.is_char_boundary(limit){limit-=1}
 let text=&raw[..limit];
 let mut begin=0;
 for line in text.split_inclusive(['.','?','!','\n','。']){
 let mut found=false;
 for token in line.split_whitespace(){
 let w=cleaned(token);if w.is_empty()||w.len()>80{continue}
 let at=(sec,w.as_ptr() as usize-text.as_ptr() as usize);
 if !term.is_empty(){
 if w.to_lowercase()==term{found=true}
 }else if candidate(w){
 let k=w.to_lowercase();if self.names.len()>=6000&&!self.names.contains_key(&k){self.partial=true;continue}
 let n=self.names.entry(k).or_default();
 if n.count==0{n.first=at;n.display=w.to_owned()}
 n.count+=1;n.last=at;
 }
 }
 if (found||term.is_empty())&&line.trim().chars().take(2).count()>1{
 let entry=((sec,begin),line.trim().chars().take(420).collect::<String>());
 if found&&self.first.is_none(){self.first=Some(entry.clone())}
 if self.lines.len()>=if term.is_empty(){4}else{16}{self.lines.pop_front();}
 self.lines.push_back(entry)
 }
 begin+=line.len()
 }
 }
 fn ranked(&self)->Vec<&Name>{
 let mut v:Vec<_>=self.names.values().filter(|n|n.count>=2).collect();
 v.sort_by_key(|n|std::cmp::Reverse((n.count,n.last)));v
 }
}
fn build(book:&mut epub::Epub,at:Point,term:&str)->Index{
 let mut idx=Index::default();let mut total=0;
 let term=cleaned(term).to_lowercase();
 for sec in 0..=at.0.min(book.count()-1){
 if total>24_000_000{idx.partial=true;break}
 match book.visited(sec,if sec==at.0{at.1}else{usize::MAX}){
 Ok(s)=>{total+=s.len();idx.feed(sec,&s,if sec==at.0{at.1}else{usize::MAX},&term)},
 Err(_)=>idx.partial=true
 }}
 if !term.is_empty(){
 if let Some(first)=idx.first.take(){if idx.lines.front()!=Some(&first){idx.lines.push_front(first)}}
 }
 idx
}
fn loading(d:&Display,f:&Fonts,dark:bool)->Res<()>{
 let mut c=Canvas::new(1236,1648);
 center(&mut c,&f.bold,"Looking through earlier pages…",40.,50,837,1136,10);
 if dark{for x in &mut c.px{*x=255-*x}}d.show_all(&c)
}
fn note_matches<'a>(db:&'a Value,b:&Book,at:Point,term:&str)->Vec<&'a Value>{
 let name=term.to_lowercase();
 array(&db["notes"]).iter().rev().filter(|n|{
 journal::visible(db,n,key(b),at,false) && (name.is_empty()||[strv(n,"name"),strv(n,"text")].iter().any(|s|s.split_whitespace().any(|w|cleaned(w).to_lowercase()==name)))
 }).collect()
}
fn notes(d:&Display,f:&Fonts,dark:bool,db:&Value,b:&Book,at:Point,term:&str)->Res<()>{
 let hits=note_matches(db,b,at,term);
 let rows=hits.iter().map(|v|(format!("{}   ·   {}",strv(v,"kind"),strv(v,"name")),strv(v,"text").into())).collect();
 loop{
 let i=choose(d,f,dark,"Related notes","Your notes and relationships up to this page",&rows,"")?;
 if i==0{return Ok(())}
 let v=hits[i-10];message(d,f,dark,strv(v,"name"),strv(v,"text"),"Done")?;
 }
}
pub fn name(d:&Display,f:&Fonts,dark:bool,db:&Value,b:&Book,at:Point,book:&mut epub::Epub,term:&str)->Res<()>{
 if cleaned(term).is_empty(){return Ok(())}
 loading(d,f,dark)?;
 let idx=build(book,at,term);
 let count=note_matches(db,b,at,term).len();
 let mut rows=vec![(format!("Notes & relationships   ·   {count}"),"Saved details that mention this name".into())];
 for (i,((sec,_),text))in idx.lines.iter().enumerate(){
 let label=if i==0{"First match"}else if i+1==idx.lines.len(){"Latest match"}else{"Mention"};
 rows.push((format!("{label}   ·   Section {}",sec+1),text.clone()));
 }
 loop{
 let i=choose(d,f,dark,term,if idx.partial{"Partial results  ·  some text could not be checked"}else{"First and recent mentions through this page"},&rows,"")?;
 match i{0=>return Ok(()),10=>notes(d,f,dark,db,b,at,term)?,_=>{let row=&rows[i-10];message(d,f,dark,&row.0,&row.1,"Done")?;}}
 }
}
fn recap<'a>(f:&'a Fonts,idx:&Index,days:u64,notes:usize)->Sheet<'a>{
 let mut s=Sheet::new(f,"Catch me up");
 s.label(&if days>=3{format!("Welcome back   ·   {days} days away")}else{"Just before this page".into()},275);
 let face=reader::serif().unwrap_or(&f.bold);
 let recent=idx.lines.iter().rev().take(3).rev().map(|(_,t)|t.as_str()).collect::<Vec<_>>().join(" ");
 round(&mut s.c,r(54,338,1128,525),24,237);
 s.c.text(&f.bold,29.,100,411,45,if idx.partial{"EARLIER PASSAGES   ·   PARTIAL"}else{"WHERE YOU LEFT OFF"});
 for(i,l)in ui::wrap(face,42.,if recent.is_empty(){"You’re at the beginning. Your earlier passages will appear here."}else{&recent},1026,6).iter().enumerate(){s.c.text(face,42.,102,488+i as i32*57,0,l);}
 let mut names=idx.ranked();names.sort_by_key(|n|std::cmp::Reverse(n.last));
 let list=names.iter().take(4).map(|n|n.display.as_str()).collect::<Vec<_>>().join("   ·   ");
 s.label(&ui::fit(&f.regular,35.,if list.is_empty(){"Recurring names appear as you read"}else{&list},1110),968);
 s.btn(r(54,1040,1128,127),"Explore recurring names",1,false);
 s.btn(r(54,1192,1128,127),&format!("Notes & highlights   ·   {notes}"),2,false);
 s.btn(r(54,1410,1128,141),"Resume reading   ›",3,true);s
}
pub fn show(d:&Display,f:&Fonts,dark:bool,db:&Value,b:&Book,at:Point,book:&mut epub::Epub,days:u64,mut list:bool)->Res<()>{
 loading(d,f,dark)?;
 let idx=build(book,at,"");let ranked=idx.ranked();
 let rows=ranked.iter().map(|n|(n.display.clone(),format!("{} mentions   ·   First in section {}",n.count,n.first.0+1))).collect();
 let direct=list;
 loop{
 if list{
 let i=choose(d,f,dark,"Recall",if idx.partial{"Partial results   ·   possible names"}else{"Repeated names and places through this page"},&rows,"")?;
 if i==0{if direct{return Ok(())}list=false;continue}
 name(d,f,dark,db,b,at,book,&ranked[i-10].display)?;
 }else{
 match recap(f,&idx,days,note_matches(db,b,at,"").len()).pick(d,dark)?{
 1=>list=true,2=>notes(d,f,dark,db,b,at,"")?,_=>return Ok(())}
 }
 }
}
#[test]fn no_future(){
 assert!(!candidate("On"));assert!(candidate("Mara"));
 let t="Mara sees Élodie. Mara greets Élodie. Mara disappears tomorrow.";
 let bound=t.find("Mara disappears").unwrap();
 let mut idx=Index::default();idx.feed(0,t,bound,"");assert_eq!(idx.ranked().len(),2);assert_eq!(idx.names["mara"].count,2);
 assert!(idx.lines.iter().all(|(_,t)|!t.contains("tomorrow")));
 let mut hits=Index::default();hits.feed(0,t,bound,"mara");assert_eq!(hits.lines.len(),2);
 let mut truncated=Index::default();truncated.feed(0,t,t.find('É').unwrap()+1,"");assert!(!truncated.names.contains_key("élodie"));
 let mut book=epub::Epub::open(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/reader/sample.epub")).unwrap();
 let src=book.section(0).unwrap();assert!(build(&mut book,(0,src.len()),"").names.is_empty());book.visit(0,0,src.len());let idx=build(&mut book,(0,src.find("There was no letter").unwrap()),"");
 assert!(idx.names.contains_key("mara"));let f=load_fonts().unwrap();let s=recap(&f,&idx,6,3);super::tests::snapshot("CatchUp",&s.c.px);
}

pub(super) fn cast(book:&mut epub::Epub,at:Point)->Rows{
 let idx=build(book,at,"");idx.ranked().into_iter().take(500).map(|n|(n.display.clone(),format!("{} mentions · First in section {}",n.count,n.first.0+1))).collect()
}
