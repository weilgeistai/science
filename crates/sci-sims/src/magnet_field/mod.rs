//! Magnet field: bar magnets, magnetic field lines and compass needles.
//!
//! Two bar magnets (default) show unlike poles attracting or, after flipping
//! the right magnet, like poles repelling and pushing it away. One-magnet mode
//! shows a single bar magnet with its field lines looping from N back to S,
//! including horizontal loops for a 3D feel.
//!
//! The model (mode, flip, slide animation, magnetic charges, field-line
//! tracing, readouts) lives here; the 3D scene is in `scene.rs` and the
//! pole-interaction close-up in `inset.rs`.

mod inset;
mod scene;

use crate::SimDescriptor;
use sci_core::{
    ActionSpec, CameraPreset, ParamSet, ParamSpec, Readout, Scene3D, SimError, SimMetadata,
    SimOutput, Simulation, Subject, Vec3,
};

pub(crate) const METADATA: SimMetadata = SimMetadata {
    id: "magnet_field",
    title: "磁铁与磁场 (Magnets and Magnetic Field)",
    subject: Subject::Physics,
    branch: "磁学 (Magnetism)",
    tags: &[
        "磁铁 (magnet)",
        "磁极 (magnetic pole)",
        "磁场 (magnetic field)",
        "磁感线 (field lines)",
    ],
    summary: "两块条形磁铁（N 极红、S 极蓝）：默认异名磁极相对，相互吸引，磁感线从 N 极连到 S 极；翻转右边磁铁的磁极变成同名磁极相对，相互排斥、右磁铁被推远，磁感线在两极之间弯开变稀。切换到「一块磁铁」看磁感线从 N 极出发绕回 S 极，小磁针始终沿磁场方向排列。",
    hint: "点「一块磁铁 (one magnet) / 两块磁铁 (two magnets)」切换演示；两块磁铁时点「翻转右磁极 (flip poles)」让右磁铁同名磁极相对，看它被排斥推远、磁感线向两侧弯开，再点「恢复磁极 (restore poles)」恢复相吸。拖动「两块磁铁间距 (gap)」滑块改变两块磁铁的间距，看磁感线和小磁针随磁场实时变化；小磁针的红色 N 极指向该点磁场方向（磁感线的切线方向）。",
    note: "小知识：磁体上磁性最强的两个部位叫磁极 (magnetic pole)：指北的叫 N 极（北极），指南的叫 S 极（南极）；同名磁极相互排斥，异名磁极相互吸引。磁极之间的相互作用是通过磁场 (magnetic field) 发生的：磁场是真实存在的物质，我们常用磁感线 (field line) 形象地描述它——磁体外部磁感线从 N 极出发回到 S 极，磁感线上某点的切线方向就是该点磁场的方向，也是小磁针静止时 N 极所指的方向；磁感线越密的地方磁场越强。任何磁体的磁极总是成对出现，把磁铁分成两半后每一半仍然有 N 极和 S 极。地球本身也是一个大磁体，地磁的 S 极在地理北极附近，所以小磁针的 N 极指北。教学简化：本模拟把每块条形磁铁近似为一对磁荷（N 极正、S 极负）的静磁模型，用 B = Σ q (p − r) / |p − r|³ 计算磁场方向和强弱，并逐步追踪画出磁感线；磁感线是为了方便理解磁场而画出的示意图，并不是真实存在的线；小磁针和磁铁的大小、磁感线的疏密都做了夸张处理，也未考虑地磁场和铁磁材料的磁滞。",
    canvas_hint: "点「一块磁铁 / 两块磁铁 / 翻转右磁极」按钮切换 · 拖动「两块磁铁间距 (gap)」滑块改间距 · Shift/右键拖拽旋转视角 · 滚轮缩放 · 双击复位",
};

/// Catalog entry for the magnet field simulation.
pub fn descriptor() -> SimDescriptor {
    SimDescriptor {
        metadata: METADATA,
        factory: || Box::new(MagnetFieldSim::new()),
    }
}

// ---- Actions ----
const ACTION_MODE_SINGLE: &str = "mode_single";
const ACTION_MODE_PAIR: &str = "mode_pair";
const ACTION_FLIP_RIGHT: &str = "flip_right";

const ACTION_MODE_SINGLE_SPEC: ActionSpec = ActionSpec {
    id: ACTION_MODE_SINGLE,
    label: "一块磁铁 (one magnet)",
    description: "切换到一块条形磁铁：看磁感线从 N 极出发绕回 S 极（含水平面环线）",
};

const ACTION_MODE_PAIR_SPEC: ActionSpec = ActionSpec {
    id: ACTION_MODE_PAIR,
    label: "两块磁铁 (two magnets)",
    description: "切换到两块条形磁铁：左磁铁固定，右磁铁可翻转磁极，看异名磁极相吸、同名磁极相斥",
};

const ACTION_FLIP_NORMAL: ActionSpec = ActionSpec {
    id: ACTION_FLIP_RIGHT,
    label: "翻转右磁极 (flip poles)",
    description: "翻转右磁铁的磁极（左半变 N 红、右半变 S 蓝）：同名磁极相对，两块磁铁相互排斥并被推远",
};

const ACTION_FLIP_RESTORE: ActionSpec = ActionSpec {
    id: ACTION_FLIP_RIGHT,
    label: "恢复磁极 (restore poles)",
    description: "把右磁铁恢复到原来的磁极（左半变 S 蓝、右半变 N 红）：异名磁极相对，两块磁铁相互吸引",
};

const ACTIONS_NORMAL: [ActionSpec; 3] = [
    ACTION_MODE_SINGLE_SPEC,
    ACTION_MODE_PAIR_SPEC,
    ACTION_FLIP_NORMAL,
];
const ACTIONS_FLIPPED: [ActionSpec; 3] = [
    ACTION_MODE_SINGLE_SPEC,
    ACTION_MODE_PAIR_SPEC,
    ACTION_FLIP_RESTORE,
];

// ---- Parameter ----
const PARAM_GAP: &str = "gap";
pub(crate) const GAP_MIN: f64 = 2.0;
pub(crate) const GAP_MAX: f64 = 5.0;
pub(crate) const GAP_DEFAULT: f64 = 3.0;
const GAP_STEP: f64 = 0.5;

// ---- Magnet geometry (world units; x right, y depth, z up) ----
/// Full length of a bar magnet along x.
pub(crate) const MAGNET_LENGTH: f64 = 4.0;
/// Half length of a bar magnet along x.
pub(crate) const MAGNET_HALF_LENGTH: f64 = 2.0;
/// Depth of a bar magnet along y.
pub(crate) const MAGNET_DEPTH: f64 = 1.4;
/// Half depth of a bar magnet along y.
pub(crate) const MAGNET_HALF_DEPTH: f64 = 0.7;
/// Height of a bar magnet along z (it rests on the ground z = 0).
pub(crate) const MAGNET_HEIGHT: f64 = 1.6;
/// z coordinate of the magnet mid-height and of the magnetic charges.
pub(crate) const MAGNET_MID_Z: f64 = 0.8;
/// Left end of the fixed left magnet in pair mode.
pub(crate) const LEFT_MAGNET_X: f64 = -6.0;
/// Left end of the single magnet in one-magnet mode (centred on x = 0).
const SINGLE_MAGNET_X: f64 = -2.0;
/// Magnitude of each magnetic charge (arbitrary illustrative units).
const CHARGE_Q: f64 = 1.0;
/// Extra spacing at full slide (world units).
pub(crate) const SLIDE_DISTANCE: f64 = 1.5;
/// How fast the normalized slide progress approaches its target (per second).
pub(crate) const SLIDE_SPEED: f64 = 3.0;

