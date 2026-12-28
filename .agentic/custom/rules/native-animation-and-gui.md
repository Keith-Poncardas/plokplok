---
description: Pure-Rust CPU 2D animation smoothness, zero-flicker transitions, and compact iced window guardrails for PlokPlok.
---

# Native 2D Animation & Compact GUI Guardrails

1. **Zero Frame-0 Transition Flash (`t <= 0.0` Must Render Previous):** Never guard interpolation with `if opacity > 0.0 && opacity < 1.0 { blend } else { draw(current) }`. At `elapsed = 0ms` (`opacity == 0.0`), that falls through and flashes 100% of the new frame before jumping back to the old frame. Always handle `t <= 0.0` explicitly by rendering `previous`, and include an `elapsed = 0ms` equality test against `previous`.
2. **Parametric Single-Pass Animation Over Bitmap Crossfade:** Animate analog clock hands via shortest-arc clockwise angular interpolation (wrap-safe across `354° → 0°`) and 7-segment displays via per-segment phosphor intensity interpolation (`(true, true) => 1.0` steady, `(true, false) => 1.0 - t`, `(false, true) => t`) in a single draw pass — never alpha-blend two full-screen bitmaps when parametric interpolation applies.
3. **Pixel-Snapped Cards, Continuous Midpoint Lighting & Reusable Scratch Buffers:** Snap animated tile bounds to exact integers with even heights so static (`Idle`) and animated frames align pixel-for-pixel, keep cast shadows/lighting continuous across multi-phase midpoints (`139ms → 141ms`), draw shared overlays (hinge seams) once on top, and reuse scratch `Pixmap`/mask caches inside `RenderSurface` with zero per-frame animation allocations.
4. **Steady `iced` Timer Subscriptions:** Avoid flipping `iced::time::every(interval)` durations back and forth on every 1-second tick (which tears down and recreates the timer stream). Hold a steady `16ms` poll while seconds or transitions are active (relying on the scheduler to skip pixel work when unchanged) and drop to calm idle polling (`50ms`) only when seconds are hidden and static.
5. **Fixed Compact Utility Window:** Keep the PlokPlok management window locked at its compact `700 × 470 px` dimensions (`max_size == default_size`, `resizable: false`) so OS Maximize stays disabled (`CLOSE | MINIMIZE` only).
