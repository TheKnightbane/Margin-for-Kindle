// Modified 2026-12-30 from Lean Launcher by purry03. See README.md and LICENSE.
#![allow(dead_code)]
mod ui;
mod portable;
mod design;
mod tour;
mod wallpaper;
mod usb {
    #[derive(Copy,Clone,PartialEq,Debug)]
    pub enum Usb { Off, Charging, Ejected, Ssh, ChargeOnly }
    pub const ADDRESS: &str = "";
}
use ui::{Canvas,Rect,Fonts,Hit};
use x11rb::connection::{Connection, RequestConnection as _};
use x11rb::protocol::{xproto::*, Event};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;


const TITLE: &str = if cfg!(feature="portable"){"L:A_N:application_ID:org.leanlauncher.margintest_PC:N_O:U"}else{"L:A_N:application_ID:org.leanlauncher.marginpw5_PC:N_O:U"};
type Res<T> = Result<T, Box<dyn std::error::Error>>;
struct Display {
    scale:portable::Map,
    pad:usize,
    conn: RustConnection,
    win: Window,
    gc: Gcontext,
    depth: u8,
    bytes: usize,
}

impl Display {
    fn open() -> Res<(Display, usize, usize)> {
        let (conn, n) = x11rb::connect(Some(&std::env::var("DISPLAY").unwrap_or_else(|_| ":0".into())))?;
        let screen = conn.setup().roots[n].clone();
        let (w, h) = (screen.width_in_pixels, screen.height_in_pixels);

        let depth = screen.root_depth;
        let fmt = conn.setup().pixmap_formats.iter().find(|f| f.depth == depth && matches!(f.scanline_pad,8|16|32)).ok_or("Unknown X11 format or row padding")?;
        let bpp=fmt.bits_per_pixel;
        let pad=fmt.scanline_pad as usize/8;
        let scale=portable::Map::new(w as usize,h as usize,bpp,true)?;
        if portable::enabled(){eprintln!("X11 {w} x {h}, {bpp} bpp");}
        if bpp==16 && (depth!=16 || conn.setup().image_byte_order!=ImageOrder::LSB_FIRST ||
            !screen.allowed_depths.iter().flat_map(|d|&d.visuals).any(|v|v.visual_id==screen.root_visual&&v.red_mask==0xf800&&v.green_mask==0x7e0&&v.blue_mask==31)){
            return Err("Expected little-endian RGB565".into())
        }
        if bpp != 8 && bpp!=16 && bpp != 32 {
            return Err(format!("unsupported display: {depth}-bit, {bpp} bpp").into());
        }
        let win = conn.generate_id()?;
        conn.create_window(
            depth, win, screen.root, 0, 0, w, h, 0, WindowClass::INPUT_OUTPUT, 0,
            &CreateWindowAux::new().background_pixel(screen.white_pixel).event_mask(
                EventMask::EXPOSURE | EventMask::BUTTON_PRESS | EventMask::BUTTON1_MOTION | EventMask::BUTTON_RELEASE | EventMask::STRUCTURE_NOTIFY
                    | EventMask::VISIBILITY_CHANGE,
            ),
        )?;
        conn.change_property8(PropMode::REPLACE, win, AtomEnum::WM_NAME, AtomEnum::STRING, TITLE.as_bytes())?;
        conn.change_property8(PropMode::REPLACE, win, AtomEnum::WM_CLASS, AtomEnum::STRING, b"leanlauncher\0LeanLauncher\0")?;
        let gc = conn.generate_id()?;
        conn.create_gc(gc, win, &CreateGCAux::new())?;
        conn.map_window(win)?;
        conn.flush()?;
        Ok((Display { scale,pad,conn, win, gc, depth, bytes: bpp as usize / 8 }, w as usize, h as usize))
    }