// ---- Field-line tracing ----
pub(crate) const FIELD_STEP: f64 = 0.25;
pub(crate) const FIELD_MAX_STEPS: usize = 80;
pub(crate) const FIELD_X_BOUND: f64 = 14.0;
pub(crate) const FIELD_Z_BOUND: f64 = 9.0;
pub(crate) const SEEDS_PER_MAGNET: usize = 10;
const SEED_RADIUS: f64 = 0.8;
const SEED_RADIUS_STEP: f64 = 0.05;
const SEED_MARGIN: f64 = 0.12;
const SEED_PUSH_LIMIT: usize = 80;
const FIELD_EPS: f64 = 1e-12;

/// Horizontal xy-plane loops drawn only for the single magnet.
const HORIZONTAL_SEED_RADIUS: f64 = 1.5;
const HORIZONTAL_ANGLES_DEG: [f64; 6] = [50.0, 90.0, 130.0, -50.0, -90.0, -130.0];

/// Flux dots moving along each traced line.
pub(crate) const VERTICAL_DOTS_PER_LINE: usize = 3;
pub(crate) const HORIZONTAL_DOTS_PER_LINE: usize = 2;
/// Speed of the flux dots along a field line (world units per second).
pub(crate) const DOT_SPEED: f64 = 2.4;

// ---- Readout labels and pinned copy ----
pub(crate) const LABEL_POLES: &str = "磁极 (poles)";
pub(crate) const LABEL_INTERACTION: &str = "相互作用 (interaction)";
pub(crate) const LABEL_FIELD_LINES: &str = "磁感线 (field lines)";
pub(crate) const LABEL_COMPASS: &str = "小磁针 (compass)";
pub(crate) const LABEL_MAGNETIC_FIELD: &str = "磁场 (magnetic field)";

const POLES_SINGLE: &str = "一块磁铁：左边 S 极 · 右边 N 极";
const POLES_PAIR_ATTRACT: &str = "左磁铁：左 S 右 N ｜ 右磁铁：左 S 右 N（相对的是 N 与 S）";
const POLES_PAIR_REPEL: &str = "左磁铁：左 S 右 N ｜ 右磁铁：左 N 右 S（相对的是 N 与 N）";

pub(crate) const STATUS_SINGLE: &str = "一块条形磁铁 (bar magnet)";
pub(crate) const STATUS_ATTRACT: &str = "异名磁极相吸 (unlike poles attract)";
pub(crate) const STATUS_REPEL: &str = "同名磁极相斥 (like poles repel)";

const INTERACTION_SINGLE: &str = "磁极总是成对出现：N 极和 S 极 (poles come in pairs)";
const LINES_SINGLE: &str = "磁体外部：磁感线从 N 极出发，回到 S 极；越密处磁场越强";
const LINES_ATTRACT: &str = "两磁铁之间：磁感线从 N 极连到 S 极，中间最密";
const LINES_REPEL: &str = "两磁铁之间：磁感线相互推开、变稀，同名磁极相斥";
const COMPASS_TEXT: &str = "小磁针的 N 极指向该点的磁场方向（磁感线的切线方向）";
const MAGNETIC_FIELD_TEXT: &str = "磁极间的相互作用是通过磁场发生的——磁场是真实存在的物质";

/// Which demonstration is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    /// Two bar magnets: the left one is fixed, the right one can be flipped.
    #[default]
    Pair,
    /// One bar magnet centred on x = 0.
    Single,
}

impl Mode {
    /// Action id of the button that selects this mode.
    pub const fn action_id(self) -> &'static str {
        match self {
            Mode::Single => ACTION_MODE_SINGLE,
            Mode::Pair => ACTION_MODE_PAIR,
        }
    }

    fn from_action_id(id: &str) -> Option<Self> {
        if id == ACTION_MODE_SINGLE {
            Some(Mode::Single)
        } else if id == ACTION_MODE_PAIR {
            Some(Mode::Pair)
        } else {
            None
        }
    }
}

/// A bar magnet along x resting on the ground (z 0..1.6, y ±0.7).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Magnet {
    /// World x of the left end face.
    pub(crate) x_left: f64,
    /// True when the left half is the N pole (red); false when N is right.
    pub(crate) n_left: bool,
}

impl Magnet {
    pub(crate) fn x_right(&self) -> f64 {
        self.x_left + MAGNET_LENGTH
    }

    pub(crate) fn center_x(&self) -> f64 {
        self.x_left + MAGNET_HALF_LENGTH
    }

    /// World x of the left-half centre (one magnetic charge sits here).
    pub(crate) fn left_half_center_x(&self) -> f64 {
        self.x_left + 1.0
    }

    /// World x of the right-half centre (one magnetic charge sits here).
    pub(crate) fn right_half_center_x(&self) -> f64 {
        self.x_left + 3.0
    }

    /// Centre of the N half in world space.
    pub(crate) fn n_center(&self) -> [f64; 3] {
        let x = if self.n_left {
            self.left_half_center_x()
        } else {
            self.right_half_center_x()
        };
        [x, 0.0, MAGNET_MID_Z]
    }

    /// Outward direction along x from the N half.
    pub(crate) fn n_outward(&self) -> f64 {
        if self.n_left { -1.0 } else { 1.0 }
    }

    /// Both magnetic charges (left half then right half); N is +q, S is −q.
    pub(crate) fn charges(&self) -> [Charge; 2] {
        let q_left = if self.n_left { CHARGE_Q } else { -CHARGE_Q };
        [
            Charge {
                pos: [self.left_half_center_x(), 0.0, MAGNET_MID_Z],
                q: q_left,
            },
            Charge {
                pos: [self.right_half_center_x(), 0.0, MAGNET_MID_Z],
                q: -q_left,
            },
        ]
    }

    /// True when (x, z) lies inside the magnet's vertical xz cross-section.
    pub(crate) fn contains_xz(&self, x: f64, z: f64) -> bool {
        x >= self.x_left && x <= self.x_right() && (0.0..=MAGNET_HEIGHT).contains(&z)
    }

    /// True when (x, y) lies inside the magnet's horizontal xy footprint.
    pub(crate) fn contains_xy(&self, x: f64, y: f64) -> bool {
        x >= self.x_left && x <= self.x_right() && y.abs() <= MAGNET_DEPTH * 0.5
    }

    /// True when x lies in the N half (used to check where a line ends).
    pub(crate) fn half_is_n(&self, x: f64) -> bool {
        let in_left_half = x < self.center_x();
        in_left_half == self.n_left
    }
}

/// A point magnetic charge: N is +q, S is −q.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Charge {
    pub(crate) pos: [f64; 3],
    pub(crate) q: f64,
}

/// One traced field line in a coordinate plane.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct FieldLine2D {
    /// Ordered points from the N seed toward S.
    pub(crate) points: Vec<[f64; 2]>,
    /// Index of the magnet whose N pole seeded this line.
    pub(crate) magnet: usize,
}

/// All charges of the given magnets.
pub(crate) fn charges_for(magnets: &[Magnet]) -> Vec<Charge> {
    magnets.iter().flat_map(|m| m.charges()).collect()
}

/// Magnetic field `B(p) = Σ q_i (p − r_i) / |p − r_i|³` in 3D.
///
/// Degenerate inputs (non-finite point, point on a charge) are skipped and a
/// non-finite sum falls back to zero so callers never see NaN/infinity.
pub(crate) fn field(charges: &[Charge], p: [f64; 3]) -> [f64; 3] {
    if !p.iter().all(|value| value.is_finite()) {
        return [0.0; 3];
    }
    let mut b = [0.0; 3];
    for charge in charges {
        if !charge.q.is_finite() || !charge.pos.iter().all(|value| value.is_finite()) {
            continue;
        }
        let dx = p[0] - charge.pos[0];
        let dy = p[1] - charge.pos[1];
        let dz = p[2] - charge.pos[2];
        let r2 = dx * dx + dy * dy + dz * dz;
        if !r2.is_finite() || r2 < FIELD_EPS {
            continue;
        }
        let inv_r3 = 1.0 / (r2 * r2.sqrt());
        if !inv_r3.is_finite() {
            continue;
        }
        b[0] += charge.q * dx * inv_r3;
        b[1] += charge.q * dy * inv_r3;
        b[2] += charge.q * dz * inv_r3;
    }
    if b.iter().all(|value| value.is_finite()) {
        b
    } else {
        [0.0; 3]
    }
}

