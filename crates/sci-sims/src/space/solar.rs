//! Heliocentric vs geocentric models of the solar system, shown as two
//! independent sub-views (main scene = heliocentric; side panel = geocentric),
//! each with its own orbit camera.
//!
//! Heliocentric: the Sun is at the centre and six planets move on simple
//! circular orbits with their real orbital periods (Mercury 0.24 yr ... Saturn
//! 29.46 yr). Geocentric ("天圆地方"): a flat square landscape with grass,
//! mountains and a pond sits under a wireframe round sky dome, with an Earth
//! globe at its centre; the Sun and planets circle above the land on horizontal
//! paths. Every geocentric position is exactly `planet_heliocentric -
//! earth_heliocentric`, the geometry of Ptolemy's deferent + epicycle model,
//! so the traced trails show the retrograde loops that the heliocentric model
//! explains naturally.

use sci_core::{
    CameraPreset, Label, Line, ParamSet, Readout, Rgba, Scene3D, SceneImage, ScenePanel,
    SimMetadata, SimOutput, Simulation, Sphere, Subject, TEXTURE_LANDSCAPE, Vec3,
};

pub(crate) const METADATA: SimMetadata = SimMetadata {
    id: "solar_models",
    title: "日心说与地心说 (Heliocentric vs. Geocentric)",
    subject: Subject::Space,
    branch: "太阳系 (Solar System)",
    tags: &[
        "日心说 (heliocentric model)",
        "地心说 (geocentric model)",
        "行星运动 (planetary motion)",
    ],
    summary: "左边是日心说 (heliocentric model)（太阳 Sun 在中心，真实偏心率 eccentricity 的椭圆轨道 elliptical orbit），右边是地心说 (geocentric model) · 天圆地方 (round heaven, square earth)（地球 Earth 在中心，带金色黄道十二宫带 zodiac belt）：两个独立的 3D 子图，对比两种模型里行星 (planet) 是怎样运动的。",
    hint: "左边日心说 (heliocentric model)：太阳 (Sun) 在中心，行星 (planet) 沿真实偏心率 eccentricity 的椭圆轨道 elliptical orbit 绕太阳转（太阳在一个焦点上），越外面的行星转得越慢，月亮 (Moon) 绕着地球 (Earth) 转。右边地心说 (geocentric model)（天圆地方 round heaven, square earth）：一幅有山有水的方形山水画托着中心的地球，圆形天穹 (celestial dome) 下太阳、行星和月亮都绕地球转，外圈金色椭圆带是黄道十二宫 (zodiac)（白羊 Aries 到双鱼 Pisces），标出太阳和行星一年经过的天空区域；行星一边绕大圈（均轮 deferent）、一边绕小圈（本轮 epicycle），虚线拖着复杂的花瓣状轨迹，用来解释火星 (Mars) 等行星的「逆行 (retrograde motion)」。站在自转 (rotation) 的地球上看，太阳、月亮、行星和它们的虚线轨迹每天还会绕着方形平地从右边升起、从左边落下、再从右边升起（东升西落）；这里把自转慢放成 1 天 = 4 秒。又因为地轴倾斜约 23.4°，整个星体轨道平面还会随季节向前/向后来回倾斜 ±23.4°（太阳升起的高度和路径一年中来回变化），读数「地轴倾角 (axial tilt)」会显示当前倾斜角。两个子图各有自己的视角：拖拽哪边就只旋转哪边。",
    note: "小知识：日心说 (heliocentric model)（哥白尼 Copernicus）让太阳 (Sun) 待在中心，行星 (planet) 沿椭圆轨道 (elliptical orbit) 公转 (revolution)（开普勒第一定律 Kepler's first law：太阳在椭圆的一个焦点上），地球 (Earth) 每年绕太阳一圈，从运动的地球上看火星 (Mars) 就会周期性地「倒退」（逆行 retrograde motion）。模拟采用真实轨道偏心率 (eccentricity) 与近日点 (perihelion) 方向：水星 (Mercury) e=0.206、金星 (Venus) 0.007、地球 0.017、火星 0.093、木星 (Jupiter) 0.048、土星 (Saturn) 0.054，并用开普勒方程 (Kepler's equation) 由平均近点角 (mean anomaly) 求真实位置，所以内圈水星/火星的椭圆明显偏扁、速度也不均匀。地心说 (geocentric model)（托勒密 Ptolemy）坚持地球在中心，位置由「行星日心位置 − 地球日心位置」得到，再给行星套上本轮 (epicycle)（小圈）+ 均轮 (deferent)（大圈）来模仿同样的逆行轨迹；外圈金色椭圆带是黄道带 (zodiac)（十二星座：白羊 Aries、金牛 Taurus、双子 Gemini、巨蟹 Cancer、狮子 Leo、处女 Virgo、天秤 Libra、天蝎 Scorpio、射手 Sagittarius、摩羯 Capricorn、水瓶 Aquarius、双鱼 Pisces），表示太阳一年在天空中经过的区域。行星大小和轨道半径做了压缩，公转周期采用真实比例；「天圆地方 (round heaven, square earth)」是中国古代宇宙观，这里借用王希孟《千里江山图》（1113，公有领域）作为有山有水的方形平地，加上圆形天穹 (celestial dome) 示意地心说的世界观；本轮只是几何工具，并非真实轨道；月亮 (Moon) 在两种模型里都绕地球转（约 27.3 天一圈，偏心率 0.055），地心说中行星轨迹用虚线绘制。真实的一天约是 1/365 年；为了能同时看清公转和自转 (rotation)，画面把自转按慢动作显示（1 天 = 4 秒）：地心说中太阳、月亮、行星和它们的虚线轨迹在竖直平面里绕中心旋转——从平地右侧升起、上方划过、左侧落下，再从下方绕回右侧；地面保持不动。地球自转轴相对公转轨道面倾斜约 23.4°（黄赤交角 axial tilt）：地心说中整个星体运行平面（连同太阳、月亮、行星、虚线轨迹和地轴）还会随季节绕左右轴向前/向后倾斜 ±23.4°（夏至 summer solstice 最高、冬至 winter solstice 最低）。",
    canvas_hint: "拖拽旋转视角 · 滚轮缩放 · 双击复位",
};

/// One Earth year is shown as 6 seconds of simulation time.
const YEAR_SECONDS: f64 = 6.0;
/// Vertical centre of the heliocentric model in the main scene.
const CENTER_Z: f32 = 31.0;

// Geocentric panel scene coordinates: flat land at z = 0 with the celestial
// bodies orbiting in the vertical x–z plane around it (right = east, rises on
// the right, sets on the left, passes below the plane, rises again).
const GROUND_Z: f32 = 0.0;
const DOME_RADIUS: f32 = 22.5;
const GROUND_HALF: f32 = 14.0;
/// Slow-motion visual period of the diurnal sky rotation (one "day" = 4 s).
/// A real day is 1/365.25 year, so the rotation is compressed for visibility.
const DAY_VISUAL_SECONDS: f64 = 4.0;
/// Earth's axial tilt (obliquity of the ecliptic), degrees.
const AXIAL_TILT_DEG: f32 = 23.44;
const STAR_COUNT: usize = 26;

