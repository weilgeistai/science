//! Series (left) vs parallel (right): the same battery and two identical lamps.
//!
//! Left: two lamps in series on one loop. The current is 0.5 A everywhere, so
//! the electrons drift slowly and each lamp only gets 25% of normal brightness.
//! Right: two lamps in parallel branches. Each branch carries 1 A at full
//! brightness and the trunk carries 2 A, so its electrons drift 4x faster than
//! in the series loop. Electron spacing (density) is the same everywhere; the
//! drift speed is proportional to the current in each wire segment.

use std::collections::VecDeque;

use sci_core::{
    CameraPreset, Chart, Label, Line, ParamSet, Readout, Rgba, Scene3D, Series, SimMetadata,
    SimOutput, SimRng, Simulation, Sphere, Subject, Vec3,
};

pub(crate) const METADATA: SimMetadata = SimMetadata {
    id: "series_parallel",
    title: "串联与并联 (Series & Parallel)",
    subject: Subject::Physics,
    branch: "电学 (Electricity)",
    tags: &["串联 (series connection)", "并联 (parallel connection)"],
    summary: "左边两个灯泡 (light bulb) 串联 (series connection)，右边两个灯泡并联 (parallel connection)，用同样的电池 (battery)：看看电子 (electron) 流动的快慢和灯泡的亮度 (brightness) 有什么不同。",
    hint: "黄色小球是导线 (wire) 里的电子 (electron)，红色箭头是电流 (electric current) 方向（与电子相反），电子跑得越快表示电流越大。左图串联 (series connection) 只有一条路，两个灯泡 (light bulb) 分电压 (voltage)、都比较暗；右图并联 (parallel connection) 有两条路，每条路都得到全部电压，灯泡更亮。",
    note: "小知识：灯泡 (light bulb) 电阻 (resistance) 相同时，串联 (series connection) 只有一条路径，总电阻是 2R，电流 (electric current) 只有单个灯泡时的一半（0.5 A），每个灯泡只分到一半电压 (voltage)（2 V），亮度 (brightness) 只有单个灯泡的 1/4（25%）；并联 (parallel connection) 的两条支路 (branch) 各自接在 4 V 电池 (battery) 两端，每条支路电流都是 1.0 A，两个灯泡都正常发亮，干路 (main circuit) 电流是 2.0 A，是串联电路 (series circuit) 的 4 倍，电子跑得也快 4 倍。串联时一个灯泡坏了整条路都断电；并联时一条支路断了不影响另一条。",
    canvas_hint: "Shift/右键拖拽旋转视角 · 滚轮缩放 · 双击复位",
};

// Circuit layout (same rounded-rectangle outer loop as the AC/DC simulation).
const LOOP_W: f32 = 28.0;
const LOOP_H: f32 = 32.0;
const CORNER_R: f32 = 5.5;
const CX: f32 = LOOP_W * 0.5 - CORNER_R;
const CY: f32 = LOOP_H * 0.5 - CORNER_R;
const TOP_LEN: f32 = LOOP_W - 2.0 * CORNER_R;
const SIDE_LEN: f32 = LOOP_H - 2.0 * CORNER_R;
const ARC_LEN: f32 = std::f32::consts::FRAC_PI_2 * CORNER_R;
const S_TR_ARC: f32 = TOP_LEN;
const S_RIGHT: f32 = S_TR_ARC + ARC_LEN;
const S_BR_ARC: f32 = S_RIGHT + SIDE_LEN;
const S_BOTTOM: f32 = S_BR_ARC + ARC_LEN;
const S_BL_ARC: f32 = S_BOTTOM + TOP_LEN;
const S_LEFT: f32 = S_BL_ARC + ARC_LEN;
const S_TL_ARC: f32 = S_LEFT + SIDE_LEN;
const LOOP_LEN: f32 = S_TL_ARC + ARC_LEN;

const LEFT_X: f32 = -18.5;
const RIGHT_X: f32 = 18.5;
const CENTER_Z: f32 = 31.0;

/// Height of the inner (middle) parallel branch and of the two rail junctions.
const PARALLEL_MID_V: f32 = -2.0;
/// Horizontal position of the bottom battery wire terminals.
const BATTERY_TERMINAL_U: f32 = 1.3;

const S_RIGHT_J: f32 = S_RIGHT + (CY - PARALLEL_MID_V);
const S_LEFT_J: f32 = S_TL_ARC - (CY - PARALLEL_MID_V);
const S_BAT_R: f32 = S_BOTTOM + (CX - BATTERY_TERMINAL_U);
const S_BAT_L: f32 = S_BOTTOM + (CX + BATTERY_TERMINAL_U);
const TOP_BRANCH_LEN: f32 = S_RIGHT_J + (LOOP_LEN - S_LEFT_J);
const TRUNK_RIGHT_LEN: f32 = S_BAT_R - S_RIGHT_J;
const TRUNK_LEFT_LEN: f32 = S_LEFT_J - S_BAT_L;
const MID_BRANCH_LEN: f32 = LOOP_W;

const LAMP_RISE: f32 = 3.4;
const TITLE_V: f32 = LOOP_H * 0.5 + 8.6;
const BULB_GLASS_RADIUS: f32 = 2.2;
const ARROW_OFFSET: f32 = 2.5;
const SERIES_LAMP_U: f32 = 6.0;

