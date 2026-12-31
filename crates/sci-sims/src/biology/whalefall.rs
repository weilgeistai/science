//! Whale fall ("一鲸落，万物生"): a 2D depth cross-section showing a dead whale
//! sinking from the surface to the deep seafloor, followed by the four classic
//! whale-fall ecological stages and what organisms at each level gain.
//!
//! Animal pictures are public-domain NOAA / Wikimedia Commons photos embedded
//! as circular medallion textures in `sci-viz`.

use sci_core::{
    ActionSpec, CameraPreset, Label, Line, ParamSet, Readout, Rgba, Scene3D, SceneImage, SimError,
    SimMetadata, SimOutput, Simulation, Sphere, Subject, TEXTURE_WHALEFALL_BG,
    TEXTURE_WHALEFALL_CORAL, TEXTURE_WHALEFALL_CRAB, TEXTURE_WHALEFALL_HAGFISH,
    TEXTURE_WHALEFALL_SHARK, TEXTURE_WHALEFALL_TUBEWORM, TEXTURE_WHALEFALL_WHALE, Vec3,
};

pub(crate) const METADATA: SimMetadata = SimMetadata {
    id: "whale_fall",
    title: "一鲸落，万物生 (Whale Fall)",
    subject: Subject::Biology,
    branch: "深海生态 (Deep-Sea Ecology)",
    tags: &[
        "鲸落 (whale fall)",
        "深海生态 (deep-sea ecology)",
        "物质循环 (nutrient cycling)",
    ],
    summary: "模拟鲸鱼死亡后下沉到海底，以及四个阶段里每一层海洋生物从鲸落 (whale fall) 中获得了什么。",
    hint: "自动演示鲸落 (whale fall) 全过程：鲸鱼尸体从海面缓缓下沉，沉到约 400 m 时鲨鱼 (shark) 最先追上来、约 1300 m 盲鳗 (hagfish) 赶到、约 2200 m 深海蟹 (deep-sea crab) 加入，一路跟随鲸尸下沉；落底后依次进入移动清道夫 (scavenger)、机会主义者 (opportunist)、化能自养 (chemoautotrophy) 和礁石 (reef) 四个阶段。也可以点左边按钮直接跳到任一阶段观察。",
    note: "小知识：鲸落 (whale fall) 是鲸鱼死亡后沉入深海形成的特殊生态系统 (ecosystem)。(1) 移动清道夫 (scavenger) 阶段（数月至 2 年）：鲨鱼 (shark)、盲鳗 (hagfish)、深海蟹 (deep-sea crab) 等大型食腐动物先吃掉约 90% 的软组织 (soft tissue)；(2) 机会主义者 (opportunist) 阶段（数月至 2 年）：多毛类 (polychaete)、甲壳类 (crustacean)、骨蠕虫 (Osedax) 等小型无脊椎动物取食残余碎屑，骨蠕虫还能分解骨头里的脂类 (lipid)；(3) 化能自养 (chemoautotrophy) 阶段（数十年）：厌氧细菌 (anaerobic bacteria) 分解骨脂产生硫化氢 H2S，化能合成细菌 (chemosynthetic bacteria) 利用 H2S 的化学能 (chemical energy) 制造有机物，养活管状蠕虫 (tube worm)、蛤类、螺类等；(4) 礁石 (reef) 阶段（数十年至百年）：剩下的矿化鲸骨成为深海珊瑚 (coral)、海绵 (sponge)、海葵 (sea anemone) 等附着生物的硬底栖息地 (hard substrate habitat)。一具鲸落可维持深海群落数十年，是海洋表层有机物向深海输送的重要途径。教学简化：时间为示意加速，生物照片来自 Wikimedia Commons 公有领域（NOAA）素材。",
    canvas_hint: "点击左侧按钮跳到阶段 · Shift/右键拖拽旋转视角 · 双击复位",
};

const ACTION_SCAVENGER: &str = "stage_scavenger";
const ACTION_OPPORTUNIST: &str = "stage_opportunist";
const ACTION_CHEMO: &str = "stage_chemosynthesis";
const ACTION_REEF: &str = "stage_reef";

const ACTIONS: [ActionSpec; 4] = [
    ActionSpec {
        id: ACTION_SCAVENGER,
        label: "清道夫阶段 (scavenger stage)",
        description: "移动清道夫 (scavenger)：鲨鱼 (shark)、盲鳗 (hagfish)、深海蟹 (deep-sea crab) 吃掉约 90% 的软组织 (soft tissue)",
    },
    ActionSpec {
        id: ACTION_OPPORTUNIST,
        label: "机会主义者 (opportunist)",
        description: "小型无脊椎动物 (invertebrate) 获得残余碎屑和骨头里的脂类 (lipid)",
    },
    ActionSpec {
        id: ACTION_CHEMO,
        label: "化能合成阶段 (chemosynthesis)",
        description: "细菌 (bacterium) 用骨脂分解出的 H2S 制造有机物 (organic matter)，养活管状蠕虫 (tube worm) 等",
    },
    ActionSpec {
        id: ACTION_REEF,
        label: "礁石阶段 (reef stage)",
        description: "鲸骨成为珊瑚 (coral)、海绵 (sponge)、海葵 (sea anemone) 等附着生物的硬底栖息地 (hard substrate habitat)",
    },
];

const SINK_DURATION: f64 = 12.0;
const STAGE_DURATION: f64 = 5.0;
const STAGE_STARTS: [f64; 4] = [12.0, 17.0, 22.0, 27.0];
const END_TIME: f64 = 32.0;

