---
artifact: spec
status: approved
version: 2
updated_at: '2026-12-28T04:59:29Z'
upstream_hashes:
  project_context: 705b3c337820bd253650c309d12f93022b0499e3d272978c94fe56841cea9f7c
  design: 34f4b2cfdb63e3fa9758247347aa5909a238792d65da98c13c007830defadd1b
---

# Specification: P4-S1 — Compact iced Management Window, Embedded Live Preview & Skin Picker

## 1. Traceability
- **Roadmap Phase:** `PHASE-4` (Compact Native Management GUI (`iced`))
- **Specification ID:** `P4-S1`
- **Depends On:** `P1-S2` (`IMPLEMENTED`), `P2-S2` (`IMPLEMENTED`), `P3-S1` (`IMPLEMENTED`)
- **Project Context References:** Section 4.2 (End-to-End User Workflow), Section 4.3 (Compact Management Interface & Preview Experience), Section 4.4 (Official Branding & End-to-End Icon Consistency), Section 5 (Technology Stack & Architectural Constraints), Section 7 (Non-Functional Requirements)
- **Design System References:** `docs/design/design-system.md` Sections 1, 2, 3.1, 4.2, 5.1, 5.3, 6, 7, 8, 9; `docs/design/tokens.json`; `ADR-001`, `ADR-004`, `ADR-006`

## 2. Objective & Scope

Build the minimalist, compact (`700 × 470 px`) pure-Rust desktop management GUI in `crates/plokplok-gui` (`plokplok` binary) using `iced` on its CPU software renderer (`tiny-skia`), styled strictly with Horological Minimalism Dark and Light tokens from `docs/design/tokens.json`. Users can browse all six built-in clock skins in a `3 × 2` swatch grid, adjust all eight customization settings with immediate feedback in a live-ticking 16:9 embedded preview powered by `plokplok-render`, and launch a one-click fullscreen preview via `plokplok-screensaver` without modifying saved settings or OS registration.

### In Scope
- Adding `iced` (`0.13`, MSRV 1.80 ≤ workspace MSRV `1.85`) to the workspace and `crates/plokplok-gui` configured with `default-features = false` and CPU-first software rendering (`tiny-skia`, `image-without-codecs`, lightweight async timer support for live clock ticks, and bundled readable UI typography) — zero `wgpu`/GPU requirement, zero WebView, and 100% safe Rust (`zero unsafe` in `plokplok-gui`).
- Compact native window configuration: default `700 × 470 px`, resizable bounds `620 × 440 px` (min) to `920 × 620 px` (max), window title `"PlokPlok"`, and official PlokPlok window/taskbar icon generated from `plokplok_render::brand::render_app_icon_rgba8(64)`.
- Custom Horological Minimalism Dark (default) and Light `iced` theme palettes mapped 1:1 to `docs/design/tokens.json` (`ui.dark` and `ui.light`), toggled instantaneously via the header theme switch and enforced by an automated token-parity test.
- Complete 3-zone single-screen layout fitting comfortably at `700 × 470 px` with zero scrolling on primary controls:
  1. **Compact Header (`44px`):** Official PlokPlok mark (`24px`) + `"PlokPlok"` title on the left; screensaver status pill slot (`Active` / `Not Set`) + Dark/Light theme toggle button on the right.
  2. **Main 2-Column Workspace (`16px` outer padding, `16px` column gap, `58%` Left Stage / `42%` Right Controls Rail):**
     - **Left Stage (`58%`):**
       - 16:9 **Embedded Live Preview** rendered directly via `plokplok_render::ClockRenderer` onto a reusable `RenderSurface` exported as straight RGBA8 (`iced::widget::image::Handle::from_rgba`), ticking in real time and animating `Flip` (`280ms`), `Fade` (`180ms`), or `Instant` (`0ms`) transitions on digit rollovers and setting changes.
       - One-click **`Fullscreen Preview`** button launching the sibling/installed `plokplok-screensaver` binary in non-destructive `--preview` mode with all current in-memory draft settings passed as CLI override flags, returning cleanly to the GUI on dismissal.
       - **Clock Style Picker (`3 × 2` grid):** All six skins in canonical `SkinRegistry::ids()` order (`Classic Dark`, `Light Edition`, `Midnight OLED Minimal`, `Warm Paper`, `Retro Amber Digital`, `Swiss Analog`), each displaying a cached `tiny-skia` miniature swatch (`render_skin_swatch`), concise display label, and `2px` warm amber (`accent.primary`) active border ring.
     - **Right Controls Rail (`42%`):** Plain-language customization controls mapped to all eight editable `AppConfig` fields:
       - **Time & Display:** Segmented `12-Hour | 24-Hour` toggle; `Show Seconds` switch; `Show Date` switch.
       - **Appearance:** `Clock Size` slider (`50%–125%`, `tabular-nums` `%` readout); `Brightness` slider (`20%–100%`, `tabular-nums` `%` readout); `Transition` segmented control (`Flip | Fade | Instant`).
       - **Displays & Screen Care:** `Monitors` segmented control (`All Displays | Primary Only`); `OLED Pixel Shift` switch.
  3. **Anchored Footer Bar (`52px`, top hairline border):**
     - Left: Unsaved-changes indicator dot + `Reset` button (active when draft settings differ from loaded baseline; restores draft to loaded baseline in memory).
     - Right: Secondary `Open OS Settings` and Primary `Save & Apply` action buttons rendered with uniform `36px` button height and clean typed `Message` / handler seams ready for `P4-S2` wiring.
