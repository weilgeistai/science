//! Yangtze River Delta alluvial plain: 3000 sand grains carried downstream by
//! a river into the sea, deflected to the right in the Northern Hemisphere by
//! the Coriolis force, building an asymmetric delta plain.
//!
//! The map is a horizontal plane (x east, y north, z elevation shown by small
//! spheres). The river flows east from x = -32 to the mouth at x = 6, widening
//! toward the estuary; beyond x = 6 is the sea. In the channel the Coriolis
//! parameter makes the southern (right-hand) side faster and adds a gentle
//! rightward drift; outside the mouth the outflow jet bends right and slows
//! down, so sand settles where the flow is slow -> more deposition on the
//! right/south side (and mirrored for negative Coriolis, symmetric for 0).

use std::collections::VecDeque;

use sci_core::{
    CameraPreset, Chart, Label, ParamSet, ParamSpec, Readout, Rgba, Scene3D, SceneImage,
    ScenePanel, Series, SimMetadata, SimOutput, SimRng, Simulation, Sphere, Subject,
    TEXTURE_DELTA_MAP, Vec3,
};

pub(crate) const METADATA: SimMetadata = SimMetadata {
    id: "yangtze_delta",
    title: "长三角冲积平原 (Yangtze Delta)",
    subject: Subject::Earth,
    branch: "河流地貌 (River Landforms)",
    tags: &[
        "地转偏向力 (Coriolis force)",
        "三角洲 (delta)",
        "泥沙沉积 (sediment deposition)",
    ],
    summary: "3000 颗沙子随长江 (Yangtze River) 水从上游 (upstream) 流到入海口 (river mouth)，看看地转偏向力 (Coriolis force) 怎样让冲积平原 (alluvial plain) 左右不对称。",
    hint: "拖动「地转偏向力 (Coriolis force)」滑块：+1 是北半球 (Northern Hemisphere)（面向下游水流向右偏，即南岸 south bank/右岸 right bank），-1 是南半球 (Southern Hemisphere)（向左偏，北岸 north bank/左岸 left bank），0 是不偏转；改完滑块可点「重置」重新开始。看 3000 颗沙子从上游一路东流，在入海口 (river mouth) 哪里减速落淤、冲积平原 (alluvial plain) 往哪边偏。",
    note: "小知识：在北半球 (Northern Hemisphere)，水平运动的水流会受到地转偏向力 (Coriolis force) 向右偏转（面向下游的右岸 right bank）。长江 (Yangtze River) 自西向东流入东海 (East China Sea)，右偏使主流线 (mainstream flow) 和挟沙水流 (sediment-laden flow) 偏向右岸（南岸 south bank），泥沙 (sediment) 在入海口 (river mouth) 流速减慢时更多地落淤在偏转的一侧，沙洲 (sandbar) 和冲积平原 (alluvial plain) 向这一侧伸展、左右不对称；南半球 (Southern Hemisphere) 则相反向左偏。长江口的历史沙洲由西北向东南（向右）呈雁行式 (en echelon) 排列，就是这种不对称的体现。模拟用 3000 颗沙粒在简化流场 (flow field) 中运动：河道 (channel) 里偏转一侧流速快、另一侧慢，河口射流 (river plume) 随地转偏向力弯曲，沙粒进入海中后按流速减慢程度逐渐沉降 (settling)（越慢越容易落淤），已沉积 (deposition) 的沙粒固定不动、堆成冲积平原；把滑块设为 0 可看到左右对称的对比。这是教学简化模型，忽略潮汐 (tide)、波浪 (wave)、河道分流 (channel bifurcation) 和人类工程等真实因素。",
    canvas_hint: "Shift/右键拖拽旋转视角 · 滚轮缩放 · 双击复位",
};

const PARAM_CORIOLIS: &str = "coriolis";
const CORIOLIS_DEFAULT: f64 = 1.0;
const CORIOLIS_MIN: f64 = -1.0;
const CORIOLIS_MAX: f64 = 1.0;

