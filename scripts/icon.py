#!/usr/bin/env python3
"""Makes the app's icons from app/icon/icon.svg: icon.icns for a Mac, icon.ico for a Windows installer, and icon.res, which puts the
same picture in the Windows program; and the picture for the Mac installer's first page. Run it after changing the drawing. Needs a Mac: it uses sips and iconutil."""
import os, struct, subprocess, tempfile
from pathlib import Path

os.chdir(Path(__file__).resolve().parent.parent / "app/icon")
PICTURE = Path("../../scripts/release/mac/logo.png")
with tempfile.TemporaryDirectory() as d:
    def png(size):
        out = Path(d, f"{size}.png")
        if not out.exists():
            subprocess.run(["sips", "-s", "format", "png", "-z", str(size), str(size), "icon.svg", "--out", out], check=True, capture_output=True)
        return out
    folder = Path(d, "icon.iconset")
    folder.mkdir()
    for size in (16, 32, 128, 256, 512):
        for scale in (1, 2):
            Path(folder, f"icon_{size}x{size}{'@2x' if scale == 2 else ''}.png").write_bytes(png(size * scale).read_bytes())
    subprocess.run(["iconutil", "-c", "icns", folder, "-o", "icon.icns"], check=True)
    PICTURE.write_bytes(png(192).read_bytes())   # shown 96 points wide
    pictures = [(s, png(s).read_bytes()) for s in (16, 24, 32, 48, 64, 256)]

# (width, height, colours, 0, planes, bits, bytes), then where it is: in the file, or a resource's number
head = struct.pack("<HHH", 0, 1, len(pictures))
entry = lambda s, p: struct.pack("<BBBBHHI", s % 256, s % 256, 0, 0, 1, 32, len(p))
at, ico = len(head) + 16 * len(pictures), head
for s, p in pictures:
    ico += entry(s, p) + struct.pack("<I", at)
    at += len(p)
Path("icon.ico").write_bytes(ico + b"".join(p for _, p in pictures))


def resource(kind, name, data):
    names = struct.pack("<HHHH", 0xFFFF, kind, 0xFFFF, name)
    # version, memory flags (movable, pure, discardable), US English, version, characteristics
    r = struct.pack("<II", len(data), 32) + names + struct.pack("<IHHII", 0, 0x1030, 0x409, 0, 0) + data
    return r + b"\0" * (-len(r) % 4)


ICON, GROUP = 3, 14
res = resource(0, 0, b"") + b"".join(resource(ICON, i + 1, p) for i, (_, p) in enumerate(pictures))
res += resource(GROUP, 1, head + b"".join(entry(s, p) + struct.pack("<H", i + 1) for i, (s, p) in enumerate(pictures)))
Path("icon.res").write_bytes(res)
print("made", ", ".join(f"{f.name} {f.stat().st_size // 1000} kB" for f in (Path("icon.icns"), Path("icon.ico"), Path("icon.res"), PICTURE)))
