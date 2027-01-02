//! QR Model 2, version 3, L, byte mode, mask 0. One block holds 53 bytes.
use super::*;
const N:usize=29;
type Grid=[[bool;N];N];
fn mul(mut x:u8,mut y:u8)->u8{
 let mut out=0;
 while y!=0{if y&1!=0{out^=x}x=if x&128==0{x<<1}else{(x<<1)^0x1d};y>>=1}out
}
fn words(s:&str)->Vec<u8>{
 let mut data=vec![0x40|(s.len()>>4)as u8,(s.len()<<4)as u8];
 for ch in s.bytes(){*data.last_mut().unwrap()|=ch>>4;data.push(ch<<4)}
 let mut pads=[236,17].into_iter().cycle();while data.len()<55{data.push(pads.next().unwrap())}
 let mut divisor=vec![1u8];let mut power=1;
 for _ in 0..15{
 divisor.push(0);
 for i in (1..divisor.len()).rev(){divisor[i]^=mul(divisor[i-1],power)}
 power=mul(power,2)
 }
 let mut parity=[0;15];
 for &byte in &data{
 let lead=byte^parity[0];parity.rotate_left(1);parity[14]=0;
 for i in 0..15{parity[i]^=mul(lead,divisor[i+1])}
 }
 data.extend(parity);data
}
fn encode(s:&str)->Grid{
 let data=words(s);
 let mut g=[[false;N];N];let mut reserved=g;
 let mut set=|x:usize,y:usize,v|{g[y][x]=v;reserved[y][x]=true};
 for i in 0..N{set(i,6,i%2==0);set(6,i,i%2==0)}
 for(x,y)in [(3usize,3usize),(25,3),(3,25),(22,22)]{
 for a in 0..N{for b in 0..N{
 let d=a.abs_diff(x).max(b.abs_diff(y));
 if x==22{if d<=2{set(a,b,d!=1)}}else if d<=4{set(a,b,d!=4&&d!=2)}
 }}}
 let bit=|i:usize|0x77c4usize>>i&1==1;
 for i in 0..6{set(8,i,bit(i))}set(8,7,bit(6));set(8,8,bit(7));set(7,8,bit(8));
 for i in 9..15{set(14-i,8,bit(i))}
 for i in 0..8{set(N-1-i,8,bit(i))}
 for i in 8..15{set(8,N-15+i,bit(i))}
 set(8,N-8,true);
 let mut i=0;let mut right=N-1;let mut up=true;
 while right>0{
 if right==6{right=5}
 for j in 0..N{let y=if up{N-1-j}else{j};
 for x in [right,right-1]{
 if !reserved[y][x]{
 g[y][x]=(data.get(i/8).is_some_and(|v|v>>(7-i%8)&1!=0))^((x+y)%2==0);i+=1
 }}}
 up=!up;right=right.saturating_sub(2)
 }
 debug_assert_eq!(i,567);g
}
pub fn paint(c:&mut Canvas,url:&str){
 if url.len()>53{return}
 let m=encode(url);c.fill(r(248,299,740,740),255);
 for(y,row)in m.iter().enumerate(){for(x,&on)in row.iter().enumerate(){
 if on{c.fill(r(328+x as i32*20,379+y as i32*20,20,20),0)}
 }}
}
#[test]fn qr_sample(){
 let mut c=Canvas::new(1236,1648);c.px.fill(255);
 paint(&mut c,"http://192.168.1.7:8787/#1234567890abcdef1234");
 companion::tests::snapshot("TestQR",&c.px)
}
