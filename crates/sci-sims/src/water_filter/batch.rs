//! Deterministic batch timeline and object layout of the water filter.
//!
//! One filtration batch lasts [`CYCLE_SECS`] = 24 s and repeats forever:
//! - 0..~7.3 s: dirty water is poured in at the top; the 21 contaminant
//!   particles (3 gravel debris + 8 fine sediment + 6 adsorbate dots +
//!   4 bacteria) fall from [`INLET_Z`] to their layer's capture height at a
//!   constant (slowed) speed and stay trapped there;
//! - ~8..22 s: clean water droplets traverse the whole column and drip from
//!   the outlet into the beaker while the clean water level rises;
//! - 22..24 s: the batch drains out (beaker stays full) before the cycle wraps.
//!
//! Everything is a pure function of the cycle phase `t = time % 24`; the packed
//! media spheres and all trajectories are generated once from a fixed seed
//! with [`SimRng`], so no randomness is consumed while stepping.

use std::sync::OnceLock;

use sci_core::{Rgba, SimRng, Vec3};

use crate::water_filter::Layer;

/// Length of one batch cycle in seconds (the timeline wraps modulo this).
pub(crate) const CYCLE_SECS: f64 = 24.0;

/// Height where dirty water / contaminants enter the filter (above the column).
pub(crate) const INLET_Z: f32 = 12.4;
/// Vertical position of the membrane plate centre.
pub(crate) const MEMBRANE_Z: f32 = 4.2;
/// Clean water leaves the column bottom through a small nozzle at this height.
pub(crate) const NOZZLE_Z: f32 = -6.2;
/// Radius of the outlet nozzle opening.
pub(crate) const NOZZLE_RADIUS: f32 = 0.85;

/// Contaminant descent speed in world units per second (slowed for clarity).
pub(crate) const FALL_SPEED: f32 = 2.4;

// ---- 滤柱与烧杯几何（主场景与特写共用） ----
/// Column shell radius.
pub(crate) const COLUMN_RADIUS: f32 = 3.2;
/// Column shell top rim.
pub(crate) const COLUMN_TOP_Z: f32 = 12.0;
/// Column shell bottom rim (the nozzle starts here).
pub(crate) const COLUMN_BOTTOM_Z: f32 = -5.6;
/// Gravel band (bottom, top).
pub(crate) const GRAVEL_BAND: (f32, f32) = (9.0, 11.4);
/// 石英砂 band.
pub(crate) const SAND_BAND: (f32, f32) = (6.8, 9.0);
/// 活性炭 band.
pub(crate) const CARBON_BAND: (f32, f32) = (4.4, 6.8);
/// 超滤膜 plate band.
pub(crate) const MEMBRANE_BAND: (f32, f32) = (4.0, 4.6);
/// Membrane plate radius.
pub(crate) const MEMBRANE_RADIUS: f32 = 2.9;

/// Clean beaker radius.
pub(crate) const BEAKER_RADIUS: f32 = 3.8;
/// Clean beaker rim height.
pub(crate) const BEAKER_TOP_Z: f32 = -6.5;
/// Clean beaker bottom height.
pub(crate) const BEAKER_BOTTOM_Z: f32 = -10.5;
/// Water surface height when the beaker is empty.
pub(crate) const BEAKER_WATER_MIN_Z: f32 = -9.9;
/// Water surface height after a full batch (around 22 s).
pub(crate) const BEAKER_WATER_MAX_Z: f32 = -8.4;

/// Dirty water is poured in until this phase; the pool on top fades 5..7 s.
pub(crate) const DIRTY_POUR_SECS: f64 = 7.0;

