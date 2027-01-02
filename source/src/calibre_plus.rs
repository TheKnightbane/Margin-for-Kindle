//! User-initiated Calibre Content server sessions. Keep authentication out of argv and disk.
use super::*;
use companion::{choose,input,message};
use std::io::{Read,Write};
use std::process::Stdio;
use zbooks::query;
struct Client{host:String,lib:String,login:Option<String>}
fn address(s:&str)->Res<String>{
 let socket=s.parse::<std::net::SocketAddrV4>().map_err(|_|"Use IPv4:port")?;
 if socket.port()==0||!(socket.ip().is_private()||socket.ip().is_loopback()){return Err("Use a local Calibre address".into())}
 Ok(socket.to_string())
}
impl Client{
 fn path(&self,p:&str)->String{if self.lib.is_empty(){p.into()}else{format!("{p}/{}",query(&self.lib))}}
 fn request(&self,path:&str,post:Option<&Value>,out:&mut dyn Write,limit:usize)->Res<()>{
 let mut cmd=Command::new("curl");
 cmd.args(["-q","--silent","--fail","--connect-timeout","4","--max-time","70","--noproxy","*","--proto","=http","--config","-"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
 let mut cfg=String::new();
 if let Some(user)=&self.login{
 if user.chars().any(char::is_control){return Err("Invalid login".into())}
 cmd.arg("--digest");cfg=format!("user = {}\n",serde_json::to_string(user)?);
 }
 if let Some(body)=post{
 if self.login.is_none(){return Err("Sign in to sync".into())}
 cmd.args(["--header","Content-Type: application/json","--data-binary",&body.to_string()]);
 }
 let mut child=cmd.arg(format!("http://{}{}",address(&self.host)?,path)).spawn().map_err(|_|"Calibre requires curl")?;
 let res=(||->Res<()>{
 child.stdin.take().ok_or("Could not sign in")?.write_all(cfg.as_bytes())?;
 let mut pipe=child.stdout.take().ok_or("Missing response")?.take(limit as u64+1);
 if std::io::copy(&mut pipe,out)?>limit as u64{return Err("Response too large".into())}Ok(())
 })();
 if res.is_err(){let _=child.kill();}
 let status=child.wait()?;res?;
 if !status.success(){return Err("Check server, permissions and Digest login".into())}
 Ok(())
 }
 fn json(&self,path:&str)->Res<Value>{let mut data=vec![];self.request(path,None,&mut data,4_000_000)?;Ok(serde_json::from_slice(&data)?)}
 fn search(&self,filter:&str,offset:usize)->Res<(Vec<Value>,usize)>{
 let req=format!("{}?query={}&num=6&offset={offset}",self.path("/ajax/search"),query(&format!("formats:EPUB {filter}")));
 let r=self.json(&req)?;
 let total=r["total_num"].as_u64().ok_or("Missing result count")? as usize;
 let ids=r["book_ids"].as_array().ok_or("Missing IDs")?.iter().filter_map(Value::as_u64).take(6).map(|v|v.to_string()).collect::<Vec<_>>();
 if ids.is_empty(){return Ok((vec![],total))}
 let data=self.json(&format!("{}?ids={}",self.path("/ajax/books"),ids.join(",")))?;
 Ok((ids.into_iter().filter_map(|id|{
 let mut b=data[&id].clone();if !b.is_object(){return None}
 b["id"]=json!(id.parse::<u64>().ok()?);Some(b)
 }).collect(),total))
 }
 fn category(&self,d:&Display,f:&Fonts,kind:&str)->Res<Option<String>>{
 let mut page=0;
 loop{
 let code=kind.bytes().map(|b|format!("{b:02x}")).collect::<String>();
 let resp=self.json(&format!("{}?num=6&offset={}",self.path(&format!("/ajax/category/{code}")),page*6))?;
 let mut rows=vec![];
 for v in resp["items"].as_array().into_iter().flatten().take(6){rows.push((v["name"].as_str().unwrap_or("").into(),format!("{} books",v["count"])))}
 let more=(page+1)*6<(resp["total_num"].as_u64().unwrap_or(0)as usize);
 if more{rows.push(("Next  ›".into(),"More categories".into()))}
 let n=choose(d,f,false,"Browse Calibre",kind,&rows,if page>0{"Previous"}else{""})?;
 if n==0{return Ok(None)}if n==1{page-=1;continue}
 if more&&n==9+rows.len(){page+=1;continue}
 let term=rows[n-10].0.replace('\\',"\\\\").replace('"',"\\\"");
 return Ok(Some(format!("{kind}:\"={term}\"")))
 }}
 fn get(&self,b:&Value,p:&mut Value,root:&Path)->Res<()>{
 let path=target(b,root)?;let k=path.to_str().ok_or("Invalid book path")?;
 let id=b["id"].as_u64().ok_or("No book id")?;
 if !path.exists(){
 calibre::store_epub(&path,|out|self.request(&self.path(&format!("/get/epub/{id}")),None,out,128*1024*1024))?;
 }
 p["downloads"][k]=json!({"title":b["title"],"author":b["authors"][0],"calibre":true,"uuid":b["uuid"]});save(p)?;
 let mut cover=vec![];let book=shelf::book(path);
 if !Path::new(&format!("covers/{}.png",super::id(&book))).exists()&&self.request(&self.path(&format!("/get/cover/{id}")),None,&mut cover,6_000_000).is_ok(){
 let _=art::cache(Path::new("covers"),&book,&cover);
 }
 if let Some(series)=b["series"].as_str().filter(|s|!s.is_empty()){
 let mut db=companion::read()?;let k=key(&book);
 if db["series"][k]["manual"]!=true||db["series"][k]["source"]=="calibre"{db["series"][k]=json!({"name":series,"number":b["series_index"].as_f64().unwrap_or(1.).to_string(),"manual":true,"source":"calibre","title":b["title"]});vault::put("companion.json",&db)?}
 }Ok(())
 }
 fn sync(&self,d:&Display,f:&Fonts,b:&Value,p:&mut Value,root:&Path)->Res<()>{
 let path=target(b,root)?;let k=path.to_str().ok_or("Bad path")?;
 let id=b["id"].as_u64().ok_or("No ID")?;
 let details=self.json(&self.path(&format!("/ajax/book/{id}")))?;
 if details["uuid"]!=b["uuid"]{return Err("Library changed. Select this book again.".into())}
 let column=&details["user_metadata"]["#margin_progress"];
 if column["datatype"]!="float"{message(d,f,false,"Set up progress","In Calibre create a decimal custom column with lookup name margin_progress. Sign in with write permission to send percentages.","Done")?;return Ok(())}
 let local=p["positions"][k]["progress"].as_f64();
 let remote=column["#value#"].as_f64().filter(|v|(0.0..=100.).contains(v));
 let mut rows=vec![];
 if local.is_some(){rows.push(("Send to Calibre".into(),format!("Replace server value with {:.1}%",local.unwrap()*100.)))}
 if remote.is_some(){rows.push(("Use Calibre progress".into(),format!("Approximate position at {:.1}%",remote.unwrap())))}
 let n=choose(d,f,false,"Reading progress","Only the percentage is shared",&rows,"")?;
 if n<10{return Ok(())}
 if n==10&&local.is_some(){
 if message(d,f,false,"Send progress","Overwrite this book’s margin_progress column?","Send percentage")?{
 let mut v=vec![];
 self.request(&self.path(&format!("/cdb/set-fields/{id}")),Some(&json!({"changes":{"#margin_progress":local.unwrap()*100.},"loaded_book_ids":[id]})),&mut v,2_000_000)?;
 let check=self.json(&self.path(&format!("/ajax/book/{id}")))?;
 if !check["user_metadata"]["#margin_progress"]["#value#"].as_f64().is_some_and(|v|(v-local.unwrap()*100.).abs()<0.1){return Err("Cannot confirm server change".into())}
 message(d,f,false,"Progress sent","Calibre confirmed the new percentage.","Done")?;
 }
 }else if let Some(percent)=remote{
 if message(d,f,false,"Replace position","Move to an estimated position in this EPUB? Bookmarks and notes stay intact.","Use percentage")?{
 let mut book=epub::Epub::open(&path)?;let point=percent/100.*book.count()as f64;
 let sec=(point as usize).min(book.count()-1);let s=book.section(sec)?;
 let mut pos=((point-sec as f64)*s.len()as f64)as usize;while !s.is_char_boundary(pos){pos-=1}
 let v=&mut p["positions"][k];v["sec"]=json!(sec);v["pos"]=json!(pos);v["progress"]=json!(percent/100.);save(p)?;
 }}
 Ok(())
 }
}
fn target(b:&Value,root:&Path)->Res<PathBuf>{
 let id=b["uuid"].as_str().ok_or("No identifier")?;
 if id.is_empty()||id.len()>64||!id.bytes().all(|c|c.is_ascii_hexdigit()||c==45){return Err("Unknown identifier".into())}
 Ok(root.join(format!("{id}.epub")))
}
fn browse(c:&Client,d:&Display,f:&Fonts,p:&mut Value,filter:&str,whole:bool)->Res<()>{
 let mut offset=0;let root=Path::new("/mnt/us/Books/Margin");
 loop{
 let (books,total)=c.search(filter,offset)?;
 let mut rows=books.iter().map(|b|{
 let saved=target(b,root).is_ok_and(|p|p.exists());
 (b["title"].as_str().unwrap_or("Untitled").to_owned(),format!("{}   ·   {}",b["authors"][0].as_str().unwrap_or(""),if saved{"Saved  ·  Options"}else{"Get EPUB"}))
 }).collect::<Vec<_>>();
 if offset+6<total{rows.push(("Next  ›".into(),"More books".into()))}
 let n=choose(d,f,false,"Calibre",&format!("{total} matches   ·   Tap a book to save it"),&rows,if offset>0{"Previous"}else if whole{"Get all"}else{""})?;
 if n==0{return Ok(())}
 if n==1{
 if offset>0{offset-=6;continue}
 if total>100{return Err("Select a series of up to 100 titles".into())}
 if message(d,f,false,"Download series",&format!("Get up to {total} EPUBs? Already saved files will be skipped."),"Get series")?{
 let mut count=0;
 for start in (0..total).step_by(6){
 for b in c.search(filter,start)?.0{if !target(&b,root)?.exists(){c.get(&b,p,root)?;count+=1}}
 }
 message(d,f,false,"Series saved",&format!("{count} books added."),"Done")?;
 }continue
 }
 if n-10>=books.len(){offset+=6;continue}
 let b=&books[n-10];
 if target(b,root)?.is_file(){
 let opts=vec![("Reading progress".into(),"Compare your Kindle and Calibre percentages".into()),("Refresh details".into(),"Update title, author and series. Fill missing cover.".into())];
 match choose(d,f,false,"Saved EPUB",b["title"].as_str().unwrap_or("Calibre"),&opts,"")?{
 10=>c.sync(d,f,b,p,root)?,
 11=>{c.get(b,p,root)?;message(d,f,false,"Details updated","Your EPUB and reading position are unchanged.","Done")?;},_=>{}
 }
 }else{c.get(b,p,root)?}
 }}
pub fn run(d:&Display,f:&Fonts,p:&mut Value)->Res<()>{
 let mut c=Client{host:p["server"].as_str().unwrap_or("").to_string(),lib:String::new(),login:None};
 loop{
 let rows=vec![("Browse books".into(),"All EPUBs in the selected library".into()),("Search".into(),"Title or author".into()),("Authors".into(),"Browse by author".into()),("Series".into(),"Browse or get a whole series".into()),("Genres & tags".into(),"Browse tags".into()),("Choose library".into(),if c.lib.is_empty(){"Default library".into()}else{c.lib.clone()}),("Server & login".into(),if c.login.is_some(){"Signed in for this session".into()}else{"Find a server or sign in".into()})];
 let n=if c.host.is_empty(){16}else{choose(d,f,false,"Calibre",&c.host,&rows,"")?};
 match n{
 0=>return Ok(()),10=>browse(&c,d,f,p,"",false)?,
 11=>if let Some(q)=input(d,f,false,"Search Calibre","Title or author","",120)?{browse(&c,d,f,p,&q,false)?},
 12..=14=>if let Some(q)=c.category(d,f,["authors","series","tags"][n-12])?{browse(&c,d,f,p,&q,n==13)?},
 15=>{let info=c.json("/ajax/library-info")?;let opts=info["library_map"].as_object().ok_or("No libraries")?.iter().map(|(k,v)|(v.as_str().unwrap_or(k).to_string(),k.clone())).collect();
 let t=choose(d,f,false,"Choose library","Available on this server",&opts,"")?;if t>=10{c.lib=opts[t-10].1.clone()}},
 16=>{
 let opts=vec![("Find servers".into(),"Search local Wi-Fi for Calibre".into()),("Enter address".into(),"Private IPv4 and port".into()),("Sign in".into(),"Digest login on trusted Wi-Fi only".into()),("Sign out".into(),"Forget session credentials".into()),("Classic connection".into(),"Original direct USB-era network client".into())];
 let t=choose(d,f,false,"Calibre setup",&c.host,&opts,"")?;
 let host=match t{
 10=>{let servers=bonjour::find()?.into_iter().map(|s|(s,"Confirm this address in Calibre before signing in".to_owned())).collect();
 let i=choose(d,f,false,"Nearby servers","Check the address before connecting",&servers,"")?;if i<10{continue}servers[i-10].0.clone()},
 11=>{let Some(s)=input(d,f,false,"Server address","Example 192.168.1.10:8080",&c.host,21)?else{continue};address(&s)?},
 12 if !c.host.is_empty()=>{
 let Some(u)=input(d,f,false,"Username",&c.host,"",80)?else{continue};
 if u.contains(':')||u.is_empty(){continue}
 let Some(pw)=input(d,f,false,"Calibre password","Session only   ·   Private Wi-Fi","",128)?else{continue};
 c.login=Some(format!("{u}:{pw}"));c.json("/ajax/library-info")?;continue},
 13=>{c.login=None;continue},
 14=>return calibre::run(d,f,p),
 _ if c.host.is_empty()=>return Ok(()),_=>continue
 };
 c.host=host;c.login=None;c.lib.clear();p["server"]=json!(c.host);save(p)?;
 },_=>{}
 }
 }}
#[test]fn private_addresses(){
 for a in ["127.0.0.1:8080/new","https://host","8.8.8.8:8080","192.168.1.2:80\n"]{assert!(address(a).is_err())}
 assert!(target(&json!({"uuid":"../etc"}),Path::new(".")).is_err())
}
#[test]fn fixture_api()->Res<()>{
 let Ok(host)=std::env::var("MARGIN_CALIBRE_FIXTURE")else{return Ok(())};
 let c=Client{host,lib:"fixture".into(),login:std::env::var("MARGIN_TEST_LOGIN").ok()};
 assert_eq!(c.json("/ajax/library-info")?["library_map"]["fixture"],"fixture");
 let (books,total)=c.search("",0)?;assert!(total>=1);
 let root=std::env::temp_dir().join(format!("margin-fixture-{}",std::process::id()));fs::create_dir(&root)?;
 let target=target(&books[0],&root)?;
 let id=books[0]["id"].as_u64().unwrap();
 calibre::store_epub(&target,|out|c.request(&c.path(&format!("/get/epub/{id}")),None,out,128*1024*1024))?;
 epub::Epub::open(&target)?;fs::remove_dir_all(root)?;
 if c.host=="127.0.0.1:18763" && std::env::var("MARGIN_DUMMY_WRITE").as_deref()==Ok("fixture") {
 let before=c.json(&c.path(&format!("/ajax/book/{id}")))?;
 assert_eq!(before["uuid"],books[0]["uuid"]);
 assert_eq!(before["user_metadata"]["#margin_progress"]["datatype"],"float");
 let mut v=vec![];
 c.request(&c.path(&format!("/cdb/set-fields/{id}")),Some(&json!({"changes":{"#margin_progress":20.0},"loaded_book_ids":[id]})),&mut v,2_000_000)?;
 let check=c.json(&c.path(&format!("/ajax/book/{id}")))?;
 assert_eq!(check["user_metadata"]["#margin_progress"]["#value#"].as_f64(),Some(20.));
 }
 Ok(())
}