const TRAIL_SAMPLES: usize = 144;
/// Visual dash pattern of the geocentric trails: 3 emitted segments, then 3
/// skipped segments (half of the sampled path is drawn).
const TRAIL_DASH_RUN: usize = 3;
const MOON_PERIOD_DAYS: f64 = 27.321_7;
const MOON_ECCENTRICITY: f64 = 0.0549;
/// Zodiac / ecliptic belt drawn around the geocentric celestial wheel.
const ECLIPTIC_BAND_RADIUS: f32 = 19.2;
const ECLIPTIC_BAND_HALF_WIDTH: f32 = 1.35;
const DAYS_PER_YEAR: f64 = 365.25;
const MOON_RADIUS_HELIO: f32 = 1.35;
const MOON_RADIUS_GEO: f32 = 2.05;
const MOON_BODY_RADIUS: f32 = 0.30;
const CIRCLE_SEGMENTS: usize = 72;
const DOME_SEGMENTS: usize = 48;

const COLOR_TITLE: Rgba = Rgba::rgb(241, 245, 249);
const COLOR_DOME: Rgba = Rgba::with_alpha(148, 197, 255, 120);
const COLOR_DOME_FAINT: Rgba = Rgba::with_alpha(148, 197, 255, 70);
const COLOR_GROUND_EDGE: Rgba = Rgba::with_alpha(222, 190, 122, 225);
const COLOR_STAR: Rgba = Rgba::with_alpha(241, 245, 249, 200);
const COLOR_MOON: Rgba = Rgba::rgb(226, 232, 240);
const COLOR_MOON_LABEL: Rgba = Rgba::rgb(241, 245, 249);
const COLOR_MOON_ORBIT: Rgba = Rgba::with_alpha(203, 213, 225, 95);
const COLOR_ECLIPTIC: Rgba = Rgba::with_alpha(252, 211, 77, 165);
const COLOR_ECLIPTIC_TICK: Rgba = Rgba::with_alpha(253, 224, 120, 200);
const COLOR_ZODIAC_LABEL: Rgba = Rgba::with_alpha(254, 240, 190, 240);
const COLOR_EARTH_LAND: Rgba = Rgba::rgb(74, 150, 96);
const COLOR_SUN: Rgba = Rgba::rgb(255, 225, 110);
const COLOR_SUN_LABEL: Rgba = Rgba::rgb(253, 224, 120);

#[derive(Debug, Clone, Copy)]
struct Planet {
    name: &'static str,
    /// Displayed semi-major axis in Å (compressed, not to scale).
    radius: f32,
    /// Real orbital period in Earth years.
    period_years: f64,
    /// Real orbital eccentricity (J2000).
    eccentricity: f64,
    /// Longitude of perihelion in the orbital plane (degrees, J2000).
    perihelion_deg: f64,
    /// Mean anomaly at simulation t = 0 (degrees, J2000).
    mean_anomaly_deg: f64,
    color: Rgba,
    body_radius: f32,
}

const PLANETS: [Planet; 6] = [
    Planet {
        name: "水星 (Mercury)",
        radius: 3.4,
        period_years: 0.2408,
        eccentricity: 0.20563,
        perihelion_deg: 77.456,
        mean_anomaly_deg: 174.79500000000002,
        color: Rgba::rgb(176, 186, 200),
        body_radius: 0.42,
    },
    Planet {
        name: "金星 (Venus)",
        radius: 4.6,
        period_years: 0.6152,
        eccentricity: 0.00677,
        perihelion_deg: 131.564,
        mean_anomaly_deg: 50.416,
        color: Rgba::rgb(245, 190, 110),
        body_radius: 0.52,
    },
    Planet {
        name: "地球 (Earth)",
        radius: 5.8,
        period_years: 1.0,
        eccentricity: 0.01671,
        perihelion_deg: 102.937,
        mean_anomaly_deg: -2.472999999999999,
        color: Rgba::rgb(96, 165, 250),
        body_radius: 0.6,
    },
    Planet {
        name: "火星 (Mars)",
        radius: 7.4,
        period_years: 1.8808,
        eccentricity: 0.09339,
        perihelion_deg: 336.06,
        mean_anomaly_deg: 19.392999999999972,
        color: Rgba::rgb(248, 113, 113),
        body_radius: 0.5,
    },
    Planet {
        name: "木星 (Jupiter)",
        radius: 10.0,
        period_years: 11.862,
        eccentricity: 0.04839,
        perihelion_deg: 14.753,
        mean_anomaly_deg: 19.643,
        color: Rgba::rgb(222, 184, 135),
        body_radius: 0.78,
    },
    Planet {
        name: "土星 (Saturn)",
        radius: 11.6,
        period_years: 29.457,
        eccentricity: 0.05386,
        perihelion_deg: 92.432,
        mean_anomaly_deg: -42.478,
        color: Rgba::rgb(250, 220, 150),
        body_radius: 0.68,
    },
];

/// Zodiac signs along the ecliptic belt (starting from the vernal equinox).
const ZODIAC: [&str; 12] = [
    "白羊 (Aries)",
    "金牛 (Taurus)",
    "双子 (Gemini)",
    "巨蟹 (Cancer)",
    "狮子 (Leo)",
    "处女 (Virgo)",
    "天秤 (Libra)",
    "天蝎 (Scorpio)",
    "射手 (Sagittarius)",
    "摩羯 (Capricorn)",
    "水瓶 (Aquarius)",
    "双鱼 (Pisces)",
];

const EARTH_INDEX: usize = 2;

fn period_seconds(planet: &Planet) -> f64 {
    planet.period_years * YEAR_SECONDS
}

fn synodic_years(planet: &Planet) -> f64 {
    let inverse = (1.0 / planet.period_years - 1.0).abs();
    if inverse > 1e-9 { 1.0 / inverse } else { 1.0 }
}

/// Solves Kepler's equation `M = E - e sin E` by Newton iteration.
fn solve_kepler(mean_anomaly: f64, eccentricity: f64) -> f64 {
    let m = mean_anomaly.rem_euclid(std::f64::consts::TAU);
    let mut eccentric_anomaly = m;
    for _ in 0..8 {
        let f = eccentric_anomaly - eccentricity * eccentric_anomaly.sin() - m;
        let fp = 1.0 - eccentricity * eccentric_anomaly.cos();
        if fp.abs() < 1e-12 {
            break;
        }
        eccentric_anomaly -= f / fp;
    }
    if eccentric_anomaly.is_finite() {
        eccentric_anomaly
    } else {
        m
    }
}

/// Elliptical orbit position in the orbital plane (x, z), with the origin at
/// the focus (Sun or Earth). `semi_major` is the display semi-major axis,
/// `eccentricity` the real eccentricity and `perihelion` the longitude of
/// perihelion in radians.
fn orbital_plane_point(
    semi_major: f32,
    eccentricity: f64,
    perihelion: f64,
    mean_anomaly: f64,
) -> (f32, f32) {
    let e = eccentricity.clamp(0.0, 0.95);
    let ecc = solve_kepler(mean_anomaly, e);
    let x_orb = f64::from(semi_major) * (ecc.cos() - e);
    let y_orb = f64::from(semi_major) * (1.0 - e * e).max(0.0).sqrt() * ecc.sin();
    let (sin_p, cos_p) = perihelion.sin_cos();
    (
        (x_orb * cos_p - y_orb * sin_p) as f32,
        (x_orb * sin_p + y_orb * cos_p) as f32,
    )
}

