use super::*;
fn safe(name:&str)->bool{
 let p=Path::new(name);p.file_name()==Some(p.as_os_str())&&!name.starts_with('.')&&matches!(name.to_lowercase().rsplit('.').next(),Some("jpg"|"jpeg"|"png"))
}
fn files()->Vec<String>{
 let mut v:Vec<_>=fs::read_dir("artwork").into_iter().flatten().flatten().filter_map(|e|e.file_name().into_string().ok()).filter(|n|safe(n)).take(500).collect();v.sort();v
}
fn mostly_white(px:&[u8])->bool{!px.is_empty()&&px.iter().step_by(11).filter(|&&p|p>224).count()*100>=px.len().div_ceil(11)*65}
fn draw(c:&mut Canvas,a:Rect,raw:&[u8],dark:bool,adaptive:bool)->bool{
 let Ok((w,h,px))=art::gray(raw,a.w as u16,a.h as u16)else{return false};
 let invert=dark&&!(adaptive&&mostly_white(&px));
 let scale=(a.w as f64/w as f64).min(a.h as f64/h as f64);
 let dw=((w as f64*scale)as i32).clamp(1,a.w);let dh=((h as f64*scale)as i32).clamp(1,a.h);
 for y in 0..dh{
 let row=((a.y+(a.h-dh)/2+y)as usize)*c.w+(a.x+(a.w-dw)/2)as usize;
 for x in 0..dw{
 let v=px[y as usize*h/dh as usize*w+x as usize*w/dw as usize];
 c.px[row+x as usize]=if invert{255-v}else{v};
 }}true
}
pub(super) fn custom(c:&mut Canvas,a:Rect,name:&str,dark:bool,adaptive:bool)->bool{
 if !safe(name){return false}
 let path=Path::new("artwork").join(name);
 if !fs::symlink_metadata(&path).is_ok_and(|m|m.is_file()&&m.len()<=12_000_000){return false}
 fs::read(path).is_ok_and(|bytes|draw(c,a,&bytes,dark,adaptive))
}
pub(super)fn select(d:&Display,f:&Fonts,dark:bool)->Res<Option<String>>{
 let names=files();
 let rows=names.iter().map(|n|(n.clone(),"View image".into())).collect();
 loop{
 let i=choose(d,f,dark,"Artwork","Copy JPG or PNG files into extensions/margin/artwork",&rows,"None")?;
 if i==0{return Ok(None)}if i==1{return Ok(Some(String::new()))}
 let name=&names[i-10];
 let mut s=Sheet::new(f,"Preview");
 if custom(&mut s.c,r(54,218,1128,1154),name,dark,false){s.btn(r(53,1440,1130,124),"Choose image",1,true)}
 else{s.label("Could not open this image.",816)}
 if s.pick(d,dark)?==1{return Ok(Some(name.clone()))}
 }
}
pub(super)fn assign(d:&Display,f:&Fonts,dark:bool,db:&mut Value,b:&Book)->Res<()>{
 let k=key(b);
 loop{
 let list=array(&db["covers"][k]);
 let rows=list.iter().map(|n|(n.as_str().unwrap_or("").into(),"Tap to remove from rotation".into())).collect();
 let i=choose(d,f,dark,"Book covers","Adding art enables sleep covers for the current book.",&rows,"+ Add")?;
 if i==0{return Ok(())}
 let mut v=list.to_vec();
 if i==1{
 let Some(n)=select(d,f,dark)?else{continue};
 if n.is_empty(){continue}
 if !v.contains(&json!(n)){v.push(json!(n))}
 db["sleep"]=json!("Covers");
 }else if message(d,f,dark,"Remove cover","Keep the image file and remove it from this book’s rotation?","Remove cover")?{v.remove(i-10);}
 db["covers"][k]=json!(v);write(db)?;
 }
}
pub(super)fn gallery(d:&Display,f:&Fonts,dark:bool,db:&mut Value,book:&mut epub::Epub,sec:usize)->Res<()>{
 let images=book.images(sec);let mut i=0;
 if images.is_empty(){message(d,f,dark,"Illustrations","This EPUB has no supported illustrations.","Done")?;return Ok(())}
 loop{
 let mut s=Sheet::new(f,"Illustrations");
 let auto=db["originals"]!=true;
 s.btn(r(964,38,225,104),if auto{"Adaptive"}else{"Original"},1,auto);
 if !book.image(&images[i]).is_ok_and(|v|draw(&mut s.c,r(44,217,1148,1160),&v,dark,auto)){s.label("Image unavailable",815)}
 s.label(if auto{"Night mode inverts mostly white pages."}else{"Keep original image tones in night mode."},1430);
 if i>0{s.btn(r(52,1480,312,111),"‹  Previous",2,false)}
 if i+1<images.len(){s.btn(r(872,1480,312,111),"Next  ›",3,true)}
 s.label(&format!("{} / {}",i+1,images.len()),1548);
 match s.pick(d,dark)?{1=>{db["originals"]=json!(auto);write(db)?},2=>i-=1,3=>i+=1,_=>return Ok(())}
 }
}
pub(super) fn quote(f:&Fonts,v:&Value)->Vec<u8>{
 let mut c=Canvas::new(1236,1648);
 let face=reader::serif().unwrap_or(&f.regular);
 let rows=ui::wrap(face,59.,strv(v,"text"),950,13);
 let y=794-rows.len()as i32*39;
 center(&mut c,face,"“",166.,80,y-52,1076,20);
 for(i,l)in rows.iter().enumerate(){center(&mut c,face,l,59.,102,y+78*i as i32,1032,0)}
 let bottom=y+rows.len()as i32*78;
 c.fill(r(536,bottom+22,164,5),20);
 center(&mut c,&f.bold,strv(v,"title"),34.,95,bottom+111,1046,50);
 center(&mut c,face,"Margin",45.,120,1544,996,85);c.px
}
pub fn sleep_image(index:usize)->Option<Vec<u8>>{
 let db=read().ok()?;let p=json_file("preferences.json");
 let k=p["recent"][0].as_str().unwrap_or("");
 let mut c=Canvas::new(1236,1648);
 match strv(&db,"sleep"){
 "Quotes"=>{
 let quotes:Vec<_>=array(&db["notes"]).iter().filter(|v|v["sleep"]==true&&v["kind"]=="Highlight").collect();
 let v=quotes.get(index%quotes.len().max(1))?;
 Some(quote(&load_fonts().ok()?,v))
 },
 "Covers"=>{
 let list=array(&db["covers"][k]);let a=r(0,0,1236,1648);
 if list.get(index%list.len().max(1)).and_then(Value::as_str).is_some_and(|n|custom(&mut c,a,n,false,false)){return Some(c.px)}
 let b=shelf::book(k.into());let cover=fs::read(format!("covers/{}.png",id(&b))).ok()?;
 draw(&mut c,a,&cover,false,false).then_some(c.px)
 },
 "Artwork"=>custom(&mut c,r(0,0,1236,1648),strv(&db,"wall"),false,false).then_some(c.px),
 _=>None
 }
}
pub fn settings(d:&Display,f:&Fonts,dark:bool)->Res<()>{configure(d,f,dark,&mut read()?,None)}
pub(super)fn configure(d:&Display,f:&Fonts,dark:bool,db:&mut Value,b:Option<&Book>)->Res<()>{
 if portable::enabled(){message(d,f,dark,"Margin Test","Sleep artwork is off in the display test.","Done")?;return Ok(())}
 loop{
 let current=match strv(db,"sleep"){""=>"Landscape",s=>s};
 let mut rows:Rows=vec![("Landscape".into(),"Show the original Margin mountain scene".into()),("Covers".into(),"Rotate the last book’s covers on each sleep".into()),("Quotes".into(),"Only highlights you choose for public display".into()),("Artwork".into(),"Pick an image from your artwork folder".into()),("Illustrations at night".into(),if db["originals"]==true{"Original tones".into()}else{"Adaptive  ·  invert mostly white images".into()})];
 if b.is_some(){rows.push(("This book’s covers".into(),"Add or remove images from rotation".into()))}
 let n=choose(d,f,dark,"Sleep & artwork",&format!("Sleep screen   ·   {current}"),&rows,"")?;
 match n{
 10|11=>db["sleep"]=json!(rows[n-10].0),
 12=>{
 if !array(&db["notes"]).iter().any(|v|v["sleep"]==true){message(d,f,dark,"Choose a quote","In a book, hold and drag over a passage. Select Highlight. Open Companion → Journal & highlights, choose the passage, then Use on lock screen.","Done")?;continue}
 db["sleep"]=json!("Quotes")
 },
 13=>{let Some(n)=select(d,f,dark)?else{continue};if n.is_empty(){continue}db["wall"]=json!(n);db["sleep"]=json!("Artwork")},
 14=>db["originals"]=json!(db["originals"]!=true),
 15=>assign(d,f,dark,db,b.unwrap())?,_=>return Ok(())
 }write(db)?
 }
}
#[test]fn images(){
 assert!(mostly_white(&[245;100]));assert!(!mostly_white(&[133;100]));assert!(!safe("../private.png"));assert!(safe("sky.png"));
}
#[test]fn adaptive_illustration(){
 let mut white=vec![];
 {let mut enc=png::Encoder::new(&mut white,5,5);enc.set_color(png::ColorType::Grayscale);enc.set_depth(png::BitDepth::Eight);
 let mut w=enc.write_header().unwrap();let mut pixels=[255;25];pixels[12]=0;w.write_image_data(&pixels).unwrap();}
 let mut c=Canvas::new(5,5);
 for (night,auto,first)in [(true,true,0),(true,false,255),(false,true,255)]{
 assert!(draw(&mut c,r(0,0,5,5),&white,night,auto));
 if night{c.px.iter_mut().for_each(|v|*v=255-*v)}
 assert_eq!(c.px[0],first);assert_eq!(c.px[12],255-first);
 }
}