const SURFACE_Z: f32 = 18.0;
const FLOOR_Z: f32 = -14.0;
const WHALE_REST_Z: f32 = -9.4;
const WHALE_START_Z: f32 = SURFACE_Z;
const DEPTH_METERS: f32 = 3000.0;

/// 清道夫出现的深度：鲸尸沉过这些深度时，它们才陆续出现并跟随下沉。
/// 鲨鱼、盲鳗会游泳，可以跟随；深海蟹是底栖动物，只在鲸尸接近海底时
/// 出现，趴在海床上向落点爬过去。
/// （注：视觉上鲸鱼停在 z=-9.4 的海床上方，对应读数约 2570 m，
/// 落底后读数直接显示 3000 m 海底。）
const SHARK_DEPTH: f32 = 400.0;
const HAGFISH_DEPTH: f32 = 1300.0;
const CRAB_DEPTH: f32 = 2400.0;

const COLOR_LABEL: Rgba = Rgba::rgb(241, 245, 249);
const COLOR_HINT: Rgba = Rgba::with_alpha(186, 230, 253, 220);
const COLOR_DEPTH_LINE: Rgba = Rgba::with_alpha(148, 197, 255, 65);
const COLOR_SURFACE: Rgba = Rgba::with_alpha(125, 211, 252, 220);
const COLOR_FLOOR: Rgba = Rgba::with_alpha(214, 190, 140, 235);
const COLOR_BONE: Rgba = Rgba::with_alpha(238, 232, 210, 235);
const COLOR_SNOW: Rgba = Rgba::with_alpha(203, 213, 225, 110);
const COLOR_CHEM: Rgba = Rgba::rgb(56, 189, 248);
const COLOR_BACTERIA: Rgba = Rgba::rgb(250, 204, 21);
const COLOR_WORM: Rgba = Rgba::rgb(251, 146, 60);

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn depth_meters(z: f32) -> f32 {
    ((SURFACE_Z - z) / (SURFACE_Z - FLOOR_Z)).clamp(0.0, 1.0) * DEPTH_METERS
}

/// Rotated square medallion in the x–z diagram plane.
fn push_medallion(
    scene: &mut Scene3D,
    texture: &'static str,
    x: f32,
    z: f32,
    size: f32,
    angle: f32,
    opacity: f32,
) {
    let opacity = if opacity.is_finite() {
        opacity.clamp(0.0, 1.0)
    } else {
        0.0
    };
    if opacity <= 0.001 {
        return;
    }
    let half = size * 0.5;
    let (sin_a, cos_a) = angle.sin_cos();
    let point = |lx: f32, lz: f32| {
        Vec3::new(
            x + lx * cos_a - lz * sin_a,
            0.0,
            z + lx * sin_a + lz * cos_a,
        )
    };
    scene.images.push(SceneImage {
        corners: [
            point(-half, half),
            point(half, half),
            point(half, -half),
            point(-half, -half),
        ],
        texture,
        opacity,
    });
}

fn push_line(scene: &mut Scene3D, a: Vec3, b: Vec3, color: Rgba, width: f32) {
    scene.lines.push(Line {
        from: a,
        to: b,
        color,
        width,
        dashed: false,
    });
}

/// Simplified whale skeleton (skull + spine + rib arcs) drawn on the seafloor.
fn emit_skeleton(scene: &mut Scene3D, alpha: f32) {
    let alpha = if alpha.is_finite() {
        alpha.clamp(0.0, 1.0)
    } else {
        0.0
    };
    if alpha <= 0.01 {
        return;
    }
    let color = Rgba::with_alpha(
        COLOR_BONE.r,
        COLOR_BONE.g,
        COLOR_BONE.b,
        (alpha * 235.0) as u8,
    );
    let base_z = -11.2;
    // Spine.
    let mut previous = Vec3::new(-7.5, 0.0, base_z - 0.4);
    for i in 1..=12 {
        let f = i as f32 / 12.0;
        let x = -7.5 + 13.5 * f;
        let z = base_z - 0.4 * (f * 6.0).sin() + 0.35 * f;
        let point = Vec3::new(x, 0.0, z);
        push_line(scene, previous, point, color, 0.34);
        previous = point;
    }
    // Skull (circle + jaw).
    let skull = Vec3::new(7.2, 0.0, -10.4);
    let mut prev: Option<Vec3> = None;
    for i in 0..=14 {
        let angle = i as f32 / 14.0 * std::f32::consts::TAU;
        let p = Vec3::new(
            skull.x + 1.3 * angle.cos(),
            0.0,
            skull.z + 1.0 * angle.sin(),
        );
        if let Some(pr) = prev {
            push_line(scene, pr, p, color, 0.28);
        }
        prev = Some(p);
    }
    push_line(
        scene,
        Vec3::new(skull.x - 0.3, 0.0, skull.z - 0.9),
        Vec3::new(skull.x + 2.6, 0.0, skull.z - 1.3),
        color,
        0.24,
    );
    // Rib arcs arching up from the spine.
    for i in 0..7 {
        let x0 = -4.6 + i as f32 * 1.5;
        let mut prev: Option<Vec3> = None;
        for k in 0..=8 {
            let f = k as f32 / 8.0;
            let x = x0 + 1.15 * f;
            let z = base_z + 3.6 * (f * std::f32::consts::PI).sin();
            let p = Vec3::new(x, 0.0, z);
            if let Some(pr) = prev {
                push_line(scene, pr, p, color, 0.22);
            }
            prev = Some(p);
        }
    }
}

