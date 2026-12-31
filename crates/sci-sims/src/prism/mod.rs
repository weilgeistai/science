//! Prism: white light is a mixture of seven colours; a glass prism bends
//! each colour by a different amount (dispersion) and splits white light
//! into a rainbow, while seven coloured beams recombine into white light.

use sci_core::{
    ActionSpec, CameraPreset, Chart, ParamSet, ParamSpec, Readout, Rgba, Scene3D, Series, SimError,
    SimMetadata, SimOutput, Simulation, Subject, Vec3,
};

use crate::SimDescriptor;

mod inset;
mod scene;

pub(crate) const METADATA: SimMetadata = SimMetadata {
    id: "prism",
    title: "白光与棱镜 (White Light & Prism)",
    subject: Subject::Physics,
    branch: "光学 (Optics)",
    tags: &[
        "光的色散 (dispersion)",
        "白光的组成 (white light)",
        "三棱镜 (prism)",
    ],
    summary: "白光不是一种颜色：它由红橙黄绿蓝靛紫七种颜色的光混合而成。不同颜色的光在玻璃里的折射率不同（红光偏折最小、紫光最大），所以一束白光射进三棱镜后会被分解成七色彩带；反过来，七种颜色的光会聚在一起也能合成白光。",
    hint: "拖动「色散强度 (dispersion)」滑块改变七色光折射率的差别：调到 0 时七色重新合成白光，调大分得更开；点「七色光混合 (mix colors) / 棱镜分光 (split with prism)」按钮在分光与混合两个演示之间切换。",
    note: "小知识：白光由红、橙、黄、绿、蓝、靛、紫七种颜色的光组成。光从空气斜射入玻璃时会发生折射，偏折程度由折射率 n 决定；不同颜色的光折射率略有不同——红光折射率最小、偏折最少，紫光折射率最大、偏折最多，这种现象叫色散 (dispersion)。三棱镜的两个侧面不平行，光进去和出来时向同一侧偏折，不同颜色被分开得越来越远，就在屏幕上形成七色彩带；雨后阳光穿过小水滴时发生类似的色散，就形成了彩虹。教学简化：本模拟把玻璃的折射率差夸张为 0.10（真实玻璃红光与紫光的折射率差约 0.02–0.03），不模拟具体波长、真实玻璃牌号与光的反射损失。",
    canvas_hint: "拖动「色散强度 (dispersion)」滑块改变色散强弱 · 点按钮切换「七色光混合 / 棱镜分光」 · Shift/右键拖拽旋转视角 · 滚轮缩放 · 双击复位",
};

const PARAM_DISPERSION: &str = "dispersion";
const DISPERSION_MIN: f64 = 0.0;
const DISPERSION_MAX: f64 = 2.0;
const DISPERSION_DEFAULT: f64 = 1.0;

const ACTION_TOGGLE: &str = "toggle_mode";
const ACTIONS_SPLIT: [ActionSpec; 1] = [ActionSpec {
    id: ACTION_TOGGLE,
    label: "七色光混合 (mix colors)",
    description: "切到七色光混合：红橙黄绿蓝靛紫七条彩色光束会聚成一束白光",
}];
const ACTIONS_MIX: [ActionSpec; 1] = [ActionSpec {
    id: ACTION_TOGGLE,
    label: "棱镜分光 (split with prism)",
    description: "切回棱镜分光：一束白光射进三棱镜，被分解成七色彩带",
}];

/// Seven spectral colours ordered red -> violet.
pub(crate) const SPECTRUM: [(Rgba, &str); 7] = [
    (Rgba::rgb(239, 68, 68), "红 (red)"),
    (Rgba::rgb(249, 115, 22), "橙 (orange)"),
    (Rgba::rgb(250, 204, 21), "黄 (yellow)"),
    (Rgba::rgb(34, 197, 94), "绿 (green)"),
    (Rgba::rgb(59, 130, 246), "蓝 (blue)"),
    (Rgba::rgb(79, 70, 229), "靛 (indigo)"),
    (Rgba::rgb(168, 85, 247), "紫 (violet)"),
];

/// Refractive index of the glass for red (index 0) at dispersion 1.0.
pub(crate) const N_BASE: f64 = 1.50;
/// Extra refractive index from red to violet at dispersion 1.0. This is
/// exaggerated for teaching: real glass spans roughly 0.02–0.03.
pub(crate) const N_SPREAD: f64 = 0.10;

