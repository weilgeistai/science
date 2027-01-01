//! Flow simulations: a kid-friendly 3D wind tunnel (风洞).
//!
//! Air blows from left to right through a rectangular 3D tunnel. The test
//! body is one of 17 shapes: seven solids (cube, tetrahedron, octahedron,
//! pyramid, cylinder, cone, sphere), nine vehicles/aircraft (F1 car, van,
//! airliner, F-16, J-20, Baidi sci-fi concept, Super Sylph and Mave
//! (fictional), rocket — rendered as fine polygons whose airflow collision
//! uses a few convex blocks) or a streamlined airfoil, posed with
//! rotation/tilt sliders. Smoke particles advect through the full 3D volume,
//! deflecting along the body's signed distance field; alternating vortices
//! shed behind blunt bodies (Kármán vortex street) and are drawn as a few
//! clear spinning swirl arrows — streamlined shapes shed far fewer.
//! Supersonic wind speeds draw a Mach/shock cone and a sonic-boom readout.

pub mod bodies;

use crate::SimDescriptor;

pub use bodies::profiles;

/// Catalog entry for the wind tunnel simulation.
pub fn descriptor() -> SimDescriptor {
    SimDescriptor {
        metadata: METADATA,
        factory: || Box::new(WindTunnelSim::new()),
    }
}

use std::collections::VecDeque;

use sci_core::{
    ActionSpec, CameraPreset, Label, Line, ParamSet, ParamSpec, Polygon, Readout, Rgba, Scene3D,
    SimError, SimMetadata, SimOutput, SimRng, Simulation, Sphere, Subject, Vec3,
};

pub(crate) const METADATA: SimMetadata = SimMetadata {
    id: "wind_tunnel",
    title: "风洞 (Wind Tunnel)",
    subject: Subject::Physics,
    branch: "流体 (Fluids)",
    tags: &[
        "风洞 (wind tunnel)",
        "空气阻力 (drag)",
        "卡门涡街 (vortex street)",
        "音爆 (sonic boom)",
    ],
    summary: "风从左往右吹过三维风洞：烟雾粒子绕着立体、F1 赛车、面包车、民航客机、F-16、歼-20、白帝（科幻概念）、雪风两代（超极希露芙 / Mave，虚构）、火箭和翼型的表面流过去，钝头后面拖出卡门涡街并把物体震得发抖，流线型翼型几乎不脱涡；超音速出现音爆激波，高超声速出现黑障。",
    hint: "用「风速」滑块调节风的大小（5–3400 m/s，超过 340 m/s 是超音速，超过 1700 m/s 是 5 倍声速的高超声速），用「旋转角度」/「俯仰角」滑块转动试验件，拖拽画面可以从各个角度看。左侧按钮能换成 F1 赛车、面包车、民航客机、F-16 战斗机、歼-20 战斗机、白帝空天战机（科幻概念）、雪风两代（超极希露芙 / Mave，虚构）、火箭，还有圆头尖尾的流线型「翼型 (airfoil)」——对比同方向的圆柱，看看翼型的尾流有多干净！试一试：钝头物体脱涡时会把试验件震得上下晃动（涡激振动），流线型几乎不震；尖头/圆头朝风时阻力小、涡旋少，把钝端转去迎风阻力变大、涡旋变多。风速超过 340 m/s 出现红色激波锥和音爆；超过 1700 m/s（5 倍声速）头部被紫色等离子体包裹、出现「黑障」，无线电通信中断。",
    note: "小知识：风洞是研究空气动力的设备，飞机、火箭、赛车设计都要先吹风洞。空气流过物体时贴着表面绕行：迎风面被挡住（压力升高），侧面空气加速（伯努利：流速大、压强小）。钝头物体（方块、圆柱、面包车）后面空气跟不上，会交替脱落旋涡形成「卡门涡街」(Kármán vortex street)——旋涡交替脱落时会给物体一个左右/上下交替变化的力，让物体来回晃动甚至共振破坏，叫「涡激振动」(vortex-induced vibration)，桥梁和烟囱被风吹晃、悬索桥吊杆振动都是这个原因；流线型物体（翼型、尖头迎风的圆锥/客机/F-16/歼-20/火箭）表面平滑收拢成尖尾，边界层晚分离、尾流窄，几乎不脱涡、阻力小，也不会被震得晃动。空气阻力 F = ½·ρ·U²·Cd·A：与风速平方成正比，还取决于阻力系数 Cd 和迎风面积 A。风速超过空气中的声速（约 340 m/s，马赫数 M = U / 340 > 1）时，前方空气来不及「提前让开」，会在物体尖端/前方形成激波 (shock wave)，呈半角 sin μ = 1/M 的马赫锥/激波锥；真实飞行中这道激波扫过地面就是「音爆」(sonic boom)。到了 5 倍声速以上的高超声速 (hypersonic) 再入大气层时，激波与空气摩擦压缩产生极高温度，空气电离成等离子体（电离气体）包在飞行器头部形成「等离子体鞘套」，它会屏蔽电磁波，让无线电通信中断——这就是「黑障」(blackout)。教学简化：气流用「带符号距离场偏转 + 交替脱涡」的示意模型生成，不是求解 Navier–Stokes 方程，脱涡强度按形状/朝向的流线型系数减弱，涡激振动用一个小弹簧-阻尼振子受交替冲量近似；超音速只用激波锥线框、马赫数与音爆读数表示；黑障用多层半透明紫色等离子体鞘套多边形（免光照通道）+ 发光流线 + 黑障标签/读数表示（不模拟真实电离、电磁波与高温）；高速时烟雾画面流速做了上限压缩；车辆与飞机外形是精细多边形，绕流碰撞用少量凸块平面并集近似。",
    canvas_hint: "Shift/右键拖拽旋转视角 · 滚轮缩放 · 双击复位",
};

const PARAM_WIND: &str = "wind";
const PARAM_ANGLE: &str = "angle";
const PARAM_TILT: &str = "tilt";

/// 空气中的声速（约 20°C，340 m/s）：风速超过它就是超音速（马赫数 M > 1）。
const SOUND_SPEED: f64 = 340.0;
/// 风速滑块上限 3400 m/s = 10 倍声速（马赫 10，高超声速再入量级）。
const MAX_WIND_SPEED: f64 = 3400.0;
/// 黑障阈值：高超声速 M > 5（约 1700 m/s）时空气电离成等离子体屏蔽无线电。
const BLACKOUT_MACH: f64 = 5.0;
/// 涡激振动：弹簧-阻尼小振子（自然频率 rad/s、阻尼比、每次脱涡给的冲量）。
const SHAKE_OMEGA: f32 = 16.0;
const SHAKE_DAMPING: f32 = 0.12;
const SHAKE_IMPULSE: f32 = 7.0;
/// 画面里烟雾/涡旋的世界流速上限（滑块风速换算成世界流速后压缩），避免超音速时粒子一步穿过风洞。
const WIND_VISUAL_MAX: f32 = 36.0;
/// 同时画出来的旋涡箭头最多几个（多了画面太密看不清）。
const MAX_VISIBLE_ARROWS: usize = 2;
/// 两个旋涡箭头之间在 x 方向的最小间距。
const MIN_ARROW_SPACING: f32 = 4.0;
/// 旋涡箭头弧线的分段数。
const ARC_SEGMENTS: usize = 10;

/// 风洞横截面半宽/半高 10，即边长 20（固定，没有调节滑块）。
const TUNNEL_HALF_DEFAULT: f32 = 10.0;

/// 风洞几何（世界坐标：x 向右为风向，y 深度，z 竖直）。
/// 半长固定；半宽/半高固定为 TUNNEL_HALF_DEFAULT = 10。
const TUNNEL_HALF_X: f32 = 30.0;
const PARTICLES: usize = 420;
const MAX_VORTICES: usize = 10;
/// 烟雾粒子贴近表面的影响宽度。
const INFLUENCE: f32 = 2.4;

const WALL_COLOR: Rgba = Rgba::rgb(100, 116, 139);
const EDGE_COLOR: Rgba = Rgba::rgb(30, 41, 59);
const COLOR_SLOW: Rgba = Rgba::rgb(96, 165, 250);
const COLOR_FAST: Rgba = Rgba::rgb(253, 224, 71);
const COLOR_VORTEX: Rgba = Rgba::rgb(251, 146, 60);
const COLOR_SHOCK: Rgba = Rgba::rgb(255, 86, 86);
const COLOR_PLASMA: Rgba = Rgba::rgb(192, 92, 255);
const COLOR_NAME: Rgba = Rgba::with_alpha(148, 163, 184, 235);

fn mix(a: Rgba, b: Rgba, t: f32) -> Rgba {
    let t = t.clamp(0.0, 1.0);
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t) as u8;
    Rgba::rgb(l(a.r, b.r), l(a.g, b.g), l(a.b, b.b))
}

fn translucent(color: Rgba, alpha: u8) -> Rgba {
    Rgba::with_alpha(color.r, color.g, color.b, alpha)
}

/// 尾流中一个正在向下游漂移的旋涡（绕 y 轴旋转的横涡）。
struct Vortex {
    x: f32,
    y: f32,
    z: f32,
    /// 环量（正负交替），随时间衰减。
    circulation: f64,
    age: f64,
}

/// 一个烟雾粒子（在三维洞体内运动）。
struct Particle {
    x: f32,
    y: f32,
    z: f32,
    vx: f32,
    vy: f32,
    vz: f32,
    age: f64,
}

/// 风洞模拟。
pub struct WindTunnelSim {
    params: ParamSet,
    rng: SimRng,
    time: f64,
    wind_u: f32,
    angle: f64,
    tilt: f64,
    body_id: &'static str,
    body_color: Rgba,
    body_body: bodies::BodyProfile,
    particles: Vec<Particle>,
    vortices: VecDeque<Vortex>,
    shed_timer: f64,
    shed_sign: f32,
    /// 涡激振动：试验件被交替脱涡的升力推动的竖直位移与速度。
    shake_z: f32,
    shake_vz: f32,
}

impl Default for WindTunnelSim {
    fn default() -> Self {
        Self::new()
    }
}

