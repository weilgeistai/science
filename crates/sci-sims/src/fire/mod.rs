//! Friction fire ("fire drill"): the learner rubs a wooden spindle against a
//! board by dragging on the canvas; friction work heats the contact point
//! until the charred dust starts smoking and forms an ember, then blowing
//! supplies oxygen to ignite a tinder bundle.
//!
//! Heat model: rubbing work `Q = pressure · μ · distance` accumulates in the
//! contact point (Newton cooling back to ambient when idle); past the smoke
//! threshold the charred dust starts smoking, past the ember threshold an
//! ember forms in the dust pile and smolders for a limited lifetime; blowing
//! an ember supplies oxygen and after enough cumulative blowing the tinder
//! bundle catches fire.

use std::collections::VecDeque;

use sci_core::{
    ActionSpec, CameraPreset, Chart, Label, Line, ParamSet, ParamSpec, Polygon, Readout,
    ReferenceLine, Rgba, Scene3D, Series, Shadow, SimError, SimMetadata, SimOutput, SimRng,
    Simulation, Sphere, Subject, Vec3,
};

use crate::SimDescriptor;

pub(crate) const METADATA: SimMetadata = SimMetadata {
    id: "fire_drill",
    title: "摩擦生火·钻木取火 (Fire by Friction)",
    subject: Subject::Physics,
    branch: "热学 (Thermal Physics)",
    tags: &[
        "摩擦做功 (friction work)",
        "钻木取火 (fire drill)",
        "燃烧三要素 (fire triangle)",
    ],
    summary: "按住画布来回拖动搓木棍 (fire drill)，看看摩擦做功 (friction work) 怎样让接触点升温、冒烟、出火种 (ember)，再吹气 (blow) 补氧气把火绒点燃。",
    hint: "按住左键在画布上**来回拖动**就是在搓火棍：拖得越快越久，接触点升温越快；「用力大小 (pressure)」滑块控制压力。温度超过约 180°C 会冒烟 (smoke)，超过约 300°C 缺口处的木屑炭化出**火种 (ember)**；这时点「吹气 (blow)」按钮补氧气，连续吹约 2–3 秒就能点燃旁边的火绒束 (tinder)。停手不搓会慢慢降温，火种久不吹气会闷熄——记住燃烧三要素：可燃物、氧气、着火点！",
    note: "小知识：摩擦生热的本质是**克服摩擦力做功，机械能转化为内能**——搓动距离越长、压力越大，产生的热量越多（Q = μ·F·d）。钻木取火正是远古人类利用这条原理：搓到木头炭化 (~300°C) 产生火种，火种是保持高温的小炭堆，**吹气补充氧气**让它达到火绒的着火点，火绒（可燃物）就被点燃——燃烧三要素 (fire triangle)：可燃物、氧气、着火点，缺一不可。没有火种光吹气是吹不出火的。教学简化：冒烟/火种温度阈值为示意值（真实木材炭化点约 250–350°C，钻木取火通常需数分钟，这里压缩到约 10 秒）；火焰为示意动画，不模拟燃烧化学反应与火势蔓延。火焰也分三层：**内焰最热**（贴近可燃物、烧得最旺）、外焰最冷（火柴朝外那侧先灭）。",
    canvas_hint: "按住左键来回拖动搓火棍 · Shift/右键拖拽旋转视角 · 滚轮缩放 · 双击复位",
};

const PARAM_PRESSURE: &str = "pressure";
const PRESSURE_MIN: f64 = 0.5;
const PRESSURE_MAX: f64 = 3.0;
const PRESSURE_DEFAULT: f64 = 1.0;

const AMBIENT_C: f64 = 20.0;
const FRICTION_MU: f64 = 0.35;
const HEAT_CAPACITY: f64 = 1.2;
const COOL_RATE: f64 = 0.055;
const SMOKE_TEMP_C: f64 = 180.0;
const EMBER_TEMP_C: f64 = 300.0;
const EMBER_LIFE_S: f64 = 20.0;
const BLOW_BOOST_S: f64 = 0.6;
const BLOW_HEAT_RATE: f64 = 120.0;
const BLOW_IGNITE_S: f64 = 2.4;
const PX_TO_ANGSTROM: f32 = 0.25;
const HISTORY_SAMPLE_DT: f64 = 0.25;
const HISTORY_MAX_POINTS: usize = 600;

const ACTION_BLOW: &str = "blow";
const ACTIONS: [ActionSpec; 1] = [ActionSpec {
    id: ACTION_BLOW,
    label: "吹气 (blow)",
    description: "给火种 (ember) 补充氧气 (oxygen)：连续吹约 2–3 秒点燃火绒束 (tinder)；没有火种时吹气无效",
}];

pub(crate) const COLOR_FLAME_GLOW: Rgba = Rgba::rgb(251, 146, 60);
pub(crate) const COLOR_SMOKE_RGB: (u8, u8, u8) = (148, 163, 184);
pub(crate) const DUST_MAX: usize = 24;
const EMBER_CHARKS: usize = 6;
const EMBER_GLOW_RGB: (u8, u8, u8) = (255, 110, 32);
const SMOKE_LAYERS: [f32; 3] = [1.0, 0.66, 0.38];
const SMOKE_LAYER_ALPHA: [u8; 3] = [58, 46, 34];

const BOARD_HALF_X: f32 = 11.0;
const BOARD_HALF_Y: f32 = 7.0;
const BOARD_TOP_Z: f32 = 1.2;
const BOARD_BEVEL: f32 = 0.6;
const BOARD_BEVEL_DROP: f32 = 0.35;
const SOCKET_X: f32 = -3.0;
const SOCKET_RX: f32 = 1.45;
const SOCKET_RY: f32 = 1.05;
const SOCKET_SEGMENTS: usize = 16;
const SOCKET_INNER_SCALE: f32 = 0.62;
const SPINDLE_TOP_Z: f32 = 13.4;
const SPINDLE_SEGMENTS: usize = 16;
const SPINDLE_BOTTOM_R: f32 = 0.95;
const SPINDLE_MID_R: f32 = 0.74;
const SPINDLE_TOP_R: f32 = 0.55;
const SPINDLE_BEND: f32 = 0.18;
const CAP_RADIUS: f32 = 2.2;
const CAP_BOSS_RADIUS: f32 = 1.0;
const CAP_BOSS_HEIGHT: f32 = 0.55;
const CAP_SEGMENTS: usize = 12;
const DUST_CENTER: (f32, f32) = (3.4, 0.0);
const DUST_RADIUS: f32 = 0.35;
const TINDER_CENTER: (f32, f32) = (7.5, 0.0);
const TINDER_FIBERS: usize = 14;
const TINDER_FIBER_SEGMENTS: usize = 3;
const TINDER_FIBER_LEN: f32 = 5.4;
const TINDER_BASE_RADII: [f32; 4] = [0.13, 0.105, 0.075, 0.04];
const TINDER_SPLAY: f32 = 2.4;
const TINDER_FLUFF_PER_FIBER: usize = 2;
const TINDER_FLUFF_LEN: f32 = 0.9;
const TINDER_FLUFF_RADIUS: f32 = 0.035;
const TINDER_ROPE_Z: f32 = 1.95;
pub(crate) const BURN_DURATION_S: f64 = 14.0;
const SMOKE_COUNT: usize = 10;
const SMOKE_SEGMENTS: usize = 7;
const FLAME_BANDS: usize = 8;
const FLAME_SEGMENTS: usize = 12;
const FLAME_HEIGHT: f32 = 7.0;
const FLAME_RADII: [f32; 9] = [1.55, 1.28, 0.92, 1.12, 1.02, 0.78, 0.48, 0.22, 0.03];
const FLAME_SWAY: f32 = 0.45;
const FLAME_JITTER: f32 = 0.12;
const FLAME_TONGUE_COUNT: usize = 3;
const FLAME_TONGUE_COLOR: Rgba = Rgba::rgb(255, 252, 224);
const FLAME_GLOW_COUNT: usize = 6;

const COLOR_BOARD_TOP: Rgba = Rgba::rgb(170, 120, 75);
const COLOR_BOARD_BEVEL: Rgba = Rgba::rgb(160, 110, 66);
const COLOR_BOARD_SIDE: Rgba = Rgba::rgb(140, 95, 55);
const COLOR_BOARD_GRAIN: Rgba = Rgba::rgb(146, 100, 58);
const GRAIN_WIDTH: f32 = 0.06;
const COLOR_WOOD: Rgba = Rgba::rgb(150, 100, 60);
const COLOR_WOOD_LIGHT: Rgba = Rgba::rgb(170, 120, 76);
const COLOR_DUST: Rgba = Rgba::rgb(214, 178, 122);
const COLOR_DUST_CHAR: Rgba = Rgba::rgb(92, 72, 54);
const COLOR_EMBER_CHAR: Rgba = Rgba::rgb(52, 44, 40);
const COLOR_TINDER_DRY: Rgba = Rgba::rgb(214, 184, 118);
const COLOR_TINDER_TIP: Rgba = Rgba::rgb(234, 214, 158);
const COLOR_TINDER_CHAR: Rgba = Rgba::rgb(42, 36, 32);
const COLOR_ROPE: Rgba = Rgba::rgb(158, 108, 62);
const COLOR_SOCKET: Rgba = Rgba::rgb(60, 40, 25);
const COLOR_SOCKET_DEEP: Rgba = Rgba::rgb(34, 22, 12);
const COLOR_FLAME_BANDS: [Rgba; 8] = [
    Rgba::rgb(255, 249, 200), // 带 0 内焰 白黄
    Rgba::rgb(255, 243, 176),
    Rgba::rgb(253, 214, 96), // 中焰 橙黄
    Rgba::rgb(251, 180, 62),
    Rgba::rgb(249, 130, 32), // 中焰偏橙红
    Rgba::rgb(236, 98, 26),
    Rgba::rgb(190, 56, 24), // 外焰 暗红
    Rgba::rgb(150, 38, 26),
];

/// Horizontal offset of the spindle axis at height `z`: the fixed bend plus
/// the rubbing tilt sway (both vanish at the board surface).
fn spindle_x(z: f32, tilt: f32) -> f32 {
    let span = SPINDLE_TOP_Z - BOARD_TOP_Z;
    let t = (z - BOARD_TOP_Z) / span;
    SOCKET_X + tilt * (z - BOARD_TOP_Z) * 0.35 + SPINDLE_BEND * (std::f32::consts::PI * t).sin()
}

/// Deterministic irregular convex n-gon around `center` in the plane spanned by
/// orthonormal `u` and `v`. Angles are evenly spaced (so the outline stays
/// convex) while each vertex radius wobbles in `[0.82, 1.0] * radius`.
fn irregular_convex_polygon(
    center: Vec3,
    u: Vec3,
    v: Vec3,
    radius: f32,
    sides: usize,
    seed: f32,
) -> Vec<Vec3> {
    let step = std::f32::consts::TAU / sides as f32;
    (0..sides)
        .map(|k| {
            let angle = seed + step * k as f32;
            let wobble = 0.82 + 0.18 * (0.5 + 0.5 * (seed * 3.1 + k as f32 * 2.4).sin());
            let r = radius * wobble;
            center + u * (angle.cos() * r) + v * (angle.sin() * r)
        })
        .collect()
}

/// A burning ember in the dust pile: it smolders for a limited lifetime that
/// decays (slower while blowing) independent of the contact temperature.
pub(crate) struct EmberState {
    pub(crate) life: f64,
}

