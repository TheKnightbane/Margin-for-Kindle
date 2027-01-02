// GET-only transfer for link resolution and EPUBs. Never replay a login form.
use super::*;
use std::io::{BufRead,BufReader,Read,Write};
use std::process::{Command,Stdio};
use std::collections::BTreeMap;
const HOST:&str="z-library.sk";
#[derive(Clone,PartialEq,Debug)]
struct Target{host:String,path:String}
fn permitted_name(host:&str)->bool{
 let suffix=host.rsplit('.').next().unwrap_or("");
 host.len()<=253 && host.contains('.') && suffix.len()>=2 && suffix.bytes().all(|b|b.is_ascii_alphabetic())
 && !matches!(suffix,"local"|"localhost"|"internal"|"lan"|"home"|"arpa"|"invalid"|"test"|"onion")
 && !host.starts_with("z-library.sk.")
 && host.split('.').all(|l|!l.is_empty()&&l.len()<=63&&!l.starts_with('-')&&!l.ends_with('-')
 && l.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'-'))
}
fn public(ip:std::net::Ipv4Addr)->bool{
 !matches!(ip.octets(),[0|10|127|224..=255,_,_,_]|[100,64..=127,_,_]|[169,254,_,_]|
 [172,16..=31,_,_]|[192,168,_,_]|[192,0,0|2,_]|[192,88,99,_]|[198,18|19,_,_]|
 [198,51,100,_]|[203,0,113,_])
}
fn resolve_public(host:&str)->Res<std::net::Ipv4Addr>{
 use std::net::{ToSocketAddrs,IpAddr};
 let mut address=None;
 for socket in (host,443).to_socket_addrs().map_err(|_|"Cannot resolve file host.")?{
  if let IpAddr::V4(ip)=socket.ip(){
   if !public(ip){return Err("Local network destination blocked.".into())}
   address.get_or_insert(ip);
  }
 }
 address.ok_or_else(||"No public IPv4 address for file host.".into())
}

