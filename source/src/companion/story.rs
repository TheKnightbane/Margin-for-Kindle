//! Local character cards. Co-occurrence is evidence of a shared sentence only.
use super::*;
use std::collections::{BTreeMap,BTreeSet};
use recall::{candidate,cleaned};
fn aliases(db:&Value,b:&Book,at:Point,word:&str)->BTreeSet<String>{
 let mut names=BTreeSet::from([cleaned(word).to_lowercase()]);
 for _ in 0..6{
 let old=names.len();
 for n in array(&db["notes"]).iter().filter(|n|n["kind"]=="Alias"&&journal::visible(db,n,key(b),at,false)){
 let a=strv(n,"name").to_lowercase();let other=strv(n,"text").to_lowercase();
 if names.contains(&a)||names.contains(&other){names.insert(a);names.insert(other);}
 }
 if names.len()==old{break}
 }names
}
#[derive(Default)]
struct Card{mentions:usize,related:BTreeMap<String,usize>,events:Vec<(String,String)>,possible:BTreeSet<String>}
fn feed(c:&mut Card,title:&str,text:&str,names:&BTreeSet<String>){
 for line in text.split_inclusive(['.','?','!','\n','。']){
 let mut count=0;let mut others=BTreeSet::new();
 for w in line.split_whitespace().map(cleaned).filter(|s|!s.is_empty()&&s.len()<72){
 if names.contains(&w.to_lowercase()){count+=1}
 else if candidate(w)&&others.len()<16{others.insert(w);}
 }
 if count==0{continue}
 c.mentions+=count;
 let lower=line.to_lowercase();let hint=lower.contains("known as ")||lower.contains("called ");
 for w in others{
 if c.related.len()<1024||c.related.contains_key(w){*c.related.entry(w.into()).or_default()+=1}
 if hint&&c.possible.len()<128{c.possible.insert(w.into());}
 }
 if c.events.len()>=50{c.events.remove(1);}
 c.events.push((title.to_string(),line.trim().chars().take(420).collect()));
 }
}
fn card<'a>(f:&'a Fonts,name:&str,names:&BTreeSet<String>,c:&Card)->Sheet<'a>{
 let mut s=Sheet::new(f,"Story Memory");let face=reader::serif().unwrap_or(&f.bold);
 center(&mut s.c,face,name,76.,56,326,1124,0);
 let linked=names.len().saturating_sub(1);
 s.label(&format!("{} mention{}   ·   {} linked name{}",c.mentions,if c.mentions==1{""}else{"s"},linked,if linked==1{""}else{"s"}),403);
 round(&mut s.c,r(54,466,1128,430),26,235);
 s.c.text(&f.bold,28.,94,534,50,"LAST SEEN");
 let last=c.events.last().map(|v|v.1.as_str()).unwrap_or("No earlier appearance recorded. Read a little further or link another name.");
 for (i,line)in ui::wrap(face,42.,last,1016,5).iter().enumerate(){s.c.text(face,42.,94,606+i as i32*58,0,line);}
 let mut pairs=c.related.iter().collect::<Vec<_>>();pairs.sort_by_key(|p|std::cmp::Reverse(*p.1));
 let list=pairs.iter().take(4).map(|p|p.0.as_str()).collect::<Vec<_>>().join("   ·   ");
 s.label(&ui::fit(&f.regular,34.,&format!("Seen together    {}",if list.is_empty(){"—"}else{&list}),1080),982);
 s.btn(r(54,1050,1128,126),"Timeline & first appearance",1,true);
 s.btn(r(54,1208,550,125),"Notes & connections",2,false);
 s.btn(r(631,1208,551,125),"Link a nickname",3,false);
 s.btn(r(54,1398,1128,125),"Return to page",0,false);s
}
fn collect(book:&mut epub::Epub,at:Point,names:&BTreeSet<String>,c:&mut Card,total:&mut usize){
 for i in 0..=at.0.min(book.count()-1){
 if *total>=18_000_000{break}
 if let Ok(s)=book.visited(i,if i==at.0{at.1}else{usize::MAX}){
 *total+=s.len();feed(c,&format!("{} · Section {}",book.title,i+1),&s,names);
 }}
}
pub fn profile(d:&Display,f:&Fonts,dark:bool,db:&mut Value,b:&Book,at:Point,book:&mut epub::Epub,term:&str)->Res<()>{
 let name=cleaned(term);if name.is_empty(){return Ok(())}
 loop{
 let names=aliases(db,b,at,name);let mut c=Card::default();let mut bytes=0;
 let prefs=vault::read("preferences.json")?;
 let mut prior=prefs["positions"].as_object().into_iter().flatten().filter(|(k,v)|series::before(db,k,key(b))&&v["seen_ranges"].is_object()).collect::<Vec<_>>();
 prior.sort_by(|a,b|series::order(db,a.0).partial_cmp(&series::order(db,b.0)).unwrap_or(std::cmp::Ordering::Equal));
 for(k,v)in prior.iter().rev().take(6).rev(){
 let path=Path::new(k);if !path.starts_with("/mnt/us")||path.components().any(|p|p==std::path::Component::ParentDir){continue}
 if let Ok(mut old)=epub::Epub::open(path){
 if v["identity"]!=old.identity(){continue}
 old.seen=v["seen_ranges"].clone();collect(&mut old,(usize::MAX,usize::MAX),&names,&mut c,&mut bytes);
 }}
 bytes=0;collect(book,at,&names,&mut c,&mut bytes);
 loop{match card(f,name,&names,&c).pick(d,dark)?{
 1=>timeline(d,f,dark,&c.events)?,
 2=>{let rows:Rows=array(&db["notes"]).iter().filter(|v|journal::visible(db,v,key(b),at,false)&&[strv(v,"name"),strv(v,"text")].iter().any(|s|s.split_whitespace().any(|w|names.contains(&cleaned(w).to_lowercase())))).map(|v|(format!("{} · {}",strv(v,"kind"),strv(v,"name")),strv(v,"text").to_string())).collect();
 let n=choose(d,f,dark,"Connections","Your saved notes and relationships",&rows,"+ New")?;
 if n==1{journal::create(d,f,dark,db,b,at,name)?}else if n>=10{message(d,f,dark,&rows[n-10].0,&rows[n-10].1,"Done")?;}},
 3=>{let hint=c.possible.iter().next().map_or("Enter one name you recognize".into(),|v|format!("Possible match: {v}. Confirm only if correct."));
 if let Some(t)=input(d,f,dark,"Link alias",&hint,"",64)?{
 let alias=cleaned(&t);
 if !alias.is_empty()&&!alias.contains(char::is_whitespace)&&!names.contains(&alias.to_lowercase()){
 journal::add(db,b,at,at.1,"Alias",name,alias,"")?;break
 }}},
 _=>return Ok(())
 }}
 }
}
pub fn timeline(d:&Display,f:&Fonts,dark:bool,rows:&Rows)->Res<()>{
 loop{let n=choose(d,f,dark,"Story timeline","Earlier passages in reading order",rows,"")?;
 if n<10{return Ok(())}let row=&rows[n-10];message(d,f,dark,&row.0,&row.1,"Done")?;}
}
pub fn cast(d:&Display,f:&Fonts,dark:bool,db:&mut Value,b:&Book,at:Point,book:&mut epub::Epub)->Res<()>{
 let rows=recall::cast(book,at);
 loop{let n=choose(d,f,dark,"Story Memory","Possible names from pages you opened",&rows,"Timeline")?;
 if n==1{
 let mut notes=array(&db["notes"]).iter().filter(|n|journal::visible(db,n,key(b),at,false)).collect::<Vec<_>>();
 notes.sort_by_key(|v|((series::order(db,strv(v,"book")).unwrap_or(0.)*10000.) as u64,location(v)));
 timeline(d,f,dark,&notes.into_iter().map(|v|(format!("{} · {}",strv(v,"title"),strv(v,"name")),strv(v,"text").into())).collect())?;
 }else if n>=10{profile(d,f,dark,db,b,at,book,&rows[n-10].0)?}else{return Ok(())}}
}
#[test]fn aliases_at_location(){
 let b=shelf::book("b".into());let db=json!({"notes":[{"book":"b","kind":"Alias","sec":1,"pos":10,"name":"Mara","text":"Mae"}]});
 assert_eq!(aliases(&db,&b,(1,9),"Mae").len(),1);
 let names=aliases(&db,&b,(1,11),"Mae");let mut c=Card::default();feed(&mut c,"North Sea","Mara left with Elias. Mae found the letter still inside the atlas.",&names);
 assert_eq!(c.mentions,2);assert_eq!(c.related.get("Elias"),Some(&1));
 let f=load_fonts().unwrap();tests::snapshot("StoryMemory",&card(&f,"Mara",&names,&c).c.px);
}
