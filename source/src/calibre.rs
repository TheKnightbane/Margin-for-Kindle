use super::*;
use std::io::{BufRead,BufReader,Read,Write};
use std::net::{SocketAddr,TcpStream};
use std::time::{Duration,Instant};
fn get(addr:&str,path:&str,limit:usize,out:&mut impl Write)->Res<()>{
 transfer(addr,path,limit,out,None)
}
pub(super) fn transfer(addr:&str,path:&str,limit:usize,out:&mut impl Write,code:Option<&str>)->Res<()>{
 let mut extra=String::new();
 if let Some(pin)=code{
 if pin.len()!=8||!pin.bytes().all(|n|n.is_ascii_digit()){return Err("Use the 8-digit code".into())}
 extra=format!("X-Margin-Code: {pin}\r\n");
 }
 let addr=addr.parse::<SocketAddr>()?;
 if !matches!(addr.ip(),std::net::IpAddr::V4(ip) if ip.is_private()||ip.is_loopback()){return Err("Use a private IPv4 address".into())}
 let mut s=TcpStream::connect_timeout(&addr,Duration::from_secs(4)).map_err(|_|"Check Wi-Fi, server and address")?;
 s.set_read_timeout(Some(Duration::from_secs(if code.is_some(){65}else{6})))?;s.set_write_timeout(Some(Duration::from_secs(4)))?;
 write!(s,"GET {path} HTTP/1.1\r\nHost: {addr}\r\n{extra}Accept-Encoding: identity\r\nConnection: close\r\n\r\n")?;
 let mut r=BufReader::new(s);let mut size=None;let start=Instant::now();let mut ok=false;
 for i in 0..100{let mut line=String::new();(&mut r).take(8192).read_line(&mut line)?;
 if start.elapsed().as_secs()>(if code.is_some(){65}else{15})||line.len()>=8192||line.is_empty(){return Err("Invalid response".into())}
 if i==0{match line.split_whitespace().nth(1){Some("200")=>{},Some("403") if code.is_some()=>return Err("Check the code or restart the companion".into()),Some("409") if code.is_some()=>return Err("Download unavailable. Check account limits.".into()),Some("502") if code.is_some()=>return Err("Search failed. Check the site or sign in again.".into()),_ if code.is_some()=>return Err("Check the companion address".into()),Some("401")=>return Err("Server login required".into()),_=>return Err("Calibre request failed".into())}}
 if line.trim().is_empty(){ok=true;break}
 if let Some((k,v))=line.split_once(':'){if k.eq_ignore_ascii_case("content-length"){size=Some(v.trim().parse::<usize>()?)}}
 }
 if !ok{return Err("Bad headers".into())}
 let mut left=size.ok_or("Server did not report a size")?;if left>limit{return Err("File too large".into())}
 let mut buf=[0;32768];while left>0{if start.elapsed().as_secs()>120{return Err("Timed out".into())}
 let n=r.read(&mut buf[..left.min(32768)])?;if n==0{return Err("Incomplete transfer".into())}
 out.write_all(&buf[..n])?;left-=n}
 Ok(())
}
fn api(a:&str,path:&str)->Res<Value>{let mut v=Vec::new();get(a,path,4000000,&mut v)?;Ok(serde_json::from_slice(&v)?)}
struct Item{id:u64,title:String,author:String,uid:String}
fn catalog(a:&str,page:usize)->Res<(Vec<Item>,usize)>{
 let search=api(a,&format!("/ajax/search?query=formats%3AEPUB&num=5&offset={}",page*5))?;
 let total=search["total_num"].as_u64().ok_or("Unknown library")? as usize;
 let ids=search["book_ids"].as_array().ok_or("Missing IDs")?.iter().filter_map(|v|v.as_u64()).take(5).collect::<Vec<_>>();
 if ids.is_empty(){return Ok((vec![],total))}
 let data=api(a,&format!("/ajax/books?ids={}",ids.iter().map(u64::to_string).collect::<Vec<_>>().join(",")))?;
 let mut items=vec![];
 for id in ids{let b=&data[id.to_string()];let uid=b["uuid"].as_str().unwrap_or("");
 if !(1..=64).contains(&uid.len())||!uid.bytes().all(|x|x.is_ascii_hexdigit()||x==b'-'){continue}
 let trim=|s:&str|s.chars().take(120).collect::<String>();
 items.push(Item{id,title:trim(b["title"].as_str().unwrap_or("Untitled")),author:trim(b["authors"][0].as_str().unwrap_or("")),uid:uid.into()});}
 Ok((items,total))
}
fn dest(root:&Path,b:&Item)->PathBuf{root.join(format!("{}.epub",b.uid))}
fn download(a:&str,b:&Item,root:&Path)->Res<()>{
 receive(a,&format!("/get/epub/{}",b.id),None,&dest(root,b))
}
pub(super) fn receive(a:&str,path:&str,code:Option<&str>,target:&Path)->Res<()>{
 store_epub(target,|out|transfer(a,path,128*1024*1024,out,code))
}
pub(super) fn store_epub(target:&Path,write:impl FnOnce(&mut fs::File)->Res<()>)->Res<()>{
 fs::create_dir_all(target.parent().ok_or("No directory")?)?;if target.exists(){return Err("Already saved".into())}
 let tmp=target.with_extension("part");
 let res=(||->Res<()>{
 let mut out=fs::File::options().read(true).write(true).create(true).truncate(true).open(&tmp)?;write(&mut out)?;out.sync_all()?;drop(out);
 let mut e=epub::Epub::open(&tmp)?;let mut valid=false;
 for j in 0..e.count(){if !e.section(j)?.is_empty(){valid=true;break}}
 if !valid{return Err("No readable text".into())}drop(e);fs::rename(&tmp,target)?;Ok(())})();
 if res.is_err(){let _=fs::remove_file(tmp);}res
}
pub fn run(d:&Display,f:&Fonts,p:&mut Value)->Res<()>{
 let mut a=p["server"].as_str().unwrap_or("").to_string();let mut page=0;let root=Path::new("/mnt/us/Books/Margin");
 let mut c=Canvas::new(1236,1648);let mut editing=a.is_empty();let mut reload=!editing;
 if editing{a=fs::read_to_string("address.txt").unwrap_or_default().trim().chars().take(21).collect();}let mut items=vec![];let mut total=0;let mut msg=String::new();
 let btn=|c:&mut Canvas,x,y,w,t:&str|{design::control(c,f,r(x,y,w,112),t,40.,matches!(t,"Connect"|"Refresh"))};
 loop{c.px.fill(255);btn(&mut c,50,50,240,"‹ Home");center(&mut c,reader::serif().unwrap_or(&f.bold),"Calibre",63.,300,123,630,0);btn(&mut c,940,50,240,"Address");
 design::divider(&mut c,188);
 if editing{round(&mut c,r(52,216,1132,107),16,234);}
 center(&mut c,&f.regular,if a.is_empty(){"Server address"}else{&a},43.,50,284,1136,0);
 if editing{
 center(&mut c,&f.regular,"Local IPv4 address and port",36.,50,395,1136,60);
 for (i,t) in ["1","2","3","4","5","6","7","8","9",".","0",":","Clear","Delete","Connect"].iter().enumerate(){btn(&mut c,58+(i%3)as i32*380,520+(i/3)as i32*195,350,t)}
 }else{
 if reload{center(&mut c,&f.bold,"Connecting…",44.,50,705,1136,0);d.show_all(&c)?;
 match catalog(&a,page){Ok((v,t))=>{items=v;total=t;msg=format!("{total} EPUBs   ·   Tap a book to save it offline");p["server"]=json!(a);save(p)?},Err(e)=>{items.clear();total=0;msg=e.to_string()}}
 reload=false;continue}
 for(j,b)in items.iter().enumerate(){let y=415+j as i32*192;c.fill(r(50,y,1136,2),175);
 c.text(&f.bold,43.,55,y+72,0,&ui::fit(&f.bold,43.,&b.title,830));
 c.text(&f.regular,35.,55,y+135,55,&ui::fit(&f.regular,35.,&b.author,830));
 let saved=dest(root,b).exists();design::control(&mut c,f,r(919,y+37,259,115),if saved{"Saved"}else{"Get"},37.,!saved)}
 for(i,t)in ["Previous","Refresh","Next"].iter().enumerate(){btn(&mut c,58+i as i32*380,1450,350,t)}
 }
 center(&mut c,&f.bold,&msg,33.,52,editing.then_some(1560).unwrap_or(360),1132,0);d.show_all(&c)?;
 let(x,y)=loop{match d.wait_for_event()?{Event::ButtonRelease(e)=>break(e.event_x as usize,e.event_y as usize),Event::Expose(e)if e.count==0=>d.show_all(&c)?,Event::DestroyNotify(_)=>return Err("Closed".into()),_=>{}}};
 if y<175&&x<300{break}if y<175&&x>930{editing=true;msg.clear();continue}
 let col=x.saturating_sub(58)/380;
 if editing{if y<520||x<58||col>2||(y-520)%195>=112||(x-58)%380>=350{continue}
 match (y-520)/195*3+col{i@0..=11 if a.len()<21=>a.push(b"123456789.0:"[i] as char),12=>a.clear(),13=>{a.pop();},14=>{page=0;editing=false;reload=true},_=>{}}}
 else if (1450..1562).contains(&y){match col{0=>page=page.saturating_sub(1),2 if (page+1)*5<total=>page+=1,_=>{}}reload=true}
 else if (415..1375).contains(&y){if let Some(b)=items.get((y-415)/192){
 if dest(root,b).exists(){msg="Already saved in Library".into();continue}
 c.fill(r(0,300,1236,100),255);center(&mut c,&f.bold,"Saving to Library…",37.,50,365,1136,0);d.show_all(&c)?;
 msg=match download(&a,b,root){Ok(())=>{p["downloads"][dest(root,b).to_string_lossy().as_ref()]=json!({"title":b.title,"author":b.author});save(p)?;"Saved. Open Home, then Library.".into()},Err(e)=>e.to_string()}
 }}}
 Ok(())
}
#[test]fn local_server(){if let Ok(addr)=std::env::var("LOCAL_TEST"){
 let (books,total)=catalog(&addr,0).unwrap();assert_eq!(total,2);assert_eq!(books.len(),2);
 let dir=PathBuf::from("../TestDownloads").join(std::process::id().to_string());
 for b in books{download(&addr,&b,&dir).unwrap();assert!(download(&addr,&b,&dir).is_err());let mut e=epub::Epub::open(&dest(&dir,&b)).unwrap();assert!((0..e.count()).any(|j|!e.section(j).unwrap().is_empty()));fs::remove_file(dest(&dir,&b)).unwrap();}
 fs::remove_dir(dir).unwrap();}}
