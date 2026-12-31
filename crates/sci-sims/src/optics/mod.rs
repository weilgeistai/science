//! Periscope: two parallel plane mirrors at 45° turn light from the object
//! 90° down and 90° right into the eye, demonstrating the law of reflection.

use sci_core::{
    ActionSpec, CameraPreset, Chart, ParamSet, ParamSpec, Readout, ReferenceLine, Rgba, Scene3D,
    Series, SimError, SimMetadata, SimOutput, Simulation, Subject, Vec3,
};

use crate::SimDescriptor;

mod inset;
mod scene;

pub(crate) const METADATA: SimMetadata = SimMetadata {
    id: "periscope",
    title: "潜望镜 (Periscope)",
    subject: Subject::Physics,
    branch: "光学 (Optics)",
    tags: &[
        "光的反射 (reflection)",
        "平面镜 (plane mirror)",
        "潜望镜 (periscope)",
    ],
    summary: "左边的物体发出水平光线，被潜望镜的上镜反射 90° 竖直向下，再被下镜反射 90° 水平向右，从目镜射进右边的眼睛；两面镜子都与水平面成 45° 时入射角 = 反射角 = 45°。",
    hint: "拖动「镜子角度 (mirror angle)」滑块改变两面平行平面镜的倾角：只有接近 45° 时，光线经上镜、下镜两次反射才能恰好从目镜射入眼睛；角度偏离后光线会打在管壁上被挡住。也可以点「对准 45° (align)」按钮一键恢复。",
    note: "小知识：光的反射定律 (law of reflection) 指出，反射光线、入射光线和法线在同一平面内，反射光线与入射光线分居法线两侧，而且反射角等于入射角 (reflection angle = incidence angle)。光在同种均匀介质中沿直线传播，所以本模拟用直线段追踪光线：物体 -> 上镜 -> 下镜 -> 眼睛。潜望镜利用两面互相平行的 45° 平面镜，让光线经过两次 90° 转折后回到原来的水平方向，这样人在低处就能看到高墙或障碍物后面的物体——潜艇、坦克和战壕里的观察镜都用到这个原理。教学简化：镜面是理想平面镜，不模拟折射、像差和光在玻璃里的微小偏折，也不演示像的倒正与左右变换。",
    canvas_hint: "拖动「镜子角度」滑块改变两面镜子角度 · Shift/右键拖拽旋转视角 · 滚轮缩放 · 双击复位",
};

const PARAM_ANGLE: &str = "mirror_angle";
const ANGLE_MIN: f64 = 20.0;
const ANGLE_MAX: f64 = 70.0;
const ANGLE_DEFAULT: f64 = 45.0;

const ACTION_ALIGN: &str = "align";
const ACTIONS: [ActionSpec; 1] = [ActionSpec {
    id: ACTION_ALIGN,
    label: "对准 45° (align)",
    description: "把两面平行镜子一起转回 45°（入射角 = 反射角 = 45°）",
}];

const COLOR_LIGHT_SERIES: Rgba = Rgba::rgb(253, 224, 71);
const COLOR_REFERENCE_LINE: Rgba = Rgba::rgb(148, 163, 184);

const OBJECT_X: f64 = -12.5;
const OBJECT_Z: f64 = 16.0;
const TOP_MIRROR_X: f64 = 0.0;
const TOP_MIRROR_Z: f64 = 16.0;
const LOWER_MIRROR_X: f64 = 0.0;
const LOWER_MIRROR_Z: f64 = 4.5;
const MIRROR_HALF_LENGTH: f64 = 2.5;
const TUBE_HALF_WIDTH: f64 = 2.4;
const TUBE_Z_MIN: f64 = 2.0;
const TUBE_Z_MAX: f64 = 18.0;
const BOTTOM_BOX_X_MIN: f64 = -2.4;
const BOTTOM_BOX_X_MAX: f64 = 4.5;
const BOTTOM_BOX_Z_MIN: f64 = 2.9;
const BOTTOM_BOX_Z_MAX: f64 = 6.1;
const EYE_X: f64 = 7.5;
const EYE_Z: f64 = 4.5;
const EYEPIECE_X: f64 = BOTTOM_BOX_X_MAX;
const EYE_WINDOW_HALF_HEIGHT: f64 = 1.5;