    fn show(&self, c: &Canvas, areas: &[Rect]) -> Res<()> {
        if (c.w,c.h)!=(1236,1648){return Err("Unexpected canvas size".into())}
        for a in areas {
            let (x,w,top,end)=self.scale.rect(*a)?;
            let stride = (w * self.bytes).div_ceil(self.pad) * self.pad;
            let max_rows = ((self.conn.maximum_request_bytes() - 64) / stride).max(1);

            for y in (top..end).step_by(max_rows) {
                let rows = max_rows.min(end - y);
                if self.scale.native() && self.bytes==1 && x==0 && stride==c.w && w==c.w {
                    self.conn.put_image(ImageFormat::Z_PIXMAP,self.win,self.gc,w as u16,rows as u16,0,y as i16,0,self.depth,&c.px[y*c.w..(y+rows)*c.w])?;
                    continue
                }
                let mut data = vec![0u8; stride * rows];
                for r in 0..rows {
                    self.scale.row(c,x,y+r,&mut data[r*stride..r*stride+w*self.bytes],self.bytes);
                }
                self.conn.put_image(
                    ImageFormat::Z_PIXMAP, self.win, self.gc, w as u16, rows as u16, x as i16, y as i16, 0, self.depth, &data,
                )?;
            }
        }
        self.conn.flush()?;
        Ok(())
    }

    fn show_all(&self, c: &Canvas) -> Res<()> {
        self.show(c, &[Rect { x: 0, y: 0, w: c.w as i32, h: c.h as i32 }])
    }


}


mod qr;
mod phone;
fn font_files()->Vec<PathBuf>{
 let mut v=Vec::new();
 for dir in ["/mnt/us/fonts","/mnt/us/koreader/fonts","/mnt/us/koreader/fonts/noto"]{
 for e in fs::read_dir(dir).into_iter().flatten().flatten().take(160){
 let path=e.path();if matches!(path.extension().and_then(|s|s.to_str()),Some("ttf"|"otf"))&&e.metadata().is_ok_and(|m|m.is_file()&&m.len()<9_000_000){v.push(path)}
 }}
 v.sort();v
}
fn load_fonts() -> Res<Fonts> {
    let dirs = |name: &str, ko: &str, host: &str| {
        [
            format!("/System/Library/Fonts/Supplemental/{}",if name.contains("Bold") {"Arial Bold.ttf"} else {"Arial.ttf"}),
            format!("/usr/java/lib/fonts/{name}"),
            format!("/mnt/us/fonts/{}",if ko.contains("Bold"){"Fast_Sans.ttf"}else{"Fast_Sans.ttf"}),
            format!("/usr/share/fonts/truetype/dejavu/{host}"),
        ]
    };
    let load = |p: [String; 4]| {
        ui::load_font(&p.iter().map(String::as_str).collect::<Vec<_>>())
            .or_else(||font_files().iter().find_map(|path|ui::load_font(&[path.to_str()?])))
            .ok_or("no usable font found")
    };
    Ok(Fonts {
        regular: load(dirs("Amazon-Ember-Regular.ttf", "NotoSans-Regular.ttf", "DejaVuSans.ttf"))?,
        bold: load(dirs("Amazon-Ember-Bold.ttf", "NotoSans-Bold.ttf", "DejaVuSans-Bold.ttf"))?,
    })
}


use std::process::Command;
mod vault;
mod reader;
mod companion;
mod preferences;
mod calibre;
mod calibre_plus;
mod bonjour;
mod zbooks;
mod direct;
mod transfer;
fn save(v:&serde_json::Value)->Res<()>{
 vault::put("preferences.json",v)
}
fn enrich(b:&mut shelf::Book,p:&serde_json::Value,m:&serde_json::Value){
 let k=b.path.to_string_lossy();
 let info=if m[k.as_ref()].is_object(){&m[k.as_ref()]}else{&p["downloads"][k.as_ref()]};
 if let Some(t)=info["title"].as_str().filter(|s|!s.is_empty()){b.title=t.into()}
 if let Some(a)=info["author"].as_str(){b.author=a.into()}
 b.progress=p["positions"][k.as_ref()]["progress"].as_f64().map(|x|x.clamp(0.,1.)as f32)
}
mod shelf;
mod art;
mod library;
use shelf::{Book,r,center,round};
use std::{path::{Path,PathBuf},fs,collections::BTreeSet};
use serde_json::{Value,json};
fn json_file(p:&str)->Value{fs::read(p).ok().and_then(|b|serde_json::from_slice(&b).ok()).unwrap_or(json!({}))}
fn key(b:&Book)->&str{b.path.to_str().unwrap_or("")}
fn id(b:&Book)->String{format!("{:016x}",key(b).as_bytes().iter().fold(14695981039346656037u64,|n,&x|(n^x as u64).wrapping_mul(1099511628211)))}
 thread_local! {static CACHE:std::cell::RefCell<std::collections::VecDeque<((String,i32,i32),Vec<u8>)>>=Default::default();}
 thread_local! {static MISSES:std::cell::RefCell<BTreeSet<String>>=Default::default();}