/// Field `(B_x, B_z)` in the vertical xz plane y = 0.
pub(crate) fn field_xz(charges: &[Charge], x: f64, z: f64) -> (f64, f64) {
    let b = field(charges, [x, 0.0, z]);
    (b[0], b[2])
}

fn inside_any_magnet_xz(magnets: &[Magnet], x: f64, z: f64) -> bool {
    magnets.iter().any(|m| m.contains_xz(x, z))
}

fn inside_any_magnet_xy(magnets: &[Magnet], x: f64, y: f64) -> bool {
    magnets.iter().any(|m| m.contains_xy(x, y))
}

fn inside_expanded_xz(magnets: &[Magnet], x: f64, z: f64) -> bool {
    magnets.iter().any(|m| {
        x >= m.x_left - SEED_MARGIN
            && x <= m.x_right() + SEED_MARGIN
            && (-SEED_MARGIN..=MAGNET_HEIGHT + SEED_MARGIN).contains(&z)
    })
}

fn inside_expanded_xy(magnets: &[Magnet], x: f64, y: f64) -> bool {
    magnets.iter().any(|m| {
        x >= m.x_left - SEED_MARGIN
            && x <= m.x_right() + SEED_MARGIN
            && y.abs() <= MAGNET_HALF_DEPTH + SEED_MARGIN
    })
}

/// Ten deterministic seeds evenly spread over the outward half-circle of the
/// magnet's N half, pushed just outside every magnet (so lines never start
/// inside a magnet).
pub(crate) fn vertical_seeds(magnets: &[Magnet], magnet: &Magnet) -> Vec<[f64; 2]> {
    let center = magnet.n_center();
    let outward = magnet.n_outward();
    let mut seeds = Vec::with_capacity(SEEDS_PER_MAGNET);
    for index in 0..SEEDS_PER_MAGNET {
        let frac = (index as f64 + 0.5) / SEEDS_PER_MAGNET as f64;
        let angle = -std::f64::consts::FRAC_PI_2 + frac * std::f64::consts::PI;
        let dir_x = outward * angle.cos();
        let dir_z = angle.sin();
        let mut radius = SEED_RADIUS;
        let mut x = center[0] + radius * dir_x;
        let mut z = center[2] + radius * dir_z;
        for _ in 0..SEED_PUSH_LIMIT {
            if !inside_expanded_xz(magnets, x, z) {
                break;
            }
            radius += SEED_RADIUS_STEP;
            x = center[0] + radius * dir_x;
            z = center[2] + radius * dir_z;
        }
        if x.is_finite() && z.is_finite() && !inside_any_magnet_xz(magnets, x, z) {
            seeds.push([x, z]);
        }
    }
    seeds
}

/// Traces one field line with bounded iterations: step 0.25 along `B/|B|`,
/// at most 80 steps, stopping inside any magnet or outside |x| > 14 / |z| > 9.
fn trace_with<F, G>(seed: [f64; 2], field_2d: F, inside_magnet: G) -> Vec<[f64; 2]>
where
    F: Fn(f64, f64) -> (f64, f64),
    G: Fn(f64, f64) -> bool,
{
    let mut points = Vec::with_capacity(FIELD_MAX_STEPS + 1);
    points.push(seed);
    let mut p = seed;
    for _ in 0..FIELD_MAX_STEPS {
        let (bx, bz) = field_2d(p[0], p[1]);
        let len = bx.hypot(bz);
        if !len.is_finite() || len < FIELD_EPS {
            break;
        }
        let next = [p[0] + FIELD_STEP * bx / len, p[1] + FIELD_STEP * bz / len];
        if !next[0].is_finite() || !next[1].is_finite() {
            break;
        }
        if next[0].abs() > FIELD_X_BOUND || next[1].abs() > FIELD_Z_BOUND {
            break;
        }
        points.push(next);
        p = next;
        if inside_magnet(next[0], next[1]) {
            break;
        }
    }
    points
}

/// Traces a line in the vertical xz plane (y = 0) for the given charges.
pub(crate) fn trace_vertical_line(
    charges: &[Charge],
    magnets: &[Magnet],
    seed: [f64; 2],
) -> Vec<[f64; 2]> {
    trace_with(
        seed,
        |x, z| field_xz(charges, x, z),
        |x, z| inside_any_magnet_xz(magnets, x, z),
    )
}

/// Traces a line in the horizontal xy plane at z = 0.8 for the given charges.
pub(crate) fn trace_horizontal_line(
    charges: &[Charge],
    magnets: &[Magnet],
    seed: [f64; 2],
) -> Vec<[f64; 2]> {
    trace_with(
        seed,
        |x, y| {
            let b = field(charges, [x, y, MAGNET_MID_Z]);
            (b[0], b[1])
        },
        |x, y| inside_any_magnet_xy(magnets, x, y),
    )
}

/// Traces the vertical xz-plane field lines seeded around every magnet's N
/// pole (deterministic order: magnet order, then seed order).
pub(crate) fn vertical_field_lines(magnets: &[Magnet]) -> Vec<FieldLine2D> {
    let charges = charges_for(magnets);
    let mut lines = Vec::new();
    for (magnet_index, magnet) in magnets.iter().enumerate() {
        for seed in vertical_seeds(magnets, magnet) {
            let points = trace_vertical_line(&charges, magnets, seed);
            if points.len() >= 2 {
                lines.push(FieldLine2D {
                    points,
                    magnet: magnet_index,
                });
            }
        }
    }
    lines
}

/// Six horizontal xy-plane loops (three in front, three behind) around the
/// magnets' N poles, at the magnet mid-height z = 0.8.
pub(crate) fn horizontal_seeds(magnets: &[Magnet], magnet: &Magnet) -> Vec<[f64; 2]> {
    let center = magnet.n_center();
    let outward = magnet.n_outward();
    let mut seeds = Vec::with_capacity(HORIZONTAL_ANGLES_DEG.len());
    for degrees in HORIZONTAL_ANGLES_DEG {
        let angle = degrees.to_radians();
        let dir_x = outward * angle.cos();
        let dir_y = angle.sin();
        let mut radius = HORIZONTAL_SEED_RADIUS;
        let mut x = center[0] + radius * dir_x;
        let mut y = radius * dir_y;
        for _ in 0..SEED_PUSH_LIMIT {
            if !inside_expanded_xy(magnets, x, y) {
                break;
            }
            radius += SEED_RADIUS_STEP;
            x = center[0] + radius * dir_x;
            y = radius * dir_y;
        }
        if x.is_finite() && y.is_finite() && !inside_any_magnet_xy(magnets, x, y) {
            seeds.push([x, y]);
        }
    }
    seeds
}

/// Traces the horizontal xy-plane loops for every magnet's N pole.
pub(crate) fn horizontal_field_lines(magnets: &[Magnet]) -> Vec<FieldLine2D> {
    let charges = charges_for(magnets);
    let mut lines = Vec::new();
    for (magnet_index, magnet) in magnets.iter().enumerate() {
        for seed in horizontal_seeds(magnets, magnet) {
            let points = trace_horizontal_line(&charges, magnets, seed);
            if points.len() >= 2 {
                lines.push(FieldLine2D {
                    points,
                    magnet: magnet_index,
                });
            }
        }
    }
    lines
}

/// Total arc length of a traced polyline (0 when degenerate/non-finite).
pub(crate) fn polyline_length(points: &[[f64; 2]]) -> f64 {
    let mut total = 0.0_f64;
    for pair in points.windows(2) {
        let dx = pair[1][0] - pair[0][0];
        let dy = pair[1][1] - pair[0][1];
        let len = dx.hypot(dy);
        if !len.is_finite() {
            return 0.0;
        }
        total += len;
    }
    if total.is_finite() { total } else { 0.0 }
}