const EPS: f64 = 1e-12;

/// Why a ray does not reach the eye.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BlockedReason {
    /// The ray hits the vertical tube wall before reaching the lower mirror.
    Wall,
    /// The ray misses the lower mirror segment.
    MissedMirror,
    /// The ray leaves the lower mirror but misses the eye window / bottom box.
    MissedEye,
}

/// Result of tracing the main ray for one mirror angle.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RayTrace {
    /// Mirror angle in degrees.
    pub(crate) theta_deg: f64,
    /// Angle between the incident ray and the mirror normal.
    pub(crate) incidence_deg: f64,
    /// Angle between the reflected ray and the mirror normal.
    pub(crate) reflection_deg: f64,
    /// Whether the ray reaches the eye.
    pub(crate) reaches_eye: bool,
    /// Why the ray is blocked (when it does not reach the eye).
    pub(crate) blocked_reason: Option<BlockedReason>,
    /// Polyline from the object through the top mirror to the block point or eye.
    pub(crate) path: Vec<Vec3>,
    /// Point where the ray hits the lower mirror, if it does.
    pub(crate) hit_lower: Option<Vec3>,
}

pub struct PeriscopeSim {
    params: ParamSet,
    time: f64,
}

impl Default for PeriscopeSim {
    fn default() -> Self {
        Self::new()
    }
}

impl PeriscopeSim {
    /// Creates the simulation with the mirror at 45°.
    pub fn new() -> Self {
        let params = ParamSet::new(vec![ParamSpec {
            id: PARAM_ANGLE,
            label: "镜子角度 (mirror angle)",
            description: "两面平行平面镜与水平面的夹角：只有接近 45° 时光线才能经上镜、下镜两次反射后从目镜射入眼睛",
            min: ANGLE_MIN,
            max: ANGLE_MAX,
            default: ANGLE_DEFAULT,
            step: 1.0,
            unit: "°",
        }])
        .unwrap_or_default();
        let mut sim = Self { params, time: 0.0 };
        sim.reset(0);
        sim
    }

    /// Current mirror angle in degrees (clamped into the slider range).
    fn angle(&self) -> f64 {
        self.params
            .get(PARAM_ANGLE)
            .filter(|value| value.is_finite())
            .map(|value| value.clamp(ANGLE_MIN, ANGLE_MAX))
            .unwrap_or(ANGLE_DEFAULT)
    }
}

/// Reflects `dir` across a mirror with unit `normal`.
fn reflect_direction(dir: (f64, f64), normal: (f64, f64)) -> (f64, f64) {
    let dot = dir.0 * normal.0 + dir.1 * normal.1;
    (dir.0 - 2.0 * dot * normal.0, dir.1 - 2.0 * dot * normal.1)
}

/// Converts an xz-plane point into a world-space vector (y = 0).
fn to_vec3(x: f64, z: f64) -> Vec3 {
    Vec3::new(x as f32, 0.0, z as f32)
}

