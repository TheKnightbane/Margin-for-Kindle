use super::*;
fn position(s:&str)->Option<f64>{
 if s.len()>16||!s.bytes().all(|x|x.is_ascii_digit()||x==b'.'){return None}
 s.parse::<f64>().ok().filter(|v|*v>=0.&&*v<=1_000_000.)
}
pub(super) fn group(db:&Value,k:&str)->String{strv(&db["series"][k],"name").trim().to_lowercase()}
pub(super) fn order(db:&Value,k:&str)->Option<f64>{position(strv(&db["series"][k],"number"))}
pub(super) fn before(db:&Value,a:&str,b:&str)->bool{
 let g=group(db,b);
 !g.is_empty()&&group(db,a)==g&&matches!((order(db,a),order(db,b)),(Some(x),Some(y)) if x<y)
}
fn scan_one(db:&mut Value,b:&Book)->bool{
 let k=key(b);let manual=db["series"][k]["manual"]==true;
 let Ok(meta)=fs::metadata(&b.path)else{return false};
 let stamp=json!([meta.len(),meta.modified().ok().and_then(|v|v.duration_since(std::time::UNIX_EPOCH).ok()).map(|v|v.as_secs())]);
 if db["series"][k]["stamp"]==stamp&&db["series"][k]["bytes"].is_u64(){return false}
 let Ok((item,work,by,subject,bytes))=epub::grouping_of(&b.path)else{return false};
 if manual{
 db["series"][k]["subject"]=json!(subject);db["series"][k]["bytes"]=json!(bytes);db["series"][k]["work"]=json!(work);db["series"][k]["by"]=json!(by);db["series"][k]["stamp"]=stamp;return true
 }
 let (name,number)=item.unwrap_or_default();
 db["series"][k]=json!({"name":name,"number":number,"stamp":stamp,"title":b.title,"work":work,"by":by,"subject":subject,"bytes":bytes});true
}
pub fn learn(db:&mut Value,b:&Book)->Res<()>{if scan_one(db,b){write(db)?}Ok(())}
pub(super) fn members(db:&Value,books:&[Book],name:&str)->Vec<usize>{
 let name=name.to_lowercase();
 let mut ids:Vec<_>=books.iter().enumerate().filter(|(_,b)|group(db,key(b))==name).map(|(i,_)|i).collect();
 ids.sort_by(|i,j|order(db,key(&books[*i])).unwrap_or(f64::MAX).total_cmp(&order(db,key(&books[*j])).unwrap_or(f64::MAX)));ids
}
pub(super) fn assign(d:&Display,f:&Fonts,dark:bool,db:&mut Value,b:&Book,given:&str)->Res<()>{
 let k=key(b);
 let mut names=std::collections::BTreeMap::new();
 for v in db["series"].as_object().into_iter().flat_map(|o|o.values()){
 let n=strv(v,"name");if !n.is_empty(){names.insert(n.to_lowercase(),n.to_string());}}
 let mut rows:Rows=names.values().map(|n|(n.clone(),"Use this series".into())).collect();
 let name=if given.is_empty(){
 if !group(db,k).is_empty(){rows.push(("Remove from series".into(),"Keep the book and all notes".into()));}
 let i=if rows.is_empty(){1}else{choose(d,f,dark,"Set series",&b.title,&rows,"+ New")?};
 if i==0{return Ok(())}
 if i==1{let Some(t)=input(d,f,dark,"New series","Enter the name of this series","",96)?else{return Ok(())};if t.is_empty(){return Ok(())}t}
 else if i==9+rows.len()&&!group(db,k).is_empty(){if !message(d,f,dark,"Remove from series","Remove this title from its series and keep the book and notes?","Remove from series")?{return Ok(())}db["series"][k]=json!({"manual":true,"title":b.title});return write(db)}
 else{rows[i-10].0.clone()}
 }else{given.to_owned()};
 let mut hint="Use 1, 1.5 or 2.25 for books and novellas.";
 loop{
 let Some(n)=input(d,f,dark,"Book number",hint,strv(&db["series"][k],"number"),16)?else{return Ok(())};
 if position(&n).is_none(){hint="Enter a number from 0 to 1000000.";continue}
 db["series"][k]["manual"]=json!(true);db["series"][k]["name"]=json!(name);db["series"][k]["number"]=json!(n);db["series"][k]["title"]=json!(b.title);return write(db)
 }
}
pub(super) fn index(d:&Display,f:&Fonts,dark:bool,db:&mut Value,books:&[Book])->Res<()>{
 let mut dirty=false;
 for(i,b)in books.iter().enumerate(){
 if i%50==0&&books.len()>50&&db["series"][key(b)].is_null(){
 let mut c=Canvas::new(1236,1648);center(&mut c,&f.bold,&format!("Checking series   ·   {i} / {}",books.len()),44.,50,815,1136,0);
 if dark{c.px.iter_mut().for_each(|v|*v=255-*v)}d.show_all(&c)?;
 }
 dirty|=scan_one(db,b);
 }
 if dirty{write(db)?}Ok(())
}
pub fn shelves(d:&Display,f:&Fonts,dark:bool,books:&[Book])->Res<Option<usize>>{
 let mut db=read()?;index(d,f,dark,&mut db,books)?;
 loop{
 let mut groups=std::collections::BTreeMap::new();
 for b in books{let n=strv(&db["series"][key(b)],"name");if !n.is_empty(){groups.entry(n.to_lowercase()).or_insert((n.to_string(),0usize)).1+=1}}
 let rows:Rows=groups.values().map(|(name,count)|(name.clone(),format!("{count} on this Kindle"))).collect();
 let choice=explore::stacks(d,f,dark,books,&db,&rows)?;
 if choice==0{return Ok(None)}
 let name=if choice==1{String::new()}else{rows[choice-10].0.clone()};
 loop{
 let ids=if choice==1{(0..books.len()).collect()}else{members(&db,books,&name)};
 let items=ids.iter().map(|&i|{
 let b=&books[i];let v=&db["series"][key(b)];let n=strv(v,"number");
 (if choice==1||n.is_empty(){b.title.clone()}else{format!("{n}    {}",b.title)},format!("{}   ·   {:.0}% read",b.author,b.progress.unwrap_or(0.)*100.))
 }).collect();
 let j=choose(d,f,dark,if choice==1{"Choose a book"}else{&name},if choice==1{"Pick a book to set its series and number"}else{"Open a book or add another volume"},&items,if choice==1{""}else{"+ Add"})?;
 if j==0{break}
 if j==1{
 let list=books.iter().map(|b|(b.title.clone(),b.author.clone())).collect();
 let v=choose(d,f,dark,"Add a book",&name,&list,"")?;
 if v>=10{assign(d,f,dark,&mut db,&books[v-10],&name)?}continue
 }
 if choice==1{assign(d,f,dark,&mut db,&books[ids[j-10]],"")?;break}
 return Ok(Some(ids[j-10]))
 }
 }
}
pub fn book_tools(d:&Display,f:&Fonts,p:&mut Value,b:&Book)->Res<()>{
 let dark=p["invert"]==true;let mut db=read()?;learn(&mut db,b)?;
 let k=key(b);
 loop{
 let item=&db["series"][k];let name=strv(item,"name");let n=strv(item,"number");
 let rows=vec![("Series & reading order".into(),if name.is_empty(){"Add to a series".into()}else{format!("{name}   ·   Book {n}")}),
 ("Previously read".into(),"Notes and highlights from earlier volumes".into()),
 ("Sleep artwork".into(),"Choose custom covers for this book".into()),
 ("Library cover".into(),"Choose artwork or restore the embedded cover".into()),
 ("Book typography".into(),if p["book_style"][k].is_object(){"Custom · edit or reset"}else{"Use separate settings for this book"}.into())];
 match choose(d,f,dark,"Book tools",&b.title,&rows,"")?{
 10=>assign(d,f,dark,&mut db,b,"")?,
 11=>journal::browse(d,f,dark,&mut db,b,(0,0),true,None)?,
 12=>pictures::assign(d,f,dark,&mut db,b)?,
 13=>if let Some(v)=pictures::select(d,f,dark)?{
 if v.is_empty(){let _=fs::remove_file(format!("covers/{}.png",id(b)));}else{art::cache(Path::new("covers"),b,&fs::read(Path::new("artwork").join(v))?)?}
 refresh_covers();},
 14=>{
 let n=choose(d,f,dark,"Book style","Use your current type settings as a starting point",&vec![("Customize".into(),"Save changes only for this title".into()),("Use global style".into(),"Forget this book’s style".into())],"")?;
 if n==10{
 let old=preferences::style(p);if let Some(v)=p["book_style"][k].as_object().cloned(){for (field,value) in v{p[field]=value}}
 let result=preferences::settings(d,f,p,0);
 p["book_style"][k]=preferences::style(p);for(field,v)in old.as_object().unwrap(){p[field]=v.clone()}save(p)?;result?;
 }else if n==11{p["book_style"][k]=Value::Null;save(p)?}
 },_=>return Ok(())
 }
 }
}
pub fn next_book(d:&Display,f:&Fonts,p:&Value,b:&Book,books:&[Book])->Res<Option<Book>>{
 let mut db=read()?;let dark=p["night"]==true;
 if group(&db,key(b)).is_empty(){return Ok(None)}
 index(d,f,dark,&mut db,books)?;
 let name=strv(&db["series"][key(b)],"name").to_owned();
 if name.is_empty(){return Ok(None)}
 let Some(next)=members(&db,books,&name).into_iter().map(|i|&books[i]).find(|x|before(&db,key(b),key(x)))else{return Ok(None)};
 loop{
 let mut s=Sheet::new(f,"Next in series");s.label(&name,286);
 shelf::jacket(&mut s.c,r(405,359,426,585),next,reader::serif().unwrap_or(&f.bold),dark);
 center(&mut s.c,reader::serif().unwrap_or(&f.bold),&next.title,52.,52,1051,1132,0);s.label(&next.author,1127);
 s.btn(r(54,1235,1128,137),"Continue series   ›",1,true);s.btn(r(54,1400,1128,128),"Review earlier notes",2,false);
 match s.pick(d,dark)?{1=>return Ok(Some(next.clone())),2=>journal::browse(d,f,dark,&mut db,next,(0,0),true,None)?,_=>return Ok(None)}
 }
}
#[test]fn numbering(){
 let b:Vec<_>=["D","B","A","C"].iter().map(|x|shelf::book(x.into())).collect();let mut db=json!({});
 for(i,n)in ["10","1.5","1","2.25"].iter().enumerate(){db["series"][key(&b[i])]=json!({"name":"North","number":n,"manual":true})}
 assert_eq!(members(&db,&b,"NORTH"),[2,1,3,0]);assert!(before(&db,"A","B"));assert!(!before(&db,"D","B"));assert!(!scan_one(&mut db,&b[0]));assert!(position("NaN").is_none());
}
