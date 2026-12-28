# Lessons Learned

> Accumulated gotchas, debugging insights, and workflow notes across sessions.
> Add entries via `atool memory add lessons-learned --title "..." --body "..."`.

## FIX-001: Zero-flicker CPU 2D transitions require explicit t<=0 previous rendering, parametric interpolation, and steady iced timers

- **Date:** 2026-12-28
- **Tags:** bugfix, animation, tiny-skia, iced

Root causes: (1) render_with_crossfade guarded with opacity > 0.0 && opacity < 1.0 fell through to frame.current at elapsed=0ms (opacity==0.0), causing a 1-frame flash on every MidnightOled and RetroAmber digit tick; (2) bitmap crossfade caused ghost double-hand trails on SwissAnalog and shimmer on RetroAmber 7-segment displays; (3) Split-Flap dropped cast shadows at 140ms, blitted fractional tiles with Nearest filtering, and re-allocated 4 Pixmaps per frame; (4) iced::time::every tore down and recreated its timer stream on every 1s tick. Fix & prevention: explicitly render previous when opacity <= 0.0 (enforced by elapsed=0ms regression tests), use single-pass clockwise angle interpolation (SwissAnalog) and per-segment phosphor intensity interpolation (RetroAmber), snap split-flap tiles to even-height integer coordinates with continuous cast shadows and reusable RenderSurface scratch caches, and hold a steady 16ms poll when seconds or animations are active.
