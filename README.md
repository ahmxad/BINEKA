# BINEKA

A tiny 2D cat that roams across your desktop. Written in Rust with a strict
memory budget.

## Status

<h1 style="background: red">Early development.</h1>

| Platform | Status |
|----------|--------|
| Linux (X11, and Wayland through XWayland) | Works, tested on KDE Plasma (Wayland session) |
| Windows | Compiled in CI, not yet tested on a real machine |
| macOS | Compiled in CI, not yet tested on a real machine |


## Requirements

Rust on your pc

## Build and run

```sh
cargo run --release
```

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md#platform-notes).

## Tests

```sh
cargo test --all-targets   # unit, integration and property-based tests
cargo test --doc           # documentation examples
cargo bench                # performance benchmarks (criterion)
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
```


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

## Artwork

<h3 style="background: #008080; border-radius: 30px; text-align: center;">Good artwork coming soon</h3>

## Contributions:
Consider contributing to this project. Read [CONTRIBUTING.md](/CONTRIBUTING.md)

## License

Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE) or the [MIT license](LICENSE-MIT), at your option.

The embedded font (Liberation Sans) is licensed separately under the SIL Open
Font License 1.1; see `assets/fonts/LICENSE-Liberation.txt`.