fn emit_sea_background(scene: &mut Scene3D, time: f64) {
    let t = time as f32;
    scene.images.push(SceneImage {
        corners: [
            Vec3::new(-38.0, 0.0, 24.0),
            Vec3::new(38.0, 0.0, 24.0),
            Vec3::new(38.0, 0.0, -24.0),
            Vec3::new(-38.0, 0.0, -24.0),
        ],
        texture: TEXTURE_WHALEFALL_BG,
        opacity: 1.0,
    });
    // Wavy sea surface.
    let mut prev = Vec3::new(-34.0, 0.0, SURFACE_Z);
    for i in 1..=64 {
        let x = -34.0 + 68.0 * i as f32 / 64.0;
        let z = SURFACE_Z + 0.32 * (x * 0.42 + t * 1.4).sin();
        let p = Vec3::new(x, 0.0, z);
        push_line(scene, prev, p, COLOR_SURFACE, 0.22);
        prev = p;
    }
    // Depth guide lines and labels.
    for (z, label) in [
        (SURFACE_Z, "海面 (sea surface) 0 m"),
        (7.0, "1000 m"),
        (-4.0, "2000 m"),
        (FLOOR_Z, "海底 (seafloor) 3000 m"),
    ] {
        let mut x: f32 = -33.0;
        while x < 33.0 {
            let end = (x + 1.2).min(33.0);
            push_line(
                scene,
                Vec3::new(x, 0.0, z),
                Vec3::new(end, 0.0, z),
                COLOR_DEPTH_LINE,
                0.10,
            );
            x += 2.0;
        }
        scene.labels.push(Label {
            at: Vec3::new(-27.5, 0.0, z + 1.15),
            text: label,
            color: COLOR_HINT,
            size: 9.5,
        });
    }
    // Bumpy seafloor.
    let mut prev = Vec3::new(-34.0, 0.0, FLOOR_Z - 0.8);
    for i in 1..=80 {
        let x = -34.0 + 68.0 * i as f32 / 80.0;
        let z = FLOOR_Z + 0.35 * (x * 0.45).sin() + 0.18 * (x * 1.1 + 1.0).sin();
        let p = Vec3::new(x, 0.0, z);
        push_line(scene, prev, p, COLOR_FLOOR, 0.32);
        prev = p;
    }
    // Seafloor pebbles and sediment.
    for i in 0..34 {
        let k = i as f32;
        let x = -32.0 + 64.0 * ((k * 0.618_034).fract());
        let z = FLOOR_Z - 0.5 - 0.35 * ((i * 7) % 3) as f32;
        let shade = 150 + ((i * 17) % 50) as u8;
        scene.spheres.push(Sphere {
            center: Vec3::new(x, -0.4, z),
            radius: 0.16 + 0.08 * ((i % 4) as f32),
            color: Rgba::rgb(shade, shade - 18, shade - 55),
        });
    }
    // Marine snow drifting slowly downward.
    let span = SURFACE_Z - FLOOR_Z;
    for i in 0..34 {
        let k = i as f32;
        let phase = (k * 0.618_034).fract();
        let speed = 0.55 + 0.55 * ((k * 1.37).sin() * 0.5 + 0.5);
        let drop = ((phase * span + t * speed) % span).abs();
        let base_x = -31.0 + 62.0 * ((k * 0.754_877).fract());
        let x = base_x + 0.7 * (t * 0.6 + phase * 9.0).sin();
        let z = SURFACE_Z - drop;
        scene.spheres.push(Sphere {
            center: Vec3::new(x, -0.1, z),
            radius: 0.07 + 0.05 * ((i % 3) as f32),
            color: COLOR_SNOW,
        });
    }
}

fn emit_worms(scene: &mut Scene3D, time: f64) {
    let t = time as f32;
    for i in 0..12 {
        let k = i as f32;
        let x0 = -5.2 + 10.4 * ((k * 0.618_034).fract());
        let z0 = -11.0 + 3.4 * ((k * 0.381_966).fract());
        let phase = t * 2.2 + k * 1.3;
        let mut prev: Option<Vec3> = None;
        for s in 0..=5 {
            let f = s as f32 / 5.0;
            let p = Vec3::new(
                x0 + 0.55 * f + 0.18 * (phase + f * 5.0).sin(),
                0.0,
                z0 + 0.20 * (phase * 0.8 + f * 6.0).cos(),
            );
            if let Some(pr) = prev {
                push_line(scene, pr, p, COLOR_WORM, 0.17);
            }
            prev = Some(p);
        }
        scene.spheres.push(Sphere {
            center: Vec3::new(x0, 0.0, z0),
            radius: 0.10,
            color: COLOR_WORM,
        });
    }
}

fn emit_bubbles_and_bacteria(scene: &mut Scene3D, time: f64) {
    let t = time as f32;
    for i in 0..12 {
        let k = i as f32;
        let x = -5.0 + 10.0 * ((k * 0.618_034).fract());
        let rise = ((t * 0.5 + k * 0.7) % 6.0).abs();
        let z = -11.2 + rise;
        scene.spheres.push(Sphere {
            center: Vec3::new(x + 0.4 * (t * 1.2 + k).sin(), 0.0, z),
            radius: 0.14,
            color: COLOR_CHEM,
        });
    }
    for i in 0..16 {
        let k = i as f32;
        let x = -6.0 + 12.0 * ((k * 0.618_034).fract());
        let z = -11.0 + 4.0 * ((k * 0.381_966).fract());
        scene.spheres.push(Sphere {
            center: Vec3::new(x, 0.1, z),
            radius: 0.10,
            color: COLOR_BACTERIA,
        });
    }
}