// ---- Prism geometry (xz plane, x right, z up) ----
/// Apex of the triangular prism.
pub(crate) const PRISM_A: (f64, f64) = (0.0, 15.0);
/// Bottom-left corner.
pub(crate) const PRISM_B: (f64, f64) = (-5.5, 5.5);
/// Bottom-right corner.
pub(crate) const PRISM_C: (f64, f64) = (5.5, 5.5);
/// Start point of the incident white beam (the light source on the left).
pub(crate) const RAY_START: (f64, f64) = (-16.0, 6.0);
/// Incident beam direction: 20° above the horizontal (up-right).
pub(crate) const RAY_ANGLE_DEG: f64 = 20.0;
/// x position of the vertical screen.
pub(crate) const SCREEN_X: f64 = 17.0;
const EPS: f64 = 1e-12;
/// Defensive bound on the screen landing height.
const SCREEN_Z_LIMIT: f64 = 25.0;

fn sub(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    (a.0 - b.0, a.1 - b.1)
}

fn dot(a: (f64, f64), b: (f64, f64)) -> f64 {
    a.0 * b.0 + a.1 * b.1
}

fn cross(a: (f64, f64), b: (f64, f64)) -> f64 {
    a.0 * b.1 - a.1 * b.0
}

fn normalize(a: (f64, f64)) -> (f64, f64) {
    let len = a.0.hypot(a.1);
    if len.is_finite() && len > EPS {
        (a.0 / len, a.1 / len)
    } else {
        (1.0, 0.0)
    }
}

fn to_vec3(point: (f64, f64)) -> Vec3 {
    Vec3::new(point.0 as f32, 0.0, point.1 as f32)
}

/// Refractive index of colour `index` (0 = red .. 6 = violet).
fn refractive_index(index: usize, dispersion: f64) -> f64 {
    N_BASE + N_SPREAD * dispersion * (index as f64 / 6.0)
}

/// Unit normal of the face `from -> to` pointing into the prism.
fn inward_normal(from: (f64, f64), to: (f64, f64)) -> (f64, f64) {
    let edge = sub(to, from);
    let normal = normalize((edge.1, -edge.0));
    let centroid = (
        (PRISM_A.0 + PRISM_B.0 + PRISM_C.0) / 3.0,
        (PRISM_A.1 + PRISM_B.1 + PRISM_C.1) / 3.0,
    );
    if dot(normal, sub(centroid, from)) < 0.0 {
        (-normal.0, -normal.1)
    } else {
        normal
    }
}

/// Vector Snell refraction in the xz plane.
///
/// `normal` is the unit surface normal opposing the incident ray (so that
/// `normal · direction < 0`) and `eta` is the ratio `n_from / n_to`. Total
/// internal reflection is clamped to the grazing direction (`k = 0`) so the
/// trace always stays finite; at the pinned geometry the critical angle is
/// reached for n >= 1.527 (yellow -> violet at dispersion 1.0).
fn refract(direction: (f64, f64), normal: (f64, f64), eta: f64) -> (f64, f64) {
    let cos_i = -dot(direction, normal);
    let k = 1.0 - eta * eta * (1.0 - cos_i * cos_i);
    let cos_t = k.max(0.0).sqrt();
    let scale = eta * cos_i - cos_t;
    normalize((
        eta * direction.0 + scale * normal.0,
        eta * direction.1 + scale * normal.1,
    ))
}

/// Intersection of the ray `entry + t · dir` with the right face segment
/// A -> C, clamped defensively so degenerate input still yields a finite point
/// on the face.
fn intersect_right_face(
    entry: (f64, f64),
    dir: (f64, f64),
    right_edge: (f64, f64),
    right_len_sq: f64,
) -> (f64, f64) {
    let midpoint = (
        PRISM_A.0 + 0.5 * right_edge.0,
        PRISM_A.1 + 0.5 * right_edge.1,
    );
    let denom = cross(dir, right_edge);
    if denom.abs() <= EPS || right_len_sq <= EPS {
        return midpoint;
    }
    let t = cross(sub(PRISM_A, entry), right_edge) / denom;
    if !t.is_finite() || t <= 0.0 {
        return midpoint;
    }
    let hit = (entry.0 + t * dir.0, entry.1 + t * dir.1);
    let s_raw = dot(sub(hit, PRISM_A), right_edge) / right_len_sq;
    if !s_raw.is_finite() {
        return midpoint;
    }
    let s = s_raw.clamp(0.0, 1.0);
    (PRISM_A.0 + s * right_edge.0, PRISM_A.1 + s * right_edge.1)
}

