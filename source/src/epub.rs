use super::*;
use std::io::{Read,Seek,SeekFrom};
use std::collections::HashMap;
fn u(b:&[u8],i:usize)->usize{u16::from_le_bytes([b[i],b[i+1]]) as usize}
fn n(b:&[u8],i:usize)->usize{u(b,i)|(u(b,i+2)<<16)}
struct Zip{file:fs::File,entries:HashMap<String,(usize,usize,usize,usize,usize)>}
impl Zip{
 fn open(p:&Path)->Res<Self>{
 let mut file=fs::File::open(p)?;let size=file.metadata()?.len();
 let mut end=vec![0;size.min(65557) as usize];file.seek(SeekFrom::End(-(end.len() as i64)))?;file.read_exact(&mut end)?;
 let i=end.windows(4).rposition(|x|x==b"PK\x05\x06").ok_or("Invalid EPUB")?;
 if end.len()-i<22||n(&end,i+12)>5000000||u(&end,i+10)>18000{return Err("Archive too large".into())}
 file.seek(SeekFrom::Start(n(&end,i+16) as u64))?;
 let mut data=vec![0;n(&end,i+12)];file.read_exact(&mut data)?;
 let mut b=&data[..];let mut entries=HashMap::new();
 for _ in 0..u(&end,i+10){
 if b.len()<46||!b.starts_with(b"PK\x01\x02"){return Err("Bad directory".into())}
 let l=u(b,28);let next=46+l+u(b,30)+u(b,32);
 if next>b.len(){return Err("Missing file name".into())}
 if u(b,8)&1==0{entries.insert(String::from_utf8_lossy(&b[46..46+l]).into_owned(),(n(b,42),n(b,20),n(b,24),u(b,10),n(b,16)));}
 b=&b[next..];
 }Ok(Self{file,entries})}
 fn text(&mut self,name:&str)->Res<String>{Ok(String::from_utf8(self.bytes(name)?)?)}
 fn bytes(&mut self,name:&str)->Res<Vec<u8>>{
 let &(pos,len,out,method,crc)=self.entries.get(name).ok_or("Missing book section")?;
 if len>6000000||out>6000000{return Err("Large chapter".into())}
 let f=&mut self.file;f.seek(SeekFrom::Start(pos as u64))?;
 let mut h=[0;30];f.read_exact(&mut h)?;if !h.starts_with(b"PK\x03\x04"){return Err("Bad zip".into())}
 f.seek(SeekFrom::Current((u(&h,26)+u(&h,28))as i64))?;
 let r=f.take(len as u64);let mut raw=Vec::with_capacity(out);
 match method{0=>r.take((out+1)as u64).read_to_end(&mut raw)?,8=>flate2::read::DeflateDecoder::new(r).take((out+1)as u64).read_to_end(&mut raw)?,_=>return Err("Compression".into())};
 if raw.len()!=out||crc32fast::hash(&raw)as usize!=crc{return Err("Corrupt EPUB".into())}
 Ok(raw)}
}
pub(super) fn decode(s:&str)->String{
 let mut rest=s;let mut out=String::new();
 while let Some((a,b))=rest.split_once('&'){out.push_str(a);rest=b;
 let Some(i)=b.as_bytes().iter().take(14).position(|&x|x==b';')else{out.push('&');continue};
 let k=&b[..i];let ch=match k{"nbsp"=>' ',"amp"=>'&',"lt"=>'<',"gt"=>'>',"quot"=>'"',"apos"=>'\'',"mdash"=>'—',"ndash"=>'–',"rsquo"=>'’',"lsquo"=>'‘',"ldquo"=>'“',"rdquo"=>'”',"hellip"=>'…',"shy"=>{rest=&b[i+1..];continue},_=>{
 let v=if let Some(t)=k.strip_prefix("#x"){u32::from_str_radix(t,16).ok()}else{k.strip_prefix('#').and_then(|x|x.parse().ok())};
 if let Some(c)=v.and_then(char::from_u32){c}else{out.push('&');continue}
 }};out.push(ch);rest=&b[i+1..];}
 out.push_str(rest);out.replace('\u{ad}',"")
}
pub(super) fn attr(mut s:&str,k:&str)->Option<String>{
 s=s.split_once(char::is_whitespace)?.1;
 while let Some((name,v))=s.split_once('='){let v=v.trim_start();let q=v.chars().next()?;if q!='\''&&q!='"'{return None}
 let (x,tail)=v[1..].split_once(q)?;if name.trim()==k{return Some(decode(x))}s=tail}None
}
fn tag(t:&str)->&str{t.trim_start_matches('/').split_whitespace().next().unwrap_or("").trim_end_matches('/').rsplit(':').next().unwrap_or("")}
fn tags(s:&str)->impl Iterator<Item=&str>{s.split('<').skip(1).filter_map(|x|x.split_once('>').map(|v|v.0)).filter(|t|!t.starts_with('/'))}
fn resolve(opf:&str,href:&str)->String{
 let mut p=opf.split('/').collect::<Vec<_>>();p.pop();
 let data=href.split('#').next().unwrap_or("").as_bytes();let mut i=0;let mut bytes=Vec::new();
 while i<data.len(){if data[i]==b'%'&&i+2<data.len(){if let Some(v)=std::str::from_utf8(&data[i+1..i+3]).ok().and_then(|s|u8::from_str_radix(s,16).ok()){bytes.push(v);i+=3;continue}}bytes.push(data[i]);i+=1}
 let path=String::from_utf8_lossy(&bytes);
 for part in path.split('/'){match part{"."|""=>{},".."=>{p.pop();},_=>p.push(part)}}p.join("/")
}
fn body(s:&str)->String{parse_body(s).0}
fn parse_body(s:&str)->(String,bool){
 let mut in_heading=false;let mut first_heading=None;
 let mut text=String::new();let mut inside=false;let mut skip=false;
 for piece in s.split('<').skip(1){let Some((t,after))=piece.split_once('>')else{continue};
 let name=tag(t);let opening=!t.starts_with('/');
 if matches!(name,"h1"|"h2"|"h3"|"h4"){in_heading=opening&&!t.ends_with('/')}
 match name{"body"=>inside=opening,"style"|"script"|"svg"=>skip=opening&&!t.ends_with("/"),"p"|"div"|"blockquote"|"br"|"li"|"hr"|"section"|"h1"|"h2"|"h3"|"h4"|"tr"|"pre"=>text.push('\n'),_=>{}}
 if inside&&!skip{
    let part=decode(after).replace(['\n','\r']," ");
    if first_heading.is_none()&&!part.trim().is_empty(){first_heading=Some(in_heading)}
    text.push_str(&part)
 }
 }
 let normalized=text.lines().map(|l|l.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|l|!l.is_empty()).collect::<Vec<_>>().join("\n");
 (normalized,first_heading.unwrap_or(false))
}
#[test]fn chapter_detection(){
 assert!(!parse_body("<body><p><i>First</i></p><h2>Second</h2></body>").1);
 assert!(parse_body("<body><p> </p><h2><i>First</i></h2><p>Second</p></body>").1);
}
fn titles(z:&mut Zip,doc:&str,opf:&str,files:&[String])->Vec<String>{
 let mut labels=HashMap::new();
 for item in tags(doc).filter(|t|tag(t)=="item"&&(attr(t,"media-type").as_deref()==Some("application/x-dtbncx+xml")||attr(t,"properties").is_some_and(|x|x.split_whitespace().any(|v|v=="nav")))).take(3){
 let Some(h)=attr(item,"href")else{continue};let path=resolve(opf,&h);
 let Ok(xml)=z.text(&path)else{continue};
 let mut label=String::new();let mut link=None;let mut capture=false;let mut nav=false;
 for frag in xml.split('<').skip(1){
 let Some((t,tail))=frag.split_once('>')else{continue};
 let open=!t.starts_with('/');
 let mut target=None;
 match tag(t){
 "nav"=>nav=open&&(attr(t,"epub:type").is_some_and(|x|x.contains("toc"))||attr(t,"role").as_deref()==Some("doc-toc")),
 "navLabel"=>{capture=open;if open{label.clear()}},
 "content" if open=>target=attr(t,"src"),
 "a" if nav=>{capture=open;if open{link=attr(t,"href");label.clear()}else{target=link.take()}},
 _=>{}
 }
 if capture&&label.len()<1024{label.push_str(tail)}
 if let Some(href)=target{let name=decode(&label).split_whitespace().collect::<Vec<_>>().join(" ");
 if !name.is_empty(){labels.entry(resolve(&path,&href)).or_insert_with(||name.chars().take(128).collect::<String>());}}
 }}
 files.iter().enumerate().map(|(i,path)|labels.get(path).cloned().unwrap_or_else(||format!("Section {}",i+1))).collect()
}
pub struct Epub{pub seen:Value,pub sig:String,pub names:Vec<String>,z:Zip,files:Vec<String>,pub title:String,pub author:String}
impl Epub{
 pub fn open(path:&Path)->Res<Self>{
 let mut z=Zip::open(path)?;let xml=z.text("META-INF/container.xml")?;
 let opf=tags(&xml).find(|t|tag(t)=="rootfile").and_then(|t|attr(t,"full-path")).ok_or("No OPF")?;
 let doc=z.text(&opf)?;let mut items=HashMap::new();let mut files=Vec::new();
 for t in tags(&doc){match tag(t){
 "item"=>{if let (Some(id),Some(href))=(attr(t,"id"),attr(t,"href")){items.insert(id,resolve(&opf,&href));}},
 "itemref" if attr(t,"linear").as_deref()!=Some("no")=>{if let Some(x)=attr(t,"idref").and_then(|id|items.get(&id)){if z.entries.contains_key(x)&&files.len()<4096{files.push(x.clone())}}},_=>{}}}
 if files.is_empty(){return Err("Empty spine".into())}
 let field=|name:&str|doc.split('<').filter_map(|s|s.split_once('>')).find(|(t,_)|!t.starts_with('/')&&tag(t)==name).map(|(_,v)|decode(v.trim()).chars().take(160).collect()).unwrap_or_default();
 let names=titles(&mut z,&doc,&opf,&files);Ok(Self{seen:Value::Null,sig:fingerprint(&z),names,z,files,title:field("title"),author:field("creator")})
 }
 pub fn section_bytes(&self,i:usize)->u64{self.files.get(i).and_then(|path|self.z.entries.get(path)).map_or(0,|v|v.2.min(6000000)as u64)}
 pub fn count(&self)->usize{self.files.len()}
 // Recognize an opening heading only if it matches the first normalized paragraph.
 pub fn reading_section(&mut self,index:usize)->Res<(String,bool)>{
    let raw=self.z.text(self.files.get(index).ok_or("Section")?)?;
    let (text,explicit)=parse_body(&raw);
    let first=text.lines().next().unwrap_or("");
    let named=first.eq_ignore_ascii_case(&self.names[index]);
    let heading=!first.is_empty() && first.chars().count()<=90 && (named || explicit);
    if heading && self.names[index]==format!("Section {}",index+1){self.names[index]=first.to_owned()}
    Ok((text,heading))
 }
 pub fn section(&mut self,index:usize)->Res<String>{Ok(body(&self.z.text(self.files.get(index).ok_or("Section")?)?))}
}
#[test]fn plain_markup(){assert_eq!(body("<body><p>A <i>brave</i> &amp; true.</p><p>&#x2014;B</p></body>"),"A brave & true.\n—B");assert_eq!(resolve("a/b/book.opf","../c%20d.xhtml"),"a/c d.xhtml");}
#[test]fn device_books(){if let Ok(dir)=std::env::var("CHECK_COVERS"){let mut read=0;let mut chapters=0;let mut named=0;
 for (k,_)in json_file(&format!("{dir}/catalog.json")).as_object().unwrap(){
 let path=PathBuf::from(k.replacen("/mnt/us","/Volumes/Kindle",1));let mut b=Epub::open(&path).unwrap();named+=b.names.iter().filter(|n|!n.starts_with("Section ")).count();let mut good=0;
 for i in 0..b.count(){if !b.section(i).unwrap().is_empty(){good+=1}}
 assert!(good>0);chapters+=good;read+=1;}
 println!("{read} EPUBs {chapters} text sections, {named} named");}}

