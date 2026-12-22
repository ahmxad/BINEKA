#!/usr/bin/env python3
"""Makes the Windows and macOS application icons from the first frame of the
orange cat.

Usage (from the project root):
    python tools/make_icons.py
"""

import io
import struct
from pathlib import Path

from PIL import Image

SHEET = Path("assets/cats/mango_idle.png")
OUT = Path("assets/icons")
# Types of the PNG images inside an .icns file, by side length.
ICNS_TYPES = {128: b"ic07", 256: b"ic08", 512: b"ic09", 1024: b"ic10"}


def app_icon():
    """The cat without its empty surroundings, centered in a square."""
    sheet = Image.open(SHEET).convert("RGBA")
    frame = sheet.crop((0, 0, sheet.height, sheet.height))
    cat = frame.crop(frame.getbbox())
    side = max(cat.size) + 2
    icon = Image.new("RGBA", (side, side))
    icon.paste(cat, ((side - cat.width) // 2, (side - cat.height) // 2))
    return icon


def resized(icon, side):
    smaller = side < icon.width
    return icon.resize((side, side), Image.LANCZOS if smaller else Image.NEAREST)


def main():
    icon = app_icon()
    OUT.mkdir(parents=True, exist_ok=True)

    sizes = [16, 24, 32, 48, 64, 256]
    images = [resized(icon, side) for side in sizes]
    images[-1].save(
        OUT / "bineka.ico",
        sizes=[(side, side) for side in sizes],
        append_images=images[:-1],
    )

    chunks = b""
    for side, kind in ICNS_TYPES.items():
        png = io.BytesIO()
        resized(icon, side).save(png, "PNG", optimize=True)
        chunks += kind + struct.pack(">I", len(png.getvalue()) + 8) + png.getvalue()
    (OUT / "bineka.icns").write_bytes(b"icns" + struct.pack(">I", len(chunks) + 8) + chunks)


if __name__ == "__main__":
    main()