impl WindTunnelSim {
    pub fn new() -> Self {
        let mut sim = Self {
            params: ParamSet::new(vec![
                ParamSpec {
                    id: PARAM_WIND,
                    label: "风速 (wind speed)",
                    description:
                        "风从左往右吹的速度（米/秒）；超过声速 340 m/s 就是超音速，会出现音爆激波",
                    min: 5.0,
                    max: MAX_WIND_SPEED,
                    default: 25.0,
                    step: 1.0,
                    unit: "m/s",
                },
                ParamSpec {
                    id: PARAM_ANGLE,
                    label: "旋转角度 (rotation)",
                    description: "试验件绕竖直轴旋转的角度（0–360°）",
                    min: 0.0,
                    max: 360.0,
                    default: 0.0,
                    step: 1.0,
                    unit: "°",
                },
                ParamSpec {
                    id: PARAM_TILT,
                    label: "俯仰角 (tilt)",
                    description:
                        "试验件绕深度轴俯仰的角度（-90°~90°），例如让圆锥的轴线跟水平线成任意角度",
                    min: -90.0,
                    max: 90.0,
                    default: 0.0,
                    step: 1.0,
                    unit: "°",
                },
            ])
            .unwrap_or_default(),
            rng: SimRng::from_seed(0),
            time: 0.0,
            wind_u: 7.5,
            angle: 0.0,
            tilt: 0.0,
            body_id: "cube",
            body_color: Rgba::rgb(45, 212, 191),
            body_body: bodies::profiles().remove(0),
            particles: Vec::new(),
            vortices: VecDeque::new(),
            shed_timer: 0.0,
            shed_sign: 1.0,
            shake_z: 0.0,
            shake_vz: 0.0,
        };
        sim.reset(0);
        sim
    }

    fn select_body(&mut self, id: &str) -> bool {
        for p in bodies::profiles() {
            if p.id == id {
                self.body_id = p.id;
                self.body_color = p.color;
                self.body_body = p;
                self.shake_z = 0.0;
                self.shake_vz = 0.0;
                return true;
            }
        }
        false
    }

    /// 风洞横截面的半宽（= 半高，横截面是固定正方形）。
    fn tunnel_half_y(&self) -> f32 {
        TUNNEL_HALF_DEFAULT
    }

    fn tunnel_half_z(&self) -> f32 {
        TUNNEL_HALF_DEFAULT
    }

    /// 滑块风速（m/s）。
    fn wind_speed(&self) -> f64 {
        self.params.get(PARAM_WIND).unwrap_or(25.0)
    }

    /// 马赫数 M = 风速 / 声速。
    fn mach(&self) -> f64 {
        self.wind_speed() / SOUND_SPEED
    }

    /// 世界坐标风速：滑块 25 m/s -> 7.5 世界长度/秒；高速时对画面流速做上限压缩
    /// （超过 WIND_VISUAL_MAX 后不再加快画面，马赫数/阻力仍按真实滑块风速计算）。
    fn sync_wind(&mut self) {
        let speed = self.wind_speed();
        self.wind_u = ((speed * 0.3) as f32).min(WIND_VISUAL_MAX);
    }

    fn spawn_vortex(&mut self) {
        if self.vortices.len() >= MAX_VORTICES {
            self.vortices.pop_front();
        }
        let faces = bodies::rotated_faces(&self.body_body, self.angle, self.tilt);
        let rear_x = faces.iter().flatten().map(|p| p.x).fold(f32::MIN, f32::max) + 0.4;
        let width = {
            let max_z = faces.iter().flatten().map(|p| p.z).fold(f32::MIN, f32::max);
            let min_z = faces.iter().flatten().map(|p| p.z).fold(f32::MAX, f32::min);
            max_z - min_z
        };
        let wake = bodies::wake_factor(&self.body_body, self.angle, self.tilt) as f32;
        let g0 = 2.2 * self.wind_u * (width * 0.35).max(1.0) * wake.max(0.03);
        self.vortices.push_back(Vortex {
            x: rear_x,
            y: (self.rng.unit_f32() - 0.5) * 2.0 * (self.tunnel_half_y() - 3.5).max(0.0),
            z: self.shed_sign * width * 0.3,
            circulation: self.shed_sign as f64 * g0 as f64,
            age: 0.0,
        });
        // 交替脱涡给试验件一个交替方向的侧向力冲量 -> 物体上下震动（涡激振动）。
        self.shake_vz += self.shed_sign * SHAKE_IMPULSE * wake.max(0.03);
        self.shed_sign = -self.shed_sign;
    }

    fn step_particles(&mut self, dt: f64) {
        let dtf = dt as f32;
        let half_y = self.tunnel_half_y();
        let half_z = self.tunnel_half_z();
        // 重生坐标先采样好（保持随机序列与粒子顺序确定）。
        let spawns: Vec<(f32, f32, f32)> = (0..self.particles.len())
            .map(|_| {
                (
                    self.rng.unit_f32(),
                    self.rng.unit_f32(),
                    self.rng.unit_f32(),
                )
            })
            .collect();
        for (i, p) in self.particles.iter_mut().enumerate() {
            let (vx, vy, vz) = flow_velocity(
                &self.vortices,
                self.wind_u,
                &self.body_body,
                bodies::Pose::new(self.angle, self.tilt),
                p.x,
                p.y,
                p.z,
            );
            p.vx = vx;
            p.vy = vy;
            p.vz = vz;
            p.x += vx * dtf;
            p.y += vy * dtf;
            p.z += vz * dtf;
            p.age += dt;
            // 不得穿入试验件。
            let (d, n) = bodies::body_sdf(
                Vec3::new(p.x, p.y, p.z),
                &self.body_body,
                self.angle,
                self.tilt,
            );
            if d < 0.05 {
                p.x += n.x * (0.05 - d);
                p.y += n.y * (0.05 - d);
                p.z += n.z * (0.05 - d);
            }
            // 四面洞壁约束。
            p.y = p.y.clamp(-(half_y - 0.4), half_y - 0.4);
            p.z = p.z.clamp(-(half_z - 0.4), half_z - 0.4);
            // 流出右端或寿命到头则从左端重新进入。
            if p.x > TUNNEL_HALF_X || p.age > 30.0 {
                let (ry, rz, _) = spawns[i];
                p.x = -TUNNEL_HALF_X + 0.5;
                p.y = -(half_y - 0.5) + 2.0 * (half_y - 0.5) * ry;
                p.z = -(half_z - 0.5) + 2.0 * (half_z - 0.5) * rz;
                p.vx = self.wind_u;
                p.vy = 0.0;
                p.vz = 0.0;
                p.age = 0.0;
            }
        }
    }

    fn step_vortices(&mut self, dt: f64) {
        // 脱涡周期：斯特劳哈尔数近似 f = 0.2·U / D；流线型形状按 wake 因子大幅减弱/变稀。
        let width = bodies::frontal_width(&self.body_body, self.angle, self.tilt) as f32;
        let wake = bodies::wake_factor(&self.body_body, self.angle, self.tilt);
        let base_frequency = (0.2 * self.wind_u / width.max(1.0)).clamp(0.22, 1.0) as f64;
        let frequency = (base_frequency * wake).max(0.02);
        self.shed_timer += dt;
        let period = 1.0 / frequency;
        while self.shed_timer >= period {
            self.shed_timer -= period;
            self.spawn_vortex();
        }
        let mut i = 0;
        while i < self.vortices.len() {
            let v = &mut self.vortices[i];
            v.x += self.wind_u * 0.85 * dt as f32;
            v.age += dt;
            v.circulation *= (-dt / 1.8).exp();
            if v.x > TUNNEL_HALF_X || v.circulation.abs() < 0.25 {
                self.vortices.remove(i);
            } else {
                i += 1;
            }
        }
    }

    /// 涡激振动振子：受冲量后做有阻尼的上下晃动，振幅逐渐衰减。
    fn step_shake(&mut self, dt: f64) {
        let dtf = dt as f32;
        let acc = -SHAKE_OMEGA * SHAKE_OMEGA * self.shake_z
            - 2.0 * SHAKE_DAMPING * SHAKE_OMEGA * self.shake_vz;
        self.shake_vz += acc * dtf;
        self.shake_z += self.shake_vz * dtf;
        if !self.shake_z.is_finite() || !self.shake_vz.is_finite() {
            self.shake_z = 0.0;
            self.shake_vz = 0.0;
        }
        self.shake_z = self.shake_z.clamp(-1.2, 1.2);
    }

    /// 当前晃动的振幅包络（位移与速度折算的等效振幅），越小越稳定。
    fn shake_envelope(&self) -> f32 {
        (self.shake_z * self.shake_z + (self.shake_vz / SHAKE_OMEGA).powi(2)).sqrt()
    }

    /// 尾流涡旋：画成会转的小旋涡箭头（弧线 + 箭头，随环量方向旋转）。
    fn emit_vortex_arrows(&self, scene: &mut Scene3D, v: &Vortex) {
        let strength =
            ((v.circulation.abs() / (2.2 * self.wind_u as f64).max(1.0)).clamp(0.0, 1.0)) as f32;
        if strength < 0.12 {
            return;
        }
        let r = 1.15 + strength * 1.3;
        let spin_sign = if v.circulation >= 0.0 { 1.0 } else { -1.0 };
        // 旋转相位：随时间转动，越强的涡转得越快。
        let phase = (self.time as f32 * (1.5 + 2.5 * strength) * spin_sign) + v.age as f32;
        let arc_span = 3.8_f32;
        let segments = ARC_SEGMENTS;
        let mut arc: Vec<Vec3> = Vec::with_capacity(segments + 1);
        for i in 0..=segments {
            let a = phase + arc_span * i as f32 / segments as f32;
            arc.push(Vec3::new(v.x + r * a.cos(), v.y, v.z + r * a.sin()));
        }
        let color = translucent(
            COLOR_VORTEX,
            (110.0 + strength * 120.0).clamp(120.0, 230.0) as u8,
        );
        for i in 0..segments {
            scene.lines.push(Line {
                from: arc[i],
                to: arc[i + 1],
                color,
                width: 0.28,
                dashed: false,
            });
        }
        // 弧末端的箭头（沿切向回勾两条短线）。
        let tip = arc[segments];
        let a_end = phase + arc_span;
        let tangent = spin_sign * Vec3::new(-a_end.sin(), 0.0, a_end.cos());
        let back = -tangent.normalized_or(Vec3::new(1.0, 0.0, 0.0));
        let head_len = 0.5 * r;
        for side in [-1.0_f32, 1.0] {
            // 把回勾方向绕 y 轴旋转 ±25°。
            let rot = side * 0.45;
            let dir = Vec3::new(
                back.x * rot.cos() - back.z * rot.sin(),
                0.0,
                back.x * rot.sin() + back.z * rot.cos(),
            );
            scene.lines.push(Line {
                from: tip,
                to: tip + dir * head_len,
                color,
                width: 0.32,
                dashed: false,
            });
        }
    }