// ---- 干净水滴（8 s 开始滴落） ----
/// First clean droplet appears at the inlet.
pub(crate) const CLEAN_FIRST_SPAWN: f64 = 8.0;
/// Delay between consecutive clean droplets.
pub(crate) const CLEAN_SPAWN_INTERVAL: f64 = 1.25;
/// Time a clean droplet takes to cross the whole column and fall into the beaker.
pub(crate) const CLEAN_TRAVEL_SECS: f64 = 4.2;
/// Lower end of a clean droplet's path (just inside the full beaker water).
pub(crate) const CLEAN_END_Z: f32 = -8.6;
/// Clean droplets fall down the front of the packed media so they stay visible.
pub(crate) const CLEAN_FRONT_Y: f32 = -2.72;
/// Clean droplet sphere radius.
pub(crate) const CLEAN_DROPLET_RADIUS: f32 = 0.2;
/// Number of clean droplets per cycle.
pub(crate) const CLEAN_DROPLET_COUNT: usize = 10;

/// Beaker starts filling when the first droplet reaches the bottom around 8 s.
pub(crate) const BEAKER_FILL_START: f64 = 8.0;
/// Time over which the beaker rises from empty to full.
pub(crate) const BEAKER_FILL_SECS: f64 = 14.0;

// ---- 每层介质球数量 ----
/// Large gravel pebbles per column.
pub(crate) const GRAVEL_MEDIA_COUNT: usize = 28;
/// Fine quartz sand grains per column.
pub(crate) const SAND_MEDIA_COUNT: usize = 120;
/// Activated-carbon granules per column.
pub(crate) const CARBON_MEDIA_COUNT: usize = 84;
/// Cotton / membrane beads embedded in the membrane plate.
pub(crate) const MEMBRANE_BEAD_COUNT: usize = 12;

// ---- 介质配色 ----
/// 砾石层：灰、褐色的粗卵石。
pub(crate) const GRAVEL_COLORS: [Rgba; 4] = [
    Rgba::rgb(168, 162, 158),
    Rgba::rgb(138, 129, 120),
    Rgba::rgb(180, 168, 152),
    Rgba::rgb(120, 113, 108),
];
/// 石英砂层：浅黄、米色的细砂粒。
pub(crate) const SAND_COLORS: [Rgba; 4] = [
    Rgba::rgb(234, 179, 8),
    Rgba::rgb(217, 160, 91),
    Rgba::rgb(202, 138, 4),
    Rgba::rgb(250, 204, 21),
];
/// 活性炭层：黑、深灰的炭粒。
pub(crate) const CARBON_COLORS: [Rgba; 4] = [
    Rgba::rgb(38, 38, 42),
    Rgba::rgb(52, 51, 56),
    Rgba::rgb(64, 64, 70),
    Rgba::rgb(28, 28, 32),
];
/// 超滤膜：白色 / 淡蓝色的纤维珠。
pub(crate) const MEMBRANE_BEAD_COLORS: [Rgba; 2] =
    [Rgba::rgb(240, 249, 255), Rgba::rgb(191, 219, 254)];

// ---- 污染物配色（每层一种主色，便于辨认与测试） ----
/// 砾石层挡住的 3 件大颗粒杂物：树叶（绿）、树枝（棕）、大颗粒泥沙（褐）。
pub(crate) const DEBRIS_COLORS: [Rgba; 3] = [
    Rgba::rgb(101, 163, 13),
    Rgba::rgb(146, 64, 14),
    Rgba::rgb(120, 83, 55),
];
/// 石英砂层拦住的 8 粒细小泥沙 / 悬浮颗粒（8 种棕色，逐粒可辨）。
pub(crate) const SILT_COLORS: [Rgba; 8] = [
    Rgba::rgb(180, 83, 9),
    Rgba::rgb(161, 98, 7),
    Rgba::rgb(194, 120, 60),
    Rgba::rgb(150, 90, 40),
    Rgba::rgb(139, 69, 19),
    Rgba::rgb(120, 53, 15),
    Rgba::rgb(170, 105, 30),
    Rgba::rgb(130, 75, 35),
];
/// 活性炭层吸附的 6 个色素 / 异味 / 余氯微粒：品红、黄、青各 2 个（深浅不同）。
pub(crate) const ADSORBATE_COLORS: [Rgba; 6] = [
    Rgba::rgb(232, 121, 249),
    Rgba::rgb(253, 224, 71),
    Rgba::rgb(34, 211, 238),
    Rgba::rgb(192, 38, 211),
    Rgba::rgb(245, 230, 60),
    Rgba::rgb(6, 182, 212),
];
/// 超滤膜层挡住的 4 个细菌 / 微生物（绿色系，每个画成 2 个重叠小球）。
pub(crate) const GERM_COLORS: [Rgba; 4] = [
    Rgba::rgb(22, 163, 74),
    Rgba::rgb(74, 222, 128),
    Rgba::rgb(16, 185, 129),
    Rgba::rgb(132, 204, 22),
];