const PARTICLE_COUNT: usize = 3000;
const MAP_HALF_X: f32 = 32.0;
const MAP_HALF_Y: f32 = 20.0;
/// River mouth coastline: water for x >= MOUTH_X is open sea.
const MOUTH_X: f32 = 6.0;
/// Base river flow speed in Å/s.
const FLOW_SPEED: f32 = 3.0;
/// Settling hazard rate (per second) at zero flow speed in the sea.
const SETTLE_RATE: f32 = 0.35;
const DIFFUSION_CHANNEL: f32 = 0.10;
const DIFFUSION_SEA: f32 = 0.35;
/// Sand reaching this x is forced to settle so nothing leaves the map.
const MAX_SETTLE_X: f32 = 30.5;

const HISTORY_SAMPLE_DT: f64 = 0.25;
const HISTORY_MAX_POINTS: usize = 600;

const COLOR_LABEL: Rgba = Rgba::rgb(241, 245, 249);
const COLOR_LABEL_BANK: Rgba = Rgba::rgb(186, 230, 253);
const SAND_COLORS: [Rgba; 4] = [
    Rgba::rgb(240, 216, 160),
    Rgba::rgb(226, 198, 138),
    Rgba::rgb(248, 230, 184),
    Rgba::rgb(214, 184, 124),
];
const SAND_RADIUS: f32 = 0.36;
const COLOR_SOUTH_CHART: Rgba = Rgba::rgb(251, 146, 60);
const COLOR_NORTH_CHART: Rgba = Rgba::rgb(96, 165, 250);

/// River channel half-width at position x (matches the embedded map texture).
fn river_half_width(x: f32) -> f32 {
    if x <= -20.0 {
        3.0
    } else {
        let s = ((x + 20.0) / 26.0).clamp(0.0, 1.0);
        3.0 + 1.8 * s * s * (3.0 - 2.0 * s)
    }
}