/// Traces the main ray (object -> top mirror -> lower mirror -> eye) for the
/// given mirror angle θ in degrees.
pub(crate) fn ray_trace(theta_deg: f64) -> RayTrace {
    let theta = theta_deg.to_radians();
    let (sin_t, cos_t) = theta.sin_cos();
    let normal = (sin_t, cos_t);
    let mirror_dir = (cos_t, -sin_t);
    // Incident ray (1, 0) hits the top mirror; d1 is the reflected leg and d2
    // the second reflection off the parallel lower mirror (back to (1, 0)).
    let d1 = reflect_direction((1.0, 0.0), normal);
    let d2 = reflect_direction(d1, normal);
    let incidence_deg = 90.0 - theta_deg;
    let reflection_deg = incidence_deg;

    let mut path = vec![
        to_vec3(OBJECT_X, OBJECT_Z),
        to_vec3(TOP_MIRROR_X, TOP_MIRROR_Z),
    ];

    // Intersection of the downward leg with the lower mirror line:
    // top + t * d1 = lower + s * u.
    let denom = d1.0 * mirror_dir.1 - d1.1 * mirror_dir.0;
    let mirror = if denom.abs() > EPS {
        let delta_x = LOWER_MIRROR_X - TOP_MIRROR_X;
        let delta_z = LOWER_MIRROR_Z - TOP_MIRROR_Z;
        let t = (delta_x * mirror_dir.1 - delta_z * mirror_dir.0) / denom;
        if t > 0.0 {
            let hit_x = TOP_MIRROR_X + t * d1.0;
            let hit_z = TOP_MIRROR_Z + t * d1.1;
            let s =
                (hit_x - LOWER_MIRROR_X) * mirror_dir.0 + (hit_z - LOWER_MIRROR_Z) * mirror_dir.1;
            Some((t, hit_x, hit_z, s))
        } else {
            None
        }
    } else {
        None
    };

    // Vertical tube walls at x = ±2.4.
    let wall = if d1.0 > EPS {
        let t = (TUBE_HALF_WIDTH - TOP_MIRROR_X) / d1.0;
        let z = TOP_MIRROR_Z + t * d1.1;
        (t > 0.0 && (TUBE_Z_MIN..=TUBE_Z_MAX).contains(&z)).then_some((t, TUBE_HALF_WIDTH, z))
    } else if d1.0 < -EPS {
        let t = (-TUBE_HALF_WIDTH - TOP_MIRROR_X) / d1.0;
        let z = TOP_MIRROR_Z + t * d1.1;
        (t > 0.0 && (TUBE_Z_MIN..=TUBE_Z_MAX).contains(&z)).then_some((t, -TUBE_HALF_WIDTH, z))
    } else {
        None
    };

    // Open bottom of the vertical tube: the ray leaks out and misses the mirror.
    let bottom = if d1.1 < -EPS {
        let t = (TUBE_Z_MIN - TOP_MIRROR_Z) / d1.1;
        if t > 0.0 {
            Some((t, TOP_MIRROR_X + t * d1.0))
        } else {
            None
        }
    } else {
        None
    };

    let wall_t = wall.map_or(f64::INFINITY, |(t, _, _)| t);
    let bottom_t = bottom.map_or(f64::INFINITY, |(t, _)| t);

    let hit_lower = match mirror {
        Some((t, hit_x, hit_z, s))
            if t < wall_t && t < bottom_t && s.abs() <= MIRROR_HALF_LENGTH + 1e-9 =>
        {
            path.push(to_vec3(hit_x, hit_z));
            Some((hit_x, hit_z))
        }
        _ => None,
    };

    if let Some((hit_x, hit_z)) = hit_lower {
        let hit_point = to_vec3(hit_x, hit_z);
        let in_box = (BOTTOM_BOX_X_MIN..=BOTTOM_BOX_X_MAX).contains(&hit_x)
            && (BOTTOM_BOX_Z_MIN..=BOTTOM_BOX_Z_MAX).contains(&hit_z);
        let in_window = (hit_z - EYE_Z).abs() <= EYE_WINDOW_HALF_HEIGHT;
        // Leave the lower mirror horizontally along d2 toward the eyepiece x = 4.5.
        let eyepiece = if d2.0.abs() > EPS {
            let t = (EYEPIECE_X - hit_x) / d2.0;
            (hit_x + t * d2.0, hit_z + t * d2.1)
        } else {
            (EYEPIECE_X, hit_z)
        };
        path.push(to_vec3(eyepiece.0, eyepiece.1));
        if in_box && in_window {
            path.push(to_vec3(EYE_X, EYE_Z));
            return RayTrace {
                theta_deg,
                incidence_deg,
                reflection_deg,
                reaches_eye: true,
                blocked_reason: None,
                path,
                hit_lower: Some(hit_point),
            };
        }
        return RayTrace {
            theta_deg,
            incidence_deg,
            reflection_deg,
            reaches_eye: false,
            blocked_reason: Some(BlockedReason::MissedEye),
            path,
            hit_lower: Some(hit_point),
        };
    }

    if let Some((t, x, z)) = wall
        && t < bottom_t
    {
        path.push(to_vec3(x, z));
        return RayTrace {
            theta_deg,
            incidence_deg,
            reflection_deg,
            reaches_eye: false,
            blocked_reason: Some(BlockedReason::Wall),
            path,
            hit_lower: None,
        };
    }
    if let Some((_, x)) = bottom {
        path.push(to_vec3(x, TUBE_Z_MIN));
        return RayTrace {
            theta_deg,
            incidence_deg,
            reflection_deg,
            reaches_eye: false,
            blocked_reason: Some(BlockedReason::MissedMirror),
            path,
            hit_lower: None,
        };
    }
    // Unreachable for the slider range 20..=70 (the reflected ray always goes
    // down), but keep a finite trace for any other angle.
    RayTrace {
        theta_deg,
        incidence_deg,
        reflection_deg,
        reaches_eye: false,
        blocked_reason: Some(BlockedReason::MissedMirror),
        path,
        hit_lower: None,
    }
}

