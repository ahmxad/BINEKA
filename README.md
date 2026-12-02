# desktop-cat

A tiny 2D cat that roams across your desktop. Written in Rust with a strict
memory budget: **the process must stay well below 100 MB of RAM** (currently
about 7 MB).

## Status

Early development. The cat walks along the bottom of the screen with a
sprite animation. See the [roadmap](#roadmap) for what comes next.

| Platform | Status |
|----------|--------|
| Linux (X11, and Wayland through XWayland) | Works, tested on KDE Plasma (Wayland session) |
| Windows | Compiled in CI, not yet tested on a real machine |
| macOS | Compiled in CI, not yet tested on a real machine |

## Requirements

- A recent stable Rust toolchain (`rustup` or your distribution's `rust` package)
- Linux: a running compositor so the window can be transparent (KDE and GNOME have one by default)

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
| Property tests | `proptest!` blocks in `src/` | Invariants over random inputs (e.g. the cat never leaves the screen) |
| Integration tests | `tests/` | Several modules working together through the public API |
| Doc tests | `///` examples in `src/` | Keeps the documentation correct and compiling |
| Benchmarks | `benches/` | Performance regression checks for hot paths |

## Measuring memory

While the cat is running, in another terminal:

```sh
ps -o rss=,cmd= -C desktop-cat
```

The first number is the resident memory in kilobytes.

## Project layout

```
src/lib.rs        library crate (engine, testable without a display)
src/sim/          pure simulation: movement, animation timing
src/assets.rs     decodes embedded sprite sheets
src/render.rs     copies sprite frames into a pixel buffer
src/config.rs     tunable constants
src/main.rs       binary entry point
src/app.rs        winit event loop wiring
src/platform.rs   OS specific window handling
assets/           sprite sheets (embedded into the executable)
tools/            helper scripts (placeholder sprite generator)
tests/ benches/   integration tests and benchmarks
docs/             architecture notes
```

## Artwork

Sprites are PNG strips of square frames (64x64 each, RGBA, 8-bit, the cat
facing right). `tools/make_placeholder_sprite.py` generates a placeholder;
replace `assets/cat_walk.png` with real artwork to change the look.

## Roadmap

- [x] Transparent, borderless, always-on-top window that walks along the floor
- [x] Sprite animation with mirroring
- [ ] Behaviour state machine (idle, sit, sleep, groom)
- [ ] Mouse interaction: pick up, drop (gravity), pet
- [ ] Tray or context menu, settings file, multi-monitor, autostart
- [ ] Windows and macOS verification and packaging

## License

Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE) or the [MIT license](LICENSE-MIT), at your option.
