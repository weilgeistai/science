//! 2D line chart rendering with nice ticks, grid lines and reference lines.

use egui::{Align2, FontId, Painter, Pos2, Rect, Stroke, pos2, vec2};
use sci_core::Chart;

use crate::theme::{
    CHART_AXIS, CHART_BG, CHART_GRID, CHART_PLOT_BG, CHART_TEXT, HINT_TEXT, to_color32,
};

/// Computes "nice" axis ticks (steps of 1, 2 or 5 × 10^n) inside `[min, max]`.
///
/// Returns an empty vector for non-finite or reversed ranges.
pub fn nice_ticks(min: f64, max: f64, target_count: usize) -> Vec<f64> {
    if !min.is_finite() || !max.is_finite() || max <= min || target_count == 0 {
        return Vec::new();
    }
    let step = nice_number((max - min) / target_count as f64);
    if !step.is_finite() || step <= 0.0 {
        return Vec::new();
    }
    let epsilon = step * 1e-9;
    let mut value = (min / step).ceil() * step;
    let mut ticks = Vec::new();
    let mut guard = 0;
    while value <= max + epsilon && guard < 64 {
        if value >= min - epsilon {
            ticks.push(if value.abs() < epsilon { 0.0 } else { value });
        }
        value += step;
        guard += 1;
    }
    ticks
}

fn nice_number(raw: f64) -> f64 {
    if !raw.is_finite() || raw <= 0.0 {
        return 1.0;
    }
    let exponent = raw.log10().floor();
    let base = 10.0_f64.powf(exponent);
    let fraction = raw / base;
    let nice = if fraction <= 1.0 {
        1.0
    } else if fraction <= 2.0 {
        2.0
    } else if fraction <= 5.0 {
        5.0
    } else {
        10.0
    };
    nice * base
}

pub(crate) fn format_tick(value: f64, step: f64) -> String {
    let decimals = if step.is_finite() && step > 0.0 {
        (-step.log10().floor()).clamp(0.0, 6.0) as usize
    } else {
        0
    };
    let cleaned = if value == 0.0 { 0.0 } else { value };
    format!("{cleaned:.decimals$}")
}

/// Resolved axis ranges for a chart.
#[derive(Debug, Clone, Copy, PartialEq)]
struct ChartRange {
    x_min: f64,
    x_max: f64,
    y_min: f64,
    y_max: f64,
}

fn expand_zero_span(min: f64, max: f64, pad: f64) -> (f64, f64) {
    if max - min > 1e-9 {
        (min, max)
    } else {
        let half = min.abs().max(1.0) * pad;
        (min - half, max + half)
    }
}

fn compute_range(chart: &Chart) -> ChartRange {
    let mut x_min = f64::INFINITY;
    let mut x_max = f64::NEG_INFINITY;
    let mut y_min = f64::INFINITY;
    let mut y_max = f64::NEG_INFINITY;
    for series in &chart.series {
        for point in &series.points {
            if point[0].is_finite() && point[1].is_finite() {
                x_min = x_min.min(point[0]);
                x_max = x_max.max(point[0]);
                y_min = y_min.min(point[1]);
                y_max = y_max.max(point[1]);
            }
        }
    }
    let (mut x_min, mut x_max) = if x_min.is_finite() && x_max.is_finite() {
        let (lo, hi) = expand_zero_span(x_min, x_max, 1.0);
        let span = hi - lo;
        (lo - span * 0.04, hi + span * 0.04)
    } else {
        (0.0, 1.0)
    };
    if x_max <= x_min {
        x_min = 0.0;
        x_max = 1.0;
    }

    let fixed = chart
        .y_range
        .filter(|(lo, hi)| lo.is_finite() && hi.is_finite() && lo < hi);
    let (y_min, y_max) = if let Some((lo, hi)) = fixed {
        (lo, hi)
    } else {
        for line in &chart.reference_lines {
            if line.y.is_finite() {
                y_min = y_min.min(line.y);
                y_max = y_max.max(line.y);
            }
        }
        if y_min.is_finite() && y_max.is_finite() {
            let (lo, hi) = expand_zero_span(y_min, y_max, 1.0);
            let span = hi - lo;
            (lo - span * 0.06, hi + span * 0.06)
        } else {
            (-1.0, 1.0)
        }
    };

    ChartRange {
        x_min,
        x_max,
        y_min,
        y_max,
    }
}

