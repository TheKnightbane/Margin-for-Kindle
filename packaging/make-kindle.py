"""Build a fresh-install archive and an additive shortcut for existing installs."""
import hashlib
import io
from pathlib import Path
import sys
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "downloads"
APP = "extensions/margin/"
ENTRY = "documents/Margin.sh"
FULL = "Margin-0.14-Kindle.zip"
SHORT = "Margin-Library-Shortcut.zip"
LAUNCHERS = [ENTRY, APP+"config.xml", APP+"menu.json", APP+"start.sh"]


def archive(entries):
    stream = io.BytesIO()
    with ZipFile(stream, "w") as out:
        for name, data in sorted(entries.items()):
            info = ZipInfo(name, (2027, 1, 1, 0, 0, 0))
            info.create_system = 3
            executable = name.endswith(".sh") or name == APP+"margin"
            info.external_attr = (0o100755 if executable else 0o100644) << 16
            if name.endswith("/"):
                info.external_attr = (0o40755 << 16) | 0x10
            out.writestr(info, data, compress_type=ZIP_DEFLATED, compresslevel=9)
    return stream.getvalue()


def source():
    files = ["source/"+f for f in ("Cargo.toml", "Cargo.lock", "LICENSE",
             "jpeg-decoder-LICENSE-MIT", ".cargo/config.toml", "RELEASING.md",
             "src/boot.sh", "src/phone.html", "src/reader/sample.epub")]
    files.extend(str(p.relative_to(ROOT)) for p in (ROOT/"source/src").rglob("*.rs")
                 if not p.name.startswith(".") and p.name != "updates.rs")
    files.extend("packaging/library/"+f for f in LAUNCHERS)
    files.extend(["packaging/make-kindle.py", "packaging/test_install.py", "Citadel.png", "MARGIN-0.14.md", "LICENSE"])
    return archive({name: (ROOT/name).read_bytes() for name in files})


def build(binary):
    if binary[:6] != b"\x7fELF\x01\x01" or binary[18:20] != b"\x28\x00":
        raise ValueError("Expected a 32-bit little-endian ARM binary")
    build_files = {f: (ROOT/"packaging/library"/f).read_bytes() for f in LAUNCHERS}
    build_files.update({APP+"margin": binary, APP+"landscape.png": (ROOT/"Citadel.png").read_bytes(),
                        APP+"artwork/": b"", APP+"dictionaries/": b"",
                        APP+"Guide.md": (ROOT/"MARGIN-0.14.md").read_bytes(), APP+"source.zip": source(), APP+"LICENSE": (ROOT/"LICENSE").read_bytes()})
    OUT.mkdir(exist_ok=True)
    sums = ROOT/"SHA256SUMS"
    old = sums.read_text().splitlines() if sums.exists() else []
    lines = []
    for name, data in [(FULL, archive(build_files)), (SHORT, archive({ENTRY: build_files[ENTRY]}))]:
        (OUT/name).write_bytes(data)
        lines.append(hashlib.sha256(data).hexdigest()+"  "+name)
        print(name, len(data), "bytes")
    sums.write_text("\n".join(lines+[s for s in old if s and s.split()[-1] not in (FULL, SHORT)])+"\n")


if __name__ == "__main__":
    build(Path(sys.argv[1]).read_bytes())
