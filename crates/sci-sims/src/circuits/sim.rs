//! AC (left) vs DC (right): a lamp on each rounded-rectangle wire loop.
//!
//! The wires are made of semi-transparent metal atoms; yellow electrons drift
//! inside them, while red arrows outside show the conventional current, which
//! points opposite to the electron drift. The AC source is a slow-motion sine
//! wave with household amplitude (220 V RMS, 311 V peak), reversing direction
//! every 5 s by default. The DC source is a steady 220 V battery. Lamp
//! brightness follows the square of the current, so the DC lamp glows steadily
//! while the AC lamp pulses twice per cycle.

use std::collections::VecDeque;

use sci_core::{
    ActionSpec, CameraPreset, Chart, Label, Line, ParamSet, ParamSpec, Readout, ReferenceLine,
    Rgba, Scene3D, Series, SimError, SimMetadata, SimOutput, SimRng, Simulation, Sphere, Subject,
    Vec3,
};

pub(crate) const METADATA: SimMetadata = SimMetadata {
    id: "circuits",
    title: "交流电与直流电 (AC & DC)",
    subject: Subject::Physics,
    branch: "电学 (Electricity)",
    tags: &[
        "交流电 (alternating current, AC)",
        "直流电 (direct current, DC)",
    ],
    summary: "左边是缓慢变化的交流电 (alternating current, AC)，右边是直流电 (direct current, DC)：看看导线 (wire) 里的电子 (electron) 和灯泡 (light bulb) 的亮度 (brightness) 有什么不同。",
    hint: "黄色小球是导线 (wire) 里的电子 (electron)，红色箭头是电流 (electric current) 方向（与电子相反）。左边交流电 (alternating current, AC) 每 5 秒换一次方向，右边直流电 (direct current, DC) 方向不变；点左边按钮合上或断开开关 (switch)，对比两盏灯的亮度 (brightness)。",
    note: "小知识：家庭交流电 (alternating current, AC) 50 Hz、有效值 (root-mean-square / effective value) 220 V，正弦波 (sine wave) 峰值 (peak value) 约 311 V；这里放慢成每 5 秒换向 (direction reversal)。灯亮度 (brightness) 与电压 (voltage) 平方成正比：交流灯每周期 (period) 亮两次、灭两次（实际 50 Hz 每秒闪 100 次，看不出来），直流灯一直稳定发光。电子 (electron) 只在导线 (wire) 里来回振荡，红箭头（电流 electric current 方向）与电子方向相反；断开开关 (switch)，电流消失，灯就灭了。",
    canvas_hint: "Shift/右键拖拽旋转视角 · 滚轮缩放 · 双击复位",
};

const ACTION_AC_SWITCH: &str = "toggle_ac_switch";
const ACTION_DC_SWITCH: &str = "toggle_dc_switch";

const ACTIONS: [ActionSpec; 2] = [
    ActionSpec {
        id: ACTION_AC_SWITCH,
        label: "切换交流开关 (AC switch)",
        description: "合上或断开左边交流电路 (AC circuit) 的开关 (switch)：断开时电路里没有电流 (electric current)，灯熄灭",
    },
    ActionSpec {
        id: ACTION_DC_SWITCH,
        label: "切换直流开关 (DC switch)",
        description: "合上或断开右边直流电路 (DC circuit) 的开关 (switch)：断开时电路里没有电流 (electric current)，灯熄灭",
    },
];

const PARAM_HALF_PERIOD: &str = "half_period";
const HALF_PERIOD_DEFAULT: f64 = 5.0;
const HALF_PERIOD_MIN: f64 = 2.0;
const HALF_PERIOD_MAX: f64 = 20.0;

// Household AC waveform: 220 V RMS sine wave with 311 V peak. The DC source
// has the same effective voltage (220 V), so its average lamp power equals the
// AC average; brightness below is normalised to the AC peak power.
const V_RMS_AC: f32 = 220.0;
const V_PEAK_AC: f32 = 311.0;
const V_DC: f32 = V_RMS_AC;
/// DC current relative to the AC peak current: 220 / 311 = 1/sqrt(2).
const DC_CURRENT_RATIO: f32 = std::f32::consts::FRAC_1_SQRT_2;

/// Electron drift speed (Å/s) at the AC current peak; scaled by instantaneous
/// current so DC electrons drift at 0.707 of this speed, opposite to the arrows.
const DRIFT_PEAK: f32 = 2.4;
const ELECTRONS_PER_LOOP: usize = 36;

