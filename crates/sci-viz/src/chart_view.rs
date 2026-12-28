//! egui widget hosting the 2D chart renderer.

use egui::{Sense, Ui, vec2};
use sci_core::Chart;

use crate::chart::draw_chart;

/// A simple 2D chart widget.
pub struct ChartView;

impl ChartView {
    /// Draws `chart` at full available width and the given `height`.
    pub fn show(ui: &mut Ui, chart: &Chart, height: f32) {
        let width = ui.available_width().max(1.0);
        let height = if height.is_finite() {
            height.max(1.0)
        } else {
            1.0
        };
        let (rect, _response) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        if rect.width() > 0.0 && rect.height() > 0.0 {
            let painter = ui.painter_at(rect);
            draw_chart(&painter, rect, chart);
        }
    }
}
