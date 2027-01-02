use super::*;
fn button(c:&mut Canvas,f:&Fonts,h:&mut Vec<(Rect,Hit)>,a:Rect,t:&str,id:Hit,on:bool){
 if matches!(id,Hit::Row(10..=14|42)) && a.y==208 {
 design::tab(c,f,a,t,on)
 } else {design::control(c,f,a,t,if matches!(id,Hit::Key(_)){42.}else{34.},on)}
 h.push((a,id))
}
fn norm(s:&str)->String{s.to_lowercase().chars().filter(|c|c.is_alphanumeric()).collect()}
impl App{
 pub fn per(&self)->usize{if self.prefs["library_list"]==true{5}else{6}}
 fn sort_mode(&self)->usize{self.prefs["library_sort"].as_u64().unwrap_or(0).min(4)as usize}
 pub fn list(&self)->Vec<usize>{
 let q=norm(&self.query);
 let mut cache=self.cache.borrow_mut();
 let signature=(self.books.len(),self.filter,self.sort_mode(),q.clone());
 if cache.signature.as_ref()==Some(&signature){return cache.result.clone()}
 if !q.is_empty() && cache.search.len()!=self.books.len(){
    cache.search=self.books.iter().map(|b|norm(&format!("{} {}",b.title,b.author))).collect();
 }
 let mut list=(0..self.books.len()).filter(|&i|{
 let b=&self.books[i];let p=b.progress.unwrap_or(0.);
 let show=match self.filter{
 1=>self.marked(i,"fav"),2=>self.marked(i,"queue"),3=>p>0.&&p<0.99,
 4=>self.prefs["downloads"][key(b)].is_object(),5=>p>=0.99,6=>p==0.,_=>true};
 show&&(q.is_empty()||cache.search[i].contains(&q))
 }).collect::<Vec<_>>();
 match self.sort_mode(){
 0=>list.sort_by_cached_key(|&i|std::cmp::Reverse(self.added.get(i).copied().unwrap_or(0))),
 1=>list.sort_by_cached_key(|&i|self.books[i].title.to_lowercase()),
 2=>list.sort_by_cached_key(|&i|self.books[i].author.to_lowercase()),
 3=>list.sort_by_key(|&i|self.prefs["recent"].as_array().and_then(|a|a.iter().position(|v|v==key(&self.books[i]))).unwrap_or(usize::MAX)),
 _=>list.sort_by_key(|&i|std::cmp::Reverse((self.books[i].progress.unwrap_or(0.)*10000.)as i32))
 }cache.signature=Some(signature);cache.result=list.clone();list
 }
 pub fn library(&self,c:&mut Canvas,f:&Fonts,h:&mut Vec<(Rect,Hit)>){
 let list=self.list();let per=self.per();let face=reader::serif().unwrap_or(&f.bold);
 button(c,f,h,r(548,40,180,100),"Series",Hit::Row(70),false);
 button(c,f,h,r(744,40,212,100),if per==6{"List"}else{"Grid"},Hit::Row(40),false);
 button(c,f,h,r(972,40,212,100),"Search",Hit::Row(41),true);
 let tabs=[("All",0,125),("Downloads",4,252),("Reading",3,208),("Favorites",1,215),("Up next",2,196)];
 let mut x=52;
 for (name,n,w) in tabs{button(c,f,h,r(x,208,w,87),name,Hit::Row(10+n),self.filter==n);x+=w+12}
 button(c,f,h,r(x,208,1184-x,87),"•••",Hit::Row(42),self.filter>4);
 let names=["All books","Favorites","Up next","Reading","Downloads","Finished","Unread"];
 let heading=if self.query.is_empty(){format!("{}  ·  {}",names[self.filter],list.len())}else{format!("“{}”  ·  {}",ui::fit(&f.regular,35.,&self.query,345),list.len())};
 c.text(&f.regular,35.,56,374,38,&heading);
 if !self.query.is_empty(){button(c,f,h,r(572,311,166,88),"Clear",Hit::Row(43),false)}
 let sort=["Newest","Title","Author","Recent","Progress"][self.sort_mode()];
 button(c,f,h,r(772,311,412,88),&format!("Sort by {sort}   ›"),Hit::Row(44),false);
 if self.panel==1{
 for(j,row)in ui::LETTERS.iter().enumerate(){
 let x=(1236-114*row.len()as i32)/2;
 for(i,ch)in row.chars().enumerate(){button(c,f,h,r(x+i as i32*114+4,776+j as i32*134,106,120),&ch.to_string(),Hit::Key(ch),false)}}
 center(c,face,"Search this shelf",59.,48,535,1140,0);
 design::icon(c,design::Icon::Search,76,612,20);
 center(c,&f.regular,if self.query.is_empty(){"Title or author"}else{&self.query},44.,160,664,916,20);
 for(i,(t,id))in [("Cancel",Hit::Back),("Space",Hit::Key(' ')),("Delete",Hit::Delete)].into_iter().enumerate(){button(c,f,h,r(52+381*i as i32,1330,370,108),t,id,false)}
 button(c,f,h,r(52,1460,1132,128),&format!("Show {} matches",list.len()),Hit::Enter,true);return
 }
 if self.panel!=0{
 let sorts=self.panel==2;let choices:&[&str]=if sorts{&["Newest first","Title A–Z","Author A–Z","Recently opened","Most read"]}else{&["All books","Favorites","Up next","Reading","Downloads","Finished","Unread"]};
 for (j,t) in choices.iter().enumerate(){button(c,f,h,r(52,445+144*j as i32,1132,124),t,Hit::Row(if sorts{50+j}else{10+j}),if sorts{self.sort_mode()==j}else{self.filter==j})}
 button(c,f,h,r(52,1470,490,117),"Close",Hit::Back,false);
 button(c,f,h,r(566,1470,618,117),"Discover & organize",Hit::Row(78),true);return
 }
 if list.is_empty(){
 center(c,face,if self.query.is_empty(){"Your shelf is empty"}else{"No matching books"},54.,52,795,1132,0);
 if self.books.is_empty(){
 center(c,&f.regular,"Copy EPUBs to Books over USB, or use Calibre.",36.,52,890,1132,60);
 if !portable::enabled(){button(c,f,h,r(316,975,604,115),"Open Calibre",Hit::Row(26),true);}
 }else{
 center(c,&f.regular,"Try another shelf or search.",36.,52,890,1132,60);
 button(c,f,h,r(316,975,604,115),"Show all books",Hit::Row(45),true);
 }return
 }
 for (j,&i) in list.iter().skip(self.offset).take(per).enumerate(){
 let b=&self.books[i];let progress=b.progress.unwrap_or(0.);
 let status=if progress>=0.99{"Finished".into()}else if progress>0.{format!("{:.0}%",progress*100.)}else{"Unread".into()};
 let fav=self.marked(i,"fav");
 if per==6{
 let x=52+(j%3)as i32*386;let y=416+(j/3)as i32*523;
 let cover=r(x+43,y,274,378);
 c.fill(r(x+48,y+5,274,378),165);
 shelf::jacket(c,cover,b,face,self.prefs["invert"]==true);c.frame(cover,2,84);
 if fav{let fx=x+259;c.fill(r(fx,y,46,58),255);c.fill(r(fx+4,y,38,54),10);for k in 0..18{c.fill(r(fx+6+k,y+54-k,35-2*k,k+1),255)}}
 center(c,face,&b.title,37.,x,y+421,360,0);
 center(c,&f.regular,&b.author,29.,x,y+460,360,52);
 if progress>0.{
 let w=if progress>=0.99{125}else{83};
 design::meter(c,r(x+21,y+486,310-w,8),progress);
 center(c,&f.bold,&status,26.,x+340-w,y+499,w,20);
 }
 h.push((r(x,y,360,490),Hit::Book(i)));
 }else{
 let y=420+j as i32*204;
 shelf::jacket(c,r(56,y+4,130,180),b,face,self.prefs["invert"]==true);
 for(n,l)in ui::wrap(face,41.,&b.title,742,2).iter().enumerate(){c.text(face,41.,219,y+52+n as i32*48,0,l);}
 c.text(&f.regular,32.,219,y+152,55,&ui::fit(&f.regular,32.,&b.author,740));
 design::meter(c,r(993,y+101,180,9),progress);center(c,&f.bold,&status,31.,983,y+82,200,10);
 if fav{center(c,&f.bold,"Favorite",28.,980,y+150,202,40)}
 c.fill(r(52,y+196,1132,2),206);h.push((r(52,y,1132,191),Hit::Book(i)));
 }}
 c.fill(r(52,1460,1132,2),168);
 if self.offset>0{button(c,f,h,r(52,1485,280,112),"‹  Previous",Hit::Row(5),false)}
 if self.offset+per<list.len(){button(c,f,h,r(904,1485,280,112),"Next  ›",Hit::Row(6),true)}
 let pages=list.len().div_ceil(per);
 if pages==1&&portable::enabled(){button(c,f,h,r(52,1483,1132,104),"Discover & organize",Hit::Row(78),true)}else if pages==1{
 button(c,f,h,r(52,1483,553,104),"Calibre",Hit::Row(26),false);
 button(c,f,h,r(631,1483,553,104),"Z-Library",Hit::Row(37),false);
 }
 else{center(c,&f.bold,&format!("Page {} of {}",self.offset/per+1,pages),34.,335,1554,566,10);}
 }
}
#[test]fn navigation(){
 let mut a=App::new(true);a.go(Page::Library);
 a.action(Hit::Row(41));for c in "helena".chars(){a.action(Hit::Key(c));}a.action(Hit::Enter);assert_eq!(a.list(),vec![0]);
 a.action(Hit::Row(43));a.action(Hit::Row(40));assert_eq!(a.per(),5);
 a.action(Hit::Row(44));a.action(Hit::Row(51));assert_eq!(a.books[a.list()[0]].title,"Firelight");
 let f=load_fonts().unwrap();let mut c=Canvas::new(1236,1648);
 for panel in 0..=3{a.panel=panel;let h=a.paint(&mut c,&f);for(a,v)in &h{
 assert!(a.x>=0&&a.y>=0&&a.x+a.w<=1236&&a.y+a.h<=1648);assert_eq!(ui::hit(&h,a.x+a.w/2,a.y+a.h/2).as_ref(),Some(v))}}
}
#[test]fn render_real(){
 let Ok(dir)=std::env::var("SHELF_PREVIEW")else{return};
 let f=load_fonts().unwrap();let mut c=Canvas::new(1236,1648);
 let cwd=std::env::current_dir().unwrap();std::env::set_current_dir(dir).unwrap();
 let mut a=App::new(false);a.demo=true;a.loaded=true;
 let catalog=json_file("catalog.json");let mut keys=BTreeSet::new();
 for source in [&catalog,&a.prefs["downloads"]]{keys.extend(source.as_object().unwrap().keys().cloned());}
 a.books=keys.into_iter().map(|k|{let mut b=shelf::book(k.into());enrich(&mut b,&a.prefs,&catalog);b}).collect();
 a.books.sort_by_cached_key(|b|b.title.to_lowercase());assert!(!a.books.is_empty());a.go(Page::Library);
 a.added=a.books.iter().map(|b|fs::metadata(key(b).replacen("/mnt/us","/Volumes/Kindle",1)).ok().and_then(|m|m.modified().ok()).and_then(|t|t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d|d.as_secs()).unwrap_or(0)).collect();
 for b in &a.books{assert!(thumb(&mut c,r(0,0,274,378),b))}
 println!("Verified {} rendered thumbnails",a.books.len());
 for (name,mode) in [("Grid09",0),("List09",40),("Downloads09",14)]{
 if mode==14{a.action(Hit::Row(40));}
 if mode>0{a.action(Hit::Row(mode));}
 a.paint(&mut c,&f);let mut buf=b"P5\n1236 1648\n255\n".to_vec();buf.extend_from_slice(&c.px);
 fs::write(cwd.join(format!("{name}.pgm")),buf).unwrap();
 }
 std::env::set_current_dir(cwd).unwrap();
}
#[test]fn cache_changes(){
 let mut a=App::new(true);a.go(Page::Library);a.filter=1;
 assert!(a.list().is_empty());a.selected=2;a.action(Hit::Row(8));assert_eq!(a.list(),vec![2]);a.action(Hit::Row(8));assert!(a.list().is_empty());
 a.filter=0;a.query="Sea".into();assert_eq!(a.list(),[0]);a.query="reed".into();assert_eq!(a.list(),[1]);a.query.clear();assert_eq!(a.list().len(),5);
}
