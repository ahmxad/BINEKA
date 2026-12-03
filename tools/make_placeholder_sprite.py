"""Generates placeholder sprite sheets for the built-in cats.

For every cat it writes two files into assets/cats/:

    <id>_walk.png   walk cycle (4 frames, 64x64 each)
    <id>_react.png  reaction played when the cat is clicked (4 frames)

This is only meant for testing the engine. Replace the PNGs with real artwork
using the same layout: one horizontal strip of square frames, the cat facing
right, RGBA 8-bit.

Usage: python3 tools/make_placeholder_sprite.py
Requires: Python 3.9+ and Pillow
"""

from dataclasses import dataclass
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

REPO_ROOT = Path(__file__).resolve().parent.parent
OUTPUT_DIR = REPO_ROOT / "assets" / "cats"
SIZE = 64        # frame size in pixels
SCALE = 4        # draw at a larger size, then downscale for smooth edges
FRAMES = 4

RGBA = tuple[int, int, int, int]
Point = tuple[int, int]
Box = tuple[int, int, int, int]

OUTLINE: RGBA = (58, 46, 42, 255)
DARK: RGBA = (60, 40, 30, 255)
PINK: RGBA = (240, 150, 160, 255)
HEART: RGBA = (236, 84, 128, 255)
TRANSPARENT: RGBA = (0, 0, 0, 0)


@dataclass(frozen=True)
class Palette:
    body: RGBA
    eye: RGBA
    nose: RGBA = PINK
    stripes: RGBA | None = None


@dataclass(frozen=True)
class Pose:
    bob: int = 0            # vertical body movement
    swing: int = 0          # horizontal leg movement
    puff: int = 0           # how much the fur is puffed up
    happy_eyes: bool = False
    tucked_legs: bool = False
    hearts: tuple[Point, ...] = ()


CATS: dict[str, tuple[Palette, str]] = {
    "mango": (Palette(body=(232, 140, 52, 255), eye=DARK, stripes=(196, 98, 28, 255)), "hop"),
    "shadow": (Palette(body=(86, 88, 104, 255), eye=(236, 206, 72, 255), nose=(40, 30, 36, 255)), "puff"),
    "snow": (Palette(body=(246, 246, 250, 255), eye=(70, 130, 210, 255)), "purr"),
}

WALK_POSES = [Pose(bob=(0, -1, 0, -1)[i], swing=(-4, 0, 4, 0)[i]) for i in range(FRAMES)]

REACTIONS: dict[str, list[Pose]] = {
    "hop": [
        Pose(bob=3, tucked_legs=True),
        Pose(bob=-6, tucked_legs=True),
        Pose(bob=-9, tucked_legs=True),
        Pose(bob=-4),
    ],
    "puff": [Pose(puff=p) for p in (1, 2, 3, 2)],
    "purr": [
        Pose(bob=b, happy_eyes=True, hearts=h)
        for b, h in (
            (0, ((52, 13),)),
            (-1, ((52, 9), (42, 13))),
            (0, ((52, 5), (42, 9))),
            (-1, ((42, 5),)),
        )
    ],
}


def pt(x: int, y: int) -> Point:
    return (x * SCALE, y * SCALE)


def box(x0: int, y0: int, x1: int, y1: int) -> Box:
    return (x0 * SCALE, y0 * SCALE, x1 * SCALE, y1 * SCALE)


def draw_heart(draw: ImageDraw.ImageDraw, cx: int, cy: int) -> None:
    draw.ellipse(box(cx - 4, cy - 2, cx, cy + 2), fill=HEART)
    draw.ellipse(box(cx, cy - 2, cx + 4, cy + 2), fill=HEART)
    draw.polygon([pt(cx - 4, cy + 1), pt(cx + 4, cy + 1), pt(cx, cy + 6)], fill=HEART)


def with_outline(image: Image.Image) -> Image.Image:
    """Adds a dark outline so the cat is readable on any background."""
    alpha = image.getchannel("A")
    grown = alpha.filter(ImageFilter.MaxFilter(2 * SCALE + 1))
    result = Image.new("RGBA", image.size, TRANSPARENT)
    result.paste(Image.new("RGBA", image.size, OUTLINE), mask=grown)
    result.alpha_composite(image)
    return result