/// Static readout text describing what happens to the light.
fn phenomenon_text(trace: &RayTrace) -> &'static str {
    if trace.reaches_eye {
        "看到物体！(visible)"
    } else {
        match trace.blocked_reason {
            Some(BlockedReason::Wall) => "光线打在管壁上 (blocked)",
            Some(BlockedReason::MissedMirror | BlockedReason::MissedEye) | None => {
                "光线错过眼睛 (missed)"
            }
        }
    }
}

impl Simulation for PeriscopeSim {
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
    }

    fn step(&mut self, dt: f64) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        self.time += dt.min(0.05);
    }

    fn output(&self) -> SimOutput {
        let trace = ray_trace(self.angle());
        let points: Vec<[f64; 2]> = (ANGLE_MIN as i32..=ANGLE_MAX as i32)
            .map(|deg| {
                let angle = deg as f64;
                let reaches = ray_trace(angle).reaches_eye;
                [angle, if reaches { 100.0 } else { 0.0 }]
            })
            .collect();
        let chart = Chart {
            title: "镜子角度与到达眼睛的光".to_owned(),
            x_label: "镜子角度 (°)".to_owned(),
            y_label: "到达眼睛的光 (%)".to_owned(),
            series: vec![Series {
                name: "到达眼睛的光 (%)".to_owned(),
                color: COLOR_LIGHT_SERIES,
                points,
                dashed: false,
            }],
            reference_lines: vec![ReferenceLine {
                y: 100.0,
                label: "全部到达 (all)".to_owned(),
                color: COLOR_REFERENCE_LINE,
            }],
            y_range: Some((0.0, 105.0)),
        };
        let readouts = vec![
            Readout {
                label: "镜子角度 (mirror angle)".to_owned(),
                value: format!("{:.0}°", trace.theta_deg),
            },
            Readout {
                label: "入射角 (incidence angle)".to_owned(),
                value: format!("{:.0}°", trace.incidence_deg),
            },
            Readout {
                label: "反射角 (reflection angle)".to_owned(),
                value: format!("{:.0}°", trace.reflection_deg),
            },
            Readout {
                label: "光线到达眼睛 (light reaches eye)".to_owned(),
                value: if trace.reaches_eye {
                    "是 (yes)"
                } else {
                    "否 (no)"
                }
                .to_owned(),
            },
            Readout {
                label: "现象 (what happens)".to_owned(),
                value: phenomenon_text(&trace).to_owned(),
            },
        ];
        let mut scene = Scene3D::default();
        scene::add_scene(self, &mut scene);
        let inset = inset::build_inset(self.time, trace.reaches_eye);
        SimOutput {
            scene,
            inset: Some(inset),
            chart: Some(chart),
            histogram: None,
            panels: Vec::new(),
            readouts,
        }
    }

    fn actions(&self) -> &[ActionSpec] {
        &ACTIONS
    }

    fn trigger_action(&mut self, id: &str) -> Result<(), SimError> {
        match id {
            ACTION_ALIGN => {
                let _ = self.params.set(PARAM_ANGLE, ANGLE_DEFAULT);
                Ok(())
            }
            _ => Err(SimError::UnknownAction(id.to_owned())),
        }
    }

    fn initial_view(&self) -> Option<CameraPreset> {
        Some(CameraPreset {
            yaw: 0.0,
            pitch: 0.30,
            distance: 42.0,
            target: Vec3::new(0.0, 0.0, 9.0),
        })
    }
}