- Keyboard navigation and global shortcuts: `Ctrl+S` / `Cmd+S` (Save & Apply), `P`, `Space`, or `F11` (Fullscreen Preview), `Esc` (clear transient preview/notice state; fullscreen preview child exits immediately on `Esc`), plus arrow-key navigation across the `3 × 2` skin grid and `Tab` / `Shift+Tab` focus traversal with visible `2px` `accent.primary` focus rings.
- Pure, headless-testable state, preview renderer, CLI preview launcher command builder, theme palette, and shortcut mapper modules verified via `cargo test` without requiring a live display server.
- Plain, non-technical business language across every label, tooltip, button, status pill, and error notice (zero internal technical jargon).

### Out of Scope
- Atomic `config.toml` persistence from `Save & Apply`, post-save dirty-state reset, and OS screensaver activation (`register_windows_screensaver`, `install_macos_saver_bundle`, Linux idle setup) — implemented in **`P4-S2`**.
- Live OS active-status querying (`query_windows_screensaver_status` / `query_macos_screensaver_status` / `query_linux_integration_status`), `Open OS Settings` native handoff, and inline save/apply confirmation banners — implemented in **`P4-S2`**.
- Branded installers, CI/CD workflows, documentation mockups, and static website — implemented in **`PHASE-5`**.
- GPU-mandatory renderers (`wgpu`), WebView/Electron/Tauri runtimes, multi-tab dashboards, or runtime external theme-file loading.

## 3. Functional Requirements

### 3.1 Pure-Rust CPU-First GUI Runtime & Window Chrome
1. `crates/plokplok-gui` shall depend on `iced = "0.13"` with `default-features = false` and minimal CPU-first features (`tiny-skia`, `image-without-codecs`, lightweight async subscription executor such as `smol`, and readable embedded font fallback such as `fira-sans` or bundled `assets/fonts/Inter-SemiBold.ttf`) so the management GUI runs reliably on older hardware without Vulkan, DX12, or Metal drivers and compiles under Rust `1.85`+.
2. `crates/plokplok-gui` shall contain **zero `unsafe` code** (`#![forbid(unsafe_code)]` or zero `unsafe` blocks under workspace `unsafe_code = "warn"`).
3. The application window shall initialize at `700 × 470 px` (clamped between `min_size = 620 × 440 px` and `max_size = 920 × 620 px`), resizable within those bounds, titled `"PlokPlok"`, and assigned the official PlokPlok application icon built from `plokplok_render::brand::render_app_icon_rgba8(64)` via `iced::window::icon::from_rgba`.
4. On startup, the GUI shall load the user's current configuration read-only via `plokplok_core::load_config().config` into both `saved_config` and `draft_config`, defaulting cleanly to `AppConfig::default()` (`classic_dark`, `12h`, `scale: 100`, `brightness: 100`, `Flip`, `All Displays`, `oled_pixel_shift: false`) when no config file exists.

### 3.2 Horological Minimalism Theme System (Dark & Light Parity)
5. `plokplok-gui` shall define a `UiThemeMode` enum (`Dark`, `Light`; default `Dark`) and a `UiPalette` struct whose exact RGB hex colors match `docs/design/tokens.json` (`ui.dark` and `ui.light`) 1:1 across all 15 semantic tokens:
   - Surfaces: `surface.canvas`, `surface.card`, `surface.elevated`
   - Borders: `border.subtle`, `border.strong`
   - Text: `text.primary`, `text.secondary`, `text.muted`
   - Accent & Actions: `accent.primary`, `accent.primaryFg`, `action.primaryBg`, `action.primaryFg`
   - Status: `status.success`, `status.warning`, `status.danger`
