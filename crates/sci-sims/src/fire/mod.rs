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
    ActionSpec, CameraPreset, Chart, ParamSet, ParamSpec, Polygon, Readout, ReferenceLine, Rgba,
    Scene3D, Series, SimError, SimMetadata, SimOutput, SimRng, Simulation, Sphere, Subject, Vec3,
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
    note: "小知识：摩擦生热的本质是**克服摩擦力做功，机械能转化为内能**——搓动距离越长、压力越大，产生的热量越多（Q = μ·F·d）。钻木取火正是远古人类利用这条原理：搓到木头炭化 (~300°C) 产生火种，火种是保持高温的小炭堆，**吹气补充氧气**让它达到火绒的着火点，火绒（可燃物）就被点燃——燃烧三要素 (fire triangle)：可燃物、氧气、着火点，缺一不可。没有火种光吹气是吹不出火的。教学简化：冒烟/火种温度阈值为示意值（真实木材炭化点约 250–350°C，钻木取火通常需数分钟，这里压缩到约 10 秒）；火焰为示意动画，不模拟燃烧化学反应与火势蔓延。",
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

pub(crate) const COLOR_EMBER: Rgba = Rgba::rgb(255, 120, 40);
const COLOR_FLAME_OUTER: Rgba = Rgba::rgb(249, 115, 22);
pub(crate) const COLOR_FLAME_GLOW: Rgba = Rgba::rgb(251, 146, 60);
pub(crate) const COLOR_SMOKE_RGB: (u8, u8, u8) = (148, 163, 184);
pub(crate) const DUST_MAX: usize = 24;
pub(crate) const EMBER_COUNT: usize = 5;

const BOARD_HALF_X: f32 = 11.0;
const BOARD_HALF_Y: f32 = 7.0;
const BOARD_TOP_Z: f32 = 1.2;
const SOCKET_X: f32 = -3.0;
const SPINDLE_TOP_Z: f32 = 13.4;
const SPINDLE_RADIUS: f32 = 0.9;
const SPINDLE_BEADS: usize = 14;
const CAP_RADIUS: f32 = 2.2;
const DUST_CENTER: (f32, f32) = (3.4, 0.0);
const DUST_RADIUS: f32 = 0.35;
const TINDER_CENTER: (f32, f32) = (7.5, 0.0);
const TINDER_BEADS: usize = 16;
const TINDER_RADIUS: f32 = 0.45;
const SMOKE_COUNT: usize = 10;
const FLAME_GLOW_COUNT: usize = 6;

const COLOR_BOARD_TOP: Rgba = Rgba::rgb(170, 120, 75);
const COLOR_BOARD_SIDE: Rgba = Rgba::rgb(140, 95, 55);
const COLOR_WOOD: Rgba = Rgba::rgb(150, 100, 60);
const COLOR_DUST: Rgba = Rgba::rgb(214, 178, 122);
const COLOR_TINDER: Rgba = Rgba::rgb(180, 140, 90);
const COLOR_SOCKET: Rgba = Rgba::rgb(60, 40, 25);
const COLOR_FLAME_MID: Rgba = Rgba::rgb(253, 224, 71);
const COLOR_FLAME_INNER: Rgba = Rgba::rgb(254, 240, 138);

