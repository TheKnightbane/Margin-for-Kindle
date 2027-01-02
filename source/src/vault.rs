//! Local recovery. Never execute sidecars or overwrite a conflicting reading record.
use super::*;
use std::io::{Read,Write};
pub fn read(path:&str)->Res<Value>{
 let p=Path::new(path);
 for f in [p.to_owned(),p.with_extension("previous")]{
   if let Ok(data)=fs::read(f){
    if let Ok(v)=serde_json::from_slice::<Value>(&data){if v.is_object(){return Ok(v)}}
   }
 }
 if !p.exists()&&!p.with_extension("previous").exists(){return Ok(json!({}))}
 Err("Unreadable data. Restore your backup before continuing.".into())
}
pub fn put(name:&str,v:&Value)->Res<()>{
 if !v.is_object(){return Err("Expected an object".into())}
 let path=Path::new(name);
 let tmp=path.with_extension("writing");
 let prev=path.with_extension("previous");
 let mut f=fs::File::create(&tmp)?;
 f.write_all(&serde_json::to_vec(v)?)?;
 f.sync_data()?;drop(f);
 if path.exists(){
   if fs::read(path).is_ok_and(|data|serde_json::from_slice::<Value>(&data).is_ok_and(|x|x.is_object())){
    fs::rename(path,&prev)?;
   }else{
    if !prev.is_file() {return Err("Invalid data. Restore a backup first.".into())}
    fs::rename(path,path.with_extension("damaged"))?;
   }
 }
 fs::rename(tmp,path)?;Ok(())
}
pub fn backup(p:&Value)->Res<()>{
 let db=companion::read()?;
 put("margin-backup.json",&json!({"version":1,"reader":p,"journal":db}))
}
pub fn restore(p:&mut Value)->Res<()>{
 let b=read("margin-backup.json")?;
 if b["version"]!=1|| !b["reader"].is_object()|| !b["journal"].is_object(){return Err("No valid backup".into())}
 let original=companion::read()?;
 put("before-restore.json",&json!({"version":1,"reader":p,"journal":original}))?;
 put("companion.json",&b["journal"])?;
 if let Err(e)=save(&b["reader"]){put("companion.json",&original)?;return Err(e)}
 *p=b["reader"].clone();Ok(())
}
// Book identity uses all ZIP entry names, uncompressed sizes and publisher CRCs.
pub fn migrate(p:&mut Value,db:&mut Value,from:&str,to:&str)->bool{
 if from==to || !p["positions"][from].is_object() || !p["positions"][to].is_null(){return false}
 for (doc,fields) in [(&mut *p,&["positions","queue","fav","book_style","downloads","collections"][..]),(&mut *db,&["series","covers"][..])]{
  for field in fields{
   if let Some(o)=doc[*field].as_object_mut(){
    if let Some(v)=o.remove(from){o.entry(to).or_insert(v);}
   }
  }
 }
 for v in p["recent"].as_array_mut().into_iter().flatten(){if v==from{*v=json!(to)}}
 for n in db["notes"].as_array_mut().into_iter().flatten(){if n["book"]==from{n["book"]=json!(to)}}
 true
}
pub fn relink(p:&mut Value,paths:&BTreeSet<PathBuf>)->Res<usize>{
 let mut missing=std::collections::HashMap::<String,Vec<String>>::new();
 for (k,v) in p["positions"].as_object().into_iter().flatten(){
 if let Some(sig)=v["identity"].as_str(){if !paths.contains(Path::new(k))&&!Path::new(k).exists(){missing.entry(sig.into()).or_default().push(k.clone())}}
 }
 if missing.is_empty(){return Ok(0)}
 let mut matches=std::collections::HashMap::<String,Vec<String>>::new();
 for path in paths{
 let Some(k)=path.to_str()else{continue};
 if let Ok(sig)=epub::identity(path){if missing.contains_key(&sig){matches.entry(sig).or_default().push(k.into())}}
 }
 let mut db=companion::read()?;let mut count=0;let mut next=p.clone();
 for (sig,list) in matches{
 let old=&missing[&sig];
 if old.len()==1 && list.len()==1 && migrate(&mut next,&mut db,&old[0],&list[0]){count+=1}
 }
 if count>0{put("companion.json",&db)?;save(&next)?;*p=next}
 Ok(count)
}
pub fn import_sidecar(b:&Book,p:&mut Value,db:&mut Value)->Res<(bool,usize)>{
 let file=b.path.with_extension("sdr").join("metadata.epub.lua");
 if !file.is_file(){return Ok((false,0))}
 let mut text=String::new();fs::File::open(file)?.take(4_000_001).read_to_string(&mut text)?;
 if text.len()>4_000_000{return Err("Sidecar too large".into())}
 // KOReader serializes a Lua table. Inspect only literal fields, with no Lua interpreter.
 let k=key(b);let mut moved=false;let mut added=0;
 let mut book=epub::Epub::open(&b.path)?;
 let literal=|name:&str|text.lines().filter_map(|l|l.trim().strip_prefix(&format!("[\"{name}\"]"))).find_map(|s|s.trim().strip_prefix('=').map(|a|a.trim().trim_end_matches(',')));
 if p["positions"][k].is_null(){
 if let Some(r)=literal("percent_finished").and_then(|v|v.parse::<f64>().ok()).filter(|x|*x>0.&&*x<=1.){
 let sizes=(0..book.count()).map(|i|book.section_bytes(i)).collect::<Vec<_>>();
 let mut left=(r*sizes.iter().sum::<u64>() as f64)as u64;
 let mut sec=0;while sec+1<sizes.len() && left>=sizes[sec]{left-=sizes[sec];sec+=1}
 let s=book.section(sec)?;let mut pos=(s.len()as f64*(left as f64/sizes[sec].max(1) as f64).min(1.))as usize;
 while !s.is_char_boundary(pos){pos-=1}
 p["positions"][k]=json!({"sec":sec,"pos":pos,"progress":r,"imported":true,"identity":book.identity()});moved=true;
 }}
 let mut quotes=Vec::new();
 for line in text.lines(){
 if let Some(s)=line.trim().strip_prefix("[\"text\"]").and_then(|a|a.trim().strip_prefix('=')){
 if let Ok(q)=serde_json::from_str::<String>(s.trim().trim_end_matches(',')){
 let q=q.split_whitespace().collect::<Vec<_>>().join(" ");
 if (5..=4096).contains(&q.len())&&!quotes.contains(&q){quotes.push(q);if quotes.len()==500{break}}
 }}}
 let mut hits=vec![None;quotes.len()];let mut bytes=0;
 for i in 0..book.count(){
 if quotes.is_empty(){break}
 let s=book.section(i)?;bytes+=s.len();if bytes>24_000_000{hits.fill(None);break}
 for(j,q)in quotes.iter().enumerate(){for(pos,_)in s.match_indices(q).take(2){hits[j]=Some(if hits[j].is_some(){(usize::MAX,0)}else{(i,pos)})}}
 }
 if db["notes"].is_null(){db["notes"]=json!([])}
 let list=db["notes"].as_array_mut().ok_or("Invalid notes")?;
 for (q,hit)in quotes.into_iter().zip(hits){
 if let Some((sec,pos))=hit{if sec!=usize::MAX && !list.iter().any(|n|n["book"]==k&&n["text"]==q){
 list.push(json!({"kind":"Highlight","title":b.title,"name":"KOReader","book":k,"sec":sec,"pos":pos,"end":pos+q.len(),"text":q}));added+=1
 }}}
 Ok((moved,added))
}
#[test]fn conflict_safe(){
 let mut p=json!({"positions":{"a":{"sec":2}},"recent":["a"]});let mut d=json!({"notes":[{"book":"a"}]});
 assert!(migrate(&mut p,&mut d,"a","b"));assert_eq!(p["recent"][0],"b");assert_eq!(d["notes"][0]["book"],"b");
 p["positions"]["a"]=json!({});assert!(!migrate(&mut p,&mut d,"b","a"));
}
#[test]fn fall_back()->Res<()>{
 let root=std::env::temp_dir().join(format!("margin14-{}",std::process::id()));fs::create_dir_all(&root)?;
 let path=root.join("db.json");let name=path.to_str().unwrap();
 put(name,&json!({"v":1}))?;put(name,&json!({"v":2}))?;fs::write(name,"{")?;
 assert_eq!(read(name)?["v"],1);fs::remove_dir_all(root)?;Ok(())
}

#[test]fn sidecar_once()->Res<()>{
 let folder=std::env::temp_dir().join(format!("margin-sidecar-{}",std::process::id()));
 fs::create_dir_all(folder.join("novel.sdr"))?;
 let path=folder.join("novel.epub");
 fs::write(&path,include_bytes!("reader/sample.epub"))?;
 fs::write(folder.join("novel.sdr/metadata.epub.lua"),r#"return {
 ["percent_finished"] = 0.4,
 ["text"] = "By the time the ferry reached the island",
 ["text"] = "The door had closed",
 ["text"] = "This highlight does not exist in the book",
 }"#)?;
 let b=shelf::book(path);let mut p=json!({});let mut db=json!({});
 assert_eq!(import_sidecar(&b,&mut p,&mut db)?,(true,1));
 assert_eq!(db["notes"][0]["text"],"The door had closed");
 assert_eq!(p["positions"][key(&b)]["progress"],0.4);
 p["positions"][key(&b)]["progress"]=json!(0.6);
 assert_eq!(import_sidecar(&b,&mut p,&mut db)?,(false,0));
 assert_eq!(p["positions"][key(&b)]["progress"],0.6);
 fs::remove_dir_all(folder)?;Ok(())
}