6. Clicking the header theme toggle immediately switches the entire window (canvas, cards, controls, sliders, segmented tracks, buttons, borders, and typography) between Dark and Light palettes without affecting the selected clock skin preview.

### 3.3 Three-Zone Compact Single-Screen Layout
7. **Header (`44px` height, bottom hairline `border.subtle`):**
   - Left: Crisp `24 × 24 px` official PlokPlok tile mark (`render_app_icon_rgba8(48)` downscaled crisply) paired with `"PlokPlok"` title (`14px` semibold).
   - Right: Compact read-only screensaver status pill (`Active` in `status.success` tint or `Not Set` in muted neutral tint, driven by an `OsScreensaverBadge` state enum defaulting to `NotSet` in `P4-S1` and hydrated live in `P4-S2`), paired with a compact Light/Dark theme toggle button (`Light` / `Dark` plain label or crisp icon+label).
8. **Main 2-Column Workspace (`16px` outer padding, `16px` column gap, `58%` Left Stage / `42%` Right Controls Rail):**
   - **Left Stage (`58%`):**
     - **Embedded 16:9 Live Preview Card:** Rounded `12px` surface framed with `border.subtle`, displaying a live `tiny-skia` rendered clock image (e.g., `480 × 270 px` internal buffer for crisp HiDPI clarity at `~360 × 202` logical px) alongside a bottom-anchored or cleanly overlaid **`Fullscreen Preview`** action bar/button (`36px` uniform height or compact integrated action button with crisp contrast).
     - **Clock Style Picker (`3 × 2` grid):** Displays all 6 built-in skins in canonical `SkinRegistry::ids()` order:
       1. `Classic Dark`
       2. `Light Edition`
       3. `Midnight OLED Minimal` (display-safe short card caption if narrow, full name preserved in accessibility/tooltip and readable cleanly without awkward clipping)
       4. `Warm Paper`
       5. `Retro Amber Digital`
       6. `Swiss Analog`
       Each card shows a pre-rendered cached 16:9 `tiny-skia` swatch (`render_skin_swatch(skin_id, 160, 90)`) and single-line skin name, with `1px` `border.subtle` at rest, `border.strong` on hover, and `2px` `accent.primary` (`#F59E0B` dark / `#D97706` light) ring + subtle tint when selected.
   - **Right Controls Rail (`42%`):** Clean vertical stack organized into compact visual groups with zero vertical overflow at `700 × 470 px`:
     - **Time & Display:**
       - `Time Format`: Segmented control (`12-Hour` | `24-Hour`)
       - `Show Seconds`: Toggle switch
       - `Show Date`: Toggle switch
     - **Appearance:**
       - `Clock Size`: Labeled slider (`50..=125`, step `5` or `1`, live `tabular-nums` `%` readout e.g. `100%`)
       - `Brightness`: Labeled slider (`20..=100`, step `5` or `1`, live `tabular-nums` `%` readout e.g. `100%`)
       - `Transition`: Segmented control (`Flip` | `Fade` | `Instant`)
     - **Displays & Screen Care:**
       - `Monitors`: Segmented control (`All Displays` | `Primary Only`)
       - `OLED Pixel Shift`: Toggle switch
9. **Anchored Footer Bar (`52px` height, top `border.subtle` hairline):**
   - Left: When `is_dirty()` is true, shows a subtle `status.warning` dot + `"Unsaved changes"` cue and enabled `Reset` secondary button; when clean, `Reset` is disabled (or calm/muted) and the unsaved indicator is hidden.
   - Right: Secondary `Open OS Settings` button + Primary `Save & Apply` button (strictly uniform `36px` button height; `Save & Apply` disabled when `!is_dirty()`).
   - In `P4-S1`, clicking `Reset` restores `draft_config` back to `saved_config` and refreshes the live preview immediately. Clicking `Save & Apply` or `Open OS Settings` dispatches typed messages (`Message::SaveAndApply`, `Message::OpenOsSettings`) routed through a clean handler seam so `P4-S2` implements full atomic TOML persistence and OS registration without altering layout or widget signatures.