// Resolve EPUB 2 metadata, EPUB 3 manifest properties, or a cover wrapper.
pub fn artwork(path:&Path)->Res<Vec<u8>>{
 let mut z=Zip::open(path)?;
 let xml=z.text("META-INF/container.xml")?;
 let opf=tags(&xml).find(|t|tag(t)=="rootfile").and_then(|t|attr(t,"full-path")).ok_or("No OPF")?;
 let doc=z.text(&opf)?;
 let key=tags(&doc).find(|t|tag(t)=="meta"&&attr(t,"name").as_deref()==Some("cover")).and_then(|t|attr(t,"content"));
 let mut choices=vec![];let mut wrappers=vec![];
 for t in tags(&doc).filter(|t|tag(t)=="item"||tag(t)=="reference").take(4096){
  let Some(h)=attr(t,"href")else{continue};
  let name=resolve(&opf,&h);let lower=name.to_ascii_lowercase();
  let id=attr(t,"id").unwrap_or_default();
  let declared=key.as_ref()==Some(&id)||attr(t,"properties").unwrap_or_default().split_whitespace().any(|p|p=="cover-image")||attr(t,"type").as_deref()==Some("cover");
  let named=lower.rsplit('/').next().unwrap_or("").contains("cover")||id.to_lowercase().contains("cover");
  if !declared&&!named{continue}
  if lower.ends_with(".xhtml")||lower.ends_with(".html")||lower.ends_with(".svg"){wrappers.push(name)}
  else{choices.push((if declared{0}else{2},name))}
 }
 for name in wrappers.into_iter().take(3){
  if let Ok(wrapper)=z.text(&name){
   if let Some(href)=tags(&wrapper).filter(|t|matches!(tag(t),"img"|"image")).find_map(|t|attr(t,"src").or_else(||attr(t,"xlink:href")).or_else(||attr(t,"href"))){
    choices.push((1,resolve(&name,&href)));
   }
  }
 }
 choices.sort();
 for (_,name) in choices.into_iter().take(8){
  if let Ok(bytes)=z.bytes(&name){if bytes.starts_with(&[255,216])||bytes.starts_with(b"\x89PNG"){return Ok(bytes)}}
 }
 Err("No supported cover".into())
}