/// Whale-fall diagram simulation.
pub struct WhaleFallSim {
    params: ParamSet,
    time: f64,
}

impl Default for WhaleFallSim {
    fn default() -> Self {
        Self::new()
    }
}

impl WhaleFallSim {
    /// Creates the simulation at t = 0 (whale starting to sink).
    pub fn new() -> Self {
        let mut sim = Self {
            params: ParamSet::new(Vec::new()).unwrap_or_default(),
            time: 0.0,
        };
        sim.reset(0);
        sim
    }

    fn stage(&self) -> usize {
        if self.time < STAGE_STARTS[0] {
            0
        } else if self.time < STAGE_STARTS[1] {
            1
        } else if self.time < STAGE_STARTS[2] {
            2
        } else if self.time < STAGE_STARTS[3] {
            3
        } else {
            4
        }
    }

    fn stage_progress(&self) -> f32 {
        let t = self.time;
        if t < STAGE_STARTS[0] {
            (t / SINK_DURATION).clamp(0.0, 1.0) as f32
        } else if t < END_TIME {
            let index = (self.stage() - 1).min(3);
            ((t - STAGE_STARTS[index]) / STAGE_DURATION).clamp(0.0, 1.0) as f32
        } else {
            1.0
        }
    }

    fn whale_position(&self) -> (f32, f32, f32) {
        if self.time < SINK_DURATION {
            let p = ease((self.time / SINK_DURATION) as f32);
            let x = -2.0 + 2.0 * p + 0.6 * (p * std::f32::consts::TAU).sin();
            let z = lerp(WHALE_START_Z, WHALE_REST_Z, p);
            let angle = 0.35 * (p * std::f32::consts::PI * 2.0).sin() * (1.0 - 0.6 * p);
            (x, z, angle)
        } else {
            (0.0, WHALE_REST_Z, 0.0)
        }
    }

    /// 鲸尸当前的深度（米）。
    fn whale_depth_m(&self) -> f32 {
        depth_meters(self.whale_position().1)
    }

    /// 某只清道夫当前的状态：(贴图, x, z, 大小, 角度, 不透明度)。
    ///
    /// 鲸尸沉过它的出现深度后才淡入，先跟随鲸尸一起下沉；
    /// 鲸尸落底后 1.2 秒内游到自己的进食位置。
    fn scavenger_pose(&self, idx: usize) -> Option<(&'static str, f32, f32, f32, f32, f32)> {
        let (appear, feed_x, feed_z, size, texture, off_x, off_z, name_speed) = match idx {
            0 => (
                SHARK_DEPTH,
                -15.5,
                -2.6,
                8.6,
                TEXTURE_WHALEFALL_SHARK,
                -7.2,
                1.6,
                1.2,
            ),
            1 => (
                HAGFISH_DEPTH,
                15.5,
                -2.2,
                8.0,
                TEXTURE_WHALEFALL_HAGFISH,
                7.2,
                0.8,
                1.4,
            ),
            _ => (
                CRAB_DEPTH,
                10.5,
                -11.2,
                6.2,
                TEXTURE_WHALEFALL_CRAB,
                5.6,
                -3.8,
                1.6,
            ),
        };
        let depth = self.whale_depth_m();
        if depth < appear {
            return None;
        }
        let fade = ((depth - appear) / 150.0).clamp(0.0, 1.0);
        let sinking = self.time < SINK_DURATION;
        let t = self.time as f32;
        let bob = (t * name_speed).sin() * 0.5;
        let (wx, wz, _) = self.whale_position();
        let (mut x, z) = if sinking {
            if idx == 2 {
                // 螃蟹是底栖动物：趴在海床上，朝鲸尸的落点爬过去。
                let crawl = ease(((depth - appear) / 150.0).clamp(0.0, 1.0));
                (lerp(-12.0, wx, crawl), FLOOR_Z - 0.55)
            } else {
                // 鲨鱼、盲鳗在水体中跟随鲸尸，始终约束在水层内。
                let z = (wz + off_z + bob * 0.6).clamp(FLOOR_Z + 0.6, SURFACE_Z - 0.5);
                (wx + off_x, z)
            }
        } else {
            // 落底后从跟随位置游到进食位置。
            let blend = ease((((self.time - SINK_DURATION) / 1.2).clamp(0.0, 1.0)) as f32);
            let start_x = if idx == 2 { -12.0 } else { wx + off_x };
            let start_z = if idx == 2 { FLOOR_Z - 0.55 } else { wz + off_z };
            (
                lerp(start_x, feed_x, blend),
                lerp(start_z, feed_z, blend) + bob * 0.8,
            )
        };
        x = x.clamp(-30.0, 30.0);
        let angle = 0.08 * (t * 0.9 + idx as f32).sin();
        Some((texture, x, z, size, angle, fade))
    }

    /// 清道夫是否已出现（按鲸尸当前深度判断）。
    fn arrived(&self, idx: usize) -> bool {
        let appear = match idx {
            0 => SHARK_DEPTH,
            1 => HAGFISH_DEPTH,
            _ => CRAB_DEPTH,
        };
        self.whale_depth_m() >= appear
    }

