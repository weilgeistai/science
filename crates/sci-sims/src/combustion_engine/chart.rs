//! Pressure and piston-height chart of the four-stroke cycle.
//!
//! Both curves are smooth analytic illustrative functions of the crank angle
//! (see `教学简化` in the metadata): the pressure stays low during intake and
//! exhaust, climbs during compression, spikes right after ignition at 360° and
//! falls as the burning gas expands during the power stroke.

use crate::combustion_engine::normalize_angle;
use crate::combustion_engine::scene::{CRANK_RADIUS, ROD_LENGTH, piston_pin_height};
use sci_core::{Chart, Rgba, Series};

/// Chart title (pinned copy).
pub(crate) const CHART_TITLE: &str = "气缸压力与冲程 (pressure vs crank angle)";
/// Horizontal axis label (pinned copy).
pub(crate) const CHART_X_LABEL: &str = "曲轴转角 (°)";
/// Vertical axis label (pinned copy).
pub(crate) const CHART_Y_LABEL: &str = "相对压力";
/// Legend name of the pressure series.
pub(crate) const SERIES_PRESSURE: &str = "气缸压力 (pressure)";
/// Legend name of the normalised piston-height series.
pub(crate) const SERIES_PISTON: &str = "活塞高度 (piston height)";
/// Sample spacing in degrees.
const SAMPLE_STEP_DEG: f64 = 5.0;
/// Number of samples covering `0..=720` degrees.
const SAMPLE_COUNT: usize = 145;
/// Fixed vertical range of the chart.
const Y_RANGE: (f64, f64) = (0.0, 60.0);

/// Illustrative relative cylinder pressure at `angle_deg` (dimensionless).
///
/// * Intake `[0, 180)`: slightly below atmospheric (~0.88–1.0).
/// * Compression `[180, 360)`: rises smoothly from 1.0 to 9.5.
/// * Power `[360, 540)`: ignition spike peaking near 370° (≈ 57), then
///   falling as the gas expands back to 2.0 at 540°.
/// * Exhaust `[540, 720)`: falls from 2.0 to 1.0.
pub(crate) fn pressure_at(angle_deg: f64) -> f64 {
    let angle = normalize_angle(angle_deg);
    if angle < 180.0 {
        let u = angle / 180.0;
        1.0 - 0.12 * (std::f64::consts::PI * u).sin()
    } else if angle < 360.0 {
        let u = (angle - 180.0) / 180.0;
        1.0 + 8.5 * u.powf(2.4)
    } else if angle < 540.0 {
        let u = (angle - 360.0) / 180.0;
        let base = 2.0 + 7.5 * (1.0 - u).powi(2);
        let spike = 48.0 * (-((u - 0.055) / 0.11).powi(2)).exp();
        base + spike
    } else {
        let v = (angle - 540.0) / 180.0;
        1.0 + (1.0 - v).powi(3)
    }
}

/// Piston pin height normalised to `0..=1` (0 at BDC 180°/540°, 1 at TDC).
pub(crate) fn piston_height_normalized(angle_deg: f64) -> f64 {
    let z = f64::from(piston_pin_height(angle_deg));
    let z_min = f64::from(ROD_LENGTH - CRANK_RADIUS);
    let z_max = f64::from(ROD_LENGTH + CRANK_RADIUS);
    ((z - z_min) / (z_max - z_min)).clamp(0.0, 1.0)
}