fn refresh_covers(){CACHE.with(|v|v.borrow_mut().clear());MISSES.with(|v|v.borrow_mut().clear())}
fn thumb(c:&mut Canvas,a:Rect,b:&Book)->bool{
 if key(b).is_empty(){return false}
 let cache_key=(id(b),a.w,a.h);
 if CACHE.with(|q|{
 let q=q.borrow();
 if let Some((_,pixels))=q.iter().find(|(k,_)|k==&cache_key){
 for (y,row) in pixels.chunks_exact(a.w as usize).enumerate(){
 let start=(y+a.y as usize)*c.w+a.x as usize;
 c.px[start..start+row.len()].copy_from_slice(row);
 }true}else{false}
 }){return true}
 let file_path=format!("covers/{}.png",id(b));
 if !Path::new(&file_path).exists(){
 if MISSES.with(|m|m.borrow().contains(&cache_key.0)){return false}
 if art::ensure(b).is_err(){MISSES.with(|m|m.borrow_mut().insert(cache_key.0.clone()));return false}
 }
 let Ok(file)=fs::File::open(file_path)else{return false};
 let mut dec=png::Decoder::new(file);dec.set_transformations(png::Transformations::normalize_to_color8());
 let Ok(mut rd)=dec.read_info() else{return false};
 if rd.output_buffer_size()>2_000_000{return false}
 let mut px=vec![0;rd.output_buffer_size()];let Ok(info)=rd.next_frame(&mut px)else{return false};
 let (w,h)=(info.width as usize,info.height as usize);
 let n=info.color_type.samples();if n==0||w==0||h==0||info.bit_depth!=png::BitDepth::Eight{return false}
 let scale=(a.w as f32/w as f32).min(a.h as f32/h as f32);
 let (dw,dh)=((w as f32*scale)as i32,(h as f32*scale)as i32);
 c.fill(a,255);
 if a.w>=250{c.fill(r(a.x+(a.w-dw)/2+3,a.y+(a.h-dh)/2+3,dw,dh),180)}
 for y in 0..dh{for x in 0..dw{
 let i=(y as usize*h/dh as usize*w+x as usize*w/dw as usize)*n;
 let gray=if n>=3{((77*px[i]as u32+150*px[i+1]as u32+29*px[i+2]as u32)>>8)as u8}else{px[i]};
 c.px[(a.y+(a.h-dh)/2+y)as usize*c.w+(a.x+(a.w-dw)/2+x)as usize]=gray;
 }}
 CACHE.with(|q|{
 let mut q=q.borrow_mut();if q.len()>=16{q.pop_front();}
 let mut data=Vec::with_capacity((a.w*a.h)as usize);
 for y in a.y..a.y+a.h{let start=y as usize*c.w+a.x as usize;data.extend_from_slice(&c.px[start..start+a.w as usize]);}
 q.push_back((cache_key,data));
 });true
}
fn scan(dir:&Path,depth:u8,out:&mut BTreeSet<PathBuf>){
 if depth>12||out.len()>=5000{return}
 let Ok(it)=fs::read_dir(dir)else{return};
 for e in it.flatten(){let p=e.path();let name=e.file_name().to_string_lossy().to_lowercase();
 if name.starts_with('.')||name.ends_with(".sdr")||out.len()>=5000{continue}
 let Ok(t)=e.file_type()else{continue};
 if t.is_dir(){scan(&p,depth+1,out)}else if t.is_file()&&matches!(name.rsplit('.').next(),Some("epub")){out.insert(p);}
 }}