/// Dash length (screen pixels) for `Series.dashed` strokes.
const DASH_LEN: f32 = 7.0;
/// Gap length (screen pixels) between dashes.
const DASH_GAP: f32 = 5.0;

/// Splits a screen-space polyline into dash segments (`[start, end]`),
/// advancing `dash` pixels of ink and `gap` pixels of space along the arc
/// length. Dash phase carries across joints; degenerate or non-finite input is
/// skipped. Returns an empty list for fewer than 2 points or non-positive
/// dash/gap lengths.
fn dash_polyline(points: &[Pos2], dash: f32, gap: f32) -> Vec<[Pos2; 2]> {
    let mut segments = Vec::new();
    if points.len() < 2 || !dash.is_finite() || !gap.is_finite() || dash <= 0.0 || gap <= 0.0 {
        return segments;
    }
    let period = dash + gap;
    let mut phase = 0.0_f32; // arc-length offset within the current dash + gap period
    for pair in points.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let delta = b - a;
        let len = delta.length();
        if !len.is_finite() || len <= 1e-6 {
            continue;
        }
        let dir = delta / len;
        let mut travelled = 0.0_f32;
        while travelled < len {
            let in_period = phase % period;
            let is_dash = in_period < dash;
            let remaining = if is_dash {
                dash - in_period
            } else {
                period - in_period
            };
            let step = remaining.min(len - travelled);
            if is_dash && step > 0.0 {
                let p0 = a + dir * travelled;
                let p1 = a + dir * (travelled + step);
                if p0.x.is_finite() && p0.y.is_finite() && p1.x.is_finite() && p1.y.is_finite() {
                    segments.push([p0, p1]);
                }
            }
            travelled += step;
            phase += step;
            if phase >= period {
                phase -= period;
            }
        }
    }
    segments
}