fn planet_orbit_point(planet: &Planet, mean_anomaly: f64) -> (f32, f32) {
    orbital_plane_point(
        planet.radius,
        planet.eccentricity,
        planet.perihelion_deg.to_radians(),
        mean_anomaly,
    )
}

/// Heliocentric offset (x, z) from the Sun at simulation time `time`, on the
/// planet's real elliptical orbit (Sun at one focus).
fn heliocentric_offset(planet: &Planet, time: f64) -> (f32, f32) {
    let turns = (time / period_seconds(planet)).rem_euclid(1.0);
    let mean_anomaly = planet.mean_anomaly_deg.to_radians() + std::f64::consts::TAU * turns;
    planet_orbit_point(planet, mean_anomaly)
}

fn earth_offset(time: f64) -> (f32, f32) {
    heliocentric_offset(&PLANETS[EARTH_INDEX], time)
}

/// Geocentric offset from the Earth for a planet: `planet_helio - earth_helio`.
fn geocentric_offset(planet: &Planet, time: f64) -> (f32, f32) {
    let p = heliocentric_offset(planet, time);
    let e = earth_offset(time);
    (p.0 - e.0, p.1 - e.1)
}

fn sun_geocentric_offset(time: f64) -> (f32, f32) {
    let e = earth_offset(time);
    (-e.0, -e.1)
}

const ORBIT_SEGMENTS: usize = 128;

/// Draws a planet's real elliptical orbit around the Sun (focus at the centre).
fn push_planet_orbit(
    scene: &mut Scene3D,
    center_x: f32,
    center_z: f32,
    planet: &Planet,
    color: Rgba,
    width: f32,
) {
    let mut previous: Option<Vec3> = None;
    for step in 0..=ORBIT_SEGMENTS {
        let mean_anomaly = step as f64 / ORBIT_SEGMENTS as f64 * std::f64::consts::TAU;
        let (x, z) = planet_orbit_point(planet, mean_anomaly);
        let point = Vec3::new(center_x + x, 0.0, center_z + z);
        if let Some(prev) = previous {
            scene.lines.push(Line {
                from: prev,
                to: point,
                color,
                width,
                dashed: false,
            });
        }
        previous = Some(point);
    }
}

/// Draws the Moon's slightly elliptical orbit around a planet centre.
fn push_moon_orbit(
    scene: &mut Scene3D,
    center_x: f32,
    center_z: f32,
    radius: f32,
    color: Rgba,
    width: f32,
) {
    let mut previous: Option<Vec3> = None;
    for step in 0..=ORBIT_SEGMENTS {
        let mean_anomaly = step as f64 / ORBIT_SEGMENTS as f64 * std::f64::consts::TAU;
        let (x, z) = moon_plane_point(radius, mean_anomaly);
        let point = Vec3::new(center_x + x, 0.0, center_z + z);
        if let Some(prev) = previous {
            scene.lines.push(Line {
                from: prev,
                to: point,
                color,
                width,
                dashed: false,
            });
        }
        previous = Some(point);
    }
}

/// Draws an elliptical orbit in the geocentric celestial wheel (rotated by the
/// diurnal `sky` angle and tilted by the seasonal `tilt`). `negate` reflects
/// the heliocentric ellipse through the origin, giving the geocentric path of
/// the Sun (Earth's orbit with Earth at the focus).
#[derive(Clone, Copy)]
struct OrbitDraw {
    semi_major: f32,
    eccentricity: f64,
    perihelion_deg: f64,
    negate: bool,
}

fn push_celestial_orbit(
    scene: &mut Scene3D,
    orbit: OrbitDraw,
    frame: (f32, f32),
    color: Rgba,
    width: f32,
) {
    let perihelion = orbit.perihelion_deg.to_radians();
    let (sky, tilt) = frame;
    let mut previous: Option<Vec3> = None;
    for step in 0..=ORBIT_SEGMENTS {
        let mean_anomaly = step as f64 / ORBIT_SEGMENTS as f64 * std::f64::consts::TAU;
        let (mut x, mut z) = orbital_plane_point(
            orbit.semi_major,
            orbit.eccentricity,
            perihelion,
            mean_anomaly,
        );
        if orbit.negate {
            x = -x;
            z = -z;
        }
        let (rx, rz) = rotate_xy((x, z), sky);
        let point = tilt_point(rx, rz, tilt);
        if let Some(prev) = previous {
            scene.lines.push(Line {
                from: prev,
                to: point,
                color,
                width,
                dashed: false,
            });
        }
        previous = Some(point);
    }
}

/// Closed circle in a horizontal plane `z = height` (geocentric sky paths).
fn push_horizontal_circle(
    scene: &mut Scene3D,
    center_x: f32,
    center_y: f32,
    height: f32,
    radius: f32,
    color: Rgba,
    width: f32,
) {
    let mut previous: Option<Vec3> = None;
    for step in 0..=CIRCLE_SEGMENTS {
        let angle = step as f32 / CIRCLE_SEGMENTS as f32 * std::f32::consts::TAU;
        let point = Vec3::new(
            center_x + radius * angle.cos(),
            center_y + radius * angle.sin(),
            height,
        );
        if let Some(prev) = previous {
            scene.lines.push(Line {
                from: prev,
                to: point,
                color,
                width,
                dashed: false,
            });
        }
        previous = Some(point);
    }
}

fn emit_sun(scene: &mut Scene3D, position: Vec3) {
    scene.spheres.push(Sphere {
        center: position,
        radius: 3.0,
        color: Rgba::with_alpha(255, 200, 70, 34),
    });
    scene.spheres.push(Sphere {
        center: position,
        radius: 2.2,
        color: Rgba::with_alpha(255, 220, 110, 72),
    });
    scene.spheres.push(Sphere {
        center: position,
        radius: 1.55,
        color: COLOR_SUN,
    });
}

fn emit_body(scene: &mut Scene3D, position: Vec3, planet: &Planet, label_at: Vec3) {
    scene.spheres.push(Sphere {
        center: position,
        radius: planet.body_radius,
        color: planet.color,
    });
    scene.labels.push(Label {
        at: label_at,
        text: planet.name,
        color: planet.color,
        size: 10.0,
    });
}

/// Emits the flat square earth ("地方") as the famous CC0 blue-green landscape
/// painting "A Thousand Li of Rivers and Mountains" (王希孟《千里江山图》) with a
/// thin square border.
fn emit_landscape(scene: &mut Scene3D) {
    let half = GROUND_HALF;
    let z = GROUND_Z + 0.03;
    // Image top maps to the far side (y = +half), bottom to the near side.
    scene.images.push(SceneImage {
        corners: [
            Vec3::new(-half, half, z),
            Vec3::new(half, half, z),
            Vec3::new(half, -half, z),
            Vec3::new(-half, -half, z),
        ],
        texture: TEXTURE_LANDSCAPE,
        opacity: 1.0,
    });
    let edge = half + 0.15;
    let border_z = GROUND_Z + 0.08;
    let corners = [
        Vec3::new(-edge, -edge, border_z),
        Vec3::new(edge, -edge, border_z),
        Vec3::new(edge, edge, border_z),
        Vec3::new(-edge, edge, border_z),
    ];
    for i in 0..4 {
        scene.lines.push(Line {
            from: corners[i],
            to: corners[(i + 1) % 4],
            color: COLOR_GROUND_EDGE,
            width: 0.34,
            dashed: false,
        });
    }
}