/// One strand of the tinder bundle: radial angle, spread/size jitter, length
/// scale and sideways lean, all seeded per layout.
#[derive(Debug, Clone, PartialEq)]
struct TinderFiber {
    angle: f32,
    radius: f32,
    height: f32,
    lean: f32,
}

pub struct FireDrillSim {
    params: ParamSet,
    rng: SimRng,
    time: f64,
    sample_timer: f64,
    temp_c: f64,
    work_j: f64,
    pending_rub_px: f32,
    rub_speed: f64,
    blow_timer: f64,
    blow_total: f64,
    no_ember_hint_timer: f64,
    ember: Option<EmberState>,
    char_amount: f64,
    lit: bool,
    lit_at: Option<f64>,
    history: VecDeque<[f64; 2]>,
    dust_offsets: Vec<Vec3>,
    tinder_fibers: Vec<TinderFiber>,
}

impl Default for FireDrillSim {
    fn default() -> Self {
        Self::new()
    }
}

impl FireDrillSim {
    /// Creates the simulation (call `reset` to seed the layout randomness).
    pub fn new() -> Self {
        let params = ParamSet::new(vec![ParamSpec {
            id: PARAM_PRESSURE,
            label: "用力大小 (pressure)",
            description: "搓火棍时往下压的力：越大升温越快，但现实中太用力反而容易把火种压灭哦",
            min: PRESSURE_MIN,
            max: PRESSURE_MAX,
            default: PRESSURE_DEFAULT,
            step: 0.1,
            unit: "×",
        }])
        .unwrap_or_default();
        let mut sim = Self {
            params,
            rng: SimRng::from_seed(0),
            time: 0.0,
            sample_timer: 0.0,
            temp_c: AMBIENT_C,
            work_j: 0.0,
            pending_rub_px: 0.0,
            rub_speed: 0.0,
            blow_timer: 0.0,
            blow_total: 0.0,
            no_ember_hint_timer: 0.0,
            ember: None,
            char_amount: 0.0,
            lit: false,
            lit_at: None,
            history: VecDeque::new(),
            dust_offsets: Vec::new(),
            tinder_fibers: Vec::new(),
        };
        sim.reset(0);
        sim
    }

    /// Visual burn progress of the tinder bundle since it caught fire.
    fn burn(&self) -> f32 {
        self.lit_at.map_or(0.0, |lit_at| {
            ((self.time - lit_at) / BURN_DURATION_S).clamp(0.0, 1.0) as f32
        })
    }

    /// Remaining tinder fuel as a pure visual fraction (1.0 until lit).
    pub(crate) fn tinder_fuel(&self) -> f32 {
        1.0 - self.burn()
    }

    fn pressure(&self) -> f64 {
        self.params
            .get(PARAM_PRESSURE)
            .filter(|value| value.is_finite())
            .map_or(PRESSURE_DEFAULT, |value| {
                value.clamp(PRESSURE_MIN, PRESSURE_MAX)
            })
    }

