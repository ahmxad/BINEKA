# Contributing

## Before every commit

```sh
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo test --doc
```

CI runs the same checks, the tests on Linux, Windows and macOS.

`cargo run --example picker_preview` writes pictures of the selection window to
`target/preview/`, without a display.

## Guidelines

- Write code, comments and documentation in English.
- Keep modules small and single-purpose. Logic that does not need a window
  belongs in the library (`src/sim`, `src/assets.rs`, `src/ui`), not in the
  binary.
- Every new behaviour comes with tests. Prefer a property test when the rule is
  an invariant ("never leaves the screen") rather than a single example.
- Public items need doc comments; add a doc example when it clarifies usage.
- Check performance-sensitive changes with `cargo bench` and mention the
  result in the pull request.
- Memory is the top priority. Measure it before and after any change that adds a
  dependency or allocates buffers (see [README.md](README.md#memory)).
- New artwork follows [docs/SPRITES.md](docs/SPRITES.md).

## Commit messages

Short and to the point, one logical change per commit.
