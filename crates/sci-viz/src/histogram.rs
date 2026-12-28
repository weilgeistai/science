//! 2D histogram renderer with optional overlaid curves.

use egui::{Align2, FontId, Painter, Pos2, Rect, Stroke, pos2, vec2};
use sci_core::Histogram;

use crate::chart::{format_tick, nice_ticks};
use crate::theme::{
    CHART_AXIS, CHART_BG, CHART_GRID, CHART_PLOT_BG, CHART_TEXT, HINT_TEXT, to_color32,
};

fn compute_ranges(histogram: &Histogram) -> ((f64, f64), (f64, f64)) {
    let mut x_min = f64::INFINITY;
    let mut x_max = f64::NEG_INFINITY;
    for bin in &histogram.bins {
        if bin.lo.is_finite() && bin.hi.is_finite() && bin.hi > bin.lo {
            x_min = x_min.min(bin.lo);
            x_max = x_max.max(bin.hi);
        }
    }
    for curve in &histogram.curves {
        for point in &curve.points {
            if point[0].is_finite() && point[1].is_finite() {
                x_min = x_min.min(point[0]);
                x_max = x_max.max(point[0]);
            }
        }
    }
    let fixed_x = histogram
        .x_range
        .filter(|(lo, hi)| lo.is_finite() && hi.is_finite() && lo < hi);
    let (mut x_min, mut x_max) = if let Some((lo, hi)) = fixed_x {
        (lo, hi)
    } else if x_min.is_finite() && x_max.is_finite() && x_max > x_min {
        (x_min, x_max)
    } else {
        (0.0, 1.0)
    };
    if x_max <= x_min {
        x_min = 0.0;
        x_max = 1.0;
    }

    let mut y_max = 0.0_f64;
    for bin in &histogram.bins {
        if bin.value.is_finite() {
            y_max = y_max.max(bin.value);
        }
    }
    for curve in &histogram.curves {
        for point in &curve.points {
            if point[1].is_finite() {
                y_max = y_max.max(point[1]);
            }
        }
    }
    let fixed_y = histogram
        .y_range
        .filter(|(lo, hi)| lo.is_finite() && hi.is_finite() && lo < hi);
    let (y_min, y_max) = if let Some((lo, hi)) = fixed_y {
        (lo, hi)
    } else if y_max > 0.0 && y_max.is_finite() {
        (0.0, y_max * 1.12)
    } else {
        (0.0, 1.0)
    };
    ((x_min, x_max), (y_min, y_max))
}

/// Renders `histogram` into `rect`; handles empty bins, NaN values, zero-span
/// ranges and degenerate rectangles without panicking.
pub fn draw_histogram(painter: &Painter, rect: Rect, histogram: &Histogram) {
    if !rect.width().is_finite()
        || !rect.height().is_finite()
        || rect.width() <= 0.0
        || rect.height() <= 0.0
    {
        return;
    }
    painter.rect_filled(rect, 8.0, CHART_BG);
    painter.text(
        rect.min + vec2(12.0, 7.0),
        Align2::LEFT_TOP,
        &histogram.title,
        FontId::proportional(15.0),
        CHART_TEXT,
    );

    let plot = Rect::from_min_max(
        pos2(rect.left() + 56.0, rect.top() + 42.0),
        pos2(rect.right() - 14.0, rect.bottom() - 34.0),
    );
    if plot.width() < 24.0 || plot.height() < 24.0 {
        return;
    }
    painter.rect_filled(plot, 4.0, CHART_PLOT_BG);

    let ((x_min, x_max), (y_min, y_max)) = compute_ranges(histogram);
    let x_span = x_max - x_min;
    let y_span = y_max - y_min;
    if !x_span.is_finite() || x_span <= 0.0 || !y_span.is_finite() || y_span <= 0.0 {
        return;
    }
    let map_x = |x: f64| -> f32 { plot.left() + ((x - x_min) / x_span) as f32 * plot.width() };
    let map_y = |y: f64| -> f32 { plot.bottom() - ((y - y_min) / y_span) as f32 * plot.height() };

    let x_ticks = nice_ticks(x_min, x_max, 5);
    let y_ticks = nice_ticks(y_min, y_max, 4);
    let tick_step = |ticks: &[f64]| -> f64 {
        ticks
            .windows(2)
            .next()
            .map_or(1.0, |pair| (pair[1] - pair[0]).abs())
    };
    let x_step = tick_step(&x_ticks);
    let y_step = tick_step(&y_ticks);
    let tick_font = FontId::proportional(11.0);

    for &tick in &y_ticks {
        let y = map_y(tick);
        if !y.is_finite() {
            continue;
        }
        painter.line_segment(
            [pos2(plot.left(), y), pos2(plot.right(), y)],
            Stroke::new(1.0, CHART_GRID),
        );
        painter.text(
            pos2(plot.left() - 6.0, y),
            Align2::RIGHT_CENTER,
            format_tick(tick, y_step),
            tick_font.clone(),
            HINT_TEXT,
        );
    }
    for &tick in &x_ticks {
        let x = map_x(tick);
        if !x.is_finite() {
            continue;
        }
        painter.line_segment(
            [pos2(x, plot.top()), pos2(x, plot.bottom())],
            Stroke::new(1.0, CHART_GRID),
        );
        painter.text(
            pos2(x, plot.bottom() + 4.0),
            Align2::CENTER_TOP,
            format_tick(tick, x_step),
            tick_font.clone(),
            HINT_TEXT,
        );
    }

    let axis_stroke = Stroke::new(1.5, CHART_AXIS);
    painter.line_segment(
        [
            pos2(plot.left(), plot.top()),
            pos2(plot.left(), plot.bottom()),
        ],
        axis_stroke,
    );
    painter.line_segment(
        [
            pos2(plot.left(), plot.bottom()),
            pos2(plot.right(), plot.bottom()),
        ],
        axis_stroke,
    );

    painter.text(
        pos2(plot.center().x, rect.bottom() - 3.0),
        Align2::CENTER_BOTTOM,
        &histogram.x_label,
        FontId::proportional(12.0),
        HINT_TEXT,
    );
    painter.text(
        pos2(rect.left() + 12.0, rect.top() + 27.0),
        Align2::LEFT_TOP,
        &histogram.y_label,
        FontId::proportional(12.0),
        HINT_TEXT,
    );

    let clipped = painter.with_clip_rect(plot);
    let baseline = map_y(y_min.max(0.0)).clamp(plot.top(), plot.bottom());

    // Bars.
    let bar_color = to_color32(histogram.color);
    for bin in &histogram.bins {
        if !bin.lo.is_finite() || !bin.hi.is_finite() || bin.hi <= bin.lo || !bin.value.is_finite()
        {
            continue;
        }
        let x0 = map_x(bin.lo);
        let x1 = map_x(bin.hi);
        let y = map_y(bin.value);
        if !x0.is_finite() || !x1.is_finite() || !y.is_finite() {
            continue;
        }
        let left = x0.min(x1) + 1.0;
        let right = x0.max(x1) - 1.0;
        if right <= left {
            continue;
        }
        let top = y.min(baseline);
        let bottom = y.max(baseline);
        let bar = Rect::from_min_max(pos2(left, top), pos2(right, bottom));
        clipped.rect_filled(bar, 2.0, bar_color);
    }

    // Overlay curves.
    for curve in &histogram.curves {
        let stroke = Stroke::new(2.0, to_color32(curve.color));
        let mut previous: Option<Pos2> = None;
        for point in &curve.points {
            if !point[0].is_finite() || !point[1].is_finite() {
                previous = None;
                continue;
            }
            let position = pos2(map_x(point[0]), map_y(point[1]));
            if !position.x.is_finite() || !position.y.is_finite() {
                previous = None;
                continue;
            }
            if let Some(prev) = previous {
                clipped.line_segment([prev, position], stroke);
            }
            previous = Some(position);
        }
    }
}