/// Diurnal rotation of the celestial bodies relative to the fixed land (the
/// apparent effect of Earth's rotation, the geocentric "primum mobile").
/// Positive angle in the vertical x–z plane: a body circle moves right -> up ->
/// left -> down -> right, i.e. rises on the right side of the flat plane and sets
/// on the left. Visualized in slow motion (one "day" = 4 s).
fn sky_rotation(time: f64) -> f32 {
    let turns = (time / DAY_VISUAL_SECONDS).rem_euclid(1.0);
    (std::f64::consts::TAU * turns) as f32
}

/// Seasonal tilt of the geocentric celestial plane due to Earth's axial tilt:
/// +23.44 deg at one solstice (quarter year), 0 at the equinoxes, -23.44 deg
/// at the opposite solstice.
fn seasonal_tilt(time: f64) -> f32 {
    let phase = (std::f64::consts::TAU * (time / YEAR_SECONDS).rem_euclid(1.0)) as f32;
    AXIAL_TILT_DEG.to_radians() * phase.sin()
}

/// Maps a point (x, z) of the celestial wheel plane (relative to the centre of
/// the flat land at ground level) into world space after tilting the plane
/// around the left-right x-axis by `tilt`.
fn tilt_point(x: f32, z: f32, tilt: f32) -> Vec3 {
    let (sin, cos) = tilt.sin_cos();
    Vec3::new(x, -z * sin, GROUND_Z + z * cos)
}

fn rotate_xy(point: (f32, f32), angle: f32) -> (f32, f32) {
    let (sin, cos) = angle.sin_cos();
    (point.0 * cos - point.1 * sin, point.0 * sin + point.1 * cos)
}

/// World point on the ecliptic band at semi-major axis `a` and mean anomaly
/// `mean_anomaly` (geocentric: reflected Earth orbit, rotated by `sky`, tilted
/// by `tilt`).
fn band_world(a: f32, earth: &Planet, mean_anomaly: f64, sky: f32, tilt: f32) -> Vec3 {
    let (x, z) = orbital_plane_point(
        a,
        earth.eccentricity,
        earth.perihelion_deg.to_radians(),
        mean_anomaly,
    );
    let (rx, rz) = rotate_xy((-x, -z), sky);
    tilt_point(rx, rz, tilt)
}

fn push_band_curve(
    scene: &mut Scene3D,
    a: f32,
    earth: &Planet,
    sky: f32,
    tilt: f32,
    color: Rgba,
    width: f32,
) {
    let segments = 96;
    let mut previous: Option<Vec3> = None;
    for step in 0..=segments {
        let mean_anomaly = step as f64 / segments as f64 * std::f64::consts::TAU;
        let point = band_world(a, earth, mean_anomaly, sky, tilt);
        if let Some(prev) = previous {
            scene.lines.push(Line {
                from: prev,
                to: point,
                color,
                width,
                dashed: false,
            });
        }
        previous = Some(point);
    }
}

/// Draws the zodiac / ecliptic belt ("黄道带"): a golden elliptical band around
/// the geocentric celestial wheel divided into 12 zodiac sectors with names.
fn emit_ecliptic_band(scene: &mut Scene3D, sky: f32, tilt: f32) {
    let earth = &PLANETS[EARTH_INDEX];
    let outer = ECLIPTIC_BAND_RADIUS + ECLIPTIC_BAND_HALF_WIDTH;
    let inner = ECLIPTIC_BAND_RADIUS - ECLIPTIC_BAND_HALF_WIDTH;
    push_band_curve(scene, inner, earth, sky, tilt, COLOR_ECLIPTIC, 0.16);
    push_band_curve(scene, outer, earth, sky, tilt, COLOR_ECLIPTIC, 0.16);
    for k in 0..12 {
        let mean_anomaly = k as f64 / 12.0 * std::f64::consts::TAU;
        let a = band_world(inner, earth, mean_anomaly, sky, tilt);
        let b = band_world(outer, earth, mean_anomaly, sky, tilt);
        scene.lines.push(Line {
            from: a,
            to: b,
            color: COLOR_ECLIPTIC_TICK,
            width: 0.18,
            dashed: false,
        });
    }
    for (index, sign) in ZODIAC.iter().enumerate() {
        let mean_anomaly = (index as f64 + 0.5) / 12.0 * std::f64::consts::TAU;
        let at = band_world(ECLIPTIC_BAND_RADIUS, earth, mean_anomaly, sky, tilt);
        scene.labels.push(Label {
            at,
            text: sign,
            color: COLOR_ZODIAC_LABEL,
            size: 7.5,
        });
    }
}

/// Small stars on the rotating heaven dome so the daily rotation is visible.
fn emit_stars(scene: &mut Scene3D, sky: f32) {
    for index in 0..STAR_COUNT {
        let k = index as f32;
        let azimuth = k * 2.399_963 + sky; // golden-angle spread
        let elevation = 0.22 + 0.62 * ((k * 0.73 + 0.4).sin() * 0.5 + 0.5);
        let radius = DOME_RADIUS - 0.35;
        let horizontal = radius * elevation.cos();
        scene.spheres.push(Sphere {
            center: Vec3::new(
                horizontal * azimuth.cos(),
                horizontal * azimuth.sin(),
                GROUND_Z + radius * elevation.sin(),
            ),
            radius: 0.17,
            color: COLOR_STAR,
        });
    }
}

/// Round wireframe heaven dome ("天圆") over the square land.
fn emit_dome(scene: &mut Scene3D, sky: f32) {
    // Base ring on the ground and latitude rings above it.
    push_horizontal_circle(scene, 0.0, 0.0, GROUND_Z, DOME_RADIUS, COLOR_DOME, 0.22);
    for elevation_deg in [28.0_f32, 52.0, 72.0] {
        let elevation = elevation_deg.to_radians();
        let radius = DOME_RADIUS * elevation.cos();
        let height = GROUND_Z + DOME_RADIUS * elevation.sin();
        push_horizontal_circle(scene, 0.0, 0.0, height, radius, COLOR_DOME_FAINT, 0.15);
    }
    // Four vertical meridian arcs from one side of the base to the other.
    for azimuth_deg in [0.0_f32, 45.0, 90.0, 135.0] {
        let azimuth = azimuth_deg.to_radians() + sky;
        let (sa, ca) = azimuth.sin_cos();
        let mut previous: Option<Vec3> = None;
        for step in 0..=DOME_SEGMENTS {
            let angle = step as f32 / DOME_SEGMENTS as f32 * std::f32::consts::PI;
            let r = DOME_RADIUS * angle.cos();
            let point = Vec3::new(ca * r, sa * r, GROUND_Z + DOME_RADIUS * angle.sin());
            if let Some(prev) = previous {
                scene.lines.push(Line {
                    from: prev,
                    to: point,
                    color: COLOR_DOME_FAINT,
                    width: 0.16,
                    dashed: false,
                });
            }
            previous = Some(point);
        }
    }
}