// Two rounded-rectangle wire loops side by side in the x-z plane.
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

const LAMP_V: f32 = LOOP_H * 0.5 + 3.4;
const BULB_GLASS_RADIUS: f32 = 2.2;
const TITLE_V: f32 = LOOP_H * 0.5 + 8.6;
const ARROW_OFFSET: f32 = 2.5;
/// Positions along the loop (Å) where the red current arrows sit (clear of the
/// lamp at the top centre and the source symbol at the bottom centre).
const ARROW_POSITIONS: [f32; 10] = [3.0, 14.0, 20.0, 30.0, 43.0, 57.0, 70.0, 76.0, 88.0, 98.0];

// Display sizes and colours.
const METAL_RADIUS: f32 = 0.95;
const COLOR_METAL: Rgba = Rgba::with_alpha(150, 180, 220, 46);
const ELECTRON_RADIUS: f32 = 0.42;
/// Max offset of an electron from the wire centre line; two electrons radius
/// 0.42 fit side by side across the 2x2 metal-atom wire cross-section.
const ELECTRON_SPREAD: f32 = 0.66;
const COLOR_ELECTRON: Rgba = Rgba::rgb(255, 214, 64);
const COLOR_CURRENT_ARROW: Rgba = Rgba::rgb(255, 78, 78);
const COLOR_GLASS: Rgba = Rgba::with_alpha(190, 215, 235, 40);
const COLOR_SYMBOL: Rgba = Rgba::rgb(220, 228, 240);
const COLOR_TITLE: Rgba = Rgba::rgb(241, 245, 249);
const COLOR_AC_CHART: Rgba = Rgba::rgb(248, 113, 113);
const COLOR_DC_CHART: Rgba = Rgba::rgb(56, 189, 248);
const COLOR_ZERO_LINE: Rgba = Rgba::with_alpha(148, 163, 184, 140);

// Switch on the right-hand straight side of each loop.
const SWITCH_V: f32 = 2.3;
/// Half-length of the wire gap cut into the metal-atom lattice for the switch.
const SWITCH_GAP: f32 = 2.8;
const SWITCH_CONTACT_RADIUS: f32 = 0.38;
/// Angle the open blade swings outwards from the closed (vertical) position.
const SWITCH_OPEN_ANGLE: f32 = 1.012; // 58 degrees

const HISTORY_SAMPLE_DT: f64 = 0.1;
const HISTORY_MAX_POINTS: usize = 600;

/// A point on the rounded-rectangle loop: local (u, v) and unit tangent (tu, tv).
#[derive(Debug, Clone, Copy, PartialEq)]
struct PathSample {
    u: f32,
    v: f32,
    tu: f32,
    tv: f32,
}

