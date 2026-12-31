//! Transformers and high-voltage vs low-voltage power transmission.
//!
//! Top row: 22 kW sent directly at 220 V (100 A) through a 0.8 Ω line: the
//! line drops 80 V, burns 8 kW (36%) as heat, and the load lamp only gets 140 V
//! (40% brightness).
//! Bottom row: the same 22 kW is stepped up by a 1:50 transformer to 11 kV
//! (2 A), sent down the same line (only 1 V drop and 3.2 W loss), then stepped
//! back down to ~220 V for the load, whose lamp glows at full brightness.
//! Electron dots have the same density in every wire; they drift faster in the
//! high-current (220 V) loops than in the low-current 11 kV line (the visual
//! speed ratio is compressed so both remain easy to watch).

use std::collections::VecDeque;

use sci_core::{
    CameraPreset, Chart, Label, Line, ParamSet, ParamSpec, Readout, Rgba, Scene3D, Series,
    SimMetadata, SimOutput, SimRng, Simulation, Sphere, Subject, Vec3,
};

pub(crate) const METADATA: SimMetadata = SimMetadata {
    id: "transformer",
    title: "变压器与高压输电 (Transformer & High-Voltage Transmission)",
    subject: Subject::Physics,
    branch: "电学 (Electricity)",
    tags: &[
        "变压器 (transformer)",
        "高压输电 (high-voltage transmission)",
    ],
    summary: "上面是 220 V 直接输电 (power transmission)，下面是升压 (step-up) 到 11 kV 输电再降压 (step-down)：看看电子 (electron) 快慢、导线 (wire) 发热 (Joule heating) 和灯泡 (light bulb) 亮度 (brightness) 的差别。",
    hint: "上面：220 V 直接送电，电流 (electric current) 很大（100 A），输电线 (transmission line) 又红又热、损失很多能量 (energy)，灯泡 (light bulb) 变暗。下面：先用升压变压器 (step-up transformer) 把电压 (voltage) 升高 50 倍到 11 kV，输电线上的电流只有 2 A，几乎不发热 (Joule heating)，到了用户再降压 (step-down) 回 220 V，灯泡正常发亮。交流电 (alternating current, AC) 每 5 秒换一次方向（滑块可调）：看电子 (electron) 和红箭头周期性地掉头，导线 (wire) 发热也跟着一亮一暗。",
    note: "小知识：家庭交流电 (alternating current, AC) 50 Hz（每秒换向 direction reversal 100 次），这里放慢成每 5 秒换一次方向。变压器 (transformer) 只能对变化的交流电工作：原线圈 (primary coil) 电流 (electric current) 交变 -> 铁芯 (iron core) 磁通 (magnetic flux) 交变 -> 副线圈 (secondary coil) 感应出交变电压 (voltage)；升压 (step-up) 变压器 1:50（副线圈多），降压 (step-down) 变压器 50:1。输送同样的功率 (power) P = U·I，电压升高 50 倍，电流就降到 1/50；同种导线 (wire) 里电子 (electron) 密度相同，电流大表示电子跑得快，所以低压线电子流量是高压线的 50 倍。输电线 (transmission line) 平均损失 (line loss) P损 = I²R，降到 1/50² = 1/2500（本题平均 8 kW -> 3.2 W），低压线因此红热；瞬时发热 (Joule heating) 随正弦 (sine) 电流的平方周期性脉动。为了看清楚，画面里电子速度做了压缩（实际相差 50 倍）；线圈 (coil) 圈数是示意；损耗读数与曲线用有效值 (root-mean-square / effective value)（平均值）。",
    canvas_hint: "Shift/右键拖拽旋转视角 · 滚轮缩放 · 双击复位",
};

const PARAM_HALF_PERIOD: &str = "half_period";
const HALF_PERIOD_DEFAULT: f64 = 5.0;
const HALF_PERIOD_MIN: f64 = 2.0;
const HALF_PERIOD_MAX: f64 = 20.0;

// Transmission physics: 22 kW sent through the same 0.8 Ω line either directly
// at 220 V or stepped up to 11 kV and stepped back down to 220 V at the load.
const POWER_W: f32 = 22_000.0;
const U_GEN_V: f32 = 220.0;
const U_HIGH_V: f32 = 11_000.0;
const TURNS_RATIO: f32 = U_HIGH_V / U_GEN_V;
const LINE_R_OHM: f32 = 0.8;
const I_LOW_A: f32 = POWER_W / U_GEN_V;
const I_HIGH_A: f32 = POWER_W / U_HIGH_V;
const LOSS_LOW_W: f32 = I_LOW_A * I_LOW_A * LINE_R_OHM;
const LOSS_HIGH_W: f32 = I_HIGH_A * I_HIGH_A * LINE_R_OHM;
const LOAD_LOW_V: f32 = U_GEN_V - I_LOW_A * LINE_R_OHM;
const LOAD_HIGH_V_SIDE: f32 = U_HIGH_V - I_HIGH_A * LINE_R_OHM;
const LOAD_HIGH_V: f32 = LOAD_HIGH_V_SIDE / TURNS_RATIO;
const BRIGHTNESS_LOW: f32 = (LOAD_LOW_V / U_GEN_V) * (LOAD_LOW_V / U_GEN_V);
const BRIGHTNESS_HIGH: f32 = (LOAD_HIGH_V / U_GEN_V) * (LOAD_HIGH_V / U_GEN_V);
const LOW_LOSS_PCT: f32 = LOSS_LOW_W / POWER_W * 100.0;
const HIGH_LOSS_PCT: f32 = LOSS_HIGH_W / POWER_W * 100.0;

