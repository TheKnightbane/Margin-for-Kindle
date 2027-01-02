// The public key comes from the owner over USB. No network key discovery.
use super::*;
use std::sync::atomic::{AtomicBool,Ordering};
use std::process::Stdio;
const BUILD:u64=13;
const KEY:&str="release-public.pem";
const BASE:&str="https://github.com/TheKnightbane/Margin-for-Kindle/releases/latest/download/";
const MAX:u64=16*1024*1024;
static BUSY:AtomicBool=AtomicBool::new(false);
static CHANGED:AtomicBool=AtomicBool::new(false);
fn file(path:&Path,limit:u64)->Res<()>{
 let m=fs::symlink_metadata(path)?;
 if !m.is_file()||m.len()==0||m.len()>limit{return Err("Invalid update file size or type.".into())}Ok(())
}
fn digest(path:&Path)->Res<String>{
 file(path,MAX)?;
 let out=Command::new("openssl").args(["dgst","-sha256","-binary"]).arg(path).output().map_err(|_|"OpenSSL unavailable. Use a USB update.")?;
 if !out.status.success()||out.stdout.len()!=32{return Err("Could not verify file.".into())}
 Ok(out.stdout.iter().map(|v|format!("{v:02x}")).collect())
}
fn key_id(dir:&Path)->Res<String>{
 let path=dir.join(KEY);
 file(&path,8192).map_err(|_|"A trusted release key is required. Use USB for this preview.")?;
 if !fs::read(&path)?.starts_with(b"-----BEGIN PUBLIC KEY-----"){return Err("Expected a PEM public key.".into())}
 digest(&path)
}
fn manifest(dir:&Path,pin:&str)->Res<(u64,String)>{
 if pin.is_empty()||key_id(dir)?!=pin{return Err("Release key changed. Update cancelled.".into())}
 let doc=dir.join("release.json");let sig=dir.join("release.sig");
 file(&doc,4096)?;file(&sig,2048)?;
 let ok=Command::new("openssl").args(["dgst","-sha256","-verify"]).arg(dir.join(KEY)).arg("-signature").arg(sig).arg(&doc).stdout(Stdio::null()).status()?;
 if !ok.success(){return Err("Release signature failed. Update cancelled.".into())}
 let v:Value=serde_json::from_slice(&fs::read(doc)?)?;
 let hash=strv(&v,"sha256");
 if v["target"]!="PW5"||hash.len()!=64||!hash.bytes().all(|b|b.is_ascii_hexdigit()){return Err("Wrong device or invalid update.".into())}
 Ok((v["build"].as_u64().ok_or("Invalid release number")?,hash.into()))
}
fn fetch(remote:&str,local:&str,limit:u64)->Res<()>{
 let mut child=Command::new("curl").args(["-q","-fsSL","--proto","=https","--proto-redir","=https","--max-redirs","5","--connect-timeout","6","--max-time","45","--max-filesize",&limit.to_string(),&format!("{BASE}{remote}")]).stdout(Stdio::piped()).spawn().map_err(|_|"curl is unavailable. Use a USB update.")?;
 use std::io::Read;
 let result=(||->Res<u64>{
 let mut sink=fs::File::create_new(local)?;
 let n=std::io::copy(&mut child.stdout.take().ok_or("Network unavailable")?.take(limit+1),&mut sink)?;
 if n>limit||n==0{return Err("Download size is invalid.".into())}
 sink.sync_all()?;Ok(n)
 })();
 if result.is_err(){let _=child.kill();}
 let ok=child.wait()?.success();
 result?;
 if !ok{return Err("No signed release available or network unavailable.".into())}Ok(())
}
fn stage(pin:&str)->Res<bool>{
 let dir=Path::new(".");
 if key_id(dir)?!=pin{return Err("Release key changed.".into())}
 for name in ["release.json","release.sig","release.part","release.ready"]{let _=fs::remove_file(name);}
 fetch("margin-pw5.json","release.json",4096)?;
 fetch("margin-pw5.sig","release.sig",2048)?;
 let (build,hash)=manifest(dir,pin)?;
 if build<=BUILD{return Ok(false)}
 fetch("margin-pw5.bin","release.part",MAX)?;
 if digest(Path::new("release.part"))?!=hash{return Err("Update checksum failed.".into())}
 fs::rename("release.part","release.ready")?;Ok(true)
}
fn replace(dir:&Path,pin:&str,rollback:bool)->Res<()>{
 if dir.join("start-on-boot").exists(){return Err("Turn off Startup before updating or restoring.".into())}
 let exe=dir.join("margin");
 let (candidate,expected)=if rollback{
 (dir.join("previous.bin"),fs::read_to_string(dir.join("previous.sha256"))?)
 }else{
 let (build,hash)=manifest(dir,pin)?;
 if build<=BUILD{return Err("Refusing an old or identical build.".into())}
 (dir.join("release.ready"),hash)
 };
 if digest(&candidate)?!=expected{return Err("Wrong file checksum. Existing version kept.".into())}
 if !rollback{
 let old=digest(&exe)?;
 let tmp=dir.join("backup.part");
 fs::copy(&exe,&tmp)?;
 fs::File::open(&tmp)?.sync_all()?;
 if digest(&tmp)?!=old{return Err("Could not confirm backup.".into())}
 fs::rename(tmp,dir.join("previous.bin"))?;
 fs::write(dir.join("previous.sha256"),old)?;
 }
 use std::os::unix::fs::PermissionsExt;
 fs::set_permissions(&candidate,fs::Permissions::from_mode(0o755))?;
 if digest(&candidate)?!=expected{return Err("Update changed on disk.".into())}
 fs::rename(candidate,exe)?;
 Ok(())
}
pub fn status(p:&Value)->String{
 if portable::ENABLED{return "Margin Test   ·   USB only".into()}
 if CHANGED.load(Ordering::Acquire){return "Reopen Margin to switch versions".into()}
 if BUSY.load(Ordering::Acquire){return "Checking for signed releases…".into()}
 if Path::new("release.ready").is_file(){return "Download ready   ·   Verify and install".into()}
 if !Path::new(KEY).is_file(){return "USB updates   ·   Release key unavailable".into()}
 if p["auto_updates"]==true{"Automatic downloads on".into()}else{"Automatic downloads off".into()}
}
fn pin(p:&Value)->&str{strv(p,"release_pin")}
pub fn background(p:&Value){
 if p["auto_updates"]!=true||pin(p).is_empty()||!Path::new(KEY).is_file()||Path::new("release.ready").exists()||Path::new("start-on-boot").exists(){return}
 let now=activity::now();
 let last=fs::read_to_string("last-check").ok().and_then(|s|s.parse::<u64>().ok()).unwrap_or(0);
 if now.saturating_sub(last)<86400{return}
 let trusted=pin(p).to_owned();BUSY.store(true,Ordering::Release);
 if std::thread::Builder::new().spawn(move||{
 let note=match stage(&trusted){Ok(true)=>"Update ready".into(),Ok(false)=>"Up to date".into(),Err(e)=>e.to_string()};
 let _=fs::write("check-result",note);let _=fs::write("last-check",now.to_string());
 BUSY.store(false,Ordering::Release);
 }).is_err(){BUSY.store(false,Ordering::Release)}
}
fn install(p:&Value,rollback:bool)->Res<()>{
 if BUSY.load(Ordering::Acquire)||CHANGED.load(Ordering::Acquire){return Err("Reopen Margin before changing versions.".into())}
 replace(Path::new("."),pin(p),rollback)?;
 CHANGED.store(true,Ordering::Release);Ok(())
}
pub fn on_exit(p:&Value)->Res<()>{
 if p["auto_updates"]==true&&!CHANGED.load(Ordering::Acquire)&&!BUSY.load(Ordering::Acquire)&&Path::new("release.ready").exists()&&!Path::new("start-on-boot").exists(){
 install(p,false)?
 }Ok(())
}
pub fn show(d:&Display,f:&Fonts,p:&mut Value)->Res<()>{
 if portable::ENABLED{message(d,f,p["invert"]==true,"Margin Test","Use the Margin Test ZIP over USB. This build keeps network updates and automatic startup off.","Done")?;return Ok(())}
 let dark=p["invert"]==true;
 loop{
 if CHANGED.load(Ordering::Acquire){message(d,f,dark,"Updated","Exit and reopen Margin to use the installed version. Test it before turning Startup back on.","Done")?;return Ok(())}
 if BUSY.load(Ordering::Acquire){message(d,f,dark,"Updates","Checking in the background. Keep reading and come back later.","Done")?;return Ok(())}
 let ready=Path::new("release.ready").is_file();
 let rows=vec![("Automatic updates".into(),if p["auto_updates"]==true{"On   ·   Tap to turn off"}else{"Off   ·   Check daily at launch and install on exit"}.into()),
 (if ready{"Install downloaded update"}else{"Check for updates"}.into(),fs::read_to_string("check-result").unwrap_or_else(|_|"Only signed Paperwhite 5 releases".into())),
 ("Previous version".into(),if Path::new("previous.bin").is_file(){"Restore the last backup"}else{"No backup from an in-app update yet"}.into()),
 ("Release key".into(),if pin(p).is_empty(){"Set up verification over USB"}else{"Review or remove trusted key"}.into())];
 match choose(d,f,dark,"Updates",&status(p),&rows,"")?{
 10 if p["auto_updates"]==true=>{p["auto_updates"]=json!(false);save(p)?},
 10|11 if pin(p).is_empty()=>{message(d,f,dark,"USB updates","This preview has no built-in release key. Use the USB package until the publisher provides a verified public key and signed PW5 releases.","Done")?;},
 10|11 if Path::new("start-on-boot").exists()=>{message(d,f,dark,"Startup is on","Pause Startup before changing the app. The startup job checks the installed version.","Done")?;},
 10=>{if key_id(Path::new("."))?!=pin(p){return Err("Release key changed".into())}
 if message(d,f,dark,"Auto updates","Check GitHub at launch once a day. Install signed builds when you exit Margin. Checks pause when Startup is on. Keep a USB backup.","Turn on")?{p["auto_updates"]=json!(true);save(p)?;background(p)}},
 11 if ready=>{if message(d,f,dark,"Install update","Verify this download and back up the current app before switching versions?","Verify and install")?{install(p,false)?}},
 11=>{let mut s=Sheet::new(f,"Updates");s.label("Checking for a signed release…",800);if dark{for x in &mut s.c.px{*x=255-*x}}d.show_all(&s.c)?;
 if !stage(pin(p))?{message(d,f,dark,"Updates","No newer build found.","Done")?;}},
 12=>{if !Path::new("previous.bin").is_file(){message(d,f,dark,"No backup","The first in-app install will save a copy here.","Done")?;}
 else if message(d,f,dark,"Restore","Switch to your previous app and pause automatic updates? Your books stay in place.","Restore previous version")?{
 p["auto_updates"]=json!(false);save(p)?;install(p,true)?;let _=fs::remove_file("release.ready");}},
 13 if !pin(p).is_empty()=>{if message(d,f,dark,"Trusted key",&format!("SHA-256 of your trusted public key\n{}",pin(p).as_bytes().chunks(8).map(|c|String::from_utf8_lossy(c)).collect::<Vec<_>>().join(" ")),"Forget key and pause updates")?{p["auto_updates"]=json!(false);p["release_pin"]=Value::Null;save(p)?;let _=fs::remove_file("release.ready");}},
 13=>{let k=key_id(Path::new("."))?;if message(d,f,dark,"Release key",&format!("Check every group against the publisher’s fingerprint before trusting this key.\n{}",k.as_bytes().chunks(8).map(|c|std::str::from_utf8(c).unwrap()).collect::<Vec<_>>().join(" ")),"Fingerprint matches   ·   Trust key")?{p["release_pin"]=json!(k);save(p)?}},
 _=>return Ok(())
 }
 }
}