/// Builds the static chart (pure function; identical on every frame).
pub(crate) fn build_chart() -> Chart {
    let mut pressure_points = Vec::with_capacity(SAMPLE_COUNT);
    let mut piston_points = Vec::with_capacity(SAMPLE_COUNT);
    for index in 0..SAMPLE_COUNT {
        let angle = index as f64 * SAMPLE_STEP_DEG;
        pressure_points.push([angle, pressure_at(angle)]);
        piston_points.push([angle, piston_height_normalized(angle)]);
    }
    Chart {
        title: CHART_TITLE.to_owned(),
        x_label: CHART_X_LABEL.to_owned(),
        y_label: CHART_Y_LABEL.to_owned(),
        series: vec![
            Series {
                name: SERIES_PRESSURE.to_owned(),
                color: Rgba::rgb(249, 115, 22),
                points: pressure_points,
                dashed: false,
            },
            Series {
                name: SERIES_PISTON.to_owned(),
                color: Rgba::rgb(56, 189, 248),
                points: piston_points,
                dashed: false,
            },
        ],
        reference_lines: Vec::new(),
        y_range: Some(Y_RANGE),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combustion_engine::Stroke;

    fn pressure_at_angle(chart: &Chart, angle: f64) -> f64 {
        chart.series[0]
            .points
            .iter()
            .find(|p| (p[0] - angle).abs() < 1e-9)
            .map(|p| p[1])
            .expect("sample at angle")
    }

    fn piston_at_angle(chart: &Chart, angle: f64) -> f64 {
        chart.series[1]
            .points
            .iter()
            .find(|p| (p[0] - angle).abs() < 1e-9)
            .map(|p| p[1])
            .expect("sample at angle")
    }

    #[test]
    fn chart_is_well_formed_deterministic_and_finite() {
        let chart = build_chart();
        assert_eq!(chart, build_chart());
        assert_eq!(chart.title, "气缸压力与冲程 (pressure vs crank angle)");
        assert_eq!(chart.x_label, "曲轴转角 (°)");
        assert_eq!(chart.y_label, "相对压力");
        assert_eq!(chart.y_range, Some((0.0, 60.0)));
        assert_eq!(chart.series.len(), 2);
        assert_eq!(chart.series[0].name, "气缸压力 (pressure)");
        assert_eq!(chart.series[1].name, "活塞高度 (piston height)");
        assert!(!chart.series[0].dashed);
        assert!(!chart.series[1].dashed);
        for series in &chart.series {
            assert_eq!(series.points.len(), SAMPLE_COUNT);
            assert_eq!(series.points.first().map(|p| p[0]), Some(0.0));
            assert_eq!(series.points.last().map(|p| p[0]), Some(720.0));
            for (index, point) in series.points.iter().enumerate() {
                assert!(point[0].is_finite() && point[1].is_finite(), "{point:?}");
                assert!((point[0] - index as f64 * SAMPLE_STEP_DEG).abs() < 1e-9);
            }
        }
        for point in &chart.series[0].points {
            let y = point[1];
            assert!((0.0..=60.0).contains(&y), "pressure {y} outside y_range");
        }
    }

    #[test]
    fn pressure_curve_shows_low_intake_compression_rise_and_power_spike() {
        let chart = build_chart();
        // Intake: low, slightly below 1.0 in the middle.
        for angle in [0.0, 45.0, 90.0, 135.0, 180.0] {
            let p = pressure_at_angle(&chart, angle);
            assert!((0.85..=1.01).contains(&p), "intake p({angle}) = {p}");
        }
        assert!(pressure_at_angle(&chart, 90.0) < 0.9);
        // Compression: strictly rising from 1.0 to 9.5.
        assert!((pressure_at_angle(&chart, 180.0) - 1.0).abs() < 1e-9);
        let mut previous = 1.0;
        for angle in (185..360).step_by(5) {
            let p = pressure_at_angle(&chart, angle as f64);
            assert!(p > previous, "compression not rising at {angle}: {p}");
            previous = p;
        }
        // Just before 360° compression reaches 9.5; exactly at 360° ignition
        // jumps into the power stroke.
        let before_ignition = pressure_at(359.999);
        assert!(
            (before_ignition - 9.5).abs() < 0.01,
            "compression end {before_ignition}"
        );
        // Power: ignition spike peaking right after 360°, then falling.
        let spike = pressure_at(360.0);
        assert!(spike > 40.0, "spike at 360: {spike}");
        let peak = chart.series[0]
            .points
            .iter()
            .filter(|p| (360.0..540.0).contains(&p[0]))
            .fold((0.0_f64, 0.0_f64), |best, p| {
                if p[1] > best.1 { (p[0], p[1]) } else { best }
            });
        assert!(
            (360.0..400.0).contains(&peak.0),
            "peak should be early in power stroke: {peak:?}"
        );
        assert!(peak.1 > 50.0 && peak.1 <= 60.0, "peak {peak:?}");
        // Falling across the rest of the power stroke.
        let p_370 = pressure_at_angle(&chart, 370.0);
        let p_400 = pressure_at_angle(&chart, 400.0);
        let p_450 = pressure_at_angle(&chart, 450.0);
        let p_500 = pressure_at_angle(&chart, 500.0);
        let p_535 = pressure_at_angle(&chart, 535.0);
        assert!(p_370 > p_400 && p_400 > p_450 && p_450 > p_500 && p_500 > p_535);
        assert!(p_535 > 2.0 && p_535 < 2.5);
        // Exhaust: falls back to ~1.0 and closes the loop at 720°.
        let p_540 = pressure_at_angle(&chart, 540.0);
        let p_600 = pressure_at_angle(&chart, 600.0);
        let p_700 = pressure_at_angle(&chart, 700.0);
        assert!((p_540 - 2.0).abs() < 1e-9);
        assert!(p_600 < p_540 && p_700 < p_600);
        assert!((pressure_at_angle(&chart, 720.0) - 1.0).abs() < 1e-9);
        assert!((pressure_at(720.0) - pressure_at(0.0)).abs() < 1e-9);
    }

    #[test]
    fn piston_height_series_tracks_tdc_and_bdc_per_stroke() {
        let chart = build_chart();
        assert!((piston_at_angle(&chart, 0.0) - 1.0).abs() < 1e-6);
        assert!(piston_at_angle(&chart, 180.0).abs() < 1e-6);
        assert!((piston_at_angle(&chart, 360.0) - 1.0).abs() < 1e-6);
        assert!(piston_at_angle(&chart, 540.0).abs() < 1e-6);
        assert!((piston_at_angle(&chart, 720.0) - 1.0).abs() < 1e-6);
        // Monotonic within each stroke: down (intake, power) / up (compression, exhaust).
        for start in [0.0, 360.0] {
            assert!(
                piston_at_angle(&chart, start) > piston_at_angle(&chart, start + 5.0),
                "piston should move down from {start}°"
            );
        }
        for start in [180.0, 540.0] {
            assert!(
                piston_at_angle(&chart, start) < piston_at_angle(&chart, start + 5.0),
                "piston should move up from {start}°"
            );
        }
        // Mid-stroke samples sit between the extremes.
        for angle in [90.0, 270.0, 450.0, 630.0] {
            let h = piston_at_angle(&chart, angle);
            assert!(h > 0.35 && h < 0.65, "piston height at {angle}: {h}");
        }
        for point in &chart.series[1].points {
            let y = point[1];
            assert!((0.0..=1.0).contains(&y), "piston height {y}");
        }
        // The pressure stroke labels line up with the chart's stroke boundaries.
        assert_eq!(Stroke::from_angle(360.0), Stroke::Power);
        assert_eq!(Stroke::from_angle(540.0), Stroke::Exhaust);
        assert_eq!(Stroke::from_angle(720.0), Stroke::Intake);
    }
}