    /// 下沉阶段顶部的动态解说文案（随最新出现的清道夫切换）。
    fn sinking_caption(&self) -> &'static str {
        if self.arrived(2) {
            "快到海底了：深海蟹 (deep-sea crab) 已经在海床上等着"
        } else if self.arrived(1) {
            "下沉到约 1300 m：盲鳗 (hagfish) 顺着气味赶来了"
        } else if self.arrived(0) {
            "下沉到约 400 m：鲨鱼 (shark) 最先追上了鲸尸"
        } else {
            "鲸鱼 (whale) 死亡后开始下沉，把表层的有机物 (organic matter) 带向深海"
        }
    }

    /// 下沉阶段"主要生物"读数（随出现进度更新）。
    fn sinking_organisms(&self) -> String {
        let mut names: Vec<&'static str> = Vec::new();
        if self.arrived(0) {
            names.push("鲨鱼 (shark)");
        }
        if self.arrived(1) {
            names.push("盲鳗 (hagfish)");
        }
        if self.arrived(2) {
            names.push("深海蟹 (deep-sea crab)");
        }
        if names.is_empty() {
            "—（还在下沉，清道夫尚未出现）".to_owned()
        } else {
            format!("{}（跟随下沉中）", names.join("、"))
        }
    }

    fn whale_opacity(&self) -> f32 {
        match self.stage() {
            0 => 1.0,
            1 => 1.0 - 0.5 * self.stage_progress(),
            2 => 0.5 - 0.4 * ease(self.stage_progress()),
            3 => 0.1 * (1.0 - self.stage_progress()),
            _ => 0.0,
        }
    }

    fn skeleton_alpha(&self) -> f32 {
        match self.stage() {
            0 => 0.0,
            1 => 0.15 + 0.85 * self.stage_progress(),
            _ => 1.0,
        }
    }

    fn emit_diagram(&self, scene: &mut Scene3D) {
        let time = self.time;
        let t = time as f32;
        emit_sea_background(scene, time);
        scene.labels.push(Label {
            at: Vec3::new(0.0, 0.0, 21.0),
            text: "一鲸落，万物生 (Whale Fall)",
            color: COLOR_LABEL,
            size: 16.0,
        });
        let stage = self.stage();
        let progress = self.stage_progress();
        let (wx, wz, wangle) = self.whale_position();
        let whale_opacity = self.whale_opacity();
        if whale_opacity > 0.01 {
            push_medallion(
                scene,
                TEXTURE_WHALEFALL_WHALE,
                wx,
                wz,
                12.5,
                wangle,
                whale_opacity,
            );
        }
        let skeleton_alpha = self.skeleton_alpha();
        emit_skeleton(scene, skeleton_alpha);

        // Sinking bubbles/particles trailing above the whale.
        if stage == 0 {
            for i in 0..7 {
                let k = i as f32;
                let phase = (t * 1.7 + k * 0.9).fract();
                let p = Vec3::new(
                    wx - 1.5 + 3.0 * ((k * 0.618).fract()) + 0.4 * (t * 2.0 + k).sin(),
                    0.0,
                    wz + 4.5 + phase * 4.5,
                );
                scene.spheres.push(Sphere {
                    center: p,
                    radius: 0.13,
                    color: COLOR_SNOW,
                });
            }
        }

        // 清道夫（下沉阶段按深度陆续出现并跟随；进食阶段游到各自位置）。
        let names = ["鲨鱼 (shark)", "盲鳗 (hagfish)", "深海蟹 (deep-sea crab)"];
        if stage <= 1 {
            for (idx, name) in names.iter().enumerate() {
                if let Some((texture, x, z, size, angle, opacity)) = self.scavenger_pose(idx) {
                    push_medallion(scene, texture, x, z, size, angle, opacity);
                    if opacity > 0.55 {
                        scene.labels.push(Label {
                            at: Vec3::new(x, 0.0, z - size * 0.5 - 0.9),
                            text: name,
                            color: COLOR_LABEL,
                            size: 10.5,
                        });
                    }
                }
            }
        }

        match stage {
            0 => {
                scene.labels.push(Label {
                    at: Vec3::new(0.0, 0.0, 14.2),
                    text: self.sinking_caption(),
                    color: COLOR_LABEL,
                    size: 12.5,
                });
                scene.labels.push(Label {
                    at: Vec3::new(wx + 8.5, 0.0, wz + 0.5),
                    text: "鲸鱼尸体 (whale carcass)",
                    color: COLOR_HINT,
                    size: 10.5,
                });
            }
            1 => {
                // 清道夫由上方统一绘制（落底后 1.2 秒内从跟随位置游到进食位置，
                // 名字标签随动物移动）。
                scene.labels.push(Label {
                    at: Vec3::new(0.0, 0.0, 14.2),
                    text: "移动清道夫 (scavenger)：吃掉约 90% 软组织（数月至 2 年）",
                    color: COLOR_LABEL,
                    size: 12.5,
                });
                let _ = progress;
            }
            2 => {
                push_medallion(
                    scene,
                    TEXTURE_WHALEFALL_CRAB,
                    -11.5 + 0.5 * (t * 1.3).sin(),
                    -10.2 + 0.25 * (t * 1.7).cos(),
                    5.6,
                    -0.12 + 0.08 * (t * 0.8).sin(),
                    1.0,
                );
                push_medallion(
                    scene,
                    TEXTURE_WHALEFALL_CRAB,
                    8.5 + 0.5 * (t * 1.1 + 1.0).sin(),
                    -10.4 + 0.25 * (t * 1.5).cos(),
                    4.6,
                    0.15 + 0.07 * (t * 0.9).cos(),
                    1.0,
                );
                emit_worms(scene, time);
                scene.labels.push(Label {
                    at: Vec3::new(-11.5, 0.0, -5.8),
                    text: "甲壳类 (crustacean)",
                    color: COLOR_LABEL,
                    size: 10.5,
                });
                scene.labels.push(Label {
                    at: Vec3::new(0.0, 0.0, -4.4),
                    text: "多毛类 (polychaete) / 骨蠕虫 (Osedax)",
                    color: COLOR_LABEL,
                    size: 10.5,
                });
                scene.labels.push(Label {
                    at: Vec3::new(0.0, 0.0, 14.2),
                    text: "机会主义者 (opportunist)：吃残余碎屑和骨中脂类 (lipid)（数月至 2 年）",
                    color: COLOR_LABEL,
                    size: 12.5,
                });
                let _ = progress;
            }
            3 => {
                push_medallion(
                    scene,
                    TEXTURE_WHALEFALL_TUBEWORM,
                    -12.0 + 0.4 * (t * 1.0).sin(),
                    -8.6,
                    8.8,
                    0.05 * (t * 0.7).sin(),
                    1.0,
                );
                push_medallion(
                    scene,
                    TEXTURE_WHALEFALL_TUBEWORM,
                    11.8 + 0.4 * (t * 1.0 + 1.0).cos(),
                    -9.0,
                    7.0,
                    -0.06 * (t * 0.8).cos(),
                    1.0,
                );
                emit_bubbles_and_bacteria(scene, time);
                scene.labels.push(Label {
                    at: Vec3::new(-12.0, 0.0, -3.0),
                    text: "管状蠕虫 (tube worm)",
                    color: COLOR_LABEL,
                    size: 10.5,
                });
                scene.labels.push(Label {
                    at: Vec3::new(11.8, 0.0, -4.5),
                    text: "管状蠕虫 (tube worm) / 蛤类 (clam)",
                    color: COLOR_LABEL,
                    size: 10.5,
                });
                scene.labels.push(Label {
                    at: Vec3::new(0.0, 0.0, 14.2),
                    text: "化能自养 (chemoautotrophy)：H2S + O2 合成有机物 (organic matter)，养活管虫 (tube worm)（数十年）",
                    color: COLOR_LABEL,
                    size: 12.5,
                });
                let _ = progress;
            }
            _ => {
                push_medallion(
                    scene,
                    TEXTURE_WHALEFALL_CORAL,
                    -12.5 + 0.35 * (t * 0.8).sin(),
                    -8.2,
                    10.0,
                    0.04 * (t * 0.6).sin(),
                    1.0,
                );
                push_medallion(
                    scene,
                    TEXTURE_WHALEFALL_CORAL,
                    12.0 + 0.35 * (t * 0.8 + 1.0).cos(),
                    -8.8,
                    8.2,
                    -0.05 * (t * 0.7).cos(),
                    1.0,
                );
                scene.labels.push(Label {
                    at: Vec3::new(-12.5, 0.0, -2.0),
                    text: "珊瑚 (coral) / 海绵 (sponge)",
                    color: COLOR_LABEL,
                    size: 10.5,
                });
                scene.labels.push(Label {
                    at: Vec3::new(12.0, 0.0, -3.5),
                    text: "珊瑚 (coral) / 海葵 (sea anemone)",
                    color: COLOR_LABEL,
                    size: 10.5,
                });
                scene.labels.push(Label {
                    at: Vec3::new(0.0, 0.0, 14.2),
                    text: "礁石阶段 (reef stage)：鲸骨成为硬底栖息地 (hard substrate habitat)（数十年至百年）",
                    color: COLOR_LABEL,
                    size: 12.5,
                });
            }
        }
    }
}