impl Target{
 fn resolve(&self,raw:&str,meta:bool)->Res<Self>{
  let raw=raw.split('#').next().unwrap_or("");
  if raw.is_empty()||raw.len()>8192||!raw.bytes().all(|c|c.is_ascii_graphic()&&c!=b'"'&&c!=b'\\'){
   return Err("Invalid redirect link.".into())
  }
  let base=self.path.split('?').next().unwrap_or("/");
  let (host,path)=if let Some(url)=raw.strip_prefix("https://").or_else(||raw.strip_prefix("//")){
   let (name,path)=url.split_once('/').ok_or("Missing file path.")?;
   let host=name.strip_suffix(":443").unwrap_or(name).to_ascii_lowercase();
   if !permitted_name(&host){
    return Err("Untrusted download host.".into())
   }
   (host,format!("/{path}"))
  }else{
   if raw.split(['/', '?']).next().unwrap_or("").contains(':'){return Err("HTTPS required.".into())}
   let p=if raw.starts_with('/') {raw.to_string()}else if raw.starts_with('?'){format!("{base}{raw}")}else{format!("{}/{raw}",base.rsplit_once('/').unwrap().0)};
   (self.host.clone(),p)
  };
  let route=path.split('?').next().unwrap_or("");
  if route.starts_with("//")||route.split('/').any(|s|s==".."||s==".")||route.to_ascii_lowercase().contains("%2e"){return Err("Invalid redirect path.".into())}
  if meta&&(host!=HOST||!route.starts_with("/eapi/book/")){return Err("Book link moved outside the API.".into())}
  if !meta&&host==HOST&&(route.starts_with("/eapi/")||route.starts_with("/papi/")||route=="/rpc.php"||route.starts_with("/login")){return Err("File requires verification.".into())}
  Ok(Self{host,path})
 }
}
#[derive(Default)]
struct Headers{code:u16,location:String,cookies:Vec<String>}
fn headers(reader:&mut impl BufRead)->Res<Headers>{
 let mut b=reader.take(65536);
 loop{
  let mut line=String::new();b.read_line(&mut line)?;
  if !line.starts_with("HTTP/"){return Err("Missing response status.".into())}
  let code=line.split_whitespace().nth(1).ok_or("Missing HTTP code.")?.parse()?;
  let proxy=line.to_ascii_lowercase().contains("connection established");
  let mut h=Headers{code,..Default::default()};
  loop{
   line.clear();if b.read_line(&mut line)?==0{return Err("Incomplete response headers.".into())}
   if line=="\r\n"||line=="\n"{break}
   if let Some((k,v))=line.split_once(':'){
    if k.eq_ignore_ascii_case("location"){h.location=v.trim().into()}
    if k.eq_ignore_ascii_case("set-cookie"){h.cookies.push(v.trim().into())}
   }
  }
  if !proxy&&!(100..200).contains(&code){return Ok(h)}
 }
}
#[derive(Default)]
struct Jar(BTreeMap<(String,String,String),String>);
impl Jar{
 fn update(&mut self,t:&Target,headers:&Headers)->bool{
  let mut changed=false;
  for cookie in &headers.cookies{
   let mut fields=cookie.split(';');
   let Some((name,value))=fields.next().unwrap_or("").split_once('=')else{continue};
   if name.starts_with("remix_")||name.is_empty()||name.len()>80||value.len()>2048||!name.bytes().all(|b|b.is_ascii_alphanumeric()||b"_-".contains(&b))||!value.bytes().all(|b|b.is_ascii_graphic()&&b!=b'"'&&b!=b'\\'){continue}
   let mut scope=t.path.split('?').next().unwrap().rsplit_once('/').unwrap().0;
   let mut remove=value.is_empty();
   for field in fields{
    if let Some((k,v))=field.trim().split_once('='){
     if k.eq_ignore_ascii_case("path")&&v.starts_with('/'){scope=v}
     if k.eq_ignore_ascii_case("max-age")&&v=="0"{remove=true}
    }
   }
   let key=(t.host.clone(),scope.to_string(),name.to_string());
   if remove{self.0.remove(&key);}else if self.0.len()<12&&self.0.get(&key).map(String::as_str)!=Some(value){
    self.0.insert(key,value.into());changed=true
   }
  }changed
 }
 fn cookie(&self,t:&Target,auth:&[u8])->Vec<u8>{
  let mut v=if t.host==HOST{auth.to_vec()}else{vec![]};
  for ((host,scope,name),value) in &self.0{
   if *host==t.host&&t.path.split('?').next().unwrap().strip_prefix(scope).is_some_and(|tail|scope.ends_with('/')||tail.is_empty()||tail.starts_with('/')){
    if !v.is_empty(){v.extend_from_slice(b"; ")}
    v.extend_from_slice(name.as_bytes());v.push(b'=');v.extend_from_slice(value.as_bytes())
   }
  }v
 }
}
pub(super) fn get(auth:&[u8],start:&str,meta:bool,out:&mut dyn Write)->Res<()>{
 get_checked(auth,start,meta,out,&mut |_|Ok(false),resolve_public)
}
pub(super) fn download(auth:&[u8],start:&str,out:&mut dyn Write,ask:&mut dyn FnMut(&str)->Res<bool>)->Res<()>{
 get_checked(auth,start,false,out,ask,resolve_public)
}
fn get_checked(auth:&[u8],start:&str,meta:bool,out:&mut dyn Write,ask:&mut dyn FnMut(&str)->Res<bool>,resolve:fn(&str)->Res<std::net::Ipv4Addr>)->Res<()>{
 let mut approved=BTreeMap::new();
 let root=Target{host:HOST.into(),path:"/".into()};
 let mut target=root.resolve(start,meta)?;
 let mut jar=Jar::default();
 let mut seen=vec![];
 let limit=if meta{4_000_000}else{128*1024*1024};
 let mut deadline=std::time::Instant::now()+std::time::Duration::from_secs(if meta{20}else{60});
 for _ in 0..5{
  let external=target.host!=HOST&&!target.host.ends_with(".z-library.sk");
  if external&&!approved.contains_key(&target.host){
   if meta{return Err("External API request refused.".into())}
   let wait=std::time::Instant::now();
   if !ask(&target.host)?{return Err("Download cancelled.".into())}
   deadline+=wait.elapsed();
   let ip=resolve(&target.host)?;
   if !public(ip){return Err("Local network destination blocked.".into())}
   approved.insert(target.host.clone(),ip);
  }
  let secs=deadline.saturating_duration_since(std::time::Instant::now()).as_secs();
  if secs==0{return Err("Transfer timed out.".into())}
  let mut cfg=Vec::new();
  writeln!(cfg,"url = \"https://{}{}\"",target.host,target.path)?;
  let mut cookie=jar.cookie(&target,auth);
  if !external&&!cookie.is_empty(){cfg.extend_from_slice(b"cookie = \"");cfg.extend_from_slice(&cookie);cfg.extend_from_slice(b"\"\n")}
  cookie.fill(0);
  let mut cmd=Command::new("curl");
  cmd.args(["-q","-gsi","--proto","=https","--connect-timeout","7","--max-time",&secs.to_string(),"-A","Margin-for-Kindle/0.8.3","--config","-"]);
  if let Some(ip)=approved.get(&target.host){
   cmd.args(["--noproxy","*","--ipv4","--resolve",&format!("{}:443:{ip}",target.host)]);
  }
  if meta{cmd.args(["-H","source: Margin-for-Kindle"]);}
  let mut child=cmd.stdout(Stdio::piped()).stderr(Stdio::null()).stdin(Stdio::piped()).spawn()?;
  let sent=child.stdin.take().unwrap().write_all(&cfg);cfg.fill(0);
  let mut input=BufReader::new(child.stdout.take().unwrap());
  let response=(||->Res<Headers>{
   sent?;
   let h=headers(&mut input)?;
   if h.code==200{
    if std::io::copy(&mut input.by_ref().take(limit+1),out)?>limit{return Err("Response too large.".into())}
   }
   Ok(h)
  })();
  drop(input);
  let status=child.wait()?;
  let h=response?;
  match h.code{
   200 if status.success()=>return Ok(()),
   200=>return Err("Incomplete transfer.".into()),
   301|302|303|307|308=>{
    let next=target.resolve(&h.location,meta)?;
    if external&&next.host!=target.host&&(next.host==HOST||next.host.ends_with(".z-library.sk")){
     return Err("File host requested account access.".into())
    }
    seen.push(target.clone());
    if !jar.update(&target,&h)&&seen.contains(&next){return Err(format!("Redirect loop ({}).",h.code).into())}
    target=next
   },
   401=>return Err("Session expired (401).".into()),
   403|517=>return Err(format!("Access denied ({}).",h.code).into()),
   429=>return Err("Rate limited (429). Try later.".into()),
   code=>return Err(format!("HTTP {code}.").into())
  }
 }
 Err("Too many redirects.".into())
}
#[test]
fn redirect_rules(){
 let t=Target{host:HOST.into(),path:"/dl/22".into()};
 for bad in ["//other.invalid/a","http://z-library.sk/dl/1","https://z-library.sk@other.org/a","https://z-library.sk.evil.org/dl","//127.0.0.1/a","/dl/../admin","/dl/%2e%2e/a","/dl/a\"\nurl=b","/login"]{assert!(t.resolve(bad,false).is_err())}
 assert_eq!(t.resolve("next",false).unwrap().path,"/dl/next");
 assert_eq!(t.resolve("?a=b",false).unwrap().path,"/dl/22?a=b");
 let sub=t.resolve("//files.z-library.sk/book.epub",false).unwrap();
 assert!(sub.resolve("/dl/1",true).is_err());
 let mut h=&b"HTTP/1.1 200 Connection established\r\n\r\nHTTP/2 307\r\nLocation: /dl/22\r\nSet-Cookie: step=one; Path=/dl; Secure\r\n\r\nignored"[..];
 let reply=headers(&mut h).unwrap();
 assert_eq!(reply.code,307);assert_eq!(reply.location,t.path);
 let mut jar=Jar::default();assert!(jar.update(&t,&reply));assert!(!jar.update(&t,&reply));
 assert_eq!(jar.cookie(&t,b"auth=ok"),b"auth=ok; step=one");
 assert!(jar.cookie(&sub,b"auth=ok").is_empty());
}
#[test]
fn redirect_failures(){
 let Some(dir)=std::env::var_os("MARGIN_ACCOUNT_FIXTURE")else{return};
 for (p,msg) in [("loop","loop"),("denied","517"),("untrusted","Untrusted"),("badbook",""),("limit","Too many")]{
  let dest=PathBuf::from(&dir).join(format!("{p}.epub"));
  let err=calibre::store_epub(&dest,|out|get(b"test=1",&format!("/dl/{p}"),false,out)).unwrap_err();
  assert!(err.to_string().contains(msg),"{p}: {err}");
  assert!(!dest.exists()&&!dest.with_extension("part").exists());
 }
}
#[test]
fn external_transfer(){
 let Some(dir)=std::env::var_os("MARGIN_ACCOUNT_FIXTURE")else{return};
 let file=PathBuf::from(dir).join("approved.epub");
 let auth=b"remix_userkey=private";
 let mut asked=vec![];
 let mut allow=|host:&str|{asked.push(host.to_string());Ok(true)};
 calibre::store_epub(&file,|out|get_checked(auth,"/dl/remote",false,out,&mut allow,|_|Ok([93,184,216,34].into()))).unwrap();
 assert_eq!(asked,["books.example.org"]);assert_eq!(fs::read(&file).unwrap(),fs::read("../demo1.epub").unwrap());
 fs::remove_file(&file).unwrap();
 let url="https://books.example.org/secret?signature=test";
 let cancelled=calibre::store_epub(&file,|out|get_checked(auth,url,false,out,&mut |_|Ok(false),|_|panic!("DNS before approval")));
 assert!(cancelled.unwrap_err().to_string().contains("cancelled"));
 let denied=calibre::store_epub(&file,|out|get_checked(auth,url,false,out,&mut |_|Ok(true),|_|Ok([127,0,0,1].into())));
 assert!(denied.is_err());assert!(!file.exists()&&!file.with_extension("part").exists());
}
#[test]
fn host_policy(){
 for bad in ["a.local","foo.localhost","10.0.0.1","user@host.com","foo:80","a..com","-host.com","files.localdomain.local","localhost","x.com:443","0x7f000001"]{assert!(!permitted_name(bad))}
 for ip in [[127,0,0,1],[169,254,169,254],[192,168,0,8],[172,31,0,1],[10,2,1,4],[100,64,0,1],[0,0,0,0],[224,1,1,1]]{assert!(!public(ip.into()))}
}