    /// 挑出画面上要显示的旋涡箭头：只留最强的至多 MAX_VISIBLE_ARROWS 个、
    /// 彼此保持最小间距，避免尾流里箭头太密看不清。
    fn visible_vortices(&self) -> Vec<&Vortex> {
        let denom = (2.2 * self.wind_u as f64).max(1.0);
        let mut strong: Vec<&Vortex> = self
            .vortices
            .iter()
            .filter(|v| v.circulation.abs() / denom >= 0.12)
            .collect();
        strong.sort_by(|a, b| b.circulation.abs().total_cmp(&a.circulation.abs()));
        let mut picked: Vec<&Vortex> = Vec::new();
        for v in strong {
            if picked.len() >= MAX_VISIBLE_ARROWS {
                break;
            }
            if picked
                .iter()
                .all(|p| (p.x - v.x).abs() >= MIN_ARROW_SPACING)
            {
                picked.push(v);
            }
        }
        picked
    }

    /// 超音速时画出从试验件最前端张开的激波锥（马赫锥）线框。
    fn emit_shock_cone(&self, scene: &mut Scene3D) {
        let Some(mu_deg) = shock_angle_deg(self.mach()) else {
            return;
        };
        let mu = mu_deg.to_radians() as f32;
        let faces = bodies::rotated_faces(&self.body_body, self.angle, self.tilt);
        let mut min_x = f32::MAX;
        let mut min_y = f32::MAX;
        let mut max_y = f32::MIN;
        let mut min_z = f32::MAX;
        let mut max_z = f32::MIN;
        for p in faces.iter().flatten() {
            min_x = min_x.min(p.x);
            min_y = min_y.min(p.y);
            max_y = max_y.max(p.y);
            min_z = min_z.min(p.z);
            max_z = max_z.max(p.z);
        }
        if !min_x.is_finite() {
            return;
        }
        let apex = Vec3::new(min_x, (min_y + max_y) * 0.5, (min_z + max_z) * 0.5);
        let max_r = (self.tunnel_half_y().min(self.tunnel_half_z()) * 0.95).max(1.0);
        let tan_mu = mu.tan().clamp(0.05, 50.0);
        let max_len = (TUNNEL_HALF_X - min_x).max(1.0);
        let len = (max_r / tan_mu).min(max_len);
        let base_r = (len * tan_mu).min(max_r);
        let spokes = 16usize;
        for i in 0..spokes {
            let a = i as f32 / spokes as f32 * std::f32::consts::TAU;
            let end = Vec3::new(
                apex.x + len,
                apex.y + base_r * a.cos(),
                apex.z + base_r * a.sin(),
            );
            scene.lines.push(Line {
                from: apex,
                to: end,
                color: translucent(COLOR_SHOCK, 170),
                width: 0.12,
                dashed: false,
            });
        }
        // 三道同心圆环让激波锥的立体感更清楚。
        let ring_segments = 20usize;
        for frac in [0.4_f32, 0.7, 1.0] {
            let x = apex.x + len * frac;
            let r = base_r * frac;
            for i in 0..ring_segments {
                let a0 = i as f32 / ring_segments as f32 * std::f32::consts::TAU;
                let a1 = (i + 1) as f32 / ring_segments as f32 * std::f32::consts::TAU;
                let p0 = Vec3::new(x, apex.y + r * a0.cos(), apex.z + r * a0.sin());
                let p1 = Vec3::new(x, apex.y + r * a1.cos(), apex.z + r * a1.sin());
                scene.lines.push(Line {
                    from: p0,
                    to: p1,
                    color: translucent(COLOR_SHOCK, 95),
                    width: 0.07,
                    dashed: false,
                });
            }
        }
    }

    /// 高超声速黑障：在试验件头部画出包裹头部的等离子体鞘套。
    ///
    /// 不用球堆：用两层半透明的曲面多边形（免光照通道 `unlit_polygons`，
    /// 外紫内粉白）绕 x 轴放样出弓形激波后的等离子体鞘套，加 6 条发光流线；
    /// 各环带透明度/半径随时间轻微闪烁、起伏，像流动的等离子体光鞘。
    fn emit_plasma_sheath(&self, scene: &mut Scene3D) {
        let faces = bodies::rotated_faces(&self.body_body, self.angle, self.tilt);
        let mut min_x = f32::MAX;
        let mut max_x = f32::MIN;
        let mut min_y = f32::MAX;
        let mut max_y = f32::MIN;
        let mut min_z = f32::MAX;
        let mut max_z = f32::MIN;
        for p in faces.iter().flatten() {
            min_x = min_x.min(p.x);
            max_x = max_x.max(p.x);
            min_y = min_y.min(p.y);
            max_y = max_y.max(p.y);
            min_z = min_z.min(p.z);
            max_z = max_z.max(p.z);
        }
        if !min_x.is_finite() || !max_x.is_finite() {
            return;
        }
        let center_y = (min_y + max_y) * 0.5;
        let center_z = (min_z + max_z) * 0.5;
        let half_y = ((max_y - min_y) * 0.5).max(0.4);
        let half_z = ((max_z - min_z) * 0.5).max(0.4);
        let scale = half_y.max(half_z);
        let time = self.time as f32;
        let body_len = (max_x - min_x).max(scale);
        // Sheath stands off the nose by ~0.45 body radii and covers the nose
        // section, fading out before the rear of the body.
        let standoff = (scale * 0.48).max(0.45);
        let depth = (scale * 2.2).min(body_len * 0.55).max(scale * 0.9);
        let x_front = min_x - standoff;
        const STATIONS: usize = 7;
        const SEGMENTS: usize = 14;
        let ring_point = |u: f32, theta: f32, layer_scale: f32, x_shift: f32| -> Vec3 {
            // Parabolic bow cap from the detached tip, hugging the body after
            // the shoulder and tapering slightly toward the rear.
            let profile = if u < 0.48 {
                (u / 0.48).sqrt()
            } else {
                1.0 - 0.16 * (u - 0.48) / 0.52
            };
            let shimmer = 1.0 + 0.055 * (time * 8.5 + u * 6.0 + theta * 2.5).sin();
            let radius_y = half_y * layer_scale * profile * shimmer;
            let radius_z = half_z * layer_scale * profile * shimmer;
            let x = x_front
                + depth * u
                + x_shift
                + 0.10 * (time * 6.0 + u * 5.0 + theta * 1.5).sin() * u;
            Vec3::new(
                x,
                center_y + radius_y * theta.cos(),
                center_z + radius_z * theta.sin(),
            )
        };
        // Two nested translucent shells: violet outer sheath + brighter hot core.
        let layers: [(Rgba, f32, f32); 2] = [
            (COLOR_PLASMA, 1.12, 1.0),
            (Rgba::rgb(255, 170, 230), 0.86, 0.78),
        ];
        for (color, layer_scale, alpha_gain) in layers {
            let mut rings: Vec<Vec<Vec3>> = Vec::with_capacity(STATIONS);
            for station in 0..=STATIONS {
                let u = station as f32 / STATIONS as f32;
                let ring: Vec<Vec3> = (0..SEGMENTS)
                    .map(|seg| {
                        let theta = seg as f32 / SEGMENTS as f32 * std::f32::consts::TAU;
                        ring_point(u, theta, layer_scale, 0.0)
                    })
                    .collect();
                rings.push(ring);
            }
            for station in 0..STATIONS {
                let u0 = station as f32 / STATIONS as f32;
                let u1 = (station + 1) as f32 / STATIONS as f32;
                let fade = ((1.0 - (u0 + u1) * 0.5).max(0.0)).powf(1.2);
                let base_alpha = (118.0 * alpha_gain * fade + 14.0 * alpha_gain).min(190.0);
                for seg in 0..SEGMENTS {
                    let next = (seg + 1) % SEGMENTS;
                    let theta_mid = (seg as f32 + 0.5) / SEGMENTS as f32 * std::f32::consts::TAU;
                    let flicker =
                        0.82 + 0.18 * (time * 9.0 + theta_mid * 3.0 + station as f32 * 1.3).sin();
                    let alpha = (base_alpha * flicker).clamp(0.0, 255.0) as u8;
                    scene.unlit_polygons.push(Polygon {
                        corners: vec![
                            rings[station][seg],
                            rings[station][next],
                            rings[station + 1][next],
                            rings[station + 1][seg],
                        ],
                        color: translucent(color, alpha),
                    });
                }
            }
            // Filament streaks along the outer shell (glowing plasma flow lines).
            if layer_scale > 1.0 {
                let filaments = 6usize;
                for k in 0..filaments {
                    let theta = k as f32 / filaments as f32 * std::f32::consts::TAU + time * 0.35;
                    let mut previous: Option<Vec3> = None;
                    for station in (0..=STATIONS).step_by(2) {
                        let u = station as f32 / STATIONS as f32;
                        let point = ring_point(u, theta, layer_scale * 1.02, 0.02);
                        if let Some(prev) = previous {
                            let pulse =
                                0.65 + 0.35 * (time * 11.0 + k as f32 * 1.9 + station as f32).sin();
                            scene.lines.push(Line {
                                from: prev,
                                to: point,
                                color: translucent(Rgba::rgb(255, 190, 245), (120.0 * pulse) as u8),
                                width: 0.06,
                                dashed: false,
                            });
                        }
                        previous = Some(point);
                    }
                }
            }
        }
    }