fn grouping(doc:&str)->Option<(String,String)>{
 let mut name=String::new();let mut pos=String::new();let mut collections=vec![];
 let mut kinds=HashMap::new();let mut order=HashMap::new();
 for (t,v) in doc.split('<').filter_map(|l|l.split_once('>')).filter(|(t,_)|tag(t)=="meta"&&!t.starts_with('/')){
 let value=attr(t,"content").unwrap_or_else(||decode(v.trim()));
 let parent=attr(t,"refines").unwrap_or_default().trim_start_matches('#').to_owned();
 match attr(t,"name").or_else(||attr(t,"property")).as_deref(){
 Some("calibre:series")=>name=value,Some("calibre:series_index")=>pos=value,
 Some("belongs-to-collection")=>collections.push((attr(t,"id").unwrap_or_default(),value)),
 Some("collection-type")=>{kinds.insert(parent,value);},
 Some("group-position")=>{order.insert(parent,value);},_=>{}
 }}
 if name.trim().is_empty(){let (k,v)=collections.into_iter().find(|(k,_)|kinds.get(k).is_some_and(|t|t=="series"))?;name=v;pos=order.remove(&k).unwrap_or_default()}
 if name.trim().is_empty(){None}else{Some((name.trim().chars().take(96).collect(),pos.trim().chars().take(16).collect()))}
}
pub fn grouping_of(p:&Path)->Res<(Option<(String,String)>,String,String,String,u64)>{
 let mut z=Zip::open(p)?;let xml=z.text("META-INF/container.xml")?;
 let path=tags(&xml).find(|t|tag(t)=="rootfile").and_then(|t|attr(t,"full-path")).ok_or("No package")?;
 let doc=z.text(&path)?;
 let field=|k:&str|doc.split('<').filter_map(|s|s.split_once('>')).find(|(t,_)|!t.starts_with('/')&&tag(t)==k).map(|(_,v)|decode(v.trim()).chars().take(200).collect()).unwrap_or_default();
 let bytes=z.entries.iter().filter(|(name,_)|name.ends_with(".html")||name.ends_with(".xhtml")||name.ends_with(".htm")).map(|(_,v)|v.2 as u64).sum();
 Ok((grouping(&doc),field("title"),field("creator"),field("subject"),bytes))
}
impl Epub{
 pub fn images(&mut self,sec:usize)->Vec<String>{
 let mut v=vec![];
 if let Some(file)=self.files.get(sec){
 if let Ok(raw)=self.z.text(file){
 for t in tags(&raw).filter(|t|matches!(tag(t),"img"|"image")){
 if let Some(a)=attr(t,"src").or_else(||attr(t,"xlink:href")).or_else(||attr(t,"href")){
 let path=resolve(file,&a);
 if self.z.entries.contains_key(&path)&&!v.contains(&path){v.push(path)}
 if v.len()>=128{break}
 }}
 }}
 let mut other=self.z.entries.keys().filter(|k|matches!(k.rsplit('.').next().unwrap_or("").to_ascii_lowercase().as_str(),"jpg"|"jpeg"|"png")&&!v.contains(k)).cloned().collect::<Vec<_>>();
 other.sort();v.extend(other);v
 }
 pub fn image(&mut self,path:&str)->Res<Vec<u8>>{self.z.bytes(path)}
}
#[test]fn series_metadata(){
 assert_eq!(grouping(r##"<meta property="belongs-to-collection" id="a">North &amp; South</meta><meta refines="#a" property="group-position">1.5</meta><meta refines="#a" property="collection-type">series</meta>"##),Some(("North & South".into(),"1.5".into())));
 assert_eq!(grouping(r#"<meta name="calibre:series" content="Sea"/><meta name="calibre:series_index" content="2.25"/>"#),Some(("Sea".into(),"2.25".into())));
}

fn fingerprint(z:&Zip)->String{
 let mut keys=z.entries.keys().collect::<Vec<_>>();keys.sort_unstable();
 let mut h=crc32fast::Hasher::new();let mut total=0u64;
 for name in keys{let (_,_,len,_,crc)=z.entries[name];h.update(name.as_bytes());h.update(&(len as u64).to_le_bytes());h.update(&(crc as u32).to_le_bytes());total+=len as u64}
 format!("{}-{}-{:08x}",z.entries.len(),total,h.finalize())
}
pub fn identity(path:&Path)->Res<String>{Ok(fingerprint(&Zip::open(path)?))}
impl Epub{
 pub fn identity(&self)->&str{&self.sig}
 pub fn visit(&mut self,sec:usize,a:usize,b:usize){
 if a>=b{return}
 let k=sec.to_string();let mut v=self.ranges(sec);
 v.push((a,b));v.sort_unstable();let mut merged:Vec<(usize,usize)>=vec![];
 for (l,r) in v{
 if let Some(t)=merged.last_mut(){if l<=t.1{t.1=t.1.max(r);continue}}
 merged.push((l,r));
 }
 self.seen[&k]=json!(merged);
 }
 pub fn ranges(&self,sec:usize)->Vec<(usize,usize)>{
 self.seen[sec.to_string()].as_array().into_iter().flatten().filter_map(|v|Some((v[0].as_u64()? as usize,v[1].as_u64()? as usize))).collect()
 }
 pub fn visited(&mut self,sec:usize,bound:usize)->Res<String>{
 let spans=self.ranges(sec);if spans.is_empty(){return Ok(String::new())}
 let text=self.section(sec)?;let n=text.len().min(bound);let mut data=vec![b' ';n];
 for (start,end) in spans{
 let end=end.min(n);if start>=end{continue}
 let mut last=end;while last>start&&!text.is_char_boundary(last){last-=1}
 if start<last && text.is_char_boundary(start){data[start..last].copy_from_slice(&text.as_bytes()[start..last])}
 }
 Ok(String::from_utf8(data)?)
 }
}

#[derive(Default)]
pub struct Marks{
 pub faces:Vec<(usize,usize,u8)>, pub notes:Vec<(usize,usize,String)>,
 pub pictures:Vec<(usize,String)>,pub breaks:Vec<usize>,pub scenes:Vec<usize>,
}
fn markup(raw:&str,file:&str)->Marks{
 let mut m=Marks::default();let (mut pos,mut gap,mut inside,mut skip)=(0usize,false,false,false);
 let (mut bold,mut italic)=(0usize,0usize);let mut link=None;
 for piece in raw.split('<').skip(1){
 let Some((t,tail))=piece.split_once('>')else{continue};let n=tag(t);let start=!t.starts_with('/');
 let inc=|k:&mut usize|if !start{*k=k.saturating_sub(1)}else if !t.ends_with('/'){*k+=1};
 match n{
 "body"=>inside=start,"style"|"script"|"svg"=>skip=start&&!t.ends_with('/'),
 "b"|"strong"=>inc(&mut bold),"i"|"em"=>inc(&mut italic),
 "a" if start=>link=attr(t,"href").filter(|h|h.contains('#')&&!h.contains(':')&&h.len()<512).map(|h|(pos,h)),
 "a"=>if let Some((a,h))=link.take(){if pos>a&&m.notes.len()<2048{m.notes.push((a,pos,h))}},
 "img"|"image" if inside && start && m.pictures.len()<32=>if let Some(a)=attr(t,"src").or_else(||attr(t,"xlink:href")).or_else(||attr(t,"href")){m.pictures.push((pos,resolve(file,&a)))},
 "hr"=>{gap=pos>0;m.scenes.push(pos)},
 "p"|"div"|"blockquote"|"br"|"li"|"section"|"h1"|"h2"|"h3"|"h4"|"tr"|"pre"=>gap=pos>0,_=>{}}
 if !inside||skip{continue}
 let from=pos;
 for (i,chunk)in tail.split("&shy;").enumerate(){
 if i>0{m.breaks.push(pos)}
 for ch in decode(chunk).chars(){if ch.is_whitespace(){gap=pos>0;continue}
 if gap{pos+=1;gap=false}pos+=ch.len_utf8();
 }}
 let style=u8::from(italic>0)+2*u8::from(bold>0);
 if style>0&&pos>from&&m.faces.len()<50000{m.faces.push((from,pos,style))}
 }
 m
}
impl Epub{
 pub fn decorated(&mut self,i:usize)->Res<(String,bool,Marks)>{
 let file=&self.files[i];let raw=self.z.text(file)?;
 let (text,explicit)=parse_body(&raw);
 let first=text.lines().next().unwrap_or("");
 let heading=!first.is_empty() && first.chars().count()<=90 && (first.eq_ignore_ascii_case(&self.names[i])||explicit);
 if heading&&self.names[i]==format!("Section {}",i+1){self.names[i]=first.to_owned()}
 let m=if raw.contains("<i")||raw.contains("<em")||raw.contains("<strong")||raw.contains("<b>")||raw.contains("<b ")||raw.contains("<a ")||raw.contains("<hr")||raw.contains("&shy;")||raw.contains('\u{ad}'){
 markup(&raw.replace('\u{ad}',"&shy;").replace("&#173;","&shy;"),file)
 }else{Marks::default()};
 Ok((text,heading,m))
 }
 pub fn popup(&mut self,i:usize,href:&str)->Option<String>{
 let (file,id)=href.split_once('#')?;if id.is_empty(){return None}
 let file=if file.is_empty(){self.files[i].clone()}else{resolve(&self.files[i],file)};
 let raw=self.z.text(&file).ok()?;
 for (a,_) in raw.match_indices('<'){
 let (t,body)=raw[a+1..].split_once('>')?;
 if attr(t,"id").as_deref()==Some(id){
 let end=format!("</{}>",tag(t));let note=body.split(&end).next()?.split("</p>").next()?;
 let text=parse_body(&format!("<body>{note}</body>")).0;
 return (!text.is_empty()).then(||text.chars().take(1300).collect())
 }}
 None
 }
}
#[test]fn spans(){
 let m=markup("<body><p>A <i>brave</i> <b>girl</b>.<a href='#n1'>1</a></p><p>auto&shy;matic</p></body>","a.htm");
 assert_eq!(m.faces,vec![(1,7,1),(7,12,2)]);assert_eq!(m.notes[0].0,13);assert_eq!(m.breaks[0],19);
}