// Cover images are public HTTPS requests, isolated from book and login traffic.
pub fn image(url:&str)->Res<Vec<u8>>{
 if !url.starts_with("https://")||url.contains("cover-not-exists")||url.contains("remix_user"){return Err("No cover".into())}
 let mut t=Target{host:HOST.into(),path:"/".into()}.resolve(url,false)?;
 for _ in 0..3{
  let ip=resolve_public(&t.host)?;
  let mut child=Command::new("curl").args(["-q","-gsi","--proto","=https","--noproxy","*","--ipv4","--resolve",&format!("{}:443:{ip}",t.host),"--connect-timeout","3","--max-time","6","-A","Margin-for-Kindle/0.9","--config","-"])
   .stdin(Stdio::piped()).stderr(Stdio::null()).stdout(Stdio::piped()).spawn()?;
  let sent=writeln!(child.stdin.take().unwrap(),"url = \"https://{}{}\"",t.host,t.path);
  let mut buf=Vec::new();let mut reader=BufReader::new(child.stdout.take().unwrap());
  let header=headers(&mut reader);
  let body=if matches!(&header,Ok(h) if h.code==200){reader.by_ref().take(3_000_001).read_to_end(&mut buf)}else{Ok(0)};
  drop(reader);let status=child.wait()?;sent?;let h=header?;
  match h.code{
   200 if status.success()&&body?<=3_000_000=>return Ok(buf),
   301|302|303|307|308=>t=t.resolve(&h.location,false)?,
   _=>break
  }
 }Err("No cover".into())
}
