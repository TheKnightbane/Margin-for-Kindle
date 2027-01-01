"""Create a manual-only experimental KUAL build from the exact public 0.9 ZIP."""
import hashlib, pathlib, shutil, subprocess, sys, zipfile
P = pathlib.Path
archive = P("Margin-0.9-PW5.zip")
if hashlib.sha256(archive.read_bytes()).hexdigest() != "7eaccdd2b967e402f99f962651058f0d7725d19d2878101893bf6d5bd1a6df54":
    sys.exit("Expected the original Margin-0.9-PW5.zip. Check SHA256SUMS.")
if len(sys.argv)!=3 or not all(s.isascii() and s.isdigit() for s in sys.argv[1:]):
    sys.exit("Usage: python3 port.py WIDTH HEIGHT")
w,h=map(int,sys.argv[1:])
if not (600<=w<h<=2200 and abs(w/h-.75)<=.03):
    sys.exit("Only near-3:4 portrait screens, width >=600 and height <=2200.")
out=P("margin-test")
if out.exists() or out.is_symlink():
    sys.exit("Move your previous margin-test folder before rebuilding.")
out.mkdir()
with zipfile.ZipFile(archive) as z:
    for name in z.namelist():
        if name.startswith("margin/") and not name.endswith("/") and name!="margin/margin":
            f=out/name[7:]
            f.parent.mkdir(exist_ok=True,parents=True)
            f.write_bytes(z.read(name))
source=out/"source"
src=source/"src"
def edit(path,old,new):
    text=path.read_text(encoding="utf8")
    if old not in text: sys.exit("Source mismatch: "+str(path))
    path.write_text(text.replace(old,new),encoding="utf8")
edit(out/"config.xml","<name>Margin</name>","<name>Margin Test</name>")
edit(out/"config.xml","<id>margin</id>","<id>margin-test</id>")
edit(out/"menu.json",'"name":"Margin"', '"name":"Margin Test"')
for path in (out/"menu.json",out/"start.sh"):
    edit(path,"/mnt/us/extensions/margin","/mnt/us/extensions/margin-test")
main=src/"main.rs"
edit(main,"org.leanlauncher.marginpw5","org.leanlauncher.margintest")
edit(main,"let _sleep=wallpaper::listen();","")
edit(main,'preferences::startup(&d,&f,a.prefs["invert"]==true)?;', 'a.msg="Manual launch only".into();')
edit(src/"preferences.rs",'"Start on boot"','"Manual launch only"')
(src/"boot.sh").write_text("exit 1\n")
edit(main,"let mut zsession=direct::Session::restore();","let mut zsession=direct::Session::default();")
edit(main,'let result=zbooks::run(&d,&f,&mut a.prefs,&mut zsession);','let result:Res<bool>=Err("Online accounts disabled for display tests".into());')
edit(main,'let mut zsession=direct::Session::default();','')
edit(main,'if (w,h)!=(1236,1648) { return Err("Expected PW5 portrait display".into()); }',
     'if (w,h)!=(TW as u16,TH as u16) { return Err(format!("Unexpected X11 size {}x{}",w,h).into()); }')
for path in src.glob("*.rs"):
    text=path.read_text()
    for method in ("wait_for_event","poll_for_event"):
        text=text.replace("d.conn."+method+"()","d."+method+"()")
    path.write_text(text)
edit(main,"impl Display {",f"const TW:usize={w};\nconst TH:usize={h};\n"+r"""
fn logical(p:usize, target:usize, source:usize)->usize { (2*p+1)*source/(2*target) }
#[test]
fn port_edges(){
    for (target,source) in [(TW,1236),(TH,1648)] {
        for p in 0..target {
            let v=logical(p,target,source);
            assert!(v<source);
            assert!(v*target/source<=p && p<((v+1)*target).div_ceil(source));
        }
    }
}
impl Display {
    fn translate(&self,mut event:Event)->Option<Event>{
        if let Event::ButtonPress(e)|Event::ButtonRelease(e)=&mut event {
            if e.event_x as usize>=TW || e.event_y as usize>=TH {return None}
            e.event_x=logical(e.event_x as usize,TW,1236) as i16;
            e.event_y=logical(e.event_y as usize,TH,1648) as i16;
        }
        Some(event)
    }
    fn wait_for_event(&self)->Res<Event>{
        loop { if let Some(e)=self.translate(self.conn.wait_for_event()?) {return Ok(e)} }
    }
    fn poll_for_event(&self)->Res<Option<Event>>{
        Ok(self.conn.poll_for_event()?.and_then(|e|self.translate(e)))
    }
""")
edit(main,'let (x, w) = (a.x as usize, a.w as usize);',r"""
            if a.x<0 || a.y<0 || a.w<=0 || a.h<=0 || a.x+a.w>1236 || a.y+a.h>1648 ||
                (c.w,c.h)!=(1236,1648) {return Err("Invalid logical region".into())}
            let x=a.x as usize*TW/1236;
            let w=((a.x+a.w) as usize*TW).div_ceil(1236)-x;
""")
edit(main,'(a.y as usize, (a.y + a.h) as usize)','(a.y as usize*TH/1648, ((a.y+a.h) as usize*TH).div_ceil(1648))')
edit(main,'let src = &c.px[(y + r) * c.w + x..][..w];','let src = &c.px[logical(y+r,TH,1648)*c.w..];')
edit(main,'for (i, &v) in src.iter().enumerate() {','for i in 0..w { let v=src[logical(x+i,TW,1236)];')
target="armv7-unknown-linux-musleabihf"
build=out.resolve().parent/("port-target-"+str(w)+"-"+str(h))
for args in [["test","port_edges"],["build","--target",target]]:
    subprocess.run(["cargo",*args,"--target-dir",str(build),"--release","--locked"],cwd=source,check=True)
shutil.copy(build/target/"release"/"lean-launcher",out/"margin")
(out/"start.sh").chmod(0o755)
print("Built margin-test. Copy only this folder into extensions. Do not enable startup.")