/// Current arrows on the series loop, at outer clockwise arc lengths clear of
/// the two top lamps (s = 2.5 and 14.5) and the bottom battery (s = 63.8).
const SERIES_ARROW_S: [f32; 10] = [8.5, 21.5, 30.0, 41.0, 58.0, 70.0, 77.0, 86.0, 97.0, 105.0];
/// Current arrow positions along each parallel electron edge (electron path
/// coordinate t, Å). Arrow direction is opposite to the electron drift.
const TOP_BRANCH_ARROWS: [f32; 4] = [8.0, 25.5, 34.0, 54.0];
const MID_BRANCH_ARROWS: [f32; 2] = [5.0, 23.0];
const TRUNK_RIGHT_ARROWS: [f32; 2] = [6.0, 17.0];
const TRUNK_LEFT_ARROWS: [f32; 2] = [7.0, 18.0];

// Physics: 4 V battery (same in both circuits), identical lamps with R = 4 Ω.
// A single lamp on 4 V would carry the 1 A reference current BRANCH_CURRENT_A.
const BATTERY_VOLTAGE: f32 = 4.0;
const LAMP_RESISTANCE_OHM: f32 = 4.0;
const SERIES_CURRENT_A: f32 = BATTERY_VOLTAGE / (2.0 * LAMP_RESISTANCE_OHM);
const BRANCH_CURRENT_A: f32 = BATTERY_VOLTAGE / LAMP_RESISTANCE_OHM;
const TRUNK_CURRENT_A: f32 = 2.0 * BRANCH_CURRENT_A;
/// Lamp brightness relative to a single lamp on the same battery (正比于 current²).
const SERIES_LAMP_BRIGHTNESS: f32 =
    (SERIES_CURRENT_A / BRANCH_CURRENT_A) * (SERIES_CURRENT_A / BRANCH_CURRENT_A);
const PARALLEL_LAMP_BRIGHTNESS: f32 = 1.0;
/// Electron drift speed in Å/s per ampere of current (same wire, same density).
const DRIFT_PER_AMP: f32 = 2.8;
/// Target spacing between electrons along the wire, Å (same density everywhere).
const ELECTRON_SPACING: f32 = 2.9;

// Display sizes and colours.
const METAL_RADIUS: f32 = 0.95;
const COLOR_METAL: Rgba = Rgba::with_alpha(150, 180, 220, 46);
const ELECTRON_RADIUS: f32 = 0.42;
/// Max transverse offset; two radius-0.42 electrons fit side by side in the wire.
const ELECTRON_SPREAD: f32 = 0.66;
const COLOR_ELECTRON: Rgba = Rgba::rgb(255, 214, 64);
const COLOR_CURRENT_ARROW: Rgba = Rgba::rgb(255, 78, 78);
const COLOR_GLASS: Rgba = Rgba::with_alpha(190, 215, 235, 40);
const COLOR_SYMBOL: Rgba = Rgba::rgb(220, 228, 240);
const COLOR_TITLE: Rgba = Rgba::rgb(241, 245, 249);
const COLOR_SERIES_CHART: Rgba = Rgba::rgb(251, 146, 60);
const COLOR_BRANCH_CHART: Rgba = Rgba::rgb(56, 189, 248);
const COLOR_TRUNK_CHART: Rgba = Rgba::rgb(74, 222, 128);

const HISTORY_SAMPLE_DT: f64 = 0.1;
const HISTORY_MAX_POINTS: usize = 600;

/// A point on a wire path with its unit tangent (tu, tv).
#[derive(Debug, Clone, Copy, PartialEq)]
struct PathSample {
    u: f32,
    v: f32,
    tu: f32,
    tv: f32,
}

/// Samples the clockwise outer rounded-rectangle loop (u right, v up), starting
/// at the top-left of the straight top edge (s = 0).
fn outer_sample(s: f32) -> PathSample {
    let s = s.rem_euclid(LOOP_LEN);
    if s < S_TR_ARC {
        PathSample {
            u: -CX + s,
            v: CY + CORNER_R,
            tu: 1.0,
            tv: 0.0,
        }
    } else if s < S_RIGHT {
        let theta = std::f32::consts::FRAC_PI_2 - (s - S_TR_ARC) / CORNER_R;
        let (sin, cos) = theta.sin_cos();
        PathSample {
            u: CX + CORNER_R * cos,
            v: CY + CORNER_R * sin,
            tu: sin,
            tv: -cos,
        }
    } else if s < S_BR_ARC {
        let t = s - S_RIGHT;
        PathSample {
            u: LOOP_W * 0.5,
            v: CY - t,
            tu: 0.0,
            tv: -1.0,
        }
    } else if s < S_BOTTOM {
        let theta = -(s - S_BR_ARC) / CORNER_R;
        let (sin, cos) = theta.sin_cos();
        PathSample {
            u: CX + CORNER_R * cos,
            v: -CY + CORNER_R * sin,
            tu: sin,
            tv: -cos,
        }
    } else if s < S_BL_ARC {
        let t = s - S_BOTTOM;
        PathSample {
            u: CX - t,
            v: -CY - CORNER_R,
            tu: -1.0,
            tv: 0.0,
        }
    } else if s < S_LEFT {
        let theta = -std::f32::consts::FRAC_PI_2 - (s - S_BL_ARC) / CORNER_R;
        let (sin, cos) = theta.sin_cos();
        PathSample {
            u: -CX + CORNER_R * cos,
            v: -CY + CORNER_R * sin,
            tu: sin,
            tv: -cos,
        }
    } else if s < S_TL_ARC {
        let t = s - S_LEFT;
        PathSample {
            u: -LOOP_W * 0.5,
            v: -CY + t,
            tu: 0.0,
            tv: 1.0,
        }
    } else {
        let theta = std::f32::consts::PI - (s - S_TL_ARC) / CORNER_R;
        let (sin, cos) = theta.sin_cos();
        PathSample {
            u: -CX + CORNER_R * cos,
            v: CY + CORNER_R * sin,
            tu: sin,
            tv: -cos,
        }
    }
}

