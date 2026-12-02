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

- Keep modules small and single-purpose. Logic that does not need a window
  belongs in the library (`src/sim`, `src/assets`, `src/render`), not in the
  binary.
- Every new behaviour comes with tests. Prefer a property test when the rule is
  an invariant ("never leaves the screen") rather than a single example.
- Public items need doc comments; add a doc example when it clarifies usage.
- Check performance-sensitive changes with `cargo bench` and mention the
  result in the pull request.
<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:c213fd4226b3ac97e644f6dde43a93cc2b2172250b8820ba6537b6788b2a9954 -->

- Watch memory before and after changes that add dependencies or allocate buffers.
  - Linux only: `ps -o rss=,cmd= -C desktop-cat`
  - macOS: `ps -o rss=,comm= -p <PID>` (replace `<PID>` with the running cat's process ID).

<!-- /coderabbit-ai-generated:v1 -->

## Commit messages

Short imperative subject line, for example `Add sleep state to the cat`.
Explain *why* in the body when it is not obvious.
