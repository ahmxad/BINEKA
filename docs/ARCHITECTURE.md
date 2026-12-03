# Architecture

## Goals

1. **Tiny memory footprint.** Hard limit: well below 100 MB resident memory.
2. **Maintainability.** Small modules with one responsibility each, minimal
   complexity, behaviour that can be tested without a display.
3. **Cross-platform.** Linux, Windows and macOS.

## Overview

```
 library crate (bineka)                          binary crate (bineka)
┌─────────────────────────────────────┐        ┌───────────────────────────┐
│ sim     pure simulation             │        │ main           entry point│
│         (Cat, Animation, Playback)  │◄───────│ app            routes     │
│ cats    the cats, as plain data     │        │                events     │
│ assets  embedded PNG -> pixels      │        │ pet_window     the cat    │
│ render  frame -> pixel buffer       │        │ picker_window  selection  │
│ ui      selection window logic      │        │ platform       OS details │
│ config  constants                   │        └───────────────────────────┘
└─────────────────────────────────────┘
```

- The **library** has no dependency on windowing code. Everything in it runs
  in tests and benchmarks without a display, including the whole selection
  window (it paints into a plain pixel buffer).
- The **binary** is thin glue. `app.rs` routes winit events to one of two
  windows; `platform.rs` contains everything that differs per operating
  system.

## The two windows

| Window | Purpose | Pixels |
|--------|---------|--------|
| Pet window (`pet_window.rs`) | Small transparent window the chosen cat walks in. Moved across the screen every tick. | Premultiplied `0xAARRGGBB` |
| Selection window (`picker_window.rs`) | Opaque window to pick a cat. Created once, shown and hidden on demand. | Opaque `0x00RRGGBB` |

Flow:

1. Start: only the selection window exists and is visible.
2. **Choose** creates the pet window (replacing a previous one) and hides the
   selection window.
3. Right click on the cat shows the selection window again.
4. While the selection window is hidden it holds no sprites and no fonts: its
   contents (`ui::Picker`) are dropped on hide and created again on show.

Hiding the selection window removes it from the taskbar, so it does not clutter
it. A system tray icon is deliberately not implemented yet, see
[Tray icon](#tray-icon).

## The selection window (`ui`)

Drawn on the CPU without a GUI toolkit. A toolkit such as GTK or Qt would use
more memory than the rest of the program together. The module is layered so
that decisions and drawing never mix:

| Module | Responsibility | Depends on |
|--------|----------------|------------|
| `theme` | Colors and sizes | nothing |
| `canvas` | Drawing primitives: rectangles, rounded rectangles, sprite blending | `sim::Rect` |
| `text` | Measuring and drawing text (embedded Liberation Sans) | `canvas` |
| `layout` | Where every element is; what a click hits | `theme` |
| `state` | What the user did: open card, hover, running animations; returns an `Action` | `layout`, `cats`, `sim` |
| `paint` | Draws a state into a canvas | all of the above |
| `picker` | One small facade for the binary: clicks, mouse moves, time, paint | all of the above |

`state` is pure logic, so every behaviour can be tested by feeding it clicks.
`layout` is a pure function of the window size and the open card, so overlaps
and hit tests are covered by property tests.

## Cats are data

A cat is a `CatProfile` in `cats.rs` (name, description, speed, animation
speed, reaction) plus two sprite sheets in `assets/cats/`. The engine is the
same for every cat; adding a cat means adding one entry and two PNG files.
A later step moves the profiles out of Rust code into data files.

## Rules

- `sim` must never import winit, softbuffer or anything OS related.
- `render`, `assets` and `ui` must not know about windows.
- Constants live in `config.rs` or `ui/theme.rs`; no magic numbers elsewhere.
- Public items are documented (`#![warn(missing_docs)]`) and have doc examples
  where an example helps.

## Runtime behaviour

- The pet window is only as large as the sprite (64x64) and is moved across
  the screen. A full-screen overlay would cost far more memory and CPU.
- One tick runs every 80 ms. Between ticks the event loop sleeps
  (`ControlFlow::WaitUntil`).
- Windows are redrawn only when something visible changed (animation frame,
  walking direction, highlighted button).
- Sprites are decoded into premultiplied `0xAARRGGBB` buffers when needed:
  64 KB per animation of four 64x64 frames.
- Rendering is done on the CPU with softbuffer. No GPU context, no webview.
- Text uses `ab_glyph`, which reads glyph outlines from the font file on
  demand. The first version used `fontdue`, which parses every glyph of a font
  up front and made the selection window cost about 17 MB; `ab_glyph` costs
  about 3 MB.

## Platform notes

### Linux and Wayland

A native Wayland client cannot choose the position of its own window, so the
cat could not walk. The app therefore forces the X11 backend
(`EventLoopBuilderExtX11::with_x11`). On a Wayland session this runs through
XWayland, where window positioning works.

Longer term, a native Wayland backend would need a different approach
(for example a full-screen overlay using the layer-shell protocol). The
`platform` module is the only place that would change.

### Windows and macOS

Compiled in CI. The selection window writes opaque pixels with a zero high
byte, which is what softbuffer 0.4 documents. The pet window needs per-pixel
alpha, which softbuffer 0.4 does not document for these platforms. If it does
not work there, a small platform specific fix goes into `platform.rs` and
`pet_window.rs`.

### Tray icon

A tray icon would let the user bring the selection window back and quit from
the system tray. It is not implemented yet because on Linux the usual
libraries pull in GTK or a D-Bus stack, which conflicts with the memory
budget. Right click on the cat covers the same need meanwhile. If a tray icon
is added, it must be measured against the budget first (and may sit behind a
Cargo feature).

## Testing strategy

| Layer | Tests |
|-------|-------|
| `sim` | Unit tests for edge cases, property tests for invariants (the cat never leaves the walk area, animation frame matches elapsed time, playback never goes backwards) |
| `cats` | Catalog invariants (unique ids, positive speeds, cats really differ), speed class is monotonic |
| `assets` | Unit tests for decoding, every cat has complete sprites, premultiplied-alpha invariant |
| `render` | Unit tests, property test that mirroring twice restores the frame |
| `ui` | Canvas clipping and blending, text measuring, layout without overlaps, state machine properties (at most one open card), painting checks |
| Whole engine | Integration tests in `tests/`: ten-minute walks of every cat, a user working through the selection window, the sprite pipeline |
| Hot paths | Criterion benchmarks in `benches/` |
| Documentation | Doc tests on public items |

Window behaviour (transparency, always-on-top, hiding, right click) cannot be
tested headlessly; it is verified manually on each platform.