    fn emit_tunnel(&self, scene: &mut Scene3D) {
        let half_y = self.tunnel_half_y();
        let half_z = self.tunnel_half_z();
        // 洞体线框：8 个角点连成 12 条棱。
        let corner =
            |sx: f32, sy: f32, sz: f32| Vec3::new(sx * TUNNEL_HALF_X, sy * half_y, sz * half_z);
        let corners = [
            corner(-1.0, -1.0, -1.0),
            corner(1.0, -1.0, -1.0),
            corner(1.0, 1.0, -1.0),
            corner(-1.0, 1.0, -1.0),
            corner(-1.0, -1.0, 1.0),
            corner(1.0, -1.0, 1.0),
            corner(1.0, 1.0, 1.0),
            corner(-1.0, 1.0, 1.0),
        ];
        for (a, b) in [
            (0, 1),
            (1, 2),
            (2, 3),
            (3, 0),
            (4, 5),
            (5, 6),
            (6, 7),
            (7, 4),
            (0, 4),
            (1, 5),
            (2, 6),
            (3, 7),
        ] {
            scene.lines.push(Line {
                from: corners[a],
                to: corners[b],
                color: WALL_COLOR,
                width: 0.3,
                dashed: false,
            });
        }
        // 底面网格（z = -H），按洞宽比例铺开。
        for k in -2..=2 {
            let y = k as f32 * half_y * 0.4;
            scene.lines.push(Line {
                from: Vec3::new(-TUNNEL_HALF_X, y, -half_z),
                to: Vec3::new(TUNNEL_HALF_X, y, -half_z),
                color: translucent(WALL_COLOR, 130),
                width: 0.14,
                dashed: false,
            });
        }
        for k in -3..=3 {
            let x = k as f32 * TUNNEL_HALF_X * 0.3;
            scene.lines.push(Line {
                from: Vec3::new(x, -half_y, -half_z),
                to: Vec3::new(x, half_y, -half_z),
                color: translucent(WALL_COLOR, 130),
                width: 0.14,
                dashed: false,
            });
        }
        // 远壁（y = -H）横向线。
        for k in 1..3 {
            let z = -half_z + k as f32 * (2.0 * half_z / 3.0);
            scene.lines.push(Line {
                from: Vec3::new(-TUNNEL_HALF_X, -half_y, z),
                to: Vec3::new(TUNNEL_HALF_X, -half_y, z),
                color: translucent(WALL_COLOR, 90),
                width: 0.12,
                dashed: false,
            });
        }
        // 入口的风向箭头（画在左端面外一点，展示来流方向与范围）。
        for zf in [-0.6_f32, -0.2, 0.2, 0.6] {
            for yf in [-0.5_f32, 0.5] {
                let z = zf * half_z;
                let y = yf * half_y;
                scene.lines.push(Line {
                    from: Vec3::new(-29.5, y, z),
                    to: Vec3::new(-26.5, y, z),
                    color: translucent(COLOR_SLOW, 200),
                    width: 0.3,
                    dashed: false,
                });
                scene.lines.push(Line {
                    from: Vec3::new(-27.2, y, z + 0.7),
                    to: Vec3::new(-26.5, y, z),
                    color: translucent(COLOR_SLOW, 200),
                    width: 0.26,
                    dashed: false,
                });
                scene.lines.push(Line {
                    from: Vec3::new(-27.2, y, z - 0.7),
                    to: Vec3::new(-26.5, y, z),
                    color: translucent(COLOR_SLOW, 200),
                    width: 0.26,
                    dashed: false,
                });
            }
        }
        // 试验件：真实的三维立体面片 + 描边；涡激振动时整体上下晃动。
        let shake = Vec3::new(0.0, 0.0, self.shake_z);
        let faces = bodies::rotated_faces(&self.body_body, self.angle, self.tilt);
        for (i, face) in faces.iter().enumerate() {
            let shaken: Vec<Vec3> = face.iter().map(|p| *p + shake).collect();
            let material = self
                .body_body
                .face_materials
                .as_ref()
                .and_then(|materials| materials.get(i))
                .copied();
            let color = match material {
                Some(bodies::BodyMaterial::Body) | None => self.body_color,
                Some(m) => bodies::material_color(m),
            };
            scene.polygons.push(Polygon {
                corners: shaken.clone(),
                color: translucent(color, 210),
            });
            for (i, p) in shaken.iter().enumerate() {
                scene.lines.push(Line {
                    from: *p,
                    to: shaken[(i + 1) % shaken.len()],
                    color: EDGE_COLOR,
                    width: 0.07,
                    dashed: false,
                });
            }
        }
    }

    fn emit_smoke(&self, scene: &mut Scene3D) {
        // 烟雾粒子：短拖尾线段，颜色随相对流速由蓝变亮黄。
        // 拖尾时长随画面流速缩短，保持拖尾长度约 1 个世界单位（高速时不会拖满整个风洞）。
        let trail_time = (1.05 / self.wind_u.max(0.1)).min(0.14);
        for p in &self.particles {
            let speed = (p.vx * p.vx + p.vy * p.vy + p.vz * p.vz).sqrt();
            let rel = speed / (self.wind_u * 1.7).max(0.1);
            let color = mix(COLOR_SLOW, COLOR_FAST, (rel - 0.35) / 0.65);
            scene.lines.push(Line {
                from: Vec3::new(
                    p.x - p.vx * trail_time,
                    p.y - p.vy * trail_time,
                    p.z - p.vz * trail_time,
                ),
                to: Vec3::new(p.x, p.y, p.z),
                color: translucent(color, 190),
                width: 0.07,
                dashed: false,
            });
            scene.spheres.push(Sphere {
                center: Vec3::new(p.x, p.y, p.z),
                radius: 0.10,
                color: translucent(color, 220),
            });
        }
    }
}

/// 某一点的气流速度：均匀风 + 贴体偏转 + 尾流旋涡（自由函数以便与粒子列表并行借用）。
fn flow_velocity(
    vortices: &std::collections::VecDeque<Vortex>,
    wind_u: f32,
    body: &bodies::BodyProfile,
    pose: bodies::Pose,
    x: f32,
    y: f32,
    z: f32,
) -> (f32, f32, f32) {
    let mut vx = wind_u;
    let mut vy = 0.0_f32;
    let mut vz = 0.0_f32;
    // 尾流旋涡的诱导速度（绕 y 轴的横涡，沿 y 向外衰减）。
    for v in vortices {
        let dx = x - v.x;
        let dz = z - v.z;
        let dy = y - v.y;
        let r2 = dx * dx + dz * dz;
        let core = 1.6;
        let falloff = (-dy * dy / 9.0).exp();
        let factor = v.circulation as f32 * falloff / (std::f32::consts::TAU * (r2 + core * core));
        vx += -dz * factor;
        vz += dx * factor;
    }
    // 贴体偏转：靠近表面时抵消流入分量并沿切向滑走（三维）。
    let (d, n) = bodies::body_sdf(Vec3::new(x, y, z), body, pose.yaw, pose.tilt);
    if d < INFLUENCE {
        let pen = ((INFLUENCE - d) / INFLUENCE).clamp(0.0, 1.0);
        let into = vx * n.x + vy * n.y + vz * n.z;
        if into < 0.0 {
            let cancel = -into * pen;
            vx += n.x * cancel;
            vy += n.y * cancel;
            vz += n.z * cancel;
            // 沿切向（与当前流速同向的切线）额外加速，让粒子明显「贴面滑过」。
            let mut t = Vec3::new(-n.y, n.z, -n.x);
            if t.x * vx + t.y * vy + t.z * vz < 0.0 {
                t = -t;
            }
            let t = t.normalized_or(Vec3::new(1.0, 0.0, 0.0));
            vx += t.x * cancel * 0.65;
            vy += t.y * cancel * 0.65;
            vz += t.z * cancel * 0.65;
        }
        // 伯努利观感：表面附近气流略加速。
        vx += wind_u * 0.3 * pen;
    }
    (vx, vy, vz)
}

/// 超音速（M > 1）时的激波锥/马赫锥半角 μ = arcsin(1/M)（度）；亚音速返回 None。
fn shock_angle_deg(mach: f64) -> Option<f64> {
    if mach.is_finite() && mach > 1.0 {
        Some((1.0 / mach).asin().to_degrees())
    } else {
        None
    }
}

/// 把阻力读数按大小换成 N / kN / MN。
fn format_force(newtons: f64) -> String {
    if newtons.is_finite() && newtons >= 1.0e6 {
        format!("{:.1} MN", newtons / 1.0e6)
    } else if newtons.is_finite() && newtons >= 1.0e3 {
        format!("{:.1} kN", newtons / 1.0e3)
    } else {
        format!("{newtons:.0} N")
    }
}

