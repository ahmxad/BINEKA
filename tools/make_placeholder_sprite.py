"""Generates placeholder sprite sheets for the built-in cats.

For every cat it writes these files into assets/cats/ (4 frames of 64x64 each):

    <id>_walk.png   walk cycle
    <id>_idle.png   standing still, tail swaying, blinking
    <id>_sit.png    sitting
    <id>_sleep.png  curled up asleep
    <id>_react.png  reaction played when the cat is clicked

This is only meant for testing the engine. Replace the PNGs with real artwork
using the same layout: one horizontal strip of square frames, the cat facing
right, RGBA 8-bit.

Usage: python3 tools/make_placeholder_sprite.py [--force]
Existing files are kept; pass --force to overwrite them.
Requires: Python 3.9+ and Pillow
"""

import argparse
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
ZZZ: RGBA = (104, 116, 190, 255)
TRANSPARENT: RGBA = (0, 0, 0, 0)


@dataclass(frozen=True)
class Palette:
    body: RGBA
    eye: RGBA
    nose: RGBA = PINK
    stripes: RGBA | None = None


@dataclass(frozen=True)
class Pose:
    kind: str = "stand"     # "stand", "sit" or "sleep"
    bob: int = 0            # vertical body movement
    swing: int = 0          # horizontal leg movement
    puff: int = 0           # how much the fur is puffed up
    tail_sway: int = 0      # horizontal tail tip offset in pixels
    happy_eyes: bool = False
    blink: bool = False
    tucked_legs: bool = False
    hearts: tuple[Point, ...] = ()
    zzz: tuple[Point, ...] = ()


CATS: dict[str, tuple[Palette, str]] = {
    "mango": (Palette(body=(232, 140, 52, 255), eye=DARK, stripes=(196, 98, 28, 255)), "hop"),
    "shadow": (Palette(body=(86, 88, 104, 255), eye=(236, 206, 72, 255), nose=(40, 30, 36, 255)), "puff"),
    "snow": (Palette(body=(246, 246, 250, 255), eye=(70, 130, 210, 255)), "purr"),
}

WALK_POSES = [Pose(bob=(0, -1, 0, -1)[i], swing=(-4, 0, 4, 0)[i]) for i in range(FRAMES)]

IDLE_POSES = [Pose(tail_sway=(-2, 0, 2, 0)[i], blink=(i == 3)) for i in range(FRAMES)]

SIT_POSES = [
    Pose(kind="sit", bob=(0, 0, -1, 0)[i], tail_sway=(0, 1, 2, 1)[i], blink=(i == 3))
    for i in range(FRAMES)
]

SLEEP_POSES = [
    Pose(kind="sleep", bob=(0, -1, -1, 0)[i], zzz=zzz)
    for i, zzz in enumerate(
        (
            ((46, 30),),
            ((48, 26), (55, 20)),
            ((50, 22), (56, 14)),
            ((52, 18),),
        )
    )
]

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


def draw_z(draw: ImageDraw.ImageDraw, x: int, y: int, size: int) -> None:
    corners = [pt(x, y), pt(x + size, y), pt(x, y + size), pt(x + size, y + size)]
    draw.line(corners, fill=ZZZ, width=2 * SCALE, joint="curve")


def with_outline(image: Image.Image) -> Image.Image:
    """Adds a dark outline so the cat is readable on any background."""
    alpha = image.getchannel("A")
    grown = alpha.filter(ImageFilter.MaxFilter(2 * SCALE + 1))
    result = Image.new("RGBA", image.size, TRANSPARENT)
    result.paste(Image.new("RGBA", image.size, OUTLINE), mask=grown)
    result.alpha_composite(image)
    return result


def stripes(draw: ImageDraw.ImageDraw, palette: Palette, xs: tuple[int, ...], y0: int, y1: int) -> None:
    if palette.stripes is not None:
        for x in xs:
            draw.line([pt(x, y0), pt(x + 1, y1)], fill=palette.stripes, width=2 * SCALE)


def body_standing(draw: ImageDraw.ImageDraw, palette: Palette, pose: Pose) -> None:
    bob, puff, fill = pose.bob, pose.puff, palette.body

    # Tail
    if puff:
        tail = [pt(14, 36 + bob), pt(10, 26 + bob), pt(10, 12 + bob)]
        draw.line(tail, fill=fill, width=(4 + puff) * SCALE, joint="curve")
    else:
        tail = [pt(14, 36 + bob), pt(8, 30 + bob), pt(8 + pose.tail_sway, 20 + bob)]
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

    # Body, head, stripes, ears
    draw.ellipse(box(12 - puff, 28 + bob - puff, 46 + puff, 47 + bob + puff), fill=fill)
    draw.ellipse(box(38, 17 + bob, 58, 37 + bob), fill=fill)
    stripes(draw, palette, (20, 27, 34), 29 + bob, 35 + bob)
    draw.polygon([pt(40, 22 + bob), pt(42, 11 + bob), pt(48, 19 + bob)], fill=fill)
    draw.polygon([pt(48, 19 + bob), pt(54, 11 + bob), pt(56, 23 + bob)], fill=fill)


