use super::*;
use std::io::{Read,Write};
use std::process::{Command,Stdio};
const SITE:&str="https://z-library.sk";
fn local<'a>(s:&'a str,prefix:&str)->Option<&'a str>{
 let p=s.strip_prefix(SITE).unwrap_or(s);
 (p.starts_with(prefix)&&p.len()<=2048&&!p.contains("..")&&!p.contains('\\')&&!p.contains('#')&&p.bytes().all(|b|b.is_ascii_graphic())).then_some(p)
}
pub fn browser(q:&str)->Res<()>{
 let url=if q.trim().is_empty(){format!("app://com.lab126.browser#going?url={SITE}/")}else{format!("app://com.lab126.browser#going?url={SITE}/s/{}",zbooks::query(q.trim()))};
 if !Command::new("lipc-set-prop").args(["com.lab126.appmgrd","start",&url]).status()?.success(){return Err("Kindle browser unavailable".into())}
 Ok(())
}
#[derive(Default)]
pub struct Session(Vec<u8>);
impl Drop for Session{
 fn drop(&mut self){self.0.fill(0)}
}
impl Session{
 pub fn active(&self)->bool{!self.0.is_empty()}
 pub fn login(email:&str,password:&str)->Res<Self>{
  if password.is_empty(){return Err("Enter your password.".into())}
  let mut form=format!("email={}&password={}",zbooks::query(email.trim()),zbooks::query(password)).into_bytes();
  let reply=Self::default().api(LOGIN,Some(&form));
  form.fill(0);
  Self::from_login(&reply?)
 }
 fn from_login(v:&Value)->Res<Self>{
  let u=&v["user"];
  let id=number(&u["id"]).ok_or("No account ID returned.")?;
  let key=u["remix_userkey"].as_str().filter(|s|!s.is_empty()&&s.len()<=1024&&s.bytes().all(|b|b.is_ascii_alphanumeric()||b"-_.%+=/".contains(&b))).ok_or("No valid session returned.")?;
  Ok(Self(format!("remix_userid={id}; remix_userkey={key}").into_bytes()))
 }
 fn request(&self,path:&str,form:Option<&[u8]>,out:&mut dyn Write,max:u64)->Res<()>{
  if !["/eapi/","/papi/","/dl/"].iter().any(|prefix|local(path,prefix)==Some(path))||path.contains('"'){return Err("Unexpected site link.".into())}
  let mut cmd=Command::new("curl");
  cmd.args(["-q","-gs","--proto","=https","--connect-timeout","7","--max-time",if max>4000000{"55"}else{"15"},"--write-out","%{http_code}","-A","Margin-for-Kindle/0.8","-H","source: Margin-for-Kindle","--config","-"]);
  // Fixed HTTPS origin. No redirects. Only validated values enter curl's stdin.
  let mut config=Vec::new();
  writeln!(config,"url = \"{SITE}{path}\"")?;
  if self.active(){config.extend_from_slice(b"cookie = \"");config.extend_from_slice(&self.0);config.extend_from_slice(b"\"\n")}
  if let Some(data)=form{
   if !data.iter().all(|b|b.is_ascii_alphanumeric()||b"=&%".contains(b)){return Err("Invalid form.".into())}
   config.extend_from_slice(b"data = \"");config.extend_from_slice(data);config.extend_from_slice(b"\"\n")
  }
  let mut child=cmd.stdout(Stdio::piped()).stderr(Stdio::null()).stdin(Stdio::piped()).spawn().map_err(|_|"Kindle HTTPS client unavailable.")?;
  let sent=child.stdin.take().unwrap().write_all(&config);config.fill(0);
  let mut pipe=child.stdout.take().unwrap().take(max+4);
  let copied=std::io::copy(&mut pipe,out);drop(pipe);
  let status=child.wait()?;
  if !status.success()||sent.is_err(){return Err(match status.code(){
   Some(60|77)=>"Certificate error. Check date and trust store.",
   Some(6|7|28)=>"Cannot reach site. Check Wi-Fi.",
   _=>"HTTPS failed. Check connection and firmware."
  }.into())}
  if copied?>max+3{return Err("Response too large.".into())}
  Ok(())
 }
 fn api(&self,path:&str,form:Option<&[u8]>)->Res<Value>{
  let mut raw=Vec::new();
  self.request(path,form,&mut raw,4_000_000)?;
  let result=decode(&raw,path==LOGIN);raw.fill(0);result
 }
}
const LOGIN:&str="/eapi/user/login";
fn number(v:&Value)->Option<u64>{v.as_u64().or_else(||v.as_str()?.parse().ok()).filter(|n|*n>0)}
fn decode(raw:&[u8],login:bool)->Res<Value>{
 if login&&raw.ends_with(b"400")&&recognized_login_error(raw){return Err("Sign-in declined. Check your account.".into())}
 let v:Value=serde_json::from_slice(usable_response(raw)?).map_err(|_|"Unexpected page from the service.")?;
 if v["success"]!=1&&v["success"]!=true{return Err(if login{"Sign-in declined."}else{"Request declined. Check your access."}.into())}
 Ok(v)
}
fn recognized_login_error(raw:&[u8])->bool{
 raw.strip_suffix(b"400").and_then(|b|serde_json::from_slice::<Value>(b).ok()).is_some_and(|v|v["success"]==0&&v["error"].as_str().is_some_and(|s|s.to_lowercase().contains("password")))
}
pub fn check_access()->Res<()>{
 let mut reply=Vec::new();
 Session::default().request(LOGIN,Some(b""),&mut reply,512000)?;
 if recognized_login_error(&reply){return Ok(())}
 let v:Value=serde_json::from_slice(usable_response(&reply)?).map_err(|_|"Unexpected login page.")?;
 if v.get("success").is_none(){return Err("No app sign-in response.".into())}
 Ok(())
}
fn usable_response(bytes:&[u8])->Res<&[u8]>{
 let n=bytes.len().checked_sub(3).ok_or("Incomplete site response.")?;
 let (data,status)=bytes.split_at(n);
 let code=std::str::from_utf8(status).ok().and_then(|v|v.parse::<u16>().ok()).ok_or("Missing HTTP status.")?;
 let reason=match code{
  200=>return Ok(data),
  300..=399=>"Site redirected request.",
  403|517=>"Site blocked request.",
  429=>"Too many requests. Try later.",
  500..=599=>"Site unavailable. Try later.",
  _=>"Site declined this request."
 };
 Err(format!("{reason} ({code})").into())
}
fn clean(v:&Value)->String{v.as_str().unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" ").chars().take(150).collect()}
fn books(data:&Value,lists:bool)->Res<Vec<Value>>{
 let items=if lists{data["list"].as_array()}else{data["books"].as_array().or_else(||data["exactMatch"]["books"].as_array())}.ok_or("Missing book list.")?;
 let mut rows=Vec::new();
 for item in items.iter().take(100){
  let b=item.get("book").unwrap_or(item);
  let Some(id)=number(&b["id"])else{continue};
  let title=clean(&b["title"]);
  if title.is_empty(){continue}
  if lists{rows.push(json!({"list":id,"title":title,"author":format!("{} books",number(&b["books_count"]).unwrap_or(0))}));continue}
  if !clean(&b["extension"]).eq_ignore_ascii_case("epub"){continue}
  let Some(hash)=b["hash"].as_str().filter(|h|!h.is_empty()&&h.len()<=128&&h.bytes().all(|b|b.is_ascii_alphanumeric()||b"_-".contains(&b)))else{continue};
  if rows.iter().any(|v|v["number"]==id){continue}
  rows.push(json!({"id":format!("{id:032x}"),"number":id,"hash":hash,"cover":b["cover"].as_str().filter(|v|v.len()<=2048&&v.starts_with("https://")),"title":title,"author":clean(&b["author"]),"blocked":b["allowDownload"]==false}));
 }
 Ok(rows)
}
pub fn search(s:&Session,q:&str,lang:usize)->Res<Vec<Value>>{
 let mut form=format!("message={}&page=1&limit=50&extensions%5B0%5D=EPUB",zbooks::query(q));
 if let Some(name)=["","english","spanish","french","german","italian","portuguese"].get(lang).filter(|v|!v.is_empty()){
  form.push_str(&format!("&languages%5B0%5D={name}"));
 }
 books(&s.api("/eapi/book/search",Some(form.as_bytes()))?,false)
}
pub fn browse(s:&Session,mode:usize,list:u64)->Res<Vec<Value>>{
 if !s.active()&&mode!=6{return Err("Sign in to open your collection.".into())}
 let path=match mode{
  6=>"/eapi/book/most-popular".into(),
  7=>"/eapi/user/book/recommended".into(),
  8=>"/eapi/user/book/saved?order=saved_date&page=1&limit=50".into(),
  9=>"/papi/booklist/current-user/0".into(),
  10 if list>0=>format!("/papi/booklist/{list}/get-books/1"),
  _=>return Err("Unknown collection.".into())
 };
 books(&s.api(&path,None)?,mode==9)
}
pub fn fetch(s:&Session,book:&Value,file:&Path,ask:&mut dyn FnMut(&str)->Res<bool>)->Res<()>{
 if file.exists(){return Err("Already saved".into())}
 if !s.active(){return Err("Sign in to download.".into())}
 if book["blocked"]==true{return Err("Download unavailable.".into())}
 let id=number(&book["number"]).ok_or("Missing ID")?;
 let hash=book["hash"].as_str().ok_or("Missing book hash")?;
 let mut raw=Vec::new();
 transfer::get(&s.0,&format!("/eapi/book/{id}/{hash}/file"),true,&mut raw).map_err(|e|format!("Book link · {e}"))?;
 raw.extend_from_slice(b"200");
 let data=decode(&raw,false)?;
 let info=&data["file"];
 if info["allowDownload"]==false||info["extension"].as_str().is_some_and(|x|!x.eq_ignore_ascii_case("epub")){return Err("EPUB download unavailable.".into())}
 let link=info["downloadLink"].as_str().filter(|s|s.starts_with("/dl/")||s.starts_with("https://")).ok_or("Missing secure EPUB link.")?;
 calibre::store_epub(file,|out|transfer::download(&s.0,link,out,ask)).map_err(|e|format!("EPUB · {e}").into())
}
#[test]fn live_check(){
 if std::env::var_os("MARGIN_DIAGNOSTIC").is_some(){
 let s=super::zbooks::diagnostic_screen();
 println!("Access check: {:?}",s);
 }
}
#[test]fn validation(){
 assert!(Session::from_login(&json!({"user":{"id":1,"remix_userkey":"bad\nheader"}})).is_err());
 assert!(decode(b"{\"success\":0,\"error\":\"Incorrect email or password\"}400",true).is_err());
 for code in [307,403,429,517,503]{assert!(usable_response(code.to_string().as_bytes()).is_err())}
 for url in ["//evil.org/dl/3","https://z-library.sk.example.org/dl/1","/dl/../x","/dl/a\nbad"]{assert!(local(url,"/dl/").is_none())}
 let data=json!({"exactMatch":{"books":[{"id":34,"hash":"abc","extension":"EPUB","title":"A"},{"id":35,"hash":"abc","extension":"pdf","title":"B"},{"id":36,"hash":"../","extension":"epub","title":"C"}]}});
 assert_eq!(books(&data,false).unwrap().len(),1)
}