/// Position of flux dot `index` of `count` at `time`, moving at constant speed
/// along the polyline and looping back to the N end.
pub(crate) fn dot_position(
    points: &[[f64; 2]],
    time: f64,
    index: usize,
    count: usize,
) -> Option<[f64; 2]> {
    if count == 0 || points.len() < 2 || index >= count {
        return None;
    }
    let total = polyline_length(points);
    if !total.is_finite() || total <= 1e-9 {
        return None;
    }
    let time = if time.is_finite() { time } else { 0.0 };
    let phase = (time * DOT_SPEED / total + index as f64 / count as f64).rem_euclid(1.0);
    let target = phase * total;
    let mut remaining = target;
    let last_window = points.len() - 2;
    for (window_index, pair) in points.windows(2).enumerate() {
        let dx = pair[1][0] - pair[0][0];
        let dy = pair[1][1] - pair[0][1];
        let len = dx.hypot(dy);
        if remaining <= len || window_index == last_window {
            let frac = if len > 1e-12 {
                (remaining / len).clamp(0.0, 1.0)
            } else {
                0.0
            };
            return Some([pair[0][0] + frac * dx, pair[0][1] + frac * dy]);
        }
        remaining -= len;
    }
    points.last().copied()
}

/// The magnet field simulation.
pub struct MagnetFieldSim {
    params: ParamSet,
    pub(crate) time: f64,
    pub(crate) mode: Mode,
    pub(crate) flip_right: bool,
    /// Normalized slide progress of the right magnet (0..=1).
    pub(crate) slide: f64,
}

impl Default for MagnetFieldSim {
    fn default() -> Self {
        Self::new()
    }
}

impl MagnetFieldSim {
    /// Creates the simulation in pair mode with unlike poles facing.
    pub fn new() -> Self {
        let params = ParamSet::new(vec![ParamSpec {
            id: PARAM_GAP,
            label: "两块磁铁间距 (gap)",
            description: "两块磁铁相对的端面之间的距离（格）：改变后磁感线和小磁针随磁场实时变化",
            min: GAP_MIN,
            max: GAP_MAX,
            default: GAP_DEFAULT,
            step: GAP_STEP,
            unit: "格",
        }])
        .unwrap_or_default();
        let mut sim = Self {
            params,
            time: 0.0,
            mode: Mode::Pair,
            flip_right: false,
            slide: 0.0,
        };
        sim.reset(0);
        sim
    }

    /// Current gap parameter clamped into the slider range.
    pub(crate) fn gap(&self) -> f64 {
        self.params
            .get(PARAM_GAP)
            .filter(|value| value.is_finite())
            .map(|value| value.clamp(GAP_MIN, GAP_MAX))
            .unwrap_or(GAP_DEFAULT)
    }

    /// Extra spacing produced by the slide animation (0..=1.5).
    pub(crate) fn extra_gap(&self) -> f64 {
        SLIDE_DISTANCE * self.slide.clamp(0.0, 1.0)
    }

    /// Current distance between the two facing end faces (gap + extra slide).
    pub(crate) fn actual_gap(&self) -> f64 {
        self.gap() + self.extra_gap()
    }

    /// Current magnets in world space (one in single mode, left then right in
    /// pair mode).
    pub(crate) fn magnets(&self) -> Vec<Magnet> {
        match self.mode {
            Mode::Single => vec![Magnet {
                x_left: SINGLE_MAGNET_X,
                n_left: false,
            }],
            Mode::Pair => vec![
                Magnet {
                    x_left: LEFT_MAGNET_X,
                    n_left: false,
                },
                Magnet {
                    x_left: -2.0 + self.actual_gap(),
                    n_left: self.flip_right,
                },
            ],
        }
    }

    fn polarity_readout(&self) -> &'static str {
        match self.mode {
            Mode::Single => POLES_SINGLE,
            Mode::Pair if self.flip_right => POLES_PAIR_REPEL,
            Mode::Pair => POLES_PAIR_ATTRACT,
        }
    }

    fn interaction_readout(&self) -> &'static str {
        match self.mode {
            Mode::Single => INTERACTION_SINGLE,
            Mode::Pair if self.flip_right => STATUS_REPEL,
            Mode::Pair => STATUS_ATTRACT,
        }
    }

    fn lines_readout(&self) -> &'static str {
        match self.mode {
            Mode::Single => LINES_SINGLE,
            Mode::Pair if self.flip_right => LINES_REPEL,
            Mode::Pair => LINES_ATTRACT,
        }
    }
}