### 3.4 Live Embedded Preview & Idle-First Tick Cadence
10. The embedded preview controller (`EmbeddedPreview`) shall reuse a single `RenderSurface` (`480 × 270 px`, 16:9) and a single pre-allocated `Vec<u8>` RGBA buffer (`480 * 270 * 4` bytes) rather than reallocating per frame.
11. Whenever any `draft_config` field changes (skin, 12h/24h, seconds, date, scale, brightness, transition mode, monitors, OLED pixel shift), the embedded preview shall re-render immediately in the same `update()` cycle and expose the updated `iced::widget::image::Handle`.
12. While the GUI window is open, a lightweight time subscription shall advance the embedded preview cleanly:
    - When no transition animation is active, the preview checks time at a calm low-frequency cadence (e.g., `250ms`–`500ms`) and **only re-renders pixels when the formatted `ClockSnapshot` actually changes** (once per minute when `Show Seconds` is off, once per second when `Show Seconds` is on) — avoiding unnecessary CPU work while static.
    - When a `ClockSnapshot` changes and the active skin's effective transition is `Flip` (`280ms`) or `Fade` (`180ms`), the preview smoothly steps at `~16ms` (`60fps`) strictly for the duration of that transition window and returns immediately to idle once `transition.is_complete()` is true.

### 3.5 One-Click Fullscreen Preview Launcher
13. Clicking **`Fullscreen Preview`** (or pressing `P`, `Space`, or `F11`) shall **not** create a second `winit` event loop inside the `iced` process. Instead, `plokplok-gui` shall spawn the sibling or installed `plokplok-screensaver` executable (`PlokPlok.scr` / `plokplok-screensaver.exe` / `plokplok-screensaver`) as a child process with `--preview` and exact CLI override flags matching the current `draft_config`:
    - `--preview`
    - `--skin <slug>`
    - `--12h` or `--24h`
    - `--seconds` or `--no-seconds`
    - `--date` or `--no-date`
    - `--scale <50..=125>`
    - `--brightness <20..=100>`
    - `--transition <flip|fade|instant>`
    - `--monitors <all|primary>`
    - `--oled-shift` or `--no-oled-shift`
14. Launching fullscreen preview shall **never** write to `config.toml` or alter OS screensaver registration.
15. Candidate executable resolution (`resolve_screensaver_executable_candidates`) shall prioritize:
    1. Sibling `plokplok-screensaver` binary next to `current_exe()` (covers `cargo run` / `target/debug` / `target/release` and bundled installs).
    2. Sibling `PlokPlok.scr` next to `current_exe()` (Windows installed package).
    3. Standard per-user and machine-wide install locations (`%LOCALAPPDATA%\Programs\PlokPlok`, `%ProgramFiles%\PlokPlok` on Windows; `/usr/bin`, `/usr/local/bin` on Linux; sibling inside `.app/Contents/MacOS` on macOS).
    4. `PATH` fallback (`plokplok-screensaver`).
16. While a fullscreen preview child process is active, duplicate preview launches shall be prevented (`preview_running = true`, button shows `"Previewing..."` and is temporarily disabled until the child exits cleanly). Once the user dismisses the fullscreen screensaver (`Esc`, keypress, click, or mouse movement > `10px`), the child terminates and the GUI returns smoothly to interactive state.
17. If spawning the preview executable fails (e.g., binary missing in a partial dev build), the GUI shall never panic; it shall reset `preview_running = false` and surface a concise, plain-language notice (e.g., `"Fullscreen preview couldn't start right now. Make sure the screensaver component is built or installed."`).

### 3.6 Keyboard Navigation, Shortcuts & Plain Business Copy
18. A pure, unit-testable shortcut mapper (`map_keyboard_shortcut`) shall translate key events into `Option<Message>`:
    - `Ctrl+S` (Windows/Linux) or `Cmd+S` (macOS) → `Some(Message::SaveAndApply)`
    - `P`, `Space`, or `F11` (with no command/ctrl/alt modifiers) → `Some(Message::LaunchFullscreenPreview)`
    - `Escape` → `Some(Message::DismissNotice)` (clears active transient banner/notice cleanly)
    - Arrow keys (`Left`, `Right`, `Up`, `Down`) when navigating the `3 × 2` skin picker (or via keyboard skin step helper) move selection cleanly across rows/columns without out-of-bounds panics.
19. All user-facing text in `plokplok-gui` shall use plain, everyday business language and must **never** expose technical terms (`tiny-skia`, `TOML`, `config.toml`, `winit`, `HWND`, `objc2`, `softbuffer`, `CLI`, `RGB`, `stderr`, etc.).