/// Simplified flow field (vx, vy) in Å/s. `coriolis` > 0 deflects moving water
/// to the right (south, -y), as in the Northern Hemisphere.
fn flow_field(x: f32, y: f32, coriolis: f32) -> (f32, f32) {
    if x < MOUTH_X {
        let width = river_half_width(x).max(0.5);
        let ny = (y / width).clamp(-1.05, 1.05);
        // Right (south, ny = -1) is faster when coriolis > 0; left is slower.
        let profile = 0.5 - 0.5 * ny * coriolis;
        let speed = FLOW_SPEED * (0.55 + 0.45 * profile);
        let drift = -0.02 * coriolis * FLOW_SPEED * ((x + 20.0) / 26.0).clamp(0.0, 1.0);
        (speed, drift)
    } else {
        let s = (x - MOUTH_X).max(0.0);
        // Outflow jet centre curves to the right (south) for coriolis > 0.
        let center_y = -coriolis * (1.8 + 0.45 * s);
        let jet_width = 3.0 + 0.35 * s;
        let g = (-((y - center_y) / jet_width).powi(2)).exp();
        let speed = FLOW_SPEED * (0.05 + g * (-s / 17.0).exp());
        let angle = -coriolis * 0.6 * (s / (s + 12.0));
        (speed * angle.cos(), speed * angle.sin())
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Sand {
    x: f32,
    y: f32,
    settled: bool,
    color_index: u8,
}

/// Yangtze alluvial delta simulation.
pub struct DeltaSim {
    params: ParamSet,
    rng: SimRng,
    time: f64,
    sample_timer: f64,
    particles: Vec<Sand>,
    history: VecDeque<[f64; 3]>,
}

impl Default for DeltaSim {
    fn default() -> Self {
        Self::new()
    }
}

impl DeltaSim {
    /// Creates the simulation (call `reset` to seed the sand grains).
    pub fn new() -> Self {
        let params = ParamSet::new(vec![ParamSpec {
            id: PARAM_CORIOLIS,
            label: "地转偏向力 (Coriolis force)",
            description: "正数 = 北半球 (Northern Hemisphere) 向右偏（南岸 south bank/右岸 right bank），负数 = 南半球 (Southern Hemisphere) 向左偏，0 = 不偏转",
            min: CORIOLIS_MIN,
            max: CORIOLIS_MAX,
            default: CORIOLIS_DEFAULT,
            step: 0.1,
            unit: "",
        }])
        .unwrap_or_default();
        let mut sim = Self {
            params,
            rng: SimRng::from_seed(0),
            time: 0.0,
            sample_timer: 0.0,
            particles: Vec::new(),
            history: VecDeque::new(),
        };
        sim.reset(0);
        sim
    }

    fn coriolis(&self) -> f32 {
        self.params
            .get(PARAM_CORIOLIS)
            .filter(|value| value.is_finite())
            .map_or(CORIOLIS_DEFAULT as f32, |value| {
                value.clamp(CORIOLIS_MIN, CORIOLIS_MAX) as f32
            })
    }

    fn settled_counts(&self) -> (usize, usize) {
        let mut north = 0usize;
        let mut south = 0usize;
        for particle in &self.particles {
            if !particle.settled {
                continue;
            }
            if particle.y >= 0.0 {
                north += 1;
            } else {
                south += 1;
            }
        }
        (north, south)
    }

    fn settled_count(&self) -> usize {
        self.particles.iter().filter(|p| p.settled).count()
    }

    fn mean_y(&self) -> f32 {
        let mut sum = 0.0_f32;
        let mut count = 0usize;
        for particle in &self.particles {
            if particle.settled {
                sum += particle.y;
                count += 1;
            }
        }
        if count == 0 { 0.0 } else { sum / count as f32 }
    }

    fn inertia_label(&self) -> &'static str {
        let c = self.coriolis();
        if c > 0.05 {
            "北半球 (Northern Hemisphere)：向右偏"
        } else if c < -0.05 {
            "南半球 (Southern Hemisphere)：向左偏"
        } else {
            "关闭：不偏转"
        }
    }

    fn shift_label(&self) -> &'static str {
        if self.settled_count() == 0 {
            "沉积中 (depositing)…"
        } else if self.mean_y() < -0.5 {
            "偏南（右岸 right bank）"
        } else if self.mean_y() > 0.5 {
            "偏北（左岸 left bank）"
        } else {
            "大致居中（对称 symmetric）"
        }
    }

    fn emit_scene(&self) -> Scene3D {
        let mut scene = Scene3D::default();
        // Background map: painting the river, land and sea on the x–y plane.
        scene.images.push(SceneImage {
            corners: [
                Vec3::new(-MAP_HALF_X, MAP_HALF_Y, 0.0),
                Vec3::new(MAP_HALF_X, MAP_HALF_Y, 0.0),
                Vec3::new(MAP_HALF_X, -MAP_HALF_Y, 0.0),
                Vec3::new(-MAP_HALF_X, -MAP_HALF_Y, 0.0),
            ],
            texture: TEXTURE_DELTA_MAP,
            opacity: 1.0,
        });
        for (index, particle) in self.particles.iter().enumerate() {
            let color =
                SAND_COLORS[(usize::from(particle.color_index) + index) % SAND_COLORS.len()];
            let z = if particle.settled {
                0.16 + 0.05 * (particle.color_index as f32)
            } else {
                0.45
            };
            scene.spheres.push(Sphere {
                center: Vec3::new(particle.x, particle.y, z),
                radius: SAND_RADIUS,
                color,
            });
        }
        scene.labels.push(Label {
            at: Vec3::new(-26.0, 9.5, 0.6),
            text: "上游 (upstream)（西）",
            color: COLOR_LABEL,
            size: 12.0,
        });
        scene.labels.push(Label {
            at: Vec3::new(6.0, 12.0, 0.6),
            text: "入海口 (river mouth)",
            color: COLOR_LABEL,
            size: 12.0,
        });
        scene.labels.push(Label {
            at: Vec3::new(23.0, 15.0, 0.6),
            text: "东海 (East China Sea)（东）",
            color: COLOR_LABEL,
            size: 12.0,
        });
        scene.labels.push(Label {
            at: Vec3::new(-10.0, 14.0, 0.6),
            text: "北岸 (north bank)（左岸 left bank）",
            color: COLOR_LABEL_BANK,
            size: 11.0,
        });
        scene.labels.push(Label {
            at: Vec3::new(-10.0, -14.0, 0.6),
            text: "南岸 (south bank)（右岸 right bank）",
            color: COLOR_LABEL_BANK,
            size: 11.0,
        });
        scene
    }

    fn record_history(&mut self, dt: f64) {
        self.sample_timer += dt;
        while self.sample_timer >= HISTORY_SAMPLE_DT {
            self.sample_timer -= HISTORY_SAMPLE_DT;
            let (north, south) = self.settled_counts();
            self.history
                .push_back([self.time, south as f64, north as f64]);
            while self.history.len() > HISTORY_MAX_POINTS {
                self.history.pop_front();
            }
        }
    }
}