def draw_cat(palette: Palette, pose: Pose) -> Image.Image:
    image = Image.new("RGBA", (SIZE * SCALE, SIZE * SCALE), TRANSPARENT)
    draw = ImageDraw.Draw(image)
    bob, puff, fill = pose.bob, pose.puff, palette.body

    # Tail
    if puff:
        tail = [pt(14, 36 + bob), pt(10, 26 + bob), pt(10, 12 + bob)]
        draw.line(tail, fill=fill, width=(4 + puff) * SCALE, joint="curve")
    else:
        tail = [pt(14, 36 + bob), pt(8, 30 + bob), pt(8, 20 + bob)]
        draw.line(tail, fill=fill, width=4 * SCALE, joint="curve")

    # Legs: two pairs swinging in opposite directions
    leg_end = 51 if pose.tucked_legs else 57
    for x, dx in ((18, pose.swing), (36, pose.swing), (24, -pose.swing), (42, -pose.swing)):
        draw.line([pt(x, 44 + bob), pt(x + dx, leg_end + bob)], fill=fill, width=4 * SCALE)

    # Spiky back fur when puffed up
    if puff:
        for x in (16, 22, 28, 34):
            draw.polygon(
                [pt(x, 31 + bob), pt(x + 3, 24 - puff + bob), pt(x + 6, 31 + bob)],
                fill=fill,
            )

    # Body and head
    draw.ellipse(box(12 - puff, 28 + bob - puff, 46 + puff, 47 + bob + puff), fill=fill)
    draw.ellipse(box(38, 17 + bob, 58, 37 + bob), fill=fill)

    # Stripes
    if palette.stripes is not None:
        for x in (20, 27, 34):
            draw.line([pt(x, 29 + bob), pt(x + 1, 35 + bob)], fill=palette.stripes, width=2 * SCALE)

    # Ears
    draw.polygon([pt(40, 22 + bob), pt(42, 11 + bob), pt(48, 19 + bob)], fill=fill)
    draw.polygon([pt(48, 19 + bob), pt(54, 11 + bob), pt(56, 23 + bob)], fill=fill)

    image = with_outline(image)
    draw = ImageDraw.Draw(image)

    # Eye and nose
    if pose.happy_eyes:
        draw.arc(box(49, 23 + bob, 54, 29 + bob), 200, 340, fill=DARK, width=2 * SCALE)
    elif puff:
        draw.ellipse(box(49, 22 + bob, 54, 29 + bob), fill=palette.eye)
        draw.ellipse(box(51, 24 + bob, 53, 27 + bob), fill=DARK)
    else:
        draw.ellipse(box(50, 24 + bob, 53, 28 + bob), fill=palette.eye)
    draw.ellipse(box(55, 29 + bob, 58, 31 + bob), fill=palette.nose)

    for x, y in pose.hearts:
        draw_heart(draw, x, y)

    return image.resize((SIZE, SIZE), Image.Resampling.LANCZOS)  # pyright: ignore[reportUnknownMemberType]


def save_sheet(path: Path, palette: Palette, poses: list[Pose]) -> None:
    sheet = Image.new("RGBA", (SIZE * len(poses), SIZE), TRANSPARENT)
    for i, pose in enumerate(poses):
        sheet.paste(draw_cat(palette, pose), (i * SIZE, 0))
    sheet.save(path, optimize=True)
    print(f"Wrote {path} {sheet.size}")


def main() -> None:
    OUTPUT_DIR.mkdir(parents=True, exist_ok=True)
    for cat_id, (palette, reaction) in CATS.items():
        save_sheet(OUTPUT_DIR / f"{cat_id}_walk.png", palette, WALK_POSES)
        save_sheet(OUTPUT_DIR / f"{cat_id}_react.png", palette, REACTIONS[reaction])


if __name__ == "__main__":
    main()
