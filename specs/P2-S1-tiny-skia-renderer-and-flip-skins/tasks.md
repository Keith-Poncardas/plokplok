# Implementation Tasks: P2-S1 — `tiny-skia` Core Renderer, Bundled Fonts & Split-Flap Skins

- [x] Task 1: Add `ttf-parser = "0.25"` to workspace & `plokplok-render` manifests and bundle verified SIL OFL 1.1 fonts (`assets/fonts/Oswald-Bold.ttf`, `assets/fonts/Inter-SemiBold.ttf`, `assets/fonts/OFL.txt`)
- [x] Task 2: Implement `RenderError`, `RenderSurface` (reusable `Pixmap` + `XRGB`/`RGBA8`/`BGRA8`/PNG exports), `color.rs` luminance dimming/shading helpers, and shared `shapes.rs` vector primitives
- [x] Task 3: Implement `fonts.rs` (`ttf-parser` → `tiny_skia::Path` outline rasterizer, cached optical metrics, strict tabular numeral alignment, and proportional text helpers) with unit tests
- [x] Task 4: Implement `layout.rs` responsive landscape/portrait `SplitFlapLayout` solver (proportional sizing, `8%` radius, `6%` safe margins, `AM`/`PM` badge, optional seconds & date caption, clamped OLED pixel shift) with unit tests
- [x] Task 5: Implement `skins/mod.rs`, `skins/split_flap.rs` (`ClassicDarkSkin`, `LightEditionSkin`, `WarmPaperSkin`, per-tile selective `280ms` 2.5D split-flap fold/unfold + `180ms` crossfade + `0ms` instant), `engine.rs` (`RenderFrame`, `ClockRenderer`), and `lib.rs` exports
- [x] Task 6: Add `examples/render_preview.rs` and `tests/renderer_integration.rs` covering all 3 skins, resolutions (`1920×1080`, `1080×1920`, `400×225`), mid-flip/crossfade/instant animation frames, selective tile updates, brightness dimming luminance, and OLED pure-black invariants; visually inspect preview PNGs
- [x] Task 7: Run `atool verify P2-S1 --json` and ensure all workspace tests, formatting, Clippy (`-D warnings`), typecheck, and build checks pass cleanly