/// 一批水里每种污染物进入入口的时刻（秒，0..=4 s 内错开）。
pub(crate) const GRAVEL_SPAWNS: [f64; 3] = [0.5, 1.1, 1.7];
pub(crate) const SAND_SPAWNS: [f64; 8] = [0.8, 1.2, 1.6, 2.0, 2.4, 2.8, 3.2, 3.6];
pub(crate) const CARBON_SPAWNS: [f64; 6] = [2.8, 3.0, 3.2, 3.4, 3.6, 3.8];
pub(crate) const MEMBRANE_SPAWNS: [f64; 4] = [3.4, 3.6, 3.8, 4.0];

/// Visual shape of a contaminant particle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ContaminantShape {
    /// Leaf-like green chunk with a short stem line.
    Leaf,
    /// Brown twig chunk with a through-going stick line.
    Twig,
    /// Plain coarse brown debris chunk.
    Chunk,
    /// Small fine-sediment / suspended particle.
    Silt,
    /// Coloured dye / odour / chlorine dot adsorbed in carbon.
    Dot,
    /// Green bacterium drawn as a two-sphere capsule.
    Germ,
}

/// One contaminant particle of the batch (deterministic trajectory).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Contaminant {
    /// Layer that traps this particle.
    pub layer: Layer,
    /// Visual shape.
    pub shape: ContaminantShape,
    /// Particle colour.
    pub color: Rgba,
    /// Sphere radius (per capsule sphere for germs).
    pub radius: f32,
    /// Time it enters at the top (`INLET_Z`).
    pub spawn_time: f64,
    /// Time it reaches and sticks at its capture height.
    pub capture_time: f64,
    /// Entry position at the top of the filter.
    pub start: Vec3,
    /// Trapped position inside (or on top of) its layer.
    pub capture: Vec3,
    /// Fixed phase for wobble / capsule orientation.
    pub phase: f32,
}

/// One packed media sphere of a layer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct MediaParticle {
    /// Centre in main-scene coordinates.
    pub center: Vec3,
    /// Sphere radius.
    pub radius: f32,
    /// Sphere colour.
    pub color: Rgba,
}

/// One clean water droplet of the batch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct CleanDroplet {
    /// Time the droplet appears at the inlet.
    pub spawn_time: f64,
    /// Fixed lateral offset so droplets zig-zag slightly differently.
    pub jitter_x: f32,
    /// Wobble phase.
    pub phase: f32,
}

/// Precomputed layout and batch timeline (built once, never mutated).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Layout {
    pub gravel: Vec<MediaParticle>,
    pub sand: Vec<MediaParticle>,
    pub carbon: Vec<MediaParticle>,
    pub membrane_beads: Vec<MediaParticle>,
    pub contaminants: Vec<Contaminant>,
    pub clean_droplets: Vec<CleanDroplet>,
}

impl Layout {
    /// Packed media spheres of `layer` (membrane returns its cotton beads;
    /// the plate and fibres are drawn separately).
    pub(crate) fn media(&self, layer: Layer) -> &[MediaParticle] {
        match layer {
            Layer::Gravel => &self.gravel,
            Layer::Sand => &self.sand,
            Layer::Carbon => &self.carbon,
            Layer::Membrane => &self.membrane_beads,
        }
    }

