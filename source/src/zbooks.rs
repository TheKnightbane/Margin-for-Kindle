use super::*;
#[derive(Default)]
struct Screen{
 keep:bool,art:art::Previews,zoom:Option<usize>,
 lang:usize, heading:String,
 session:direct::Session,email:String,password:String,upper:bool,symbols:bool,
 addr:String,code:String,q:String,tab:usize,rows:Vec<Value>,offset:usize,msg:String
}
pub(super) fn query(s:&str)->String{
 s.bytes().map(|b|if b.is_ascii_alphanumeric(){(b as char).to_string()}else{format!("%{b:02X}")}).collect()
}
fn path(root:&Path,item:&Value)->Res<PathBuf>{
 let id=item["id"].as_str().ok_or("Missing ID")?;
 if id.len()!=32||!id.bytes().all(|b|b.is_ascii_hexdigit()){return Err("Invalid book ID".into())}
 Ok(root.join(format!("z-{id}.epub")))
}
fn json(s:&Screen,uri:&str)->Res<Value>{
 let mut body=Vec::new();
 calibre::transfer(&s.addr,uri,200000,&mut body,Some(&s.code))?;
 Ok(serde_json::from_slice(&body)?)
}
#[cfg(test)]
fn fetch(s:&Screen,i:usize,root:&Path,p:&mut Value)->Res<()>{
 fetch_checked(s,i,root,p,&mut |_|Ok(false))
}
fn fetch_checked(s:&Screen,i:usize,root:&Path,p:&mut Value,ask:&mut dyn FnMut(&str)->Res<bool>)->Res<()>{
 let book=&s.rows[i];let file=path(root,book)?;
 if s.code.is_empty(){direct::fetch(&s.session,book,&file,ask)?}else{calibre::receive(&s.addr,&format!("/margin/book/{}",book["id"].as_str().unwrap()),Some(&s.code),&file)?;}
 if !cfg!(test){s.art.keep(&shelf::book(file.clone()),book["id"].as_str().unwrap_or(""))}
 p["downloads"][file.to_string_lossy().as_ref()]=json!({"title":book["title"],"author":book["author"]});
 Ok(())
}
fn key(c:&mut Canvas,f:&Fonts,h:&mut Vec<(Rect,Hit)>,a:Rect,t:&str,id:Hit,strong:bool){
 if matches!(id,Hit::Key(_))&&!strong{
 round(c,a,15,232);center(c,&f.bold,t,43.,a.x+3,a.y+a.h/2+15,a.w-6,0);
 }else{design::control(c,f,a,t,36.,strong)}
 h.push((a,id))
}
impl Screen{
 fn preview(&self,c:&mut Canvas,f:&Fonts,i:usize)->Vec<(Rect,Hit)>{
 let b=&self.rows[i];let mut h=Vec::new();let face=reader::serif().unwrap_or(&f.bold);
 key(c,f,&mut h,r(52,42,278,110),"‹ Results",Hit::Back,false);
 center(c,face,"Preview",58.,343,119,550,0);
 let area=r(225,192,786,885);
 if !self.art.paint(c,area,b){round(c,area,23,232);center(c,face,if self.art.waiting(){"Loading cover…"}else{"Cover unavailable"},49.,225,656,786,55)}
 for(n,line)in ui::wrap(face,54.,b["title"].as_str().unwrap_or(""),1110,2).iter().enumerate(){center(c,face,line,54.,52,1161+n as i32*66,1132,0)}
 center(c,&f.regular,b["author"].as_str().unwrap_or(""),39.,52,1310,1132,42);
 center(c,&f.regular,"EPUB   ·   Download only if authorized",31.,52,1395,1132,64);
 let saved=path(Path::new("/mnt/us/Books/Margin"),b).is_ok_and(|p|p.exists());
 key(c,f,&mut h,r(52,1450,1132,138),if saved{"Saved"}else if b["blocked"]==true{"Unavailable"}else if self.session.active()||!self.code.is_empty(){"Get EPUB"}else{"Sign in"},Hit::Book(i),!saved);h
 }
 fn paint(&self,c:&mut Canvas,f:&Fonts)->Vec<(Rect,Hit)>{
 c.px.fill(255);
 if self.tab>=4{return self.login_screen(c,f)}
 if let Some(i)=self.zoom{return self.preview(c,f,i)}
 let mut h=vec![];
 let mut button=|c:&mut Canvas,a,t:&str,id,on|if t.is_empty(){h.push((a,id))}else{key(c,f,&mut h,a,t,id,on)};
 button(c,r(48,40,230,108),"‹ Home",Hit::Back,false);
 center(c,reader::serif().unwrap_or(&f.bold),"Z-Library",59.,285,96,666,0);
 center(c,&f.regular,"EPUB catalog",30.,285,151,666,50);
 button(c,r(948,40,240,108),if self.tab<2||!self.code.is_empty(){"Direct"}else if self.session.active(){"Sign out"}else{"Sign in"},if self.tab<2||!self.code.is_empty(){Hit::Row(1)}else{Hit::Row(5)},false);
 design::divider(c,190);
 if self.tab<3{
 let (title,line)=match self.tab{
 0=>("Connect your Mac","Run Start Margin.command, then enter the address."),
 1=>("Pair this Kindle","Enter the 8-digit code shown on your Mac."),
 2 if self.session.active()=>("Find a book","z-library.sk   ·   Signed in   ·   EPUB"),
 2 if self.code.is_empty()=>("Find a book","z-library.sk   ·   Guest search   ·   EPUB"),
 _=>("Find an EPUB","Search by title or author. Use books you have rights to.")};
 if self.tab==2&&self.code.is_empty(){
 for (i,(label,x,w)) in [("Popular",52,228),("Recommended",292,364),("Favorites",668,243),("Booklists",923,261)].iter().enumerate(){
 button(c,r(*x,235,*w,116),label,Hit::Row(i+6),false);
 }
 let lang=["Any language","English","Spanish","French","German","Italian","Portuguese"][self.lang];
 button(c,r(52,370,582,90),&format!("{lang}  ›"),Hit::Row(11),false);
 center(c,&f.bold,if self.session.active(){"Signed in   ·   EPUB"}else{"Guest   ·   EPUB"},34.,644,429,540,30);
 }else{
 center(c,reader::serif().unwrap_or(&f.bold),title,64.,46,324,1144,0);
 center(c,&f.regular,line,35.,38,404,1160,48);}
 let text=match self.tab{0=>self.addr.clone(),1=>"•".repeat(self.code.len()),_=>self.q.clone()};
 round(c,r(52,480,1132,155),26,35);round(c,r(55,483,1126,149),23,249);
 if text.is_empty()&&self.tab==2{design::icon(c,design::Icon::Search,97,526,40)}
 if text.is_empty(){center(c,&f.regular,["IPv4 address and port","Pairing code","Title or author"][self.tab],40.,66,574,1104,100)}
 center(c,&f.regular,&ui::fit(&f.regular,46.,&text,1050),46.,66,577,1104,0);
 if self.msg.is_empty()&&self.tab==2&&self.code.is_empty(){center(c,&f.regular,if self.session.active(){"Sign out here to remove your session."}else{"Sign in for Favorites, Booklists and downloads."},32.,45,708,1140,55)}else if self.msg.is_empty(){for i in 0..3{round(c,r(462+i*108,690,96,10),5,if i<=self.tab as i32{22}else{193})}}else{center(c,&f.bold,&self.msg,32.,45,708,1140,0);}
 let rows:&[&str]=if self.tab==2{&["1234567890","qwertyuiop","asdfghjkl","zxcvbnm"]}else{&["123","456","789",".0:"]};
 for (j,row)in rows.iter().enumerate(){
 let w=if self.tab==2{114}else{380};
 let x=(1236-w*row.len()as i32)/2;
 for(i,ch)in row.chars().enumerate(){
 if self.tab==1&&!ch.is_ascii_digit(){continue}
 button(c,r(x+i as i32*w+5,765+j as i32*138,w-10,122),&ch.to_string(),Hit::Key(ch),false);
 }}
 button(c,r(52,1330,330,110),"Clear",Hit::Row(2),false);
 if self.tab==2{button(c,r(396,1330,441,110),"Space",Hit::Key(' '),false)}
 button(c,r(851,1330,333,110),"Delete",Hit::Delete,false);
 if self.tab==2&&self.code.is_empty(){
 if self.session.active(){button(c,r(52,1460,1132,138),"Search",Hit::Enter,true)}else{
 button(c,r(52,1460,576,138),"Search",Hit::Enter,true);
 button(c,r(646,1460,260,138),"Use Mac",Hit::Row(1),false);
 button(c,r(923,1460,261,138),"Browser",Hit::Row(4),false);}
 }else{button(c,r(52,1460,1132,138),["Continue","Pair","Search"][self.tab],Hit::Enter,true);}
 }else{
 button(c,r(52,242,if self.code.is_empty()&&!self.session.active(){780}else{1132},126),&format!("‹ Search   ·   {}",ui::fit(&f.bold,38.,&self.heading,435)),Hit::Row(3),false);
 if self.code.is_empty()&&!self.session.active(){button(c,r(850,242,334,126),"Browser",Hit::Row(4),false)}
 center(c,&f.regular,&self.msg,34.,50,440,1136,30);
 for (i,b)in self.rows.iter().enumerate().skip(self.offset).take(5){
 let y=490+180*(i-self.offset)as i32;
 c.fill(r(52,y,1132,2),165);
 let face=reader::serif().unwrap_or(&f.bold);
 let a=r(54,y+15,106,148);
 if !self.art.paint(c,a,b){round(c,a,8,230);center(c,&f.bold,if b.get("list").is_some(){"List"}else{"EPUB"},25.,a.x,y+99,a.w,50)}
 if b.get("list").is_none(){button(c,r(52,y+3,835,173),"",Hit::Plus(i),false);}
 for (face,k,base,size)in [(face,"title",74,43.),(&f.regular,"author",128,33.)]{
 c.text(face,size,190,y+base,15,&ui::fit(face,size,b[k].as_str().unwrap_or(""),684));
 }
 let saved=path(Path::new("/mnt/us/Books/Margin"),b).is_ok_and(|p|p.exists());
 button(c,r(910,y+25,270,120),if b.get("list").is_some(){"Open"}else if saved{"Saved"}else if b["blocked"]==true{"Unavailable"}else if self.code.is_empty()&&!self.session.active(){"Sign in"}else{"Get"},Hit::Book(i),!saved);
 }
 if self.offset>0{button(c,r(52,1450,360,125),"Previous",Hit::Prev,false)}
 if self.offset+5<self.rows.len(){button(c,r(824,1450,360,125),"Next",Hit::Next,false)}
 center(c,&f.regular,&format!("{} results",self.rows.len()),34.,414,1525,408,20);
 }
 h
 }
 #[cfg(test)]
 fn act(&mut self,hit:Hit,p:&mut Value)->Res<()>{self.act_checked(hit,p,&mut |_|Ok(false))}
 fn act_checked(&mut self,hit:Hit,p:&mut Value,ask:&mut dyn FnMut(&str)->Res<bool>)->Res<()>{
 if self.tab>=4{return self.account(hit)}
 self.msg.clear();
 let input=match self.tab{0=>&mut self.addr,1=>&mut self.code,_=>&mut self.q};
 match hit{
 Hit::Key(ch) if input.len()<[21,8,60,60][self.tab]=>input.push(ch),
 Hit::Delete=>{input.pop();},Hit::Row(2)=>input.clear(),
 Hit::Row(1)=>{self.tab=if self.tab>=2&&self.code.is_empty(){0}else{2};self.code.clear();self.rows.clear();},
 Hit::Row(5)=>{self.rows.clear();self.offset=0;
 if self.session.active(){self.session.remember(false).map_err(|_|"Could not clear saved session.")?;self.keep=false;self.session=direct::Session::default();self.tab=2;self.q.clear();self.msg="Signed out on this Kindle.".into()}else{self.tab=2;direct::check_access()?;self.tab=4}},
 Hit::Row(3)=>{self.tab=2;self.q.clear()},
 Hit::Row(11)=>self.lang=(self.lang+1)%7,
 Hit::Row(mode @ 6..=9)=>{
 let rows=direct::browse(&self.session,mode,0)?;
 self.heading=["Popular","Recommended","Favorites","Booklists"][mode-6].into();
 self.rows=rows;self.tab=3;self.offset=0;
 self.msg=if self.rows.is_empty(){"Nothing here in this batch."}else if mode==9{"Open a list to see its EPUBs."}else{"EPUBs from the first page."}.into();
 },
 Hit::Enter if self.tab==0=>{
 if !self.addr.contains(':'){self.addr.push_str(":8765")}
 if self.addr.parse::<std::net::SocketAddrV4>().is_err(){return Err("Enter the Mac address and port".into())}self.tab=1;
 }
 Hit::Enter if self.tab==1=>{
 if json(self,"/margin/check")?["margin"]!=7{return Err("Check the companion version".into())}
 p["z_address"]=json!(&self.addr);save(p)?;self.tab=2;
 }
 Hit::Enter if self.tab==2=>{
 if self.q.trim().is_empty(){return Err("Enter a title or author".into())}
 if self.code.is_empty(){self.rows=direct::search(&self.session,self.q.trim(),self.lang)?}else{let data=json(self,&format!("/margin/search?q={}",query(self.q.trim())))?;
 self.rows=data.as_array().ok_or("Invalid search response")?.iter().take(50).filter(|b|path(Path::new("."),b).is_ok()).cloned().collect();}
 self.heading=self.q.clone();self.offset=0;self.tab=3;self.msg=if self.rows.is_empty(){"No matching EPUBs. Try another search."}else{"Tap a cover or title to preview."}.into();
 }
 Hit::Book(i) if self.rows[i].get("list").is_some()=>{
 let rows=direct::browse(&self.session,10,self.rows[i]["list"].as_u64().ok_or("Invalid list")?)?;
 self.heading=self.rows[i]["title"].as_str().unwrap_or("Booklist").into();
 self.rows=rows;self.offset=0;self.msg=if self.rows.is_empty(){"No EPUBs on this page."}else{"EPUBs from this list."}.into()
 },
 Hit::Book(i) if path(Path::new("/mnt/us/Books/Margin"),&self.rows[i]).is_ok_and(|p|p.exists())=>self.msg="Already in Home → Library.".into(),
 Hit::Book(_) if self.code.is_empty()&&!self.session.active()=>{self.tab=2;direct::check_access()?;self.tab=4},
 Hit::Book(i)=>{fetch_checked(self,i,Path::new("/mnt/us/Books/Margin"),p,ask)?;save(p)?;self.msg="Saved. Open Home → Library.".into()},
 Hit::Next=>self.offset+=5,Hit::Prev=>self.offset=self.offset.saturating_sub(5),_=>{}
 }
 Ok(())
 }
}
fn label(screen:&Screen,hit:&Hit)->&'static str{
 match hit{
 Hit::Row(5)=>"Sign-in check",
 Hit::Row(6)=>"Popular",Hit::Row(7)=>"Recommended",
 Hit::Row(8)=>"Favorites",Hit::Row(9)=>"Booklists",
 Hit::Enter=>match screen.tab{0=>"Connect",1=>"Pair",2=>"Search",4=>"Email",_=>"Sign-in"},
 Hit::Book(i) if screen.rows.get(*i).is_some_and(|b|b.get("list").is_some())=>"Open list",
 Hit::Book(_) if !screen.code.is_empty()=>"Mac transfer",
 Hit::Book(_) if !screen.session.active()=>"Sign-in check",
 Hit::Book(_)=>"Get",_=>"Margin"
 }
}
pub fn run(d:&Display,f:&Fonts,p:&mut Value,session:&mut direct::Session)->Res<bool>{
 let mut s=Screen{tab:2,session:std::mem::take(session),addr:p["z_address"].as_str().unwrap_or("").into(),..Default::default()};
 let mut c=Canvas::new(1236,1648);
 loop{
 if s.tab==3{s.art.load_visible(&s.rows,s.offset)}
 let h=s.paint(&mut c,f);d.show_all(&c)?;
 let hit=loop{
 let event=if s.tab==3&&s.art.waiting(){
 if s.art.receive(){
  s.paint(&mut c,f);
  if s.zoom.is_some(){d.show_all(&c)?}else{d.show(&c,&[r(52,496,120,890)])?}
  s.art.load_visible(&s.rows,s.offset);
 }
 if let Some(e)=d.poll_for_event()?{e}else{std::thread::sleep(std::time::Duration::from_millis(40));continue}
 }else{d.wait_for_event()?};
 match event{
 Event::ButtonRelease(e)=>if let Some(v)=ui::hit(&h,e.event_x.into(),e.event_y.into()){break v},
 Event::Expose(e) if e.count==0=>d.show_all(&c)?,Event::DestroyNotify(_)=>return Ok(true),_=>{}
 }};
 if let Hit::Plus(i)=hit{s.zoom=Some(i);continue}
 if hit==Hit::Back&&s.zoom.take().is_some(){continue}
 if matches!(hit,Hit::Book(_)){s.zoom=None}
 if hit==Hit::Back&&s.tab<4{*session=std::mem::take(&mut s.session);return Ok(false)}
 if hit==Hit::Row(4){
 match direct::browser(&s.q){Ok(())=>return Ok(true),Err(_)=>s.msg="Kindle browser unavailable.".into()}
 continue
 }
 if matches!(hit,Hit::Enter|Hit::Book(_)|Hit::Row(6..=9))||hit==Hit::Row(5)&&!s.session.active(){
 s.msg=if hit==Hit::Row(5){"Checking access without credentials…"}else{"Working…"}.into();s.paint(&mut c,f);d.show_all(&c)?;
 }
 let action=label(&s,&hit);
 let title=match &hit{Hit::Book(i)=>s.rows[*i]["title"].as_str().unwrap_or("").to_owned(),_=>String::new()};
 if let Err(e)=s.act_checked(hit,p,&mut |host|confirm_file(d,f,&title,host)){s.msg=ui::fit(&f.bold,34.,&format!("{action} · {e}"),1080)}
 }
}
#[test]fn validation(){
 assert!(path(Path::new("."),&json!({"id":"../file"})).is_err());
 assert_eq!(query("a & b"),"a%20%26%20b");
 let mut s=Screen::default();let mut p=json!({});
 for ch in "192.168.1.2".chars(){s.act(Hit::Key(ch),&mut p).unwrap()}
 s.act(Hit::Enter,&mut p).unwrap();assert_eq!(s.addr,"192.168.1.2:8765");
 let f=load_fonts().unwrap();let mut c=Canvas::new(1236,1648);
 s.rows=vec![json!({"title":"The North Passage","author":"Helena Lake"}), json!({"title":"High Tide","author":"E. Ellis"})];for tab in 0..6{s.tab=tab;s.paint(&mut c,&f);
 if let Ok(dir)=std::env::var("UI_OUT"){let mut bytes=b"P5\n1236 1648\n255\n".to_vec();bytes.extend_from_slice(&c.px);fs::write(format!("{dir}/Z{tab}.pgm"),bytes).unwrap()}}
}
#[test]fn companion(){
 if let Ok(addr)=std::env::var("MARGIN_TEST"){
 let mut s=Screen{addr,code:"12345678".into(),tab:2,q:"island".into(),..Default::default()};
 let mut p=json!({});assert_eq!(json(&s,"/margin/check").unwrap()["margin"],7);
 s.act(Hit::Enter,&mut p).unwrap();assert_eq!(s.rows.len(),1);
 let dir=std::env::temp_dir().join(format!("margin-{}",std::process::id()));
 fetch(&s,0,&dir,&mut p).unwrap();assert!(fetch(&s,0,&dir,&mut p).is_err());
 let book=path(&dir,&s.rows[0]).unwrap();assert_eq!(p["downloads"][book.to_string_lossy().as_ref()]["title"],"The Island");
 fs::remove_file(book).unwrap();fs::remove_dir(dir).unwrap();
 s.code="00000000".into();assert!(json(&s,"/margin/check").is_err());
 }
}
impl Screen{
 fn login_screen(&self,c:&mut Canvas,f:&Fonts)->Vec<(Rect,Hit)>{
  let mut h=Vec::new();
  let pass=self.tab==5;
  key(c,f,&mut h,r(48,40,230,108),"‹ Back",Hit::Back,false);
  center(c,reader::serif().unwrap_or(&f.bold),"Sign in",64.,284,119,668,0);
  design::divider(c,190);
  center(c,&f.bold,"https://z-library.sk",44.,44,288,1148,0);
  center(c,&f.regular,"Only continue if you trust this site.",36.,44,357,1148,38);
  key(c,f,&mut h,r(52,378,1132,83),if self.keep{"Stay signed in after restart   ·   On"}else{"Stay signed in after restart   ·   Off"},Hit::Row(60),self.keep);
  let label=if pass{"Password"}else{"Email address"};
  c.text(&f.bold,33.,58,492,20,label);
  round(c,r(52,520,1132,121),24,15);round(c,r(56,524,1124,113),20,245);
  let text=if pass{"•".repeat(self.password.len())}else{self.email.clone()};
  let mut shown=text.as_str();
  while ui::width(&f.regular,42.,shown)>1040{shown=&shown[shown.chars().next().unwrap().len_utf8()..]}
  c.text(&f.regular,42.,84,596,0,shown);
  center(c,&f.bold,&self.msg,32.,45,708,1140,0);
  let keys=if self.symbols{ui::SYMBOLS}else{ui::LETTERS};
  for (j,row) in keys.iter().enumerate(){
   let x=(1236-114*row.len() as i32)/2;
   for (i,mut ch) in row.chars().enumerate(){
    if self.upper{ch=ch.to_ascii_uppercase()}
    key(c,f,&mut h,r(x+114*i as i32+5,755+132*j as i32,104,118),&ch.to_string(),Hit::Key(ch),false)
   }
  }
  for (i,(t,hit)) in [(if self.symbols{"ABC"}else{"#+="},Hit::Symbols),("Shift",Hit::Shift),("@",Hit::Key('@')),(".",Hit::Key('.')),("Space",Hit::Key(' ')),("Delete",Hit::Delete)].iter().enumerate(){
   key(c,f,&mut h,r(53+i as i32*190,1290,180,118),t,hit.clone(),*hit==Hit::Shift&&self.upper);
  }
  key(c,f,&mut h,r(52,1460,1132,138),if pass{"Sign in to z-library.sk"}else{"Continue"},Hit::Enter,true);
  h
 }
 fn account(&mut self,hit:Hit)->Res<()>{
  self.msg.clear();
  let pass=self.tab==5;
  let field=if pass{&mut self.password}else{&mut self.email};
  match hit{
   Hit::Row(60)=>{self.keep=!self.keep;self.msg=if self.keep{"Anyone using this Kindle can access the account."}else{"Session ends when you exit Margin."}.into()},
   Hit::Key(ch) if field.len()<254=>{field.push(ch);self.upper=false},
   Hit::Delete=>{field.pop();},
   Hit::Shift=>{self.symbols=false;self.upper=!self.upper},
   Hit::Symbols=>{self.upper=false;self.symbols=!self.symbols},
   Hit::Back=>{self.password.clear();if !pass{self.email.clear()}self.tab=if pass{4}else{2};self.upper=false;self.symbols=false},
   Hit::Enter if !pass=>{
    if !self.email.split_once('@').is_some_and(|(a,b)|!a.is_empty()&&b.contains('.')&&!b.contains('@'))||self.email.contains(' '){return Err("Enter a valid email address.".into())}
    self.tab=5;self.upper=false;self.symbols=false
   },
   Hit::Enter=>{
    let result=direct::Session::login(&self.email,&self.password);
    self.password.clear();self.upper=false;self.symbols=false;
    if result.is_err(){self.email.clear();self.tab=2}self.session=result?;self.email.clear();self.tab=2;self.msg=if self.keep&&self.session.remember(true).is_err(){"Signed in until exit. Private storage unavailable."}else{"Signed in. Search by title or author."}.into()
   },_=>{}
  }Ok(())
 }
}
#[test]fn native_account(){
 if std::env::var_os("MARGIN_ACCOUNT_FIXTURE").is_none(){return}
 let mut s=Screen{tab:2,..Default::default()};let mut prefs=json!({});
 s.act(Hit::Row(5),&mut prefs).unwrap();assert_eq!(s.tab,4);
 for ch in "reader@example.invalid".chars(){s.act(Hit::Key(ch),&mut prefs).unwrap()}
 s.act(Hit::Enter,&mut prefs).unwrap();assert_eq!(s.tab,5);
 s.password="wrong".into();assert!(s.act(Hit::Enter,&mut prefs).is_err());assert!(s.password.is_empty()&&!s.session.active());
 assert_eq!(s.tab,2);s.act(Hit::Row(5),&mut prefs).unwrap();s.email="reader@example.invalid".into();s.act(Hit::Enter,&mut prefs).unwrap();s.password="Demo &+".into();s.act(Hit::Enter,&mut prefs).unwrap();
 assert!(s.session.active()&&s.password.is_empty()&&s.email.is_empty());
 for mode in 6..=9{
 s.act(Hit::Row(mode),&mut prefs).unwrap();assert_eq!(s.rows.len(),1);
 if mode==9{s.act(Hit::Book(0),&mut prefs).unwrap();assert_eq!(s.rows[0]["title"],"Tide")}
 s.act(Hit::Row(3),&mut prefs).unwrap();
 }
 s.act(Hit::Row(11),&mut prefs).unwrap();
 s.q="Sea & Sky".into();s.act(Hit::Enter,&mut prefs).unwrap();assert_eq!(s.rows.len(),1);
 let dir=PathBuf::from(std::env::var_os("MARGIN_ACCOUNT_FIXTURE").unwrap());
 fetch(&s,0,&dir,&mut prefs).unwrap();
 assert_eq!(fs::read(path(&dir,&s.rows[0]).unwrap()).unwrap(),fs::read("../demo1.epub").unwrap());
 s.act(Hit::Row(5),&mut prefs).unwrap();assert!(!s.session.active()&&s.rows.is_empty());
 for item in ["reader@","Demo","fakeSession","remix_user"]{assert!(!prefs.to_string().contains(item))}
}

