// Lazy offline lookup. Keep a small index of offsets, never load whole definitions into RAM.
use super::*;
use std::io::{Read,BufRead,BufReader,Seek,SeekFrom};
use std::collections::HashMap;
struct Source{title:String,file:PathBuf,index:HashMap<String,(u64,usize)>,plain:bool}
fn normalized(s:&str)->String{s.trim_matches(|c:char|!c.is_alphanumeric()).to_lowercase()}
fn load(path:&Path,limit:usize)->Option<Source>{
 let plain=path.extension()?.to_str()?=="tsv";
 let mut file=path.to_owned();
 let mut index=HashMap::new();
 let mut r=BufReader::new(fs::File::open(path).ok()?);
 let mut buf=Vec::new();let mut off=0u64;
 if !plain{
 file.set_extension("dict");
 if !file.is_file()||fs::metadata(path.with_extension("ifo")).ok()?.len()>65536{return None}
 let info=fs::read_to_string(path.with_extension("ifo")).ok()?;
 if !info.lines().any(|s|matches!(s.trim(),"sametypesequence=m"|"sametypesequence=t"|"sametypesequence=h"))||info.contains("idxoffsetbits=64"){return None}
 }
 while index.len()<limit.min(120000){
 buf.clear();let n=(&mut r).take(65537).read_until(if plain{b'\n'}else{0},&mut buf).ok()?;
 if n==0{break}
 if n>65536{return None}
 if plain{
 if let Some(i)=buf.iter().position(|&v|v==9){
 if i>0&&i<180{index.insert(normalized(std::str::from_utf8(&buf[..i]).ok()?),(off+i as u64+1,n-i-1));}
 }
 off+=n as u64;
 }else{
 if buf.pop()!=Some(0){return None}
 let mut data=[0u8;8];r.read_exact(&mut data).ok()?;
 let start=u32::from_be_bytes(data[..4].try_into().ok()?);
 let len=u32::from_be_bytes(data[4..].try_into().ok()?);
 if buf.len()<180{index.insert(normalized(std::str::from_utf8(&buf).ok()?),(start as u64,len as usize));}
 }
 }
 if index.is_empty(){return None}
 Some(Source{file,title:path.file_stem()?.to_string_lossy().into_owned(),index,plain})
}
fn definition(source:&Source,w:&str)->Option<String>{
 let &(off,n)=source.index.get(&normalized(w))?;
 let mut f=fs::File::open(&source.file).ok()?;f.seek(SeekFrom::Start(off)).ok()?;
 let mut raw=vec![0;n.min(16384)];f.read_exact(&mut raw).ok()?;
 let mut skip=false;let mut s=String::new();
 for c in String::from_utf8_lossy(&raw).chars(){
 if !source.plain&&c=='<'{skip=true;continue}
 if !source.plain&&c=='>'{skip=false;s.push(' ');continue}
 if !skip&&c!='\0'{s.push(c)}
 }
 Some(epub::decode(&s).split_whitespace().collect::<Vec<_>>().join(" "))
}
fn sources()->Vec<Source>{
 let mut paths=vec![];
 for e in ["dictionaries","/mnt/us/koreader/data/dict","/mnt/us/dictionaries"].into_iter().flat_map(|dir|fs::read_dir(dir).into_iter().flatten()).collect::<Vec<_>>().into_iter().flatten(){
 let p=e.path();
 if p.is_dir()&&!p.is_symlink(){for e in fs::read_dir(&p).into_iter().flatten().flatten().take(100){
 let path=e.path();if path.is_file()&&matches!(path.extension().and_then(|x|x.to_str()),Some("idx"|"tsv")){paths.push(path)}
 }}
 if p.is_file()&&matches!(p.extension().and_then(|x|x.to_str()),Some("idx"|"tsv")){paths.push(p)}
 }
 paths.sort();let mut remaining=240000;let mut list=vec![];
 for p in paths.into_iter().take(12){
 if remaining==0{break}
 if let Some(s)=load(&p,remaining){remaining-=s.index.len();list.push(s)}
 }list
}
pub fn lookup(d:&Display,f:&Fonts,dark:bool,w:&str)->Res<()>{
 thread_local!{static INDEX:std::cell::OnceCell<Vec<Source>>=const{std::cell::OnceCell::new()};}
 let hits:Rows=INDEX.with(|cell|cell.get_or_init(sources).iter().filter_map(|s|Some((s.title.clone(),definition(s,w)?))).collect());
 if hits.is_empty(){message(d,f,dark,"Dictionaries","No match. Check the spelling or try the base word. Add UTF-8 word and definition files (.tsv) or compatible StarDict sets to extensions/margin/dictionaries over USB. Reopen Margin to refresh.","Done")?;return Ok(())}
 let mut i=0;let mut offset=0;
 loop{
 let (title,body)=&hits[i];
 let mut s=Sheet::new(f,"Dictionaries");s.label(&format!("{} of {}    ·    {title}",i+1,hits.len()),280);
 center(&mut s.c,reader::serif().unwrap_or(&f.bold),w,64.,55,417,1126,0);
 let face=reader::serif().unwrap_or(&f.regular);
 let lines=ui::wrap(face,43.,body,1080,1024);
 for(j,t)in lines.iter().skip(offset).take(14).enumerate(){s.c.text(face,43.,78,538+59*j as i32,10,t);}
 if offset>0{s.btn(r(52,1340,549,100),"Earlier",3,false)}
 if offset+14<lines.len(){s.btn(r(635,1340,549,100),"More",4,false)}
 if i>0{s.btn(r(52,1472,549,117),"‹  Previous dictionary",1,false)}
 if i+1<hits.len(){s.btn(r(635,1472,549,117),"Next dictionary  ›",2,true)}
 match s.pick(d,dark)?{1=>{i-=1;offset=0},2=>{i+=1;offset=0},3=>offset-=14,4=>offset+=14,_=>return Ok(())}
 }
}
#[test]fn formats()->Res<()>{
 let root=std::env::temp_dir().join(format!("margindict{}",std::process::id()));fs::create_dir_all(&root)?;
 fs::write(root.join("a.tsv"),"Sea\tLarge body of water\nBay\tAn inlet\n")?;
 fs::write(root.join("b.ifo"),"sametypesequence=m\n")?;fs::write(root.join("b.dict"),"water")?;fs::write(root.join("b.idx"),b"sea\0\0\0\0\0\0\0\0\x05")?;
 let a=load(&root.join("a.tsv"),30).unwrap();let b=load(&root.join("b.idx"),30).unwrap();
 assert_eq!(definition(&a,"“SEA”").unwrap(),"Large body of water");assert_eq!(definition(&a,"Bay").unwrap(),"An inlet");assert_eq!(definition(&b,"Sea").unwrap(),"water");assert!(definition(&b,"boat").is_none());fs::remove_dir_all(root)?;Ok(())
}
