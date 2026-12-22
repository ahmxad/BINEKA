# BINEKA

2D desktop pet cat in Rust. Targets Linux, Windows, macOS. Architecture: see docs/ARCHITECTURE.md.

## Hard constraints
- RAM is the top priority: ~12 MB with a cat running or with the picker open; users dislike >100 MB.
  Any change to runtime behaviour or dependencies: measure before/after with
  `ps -o rss=,comm= -p (pgrep -x bineka)` and report it.
- Settled decisions (explain why before revisiting): winit 0.30 + softbuffer 0.4, CPU rendering,
  no GPU/webview/GUI toolkit; Linux always forces X11/XWayland (native Wayland cannot position
  its window); ab_glyph for text (fontdue cost +17 MB); no tray icon (GTK/D-Bus = RAM),
  right click on the cat opens the picker. License Apache-2.0 (see LICENSE).
- Library crate `bineka` (src/sim is pure: no OS, no windowing) + thin binary
  (main.rs, app.rs, pet_window.rs, picker_window.rs, platform.rs).
- Constants live only in src/config.rs and src/ui/theme.rs.
- User machine: Fedora, KDE Plasma on Wayland, ~8 GB RAM. Shell is fish: give fish syntax
  (no `VAR=$(...)`, no heredocs). Prefer system packages from the Fedora repos (dnf).

## Art
- Format, frame counts and how to cut a sheet: docs/SPRITES.md.
- The user makes the art; never generate any unless asked. The original sheets and the scripts that cut
  them are in `.scratch/art/` (gitignored), not in the project root.
- Never overwrite files in assets/cats/ without asking: the art is hand-curated.

## Known issues (none scheduled)
1. Cat window shows in the taskbar. 2. 80 ms tick keeps running while the cat sleeps.
3. Picker is not HiDPI aware. 4. Windows/macOS transparency and dragging need a real-machine test.
5. src/platform/{layered,x11,buffered}.rs are not compiled since 15a80de; re-wire or delete is undecided.
6. A 4th cat would overflow the picker. 7. Ideas: cats as data files, remember chosen cat,
   drag with gravity.

## Working agreement
1. Plan first (plan mode for anything non-trivial): goal, files touched, files not touched,
   risks, verification. Wait for approval. Ask when the request is ambiguous.
2. Smallest change that works. No new dependencies without asking. No abstraction with fewer
   than two real callers. No unrequested features, options, refactors, renames or reformatting.
   Comments explain only "why". Mention other findings in one line instead of fixing them.
3. Semantic names, never tied to a look. Magic numbers go to config.rs / ui/theme.rs.
4. Logic gets unit tests, invariants get proptest. Untestable window/event-loop glue stays tiny.
5. Before every commit: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
   `cargo test`. CI also tests on ubuntu, windows, macos.
6. Small commits, one logical change each, on main, English imperative messages. Never push:
   say when a push is due.
7. Do not rewrite README/docs unless asked; touch docs/ARCHITECTURE.md only for real
   architecture changes.
8. Debugging or setup steps: one step at a time, wait for output, label guesses.
9. Finish each task with: what changed (2-3 lines), test/clippy result, RAM check if relevant,
   one suggested next step.
10. Everything in the repo (code, comments, UI text, commits, docs) is English; chat with the
    user in Roman Urdu.

## Skills
Use: grill-me / grill-with-docs, tdd, diagnosing-bugs, code-review,
improve-codebase-architecture, handoff. Not without asking: to-spec, to-tickets,
implement-spec, wayfinder, triage. On conflict: ponytail decides how much code,
tdd decides how to write it, this file beats both.

## Agent skills

### Issue tracker
Local markdown under `.scratch/<feature>/` (gitignored). See `docs/agents/issue-tracker.md`.

### Triage labels
Default five roles (needs-triage, needs-info, ready-for-agent, ready-for-human, wontfix). See `docs/agents/triage-labels.md`.

### Domain docs
Single-context: `GLOSSARY.md` + `docs/adr/` at the root. See `docs/agents/domain.md`.
