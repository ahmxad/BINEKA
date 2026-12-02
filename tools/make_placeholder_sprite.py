"""Generates a placeholder cat walk cycle: assets/cat_walk.png (4 frames, 64x64 each).

This is only meant for testing the engine. Replace assets/cat_walk.png with real
artwork using the same layout: one horizontal strip of square frames, the cat
facing right, RGBA 8-bit.

Usage (from the repository root):  python3 tools/make_placeholder_sprite.py
Requires: Pillow
"""
from PIL import Image, ImageDraw

SIZE = 64      # frame size in pixels
SCALE = 4      # draw at a larger size, then downscale for smooth edges
FRAMES = 4
BODY = (232, 140, 52, 255)
DARK = (60, 40, 30, 255)
PINK = (240, 150, 160, 255)


def scaled(*values):
    return [v * SCALE for v in values]


def draw_frame(index: int) -> Image.Image:
    image = Image.new("RGBA", (SIZE * SCALE, SIZE * SCALE), (0, 0, 0, 0))
    d = ImageDraw.Draw(image)
    bob = [0, -1, 0, -1][index]       # vertical body movement
    swing = [-4, 0, 4, 0][index]      # horizontal leg movement

    # Tail
    d.line(scaled(14, 36 + bob, 8, 30 + bob, 8, 20 + bob),
           fill=BODY, width=4 * SCALE, joint="curve")
    # Legs: two pairs swinging in opposite directions
    for x, dx in ((18, swing), (36, swing), (24, -swing), (42, -swing)):
        d.line(scaled(x, 44, x + dx, 57), fill=BODY, width=4 * SCALE)
    # Body and head
    d.ellipse(scaled(12, 28 + bob, 46, 47 + bob), fill=BODY)
    d.ellipse(scaled(38, 17 + bob, 58, 37 + bob), fill=BODY)
    # Ears
    d.polygon(scaled(40, 22 + bob, 42, 11 + bob, 48, 19 + bob), fill=BODY)
    d.polygon(scaled(48, 19 + bob, 54, 11 + bob, 56, 23 + bob), fill=BODY)
    # Eye and nose
    d.ellipse(scaled(50, 24 + bob, 53, 28 + bob), fill=DARK)
    d.ellipse(scaled(55, 29 + bob, 58, 31 + bob), fill=PINK)

    return image.resize((SIZE, SIZE), Image.LANCZOS)


sheet = Image.new("RGBA", (SIZE * FRAMES, SIZE), (0, 0, 0, 0))
for i in range(FRAMES):
    sheet.paste(draw_frame(i), (i * SIZE, 0))
sheet.save("assets/cat_walk.png", optimize=True)
print("Wrote assets/cat_walk.png", sheet.size)