fn reversed(mut sample: PathSample) -> PathSample {
    sample.tu = -sample.tu;
    sample.tv = -sample.tv;
    sample
}

/// Series loop sampled in the electron drift direction (counter-clockwise,
/// opposite to the clockwise conventional current).
fn series_sample(t: f32) -> PathSample {
    reversed(outer_sample((LOOP_LEN - t).rem_euclid(LOOP_LEN)))
}

/// Edges of the parallel circuit, all sampled in the electron drift direction:
/// electrons leave the battery's negative (right) terminal, go up the right
/// rail to junction R, split through the top and middle branches to junction L,
/// then return down to the positive (left) terminal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EdgePath {
    TrunkRight,
    TopBranch,
    MidBranch,
    TrunkLeft,
}

const PARALLEL_EDGES: [EdgePath; 4] = [
    EdgePath::TrunkRight,
    EdgePath::TopBranch,
    EdgePath::MidBranch,
    EdgePath::TrunkLeft,
];

impl EdgePath {
    fn length(self) -> f32 {
        match self {
            EdgePath::TrunkRight => TRUNK_RIGHT_LEN,
            EdgePath::TopBranch => TOP_BRANCH_LEN,
            EdgePath::MidBranch => MID_BRANCH_LEN,
            EdgePath::TrunkLeft => TRUNK_LEFT_LEN,
        }
    }

    /// Conventional current in amperes for this edge.
    fn current_a(self) -> f32 {
        match self {
            EdgePath::TrunkRight | EdgePath::TrunkLeft => TRUNK_CURRENT_A,
            EdgePath::TopBranch | EdgePath::MidBranch => BRANCH_CURRENT_A,
        }
    }

    /// Electron drift direction at path coordinate `t` (Å from the edge start).
    fn sample(self, t: f32) -> PathSample {
        let t = t.rem_euclid(self.length());
        match self {
            EdgePath::TrunkRight => reversed(outer_sample(S_BAT_R - t)),
            EdgePath::TrunkLeft => reversed(outer_sample(S_LEFT_J - t)),
            EdgePath::TopBranch => {
                let outer_s = if t < S_RIGHT_J {
                    S_RIGHT_J - t
                } else {
                    (LOOP_LEN + S_RIGHT_J - t).rem_euclid(LOOP_LEN)
                };
                reversed(outer_sample(outer_s))
            }
            EdgePath::MidBranch => PathSample {
                u: LOOP_W * 0.5 - t,
                v: PARALLEL_MID_V,
                tu: -1.0,
                tv: 0.0,
            },
        }
    }

    /// Conventional current direction (opposite to the electron drift).
    fn arrow_sample(self, t: f32) -> PathSample {
        reversed(self.sample(t))
    }
}

/// Fixed transverse offset of one electron slot inside the wire cross-section.
#[derive(Debug, Clone, Copy, PartialEq)]
struct ElectronSlot {
    off_n: f32,
    off_y: f32,
}

fn electron_count(length: f32) -> usize {
    (length / ELECTRON_SPACING).round().max(1.0) as usize
}

fn make_slots(rng: &mut SimRng, count: usize) -> Vec<ElectronSlot> {
    (0..count)
        .map(|_| {
            let angle = rng.range(0.0, std::f64::consts::TAU) as f32;
            let radius = ELECTRON_SPREAD * rng.unit_f32().sqrt();
            ElectronSlot {
                off_n: radius * angle.cos(),
                off_y: radius * angle.sin(),
            }
        })
        .collect()
}

