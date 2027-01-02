use super::*;
const KINDS:[&str;5]=["Character","Place","Relationship","Note","Highlight"];
pub(crate) fn visible(db:&Value,v:&Value,k:&str,at:Point,recap:bool)->bool{
 let owner=strv(v,"book");
 series::before(db,owner,k)||(!recap&&owner==k&&(num(v,"sec"),num(v,"pos").max(num(v,"end")))<=at)
}
fn matches_name(v:&Value,w:&str)->bool{
 let w=w.to_lowercase();
 strv(v,"name").split(|c:char|!c.is_alphanumeric()&&c!='\'').any(|s|s.to_lowercase()==w)
}
pub(super) fn add(db:&mut Value,b:&Book,at:Point,end:usize,kind:&str,name:&str,body:&str,photo:&str)->Res<()>{
 if db["notes"].is_null(){db["notes"]=json!([])}
 let a=db["notes"].as_array_mut().ok_or("Invalid notes")?;
 a.push(json!({"book":key(b),"title":b.title,"sec":at.0,"pos":at.1,"end":end,"kind":kind,"name":name,"text":body,"photo":photo}));
 write(db)
}
pub fn marks(db:&Value,b:&Book)->Vec<(usize,usize,usize)>{
 array(&db["notes"]).iter().filter(|v|strv(v,"book")==key(b)&&strv(v,"kind")=="Highlight").map(|v|(num(v,"sec"),num(v,"pos"),num(v,"end"))).collect()
}
pub(super) fn create(d:&Display,f:&Fonts,dark:bool,db:&mut Value,b:&Book,at:Point,preset:&str)->Res<()>{
 let rows=KINDS[..4].iter().zip(["Who is this person?","A city, region or landmark","How two people are connected","An idea to remember"]).map(|(a,b)|(a.to_string(),b.into())).collect();
 let n=choose(d,f,dark,"New entry","Saved at this point in the book",&rows,"")?;
 if n<10{return Ok(())}
 let kind=KINDS[n-10];
 let Some(name)=input(d,f,dark,kind,"Name or short title",&preset.chars().take(74).collect::<String>(),74)?else{return Ok(())};if name.is_empty(){return Ok(())}
 let Some(body)=input(d,f,dark,"Details",&name,"",420)?else{return Ok(())};
 add(db,b,at,at.1,kind,&name,&body,"")
}
pub(super) fn browse(d:&Display,f:&Fonts,dark:bool,db:&mut Value,b:&Book,at:Point,recap:bool,term:Option<&str>)->Res<()>{
 loop{
 let ids:Vec<_>=array(&db["notes"]).iter().enumerate().rev().filter(|(_,v)|visible(db,v,key(b),at,recap)&&term.is_none_or(|t|matches_name(v,t))).map(|(i,_)|i).collect();
 let rows=ids.iter().map(|&i|{
 let v=&db["notes"][i];let kind=strv(v,"kind");
 (if kind=="Highlight"{strv(v,"text")}else{strv(v,"name")}.to_string(),format!("{}   ·   {}   ·   Section {}",kind,strv(v,"title"),num(v,"sec")+1))
 }).collect();
 let n=choose(d,f,dark,if recap{"Previously read"}else{term.unwrap_or("Journal")},if recap{"Earlier volumes only  ·  Set book numbers in Book tools"}else{"This page and earlier entries in reading order"},&rows,if recap{""}else{"+ New"})?;
 if n==0{return Ok(())}
 if n==1{create(d,f,dark,db,b,at,term.unwrap_or(""))?;continue}
 let i=ids[n-10];let mut part=0usize;
 loop{
 let v=&db["notes"][i];let kind=strv(v,"kind");let name=strv(v,"name");let photo=strv(v,"photo");
 let mut s=Sheet::new(f,kind);
 s.label(&format!("{}  ·  Section {}",strv(v,"title"),num(v,"sec")+1),270);
 center(&mut s.c,reader::serif().unwrap_or(&f.bold),name,52.,54,373,1128,0);
 let show_photo=!photo.is_empty()&&pictures::custom(&mut s.c,r(456,414,324,310),photo,dark,false);
 let face=reader::serif().unwrap_or(&f.regular);
 let lines=ui::wrap(face,43.,strv(v,"text"),1080,256);
 let per=if show_photo{8}else{13};
 part=part.min(lines.len().saturating_sub(1)/per);
 for(j,line)in lines.iter().skip(part*per).take(per).enumerate(){
 s.c.text(face,43.,78,(if show_photo{794}else{494})+59*j as i32,12,line);
 }
 if part>0{s.btn(r(52,1280,548,104),"‹  Previous",6,false)}
 if (part+1)*per<lines.len(){s.btn(r(635,1280,548,104),"More  ›",7,false)}
 if show_photo{s.h.push((r(456,414,324,310),Hit::Row(4)))}
 s.btn(r(52,1416,345,116),"Remove",1,false);
 if kind!="Highlight"{
 if !recap{s.btn(r(420,1416,353,116),if key(b)==strv(v,"book")&&location(v)==at{"Edit"}else{"Add update"},2,false);}
 s.btn(r(795,1416,389,116),"Photo",3,true)
 }
 else{s.btn(r(420,1416,764,116),if v["sleep"]==true{"Remove from sleep"}else{"Use on lock screen"},5,true)}
 match s.pick(d,dark)?{
 6=>part-=1,7=>part+=1,
 1=>if message(d,f,dark,"Remove entry","Remove this entry from your journal and any lock screen rotation?","Remove entry")?{
 db["notes"].as_array_mut().unwrap().remove(i);write(db)?;break},
 2=>{
 // A new fact learned later must not be exposed earlier when revisiting.
 let same=key(b)==strv(v,"book")&&location(v)==at;let Some(t)=input(d,f,dark,if same{"Edit details"}else{"Add update"},name,if same{strv(v,"text")}else{""},420)?else{continue};if t.is_empty(){continue}
 if key(b)==strv(v,"book")&&location(v)==at{db["notes"][i]["text"]=json!(t);write(db)?}
 else if !recap{let copy=v.clone();add(db,b,at,at.1,strv(&copy,"kind"),strv(&copy,"name"),&t,strv(&copy,"photo"))?;break}
 else{db["notes"][i]["text"]=json!(t);write(db)?}
 },
 3=>if let Some(pic)=pictures::select(d,f,dark)?{db["notes"][i]["photo"]=json!(pic);write(db)?},
 4=>{let mut full=Sheet::new(f,name);pictures::custom(&mut full.c,r(60,215,1116,1390),photo,dark,false);full.pick(d,dark)?;},
 5=>{if message(d,f,dark,"Sleep quotes","Your chosen highlights will be visible to anyone who sees this Kindle while it sleeps.",if v["sleep"]==true{"Stop showing this quote"}else{"Show this quote"})?{
 let on=v["sleep"]!=true;db["notes"][i]["sleep"]=json!(on);if on{db["sleep"]=json!("Quotes")}write(db)?;
 message(d,f,dark,"Sleep quotes",if on{"Added to rotation. Sleep screen set to Quotes."}else{"Removed from rotation."},"Done")?;
 }},
 _=>break
 }
 }
 }
}
pub fn word(d:&Display,f:&Fonts,dark:bool,db:&mut Value,b:&Book,at:Point,end:usize,page_end:usize,book:&mut epub::Epub,text:&str)->Res<()>{
 let through=(at.0,page_end);
 let first=text.split_whitespace().next().unwrap_or("").trim_matches(|c:char|!c.is_alphanumeric());
 let count=array(&db["notes"]).iter().filter(|v|visible(db,v,key(b),through,false)&&matches_name(v,first)).count();
 let rows=vec![("Look up".into(),format!("Search all offline dictionaries for “{first}”")),
 ("Highlight".into(),text.chars().take(90).collect()),
 (format!("Journal  ·  {count}"),"Matching characters, places and notes".into()),
 ("New entry".into(),"Save a character, relationship, place or note".into()),
 ("Story Memory".into(),"Profile, timeline, aliases and connections".into()),
 ("Recall mentions".into(),format!("First and recent appearances of {first}"))];
 match choose(d,f,dark,first,"Hold a word and drag to select a longer passage",&rows,"")?{
 10=>lexicon::lookup(d,f,dark,first)?,
 11=>{add(db,b,at,end,"Highlight","Saved passage",text,"")?;},
 12=>browse(d,f,dark,db,b,through,false,Some(first))?,
 13=>create(d,f,dark,db,b,at,first)?,
 14=>story::profile(d,f,dark,db,b,through,book,first)?,15=>recall::name(d,f,dark,db,b,through,book,first)?,_=>{}
 }Ok(())
}
pub(super) fn hub()->Rows{vec![
 ("Story Memory".into(),"Character profiles, connections and timeline".into()),
 ("Catch me up".into(),"Earlier passages, names and notes before this page".into()),
 ("Journal & highlights".into(),"Your characters, places, relationships and passages".into()),
 ("Previously read".into(),"Revisit notes from earlier books in this series".into()),
 ("Dictionaries".into(),"Look up a word across your offline dictionaries".into()),
 ("Illustrations".into(),"See images from this section first, then the book".into()),
 ("Series & reading order".into(),"Set this book’s series and number".into()),
 ("Sleep & artwork".into(),"Choose a wallpaper or rotate saved quotes".into()),
 ("Tap a word".into(),"Pick a name or word without a long press".into())]}