## 4. Data & Interface Contracts

### 4.1 Module Architecture (`crates/plokplok-gui/src/`)
- `theme.rs`:
  - `pub enum UiThemeMode { Dark, Light }`
  - `pub struct UiPalette { ... }` — 15 semantic color fields mapped 1:1 to `docs/design/tokens.json` (`UiPalette::for_mode(mode)`), plus `iced` widget style helper functions (card, elevated surface, skin card with selected/hover/focus states, segmented button track & active thumb, primary/secondary/ghost buttons with uniform `36px` height, slider, toggle switch, status pill).
- `preview.rs`:
  - `pub const EMBEDDED_PREVIEW_WIDTH: u32 = 480;`
  - `pub const EMBEDDED_PREVIEW_HEIGHT: u32 = 270;`
  - `pub const SKIN_SWATCH_WIDTH: u32 = 160;`
  - `pub const SKIN_SWATCH_HEIGHT: u32 = 90;`
  - `pub struct PreviewBuffer { pub width: u32, pub height: u32, pub rgba: Vec<u8> }`
  - `pub struct EmbeddedPreview` — maintains reusable `RenderSurface`, last `ClockSnapshot`, active transition state (`previous`, `current`, `started_at`, `elapsed_ms`), renders static & animated frames, and exposes `render_rgba(&mut self, now: ClockDateTime, config: &AppConfig) -> &[u8]` plus `is_animating(&self) -> bool`.
  - `pub fn build_skin_swatches() -> [(SkinId, PreviewBuffer); 6]` — renders all 6 deterministic `160 × 90` RGBA8 swatches once at startup via `plokplok_render::render_skin_swatch`.
- `launcher.rs`:
  - `pub fn build_preview_cli_args(config: &AppConfig) -> Vec<String>` — deterministic pure builder producing `--preview` + all 9 config override flags (verified round-trip with `plokplok_screensaver::parse_cli_args`!).
  - `pub fn resolve_screensaver_executable_candidates(current_exe: &Path, local_app_data: Option<&Path>, program_files: Option<&Path>) -> Vec<PathBuf>`
  - `pub fn spawn_fullscreen_preview(config: &AppConfig) -> Result<std::process::Child, PreviewLaunchError>` — spawns child via `std::process::Command` directly (zero shell invocation, zero command injection).
- `state.rs`:
  - `pub enum OsScreensaverBadge { Active, NotSet }`
  - `pub enum NoticeKind { Info, Warning, Error }`
  - `pub struct InlineNotice { pub kind: NoticeKind, pub text: String }`
  - `pub enum SkinNavDirection { Left, Right, Up, Down }`
  - `pub enum Message` — covers `SelectSkin(SkinId)`, `NavigateSkin(SkinNavDirection)`, `SetTimeFormat(TimeFormat)`, `ToggleSeconds(bool)`, `ToggleDate(bool)`, `SetScale(u8)`, `SetBrightness(u8)`, `SetTransitionMode(TransitionMode)`, `SetMonitorMode(MonitorMode)`, `ToggleOledPixelShift(bool)`, `ToggleUiTheme`, `TickPreview(ClockDateTime)`, `AnimationTick(u32)`, `LaunchFullscreenPreview`, `FullscreenPreviewFinished(Result<(), String>)`, `ResetChanges`, `SaveAndApply`, `OpenOsSettings`, `DismissNotice`.
  - `pub struct AppState` — holds `saved_config: AppConfig`, `draft_config: AppConfig`, `theme_mode: UiThemeMode`, `os_status: OsScreensaverBadge`, `preview_running: bool`, `notice: Option<InlineNotice>`, and `is_dirty(&self) -> bool`, with pure `pub fn apply(&mut self, msg: Message) -> StateEffect` testable completely headless.
- `app.rs`:
  - Wires `AppState`, `EmbeddedPreview`, cached `iced::widget::image::Handle` swatches, `iced::application` view tree, keyboard + timer subscriptions, child-process preview monitoring task, and official `64 × 64` window icon.
  - Exposes `pub fn run_gui() -> Result<(), GuiError>` invoked from `src/main.rs`.
- `lib.rs`:
  - Preserves `gui_info()` and exports the public modules/types cleanly for both unit/integration tests and `P4-S2`.

### 4.2 Round-Trip Contract with `plokplok-screensaver`
- Every argument list produced by `launcher::build_preview_cli_args(&config)` MUST parse back via `plokplok_screensaver::parse_cli_args` into `CliAction::Run(opts)` with `opts.mode == ScreensaverMode::Preview` and `opts.overrides.apply_to(AppConfig::default()) == config.sanitized()`.

