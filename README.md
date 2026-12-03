# BINEKA

A tiny 2D cat that roams across your desktop. Written in Rust with a strict
memory budget: **the process must stay well below 100 MB of RAM** (currently
about 7 MB while a cat walks, plus about 3 MB while the selection window is
open).

## How it works

1. Start the program. A window titled **Select your pet cat** opens.
2. Click a cat to meet it: its card opens with a description, its speed and how
   it reacts to clicks. Every cat reacts in its own way.
3. Press **Choose** and the cat starts living on the bottom of your screen:
   it walks, stands around, sits down and takes naps, as often as its
   personality says. The selection window hides itself, so it does not stay in
   your taskbar.
4. **Left click** the cat to make it react (a sleeping cat wakes up first).
   **Right click** it to open the selection window again and pick another cat.

The **Hide** button hides the selection window while the cat keeps running,
**Quit** ends the program. Closing the window with the window button hides it
too (or ends the program if no cat is running yet).

| Cat | Speed | Character | Walks | Naps | Reacts to a click by |
|-----|-------|-----------|-------|------|----------------------|
| Mango | Fast | Playful, never sits still | Often | Rarely | hopping with joy |
| Shadow | Slow | Calm and lazy | Rarely | Often | puffing up, annoyed |
| Snow | Medium | Gentle and affectionate | Sometimes | Sometimes | purring with hearts |

A cat switches between four activities: walking, standing (idle), sitting and
sleeping. It never repeats the same one, it falls asleep only after sitting
down, and it wakes up into sitting or standing, never straight into a walk.

## Status

Early development. See the [roadmap](#roadmap) for what comes next.

| Platform | Status |
|----------|--------|
| Linux (X11, and Wayland through XWayland) | Works, tested on KDE Plasma (Wayland session) |
| Windows | Compiled in CI, not yet tested on a real machine |
| macOS | Compiled in CI, not yet tested on a real machine |

Known limitations:

- The transparent cat window relies on alpha support that softbuffer 0.4 does
  not document for Windows and macOS. It works on Linux; the other platforms
  still need to be verified.
- There is no system tray icon yet (it needs extra dependencies on Linux that
  conflict with the memory budget). Right click on the cat brings the
  selection window back instead.
- The selection window has a fixed size and does not scale with the display
  scale factor.

## Requirements

- A recent stable Rust toolchain (`rustup` or your distribution's `rust` package)
- Linux: a running compositor so the cat window can be transparent (KDE and GNOME have one by default)

## Build and run

```sh
cargo run --release
```

On Linux the app always uses the X11 backend (XWayland on Wayland sessions),
because a native Wayland client cannot position its own window. See
[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md#platform-notes).

## Tests

```sh
cargo test --all-targets   # unit, integration and property-based tests
cargo test --doc           # documentation examples
cargo bench                # performance benchmarks (criterion)
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
```

| Kind | Where | Purpose |
|------|-------|---------|
| Unit tests | `#[cfg(test)]` modules in `src/` | Behaviour of single functions and types |
| Property tests | `proptest!` blocks in `src/` | Invariants over random inputs (e.g. the cat never leaves the screen, at most one card is open) |
| Integration tests | `tests/` | Several modules working together through the public API (a user working through the selection window, every cat walking for ten minutes) |
| Doc tests | `///` examples in `src/` | Keeps the documentation correct and compiling |
| Benchmarks | `benches/` | Performance regression checks for hot paths |

## Previewing the selection window without a display

```sh
cargo run --example picker_preview
```

writes PNG screenshots of the window to `target/preview/`.

## Measuring memory

While the program is running, in another terminal (Linux and macOS):

```sh
ps -o rss=,comm= -p "$(pgrep -x bineka)"
```

The first number is the resident memory in kilobytes. On Windows use the Task
Manager.

## Project layout

```
src/lib.rs            library crate (engine, testable without a display)
src/sim/              pure simulation: body, behavior, personality, timing
src/cats.rs           the built-in cats and their personalities (plain data)
src/assets.rs         decodes embedded sprite sheets
src/render.rs         copies sprite frames into a pixel buffer
src/ui/               the selection window: layout, state, painting, text
src/config.rs         tunable constants
src/main.rs           binary entry point
src/app.rs            routes events to the two windows
src/pet_window.rs     the transparent window the cat walks in
src/picker_window.rs  the selection window
src/platform.rs       OS specific window handling
assets/cats/          sprite sheets (embedded into the executable)
assets/fonts/         Liberation Sans (SIL OFL 1.1, see its license file)
tools/                helper scripts (placeholder sprite generator)
tests/ benches/ examples/   integration tests, benchmarks, preview tool
docs/                 architecture notes
```

## Artwork

Every cat has five sprite sheets in `assets/cats/`: `<id>_walk.png`,
`<id>_idle.png`, `<id>_sit.png`, `<id>_sleep.png` and `<id>_react.png`. A
sheet is a horizontal strip of square frames (64x64 each, RGBA, 8-bit, the cat
facing right). `tools/make_placeholder_sprite.py`
generates the current placeholder art; replace the PNGs with real artwork to
change the look. Cat names, speeds, personalities and descriptions live in
`src/cats.rs`.

## Roadmap

- [x] Transparent, borderless, always-on-top window that walks along the floor
- [x] Sprite animation with mirroring
- [x] Cat selection window with three cats that differ in speed and reaction
- [x] Behaviour state machine (walk, idle, sit, sleep) with per-cat personality
- [ ] More behaviours (grooming, chasing the mouse cursor, ...)
- [ ] Cats as data files instead of Rust code
- [ ] Mouse interaction: pick up, drop (gravity)
- [ ] System tray icon (measured against the memory budget), settings file, multi-monitor, autostart
- [ ] Windows and macOS verification and packaging

## License

Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE) or the [MIT license](LICENSE-MIT), at your option.

The embedded font (Liberation Sans) is licensed separately under the SIL Open
Font License 1.1; see `assets/fonts/LICENSE-Liberation.txt`.