impl Simulation for WhaleFallSim {
    fn metadata(&self) -> SimMetadata {
        METADATA
    }

    fn initial_view(&self) -> Option<CameraPreset> {
        Some(CameraPreset {
            yaw: 0.0,
            pitch: 0.0,
            distance: 55.0,
            target: Vec3::new(0.0, 0.0, 0.5),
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
            ACTION_SCAVENGER => self.time = STAGE_STARTS[0],
            ACTION_OPPORTUNIST => self.time = STAGE_STARTS[1],
            ACTION_CHEMO => self.time = STAGE_STARTS[2],
            ACTION_REEF => self.time = STAGE_STARTS[3],
            other => return Err(SimError::UnknownAction(other.to_owned())),
        }
        Ok(())
    }

    fn reset(&mut self, _seed: u64) {
        self.time = 0.0;
    }

    fn step(&mut self, dt: f64) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        self.time += dt.min(0.05);
        if !self.time.is_finite() {
            self.time = 0.0;
        }
        if self.time > END_TIME {
            self.time = END_TIME;
        }
    }

    fn output(&self) -> SimOutput {
        let mut scene = Scene3D::default();
        self.emit_diagram(&mut scene);
        let stage = self.stage();
        let (_, wz, _) = self.whale_position();
        let depth_m = depth_meters(wz);
        let depth_text = if stage == 0 {
            format!("{depth_m:.0} m")
        } else {
            "3000 m（海底 seafloor）".to_owned()
        };
        let (stage_name, organisms, gain, duration): (String, String, &str, &str) = match stage {
            0 => (
                "鲸鱼 (whale) 下沉中".to_owned(),
                self.sinking_organisms(),
                "表层有机物 (organic matter) 被带向深海",
                "数天至数周",
            ),
            1 => (
                "移动清道夫阶段 (scavenger stage)".to_owned(),
                "鲨鱼 (shark)、盲鳗 (hagfish)、深海蟹 (deep-sea crab)".to_owned(),
                "约 90% 的软组织 (soft tissue)",
                "数月至 2 年",
            ),
            2 => (
                "机会主义者阶段 (opportunist stage)".to_owned(),
                "多毛类 (polychaete)、甲壳类 (crustacean)、骨蠕虫 (Osedax)".to_owned(),
                "残余碎屑与骨中脂类 (lipid)",
                "数月至 2 年",
            ),
            3 => (
                "化能自养阶段 (chemoautotrophy stage)".to_owned(),
                "化能细菌 (chemosynthetic bacteria)、管状蠕虫 (tube worm)、蛤类 (clam)".to_owned(),
                "H2S 化学能 (chemical energy) 合成的有机物 (organic matter)",
                "数十年",
            ),
            _ => (
                "礁石阶段 (reef stage)".to_owned(),
                "珊瑚 (coral)、海绵 (sponge)、海葵 (sea anemone)".to_owned(),
                "鲸骨提供的硬底栖息地 (hard substrate habitat)",
                "数十年至百年",
            ),
        };
        let readouts = vec![
            Readout {
                label: "当前阶段 (current stage)".to_owned(),
                value: stage_name.to_owned(),
            },
            Readout {
                label: "水深 (depth)".to_owned(),
                value: depth_text,
            },
            Readout {
                label: "主要生物 (main organisms)".to_owned(),
                value: organisms.to_owned(),
            },
            Readout {
                label: "本层生物获得 (what organisms gain)".to_owned(),
                value: gain.to_owned(),
            },
            Readout {
                label: "持续时间 (duration)".to_owned(),
                value: duration.to_owned(),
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
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_sim(seed: u64) -> WhaleFallSim {
        let mut sim = WhaleFallSim::new();
        sim.reset(seed);
        sim
    }

    fn run(sim: &mut WhaleFallSim, seconds: f64) {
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
    fn starts_with_whale_sinking_from_surface() {
        let sim = make_sim(42);
        assert_eq!(sim.metadata().id, "whale_fall");
        assert_eq!(sim.metadata().subject, Subject::Biology);
        assert_eq!(sim.metadata().branch, "深海生态 (Deep-Sea Ecology)");
        assert_eq!(sim.actions().len(), 4);
        let output = sim.output();
        assert_eq!(output.readouts.len(), 5);
        assert_eq!(
            readout(&output, "当前阶段 (current stage)"),
            "鲸鱼 (whale) 下沉中"
        );
        assert_eq!(readout(&output, "水深 (depth)"), "0 m");
        assert!(readout(&output, "本层生物获得 (what organisms gain)").contains("表层有机物"));
        let (x, z, _) = sim.whale_position();
        assert!(z > 15.0 && x.abs() < 4.0);
        // Background + whale medallion.
        assert_eq!(output.scene.images.len(), 2);
        assert_eq!(output.scene.images[0].texture, TEXTURE_WHALEFALL_BG);
        assert_eq!(output.scene.images[1].texture, TEXTURE_WHALEFALL_WHALE);
        assert!(
            output
                .scene
                .labels
                .iter()
                .any(|l| l.text == "一鲸落，万物生 (Whale Fall)")
        );
        assert!(output.chart.is_none());
    }

    #[test]
    fn scavengers_appear_one_by_one_as_the_whale_sinks_past_depths() {
        let mut sim = make_sim(7);
        let textures = |sim: &WhaleFallSim| -> Vec<&'static str> {
            sim.output()
                .scene
                .images
                .iter()
                .map(|i| i.texture)
                .collect()
        };
        // 还在浅层：没有任何清道夫。
        run(&mut sim, 2.0);
        assert!(!textures(&sim).contains(&TEXTURE_WHALEFALL_SHARK));
        let organisms = readout(&sim.output(), "主要生物 (main organisms)").to_owned();
        assert!(organisms.contains("还在下沉"), "{organisms}");
        // 沉过约 400 m：鲨鱼出现，盲鳗还没有。
        run(&mut sim, 2.0);
        assert!(textures(&sim).contains(&TEXTURE_WHALEFALL_SHARK));
        assert!(!textures(&sim).contains(&TEXTURE_WHALEFALL_HAGFISH));
        let organisms = readout(&sim.output(), "主要生物 (main organisms)").to_owned();
        assert!(organisms.contains("鲨鱼 (shark)") && !organisms.contains("盲鳗 (hagfish)"));
        assert!(readout(&sim.output(), "当前阶段 (current stage)").contains("下沉中"));
        // 沉过约 1300 m：盲鳗出现。
        run(&mut sim, 2.5);
        assert!(textures(&sim).contains(&TEXTURE_WHALEFALL_HAGFISH));
        assert!(!textures(&sim).contains(&TEXTURE_WHALEFALL_CRAB));
        // 螃蟹是底栖动物：鲸尸接近海底（约 2400 m）才出现，趴在海床上爬向落点。
        run(&mut sim, 4.0);
        assert!(textures(&sim).contains(&TEXTURE_WHALEFALL_CRAB));
        let organisms = readout(&sim.output(), "主要生物 (main organisms)").to_owned();
        assert!(
            organisms.contains("鲨鱼")
                && organisms.contains("盲鳗")
                && organisms.contains("深海蟹")
        );
        // 顶部的动态解说跟随最新出现的清道夫。
        assert!(
            sim.output()
                .scene
                .labels
                .iter()
                .any(|l| l.text.contains("海床"))
        );
        // 螃蟹贴在海床上，不会跑到水里。
        let crab = sim.scavenger_pose(2).expect("crab visible");
        assert!(
            (crab.2 - (FLOOR_Z - 0.55)).abs() < 0.3,
            "crab should stay on the seafloor: z={}",
            crab.2
        );
    }

    #[test]
    fn whale_descends_to_seafloor_and_timeline_advances() {
        let mut sim = make_sim(7);
        run(&mut sim, 2.0);
        let (_, z_mid, _) = sim.whale_position();
        let mid_depth = depth_meters(z_mid);
        assert!(
            mid_depth > 100.0 && mid_depth < 800.0,
            "mid depth {mid_depth}"
        );
        let stage = sim.output();
        assert!(readout(&stage, "水深 (depth)").ends_with("m"));
        // 落底后进入移动清道夫阶段（吃掉软组织）。
        run(&mut sim, 10.1);
        assert_eq!(sim.stage(), 1);
        assert_eq!(
            readout(&sim.output(), "当前阶段 (current stage)"),
            "移动清道夫阶段 (scavenger stage)"
        );
        assert_eq!(
            readout(&sim.output(), "水深 (depth)"),
            "3000 m（海底 seafloor）"
        );
        assert_eq!(
            readout(&sim.output(), "主要生物 (main organisms)"),
            "鲨鱼 (shark)、盲鳗 (hagfish)、深海蟹 (deep-sea crab)"
        );
        assert_eq!(
            readout(&sim.output(), "本层生物获得 (what organisms gain)"),
            "约 90% 的软组织 (soft tissue)"
        );
        // Scavenger medallions appear.
        let textures: Vec<&str> = sim
            .output()
            .scene
            .images
            .iter()
            .map(|i| i.texture)
            .collect();
        assert!(textures.contains(&TEXTURE_WHALEFALL_SHARK));
        assert!(textures.contains(&TEXTURE_WHALEFALL_HAGFISH));
        assert!(textures.contains(&TEXTURE_WHALEFALL_CRAB));
        run(&mut sim, 5.1);
        assert_eq!(sim.stage(), 2);
        assert_eq!(
            readout(&sim.output(), "当前阶段 (current stage)"),
            "机会主义者阶段 (opportunist stage)"
        );
        assert!(readout(&sim.output(), "本层生物获得 (what organisms gain)").contains("残余碎屑"));
        run(&mut sim, 5.0);
        assert_eq!(sim.stage(), 3);
        assert_eq!(
            readout(&sim.output(), "当前阶段 (current stage)"),
            "化能自养阶段 (chemoautotrophy stage)"
        );
        assert!(readout(&sim.output(), "本层生物获得 (what organisms gain)").contains("H2S"));
        let textures: Vec<&str> = sim
            .output()
            .scene
            .images
            .iter()
            .map(|i| i.texture)
            .collect();
        assert!(textures.contains(&TEXTURE_WHALEFALL_TUBEWORM));
        run(&mut sim, 5.0);
        assert_eq!(sim.stage(), 4);
        assert_eq!(
            readout(&sim.output(), "当前阶段 (current stage)"),
            "礁石阶段 (reef stage)"
        );
        assert!(readout(&sim.output(), "本层生物获得 (what organisms gain)").contains("硬底"));
        let textures: Vec<&str> = sim
            .output()
            .scene
            .images
            .iter()
            .map(|i| i.texture)
            .collect();
        assert!(textures.contains(&TEXTURE_WHALEFALL_CORAL));
        // Timeline clamps at the end.
        run(&mut sim, 10.0);
        assert_eq!(sim.stage(), 4);
        assert!((sim.time - END_TIME).abs() < 1e-6);
    }

    #[test]
    fn actions_jump_to_stages_and_reset_restarts_sinking() {
        let mut sim = make_sim(3);
        sim.trigger_action(ACTION_REEF).expect("reef jump");
        assert_eq!(sim.stage(), 4);
        sim.trigger_action(ACTION_CHEMO).expect("chemo jump");
        assert_eq!(sim.stage(), 3);
        assert!(sim.trigger_action("nope").is_err());
        sim.reset(3);
        assert_eq!(sim.stage(), 0);
        assert_eq!(sim.time, 0.0);
        let (_, z, _) = sim.whale_position();
        assert!(z > 15.0);
    }

    #[test]
    fn long_run_is_finite_and_safe() {
        let mut sim = make_sim(9);
        for _ in 0..2000 {
            sim.step(0.05);
        }
        assert!(sim.time.is_finite());
        let output = sim.output();
        assert!(output.scene.spheres.iter().all(|s| s.center.is_finite()));
        assert!(
            output
                .scene
                .lines
                .iter()
                .all(|l| l.from.is_finite() && l.to.is_finite())
        );
        assert!(output.scene.labels.iter().all(|l| l.at.is_finite()));
        for image in &output.scene.images {
            assert!(image.corners.iter().all(|c| c.is_finite()));
        }
    }
}
