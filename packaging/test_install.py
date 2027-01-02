"""Offline USB merge and launcher smoke tests. Never run the device binary."""
from pathlib import Path
import hashlib
import io
import json
import os
import subprocess
import tempfile
import xml.etree.ElementTree as ET
import zipfile

ROOT = Path(__file__).resolve().parents[1]
ENTRY = "documents/Margin.sh"
BASE = "extensions/margin/"
FULL = "Margin-0.14-Kindle.zip"
SHORT = "Margin-Library-Shortcut.zip"


def snapshot(root):
    return {p.relative_to(root): p.read_bytes() for p in root.rglob("*") if p.is_file()}


def check_launch(root):
    app = root/BASE
    tools = root/"mock"
    tools.mkdir()
    for p in [root/ENTRY, app/"start.sh"]:
        text = p.read_text().replace("/mnt/us", str(root)).replace("/proc/cpuinfo", str(root/"cpu"))
        p.write_text(text)
    (root/"cpu").write_text("Features : vfpv3 neon\n")
    (tools/"uname").write_text('#!/bin/sh\necho "$ARCH"\n')
    (tools/"pidof").write_text('#!/bin/sh\nexit "$PID_STATUS"\n')
    (tools/"eips").write_text("#!/bin/sh\nexit 0\n")
    binary = app/"margin"
    binary.write_text('#!/bin/sh\necho "$PWD $1 $DISPLAY" >> ran\n')
    for p in [*tools.iterdir(), binary]:
        p.chmod(0o755)
    env = dict(PATH=str(tools)+":/bin:/usr/bin", ARCH="armv7l", PID_STATUS="1")
    def run(script, expected=0):
        r = subprocess.run(["/bin/sh", str(script)], env=env, cwd=root, capture_output=True)
        assert r.returncode == expected, r
    run(root/ENTRY)
    run(app/"start.sh")
    env["PID_STATUS"] = "0"
    run(root/ENTRY)
    env.update(PID_STATUS="1", ARCH="other")
    run(root/ENTRY, 1)
    env.update(ARCH="armv7l")
    (root/"cpu").write_text("Features : none\n")
    run(root/ENTRY, 1)
    (app/"start.sh").unlink()
    run(root/ENTRY, 1)
    assert (app/"ran").read_text().splitlines() == [str(app)+" --home :0"]*2


def verify():
    digests = {name: h for h, name in (s.split() for s in (ROOT/"SHA256SUMS").read_text().splitlines() if s)}
    for file in (FULL, SHORT):
        assert hashlib.sha256((ROOT/"downloads"/file).read_bytes()).hexdigest() == digests[file]
    with zipfile.ZipFile(ROOT/"downloads"/FULL) as full, zipfile.ZipFile(ROOT/"downloads"/SHORT) as short:
        assert short.namelist() == [ENTRY] and short.read(ENTRY) == full.read(ENTRY)
        expected = {ENTRY} | {BASE+name for name in ("start.sh", "config.xml", "menu.json",
                    "margin", "Guide.md", "source.zip", "landscape.png", "LICENSE", "artwork/", "dictionaries/")}
        assert set(full.namelist()) == expected and len(full.namelist()) == len(expected)
        assert full.testzip() is None
        for name in (ENTRY, BASE+"start.sh", BASE+"margin"):
            assert (full.getinfo(name).external_attr >> 16) & 0o111
            if name.endswith(".sh"):
                assert b"\r" not in full.read(name)
                subprocess.run(["/bin/sh", "-n"], input=full.read(name), check=True)
        with zipfile.ZipFile(io.BytesIO(full.read(BASE+"source.zip"))) as src:
            assert src.read("source/src/boot.sh") == (ROOT/"source/src/boot.sh").read_bytes()
            assert src.read("source/src/phone.html") == (ROOT/"source/src/phone.html").read_bytes()
            assert src.read("MARGIN-0.14.md") == full.read(BASE+"Guide.md")
            assert src.testzip() is None
        menu = json.loads(full.read(BASE+"menu.json"))["items"][0]
        assert menu["params"] == "/mnt/us/"+BASE+"start.sh"
        assert ET.fromstring(full.read(BASE+"config.xml")).findtext("menus/menu") == "menu.json"
        with tempfile.TemporaryDirectory() as d:
            root = Path(d).resolve()
            full.extractall(root)
            check_launch(root)
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            previous = ROOT/"downloads/Margin-0.13-PW5-Preview.zip"
            if previous.exists():
                with zipfile.ZipFile(previous) as old:
                    old.extractall(root/"extensions")
                assert (root/BASE/"margin").is_file()
            for name in ["preferences.json", "companion.json", "catalog.json", "start-on-boot",
                         "artwork/example.png", "dictionaries/example.tsv", "covers/01.png"]:
                p = root/BASE/name
                p.parent.mkdir(parents=True, exist_ok=True)
                p.write_bytes(b"saved fixture")
            (root/"documents").mkdir()
            (root/"documents/story.epub").write_bytes(b"story")
            original = snapshot(root)
            short.extractall(root)
            assert snapshot(root) == {**original, Path(ENTRY): short.read(ENTRY)}
            full.extractall(root)
            for name, data in original.items():
                if str(name) not in expected:
                    assert (root/name).read_bytes() == data
    print("PASS: checksums, paths, shell, source, both launchers, duplicate and failure cases, data and startup markers")


if __name__ == "__main__":
    verify()