def face_standing(draw: ImageDraw.ImageDraw, palette: Palette, pose: Pose) -> None:
    bob = pose.bob
    if pose.happy_eyes:
        draw.arc(box(49, 23 + bob, 54, 29 + bob), 200, 340, fill=DARK, width=2 * SCALE)
    elif pose.blink:
        draw.line([pt(49, 26 + bob), pt(53, 26 + bob)], fill=DARK, width=2 * SCALE)
    elif pose.puff:
        draw.ellipse(box(49, 22 + bob, 54, 29 + bob), fill=palette.eye)
        draw.ellipse(box(51, 24 + bob, 53, 27 + bob), fill=DARK)
    else:
        draw.ellipse(box(50, 24 + bob, 53, 28 + bob), fill=palette.eye)
    draw.ellipse(box(55, 29 + bob, 58, 31 + bob), fill=palette.nose)


def body_sitting(draw: ImageDraw.ImageDraw, palette: Palette, pose: Pose) -> None:
    bob, fill = pose.bob, palette.body

    # Tail curled along the ground
    tail = [pt(12, 56), pt(4, 54), pt(2 + pose.tail_sway, 46)]
    draw.line(tail, fill=fill, width=4 * SCALE, joint="curve")

    # Front legs, haunch, body, head, ears
    for x in (37, 43):
        draw.line([pt(x, 42), pt(x, 58)], fill=fill, width=4 * SCALE)
    draw.ellipse(box(8, 40, 32, 59), fill=fill)
    draw.ellipse(box(12, 28 + bob, 42, 58), fill=fill)
    stripes(draw, palette, (18, 24, 30), 34, 42)
    draw.ellipse(box(30, 11 + bob, 54, 34 + bob), fill=fill)
    draw.polygon([pt(32, 16 + bob), pt(35, 5 + bob), pt(41, 13 + bob)], fill=fill)
    draw.polygon([pt(41, 13 + bob), pt(47, 5 + bob), pt(51, 17 + bob)], fill=fill)


def face_sitting(draw: ImageDraw.ImageDraw, palette: Palette, pose: Pose) -> None:
    bob = pose.bob
    if pose.blink:
        draw.line([pt(42, 22 + bob), pt(46, 22 + bob)], fill=DARK, width=2 * SCALE)
    else:
        draw.ellipse(box(43, 20 + bob, 46, 24 + bob), fill=palette.eye)
    draw.ellipse(box(49, 26 + bob, 52, 28 + bob), fill=palette.nose)


def body_sleeping(draw: ImageDraw.ImageDraw, palette: Palette, pose: Pose) -> None:
    bob, fill = pose.bob, palette.body

    # Tail wrapped around the body, loaf-shaped body, head resting on the paws
    draw.line([pt(8, 50), pt(3, 55), pt(14, 58)], fill=fill, width=4 * SCALE, joint="curve")
    draw.ellipse(box(6, 36 + bob, 50, 59), fill=fill)
    stripes(draw, palette, (16, 23, 30), 38 + bob, 44 + bob)
    draw.ellipse(box(34, 40, 58, 59), fill=fill)
    draw.polygon([pt(38, 44), pt(40, 35), pt(46, 42)], fill=fill)
    draw.polygon([pt(46, 42), pt(52, 36), pt(55, 46)], fill=fill)


def face_sleeping(draw: ImageDraw.ImageDraw, palette: Palette, pose: Pose) -> None:
    draw.arc(box(44, 46, 51, 53), 20, 160, fill=DARK, width=2 * SCALE)
    draw.ellipse(box(54, 51, 57, 53), fill=palette.nose)
    for i, (x, y) in enumerate(pose.zzz):
        draw_z(draw, x, y, 6 if i == 0 else 4)


BODY = {"stand": body_standing, "sit": body_sitting, "sleep": body_sleeping}
FACE = {"stand": face_standing, "sit": face_sitting, "sleep": face_sleeping}


def draw_cat(palette: Palette, pose: Pose) -> Image.Image:
    image = Image.new("RGBA", (SIZE * SCALE, SIZE * SCALE), TRANSPARENT)
    BODY[pose.kind](ImageDraw.Draw(image), palette, pose)

    image = with_outline(image)
    draw = ImageDraw.Draw(image)
    FACE[pose.kind](draw, palette, pose)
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
    parser = argparse.ArgumentParser(description="Generates placeholder sprite sheets.")
    parser.add_argument("--force", action="store_true", help="overwrite existing files")
    force: bool = parser.parse_args().force

    OUTPUT_DIR.mkdir(parents=True, exist_ok=True)
    skipped: list[str] = []
    for cat_id, (palette, reaction) in CATS.items():
        sheets = {
            "walk": WALK_POSES,
            "idle": IDLE_POSES,
            "sit": SIT_POSES,
            "sleep": SLEEP_POSES,
            "react": REACTIONS[reaction],
        }
        for state, poses in sheets.items():
            path = OUTPUT_DIR / f"{cat_id}_{state}.png"
            if path.exists() and not force:
                skipped.append(path.name)
            else:
                save_sheet(path, palette, poses)

    if skipped:
        print(f"Skipped {len(skipped)} existing files (use --force to overwrite):")
        for name in skipped:
            print(f"  {name}")


if __name__ == "__main__":
    main()