/// Where the outgoing ray lands on the screen at x = SCREEN_X.
fn screen_landing(exit: (f64, f64), dir: (f64, f64)) -> (f64, f64) {
    let fallback_z = if exit.1.is_finite() { exit.1 } else { 0.0 };
    if dir.0 <= 1e-3 {
        return (SCREEN_X, fallback_z.clamp(-SCREEN_Z_LIMIT, SCREEN_Z_LIMIT));
    }
    let t = (SCREEN_X - exit.0) / dir.0;
    let z = exit.1 + t * dir.1;
    let z = if z.is_finite() {
        z.clamp(-SCREEN_Z_LIMIT, SCREEN_Z_LIMIT)
    } else {
        fallback_z.clamp(-SCREEN_Z_LIMIT, SCREEN_Z_LIMIT)
    };
    (SCREEN_X, z)
}

/// One traced colour ray of the dispersed spectrum.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SpectrumRay {
    /// Colour index 0 (red) ..= 6 (violet).
    pub(crate) index: usize,
    /// Colour of the ray.
    pub(crate) color: Rgba,
    /// Entry point on the left prism face.
    pub(crate) entry: Vec3,
    /// Exit point on the right prism face.
    pub(crate) exit: Vec3,
    /// Where the ray lands on the screen at x = 17.
    pub(crate) screen_hit: Vec3,
    /// Unit outgoing direction in the xz plane.
    pub(crate) dir_out: Vec3,
}

/// Result of tracing all seven colours through the prism.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SpectrumTrace {
    /// Effective dispersion (finite, clamped to 0..=2).
    pub(crate) dispersion: f64,
    /// Seven rays ordered red -> violet.
    pub(crate) rays: Vec<SpectrumRay>,
    /// Deviation angle of the red ray in degrees.
    pub(crate) red_deviation_deg: f64,
    /// Deviation angle of the violet ray in degrees.
    pub(crate) violet_deviation_deg: f64,
    /// Screen landing height for each colour.
    pub(crate) screen_z: Vec<f32>,
}

/// Traces the seven colours of white light through the prism.
///
/// The incident white ray starts at `RAY_START` and travels up-right at
/// `RAY_ANGLE_DEG` into the left face of the prism (near the minimum-deviation
/// arrangement, so no colour suffers total internal reflection); each colour
/// refracts into the glass (n = 1 -> n_i), crosses to the right face, refracts
/// out (n_i -> 1) and lands on the screen at `x = SCREEN_X`.
pub(crate) fn trace_spectrum(dispersion: f64) -> SpectrumTrace {
    let dispersion = if dispersion.is_finite() {
        dispersion.clamp(DISPERSION_MIN, DISPERSION_MAX)
    } else {
        DISPERSION_DEFAULT
    };
    let angle = RAY_ANGLE_DEG.to_radians();
    let d_in = (angle.cos(), angle.sin());
    let left_normal = {
        let inward = inward_normal(PRISM_B, PRISM_A);
        (-inward.0, -inward.1)
    };
    let right_inward = inward_normal(PRISM_A, PRISM_C);
    let right_edge = sub(PRISM_C, PRISM_A);
    let right_len_sq = dot(right_edge, right_edge);
    let entry = {
        let left_edge = sub(PRISM_A, PRISM_B);
        let denom = cross(d_in, left_edge);
        if denom.abs() > EPS {
            let t = cross(sub(PRISM_B, RAY_START), left_edge) / denom;
            (RAY_START.0 + t * d_in.0, RAY_START.1 + t * d_in.1)
        } else {
            PRISM_B
        }
    };
    let mut rays = Vec::with_capacity(SPECTRUM.len());
    let mut deviations = Vec::with_capacity(SPECTRUM.len());
    for (index, (color, _)) in SPECTRUM.iter().enumerate() {
        let n = refractive_index(index, dispersion);
        // Air -> glass at the left face.
        let d_inside = refract(d_in, left_normal, 1.0 / n);
        // Straight through the glass to the right face A -> C.
        let exit = intersect_right_face(entry, d_inside, right_edge, right_len_sq);
        // Glass -> air at the right face.
        let right_normal = if dot(right_inward, d_inside) < 0.0 {
            right_inward
        } else {
            (-right_inward.0, -right_inward.1)
        };
        let mut d_out = refract(d_inside, right_normal, n);
        if !d_out.0.is_finite() || !d_out.1.is_finite() || d_out.0 <= 1e-3 {
            d_out = (1.0, 0.0);
        }
        let dev_cross = d_in.0 * d_out.1 - d_in.1 * d_out.0;
        let dev_dot = dot(d_in, d_out);
        let deviation_deg = dev_cross.abs().atan2(dev_dot).to_degrees();
        let screen_hit = screen_landing(exit, d_out);
        rays.push(SpectrumRay {
            index,
            color: *color,
            entry: to_vec3(entry),
            exit: to_vec3(exit),
            screen_hit: to_vec3(screen_hit),
            dir_out: to_vec3(d_out),
        });
        deviations.push(deviation_deg);
    }
    let screen_z = rays.iter().map(|ray| ray.screen_hit.z).collect();
    SpectrumTrace {
        dispersion,
        rays,
        red_deviation_deg: deviations.first().copied().unwrap_or(0.0),
        violet_deviation_deg: deviations.last().copied().unwrap_or(0.0),
        screen_z,
    }
}