    fn stage_label(&self) -> &'static str {
        if self.lit {
            "生火成功！(lit)"
        } else if self.ember.is_some() {
            "有火种了！(ember)"
        } else if self.temp_c > SMOKE_TEMP_C {
            "冒烟 (smoking)"
        } else if self.rub_speed > 5.0 {
            "搓动中 (rubbing)"
        } else {
            "等待搓动 (idle)"
        }
    }

    fn blow_readout(&self) -> &'static str {
        if self.lit {
            "已点燃 (lit)"
        } else if self.blow_timer > 0.0 && self.ember.is_some() {
            "吹气中！补氧气 (blowing)"
        } else if self.no_ember_hint_timer > 0.0 {
            "没有火种，吹气无效 (no ember)"
        } else {
            "未吹气 (not blowing)"
        }
    }

    fn record_history(&mut self) {
        self.history.push_back([self.time, self.temp_c]);
        while self.history.len() > HISTORY_MAX_POINTS {
            self.history.pop_front();
        }
    }

    /// Renders the fire-drill scene: board, spindle with its pressure cap,
    /// socket, growing dust pile, smoke, ember, tinder bundle and flame.
    fn add_scene(&self, scene: &mut Scene3D) {
        // Contact shadow under the wooden board resting on the ground (z = 0).
        scene.shadows.push(Shadow {
            center: Vec3::new(0.0, 0.0, 0.0),
            radius_x: BOARD_HALF_X * 1.05,
            radius_y: BOARD_HALF_Y * 1.05,
            alpha: 90,
        });
        // Board: inset top face + four bevel trapezoids + four side faces.
        let (hx, hy, zt) = (BOARD_HALF_X, BOARD_HALF_Y, BOARD_TOP_Z);
        let ix = hx - BOARD_BEVEL;
        let iy = hy - BOARD_BEVEL;
        let zb = zt - BOARD_BEVEL_DROP;
        scene.polygons.push(Polygon {
            corners: vec![
                Vec3::new(-ix, -iy, zt),
                Vec3::new(ix, -iy, zt),
                Vec3::new(ix, iy, zt),
                Vec3::new(-ix, iy, zt),
            ],
            color: COLOR_BOARD_TOP,
        });
        for corners in [
            vec![
                Vec3::new(-ix, -iy, zt),
                Vec3::new(ix, -iy, zt),
                Vec3::new(hx, -hy, zb),
                Vec3::new(-hx, -hy, zb),
            ],
            vec![
                Vec3::new(ix, iy, zt),
                Vec3::new(-ix, iy, zt),
                Vec3::new(-hx, hy, zb),
                Vec3::new(hx, hy, zb),
            ],
            vec![
                Vec3::new(ix, -iy, zt),
                Vec3::new(ix, iy, zt),
                Vec3::new(hx, hy, zb),
                Vec3::new(hx, -hy, zb),
            ],
            vec![
                Vec3::new(-ix, iy, zt),
                Vec3::new(-ix, -iy, zt),
                Vec3::new(-hx, -hy, zb),
                Vec3::new(-hx, hy, zb),
            ],
        ] {
            scene.polygons.push(Polygon {
                corners,
                color: COLOR_BOARD_BEVEL,
            });
        }
        for (from, to) in [
            (Vec3::new(-hx, -hy, 0.0), Vec3::new(hx, -hy, 0.0)),
            (Vec3::new(hx, -hy, 0.0), Vec3::new(hx, hy, 0.0)),
            (Vec3::new(hx, hy, 0.0), Vec3::new(-hx, hy, 0.0)),
            (Vec3::new(-hx, hy, 0.0), Vec3::new(-hx, -hy, 0.0)),
        ] {
            scene.polygons.push(Polygon {
                corners: vec![
                    from,
                    to,
                    Vec3::new(to.x, to.y, zb),
                    Vec3::new(from.x, from.y, zb),
                ],
                color: COLOR_BOARD_SIDE,
            });
        }

        // Wood grain on the top face: five gently bowed polylines avoiding the socket.
        let grain_x0 = -(hx - 1.2);
        let grain_x1 = hx - 1.2;
        let grain_z = zt + 0.02;
        for (i, y) in [-4.4_f32, -2.2, 0.0, 2.2, 4.4].into_iter().enumerate() {
            let bow = if i % 2 == 0 { 0.15 } else { -0.15 };
            let mut spans = Vec::new();
            if y.abs() < 1.5 {
                spans.push((grain_x0, SOCKET_X - 1.6));
                spans.push((SOCKET_X + 1.6, grain_x1));
            } else {
                spans.push((grain_x0, grain_x1));
            }
            for (xa, xb) in spans {
                let pts: Vec<Vec3> = (0..4)
                    .map(|k| {
                        let t = k as f32 / 3.0;
                        Vec3::new(
                            xa + (xb - xa) * t,
                            y + bow * (std::f32::consts::PI * t).sin(),
                            grain_z,
                        )
                    })
                    .collect();
                for pair in pts.windows(2) {
                    scene.lines.push(Line {
                        from: pair[0],
                        to: pair[1],
                        color: COLOR_BOARD_GRAIN,
                        width: GRAIN_WIDTH,
                        dashed: false,
                    });
                }
            }
        }

        // Socket: two coplanar nested ellipses; the deeper inner one is pushed last.
        for (scale, color) in [
            (1.0_f32, COLOR_SOCKET),
            (SOCKET_INNER_SCALE, COLOR_SOCKET_DEEP),
        ] {
            let corners: Vec<Vec3> = (0..SOCKET_SEGMENTS)
                .map(|k| {
                    let angle = k as f32 / SOCKET_SEGMENTS as f32 * std::f32::consts::TAU;
                    Vec3::new(
                        SOCKET_X + angle.cos() * SOCKET_RX * scale,
                        angle.sin() * SOCKET_RY * scale,
                        BOARD_TOP_Z + 0.02,
                    )
                })
                .collect();
            scene.polygons.push(Polygon { corners, color });
        }

        // Spindle: tapered two-band frustum (16 segments) leaning slightly while
        // rubbing, plus its pressure cap (disc + raised boss).
        let tilt =
            (0.10 * (self.rub_speed.clamp(0.0, 60.0) / 60.0) * (self.time * 8.0).sin()) as f32;
        let mid_z = (BOARD_TOP_Z + SPINDLE_TOP_Z) * 0.5;
        let zs = [BOARD_TOP_Z, mid_z, SPINDLE_TOP_Z];
        let radii = [SPINDLE_BOTTOM_R, SPINDLE_MID_R, SPINDLE_TOP_R];
        let rings: Vec<Vec<Vec3>> = (0..3)
            .map(|k| {
                let cx = spindle_x(zs[k], tilt);
                (0..SPINDLE_SEGMENTS)
                    .map(|j| {
                        let angle = j as f32 / SPINDLE_SEGMENTS as f32 * std::f32::consts::TAU;
                        Vec3::new(cx + angle.cos() * radii[k], angle.sin() * radii[k], zs[k])
                    })
                    .collect()
            })
            .collect();
        for (k, color) in [(0usize, COLOR_WOOD), (1, COLOR_WOOD_LIGHT)] {
            for j in 0..SPINDLE_SEGMENTS {
                let j2 = (j + 1) % SPINDLE_SEGMENTS;
                scene.polygons.push(Polygon {
                    corners: vec![rings[k][j], rings[k][j2], rings[k + 1][j2], rings[k + 1][j]],
                    color,
                });
            }
        }
        scene.polygons.push(Polygon {
            corners: rings[0].clone(),
            color: COLOR_WOOD,
        });
        scene.polygons.push(Polygon {
            corners: rings[2].clone(),
            color: COLOR_WOOD,
        });

        let top_x = spindle_x(SPINDLE_TOP_Z, tilt);
        let cap_ring = |radius: f32, z: f32| -> Vec<Vec3> {
            (0..CAP_SEGMENTS)
                .map(|k| {
                    let angle = k as f32 / CAP_SEGMENTS as f32 * std::f32::consts::TAU;
                    Vec3::new(top_x + angle.cos() * radius, angle.sin() * radius, z)
                })
                .collect()
        };
        let disc = cap_ring(CAP_RADIUS, SPINDLE_TOP_Z);
        let boss_top = cap_ring(CAP_BOSS_RADIUS, SPINDLE_TOP_Z + CAP_BOSS_HEIGHT);
        scene.polygons.push(Polygon {
            corners: disc.clone(),
            color: COLOR_WOOD_LIGHT,
        });
        scene.polygons.push(Polygon {
            corners: boss_top.clone(),
            color: COLOR_WOOD_LIGHT,
        });
        for k in 0..CAP_SEGMENTS {
            let k2 = (k + 1) % CAP_SEGMENTS;
            scene.polygons.push(Polygon {
                corners: vec![disc[k], disc[k2], boss_top[k2], boss_top[k]],
                color: COLOR_WOOD,
            });
        }

        // Dust pile: one irregular convex fragment per layout slot, lying on the
        // board. Each fragment appears continuously as `char_amount` grows: the
        // latest partial slot scales up and darkens from light dust to char.
        let lerp_byte =
            |a: u8, b: u8, t: f32| -> u8 { (a as f32 + (b as f32 - a as f32) * t).round() as u8 };
        for (i, offset) in self.dust_offsets.iter().enumerate() {
            let local = (self.char_amount * DUST_MAX as f64 - i as f64).clamp(0.0, 1.0) as f32;
            if local <= 0.0 {
                continue;
            }
            let frac = ((offset.z - BOARD_TOP_Z) / 1.6).clamp(0.0, 1.0);
            let center = Vec3::new(offset.x, offset.y, BOARD_TOP_Z + 0.05 + frac * 0.45);
            let radius = DUST_RADIUS
                * (0.45 + 0.55 * local)
                * (0.85 + 0.30 * (0.5 + 0.5 * (i as f32 * 2.7 + 1.1).sin()));
            let corners = irregular_convex_polygon(
                center,
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                radius,
                5,
                i as f32 * 0.77 + 0.3,
            );
            scene.polygons.push(Polygon {
                corners,
                color: Rgba::rgb(
                    lerp_byte(COLOR_DUST.r, COLOR_DUST_CHAR.r, local),
                    lerp_byte(COLOR_DUST.g, COLOR_DUST_CHAR.g, local),
                    lerp_byte(COLOR_DUST.b, COLOR_DUST_CHAR.b, local),
                ),
            });
        }

        // Ember: a heap of dark charcoal chunks (tilted convex polygons projected
        // from the first layout slots) with one breathing orange-red glow in the gap.
        if self.ember.is_some() {
            let ember_tilt = 0.55_f32;
            let ember_u = Vec3::new(1.0, 0.0, 0.0);
            let ember_v = Vec3::new(0.0, ember_tilt.cos(), ember_tilt.sin());
            for (i, offset) in self.dust_offsets.iter().take(EMBER_CHARKS).enumerate() {
                let fx = (offset.x - DUST_CENTER.0).clamp(-1.6, 1.6);
                let fy = offset.y.clamp(-1.0, 1.0);
                let frac = ((offset.z - BOARD_TOP_Z) / 1.6).clamp(0.0, 1.0);
                let center = Vec3::new(
                    DUST_CENTER.0 + fx * 0.55,
                    DUST_CENTER.1 + fy * 0.55,
                    BOARD_TOP_Z + 0.45 + frac * 0.15,
                );
                let sides = 5 + i % 2;
                let radius = 0.38 + 0.08 * (0.5 + 0.5 * (i as f32 * 1.9 + 0.7).sin());
                let corners = irregular_convex_polygon(
                    center,
                    ember_u,
                    ember_v,
                    radius,
                    sides,
                    i as f32 * 0.83 + 0.2,
                );
                scene.polygons.push(Polygon {
                    corners,
                    color: COLOR_EMBER_CHAR,
                });
            }
            let glow_center = Vec3::new(DUST_CENTER.0, DUST_CENTER.1 - 0.75, BOARD_TOP_Z + 0.55);
            let glow_corners =
                irregular_convex_polygon(glow_center, ember_u, ember_v, 0.30, 5, 0.9);
            let alpha = (150.0 + 90.0 * (0.5 + 0.5 * (self.time * 6.0).sin())) as u8;
            scene.polygons.push(Polygon {
                corners: glow_corners,
                color: Rgba::with_alpha(
                    EMBER_GLOW_RGB.0,
                    EMBER_GLOW_RGB.1,
                    EMBER_GLOW_RGB.2,
                    alpha,
                ),
            });
        }

        // Smoke rising from the socket while the contact point is hot: puffs of
        // nested star-shaped billboards in the xz plane pushed to the unlit
        // channel (alpha blending only); they grow and fade as they rise.
        if self.temp_c > SMOKE_TEMP_C {
            for i in 0..SMOKE_COUNT {
                let phase = (self.time * 0.9 + i as f64 * 0.37) as f32;
                let z = 4.0 + (phase * 2.2) % 8.0;
                let fade = ((z - 4.0) / 8.0).clamp(0.0, 1.0);
                let sx = SOCKET_X + (phase * 1.7).sin() * 1.5;
                let sy = (phase * 1.3).sin() * 1.0;
                for (layer, layer_scale) in SMOKE_LAYERS.iter().enumerate() {
                    let base_r = (0.9 + fade * 1.2) * layer_scale;
                    let mut corners: Vec<Vec3> = (0..SMOKE_SEGMENTS)
                        .map(|k| {
                            let theta = k as f32 / SMOKE_SEGMENTS as f32 * std::f32::consts::TAU;
                            let r = base_r * (0.82 + 0.18 * (3.0 * theta + i as f32).cos());
                            Vec3::new(sx + r * theta.cos(), sy, z + r * theta.sin())
                        })
                        .collect();
                    // Re-center the mean vertex on (sx, sy, z) so all nested layers
                    // share the same average depth; the stable sort then draws the
                    // smaller inner layers on top of the outer puff.
                    let n = corners.len() as f32;
                    let mean_x = corners.iter().map(|c| c.x).sum::<f32>() / n;
                    let mean_z = corners.iter().map(|c| c.z).sum::<f32>() / n;
                    for corner in &mut corners {
                        corner.x += sx - mean_x;
                        corner.z += z - mean_z;
                    }
                    let alpha = (SMOKE_LAYER_ALPHA[layer] as f32 * (1.0 - 0.45 * fade))
                        .round()
                        .clamp(0.0, 255.0) as u8;
                    scene.unlit_polygons.push(Polygon {
                        corners,
                        color: Rgba::with_alpha(
                            COLOR_SMOKE_RGB.0,
                            COLOR_SMOKE_RGB.1,
                            COLOR_SMOKE_RGB.2,
                            alpha,
                        ),
                    });
                }
            }
        }

        // Tinder bundle beside the dust pile: 14 splayed fiber strands around a
        // rope waist, each ending in two fine fluff tips. Burning is purely
        // visual (derived from `lit_at`): the char front climbs from the waist,
        // then the fibers shorten and curl while the rope remains.
        let burn = self.burn();
        let front = burn * 1.6;
        let shrink = ((burn - 0.55) / 0.45).clamp(0.0, 1.0);
        let remain_h = (1.0 - shrink * 0.65).max(0.35);
        let curl_amt = shrink * 0.9;
        let (cx, cy) = TINDER_CENTER;
        let waist_z = TINDER_ROPE_Z;
        for fiber in &self.tinder_fibers {
            let er = Vec3::new(fiber.angle.cos(), fiber.angle.sin(), 0.0);
            let et = Vec3::new(-fiber.angle.sin(), fiber.angle.cos(), 0.0);
            let base_r = fiber.radius * 0.15;
            let top_r = fiber.radius * TINDER_SPLAY * fiber.height;
            let center_at = |t: f32| -> Vec3 {
                let lateral = base_r + (top_r - base_r) * t;
                let curl = curl_amt * t * t;
                let lean = fiber.lean * t * t + fiber.lean * curl * 0.5;
                Vec3::new(
                    cx + er.x * lateral + et.x * lean,
                    cy + er.y * lateral + et.y * lean,
                    waist_z + TINDER_FIBER_LEN * fiber.height * t * remain_h - curl,
                )
            };
            let ring_at = |t: f32, r: f32| -> [Vec3; 4] {
                let c = center_at(t);
                [
                    c + er * r + et * r,
                    c - er * r + et * r,
                    c - er * r - et * r,
                    c + er * r - et * r,
                ]
            };
            let rings = [
                ring_at(0.0, TINDER_BASE_RADII[0]),
                ring_at(1.0 / 3.0, TINDER_BASE_RADII[1]),
                ring_at(2.0 / 3.0, TINDER_BASE_RADII[2]),
                ring_at(1.0, TINDER_BASE_RADII[3]),
            ];
            for k in 0..TINDER_FIBER_SEGMENTS {
                let mid = (k as f32 + 0.5) / TINDER_FIBER_SEGMENTS as f32;
                let base_color = if k + 1 == TINDER_FIBER_SEGMENTS {
                    COLOR_TINDER_TIP
                } else {
                    COLOR_TINDER_DRY
                };
                let color = if front >= mid {
                    COLOR_TINDER_CHAR
                } else {
                    base_color
                };
                for j in 0..4 {
                    let j2 = (j + 1) % 4;
                    scene.polygons.push(Polygon {
                        corners: vec![rings[k][j], rings[k][j2], rings[k + 1][j2], rings[k + 1][j]],
                        color,
                    });
                }
            }

            // Two fluff tips fan out from the strand end (±25° sideways).
            let tip = center_at(1.0);
            let axis = (tip - center_at(2.0 / 3.0)).normalized_or(Vec3::new(0.0, 0.0, 1.0));
            let side = (et - axis * et.dot(axis)).normalized_or(Vec3::new(1.0, 0.0, 0.0));
            let fluff_color = if front > 0.95 {
                COLOR_TINDER_CHAR
            } else {
                COLOR_TINDER_TIP
            };
            for i in 0..TINDER_FLUFF_PER_FIBER {
                let tilt = (if i % 2 == 0 { 25.0_f32 } else { -25.0_f32 }).to_radians();
                let dir = (axis * tilt.cos() + side * tilt.sin()).normalized_or(axis);
                let up = if dir.z.abs() < 0.9 {
                    Vec3::new(0.0, 0.0, 1.0)
                } else {
                    Vec3::new(1.0, 0.0, 0.0)
                };
                let u = dir.cross(up).normalized_or(Vec3::new(1.0, 0.0, 0.0));
                let v = dir.cross(u).normalized_or(Vec3::new(0.0, 1.0, 0.0));
                let fluff_ring = |center: Vec3, radius: f32| -> [Vec3; 4] {
                    std::array::from_fn(|k| {
                        let a = k as f32 / 4.0 * std::f32::consts::TAU;
                        center + u * (a.cos() * radius) + v * (a.sin() * radius)
                    })
                };
                let base_ring = fluff_ring(tip, TINDER_FLUFF_RADIUS);
                let apex_ring = fluff_ring(tip + dir * TINDER_FLUFF_LEN, 0.01);
                for j in 0..4 {
                    let j2 = (j + 1) % 4;
                    scene.polygons.push(Polygon {
                        corners: vec![base_ring[j], base_ring[j2], apex_ring[j2], apex_ring[j]],
                        color: fluff_color,
                    });
                }
            }
        }

        // Rope binding around the bundle waist (always remains, even burnt out).
        let rope_segments = 12usize;
        let rope_ring = |z: f32| -> Vec<Vec3> {
            (0..rope_segments)
                .map(|k| {
                    let angle = k as f32 / rope_segments as f32 * std::f32::consts::TAU;
                    Vec3::new(cx + angle.cos() * 1.35, cy + angle.sin() * 1.35, z)
                })
                .collect()
        };
        let rope_lo = rope_ring(waist_z - 0.11);
        let rope_hi = rope_ring(waist_z + 0.11);
        for k in 0..rope_segments {
            let k2 = (k + 1) % rope_segments;
            scene.polygons.push(Polygon {
                corners: vec![rope_lo[k], rope_lo[k2], rope_hi[k2], rope_hi[k]],
                color: COLOR_ROPE,
            });
        }

        // Flame on the tinder once lit: a 3D banded revolution (8 bands × 12
        // segments + base cap), brighter tongues in front, rising sparks and
        // teaching labels for the hottest inner / coolest outer layer. Everything
        // shrinks with the remaining tinder fuel and vanishes once burnt out
        // (purely visual; `sim.lit` stays true).
        let fuel = self.tinder_fuel();
        if self.lit && fuel > 0.001 {
            let base_z = BOARD_TOP_Z + 0.6;
            let height = FLAME_HEIGHT * fuel;
            let time = self.time as f32;

            // Brighter core tongues, pushed before the body on the near (small-y) side.
            let tongue_x = [-0.55_f32, 0.0, 0.55];
            for i in 0..FLAME_TONGUE_COUNT {
                let h = 1.1 + 0.2 * (time * 9.0 + i as f32 * 1.9).sin();
                let x0 = cx + tongue_x[i % tongue_x.len()];
                let y = cy - 0.3;
                scene.polygons.push(Polygon {
                    corners: vec![
                        Vec3::new(x0 - 0.18, y, base_z),
                        Vec3::new(x0 + 0.18, y, base_z),
                        Vec3::new(x0 + 0.03, y, base_z + h),
                        Vec3::new(x0 - 0.03, y, base_z + h),
                    ],
                    color: FLAME_TONGUE_COLOR,
                });
            }

            // Banded revolution: 9 rings of 12 vertices, one flat color per band.
            let scale = 0.55 + 0.45 * fuel;
            let rings: Vec<Vec<Vec3>> = (0..=FLAME_BANDS)
                .map(|k| {
                    let t = k as f32 / FLAME_BANDS as f32;
                    let z = base_z + height * t;
                    let jitter = 1.0
                        + FLAME_JITTER * t * (time * (5.0 + 0.6 * k as f32) + k as f32 * 1.7).sin();
                    let radius = FLAME_RADII[k] * scale * jitter;
                    let sway_x = FLAME_SWAY * t * (time * 7.0 + k as f32 * 0.9).sin();
                    let sway_y = FLAME_SWAY * t * (time * 7.0 + k as f32 * 0.9 + 0.7).sin();
                    (0..FLAME_SEGMENTS)
                        .map(|j| {
                            let angle = j as f32 / FLAME_SEGMENTS as f32 * std::f32::consts::TAU;
                            Vec3::new(
                                cx + sway_x + angle.cos() * radius,
                                cy + sway_y + angle.sin() * radius,
                                z,
                            )
                        })
                        .collect()
                })
                .collect();
            for k in 0..FLAME_BANDS {
                for j in 0..FLAME_SEGMENTS {
                    let j2 = (j + 1) % FLAME_SEGMENTS;
                    scene.polygons.push(Polygon {
                        corners: vec![rings[k][j], rings[k][j2], rings[k + 1][j2], rings[k + 1][j]],
                        color: COLOR_FLAME_BANDS[k],
                    });
                }
            }
            scene.polygons.push(Polygon {
                corners: rings[0].clone(),
                color: COLOR_FLAME_BANDS[0],
            });

            // Rising sparks, only while there is still noticeable fuel.
            if fuel > 0.15 {
                for i in 0..FLAME_GLOW_COUNT {
                    let phase = (self.time * 1.8 + i as f64 * 0.53) as f32;
                    scene.spheres.push(Sphere {
                        center: Vec3::new(
                            cx + (phase * 2.1).sin() * 0.8,
                            (phase * 1.4).sin() * 0.5,
                            base_z + (phase * 2.6) % (height * 0.9),
                        ),
                        radius: 0.45,
                        color: COLOR_FLAME_GLOW,
                    });
                }
            }

            // Canvas labels: hottest inner flame near the base, coolest outer at the tip.
            scene.labels.push(Label {
                at: Vec3::new(cx + 2.3, cy - 0.4, base_z + height * 0.12),
                text: "内焰（最热）",
                color: Rgba::rgb(120, 70, 20),
                size: 12.0,
            });
            scene.labels.push(Label {
                at: Vec3::new(cx + 1.7, cy - 0.4, base_z + height * 0.92),
                text: "外焰（最冷）",
                color: Rgba::rgb(120, 45, 30),
                size: 12.0,
            });
        }
    }
}