/// Renders `chart` into `rect`; handles empty, single-point, zero-span and
/// non-finite data without panicking.
pub fn draw_chart(painter: &Painter, rect: Rect, chart: &Chart) {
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
        &chart.title,
        FontId::proportional(15.0),
        CHART_TEXT,
    );

    let plot = Rect::from_min_max(
        pos2(rect.left() + 62.0, rect.top() + 48.0),
        pos2(rect.right() - 16.0, rect.bottom() - 42.0),
    );
    if plot.width() < 24.0 || plot.height() < 24.0 {
        return;
    }
    painter.rect_filled(plot, 4.0, CHART_PLOT_BG);

    let range = compute_range(chart);
    let x_span = range.x_max - range.x_min;
    let y_span = range.y_max - range.y_min;
    if !x_span.is_finite() || x_span <= 0.0 || !y_span.is_finite() || y_span <= 0.0 {
        return;
    }
    let map_x =
        |x: f64| -> f32 { plot.left() + ((x - range.x_min) / x_span) as f32 * plot.width() };
    let map_y =
        |y: f64| -> f32 { plot.bottom() - ((y - range.y_min) / y_span) as f32 * plot.height() };

    // Grid and tick labels.
    let x_ticks = nice_ticks(range.x_min, range.x_max, 6);
    let y_ticks = nice_ticks(range.y_min, range.y_max, 5);
    let tick_step = |ticks: &[f64]| -> f64 {
        ticks
            .windows(2)
            .next()
            .map_or(1.0, |pair| (pair[1] - pair[0]).abs())
    };
    let x_step = tick_step(&x_ticks);
    let y_step = tick_step(&y_ticks);
    let tick_font = FontId::proportional(12.0);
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
            pos2(x, plot.bottom() + 5.0),
            Align2::CENTER_TOP,
            format_tick(tick, x_step),
            tick_font.clone(),
            HINT_TEXT,
        );
    }

    // Axes.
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

    // Axis labels.
    painter.text(
        pos2(plot.center().x, rect.bottom() - 4.0),
        Align2::CENTER_BOTTOM,
        &chart.x_label,
        FontId::proportional(12.0),
        HINT_TEXT,
    );
    painter.text(
        pos2(rect.left() + 12.0, rect.top() + 29.0),
        Align2::LEFT_TOP,
        &chart.y_label,
        FontId::proportional(12.0),
        HINT_TEXT,
    );

    let clipped = painter.with_clip_rect(plot);

    // Reference lines.
    for reference in &chart.reference_lines {
        if !reference.y.is_finite() {
            continue;
        }
        let y = map_y(reference.y);
        if !y.is_finite() {
            continue;
        }
        let color = to_color32(reference.color);
        let stroke = Stroke::new(1.2, color);
        let mut offset = 0.0;
        while offset < plot.width() {
            let end = (offset + 7.0).min(plot.width());
            clipped.line_segment(
                [pos2(plot.left() + offset, y), pos2(plot.left() + end, y)],
                stroke,
            );
            offset += 11.0;
        }
        if y >= plot.top() + 10.0 && y <= plot.bottom() - 4.0 {
            painter.text(
                pos2(plot.right() - 6.0, y - 2.0),
                Align2::RIGHT_BOTTOM,
                &reference.label,
                FontId::proportional(11.0),
                color,
            );
        }
    }

    // Series.
    let mut has_any_valid_point = false;
    for series in &chart.series {
        let stroke = Stroke::new(2.2, to_color32(series.color));
        let mut run: Vec<Pos2> = Vec::new();
        let mut first_valid: Option<Pos2> = None;
        let mut valid_count = 0usize;
        let flush = |run: &mut Vec<Pos2>| {
            if series.dashed {
                for [from, to] in dash_polyline(run, DASH_LEN, DASH_GAP) {
                    clipped.line_segment([from, to], stroke);
                }
            } else {
                for pair in run.windows(2) {
                    clipped.line_segment([pair[0], pair[1]], stroke);
                }
            }
            run.clear();
        };
        for point in &series.points {
            if !point[0].is_finite() || !point[1].is_finite() {
                flush(&mut run);
                continue;
            }
            let pos = Pos2::new(map_x(point[0]), map_y(point[1]));
            if !pos.x.is_finite() || !pos.y.is_finite() {
                flush(&mut run);
                continue;
            }
            valid_count += 1;
            first_valid.get_or_insert(pos);
            run.push(pos);
        }
        flush(&mut run);
        if valid_count > 0 {
            has_any_valid_point = true;
        }
        if valid_count == 1
            && let Some(single) = first_valid
        {
            clipped.circle_filled(single, 3.5, stroke.color);
        }
    }

    if !has_any_valid_point {
        painter.text(
            plot.center(),
            Align2::CENTER_CENTER,
            "暂无数据",
            FontId::proportional(14.0),
            HINT_TEXT,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::Rect;
    use sci_core::{ReferenceLine, Series};

    fn chart_with(points: Vec<[f64; 2]>, y_range: Option<(f64, f64)>) -> Chart {
        Chart {
            title: "t".to_owned(),
            x_label: "x".to_owned(),
            y_label: "y".to_owned(),
            series: vec![Series {
                name: "s".to_owned(),
                color: sci_core::Rgba::rgb(255, 128, 0),
                points,
                dashed: false,
            }],
            reference_lines: vec![ReferenceLine {
                y: 0.0,
                label: "zero".to_owned(),
                color: sci_core::Rgba::rgb(100, 200, 255),
            }],
            y_range,
        }
    }

    fn chart_with_series(points: Vec<[f64; 2]>, dashed: bool) -> Chart {
        let mut chart = chart_with(points, Some((-1.0, 1.0)));
        chart.reference_lines.clear();
        chart.series[0].dashed = dashed;
        chart
    }

    /// Counts the painted line segments of the single series in `chart`
    /// (stroke width 2.2 with the series' color; grid/axis strokes differ).
    fn series_line_segments(chart: &Chart) -> usize {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let rect = Rect::from_min_size(Pos2::ZERO, vec2(600.0, 260.0));
            draw_chart(ui.painter(), rect, chart);
        });
        output.textures_delta.clear();
        let target = to_color32(chart.series[0].color);
        output
            .shapes
            .iter()
            .filter(|clipped| {
                matches!(
                    clipped.shape,
                    egui::Shape::LineSegment { stroke, .. }
                        if stroke.color == target && (stroke.width - 2.2).abs() < 1e-6
                )
            })
            .count()
    }

    #[test]
    fn dash_polyline_breaks_a_stroke_into_dashes_and_gaps() {
        let pts = vec![Pos2::new(0.0, 0.0), Pos2::new(100.0, 0.0)];
        let dashes = dash_polyline(&pts, DASH_LEN, DASH_GAP);
        assert!(dashes.len() >= 8, "100 px 应被切成多段：{}", dashes.len());
        for seg in &dashes {
            let len = (seg[1] - seg[0]).length();
            assert!(len > 0.0 && len <= DASH_LEN + 1e-3, "段长 {len}");
        }
        let first_gap = (dashes[1][0] - dashes[0][1]).length();
        assert!((first_gap - DASH_GAP).abs() < 1e-3, "间隙 {first_gap}");
        assert!(dashes.windows(2).all(|w| w[0][1].x <= w[1][0].x));
        let drawn: f32 = dashes.iter().map(|s| (s[1] - s[0]).length()).sum();
        assert!(
            drawn < 70.0 && drawn > 45.0,
            "100 px 中实线部分约 58 px，实际 {drawn}"
        );
        // 拐弯的折线：划线沿弧长连续（跨越拐点仍分成多段）
        let bent = vec![
            Pos2::new(0.0, 0.0),
            Pos2::new(50.0, 0.0),
            Pos2::new(50.0, 50.0),
        ];
        let bent_dashes = dash_polyline(&bent, DASH_LEN, DASH_GAP);
        assert!(bent_dashes.len() >= 8);
        let bent_drawn: f32 = bent_dashes.iter().map(|s| (s[1] - s[0]).length()).sum();
        assert!(bent_drawn < 70.0 && bent_drawn > 45.0);
        // 一段划跨过拐点：两段拼接总长仍 ≈ DASH_LEN，且在拐点处连续（无空隙）。
        let dash_across = vec![
            Pos2::new(0.0, 0.0),
            Pos2::new(5.0, 0.0),
            Pos2::new(5.0, 10.0),
        ];
        let across = dash_polyline(&dash_across, DASH_LEN, DASH_GAP);
        assert!(across.len() >= 3);
        assert!((across[0][1] - Pos2::new(5.0, 0.0)).length() < 1e-3);
        assert!((across[1][0] - Pos2::new(5.0, 0.0)).length() < 1e-3);
        let dash_across_len =
            (across[0][1] - across[0][0]).length() + (across[1][1] - across[1][0]).length();
        assert!(
            (dash_across_len - DASH_LEN).abs() < 1e-3,
            "跨拐点的一划总长应仍为 {DASH_LEN}，实际 {dash_across_len}"
        );
        // 空隙跨过拐点：沿折线的空隙弧长仍 ≈ DASH_GAP（拐点在弧长 10 px 处）。
        let gap_across = vec![
            Pos2::new(0.0, 0.0),
            Pos2::new(10.0, 0.0),
            Pos2::new(10.0, 20.0),
        ];
        let gap_segs = dash_polyline(&gap_across, DASH_LEN, DASH_GAP);
        assert!(gap_segs.len() >= 3);
        let corner = Pos2::new(10.0, 0.0);
        let gap_len = (corner - gap_segs[0][1]).length() + (gap_segs[1][0] - corner).length();
        assert!(
            (gap_len - DASH_GAP).abs() < 1e-3,
            "跨拐点的空隙弧长应仍为 {DASH_GAP}，实际 {gap_len}"
        );
        // 退化输入安全
        assert!(dash_polyline(&[], DASH_LEN, DASH_GAP).is_empty());
        assert!(dash_polyline(&[Pos2::new(1.0, 1.0)], DASH_LEN, DASH_GAP).is_empty());
        assert!(dash_polyline(&pts, 0.0, DASH_GAP).is_empty());
    }

    #[test]
    fn dashed_series_draws_more_segments_than_solid() {
        let points: Vec<[f64; 2]> = (0..=40)
            .map(|i| [i as f64, (i as f64 * 0.3).sin()])
            .collect();
        let solid = chart_with_series(points.clone(), false);
        let dashed = chart_with_series(points, true);
        assert!(!solid.series[0].dashed);
        assert!(dashed.series[0].dashed);
        let solid_segments = series_line_segments(&solid);
        let dashed_segments = series_line_segments(&dashed);
        assert_eq!(solid_segments, 40, "实线 41 点 -> 40 段");
        assert!(
            dashed_segments > solid_segments * 2,
            "虚线应被切成更多段：实线 {solid_segments}，虚线 {dashed_segments}"
        );
    }

    fn render_chart(chart: &Chart) {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let rect = Rect::from_min_size(Pos2::ZERO, vec2(600.0, 260.0));
            draw_chart(ui.painter(), rect, chart);
        });
        output.textures_delta.clear();
    }

    #[test]
    fn fractional_tick_labels_keep_one_decimal() {
        assert_eq!(format_tick(0.0, 0.5), "0.0");
        assert_eq!(format_tick(0.5, 0.5), "0.5");
        assert_eq!(format_tick(1.0, 0.5), "1.0");
        assert_eq!(format_tick(2.5, 0.5), "2.5");
        assert_eq!(format_tick(220.0, 100.0), "220");
    }

    #[test]
    fn nice_ticks_produce_regular_steps() {
        let ticks = nice_ticks(0.0, 100.0, 5);
        assert_eq!(ticks, vec![0.0, 20.0, 40.0, 60.0, 80.0, 100.0]);

        let ticks = nice_ticks(-30.0, 150.0, 6);
        assert!(!ticks.is_empty());
        for tick in &ticks {
            assert!((-30.0..=150.0).contains(tick));
        }
        let step = ticks[1] - ticks[0];
        for pair in ticks.windows(2) {
            assert!(((pair[1] - pair[0]) - step).abs() < 1e-9);
        }

        assert!(nice_ticks(f64::NAN, 1.0, 5).is_empty());
        assert!(nice_ticks(5.0, 1.0, 5).is_empty());
        assert!(nice_ticks(0.0, 1.0, 0).is_empty());
    }

    #[test]
    fn ranges_handle_degenerate_data() {
        let empty = chart_with(Vec::new(), None);
        let range = compute_range(&empty);
        assert!(range.x_min < range.x_max && range.y_min < range.y_max);

        let single = chart_with(vec![[5.0, 10.0]], None);
        let range = compute_range(&single);
        assert!(range.x_min < 5.0 && range.x_max > 5.0);
        assert!(range.y_min <= 0.0 && range.y_max >= 10.0);

        let flat = chart_with(vec![[0.0, 7.0], [1.0, 7.0], [2.0, 7.0]], None);
        let range = compute_range(&flat);
        assert!(range.y_min < 7.0 && range.y_max > 7.0);
        assert!(range.y_min <= 0.0, "reference line included in auto range");

        let nan = chart_with(vec![[f64::NAN, 1.0], [1.0, f64::INFINITY]], None);
        let range = compute_range(&nan);
        assert!(range.x_min <= range.x_max && range.y_min <= range.y_max);

        let fixed = chart_with(vec![[0.0, 500.0]], Some((-30.0, 150.0)));
        let clamped = compute_range(&fixed);
        assert_eq!((clamped.y_min, clamped.y_max), (-30.0, 150.0));
    }

    #[test]
    fn drawing_degenerate_charts_never_panics() {
        render_chart(&chart_with(Vec::new(), None));
        render_chart(&chart_with(vec![[0.0, 0.0]], None));
        render_chart(&chart_with(vec![[0.0, 0.0], [0.0, 0.0], [0.0, 0.0]], None));
        render_chart(&chart_with(
            vec![[0.0, 0.0], [f64::NAN, 1.0], [2.0, f64::NAN], [4.0, 4.0]],
            None,
        ));
        render_chart(&chart_with(vec![[0.0, 0.0]], Some((5.0, 5.0))));

        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let zero = Rect::from_min_size(Pos2::ZERO, vec2(0.0, 0.0));
            draw_chart(ui.painter(), zero, &chart_with(vec![[0.0, 0.0]], None));
            let tiny = Rect::from_min_size(Pos2::ZERO, vec2(40.0, 40.0));
            draw_chart(ui.painter(), tiny, &chart_with(vec![[0.0, 0.0]], None));
        });
        output.textures_delta.clear();
    }
}
