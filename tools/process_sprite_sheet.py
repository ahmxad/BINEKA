#!/usr/bin/env python3
"""Turns AI-generated sprite sheets (a cat on a flat magenta background) into
game-ready strips: transparent background, N frames of SIZE x SIZE pixels.

Cats are separated by their shape, so frames may touch or overlap each other
in the source image. All sheets given in one run share the same scale, so a
cat keeps the same size in every state. Run it with every state of one cat
at once.

Usage:
    python tools/process_sprite_sheet.py OUT_DIR SHEET[:FRAMES] [SHEET[:FRAMES] ...]

FRAMES is the number of cats in the sheet (default 4), e.g. walk8.png:8
"""

import argparse
import sys
from dataclasses import dataclass
from pathlib import Path

import numpy as np
from PIL import Image
from scipy import ndimage

DEFAULT_FRAMES = 4
SIZE = 64
PADDING = 2
PREVIEW_ZOOM = 4
KEY = np.array([255.0, 0.0, 255.0])

# Magenta strength (0..1): below LOW the pixel is fully opaque, above HIGH it
# is fully background. In between it is an anti-aliased edge pixel.
LOW = 60.0 / 255.0
HIGH = 0.8
# Pixels at least this opaque (0..255) are used to tell the cats apart.
SOLID_ALPHA = 128
# Blobs with fewer solid pixels than this are noise, not a cat.
MIN_CAT_PIXELS = 500
# Pixels this close to a cat's solid pixels are kept (its anti-aliased edge).
EDGE_REACH = 2
CONNECT_8 = np.ones((3, 3), dtype=bool)


@dataclass
class Frame:
    image: Image.Image
    top: int  # source row of the first visible pixel
    bottom: int  # source row just below the last visible pixel


def remove_background(image):
    """Returns an RGBA array with the magenta background made transparent."""
    rgb = np.asarray(image.convert("RGB"), dtype=np.float32)
    red, green, blue = rgb[..., 0], rgb[..., 1], rgb[..., 2]

    strength = np.clip((np.minimum(red, blue) - green) / 255.0, 0.0, 1.0)
    background = np.where(strength < LOW, 0.0, strength)
    background = np.where(background > HIGH, 1.0, background)
    alpha = 1.0 - background

    # Remove the magenta that bled into the anti-aliased edge pixels.
    opaque = np.maximum(alpha, 1e-3)[..., None]
    color = np.clip((rgb - background[..., None] * KEY) / opaque, 0, 255)

    return np.dstack([color, alpha * 255.0]).round().astype(np.uint8)


def load_frames(path, count):
    """Cuts `count` cats out of a sheet, ordered from left to right."""
    rgba = remove_background(Image.open(path))
    solid = rgba[..., 3] >= SOLID_ALPHA

    labels, total = ndimage.label(solid, structure=CONNECT_8)
    sizes = ndimage.sum(solid, labels, range(1, total + 1))
    boxes = ndimage.find_objects(labels)
    found = [i + 1 for i, size in enumerate(sizes) if size >= MIN_CAT_PIXELS]

    if len(found) != count:
        sys.exit(
            f"{path.name}: found {len(found)} cats, expected {count}. "
            f"Blob sizes in pixels: {sorted(int(s) for s in sizes)}. "
            f"Generate the sheet again."
        )

    found.sort(key=lambda label: boxes[label - 1][1].start)

    frames = []
    for label in found:
        # Keep this cat and its edge only, not a neighbour that overlaps its
        # bounding box.
        reach = ndimage.binary_dilation(
            labels == label, structure=CONNECT_8, iterations=EDGE_REACH
        )
        rows, cols = np.where(reach)
        top, bottom = int(rows.min()), int(rows.max()) + 1
        left, right = int(cols.min()), int(cols.max()) + 1

        crop = rgba[top:bottom, left:right].copy()
        crop[..., 3] = np.where(reach[top:bottom, left:right], crop[..., 3], 0)
        frames.append(Frame(Image.fromarray(crop), top, bottom))
    return frames


def compose_strip(frames, scale, anchor):
    """Places the frames side by side, all standing on the same ground line."""
    ground = max(frame.bottom for frame in frames)
    strip = Image.new("RGBA", (SIZE * len(frames), SIZE), (0, 0, 0, 0))

    for index, frame in enumerate(frames):
        width = max(1, round(frame.image.width * scale))
        height = max(1, round(frame.image.height * scale))
        small = frame.image.resize((width, height), Image.Resampling.LANCZOS)

        if anchor == "front":
            x = SIZE - PADDING - width
        else:
            x = (SIZE - width) // 2
        lift = round((ground - frame.bottom) * scale)
        y = max(SIZE - PADDING - lift - height, 0)
        strip.paste(small, (index * SIZE + max(x, 0), y))
    return strip


def save_preview(strips, path):
    """Shows all strips enlarged on a grey background."""
    zoom = PREVIEW_ZOOM
    width = max(strip.width for strip in strips) * zoom
    height = SIZE * zoom
    sheet = Image.new("RGBA", (width, height * len(strips)), (110, 110, 110, 255))
    for row, strip in enumerate(strips):
        big = strip.resize(
            (strip.width * zoom, height), Image.Resampling.NEAREST
        )
        sheet.alpha_composite(big, (0, row * height))
    sheet.save(path)


def parse_sheet(text):
    """Splits 'file.png:8' into (Path('file.png'), 8)."""
    name, separator, count = text.rpartition(":")
    if separator and count.isdigit():
        return Path(name), int(count)
    return Path(text), DEFAULT_FRAMES


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("out_dir", type=Path)
    parser.add_argument("sheets", nargs="+", help="SHEET[:FRAMES]")
    parser.add_argument("--anchor", choices=["front", "center"], default="front")
    args = parser.parse_args()

    sheets = {}
    for text in args.sheets:
        path, count = parse_sheet(text)
        sheets[path] = load_frames(path, count)
        print(f"{path.name}: {count} frames")

    max_width = max(f.image.width for frames in sheets.values() for f in frames)
    max_height = max(
        max(f.bottom for f in frames) - min(f.top for f in frames)
        for frames in sheets.values()
    )
    scale = min(
        (SIZE - 2 * PADDING) / max_width,
        (SIZE - 2 * PADDING) / max_height,
    )
    print(f"scale {scale:.4f} (largest cat {max_width}x{max_height} px in the source)")

    args.out_dir.mkdir(parents=True, exist_ok=True)
    strips = []
    for path, frames in sheets.items():
        strip = compose_strip(frames, scale, args.anchor)
        target = args.out_dir / f"{path.stem}.png"
        strip.save(target)
        strips.append(strip)
        print(f"wrote {target}")

    save_preview(strips, args.out_dir / "preview.png")
    print(f"wrote {args.out_dir / 'preview.png'}")


if __name__ == "__main__":
    main()