const ACTIONS: [ActionSpec; 17] = [
    ActionSpec {
        id: "cube",
        label: "立方体 (cube)",
        description: "钝头方块的尾流又宽又乱，涡旋最强",
    },
    ActionSpec {
        id: "tetrahedron",
        label: "正四面体 (tetrahedron)",
        description: "旋转四面体，看三角截面怎么改变绕流",
    },
    ActionSpec {
        id: "octahedron",
        label: "正八面体 (octahedron)",
        description: "旋转八面体，迎风宽度不断变化",
    },
    ActionSpec {
        id: "pyramid",
        label: "四棱锥 (pyramid)",
        description: "方形底面，和立方体一样钝",
    },
    ActionSpec {
        id: "cylinder",
        label: "圆柱 (cylinder)",
        description: "轴横着放是最经典的卡门涡街；转 90° 让轴顺风向，看绕流怎么变",
    },
    ActionSpec {
        id: "cone",
        label: "圆锥 (cone)",
        description: "尖朝风时非常流线，底面朝风时阻力大增",
    },
    ActionSpec {
        id: "sphere",
        label: "球体 (sphere)",
        description: "怎么转都一样的流线球",
    },
    ActionSpec {
        id: "race_car",
        label: "F1 赛车 (F1 car)",
        description: "开轮式 F1 赛车：前翼、大尾翼和大后轮带来下压力，也带来不小的阻力——转一转看空气怎么绕过尾翼",
    },
    ActionSpec {
        id: "van",
        label: "面包车 (van)",
        description: "方方正正的车厢像一个大盒子，迎风面大、阻力大",
    },
    ActionSpec {
        id: "airliner",
        label: "民航客机 (airliner)",
        description: "流线机身、后掠机翼和两台发动机，机头迎风时阻力很小",
    },
    ActionSpec {
        id: "f16",
        label: "F-16 战斗机 (F-16 fighter)",
        description: "单垂尾、气泡座舱、单发 + 切尖三角翼和边条翼：经典第三代战斗机外形",
    },
    ActionSpec {
        id: "j20",
        label: "歼-20 战斗机 (J-20 fighter)",
        description: "鸭翼 + 大三角翼 + 双外倾垂尾 + 双发尾喷口：中国隐身战斗机外形",
    },
    ActionSpec {
        id: "baidi",
        label: "白帝空天战机 (Baidi · 科幻概念)",
        description: "南天门计划科幻 IP 概念机（虚构，不是真实装备）：鸭嘴型扁宽机头 + 宽大梯形下反翼 + 外倾双垂尾",
    },
    ActionSpec {
        id: "super_sylph",
        label: "超极希露芙 (Super Sylph)",
        description: "动画《战斗妖精雪风》中的虚构战机（雪风前代）：细长尖机头 + 串联双座舱 + W 形翼（内段后掠 + 外段前掠）+ 双外倾垂尾",
    },
    ActionSpec {
        id: "mave",
        label: "雪风 FFR-41MR Mave",
        description: "动画《战斗妖精雪风》中的虚构战机（雪风后继）：炭黑机身白鼻尖、前掠可折翼、两片大外倾垂尾、双发二维矢量喷口",
    },
    ActionSpec {
        id: "rocket",
        label: "火箭 (rocket)",
        description: "多级火箭：整流罩、上面级、芯级、尾裙 + 四片尾翼和内凹喷管；把尾部转去迎风，阻力明显变大",
    },
    ActionSpec {
        id: "airfoil",
        label: "翼型 (airfoil)",
        description: "圆头尖尾的流线型机翼截面：空气顺着表面流过，几乎不脱涡——对比同方向的圆柱",
    },
];

impl Simulation for WindTunnelSim {
    fn metadata(&self) -> SimMetadata {
        METADATA
    }

