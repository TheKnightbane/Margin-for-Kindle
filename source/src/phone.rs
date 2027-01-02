use super::*;
use std::{net::{TcpListener,TcpStream,Ipv4Addr,UdpSocket},io::{BufReader,BufRead,Read,Write},time::{Instant,Duration}};
const LIMIT:usize=32*1024*1024;
fn filename(raw:&str)->Res<String>{
 if raw.len()>600||!raw.is_ascii(){return Err("Invalid filename".into())}
 let mut v=Vec::new();let mut i=0;
 while i<raw.len(){
 if raw.as_bytes()[i]==b'%'{v.push(u8::from_str_radix(raw.get(i+1..i+3).ok_or("Bad escape")?,16)?);i+=3}
 else{v.push(raw.as_bytes()[i]);i+=1}
 }
 let s=String::from_utf8(v)?;
 if s.starts_with('.')||s.len()>180||s.trim()!=s||s.contains(['/', '\\',':','*','?','"','<','>','|'])||s.chars().any(char::is_control)||!s.contains('.')||s.contains(".."){return Err("Bad name".into())}
 Ok(s)
}
fn upload(name:&str,body:&[u8])->Res<()>{
 let name=filename(name)?;
 let ext=name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
 let dir=match ext.as_str(){
 "epub"=>return calibre::store_epub(&Path::new("/mnt/us/Books/Margin").join(name),|file|{file.write_all(body)?;Ok(())}),
 "png"|"jpg"|"jpeg" if body.len()<=12_000_000=>{art::gray(body,500,500)?;"artwork"},
 "ttf"|"otf" if body.len()<9_000_000=>{fontdue::Font::from_bytes(body,fontdue::FontSettings::default())?;"/mnt/us/fonts"},
 "tsv"|"idx"|"ifo"|"dict"=>"dictionaries",
 _=>return Err("Unsupported format".into())};
 fs::create_dir_all(dir)?;let target=Path::new(dir).join(&name);
 let mut out=fs::OpenOptions::new().create_new(true).write(true).open(&target)?;
 if let Err(e)=out.write_all(body).and_then(|_|out.sync_data()){drop(out);let _=fs::remove_file(target);return Err(e.into())}
 if dir=="artwork"{let mut db=companion::read()?;db["wall"]=json!(name);db["sleep"]=json!("Artwork");vault::put("companion.json",&db)?}
 Ok(())
}
fn action(path:&str,data:&[u8],p:&mut Value,books:&mut Vec<Book>)->Res<Vec<u8>>{
 let mut db=companion::read()?;
 if path=="/list"{
 let mut paths=BTreeSet::new();
 for root in ["/mnt/us/Books","/mnt/us/documents"]{scan(Path::new(root),0,&mut paths)}
 let meta=json_file("catalog.json");
 *books=paths.into_iter().map(|path|{let mut b=shelf::book(path);enrich(&mut b,p,&meta);b}).collect();
 return Ok(serde_json::to_vec(&books.iter().map(|b|{let k=key(b);json!({"title":b.title,"series":db["series"][k]["name"],"number":db["series"][k]["number"],"collection":p["collections"][k]})}).collect::<Vec<_>>())?)
 }
 if path=="/notes"{
 let mut out=String::new();
 for v in db["notes"].as_array().into_iter().flatten().filter(|v|v["kind"]=="Highlight"){
 out.push_str(&format!("{}\n{}\n\n",v["title"].as_str().unwrap_or(""),v["text"].as_str().unwrap_or("")))
 }return Ok(out.into_bytes())
 }
 if path=="/backup"{return Ok(serde_json::to_vec(&json!({"version":1,"reader":p,"journal":db}))?)}
 if let Some(n)=path.strip_prefix("/file/"){upload(n,data)?;return Ok(vec![])}
 let (kind,id)=path.rsplit_once('/').ok_or("Missing id")?;
 let b=books.get(id.parse::<usize>()?).ok_or("No such book")?;
 if kind=="/cover"{art::cache(Path::new("covers"),b,data)?;return Ok(vec![])}
 if kind!="/edit"||data.len()>1024{return Err("Invalid request".into())}
 let v:Value=serde_json::from_slice(data)?;
 let text=|k:&str,len:usize|v[k].as_str().filter(|s|s.chars().count()<=len&&!s.chars().any(char::is_control)).ok_or("Invalid value");
 let name=text("series",96)?;let n=text("number",16)?;let collection=text("collection",50)?;
 if !name.is_empty()&&!n.parse::<f64>().is_ok_and(|n|(0.0..=1_000_000.).contains(&n)){return Err("Invalid order".into())}
 let k=key(b);
 if !name.is_empty()||db["series"][k]["name"].as_str().is_some_and(|v|!v.is_empty()){
 db["series"][k]=json!({"name":name,"number":n,"manual":true,"title":b.title});
 }
 vault::put("companion.json",&db)?;p["collections"][k]=json!(collection);save(p)?;
 Ok(vec![])
}
fn reply(s:&mut TcpStream,status:&str,kind:&str,body:&[u8])->Res<()>{
 write!(s,"HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nCache-Control: no-store\r\nContent-Security-Policy: default-src 'none'; connect-src 'self'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; frame-ancestors 'none'; base-uri 'none'\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",body.len())?;
 s.write_all(body)?;Ok(())
}
fn serve(s:&mut TcpStream,host:&str,token:&str,p:&mut Value,books:&mut Vec<Book>)->Res<()>{
 s.set_read_timeout(Some(Duration::from_secs(3)))?;s.set_write_timeout(Some(Duration::from_secs(4)))?;
 let start=Instant::now();
 let mut buf=BufReader::new(&mut *s);let mut headers=String::new();
 loop{
 let mut line=String::new();let n=(&mut buf).take(4096).read_line(&mut line)?;
 if n==0||n>=4096||headers.len()>12000||start.elapsed().as_secs()>5{return Err("Bad headers".into())}
 if line=="\r\n"{break}headers.push_str(&line)
 }
 let mut lines=headers.lines();let mut first=lines.next().ok_or("No request")?.split_whitespace();
 let verb=first.next().unwrap_or("");let path=first.next().unwrap_or("");
 let mut h=std::collections::HashMap::new();
 for line in lines{let(k,v)=line.split_once(':').ok_or("Bad header")?;if h.insert(k.to_lowercase(),v.trim()).is_some(){return Err("Duplicate header".into())}}
 if h.get("host")!=Some(&host)||h.contains_key("transfer-encoding"){return Err("Wrong host".into())}
 if verb=="GET"&&path=="/"{return reply(s,"200 OK","text/html; charset=utf-8",include_bytes!("phone.html"))}
 if verb!="POST"||h.get("x-margin")!=Some(&token)||h.get("origin").copied()!=Some(format!("http://{host}").as_str()){
 return reply(s,"403 Forbidden","text/plain",b"Pair first")
 }
 let size=h.get("content-length").unwrap_or(&"0").parse::<usize>()?;
 if size>LIMIT{return reply(s,"413 Too Large","text/plain",b"Too large")}
 let mut data=vec![0;size];
 for chunk in data.chunks_mut(32768){if start.elapsed().as_secs()>60{return Err("Timeout".into())}buf.read_exact(chunk)?}
 match action(path,&data,p,books){
 Ok(body)=>reply(s,"200 OK",if path=="/notes"{"text/plain; charset=utf-8"}else{"application/json"},&body),
 Err(_)=>reply(s,"400 Bad Request","text/plain",b"Could not complete request")
 }
}
pub fn run(d:&Display,f:&Fonts,p:&mut Value)->Res<()>{
 if portable::enabled(){return Err("Offline mode".into())}
 if !companion::message(d,f,false,"Phone transfer","Only use private Wi-Fi you trust. Anyone who can see the code or intercept local traffic could access notes and add files. Keep this screen open. Transfer closes after ten minutes.","Start transfer")?{return Ok(())}
 // UDP connect selects a route. No packet is sent.
 let route=UdpSocket::bind((Ipv4Addr::UNSPECIFIED,0))?;route.connect(("192.168.0.1",9))?;
 let std::net::IpAddr::V4(ip)=route.local_addr()?.ip()else{return Err("No IPv4".into())};
 if !ip.is_private(){return Err("Connect to a private Wi-Fi network".into())}
 let listener=TcpListener::bind((ip,8787))?;listener.set_nonblocking(true)?;
 let host=listener.local_addr()?.to_string();let mut random=[0;10];fs::File::open("/dev/urandom")?.read_exact(&mut random)?;
 let token=random.iter().map(|b|format!("{b:02x}")).collect::<String>();
 let mut c=Canvas::new(1236,1648);c.px.fill(255);
 center(&mut c,reader::serif().unwrap_or(&f.bold),"Phone transfer",68.,40,152,1156,0);
 center(&mut c,&f.regular,"Scan with your phone on the same private Wi-Fi",38.,42,263,1152,40);
 qr::paint(&mut c,&format!("http://{host}/#{token}"));
 center(&mut c,&f.bold,&format!("http://{host}"),42.,45,1128,1146,0);
 center(&mut c,&f.regular,&format!("Code    {token}"),35.,45,1207,1146,40);
 center(&mut c,&f.regular,"Private network only   ·   Closes in 10 minutes",34.,54,1326,1128,0);
 design::control(&mut c,f,r(54,1432,1128,142),"Stop transfer",43.,true);d.show_all(&c)?;
 let start=Instant::now();let mut books=vec![];
 while start.elapsed().as_secs()<600{
 match d.poll_for_event()?{Some(Event::ButtonRelease(e))if e.event_y>=1410=>break,Some(Event::DestroyNotify(_))=>break,Some(Event::Expose(_))=>d.show_all(&c)?,_=>{}}
 match listener.accept(){
 Ok((mut s,std::net::SocketAddr::V4(peer)))if peer.ip().is_private()=>{let _=serve(&mut s,&host,&token,p,&mut books);},
 Err(e)if e.kind()==std::io::ErrorKind::WouldBlock=>std::thread::sleep(Duration::from_millis(80)),
 Err(e)=>return Err(e.into()),_=>{}
 }}
 Ok(())
}
#[test]fn filenames(){
 for path in ["..%2Fetc","%5cfoo.txt","x%00.epub",".hidden.epub","%FF","a%2Fb.ttf","bad%"]{assert!(filename(path).is_err())}
 assert_eq!(filename("My%20book.epub").unwrap(),"My book.epub");
}
#[test]fn pair()->Res<()>{
 for (token,status) in [("bad","403"),("secret","200")]{
 let l=TcpListener::bind("127.0.0.1:0")?;let a=l.local_addr()?;
 let t=std::thread::spawn(move||{
 let mut s=l.accept().unwrap().0;serve(&mut s,&a.to_string(),"secret",&mut json!({}),&mut vec![]).unwrap()
 });
 let mut s=TcpStream::connect(a)?;
 write!(s,"POST /list HTTP/1.1\r\nHost: {a}\r\nOrigin: http://{a}\r\nX-Margin: {token}\r\nContent-Length: 0\r\n\r\n")?;
 let mut reply=String::new();s.read_to_string(&mut reply)?;t.join().unwrap();
 assert!(reply.starts_with(&format!("HTTP/1.1 {status}")));
 }Ok(())
}
