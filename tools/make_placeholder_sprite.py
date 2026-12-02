"""Generates a placeholder cat walk cycle: assets/cat_walk.png (4 frames, 64x64 each).

This is only meant for testing the engine. Replace assets/cat_walk.png with real
artwork using the same layout: one horizontal strip of square frames, the cat
facing right, RGBA 8-bit.

Usage: python3 tools/make_placeholder_sprite.py
Requires: Pillow
"""

from pathlib import Path
from PIL import Image, ImageDraw

REPO_ROOT = Path(__file__).resolve().parent.parent
SIZE = 64       # frame size in pixels
SCALE = 4      # draw at a larger size, then downscale for smooth edges
FRAMES = 4

RGBA = tuple[int, int, int, int]
Point = tuple[int, int]
Box = tuple[int, int, int, int]

BODY: RGBA = (232, 140, 52, 255)
DARK: RGBA = (60, 40, 30, 255)
PINK: RGBA = (240, 150, 160, 255)
TRANSPARENT: RGBA = (0, 0, 0, 0)


def pt(x: int, y: int) -> Point:
    return (x * SCALE, y * SCALE)


def box(x0: int, y0: int, x1: int, y1: int) -> Box:
    return (x0 * SCALE, y0 * SCALE, x1 * SCALE, y1 * SCALE)


def draw_frame(index: int) -> Image.Image:
    image = Image.new("RGBA", (SIZE * SCALE, SIZE * SCALE), TRANSPARENT)
    draw = ImageDraw.Draw(image)

    bob = (0, -1, 0, -1)[index]      # vertical body movement
    swing = (-4, 0, 4, 0)[index]     # horizontal leg movement

    # Tail
    draw.line(
        [pt(14, 36 + bob), pt(8, 30 + bob), pt(8, 20 + bob)],
        fill=BODY,
        width=4 * SCALE,
        joint="curve",
    )

    # Legs: two pairs swinging in opposite directions
    for x, dx in ((18, swing), (36, swing), (24, -swing), (42, -swing)):
        draw.line([pt(x, 44), pt(x + dx, 57)], fill=BODY, width=4 * SCALE)

    # Body and head
    draw.ellipse(box(12, 28 + bob, 46, 47 + bob), fill=BODY)
    draw.ellipse(box(38, 17 + bob, 58, 37 + bob), fill=BODY)

    # Ears
    draw.polygon([pt(40, 22 + bob), pt(42, 11 + bob), pt(48, 19 + bob)], fill=BODY)
    draw.polygon([pt(48, 19 + bob), pt(54, 11 + bob), pt(56, 23 + bob)], fill=BODY)

    # Eye and nose
    draw.ellipse(box(50, 24 + bob, 53, 28 + bob), fill=DARK)
    draw.ellipse(box(55, 29 + bob, 58, 31 + bob), fill=PINK)

    return image.resize((SIZE, SIZE), Image.Resampling.LANCZOS)  # pyright: ignore[reportUnknownMemberType]


def main() -> None:
    output_path = REPO_ROOT / "assets" / "cat_walk.png"
    output_path.parent.mkdir(parents=True, exist_ok=True)

    sheet = Image.new("RGBA", (SIZE * FRAMES, SIZE), TRANSPARENT)
    for i in range(FRAMES):
        sheet.paste(draw_frame(i), (i * SIZE, 0))

    sheet.save(output_path, optimize=True)
    print(f"Wrote {output_path} {sheet.size}")


if __name__ == "__main__":
    main()