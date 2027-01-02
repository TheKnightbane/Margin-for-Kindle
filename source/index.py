import concurrent.futures,hashlib,json,os,pathlib,posixpath,subprocess,tempfile,zipfile,urllib.parse,xml.etree.ElementTree as ET,sys
from pathlib import Path
root=Path(sys.argv[1])
out=Path(sys.argv[2])
(out/'covers').mkdir(exist_ok=True,parents=True)
def parse(z,name):
 f=z.getinfo(name)
 if f.file_size>3000000:raise ValueError()
 data=z.read(name)
 if b'<!ENTITY' in data:raise ValueError()
 return ET.fromstring(data)
def read(p):
 name='/mnt/us/'+p.relative_to(root).as_posix()
 h=14695981039346656037
 for x in name.encode():h=((h^x)*1099511628211)%2**64
 dest=out/'covers'/('%016x.png'%h)
 data={}
 try:
  with zipfile.ZipFile(p) as z:
   opf=parse(z,'META-INF/container.xml').find('.//{*}rootfile').get('full-path')
   doc=parse(z,opf)
   for k,n in [('title','title'),('creator','author')]:
    data[n]=(doc.findtext('.//{*}'+k) or '').strip()[:256]
   key=next((a.get('content') for a in doc.findall('.//{*}meta') if a.get('name')=='cover'),None)
   candidates=[]
   for i in doc.findall('.//{*}item'):
    if i.get('media-type') not in ['image/jpeg','image/png','image/webp']:continue
    href=i.get('href','')
    if 'cover-image' in i.get('properties','') or key and i.get('id')==key:priority=0
    elif 'cover' in posixpath.basename(href).lower():priority=1
    else:continue
    candidates.append((priority,posixpath.normpath(posixpath.join(posixpath.dirname(opf),urllib.parse.unquote(href)))))
   if candidates:
    img=min(candidates)[1]
    if z.getinfo(img).file_size<=12000000:
     with tempfile.TemporaryDirectory() as td:
      src=Path(td)/'cover';src.write_bytes(z.read(img))
      subprocess.run(['sips','-s','format','png','-Z','375',str(src),'--out',str(dest)],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL,timeout=10,check=True)
 except Exception:pass
 return name,data,dest.is_file()
paths=[p for folder in ['Books','documents'] for p in (root/folder).rglob('*') if p.suffix.lower()=='.epub' and not p.name.startswith('.') and not p.is_symlink() and p.is_file()]
with concurrent.futures.ThreadPoolExecutor(4) as pool:records=list(pool.map(read,paths))
(out/'catalog.json').write_text(json.dumps({k:v for k,v,_ in records},ensure_ascii=False))
print('EPUBs',len(records),'covers',sum(r[2] for r in records),'titles',sum(bool(r[1].get('title')) for r in records))