fn light(k:&str,set:Option<i32>)->Option<i32>{
 if portable::enabled(){return None}
 if let Some(v)=set{if !Command::new("lipc-set-prop").args(["com.lab126.powerd",k,&v.clamp(0,24).to_string()]).status().ok()?.success(){return None}}
 let out=Command::new("lipc-get-prop").args(["com.lab126.powerd",k]).output().ok()?;
 String::from_utf8(out.stdout).ok()?.trim().parse::<i32>().ok().filter(|x|(0..=24).contains(x))
}
const LIGHT:[&str;2]=["flIntensity","currentAmberLevel"];
#[derive(Clone,Copy,PartialEq)]
enum Page{Home,Library,Info,Settings,Detail}
#[derive(Default)]
struct LibraryCache{signature:Option<(usize,usize,usize,String)>,result:Vec<usize>,search:Vec<String>}
struct App{cache:std::cell::RefCell<LibraryCache>,added:Vec<u64>,panel:usize,query:String,previous:String,page:Page,recent:Vec<Book>,books:Vec<Book>,prefs:Value,filter:usize,offset:usize,selected:usize,levels:[Option<i32>;2],msg:String,demo:bool,loaded:bool}
impl App{
 fn new(demo:bool)->Self{
 let prefs=if demo{json!({})}else{vault::read("preferences.json").unwrap_or_else(|_|json!({}))};let recent=shelf::load(demo,&prefs);let mut books=recent.clone();
 if demo{for (i,b) in books.iter_mut().enumerate(){b.path=PathBuf::from(format!("/demo/{i}.epub"))}}
 Self{cache:Default::default(),added:vec![],panel:0,query:String::new(),previous:String::new(),page:Page::Home,recent,books,prefs,filter:0,offset:0,selected:0,levels:[None,None],msg:String::new(),demo,loaded:demo}}
 fn index(&mut self){
 if self.loaded{return}
 *self.cache.get_mut()=LibraryCache::default();
 let mut paths=BTreeSet::new();for root in ["/mnt/us/Books","/mnt/us/documents"]{scan(Path::new(root),0,&mut paths)}
 for b in &self.recent{paths.insert(b.path.clone());}
 if !self.demo{match vault::relink(&mut self.prefs,&paths){Ok(n)if n>0=>self.msg=format!("Reconnected {n} books"),Err(_)=>self.msg="Could not reconnect books".into(),_=>{}}}
 let meta=json_file("catalog.json");
 self.books=paths.into_iter().map(|p|{let mut b=shelf::book(p);enrich(&mut b,&self.prefs,&meta);b}).collect();self.books.sort_by_cached_key(|b|b.title.to_lowercase());self.added=self.books.iter().map(|b|fs::metadata(&b.path).ok().and_then(|m|m.modified().ok()).and_then(|t|t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d|d.as_secs()).unwrap_or(0)).collect();self.loaded=true;
 }
 fn save(&mut self){if self.demo{return}
 if save(&self.prefs).is_err(){self.msg="Could not save preferences".into()}}
 fn marked(&self,i:usize,k:&str)->bool{self.prefs[k][key(&self.books[i])]==true}
 fn paint(&self,c:&mut Canvas,f:&Fonts)->Vec<(Rect,Hit)>{
 let mut h=vec![];c.px.fill(255);
 if self.page==Page::Home{h=shelf::draw(c,f,&self.msg,&self.recent,self.prefs["invert"]==true)}else{
 let back=r(52,40,215,100);
 let title=match self.page{Page::Library=>"Library",Page::Settings=>"Settings",Page::Detail=>"Book details",_=>"Reading insights"};
 let back_text=match self.page{Page::Detail=>"‹  Books",Page::Info=>"‹  Back",_=>"‹  Home"};
 design::control(c,f,back,back_text,35.,false);
 h.push((back,Hit::Row(0)));
 let face=reader::serif().unwrap_or(&f.bold);
 if self.page==Page::Library{c.text(face,60.,298,111,0,title);}
 else{center(c,face,title,63.,275,114,600,0)}
 design::divider(c,178);
 match self.page{
 Page::Library=>self.library(c,f,&mut h),
 Page::Detail=>design::detail(self,c,f,&mut h),
 Page::Info=>design::insights(self,c,f,&mut h),
 Page::Settings=>{h.extend(preferences::dashboard(c,f,&self.prefs,self.levels));
 },_=>{}
 }
 if !self.msg.is_empty(){center(c,&f.regular,&self.msg,29.,42,1620,1152,0)}
 }
 if self.prefs["invert"]==true{for x in &mut c.px{*x=255-*x}}h
 }
}
impl App {
 fn go(&mut self,p:Page){
 if matches!(p,Page::Library|Page::Info){self.index()}
 if p==Page::Settings{self.levels=if self.demo{[Some(12),Some(7)]}else{LIGHT.map(|k|light(k,None))}}
 self.panel=0;self.page=p;
 }
 fn action(&mut self,hit:Hit)->Option<Book>{
 self.msg.clear();
 match hit{
 Hit::Row(0)=>self.go(if self.page==Page::Detail{Page::Library}else if self.page==Page::Info{Page::Settings}else{Page::Home}),
 Hit::Row(1)=>self.go(Page::Library),Hit::Row(3)=>self.go(Page::Info),Hit::Row(4)=>self.go(Page::Settings),
 Hit::Row(n@10..=16)=>{self.filter=n-10;self.offset=0;self.panel=0},
 Hit::Row(40)=>{self.prefs["library_list"]=json!(self.per()==6);self.offset=self.offset/self.per()*self.per();self.save()},
 Hit::Row(41)=>{if self.panel!=1{self.previous=self.query.clone()}self.panel=1;self.offset=0},
 Hit::Row(42)=>self.panel=if self.panel==3{0}else{3},
 Hit::Row(43)=>{self.query.clear();self.offset=0},
 Hit::Row(44)=>self.panel=if self.panel==2{0}else{2},
 Hit::Row(45)=>{self.filter=0;self.offset=0;self.query.clear()},
 Hit::Row(n@50..=54)=>{self.prefs["library_sort"]=json!(n-50);self.panel=0;self.offset=0;self.save()},
 Hit::Back=>{if self.panel==1{self.query=self.previous.clone()}self.panel=0},
 Hit::Key(ch) if self.panel==1&&self.query.len()<48=>self.query.push(ch),
 Hit::Delete if self.panel==1=>{self.query.pop();},
 Hit::Enter if self.panel==1=>self.panel=0,
 Hit::Row(5)=>self.offset=self.offset.saturating_sub(self.per()),
 Hit::Row(6) if self.offset+self.per()<self.list().len()=>self.offset+=self.per(),
 Hit::Prev if self.recent.len()>5=>self.recent[1..].rotate_right(4),
 Hit::Next if self.recent.len()>5=>self.recent[1..].rotate_left(4),
 Hit::Book(i) if self.page==Page::Library=>{self.selected=i;self.go(Page::Detail)},
 Hit::Row(n@8..=9)=>{
 let k=if n==8{"fav"}else{"queue"};let v=!self.marked(self.selected,k);
 self.cache.get_mut().signature=None;self.prefs[k][key(&self.books[self.selected])]=json!(v);self.save();
 if self.offset>=self.list().len(){self.offset=self.offset.saturating_sub(self.per())}},
 Hit::Row(n@(100..=124|130..=154))=>{
 let i=if n<130{0}else{1};let target=(n-100-30*i)as i32;
 self.levels[i]=if self.demo{Some(target)}else{light(LIGHT[i],Some(target))};
 if self.levels[i]!=Some(target){self.msg="Could not confirm light change.".into()}
 },
 Hit::Row(n@20..=23)=>{let i=(n-20)/2;if let Some(v)=self.levels[i]{
 let target=(v+if n%2==0{-1}else{1}).clamp(0,24);
 self.levels[i]=if self.demo{Some(target)}else{light(LIGHT[i],Some(target))};
 if self.levels[i]!=Some(target){self.msg="Could not confirm light change.".into()}
 }},
 Hit::Row(n@(32|33))=>{self.prefs["invert"]=json!(n==33);self.save()},
 Hit::Row(27)=>{refresh_covers();self.loaded=false;self.offset=0;self.filter=0;self.recent=shelf::load(false,&self.prefs);self.go(Page::Library)},
 Hit::Book(i)=>return self.recent.get(i).cloned(),
 Hit::Row(7)=>return self.books.get(self.selected).cloned(),
 Hit::Row(26)=>{self.go(Page::Home)
 },_=>{}
 }None
 }
}
fn reading(d:&Display,f:&Fonts,a:&mut App,book:Book)->(Book,Res<()>){
 let mut book=book;
 let result:Res<()>=loop{
 let name=key(&book);
 let local=a.prefs["book_style"][name].clone();
 let global=preferences::style(&a.prefs);
 if let Some(v)=local.as_object(){for(k,x)in v{a.prefs[k]=x.clone()}}
 let read_result=reader::run(d,f,&book,&mut a.prefs);
 if local.is_object(){
 a.prefs["book_style"][name]=preferences::style(&a.prefs);
 for(k,x)in global.as_object().unwrap(){a.prefs[k]=x.clone()}
 if let Err(e)=save(&a.prefs){break Err(e)}
 }
 match read_result{
 Ok(true)=>{a.index();match companion::next_book(d,f,&a.prefs,&book,&a.books){
 Ok(Some(next))=>book=next,Ok(None)=>break Ok(()),Err(e)=>break Err(e)}},
 Ok(false)=>break Ok(()),Err(e)=>break Err(e)}
 };
 (book,result)
}
fn resume_book(a:&App)->Option<Book>{
 let b=a.recent.first()?;
 let k=a.prefs["recent"][0].as_str()?;
 let pos=&a.prefs["positions"][k];
 (a.prefs["resume"]!=false && k==key(b) && pos["sec"].is_u64() && pos["pos"].is_u64() && pos["progress"].as_f64().unwrap_or(0.)<1.).then(||b.clone())
}
#[test]fn resume_guard(){
 let mut a=App::new(true);a.recent[0].path="one".into();
 a.prefs=json!({"recent":["one"],"positions":{"one":{"sec":2,"pos":48,"progress":0.33}}});
 assert!(resume_book(&a).is_some());
 a.prefs["resume"]=json!(false);assert!(resume_book(&a).is_none());
 a.prefs["resume"]=json!(true);a.prefs["recent"]=json!(["missing"]);assert!(resume_book(&a).is_none());
 a.prefs["recent"]=json!(["one"]);a.prefs["positions"]["one"]["progress"]=json!(1.0);assert!(resume_book(&a).is_none());
}
fn main()->Res<()>{
 let f=load_fonts()?;let mut c=Canvas::new(1236,1648);
 let arg=std::env::args().nth(1).unwrap_or_default();
 if arg=="--preview"{
 let mut a=App::new(true);
 for (name,p)in [("Home",Page::Home),("Library",Page::Library),("Book",Page::Detail),("Settings",Page::Settings),("Insights",Page::Info)]{
 a.go(p);a.paint(&mut c,&f);let mut data=b"P5\n1236 1648\n255\n".to_vec();data.extend_from_slice(&c.px);fs::write(format!("{name}.pgm"),data)?;
 }return Ok(())}
 if arg!="--home"{return Err("Use --home or --preview".into())}
 let(d,_,_)=Display::open()?;
 if !portable::select_mode(&d,&f,&mut c)?{return Ok(())}
 vault::read("preferences.json")?;
 let mut zsession=if portable::enabled(){direct::Session::default()}else{direct::Session::restore()};
 let mut a=App::new(false);let _sleep=if portable::enabled(){
    if !portable::check(&d,&f,&mut c)?{return Ok(())}
    None
 }else{Some(wallpaper::listen())};
 let first=tour::needed(&a.prefs);
 if first{if let Err(e)=tour::show(&d,&f,&mut a.prefs){a.msg=e.to_string()}}
 if Path::new("resume-pending").exists(){
    a.prefs["resume"]=json!(false);a.save();let _=fs::remove_file("resume-pending");
    a.msg="Resume paused after an interrupted launch".into();
 }else if !first{
    if let Some(book)=resume_book(&a){
       if fs::write("resume-pending",b"1").is_ok(){
          let (_,result)=reading(&d,&f,&mut a,book);
          let _=fs::remove_file("resume-pending");
          a=App::new(false);
          if result.is_err(){a.prefs["resume"]=json!(false);a.save();a.msg="Could not resume. Choose a book.".into()}
       }
    }
 }
 let mut hits=a.paint(&mut c,&f);d.show_all(&c)?;
 if std::env::var_os("MARGIN_BOOT").is_some(){d.conn.get_input_focus()?.reply()?;let _=fs::remove_file("boot-pending");}
 loop{match d.wait_for_event()?{
 Event::ButtonRelease(e)=>{
 let Some(hit)=ui::hit(&hits,e.event_x.into(),e.event_y.into())else{continue};
 if hit==Hit::Row(2){
 break}
 let mut returned=false;
 if hit==Hit::Row(78){
 a.index();a.panel=0;
 match companion::explore::open(&d,&f,&mut a.prefs,&a.books){
 Ok(Some(i))=>{a.selected=i;a.go(Page::Detail)},Err(e)=>a.msg=e.to_string(),_=>{}}
 a.cache.get_mut().signature=None;returned=true;
 }else if matches!(hit,Hit::Row(76|77)){
 let r=if hit==Hit::Row(76){companion::more(&d,&f,&mut a.prefs)}else{companion::activity::show(&d,&f,&mut a.prefs).map(|_|false)};
 match r{Ok(true)=>{a.action(Hit::Row(27));},Err(e)=>a.msg=e.to_string(),_=>{}}
 returned=true;
 }else if matches!(hit,Hit::Row(70|75)){
 a.index();let open=if hit==Hit::Row(70){companion::shelves}else{companion::audit::show};
 match open(&d,&f,a.prefs["invert"]==true,&a.books){
 Ok(Some(i))=>{a.selected=i;a.go(Page::Detail)},Ok(None)=>{},Err(e)=>a.msg=e.to_string()}returned=true;
 }else if hit==Hit::Row(71){
 if let Err(e)=companion::book_tools(&d,&f,&mut a.prefs,&a.books[a.selected]){a.msg=e.to_string()}returned=true;
 }else if hit==Hit::Row(72){
 if let Err(e)=companion::settings(&d,&f,a.prefs["invert"]==true){a.msg=e.to_string()}returned=true;
 }else if matches!(hit,Hit::Row(73|74)){
 if let Err(e)=preferences::settings(&d,&f,&mut a.prefs,if hit==Hit::Row(74){4}else{2}){a.msg=e.to_string()}
 a.go(Page::Settings);returned=true;
 }else if portable::enabled() && hit==Hit::Row(36){
 let _=fs::remove_file("touch-ok");if !portable::check(&d,&f,&mut c)?{break}returned=true;
 }else if hit==Hit::Row(36){
 preferences::startup(&d,&f,a.prefs["invert"]==true)?;returned=true;
 }else if hit==Hit::Row(35){
 if let Err(e)=tour::show(&d,&f,&mut a.prefs){a.msg=e.to_string()}returned=true;
 }else if matches!(hit,Hit::Row(30|31)){
 if let Err(e)=preferences::settings(&d,&f,&mut a.prefs,usize::from(hit==Hit::Row(31))){a.msg=e.to_string()}
 a.go(Page::Settings);returned=true;
 }else if !portable::enabled() && hit==Hit::Row(37){
 let result=zbooks::run(&d,&f,&mut a.prefs,&mut zsession);if matches!(result,Ok(true)){break}a=App::new(false);returned=true;
 if let Err(e)=result{a.msg=e.to_string()}
 }else if !portable::enabled() && hit==Hit::Row(26){
 let result=calibre_plus::run(&d,&f,&mut a.prefs);refresh_covers();a=App::new(false);returned=true;
 if let Err(e)=result{a.msg=e.to_string()}
 }else if let Some(book)=a.action(hit){
 returned=true;
 let from_library=a.page==Page::Detail;
 let (book,result)=reading(&d,&f,&mut a,book);
 if from_library{a.cache.get_mut().signature=None;for b in &mut a.books{b.progress=a.prefs["positions"][key(b)]["progress"].as_f64().map(|v|v as f32)}a.recent=shelf::load(false,&a.prefs);a.go(Page::Library);let list=a.list();let idx=list.iter().position(|i|a.books[*i].path==book.path).unwrap_or(a.offset.min(list.len().saturating_sub(1)));a.offset=idx/a.per()*a.per()}else{a=App::new(false)};if let Err(e)=result{a.msg=format!("Could not read EPUB · {e}")}
 }
 let mut next=Canvas::new(1236,1648);hits=a.paint(&mut next,&f);
 if returned{d.show_all(&next)?}else{let areas=ui::changed(&c,&next);if areas.len()>10{d.show_all(&next)?}else{d.show(&next,&areas)?}}c=next;
 },
 Event::Expose(e) if e.count==0=>d.show_all(&c)?,
 Event::DestroyNotify(_)=>break,_=>{}
 }}
 Ok(())
}
#[test]fn flow(){
 let mut a=App::new(true);let f=load_fonts().unwrap();let mut c=Canvas::new(1236,1648);
 for p in [Page::Home,Page::Library,Page::Detail,Page::Settings,Page::Info]{a.go(p);let hits=a.paint(&mut c,&f);for (rect,which) in &hits{assert!(rect.x>=0&&rect.y>=0&&rect.x+rect.w<=1236&&rect.y+rect.h<=1648);assert_eq!(ui::hit(&hits,rect.x+rect.w/2,rect.y+rect.h/2).as_ref(),Some(which));}}
 a.action(Hit::Row(1));a.action(Hit::Book(3));a.action(Hit::Row(8));a.action(Hit::Row(9));a.action(Hit::Row(0));a.action(Hit::Row(11));assert_eq!(a.list(),vec![3]);a.action(Hit::Row(12));assert_eq!(a.list(),vec![3]);
 a.action(Hit::Book(3));assert_eq!(a.action(Hit::Row(7)).unwrap().path,PathBuf::from("/demo/3.epub"));
}
#[test]fn levels(){let mut a=App::new(true);a.go(Page::Settings);for _ in 0..30{a.action(Hit::Row(21));a.action(Hit::Row(22));}assert_eq!(a.levels,[Some(24),Some(0)])}
#[test]fn local_covers(){if let Ok(dir)=std::env::var("CHECK_COVERS"){std::env::set_current_dir(dir).unwrap();let mut c=Canvas::new(265,367);let mut n=0;for(k,_)in json_file("catalog.json").as_object().unwrap(){let b=shelf::book(k.into());assert!(thumb(&mut c,r(0,0,265,367),&b));n+=1}assert!(n>0);println!("Decoded {n} covers");}}
mod epub;
mod places;

