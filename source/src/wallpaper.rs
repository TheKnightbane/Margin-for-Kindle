use super::*;
use std::{io::{BufRead,BufReader},process::{Child,Stdio},sync::OnceLock};

const FILE:&str="landscape.png";

fn decode()->Option<Vec<u8>>{
 let mut reader=png::Decoder::new(fs::File::open(FILE).ok()?).read_info().ok()?;
 let info=reader.info();
 if (info.width,info.height,info.color_type,info.bit_depth)!=(1236,1648,png::ColorType::Grayscale,png::BitDepth::Eight){return None}
 let mut buf=vec![0;1236*1648];
 reader.next_frame(&mut buf).ok()?;
 Some(buf)
}

const TOP:usize=150;
const ROWS:usize=356;
fn backdrop(pixels:&[u8],dark:bool)->Vec<u8>{
    let mut out=vec![255;1236*ROWS];
    for (y,line) in out.chunks_exact_mut(1236).enumerate(){
        let strength=(ROWS-y).min(82) as u16;
        for (x,pixel) in line.iter_mut().enumerate(){
            let src=pixels[y*1236+x] as u16;
            let ink=if dark{src*3/4}else{255-src};
            *pixel=255-(ink*strength/82) as u8;
        }
    }
    out
}

pub fn paint(c:&mut Canvas,dark:bool){
    // Cache both strips together. The surrounding canvas is already paper.
    static WALL:OnceLock<Option<[Vec<u8>;2]>>=OnceLock::new();
    if let Some(strips)=WALL.get_or_init(||decode().map(|p|[backdrop(&p,false),backdrop(&p,true)])){
        c.px[TOP*1236..(TOP+ROWS)*1236].copy_from_slice(&strips[dark as usize]);
    }
}

use std::{sync::mpsc, time::Duration};
use x11rb::protocol::shape::{ConnectionExt as ShapeExt, SK, SO};

#[derive(PartialEq,Debug,Copy,Clone)]
enum Signal { Lock, Wake }
fn signal(line:&str)->Option<Signal>{
 if line.contains("goingToPasswdDlg")||line.contains("outOfScreenSaver"){Some(Signal::Wake)}
 else if line.contains("goingToScreenSaver"){Some(Signal::Lock)}else{None}
}
fn sleeping(state:&str)->bool{
 matches!(state.trim(),"screenSaver"|"screensaver"|"readyToSuspend"|"suspended")
}
fn log(message:&str){
 use std::io::Write;
 if let Ok(mut f)=fs::OpenOptions::new().create(true).append(true).open("sleep.log"){
 let _=writeln!(f,"{message}");
 }
}
fn locked()->bool{
 match Command::new("lipc-get-prop").args(["com.lab126.powerd","state"]).output(){
 Ok(v) if v.status.success()=>{
 let state=String::from_utf8_lossy(&v.stdout);
 if !sleeping(&state){log(&format!("Not asleep: {}",state.trim()));false}else{true}
 }
 _=>{log("Could not check power state");false}
 }
}

