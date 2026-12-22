# BINEKA

A tiny 2D cat that lives on your desktop. Written in Rust with a strict memory
budget.

Pick one of three cats: Mango, Shadow or Snow. It stands around, sits, naps,
and some cats also play and stretch.

- **Carry it**: hold the left mouse button on the cat, drag it anywhere on the
  screen and let go. It stays where you put it.
- **Change cats or quit**: right click on the cat.

## Status

Early development.

| Platform | Status |
|----------|--------|
| Linux (X11, and Wayland through XWayland) | Works, tested on KDE Plasma (Wayland session) |
| Windows | Compiled in CI, not yet tested on a real machine |
| macOS | Compiled in CI, not yet tested on a real machine |

## Build and run

You need [Rust](https://rustup.rs).

```sh
cargo run --release
```

## Memory

About 12 MB while a cat is running. To measure it on Linux or macOS while the
program is running:

```sh
ps -o rss=,comm= -p "$(pgrep -x bineka)"
```

The first number is the resident memory in kilobytes. On Windows use the Task
Manager.

## Documentation

- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md): how the code is organised, and
  platform notes.
- [docs/SPRITES.md](docs/SPRITES.md): the sprite format and how to add artwork.
- [CONTRIBUTING.md](CONTRIBUTING.md): checks and guidelines.

## License

Licensed under the [Apache License, Version 2.0](LICENSE).

The embedded font (Liberation Sans) is licensed separately under the SIL Open
Font License 1.1; see `assets/fonts/LICENSE-Liberation.txt`.
