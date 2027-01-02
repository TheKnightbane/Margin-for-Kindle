"""Owner tool. Pass the built PW5 binary, next build number, private key path and an unused output directory."""
import argparse,hashlib,json,pathlib,subprocess
def main():
 parser=argparse.ArgumentParser(description=__doc__)
 parser.add_argument('binary',type=pathlib.Path)
 parser.add_argument('build',type=int)
 parser.add_argument('private_key',type=pathlib.Path)
 parser.add_argument('destination',type=pathlib.Path)
 args=parser.parse_args()
 raw=args.binary.read_bytes()
 if not 0 < args.build < 2**64 or len(raw)>16*1024**2 or raw[:6]!=b'\x7fELF\x01\x01' or raw[18:20]!=b'\x28\x00':
  parser.error("Expected a PW5 ARM binary and a positive build number.")
 out=args.destination
 out.mkdir(mode=0o700)
 (out/'margin-pw5.bin').write_bytes(raw)
 doc=out/'margin-pw5.json'
 doc.write_text(json.dumps(dict(target="PW5",build=args.build,sha256=hashlib.sha256(raw).hexdigest()),sort_keys=True)+'\n')
 subprocess.run(['openssl','dgst','-sha256','-sign',args.private_key,'-out',out/'margin-pw5.sig',doc],check=True)
if __name__=='__main__':main()