// Only the user-selected persistent session goes outside process memory.
// Keep it off /mnt/us, which is visible to connected computers.
impl Session{
 fn private_dir(dir:&Path,create:bool)->Res<()>{
  use std::os::unix::fs::{DirBuilderExt,MetadataExt};
  if create&&!dir.exists(){fs::DirBuilder::new().mode(0o700).create(dir)?}
  let m=fs::symlink_metadata(dir)?;
  let uid=if cfg!(test){fs::metadata(dir.parent().unwrap())?.uid()}else{0};
  if !m.is_dir()||m.uid()!=uid||m.mode()&0o077!=0{return Err("Private storage unavailable.".into())}
  Ok(())
 }
 fn persist_at(&self,dir:&Path)->Res<()>{
  use std::os::unix::fs::OpenOptionsExt;
  if !self.active(){return Err("No active session.".into())}
  Self::private_dir(dir,true)?;
  let tmp=dir.join("session.new");
  let _=fs::remove_file(&tmp);
  let mut file=fs::OpenOptions::new().create_new(true).write(true).mode(0o600).open(&tmp)?;
  let result=(||->Res<()>{file.write_all(&self.0)?;file.sync_all()?;drop(file);fs::rename(&tmp,dir.join("session"))?;Ok(())})();
  if result.is_err(){let _=fs::remove_file(tmp);}result
 }
 fn restore_at(dir:&Path)->Res<Self>{
  use std::os::unix::fs::MetadataExt;
  Self::private_dir(dir,false)?;
  let p=dir.join("session");let m=fs::symlink_metadata(&p)?;
  if !m.is_file()||m.uid()!=fs::metadata(dir)?.uid()||m.mode()&0o077!=0||m.len()>1200{return Err("Invalid storage.".into())}
  let data=fs::read_to_string(p)?;
  let (id,key)=data.strip_prefix("remix_userid=").and_then(|s|s.split_once("; remix_userkey=")).ok_or("Invalid session.")?;
  Self::from_login(&json!({"user":{"id":id,"remix_userkey":key}}))
 }
 fn erase_at(dir:&Path)->Res<()>{
  if !dir.try_exists()?{return Ok(())}
  Self::private_dir(dir,false)?;
  for name in ["session","session.new"]{if let Err(e)=fs::remove_file(dir.join(name)){if e.kind()!=std::io::ErrorKind::NotFound{return Err(e.into())}}}
  Ok(())
 }
 pub fn restore()->Self{Self::restore_at(Path::new("/var/local/margin-private")).unwrap_or_default()}
 pub fn remember(&self,keep:bool)->Res<()>{
  if cfg!(test){return Ok(())}
  let dir=Path::new("/var/local/margin-private");
  if keep{self.persist_at(dir)}else{Self::erase_at(dir)}
 }
}
#[test]fn private_session(){
 use std::os::unix::fs::MetadataExt;
 let parent=std::env::temp_dir().join(format!("margin-test-private-{}",std::process::id()));
 fs::create_dir(&parent).unwrap();let dir=parent.join("private");
 let session=Session::from_login(&json!({"user":{"id":12,"remix_userkey":"fixture"}})).unwrap();
 session.persist_at(&dir).unwrap();assert_eq!(fs::metadata(dir.join("session")).unwrap().mode()&0o777,0o600);
 assert!(session.0==Session::restore_at(&dir).unwrap().0);
 Session::erase_at(&dir).unwrap();assert!(!dir.join("session").exists());
 fs::remove_dir(dir).unwrap();fs::remove_dir(parent).unwrap()
}