fn moon_period_seconds() -> f64 {
    MOON_PERIOD_DAYS / DAYS_PER_YEAR * YEAR_SECONDS
}

fn moon_plane_point(radius: f32, mean_anomaly: f64) -> (f32, f32) {
    orbital_plane_point(radius, MOON_ECCENTRICITY, 0.0, mean_anomaly)
}

fn moon_offset(radius: f32, time: f64) -> (f32, f32) {
    let turns = (time / moon_period_seconds()).rem_euclid(1.0);
    let mean_anomaly = std::f64::consts::TAU * turns + 0.6;
    moon_plane_point(radius, mean_anomaly)
}

fn emit_moon(scene: &mut Scene3D, position: Vec3, label_at: Vec3) {
    scene.spheres.push(Sphere {
        center: position,
        radius: MOON_BODY_RADIUS,
        color: COLOR_MOON,
    });
    scene.labels.push(Label {
        at: label_at,
        text: "月亮 (Moon)",
        color: COLOR_MOON_LABEL,
        size: 9.0,
    });
}

fn emit_heliocentric(scene: &mut Scene3D, time: f64) {
    for planet in &PLANETS {
        let ring = Rgba::with_alpha(planet.color.r, planet.color.g, planet.color.b, 88);
        push_planet_orbit(scene, 0.0, CENTER_Z, planet, ring, 0.17);
    }
    emit_sun(scene, Vec3::new(0.0, 0.0, CENTER_Z));
    scene.labels.push(Label {
        at: Vec3::new(0.0, 0.0, CENTER_Z + 4.4),
        text: "太阳 (Sun)",
        color: COLOR_SUN_LABEL,
        size: 10.5,
    });
    for planet in &PLANETS {
        let (dx, dz) = heliocentric_offset(planet, time);
        let position = Vec3::new(dx, 0.0, CENTER_Z + dz);
        let offset = planet.body_radius + 0.95;
        let length = (dx * dx + dz * dz).sqrt();
        let label_at = if length > 1e-3 {
            Vec3::new(
                dx + dx / length * offset,
                0.0,
                CENTER_Z + dz + dz / length * offset,
            )
        } else {
            Vec3::new(dx, 0.0, CENTER_Z + dz + offset)
        };
        emit_body(scene, position, planet, label_at);
    }
    let earth = &PLANETS[EARTH_INDEX];
    let (ex, ez) = heliocentric_offset(earth, time);
    push_moon_orbit(
        scene,
        ex,
        CENTER_Z + ez,
        MOON_RADIUS_HELIO,
        COLOR_MOON_ORBIT,
        0.13,
    );
    let (mx, mz) = moon_offset(MOON_RADIUS_HELIO, time);
    let moon_len = (mx * mx + mz * mz).sqrt().max(1e-3);
    emit_moon(
        scene,
        Vec3::new(ex + mx, 0.0, CENTER_Z + ez + mz),
        Vec3::new(
            ex + mx + mx / moon_len * 0.85,
            0.0,
            CENTER_Z + ez + mz + mz / moon_len * 0.85,
        ),
    );
    scene.labels.push(Label {
        at: Vec3::new(0.0, 0.0, CENTER_Z + 20.2),
        text: "日心说 (heliocentric model)（太阳 Sun 在中心）",
        color: COLOR_TITLE,
        size: 14.0,
    });
}

fn emit_geocentric(scene: &mut Scene3D, time: f64) {
    emit_landscape(scene);
    // The painting ground and the heaven dome stay fixed; the celestial bodies
    // (Sun, Moon, planets and their dashed trails) orbit in the vertical x–z
    // plane around the flat plane, rotating slowly like a wheel around it.
    emit_dome(scene, 0.0);
    emit_stars(scene, 0.0);
    let sky = sky_rotation(time);
    let tilt = seasonal_tilt(time);
    emit_ecliptic_band(scene, sky, tilt);

    // Tilted Earth axis (swings +/-23.44 deg with the seasons).
    scene.lines.push(Line {
        from: tilt_point(0.0, 2.8, tilt),
        to: tilt_point(0.0, DOME_RADIUS - 0.6, tilt),
        color: Rgba::with_alpha(148, 197, 255, 85),
        width: 0.16,
        dashed: true,
    });

    // Earth globe at the centre of the flat land ("地球在中心").
    let earth = &PLANETS[EARTH_INDEX];
    scene.spheres.push(Sphere {
        center: Vec3::new(0.0, 0.0, GROUND_Z + 1.55),
        radius: 1.15,
        color: earth.color,
    });
    for (dx, dy, dz, radius) in [
        (0.62_f32, 0.30_f32, 1.98_f32, 0.40_f32),
        (-0.68, -0.42, 1.68, 0.36),
        (0.12, -0.55, 1.28, 0.30),
    ] {
        scene.spheres.push(Sphere {
            center: Vec3::new(dx, dy, GROUND_Z + dz),
            radius,
            color: COLOR_EARTH_LAND,
        });
    }
    scene.labels.push(Label {
        at: Vec3::new(0.0, 0.0, GROUND_Z + 4.0),
        text: "地球 (Earth)（中心）",
        color: earth.color,
        size: 10.5,
    });

    // Sun's circular orbit around the Earth (same radius as Earth's orbit) in
    // the vertical plane: rises on the right, arcs over, sets on the left.
    let sun_orbit_color = Rgba::with_alpha(253, 224, 120, 110);
    let earth_orbit = &PLANETS[EARTH_INDEX];
    push_celestial_orbit(
        scene,
        OrbitDraw {
            semi_major: earth_orbit.radius,
            eccentricity: earth_orbit.eccentricity,
            perihelion_deg: earth_orbit.perihelion_deg,
            negate: true,
        },
        (sky, tilt),
        sun_orbit_color,
        0.18,
    );

    // Trails: one full synodic period of geocentric motion for each planet,
    // showing the deferent + epicycle loops (including retrograde motion) as
    // dashed paths in the vertical plane. The whole sky rotates by `sky` so the
    // trails turn around the flat plane together with the bodies.
    for (index, planet) in PLANETS.iter().enumerate() {
        if index == EARTH_INDEX {
            continue;
        }
        let trail_seconds = synodic_years(planet) * YEAR_SECONDS;
        let trail_color = Rgba::with_alpha(planet.color.r, planet.color.g, planet.color.b, 165);
        for step in 0..TRAIL_SAMPLES {
            if (step / TRAIL_DASH_RUN) % 2 == 1 {
                continue;
            }
            let f0 = step as f64 / TRAIL_SAMPLES as f64;
            let f1 = (step + 1) as f64 / TRAIL_SAMPLES as f64;
            let t0 = time - trail_seconds * (1.0 - f0);
            let t1 = time - trail_seconds * (1.0 - f1);
            let (bx0, bz0) = geocentric_offset(planet, t0);
            let (bx1, bz1) = geocentric_offset(planet, t1);
            let (x0, z0) = rotate_xy((bx0, bz0), sky);
            let (x1, z1) = rotate_xy((bx1, bz1), sky);
            scene.lines.push(Line {
                from: tilt_point(x0, z0, tilt),
                to: tilt_point(x1, z1, tilt),
                color: trail_color,
                width: 0.24,
                dashed: true,
            });
        }
    }

    // Geocentric Sun (vertical x–z plane, rotated with the slow diurnal wheel).
    let (bx, bz) = rotate_xy(sun_geocentric_offset(time), sky);
    let sun_position = tilt_point(bx, bz, tilt);
    emit_sun(scene, sun_position);
    let sun_length = (bx * bx + bz * bz).sqrt().max(1e-3);
    scene.labels.push(Label {
        at: tilt_point(bx + bx / sun_length * 2.8, bz + bz / sun_length * 2.8, tilt),
        text: "太阳 (Sun)",
        color: COLOR_SUN_LABEL,
        size: 10.0,
    });

    // Moon: simple vertical circular orbit around the Earth (27.3 days).
    push_celestial_orbit(
        scene,
        OrbitDraw {
            semi_major: MOON_RADIUS_GEO,
            eccentricity: MOON_ECCENTRICITY,
            perihelion_deg: 0.0,
            negate: false,
        },
        (sky, tilt),
        COLOR_MOON_ORBIT,
        0.15,
    );
    let (bmx, bmz) = moon_offset(MOON_RADIUS_GEO, time);
    let (mx, mz) = rotate_xy((bmx, bmz), sky);
    let moon_len = (mx * mx + mz * mz).sqrt().max(1e-3);
    emit_moon(
        scene,
        tilt_point(mx, mz, tilt),
        tilt_point(mx + mx / moon_len * 0.85, mz + mz / moon_len * 0.85, tilt),
    );

    // Geocentric planets (excluding the Earth at the centre).
    for (index, planet) in PLANETS.iter().enumerate() {
        if index == EARTH_INDEX {
            continue;
        }
        let (bdx, bdz) = geocentric_offset(planet, time);
        let (dx, dz) = rotate_xy((bdx, bdz), sky);
        let position = tilt_point(dx, dz, tilt);
        let offset = planet.body_radius + 1.05;
        let length = (dx * dx + dz * dz).sqrt();
        let label_at = if length > 1e-3 {
            tilt_point(dx + dx / length * offset, dz + dz / length * offset, tilt)
        } else {
            tilt_point(dx, dz + offset, tilt)
        };
        emit_body(scene, position, planet, label_at);
    }

    scene.labels.push(Label {
        at: Vec3::new(0.0, 0.0, GROUND_Z + DOME_RADIUS + 3.2),
        text: "地心说 (geocentric model) · 天圆地方 (round heaven, square earth)（地球 Earth 在中心）",
        color: COLOR_TITLE,
        size: 14.0,
    });
}