// Use a separate X connection. Dropping it removes the window, even on errors.
// The window has an empty input region and never takes focus or grabs input.
fn overlay(pixels:&[u8])->Res<RustConnection>{
 let (conn,n)=x11rb::connect(Some(&std::env::var("DISPLAY").unwrap_or_else(|_|":0".into())))?;
 let screen=&conn.setup().roots[n];
 let depth=screen.root_depth;
 let bpp=conn.setup().pixmap_formats.iter().find(|v|v.depth==depth).ok_or("Missing pixel format")?.bits_per_pixel;
 if (screen.width_in_pixels,screen.height_in_pixels)!=(1236,1648)||!matches!(bpp,8|32){return Err("Unsupported screen".into())}
 let pix=conn.generate_id()?;
 let gc=conn.generate_id()?;
 let win=conn.generate_id()?;
 conn.create_pixmap(depth,pix,screen.root,1236,1648)?.check()?;
 conn.create_gc(gc,pix,&CreateGCAux::new())?.check()?;
 let rows=((conn.maximum_request_bytes()-64)/(1236*bpp as usize/8)).clamp(1,100);
 for (i,chunk) in pixels.chunks(rows*1236).enumerate(){
 let expanded;
 let data=if bpp==8{chunk}else{
 expanded=chunk.iter().flat_map(|x|[*x;4]).collect::<Vec<_>>();&expanded
 };
 conn.put_image(ImageFormat::Z_PIXMAP,pix,gc,1236,(chunk.len()/1236)as u16,0,(i*rows)as i16,0,depth,data)?;
 }
 conn.create_window(depth,win,screen.root,0,0,1236,1648,0,WindowClass::INPUT_OUTPUT,screen.root_visual,
 &CreateWindowAux::new().background_pixmap(pix).override_redirect(1u32))?.check()?;
 conn.shape_rectangles(SO::SET,SK::INPUT,ClipOrdering::UNSORTED,win,0,0,&[])?.check()?;
 if !locked(){return Err("Sleep ended during preparation".into())}
 conn.map_window(win)?.check()?;
 conn.get_input_focus()?.reply()?;
 Ok(conn)
}
fn monitor(rx:mpsc::Receiver<Signal>){
 let mut window=None;
 let mut art=None;let mut cycle=0usize;
 loop {
 let next=if window.is_some(){rx.recv_timeout(Duration::from_secs(12))}else{rx.recv().map_err(|_|mpsc::RecvTimeoutError::Disconnected)};
 match next{
 Ok(Signal::Lock)=>{
 log("Sleep event");
 if art.is_none(){art=decode()}
 let chosen=companion::sleep_image(cycle);cycle=cycle.wrapping_add(1);let Some(pixels)=chosen.as_ref().or(art.as_ref()) else{log("Invalid landscape.png");continue};
 // Let Kindle finish mapping its own sleep window. Wake always cancels.
 loop{match rx.recv_timeout(Duration::from_millis(1450)){
 Ok(Signal::Lock)=>continue,
 Ok(Signal::Wake)=>{window=None;log("Cancelled on wake");break},
 Err(mpsc::RecvTimeoutError::Disconnected)=>return,
 Err(mpsc::RecvTimeoutError::Timeout)=>{
 if locked(){
 match overlay(pixels){
 Ok(w)=>{window=Some(w);log("Sleep artwork mapped")},
 Err(e)=>{log(&format!("Overlay failed: {e}"));
 if locked(){let status=Command::new("eips").args(["-g","/mnt/us/extensions/margin/landscape.png"]).status();log(&format!("Fallback {status:?}"))}
 }
 }
 }
 break
 }
 }}
 }
 Ok(Signal::Wake)=>{window=None;log("Wake or PIN, released artwork")}
 Err(mpsc::RecvTimeoutError::Timeout)=>{if !locked(){window=None;log("Released on state change")}}
 Err(mpsc::RecvTimeoutError::Disconnected)=>{log("Listener stopped");return}
 }
 }
}
pub struct Sleep(Child);
impl Drop for Sleep{fn drop(&mut self){let _=self.0.kill();let _=self.0.wait();}}
pub fn listen()->Option<Sleep>{
 if Path::new("no-sleep-art").exists(){return None}
 let _=fs::write("sleep.log","Margin 0.6.1\n");
 let mut events=Command::new("lipc-wait-event").args(["-m","com.lab126.powerd","goingToScreenSaver,outOfScreenSaver,goingToPasswdDlg"]).stdout(Stdio::piped()).spawn().map_err(|e|log(&e.to_string())).ok()?;
 let pipe=events.stdout.take()?;
 let(tx,rx)=mpsc::channel();
 std::thread::spawn(move||{
 for event in BufReader::new(pipe).lines().map_while(Result::ok){
 if let Some(s)=signal(&event){if tx.send(s).is_err(){break}}
 }
 });
 std::thread::spawn(move||monitor(rx));
 Some(Sleep(events))
}

#[test]
fn sleep_events(){
 assert_eq!(signal("com.lab126.powerd goingToScreenSaver 2"),Some(Signal::Lock));
 for event in ["outOfScreenSaver","goingToPasswdDlg"]{assert_eq!(signal(event),Some(Signal::Wake))}
 assert_eq!(signal("charging"),None);
 assert!(sleeping("screenSaver\n"));assert!(sleeping("readyToSuspend"));
 assert!(!sleeping("active"));assert!(!sleeping("unknown"));
}

#[test]
fn landscape(){
 let src=vec![0;1236*1648];
 let bg=backdrop(&src,false);
 assert_eq!(bg.len(),1236*ROWS);
 assert!(bg[(ROWS-1)*1236]>225);
 assert_eq!(bg[100*1236],0);
 assert_eq!(backdrop(&src,true)[0],255);
 assert!(backdrop(&vec![255;1236*1648],true)[0]<80);

}

#[test]
#[ignore]
fn benchmark(){
 let src=decode().expect("run from the extension directory");
 let mut c=Canvas::new(1236,1648);
 paint(&mut c,false);
 let clock=std::time::Instant::now;
 let mut cold=vec![];let mut hot=vec![];
 for _ in 0..31 {
 let t=clock();let bg=backdrop(&src,false);c.px[TOP*1236..(TOP+ROWS)*1236].copy_from_slice(&bg);std::hint::black_box(&c.px);cold.push(t.elapsed());
 let t=clock();paint(&mut c,false);std::hint::black_box(&c.px);hot.push(t.elapsed());
 assert_eq!(bg,c.px[TOP*1236..(TOP+ROWS)*1236]);
 }
 cold.sort();hot.sort();println!("Rebuild {:?} cached {:?}",cold[15],hot[15]);
}