#[cfg(test)]
mod tests{
 use super::*;
 struct Sandbox(PathBuf);
 impl Drop for Sandbox{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
 #[test]fn verify_install_restore()->Res<()>{
  use std::os::unix::fs::DirBuilderExt;
  let root=std::env::temp_dir().join(format!("margin-updater-{}-{}",std::process::id(),activity::now()));
  fs::DirBuilder::new().mode(0o700).create(&root)?;
  let owned=Sandbox(root);let dir=&owned.0;
  let ssl=|args:&[&str]|{assert!(Command::new("openssl").current_dir(dir).args(args).stderr(Stdio::null()).status().unwrap().success())};
  ssl(&["genrsa","-out","test.pem","2048"]);
  ssl(&["rsa","-in","test.pem","-pubout","-out",KEY]);
  let k=key_id(dir)?;
  let ready=dir.join("release.ready");let exe=dir.join("margin");
  fs::write(&exe,b"local version")?;fs::write(&ready,b"signed update")?;
  let hash=digest(&ready)?;
  let sign=|target:&str,n:u64|{
   fs::write(dir.join("release.json"),json!({"target":target,"build":n,"sha256":hash}).to_string()).unwrap();
   ssl(&["dgst","-sha256","-sign","test.pem","-out","release.sig","release.json"]);
  };
  sign("PW5",BUILD);assert!(replace(dir,&k,false).is_err());
  sign("PW4",BUILD+1);assert!(replace(dir,&k,false).is_err());
  sign("PW5",BUILD+1);assert!(replace(dir,"wrong key",false).is_err());
  fs::write(dir.join("release.json"),b"changed")?;assert!(replace(dir,&k,false).is_err());
  sign("PW5",BUILD+1);fs::write(&ready,b"tampered")?;assert!(replace(dir,&k,false).is_err());
  fs::write(&ready,b"signed update")?;
  fs::write(dir.join("start-on-boot"),b"on")?;assert!(replace(dir,&k,false).is_err());
  fs::remove_file(dir.join("start-on-boot"))?;
  assert_eq!(fs::read(&exe)?,b"local version");
  replace(dir,&k,false)?;assert_eq!(fs::read(&exe)?,b"signed update");
  fs::write(dir.join("previous.bin"),b"tampered")?;assert!(replace(dir,&k,true).is_err());
  fs::write(dir.join("previous.bin"),b"local version")?;
  replace(dir,&k,true)?;assert_eq!(fs::read(&exe)?,b"local version");Ok(())
 }
}