#[test]
fn ui_states() {
    let f=load_fonts().unwrap();
    let mut c=Canvas::new(1236,1648);
    let mut app=App::new(true);
    let mut check=|app:&App, name:&str| {
        let hits=app.paint(&mut c,&f);
        for (i,(a,_)) in hits.iter().enumerate() {
            assert!(a.x>=0 && a.y>=0 && a.w>0 && a.h>0 && a.x+a.w<=1236 && a.y+a.h<=1648);
            for (b,_) in &hits[i+1..] {
                assert!(a.x+a.w<=b.x || b.x+b.w<=a.x || a.y+a.h<=b.y || b.y+b.h<=a.y,"{name}: {a:?} overlaps {b:?}");
            }
        }
        if let Ok(dir)=std::env::var("UI_OUT") {
            let mut data=b"P5\n1236 1648\n255\n".to_vec();
            data.extend_from_slice(&c.px);
            fs::write(Path::new(&dir).join(format!("{name}.pgm")),data).unwrap();
        }
        hits
    };
    let hits=check(&app,"Home");
    assert_eq!(ui::hit(&hits,700,801),Some(Hit::Book(0)));
    let targets=if portable::enabled(){[(120,1),(459,70),(754,77),(1085,4)]}else{[(120,1),(459,26),(754,37),(1085,4)]};
    for (x,id) in targets {
        assert_eq!(ui::hit(&hits,x,1580),Some(Hit::Row(id)));
    }
    app.prefs["invert"]=json!(true);
    check(&app,"Night");
    app.prefs["invert"]=json!(false);
    app.recent[0].title="A long title that extends across the page and continues for a second line with even more words".into();
    app.recent[0].author="A very long author name with multiple authors".into();
    app.recent.extend(app.books.clone());
    check(&app,"Long");
    app.books.extend(app.books.clone());
    app.go(Page::Library);
    app.action(Hit::Row(6));
    check(&app,"LastPage");
    app.action(Hit::Row(40));
    check(&app,"List");
    app.action(Hit::Row(41));
    check(&app,"Search");
    app.action(Hit::Back);
    app.action(Hit::Row(44));
    check(&app,"Sort");
    app.action(Hit::Back);
    app.recent.clear();
    app.books.clear();
    app.offset=0;
    check(&app,"Empty");
    app.go(Page::Home);
    check(&app,"Welcome");
    app.go(Page::Settings);
    check(&app,"Settings");
}