pub fn open(d:&Display,f:&Fonts,dark:bool,db:&mut Value,b:&Book,at:Point,start:Point,book:&mut epub::Epub)->Res<bool>{
 loop{
 let rows=hub();
 match choose(d,f,dark,"Companion","Hold a word on the page for lookup and highlights",&rows,"+ New")?{
 1=>create(d,f,dark,db,b,at,"")?,
 10=>story::cast(d,f,dark,db,b,at,book)?,
 11=>recall::show(d,f,dark,db,b,start,book,0,false)?,
 n@(12|13)=>browse(d,f,dark,db,b,at,n==13,None)?,
 14=>if let Some(w)=input(d,f,dark,"Look up","Enter a word","",80)?{if !w.is_empty(){lexicon::lookup(d,f,dark,&w)?}},
 15=>pictures::gallery(d,f,dark,db,book,at.0)?,
 16=>series::assign(d,f,dark,db,b,"")?,
 17=>pictures::configure(d,f,dark,db,Some(b))?,
 18=>return Ok(true),_=>return Ok(false)
 }
 }
}
#[test]fn spoiler_boundary(){
 let db=json!({"series":{"a":{"name":"Bay","number":"1"},"b":{"name":"Bay","number":"1.5"},"c":{"name":"Bay","number":"2"}}});
 let v=json!({"book":"b","sec":3,"pos":52,"name":"Mara West"});
 assert!(!visible(&db,&json!({"book":"b","sec":3,"pos":46,"end":55}),"b",(3,52),false));
 assert!(matches_name(&v,"mara"));assert!(!visible(&db,&v,"b",(3,51),false));assert!(visible(&db,&v,"b",(3,52),false));
 assert!(!visible(&db,&v,"a",(5,80),false));assert!(visible(&db,&v,"c",(0,0),true));
 assert!(!visible(&db,&v,"b",(5,80),true));assert!(!visible(&db,&v,"x",(4,55),false));
}
#[test]
fn persistent_journal()->Res<()>{
 let dir=std::env::temp_dir().join(format!("margin-roundtrip-{}",std::process::id()));
 fs::create_dir(&dir)?;
 // Child process isolates the app's relative storage paths from parallel tests.
 let child=std::process::Command::new(std::env::current_exe()?).current_dir(&dir).env("MARGIN_TEST_STORE","1").args(["--exact","companion::journal::tests_in_temporary_store"]).output()?;
 assert!(child.status.success(),"{}",String::from_utf8_lossy(&child.stdout));
 assert!(dir.join("companion.json").is_file());
 fs::remove_dir_all(dir)?;Ok(())
}
#[test]
fn tests_in_temporary_store()->Res<()>{
 if std::env::var_os("MARGIN_TEST_STORE").is_none()||!std::env::current_dir()?.file_name().unwrap().to_string_lossy().starts_with("margin-roundtrip-"){return Ok(())}
 let mut db=read()?;
 let b=shelf::book("Island.epub".into());
 add(&mut db,&b,(1,10),25,"Highlight","Saved passage","The red parcel.","")?;
 let mut reread=read()?;
 assert_eq!(marks(&reread,&b),vec![(1,10,25)]);
 assert!(sleep_image(0).is_none());
 reread["sleep"]=json!("Quotes");write(&reread)?;
 assert!(sleep_image(0).is_none());
 reread["notes"][0]["sleep"]=json!(true);write(&reread)?;
 assert_eq!(sleep_image(0).unwrap().len(),1236*1648);
 add(&mut reread,&b,(1,20),33,"Highlight","Saved passage","The old shop.","")?;
 reread["notes"][1]["sleep"]=json!(true);write(&reread)?;
 assert_ne!(sleep_image(0),sleep_image(1));assert_eq!(sleep_image(0),sleep_image(2));
 assert!(!Path::new("preferences.json").exists());Ok(())
}