impl Simulation for FireDrillSim {
    fn metadata(&self) -> SimMetadata {
        METADATA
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
        self.temp_c = AMBIENT_C;
        self.work_j = 0.0;
        self.pending_rub_px = 0.0;
        self.rub_speed = 0.0;
        self.blow_timer = 0.0;
        self.blow_total = 0.0;
        self.no_ember_hint_timer = 0.0;
        self.ember = None;
        self.char_amount = 0.0;
        self.lit = false;
        self.lit_at = None;
        self.history.clear();
        self.history.push_back([0.0, AMBIENT_C]);
        self.dust_offsets.clear();
        self.tinder_fibers.clear();
        for _ in 0..DUST_MAX {
            self.dust_offsets.push(Vec3::new(
                DUST_CENTER.0 + self.rng.gaussian() * 1.3,
                DUST_CENTER.1 + self.rng.gaussian() * 0.8,
                BOARD_TOP_Z + self.rng.unit_f32() * 1.6,
            ));
        }
        for i in 0..TINDER_FIBERS {
            let angle = i as f32 / TINDER_FIBERS as f32 * std::f32::consts::TAU
                + self.rng.gaussian() * 0.18;
            let radius = 0.75 + self.rng.unit_f32() * 0.5;
            let height = 0.85 + self.rng.unit_f32() * 0.3;
            let lean = self.rng.gaussian() * 0.35;
            self.tinder_fibers.push(TinderFiber {
                angle,
                radius,
                height,
                lean,
            });
        }
    }

    fn step(&mut self, dt: f64) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let dt = dt.min(0.05);
        let pressure = self.pressure();
        let px = self.pending_rub_px;
        self.pending_rub_px = 0.0;
        let dx = px.max(0.0) as f64 * PX_TO_ANGSTROM as f64;
        let work = pressure * FRICTION_MU * dx;
        self.work_j += work;
        self.temp_c += work / HEAT_CAPACITY;
        let instant = dx / dt.max(1e-3);
        self.rub_speed += (instant - self.rub_speed) * (1.0 - (-dt / 0.2).exp());

        if self.blow_timer > 0.0 {
            self.blow_timer -= dt;
            if self.ember.is_some() {
                self.temp_c += BLOW_HEAT_RATE * dt;
                self.blow_total += dt;
                if self.blow_total >= BLOW_IGNITE_S {
                    self.lit = true;
                }
            }
        }
        if self.no_ember_hint_timer > 0.0 {
            self.no_ember_hint_timer -= dt;
        }

        self.temp_c += (AMBIENT_C - self.temp_c) * COOL_RATE * dt;

        if self.temp_c >= EMBER_TEMP_C && self.ember.is_none() {
            self.ember = Some(EmberState { life: EMBER_LIFE_S });
        }
        if let Some(ember) = &mut self.ember {
            ember.life -= dt * if self.blow_timer > 0.0 { 0.25 } else { 1.0 };
            if ember.life <= 0.0 {
                self.ember = None;
            }
        }
        if self.temp_c > SMOKE_TEMP_C {
            self.char_amount = (self.char_amount + dt * 0.15).min(1.0);
        }

        self.time += dt;
        self.sample_timer += dt;
        if self.sample_timer >= HISTORY_SAMPLE_DT {
            self.sample_timer -= HISTORY_SAMPLE_DT;
            self.record_history();
        }
        if self.lit && self.lit_at.is_none() {
            self.lit_at = Some(self.time);
        }
    }

    fn output(&self) -> SimOutput {
        let chart = Chart {
            title: "摩擦生火：接触点温度".to_owned(),
            x_label: "时间 (s)".to_owned(),
            y_label: "温度 (°C)".to_owned(),
            series: vec![Series {
                name: "接触点温度".to_owned(),
                color: Rgba::rgb(251, 146, 60),
                points: self.history.iter().copied().collect(),
                dashed: false,
            }],
            reference_lines: vec![
                ReferenceLine {
                    y: 180.0,
                    label: "冒烟 ~180 °C".to_owned(),
                    color: Rgba::rgb(148, 163, 184),
                },
                ReferenceLine {
                    y: 300.0,
                    label: "火种 ~300 °C".to_owned(),
                    color: Rgba::rgb(239, 68, 68),
                },
            ],
            y_range: Some((0.0, 600.0)),
        };
        let readouts = vec![
            Readout {
                label: "阶段 (stage)".to_owned(),
                value: self.stage_label().to_owned(),
            },
            Readout {
                label: "接触点温度 (temperature)".to_owned(),
                value: format!("{:.0} °C", self.temp_c),
            },
            Readout {
                label: "累计摩擦做功 (work done)".to_owned(),
                value: format!("{:.0} J", self.work_j),
            },
            Readout {
                label: "搓动速度 (rub speed)".to_owned(),
                value: format!("{:.0} Å/s", self.rub_speed),
            },
            Readout {
                label: "吹气 (blow)".to_owned(),
                value: self.blow_readout().to_owned(),
            },
            Readout {
                label: "火焰分层 (flame layers)".to_owned(),
                value: "内焰最热 · 外焰最冷".to_owned(),
            },
        ];
        let mut scene = Scene3D::default();
        self.add_scene(&mut scene);
        SimOutput {
            scene,
            inset: None,
            chart: Some(chart),
            histogram: None,
            panels: Vec::new(),
            readouts,
        }
    }

    fn drag(&mut self, drag_pixels: [f32; 2], _camera_right: Vec3, _camera_forward: Vec3) {
        let (dx, dy) = (drag_pixels[0], drag_pixels[1]);
        if dx.is_finite() {
            self.pending_rub_px += dx.abs();
        }
        if dy.is_finite() {
            self.pending_rub_px += 0.5 * dy.abs();
        }
    }

    fn actions(&self) -> &[ActionSpec] {
        &ACTIONS
    }

    fn trigger_action(&mut self, id: &str) -> Result<(), SimError> {
        match id {
            ACTION_BLOW => {
                if self.ember.is_some() {
                    self.blow_timer += BLOW_BOOST_S;
                } else {
                    self.no_ember_hint_timer = 1.5;
                }
                Ok(())
            }
            _ => Err(SimError::UnknownAction(id.to_owned())),
        }
    }

    fn initial_view(&self) -> Option<CameraPreset> {
        Some(CameraPreset {
            yaw: 0.0,
            pitch: 0.30,
            distance: 48.0,
            target: Vec3::new(0.0, 0.0, 7.0),
        })
    }
}

