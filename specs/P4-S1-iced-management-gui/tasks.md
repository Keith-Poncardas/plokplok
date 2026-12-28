# Implementation Tasks: P4-S1 — Compact iced Management Window, Embedded Live Preview & Skin Picker

- [x] Task 1: Configure workspace and `plokplok-gui` dependencies (`iced 0.13` with `default-features = false`, `tiny-skia`, `image-without-codecs`, `fira-sans`, `smol`, plus `chrono`) and verify dependency resolution without `wgpu`.
- [x] Task 2: Implement `crates/plokplok-gui/src/theme.rs` with `UiThemeMode`, 15-token Dark/Light `UiPalette` matching `docs/design/tokens.json`, and Horological Minimalism `iced` widget style builders.
- [x] Task 3: Implement `crates/plokplok-gui/src/preview.rs` with reusable-buffer `EmbeddedPreview` (backed by `TickScheduler` + `ClockRenderer`), `build_skin_swatches()` for all 6 skins, and `local_clock_datetime()`.
- [x] Task 4: Implement `crates/plokplok-gui/src/launcher.rs` with `build_preview_cli_args`, prioritized `plokplok-screensaver` executable discovery, and non-destructive child-process `spawn_fullscreen_preview`.
- [x] Task 5: Implement `crates/plokplok-gui/src/state.rs` with pure headless `AppState`, `Message`, `StateEffect`, dirty tracking, in-memory `ResetChanges`, `3 × 2` skin navigation, and `map_keyboard_shortcut`.
- [x] Task 6: Implement `crates/plokplok-gui/src/app.rs`, update `src/lib.rs` (`#![forbid(unsafe_code)]`) and `src/main.rs` with the compact `700 × 470 px` 3-zone layout, official window icon, live embedded preview, skin grid, 8 controls, footer seams, and adaptive timer/keyboard subscriptions.
- [x] Task 7: Add unit tests and `crates/plokplok-gui/tests/gui_contract.rs` verifying token parity, swatch generation, live preview rendering/idle-skipping, all 8 controls, CLI preview round-trip, shortcuts, and plain-language copy.
- [x] Task 8: Run `atool verify P4-S1 --json` (`test`, `fmt --check`, `clippy -D warnings`, `check`, `build`) and resolve any warnings or failures.