/// The two demos: splitting white light with the prism, or mixing seven
/// coloured beams back into white light.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    /// White light through the prism -> seven colours on the screen.
    Split,
    /// Seven coloured beams converging through a lens -> white light.
    Mix,
}

pub struct PrismSim {
    params: ParamSet,
    time: f64,
    mode: Mode,
}

impl Default for PrismSim {
    fn default() -> Self {
        Self::new()
    }
}

impl PrismSim {
    /// Creates the simulation in split mode with dispersion 1.0×.
    pub fn new() -> Self {
        let params = ParamSet::new(vec![ParamSpec {
            id: PARAM_DISPERSION,
            label: "色散强度 (dispersion)",
            description: "七色光折射率的差别：0 时七色折射率相同、重新合成白光；调大则分得更开",
            min: DISPERSION_MIN,
            max: DISPERSION_MAX,
            default: DISPERSION_DEFAULT,
            step: 0.1,
            unit: "×",
        }])
        .unwrap_or_default();
        let mut sim = Self {
            params,
            time: 0.0,
            mode: Mode::Split,
        };
        sim.reset(0);
        sim
    }

    /// Current dispersion clamped into the slider range.
    pub(crate) fn dispersion(&self) -> f64 {
        self.params
            .get(PARAM_DISPERSION)
            .filter(|value| value.is_finite())
            .map(|value| value.clamp(DISPERSION_MIN, DISPERSION_MAX))
            .unwrap_or(DISPERSION_DEFAULT)
    }

    /// Current demo mode.
    pub(crate) fn mode(&self) -> Mode {
        self.mode
    }
}

impl Simulation for PrismSim {
    fn metadata(&self) -> SimMetadata {
        METADATA
    }

    fn param_set(&self) -> &ParamSet {
        &self.params
    }

    fn param_set_mut(&mut self) -> &mut ParamSet {
        &mut self.params
    }

    fn reset(&mut self, _seed: u64) {
        self.time = 0.0;
        self.mode = Mode::Split;
        let _ = self.params.set(PARAM_DISPERSION, DISPERSION_DEFAULT);
    }

    fn step(&mut self, dt: f64) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        self.time += dt.min(0.05);
    }

    fn output(&self) -> SimOutput {
        let trace = trace_spectrum(self.dispersion());
        let points: Vec<[f64; 2]> = (0..SPECTRUM.len())
            .map(|index| [index as f64, refractive_index(index, trace.dispersion)])
            .collect();
        let chart = Chart {
            title: "七色光的折射率（色散）".to_owned(),
            x_label: "颜色（红 0 -> 紫 6，顺序）".to_owned(),
            y_label: "折射率 n".to_owned(),
            series: vec![Series {
                name: "折射率 n".to_owned(),
                color: Rgba::rgb(250, 204, 21),
                points,
                dashed: false,
            }],
            reference_lines: Vec::new(),
            y_range: Some((1.45, 1.65)),
        };
        let mode = self.mode();
        let mode_text = match mode {
            Mode::Split => "棱镜分光 (split)",
            Mode::Mix => "七色光混合 (mix)",
        };
        let on_screen = match mode {
            Mode::Mix => "白光 (white light)",
            Mode::Split if trace.dispersion > 0.001 => "七色彩带 (rainbow)",
            Mode::Split => "白色光斑 (white spot)",
        };
        let readouts = vec![
            Readout {
                label: "模式 (mode)".to_owned(),
                value: mode_text.to_owned(),
            },
            Readout {
                label: "色散强度 (dispersion)".to_owned(),
                value: format!("{:.1}×", trace.dispersion),
            },
            Readout {
                label: "红光偏折角 (red deviation)".to_owned(),
                value: format!("{:.1}°", trace.red_deviation_deg),
            },
            Readout {
                label: "紫光偏折角 (violet deviation)".to_owned(),
                value: format!("{:.1}°", trace.violet_deviation_deg),
            },
            Readout {
                label: "屏幕上的光 (on screen)".to_owned(),
                value: on_screen.to_owned(),
            },
        ];
        let mut scene = Scene3D::default();
        scene::add_scene(self, &mut scene);
        SimOutput {
            scene,
            inset: Some(inset::build_inset(self.time)),
            chart: Some(chart),
            histogram: None,
            panels: Vec::new(),
            readouts,
        }
    }

    fn actions(&self) -> &[ActionSpec] {
        match self.mode {
            Mode::Split => &ACTIONS_SPLIT,
            Mode::Mix => &ACTIONS_MIX,
        }
    }

    fn trigger_action(&mut self, id: &str) -> Result<(), SimError> {
        match id {
            ACTION_TOGGLE => {
                self.mode = match self.mode {
                    Mode::Split => Mode::Mix,
                    Mode::Mix => Mode::Split,
                };
                Ok(())
            }
            _ => Err(SimError::UnknownAction(id.to_owned())),
        }
    }

    fn initial_view(&self) -> Option<CameraPreset> {
        Some(CameraPreset {
            yaw: 0.0,
            pitch: 0.30,
            distance: 46.0,
            target: Vec3::new(0.0, 0.0, 9.0),
        })
    }
}

