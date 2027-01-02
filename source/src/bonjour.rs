//! On-demand DNS-SD query for Calibre's published service on the local network.
use std::net::{UdpSocket,Ipv4Addr};
use std::time::{Duration,Instant};
use std::collections::BTreeSet;
fn short(b:&[u8],i:usize)->Option<usize>{Some(u16::from_be_bytes(b.get(i..i+2)?.try_into().ok()?)as usize)}
fn name(buf:&[u8],cursor:&mut usize)->Option<String>{
 let mut i=*cursor;let mut parts=vec![];let mut back=None;let mut size=0;
 for _ in 0..64{
 let n=*buf.get(i)? as usize;
 if n==0{*cursor=back.unwrap_or(i+1);return Some(parts.join(".").to_ascii_lowercase())}
 if n>=192{back.get_or_insert(i+2);let target=short(buf,i)?&16383;if target>=i{return None}i=target;continue}
 size+=n;if n>63||size>255{return None}
 parts.push(std::str::from_utf8(buf.get(i+1..i+1+n)?).ok()?);i+=n+1
 }None
}
fn parse(buf:&[u8])->Option<u16>{
 if *buf.get(2)?&128==0{return None}
 let mut i=12;for _ in 0..short(buf,4)?{name(buf,&mut i)?;i+=4}
 for _ in 0..short(buf,6)?+short(buf,8)?+short(buf,10)?{
 let n=name(buf,&mut i)?;let kind=short(buf,i)?;let len=short(buf,i+8)?;i+=10;
 buf.get(i..i+len)?;
 if kind==33&&len>=7&&n.ends_with("._calibre._tcp.local"){return u16::try_from(short(buf,i+4)?).ok().filter(|v|*v!=0)}
 i+=len
 }None
}
pub fn find()->std::io::Result<Vec<String>>{
 let s=UdpSocket::bind((Ipv4Addr::UNSPECIFIED,0))?;
 s.set_read_timeout(Some(Duration::from_millis(160)))?;
 let q=b"\x00\x00\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x08_calibre\x04_tcp\x05local\x00\x00\x0c\x80\x01";
 s.send_to(q,"224.0.0.251:5353")?;
 let start=Instant::now();let mut out=BTreeSet::new();let mut buf=[0u8;4096];
 while start.elapsed()<Duration::from_secs(2)&&out.len()<16{
 if let Ok((n,std::net::SocketAddr::V4(addr)))=s.recv_from(&mut buf){
 if addr.ip().is_private(){if let Some(port)=parse(&buf[..n]){out.insert(format!("{}:{port}",addr.ip()));}}
 }}
 Ok(out.into_iter().collect())
}
#[test]fn advertised(){
 let packet=b"\0\0\x84\0\0\0\0\x01\0\0\0\0\x04Test\x08_calibre\x04_tcp\x05local\0\0\x21\0\x01\0\0\0\x78\0\x07\0\0\0\0\x1f\x90\0";
 assert_eq!(parse(packet),Some(8080));for i in 0..packet.len(){assert_eq!(parse(&packet[..i]),None)}
}
