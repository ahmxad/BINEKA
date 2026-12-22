# Sprites

## Format

- One file per animation: `assets/cats/<id>_<animation>.png`.
- A horizontal strip of square frames: height exactly 64, width a multiple of
  64 (8 frames are 512x64). PNG, 8-bit RGBA, transparent background.
- The cat faces right in every animation.
- The feet stand on the bottom edge minus 2 pixels, in every frame.
- Use one scale for all animations of a cat, so it does not change size.

`decode_strip` in `src/assets.rs` panics if the size or pixel format is wrong,
and tests check the frame counts below.

## Animations

| Animation | Frames | Shown |
|-----------|--------|-------|
| `idle` | at least 4 | Standing around, and in the selection window |
| `sit` | at least 4 | Sitting |
| `sleep` | at least 4 | Sleeping: eyes closed, head still, or it looks restless |
| `carry` | exactly 9 | 2 picked up (once), 3 held (repeat), 4 put down (once) |
| `play` | at least 4, optional | Batting with a paw |
| `stretch` | exactly 6, optional | One stretch from beginning to end |

`play` and `stretch` are left out for a cat whose weight for them is zero in
`src/cats.rs`. Frame times and the fixed frame counts live in `src/config.rs`.

## Cutting a generated sheet

`tools/process_sprite_sheet.py` cuts cats out of a flat magenta background. It
needs Python with Pillow, NumPy and SciPy
(Fedora: `sudo dnf install python3-pillow python3-numpy python3-scipy`).

```sh
python3 tools/process_sprite_sheet.py OUT_DIR shadow_idle.png:7 shadow_sit.png:7
```

Give it every animation of one cat in one run: the sheets of a run share one
scale. Before that, prepare the sheet:

1. Cut it into one image per animation.
2. Replace the background with magenta (`#ff00ff`). Some generators paint a
   checkerboard instead of real transparency: remove it from the outside in, so
   that light fur survives.
3. Mirror animations that face left, then restore their frame order.
4. Leave out broken frames (two tails, an extra leg, a tail that disappears).
