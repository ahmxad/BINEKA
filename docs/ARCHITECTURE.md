# Architecture

## Goals

1. **Tiny memory footprint.** Hard limit: well below 100 MB resident memory.
2. **Maintainability.** Small modules with one responsibility each, minimal
   complexity, behaviour that can be tested without a display.
3. **Cross-platform.** Linux, Windows and macOS.

## Overview

```
 library crate (desktop_cat)                    binary crate (desktop-cat)
┌────────────────────────────────────┐        ┌──────────────────────────┐
│ sim     pure simulation            │        │ main      entry point    │
│         (Cat, Animation, Rect)     │◄───────│ app       event wiring   │
│ assets  embedded PNG -> pixels     │        │ platform  window + OS    │
│ render  frame -> pixel buffer      │        │           specifics      │
│ config  constants                  │        └──────────────────────────┘
└────────────────────────────────────┘
```

- The **library** has no dependency on windowing code. Everything in it runs
  in tests and benchmarks without a display.
- The **binary** is thin glue. `app.rs` turns winit events into calls to the
  library; `platform.rs` contains everything that differs per operating system.

## Rules

- `sim` must never import winit, softbuffer or anything OS related.
- `render` and `assets` must not know about cat behaviour.
- Constants live in `config.rs`; no magic numbers elsewhere.
- Public items are documented (`#![warn(missing_docs)]`) and have doc examples
  where an example helps.

## Runtime behaviour

- The window is only as large as the sprite (64x64) and is moved across the
  screen. A full-screen overlay would cost far more memory and CPU.
- A tick runs every 80 ms. Between ticks the event loop sleeps
  (`ControlFlow::WaitUntil`).
- The window is redrawn only when the animation frame or the walking
  direction changes.
- Sprites are decoded once at startup into premultiplied `0xAARRGGBB` buffers.
  Four 64x64 frames take about 64 KB.
<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:d68037508510568f73780be49f77dee6a7e816d851e6bb1948d578c7f94ad596 -->

- Each tick checks for updated monitor bounds before moving the window. If no
  monitor bounds are available, the app retains its last rectangle.
- Rendering is done on the CPU with a Win32 layered window on Windows and
  softbuffer on Linux and macOS. No GPU context, no webview.

<!-- /coderabbit-ai-generated:v1 -->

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

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:35ab76dc89e4600e5cb00af5a8f3db1e0453c736a8f2bc6df30d6428b69c91cd -->

Windows presents the premultiplied frame directly from a 32-bit BGRA bitmap
through `UpdateLayeredWindow` with per-pixel alpha. macOS uses softbuffer;
its per-pixel transparency has not been verified.

<!-- /coderabbit-ai-generated:v1 -->

## Testing strategy

| Layer | Tests |
|-------|-------|
| `sim` | Unit tests for edge cases, property tests for invariants (the cat never leaves the walk area, the animation frame always matches elapsed time) |
| `assets` | Unit tests for decoding, property test for the premultiplied-alpha invariant |
| `render` | Unit tests, property test that mirroring twice restores the frame |
| Whole engine | Integration tests in `tests/`: long simulations, multi-monitor offsets, sprite pipeline |
| Hot paths | Criterion benchmarks in `benches/` |
| Documentation | Doc tests on public items |

Window behaviour (transparency, always-on-top, dragging) cannot be tested
headlessly; it is verified manually on each platform.