#[cfg(test)]pub(super) fn diagnostic_screen()->Res<()>{
 let mut s=Screen{tab:2,..Default::default()};
 let check=s.act(Hit::Row(5),&mut json!({}));
 assert_eq!(s.tab,if check.is_ok(){4}else{2});
 assert!(s.password.is_empty()&&s.email.is_empty()&&!s.session.active());check
}

#[test]fn stage_labels(){
 let mut s=Screen{tab:2,..Default::default()};
 assert_eq!(label(&s,&Hit::Enter),"Search");
 assert_eq!(label(&s,&Hit::Row(5)),"Sign-in check");
 s.tab=3;s.rows.push(json!({"list":44}));
 assert_eq!(label(&s,&Hit::Book(0)),"Open list");
 s.tab=5;assert_eq!(label(&s,&Hit::Enter),"Sign-in");
}

fn approval_view(c:&mut Canvas,f:&Fonts,title:&str,host:&str)->Res<Vec<(Rect,Hit)>>{
 c.px.fill(255);
 let mut hits=vec![];
 let serif=reader::serif().unwrap_or(&f.bold);
 center(c,&f.bold,"MARGIN   /   EPUB",32.,52,129,1132,55);
 center(c,serif,"External download",68.,46,256,1144,0);
 center(c,&f.regular,&ui::fit(&f.regular,40.,title,1060),40.,50,348,1136,35);
 round(c,r(52,425,1132,540),30,235);
 center(c,&f.bold,"FILE HOST   ·   HTTPS",31.,70,509,1096,45);
 if !host.is_ascii(){return Err("Invalid host.".into())}
 let mut lines=Vec::new();let mut rest=host;
 while !rest.is_empty(){
  let n=(1..=rest.len()).take_while(|i|ui::width(&f.bold,36.,&rest[..*i])<1030).last().ok_or("Cannot display host.")?;
  lines.push(&rest[..n]);rest=&rest[n..];
 }
 if lines.len()>8{return Err("Host name too long to display.".into())}
 for (i,line) in lines.iter().enumerate(){center(c,&f.bold,line,36.,70,752-(lines.len()as i32-1)*24+i as i32*48,1096,0)}
 for (i,t) in ["Allow only if you recognize this host.","It will receive your IP address and the file request.","Your account cookies stay with Z-Library."].iter().enumerate(){
  center(c,&f.regular,t,36.,48,1070+65*i as i32,1140,20);
 }
 key(c,f,&mut hits,r(52,1345,535,145),"Cancel",Hit::Back,false);
 key(c,f,&mut hits,r(610,1345,574,145),"Allow once",Hit::Enter,true);
 center(c,&f.regular,"Applies to this download only.",32.,54,1575,1128,55);
 Ok(hits)
}
fn confirm_file(d:&Display,f:&Fonts,title:&str,host:&str)->Res<bool>{
 let mut c=Canvas::new(1236,1648);let h=approval_view(&mut c,f,title,host)?;
 d.show_all(&c)?;
 loop{match d.wait_for_event()?{
  Event::ButtonRelease(e)=>match ui::hit(&h,e.event_x.into(),e.event_y.into()){
   Some(Hit::Back)=>return Ok(false),
   Some(Hit::Enter)=>{c.fill(r(52,1330,1132,280),255);center(&mut c,&f.bold,"Downloading…",40.,52,1440,1132,0);d.show_all(&c)?;return Ok(true)},
   _=>{}
  },
  Event::Expose(e) if e.count==0=>d.show_all(&c)?,
  Event::DestroyNotify(_)=>return Ok(false),_=>{}
 }}
}
#[test]fn file_prompt(){
 let f=load_fonts().unwrap();let mut c=Canvas::new(1236,1648);
 let h=approval_view(&mut c,&f,"The North Passage","books.example.org").unwrap();
 assert_eq!(ui::hit(&h,300,1400),Some(Hit::Back));
 assert_eq!(ui::hit(&h,900,1400),Some(Hit::Enter));
 if let Ok(dir)=std::env::var("UI_OUT"){let mut bytes=b"P5\n1236 1648\n255\n".to_vec();bytes.extend_from_slice(&c.px);fs::write(format!("{dir}/approval.pgm"),bytes).unwrap()}
}