/// A burning ember in the dust pile: it smolders for a limited lifetime that
/// decays (slower while blowing) independent of the contact temperature.
pub(crate) struct EmberState {
    pub(crate) life: f64,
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
    history: VecDeque<[f64; 2]>,
    dust_offsets: Vec<Vec3>,
    tinder_offsets: Vec<Vec3>,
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
            history: VecDeque::new(),
            dust_offsets: Vec::new(),
            tinder_offsets: Vec::new(),
        };
        sim.reset(0);
        sim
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
        // Board: top face + four side faces.
        let (hx, hy, zt) = (BOARD_HALF_X, BOARD_HALF_Y, BOARD_TOP_Z);
        scene.polygons.push(Polygon {
            corners: vec![
                Vec3::new(-hx, -hy, zt),
                Vec3::new(hx, -hy, zt),
                Vec3::new(hx, hy, zt),
                Vec3::new(-hx, hy, zt),
            ],
            color: COLOR_BOARD_TOP,
        });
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
                    Vec3::new(to.x, to.y, zt),
                    Vec3::new(from.x, from.y, zt),
                ],
                color: COLOR_BOARD_SIDE,
            });
        }

        // Spindle: beads leaning slightly while rubbing, plus the cap disc.
        let tilt =
            (0.10 * (self.rub_speed.clamp(0.0, 60.0) / 60.0) * (self.time * 8.0).sin()) as f32;
        for i in 0..SPINDLE_BEADS {
            let f = i as f32 / (SPINDLE_BEADS - 1) as f32;
            let z = BOARD_TOP_Z + f * (SPINDLE_TOP_Z - BOARD_TOP_Z);
            let x = SOCKET_X + tilt.sin() * (z - BOARD_TOP_Z);
            scene.spheres.push(Sphere {
                center: Vec3::new(x, 0.0, z),
                radius: SPINDLE_RADIUS,
                color: COLOR_WOOD,
            });
        }
        let top_x = SOCKET_X + tilt.sin() * (SPINDLE_TOP_Z - BOARD_TOP_Z);
        let mut cap = Vec::new();
        for k in 0..12 {
            let angle = k as f32 / 12.0 * std::f32::consts::TAU;
            cap.push(Vec3::new(
                top_x + angle.cos() * CAP_RADIUS,
                angle.sin() * CAP_RADIUS,
                SPINDLE_TOP_Z,
            ));
        }
        scene.polygons.push(Polygon {
            corners: cap,
            color: COLOR_WOOD,
        });

        // Socket hole in the board.
        scene.spheres.push(Sphere {
            center: Vec3::new(SOCKET_X, 0.0, BOARD_TOP_Z),
            radius: 1.1,
            color: COLOR_SOCKET,
        });

        // Dust pile: grows with charring; the ember glows inside it.
        let visible_dust = (self.char_amount * DUST_MAX as f64) as usize;
        for offset in self.dust_offsets.iter().take(visible_dust) {
            scene.spheres.push(Sphere {
                center: *offset,
                radius: DUST_RADIUS,
                color: COLOR_DUST,
            });
        }
        if self.ember.is_some() {
            for i in 0..EMBER_COUNT {
                let flicker = (self.time * 11.0 + i as f64 * 2.1).sin() as f32;
                scene.spheres.push(Sphere {
                    center: Vec3::new(
                        DUST_CENTER.0 + ((i % 3) as f32 - 1.0) * 0.5,
                        ((i / 3) as f32 - 0.5) * 0.4,
                        BOARD_TOP_Z + 0.4 + i as f32 * 0.25,
                    ),
                    radius: 0.4 + 0.12 * flicker,
                    color: COLOR_EMBER,
                });
            }
        }

        // Smoke rising from the socket while the contact point is hot.
        if self.temp_c > SMOKE_TEMP_C {
            for i in 0..SMOKE_COUNT {
                let phase = (self.time * 0.9 + i as f64 * 0.37) as f32;
                let z = 4.0 + (phase * 2.2) % 8.0;
                let fade = ((z - 4.0) / 8.0).clamp(0.0, 1.0);
                scene.spheres.push(Sphere {
                    center: Vec3::new(
                        SOCKET_X + (phase * 1.7).sin() * 1.5,
                        (phase * 1.3).sin() * 1.0,
                        z,
                    ),
                    radius: 0.5 + fade * 0.8,
                    color: Rgba::with_alpha(
                        COLOR_SMOKE_RGB.0,
                        COLOR_SMOKE_RGB.1,
                        COLOR_SMOKE_RGB.2,
                        (150.0 - fade * 90.0) as u8,
                    ),
                });
            }
        }

        // Tinder bundle beside the dust pile.
        for offset in &self.tinder_offsets {
            scene.spheres.push(Sphere {
                center: *offset,
                radius: TINDER_RADIUS,
                color: COLOR_TINDER,
            });
        }

        // Flame on the tinder once lit: three flickering layers + rising glow.
        if self.lit {
            let cx = TINDER_CENTER.0;
            let base_z = BOARD_TOP_Z + 0.5;
            let height = 8.0 + (self.time * 9.0).sin() as f32 * 1.2;
            for (color, h, w) in [
                (COLOR_FLAME_OUTER, height, 3.0),
                (COLOR_FLAME_MID, height * 0.6, 1.8),
                (COLOR_FLAME_INNER, height * 0.35, 1.0),
            ] {
                scene.polygons.push(Polygon {
                    corners: vec![
                        Vec3::new(cx - w * 0.5, 0.0, base_z),
                        Vec3::new(cx + w * 0.5, 0.0, base_z),
                        Vec3::new(cx, 0.0, base_z + h),
                    ],
                    color,
                });
            }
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
        self.history.clear();
        self.history.push_back([0.0, AMBIENT_C]);
        self.dust_offsets.clear();
        self.tinder_offsets.clear();
        for _ in 0..DUST_MAX {
            self.dust_offsets.push(Vec3::new(
                DUST_CENTER.0 + self.rng.gaussian() * 1.3,
                DUST_CENTER.1 + self.rng.gaussian() * 0.8,
                BOARD_TOP_Z + self.rng.unit_f32() * 1.6,
            ));
        }
        for _ in 0..TINDER_BEADS {
            self.tinder_offsets.push(Vec3::new(
                TINDER_CENTER.0 + self.rng.gaussian() * 1.1,
                TINDER_CENTER.1 + self.rng.gaussian() * 0.7,
                BOARD_TOP_Z + self.rng.unit_f32() * 0.9,
            ));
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
        assert_eq!(out.readouts.len(), 5);
        assert!(out.inset.is_none());
        assert!(out.panels.is_empty());
    }

    #[test]
    fn idle_scene_has_board_spindle_and_tinder() {
        let sim = FireDrillSim::new();
        let out = sim.output();
        assert_eq!(out.scene.polygons.len(), 6, "顶面 + 4 侧板 + 压板");
        assert!(out.scene.spheres.len() >= 30, "火棍珠 + 钻窝 + 火绒束");
        assert!(out.scene.spheres.iter().all(|s| s.color.a == 255));
        assert!(!out.scene.spheres.iter().any(|s| s.color == COLOR_EMBER));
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
        assert!(
            out.scene
                .spheres
                .iter()
                .any(|s| (s.color.r, s.color.g, s.color.b) == COLOR_SMOKE_RGB && s.color.a < 255),
            "应有半透明烟球"
        );
        assert!(sim.ember.is_none());
    }

    #[test]
    fn ember_scene_has_glowing_ember_spheres() {
        let mut sim = FireDrillSim::new();
        rub_to_ember(&mut sim);
        let out = sim.output();
        assert!(sim.ember.is_some());
        assert!(
            out.scene
                .spheres
                .iter()
                .filter(|s| s.color == COLOR_EMBER)
                .count()
                >= EMBER_COUNT,
            "缺口处应有闪烁的火种球"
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
        assert!(out.scene.polygons.len() >= base + 3, "火焰三层多边形");
        assert!(
            out.scene
                .spheres
                .iter()
                .any(|s| s.color == COLOR_FLAME_GLOW),
            "火焰上升光球"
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
}