    /// All contaminants captured by `layer`, in deterministic order.
    pub(crate) fn contaminants_of(&self, layer: Layer) -> impl Iterator<Item = &Contaminant> {
        self.contaminants.iter().filter(move |c| c.layer == layer)
    }

    /// How many contaminants of `layer` are trapped at cycle phase `t`.
    pub(crate) fn captured_count(&self, layer: Layer, t: f64) -> usize {
        let t = cycle_time(t);
        self.contaminants
            .iter()
            .filter(|c| c.layer == layer && t >= c.capture_time)
            .count()
    }
}

/// Normalises any time (including non-finite values) to the cycle phase `0..24`.
pub(crate) fn cycle_time(time: f64) -> f64 {
    if !time.is_finite() {
        return 0.0;
    }
    let t = time.rem_euclid(CYCLE_SECS);
    if t.is_finite() { t } else { 0.0 }
}

/// Bottom and top z of each layer band (gravel at the top, membrane at the bottom).
pub(crate) fn layer_band(layer: Layer) -> (f32, f32) {
    match layer {
        Layer::Gravel => GRAVEL_BAND,
        Layer::Sand => SAND_BAND,
        Layer::Carbon => CARBON_BAND,
        Layer::Membrane => MEMBRANE_BAND,
    }
}

/// Vertical centre of each layer band.
pub(crate) fn layer_center_z(layer: Layer) -> f32 {
    let (lo, hi) = layer_band(layer);
    (lo + hi) * 0.5
}

/// Height at which each layer traps its contaminants.
pub(crate) fn capture_z(layer: Layer) -> f32 {
    match layer {
        Layer::Gravel => 11.32,
        Layer::Sand => 8.88,
        Layer::Carbon => 6.48,
        Layer::Membrane => 4.44,
    }
}

/// Global layout (packed media, contaminants, clean droplets), built once.
pub(crate) fn layout() -> &'static Layout {
    static LAYOUT: OnceLock<Layout> = OnceLock::new();
    LAYOUT.get_or_init(build_layout)
}

/// Uniform point on a disc of radius `max_radius`.
fn disc_xy(rng: &mut SimRng, max_radius: f32) -> (f32, f32) {
    let angle = rng.range(0.0, std::f64::consts::TAU) as f32;
    let radius = max_radius * rng.unit().sqrt() as f32;
    (radius * angle.cos(), radius * angle.sin())
}

fn build_media(
    rng: &mut SimRng,
    count: usize,
    max_radius: f32,
    z_range: (f32, f32),
    radius_range: (f32, f32),
    colors: &[Rgba],
) -> Vec<MediaParticle> {
    let mut particles = Vec::with_capacity(count);
    for i in 0..count {
        let (x, y) = disc_xy(rng, max_radius);
        let z = rng.range(f64::from(z_range.0), f64::from(z_range.1)) as f32;
        let radius = rng.range(f64::from(radius_range.0), f64::from(radius_range.1)) as f32;
        particles.push(MediaParticle {
            center: Vec3::new(x, y, z),
            radius,
            color: colors[i % colors.len()],
        });
    }
    particles
}

#[allow(clippy::too_many_arguments)]
fn push_contaminants(
    rng: &mut SimRng,
    out: &mut Vec<Contaminant>,
    layer: Layer,
    spawns: &[f64],
    shapes: &[ContaminantShape],
    colors: &[Rgba],
    radius_range: (f32, f32),
    capture_radius: (f32, f32),
    capture_angle: (f32, f32),
) {
    let travel = f64::from((INLET_Z - capture_z(layer)) / FALL_SPEED);
    for (i, &spawn_time) in spawns.iter().enumerate() {
        let (sx, sy) = disc_xy(rng, 1.0);
        let angle = rng.range(f64::from(capture_angle.0), f64::from(capture_angle.1)) as f32;
        let radius = rng.range(f64::from(capture_radius.0), f64::from(capture_radius.1)) as f32;
        let particle_radius =
            rng.range(f64::from(radius_range.0), f64::from(radius_range.1)) as f32;
        let phase = rng.range(0.0, std::f64::consts::TAU) as f32;
        out.push(Contaminant {
            layer,
            shape: shapes[i % shapes.len()],
            color: colors[i % colors.len()],
            radius: particle_radius,
            spawn_time,
            capture_time: spawn_time + travel,
            start: Vec3::new(sx, sy, INLET_Z),
            capture: Vec3::new(radius * angle.cos(), radius * angle.sin(), capture_z(layer)),
            phase,
        });
    }
}

