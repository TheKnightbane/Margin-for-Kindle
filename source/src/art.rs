use super::*;
use std::io::Cursor;
const MAX:usize=24_000_000;
pub fn gray(raw:&[u8],width:u16,height:u16)->Res<(usize,usize,Vec<u8>)>{
 let (w,h,n,src)=if raw.starts_with(&[255,216]){
  use jpeg_decoder::{Decoder,PixelFormat};
  let mut d=Decoder::new(Cursor::new(raw));d.set_max_decoding_buffer_size(MAX);
  d.read_info()?;let info=d.info().ok_or("JPEG")?;
  if info.width as usize*info.height as usize>16_000_000{return Err("Large JPEG".into())}
  let (w,h)=d.scale(width,height)?;
  let n=match info.pixel_format{PixelFormat::L8=>1,PixelFormat::RGB24=>3,_=>return Err("Unsupported JPEG".into())};
  (w as usize,h as usize,n,d.decode()?)
 }else{
  let mut d=png::Decoder::new(Cursor::new(raw));
  d.set_transformations(png::Transformations::normalize_to_color8());
  let mut r=d.read_info()?;
  if r.info().width>12000||r.info().height>12000||r.output_buffer_size()>MAX{return Err("Large PNG".into())}
  let mut src=vec![0;r.output_buffer_size()];let i=r.next_frame(&mut src)?;
  (i.width as usize,i.height as usize,i.color_type.samples(),src)
 };
 if w==0||h==0||w>12000||h>12000||src.len()!=w*h*n{return Err("Invalid dimensions".into())}
 let scale=(width as f64/w as f64).min(height as f64/h as f64).min(1.);
 let (dw,dh)=(((w as f64*scale).round() as usize).max(1),((h as f64*scale).round() as usize).max(1));
 let mut px=Vec::with_capacity(dw*dh);
 for y in 0..dh{for x in 0..dw{
  let mut sum=0u64;let mut count=0;
  for row in y*h/dh..(y+1)*h/dh{for col in x*w/dw..(x+1)*w/dw{
   let i=(row*w+col)*n;
   let gray=if n<3{src[i]as u64}else{(77*src[i]as u64+150*src[i+1]as u64+29*src[i+2]as u64)>>8};
   let alpha=if n==2||n==4{src[i+n-1]as u64}else{255};
   sum+=(gray*alpha+255*(255-alpha))/255;count+=1;
  }}
  px.push((sum/count)as u8);
 }}
 Ok((dw,dh,px))
}
fn resize(raw:&[u8])->Res<Vec<u8>>{
 let(dw,dh,px)=gray(raw,390,552)?;
 let mut buf=vec![];{
 let mut enc=png::Encoder::new(&mut buf,dw as u32,dh as u32);
 enc.set_color(png::ColorType::Grayscale);enc.set_depth(png::BitDepth::Eight);enc.set_compression(png::Compression::Fast);
 let mut writer=enc.write_header()?;writer.write_image_data(&px)?;writer.finish()?;
 }Ok(buf)
}
pub fn cache(dir:&Path,b:&Book,raw:&[u8])->Res<()>{
 let png=resize(raw)?;fs::create_dir_all(dir)?;
 let file=dir.join(format!("{}.png",id(b)));let tmp=file.with_extension("tmp");
 fs::write(&tmp,png)?;fs::rename(tmp,file)?;Ok(())
}
pub fn ensure(b:&Book)->Res<()>{
 let dir=Path::new("covers");
 if dir.join(format!("{}.png",id(b))).exists(){return Ok(())}
 if !b.path.starts_with("/mnt/us")||!b.path.is_file(){return Err("Missing book".into())}
 cache(dir,b,&epub::artwork(&b.path)?)
}
#[test]fn import(){
 if let Ok(dst)=std::env::var("COVER_OUT"){
 let dir=Path::new(&dst);let p=json_file(&format!("{dst}/preferences.json"));
 for k in p["downloads"].as_object().unwrap().keys(){
 let b=shelf::book(k.into());let path=PathBuf::from(k.replacen("/mnt/us","/Volumes/Kindle",1));
 if !path.exists(){continue}
 let bytes=epub::artwork(&path).unwrap();cache(&dir.join("covers"),&b,&bytes).unwrap();println!("cover {}.png",id(&b))
 }}
}
#[test]fn invalid(){assert!(resize(b"Not a cover").is_err());assert!(resize(&[255,216,0,0]).is_err())}

use std::sync::mpsc::Receiver;
#[derive(Default)]
pub struct Previews{
 ready:std::collections::BTreeMap<String,Vec<u8>>,
 pending:Option<Receiver<(String,Vec<u8>)>>,
}
impl Previews{
 pub fn load_visible(&mut self,rows:&[Value],offset:usize){
  if self.pending.is_some(){return}
  for row in rows.iter().skip(offset).take(5){
   let (Some(id),Some(url))=(row["id"].as_str(),row["cover"].as_str())else{continue};
   if self.ready.contains_key(id)||!url.starts_with("https://")||url.contains("cover-not-exists"){continue}
   let local=shelf::book(PathBuf::from(format!("/mnt/us/Books/Margin/z-{id}.epub")));
   if local.path.exists()&&ensure(&local).is_ok(){continue}
   let (key,link)=(id.to_string(),url.to_string());let (send,recv)=std::sync::mpsc::channel();
   if std::thread::Builder::new().name("jacket".into()).spawn(move||{
    let image=transfer::image(&link).and_then(|data|resize(&data)).unwrap_or_default();
    let _=send.send((key,image));
   }).is_ok(){self.pending=Some(recv)}
   break
  }
 }
 pub fn waiting(&self)->bool{self.pending.is_some()}
 pub fn receive(&mut self)->bool{
  if let Some(rx)=&self.pending{
   match rx.try_recv(){
    Ok((id,data))=>{
     self.pending=None;
     if self.ready.len()>=64{self.ready.clear()}
     self.ready.insert(id,data);return true
    },
    Err(std::sync::mpsc::TryRecvError::Disconnected)=>self.pending=None,
    _=>{}
   }
  }false
 }
 pub fn paint(&self,c:&mut Canvas,a:Rect,row:&Value)->bool{
  let Some(id)=row["id"].as_str()else{return false};
  let local=shelf::book(PathBuf::from(format!("/mnt/us/Books/Margin/z-{id}.epub")));
  if local.path.exists()&&thumb(c,a,&local){return true}
  let Some(bytes)=self.ready.get(id).filter(|v|!v.is_empty())else{return false};
  let Ok(mut rd)=png::Decoder::new(Cursor::new(bytes)).read_info()else{return false};
  let mut data=vec![0;rd.output_buffer_size()];let Ok(i)=rd.next_frame(&mut data)else{return false};
  let (w,h)=(i.width as usize,i.height as usize);
  let scale=(a.w as f32/w as f32).min(a.h as f32/h as f32);
  let (dw,dh)=((w as f32*scale)as usize,(h as f32*scale)as usize);
  let x0=a.x as usize+(a.w as usize-dw)/2;let y0=a.y as usize+(a.h as usize-dh)/2;
  for y in 0..dh{for x in 0..dw{c.px[(y+y0)*c.w+x0+x]=data[(y*h/dh)*w+x*w/dw]}}
  true
 }
 pub fn keep(&self,b:&Book,id:&str){
  if ensure(b).is_ok(){return}
  if let Some(bytes)=self.ready.get(id).filter(|v|!v.is_empty()){
   let _=cache(Path::new("covers"),b,bytes);
  }
 }
}