fn geocentric_camera() -> CameraPreset {
    // Oblique three-quarter view of the flat landscape and dome.
    CameraPreset {
        yaw: 0.38,
        pitch: 0.36,
        distance: 80.0,
        target: Vec3::new(0.0, 0.0, 8.5),
    }
}

/// Heliocentric vs geocentric solar-system comparison simulation.
pub struct SolarModelsSim {
    params: ParamSet,
    time: f64,
}

impl Default for SolarModelsSim {
    fn default() -> Self {
        Self::new()
    }
}

impl SolarModelsSim {
    /// Creates the simulation in its catalog default state.
    pub fn new() -> Self {
        let mut sim = Self {
            params: ParamSet::new(Vec::new()).unwrap_or_default(),
            time: 0.0,
        };
        sim.reset(0);
        sim
    }
}

impl Simulation for SolarModelsSim {
    fn metadata(&self) -> SimMetadata {
        METADATA
    }

    fn initial_view(&self) -> Option<CameraPreset> {
        // Straight-on front view of the heliocentric sub-view.
        Some(CameraPreset {
            yaw: 0.0,
            pitch: 0.0,
            distance: 45.0,
            target: Vec3::new(0.0, 0.0, 35.0),
        })
    }

    fn param_set(&self) -> &ParamSet {
        &self.params
    }

    fn param_set_mut(&mut self) -> &mut ParamSet {
        &mut self.params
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
    }

