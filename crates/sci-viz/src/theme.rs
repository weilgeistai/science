//! Shared colors and conversion helpers for the visualization layer.

use egui::Color32;
use sci_core::Rgba;

/// Flat background of the 3D canvas (historical; superseded by the radial
/// gradient [`CANVAS_BG_CENTER`] -> [`CANVAS_BG_EDGE`]).
pub const CANVAS_BG: Color32 = Color32::from_rgb(10, 16, 30);
/// Centre colour of the 3D canvas radial background gradient.
pub const CANVAS_BG_CENTER: Color32 = Color32::from_rgb(22, 32, 56);
/// Edge colour of the 3D canvas radial background gradient.
pub const CANVAS_BG_EDGE: Color32 = Color32::from_rgb(8, 12, 24);
/// Nominal opacity of a contact shadow at ground level (0..=255).
///
/// Simulations can use this as the `alpha` when declaring a
/// [`sci_core::Shadow`]; the renderer honours each shadow's own alpha
/// and fades it with height.
pub const SHADOW_ALPHA: u8 = 90;
/// Background of the chart container.
pub const CHART_BG: Color32 = Color32::from_rgb(15, 23, 42);
/// Background of the inner plot area.
pub const CHART_PLOT_BG: Color32 = Color32::from_rgb(17, 26, 48);
/// Grid line color.
pub const CHART_GRID: Color32 = Color32::from_rgb(40, 54, 84);
/// Axis line color.
pub const CHART_AXIS: Color32 = Color32::from_rgb(100, 116, 139);
/// Primary chart text.
pub const CHART_TEXT: Color32 = Color32::from_rgb(226, 232, 240);
/// Muted / hint text.
pub const HINT_TEXT: Color32 = Color32::from_rgb(148, 163, 184);
/// Bright headings.
pub const TITLE_COLOR: Color32 = Color32::from_rgb(241, 245, 249);
/// Background of readout cards.
pub const CARD_BG: Color32 = Color32::from_rgb(24, 34, 58);
/// Main body text on dark backgrounds.
pub const BODY_TEXT: Color32 = Color32::from_rgb(203, 213, 225);
/// Accent color for highlighted values.
pub const ACCENT: Color32 = Color32::from_rgb(125, 211, 252);

/// Converts a contract [`Rgba`] into an egui [`Color32`].
pub fn to_color32(color: Rgba) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r, color.g, color.b, color.a)
}

/// Mixes `color` toward white by `amount  in  [0, 1]`.
pub fn lighten(color: Rgba, amount: f32) -> Rgba {
    let amount = if amount.is_finite() {
        amount.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let mix = |channel: u8| -> u8 {
        let c = f32::from(channel);
        (c + (255.0 - c) * amount).round().clamp(0.0, 255.0) as u8
    };
    Rgba {
        r: mix(color.r),
        g: mix(color.g),
        b: mix(color.b),
        a: color.a,
    }
}