// Layout: two rows of circuits (x = world x, z = world z, front view).
const LOW_RECT: RectLoop = RectLoop {
    x_min: -34.0,
    x_max: 34.0,
    z_bottom: 35.0,
    z_top: 45.0,
};
const GEN_RECT: RectLoop = RectLoop {
    x_min: -34.0,
    x_max: -26.6,
    z_bottom: 10.0,
    z_top: 20.0,
};
const LINE_RECT: RectLoop = RectLoop {
    x_min: -19.8,
    x_max: 19.8,
    z_bottom: 10.0,
    z_top: 20.0,
};
const LOAD_RECT: RectLoop = RectLoop {
    x_min: 26.6,
    x_max: 34.0,
    z_bottom: 10.0,
    z_top: 20.0,
};

#[derive(Debug, Clone, Copy, PartialEq)]
struct RectLoop {
    x_min: f32,
    x_max: f32,
    z_bottom: f32,
    z_top: f32,
}

impl RectLoop {
    fn width(self) -> f32 {
        self.x_max - self.x_min
    }

    fn height(self) -> f32 {
        self.z_top - self.z_bottom
    }

    fn perimeter(self) -> f32 {
        2.0 * (self.width() + self.height())
    }

    /// Clockwise sample starting at the top-left corner (tangent along +x).
    fn clockwise_sample(self, s: f32) -> PathSample {
        let w = self.width();
        let h = self.height();
        let s = s.rem_euclid(2.0 * (w + h));
        if s < w {
            PathSample {
                u: self.x_min + s,
                v: self.z_top,
                tu: 1.0,
                tv: 0.0,
            }
        } else if s < w + h {
            let t = s - w;
            PathSample {
                u: self.x_max,
                v: self.z_top - t,
                tu: 0.0,
                tv: -1.0,
            }
        } else if s < 2.0 * w + h {
            let t = s - w - h;
            PathSample {
                u: self.x_max - t,
                v: self.z_bottom,
                tu: -1.0,
                tv: 0.0,
            }
        } else {
            let t = s - 2.0 * w - h;
            PathSample {
                u: self.x_min,
                v: self.z_bottom + t,
                tu: 0.0,
                tv: 1.0,
            }
        }
    }
}

/// A point on a wire path with its unit tangent (tu, tv).
#[derive(Debug, Clone, Copy, PartialEq)]
struct PathSample {
    u: f32,
    v: f32,
    tu: f32,
    tv: f32,
}

fn reversed(mut sample: PathSample) -> PathSample {
    sample.tu = -sample.tu;
    sample.tv = -sample.tv;
    sample
}

/// Electron drift direction: counter-clockwise (opposite to conventional
/// clockwise current) at electron path coordinate `t`.
fn electron_sample(rect: RectLoop, t: f32) -> PathSample {
    let len = rect.perimeter();
    reversed(rect.clockwise_sample((len - t).rem_euclid(len)))
}

#[derive(Debug, Clone, Copy)]
struct LoopSpec {
    rect: RectLoop,
    current_a: f32,
}

/// Four separate conduction loops: the direct 220 V loop, the generator side
/// of the step-up transformer, the 11 kV transmission loop, and the load side
/// of the step-down transformer (the transformer core couples the others).
const LOOPS: [LoopSpec; 4] = [
    LoopSpec {
        rect: LOW_RECT,
        current_a: I_LOW_A,
    },
    LoopSpec {
        rect: GEN_RECT,
        current_a: I_LOW_A,
    },
    LoopSpec {
        rect: LINE_RECT,
        current_a: I_HIGH_A,
    },
    LoopSpec {
        rect: LOAD_RECT,
        current_a: I_LOW_A,
    },
];

#[derive(Debug, Clone, Copy)]
struct CoilSpec {
    x: f32,
    turns: u32,
}

/// Stylised winding turns: step-up has few primary / many secondary turns;
/// step-down has many primary / few secondary turns (not to scale).
const COILS: [CoilSpec; 4] = [
    CoilSpec {
        x: GEN_RECT.x_max,
        turns: 4,
    },
    CoilSpec {
        x: LINE_RECT.x_min,
        turns: 10,
    },
    CoilSpec {
        x: LINE_RECT.x_max,
        turns: 10,
    },
    CoilSpec {
        x: LOAD_RECT.x_min,
        turns: 4,
    },
];

const CORE_CENTERS: [f32; 2] = [-23.2, 23.2];
const CORE_HALF_WIDTH: f32 = 1.2;
const CORE_Z_BOTTOM: f32 = 8.3;
const CORE_Z_TOP: f32 = 21.7;
const COIL_RX: f32 = 1.8;

// Display sizes and colours.
const METAL_RADIUS: f32 = 0.95;
const COLOR_METAL: Rgba = Rgba::with_alpha(150, 180, 220, 46);
const COLOR_HOT_WIRE: Rgba = Rgba::with_alpha(255, 120, 70, 175);
const COLOR_HEAT_WAVE: Rgba = Rgba::with_alpha(255, 130, 60, 200);
const COLOR_COIL: Rgba = Rgba::rgb(245, 158, 11);
const COLOR_CORE: Rgba = Rgba::rgb(120, 135, 155);
const ELECTRON_RADIUS: f32 = 0.42;
/// Max transverse offset; two radius-0.42 electrons fit side by side in the wire.
const ELECTRON_SPREAD: f32 = 0.66;
const COLOR_ELECTRON: Rgba = Rgba::rgb(255, 214, 64);
const COLOR_CURRENT_ARROW: Rgba = Rgba::rgb(255, 78, 78);
const COLOR_GLASS: Rgba = Rgba::with_alpha(190, 215, 235, 40);
const COLOR_SYMBOL: Rgba = Rgba::rgb(220, 228, 240);
const COLOR_TITLE: Rgba = Rgba::rgb(241, 245, 249);
const COLOR_SERIES_LOW: Rgba = Rgba::rgb(251, 146, 60);
const COLOR_SERIES_HIGH: Rgba = Rgba::rgb(56, 189, 248);

