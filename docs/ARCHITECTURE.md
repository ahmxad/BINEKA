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
│         (Pet, Behavior, Animation)  │◄───────│ app            routes     │
│ cats    the cats, as plain data     │        │                events     │
│ assets  embedded PNG -> pixels      │        │ pet_window     the cat    │
│ ui      selection window logic      │        │ picker_window  selection  │
│ config  constants                   │        │ platform       OS details │
└─────────────────────────────────────┘        └───────────────────────────┘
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
| Pet window (`pet_window.rs`) | Small transparent window the chosen cat lives in. Moved when the user carries the cat. | Premultiplied `0xAARRGGBB` |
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

## The simulation (`sim`)

A cat is made of a body and a mind, kept apart on purpose:

| Type | Responsibility |
|------|----------------|
| `Cat` | The **body**: where the cat is. Knows nothing about what it does. |
| `Behavior` | The **mind**: which `Activity` is going on and for how long. Knows nothing about positions. |
| `Personality` | Data: one weight per activity. Shapes the choices of a `Behavior`. |
| `Activity` | `Idle`, `Sit`, `Sleep`, `Play`, `Stretch`, and which activity may follow which. |
| `Pet` | A `Cat` plus a `Behavior` plus an `Rng`. This is what the window talks to. |
| `Animation`, `Playback` | Frame timing: a looping animation and a one-shot one. |
| `Carry` | The frames of a cat that is picked up, held and put down. |
| `Rng` | A small seedable random generator (xorshift64*), so no `rand` dependency. |

How a decision is made: when the current activity runs out, `Behavior` looks at
the allowed successors of that activity (`Activity::successors`) and picks one
with a probability proportional to the cat's `Personality` weights. The
durations come from `Timings`. All randomness comes from an `Rng` that is
passed in, so a run with a fixed seed is reproducible; the application seeds
it from the operating system, tests use fixed seeds.

```
Idle    -> Sit  | Play | Stretch
Sit     -> Idle | Sleep | Play
Sleep   -> Sit  | Idle | Stretch
Play    -> Idle | Sit
Stretch -> Idle | Sit
```

Rules that follow from the graph, all covered by tests: a cat never repeats an
activity and falls asleep only after sitting. A cat never does an activity whose
weight is zero, and needs no sprites for it.

A cat follows the cursor while the left button is held, stays where it is put
down (`Cat::place`) and sits there. The window is moved by the program itself,
because a drag run by the window manager does not report when the button is
released.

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
| `state` | What the user did: selected cat, hover, running animations; returns an `Action` | `layout`, `cats`, `sim` |
| `paint` | Draws a state into a canvas | all of the above |
| `picker` | One small facade for the binary: clicks, mouse moves, time, paint | all of the above |

`state` is pure logic, so every behaviour can be tested by feeding it clicks.
`layout` is a pure function of the window size and the number of cats, so overlaps
and hit tests are covered by property tests.

## Cats are data

A cat is a `CatProfile` in `cats.rs` (name, description, personality) plus one
sprite sheet per activity it does and one for being carried, in `assets/cats/`
(see [SPRITES.md](SPRITES.md)). The engine is the same for every cat; adding a
cat means adding one entry and its PNG files.
A later step moves the profiles out of Rust code into data files.

## Rules

- `sim` must never import winit, softbuffer or anything OS related.
- `assets` and `ui` must not know about windows.
- Constants live in `config.rs` or `ui/theme.rs`; no magic numbers elsewhere.
- Public items are documented (`#![warn(missing_docs)]`) and have doc examples
  where an example helps.

## Runtime behaviour

- The pet window is only as large as the sprite (64x64) and is moved across
  the screen. A full-screen overlay would cost far more memory and CPU.
- A tick runs every 16 ms while the cat is carried or the selection window is
  open, and every 80 ms otherwise.
  Between ticks the event loop sleeps (`ControlFlow::WaitUntil`). The tick rate
  does not drop further while the cat sleeps; only the redraws do (a sleeping
  cat redraws about twice a second).
- Windows are redrawn only when something visible changed (animation frame,
  highlighted button).
- Sprites are decoded into premultiplied `0xAARRGGBB` buffers when needed:
  16 KB per 64x64 frame, so a few hundred KB per cat.
- Rendering is done on the CPU with softbuffer. No GPU context, no webview.
- Text uses `ab_glyph`, which reads glyph outlines from the font file on
  demand. The first version used `fontdue`, which parses every glyph of a font
  up front and made the selection window cost about 17 MB; `ab_glyph` costs
  about 3 MB.

## Platform notes

### Linux and Wayland

A native Wayland client cannot choose the position of its own window, so the
cat could not be carried or put on the floor. The app therefore forces the X11 backend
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
`pet_window.rs`. The files in `src/platform/` are an earlier attempt at that;
nothing compiles them at the moment.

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
| `sim` | Unit tests for edge cases, property tests for invariants (the pet never leaves the screen, every activity change follows the allowed graph, animation frame matches elapsed time, random numbers stay in range) |
| `cats` | Catalog invariants (unique ids, personalities match the descriptions) |
| `assets` | Unit tests for decoding, every cat has complete sprites, premultiplied-alpha invariant |
| `ui` | Canvas clipping and blending, text measuring, layout without overlaps, state machine properties (frames always belong to their cat), painting checks |
| Whole engine | Integration tests in `tests/`: an hour in the life of every cat (stays on the floor, personalities show in how long each cat sleeps, natural order of activities, reproducible with a seed), a user working through the selection window, the sprite pipeline |
| Hot paths | Criterion benchmarks in `benches/` |
| Documentation | Doc tests on public items |

Window behaviour (transparency, always-on-top, hiding, right click) cannot be
tested headlessly; it is verified manually on each platform.