/// Catalog entry for the periscope simulation.
pub fn descriptor() -> SimDescriptor {
    SimDescriptor {
        metadata: METADATA,
        factory: || Box::new(PeriscopeSim::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sci_core::Simulation;

    /// Value of the readout whose label contains the given text.
    fn readout(sim: &PeriscopeSim, part: &str) -> String {
        sim.output()
            .readouts
            .iter()
            .find(|r| r.label.contains(part))
            .map(|r| r.value.clone())
            .unwrap_or_default()
    }

    #[test]
    fn forty_five_degrees_reaches_the_eye() {
        let trace = ray_trace(45.0);
        assert!(trace.reaches_eye);
        assert_eq!(trace.blocked_reason, None);
        assert!((trace.theta_deg - 45.0).abs() < 1e-9);
        assert!((trace.incidence_deg - 45.0).abs() < 1e-9);
        assert!((trace.reflection_deg - 45.0).abs() < 1e-9);
        let end = trace.path.last().expect("path end");
        assert!((end.x - 7.5).abs() < 1e-4, "end x {}", end.x);
        assert!((end.z - 4.5).abs() < 1e-4, "end z {}", end.z);
        assert!(end.y.abs() < 1e-6);
        assert!(trace.hit_lower.is_some());
        assert!((trace.path[0].x + 12.5).abs() < 1e-4);
        assert!((trace.path[0].z - 16.0).abs() < 1e-4);
        assert!(trace.path[1].x.abs() < 1e-4);
        assert!((trace.path[1].z - 16.0).abs() < 1e-4);

        let sim = PeriscopeSim::new();
        let out = sim.output();
        assert_eq!(out.readouts.len(), 5);
        let labels: Vec<&str> = out.readouts.iter().map(|r| r.label.as_str()).collect();
        assert_eq!(
            labels,
            vec![
                "镜子角度 (mirror angle)",
                "入射角 (incidence angle)",
                "反射角 (reflection angle)",
                "光线到达眼睛 (light reaches eye)",
                "现象 (what happens)",
            ]
        );
        let values: Vec<&str> = out.readouts.iter().map(|r| r.value.as_str()).collect();
        assert_eq!(
            values,
            vec!["45°", "45°", "45°", "是 (yes)", "看到物体！(visible)"]
        );
        assert!(!out.scene.spheres.is_empty());
        assert!(!out.scene.lines.is_empty());
        assert!(!out.scene.polygons.is_empty());
        assert!(!out.scene.labels.is_empty());
        assert!(out.inset.is_some());
        assert!(out.histogram.is_none());
        assert!(out.panels.is_empty());
    }

    #[test]
    fn misaligned_mirrors_block_the_light() {
        for (theta, incidence) in [(30.0, 60.0), (60.0, 30.0)] {
            let trace = ray_trace(theta);
            assert!(!trace.reaches_eye);
            assert_eq!(trace.blocked_reason, Some(BlockedReason::Wall));
            assert!((trace.incidence_deg - incidence).abs() < 1e-9);
            assert!((trace.reflection_deg - incidence).abs() < 1e-9);
            assert!(trace.hit_lower.is_none());
            let end = trace.path.last().expect("path end");
            assert!(end.is_finite());
            assert!(
                (end.x - 7.5).abs() > 1.0,
                "blocked path must not end at the eye"
            );

            let mut sim = PeriscopeSim::new();
            sim.param_set_mut().set(PARAM_ANGLE, theta).unwrap();
            let out = sim.output();
            assert_eq!(out.readouts[0].value, format!("{:.0}°", theta));
            assert_eq!(out.readouts[1].value, format!("{:.0}°", incidence));
            assert_eq!(out.readouts[2].value, format!("{:.0}°", incidence));
            assert_eq!(out.readouts[3].value, "否 (no)");
            let phenomenon = &out.readouts[4].value;
            assert!(
                phenomenon.contains("blocked") || phenomenon.contains("missed"),
                "{phenomenon}"
            );
        }
    }

    #[test]
    fn reflection_law_holds_for_every_angle() {
        for deg in 20..=70 {
            let theta = deg as f64;
            let trace = ray_trace(theta);
            assert!((trace.theta_deg - theta).abs() < 1e-12);
            assert!((trace.incidence_deg - (90.0 - theta)).abs() < 1e-6);
            assert!((trace.reflection_deg - trace.incidence_deg).abs() < 1e-6);
            for p in &trace.path {
                assert!(p.is_finite(), "non-finite path point at {theta}");
            }
            assert!((trace.path[0].x + 12.5).abs() < 1e-4);
            assert!((trace.path[1].x).abs() < 1e-4);
            assert!((trace.path[1].z - 16.0).abs() < 1e-4);
            if trace.reaches_eye {
                assert!(trace.blocked_reason.is_none());
                let end = trace.path.last().expect("path end");
                assert!((end.x - 7.5).abs() < 1e-4);
                assert!((end.z - 4.5).abs() < 1e-4);
                let hit = trace.hit_lower.expect("lower mirror hit");
                let dist = (hit.x * hit.x + (hit.z - 4.5) * (hit.z - 4.5)).sqrt();
                assert!(dist <= 2.5 + 1e-4, "hit {hit:?} dist {dist} at {theta}");
                assert!(trace.path[2].z < trace.path[1].z);
                for pair in trace.path[2..].windows(2) {
                    assert!(
                        pair[1].x >= pair[0].x - 1e-4,
                        "x must not decrease after the lower mirror at {theta}"
                    );
                }
            } else {
                assert!(trace.blocked_reason.is_some());
                let end = trace.path.last().expect("path end");
                assert!(end.is_finite());
                if let Some(hit) = trace.hit_lower {
                    assert!(hit.is_finite());
                    assert_eq!(trace.blocked_reason, Some(BlockedReason::MissedEye));
                }
            }
        }
    }

    #[test]
    fn visibility_band_is_narrow_around_45() {
        for deg in [42, 43, 44, 45, 46, 47, 48] {
            assert!(
                ray_trace(deg as f64).reaches_eye,
                "{deg} should reach the eye"
            );
        }
        for deg in [35, 40, 41, 49, 50, 55] {
            assert!(!ray_trace(deg as f64).reaches_eye, "{deg} must be blocked");
        }
        let visible: Vec<i32> = (20..=70)
            .filter(|&deg| ray_trace(deg as f64).reaches_eye)
            .collect();
        assert!(!visible.is_empty());
        assert!(visible.iter().all(|deg| (40..=50).contains(deg)));
        assert!(
            visible.windows(2).all(|w| w[1] == w[0] + 1),
            "visible angles must be contiguous: {visible:?}"
        );
        assert_eq!(visible, vec![42, 43, 44, 45, 46, 47, 48]);
        assert_eq!(
            ray_trace(41.0).blocked_reason,
            Some(BlockedReason::MissedEye)
        );
        assert_eq!(
            ray_trace(49.0).blocked_reason,
            Some(BlockedReason::MissedEye)
        );

        let sim = PeriscopeSim::new();
        let chart = sim.output().chart.expect("chart");
        assert_eq!(chart.title, "镜子角度与到达眼睛的光");
        assert_eq!(chart.x_label, "镜子角度 (°)");
        assert_eq!(chart.y_label, "到达眼睛的光 (%)");
        assert_eq!(chart.y_range, Some((0.0, 105.0)));
        assert_eq!(chart.series.len(), 1);
        assert_eq!(chart.series[0].name, "到达眼睛的光 (%)");
        assert_eq!(chart.series[0].color, Rgba::rgb(253, 224, 71));
        assert!(!chart.series[0].dashed);
        assert_eq!(chart.series[0].points.len(), 51);
        let mut hundred = 0usize;
        for (index, point) in chart.series[0].points.iter().enumerate() {
            let deg = 20 + index as i32;
            assert_eq!(point[0], deg as f64);
            let expected = if ray_trace(deg as f64).reaches_eye {
                100.0
            } else {
                0.0
            };
            assert_eq!(point[1], expected);
            if point[1] == 100.0 {
                hundred += 1;
            }
        }
        assert_eq!(hundred, 7);
        assert!(hundred > 0 && hundred < 15);
        assert_eq!(chart.reference_lines.len(), 1);
        assert_eq!(chart.reference_lines[0].y, 100.0);
        assert_eq!(chart.reference_lines[0].label, "全部到达 (all)");
    }

    #[test]
    fn actions_and_param_clamp() {
        let mut sim = PeriscopeSim::new();
        let specs = sim.param_set().specs();
        assert_eq!(specs.len(), 1);
        let spec = &specs[0];
        assert_eq!(spec.id, "mirror_angle");
        assert_eq!(spec.label, "镜子角度 (mirror angle)");
        assert_eq!(spec.min, 20.0);
        assert_eq!(spec.max, 70.0);
        assert_eq!(spec.default, 45.0);
        assert_eq!(spec.step, 1.0);
        assert_eq!(spec.unit, "°");
        assert_eq!(sim.param_set().get(PARAM_ANGLE), Some(45.0));

        // ParamSet clamps out-of-range writes to the spec range.
        assert_eq!(sim.param_set_mut().set(PARAM_ANGLE, 100.0).unwrap(), 70.0);
        assert_eq!(sim.param_set().get(PARAM_ANGLE), Some(70.0));
        assert_eq!(sim.param_set_mut().set(PARAM_ANGLE, -5.0).unwrap(), 20.0);
        assert_eq!(sim.param_set().get(PARAM_ANGLE), Some(20.0));
        assert_eq!(readout(&sim, "镜子角度"), "20°");
        assert_eq!(readout(&sim, "入射角"), "70°");
        assert_eq!(readout(&sim, "反射角"), "70°");
        assert_eq!(readout(&sim, "光线到达眼睛"), "否 (no)");

        assert_eq!(sim.actions().len(), 1);
        assert_eq!(sim.actions()[0].id, "align");
        assert_eq!(sim.actions()[0].label, "对准 45° (align)");
        assert_eq!(
            sim.actions()[0].description,
            "把两面平行镜子一起转回 45°（入射角 = 反射角 = 45°）"
        );
        sim.param_set_mut().set(PARAM_ANGLE, 31.0).unwrap();
        sim.trigger_action("align").unwrap();
        assert_eq!(sim.param_set().get(PARAM_ANGLE), Some(45.0));
        assert_eq!(readout(&sim, "镜子角度"), "45°");
        assert_eq!(readout(&sim, "光线到达眼睛"), "是 (yes)");
        assert!(matches!(
            sim.trigger_action("spin"),
            Err(SimError::UnknownAction(_))
        ));
    }

    #[test]
    fn reset_and_non_finite_dt() {
        let mut sim = PeriscopeSim::new();
        sim.param_set_mut().set(PARAM_ANGLE, 30.0).unwrap();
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

        // Reset zeroes time but keeps the chosen mirror angle.
        sim.reset(7);
        assert_eq!(sim.time, 0.0);
        assert_eq!(sim.param_set().get(PARAM_ANGLE), Some(30.0));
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
        let sim = PeriscopeSim::new();
        let meta = sim.metadata();
        assert_eq!(meta, METADATA);
        assert_eq!(meta.id, "periscope");
        assert_eq!(meta.title, "潜望镜 (Periscope)");
        assert_eq!(meta.subject, Subject::Physics);
        assert_eq!(meta.branch, "光学 (Optics)");
        assert_eq!(
            meta.tags,
            &[
                "光的反射 (reflection)",
                "平面镜 (plane mirror)",
                "潜望镜 (periscope)"
            ]
        );
        assert!(meta.summary.contains("上镜"));
        assert!(meta.summary.contains("下镜"));
        assert!(meta.hint.contains("45°"));
        assert!(meta.note.contains("反射定律"));
        assert!(meta.note.contains("直线传播"));
        assert!(meta.note.contains("潜艇"));
        assert!(meta.note.contains("教学简化"));
        let preset = sim.initial_view().expect("preset");
        assert_eq!(
            preset,
            CameraPreset {
                yaw: 0.0,
                pitch: 0.30,
                distance: 42.0,
                target: Vec3::new(0.0, 0.0, 9.0),
            }
        );
        let descriptor = descriptor();
        assert_eq!(descriptor.metadata.id, "periscope");
        assert_eq!((descriptor.factory)().metadata(), METADATA);
    }
}