## 5. Edge Cases, Error Handling & Security

- **Out-of-Range Input Clamping:** Slider or programmatic updates to `scale` (`50..=125`) and `brightness` (`20..=100`) always clamp via `AppConfig::sanitized()` before updating state or rendering.
- **No Shell Interpolation:** Spawning `plokplok-screensaver` for fullscreen preview uses `std::process::Command::new(exe).args(args)` directly — never passes strings through `cmd.exe` or `/bin/sh`.
- **No Second `winit` Event Loop:** Fullscreen preview always runs in a separate child process so `iced`'s own `winit` event loop never panics with `EventLoopError::RecreationAttempt`.
- **Single Concurrent Preview Guard:** Pressing `P`/`Space`/`F11` or clicking `Fullscreen Preview` repeatedly while a preview child is already active is a safe no-op until the child exits.
- **Missing Screensaver Binary:** If the screensaver executable cannot be found or spawned, `spawn_fullscreen_preview` returns a structured `PreviewLaunchError` converted into a calm, plain-language inline warning notice without crashing or freezing the UI.
- **Zero-Allocation Steady-State Rendering:** Reusing a single `RenderSurface` and RGBA byte vector in `EmbeddedPreview` prevents heap churn during second ticks and `280ms` flip animations.
- **Window Resize Stability:** At minimum dimensions (`620 × 440 px`) and default dimensions (`700 × 470 px`), the 2-column layout preserves clean padding, non-wrapping badges/segmented controls, and zero overflow or overlapping controls.
- **Strict Pure-Rust Safety:** Zero `unsafe` code in `crates/plokplok-gui`, zero network calls, zero telemetry, and zero modification of `config.toml` during previewing.

## 6. Acceptance Criteria

- [ ] `crates/plokplok-gui` uses `iced` (`0.13`) with CPU-first software rendering (`tiny-skia`, `default-features = false`, no `wgpu` dependency), compiles cleanly under workspace MSRV `1.85` with zero `unsafe` blocks, and passes `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
- [ ] Window launches at `700 × 470 px` (bounded `620 × 440` to `920 × 620`), displays `"PlokPlok"` title and the official PlokPlok window/taskbar icon from `render_app_icon_rgba8(64)`, and fits the entire 3-zone layout (header, 58%/42% 2-column workspace, 52px footer) without scrolling primary controls.
- [ ] Dark (default) and Light `UiPalette` colors match `docs/design/tokens.json` 1:1 across all 15 UI tokens, verified by an automated parity test, and toggling theme updates the entire GUI cleanly.
- [ ] Left Stage displays a live-ticking 16:9 `tiny-skia` embedded clock preview, a `Fullscreen Preview` button, and a `3 × 2` skin picker grid showing all 6 skins (`Classic Dark`, `Light Edition`, `Midnight OLED Minimal`, `Warm Paper`, `Retro Amber Digital`, `Swiss Analog`) with cached miniature swatches and warm amber active border highlight.
- [ ] Right Controls Rail exposes plain-language controls for all 8 customization settings (`12-Hour | 24-Hour`, `Show Seconds`, `Show Date`, `Clock Size 50%–125%`, `Brightness 20%–100%`, `Transition: Flip | Fade | Instant`, `Monitors: All Displays | Primary Only`, `OLED Pixel Shift`), and changing any skin or control updates `draft_config` and re-renders the embedded preview immediately (verified by headless unit/integration tests).
- [ ] `Fullscreen Preview` launches `plokplok-screensaver` in non-destructive `--preview` mode with exact CLI overrides matching `draft_config` (verified by a round-trip test against `plokplok_screensaver::parse_cli_args`), guards against concurrent launches, does not mutate `config.toml`, and returns cleanly to the management window upon dismissal.
- [ ] Keyboard shortcuts (`Ctrl/Cmd+S`, `P`/`Space`/`F11`, `Esc`) and `3 × 2` skin grid arrow navigation are implemented and verified by deterministic unit tests, and all user-facing UI strings contain plain business language with zero technical jargon.
- [ ] Footer displays the unsaved-changes cue and `Reset` / `Open OS Settings` / `Save & Apply` controls with uniform `36px` button heights, `Save & Apply` and `Reset` disabled when clean, and clean message/handler seams ready for `P4-S2`.

## 7. Open Questions & Ambiguities

None — all ambiguities resolved.