    fn output(&self) -> SimOutput {
        let mut heliocentric = Scene3D::default();
        emit_heliocentric(&mut heliocentric, self.time);
        let mut geocentric = Scene3D::default();
        emit_geocentric(&mut geocentric, self.time);

        let years = self.time / YEAR_SECONDS;
        let mars_synodic = synodic_years(&PLANETS[3]);
        let readouts = vec![
            Readout {
                label: "模拟时间 (simulation time)".to_owned(),
                value: format!("{years:.2} 年"),
            },
            Readout {
                label: "时间比例 (time scale)".to_owned(),
                value: format!("1 年 = {YEAR_SECONDS:.0} 秒"),
            },
            Readout {
                label: "日心说 (heliocentric model)".to_owned(),
                value: "太阳 (Sun) 在中心".to_owned(),
            },
            Readout {
                label: "地心说 (geocentric model)".to_owned(),
                value: "地球 (Earth) 在中心（本轮 epicycle+均轮 deferent）".to_owned(),
            },
            Readout {
                label: "火星 (Mars) 会合周期 (synodic period)".to_owned(),
                value: format!("{mars_synodic:.2} 年"),
            },
            Readout {
                label: "地球 (Earth) 自转 (rotation)（慢放）".to_owned(),
                value: format!("1 天 = {DAY_VISUAL_SECONDS:.0} 秒"),
            },
            Readout {
                label: "地轴倾角 (axial tilt)".to_owned(),
                value: format!("{:+.1}°", seasonal_tilt(self.time).to_degrees()),
            },
        ];

        SimOutput {
            scene: heliocentric,
            inset: None,
            chart: None,
            histogram: None,
            panels: vec![ScenePanel {
                scene: geocentric,
                hint: METADATA.canvas_hint.to_owned(),
                camera: Some(geocentric_camera()),
            }],
            readouts,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sci_core::FIXED_DT;

    fn make_sim(seed: u64) -> SolarModelsSim {
        let mut sim = SolarModelsSim::new();
        sim.reset(seed);
        sim
    }

    fn run(sim: &mut SolarModelsSim, seconds: f64) {
        let steps = (seconds / FIXED_DT).round() as usize;
        for _ in 0..steps {
            sim.step(FIXED_DT);
        }
    }

    #[test]
    fn initial_state_and_two_independent_subviews() {
        let sim = make_sim(42);
        assert_eq!(sim.metadata().id, "solar_models");
        assert_eq!(sim.metadata().subject, Subject::Space);
        assert_eq!(sim.metadata().branch, "太阳系 (Solar System)");
        assert!(sim.param_set().get("anything").is_none());
        let output = sim.output();
        assert!(output.inset.is_none());
        assert!(output.chart.is_none());
        assert!(output.histogram.is_none());
        assert_eq!(output.readouts.len(), 7);
        assert!(output.readouts[0].value.ends_with("年"));
        assert!(output.readouts[3].value.contains("本轮"));
        assert_eq!(
            output.readouts[5].label,
            "地球 (Earth) 自转 (rotation)（慢放）"
        );
        assert_eq!(output.readouts[5].value, "1 天 = 4 秒");
        assert_eq!(output.readouts[6].label, "地轴倾角 (axial tilt)");
        assert_eq!(output.readouts[6].value, "+0.0°");
        // Axial tilt: the celestial plane leans +23.44° at quarter year, back
        // through 0 at half year and -23.44° at three-quarter year.
        let epsilon = AXIAL_TILT_DEG.to_radians();
        assert!(seasonal_tilt(0.0).abs() < 1e-5);
        assert!((seasonal_tilt(YEAR_SECONDS * 0.25) - epsilon).abs() < 1e-5);
        assert!(seasonal_tilt(YEAR_SECONDS * 0.5).abs() < 1e-5);
        assert!((seasonal_tilt(YEAR_SECONDS * 0.75) + epsilon).abs() < 1e-5);
        let tilted_top = tilt_point(0.0, 10.0, epsilon);
        assert!(tilted_top.x.abs() < 1e-4);
        assert!((tilted_top.y + 10.0 * epsilon.sin()).abs() < 1e-3);
        assert!((tilted_top.z - (GROUND_Z + 10.0 * epsilon.cos())).abs() < 1e-3);
        let mut quarter = make_sim(42);
        quarter.time = YEAR_SECONDS * 0.25;
        let quarter_out = quarter.output();
        assert_eq!(quarter_out.readouts[6].value, "+23.4°");
        // Diurnal sky rotation (slow-motion): one turn per DAY_VISUAL_SECONDS,
        // westward (negative) and 4 s -> full turn.
        assert_eq!(sky_rotation(0.0), 0.0);
        assert!(sky_rotation(DAY_VISUAL_SECONDS).abs() < 1e-5);
        let quarter = sky_rotation(DAY_VISUAL_SECONDS * 0.25);
        assert!((quarter - std::f32::consts::FRAC_PI_2).abs() < 1e-5);
        let rotated = rotate_xy((1.0, 0.0), quarter);
        assert!(rotated.0.abs() < 1e-5 && (rotated.1 - 1.0).abs() < 1e-5);
        // Half a turn later the right-hand point is on the left.
        let half = rotate_xy((1.0, 0.0), sky_rotation(DAY_VISUAL_SECONDS * 0.5));
        assert!(half.0 < -0.999 && half.1.abs() < 1e-5);
        // The Sun circles the flat plane in the vertical x–z plane: its angle
        // keeps increasing (right -> up -> left -> down -> right) even though
        // its orbit is Earth's real ellipse (focus at the Earth).
        let sun_at = |t: f64| rotate_xy(sun_geocentric_offset(t), sky_rotation(t));
        let earth = &PLANETS[EARTH_INDEX];
        let r_min = earth.radius * (1.0 - earth.eccentricity as f32) * 0.98;
        let r_max = earth.radius * (1.0 + earth.eccentricity as f32) * 1.02;
        for step in 0..20 {
            let t = step as f64 * 0.3;
            let p0 = sun_at(t);
            let p1 = sun_at(t + 1e-3);
            let radius = (p0.0 * p0.0 + p0.1 * p0.1).sqrt();
            assert!((r_min..=r_max).contains(&radius), "sun radius {radius}");
            let a0 = f64::from(p0.1).atan2(f64::from(p0.0));
            let a1 = f64::from(p1.1).atan2(f64::from(p1.0));
            let delta = (a1 - a0).rem_euclid(std::f64::consts::TAU);
            assert!(delta > 0.0 && delta < 0.1, "sun should rotate CCW: {delta}");
        }
        // Moon completes one orbit in ~27.3 days (0.448 s of display time), on
        // a slightly eccentric ellipse (e = 0.0549).
        let month = moon_period_seconds();
        assert!((month - 0.4488).abs() < 0.002, "moon month {month}");
        let m0 = moon_offset(MOON_RADIUS_HELIO, 0.0);
        let m1 = moon_offset(MOON_RADIUS_HELIO, month);
        assert!((m0.0 - m1.0).abs() < 1e-4 && (m0.1 - m1.1).abs() < 1e-4);
        let (gx, gy) = moon_offset(MOON_RADIUS_GEO, 0.0);
        let moon_distance = (gx * gx + gy * gy).sqrt();
        let moon_min = MOON_RADIUS_GEO * (1.0 - MOON_ECCENTRICITY as f32);
        let moon_max = MOON_RADIUS_GEO * (1.0 + MOON_ECCENTRICITY as f32);
        assert!((moon_min..=moon_max).contains(&moon_distance));
        assert_eq!(output.panels.len(), 1, "geocentric sub-view panel");
        let panel = &output.panels[0];
        assert!(!panel.hint.is_empty());
        let camera = panel.camera.expect("panel camera preset");
        assert!(camera.yaw.abs() > 0.05 && camera.pitch > 0.1);
        // Main scene: heliocentric title + Sun + 6 planets + Moon.
        assert_eq!(output.scene.labels.len(), 9);
        assert!(
            output
                .scene
                .labels
                .iter()
                .any(|l| l.text.contains("日心说"))
        );
        assert!(output.scene.labels.iter().any(|l| l.text == "月亮 (Moon)"));
        // Panel scene: geocentric title + Earth + Sun + 5 planets + Moon + 12 zodiac.
        assert_eq!(panel.scene.labels.len(), 9 + 12);
        assert!(
            panel
                .scene
                .labels
                .iter()
                .any(|l| l.text.contains("天圆地方"))
        );
        assert!(
            panel
                .scene
                .labels
                .iter()
                .any(|l| l.text == "地球 (Earth)（中心）")
        );
        assert!(panel.scene.labels.iter().any(|l| l.text == "月亮 (Moon)"));
        // Ecliptic / zodiac belt: 12 zodiac names present and golden band lines.
        let zodiac_labels = panel
            .scene
            .labels
            .iter()
            .filter(|l| ZODIAC.contains(&l.text))
            .count();
        assert_eq!(zodiac_labels, 12);
        assert!(panel.scene.labels.iter().any(|l| l.text == ZODIAC[0]));
        assert!(panel.scene.labels.iter().any(|l| l.text == ZODIAC[11]));
        let band_lines = panel
            .scene
            .lines
            .iter()
            .filter(|l| l.color == COLOR_ECLIPTIC || l.color == COLOR_ECLIPTIC_TICK)
            .count();
        assert!(band_lines >= 12, "ecliptic band lines: {band_lines}");
        // Geocentric planet trails are dashed (many dashed trail segments).
        let dashed = panel.scene.lines.iter().filter(|l| l.dashed).count();
        assert!(dashed > 100, "expected dashed geocentric trails: {dashed}");
        // The flat land is the embedded CC0 Chinese landscape painting.
        assert_eq!(panel.scene.images.len(), 1);
        let image = &panel.scene.images[0];
        assert_eq!(image.texture, TEXTURE_LANDSCAPE);
        assert!(image.corners.iter().all(|corner| corner.is_finite()));
        assert!((image.opacity - 1.0).abs() < 1e-6);
        let xs: Vec<f32> = image.corners.iter().map(|c| c.x).collect();
        let ys: Vec<f32> = image.corners.iter().map(|c| c.y).collect();
        assert!((xs.iter().copied().fold(f32::INFINITY, f32::min) + GROUND_HALF).abs() < 1e-4);
        assert!((xs.iter().copied().fold(f32::NEG_INFINITY, f32::max) - GROUND_HALF).abs() < 1e-4);
        assert!((ys.iter().copied().fold(f32::INFINITY, f32::min) + GROUND_HALF).abs() < 1e-4);
        // Rotating sky stars are present on the dome.
        let stars = panel
            .scene
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_STAR)
            .count();
        assert_eq!(stars, STAR_COUNT);
    }

    #[test]
    fn geocentric_positions_equal_heliocentric_minus_earth() {
        let mut sim = make_sim(7);
        for time in [0.0, 1.3, 5.7] {
            sim.time = time;
            let earth = heliocentric_offset(&PLANETS[EARTH_INDEX], time);
            let sun = sun_geocentric_offset(time);
            assert!((sun.0 + earth.0).abs() < 1e-4 && (sun.1 + earth.1).abs() < 1e-4);
            for (index, planet) in PLANETS.iter().enumerate() {
                if index == EARTH_INDEX {
                    continue;
                }
                let helio = heliocentric_offset(planet, time);
                let geo = geocentric_offset(planet, time);
                assert!((geo.0 - (helio.0 - earth.0)).abs() < 1e-4);
                assert!((geo.1 - (helio.1 - earth.1)).abs() < 1e-4);
            }
        }
        // Inner planets orbit faster than outer planets.
        for pair in PLANETS.windows(2) {
            assert!(pair[0].period_years < pair[1].period_years);
            assert!(pair[0].radius < pair[1].radius);
        }
        assert_eq!(PLANETS[EARTH_INDEX].period_years, 1.0);
        // Geocentric distances stay inside the dome's circular outline.
        let earth_max =
            PLANETS[EARTH_INDEX].radius * (1.0 + PLANETS[EARTH_INDEX].eccentricity as f32);
        for planet in &PLANETS {
            let max_geo = planet.radius * (1.0 + planet.eccentricity as f32) + earth_max;
            assert!(max_geo < DOME_RADIUS, "{} leaves the dome", planet.name);
        }
        // Real elliptical shape: perihelion and aphelion distances and Kepler's equation.
        for planet in &PLANETS {
            let peri = planet_orbit_point(planet, 0.0);
            let aph = planet_orbit_point(planet, std::f64::consts::PI);
            let d_peri = (peri.0 * peri.0 + peri.1 * peri.1).sqrt();
            let d_aph = (aph.0 * aph.0 + aph.1 * aph.1).sqrt();
            assert!(
                (d_peri - planet.radius * (1.0 - planet.eccentricity as f32)).abs() < 1e-3,
                "{} perihelion {d_peri}",
                planet.name
            );
            assert!(
                (d_aph - planet.radius * (1.0 + planet.eccentricity as f32)).abs() < 1e-3,
                "{} aphelion {d_aph}",
                planet.name
            );
            let m = 1.234_f64;
            let e = planet.eccentricity;
            let ecc = solve_kepler(m, e);
            assert!((ecc - e * ecc.sin() - m).abs() < 1e-9);
        }
        // Mercury is visibly more eccentric than Venus/Earth.
        assert!(
            PLANETS[0].eccentricity > 0.2
                && PLANETS[0].eccentricity > 10.0 * PLANETS[1].eccentricity
        );
    }

    #[test]
    fn planets_follow_periodic_orbits_and_geocentric_loops() {
        // After one Earth year, Earth returns to its starting point; geocentric
        // Sun completes one circle around the Earth.
        let earth_start = heliocentric_offset(&PLANETS[EARTH_INDEX], 0.0);
        let earth_year = heliocentric_offset(&PLANETS[EARTH_INDEX], YEAR_SECONDS);
        assert!((earth_start.0 - earth_year.0).abs() < 1e-3);
        assert!((earth_start.1 - earth_year.1).abs() < 1e-3);
        let sun_start = sun_geocentric_offset(0.0);
        let sun_year = sun_geocentric_offset(YEAR_SECONDS);
        assert!((sun_start.0 - sun_year.0).abs() < 1e-3);
        assert!((sun_start.1 - sun_year.1).abs() < 1e-3);
        // Earth's orbit is an ellipse (focus at the Sun): distance varies
        // between perihelion and aphelion over one year.
        let mut r_min = f32::INFINITY;
        let mut r_max = 0.0_f32;
        for step in 0..=360 {
            let t = YEAR_SECONDS * step as f64 / 360.0;
            let (ex, ez) = heliocentric_offset(&PLANETS[EARTH_INDEX], t);
            let r = (ex * ex + ez * ez).sqrt();
            r_min = r_min.min(r);
            r_max = r_max.max(r);
        }
        let earth = &PLANETS[EARTH_INDEX];
        assert!((r_min - earth.radius * (1.0 - earth.eccentricity as f32)).abs() < 1e-2);
        assert!((r_max - earth.radius * (1.0 + earth.eccentricity as f32)).abs() < 1e-2);

        // Mars's geocentric path is non-circular (epicycle loop): its distance
        // from Earth varies strongly over one synodic period.
        let mars = &PLANETS[3];
        let synodic_seconds = synodic_years(mars) * YEAR_SECONDS;
        let mut min_d = f32::INFINITY;
        let mut max_d = 0.0_f32;
        for step in 0..=200 {
            let t = synodic_seconds * step as f64 / 200.0;
            let (dx, dz) = geocentric_offset(mars, t);
            let d = (dx * dx + dz * dz).sqrt();
            min_d = min_d.min(d);
            max_d = max_d.max(d);
        }
        assert!(
            max_d - min_d > 2.0,
            "Mars epicycle too small: {min_d}..{max_d}"
        );
        assert!((synodic_years(mars) - 2.135).abs() < 0.01);
    }

    #[test]
    fn animation_is_deterministic_and_reset_restores_start() {
        let mut a = make_sim(1);
        let mut b = make_sim(1);
        run(&mut a, 4.0);
        run(&mut b, 4.0);
        assert_eq!(a.output(), b.output());
        let running = a.output();
        a.reset(1);
        let fresh = make_sim(1);
        assert_eq!(a.output(), fresh.output());
        assert_ne!(a.output(), running);
        let output = a.output();
        assert!(output.scene.spheres.iter().all(|s| s.center.is_finite()));
        assert!(
            output
                .scene
                .lines
                .iter()
                .all(|l| l.from.is_finite() && l.to.is_finite())
        );
        let panel = &output.panels[0].scene;
        assert!(panel.spheres.iter().all(|s| s.center.is_finite()));
        assert!(
            panel
                .lines
                .iter()
                .all(|l| l.from.is_finite() && l.to.is_finite())
        );
    }

    #[test]
    fn long_run_stays_finite() {
        let mut sim = make_sim(99);
        for _ in 0..5000 {
            sim.step(FIXED_DT);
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
        let panel = &output.panels[0].scene;
        assert!(panel.spheres.iter().all(|s| s.center.is_finite()));
        assert!(
            panel
                .lines
                .iter()
                .all(|l| l.from.is_finite() && l.to.is_finite())
        );
        let before = output.scene.clone();
        let panel_before = output.panels[0].scene.clone();
        sim.step(FIXED_DT);
        let after = sim.output();
        assert_ne!(after.scene, before);
        assert_ne!(after.panels[0].scene, panel_before);
    }
}