/// Target spacing between electrons along every wire, Å (density is the same
/// in all wires; only drift speed changes with current).
const ELECTRON_SPACING: f32 = 2.9;
/// Visual drift speed (Å/s) at the 2 A high-voltage line current. The speed
/// scales as (I / I_HIGH)^0.6 (compressed: 100 A shows ~10x, not 50x).
const VISUAL_DRIFT_HIGH: f32 = 2.4;

const HISTORY_SAMPLE_DT: f64 = 0.1;
const HISTORY_MAX_POINTS: usize = 600;

const HOT_LINE_HALF_X: f32 = 20.0;

#[derive(Debug, Clone, Copy, PartialEq)]
struct WireAtom {
    center: Vec3,
    /// 0 = normal cool metal, 1 = hottest part of the low-voltage line.
    heat: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct ElectronSlot {
    off_n: f32,
    off_y: f32,
}

#[derive(Debug, Clone, PartialEq)]
struct LoopState {
    phase: f64,
    slots: Vec<ElectronSlot>,
}

fn electron_count(perimeter: f32) -> usize {
    (perimeter / ELECTRON_SPACING).round().max(1.0) as usize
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

/// Visual electron drift speed in Å/s: faster current means faster electrons
/// (compressed so both the slow 11 kV line and the fast 220 V loops are easy
/// to watch).
fn visual_drift(current_a: f32) -> f32 {
    if !current_a.is_finite() || current_a <= 0.0 {
        return 0.0;
    }
    let ratio = (current_a / I_HIGH_A).max(0.0);
    VISUAL_DRIFT_HIGH * ratio.powf(0.6)
}

fn line_heat(x: f32) -> f32 {
    let t = (x.abs() / HOT_LINE_HALF_X).clamp(0.0, 1.0);
    (1.0 - t * t).max(0.0)
}

fn push_segment_atoms(
    atoms: &mut Vec<WireAtom>,
    from: (f32, f32),
    to: (f32, f32),
    heat: impl Fn(f32) -> f32,
) {
    let dx = to.0 - from.0;
    let dz = to.1 - from.1;
    let len = (dx * dx + dz * dz).sqrt();
    if !len.is_finite() || len <= 0.0 {
        return;
    }
    let stations = (len / 1.7).floor().max(1.0) as usize;
    let tx = dx / len;
    let tz = dz / len;
    let nx = -tz;
    let nz = tx;
    for station in 0..stations {
        let t = (station as f32 + 0.5) * len / stations as f32;
        let u = from.0 + tx * t;
        let v = from.1 + tz * t;
        let h = heat(u);
        for (dn, dy) in [(-0.82, -0.82), (0.82, -0.82), (-0.82, 0.82), (0.82, 0.82)] {
            atoms.push(WireAtom {
                center: Vec3::new(u + nx * dn, dy, v + nz * dn),
                heat: h,
            });
        }
    }
}

fn push_rect_atoms(
    atoms: &mut Vec<WireAtom>,
    rect: RectLoop,
    skip_left: bool,
    skip_right: bool,
    top_heat: impl Fn(f32) -> f32,
) {
    let no_heat = |_x: f32| 0.0;
    push_segment_atoms(
        atoms,
        (rect.x_min, rect.z_top),
        (rect.x_max, rect.z_top),
        top_heat,
    );
    push_segment_atoms(
        atoms,
        (rect.x_max, rect.z_top),
        (rect.x_max, rect.z_bottom),
        no_heat,
    );
    push_segment_atoms(
        atoms,
        (rect.x_max, rect.z_bottom),
        (rect.x_min, rect.z_bottom),
        no_heat,
    );
    push_segment_atoms(
        atoms,
        (rect.x_min, rect.z_bottom),
        (rect.x_min, rect.z_top),
        no_heat,
    );
    if skip_left || skip_right {
        let w = rect.width();
        let h = rect.height();
        let is_coil_leg = |center: Vec3| -> bool {
            let eps = 0.35;
            let on_left = (center.x - rect.x_min).abs() < eps;
            let on_right = (center.x - rect.x_max).abs() < eps;
            let inside_v = center.z > rect.z_bottom - eps && center.z < rect.z_top + eps;
            (skip_left && on_left && inside_v) || (skip_right && on_right && inside_v)
        };
        let _ = (w, h);
        atoms.retain(|atom| !is_coil_leg(atom.center));
    }
}

fn build_wire_atoms() -> Vec<WireAtom> {
    let mut atoms = Vec::new();
    push_rect_atoms(&mut atoms, LOW_RECT, false, false, line_heat);
    push_rect_atoms(&mut atoms, GEN_RECT, false, true, |_| 0.0);
    push_rect_atoms(&mut atoms, LINE_RECT, true, true, |_| 0.0);
    push_rect_atoms(&mut atoms, LOAD_RECT, true, false, |_| 0.0);
    atoms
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

fn emit_ac_source(scene: &mut Scene3D, x: f32, z: f32) {
    let radius = 2.2;
    let segments = 20;
    for i in 0..segments {
        let a0 = i as f32 / segments as f32 * std::f32::consts::TAU;
        let a1 = (i + 1) as f32 / segments as f32 * std::f32::consts::TAU;
        scene.lines.push(Line {
            from: Vec3::new(x + radius * a0.cos(), 0.0, z + radius * a0.sin()),
            to: Vec3::new(x + radius * a1.cos(), 0.0, z + radius * a1.sin()),
            color: COLOR_SYMBOL,
            width: 0.30,
            dashed: false,
        });
    }
    let steps = 12;
    let mut previous: Option<Vec3> = None;
    for step in 0..=steps {
        let u = -1.2 + 2.4 * step as f32 / steps as f32;
        let v = 0.8 * (u / 1.2 * std::f32::consts::PI).sin();
        let point = Vec3::new(x + u, 0.0, z + v);
        if let Some(prev) = previous {
            scene.lines.push(Line {
                from: prev,
                to: point,
                color: COLOR_SYMBOL,
                width: 0.30,
                dashed: false,
            });
        }
        previous = Some(point);
    }
}

fn emit_lamp(scene: &mut Scene3D, x: f32, wire_z: f32, brightness: f32) {
    let brightness = if brightness.is_finite() {
        brightness.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let bulb_z = wire_z + 3.4;
    let glass_radius = 2.2;
    for sign_x in [-0.8_f32, 0.8] {
        scene.lines.push(Line {
            from: Vec3::new(x + sign_x, 0.0, wire_z),
            to: Vec3::new(x + sign_x, 0.0, bulb_z - glass_radius + 0.2),
            color: COLOR_SYMBOL,
            width: 0.28,
            dashed: false,
        });
    }
    let bulb = Vec3::new(x, 0.0, bulb_z);
    scene.spheres.push(Sphere {
        center: bulb,
        radius: glass_radius * 1.12 + 0.55 * brightness,
        color: Rgba::with_alpha(255, 205, 90, (18.0 + 62.0 * brightness) as u8),
    });
    scene.spheres.push(Sphere {
        center: bulb,
        radius: glass_radius,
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

fn emit_core(scene: &mut Scene3D, center_x: f32) {
    let x0 = center_x - CORE_HALF_WIDTH;
    let x1 = center_x + CORE_HALF_WIDTH;
    let corners = [
        (x0, CORE_Z_BOTTOM),
        (x0, CORE_Z_TOP),
        (x1, CORE_Z_TOP),
        (x1, CORE_Z_BOTTOM),
    ];
    for i in 0..4 {
        let a = corners[i];
        let b = corners[(i + 1) % 4];
        scene.lines.push(Line {
            from: Vec3::new(a.0, 0.0, a.1),
            to: Vec3::new(b.0, 0.0, b.1),
            color: COLOR_CORE,
            width: 1.1,
            dashed: false,
        });
    }
}

fn emit_coil(scene: &mut Scene3D, coil: CoilSpec) {
    let turns = coil.turns.max(1);
    let span = LINE_RECT.z_top - LINE_RECT.z_bottom;
    let pitch = span / turns as f32;
    let rz = pitch * 0.62;
    let segments = 16;
    for turn in 0..turns {
        let zc = LINE_RECT.z_bottom + (turn as f32 + 0.5) * pitch;
        let mut previous: Option<Vec3> = None;
        for step in 0..=segments {
            let angle = step as f32 / segments as f32 * std::f32::consts::TAU;
            let point = Vec3::new(coil.x + COIL_RX * angle.cos(), 0.0, zc + rz * angle.sin());
            if let Some(prev) = previous {
                scene.lines.push(Line {
                    from: prev,
                    to: point,
                    color: COLOR_COIL,
                    width: 0.50,
                    dashed: false,
                });
            }
            previous = Some(point);
        }
    }
}

fn emit_heat_waves(scene: &mut Scene3D, time: f64, pulse: f32) {
    let t = time as f32;
    let pulse = if pulse.is_finite() {
        pulse.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let waves = 5;
    let samples = 8;
    let alpha = (95.0 + 130.0 * pulse).round().clamp(0.0, 255.0) as u8;
    let color = Rgba::with_alpha(
        COLOR_HEAT_WAVE.r,
        COLOR_HEAT_WAVE.g,
        COLOR_HEAT_WAVE.b,
        alpha,
    );
    for w in 0..waves {
        let x0 = -16.0 + w as f32 * 8.0;
        let mut previous: Option<Vec3> = None;
        for k in 0..=samples {
            let f = k as f32 / samples as f32;
            let z = 46.4 + f * (2.6 + 1.2 * pulse);
            let phase = t * 2.8 + w as f32 * 0.7 + f * 6.5;
            let x = x0 + 0.85 * phase.sin() * (0.4 + 0.6 * f) * (0.65 + 0.35 * pulse);
            let point = Vec3::new(x, 0.0, z);
            if let Some(prev) = previous {
                scene.lines.push(Line {
                    from: prev,
                    to: point,
                    color,
                    width: 0.32,
                    dashed: false,
                });
            }
            previous = Some(point);
        }
    }
}

fn push_arrow(
    scene: &mut Scene3D,
    center: (f32, f32),
    direction: (f32, f32),
    length: f32,
    color: Rgba,
    width: f32,
) {
    let (dx, dz) = direction;
    let (cx, cz) = center;
    let start = (cx - dx * length * 0.5, cz - dz * length * 0.5);
    let tip = (cx + dx * length * 0.5, cz + dz * length * 0.5);
    let back = (tip.0 - dx * length * 0.42, tip.1 - dz * length * 0.42);
    let side = (-dz * length * 0.26, dx * length * 0.26);
    let segments = [
        (start, tip),
        (tip, (back.0 + side.0, back.1 + side.1)),
        (tip, (back.0 - side.0, back.1 - side.1)),
    ];
    for (a, b) in segments {
        scene.lines.push(Line {
            from: Vec3::new(a.0, 0.0, a.1),
            to: Vec3::new(b.0, 0.0, b.1),
            color,
            width,
            dashed: false,
        });
    }
}

/// Red arrows along the two transmission lines showing the conventional
/// current direction; they flip over when the AC sign reverses.
fn emit_current_arrows(scene: &mut Scene3D, sine: f32) {
    let sine = if sine.is_finite() { sine } else { 0.0 };
    let magnitude = sine.abs().min(1.0);
    if magnitude <= 0.02 {
        return;
    }
    let sign = if sine >= 0.0 { 1.0 } else { -1.0 };
    let length = 1.3 + 2.0 * magnitude;
    let alpha = (120.0 + 120.0 * magnitude).round().clamp(0.0, 255.0) as u8;
    let color = Rgba::with_alpha(
        COLOR_CURRENT_ARROW.r,
        COLOR_CURRENT_ARROW.g,
        COLOR_CURRENT_ARROW.b,
        alpha,
    );
    let width = 0.30;
    // Low-voltage top row: top wire arrows (inside, below the hot line) and
    // bottom wire arrows (below the wire). Clockwise conventional current on
    // this loop means +x on the top wire and -x on the bottom wire.
    for x in [-24.0_f32, -15.0, -6.0, 3.0, 12.0, 21.0] {
        push_arrow(
            scene,
            (x, LOW_RECT.z_top - 2.3),
            (sign, 0.0),
            length,
            color,
            width,
        );
    }
    for x in [-22.0_f32, -9.0, 4.0, 17.0] {
        push_arrow(
            scene,
            (x, LOW_RECT.z_bottom - 2.1),
            (-sign, 0.0),
            length,
            color,
            width,
        );
    }
    // 11 kV transmission loop: same clockwise convention.
    for x in [-11.0_f32, 0.0, 11.0] {
        push_arrow(
            scene,
            (x, LINE_RECT.z_top + 2.1),
            (sign, 0.0),
            length,
            color,
            width,
        );
        push_arrow(
            scene,
            (x, LINE_RECT.z_bottom - 2.3),
            (-sign, 0.0),
            length,
            color,
            width,
        );
    }
}

/// Transformer and high-voltage transmission simulation.
pub struct TransformerSim {
    params: ParamSet,
    rng: SimRng,
    time: f64,
    phase: f64,
    sample_timer: f64,
    loop_states: [LoopState; 4],
    wire_atoms: Vec<WireAtom>,
    history: VecDeque<[f64; 3]>,
}

impl Default for TransformerSim {
    fn default() -> Self {
        Self::new()
    }
}

impl TransformerSim {
    /// Creates the simulation in its deterministic seed-0 initial state.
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
        let mut sim = Self {
            params,
            rng: SimRng::from_seed(0),
            time: 0.0,
            phase: 0.0,
            sample_timer: 0.0,
            loop_states: std::array::from_fn(|_| LoopState {
                phase: 0.0,
                slots: Vec::new(),
            }),
            wire_atoms: build_wire_atoms(),
            history: VecDeque::new(),
        };
        sim.reset(0);
        sim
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

    fn current_direction_label(&self) -> &'static str {
        let sine = self.ac_sin();
        if sine > 0.02 {
            "正半周 (positive half-cycle)"
        } else if sine < -0.02 {
            "负半周 (negative half-cycle)"
        } else {
            "换向中 (reversing)"
        }
    }

    fn emit_wires(&self, scene: &mut Scene3D, pulse: f32) {
        let pulse = if pulse.is_finite() {
            pulse.clamp(0.0, 1.0)
        } else {
            0.0
        };
        for atom in &self.wire_atoms {
            let heat = atom.heat * pulse;
            let color = lerp_color(COLOR_METAL, COLOR_HOT_WIRE, heat);
            scene.spheres.push(Sphere {
                center: atom.center,
                radius: METAL_RADIUS + 0.18 * heat,
                color,
            });
        }
    }

    fn emit_electrons(&self, scene: &mut Scene3D) {
        for (index, spec) in LOOPS.iter().enumerate() {
            let state = &self.loop_states[index];
            if state.slots.is_empty() {
                continue;
            }
            let len = f64::from(spec.rect.perimeter());
            let spacing = len / state.slots.len() as f64;
            for (slot_index, slot) in state.slots.iter().enumerate() {
                let t = (state.phase + slot_index as f64 * spacing).rem_euclid(len);
                let point = electron_sample(spec.rect, t as f32);
                let nu = -point.tv;
                let nv = point.tu;
                scene.spheres.push(Sphere {
                    center: Vec3::new(
                        point.u + nu * slot.off_n,
                        slot.off_y,
                        point.v + nv * slot.off_n,
                    ),
                    radius: ELECTRON_RADIUS,
                    color: COLOR_ELECTRON,
                });
            }
        }
    }
}

impl Simulation for TransformerSim {
    fn metadata(&self) -> SimMetadata {
        METADATA
    }

    fn initial_view(&self) -> Option<CameraPreset> {
        // Straight-on front view of both transmission rows.
        Some(CameraPreset {
            yaw: 0.0,
            pitch: 0.0,
            distance: 84.0,
            target: Vec3::new(0.0, 0.0, 30.3),
        })
    }

    fn param_set(&self) -> &ParamSet {
        &self.params
    }

    fn param_set_mut(&mut self) -> &mut ParamSet {
        &mut self.params
    }

    fn reset(&mut self, seed: u64) {
        let mut rng = SimRng::from_seed(seed);
        self.time = 0.0;
        self.phase = 0.0;
        self.sample_timer = 0.0;
        self.loop_states = std::array::from_fn(|index| {
            let perimeter = LOOPS[index].rect.perimeter();
            let count = electron_count(perimeter);
            LoopState {
                phase: rng.range(0.0, f64::from(perimeter)),
                slots: make_slots(&mut rng, count),
            }
        });
        self.rng = rng;
        self.history.clear();
        self.history
            .push_back([0.0, f64::from(LOW_LOSS_PCT), f64::from(HIGH_LOSS_PCT)]);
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
        let current_sign = f64::from(self.ac_sin());
        for (index, spec) in LOOPS.iter().enumerate() {
            let speed = f64::from(visual_drift(spec.current_a)) * current_sign;
            let perimeter = f64::from(spec.rect.perimeter());
            let next = (self.loop_states[index].phase + speed * dt).rem_euclid(perimeter);
            self.loop_states[index].phase = if next.is_finite() { next } else { 0.0 };
        }
        if !self.time.is_finite() {
            self.time = 0.0;
        }
        self.sample_timer += dt;
        while self.sample_timer >= HISTORY_SAMPLE_DT {
            self.sample_timer -= HISTORY_SAMPLE_DT;
            self.history
                .push_back([self.time, f64::from(LOW_LOSS_PCT), f64::from(HIGH_LOSS_PCT)]);
            while self.history.len() > HISTORY_MAX_POINTS {
                self.history.pop_front();
            }
        }
    }

    fn output(&self) -> SimOutput {
        let sine = self.ac_sin();
        let pulse = sine * sine;
        let mut scene = Scene3D::default();
        self.emit_wires(&mut scene, 0.55 + 0.45 * pulse);
        self.emit_electrons(&mut scene);
        emit_current_arrows(&mut scene, sine);
        emit_ac_source(&mut scene, -34.0, 40.0);
        emit_ac_source(&mut scene, -34.0, 15.0);
        emit_lamp(&mut scene, 26.0, LOW_RECT.z_bottom, BRIGHTNESS_LOW);
        emit_lamp(&mut scene, 30.3, LOAD_RECT.z_bottom, BRIGHTNESS_HIGH);
        for center in CORE_CENTERS {
            emit_core(&mut scene, center);
        }
        for coil in COILS {
            emit_coil(&mut scene, coil);
        }
        emit_heat_waves(&mut scene, self.time, pulse);

        scene.labels.push(Label {
            at: Vec3::new(0.0, 0.0, 52.0),
            text: "低压输电（220 V 直达） (low-voltage transmission)",
            color: COLOR_TITLE,
            size: 15.0,
        });
        scene.labels.push(Label {
            at: Vec3::new(0.0, 0.0, 30.5),
            text: "高压输电：升压 · 输送 · 降压 (high-voltage transmission: step-up · transmit · step-down)",
            color: COLOR_TITLE,
            size: 15.0,
        });
        scene.labels.push(Label {
            at: Vec3::new(-23.2, 0.0, 26.0),
            text: "升压 (step-up) 1 : 50",
            color: COLOR_COIL,
            size: 13.0,
        });
        scene.labels.push(Label {
            at: Vec3::new(0.0, 0.0, 26.0),
            text: "11 kV 输电线 (transmission line)",
            color: COLOR_SYMBOL,
            size: 13.0,
        });
        scene.labels.push(Label {
            at: Vec3::new(23.2, 0.0, 26.0),
            text: "降压 (step-down) 50 : 1",
            color: COLOR_COIL,
            size: 13.0,
        });

        let chart = Chart {
            title: "输电线损耗占输送功率的比例 (line loss as a share of transmitted power)"
                .to_owned(),
            x_label: "时间 (s)".to_owned(),
            y_label: "损耗 (%)".to_owned(),
            series: vec![
                Series {
                    name: "低压输电 (low-voltage transmission)".to_owned(),
                    color: COLOR_SERIES_LOW,
                    points: self.history.iter().map(|s| [s[0], s[1]]).collect(),
                    dashed: false,
                },
                Series {
                    name: "高压输电 (high-voltage transmission)".to_owned(),
                    color: COLOR_SERIES_HIGH,
                    points: self.history.iter().map(|s| [s[0], s[2]]).collect(),
                    dashed: false,
                },
            ],
            reference_lines: Vec::new(),
            y_range: Some((0.0, 45.0)),
        };

        let readouts = vec![
            Readout {
                label: "输电线电流 (transmission-line current)".to_owned(),
                value: format!("低压 {I_LOW_A:.0} A / 高压 {I_HIGH_A:.0} A"),
            },
            Readout {
                label: "电流方向 (current direction)".to_owned(),
                value: self.current_direction_label().to_owned(),
            },
            Readout {
                label: "电子密度 (electron density)".to_owned(),
                value: "相同（同种导线 wire）".to_owned(),
            },
            Readout {
                label: "电子流速 (electron flow speed)".to_owned(),
                value: format!("低压快 {:.0} 倍", I_LOW_A / I_HIGH_A),
            },
            Readout {
                label: "低压线损 (low-voltage line loss)".to_owned(),
                value: format!("{:.1} kW（{:.0}%）", LOSS_LOW_W / 1000.0, LOW_LOSS_PCT),
            },
            Readout {
                label: "高压线损 (high-voltage line loss)".to_owned(),
                value: format!("{:.1} W（约 {:.2}%）", LOSS_HIGH_W, HIGH_LOSS_PCT),
            },
            Readout {
                label: "负载灯亮度 (load lamp brightness)".to_owned(),
                value: format!(
                    "低压 {:.0}% / 高压 {:.0}%",
                    BRIGHTNESS_LOW * 100.0,
                    BRIGHTNESS_HIGH * 100.0
                ),
            },
            Readout {
                label: "变压器匝数比 (transformer turns ratio)".to_owned(),
                value: format!("1 : {:.0} / {:.0} : 1", TURNS_RATIO, TURNS_RATIO),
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

    fn make_sim(seed: u64) -> TransformerSim {
        let mut sim = TransformerSim::new();
        sim.reset(seed);
        sim
    }

    fn run(sim: &mut TransformerSim, seconds: f64) {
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
    fn initial_state_reports_transmission_differences() {
        let sim = make_sim(42);
        assert_eq!(sim.metadata().id, "transformer");
        assert_eq!(sim.metadata().subject, Subject::Physics);
        assert_eq!(sim.metadata().branch, "电学 (Electricity)");
        assert_eq!(sim.param_set().get(PARAM_HALF_PERIOD), Some(5.0));
        let output = sim.output();
        assert!(output.inset.is_none());
        assert_eq!(output.readouts.len(), 8);
        assert_eq!(
            readout(&output, "输电线电流 (transmission-line current)"),
            "低压 100 A / 高压 2 A"
        );
        assert_eq!(
            readout(&output, "电流方向 (current direction)"),
            "换向中 (reversing)"
        );
        assert_eq!(
            readout(&output, "电子密度 (electron density)"),
            "相同（同种导线 wire）"
        );
        assert_eq!(
            readout(&output, "电子流速 (electron flow speed)"),
            "低压快 50 倍"
        );
        assert_eq!(
            readout(&output, "低压线损 (low-voltage line loss)"),
            "8.0 kW（36%）"
        );
        assert_eq!(
            readout(&output, "高压线损 (high-voltage line loss)"),
            "3.2 W（约 0.01%）"
        );
        assert_eq!(
            readout(&output, "负载灯亮度 (load lamp brightness)"),
            "低压 40% / 高压 100%"
        );
        assert_eq!(
            readout(&output, "变压器匝数比 (transformer turns ratio)"),
            "1 : 50 / 50 : 1"
        );
        // Two row titles + two transformer labels + line label.
        assert_eq!(output.scene.labels.len(), 5);
        let chart = output.chart.as_ref().expect("chart");
        assert_eq!(chart.series.len(), 2);
        assert_eq!(chart.y_range, Some((0.0, 45.0)));
        let low_point = chart.series[0].points[0][1];
        let high_point = chart.series[1].points[0][1];
        assert!((low_point - f64::from(LOW_LOSS_PCT)).abs() < 1e-6);
        assert!((high_point - f64::from(HIGH_LOSS_PCT)).abs() < 1e-9);
        assert!((low_point / high_point - 2500.0).abs() < 1.0);
    }

    #[test]
    fn physics_matches_transformer_and_line_loss_formulas() {
        // Same 22 kW in both rows.
        assert!((I_LOW_A - 100.0).abs() < 1e-4);
        assert!((I_HIGH_A - 2.0).abs() < 1e-4);
        assert!((TURNS_RATIO - 50.0).abs() < 1e-4);
        assert!((POWER_W - U_GEN_V * I_LOW_A).abs() < 1e-2);
        assert!((POWER_W - U_HIGH_V * I_HIGH_A).abs() < 1e-2);
        // Line loss = I^2 R, and raising voltage 50x cuts loss by 50^2 = 2500x.
        assert!((LOSS_LOW_W - 8000.0).abs() < 1e-2);
        assert!((LOSS_HIGH_W - 3.2).abs() < 1e-4);
        assert!((LOSS_LOW_W / LOSS_HIGH_W - TURNS_RATIO * TURNS_RATIO).abs() < 1e-2);
        // Load voltages and lamp brightness (relative to a 220 V nominal lamp).
        assert!((LOAD_LOW_V - 140.0).abs() < 1e-4);
        assert!((LOAD_LOW_V / U_GEN_V - 0.636_363_6).abs() < 1e-4);
        assert!((BRIGHTNESS_LOW - 0.404_958_7).abs() < 1e-4);
        const { assert!(LOAD_HIGH_V > 219.9 && LOAD_HIGH_V < 220.0) };
        const { assert!(BRIGHTNESS_HIGH > 0.999) };
        const { assert!(BRIGHTNESS_HIGH > 2.0 * BRIGHTNESS_LOW) };
        // Heat is concentrated only on the low-voltage line's central section.
        assert!(line_heat(0.0) > 0.99);
        assert!(line_heat(HOT_LINE_HALF_X) < 1e-6);
        assert!(line_heat(-HOT_LINE_HALF_X * 0.5) > 0.7);
    }

    #[test]
    fn electron_loops_and_speed_differences_are_consistent() {
        let mut sim = make_sim(7);
        // Four separate loops; only the 11 kV line loop carries 2 A.
        assert_eq!(LOOPS.len(), 4);
        assert_eq!(LOOPS[0].current_a, I_LOW_A);
        assert_eq!(LOOPS[1].current_a, I_LOW_A);
        assert_eq!(LOOPS[2].current_a, I_HIGH_A);
        assert_eq!(LOOPS[3].current_a, I_LOW_A);
        // Transformer coils sit exactly on the shared-loop vertical legs.
        assert_eq!(COILS[0].x, GEN_RECT.x_max);
        assert_eq!(COILS[1].x, LINE_RECT.x_min);
        assert_eq!(COILS[2].x, LINE_RECT.x_max);
        assert_eq!(COILS[3].x, LOAD_RECT.x_min);
        assert!(COILS[0].turns < COILS[1].turns);
        assert!(COILS[2].turns > COILS[3].turns);
        // Visual electron speed: 100 A is much faster than 2 A (compressed).
        let low_speed = visual_drift(I_LOW_A);
        let high_speed = visual_drift(I_HIGH_A);
        assert!((high_speed - VISUAL_DRIFT_HIGH).abs() < 1e-4);
        assert!(low_speed > 8.0 * high_speed);
        assert!(low_speed < 50.0 * high_speed);
        assert!(visual_drift(-1.0) == 0.0);
        assert!(visual_drift(f32::NAN) == 0.0);
        // Electron density (spacing) is the same in every loop.
        let spacing_per_loop: Vec<f64> = LOOPS
            .iter()
            .enumerate()
            .map(|(i, spec)| {
                f64::from(spec.rect.perimeter()) / sim.loop_states[i].slots.len() as f64
            })
            .collect();
        for spacing in &spacing_per_loop {
            assert!(
                (spacing - spacing_per_loop[0]).abs() < 0.3,
                "uneven spacing: {spacing_per_loop:?}"
            );
        }
        // Rect loops are closed and have unit tangents.
        for spec in LOOPS {
            let perimeter = spec.rect.perimeter();
            let start = electron_sample(spec.rect, 0.0);
            let end = electron_sample(spec.rect, perimeter - 1e-3);
            assert!((start.u - end.u).abs() < 0.02 && (start.v - end.v).abs() < 0.02);
            for step in 0..=100 {
                let point = spec.rect.clockwise_sample(perimeter * step as f32 / 100.0);
                assert!((point.tu * point.tu + point.tv * point.tv - 1.0).abs() < 1e-4);
            }
        }
        // At the positive AC peak (sin = +1) every loop advances at its
        // visual speed in the forward electron direction.
        sim.phase = std::f64::consts::FRAC_PI_2;
        let before: Vec<f64> = sim.loop_states.iter().map(|s| s.phase).collect();
        sim.step(FIXED_DT);
        let expected_sign = ((std::f64::consts::FRAC_PI_2
            + std::f64::consts::PI / HALF_PERIOD_DEFAULT * FIXED_DT)
            .sin()) as f32;
        for (index, spec) in LOOPS.iter().enumerate() {
            let delta = sim.loop_states[index].phase - before[index];
            let expected = f64::from(visual_drift(spec.current_a) * expected_sign) * FIXED_DT;
            assert!((delta - expected).abs() < 1e-6, "loop {index}");
            assert!(delta > 0.0);
        }
        assert!(
            (sim.loop_states[0].phase - before[0]) > 8.0 * (sim.loop_states[2].phase - before[2])
        );
        // At the negative half-cycle every loop moves backwards.
        sim.phase = 3.0 * std::f64::consts::FRAC_PI_2;
        let before: Vec<f64> = sim.loop_states.iter().map(|s| s.phase).collect();
        sim.step(FIXED_DT);
        for (index, _) in LOOPS.iter().enumerate() {
            let delta = sim.loop_states[index].phase - before[index];
            assert!(delta < 0.0, "loop {index} should reverse: {delta}");
        }
        assert!(
            (sim.loop_states[0].phase - before[0]).abs()
                > 8.0 * (sim.loop_states[2].phase - before[2]).abs()
        );
    }

    #[test]
    fn ac_reverses_current_and_arrows() {
        let mut sim = make_sim(5);
        assert_eq!(
            readout(&sim.output(), "电流方向 (current direction)"),
            "换向中 (reversing)"
        );
        run(&mut sim, 2.5); // positive peak (sin = +1)
        let positive = sim.output();
        assert_eq!(
            readout(&positive, "电流方向 (current direction)"),
            "正半周 (positive half-cycle)"
        );
        let arrow_sum = |scene: &Scene3D| -> (usize, f32) {
            let mut count = 0;
            let mut sum_x = 0.0_f32;
            for line in &scene.lines {
                if line.color.r == COLOR_CURRENT_ARROW.r
                    && line.color.g == COLOR_CURRENT_ARROW.g
                    && line.color.b == COLOR_CURRENT_ARROW.b
                {
                    count += 1;
                    sum_x += line.to.x - line.from.x;
                }
            }
            (count, sum_x)
        };
        let (pos_count, pos_sum) = arrow_sum(&positive.scene);
        assert!(pos_count > 0, "arrows visible at positive peak");
        assert!(pos_sum > 0.0, "positive arrows should point right overall");

        let before = sim.loop_states[0].phase;
        sim.step(FIXED_DT);
        assert!(sim.loop_states[0].phase - before > 0.0);

        // Zero crossing at t = 5 s: arrows disappear, electrons pause.
        run(&mut sim, 2.5 - FIXED_DT);
        let zero = sim.output();
        assert_eq!(
            readout(&zero, "电流方向 (current direction)"),
            "换向中 (reversing)"
        );
        let (zero_count, _) = arrow_sum(&zero.scene);
        assert_eq!(zero_count, 0, "arrows hidden near zero current");

        // Negative peak at t = 7.5 s: arrows and electrons reverse.
        run(&mut sim, 2.5);
        let negative = sim.output();
        assert_eq!(
            readout(&negative, "电流方向 (current direction)"),
            "负半周 (negative half-cycle)"
        );
        let (neg_count, neg_sum) = arrow_sum(&negative.scene);
        assert!(neg_count > 0, "arrows visible at negative peak");
        assert!(pos_sum * neg_sum < 0.0, "arrow direction should flip");
        let before = sim.loop_states[0].phase;
        sim.step(FIXED_DT);
        assert!(sim.loop_states[0].phase - before < 0.0);

        // The half-period parameter is clamped like other parameters.
        sim.param_set_mut()
            .set(PARAM_HALF_PERIOD, 1_000.0)
            .expect("clamped");
        assert_eq!(sim.param_set().get(PARAM_HALF_PERIOD), Some(20.0));
        sim.param_set_mut()
            .set(PARAM_HALF_PERIOD, 0.1)
            .expect("clamped");
        assert_eq!(sim.param_set().get(PARAM_HALF_PERIOD), Some(2.0));
    }

    #[test]
    fn simulation_is_deterministic_and_reset_restores_start() {
        let mut a = make_sim(1234);
        let mut b = make_sim(1234);
        let mut c = make_sim(4321);
        run(&mut a, 8.0);
        run(&mut b, 8.0);
        run(&mut c, 8.0);
        assert_eq!(a.loop_states, b.loop_states);
        assert_eq!(a.output(), b.output());
        assert_ne!(a.loop_states, c.loop_states);

        let before_reset = a.output();
        a.reset(1234);
        let fresh = make_sim(1234);
        assert_eq!(a.output(), fresh.output());
        assert_eq!(a.loop_states, fresh.loop_states);
        assert_ne!(a.output(), before_reset);
    }

    #[test]
    fn long_run_stays_finite_and_in_range() {
        let mut sim = make_sim(99);
        for _ in 0..4000 {
            sim.step(FIXED_DT);
        }
        assert!(sim.time.is_finite());
        for (index, spec) in LOOPS.iter().enumerate() {
            let phase = sim.loop_states[index].phase;
            assert!(phase.is_finite());
            assert!(phase >= 0.0 && phase < f64::from(spec.rect.perimeter()));
        }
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
        // Heat waves and electrons animate over time.
        sim.step(FIXED_DT);
        assert_ne!(sim.output().scene, output.scene);
    }
}