fn lerp_color(a: Rgba, b: Rgba, t: f32) -> Rgba {
    let t = if t.is_finite() {
        t.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let mix = |x: u8, y: u8| -> u8 {
        (f32::from(x) + (f32::from(y) - f32::from(x)) * t)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    Rgba {
        r: mix(a.r, b.r),
        g: mix(a.g, b.g),
        b: mix(a.b, b.b),
        a: mix(a.a, b.a),
    }
}

fn push_wire_atoms(atoms: &mut Vec<Vec3>, length: f32, sample: impl Fn(f32) -> PathSample) {
    let stations = (length / 1.7).floor().max(1.0) as usize;
    for station in 0..stations {
        let t = (station as f32 + 0.5) * length / stations as f32;
        let point = sample(t);
        let nu = -point.tv;
        let nv = point.tu;
        for (dn, dy) in [(-0.82, -0.82), (0.82, -0.82), (-0.82, 0.82), (0.82, 0.82)] {
            atoms.push(Vec3::new(point.u + nu * dn, dy, point.v + nv * dn));
        }
    }
}

fn build_metal_templates() -> (Vec<Vec3>, Vec<Vec3>) {
    let mut outer = Vec::new();
    push_wire_atoms(&mut outer, LOOP_LEN, outer_sample);
    let mut mid = Vec::new();
    push_wire_atoms(&mut mid, MID_BRANCH_LEN, |t| EdgePath::MidBranch.sample(t));
    (outer, mid)
}

/// Emits current arrows (conventional current direction) at `positions` along
/// a path sampled by `sample`, which returns the position and the arrow
/// direction. Arrow size and opacity grow with `magnitude_a` (amperes).
fn emit_arrows(
    scene: &mut Scene3D,
    world: &impl Fn(f32, f32, f32) -> Vec3,
    sample: &impl Fn(f32) -> PathSample,
    positions: &[f32],
    magnitude_a: f32,
) {
    let vis = if magnitude_a.is_finite() {
        magnitude_a.clamp(0.0, 2.0)
    } else {
        0.0
    };
    if vis <= 0.02 {
        return;
    }
    let length = 1.0 + 1.5 * vis;
    let alpha = (110.0 + 70.0 * vis).round().clamp(0.0, 255.0) as u8;
    let color = Rgba::with_alpha(
        COLOR_CURRENT_ARROW.r,
        COLOR_CURRENT_ARROW.g,
        COLOR_CURRENT_ARROW.b,
        alpha,
    );
    for &t in positions {
        let point = sample(t);
        let nu = -point.tv;
        let nv = point.tu;
        let cu = point.u + nu * ARROW_OFFSET;
        let cv = point.v + nv * ARROW_OFFSET;
        let du = point.tu;
        let dv = point.tv;
        let start_u = cu - du * length * 0.5;
        let start_v = cv - dv * length * 0.5;
        let tip_u = cu + du * length * 0.5;
        let tip_v = cv + dv * length * 0.5;
        let back_u = tip_u - du * length * 0.42;
        let back_v = tip_v - dv * length * 0.42;
        let side_u = -dv * length * 0.26;
        let side_v = du * length * 0.26;
        let from = world(start_u, 0.0, start_v);
        let tip = world(tip_u, 0.0, tip_v);
        let wing_a = world(back_u + side_u, 0.0, back_v + side_v);
        let wing_b = world(back_u - side_u, 0.0, back_v - side_v);
        let width = 0.32;
        for (a, b) in [(from, tip), (tip, wing_a), (tip, wing_b)] {
            scene.lines.push(Line {
                from: a,
                to: b,
                color,
                width,
                dashed: false,
            });
        }
    }
}

fn emit_lamp(
    scene: &mut Scene3D,
    world: &impl Fn(f32, f32, f32) -> Vec3,
    center_u: f32,
    wire_v: f32,
    brightness: f32,
) {
    let brightness = if brightness.is_finite() {
        brightness.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let bulb_v = wire_v + LAMP_RISE;
    for sign_x in [-0.8_f32, 0.8] {
        scene.lines.push(Line {
            from: world(center_u + sign_x, 0.0, wire_v),
            to: world(center_u + sign_x, 0.0, bulb_v - BULB_GLASS_RADIUS + 0.2),
            color: COLOR_SYMBOL,
            width: 0.28,
            dashed: false,
        });
    }
    let bulb = world(center_u, 0.0, bulb_v);
    scene.spheres.push(Sphere {
        center: bulb,
        radius: BULB_GLASS_RADIUS * 1.12 + 0.55 * brightness,
        color: Rgba::with_alpha(255, 205, 90, (18.0 + 62.0 * brightness) as u8),
    });
    scene.spheres.push(Sphere {
        center: bulb,
        radius: BULB_GLASS_RADIUS,
        color: COLOR_GLASS,
    });
    let dim = Rgba::with_alpha(130, 115, 70, 150);
    let bright = Rgba::with_alpha(255, 240, 160, 250);
    scene.spheres.push(Sphere {
        center: bulb,
        radius: 0.75 + 1.35 * brightness,
        color: lerp_color(dim, bright, brightness),
    });
}

fn emit_battery(scene: &mut Scene3D, world: &impl Fn(f32, f32, f32) -> Vec3) {
    let source_v = -LOOP_H * 0.5;
    scene.lines.push(Line {
        from: world(-0.75, 0.0, source_v - 1.8),
        to: world(-0.75, 0.0, source_v + 1.8),
        color: COLOR_SYMBOL,
        width: 0.42,
        dashed: false,
    });
    scene.lines.push(Line {
        from: world(0.75, 0.0, source_v - 0.95),
        to: world(0.75, 0.0, source_v + 0.95),
        color: COLOR_SYMBOL,
        width: 0.55,
        dashed: false,
    });
    scene.labels.push(Label {
        at: world(-0.75, 0.0, source_v - 2.9),
        text: "+",
        color: COLOR_SYMBOL,
        size: 14.0,
    });
    scene.labels.push(Label {
        at: world(0.75, 0.0, source_v - 2.9),
        text: "-",
        color: COLOR_SYMBOL,
        size: 14.0,
    });
}

/// Series vs parallel circuits simulation.
pub struct SeriesParallelSim {
    params: ParamSet,
    rng: SimRng,
    time: f64,
    sample_timer: f64,
    series_phase: f64,
    parallel_phases: [f64; 4],
    series_slots: Vec<ElectronSlot>,
    parallel_slots: [Vec<ElectronSlot>; 4],
    metal_outer: Vec<Vec3>,
    metal_mid: Vec<Vec3>,
    history: VecDeque<[f64; 4]>,
}

impl Default for SeriesParallelSim {
    fn default() -> Self {
        Self::new()
    }
}

impl SeriesParallelSim {
    /// Creates the simulation in its deterministic seed-0 initial state.
    pub fn new() -> Self {
        let (metal_outer, metal_mid) = build_metal_templates();
        let series_count = electron_count(LOOP_LEN);
        let parallel_counts: [usize; 4] =
            std::array::from_fn(|i| electron_count(PARALLEL_EDGES[i].length()));
        let mut sim = Self {
            params: ParamSet::new(Vec::new()).unwrap_or_default(),
            rng: SimRng::from_seed(0),
            time: 0.0,
            sample_timer: 0.0,
            series_phase: 0.0,
            parallel_phases: [0.0; 4],
            series_slots: Vec::with_capacity(series_count),
            parallel_slots: std::array::from_fn(|i| Vec::with_capacity(parallel_counts[i])),
            metal_outer,
            metal_mid,
            history: VecDeque::new(),
        };
        sim.reset(0);
        sim
    }

    fn emit_series(&self, scene: &mut Scene3D) {
        let side_x = LEFT_X;
        let world = |u: f32, y: f32, v: f32| Vec3::new(side_x + u, y, CENTER_Z + v);
        for atom in &self.metal_outer {
            scene.spheres.push(Sphere {
                center: *atom + Vec3::new(side_x, 0.0, CENTER_Z),
                radius: METAL_RADIUS,
                color: COLOR_METAL,
            });
        }
        let count = self.series_slots.len();
        if count > 0 {
            let len = f64::from(LOOP_LEN);
            let spacing = len / count as f64;
            for (index, slot) in self.series_slots.iter().enumerate() {
                let s = (self.series_phase + index as f64 * spacing).rem_euclid(len);
                let point = series_sample(s as f32);
                let nu = -point.tv;
                let nv = point.tu;
                scene.spheres.push(Sphere {
                    center: world(
                        point.u + nu * slot.off_n,
                        slot.off_y,
                        point.v + nv * slot.off_n,
                    ),
                    radius: ELECTRON_RADIUS,
                    color: COLOR_ELECTRON,
                });
            }
        }
        // Conventional current on the series loop is clockwise; the electron
        // sample runs counter-clockwise, so arrows point along +outer tangent.
        emit_arrows(
            scene,
            &world,
            &outer_sample,
            &SERIES_ARROW_S,
            SERIES_CURRENT_A,
        );
        for center_u in [-SERIES_LAMP_U, SERIES_LAMP_U] {
            emit_lamp(
                scene,
                &world,
                center_u,
                LOOP_H * 0.5,
                SERIES_LAMP_BRIGHTNESS,
            );
        }
        emit_battery(scene, &world);
        scene.labels.push(Label {
            at: world(0.0, 0.0, TITLE_V),
            text: "串联 (series connection)",
            color: COLOR_TITLE,
            size: 15.0,
        });
    }

    fn emit_parallel(&self, scene: &mut Scene3D) {
        let side_x = RIGHT_X;
        let world = |u: f32, y: f32, v: f32| Vec3::new(side_x + u, y, CENTER_Z + v);
        let offset = Vec3::new(side_x, 0.0, CENTER_Z);
        for atom in &self.metal_outer {
            scene.spheres.push(Sphere {
                center: *atom + offset,
                radius: METAL_RADIUS,
                color: COLOR_METAL,
            });
        }
        for atom in &self.metal_mid {
            scene.spheres.push(Sphere {
                center: *atom + offset,
                radius: METAL_RADIUS,
                color: COLOR_METAL,
            });
        }
        for (edge_index, path) in PARALLEL_EDGES.iter().enumerate() {
            let len = f64::from(path.length());
            let slots = &self.parallel_slots[edge_index];
            if slots.is_empty() {
                continue;
            }
            let spacing = len / slots.len() as f64;
            for (index, slot) in slots.iter().enumerate() {
                let t = (self.parallel_phases[edge_index] + index as f64 * spacing).rem_euclid(len);
                let point = path.sample(t as f32);
                let nu = -point.tv;
                let nv = point.tu;
                scene.spheres.push(Sphere {
                    center: world(
                        point.u + nu * slot.off_n,
                        slot.off_y,
                        point.v + nv * slot.off_n,
                    ),
                    radius: ELECTRON_RADIUS,
                    color: COLOR_ELECTRON,
                });
            }
        }
        for path in PARALLEL_EDGES {
            let positions: &[f32] = match path {
                EdgePath::TrunkRight => &TRUNK_RIGHT_ARROWS,
                EdgePath::TopBranch => &TOP_BRANCH_ARROWS,
                EdgePath::MidBranch => &MID_BRANCH_ARROWS,
                EdgePath::TrunkLeft => &TRUNK_LEFT_ARROWS,
            };
            emit_arrows(
                scene,
                &world,
                &|t| path.arrow_sample(t),
                positions,
                path.current_a(),
            );
        }
        // Junction dots where the two branches split (R) and merge (L).
        for u in [-LOOP_W * 0.5, LOOP_W * 0.5] {
            scene.spheres.push(Sphere {
                center: world(u, 0.0, PARALLEL_MID_V),
                radius: 0.55,
                color: COLOR_SYMBOL,
            });
        }
        emit_lamp(scene, &world, 0.0, LOOP_H * 0.5, PARALLEL_LAMP_BRIGHTNESS);
        emit_lamp(scene, &world, 0.0, PARALLEL_MID_V, PARALLEL_LAMP_BRIGHTNESS);
        emit_battery(scene, &world);
        scene.labels.push(Label {
            at: world(0.0, 0.0, TITLE_V),
            text: "并联 (parallel connection)",
            color: COLOR_TITLE,
            size: 15.0,
        });
    }
}

impl Simulation for SeriesParallelSim {
    fn metadata(&self) -> SimMetadata {
        METADATA
    }

    fn initial_view(&self) -> Option<CameraPreset> {
        // Straight-on front view of the two circuit diagrams.
        Some(CameraPreset {
            yaw: 0.0,
            pitch: 0.0,
            distance: 80.0,
            target: Vec3::new(0.0, 0.0, 34.5),
        })
    }

    fn param_set(&self) -> &ParamSet {
        &self.params
    }

    fn param_set_mut(&mut self) -> &mut ParamSet {
        &mut self.params
    }

    fn reset(&mut self, seed: u64) {
        self.rng = SimRng::from_seed(seed);
        self.time = 0.0;
        self.sample_timer = 0.0;
        self.series_phase = self.rng.range(0.0, f64::from(LOOP_LEN));
        let series_count = electron_count(LOOP_LEN);
        self.series_slots = make_slots(&mut self.rng, series_count);
        for (index, path) in PARALLEL_EDGES.iter().enumerate() {
            let length = path.length();
            self.parallel_phases[index] = self.rng.range(0.0, f64::from(length));
            let count = electron_count(length);
            self.parallel_slots[index] = make_slots(&mut self.rng, count);
        }
        self.history.clear();
        self.history.push_back([
            0.0,
            f64::from(SERIES_CURRENT_A),
            f64::from(BRANCH_CURRENT_A),
            f64::from(TRUNK_CURRENT_A),
        ]);
    }

    fn step(&mut self, dt: f64) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let dt = dt.min(0.05);
        self.time += dt;
        let series_speed = f64::from(DRIFT_PER_AMP * SERIES_CURRENT_A);
        self.series_phase = (self.series_phase + series_speed * dt).rem_euclid(f64::from(LOOP_LEN));
        for (index, path) in PARALLEL_EDGES.iter().enumerate() {
            let speed = f64::from(DRIFT_PER_AMP * path.current_a());
            let len = f64::from(path.length());
            let next = (self.parallel_phases[index] + speed * dt).rem_euclid(len);
            self.parallel_phases[index] = if next.is_finite() { next } else { 0.0 };
        }
        if !self.series_phase.is_finite() {
            self.series_phase = 0.0;
        }
        self.sample_timer += dt;
        while self.sample_timer >= HISTORY_SAMPLE_DT {
            self.sample_timer -= HISTORY_SAMPLE_DT;
            self.history.push_back([
                self.time,
                f64::from(SERIES_CURRENT_A),
                f64::from(BRANCH_CURRENT_A),
                f64::from(TRUNK_CURRENT_A),
            ]);
            while self.history.len() > HISTORY_MAX_POINTS {
                self.history.pop_front();
            }
        }
    }

    fn output(&self) -> SimOutput {
        let mut scene = Scene3D::default();
        self.emit_series(&mut scene);
        self.emit_parallel(&mut scene);

        let chart = Chart {
            title: "电流对比（相同灯泡） (current comparison, identical lamps)".to_owned(),
            x_label: "时间 (s)".to_owned(),
            y_label: "电流 (A)".to_owned(),
            series: vec![
                Series {
                    name: "串联电流 (series current)".to_owned(),
                    color: COLOR_SERIES_CHART,
                    points: self.history.iter().map(|s| [s[0], s[1]]).collect(),
                    dashed: false,
                },
                Series {
                    name: "并联支路电流 (parallel branch current)".to_owned(),
                    color: COLOR_BRANCH_CHART,
                    points: self.history.iter().map(|s| [s[0], s[2]]).collect(),
                    dashed: false,
                },
                Series {
                    name: "并联干路电流 (parallel main-circuit current)".to_owned(),
                    color: COLOR_TRUNK_CHART,
                    points: self.history.iter().map(|s| [s[0], s[3]]).collect(),
                    dashed: false,
                },
            ],
            reference_lines: Vec::new(),
            y_range: Some((0.0, 2.4)),
        };

        let readouts = vec![
            Readout {
                label: "串联电流 (series current)".to_owned(),
                value: format!("{SERIES_CURRENT_A:.1} A（处处相同）"),
            },
            Readout {
                label: "并联干路电流 (parallel main-circuit current)".to_owned(),
                value: format!("{TRUNK_CURRENT_A:.1} A（每条支路 branch {BRANCH_CURRENT_A:.1} A）"),
            },
            Readout {
                label: "串联灯亮度 (series lamp brightness)".to_owned(),
                value: format!("{:.0}%（每盏）", SERIES_LAMP_BRIGHTNESS * 100.0),
            },
            Readout {
                label: "并联灯亮度 (parallel lamp brightness)".to_owned(),
                value: format!("{:.0}%（每盏）", PARALLEL_LAMP_BRIGHTNESS * 100.0),
            },
            Readout {
                label: "电子流量（并联干路 : 串联） (electron flow ratio)".to_owned(),
                value: format!("{:.0} : 1", TRUNK_CURRENT_A / SERIES_CURRENT_A),
            },
        ];

        SimOutput {
            scene,
            inset: None,
            chart: Some(chart),
            histogram: None,
            panels: Vec::new(),
            readouts,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sci_core::FIXED_DT;

    fn make_sim(seed: u64) -> SeriesParallelSim {
        let mut sim = SeriesParallelSim::new();
        sim.reset(seed);
        sim
    }

    fn run(sim: &mut SeriesParallelSim, seconds: f64) {
        let steps = (seconds / FIXED_DT).round() as usize;
        for _ in 0..steps {
            sim.step(FIXED_DT);
        }
    }

    fn readout<'a>(output: &'a SimOutput, label: &str) -> &'a str {
        output
            .readouts
            .iter()
            .find(|r| r.label == label)
            .map(|r| r.value.as_str())
            .unwrap_or("<missing>")
    }

    #[test]
    fn initial_state_shows_series_and_parallel_readouts() {
        let sim = make_sim(42);
        assert_eq!(sim.metadata().subject, Subject::Physics);
        assert_eq!(sim.metadata().id, "series_parallel");
        assert!(sim.param_set().get("anything").is_none());
        let output = sim.output();
        assert!(output.inset.is_none());
        assert_eq!(output.readouts.len(), 5);
        assert_eq!(
            readout(&output, "串联电流 (series current)"),
            "0.5 A（处处相同）"
        );
        assert_eq!(
            readout(&output, "并联干路电流 (parallel main-circuit current)"),
            "2.0 A（每条支路 branch 1.0 A）"
        );
        assert_eq!(
            readout(&output, "串联灯亮度 (series lamp brightness)"),
            "25%（每盏）"
        );
        assert_eq!(
            readout(&output, "并联灯亮度 (parallel lamp brightness)"),
            "100%（每盏）"
        );
        assert_eq!(
            readout(&output, "电子流量（并联干路 : 串联） (electron flow ratio)"),
            "4 : 1"
        );
        // Titles "串联 (series connection)" / "并联 (parallel connection)" plus two battery "+"/"-" labels each.
        assert_eq!(output.scene.labels.len(), 6);
        let chart = output.chart.as_ref().expect("chart");
        assert_eq!(chart.series.len(), 3);
        assert_eq!(chart.y_range, Some((0.0, 2.4)));
        assert!(
            chart.series[0]
                .points
                .iter()
                .all(|p| (p[1] - 0.5).abs() < 1e-9)
        );
        assert!(
            chart.series[1]
                .points
                .iter()
                .all(|p| (p[1] - 1.0).abs() < 1e-9)
        );
        assert!(
            chart.series[2]
                .points
                .iter()
                .all(|p| (p[1] - 2.0).abs() < 1e-9)
        );
        // Both circuits use the same physical 4 V battery and two lamps.
        assert!((SERIES_CURRENT_A - 0.5).abs() < 1e-6);
        assert!((TRUNK_CURRENT_A / SERIES_CURRENT_A - 4.0).abs() < 1e-6);
        assert!((SERIES_LAMP_BRIGHTNESS - 0.25).abs() < 1e-6);
        assert!((PARALLEL_LAMP_BRIGHTNESS - 1.0).abs() < 1e-6);
    }

    #[test]
    fn electrons_drift_faster_in_parallel_and_same_density_everywhere() {
        let mut sim = make_sim(3);
        let series_before = sim.series_phase;
        let branch_before = sim.parallel_phases[1];
        let trunk_before = sim.parallel_phases[0];
        sim.step(FIXED_DT);
        let dt = FIXED_DT;
        let series_step = sim.series_phase - series_before;
        let branch_step = sim.parallel_phases[1] - branch_before;
        let trunk_step = sim.parallel_phases[0] - trunk_before;
        let expected_series = f64::from(DRIFT_PER_AMP * SERIES_CURRENT_A) * dt;
        assert!((series_step - expected_series).abs() < 1e-9);
        // Parallel branch carries 1 A (2x series current), trunk carries 2 A (4x).
        assert!((branch_step - 2.0 * series_step).abs() < 1e-9);
        assert!((trunk_step - 4.0 * series_step).abs() < 1e-9);
        assert!((trunk_step - 2.0 * branch_step).abs() < 1e-9);
        // Both trunk edges carry the same 2 A; the two branches carry 1 A each.
        assert_eq!(PARALLEL_EDGES[0].current_a(), TRUNK_CURRENT_A);
        assert_eq!(PARALLEL_EDGES[3].current_a(), TRUNK_CURRENT_A);
        assert_eq!(PARALLEL_EDGES[1].current_a(), BRANCH_CURRENT_A);
        assert_eq!(PARALLEL_EDGES[2].current_a(), BRANCH_CURRENT_A);
        // Electron spacing (density) is the same in every wire segment.
        let series_spacing = f64::from(LOOP_LEN) / sim.series_slots.len() as f64;
        for (index, path) in PARALLEL_EDGES.iter().enumerate() {
            let spacing = f64::from(path.length()) / sim.parallel_slots[index].len() as f64;
            assert!(
                (spacing - series_spacing).abs() < 0.3,
                "density mismatch on {path:?}: {spacing} vs {series_spacing}"
            );
        }
        assert!(!sim.parallel_slots[0].is_empty() && !sim.parallel_slots[2].is_empty());
    }

    #[test]
    fn parallel_edges_join_at_junctions_and_traverse_all_wires() {
        // Start/end points of each electron edge (local coordinates).
        let r = EdgePath::TrunkRight.sample(0.0);
        assert!((r.u - BATTERY_TERMINAL_U).abs() < 1e-3);
        assert!((r.v + LOOP_H * 0.5).abs() < 1e-3);
        let trunk_right_end = EdgePath::TrunkRight.sample(TRUNK_RIGHT_LEN - 1e-4);
        let top_start = EdgePath::TopBranch.sample(0.0);
        let mid_start = EdgePath::MidBranch.sample(0.0);
        for point in [trunk_right_end, top_start, mid_start] {
            assert!((point.u - LOOP_W * 0.5).abs() < 1e-3, "{point:?}");
            assert!((point.v - PARALLEL_MID_V).abs() < 1e-3, "{point:?}");
        }
        let top_end = EdgePath::TopBranch.sample(TOP_BRANCH_LEN - 1e-4);
        let mid_end = EdgePath::MidBranch.sample(MID_BRANCH_LEN - 1e-4);
        let trunk_left_start = EdgePath::TrunkLeft.sample(0.0);
        for point in [top_end, mid_end, trunk_left_start] {
            assert!((point.u + LOOP_W * 0.5).abs() < 1e-3, "{point:?}");
            assert!((point.v - PARALLEL_MID_V).abs() < 1e-3, "{point:?}");
        }
        let trunk_left_end = EdgePath::TrunkLeft.sample(TRUNK_LEFT_LEN - 1e-4);
        assert!((trunk_left_end.u + BATTERY_TERMINAL_U).abs() < 1e-3);
        assert!((trunk_left_end.v + LOOP_H * 0.5).abs() < 1e-3);
        // All path tangents are unit length and positions stay on the circuit.
        for path in PARALLEL_EDGES {
            for step in 0..=100 {
                let t = path.length() * step as f32 / 100.0;
                let point = path.sample(t);
                assert!((point.tu * point.tu + point.tv * point.tv - 1.0).abs() < 1e-4);
                assert!(point.u.abs() <= LOOP_W * 0.5 + 1e-3);
                assert!(point.v.abs() <= LOOP_H * 0.5 + 1e-3);
            }
        }
        let outer = outer_sample(0.0);
        assert!((outer.u + CX).abs() < 1e-4 && (outer.v - LOOP_H * 0.5).abs() < 1e-4);
        const { assert!(LOOP_LEN > 100.0 && LOOP_LEN < 120.0) };
        // Series lamps sit on the top wire at u = +/-6.
        let left = outer_sample(CX - SERIES_LAMP_U);
        let right = outer_sample(CX + SERIES_LAMP_U);
        assert!((left.u + SERIES_LAMP_U).abs() < 1e-3 && (left.v - LOOP_H * 0.5).abs() < 1e-3);
        assert!((right.u - SERIES_LAMP_U).abs() < 1e-3 && (right.v - LOOP_H * 0.5).abs() < 1e-3);
    }

    #[test]
    fn simulation_is_deterministic_and_reset_restores_start() {
        let mut a = make_sim(1234);
        let mut b = make_sim(1234);
        let mut c = make_sim(4321);
        run(&mut a, 12.0);
        run(&mut b, 12.0);
        run(&mut c, 12.0);
        assert_eq!(a.series_phase, b.series_phase);
        assert_eq!(a.parallel_phases, b.parallel_phases);
        assert_eq!(a.series_slots, b.series_slots);
        assert_eq!(a.output(), b.output());
        assert_ne!(a.parallel_phases, c.parallel_phases);

        a.reset(1234);
        let fresh = make_sim(1234);
        assert_eq!(a.output(), fresh.output());
        assert_eq!(a.parallel_phases, fresh.parallel_phases);
    }

    #[test]
    fn long_run_stays_finite_and_in_range() {
        let mut sim = make_sim(99);
        for _ in 0..6000 {
            sim.step(FIXED_DT);
        }
        assert!(sim.time.is_finite());
        for (index, path) in PARALLEL_EDGES.iter().enumerate() {
            assert!(sim.parallel_phases[index].is_finite());
            assert!(sim.parallel_phases[index] >= 0.0);
            assert!(sim.parallel_phases[index] < f64::from(path.length()));
        }
        assert!(sim.series_phase >= 0.0 && sim.series_phase < f64::from(LOOP_LEN));
        assert!(sim.history.len() <= HISTORY_MAX_POINTS);
        let output = sim.output();
        assert!(output.scene.spheres.iter().all(|s| s.center.is_finite()));
        assert!(
            output
                .scene
                .lines
                .iter()
                .all(|l| l.from.is_finite() && l.to.is_finite())
        );
    }
}
