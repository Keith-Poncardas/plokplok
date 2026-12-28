# Implementation Tasks: P2-S2 — Additional Clock Skins (`Midnight OLED`, `Retro Amber`, `Swiss Analog`) & Unified `SkinRegistry`

- [x] Task 1: Add shared vector helpers (`shapes.rs`), reusable `clamp_oled_shift` (`layout.rs`), and shared non-flip crossfade helper (`skins/mod.rs`)
- [x] Task 2: Implement `MidnightOledSkin` (`skins/midnight_oled.rs`) with frameless tabular typography, strictly pure-black `#000000` background, landscape/portrait layout, and unit tests
- [x] Task 3: Implement `RetroAmberSkin` (`skins/retro_amber.rs`) with custom pure-Rust vector chamfered 7-segment numerals (`0`–`9`), ghost segments, subtle amber halo, matte glass bezel, landscape/portrait layout, and unit tests
- [x] Task 4: Implement `SwissAnalogSkin` (`skins/swiss_analog.rs`) with matte circular dial, 60 minute ticks, 12 baton hour markers, conditional recessed date window, hour/minute hands, conditional Swiss red lollipop second hand, and unit tests
- [x] Task 5: Wire unified 6-skin `SkinRegistry` (`skins/mod.rs`), `ClockRenderer`, `render_skin_swatch` / `render_skin_swatch_into` (`engine.rs`), and public re-exports (`lib.rs`)
- [x] Task 6: Extend `examples/render_preview.rs` and `tests/renderer_integration.rs` to cover all 6 skins, `SkinRegistry`, `Midnight OLED` pure-black pixel invariants, `Retro Amber`, `Swiss Analog`, transitions, dimming, OLED shift, and compact swatches; visually inspect rendered PNGs
- [x] Task 7: Run `atool verify P2-S2 --json` and verify all workspace tests, formatting, Clippy (`-D warnings`), typecheck, and build checks pass cleanly