fn build_layout() -> Layout {
    let mut rng = SimRng::from_seed(0x5741_5445_5246_494C);
    let gravel = build_media(
        &mut rng,
        GRAVEL_MEDIA_COUNT,
        2.2,
        (9.68, 10.76),
        (0.50, 0.66),
        &GRAVEL_COLORS,
    );
    let sand = build_media(
        &mut rng,
        SAND_MEDIA_COUNT,
        2.6,
        (7.12, 8.68),
        (0.20, 0.30),
        &SAND_COLORS,
    );
    let carbon = build_media(
        &mut rng,
        CARBON_MEDIA_COUNT,
        2.5,
        (4.95, 6.15),
        (0.26, 0.38),
        &CARBON_COLORS,
    );
    // Membrane cotton beads sit on an even ring with a little jitter so they
    // cover the plate in both x and y.
    let membrane_beads = (0..MEMBRANE_BEAD_COUNT)
        .map(|i| {
            let angle = std::f32::consts::TAU * i as f32 / MEMBRANE_BEAD_COUNT as f32
                + rng.range(-0.25, 0.25) as f32;
            let orbit = rng.range(1.1, 2.55) as f32;
            let z = rng.range(4.14, 4.28) as f32;
            let radius = rng.range(0.14, 0.18) as f32;
            MediaParticle {
                center: Vec3::new(orbit * angle.cos(), orbit * angle.sin(), z),
                radius,
                color: MEMBRANE_BEAD_COLORS[i % MEMBRANE_BEAD_COLORS.len()],
            }
        })
        .collect();

    let mut contaminants = Vec::new();
    // Captured positions sit on the front sector (facing the default camera, -y/+x)
    // so both the falling and the trapped particles stay visible.
    push_contaminants(
        &mut rng,
        &mut contaminants,
        Layer::Gravel,
        &GRAVEL_SPAWNS,
        &[
            ContaminantShape::Leaf,
            ContaminantShape::Twig,
            ContaminantShape::Chunk,
        ],
        &DEBRIS_COLORS,
        (0.40, 0.46),
        (0.6, 2.0),
        (-2.2, -0.3),
    );
    push_contaminants(
        &mut rng,
        &mut contaminants,
        Layer::Sand,
        &SAND_SPAWNS,
        &[ContaminantShape::Silt],
        &SILT_COLORS,
        (0.13, 0.17),
        (0.5, 2.35),
        (-2.3, -0.2),
    );
    push_contaminants(
        &mut rng,
        &mut contaminants,
        Layer::Carbon,
        &CARBON_SPAWNS,
        &[ContaminantShape::Dot],
        &ADSORBATE_COLORS,
        (0.12, 0.14),
        (1.4, 2.35),
        (-2.2, -0.3),
    );
    push_contaminants(
        &mut rng,
        &mut contaminants,
        Layer::Membrane,
        &MEMBRANE_SPAWNS,
        &[ContaminantShape::Germ],
        &GERM_COLORS,
        (0.14, 0.16),
        (0.4, 2.2),
        (-2.3, -0.2),
    );

    let mut clean_droplets = Vec::with_capacity(CLEAN_DROPLET_COUNT);
    for i in 0..CLEAN_DROPLET_COUNT {
        clean_droplets.push(CleanDroplet {
            spawn_time: CLEAN_FIRST_SPAWN + i as f64 * CLEAN_SPAWN_INTERVAL,
            jitter_x: rng.range(-0.65, 0.65) as f32,
            phase: rng.range(0.0, std::f64::consts::TAU) as f32,
        });
    }

    Layout {
        gravel,
        sand,
        carbon,
        membrane_beads,
        contaminants,
        clean_droplets,
    }
}