/// egui widget hosting the histogram renderer.
pub struct HistogramView;

impl HistogramView {
    /// Draws `histogram` at full available width and the given `height`.
    pub fn show(ui: &mut egui::Ui, histogram: &Histogram, height: f32) {
        let width = ui.available_width().max(1.0);
        let height = if height.is_finite() {
            height.max(1.0)
        } else {
            1.0
        };
        let (rect, _response) = ui.allocate_exact_size(vec2(width, height), egui::Sense::hover());
        if rect.width() > 0.0 && rect.height() > 0.0 {
            let painter = ui.painter_at(rect);
            draw_histogram(&painter, rect, histogram);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Pos2, vec2};
    use sci_core::{HistogramBin, Rgba, Series};

    fn render(histogram: &Histogram) {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let rect = Rect::from_min_size(Pos2::ZERO, vec2(600.0, 220.0));
            draw_histogram(ui.painter(), rect, histogram);
        });
        output.textures_delta.clear();
    }

    fn sample_histogram() -> Histogram {
        Histogram {
            title: "t".to_owned(),
            x_label: "x".to_owned(),
            y_label: "y".to_owned(),
            color: Rgba::with_alpha(96, 165, 250, 180),
            bins: vec![
                HistogramBin {
                    lo: 0.0,
                    hi: 4.0,
                    value: 20.0,
                },
                HistogramBin {
                    lo: 4.0,
                    hi: 8.0,
                    value: 50.0,
                },
            ],
            curves: vec![Series {
                name: "theory".to_owned(),
                color: Rgba::rgb(251, 146, 60),
                points: vec![[2.0, 22.0], [6.0, 48.0]],
                dashed: false,
            }],
            x_range: Some((0.0, 8.0)),
            y_range: None,
        }
    }

    #[test]
    fn ranges_fit_bins_and_curves() {
        let histogram = sample_histogram();
        let ((x_min, x_max), (y_min, y_max)) = compute_ranges(&histogram);
        assert_eq!((x_min, x_max), (0.0, 8.0));
        assert!(y_min == 0.0 && y_max > 50.0);

        let empty = Histogram {
            bins: Vec::new(),
            curves: Vec::new(),
            x_range: None,
            y_range: None,
            ..sample_histogram()
        };
        let ((x_min, x_max), (y_min, y_max)) = compute_ranges(&empty);
        assert!(x_min < x_max && y_min < y_max);
    }

    #[test]
    fn degenerate_histograms_render_without_panicking() {
        render(&sample_histogram());

        let mut nan = sample_histogram();
        nan.bins.push(HistogramBin {
            lo: f64::NAN,
            hi: 1.0,
            value: f64::NAN,
        });
        nan.curves[0].points.push([f64::INFINITY, 2.0]);
        render(&nan);

        let flat = Histogram {
            bins: vec![HistogramBin {
                lo: 1.0,
                hi: 1.0,
                value: 0.0,
            }],
            curves: Vec::new(),
            x_range: Some((5.0, 5.0)),
            y_range: Some((0.0, 0.0)),
            ..sample_histogram()
        };
        render(&flat);

        let empty = Histogram {
            bins: Vec::new(),
            curves: Vec::new(),
            x_range: None,
            y_range: None,
            ..sample_histogram()
        };
        render(&empty);

        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let rect = Rect::from_min_size(Pos2::ZERO, vec2(0.0, f32::NAN));
            draw_histogram(ui.painter(), rect, &sample_histogram());
        });
        output.textures_delta.clear();
    }
}