    fn initial_view(&self) -> Option<CameraPreset> {
        // 按整个洞体的外接球自动取景。
        let half = self.tunnel_half_y();
        let radius = (TUNNEL_HALF_X * TUNNEL_HALF_X + 2.0 * half * half).sqrt();
        let distance = radius / (22.5_f32.to_radians()).sin() * 1.1;
        Some(CameraPreset {
            yaw: 0.55,
            pitch: 0.32,
            distance,
            target: Vec3::new(0.0, 0.0, 0.0),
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
        self.wind_u = 7.5;
        self.angle = 0.0;
        self.tilt = 0.0;
        self.shed_timer = 0.0;
        self.shed_sign = 1.0;
        self.shake_z = 0.0;
        self.shake_vz = 0.0;
        self.vortices.clear();
        let _ = self.params.set(PARAM_WIND, 25.0);
        let _ = self.params.set(PARAM_ANGLE, 0.0);
        let _ = self.params.set(PARAM_TILT, 0.0);
        self.select_body("cube");
        // 粒子铺满整条三维风洞，开局即是稳定流动的画面。
        let half_y = self.tunnel_half_y();
        let half_z = self.tunnel_half_z();
        self.particles = (0..PARTICLES)
            .map(|_| {
                let x = -TUNNEL_HALF_X + 2.0 * TUNNEL_HALF_X * self.rng.unit_f32();
                let y = -(half_y - 0.5) + 2.0 * (half_y - 0.5) * self.rng.unit_f32();
                let z = -(half_z - 0.5) + 2.0 * (half_z - 0.5) * self.rng.unit_f32();
                Particle {
                    x,
                    y,
                    z,
                    vx: self.wind_u,
                    vy: 0.0,
                    vz: 0.0,
                    age: 0.0,
                }
            })
            .collect();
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
        self.sync_wind();
        self.angle = self
            .params
            .get(PARAM_ANGLE)
            .unwrap_or(0.0)
            .clamp(0.0, 360.0);
        self.tilt = self
            .params
            .get(PARAM_TILT)
            .unwrap_or(0.0)
            .clamp(-90.0, 90.0);
        self.step_vortices(dt);
        self.step_shake(dt);
        self.step_particles(dt);
    }

    fn output(&self) -> SimOutput {
        let mut scene = Scene3D::default();
        self.emit_tunnel(&mut scene);
        self.emit_smoke(&mut scene);
        self.emit_shock_cone(&mut scene);
        let mach = self.mach();
        let blackout = mach > BLACKOUT_MACH;
        if blackout {
            self.emit_plasma_sheath(&mut scene);
        }
        // 只在画面上画少数几个清楚的旋涡箭头（太多太密会看不清）。
        for v in self.visible_vortices() {
            self.emit_vortex_arrows(&mut scene, v);
        }
        // 标签放在试验件永远够不到的位置（洞外上方）。
        let top_label_z = self.tunnel_half_z() + 3.4;
        scene.labels.push(Label {
            at: Vec3::new(0.0, 0.0, top_label_z),
            text: self.body_body.name,
            color: COLOR_NAME,
            size: 13.0,
        });
        scene.labels.push(Label {
            at: Vec3::new(-26.0, 0.0, top_label_z),
            text: "风 (wind)",
            color: COLOR_NAME,
            size: 12.0,
        });
        if mach > 1.0 {
            // 单独放在试验件名称上方一行（居中），避免和名称/风标签横向重叠。
            scene.labels.push(Label {
                at: Vec3::new(0.0, 0.0, top_label_z + 4.2),
                text: if blackout {
                    "音爆 + 黑障！(sonic boom + blackout)"
                } else {
                    "音爆！(sonic boom)"
                },
                color: if blackout { COLOR_PLASMA } else { COLOR_SHOCK },
                size: 13.0,
            });
        }
        let wind_display = self.params.get(PARAM_WIND).unwrap_or(25.0);
        let angle_display = self.params.get(PARAM_ANGLE).unwrap_or(0.0);
        let tilt_display = self.params.get(PARAM_TILT).unwrap_or(0.0);
        let drag = bodies::drag_force(&self.body_body, self.angle, self.tilt, wind_display);
        let max_speed = self
            .particles
            .iter()
            .map(|p| (p.vx * p.vx + p.vy * p.vy + p.vz * p.vz).sqrt())
            .fold(0.0_f32, f32::max);
        let speed_ratio = max_speed / self.wind_u.max(0.1);
        let mach_str = if mach > BLACKOUT_MACH {
            format!("{mach:.2} 倍声速（高超声速！）")
        } else if mach > 1.0 {
            format!("{mach:.2} 倍声速（超音速！）")
        } else {
            format!("{mach:.2} 倍声速（亚音速）")
        };
        let boom_str = match shock_angle_deg(mach) {
            Some(angle) => format!("有！激波锥半角 {angle:.0}°"),
            None => "没有（风速还没超过声速 340 m/s）".to_owned(),
        };
        let blackout_str = if blackout {
            "有！等离子体屏蔽无线电，通信中断".to_owned()
        } else {
            "没有（需要超过 5 倍声速 1700 m/s）".to_owned()
        };
        let wake = bodies::wake_factor(&self.body_body, self.angle, self.tilt);
        let wake_str = if wake < 0.3 {
            "很弱（流线型，几乎不脱涡）".to_owned()
        } else if wake < 0.7 {
            format!("较弱（{:.0}% 脱涡强度）", wake * 100.0)
        } else {
            format!("强（钝体，{:.0}% 脱涡强度）", wake * 100.0)
        };
        let shake_env = self.shake_envelope();
        let stability_str = if shake_env < 0.03 {
            "稳定（几乎不震）".to_owned()
        } else {
            format!("涡激振动！前后/上下晃动（振幅 {shake_env:.2}）")
        };
        let readouts = vec![
            Readout {
                label: "风速 (wind speed)".to_owned(),
                value: format!("{wind_display:.0} m/s"),
            },
            Readout {
                label: "马赫数 (Mach)".to_owned(),
                value: mach_str,
            },
            Readout {
                label: "音爆 (sonic boom)".to_owned(),
                value: boom_str,
            },
            Readout {
                label: "黑障 (blackout)".to_owned(),
                value: blackout_str,
            },
            Readout {
                label: "旋转角度 (rotation)".to_owned(),
                value: format!("{angle_display:.0}°"),
            },
            Readout {
                label: "俯仰角 (tilt)".to_owned(),
                value: format!("{tilt_display:.0}°"),
            },
            Readout {
                label: "空气阻力 (drag)".to_owned(),
                value: format_force(drag),
            },
            Readout {
                label: "尾流脱涡 (shedding)".to_owned(),
                value: wake_str,
            },
            Readout {
                label: "稳定性 (stability)".to_owned(),
                value: stability_str,
            },
            Readout {
                label: "尾流涡旋 (wake vortices)".to_owned(),
                value: format!("{} 个（卡门涡街）", self.vortices.len()),
            },
            Readout {
                label: "最快气流 (peak flow)".to_owned(),
                value: format!("{speed_ratio:.1} × 风速"),
            },
        ];
        SimOutput {
            scene,
            inset: None,
            chart: None,
            histogram: None,
            panels: Vec::new(),
            readouts,
        }
    }

    fn actions(&self) -> &[ActionSpec] {
        &ACTIONS
    }

    fn trigger_action(&mut self, id: &str) -> Result<(), SimError> {
        if self.select_body(id) {
            self.vortices.clear();
            self.shed_timer = 0.0;
            return Ok(());
        }
        Err(SimError::UnknownAction(id.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_sim() -> WindTunnelSim {
        let mut sim = WindTunnelSim::new();
        sim.reset(11);
        sim
    }

    fn run(sim: &mut WindTunnelSim, seconds: f64) {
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
    fn metadata_declares_physics_fluid_sim() {
        let sim = make_sim();
        let meta = sim.metadata();
        assert_eq!(meta.id, "wind_tunnel");
        assert_eq!(meta.subject, Subject::Physics);
        assert_eq!(meta.branch, "流体 (Fluids)");
        assert_eq!(sim.actions().len(), 17);
        assert!(sim.actions().iter().any(|a| a.id == "airfoil"));
        assert!(sim.actions().iter().any(|a| a.id == "f16"));
        assert!(sim.actions().iter().any(|a| a.id == "j20"));
        assert!(sim.actions().iter().any(|a| a.id == "baidi"));
        assert!(sim.actions().iter().any(|a| a.id == "super_sylph"));
        assert!(sim.actions().iter().any(|a| a.id == "mave"));
        assert!(!sim.actions().iter().any(|a| a.id == "auto_rotate"));
        // 元数据枚举更新：含 F1 / 白帝（科幻）/雪风两代（虚构）/火箭/翼型；hint 不再提风洞宽度。
        assert!(meta.summary.contains("F1"));
        assert!(meta.summary.contains("白帝") && meta.summary.contains("科幻"));
        assert!(meta.summary.contains("雪风") && meta.summary.contains("虚构"));
        assert!(meta.summary.contains("火箭") && meta.summary.contains("翼型"));
        assert!(meta.hint.contains("超极希露芙") && meta.hint.contains("Mave"));
        assert!(!meta.hint.contains("风洞宽度"));
        assert!(meta.note.contains("精细多边形") && meta.note.contains("凸块"));
        assert_eq!(sim.param_set().specs().len(), 3);
        let wind = sim
            .param_set()
            .specs()
            .iter()
            .find(|p| p.id == PARAM_WIND)
            .expect("wind spec")
            .clone();
        assert!(wind.max > SOUND_SPEED);
    }

    #[test]
    fn initial_state_has_full_3d_tunnel_and_wind() {
        let sim = make_sim();
        let output = sim.output();
        assert_eq!(readout(&output, "风速 (wind speed)"), "25 m/s");
        assert_eq!(readout(&output, "旋转角度 (rotation)"), "0°");
        assert!(readout(&output, "空气阻力 (drag)").ends_with('N'));
        assert_eq!(sim.particles.len(), PARTICLES);
        // 立方体试验件 = 6 个面片；洞体线框 12 条棱。
        assert_eq!(output.scene.polygons.len(), 6);
        // 名称标签在洞外（z 高于上壁）。
        let title = &output.scene.labels[0];
        assert!(title.at.z > TUNNEL_HALF_DEFAULT);
        assert_eq!(readout(&output, "风洞宽度 (tunnel width)"), "<missing>");
        // 默认视角是三维斜视角（能同时看到深度与高度）。
        let view = sim.initial_view().expect("initial view");
        assert!(view.pitch.abs() > 0.1 && view.yaw.abs() > 0.1);
    }

    #[test]
    fn tunnel_width_control_is_gone() {
        let mut sim = make_sim();
        assert!(
            !sim.param_set()
                .specs()
                .iter()
                .any(|p| p.id == "tunnel_width"),
            "tunnel_width param should be removed"
        );
        assert!(
            sim.param_set_mut().set("tunnel_width", 36.0).is_err(),
            "tunnel_width should not be settable"
        );
        assert!(matches!(
            sim.trigger_action("tunnel_width"),
            Err(SimError::UnknownAction(_))
        ));
        let output = sim.output();
        assert_eq!(readout(&output, "风洞宽度 (tunnel width)"), "<missing>");
        // 风洞线框固定为边长 20（半宽/半高 10）：12 条棱的端点都在 ±10 上。
        let wall_edges: Vec<&Line> = output
            .scene
            .lines
            .iter()
            .filter(|l| l.color == WALL_COLOR && l.width == 0.3)
            .collect();
        assert_eq!(
            wall_edges.len(),
            12,
            "tunnel wireframe should have 12 edges"
        );
        let max_y = wall_edges
            .iter()
            .flat_map(|l| [l.from, l.to])
            .map(|p| p.y.abs())
            .fold(0.0_f32, f32::max);
        let max_z = wall_edges
            .iter()
            .flat_map(|l| [l.from, l.to])
            .map(|p| p.z.abs())
            .fold(0.0_f32, f32::max);
        assert!((max_y - 10.0).abs() < 1e-4, "tunnel half-width: {max_y}");
        assert!((max_z - 10.0).abs() < 1e-4, "tunnel half-height: {max_z}");
        assert!(
            (2.0 * max_y - 20.0).abs() < 1e-4,
            "tunnel width should stay 20"
        );
    }

    #[test]
    fn face_materials_color_the_rendered_polygons() {
        let mut sim = make_sim();
        sim.trigger_action("race_car").expect("switch to race car");
        let face_count = sim.body_body.faces.len();
        assert!(face_count > 0);
        sim.body_body.face_materials = Some(vec![bodies::BodyMaterial::Tire; face_count]);
        let output = sim.output();
        assert_eq!(output.scene.polygons.len(), face_count);
        let tire = translucent(bodies::material_color(bodies::BodyMaterial::Tire), 210);
        assert!(
            output.scene.polygons.iter().all(|p| p.color == tire),
            "every face should take the Tire material color"
        );
        sim.body_body.face_materials = None;
        let output = sim.output();
        let body = translucent(sim.body_color, 210);
        assert_eq!(output.scene.polygons.len(), face_count);
        assert!(
            output.scene.polygons.iter().all(|p| p.color == body),
            "without face_materials every face should use the body color"
        );
    }

    #[test]
    fn f1_car_name_and_action_mention_f1() {
        let car = profiles()
            .into_iter()
            .find(|p| p.id == "race_car")
            .expect("race_car profile");
        assert!(car.name.contains("F1"), "profile name: {}", car.name);
        let mut sim = make_sim();
        let action = sim
            .actions()
            .iter()
            .find(|a| a.id == "race_car")
            .expect("race_car action");
        assert!(
            action.label.contains("F1"),
            "action label: {}",
            action.label
        );
        // 真实混合材质渲染：Body 面用车身主色，Tire 等面用固定材质色（Task 1 复审建议）。
        sim.trigger_action("race_car").expect("switch to F1 car");
        let output = sim.output();
        let mats = car.face_materials.as_ref().expect("F1 face materials");
        assert_eq!(output.scene.polygons.len(), mats.len());
        let body_color = translucent(sim.body_color, 210);
        let expected_body = mats
            .iter()
            .filter(|m| **m == bodies::BodyMaterial::Body)
            .count();
        let actual_body = output
            .scene
            .polygons
            .iter()
            .filter(|p| p.color == body_color)
            .count();
        assert_eq!(
            actual_body, expected_body,
            "Body faces should take the body main color"
        );
        let tire_color = translucent(bodies::material_color(bodies::BodyMaterial::Tire), 210);
        assert!(
            output.scene.polygons.iter().any(|p| p.color == tire_color),
            "Tire faces should take the Tire material color"
        );
    }

    #[test]
    fn body_outline_lines_are_thin() {
        let sim = make_sim();
        let output = sim.output();
        // 试验件每个面的描边线（EDGE_COLOR）：24 段圆锥等多面体上 0.22 太粗会发黑，改细到 ≤ 0.1。
        let outline: Vec<&Line> = output
            .scene
            .lines
            .iter()
            .filter(|l| l.color == EDGE_COLOR)
            .collect();
        let expected: usize = bodies::rotated_faces(&sim.body_body, sim.angle, sim.tilt)
            .iter()
            .map(|f| f.len())
            .sum();
        assert_eq!(
            outline.len(),
            expected,
            "every body face edge should be outlined"
        );
        let widest = outline.iter().map(|l| l.width).fold(0.0_f32, f32::max);
        assert!(
            widest <= 0.1,
            "body outline lines should be thin (≤ 0.1), got {widest}"
        );
        // 隧道线框宽度不跟着变细（仍是 0.3 的 12 条棱）。
        let wall = output
            .scene
            .lines
            .iter()
            .filter(|l| l.color == WALL_COLOR && l.width == 0.3)
            .count();
        assert_eq!(wall, 12, "tunnel wireframe width should stay 0.3");
    }

    #[test]
    fn smoke_trails_are_thin() {
        let sim = make_sim();
        let output = sim.output();
        // 每颗烟雾粒子的拖尾线终点就是粒子位置；旧线宽 0.2 太粗，要求 ≤ 0.1。
        let trails: Vec<&Line> = output
            .scene
            .lines
            .iter()
            .filter(|l| {
                sim.particles
                    .iter()
                    .any(|p| (l.to - Vec3::new(p.x, p.y, p.z)).length() < 1e-4)
            })
            .collect();
        assert_eq!(
            trails.len(),
            PARTICLES,
            "each particle should have one smoke trail"
        );
        let widest = trails.iter().map(|l| l.width).fold(0.0_f32, f32::max);
        assert!(
            widest <= 0.1,
            "smoke trail lines should be thin (≤ 0.1), got {widest}"
        );
        // 烟点小球也从 0.16 减到 0.10（不糊成一片）。
        let dots: Vec<&Sphere> = output
            .scene
            .spheres
            .iter()
            .filter(|s| {
                sim.particles
                    .iter()
                    .any(|p| (s.center - Vec3::new(p.x, p.y, p.z)).length() < 1e-4)
            })
            .collect();
        assert_eq!(
            dots.len(),
            PARTICLES,
            "each particle should have one smoke dot"
        );
        let biggest = dots.iter().map(|s| s.radius).fold(0.0_f32, f32::max);
        assert!(
            biggest <= 0.12,
            "smoke dots should be smaller (≤ 0.12), got {biggest}"
        );
        // 隧道线框宽度保持 0.3 不动。
        let wall = output
            .scene
            .lines
            .iter()
            .filter(|l| l.color == WALL_COLOR && l.width == 0.3)
            .count();
        assert_eq!(wall, 12, "tunnel wireframe width should stay 0.3");
    }

    #[test]
    fn particles_fill_3d_volume_stay_outside_the_body() {
        let mut sim = make_sim();
        run(&mut sim, 12.0);
        assert_eq!(sim.particles.len(), PARTICLES);
        let mut y_spread = 0.0_f32;
        for p in &sim.particles {
            assert!(p.x.is_finite() && p.y.is_finite() && p.z.is_finite());
            assert!(p.x.abs() <= TUNNEL_HALF_X + 0.6, "x out of tunnel: {}", p.x);
            assert!(p.y.abs() <= TUNNEL_HALF_DEFAULT, "y out of tunnel: {}", p.y);
            assert!(p.z.abs() <= TUNNEL_HALF_DEFAULT, "z out of tunnel: {}", p.z);
            y_spread = y_spread.max(p.y.abs());
            let (d, _) = bodies::body_sdf(
                Vec3::new(p.x, p.y, p.z),
                &sim.body_body,
                sim.angle,
                sim.tilt,
            );
            assert!(d > -0.12, "particle inside the body: d={d}");
        }
        // 粒子在深度方向真的铺开了（三维，不是一层平面）。
        assert!(y_spread > 5.0, "particles should span the tunnel depth");
    }

    #[test]
    fn particles_are_deflected_around_the_body() {
        let mut sim = make_sim();
        // 正对试验件上游中线的粒子应被推开（z 或 y 明显偏离 0）。
        sim.particles.clear();
        sim.particles.push(Particle {
            x: -8.0,
            y: 0.2,
            z: 0.1,
            vx: sim.wind_u,
            vy: 0.0,
            vz: 0.0,
            age: 0.0,
        });
        run(&mut sim, 6.0);
        let p = &sim.particles[0];
        assert!(
            p.z.abs() > 1.2 || p.y.abs() > 1.2 || p.x < -3.0,
            "particle should deflect around or slow before the body: x={} y={} z={}",
            p.x,
            p.y,
            p.z
        );
        let (d, _) = bodies::body_sdf(
            Vec3::new(p.x, p.y, p.z),
            &sim.body_body,
            sim.angle,
            sim.tilt,
        );
        assert!(d > -0.12);
    }

    #[test]
    fn wind_slider_changes_particle_speed_and_drag() {
        let mut sim = make_sim();
        sim.params.set(PARAM_WIND, 10.0).expect("set wind");
        sim.step(0.01);
        let (vx, _, _) = flow_velocity(
            &sim.vortices,
            sim.wind_u,
            &sim.body_body,
            bodies::Pose::new(sim.angle, sim.tilt),
            -20.0,
            0.0,
            5.0,
        );
        assert!(
            (vx - 3.0).abs() < 1e-3,
            "field wind should track slider: {vx}"
        );
        sim.params.set(PARAM_WIND, 40.0).expect("raise wind");
        sim.step(0.01);
        let (vx2, _, _) = flow_velocity(
            &sim.vortices,
            sim.wind_u,
            &sim.body_body,
            bodies::Pose::new(sim.angle, sim.tilt),
            -20.0,
            0.0,
            5.0,
        );
        assert!(vx2 > vx * 3.0, "wind doubled -> speed up");
        assert!(readout(&sim.output(), "空气阻力 (drag)").ends_with('N'));
    }

    #[test]
    fn angle_and_tilt_sliders_pose_the_body_without_auto_rotation() {
        let mut sim = make_sim();
        // 自动旋转按钮已移除；角度保持滑块设定值，不会自己转动。
        assert!(!sim.actions().iter().any(|a| a.id == "auto_rotate"));
        run(&mut sim, 1.0);
        assert_eq!(sim.angle, 0.0);
        sim.params.set(PARAM_ANGLE, 45.0).expect("set angle");
        sim.params.set(PARAM_TILT, -20.0).expect("set tilt");
        sim.step(0.01);
        assert!((sim.angle - 45.0).abs() < 1e-3);
        assert!((sim.tilt + 20.0).abs() < 1e-3);
        run(&mut sim, 1.0);
        assert!((sim.angle - 45.0).abs() < 1e-3);
        assert!((sim.tilt + 20.0).abs() < 1e-3);
        assert_eq!(readout(&sim.output(), "旋转角度 (rotation)"), "45°");
    }

    #[test]
    fn body_switch_actions_cover_all_test_bodies() {
        let mut sim = make_sim();
        for (id, label) in [
            ("cube", "cube"),
            ("tetrahedron", "tetrahedron"),
            ("octahedron", "octahedron"),
            ("pyramid", "pyramid"),
            ("cylinder", "cylinder"),
            ("cone", "cone"),
            ("sphere", "sphere"),
            ("race_car", "F1"),
            ("van", "van"),
            ("airliner", "airliner"),
            ("f16", "F-16"),
            ("j20", "J-20"),
            ("baidi", "白帝"),
            ("super_sylph", "超极希露芙"),
            ("mave", "Mave"),
            ("rocket", "rocket"),
            ("airfoil", "airfoil"),
        ] {
            sim.trigger_action(id).expect("switch body");
            assert_eq!(sim.body_id, id);
            // 名称标签跟着切换。
            assert!(
                sim.output()
                    .scene
                    .labels
                    .iter()
                    .any(|l| l.text.contains(label)),
                "{id} label missing"
            );
        }
        assert!(matches!(
            sim.trigger_action("torus"),
            Err(SimError::UnknownAction(_))
        ));
    }

    #[test]
    fn vortices_shed_behind_the_body_as_spinning_arrows_and_stay_bounded() {
        let mut sim = make_sim();
        run(&mut sim, 10.0);
        assert!(!sim.vortices.is_empty(), "bluff body sheds vortices");
        assert!(sim.vortices.len() <= MAX_VORTICES);
        let faces = bodies::rotated_faces(&sim.body_body, sim.angle, sim.tilt);
        let rear = faces.iter().flatten().map(|p| p.x).fold(f32::MIN, f32::max);
        for v in &sim.vortices {
            assert!(v.x > rear - 1.5, "vortex should be behind the body");
            assert!(v.y.abs() <= TUNNEL_HALF_DEFAULT - 3.0);
            assert!(v.circulation.abs() > 0.0);
        }
        // 涡旋读数与列表一致；箭头是折线（弧线段 + 箭头），不再是多边形圈。
        let output = sim.output();
        assert!(
            readout(&output, "尾流涡旋 (wake vortices)").contains(&sim.vortices.len().to_string())
        );
        let visible = sim.visible_vortices();
        assert!(!visible.is_empty());
        assert!(output.scene.lines.len() > visible.len() * ARC_SEGMENTS);
    }

    #[test]
    fn visible_vortex_arrows_are_capped_and_spaced_out() {
        let mut sim = make_sim();
        sim.params.set(PARAM_WIND, 60.0).expect("fast wind");
        // 跑很久让尾流里累积多个涡旋，但画面上最多只显示 MAX_VISIBLE_ARROWS 个。
        run(&mut sim, 30.0);
        let visible = sim.visible_vortices();
        assert!(
            visible.len() <= MAX_VISIBLE_ARROWS,
            "too many arrows: {}",
            visible.len()
        );
        for (i, a) in visible.iter().enumerate() {
            for b in &visible[i + 1..] {
                assert!((a.x - b.x).abs() >= MIN_ARROW_SPACING);
            }
        }
    }

    #[test]
    fn streamlined_airfoil_sheds_far_fewer_vortices_than_bluff_cube() {
        let mut cube_sim = make_sim();
        run(&mut cube_sim, 8.0);
        assert!(!cube_sim.vortices.is_empty(), "bluff cube sheds vortices");
        assert!(readout(&cube_sim.output(), "尾流脱涡 (shedding)").contains("强"));

        let mut foil_sim = make_sim();
        foil_sim.trigger_action("airfoil").expect("airfoil");
        run(&mut foil_sim, 8.0);
        assert!(
            foil_sim.vortices.is_empty(),
            "streamlined airfoil should shed almost no vortices"
        );
        let output = foil_sim.output();
        assert!(readout(&output, "尾流脱涡 (shedding)").contains("很弱"));
        assert!(readout(&output, "尾流涡旋 (wake vortices)").starts_with('0'));

        // 把翼型转反（尖尾迎风、圆头拖在后面）尾流脱涡又变强。
        foil_sim
            .params
            .set(PARAM_ANGLE, 180.0)
            .expect("reverse airfoil");
        foil_sim.step(0.01);
        assert!(readout(&foil_sim.output(), "尾流脱涡 (shedding)").contains("强"));
    }

    #[test]
    fn supersonic_wind_produces_sonic_boom_and_shock_cone() {
        let mut sim = make_sim();
        // 亚音速：没有音爆。
        assert_eq!(
            readout(&sim.output(), "马赫数 (Mach)"),
            "0.07 倍声速（亚音速）"
        );
        assert!(readout(&sim.output(), "音爆 (sonic boom)").starts_with("没有"));
        assert!(
            !sim.output()
                .scene
                .labels
                .iter()
                .any(|l| l.text.contains("sonic boom"))
        );
        let sub_lines = sim.output().scene.lines.len();

        // 恰好 340 m/s = 1 马赫，还不是超音速。
        sim.params.set(PARAM_WIND, 340.0).expect("set 340");
        sim.step(0.05);
        assert!(readout(&sim.output(), "音爆 (sonic boom)").starts_with("没有"));

        // 超音速：出现红色激波锥线框 + 音爆标签 + 读数。
        sim.params.set(PARAM_WIND, 680.0).expect("set Mach 2");
        sim.step(0.05);
        let output = sim.output();
        assert_eq!(readout(&output, "马赫数 (Mach)"), "2.00 倍声速（超音速！）");
        assert!(readout(&output, "音爆 (sonic boom)").contains("有"));
        assert!(readout(&output, "音爆 (sonic boom)").contains("30°"));
        let boom_label = output
            .scene
            .labels
            .iter()
            .find(|l| l.text.contains("sonic boom"))
            .expect("sonic boom label");
        // 标注单独放在试验件名称上方一行，避免横向文字重合。
        let name_label = &output.scene.labels[0];
        assert_eq!(boom_label.at.x, name_label.at.x);
        assert!(boom_label.at.z > name_label.at.z + 3.0);
        let shock_lines = output
            .scene
            .lines
            .iter()
            .filter(|l| l.color.r == COLOR_SHOCK.r && l.color.g == COLOR_SHOCK.g)
            .count();
        assert!(
            shock_lines >= 16 + 3 * 20,
            "shock cone missing: {shock_lines}"
        );
        // 亚音速多了激波锥的线，激波是额外画上去的。
        assert!(output.scene.lines.len() > sub_lines);
        // 画面流速被压缩到上限，数值仍是滑块风速。
        assert!(sim.wind_u <= WIND_VISUAL_MAX + 1e-3);
        assert!(readout(&output, "空气阻力 (drag)").ends_with('N'));
        assert_eq!(format_force(80.0), "80 N");
        assert_eq!(format_force(25_000.0), "25.0 kN");
        assert_eq!(format_force(4_500_000.0), "4.5 MN");
    }

    #[test]
    fn bluff_body_shakes_under_vortex_shedding_while_airfoil_stays_stable() {
        let mut sim = make_sim();
        // 第一次脱涡发生在约 4.5 s 之前：之前基本没震动。
        run(&mut sim, 4.0);
        assert!(
            sim.shake_envelope() < 0.02,
            "should be calm before shedding"
        );
        assert!(readout(&sim.output(), "稳定性 (stability)").contains("稳定"));
        // 脱涡后斑块物体被交替的力推得上下震动（涡激振动），readout 同步。
        run(&mut sim, 1.2);
        assert!(!sim.vortices.is_empty());
        assert!(
            sim.shake_envelope() > 0.08,
            "vortex shedding should shake the body: {}",
            sim.shake_envelope()
        );
        assert!(sim.shake_z.abs() < 1.3);
        assert!(
            readout(&sim.output(), "稳定性 (stability)").contains("涡激振动"),
            "stability readout: {}",
            readout(&sim.output(), "稳定性 (stability)")
        );
        // 试验件画出来的顶点的确跟着位移（对比没有震动时的几何）。
        let output = sim.output();
        let shaken_first = output.scene.polygons[0].corners[0];
        let rest_first = bodies::rotated_faces(&sim.body_body, sim.angle, sim.tilt)[0][0];
        assert!(
            (shaken_first.z - rest_first.z - sim.shake_z).abs() < 1e-4,
            "body polygons should be shifted by shake_z"
        );

        // 流线型翼型几乎不脱涡，也就几乎不震动。
        let mut foil = make_sim();
        foil.trigger_action("airfoil").expect("airfoil");
        run(&mut foil, 15.0);
        assert!(foil.vortices.is_empty());
        assert!(foil.shake_envelope() < 0.02, "airfoil should stay calm");
        assert!(readout(&foil.output(), "稳定性 (stability)").contains("稳定"));

        // 重置后震动清零。
        sim.reset(11);
        assert_eq!(sim.shake_z, 0.0);
        assert_eq!(sim.shake_vz, 0.0);
    }

    #[test]
    fn hypersonic_speed_produces_blackout_plasma_sheath() {
        let mut sim = make_sim();
        // 亚音速 / 超音速（M = 2）还没有黑障。
        assert!(readout(&sim.output(), "黑障 (blackout)").starts_with("没有"));
        sim.params.set(PARAM_WIND, 680.0).expect("Mach 2");
        sim.step(0.05);
        let out = sim.output();
        assert!(readout(&out, "黑障 (blackout)").starts_with("没有"));
        assert_eq!(out.scene.spheres.len(), PARTICLES);
        assert!(!out.scene.labels.iter().any(|l| l.text.contains("黑障")));

        // 恰好 5 倍声速（1700 m/s）还不是高超声速（阈值 M > 5）。
        sim.params.set(PARAM_WIND, 1700.0).expect("M = 5");
        sim.step(0.05);
        let out = sim.output();
        assert!(readout(&out, "黑障 (blackout)").starts_with("没有"));
        assert_eq!(out.scene.spheres.len(), PARTICLES);

        // 超过 5 倍声速：出现黑障 + 紫色等离子体光团 + 标签。
        sim.params.set(PARAM_WIND, 3400.0).expect("M = 10");
        sim.step(0.05);
        let out = sim.output();
        assert_eq!(readout(&out, "马赫数 (Mach)"), "10.00 倍声速（高超声速！）");
        assert!(readout(&out, "黑障 (blackout)").starts_with("有"));
        assert!(readout(&out, "黑障 (blackout)").contains("等离子体"));
        assert!(out.scene.labels.iter().any(|l| l.text.contains("黑障")));
        assert!(
            out.scene
                .labels
                .iter()
                .any(|l| l.text.contains("sonic boom"))
        );
        // Plasma sheath is drawn as translucent unlit polygon shells + streaks,
        // not as extra bubble spheres.
        assert_eq!(
            out.scene.spheres.len(),
            PARTICLES,
            "blackout should not add bubble spheres: {}",
            out.scene.spheres.len()
        );
        assert!(
            out.scene.unlit_polygons.len() >= 100,
            "plasma sheath polygon shells missing: {}",
            out.scene.unlit_polygons.len()
        );
        assert!(out.scene.unlit_polygons.iter().any(|p| {
            p.color.r == COLOR_PLASMA.r && p.color.b == COLOR_PLASMA.b && p.color.a < 255
        }));
        assert!(
            out.scene
                .unlit_polygons
                .iter()
                .any(|p| { p.color.r == 255 && p.color.b == 230 && p.color.a < 255 })
        );
        assert!(
            out.scene
                .unlit_polygons
                .iter()
                .all(|p| { p.corners.len() == 4 && p.corners.iter().all(|c| c.is_finite()) })
        );
        assert!(out.scene.spheres.len() < 600);
        assert!(out.scene.lines.len() < 1500);
        // 所有球/线坐标有限。
        assert!(
            out.scene
                .spheres
                .iter()
                .all(|s| s.center.is_finite() && s.radius.is_finite())
        );
        assert!(
            out.scene
                .lines
                .iter()
                .all(|l| l.from.is_finite() && l.to.is_finite())
        );
        // 高超声速时马赫锥半角很小（M=10 -> arcsin(0.1) ≈ 5.7°）。
        let angle = shock_angle_deg(10.0).expect("Mach 10 angle");
        assert!(angle > 5.0 && angle < 6.0, "Mach 10 angle {angle}");
        // 回到亚音速黑障消失。
        sim.params.set(PARAM_WIND, 25.0).expect("slow");
        sim.step(0.05);
        assert!(readout(&sim.output(), "黑障 (blackout)").starts_with("没有"));
        assert_eq!(sim.output().scene.spheres.len(), PARTICLES);
    }

    #[test]
    fn shock_angle_follows_sin_mu_equals_one_over_mach() {
        assert!(shock_angle_deg(0.5).is_none());
        assert!(shock_angle_deg(1.0).is_none());
        let m2 = shock_angle_deg(2.0).expect("Mach 2");
        assert!((m2 - 30.0).abs() < 1e-4, "Mach 2 angle {m2}");
        let m145 = shock_angle_deg(400.0 / SOUND_SPEED).expect("Mach 1.18");
        // 马赫数越大，激波锥越窄。
        assert!(m145 > m2 + 15.0);
        assert!((m145.to_radians().sin() - (SOUND_SPEED / 400.0)).abs() < 1e-4);
    }

    #[test]
    fn supersonic_output_stays_bounded_for_every_body() {
        let mut sim = make_sim();
        for id in [
            "cube",
            "cylinder",
            "cone",
            "sphere",
            "race_car",
            "van",
            "airliner",
            "f16",
            "j20",
            "baidi",
            "super_sylph",
            "mave",
            "rocket",
            "airfoil",
        ] {
            sim.trigger_action(id).expect("switch");
            sim.params.set(PARAM_WIND, 680.0).expect("Mach 2 wind");
            sim.params.set(PARAM_ANGLE, 25.0).expect("angle");
            run(&mut sim, 0.5);
            let output = sim.output();
            assert!(
                output
                    .scene
                    .lines
                    .iter()
                    .all(|l| l.from.is_finite() && l.to.is_finite()),
                "{id} lines not finite"
            );
            // 车辆面数预算 ≤ 420（描边线 ≈ 面顶点总数 + 固定烟雾/激波线 ~550），
            // 因此按新面数预算给单件上限留到 3000 条线。
            assert!(output.scene.lines.len() < 3000, "{id} too many lines");
            assert!(
                output
                    .scene
                    .labels
                    .iter()
                    .any(|l| l.text.contains("sonic boom")),
                "{id} missing sonic boom label"
            );
        }
    }

    #[test]
    fn deterministic_same_seed_and_reset_restores_start() {
        let mut a = make_sim();
        let mut b = make_sim();
        run(&mut a, 15.0);
        run(&mut b, 15.0);
        assert_eq!(a.output(), b.output());
        a.reset(11);
        let fresh = make_sim();
        assert_eq!(a.output(), fresh.output());
        assert_eq!(a.particles.len(), PARTICLES);
        let before = a.time;
        a.step(f64::NAN);
        a.step(f64::INFINITY);
        a.step(-1.0);
        assert_eq!(a.time, before);
    }

    #[test]
    fn output_stays_finite_across_bodies_angles_and_winds() {
        let mut sim = make_sim();
        for id in [
            "cube",
            "tetrahedron",
            "octahedron",
            "pyramid",
            "cylinder",
            "cone",
            "sphere",
            "race_car",
            "van",
            "airliner",
            "f16",
            "j20",
            "baidi",
            "super_sylph",
            "mave",
            "rocket",
            "airfoil",
        ] {
            sim.trigger_action(id).expect("switch");
            for angle in [0.0_f64, 30.0, 95.0, 180.0, 300.0] {
                for tilt in [0.0_f64, -45.0, 90.0] {
                    sim.params.set(PARAM_ANGLE, angle).expect("set angle");
                    sim.params.set(PARAM_TILT, tilt).expect("set tilt");
                    sim.step(0.01);
                    sim.params.set(PARAM_WIND, 60.0).expect("set wind");
                    sim.step(0.01);
                    let output = sim.output();
                    assert!(
                        output.scene.spheres.iter().all(|s| s.center.is_finite()),
                        "{id} sphere not finite"
                    );
                    assert!(
                        output
                            .scene
                            .lines
                            .iter()
                            .all(|l| l.from.is_finite() && l.to.is_finite()),
                        "{id} line not finite"
                    );
                    assert!(
                        output
                            .scene
                            .polygons
                            .iter()
                            .all(|p| p.corners.iter().all(|c| c.is_finite())),
                        "{id} polygon not finite"
                    );
                    assert!(output.scene.lines.len() < 3000);
                    assert!(output.scene.spheres.len() < 600);
                }
            }
        }
    }
}