/// Catalog entry for the friction-fire simulation.
pub fn descriptor() -> SimDescriptor {
    SimDescriptor {
        metadata: METADATA,
        factory: || Box::new(FireDrillSim::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sci_core::Simulation;

    fn rub_frame(sim: &mut FireDrillSim, px: f32) {
        sim.drag(
            [px, 0.0],
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, -1.0, 0.0),
        );
        sim.step(1.0 / 120.0);
    }

    fn rub_to_ember(sim: &mut FireDrillSim) {
        for _ in 0..600 {
            rub_frame(sim, 20.0);
        }
    }

    fn light_tinder(sim: &mut FireDrillSim) {
        rub_to_ember(sim);
        while !sim.lit {
            sim.trigger_action("blow").unwrap();
            for _ in 0..36 {
                sim.step(1.0 / 120.0);
            }
        }
    }

    fn is_flame_color(color: Rgba) -> bool {
        color == FLAME_TONGUE_COLOR || COLOR_FLAME_BANDS.contains(&color)
    }

    fn flame_faces(out: &SimOutput) -> Vec<&Polygon> {
        out.scene
            .polygons
            .iter()
            .filter(|p| is_flame_color(p.color))
            .collect()
    }

    fn flame_z_span(faces: &[&Polygon]) -> f32 {
        let z_max = faces
            .iter()
            .flat_map(|p| p.corners.iter())
            .map(|c| c.z)
            .fold(f32::NEG_INFINITY, f32::max);
        let z_min = faces
            .iter()
            .flat_map(|p| p.corners.iter())
            .map(|c| c.z)
            .fold(f32::INFINITY, f32::min);
        z_max - z_min
    }

    #[test]
    fn rubbing_heats_then_produces_ember() {
        let mut sim = FireDrillSim::new();
        rub_to_ember(&mut sim);
        assert!(sim.temp_c >= EMBER_TEMP_C, "temp {}", sim.temp_c);
        assert!(sim.ember.is_some());
        assert!(sim.char_amount > 0.0);
    }

    #[test]
    fn stopping_rubbing_cools_toward_ambient() {
        let mut sim = FireDrillSim::new();
        rub_to_ember(&mut sim);
        let hot = sim.temp_c;
        for _ in 0..120 * 120 {
            sim.step(1.0 / 120.0); // idle for 120 s
        }
        assert!(sim.temp_c < hot);
        assert!((sim.temp_c - AMBIENT_C).abs() < 5.0, "temp {}", sim.temp_c);
    }

    #[test]
    fn blow_without_ember_does_not_light() {
        let mut sim = FireDrillSim::new();
        for _ in 0..400 {
            rub_frame(&mut sim, 6.0); // warms up but cannot reach the ember threshold
        }
        assert!(sim.ember.is_none());
        for _ in 0..20 {
            sim.trigger_action("blow").unwrap();
            for _ in 0..36 {
                sim.step(1.0 / 120.0);
            }
        }
        assert!(!sim.lit);
        assert_eq!(
            sim.blow_total, 0.0,
            "blowing without an ember accumulates no ignite progress"
        );
        assert!(
            sim.output()
                .readouts
                .iter()
                .any(|r| r.value.contains("吹气无效"))
        );
    }

    #[test]
    fn blowing_an_ember_lights_the_fire() {
        let mut sim = FireDrillSim::new();
        rub_to_ember(&mut sim);
        assert!(sim.ember.is_some());
        let mut elapsed = 0.0;
        while !sim.lit && elapsed < 10.0 {
            sim.trigger_action("blow").unwrap();
            for _ in 0..36 {
                sim.step(1.0 / 120.0);
            }
            elapsed += 0.3;
        }
        assert!(
            sim.lit,
            "blowing an ember for ~2.4 s should light the tinder"
        );
        assert!(
            sim.output()
                .readouts
                .iter()
                .any(|r| r.value.contains("生火成功"))
        );
    }

    #[test]
    fn ember_survives_cooling_and_can_still_light() {
        let mut sim = FireDrillSim::new();
        // Stop rubbing right after crossing the ember threshold.
        while sim.temp_c < EMBER_TEMP_C {
            rub_frame(&mut sim, 20.0);
        }
        for _ in 0..120 * 2 {
            sim.step(1.0 / 120.0); // idle 2 s: temp falls back below the threshold, ember stays
        }
        assert!(sim.temp_c < EMBER_TEMP_C, "temp {}", sim.temp_c);
        assert!(
            sim.ember.is_some(),
            "ember lifetime is decoupled from temperature"
        );
        while !sim.lit {
            sim.trigger_action("blow").unwrap();
            for _ in 0..36 {
                sim.step(1.0 / 120.0);
            }
        }
        assert!(sim.lit);
    }

    #[test]
    fn ember_smolders_out_without_blowing() {
        let mut sim = FireDrillSim::new();
        // Stop rubbing right after crossing the threshold so the contact point
        // cools below EMBER_TEMP_C quickly and cannot re-form the ember.
        while sim.temp_c < EMBER_TEMP_C {
            rub_frame(&mut sim, 20.0);
        }
        for _ in 0..120 * 22 {
            sim.step(1.0 / 120.0); // longer than EMBER_LIFE_S
        }
        assert!(sim.ember.is_none());
        assert!(!sim.lit);
    }

    #[test]
    fn reset_clears_everything() {
        let mut sim = FireDrillSim::new();
        rub_to_ember(&mut sim);
        sim.trigger_action("blow").unwrap();
        sim.reset(7);
        assert_eq!(sim.temp_c, AMBIENT_C);
        assert_eq!(sim.work_j, 0.0);
        assert!(sim.ember.is_none());
        assert!(!sim.lit);
        assert!(sim.lit_at.is_none(), "reset 清除点燃时刻（纯视觉）");
        assert_eq!(sim.char_amount, 0.0);
        assert_eq!(sim.history.len(), 1);
        assert_eq!(sim.output().readouts[0].value, "等待搓动 (idle)");
    }

    #[test]
    fn same_seed_same_result() {
        let mut a = FireDrillSim::new();
        let mut b = FireDrillSim::new();
        a.reset(7);
        b.reset(7);
        for _ in 0..400 {
            rub_frame(&mut a, 17.0);
            rub_frame(&mut b, 17.0);
        }
        assert_eq!(a.temp_c, b.temp_c);
        assert_eq!(a.work_j, b.work_j);
        assert_eq!(a.history, b.history);
    }

    #[test]
    fn non_finite_drag_is_ignored() {
        let mut sim = FireDrillSim::new();
        sim.drag([f32::NAN, f32::INFINITY], Vec3::ZERO, Vec3::ZERO);
        sim.step(1.0 / 120.0);
        assert_eq!(sim.work_j, 0.0);
    }

    #[test]
    fn non_finite_or_zero_dt_is_ignored() {
        let mut sim = FireDrillSim::new();
        sim.drag([100.0, 0.0], Vec3::ZERO, Vec3::ZERO);
        sim.step(f64::NAN);
        assert_eq!(sim.time, 0.0, "NaN dt must not advance the sim");
        assert_eq!(sim.work_j, 0.0);
        sim.step(0.0);
        sim.step(-1.0);
        assert_eq!(sim.time, 0.0);
        sim.drag([100.0, 0.0], Vec3::ZERO, Vec3::ZERO);
        sim.step(1.0 / 120.0);
        assert!(
            sim.work_j > 0.0,
            "a normal dt still settles the pending rub"
        );
    }

    #[test]
    fn extreme_rubbing_stays_finite() {
        let mut sim = FireDrillSim::new();
        sim.drag([100_000.0, 0.0], Vec3::ZERO, Vec3::ZERO);
        sim.step(1.0 / 120.0);
        assert!(sim.temp_c.is_finite());
        assert!(sim.temp_c < 100_000.0);
    }

    #[test]
    fn history_stays_bounded() {
        let mut sim = FireDrillSim::new();
        for _ in 0..120 * 120 {
            rub_frame(&mut sim, 20.0); // rub continuously for 2 minutes
        }
        assert!(sim.history.len() <= HISTORY_MAX_POINTS);
        assert!(sim.temp_c.is_finite());
        assert!(sim.work_j.is_finite());
    }

    #[test]
    fn unknown_action_is_rejected() {
        let mut sim = FireDrillSim::new();
        assert!(sim.trigger_action("shake").is_err());
        assert!(sim.trigger_action("blow").is_ok());
    }

    #[test]
    fn output_has_chart_and_readouts() {
        let sim = FireDrillSim::new();
        let out = sim.output();
        assert!(out.chart.is_some());
        assert_eq!(out.readouts.len(), 6);
        let layers = out.readouts.last().expect("火焰分层读数");
        assert!(layers.label.contains("火焰分层"), "{}", layers.label);
        assert!(layers.value.contains("内焰"), "{}", layers.value);
        assert!(layers.value.contains("外焰"), "{}", layers.value);
        assert!(out.inset.is_none());
        assert!(out.panels.is_empty());
    }

    #[test]
    fn idle_scene_has_board_spindle_and_tinder() {
        let sim = FireDrillSim::new();
        let out = sim.output();
        assert_eq!(
            out.scene.polygons.len(),
            351,
            "木板 9 + 木棍 34 + 压帽 14 + 洞口 2 + 火绒束 14×12 + 绒毛 28×4 + 麻绳 12"
        );
        assert!(
            out.scene.spheres.is_empty(),
            "idle 场景没有任何球（木板/木棍/洞口/火绒束全是多边形）"
        );
        assert!(out.scene.lines.len() >= 5, "顶面木纹线");
        assert!(out.scene.labels.is_empty(), "idle 无火焰标注");
        assert!(
            out.scene.unlit_polygons.is_empty(),
            "idle 无灰尘/烟团，免光照通道为空"
        );
    }

    #[test]
    fn socket_is_two_coplanar_nested_ellipses() {
        let out = FireDrillSim::new().output();
        let outer_idx = out
            .scene
            .polygons
            .iter()
            .position(|p| p.color == COLOR_SOCKET)
            .expect("outer socket ellipse");
        let inner_idx = out
            .scene
            .polygons
            .iter()
            .position(|p| p.color == COLOR_SOCKET_DEEP)
            .expect("inner socket ellipse");
        assert!(inner_idx > outer_idx, "内层必须后 push（画在上）");
        let outer = &out.scene.polygons[outer_idx];
        let inner = &out.scene.polygons[inner_idx];
        for p in [outer, inner] {
            assert_eq!(p.corners.len(), SOCKET_SEGMENTS);
            let z = p.corners[0].z;
            assert!(
                p.corners.iter().all(|c| (c.z - z).abs() < 1e-6),
                "椭圆各顶点共面"
            );
            assert!((z - (BOARD_TOP_Z + 0.02)).abs() < 1e-5);
        }
        assert_eq!(
            outer.corners[0].z, inner.corners[0].z,
            "两椭圆 z 必须完全相等"
        );
        for (o, i) in outer.corners.iter().zip(inner.corners.iter()) {
            let r_outer = ((o.x - SOCKET_X).powi(2) + o.y.powi(2)).sqrt();
            let r_inner = ((i.x - SOCKET_X).powi(2) + i.y.powi(2)).sqrt();
            assert!(r_inner < r_outer, "内层顶点应全部落在外层内");
        }
    }

    #[test]
    fn board_has_bevel_trapezoids_and_grain_lines() {
        let out = FireDrillSim::new().output();
        let bevels: Vec<_> = out
            .scene
            .polygons
            .iter()
            .filter(|p| p.color == COLOR_BOARD_BEVEL)
            .collect();
        assert_eq!(bevels.len(), 4, "四块梯形倒角斜面");
        for p in bevels {
            assert_eq!(p.corners.len(), 4, "倒角必须是梯形（四边形）");
            let zmax = p
                .corners
                .iter()
                .map(|c| c.z)
                .fold(f32::NEG_INFINITY, f32::max);
            let zmin = p.corners.iter().map(|c| c.z).fold(f32::INFINITY, f32::min);
            assert!((zmax - BOARD_TOP_Z).abs() < 1e-4);
            assert!((zmin - (BOARD_TOP_Z - BOARD_BEVEL_DROP)).abs() < 1e-4);
        }
        let grain: Vec<_> = out
            .scene
            .lines
            .iter()
            .filter(|l| l.color == COLOR_BOARD_GRAIN)
            .collect();
        assert!(grain.len() >= 5, "木纹线条数不足: {}", grain.len());
        assert!(grain.iter().all(|l| l.width <= 0.1), "木纹线宽应 ≤ 0.1");
    }

    #[test]
    fn spindle_is_tapered_frustum_not_spheres() {
        let out = FireDrillSim::new().output();
        assert!(
            !out.scene
                .spheres
                .iter()
                .any(|s| s.color == COLOR_WOOD || s.color == COLOR_WOOD_LIGHT),
            "木棍不再是球串"
        );
        let wood_quads: Vec<_> = out
            .scene
            .polygons
            .iter()
            .filter(|p| {
                (p.color == COLOR_WOOD || p.color == COLOR_WOOD_LIGHT)
                    && p.corners.len() == 4
                    && p.corners.iter().all(|c| c.z <= SPINDLE_TOP_Z + 1e-4)
            })
            .collect();
        assert_eq!(
            wood_quads.len(),
            SPINDLE_SEGMENTS * 2,
            "两段 16 段环带（下段 + 上段）"
        );
        let radius_at = |p: &Polygon, z: f32| -> f32 {
            let cx = spindle_x(z, 0.0);
            let radii: Vec<f32> = p
                .corners
                .iter()
                .filter(|c| (c.z - z).abs() < 1e-4)
                .map(|c| ((c.x - cx).powi(2) + c.y.powi(2)).sqrt())
                .collect();
            assert_eq!(radii.len(), 2, "环带四边形在给定 z 上应有两个顶点");
            (radii[0] + radii[1]) * 0.5
        };
        let mid_z = (BOARD_TOP_Z + SPINDLE_TOP_Z) * 0.5;
        let band = |z_lo: f32, z_hi: f32| -> &Polygon {
            wood_quads
                .iter()
                .copied()
                .find(|p| {
                    let zmin = p.corners.iter().map(|c| c.z).fold(f32::INFINITY, f32::min);
                    let zmax = p
                        .corners
                        .iter()
                        .map(|c| c.z)
                        .fold(f32::NEG_INFINITY, f32::max);
                    (zmin - z_lo).abs() < 1e-4 && (zmax - z_hi).abs() < 1e-4
                })
                .expect("环带面")
        };
        let lower = band(BOARD_TOP_Z, mid_z);
        assert!(
            radius_at(lower, BOARD_TOP_Z) > radius_at(lower, mid_z),
            "木棍下粗上细"
        );
        let upper = band(mid_z, SPINDLE_TOP_Z);
        assert!(
            radius_at(upper, mid_z) > radius_at(upper, SPINDLE_TOP_Z),
            "木棍下粗上细"
        );
        assert!(
            radius_at(lower, BOARD_TOP_Z) > radius_at(upper, SPINDLE_TOP_Z),
            "底环半径 > 顶环半径"
        );
    }

    /// Whether the polygon is convex (all turns share one Newell normal).
    fn polygon_is_convex(corners: &[Vec3]) -> bool {
        if corners.len() < 3 {
            return false;
        }
        let n = corners.len();
        let mut normal = Vec3::ZERO;
        for i in 0..n {
            let a = corners[i];
            let b = corners[(i + 1) % n];
            normal.x += (a.y - b.y) * (a.z + b.z);
            normal.y += (a.z - b.z) * (a.x + b.x);
            normal.z += (a.x - b.x) * (a.y + b.y);
        }
        if normal.length_squared() < 1e-10 {
            return false;
        }
        (0..n).all(|i| {
            let a = corners[i];
            let b = corners[(i + 1) % n];
            let c = corners[(i + 2) % n];
            (b - a).cross(c - b).dot(normal) >= -1e-4
        })
    }

    /// Whether the polygon's xz projection is star-shaped with respect to its
    /// first corner: the fan of triangles (0, k, k+1) has one winding and exactly
    /// covers the polygon area, so egui's fan triangulation is safe.
    fn star_shaped_from_first(corners: &[Vec3]) -> bool {
        if corners.len() < 4 || corners.iter().any(|c| !c.is_finite()) {
            return false;
        }
        let n = corners.len();
        let p0 = corners[0];
        let mut fan = 0.0_f32;
        let mut sign = 0.0_f32;
        for k in 1..n - 1 {
            let a = corners[k] - p0;
            let b = corners[k + 1] - p0;
            let cross = a.x * b.z - a.z * b.x;
            if cross.abs() < 1e-6 {
                return false;
            }
            if sign == 0.0 {
                sign = cross.signum();
            } else if cross * sign < 0.0 {
                return false;
            }
            fan += cross.abs() * 0.5;
        }
        let mut area = 0.0_f32;
        for i in 0..n {
            let a = corners[i];
            let b = corners[(i + 1) % n];
            area += a.x * b.z - b.x * a.z;
        }
        let area = area.abs() * 0.5;
        area > 1e-6 && (fan - area).abs() <= 1e-3 * area.max(1.0)
    }

    /// Mean distance of the corners from their centroid (a simple size metric).
    fn mean_corner_radius(p: &Polygon) -> f32 {
        let n = p.corners.len() as f32;
        let cx = p.corners.iter().map(|c| c.x).sum::<f32>() / n;
        let cy = p.corners.iter().map(|c| c.y).sum::<f32>() / n;
        let cz = p.corners.iter().map(|c| c.z).sum::<f32>() / n;
        p.corners
            .iter()
            .map(|c| ((c.x - cx).powi(2) + (c.y - cy).powi(2) + (c.z - cz).powi(2)).sqrt())
            .sum::<f32>()
            / n
    }

    /// Dust fragments are the 5-sided opaque tan/dark polygons on the board.
    fn dust_faces(out: &SimOutput) -> Vec<&Polygon> {
        out.scene
            .polygons
            .iter()
            .filter(|p| {
                p.corners.len() == 5
                    && p.color.a == 255
                    && p.color.r >= 92
                    && p.color.g >= 72
                    && p.color.b >= 54
                    && p.color.b <= 122
            })
            .collect()
    }

    /// Whether the four vertices form a convex quad (all turns share one normal).
    fn quad_is_convex(corners: &[Vec3]) -> bool {
        if corners.len() != 4 {
            return false;
        }
        let mut normal = Vec3::ZERO;
        for i in 0..4 {
            let a = corners[i];
            let b = corners[(i + 1) % 4];
            normal.x += (a.y - b.y) * (a.z + b.z);
            normal.y += (a.z - b.z) * (a.x + b.x);
            normal.z += (a.x - b.x) * (a.y + b.y);
        }
        if normal.length_squared() < 1e-10 {
            return false;
        }
        (0..4).all(|i| {
            let a = corners[i];
            let b = corners[(i + 1) % 4];
            let c = corners[(i + 2) % 4];
            (b - a).cross(c - b).dot(normal) >= -1e-4
        })
    }

    fn is_tinder_color(color: Rgba) -> bool {
        color == COLOR_TINDER_DRY || color == COLOR_TINDER_TIP || color == COLOR_TINDER_CHAR
    }

    fn tinder_max_z(out: &SimOutput) -> f32 {
        out.scene
            .polygons
            .iter()
            .filter(|p| is_tinder_color(p.color))
            .flat_map(|p| p.corners.iter())
            .map(|c| c.z)
            .fold(f32::NEG_INFINITY, f32::max)
    }

    #[test]
    fn tinder_is_fiber_bundle_with_fluff_and_rope() {
        let out = FireDrillSim::new().output();
        let tinder_faces: Vec<&Polygon> = out
            .scene
            .polygons
            .iter()
            .filter(|p| is_tinder_color(p.color))
            .collect();
        assert!(
            tinder_faces.len() >= TINDER_FIBERS * TINDER_FIBER_SEGMENTS * 4,
            "火绒色系面数 {} 不足 14×12",
            tinder_faces.len()
        );
        let dry = out
            .scene
            .polygons
            .iter()
            .filter(|p| p.color == COLOR_TINDER_DRY)
            .count();
        let tip = out
            .scene
            .polygons
            .iter()
            .filter(|p| p.color == COLOR_TINDER_TIP)
            .count();
        assert_eq!(dry, TINDER_FIBERS * 2 * 4, "下端两段为干草色");
        assert_eq!(
            tip,
            TINDER_FIBERS * 4 + TINDER_FIBERS * TINDER_FLUFF_PER_FIBER * 4,
            "顶段 4×14 + 绒毛 28×4 为浅色"
        );
        let rope = out
            .scene
            .polygons
            .iter()
            .filter(|p| p.color == COLOR_ROPE)
            .count();
        assert_eq!(rope, 12, "扎绳 12 段环");
        assert!(
            tinder_faces
                .iter()
                .all(|p| p.corners.len() == 4 && p.corners.iter().all(|c| c.is_finite())),
            "火绒面均为有限顶点的四边形"
        );
        assert!(
            tinder_faces.iter().all(|p| quad_is_convex(&p.corners)),
            "火绒面必须全部是凸四边形"
        );

        let pts: Vec<Vec3> = tinder_faces
            .iter()
            .flat_map(|p| p.corners.iter().copied())
            .collect();
        let z_min = pts.iter().map(|p| p.z).fold(f32::INFINITY, f32::min);
        let z_max = pts.iter().map(|p| p.z).fold(f32::NEG_INFINITY, f32::max);
        assert!(
            (z_min - TINDER_ROPE_Z).abs() < 1e-3,
            "纤维从束腰高度起：{z_min}"
        );
        assert!(
            z_max - z_min > TINDER_FIBER_LEN * 0.8,
            "纤维向上伸展：{}",
            z_max - z_min
        );
        let horiz =
            |p: &Vec3| ((p.x - TINDER_CENTER.0).powi(2) + (p.y - TINDER_CENTER.1).powi(2)).sqrt();
        let bottom_max = pts
            .iter()
            .filter(|p| p.z <= TINDER_ROPE_Z + 0.5)
            .map(horiz)
            .fold(0.0_f32, f32::max);
        let top_max = pts
            .iter()
            .filter(|p| p.z >= TINDER_ROPE_Z + TINDER_FIBER_LEN * 0.8)
            .map(horiz)
            .fold(0.0_f32, f32::max);
        assert!(
            top_max > bottom_max * 1.5,
            "顶部散开半径 {top_max} 应大于底部 {bottom_max} 的 1.5 倍"
        );
        assert!(out.scene.spheres.is_empty(), "idle 无球");
    }

    #[test]
    fn lit_fire_chars_tinder_from_bottom_and_shrinks() {
        let mut sim = FireDrillSim::new();
        assert_eq!(sim.tinder_fuel(), 1.0, "未点燃时燃料为满");
        rub_to_ember(&mut sim);
        while !sim.lit {
            sim.trigger_action("blow").unwrap();
            for _ in 0..36 {
                sim.step(1.0 / 120.0);
            }
        }
        assert!(sim.lit_at.is_some(), "点燃时记录 lit_at");
        let top_at_lit = tinder_max_z(&sim.output());
        assert!(sim.tinder_fuel() > 0.9, "刚点燃燃料仍接近满");

        while sim.burn() < 0.5 {
            sim.step(0.05);
        }
        let out = sim.output();
        let char_faces: Vec<&Polygon> = out
            .scene
            .polygons
            .iter()
            .filter(|p| p.color == COLOR_TINDER_CHAR)
            .collect();
        assert!(
            !char_faces.is_empty(),
            "burn≈0.5 时应出现炭化面（front≈0.8 越过下两段中心）"
        );
        let char_min_z = char_faces
            .iter()
            .flat_map(|p| p.corners.iter())
            .map(|c| c.z)
            .fold(f32::INFINITY, f32::min);
        assert!(
            char_min_z < TINDER_ROPE_Z + 1.0,
            "炭化从束腰底部开始：{char_min_z}"
        );
        let dry_max_z = out
            .scene
            .polygons
            .iter()
            .filter(|p| p.color == COLOR_TINDER_DRY || p.color == COLOR_TINDER_TIP)
            .flat_map(|p| p.corners.iter())
            .map(|c| c.z)
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(
            dry_max_z > TINDER_ROPE_Z + TINDER_FIBER_LEN * 0.8,
            "顶部仍是干草/浅色：{dry_max_z}"
        );
        let fuel_half = sim.tinder_fuel();
        assert!(
            (0.4..0.6).contains(&fuel_half),
            "半程燃料约 0.5：{fuel_half}"
        );

        while sim.burn() < 0.9 {
            sim.step(0.05);
        }
        let out = sim.output();
        let top_after = tinder_max_z(&out);
        assert!(
            top_after < top_at_lit * 0.7,
            "烧尽时火绒顶显著降低：{top_after} vs {top_at_lit}"
        );
        assert!(sim.tinder_fuel() < 0.3, "烧尽时燃料 < 0.3");
    }

    #[test]
    fn polygon_budget_stays_within_600() {
        let poly_count = |sim: &FireDrillSim| -> usize {
            let out = sim.output();
            out.scene.polygons.len() + out.scene.unlit_polygons.len()
        };
        let idle = FireDrillSim::new();
        assert!(poly_count(&idle) <= 600, "idle {}", poly_count(&idle));

        let mut smoking = FireDrillSim::new();
        for _ in 0..360 {
            rub_frame(&mut smoking, 10.0);
        }
        assert!(
            smoking.temp_c > SMOKE_TEMP_C && smoking.temp_c < EMBER_TEMP_C,
            "temp {}",
            smoking.temp_c
        );
        assert!(
            poly_count(&smoking) <= 600,
            "smoking {}",
            poly_count(&smoking)
        );

        let mut ember = FireDrillSim::new();
        rub_to_ember(&mut ember);
        assert!(ember.ember.is_some());
        assert!(poly_count(&ember) <= 600, "ember {}", poly_count(&ember));

        let mut lit = FireDrillSim::new();
        rub_to_ember(&mut lit);
        while !lit.lit {
            lit.trigger_action("blow").unwrap();
            for _ in 0..36 {
                lit.step(1.0 / 120.0);
            }
        }
        assert!(poly_count(&lit) <= 600, "lit {}", poly_count(&lit));
    }

    #[test]
    fn smoking_scene_has_translucent_smoke() {
        let mut sim = FireDrillSim::new();
        for _ in 0..360 {
            rub_frame(&mut sim, 10.0); // 约 3 s：250°C 左右，冒烟未出火种
        }
        assert!(
            sim.temp_c > SMOKE_TEMP_C && sim.temp_c < EMBER_TEMP_C,
            "temp {}",
            sim.temp_c
        );
        let out = sim.output();
        let smoke: Vec<&Polygon> = out
            .scene
            .unlit_polygons
            .iter()
            .filter(|p| (p.color.r, p.color.g, p.color.b) == COLOR_SMOKE_RGB)
            .collect();
        assert_eq!(
            smoke.len(),
            SMOKE_COUNT * SMOKE_LAYERS.len(),
            "10 团 × 3 层免光照半透明烟团"
        );
        assert!(
            smoke.iter().all(|p| p.color.a < 255),
            "烟团必须是半透明（a < 255）"
        );
        assert!(
            !out.scene
                .polygons
                .iter()
                .any(|p| (p.color.r, p.color.g, p.color.b) == COLOR_SMOKE_RGB),
            "烟只在免光照通道，不进受光 polygons"
        );
        assert!(
            !out.scene
                .spheres
                .iter()
                .any(|s| (s.color.r, s.color.g, s.color.b) == COLOR_SMOKE_RGB),
            "烟不再是球"
        );
        assert!(out.scene.spheres.is_empty(), "冒烟态不应有球");
        assert!(sim.ember.is_none());
    }

    #[test]
    fn smoke_puffs_are_star_shaped_unlit_polygons() {
        let mut sim = FireDrillSim::new();
        for _ in 0..360 {
            rub_frame(&mut sim, 10.0);
        }
        let out = sim.output();
        assert_eq!(
            out.scene.unlit_polygons.len(),
            SMOKE_COUNT * SMOKE_LAYERS.len()
        );
        for p in &out.scene.unlit_polygons {
            assert_eq!(p.corners.len(), 7, "烟团为 7 边形星形轮廓");
            assert!(p.corners.iter().all(|c| c.is_finite()), "烟顶点有限");
            let y = p.corners[0].y;
            assert!(
                p.corners.iter().all(|c| (c.y - y).abs() < 1e-5),
                "billboard 在 xz 平面（y 固定）"
            );
            assert!(
                star_shaped_from_first(&p.corners),
                "烟团必须对第 0 角星形（扇形三角化安全）"
            );
            assert_eq!((p.color.r, p.color.g, p.color.b), COLOR_SMOKE_RGB);
            assert!(p.color.a < 255, "半透明");
        }
        // 每团 3 层嵌套：外层半径大 alpha 大，内层半径小 alpha 小。
        for i in 0..SMOKE_COUNT {
            let layers =
                &out.scene.unlit_polygons[i * SMOKE_LAYERS.len()..(i + 1) * SMOKE_LAYERS.len()];
            let radii: Vec<f32> = layers.iter().map(mean_corner_radius).collect();
            assert!(
                radii[0] > radii[1] && radii[1] > radii[2],
                "层嵌套缩放应递减: {radii:?}"
            );
            let alphas: Vec<u8> = layers.iter().map(|p| p.color.a).collect();
            assert!(
                alphas[0] > alphas[1] && alphas[1] > alphas[2],
                "alpha 随层递减: {alphas:?}"
            );
        }
        for (idx, p) in out.scene.unlit_polygons.iter().enumerate() {
            let l = idx % SMOKE_LAYERS.len();
            let base = SMOKE_LAYER_ALPHA[l] as f32;
            assert!(
                (0.55 * base - 1.0..=base).contains(&(p.color.a as f32)),
                "层 {l} alpha {} 应在 {base} 的 fade 衰减范围内",
                p.color.a
            );
        }
    }

    #[test]
    fn ember_scene_has_charcoal_chunks_and_breathing_glow() {
        let mut sim = FireDrillSim::new();
        rub_to_ember(&mut sim);
        assert!(sim.ember.is_some());
        sim.time = 0.0;
        let out = sim.output();
        let chunks: Vec<&Polygon> = out
            .scene
            .polygons
            .iter()
            .filter(|p| p.color == COLOR_EMBER_CHAR)
            .collect();
        assert_eq!(chunks.len(), EMBER_CHARKS, "缺口处应有 6 块暗色碎炭");
        for p in &chunks {
            assert!(
                (5..=6).contains(&p.corners.len()),
                "碎炭为 5–6 顶点不规则多边形: {}",
                p.corners.len()
            );
            assert!(p.corners.iter().all(|c| c.is_finite()));
            assert!(polygon_is_convex(&p.corners), "碎炭必须为凸多边形");
            assert!(
                p.corners
                    .iter()
                    .all(|c| c.z >= BOARD_TOP_Z + 0.1 - 1e-4 && c.z <= BOARD_TOP_Z + 0.9 + 1e-4),
                "碎炭平铺/微倾在板面 z in [zt+0.1, zt+0.9]"
            );
        }
        let glows: Vec<&Polygon> = out
            .scene
            .polygons
            .iter()
            .filter(|p| (p.color.r, p.color.g, p.color.b) == EMBER_GLOW_RGB)
            .collect();
        assert_eq!(glows.len(), 1, "缝隙中 1 块发光多边形");
        let glow = glows[0];
        assert_eq!(glow.corners.len(), 5, "发光体为凸五边形");
        assert!(glow.corners.iter().all(|c| c.is_finite()));
        assert!(polygon_is_convex(&glow.corners));
        assert!(glow.color.a < 255, "发光体带呼吸 alpha");
        assert!(
            glow.corners
                .iter()
                .all(|c| c.z >= BOARD_TOP_Z + 0.1 - 1e-4 && c.z <= BOARD_TOP_Z + 0.9 + 1e-4),
            "发光体嵌在炭堆高度范围内"
        );
        assert!(
            !out.scene
                .spheres
                .iter()
                .any(|s| (s.color.r, s.color.g, s.color.b) == (255, 120, 40)),
            "旧 COLOR_EMBER 球已移除"
        );
        assert!(out.scene.spheres.is_empty(), "火种态无球");

        let alpha_at = |sim: &mut FireDrillSim, time: f64| -> u8 {
            sim.time = time;
            sim.output()
                .scene
                .polygons
                .iter()
                .find(|p| (p.color.r, p.color.g, p.color.b) == EMBER_GLOW_RGB)
                .expect("发光多边形")
                .color
                .a
        };
        let dim = alpha_at(&mut sim, 0.0);
        let bright = alpha_at(&mut sim, std::f64::consts::FRAC_PI_2 / 6.0);
        assert_eq!(dim, 195, "a = 150 + 90*(0.5 + 0.5*sin(0))");
        assert_eq!(bright, 240, "a = 150 + 90*(0.5 + 0.5*sin(π/2))");
        assert_ne!(dim, bright, "不同 time 发光 alpha 不同（呼吸）");
    }

    #[test]
    fn dust_fragments_grow_continuously_not_in_integer_steps() {
        let luminance =
            |p: &Polygon| -> f32 { (p.color.r as f32 + p.color.g as f32 + p.color.b as f32) / 3.0 };
        let absent_luminance =
            (COLOR_DUST.r as f32 + COLOR_DUST.g as f32 + COLOR_DUST.b as f32) / 3.0;
        let mut prev_count = 0usize;
        let mut prev_size = 0.0_f32;
        let mut prev_brightness = f32::INFINITY;
        for amount in [0.05_f64, 0.2, 0.5, 0.9] {
            let mut sim = FireDrillSim::new();
            sim.char_amount = amount;
            let out = sim.output();
            let faces = dust_faces(&out);
            assert_eq!(
                faces.len(),
                (amount * DUST_MAX as f64).ceil() as usize,
                "char={amount} 时灰尘碎屑数量"
            );
            assert!(
                faces.len() > prev_count,
                "char={amount} 时数量应递增: {} vs {prev_count}",
                faces.len()
            );
            assert!(
                faces.iter().all(|p| polygon_is_convex(&p.corners)),
                "灰尘碎屑必须为凸多边形"
            );
            // 按 24 个布局槽位取平均：未出现的槽位尺寸记 0、颜色仍是未炭化的
            // COLOR_DUST 浅色，这样数量/平均尺寸/平均亮度都随 char_amount 平滑单调变化。
            let avg_size =
                faces.iter().map(|p| mean_corner_radius(p)).sum::<f32>() / DUST_MAX as f32;
            assert!(
                avg_size > prev_size,
                "char={amount} 时平均尺寸应递增: {avg_size} vs {prev_size}"
            );
            let total_brightness: f32 = faces.iter().map(|p| luminance(p)).sum();
            let avg_brightness = (total_brightness
                + (DUST_MAX - faces.len()) as f32 * absent_luminance)
                / DUST_MAX as f32;
            assert!(
                avg_brightness < prev_brightness,
                "char={amount} 时平均亮度应递减（变深）: {avg_brightness} vs {prev_brightness}"
            );
            prev_count = faces.len();
            prev_size = avg_size;
            prev_brightness = avg_brightness;
        }

        // 同一可见块数下，最后那块小碎屑仍在连续变大变深，而不是按整数块跳变。
        let mut a = FireDrillSim::new();
        a.char_amount = 0.21; // 5.04 块：第 6 块只有 0.04
        let mut b = FireDrillSim::new();
        b.char_amount = 0.249; // 5.976 块：第 6 块接近满尺寸
        let out_a = a.output();
        let out_b = b.output();
        let fa = dust_faces(&out_a);
        let fb = dust_faces(&out_b);
        assert_eq!(fa.len(), 6);
        assert_eq!(fb.len(), fa.len(), "同一整数块数");
        assert!(
            mean_corner_radius(fb.last().unwrap()) > mean_corner_radius(fa.last().unwrap()),
            "最后一块应随 char_amount 连续变大"
        );
        assert!(
            luminance(fb.last().unwrap()) < luminance(fa.last().unwrap()),
            "最后一块应随 char_amount 连续变深"
        );
    }

    #[test]
    fn lit_scene_adds_flame_polygons_and_glow() {
        let mut sim = FireDrillSim::new();
        rub_to_ember(&mut sim);
        let base = sim.output().scene.polygons.len();
        while !sim.lit {
            sim.trigger_action("blow").unwrap();
            for _ in 0..36 {
                sim.step(1.0 / 120.0);
            }
        }
        let out = sim.output();
        assert!(
            out.scene.polygons.len() >= base + 97,
            "3D 火焰本体（96 环节四边形 + 底面）+ 火舌增量不足: {} vs {}",
            out.scene.polygons.len(),
            base
        );
        assert!(
            out.scene
                .spheres
                .iter()
                .any(|s| s.color == COLOR_FLAME_GLOW),
            "火焰上升火星"
        );
        assert!(
            out.scene.labels.iter().any(|l| l.text.contains("内焰")),
            "内焰标注"
        );
        assert!(
            out.scene.labels.iter().any(|l| l.text.contains("外焰")),
            "外焰标注"
        );
    }

    #[test]
    fn lit_scene_flame_is_3d_banded_revolution_with_labels() {
        let mut sim = FireDrillSim::new();
        rub_to_ember(&mut sim);
        let base = sim.output().scene.polygons.len();
        while !sim.lit {
            sim.trigger_action("blow").unwrap();
            for _ in 0..36 {
                sim.step(1.0 / 120.0);
            }
        }
        let out = sim.output();
        assert!(
            out.scene.polygons.len() >= base + 97,
            "点燃后至少新增 97 个火焰/火舌多边形: {} vs {}",
            out.scene.polygons.len(),
            base
        );
        let band_faces: Vec<&Polygon> = out
            .scene
            .polygons
            .iter()
            .filter(|p| COLOR_FLAME_BANDS.contains(&p.color))
            .collect();
        for (k, color) in COLOR_FLAME_BANDS.iter().enumerate() {
            let count = band_faces.iter().filter(|p| p.color == *color).count();
            assert!(
                count >= FLAME_SEGMENTS,
                "带 {k} 至少 {FLAME_SEGMENTS} 面（12 段环带），实际 {count}"
            );
        }
        let faces = flame_faces(&out);
        assert_eq!(
            faces
                .iter()
                .filter(|p| p.color == FLAME_TONGUE_COLOR)
                .count(),
            FLAME_TONGUE_COUNT,
            "3 片小火舌"
        );
        assert!(
            faces
                .iter()
                .all(|p| p.corners.iter().all(|c| c.is_finite())),
            "火焰顶点必须有限"
        );
        let band_quads: Vec<&Polygon> = band_faces
            .iter()
            .copied()
            .filter(|p| p.corners.len() == 4)
            .collect();
        assert_eq!(
            band_quads.len(),
            FLAME_BANDS * FLAME_SEGMENTS,
            "8 带 × 12 段环带四边形"
        );
        assert!(
            band_quads.iter().all(|p| quad_is_convex(&p.corners)),
            "火焰环带四边形必须凸（扇形三角化安全）"
        );

        // 9 个高度环：底部宽、顶部尖。
        let mut z_levels: Vec<f32> = band_faces
            .iter()
            .flat_map(|p| p.corners.iter())
            .map(|c| c.z)
            .collect();
        z_levels.sort_by(f32::total_cmp);
        z_levels.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
        assert_eq!(
            z_levels.len(),
            FLAME_BANDS + 1,
            "8 带应有 9 圈高度: {z_levels:?}"
        );
        let (cx, cy) = TINDER_CENTER;
        let ring_radius = |z: f32| -> f32 {
            let pts: Vec<&Vec3> = band_faces
                .iter()
                .flat_map(|p| p.corners.iter())
                .filter(|c| (c.z - z).abs() < 1e-4)
                .collect();
            let n = pts.len() as f32;
            let mean_x = pts.iter().map(|p| p.x).sum::<f32>() / n;
            let mean_y = pts.iter().map(|p| p.y).sum::<f32>() / n;
            pts.iter()
                .map(|p| ((p.x - mean_x).powi(2) + (p.y - mean_y).powi(2)).sqrt())
                .fold(0.0_f32, f32::max)
        };
        let bottom_r = ring_radius(z_levels[0]);
        let top_r = ring_radius(*z_levels.last().unwrap());
        assert!(
            bottom_r > top_r * 5.0,
            "底圈半径 {bottom_r} 应远大于顶圈 {top_r}"
        );
        let z_max = z_levels.last().copied().unwrap();
        assert!(
            z_max > BOARD_TOP_Z + FLAME_HEIGHT * 0.8,
            "火焰最高点 {z_max} 应明显高于板面"
        );

        // 标注：内焰靠底、外焰靠尖，色/字号按 plan。
        assert_eq!(out.scene.labels.len(), 2, "点燃时恰好 2 条火焰标注");
        let inner = out
            .scene
            .labels
            .iter()
            .find(|l| l.text == "内焰（最热）")
            .expect("内焰标注");
        let outer = out
            .scene
            .labels
            .iter()
            .find(|l| l.text == "外焰（最冷）")
            .expect("外焰标注");
        assert!(inner.at.z < outer.at.z, "内焰标注靠底、外焰靠尖");
        assert_eq!(inner.color, Rgba::rgb(120, 70, 20));
        assert_eq!(outer.color, Rgba::rgb(120, 45, 30));
        assert_eq!(inner.size, 12.0);
        assert_eq!(outer.size, 12.0);
        assert!((inner.at.x - (cx + 2.3)).abs() < 1e-4);
        assert!((outer.at.x - (cx + 1.7)).abs() < 1e-4);
        assert!((inner.at.y - (cy - 0.4)).abs() < 1e-4);
        assert!((outer.at.y - (cy - 0.4)).abs() < 1e-4);

        // METADATA note 追加教学句，并保留示意动画说明。
        let note = sim.metadata().note;
        assert!(note.contains("内焰最热"), "note 教学句");
        assert!(note.contains("外焰最冷"), "note 教学句");
        assert!(note.contains("火焰为示意动画"), "保留示意动画说明");
    }

    #[test]
    fn flame_jitter_is_deterministic_function_of_time() {
        let mut sim = FireDrillSim::new();
        light_tinder(&mut sim);
        // 固定燃料（burn 相同）、只改变 time，单独检验抖动/摇摆。
        sim.time = 10.0;
        sim.lit_at = Some(8.0);
        let first = sim.output();
        let second = sim.output();
        let first_faces: Vec<Polygon> = first
            .scene
            .polygons
            .iter()
            .filter(|p| COLOR_FLAME_BANDS.contains(&p.color))
            .cloned()
            .collect();
        let second_faces: Vec<Polygon> = second
            .scene
            .polygons
            .iter()
            .filter(|p| COLOR_FLAME_BANDS.contains(&p.color))
            .cloned()
            .collect();
        assert!(!first_faces.is_empty());
        assert_eq!(first_faces, second_faces, "同一 time 两次输出逐顶点相等");

        sim.time = 10.4;
        sim.lit_at = Some(8.4);
        let later = sim.output();
        let later_faces: Vec<Polygon> = later
            .scene
            .polygons
            .iter()
            .filter(|p| COLOR_FLAME_BANDS.contains(&p.color))
            .cloned()
            .collect();
        assert_ne!(first_faces, later_faces, "不同 time 的半径抖动/摇摆不同");
    }

    #[test]
    fn flame_shrinks_as_tinder_burns_out() {
        let mut sim = FireDrillSim::new();
        light_tinder(&mut sim);
        let full = sim.output();
        let full_faces = flame_faces(&full);
        let full_span = flame_z_span(&full_faces);
        assert!(
            full_span > FLAME_HEIGHT * 0.8,
            "点燃时火焰满高：{full_span}"
        );

        while sim.burn() < 0.5 {
            sim.step(0.05);
        }
        let half = sim.output();
        let half_faces = flame_faces(&half);
        let half_span = flame_z_span(&half_faces);
        assert!(
            half_span < full_span * 0.7,
            "半程火焰明显变矮：{half_span} vs {full_span}"
        );

        while sim.burn() < 1.0 {
            sim.step(0.05);
        }
        assert!(sim.lit, "燃料烧尽后物理 sim.lit 仍为 true");
        let burnt = sim.output();
        assert!(flame_faces(&burnt).is_empty(), "烧尽后不再画火焰/火舌");
        assert!(
            !burnt
                .scene
                .labels
                .iter()
                .any(|l| l.text.contains("内焰") || l.text.contains("外焰")),
            "烧尽后无内焰/外焰标注"
        );
        assert!(
            !burnt
                .scene
                .spheres
                .iter()
                .any(|s| s.color == COLOR_FLAME_GLOW),
            "烧尽后无火星"
        );
    }

    #[test]
    fn reset_regenerates_dust_and_tinder_layouts() {
        let mut a = FireDrillSim::new();
        let mut b = FireDrillSim::new();
        a.reset(3);
        b.reset(3);
        assert_eq!(a.dust_offsets.len(), DUST_MAX);
        assert_eq!(a.dust_offsets, b.dust_offsets);
        assert!(a.dust_offsets.iter().all(|o| o.is_finite()));
        assert_eq!(a.tinder_fibers.len(), TINDER_FIBERS);
        assert_eq!(a.tinder_fibers, b.tinder_fibers);
        assert!(a.tinder_fibers.iter().all(|f| {
            f.angle.is_finite()
                && f.radius.is_finite()
                && f.height.is_finite()
                && f.lean.is_finite()
        }));
    }

    #[test]
    fn catalog_exposes_fire_drill_next_to_water() {
        let catalog = crate::catalog();
        let index = catalog
            .iter()
            .position(|d| d.metadata.id == "fire_drill")
            .expect("fire_drill in catalog");
        assert_eq!(catalog[index].metadata.subject, sci_core::Subject::Physics);
        assert_eq!(
            catalog[index - 1].metadata.id,
            "water",
            "与水的三态变化同属热学组"
        );
        let sim = (catalog[index].factory)();
        assert_eq!(sim.metadata(), catalog[index].metadata);
    }

    #[test]
    fn board_has_ground_contact_shadow() {
        let sim = FireDrillSim::new();
        let out = sim.output();
        assert_eq!(out.scene.shadows.len(), 1);
        let shadow = out.scene.shadows[0];
        assert_eq!(shadow.center, Vec3::new(0.0, 0.0, 0.0));
        assert!((shadow.radius_x - BOARD_HALF_X * 1.05).abs() < 1e-4);
        assert!((shadow.radius_y - BOARD_HALF_Y * 1.05).abs() < 1e-4);
        assert_eq!(shadow.alpha, 90);
    }
}