/// Catalog entry for the prism simulation.
pub fn descriptor() -> SimDescriptor {
    SimDescriptor {
        metadata: METADATA,
        factory: || Box::new(PrismSim::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sci_core::Simulation;

    /// Value of the readout whose label contains the given text.
    fn readout(sim: &PrismSim, part: &str) -> String {
        sim.output()
            .readouts
            .iter()
            .find(|r| r.label.contains(part))
            .map(|r| r.value.clone())
            .unwrap_or_default()
    }

    #[test]
    fn prism_splits_white_light_into_seven_colors() {
        let trace = trace_spectrum(1.0);
        assert_eq!(trace.rays.len(), 7);
        assert_eq!(trace.screen_z.len(), 7);
        assert!((trace.dispersion - 1.0).abs() < 1e-12);
        for (index, ray) in trace.rays.iter().enumerate() {
            assert_eq!(ray.index, index);
            assert_eq!(ray.color, SPECTRUM[index].0);
            assert!(ray.entry.is_finite());
            assert!(ray.exit.is_finite());
            assert!(ray.screen_hit.is_finite());
            assert!(ray.dir_out.is_finite());
            assert_eq!(
                trace.screen_z[index], ray.screen_hit.z,
                "screen_z mirrors screen_hit.z"
            );
        }
        assert!(trace.red_deviation_deg > 0.0);
        assert!(trace.violet_deviation_deg > trace.red_deviation_deg);
        assert!((trace.screen_z[6] - trace.screen_z[0]).abs() >= 1.5);

        // Red -> violet bends further, so the screen hits move strictly down
        // (decreasing z) in the fixed geometry.
        for pair in trace.screen_z.windows(2) {
            assert!(
                pair[1] < pair[0] - 1e-4,
                "screen z must decrease strictly red->violet: {:?}",
                trace.screen_z
            );
        }
        assert!(trace.screen_z[6] < trace.screen_z[0]);

        let sim = PrismSim::new();
        let out = sim.output();
        assert_eq!(out.readouts.len(), 5);
        let labels: Vec<&str> = out.readouts.iter().map(|r| r.label.as_str()).collect();
        assert_eq!(
            labels,
            vec![
                "模式 (mode)",
                "色散强度 (dispersion)",
                "红光偏折角 (red deviation)",
                "紫光偏折角 (violet deviation)",
                "屏幕上的光 (on screen)",
            ]
        );
        assert_eq!(readout(&sim, "模式"), "棱镜分光 (split)");
        assert_eq!(readout(&sim, "色散强度"), "1.0×");
        assert_eq!(
            readout(&sim, "红光偏折角"),
            format!("{:.1}°", trace.red_deviation_deg)
        );
        assert_eq!(
            readout(&sim, "紫光偏折角"),
            format!("{:.1}°", trace.violet_deviation_deg)
        );
        assert_ne!(
            readout(&sim, "红光偏折角"),
            readout(&sim, "紫光偏折角"),
            "violet deviation must format differently from red"
        );
        assert_eq!(readout(&sim, "屏幕上的光"), "七色彩带 (rainbow)");
        assert_eq!(trace_spectrum(1.0), trace, "trace is deterministic");
    }

    #[test]
    fn zero_dispersion_recombines_colors_into_white_spot() {
        let trace = trace_spectrum(0.0);
        let first = &trace.rays[0];
        for ray in &trace.rays {
            assert!((ray.exit.x - first.exit.x).abs() <= 1e-4);
            assert!((ray.exit.z - first.exit.z).abs() <= 1e-4);
            assert!((ray.screen_hit.x - first.screen_hit.x).abs() <= 1e-4);
            assert!((ray.screen_hit.z - first.screen_hit.z).abs() <= 1e-4);
            assert!((ray.dir_out.x - first.dir_out.x).abs() <= 1e-4);
            assert!((ray.dir_out.z - first.dir_out.z).abs() <= 1e-4);
        }
        assert!((trace.screen_z[6] - trace.screen_z[0]).abs() <= 1e-4);
        assert!((trace.red_deviation_deg - trace.violet_deviation_deg).abs() < 1e-9);

        let mut sim = PrismSim::new();
        sim.param_set_mut().set(PARAM_DISPERSION, 0.0).unwrap();
        assert_eq!(readout(&sim, "色散强度"), "0.0×");
        assert_eq!(readout(&sim, "屏幕上的光"), "白色光斑 (white spot)");
        assert_eq!(
            readout(&sim, "红光偏折角"),
            readout(&sim, "紫光偏折角"),
            "at dispersion 0 red and violet deviate identically"
        );
    }

    #[test]
    fn dispersion_chart_tracks_refractive_index() {
        let mut sim = PrismSim::new();
        let specs = sim.param_set().specs();
        assert_eq!(specs.len(), 1);
        let spec = &specs[0];
        assert_eq!(spec.id, "dispersion");
        assert_eq!(spec.label, "色散强度 (dispersion)");
        assert_eq!(spec.min, 0.0);
        assert_eq!(spec.max, 2.0);
        assert_eq!(spec.default, 1.0);
        assert_eq!(spec.step, 0.1);
        assert_eq!(spec.unit, "×");
        assert_eq!(sim.param_set().get(PARAM_DISPERSION), Some(1.0));

        let out = sim.output();
        let chart = out.chart.expect("chart");
        assert_eq!(chart.title, "七色光的折射率（色散）");
        assert_eq!(chart.x_label, "颜色（红 0 -> 紫 6，顺序）");
        assert_eq!(chart.y_label, "折射率 n");
        assert_eq!(chart.y_range, Some((1.45, 1.65)));
        assert!(chart.reference_lines.is_empty());
        assert_eq!(chart.series.len(), 1);
        let series = &chart.series[0];
        assert_eq!(series.name, "折射率 n");
        assert_eq!(series.color, Rgba::rgb(250, 204, 21));
        assert!(!series.dashed);
        assert_eq!(series.points.len(), 7);
        for (index, point) in series.points.iter().enumerate() {
            assert_eq!(point[0], index as f64);
            let expected = 1.50 + 0.10 * (index as f64 / 6.0);
            assert!((point[1] - expected).abs() < 1e-12);
        }
        assert!((series.points[0][1] - 1.50).abs() < 1e-12);
        assert!((series.points[6][1] - 1.60).abs() < 1e-12);

        // dispersion = 2.0 -> endpoints 1.50 and 1.70.
        assert_eq!(sim.param_set_mut().set(PARAM_DISPERSION, 2.0).unwrap(), 2.0);
        let chart = sim.output().chart.expect("chart");
        let points = &chart.series[0].points;
        assert_eq!(points.len(), 7);
        assert!((points[0][1] - 1.50).abs() < 1e-12);
        assert!((points[6][1] - 1.70).abs() < 1e-12);

        // ParamSet clamps out-of-range writes to 0..=2.
        assert_eq!(sim.param_set_mut().set(PARAM_DISPERSION, 5.0).unwrap(), 2.0);
        assert_eq!(sim.param_set().get(PARAM_DISPERSION), Some(2.0));
        assert_eq!(
            sim.param_set_mut().set(PARAM_DISPERSION, -3.0).unwrap(),
            0.0
        );
        assert_eq!(sim.param_set().get(PARAM_DISPERSION), Some(0.0));
        assert!(sim.param_set_mut().set(PARAM_DISPERSION, f64::NAN).is_err());
        assert_eq!(sim.param_set().get(PARAM_DISPERSION), Some(0.0));
    }

    #[test]
    fn toggle_action_switches_between_split_and_mix() {
        let mut sim = PrismSim::new();
        assert_eq!(sim.mode(), Mode::Split);
        assert_eq!(readout(&sim, "模式"), "棱镜分光 (split)");
        assert_eq!(readout(&sim, "屏幕上的光"), "七色彩带 (rainbow)");
        assert_eq!(sim.actions().len(), 1);
        assert_eq!(sim.actions()[0].id, "toggle_mode");
        assert_eq!(sim.actions()[0].label, "七色光混合 (mix colors)");
        assert!(sim.actions()[0].label.contains("混合"));
        assert_eq!(
            sim.actions()[0].description,
            "切到七色光混合：红橙黄绿蓝靛紫七条彩色光束会聚成一束白光"
        );

        sim.trigger_action("toggle_mode").unwrap();
        assert_eq!(sim.mode(), Mode::Mix);
        assert_eq!(readout(&sim, "模式"), "七色光混合 (mix)");
        assert_eq!(readout(&sim, "屏幕上的光"), "白光 (white light)");
        assert_eq!(sim.actions().len(), 1);
        assert_eq!(sim.actions()[0].id, "toggle_mode");
        assert_eq!(sim.actions()[0].label, "棱镜分光 (split with prism)");
        assert!(sim.actions()[0].label.contains("棱镜分光"));
        assert_eq!(
            sim.actions()[0].description,
            "切回棱镜分光：一束白光射进三棱镜，被分解成七色彩带"
        );
        // Mix mode still shows the deviation angles computed for the current
        // dispersion.
        let trace = trace_spectrum(1.0);
        assert_eq!(
            readout(&sim, "红光偏折角"),
            format!("{:.1}°", trace.red_deviation_deg)
        );
        assert_eq!(
            readout(&sim, "紫光偏折角"),
            format!("{:.1}°", trace.violet_deviation_deg)
        );

        // Even at dispersion 0, mix mode always says white light.
        sim.param_set_mut().set(PARAM_DISPERSION, 0.0).unwrap();
        assert_eq!(readout(&sim, "屏幕上的光"), "白光 (white light)");
        sim.param_set_mut().set(PARAM_DISPERSION, 1.0).unwrap();

        sim.trigger_action("toggle_mode").unwrap();
        assert_eq!(sim.mode(), Mode::Split);
        assert_eq!(readout(&sim, "模式"), "棱镜分光 (split)");
        assert_eq!(readout(&sim, "屏幕上的光"), "七色彩带 (rainbow)");
        assert_eq!(sim.actions()[0].label, "七色光混合 (mix colors)");
        assert!(matches!(
            sim.trigger_action("spin"),
            Err(SimError::UnknownAction(_))
        ));
    }

    #[test]
    fn trace_is_finite_for_all_dispersions() {
        let mut samples = 0usize;
        for step in 0..=20 {
            let dispersion = step as f64 * 0.1;
            let trace = trace_spectrum(dispersion);
            samples += 1;
            assert_eq!(trace.rays.len(), 7);
            assert_eq!(trace.screen_z.len(), 7);
            assert!((trace.dispersion - dispersion).abs() < 1e-12);
            assert!(trace.red_deviation_deg.is_finite());
            assert!(trace.violet_deviation_deg.is_finite());
            assert!(trace.red_deviation_deg > 0.0);
            assert!(trace.violet_deviation_deg >= trace.red_deviation_deg);
            for (index, ray) in trace.rays.iter().enumerate() {
                assert_eq!(ray.index, index);
                assert!(ray.entry.is_finite(), "entry finite at {dispersion}");
                assert!(ray.exit.is_finite(), "exit finite at {dispersion}");
                assert!(ray.screen_hit.is_finite(), "hit finite at {dispersion}");
                assert!(ray.dir_out.is_finite(), "dir finite at {dispersion}");
                assert!(ray.dir_out.x > 0.0, "ray heads right at {dispersion}");
                // Entry point is the fixed intersection with the left face.
                let left_s = (ray.entry.x + 5.5) / 5.5;
                assert!(
                    (0.0..=1.0).contains(&left_s),
                    "entry on left face at {dispersion}"
                );
                let left_face_z = 5.5 + 9.5 * left_s;
                assert!(
                    (ray.entry.z - left_face_z).abs() < 1e-3,
                    "entry z {} vs left face {left_face_z} at {dispersion}",
                    ray.entry.z
                );
                assert!((ray.entry.x - (-2.327)).abs() < 0.01);
                assert!((ray.entry.z - 10.976).abs() < 0.01);
                // Exit point lies on the right face A(0,15) -> C(5.5,5.5).
                let s = ray.exit.x / 5.5;
                assert!(
                    (0.0..=1.0).contains(&s),
                    "exit on right face at {dispersion}"
                );
                let face_z = 15.0 - 9.5 * s;
                assert!(
                    (ray.exit.z - face_z).abs() < 1e-3,
                    "exit z {} vs face {face_z} at {dispersion}",
                    ray.exit.z
                );
                // Screen hits at x = 17 within the defensive bound.
                assert!((ray.screen_hit.x - 17.0).abs() < 1e-4);
                assert!(ray.screen_hit.z.abs() <= 25.0);
                assert_eq!(trace.screen_z[index], ray.screen_hit.z);
            }
        }
        assert_eq!(samples, 21);

        // Defensive sanitising: non-finite falls back to 1.0, out-of-range clamps.
        assert!((trace_spectrum(f64::NAN).dispersion - 1.0).abs() < 1e-12);
        assert!((trace_spectrum(f64::INFINITY).dispersion - 1.0).abs() < 1e-12);
        assert!((trace_spectrum(5.0).dispersion - 2.0).abs() < 1e-12);
        assert!((trace_spectrum(-1.0).dispersion - 0.0).abs() < 1e-12);
    }

    #[test]
    fn reset_and_non_finite_dt() {
        let mut sim = PrismSim::new();
        sim.param_set_mut().set(PARAM_DISPERSION, 0.4).unwrap();
        sim.trigger_action("toggle_mode").unwrap();
        assert_eq!(sim.mode(), Mode::Mix);
        sim.step(0.02);
        sim.step(0.04);
        assert!((sim.time - 0.06).abs() < 1e-12);
        sim.step(f64::NAN);
        sim.step(f64::INFINITY);
        sim.step(f64::NEG_INFINITY);
        sim.step(0.0);
        sim.step(-1.0);
        assert!((sim.time - 0.06).abs() < 1e-12, "invalid dt ignored");
        sim.step(1e9);
        assert!((sim.time - 0.11).abs() < 1e-12, "dt clamped to 0.05 s");

        // Reset zeroes time, returns to split mode and restores the default
        // dispersion.
        sim.reset(7);
        assert_eq!(sim.time, 0.0);
        assert_eq!(sim.mode(), Mode::Split);
        assert_eq!(sim.param_set().get(PARAM_DISPERSION), Some(1.0));
        let first = sim.output();
        let second = sim.output();
        assert_eq!(first, second, "output is deterministic");
        sim.step(0.01);
        assert_eq!(sim.time, 0.01);
        assert_eq!(first.readouts, sim.output().readouts);
        assert_eq!(first.chart, sim.output().chart);
    }

    #[test]
    fn metadata_and_initial_view_match_the_spec() {
        let sim = PrismSim::new();
        let meta = sim.metadata();
        assert_eq!(meta, METADATA);
        assert_eq!(meta.id, "prism");
        assert_eq!(meta.title, "白光与棱镜 (White Light & Prism)");
        assert_eq!(meta.subject, Subject::Physics);
        assert_eq!(meta.branch, "光学 (Optics)");
        assert_eq!(
            meta.tags,
            &[
                "光的色散 (dispersion)",
                "白光的组成 (white light)",
                "三棱镜 (prism)"
            ]
        );
        assert!(meta.summary.contains("七种颜色"));
        assert!(meta.summary.contains("折射率"));
        assert!(meta.summary.contains("三棱镜"));
        assert!(meta.hint.contains("色散强度"));
        assert!(meta.hint.contains("七色光混合"));
        assert!(meta.hint.contains("棱镜分光"));
        assert!(meta.note.contains("七种颜色"));
        assert!(meta.note.contains("折射率"));
        assert!(meta.note.contains("色散"));
        assert!(meta.note.contains("彩虹"));
        assert!(meta.note.contains("教学简化"));
        assert!(meta.note.contains("0.10"));
        assert!(meta.canvas_hint.contains("色散强度"));

        let preset = sim.initial_view().expect("preset");
        assert_eq!(
            preset,
            CameraPreset {
                yaw: 0.0,
                pitch: 0.30,
                distance: 46.0,
                target: Vec3::new(0.0, 0.0, 9.0),
            }
        );

        let out = sim.output();
        assert!(!out.scene.lines.is_empty());
        assert!(!out.scene.polygons.is_empty());
        assert!(!out.scene.labels.is_empty());
        assert!(out.inset.is_some());
        assert!(out.histogram.is_none());
        assert!(out.panels.is_empty());
        assert!(out.chart.is_some());

        let descriptor = descriptor();
        assert_eq!(descriptor.metadata.id, "prism");
        assert_eq!((descriptor.factory)().metadata(), METADATA);
    }
}
