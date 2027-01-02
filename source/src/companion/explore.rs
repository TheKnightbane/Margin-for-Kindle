use super::*;
use std::collections::BTreeMap;
fn choose_books(d:&Display,f:&Fonts,dark:bool,name:&str,books:&[Book],ids:&[usize],sub:impl Fn(usize)->String)->Res<Option<usize>>{
 let rows=ids.iter().map(|&i|(books[i].title.clone(),sub(i))).collect();
 let n=choose(d,f,dark,name,&format!("{} books   ·   Tap a title for details",ids.len()),&rows,"")?;
 Ok(n.checked_sub(10).and_then(|j|ids.get(j).copied()))
}
fn stamp(p:&Value,b:&Book)->u64{p["positions"][key(b)]["seen"].as_u64().unwrap_or(0)}
fn date(t:u64)->String{
 let (y,m,d)=activity::ymd((t/86400)as i64);format!("{y}-{m:02}-{d:02}")
}
fn bulk(d:&Display,f:&Fonts,p:&mut Value,books:&[Book])->Res<()>{
 let dark=p["invert"]==true;let mut picked=BTreeSet::new();let mut page=0;
 loop{
 let rows=books.iter().enumerate().map(|(i,b)|(format!("{}   {}",if picked.contains(&i){"✓"}else{"○"},b.title),b.author.clone())).collect();
 let n=menu(f,"Select books",&format!("{} selected",picked.len()),&rows,page,"Apply").pick(d,dark)?;
 match n{0=>return Ok(()),2=>page-=1,3=>page+=1,1=>{
 if picked.is_empty(){continue}
 let a=choose(d,f,dark,"Organize","Apply to selected books",&vec![("Up next".into(),"Add to queue".into()),("Favorite".into(),"Mark as favorites".into()),("Collection".into(),"Assign a custom shelf".into()),("Clear collection".into(),"Keep books and reading data".into()),("Clear queue".into(),"Remove these from Up next".into())],"")?;
 let label=if a==12{let Some(t)=input(d,f,dark,"Collection","Shelf name","",50)?else{continue};if t.is_empty(){continue}t}else{String::new()};
 if a==0{continue}
 for &i in &picked{let b:&Book=&books[i];let k=key(b);match a{
 10|14=>p["queue"][k]=json!(a==10),11=>p["fav"][k]=json!(true),12|13=>p["collections"][k]=json!(label),_=>{}}}
 save(p)?;return Ok(())
 },n if n>=10=>if !picked.insert(n-10){picked.remove(&(n-10));},_=>{}}
 }
}
fn recommendations(books:&[Book],db:&Value,p:&Value)->Vec<(usize,String)>{
 let mut best=BTreeMap::new();let mut out=vec![];
 for(i,b)in books.iter().enumerate(){
 let k=key(b);let g=series::group(db,k);let progress=b.progress.unwrap_or(0.);
 if progress>=0.99{continue}
 if p["queue"][k]==true{out.push((i,"On your Up next shelf".into()))}
 if !g.is_empty()&&series::order(db,k).is_some(){
 let prev=best.entry(g).or_insert(i);
 if series::before(db,k,key(&books[*prev])){*prev=i}
 }}
 for (g,i)in best{
 if books.iter().any(|x|series::group(db,key(x))==g&&x.progress.unwrap_or(0.)>=0.99)&&!out.iter().any(|v|v.0==i){
 out.push((i,format!("Continue {}",strv(&db["series"][key(&books[i])],"name"))))
 }}
 let mut recent=(0..books.len()).filter(|&i|books[i].progress.is_some_and(|x|x>0.&&x<0.99)).collect::<Vec<_>>();
 recent.sort_by_key(|&i|std::cmp::Reverse(stamp(p,&books[i])));
 for i in recent.into_iter().take(5){if !out.iter().any(|v|v.0==i){out.push((i,"Pick up where you stopped".into()))}}
 if out.is_empty(){out.extend(books.iter().enumerate().filter(|(_,b)|b.progress.unwrap_or(0.)==0.).take(7).map(|(i,_)|(i,"Unread on this Kindle".into())))}
 out
}
pub fn stacks(d:&Display,f:&Fonts,dark:bool,books:&[Book],db:&Value,groups:&Rows)->Res<usize>{
 let mut page=0;
 loop{
 let mut s=Sheet::new(f,"Series");s.btn(r(970,38,212,104),"+ Add",1,true);s.label("Tap a stack to see its reading order",268);
 if groups.is_empty(){s.label("Use + Add to start a series",760)}
 for(j,(name,summary))in groups.iter().enumerate().skip(page*4).take(4){
 let y=340+277*(j%4)as i32;let face=reader::serif().unwrap_or(&f.bold);
 let ids=series::members(db,books,name);
 for (i,&id)in ids.iter().take(3).enumerate().rev(){
 let rect=r(70+i as i32*29,y+26-i as i32*11,143,197);
 shelf::jacket(&mut s.c,rect,&books[id],face,dark);s.c.frame(rect,2,50)
 }
 s.c.text(face,47.,313,y+94,0,&ui::fit(face,47.,name,797));
 let done=ids.iter().filter(|&&i|books[i].progress.unwrap_or(0.)>=0.99).count();
 s.c.text(&f.regular,31.,316,y+157,50,&format!("{summary}   ·   {done} finished"));
 design::meter(&mut s.c,r(316,y+202,791,7),done as f32/ids.len().max(1)as f32);
 s.h.push((r(50,y,1130,246),Hit::Row(j+10)));
 }
 if page>0{s.btn(r(51,1470,330,116),"‹ Previous",2,false)}
 if (page+1)*4<groups.len(){s.btn(r(860,1470,320,116),"Next ›",3,true)}
 match s.pick(d,dark)?{2=>page-=1,3=>page+=1,v=>return Ok(v)}
 }
}
pub fn open(d:&Display,f:&Fonts,p:&mut Value,books:&[Book])->Res<Option<usize>>{
 let dark=p["invert"]==true;let mut db=read()?;
 loop{
 let rows=["What should I read next?","Surprise me","History","Recently finished","Collections","Bulk organize","Authors","Genres","Length","Compact list"].into_iter().zip(["Your queue, series and current books","Pick an unread book","All opened books by date","Last opened first","Custom shelves","Select several books to organize","Find books by author","From the EPUB’s subject","Short, medium or long","Browse by title"]).map(|(t,h)|(t.into(),h.into())).collect();
 let n=choose(d,f,dark,"Discover","On this Kindle   ·   Works offline",&rows,"")?;
 if n==0{return Ok(None)}
 if n==15{bulk(d,f,p,books)?;continue}
 if n==11{
 let ids:Vec<_>=(0..books.len()).filter(|&i|books[i].progress.unwrap_or(0.)==0.).collect();
 if !ids.is_empty(){return Ok(Some(ids[std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.subsec_nanos()as usize%ids.len()]))}
 message(d,f,dark,"All caught up","No unread books on this shelf.","Done")?;continue
 }
 if n==10||n>=16{series::index(d,f,dark,&mut db,books)?}
 if n==10{
 let picks=recommendations(books,&db,p);let opts=picks.iter().map(|(i,why)|(books[*i].title.clone(),why.clone())).collect();
 let j=choose(d,f,dark,"Your next read","From your reading history and queue",&opts,"")?;
 if j>=10{return Ok(Some(picks[j-10].0))}continue
 }
 let mut ids:Vec<_>=(0..books.len()).collect();
 if n==12||n==13{
 ids.retain(|&i|if n==12{stamp(p,&books[i])!=0}else{books[i].progress.unwrap_or(0.)>=0.99});
 ids.sort_by_key(|&i|std::cmp::Reverse(stamp(p,&books[i])));
 }else if n!=19{
 let mut map=BTreeMap::<String,Vec<usize>>::new();
 for(i,b)in books.iter().enumerate(){
 let v=&db["series"][key(b)];
 let label=match n{14=>p["collections"][key(b)].as_str().unwrap_or(""),16=>if b.author.is_empty(){strv(v,"by")}else{&b.author},17=>strv(v,"subject"),_=>match num(v,"bytes"){0=>"Unknown",1..=200000=>"Short",200001..=700000=>"Medium",_=>"Long"}};
 map.entry(if label.is_empty(){"Unassigned".into()}else{label.into()}).or_default().push(i);
 }
 let opts=map.iter().map(|(k,v)|(k.clone(),format!("{} books",v.len()))).collect();
 let j=choose(d,f,dark,"Browse",if n==18{"Estimated from chapter sizes"}else{"Choose a shelf"},&opts,"")?;
 if j<10{continue}ids=map.into_values().nth(j-10).unwrap_or_default();
 }
 if let Some(i)=choose_books(d,f,dark,"Books",books,&ids,|i|if matches!(n,12|13)&&stamp(p,&books[i])>0{format!("{}   ·   {}",date(stamp(p,&books[i])),books[i].author)}else{books[i].author.clone()})?{return Ok(Some(i))}
 }
}
#[test]fn picks(){
 let mut books=shelf::load(true,&Value::Null);books.truncate(3);
 for(i,b)in books.iter_mut().enumerate(){b.path=i.to_string().into();b.progress=Some(if i==0{1.}else{0.})}
 let db=json!({"series":{"0":{"name":"A","number":"1"},"1":{"name":"A","number":"2"},"2":{"name":"A","number":"1.5"}}});
 assert_eq!(recommendations(&books,&db,&Value::Null)[0].0,2)
}