/// Position of a contaminant at cycle phase `t`, or `None` before it enters.
///
/// Falling particles move smoothly from `start` to `capture` with a small
/// deterministic sideways wobble; once `t >= capture_time` they stay at their
/// trapped position.
pub(crate) fn contaminant_position(c: &Contaminant, t: f64) -> Option<Vec3> {
    if !t.is_finite() || t < c.spawn_time {
        return None;
    }
    if t >= c.capture_time {
        return Some(c.capture);
    }
    let span = c.capture_time - c.spawn_time;
    let p = if span > 0.0 {
        ((t - c.spawn_time) / span).clamp(0.0, 1.0) as f32
    } else {
        1.0
    };
    // Smoothstep so particles start/stop gently while falling.
    let e = p * p * (3.0 - 2.0 * p);
    let base = c.start + (c.capture - c.start) * e;
    let wobble = (p * std::f32::consts::PI).sin() * 0.35;
    Some(Vec3::new(
        base.x + wobble * c.phase.cos(),
        base.y + wobble * c.phase.sin(),
        base.z,
    ))
}

/// Progress `0..1` of a clean droplet at phase `t`, or `None` while it is absent.
pub(crate) fn clean_droplet_progress(d: &CleanDroplet, t: f64) -> Option<f32> {
    if !t.is_finite() {
        return None;
    }
    let p = (t - d.spawn_time) / CLEAN_TRAVEL_SECS;
    if !p.is_finite() || p < 0.0 || p >= 1.0 - 1e-9 {
        return None;
    }
    Some(p.clamp(0.0, 1.0) as f32)
}

/// Position of a clean droplet at progress `p` (`0` = inlet, `1` = beaker).
///
/// Droplets descend along the front of the packed media (visible through the
/// shell), then converge to the column axis below the membrane and drip from
/// the outlet into the beaker.
pub(crate) fn clean_droplet_position(d: &CleanDroplet, p: f32) -> Vec3 {
    let p = if p.is_finite() {
        p.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let z = INLET_Z + (CLEAN_END_Z - INLET_Z) * p;
    let blend = ((MEMBRANE_Z - z) / 1.0).clamp(0.0, 1.0);
    let wave = p * std::f32::consts::TAU + d.phase;
    let front_x = d.jitter_x + 0.18 * wave.sin();
    let front_y = CLEAN_FRONT_Y + 0.12 * wave.cos();
    let center_x = d.jitter_x * 0.3;
    let center_y = -0.2;
    Vec3::new(
        front_x * (1.0 - blend) + center_x * blend,
        front_y * (1.0 - blend) + center_y * blend,
        z,
    )
}

/// How full the clean beaker is at phase `t` (`0` = empty, `1` = full at ~22 s).
pub(crate) fn beaker_fill(t: f64) -> f32 {
    if !t.is_finite() {
        return 0.0;
    }
    ((t - BEAKER_FILL_START) / BEAKER_FILL_SECS).clamp(0.0, 1.0) as f32
}

/// Clean water surface height inside the beaker at phase `t`.
pub(crate) fn beaker_water_level(t: f64) -> f32 {
    BEAKER_WATER_MIN_Z + (BEAKER_WATER_MAX_Z - BEAKER_WATER_MIN_Z) * beaker_fill(t)
}

/// Opacity of the dirty-water pool sitting on top of the gravel (fades 5..7 s).
pub(crate) fn dirty_pool_alpha(t: f64) -> u8 {
    if !t.is_finite() || t >= DIRTY_POUR_SECS {
        return 0;
    }
    if t <= 5.0 {
        100
    } else {
        (100.0 * (DIRTY_POUR_SECS - t) / 2.0)
            .round()
            .clamp(0.0, 255.0) as u8
    }
}
