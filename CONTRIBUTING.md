# Contributing

## Before every commit

```sh
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo test --doc
```

CI runs the same checks on Linux, Windows and macOS.

## Guidelines

- Write code, comments and documentation in English.
- Keep modules small and single-purpose. Logic that does not need a window
  belongs in the library (`src/sim`, `src/assets`, `src/render`), not in the
  binary.
- Every new behaviour comes with tests. Prefer a property test when the rule is
  an invariant ("never leaves the screen") rather than a single example.
- Public items need doc comments; add a doc example when it clarifies usage.
- Check performance-sensitive changes with `cargo bench` and mention the
  result in the pull request.
- Because this project focuses on minimum ram usage, watch memory usage in linux measure with `ps -o rss=,comm= -p "$(pgrep -x bineka)"` before and after.
  changes that add dependencies or allocate buffers.

## Commit messages

Make sure the commit messages are short and to the point.
Try explaining the commit content to help others.