/// Samples the clockwise loop (u right, v up) at arc length `s`.
fn loop_sample(s: f32) -> PathSample {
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

/// A conduction electron moving along the wire loop.
#[derive(Debug, Clone, PartialEq)]
struct Electron {
    /// Arc length around the loop, Å.
    s: f64,
    /// Small offset across the wire (in-plane normal), Å.
    off_n: f32,
    /// Small offset across the wire (depth), Å.
    off_y: f32,
}

fn spawn_electrons(rng: &mut SimRng) -> Vec<Electron> {
    let mut electrons = Vec::with_capacity(ELECTRONS_PER_LOOP);
    let loop_len = f64::from(LOOP_LEN);
    for index in 0..ELECTRONS_PER_LOOP {
        let base = (index as f64 + 0.5) * loop_len / ELECTRONS_PER_LOOP as f64;
        let jitter = rng.range(-0.25, 0.25) * loop_len / ELECTRONS_PER_LOOP as f64;
        let angle = rng.range(0.0, std::f64::consts::TAU) as f32;
        let radius = ELECTRON_SPREAD * rng.unit_f32().sqrt();
        electrons.push(Electron {
            s: (base + jitter).rem_euclid(loop_len),
            off_n: radius * angle.cos(),
            off_y: radius * angle.sin(),
        });
    }
    electrons
}

fn advance_electrons(electrons: &mut [Electron], delta_s: f64) {
    if !delta_s.is_finite() {
        return;
    }
    let loop_len = f64::from(LOOP_LEN);
    for electron in electrons {
        electron.s = (electron.s + delta_s).rem_euclid(loop_len);
        if !electron.s.is_finite() {
            electron.s = 0.0;
        }
    }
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

/// Builds the static metal-atom lattice along one wire loop (local coordinates
/// relative to the loop centre: x = u, y = depth offset, z = v).
fn build_metal_template() -> Vec<Vec3> {
    let stations = (LOOP_LEN / 1.7).floor().max(1.0) as usize;
    let mut atoms = Vec::with_capacity(stations * 4);
    for station in 0..stations {
        let s = (station as f32 + 0.5) * LOOP_LEN / stations as f32;
        let sample = loop_sample(s);
        // Leave a gap in the wire for the switch on the right-hand side.
        if (sample.u - LOOP_W * 0.5).abs() < 0.05 && sample.v.abs() < SWITCH_GAP {
            continue;
        }
        let nu = -sample.tv;
        let nv = sample.tu;
        for (dn, dy) in [(-0.82, -0.82), (0.82, -0.82), (-0.82, 0.82), (0.82, 0.82)] {
            atoms.push(Vec3::new(sample.u + nu * dn, dy, sample.v + nv * dn));
        }
    }
    atoms
}

/// The AC/DC circuits simulation.
pub struct CircuitsSim {
    params: ParamSet,
    rng: SimRng,
    time: f64,
    phase: f64,
    electrons_ac: Vec<Electron>,
    electrons_dc: Vec<Electron>,
    metal_template: Vec<Vec3>,
    history: VecDeque<[f64; 3]>,
    sample_timer: f64,
    ac_switch_closed: bool,
    dc_switch_closed: bool,
}

impl Default for CircuitsSim {
    fn default() -> Self {
        Self::new()
    }
}

impl CircuitsSim {
    /// Creates the simulation (call [`Simulation::reset`] to seed the electrons).
    pub fn new() -> Self {
        let params = ParamSet::new(vec![ParamSpec {
            id: PARAM_HALF_PERIOD,
            label: "交流换向间隔 (AC direction reversal interval)",
            description: "交流电 (alternating current, AC) 每隔多少秒改变一次方向（慢动作演示；5 s 相当于 0.1 Hz）",
            min: HALF_PERIOD_MIN,
            max: HALF_PERIOD_MAX,
            default: HALF_PERIOD_DEFAULT,
            step: 1.0,
            unit: "s",
        }])
        .unwrap_or_default();
        Self {
            params,
            rng: SimRng::from_seed(0),
            time: 0.0,
            phase: 0.0,
            electrons_ac: Vec::new(),
            electrons_dc: Vec::new(),
            metal_template: build_metal_template(),
            history: VecDeque::new(),
            sample_timer: 0.0,
            ac_switch_closed: true,
            dc_switch_closed: true,
        }
    }

    fn half_period(&self) -> f64 {
        self.params
            .get(PARAM_HALF_PERIOD)
            .filter(|value| value.is_finite())
            .map_or(HALF_PERIOD_DEFAULT, |value| {
                value.clamp(HALF_PERIOD_MIN, HALF_PERIOD_MAX)
            })
    }

    fn ac_sin(&self) -> f32 {
        let value = self.phase.sin() as f32;
        if value.is_finite() { value } else { 0.0 }
    }

    fn emit_circuit(
        &self,
        scene: &mut Scene3D,
        side_x: f32,
        is_ac: bool,
        current_rel: f32,
        title: &'static str,
        switch_closed: bool,
    ) {
        let brightness = current_rel * current_rel;
        let offset = Vec3::new(side_x, 0.0, CENTER_Z);
        let world = |u: f32, y: f32, v: f32| Vec3::new(side_x + u, y, CENTER_Z + v);

        // Semi-transparent metal atoms forming the wire.
        for atom in &self.metal_template {
            scene.spheres.push(Sphere {
                center: *atom + offset,
                radius: METAL_RADIUS,
                color: COLOR_METAL,
            });
        }

        // Yellow conduction electrons drifting inside the wire.
        let electrons = if is_ac {
            &self.electrons_ac
        } else {
            &self.electrons_dc
        };
        for electron in electrons {
            let sample = loop_sample(electron.s as f32);
            let nu = -sample.tv;
            let nv = sample.tu;
            scene.spheres.push(Sphere {
                center: world(
                    sample.u + nu * electron.off_n,
                    electron.off_y,
                    sample.v + nv * electron.off_n,
                ),
                radius: ELECTRON_RADIUS,
                color: COLOR_ELECTRON,
            });
        }

        // Switch on the right-hand straight side: two contacts and a hinged blade.
        let switch_u = LOOP_W * 0.5;
        for v in [-SWITCH_V, SWITCH_V] {
            scene.spheres.push(Sphere {
                center: world(switch_u, 0.0, v),
                radius: SWITCH_CONTACT_RADIUS,
                color: COLOR_SYMBOL,
            });
        }
        let hinge_v = -SWITCH_V;
        let blade_len = 2.0 * SWITCH_V;
        let (tip_u, tip_v) = if switch_closed {
            (switch_u, SWITCH_V)
        } else {
            (
                switch_u + blade_len * SWITCH_OPEN_ANGLE.sin(),
                hinge_v + blade_len * SWITCH_OPEN_ANGLE.cos(),
            )
        };
        scene.lines.push(Line {
            from: world(switch_u, 0.0, hinge_v),
            to: world(tip_u, 0.0, tip_v),
            color: COLOR_SYMBOL,
            width: 0.42,
            dashed: false,
        });

        // Red arrows outside the wire: conventional current direction, which is
        // opposite to the electron drift.
        let magnitude = current_rel.abs().min(1.0);
        if magnitude > 0.02 {
            let sign = if current_rel >= 0.0 { 1.0 } else { -1.0 };
            let length = 1.0 + 2.8 * magnitude;
            let alpha = (120.0 + 135.0 * magnitude).round().clamp(0.0, 255.0) as u8;
            let color = Rgba::with_alpha(
                COLOR_CURRENT_ARROW.r,
                COLOR_CURRENT_ARROW.g,
                COLOR_CURRENT_ARROW.b,
                alpha,
            );
            for &s in &ARROW_POSITIONS {
                let sample = loop_sample(s);
                let nu = -sample.tv;
                let nv = sample.tu;
                let cu = sample.u + nu * ARROW_OFFSET;
                let cv = sample.v + nv * ARROW_OFFSET;
                let du = sample.tu * sign;
                let dv = sample.tv * sign;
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

        // Lamp: neck, glass bulb, inner glow and halo scaled by brightness.
        for sign_x in [-0.8_f32, 0.8] {
            scene.lines.push(Line {
                from: world(sign_x, 0.0, LOOP_H * 0.5),
                to: world(sign_x, 0.0, LAMP_V - BULB_GLASS_RADIUS + 0.2),
                color: COLOR_SYMBOL,
                width: 0.28,
                dashed: false,
            });
        }
        let bulb = world(0.0, 0.0, LAMP_V);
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

        // Source symbol at the bottom centre of the loop.
        let source_v = -LOOP_H * 0.5;
        if is_ac {
            let center_u = 0.0;
            let radius = 1.8;
            let segments = 20;
            for i in 0..segments {
                let a0 = i as f32 / segments as f32 * std::f32::consts::TAU;
                let a1 = (i + 1) as f32 / segments as f32 * std::f32::consts::TAU;
                scene.lines.push(Line {
                    from: world(
                        center_u + radius * a0.cos(),
                        0.0,
                        source_v + radius * a0.sin(),
                    ),
                    to: world(
                        center_u + radius * a1.cos(),
                        0.0,
                        source_v + radius * a1.sin(),
                    ),
                    color: COLOR_SYMBOL,
                    width: 0.28,
                    dashed: false,
                });
            }
            // One sine-wave period drawn inside the circle.
            let steps = 12;
            let mut previous: Option<Vec3> = None;
            for step in 0..=steps {
                let u = -1.0 + 2.0 * step as f32 / steps as f32;
                let v = source_v + 0.55 * (u * std::f32::consts::PI).sin();
                let point = world(u, 0.0, v);
                if let Some(prev) = previous {
                    scene.lines.push(Line {
                        from: prev,
                        to: point,
                        color: COLOR_SYMBOL,
                        width: 0.28,
                        dashed: false,
                    });
                }
                previous = Some(point);
            }
        } else {
            // Battery: long plate is the positive terminal (left), short plate negative.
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

        // Title above the lamp.
        scene.labels.push(Label {
            at: world(0.0, 0.0, TITLE_V),
            text: title,
            color: COLOR_TITLE,
            size: 15.0,
        });
    }
}

impl Simulation for CircuitsSim {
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

    fn actions(&self) -> &[ActionSpec] {
        &ACTIONS
    }

    fn trigger_action(&mut self, id: &str) -> Result<(), SimError> {
        match id {
            ACTION_AC_SWITCH => {
                self.ac_switch_closed = !self.ac_switch_closed;
                Ok(())
            }
            ACTION_DC_SWITCH => {
                self.dc_switch_closed = !self.dc_switch_closed;
                Ok(())
            }
            other => Err(SimError::UnknownAction(other.to_owned())),
        }
    }

    fn reset(&mut self, seed: u64) {
        self.rng = SimRng::from_seed(seed);
        self.time = 0.0;
        self.phase = 0.0;
        self.sample_timer = 0.0;
        self.electrons_ac = spawn_electrons(&mut self.rng);
        self.electrons_dc = spawn_electrons(&mut self.rng);
        self.history.clear();
        self.history.push_back([0.0, 0.0, f64::from(V_DC)]);
        self.ac_switch_closed = true;
        self.dc_switch_closed = true;
    }

    fn step(&mut self, dt: f64) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let dt = dt.min(0.05);
        self.time += dt;
        let omega = std::f64::consts::PI / self.half_period();
        self.phase = (self.phase + omega * dt).rem_euclid(std::f64::consts::TAU);
        if !self.phase.is_finite() {
            self.phase = 0.0;
        }
        let i_ac = if self.ac_switch_closed {
            f64::from(self.ac_sin())
        } else {
            0.0
        };
        let i_dc = if self.dc_switch_closed {
            f64::from(DC_CURRENT_RATIO)
        } else {
            0.0
        };
        // Electrons drift opposite to the conventional current (the red arrows).
        advance_electrons(&mut self.electrons_ac, -f64::from(DRIFT_PEAK) * i_ac * dt);
        advance_electrons(&mut self.electrons_dc, -f64::from(DRIFT_PEAK) * i_dc * dt);

        self.sample_timer += dt;
        while self.sample_timer >= HISTORY_SAMPLE_DT {
            self.sample_timer -= HISTORY_SAMPLE_DT;
            let v_ac = f64::from(V_PEAK_AC) * self.phase.sin();
            self.history.push_back([self.time, v_ac, f64::from(V_DC)]);
            while self.history.len() > HISTORY_MAX_POINTS {
                self.history.pop_front();
            }
        }
    }

    fn output(&self) -> SimOutput {
        let sin = self.ac_sin();
        let v_ac = V_PEAK_AC * sin;
        let current_ac = if self.ac_switch_closed { sin } else { 0.0 };
        let current_dc = if self.dc_switch_closed {
            DC_CURRENT_RATIO
        } else {
            0.0
        };

        let mut scene = Scene3D::default();
        self.emit_circuit(
            &mut scene,
            LEFT_X,
            true,
            current_ac,
            "交流电 (alternating current) AC（慢放）",
            self.ac_switch_closed,
        );
        self.emit_circuit(
            &mut scene,
            RIGHT_X,
            false,
            current_dc,
            "直流电 (direct current) DC",
            self.dc_switch_closed,
        );

        let chart = Chart {
            title: "电压随时间变化 (voltage vs. time)".to_owned(),
            x_label: "时间 (s)".to_owned(),
            y_label: "电压 (V)".to_owned(),
            series: vec![
                Series {
                    name: "交流电压 (AC)".to_owned(),
                    color: COLOR_AC_CHART,
                    points: self
                        .history
                        .iter()
                        .map(|sample| [sample[0], sample[1]])
                        .collect(),
                    dashed: false,
                },
                Series {
                    name: "直流电压 (DC)".to_owned(),
                    color: COLOR_DC_CHART,
                    points: self
                        .history
                        .iter()
                        .map(|sample| [sample[0], sample[2]])
                        .collect(),
                    dashed: false,
                },
            ],
            reference_lines: vec![ReferenceLine {
                y: 0.0,
                label: "0 V".to_owned(),
                color: COLOR_ZERO_LINE,
            }],
            y_range: Some((-360.0, 360.0)),
        };

        let ac_voltage = if v_ac.abs() < 0.5 {
            "0 V".to_owned()
        } else {
            format!("{v_ac:+.0} V")
        };
        let ac_direction = if !self.ac_switch_closed {
            "断路 (open circuit)（开关 switch 断开）"
        } else if sin > 0.02 {
            "顺时针 (clockwise)"
        } else if sin < -0.02 {
            "逆时针 (counterclockwise)"
        } else {
            "换向中 (reversing)"
        };
        let ac_lamp = if self.ac_switch_closed {
            format!("{:.0}%", current_ac * current_ac * 100.0)
        } else {
            "0%（开关 switch 断开）".to_owned()
        };
        let dc_lamp = if self.dc_switch_closed {
            "50%（恒定）".to_owned()
        } else {
            "0%（开关 switch 断开）".to_owned()
        };
        let readouts = vec![
            Readout {
                label: "交流电压（瞬时） (instantaneous AC voltage)".to_owned(),
                value: ac_voltage,
            },
            Readout {
                label: "交流电流方向 (AC current direction)".to_owned(),
                value: ac_direction.to_owned(),
            },
            Readout {
                label: "交流灯亮度 (AC lamp brightness)".to_owned(),
                value: ac_lamp,
            },
            Readout {
                label: "直流电压 (DC voltage)".to_owned(),
                value: "220 V（恒定）".to_owned(),
            },
            Readout {
                label: "直流灯亮度 (DC lamp brightness)".to_owned(),
                value: dc_lamp,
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

    fn make_sim(seed: u64) -> CircuitsSim {
        let mut sim = CircuitsSim::new();
        sim.reset(seed);
        sim
    }

    fn run(sim: &mut CircuitsSim, seconds: f64) {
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
            .map_or("", |r| r.value.as_str())
    }

    fn wrapped_delta(a: f64, b: f64) -> f64 {
        let len = f64::from(LOOP_LEN);
        let mut delta = (b - a).rem_euclid(len);
        if delta > len * 0.5 {
            delta -= len;
        }
        delta
    }

    #[test]
    fn loop_path_is_continuous_with_unit_tangents() {
        const { assert!(LOOP_LEN > 100.0 && LOOP_LEN < 120.0) };
        let start = loop_sample(0.0);
        let end = loop_sample(LOOP_LEN - 1e-4);
        assert!((start.u - end.u).abs() < 1e-2 && (start.v - end.v).abs() < 1e-2);
        let mut previous = loop_sample(0.0);
        for step in 1..=2000 {
            let s = LOOP_LEN * step as f32 / 2000.0;
            let sample = loop_sample(s);
            let tangent_len = (sample.tu * sample.tu + sample.tv * sample.tv).sqrt();
            assert!((tangent_len - 1.0).abs() < 1e-4, "tangent not unit at {s}");
            let jump = ((sample.u - previous.u).powi(2) + (sample.v - previous.v).powi(2)).sqrt();
            assert!(jump < LOOP_LEN / 2000.0 * 1.5, "path jumps at {s}: {jump}");
            previous = sample;
        }
        // Top centre is the lamp position, bottom centre is the source.
        let top = loop_sample(TOP_LEN * 0.5);
        assert!(top.u.abs() < 1e-4 && (top.v - LOOP_H * 0.5).abs() < 1e-4);
    }

    #[test]
    fn initial_state_has_two_circuits_with_steady_dc_lamp() {
        let sim = make_sim(42);
        assert_eq!(sim.metadata().subject, Subject::Physics);
        assert_eq!(sim.actions().len(), 2);
        assert!(sim.ac_switch_closed && sim.dc_switch_closed);
        assert_eq!(sim.param_set().get(PARAM_HALF_PERIOD), Some(5.0));
        assert_eq!(sim.electrons_ac.len(), ELECTRONS_PER_LOOP);
        assert_eq!(sim.electrons_dc.len(), ELECTRONS_PER_LOOP);
        let output = sim.output();
        assert!(output.inset.is_none());
        // Metal atoms + electrons + 3 lamp spheres + 2 switch contacts per circuit.
        assert_eq!(
            output.scene.spheres.len(),
            2 * (sim.metal_template.len() + ELECTRONS_PER_LOOP + 5)
        );
        // Two title labels + the DC battery "+" and "-" marks.
        assert_eq!(output.scene.labels.len(), 4);
        let chart = output.chart.as_ref().expect("voltage chart");
        assert_eq!(chart.series.len(), 2);
        assert_eq!(chart.y_range, Some((-360.0, 360.0)));
        assert_eq!(output.readouts.len(), 5);
        assert_eq!(
            readout(&output, "交流电压（瞬时） (instantaneous AC voltage)"),
            "0 V"
        );
        assert_eq!(
            readout(&output, "交流电流方向 (AC current direction)"),
            "换向中 (reversing)"
        );
        assert_eq!(readout(&output, "交流灯亮度 (AC lamp brightness)"), "0%");
        assert_eq!(readout(&output, "直流电压 (DC voltage)"), "220 V（恒定）");
        assert_eq!(
            readout(&output, "直流灯亮度 (DC lamp brightness)"),
            "50%（恒定）"
        );
    }

    #[test]
    fn ac_sine_wave_peaks_at_2_5_and_7_5_seconds_and_reverses() {
        let mut sim = make_sim(5);
        run(&mut sim, 2.5);
        let at_peak = sim.output();
        assert_eq!(
            readout(&at_peak, "交流电压（瞬时） (instantaneous AC voltage)"),
            "+311 V"
        );
        assert_eq!(readout(&at_peak, "交流灯亮度 (AC lamp brightness)"), "100%");
        assert_eq!(
            readout(&at_peak, "交流电流方向 (AC current direction)"),
            "顺时针 (clockwise)"
        );

        // Electrons move opposite to the clockwise conventional current, while
        // the DC electrons keep drifting the same way.
        let ac_before = sim.electrons_ac[0].s;
        let dc_before = sim.electrons_dc[0].s;
        sim.step(FIXED_DT);
        assert!(
            wrapped_delta(ac_before, sim.electrons_ac[0].s) < 0.0,
            "AC electrons should move counter-clockwise at positive current"
        );
        assert!(
            wrapped_delta(dc_before, sim.electrons_dc[0].s) < 0.0,
            "DC electrons move steadily against the current arrows"
        );

        // Compensate for the extra single step above to land exactly on t = 5 s.
        run(&mut sim, 2.5 - FIXED_DT);
        let at_zero = sim.output();
        assert!((sim.time - 5.0).abs() < 1e-9);
        assert_eq!(
            readout(&at_zero, "交流电压（瞬时） (instantaneous AC voltage)"),
            "0 V"
        );
        assert_eq!(readout(&at_zero, "交流灯亮度 (AC lamp brightness)"), "0%");
        assert_eq!(
            readout(&at_zero, "交流电流方向 (AC current direction)"),
            "换向中 (reversing)"
        );

        run(&mut sim, 2.5); // t = 7.5 s: opposite peak
        let at_minimum = sim.output();
        assert_eq!(
            readout(&at_minimum, "交流电压（瞬时） (instantaneous AC voltage)"),
            "-311 V"
        );
        assert_eq!(
            readout(&at_minimum, "交流灯亮度 (AC lamp brightness)"),
            "100%"
        );
        assert_eq!(
            readout(&at_minimum, "交流电流方向 (AC current direction)"),
            "逆时针 (counterclockwise)"
        );
        assert_eq!(
            readout(&at_minimum, "直流灯亮度 (DC lamp brightness)"),
            "50%（恒定）"
        );
        let ac_before = sim.electrons_ac[0].s;
        sim.step(FIXED_DT);
        assert!(
            wrapped_delta(ac_before, sim.electrons_ac[0].s) > 0.0,
            "AC electrons should reverse when the current reverses"
        );

        // Chart: AC sine wave reaches about +/-311 V; DC stays at 220 V.
        let chart = at_minimum.chart.expect("chart");
        let ac_points = &chart.series[0].points;
        let ac_max = ac_points
            .iter()
            .map(|p| p[1])
            .fold(f64::NEG_INFINITY, f64::max);
        let ac_min = ac_points.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min);
        assert!((ac_max - 311.0).abs() < 2.0, "AC peak {ac_max}");
        assert!((ac_min + 311.0).abs() < 2.0, "AC trough {ac_min}");
        assert!(
            chart.series[1]
                .points
                .iter()
                .all(|p| (p[1] - 220.0).abs() < 1e-9),
            "DC voltage stays at 220 V"
        );
        assert!(at_peak.chart.is_some());
    }

    #[test]
    fn half_period_parameter_controls_the_slow_motion_speed() {
        let mut fast = make_sim(7);
        fast.param_set_mut()
            .set(PARAM_HALF_PERIOD, 10.0)
            .expect("half period");
        run(&mut fast, 5.0);
        let output = fast.output();
        assert_eq!(
            readout(&output, "交流电压（瞬时） (instantaneous AC voltage)"),
            "+311 V"
        );
        assert_eq!(
            readout(&output, "交流电流方向 (AC current direction)"),
            "顺时针 (clockwise)"
        );

        // Out-of-range values are clamped by ParamSet.
        fast.param_set_mut()
            .set(PARAM_HALF_PERIOD, 1_000.0)
            .expect("clamped");
        assert_eq!(fast.param_set().get(PARAM_HALF_PERIOD), Some(20.0));
    }

    #[test]
    fn switches_cut_current_and_turn_off_lamps() {
        let mut sim = make_sim(11);
        run(&mut sim, 2.5); // AC positive peak
        let closed = sim.output();
        assert_eq!(
            readout(&closed, "交流电流方向 (AC current direction)"),
            "顺时针 (clockwise)"
        );
        assert_eq!(readout(&closed, "交流灯亮度 (AC lamp brightness)"), "100%");
        assert_eq!(
            readout(&closed, "直流灯亮度 (DC lamp brightness)"),
            "50%（恒定）"
        );

        // Open the AC switch: no current in the AC loop, lamp off, electrons stop;
        // the DC loop keeps working and the AC source voltage still oscillates.
        sim.trigger_action(ACTION_AC_SWITCH).expect("toggle ac");
        assert!(!sim.ac_switch_closed && sim.dc_switch_closed);
        let open_ac = sim.output();
        assert_eq!(
            readout(&open_ac, "交流电压（瞬时） (instantaneous AC voltage)"),
            "+311 V"
        );
        assert_eq!(
            readout(&open_ac, "交流电流方向 (AC current direction)"),
            "断路 (open circuit)（开关 switch 断开）"
        );
        assert_eq!(
            readout(&open_ac, "交流灯亮度 (AC lamp brightness)"),
            "0%（开关 switch 断开）"
        );
        assert_eq!(
            readout(&open_ac, "直流灯亮度 (DC lamp brightness)"),
            "50%（恒定）"
        );
        let ac_before = sim.electrons_ac[0].s;
        let dc_before = sim.electrons_dc[0].s;
        sim.step(FIXED_DT);
        assert_eq!(
            sim.electrons_ac[0].s, ac_before,
            "AC electrons stop when open"
        );
        assert_ne!(
            sim.electrons_dc[0].s, dc_before,
            "DC electrons keep drifting"
        );

        // Close it again: the AC lamp lights back up and electrons move again.
        sim.trigger_action(ACTION_AC_SWITCH)
            .expect("toggle ac back");
        sim.trigger_action(ACTION_DC_SWITCH).expect("toggle dc");
        let open_dc = sim.output();
        assert_eq!(readout(&open_dc, "直流电压 (DC voltage)"), "220 V（恒定）");
        assert_eq!(
            readout(&open_dc, "直流灯亮度 (DC lamp brightness)"),
            "0%（开关 switch 断开）"
        );
        let dc_before = sim.electrons_dc[0].s;
        let ac_before = sim.electrons_ac[0].s;
        sim.step(FIXED_DT);
        assert_eq!(
            sim.electrons_dc[0].s, dc_before,
            "DC electrons stop when open"
        );
        assert_ne!(sim.electrons_ac[0].s, ac_before, "AC electrons drift again");
        assert!(sim.trigger_action("fly").is_err());

        // Reset closes both switches again.
        sim.reset(11);
        assert!(sim.ac_switch_closed && sim.dc_switch_closed);
        let fresh = make_sim(11);
        assert_eq!(sim.output(), fresh.output());
    }

    #[test]
    fn simulation_is_deterministic_and_reset_restores_start() {
        let mut a = make_sim(1234);
        let mut b = make_sim(1234);
        let mut c = make_sim(4321);
        run(&mut a, 12.0);
        run(&mut b, 12.0);
        run(&mut c, 12.0);
        assert_eq!(a.electrons_ac, b.electrons_ac);
        assert_eq!(a.electrons_dc, b.electrons_dc);
        assert_eq!(a.output(), b.output());
        assert_ne!(a.electrons_ac, c.electrons_ac);

        a.reset(1234);
        assert_eq!(a.phase, 0.0);
        let fresh = make_sim(1234);
        assert_eq!(a.electrons_ac, fresh.electrons_ac);
        assert_eq!(a.output(), fresh.output());
    }

    #[test]
    fn long_run_stays_finite_and_in_range() {
        let mut sim = make_sim(99);
        for _ in 0..6000 {
            sim.step(FIXED_DT);
        }
        assert!(sim.phase.is_finite() && sim.time.is_finite());
        assert!(
            sim.electrons_ac
                .iter()
                .all(|e| e.s >= 0.0 && e.s < f64::from(LOOP_LEN))
        );
        assert!(
            sim.electrons_dc
                .iter()
                .all(|e| e.s >= 0.0 && e.s < f64::from(LOOP_LEN))
        );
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
