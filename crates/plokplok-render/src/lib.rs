//! CPU-first 2D clock rendering engine, built-in clock skins, and brand asset pipeline for PlokPlok.

pub mod brand;
pub mod color;
pub mod engine;
pub mod fonts;
pub mod layout;
pub(crate) mod shapes;
pub mod showcase;
pub mod skins;
pub mod surface;

pub use engine::{ClockRenderer, RenderFrame, render_skin_swatch, render_skin_swatch_into};
pub use fonts::{
    FontMetrics, FontRole, font_metrics, measure_tabular_digit_run, tabular_digit_cell_width,
};
pub use layout::{
    BASE_VIEWPORT_FILL_RATIO, Orientation, RectF, SAFE_MARGIN_RATIO, SplitFlapLayout,
    TILE_ASPECT_RATIO, TILE_CORNER_RADIUS_RATIO, TILE_GAP_RATIO, compute_split_flap_layout,
};
pub use skins::{
    ClassicDarkSkin, LightEditionSkin, MidnightOledSkin, RenderableClockSkin, RetroAmberSkin,
    SkinRegistry, SwissAnalogSkin, WarmPaperSkin, builtin_skin, segment_mask_for_digit,
};
pub use surface::{RenderError, RenderSurface};

use plokplok_core::APP_NAME;

/// Returns a descriptive identifier for the rendering crate wired to `plokplok-core`.
pub fn renderer_info() -> String {
    format!("{APP_NAME} CPU-first 2D Renderer")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renderer_info_references_core_app_name() {
        let info = renderer_info();
        assert!(info.contains(APP_NAME));
        assert!(info.contains("Renderer"));
    }
}