impl Simulation for DeltaSim {
    fn metadata(&self) -> SimMetadata {
        METADATA
    }

    fn initial_view(&self) -> Option<CameraPreset> {
        // Oblique view from the south, looking down at the river and delta.
        Some(CameraPreset {
            yaw: 0.0,
            pitch: 0.92,
            distance: 58.0,
            target: Vec3::new(0.0, 0.0, 0.5),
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
        self.sample_timer = 0.0;
        self.particles = (0..PARTICLE_COUNT)
            .map(|_| {
                let x = rng.range(-31.5, -10.0) as f32;
                let width = river_half_width(x);
                let y = rng.range(-0.92, 0.92) as f32 * width;
                let color_index = (rng.unit_f32() * SAND_COLORS.len() as f32) as u8;
                Sand {
                    x,
                    y,
                    settled: false,
                    color_index: color_index.min(SAND_COLORS.len() as u8 - 1),
                }
            })
            .collect();
        self.rng = rng;
        self.history.clear();
        self.history.push_back([0.0, 0.0, 0.0]);
    }

    fn step(&mut self, dt: f64) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let dt64 = dt.min(0.05);
        let dt_f = dt64 as f32;
        let sqrt_dt = dt_f.sqrt();
        self.time += dt64;
        let coriolis = self.coriolis();
        for particle in &mut self.particles {
            if particle.settled {
                continue;
            }
            let (vx, vy) = flow_field(particle.x, particle.y, coriolis);
            let mut nx = particle.x + vx * dt_f;
            let mut ny = particle.y + vy * dt_f;
            let diffusion = if particle.x < MOUTH_X {
                DIFFUSION_CHANNEL
            } else {
                DIFFUSION_SEA
            };
            nx += self.rng.gaussian() * diffusion * sqrt_dt;
            ny += self.rng.gaussian() * diffusion * sqrt_dt;
            if nx < MOUTH_X {
                let width = river_half_width(nx);
                nx = nx.max(-MAP_HALF_X + 0.2);
                ny = ny.clamp(-width + 0.2, width - 0.2);
            } else {
                nx = nx.min(MAX_SETTLE_X);
                ny = ny.clamp(-MAP_HALF_Y + 0.3, MAP_HALF_Y - 0.3);
                let (fx, fy) = flow_field(nx, ny, coriolis);
                let speed = (fx * fx + fy * fy).sqrt();
                let slowdown = (1.0 - speed / FLOW_SPEED).clamp(0.05, 1.0);
                let settle_probability = f64::from(SETTLE_RATE * dt_f * slowdown);
                if nx >= MAX_SETTLE_X || self.rng.unit() < settle_probability {
                    particle.settled = true;
                }
            }
            particle.x = nx;
            particle.y = ny;
        }
        if !self.time.is_finite() {
            self.time = 0.0;
        }
        self.record_history(dt64);
    }

    fn output(&self) -> SimOutput {
        let scene = self.emit_scene();
        let settled = self.settled_count();
        let (north, south) = self.settled_counts();
        let readouts = vec![
            Readout {
                label: "沙粒 (sand grains)（已沉积 deposited / 总数）".to_owned(),
                value: format!("{settled} / {}", self.particles.len()),
            },
            Readout {
                label: "北岸 (north bank) / 南岸 (south bank)沙粒 (sand grains)".to_owned(),
                value: format!("{north} / {south}"),
            },
            Readout {
                label: "冲积平原 (alluvial plain)重心 (centroid)".to_owned(),
                value: self.shift_label().to_owned(),
            },
            Readout {
                label: "地转偏向力 (Coriolis force)".to_owned(),
                value: self.inertia_label().to_owned(),
            },
            Readout {
                label: "模拟时间 (simulation time)".to_owned(),
                value: format!("{:.1} s", self.time),
            },
        ];
        let chart = Chart {
            title: "南岸 / 北岸沉积沙粒数 (deposited grains, south / north bank)".to_owned(),
            x_label: "时间 (s)".to_owned(),
            y_label: "沙粒数 (sand grains)".to_owned(),
            series: vec![
                Series {
                    name: "南岸 (south bank)（右岸 right bank）".to_owned(),
                    color: COLOR_SOUTH_CHART,
                    points: self.history.iter().map(|s| [s[0], s[1]]).collect(),
                    dashed: false,
                },
                Series {
                    name: "北岸 (north bank)（左岸 left bank）".to_owned(),
                    color: COLOR_NORTH_CHART,
                    points: self.history.iter().map(|s| [s[0], s[2]]).collect(),
                    dashed: false,
                },
            ],
            reference_lines: Vec::new(),
            y_range: Some((0.0, PARTICLE_COUNT as f64)),
        };
        SimOutput {
            scene,
            inset: None,
            chart: Some(chart),
            histogram: None,
            panels: Vec::<ScenePanel>::new(),
            readouts,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_sim(seed: u64) -> DeltaSim {
        let mut sim = DeltaSim::new();
        sim.reset(seed);
        sim
    }

    fn run(sim: &mut DeltaSim, seconds: f64) {
        let steps = (seconds / 0.05).ceil() as usize;
        for _ in 0..steps {
            sim.step(0.05);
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
    fn initial_state_has_3000_sand_grains_on_delta_map() {
        let sim = make_sim(42);
        assert_eq!(sim.metadata().id, "yangtze_delta");
        assert_eq!(sim.metadata().subject, Subject::Earth);
        assert_eq!(sim.metadata().branch, "河流地貌 (River Landforms)");
        assert_eq!(sim.particles.len(), 3000);
        assert_eq!(sim.settled_count(), 0);
        assert_eq!(sim.param_set().get(PARAM_CORIOLIS), Some(1.0));
        let output = sim.output();
        assert_eq!(output.scene.spheres.len(), 3000);
        assert_eq!(output.scene.images.len(), 1);
        assert_eq!(output.scene.images[0].texture, TEXTURE_DELTA_MAP);
        assert_eq!(output.scene.labels.len(), 5);
        assert_eq!(output.readouts.len(), 5);
        assert_eq!(
            readout(&output, "沙粒 (sand grains)（已沉积 deposited / 总数）"),
            "0 / 3000"
        );
        assert_eq!(
            readout(
                &output,
                "北岸 (north bank) / 南岸 (south bank)沙粒 (sand grains)"
            ),
            "0 / 0"
        );
        assert_eq!(
            readout(&output, "冲积平原 (alluvial plain)重心 (centroid)"),
            "沉积中 (depositing)…"
        );
        assert_eq!(
            readout(&output, "地转偏向力 (Coriolis force)"),
            "北半球 (Northern Hemisphere)：向右偏"
        );
        let chart = output.chart.as_ref().expect("chart");
        assert_eq!(chart.series.len(), 2);
        assert_eq!(chart.y_range, Some((0.0, 3000.0)));
        assert!(output.panels.is_empty());
        assert!(output.inset.is_none());
        assert!(output.histogram.is_none());
        // All grains start inside the upstream river channel north of x = -10.
        for particle in &sim.particles {
            assert!(particle.x >= -31.6 && particle.x <= -9.9);
            let w = river_half_width(particle.x);
            assert!(particle.y.abs() <= w * 0.95);
        }
    }

    #[test]
    fn coriolis_bends_flow_right_in_north_and_left_in_south() {
        // Channel: right/south side (y < 0) is faster for +1, slower for -1.
        let (fast_south, _) = flow_field(-2.0, -3.0, 1.0);
        let (slow_north, _) = flow_field(-2.0, 3.0, 1.0);
        assert!(fast_south > slow_north);
        // Sea jet centre bends south (y < 0) for +1 and north for -1.
        let (_, vy_north) = flow_field(18.0, -6.0, 1.0);
        let (vx_north, _) = flow_field(18.0, -6.0, 1.0);
        assert!(vx_north > 0.0 && vy_north < 0.0);
        let (_, vy_south) = flow_field(18.0, 6.0, -1.0);
        assert!(vy_south > 0.0);
        // Zero Coriolis: channel speed is independent of y.
        let (a, _) = flow_field(-2.0, -3.0, 0.0);
        let (b, _) = flow_field(-2.0, 3.0, 0.0);
        assert!((a - b).abs() < 1e-4);
        // Parameter is clamped and the readout changes with sign.
        let mut sim = make_sim(1);
        sim.param_set_mut()
            .set(PARAM_CORIOLIS, 5.0)
            .expect("clamped");
        assert_eq!(sim.param_set().get(PARAM_CORIOLIS), Some(1.0));
        sim.param_set_mut()
            .set(PARAM_CORIOLIS, -0.5)
            .expect("accepted");
        assert_eq!(
            readout(&sim.output(), "地转偏向力 (Coriolis force)"),
            "南半球 (Southern Hemisphere)：向左偏"
        );
        sim.param_set_mut()
            .set(PARAM_CORIOLIS, 0.0)
            .expect("accepted");
        assert_eq!(
            readout(&sim.output(), "地转偏向力 (Coriolis force)"),
            "关闭：不偏转"
        );
    }

    #[test]
    fn sand_settles_asymmetrically_with_coriolis() {
        let mut north = make_sim(11);
        north.param_set_mut().set(PARAM_CORIOLIS, 1.0).expect("set");
        run(&mut north, 60.0);
        let settled_north = north.settled_count();
        assert!(settled_north > 2500, "north run settled {settled_north}");
        let (n_side, s_side) = north.settled_counts();
        assert!(
            s_side > n_side + 100,
            "Northern Hemisphere (right/south): south {s_side} vs north {n_side}"
        );
        assert!(north.mean_y() < -0.5, "mean y {}", north.mean_y());
        let output = north.output();
        assert_eq!(
            readout(&output, "冲积平原 (alluvial plain)重心 (centroid)"),
            "偏南（右岸 right bank）"
        );
        // All particles stay inside the map and inside the sea/river bounds.
        for particle in &north.particles {
            assert!(particle.x >= -MAP_HALF_X && particle.x <= MAX_SETTLE_X);
            assert!(particle.y >= -MAP_HALF_Y && particle.y <= MAP_HALF_Y);
        }

        let mut south = make_sim(11);
        south
            .param_set_mut()
            .set(PARAM_CORIOLIS, -1.0)
            .expect("set");
        run(&mut south, 60.0);
        let (n_side, s_side) = south.settled_counts();
        assert!(
            n_side > s_side + 100,
            "Southern Hemisphere (left/north): north {n_side} vs south {s_side}"
        );
        assert!(south.mean_y() > 0.5);
        assert_eq!(
            readout(&south.output(), "冲积平原 (alluvial plain)重心 (centroid)"),
            "偏北（左岸 left bank）"
        );

        let mut symmetric = make_sim(11);
        symmetric
            .param_set_mut()
            .set(PARAM_CORIOLIS, 0.0)
            .expect("set");
        run(&mut symmetric, 60.0);
        assert!(symmetric.settled_count() > 2500);
        let (n_side, s_side) = symmetric.settled_counts();
        let diff = (n_side as isize - s_side as isize).abs();
        assert!(diff < 180, "symmetric run split {n_side} / {s_side}");
        assert!(symmetric.mean_y().abs() < 0.6);
    }

    #[test]
    fn simulation_is_deterministic_and_reset_restores_start() {
        let mut a = make_sim(1234);
        let mut b = make_sim(1234);
        let mut c = make_sim(4321);
        run(&mut a, 8.0);
        run(&mut b, 8.0);
        run(&mut c, 8.0);
        assert_eq!(a.particles, b.particles);
        assert_eq!(a.output(), b.output());
        assert_ne!(a.particles, c.particles);
        let running = a.output();
        a.reset(1234);
        let fresh = make_sim(1234);
        assert_eq!(a.output(), fresh.output());
        assert_ne!(a.output(), running);
    }

    #[test]
    fn long_run_stays_finite_and_bounded() {
        let mut sim = make_sim(99);
        for step in 0..2000 {
            if step == 1000 {
                sim.param_set_mut().set(PARAM_CORIOLIS, -1.0).expect("set");
            }
            sim.step(0.05);
        }
        assert!(sim.time.is_finite());
        assert_eq!(sim.particles.len(), 3000);
        let output = sim.output();
        assert!(output.scene.spheres.iter().all(|s| s.center.is_finite()));
        assert!(
            output
                .scene
                .lines
                .iter()
                .all(|l| l.from.is_finite() && l.to.is_finite())
        );
        for particle in &sim.particles {
            assert!(particle.x.is_finite() && particle.y.is_finite());
            assert!(particle.x >= -MAP_HALF_X && particle.x <= MAX_SETTLE_X);
            assert!(particle.y >= -MAP_HALF_Y && particle.y <= MAP_HALF_Y);
        }
    }
}