impl Simulation for MagnetFieldSim {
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
        self.mode = Mode::Pair;
        self.flip_right = false;
        self.slide = 0.0;
    }

    fn step(&mut self, dt: f64) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let dt = dt.min(0.05);
        self.time += dt;
        if !self.time.is_finite() {
            self.time = 0.0;
        }
        let target = if self.mode == Mode::Pair && self.flip_right {
            1.0
        } else {
            0.0
        };
        let max_step = SLIDE_SPEED * dt;
        let delta = target - self.slide;
        if delta.abs() <= max_step {
            self.slide = target;
        } else {
            self.slide += delta.signum() * max_step;
        }
        if !self.slide.is_finite() {
            self.slide = target;
        }
        self.slide = self.slide.clamp(0.0, 1.0);
    }

    fn output(&self) -> SimOutput {
        let readouts = vec![
            Readout {
                label: LABEL_POLES.to_owned(),
                value: self.polarity_readout().to_owned(),
            },
            Readout {
                label: LABEL_INTERACTION.to_owned(),
                value: self.interaction_readout().to_owned(),
            },
            Readout {
                label: LABEL_FIELD_LINES.to_owned(),
                value: self.lines_readout().to_owned(),
            },
            Readout {
                label: LABEL_COMPASS.to_owned(),
                value: COMPASS_TEXT.to_owned(),
            },
            Readout {
                label: LABEL_MAGNETIC_FIELD.to_owned(),
                value: MAGNETIC_FIELD_TEXT.to_owned(),
            },
        ];
        let mut scene = Scene3D::default();
        scene::add_scene(self, &mut scene);
        SimOutput {
            scene,
            inset: Some(inset::build_inset(self)),
            chart: None,
            histogram: None,
            panels: Vec::new(),
            readouts,
        }
    }

    fn actions(&self) -> &[ActionSpec] {
        if self.flip_right {
            &ACTIONS_FLIPPED
        } else {
            &ACTIONS_NORMAL
        }
    }

    fn trigger_action(&mut self, id: &str) -> Result<(), SimError> {
        if let Some(mode) = Mode::from_action_id(id) {
            self.mode = mode;
            return Ok(());
        }
        if id == ACTION_FLIP_RIGHT {
            self.flip_right = !self.flip_right;
            return Ok(());
        }
        Err(SimError::UnknownAction(id.to_owned()))
    }

    fn active_actions(&self) -> Vec<&'static str> {
        let mut active = vec![self.mode.action_id()];
        if self.mode == Mode::Pair && self.flip_right {
            active.push(ACTION_FLIP_RIGHT);
        }
        active
    }

    fn initial_view(&self) -> Option<CameraPreset> {
        Some(CameraPreset {
            yaw: 0.0,
            pitch: 0.25,
            distance: 42.0,
            target: Vec3::new(0.0, 0.0, 2.0),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_sim() -> MagnetFieldSim {
        let mut sim = MagnetFieldSim::new();
        sim.reset(7);
        sim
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
    fn metadata_descriptor_and_initial_view_match_the_spec() {
        let sim = make_sim();
        let metadata = sim.metadata();
        assert_eq!(metadata, METADATA);
        assert_eq!(metadata.id, "magnet_field");
        assert_eq!(metadata.title, "磁铁与磁场 (Magnets and Magnetic Field)");
        assert_eq!(metadata.subject, Subject::Physics);
        assert_eq!(metadata.branch, "磁学 (Magnetism)");
        assert_eq!(
            metadata.tags,
            &[
                "磁铁 (magnet)",
                "磁极 (magnetic pole)",
                "磁场 (magnetic field)",
                "磁感线 (field lines)",
            ]
        );
        assert!(metadata.summary.contains("磁感线"));
        assert!(metadata.hint.contains("翻转"));
        for required in [
            "教学简化",
            "磁荷",
            "静磁模型",
            "示意图",
            "不是真实存在的线",
            "夸张",
            "地磁场",
            "磁滞",
        ] {
            assert!(
                metadata.note.contains(required),
                "note must contain {required}"
            );
        }
        assert!(metadata.canvas_hint.contains("旋转视角"));
        assert!(metadata.canvas_hint.contains("gap"));

        let view = sim.initial_view().expect("initial view");
        assert!((view.yaw - 0.0).abs() < 1e-6, "yaw {}", view.yaw);
        assert!((view.pitch - 0.25).abs() < 1e-6, "pitch {}", view.pitch);
        assert!(
            (view.distance - 42.0).abs() < 1e-6,
            "distance {}",
            view.distance
        );
        assert_eq!(view.target, Vec3::new(0.0, 0.0, 2.0));

        let entry = descriptor();
        assert_eq!(entry.metadata, METADATA);
        let fresh = (entry.factory)();
        assert_eq!(fresh.metadata(), METADATA);
        let output = fresh.output();
        assert_eq!(readout(&output, LABEL_INTERACTION), STATUS_ATTRACT);
        assert!(!output.scene.spheres.is_empty());
        assert!(output.inset.is_some());
        assert_eq!(output.chart, None);
        assert_eq!(output.histogram, None);
        assert!(output.panels.is_empty());
    }

    #[test]
    fn default_pair_attract_readouts_actions_and_param() {
        let mut sim = make_sim();
        assert_eq!(sim.mode, Mode::Pair);
        assert!(!sim.flip_right);
        assert_eq!(sim.slide, 0.0);
        assert_eq!(sim.time, 0.0);
        assert_eq!(sim.gap(), 3.0);

        let output = sim.output();
        assert_eq!(output.readouts.len(), 5);
        let pairs: Vec<(&str, &str)> = output
            .readouts
            .iter()
            .map(|r| (r.label.as_str(), r.value.as_str()))
            .collect();
        assert_eq!(
            pairs,
            vec![
                (LABEL_POLES, POLES_PAIR_ATTRACT),
                (LABEL_INTERACTION, STATUS_ATTRACT),
                (LABEL_FIELD_LINES, LINES_ATTRACT),
                (LABEL_COMPASS, COMPASS_TEXT),
                (LABEL_MAGNETIC_FIELD, MAGNETIC_FIELD_TEXT),
            ]
        );

        assert_eq!(sim.active_actions(), vec!["mode_pair"]);
        assert_eq!(sim.actions().len(), 3);
        assert_eq!(sim.actions()[0].id, "mode_single");
        assert_eq!(sim.actions()[0].label, "一块磁铁 (one magnet)");
        assert_eq!(sim.actions()[1].id, "mode_pair");
        assert_eq!(sim.actions()[1].label, "两块磁铁 (two magnets)");
        assert_eq!(sim.actions()[2].id, "flip_right");
        assert_eq!(sim.actions()[2].label, "翻转右磁极 (flip poles)");

        let specs = sim.param_set().specs();
        assert_eq!(specs.len(), 1);
        let spec = &specs[0];
        assert_eq!(spec.id, "gap");
        assert_eq!(spec.label, "两块磁铁间距 (gap)");
        assert_eq!(spec.min, 2.0);
        assert_eq!(spec.max, 5.0);
        assert_eq!(spec.default, 3.0);
        assert_eq!(spec.step, 0.5);
        assert_eq!(spec.unit, "格");
        assert_eq!(sim.param_set().get(PARAM_GAP), Some(3.0));
        assert!(spec.description.contains("磁感线"));

        // Unknown actions are rejected without changing state.
        for bad in ["nope", "flip", "mode", "gap", ""] {
            assert!(
                matches!(
                    sim.trigger_action(bad),
                    Err(SimError::UnknownAction(message)) if message == bad
                ),
                "unknown action {bad}"
            );
        }
        assert_eq!(sim.mode, Mode::Pair);
        assert!(!sim.flip_right);
        assert_eq!(sim.slide, 0.0);
        assert_eq!(sim.time, 0.0);
    }

    #[test]
    fn single_mode_readouts_actions_and_active_actions() {
        let mut sim = make_sim();
        sim.trigger_action("mode_single").expect("single mode");
        assert_eq!(sim.mode, Mode::Single);
        assert_eq!(sim.active_actions(), vec!["mode_single"]);
        assert_eq!(sim.actions().len(), 3);
        let output = sim.output();
        assert_eq!(readout(&output, LABEL_POLES), POLES_SINGLE);
        assert_eq!(
            readout(&output, LABEL_POLES),
            "一块磁铁：左边 S 极 · 右边 N 极"
        );
        assert_eq!(readout(&output, LABEL_INTERACTION), INTERACTION_SINGLE);
        assert_eq!(
            readout(&output, LABEL_INTERACTION),
            "磁极总是成对出现：N 极和 S 极 (poles come in pairs)"
        );
        assert_eq!(readout(&output, LABEL_FIELD_LINES), LINES_SINGLE);
        assert_eq!(
            readout(&output, LABEL_FIELD_LINES),
            "磁体外部：磁感线从 N 极出发，回到 S 极；越密处磁场越强"
        );
        assert_eq!(readout(&output, LABEL_COMPASS), COMPASS_TEXT);
        assert_eq!(readout(&output, LABEL_MAGNETIC_FIELD), MAGNETIC_FIELD_TEXT);
        assert!(output.inset.is_some());

        // Switching back to pair restores the pair readouts.
        sim.trigger_action("mode_pair").expect("pair mode");
        assert_eq!(sim.mode, Mode::Pair);
        assert_eq!(sim.active_actions(), vec!["mode_pair"]);
        let output = sim.output();
        assert_eq!(readout(&output, LABEL_POLES), POLES_PAIR_ATTRACT);
        assert_eq!(readout(&output, LABEL_INTERACTION), STATUS_ATTRACT);
    }

    #[test]
    fn flip_right_toggles_repel_readouts_and_action_label() {
        let mut sim = make_sim();
        sim.trigger_action("flip_right").expect("flip poles");
        assert!(sim.flip_right);
        assert_eq!(sim.active_actions(), vec!["mode_pair", "flip_right"]);
        assert_eq!(sim.actions()[2].id, "flip_right");
        assert_eq!(sim.actions()[2].label, "恢复磁极 (restore poles)");
        let output = sim.output();
        assert_eq!(readout(&output, LABEL_POLES), POLES_PAIR_REPEL);
        assert_eq!(
            readout(&output, LABEL_POLES),
            "左磁铁：左 S 右 N ｜ 右磁铁：左 N 右 S（相对的是 N 与 N）"
        );
        assert_eq!(readout(&output, LABEL_INTERACTION), STATUS_REPEL);
        assert_eq!(
            readout(&output, LABEL_INTERACTION),
            "同名磁极相斥 (like poles repel)"
        );
        assert_eq!(readout(&output, LABEL_FIELD_LINES), LINES_REPEL);
        assert_eq!(
            readout(&output, LABEL_FIELD_LINES),
            "两磁铁之间：磁感线相互推开、变稀，同名磁极相斥"
        );

        sim.trigger_action("flip_right").expect("restore poles");
        assert!(!sim.flip_right);
        assert_eq!(sim.active_actions(), vec!["mode_pair"]);
        assert_eq!(sim.actions()[2].label, "翻转右磁极 (flip poles)");
        let output = sim.output();
        assert_eq!(readout(&output, LABEL_POLES), POLES_PAIR_ATTRACT);
        assert_eq!(readout(&output, LABEL_INTERACTION), STATUS_ATTRACT);
        assert_eq!(readout(&output, LABEL_FIELD_LINES), LINES_ATTRACT);
    }

    #[test]
    fn mode_switch_keeps_flip_but_only_pair_reports_it_active() {
        let mut sim = make_sim();
        sim.trigger_action("flip_right").expect("flip poles");
        sim.trigger_action("mode_single").expect("single mode");
        assert_eq!(sim.mode, Mode::Single);
        assert!(sim.flip_right);
        // Single mode never lists flip_right as active, even if the flag is on.
        assert_eq!(sim.active_actions(), vec!["mode_single"]);
        assert_eq!(sim.actions()[2].label, "恢复磁极 (restore poles)");
        let output = sim.output();
        assert_eq!(readout(&output, LABEL_INTERACTION), INTERACTION_SINGLE);
        assert_eq!(readout(&output, LABEL_FIELD_LINES), LINES_SINGLE);

        sim.trigger_action("mode_pair").expect("pair mode");
        assert_eq!(sim.active_actions(), vec!["mode_pair", "flip_right"]);
        assert_eq!(sim.actions()[2].label, "恢复磁极 (restore poles)");

        // flip_right still toggles in single mode (it is a known action).
        sim.trigger_action("mode_single").expect("single mode");
        sim.trigger_action("flip_right").expect("toggle in single");
        assert!(!sim.flip_right);
        assert_eq!(sim.active_actions(), vec!["mode_single"]);
    }

    #[test]
    fn reset_restores_pair_mode_flip_off_slide_zero_and_time() {
        let mut sim = make_sim();
        sim.param_set_mut().set(PARAM_GAP, 4.5).expect("gap");
        sim.trigger_action("flip_right").expect("flip");
        sim.trigger_action("mode_single").expect("single");
        sim.step(0.05);
        sim.step(0.05);
        assert!(sim.time > 0.0);

        sim.reset(99);
        assert_eq!(sim.mode, Mode::Pair);
        assert!(!sim.flip_right);
        assert_eq!(sim.slide, 0.0);
        assert_eq!(sim.time, 0.0);
        assert_eq!(sim.active_actions(), vec!["mode_pair"]);
        assert_eq!(sim.actions()[2].label, "翻转右磁极 (flip poles)");
        // The gap slider keeps its chosen value across reset.
        assert_eq!(sim.gap(), 4.5);
        sim.reset(0);
        assert_eq!(sim.mode, Mode::Pair);
        assert!(!sim.flip_right);
        assert_eq!(sim.slide, 0.0);
        assert_eq!(sim.time, 0.0);
    }

    #[test]
    fn slide_animates_smoothly_and_stays_bounded() {
        let mut sim = make_sim();
        sim.trigger_action("flip_right").expect("flip");
        let mut previous = sim.slide;
        assert_eq!(previous, 0.0);
        for step in 0..30 {
            sim.step(0.05);
            let delta = sim.slide - previous;
            assert!(
                (0.0..=SLIDE_SPEED * 0.05 + 1e-12).contains(&delta),
                "step {step}: slide jumped by {delta}"
            );
            assert!((0.0..=1.0).contains(&sim.slide), "slide {}", sim.slide);
            assert!((0.0..=SLIDE_DISTANCE).contains(&sim.extra_gap()));
            previous = sim.slide;
        }
        assert!((sim.slide - 1.0).abs() < 1e-12, "slide settles at 1");
        assert!((sim.extra_gap() - SLIDE_DISTANCE).abs() < 1e-12);
        assert!((sim.actual_gap() - (3.0 + SLIDE_DISTANCE)).abs() < 1e-12);

        // Turning the flip off slides the right magnet smoothly back.
        sim.trigger_action("flip_right").expect("restore");
        let mut previous = sim.slide;
        for _ in 0..30 {
            sim.step(0.05);
            let delta = previous - sim.slide;
            assert!(
                (-1e-12..=SLIDE_SPEED * 0.05 + 1e-12).contains(&delta),
                "return slide jumped by {delta}"
            );
            assert!((0.0..=1.0).contains(&sim.slide));
            previous = sim.slide;
        }
        assert_eq!(sim.slide, 0.0);
        assert_eq!(sim.extra_gap(), 0.0);
        assert!((sim.actual_gap() - 3.0).abs() < 1e-12);

        // In single mode the slide target is zero as well.
        sim.trigger_action("flip_right").expect("flip");
        for _ in 0..30 {
            sim.step(0.05);
        }
        assert!((sim.slide - 1.0).abs() < 1e-12);
        sim.trigger_action("mode_single").expect("single");
        for _ in 0..30 {
            sim.step(0.05);
        }
        assert_eq!(sim.slide, 0.0);

        // A huge dt is clamped to 0.05 s (rate 3/s -> +0.15 per step).
        let mut big = make_sim();
        big.trigger_action("flip_right").expect("flip");
        big.step(f64::MAX);
        assert!((big.slide - 0.15).abs() < 1e-12, "slide {}", big.slide);
        assert!((big.time - 0.05).abs() < 1e-12, "time {}", big.time);

        // Non-finite and non-positive dt are ignored; tiny steps stay bounded.
        let mut sim = make_sim();
        sim.trigger_action("flip_right").expect("flip");
        sim.step(0.05);
        let slide = sim.slide;
        let time = sim.time;
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, -0.5, -1e9] {
            sim.step(bad);
        }
        assert_eq!(sim.time, time);
        assert_eq!(sim.slide, slide);
        for _ in 0..200 {
            sim.step(1e-12);
        }
        assert!(sim.time.is_finite());
        assert!(sim.slide.is_finite());
        assert!((0.0..=1.0).contains(&sim.slide));
    }

    #[test]
    fn gap_param_clamps_and_moves_only_the_right_magnet() {
        let mut sim = make_sim();
        assert_eq!(sim.param_set_mut().set(PARAM_GAP, 100.0).unwrap(), 5.0);
        assert_eq!(sim.param_set().get(PARAM_GAP), Some(5.0));
        assert_eq!(sim.param_set_mut().set(PARAM_GAP, -5.0).unwrap(), 2.0);
        assert_eq!(sim.param_set().get(PARAM_GAP), Some(2.0));
        assert!(sim.param_set_mut().set(PARAM_GAP, f64::NAN).is_err());
        assert_eq!(sim.gap(), 2.0);

        sim.param_set_mut().set(PARAM_GAP, 3.0).unwrap();
        let magnets = sim.magnets();
        assert_eq!(magnets.len(), 2);
        assert_eq!(magnets[0].x_left, LEFT_MAGNET_X);
        assert!(!magnets[0].n_left);
        assert_eq!(magnets[1].x_left, 1.0);
        assert!(!magnets[1].n_left);
        assert!((magnets[1].x_left - magnets[0].x_right() - 3.0).abs() < 1e-12);

        sim.param_set_mut().set(PARAM_GAP, 4.5).unwrap();
        let wider = sim.magnets();
        assert_eq!(wider[0].x_left, LEFT_MAGNET_X, "left magnet is fixed");
        assert_eq!(wider[1].x_left, 2.5);
        assert!((wider[1].x_left - wider[0].x_right() - 4.5).abs() < 1e-12);

        // Flipping charges the right magnet's halves oppositely.
        sim.trigger_action("flip_right").expect("flip");
        let flipped = sim.magnets();
        assert!(flipped[1].n_left);
        for _ in 0..30 {
            sim.step(0.05);
        }
        let separated = sim.magnets();
        assert_eq!(separated[0].x_left, LEFT_MAGNET_X);
        assert!(
            (separated[1].x_left - (2.5 + SLIDE_DISTANCE)).abs() < 1e-12,
            "right magnet slides away: {}",
            separated[1].x_left
        );
        assert!(
            (separated[1].x_left - separated[0].x_right() - (4.5 + SLIDE_DISTANCE)).abs() < 1e-12
        );

        // Single mode has one magnet centred on the origin.
        sim.trigger_action("mode_single").expect("single");
        let single = sim.magnets();
        assert_eq!(single.len(), 1);
        assert_eq!(single[0].x_left, -2.0);
        assert_eq!(single[0].x_right(), 2.0);
        assert!(!single[0].n_left);
        assert_eq!(single[0].center_x(), 0.0);
    }

    #[test]
    fn dipole_field_direction_symmetry_and_magnitude_ordering() {
        let magnet = Magnet {
            x_left: -2.0,
            n_left: false,
        };
        let charges = magnet.charges();
        // Right of N (x > 1) the field points away from N (+x).
        for x in [2.0, 3.0, 6.0] {
            let (bx, bz) = field_xz(&charges, x, MAGNET_MID_Z);
            assert!(bx > 0.0, "field at x={x} must point away from N: {bx}");
            assert!(bz.abs() < 1e-12, "on-axis Bz at x={x}: {bz}");
        }
        // Left of S (x < -1) the field points toward S (+x, since S is to
        // the right of the point); outside the axis it still runs S -> N.
        for x in [-2.0, -3.0, -6.0] {
            let (bx, bz) = field_xz(&charges, x, MAGNET_MID_Z);
            assert!(bx > 0.0, "field at x={x} must point toward S: {bx}");
            assert!(bz.abs() < 1e-12, "on-axis Bz at x={x}: {bz}");
        }
        // Above the middle the field runs from N (right) to S (left): Bx < 0.
        let (bx, bz) = field_xz(&charges, 0.0, 3.0);
        assert!(bx < 0.0, "above the magnet Bx={bx}");
        assert!(bz.abs() < 1e-12, "above the centre Bz={bz}");
        // Inside between the charges the field also points from N to S.
        let (bx, _) = field_xz(&charges, 0.0, MAGNET_MID_Z);
        assert!(bx < 0.0, "between charges Bx={bx}");

        // Mirror symmetry x -> -x keeps Bx and flips Bz (dipole along x).
        for (x, z) in [(2.5, 3.0), (0.7, 5.2), (4.0, 0.8), (1.5, -2.0)] {
            let left = field_xz(&charges, -x, z);
            let right = field_xz(&charges, x, z);
            assert!((left.0 - right.0).abs() < 1e-9, "Bx symmetry at ({x},{z})");
            assert!((left.1 + right.1).abs() < 1e-9, "Bz symmetry at ({x},{z})");
        }
        // Mirror symmetry z -> 2*mid - z keeps Bx and flips Bz.
        for (x, z) in [(3.0, 2.0), (0.5, 4.1), (-2.5, 0.1)] {
            let low = field_xz(&charges, x, 2.0 * MAGNET_MID_Z - z);
            let high = field_xz(&charges, x, z);
            assert!((low.0 - high.0).abs() < 1e-9, "Bx z-symmetry at ({x},{z})");
            assert!((low.1 + high.1).abs() < 1e-9, "Bz z-symmetry at ({x},{z})");
        }

        // On-axis magnitude decreases with distance from the pole.
        let mag = |x: f64| {
            let (bx, bz) = field_xz(&charges, x, MAGNET_MID_Z);
            bx.hypot(bz)
        };
        assert!(mag(2.0) > mag(3.0) && mag(3.0) > mag(5.0) && mag(5.0) > mag(8.0));
        assert!(mag(-2.0) > mag(-3.0) && mag(-3.0) > mag(-5.0) && mag(-5.0) > mag(-8.0));
        assert!((mag(2.0) - mag(-2.0)).abs() < 1e-12, "symmetric dipole");
        // The faithful formula: on-axis at x = 1 + d is 1/d² − 1/(d+2)².
        for d in [1.0, 2.0, 5.0] {
            let expected = 1.0 / (d * d) - 1.0 / ((d + 2.0) * (d + 2.0));
            assert!(
                (mag(1.0 + d) - expected).abs() < 1e-12,
                "on-axis magnitude at d={d}: {} vs {expected}",
                mag(1.0 + d)
            );
        }

        // Degenerate inputs stay finite (a point on a charge skips that charge).
        let (bx, bz) = field_xz(&charges, 1.0, MAGNET_MID_Z);
        assert!(
            bx.is_finite() && bz.is_finite(),
            "on-charge field {bx} {bz}"
        );
        assert_eq!(field(&charges, [f64::NAN, 0.0, 1.0]), [0.0; 3]);
        assert_eq!(field(&charges, [f64::INFINITY, 0.0, 1.0]), [0.0; 3]);
    }

    #[test]
    fn vertical_field_lines_are_deterministic_finite_and_bounded() {
        for magnets in [
            vec![Magnet {
                x_left: -2.0,
                n_left: false,
            }],
            vec![
                Magnet {
                    x_left: -6.0,
                    n_left: false,
                },
                Magnet {
                    x_left: 1.0,
                    n_left: false,
                },
            ],
        ] {
            let first = vertical_field_lines(&magnets);
            let second = vertical_field_lines(&magnets);
            assert_eq!(first, second, "tracing is deterministic");
            assert_eq!(first.len(), SEEDS_PER_MAGNET * magnets.len());
            let max_points = FIELD_MAX_STEPS + 1;
            for line in &first {
                assert!(line.points.len() >= 2, "line must have at least one step");
                assert!(
                    line.points.len() <= max_points,
                    "line length {} exceeds bounded steps",
                    line.points.len()
                );
                assert!(
                    line.points
                        .iter()
                        .all(|p| p[0].is_finite() && p[1].is_finite()),
                    "non-finite field-line point"
                );
                assert!(
                    line.points
                        .iter()
                        .all(|p| p[0].abs() <= FIELD_X_BOUND && p[1].abs() <= FIELD_Z_BOUND),
                    "point outside bounds"
                );
                // Only the final (terminating) point may be inside a magnet.
                for point in &line.points[..line.points.len() - 1] {
                    assert!(
                        !inside_any_magnet_xz(&magnets, point[0], point[1]),
                        "line enters a magnet before its last point"
                    );
                }
                // Seeds start outside every magnet near the N pole.
                let start = line.points[0];
                assert!(
                    !inside_any_magnet_xz(&magnets, start[0], start[1]),
                    "seed starts inside a magnet"
                );
                let owner = &magnets[line.magnet];
                let n_center = owner.n_center();
                let seed_dist = (start[0] - n_center[0]).hypot(start[1] - n_center[2]);
                assert!(
                    (0.8..=2.5).contains(&seed_dist),
                    "seed distance {seed_dist} from N centre"
                );
            }
        }
    }

    #[test]
    fn vertical_lines_end_near_s_poles_for_single_and_attracting_pair() {
        // Single magnet: four lines from the top/bottom seeds loop back into
        // the S half; the outer ones leave the bounding box or hit the step cap.
        let single = vec![Magnet {
            x_left: -2.0,
            n_left: false,
        }];
        let single_lines = vertical_field_lines(&single);
        assert_eq!(single_lines.len(), SEEDS_PER_MAGNET);
        let charges = charges_for(&single);
        let s_charges: Vec<&Charge> = charges.iter().filter(|c| c.q < 0.0).collect();
        let mut single_s_ends = 0usize;
        for line in &single_lines {
            let end = line.points[line.points.len() - 1];
            if inside_any_magnet_xz(&single, end[0], end[1]) {
                assert!(
                    s_charges
                        .iter()
                        .any(|c| (end[0] - c.pos[0]).hypot(end[1] - c.pos[2]) < 1.3),
                    "single-magnet line ends far from S: {end:?}"
                );
                assert!(!single[0].half_is_n(end[0]), "must end in the S half");
                single_s_ends += 1;
            }
        }
        assert!(
            single_s_ends >= 4,
            "expected several single-magnet lines to return to S, got {single_s_ends}"
        );

        // Attracting pair: every line from the left magnet's N pole ends in an
        // S half and near an S charge.
        let attract = vec![
            Magnet {
                x_left: -6.0,
                n_left: false,
            },
            Magnet {
                x_left: 1.0,
                n_left: false,
            },
        ];
        let lines = vertical_field_lines(&attract);
        let charges = charges_for(&attract);
        let s_charges: Vec<&Charge> = charges.iter().filter(|c| c.q < 0.0).collect();
        let left_lines: Vec<&FieldLine2D> = lines.iter().filter(|l| l.magnet == 0).collect();
        assert_eq!(left_lines.len(), SEEDS_PER_MAGNET);
        for line in &left_lines {
            let end = line.points[line.points.len() - 1];
            let end_magnet = attract
                .iter()
                .find(|m| m.contains_xz(end[0], end[1]))
                .expect("left-magnet line must end inside a magnet");
            assert!(!end_magnet.half_is_n(end[0]), "attraction ends at S, not N");
            let nearest_s = s_charges
                .iter()
                .map(|c| (end[0] - c.pos[0]).hypot(end[1] - c.pos[2]))
                .fold(f64::INFINITY, f64::min);
            assert!(nearest_s < 1.3, "line ended {nearest_s} from S");
        }
        // Lines entering the right magnet arrive at its S (left) half.
        let into_right = left_lines
            .iter()
            .filter(|line| {
                let end = line.points[line.points.len() - 1];
                attract[1].contains_xz(end[0], end[1])
            })
            .count();
        assert!(
            into_right >= 6,
            "lines crossing to the right magnet: {into_right}"
        );

        // Every line that terminates inside a magnet anywhere ends in an S half.
        for line in &lines {
            let end = line.points[line.points.len() - 1];
            if let Some(magnet) = attract.iter().find(|m| m.contains_xz(end[0], end[1])) {
                assert!(!magnet.half_is_n(end[0]), "no line may end on an N half");
            }
        }
    }

    #[test]
    fn flipped_pair_lines_bend_out_and_never_reach_the_other_n_pole() {
        // Repelling pair at gap 3 + full slide 1.5.
        let repel = vec![
            Magnet {
                x_left: -6.0,
                n_left: false,
            },
            Magnet {
                x_left: 2.5,
                n_left: true,
            },
        ];
        let lines = vertical_field_lines(&repel);
        assert_eq!(lines.len(), 2 * SEEDS_PER_MAGNET);
        // Left N charge sits at x = -3, right N charge at x = 3.5. No line ends
        // on any magnet's N half (unlike the attracting pair).
        for line in &lines {
            let end = line.points[line.points.len() - 1];
            if let Some(magnet) = repel.iter().find(|m| m.contains_xz(end[0], end[1])) {
                assert!(
                    !magnet.half_is_n(end[0]),
                    "repelled line ends on an N half: {end:?}"
                );
            }
        }
        // Lines seeded toward the gap are pushed aside: they reach deep up or
        // down instead of crossing over to the other magnet.
        let left_gap_lines: Vec<&FieldLine2D> = lines
            .iter()
            .filter(|line| line.magnet == 0)
            .filter(|line| line.points[0][0] > -2.2)
            .collect();
        assert!(left_gap_lines.len() >= 4);
        for line in &left_gap_lines {
            let max_dz = line
                .points
                .iter()
                .map(|p| (p[1] - MAGNET_MID_Z).abs())
                .fold(0.0_f64, f64::max);
            assert!(
                max_dz > 5.0,
                "repelled gap line should bend up/down, max |z-0.8| = {max_dz}"
            );
            let max_x = line
                .points
                .iter()
                .map(|p| p[0])
                .fold(f64::NEG_INFINITY, f64::max);
            assert!(max_x < 0.5, "repelled left line crossed the gap: {max_x}");
        }
        let right_gap_lines: Vec<&FieldLine2D> = lines
            .iter()
            .filter(|line| line.magnet == 1)
            .filter(|line| line.points[0][0] < 3.4)
            .collect();
        assert!(right_gap_lines.len() >= 4);
        for line in &right_gap_lines {
            let min_x = line
                .points
                .iter()
                .map(|p| p[0])
                .fold(f64::INFINITY, f64::min);
            assert!(min_x > 0.0, "repelled right line crossed the gap: {min_x}");
        }

        // Contrast: attracting lines cross the gap near magnet height and land
        // on the facing S pole instead of bending away.
        let attract = vec![
            Magnet {
                x_left: -6.0,
                n_left: false,
            },
            Magnet {
                x_left: 1.0,
                n_left: false,
            },
        ];
        let attract_lines = vertical_field_lines(&attract);
        let crossing: Vec<&FieldLine2D> = attract_lines
            .iter()
            .filter(|line| line.magnet == 0)
            .filter(|line| {
                let end = line.points[line.points.len() - 1];
                attract[1].contains_xz(end[0], end[1])
            })
            .collect();
        assert!(crossing.len() >= 6);
        for line in &crossing {
            let max_dz = line
                .points
                .iter()
                .map(|p| (p[1] - MAGNET_MID_Z).abs())
                .fold(0.0_f64, f64::max);
            assert!(max_dz < 3.0, "attracting gap line bent too far: {max_dz}");
        }
    }

    #[test]
    fn horizontal_loops_exist_and_return_to_s_for_single_magnet() {
        let single = vec![Magnet {
            x_left: -2.0,
            n_left: false,
        }];
        let lines = horizontal_field_lines(&single);
        assert_eq!(lines.len(), 6);
        assert_eq!(horizontal_seeds(&single, &single[0]).len(), 6);
        for line in &lines {
            assert!(line.points.len() >= 2);
            assert!(line.points.len() <= FIELD_MAX_STEPS + 1);
            for p in &line.points {
                assert!(p[0].is_finite() && p[1].is_finite());
                assert!(p[0].abs() <= FIELD_X_BOUND && p[1].abs() <= FIELD_Z_BOUND);
            }
            let end = line.points[line.points.len() - 1];
            assert!(
                single[0].contains_xy(end[0], end[1]),
                "loop returns to magnet: {end:?}"
            );
            assert!(!single[0].half_is_n(end[0]), "horizontal loop ends at S");
        }
        // Three loops in front (y > 0) and three behind (y < 0).
        let front = lines.iter().filter(|l| l.points[0][1] > 0.0).count();
        assert_eq!(front, 3);
    }

    #[test]
    fn flux_dots_move_at_constant_speed_and_loop() {
        let points = vec![[0.0, 0.0], [4.0, 0.0], [4.0, 3.0]];
        let total = polyline_length(&points);
        assert!((total - 7.0).abs() < 1e-12);
        let period = total / DOT_SPEED;

        let start = dot_position(&points, 0.0, 0, 3).expect("dot 0");
        assert!((start[0]).abs() < 1e-12 && (start[1]).abs() < 1e-12);
        let wraparound = dot_position(&points, period, 0, 3).expect("dot wrapped");
        assert!((wraparound[0] - start[0]).abs() < 1e-9);
        assert!((wraparound[1] - start[1]).abs() < 1e-9);

        // Constant speed: equal time steps cover equal arc length.
        let a = dot_position(&points, 0.5, 0, 3).expect("a");
        let b = dot_position(&points, 0.5 + 1.0 / DOT_SPEED, 0, 3).expect("b");
        let step_len = (b[0] - a[0]).hypot(b[1] - a[1]);
        assert!((step_len - 1.0).abs() < 1e-9, "speed step {step_len}");

        // Dots are spread evenly across the line and stay on it.
        let mut positions: Vec<[f64; 2]> = (0..3)
            .map(|index| dot_position(&points, 0.0, index, 3).expect("dot"))
            .collect();
        positions.sort_by(|p, q| p[0].partial_cmp(&q[0]).unwrap());
        for p in &positions {
            let on_horizontal = p[1].abs() < 1e-12 && (0.0..=4.0).contains(&p[0]);
            let on_vertical = (p[0] - 4.0).abs() < 1e-12 && (0.0..=3.0).contains(&p[1]);
            assert!(on_horizontal || on_vertical, "dot left the line: {p:?}");
        }
        // Non-finite time is treated as 0; degenerate input yields None.
        assert_eq!(dot_position(&points, f64::NAN, 0, 3), Some(start));
        assert_eq!(dot_position(&[[1.0, 1.0]], 0.0, 0, 3), None);
        assert_eq!(dot_position(&points, 0.0, 3, 3), None);
        assert_eq!(dot_position(&points, 0.0, 0, 0), None);
    }
}
