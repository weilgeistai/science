//! Plane mirror imaging: a candle in front of a vertical plane mirror forms an
//! upright, equal-sized virtual image behind the mirror. The virtual image is
//! the mirror reflection of the object across the mirror plane (`image
//! distance = object distance`), and the real reflected rays obey the law of
//! reflection (`incidence angle = reflection angle`).

use sci_core::{
    ActionSpec, CameraPreset, ParamSet, ParamSpec, Readout, Scene3D, SimError, SimMetadata,
    SimOutput, Simulation, Subject, Vec3,
};

use crate::SimDescriptor;

mod inset;
mod scene;

pub(crate) const METADATA: SimMetadata = SimMetadata {
    id: "plane_mirror",
    title: "平面镜成像 (Plane Mirror Imaging)",
    subject: Subject::Physics,
    branch: "光学 (Optics)",
    tags: &[
        "平面镜 (plane mirror)",
        "光的反射 (reflection)",
        "虚像 (virtual image)",
        "像距 = 物距 (image distance = object distance)",
    ],
    summary: "蜡烛发出的光射到竖直平面镜上，反射光线进入眼睛；反射光线的反向延长线在镜后相交，形成与蜡烛关于镜面对称的虚像——像与物大小相等、到镜面的距离相等（像距 = 物距），入射角等于反射角。",
    hint: "拖动「物距 (object distance)」滑块改变蜡烛到镜面的距离：物距变大，像距也跟着变大，像始终与物关于镜面对称；点「隐藏光路 / 显示光路」和「隐藏虚像 / 显示虚像」按钮切换显示内容。",
    note: "小知识：平面镜成像遵循光的反射定律——光射到镜面时，反射角等于入射角 (reflection angle = incidence angle)。物体上每一点发出的光经镜面反射后进入眼睛，人眼会沿着反射光线的反向延长线去“看”，这些反向延长线在镜后相交于一点，这一点就是该点的像。像与物到镜面的距离相等 (像距 = 物距)、大小相等、正立，像与物的连线垂直于镜面，所以像与物关于镜面对称。因为镜后并没有真实光线会聚，这个像叫虚像 (virtual image)，不能用光屏承接。教学简化：镜面是理想平面镜（不模拟玻璃厚度、透光与折射），光用直线段表示，虚像是反向延长线的交点、不能用光屏承接；像与物等大正立。",
    canvas_hint: "拖动「物距」滑块改变蜡烛到镜面的距离 · 点按钮切换显示光路 / 虚像 · Shift/右键拖拽旋转视角 · 滚轮缩放 · 双击复位",
};

pub(crate) const PARAM_DISTANCE: &str = "object_distance";
pub(crate) const DISTANCE_MIN: f64 = 2.0;
pub(crate) const DISTANCE_MAX: f64 = 7.0;
pub(crate) const DISTANCE_DEFAULT: f64 = 4.0;

const ACTION_TOGGLE_RAYS: &str = "toggle_rays";
const ACTION_TOGGLE_IMAGE: &str = "toggle_image";

const ACTION_RAYS_ON: ActionSpec = ActionSpec {
    id: ACTION_TOGGLE_RAYS,
    label: "隐藏光路 (hide rays)",
    description: "隐藏从蜡烛射向镜面再反射进眼睛的光路（保留虚像与对称距离标注）",
};
const ACTION_RAYS_OFF: ActionSpec = ActionSpec {
    id: ACTION_TOGGLE_RAYS,
    label: "显示光路 (show rays)",
    description: "显示从蜡烛射向镜面再反射进眼睛的光路、法线与角度弧",
};
const ACTION_IMAGE_ON: ActionSpec = ActionSpec {
    id: ACTION_TOGGLE_IMAGE,
    label: "隐藏虚像 (hide virtual image)",
    description: "隐藏镜后的半透明虚像（保留光路与对称距离标注）",
};
const ACTION_IMAGE_OFF: ActionSpec = ActionSpec {
    id: ACTION_TOGGLE_IMAGE,
    label: "显示虚像 (show virtual image)",
    description: "显示镜后的半透明虚像",
};

const ACTIONS_BOTH_ON: [ActionSpec; 2] = [ACTION_RAYS_ON, ACTION_IMAGE_ON];
const ACTIONS_RAYS_ONLY: [ActionSpec; 2] = [ACTION_RAYS_ON, ACTION_IMAGE_OFF];
const ACTIONS_IMAGE_ONLY: [ActionSpec; 2] = [ACTION_RAYS_OFF, ACTION_IMAGE_ON];
const ACTIONS_BOTH_OFF: [ActionSpec; 2] = [ACTION_RAYS_OFF, ACTION_IMAGE_OFF];

/// Eye position in the xz plane (left of the candle for every slider value).
pub(crate) const EYE_X: f64 = -8.0;
pub(crate) const EYE_Z: f64 = 4.5;
/// Height of the flame-tip object point used for the main ray and the angles.
pub(crate) const FLAME_TIP_Z: f64 = 3.0;
/// Height of the candle-bottom object point used for the second ray.
pub(crate) const CANDLE_BOTTOM_Z: f64 = 0.5;
/// Vertical mirror plane at x = 0: y in [-4, 4], z in [0, 8].
pub(crate) const MIRROR_HALF_DEPTH: f64 = 4.0;
pub(crate) const MIRROR_HEIGHT: f64 = 8.0;

/// One traced ray pair: object point O, virtual image point I, mirror hit H
/// and the incidence / reflection angles at H (degrees).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RayPair {
    /// Object point `(x, z)` in front of the mirror.
    pub(crate) object: (f64, f64),
    /// Virtual image point `(x, z)` behind the mirror.
    pub(crate) image: (f64, f64),
    /// Reflection point `H` on the mirror plane `x = 0`.
    pub(crate) hit: (f64, f64),
    /// Angle between the incident ray and the mirror normal (degrees).
    pub(crate) incidence_deg: f64,
    /// Angle between the reflected ray and the mirror normal (degrees).
    pub(crate) reflection_deg: f64,
}

/// Complete geometry for one object distance: the flame-tip and candle-bottom
/// ray pairs plus the normalised distance.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct MirrorGeometry {
    /// Effective object distance, clamped into the slider range.
    pub(crate) distance: f64,
    /// Ray pair for the flame tip `O_top = (-d, 3.0)`.
    pub(crate) top: RayPair,
    /// Ray pair for the candle bottom `O_bot = (-d, 0.5)`.
    pub(crate) base: RayPair,
}

/// Clamps a raw distance into the slider range; non-finite values fall back to
/// the default.
pub(crate) fn normalise_distance(value: f64) -> f64 {
    if value.is_finite() {
        value.clamp(DISTANCE_MIN, DISTANCE_MAX)
    } else {
        DISTANCE_DEFAULT
    }
}

/// Traces the ray pair for one object height `z_object` at distance `d`.
///
/// The virtual image is the mirror reflection `I = (+d, z_object)`; the
/// reflection point `H` is the intersection of the line `I -> E` with the
/// mirror plane `x = 0`, at parameter `t = d / (8 + d)` from `I`:
/// `H = (0, z_I + t * (4.5 - z_I))`.
fn ray_pair(d: f64, z_object: f64) -> RayPair {
    let eye_distance = EYE_X.abs();
    let t = d / (eye_distance + d);
    let hit_z = z_object + t * (EYE_Z - z_object);
    let hit = (0.0, hit_z);
    let object = (-d, z_object);
    let image = (d, z_object);
    let incident_len = (object.0 - hit.0).hypot(object.1 - hit.1);
    let reflected_len = (EYE_X - hit.0).hypot(EYE_Z - hit.1);
    let incidence_deg = (d / incident_len).clamp(-1.0, 1.0).acos().to_degrees();
    let reflection_deg = (eye_distance / reflected_len)
        .clamp(-1.0, 1.0)
        .acos()
        .to_degrees();
    RayPair {
        object,
        image,
        hit,
        incidence_deg,
        reflection_deg,
    }
}

/// Analytic geometry for object distance `distance`.
pub(crate) fn geometry(distance: f64) -> MirrorGeometry {
    let distance = normalise_distance(distance);
    MirrorGeometry {
        distance,
        top: ray_pair(distance, FLAME_TIP_Z),
        base: ray_pair(distance, CANDLE_BOTTOM_Z),
    }
}

fn readouts(geo: &MirrorGeometry) -> Vec<Readout> {
    let d = geo.distance;
    vec![
        Readout {
            label: "物距 (object distance)".to_owned(),
            value: format!("{d:.1} 格"),
        },
        Readout {
            label: "像距 (image distance)".to_owned(),
            value: format!("{d:.1} 格（像距 = 物距）"),
        },
        Readout {
            label: "像的特点 (image)".to_owned(),
            value: "正立、等大、虚像（像与物关于镜面对称）".to_owned(),
        },
        Readout {
            label: "反射定律 (law of reflection)".to_owned(),
            value: format!(
                "入射角 θᵢ = {:.1}° = 反射角 θᵣ = {:.1}°",
                geo.top.incidence_deg, geo.top.reflection_deg
            ),
        },
        Readout {
            label: "虚像 (virtual image)".to_owned(),
            value: "虚像由反射光线的反向延长线（虚线）相交而成，不能用光屏承接".to_owned(),
        },
    ]
}

/// The plane mirror imaging simulation.
pub struct PlaneMirrorSim {
    params: ParamSet,
    time: f64,
    show_rays: bool,
    show_image: bool,
}

impl Default for PlaneMirrorSim {
    fn default() -> Self {
        Self::new()
    }
}

impl PlaneMirrorSim {
    /// Creates the simulation with the default object distance and both the
    /// light path and the virtual image visible.
    pub fn new() -> Self {
        let params = ParamSet::new(vec![ParamSpec {
            id: PARAM_DISTANCE,
            label: "物距 (object distance)",
            description: "蜡烛到平面镜的距离 d：像到镜面的距离（像距）始终等于物距 d",
            min: DISTANCE_MIN,
            max: DISTANCE_MAX,
            default: DISTANCE_DEFAULT,
            step: 0.5,
            unit: "格",
        }])
        .unwrap_or_default();
        let mut sim = Self {
            params,
            time: 0.0,
            show_rays: true,
            show_image: true,
        };
        sim.reset(0);
        sim
    }

    /// Current object distance, clamped into the slider range.
    pub(crate) fn distance(&self) -> f64 {
        self.params
            .get(PARAM_DISTANCE)
            .map(normalise_distance)
            .unwrap_or(DISTANCE_DEFAULT)
    }

    /// Whether the real light path (rays, normal, angles) is visible.
    pub(crate) fn show_rays(&self) -> bool {
        self.show_rays
    }

    /// Whether the translucent virtual image is visible.
    pub(crate) fn show_image(&self) -> bool {
        self.show_image
    }
}

impl Simulation for PlaneMirrorSim {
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
        self.show_rays = true;
        self.show_image = true;
        let _ = self.params.set(PARAM_DISTANCE, DISTANCE_DEFAULT);
    }

    fn step(&mut self, dt: f64) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        self.time += dt.min(0.05);
    }

    fn output(&self) -> SimOutput {
        let geo = geometry(self.distance());
        let mut scene = Scene3D::default();
        scene::add_scene(self, &mut scene);
        SimOutput {
            scene,
            inset: Some(inset::build_inset(geo.distance)),
            chart: None,
            histogram: None,
            panels: Vec::new(),
            readouts: readouts(&geo),
        }
    }

    fn actions(&self) -> &[ActionSpec] {
        match (self.show_rays, self.show_image) {
            (true, true) => &ACTIONS_BOTH_ON,
            (true, false) => &ACTIONS_RAYS_ONLY,
            (false, true) => &ACTIONS_IMAGE_ONLY,
            (false, false) => &ACTIONS_BOTH_OFF,
        }
    }

    fn trigger_action(&mut self, id: &str) -> Result<(), SimError> {
        match id {
            ACTION_TOGGLE_RAYS => {
                self.show_rays = !self.show_rays;
                Ok(())
            }
            ACTION_TOGGLE_IMAGE => {
                self.show_image = !self.show_image;
                Ok(())
            }
            _ => Err(SimError::UnknownAction(id.to_owned())),
        }
    }

    fn active_actions(&self) -> Vec<&'static str> {
        let mut active = Vec::new();
        if self.show_rays {
            active.push(ACTION_TOGGLE_RAYS);
        }
        if self.show_image {
            active.push(ACTION_TOGGLE_IMAGE);
        }
        active
    }

    fn initial_view(&self) -> Option<CameraPreset> {
        Some(CameraPreset {
            yaw: 0.0,
            pitch: 0.2,
            distance: 42.0,
            target: Vec3::new(0.0, 0.0, 3.0),
        })
    }
}

/// Catalog entry for the plane mirror simulation.
pub fn descriptor() -> SimDescriptor {
    SimDescriptor {
        metadata: METADATA,
        factory: || Box::new(PlaneMirrorSim::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sci_core::Simulation;

    /// Value of the readout whose label contains the given text.
    fn readout(sim: &PlaneMirrorSim, part: &str) -> String {
        sim.output()
            .readouts
            .iter()
            .find(|r| r.label.contains(part))
            .map(|r| r.value.clone())
            .unwrap_or_default()
    }

    #[test]
    fn metadata_and_descriptor_match_the_spec() {
        let sim = PlaneMirrorSim::new();
        let meta = sim.metadata();
        assert_eq!(meta, METADATA);
        assert_eq!(meta.id, "plane_mirror");
        assert_eq!(meta.title, "平面镜成像 (Plane Mirror Imaging)");
        assert_eq!(meta.subject, Subject::Physics);
        assert_eq!(meta.branch, "光学 (Optics)");
        assert_eq!(
            meta.tags,
            &[
                "平面镜 (plane mirror)",
                "光的反射 (reflection)",
                "虚像 (virtual image)",
                "像距 = 物距 (image distance = object distance)",
            ]
        );
        assert!(meta.summary.contains("虚像"));
        assert!(meta.summary.contains("像距 = 物距"));
        assert!(meta.summary.contains("入射角等于反射角"));
        assert!(meta.hint.contains("物距"));
        assert!(meta.hint.contains("隐藏光路"));
        assert!(meta.hint.contains("隐藏虚像"));
        assert!(meta.note.contains("教学简化"));
        assert!(meta.note.contains("理想平面镜"));
        assert!(meta.note.contains("玻璃厚度"));
        assert!(meta.note.contains("反向延长线"));
        assert!(meta.note.contains("光屏承接"));
        assert!(meta.note.contains("等大正立"));
        assert!(meta.canvas_hint.contains("物距"));
        let descriptor = descriptor();
        assert_eq!(descriptor.metadata.id, "plane_mirror");
        assert_eq!((descriptor.factory)().metadata(), METADATA);
    }

    #[test]
    fn initial_view_and_output_shape_match_the_spec() {
        let sim = PlaneMirrorSim::new();
        let preset = sim.initial_view().expect("preset");
        assert_eq!(
            preset,
            CameraPreset {
                yaw: 0.0,
                pitch: 0.2,
                distance: 42.0,
                target: Vec3::new(0.0, 0.0, 3.0),
            }
        );
        let out = sim.output();
        assert_eq!(out.readouts.len(), 5);
        assert!(out.inset.is_some());
        assert!(out.chart.is_none());
        assert!(out.histogram.is_none());
        assert!(out.panels.is_empty());
        assert!(!out.scene.polygons.is_empty());
        assert!(!out.scene.unlit_polygons.is_empty());
        assert!(!out.scene.lines.is_empty());
        assert!(!out.scene.labels.is_empty());
        assert!(!out.scene.spheres.is_empty());
        assert!(!out.scene.shadows.is_empty());
    }

    #[test]
    fn default_readouts_match_the_spec() {
        let sim = PlaneMirrorSim::new();
        let out = sim.output();
        let labels: Vec<&str> = out.readouts.iter().map(|r| r.label.as_str()).collect();
        assert_eq!(
            labels,
            vec![
                "物距 (object distance)",
                "像距 (image distance)",
                "像的特点 (image)",
                "反射定律 (law of reflection)",
                "虚像 (virtual image)",
            ]
        );
        let values: Vec<&str> = out.readouts.iter().map(|r| r.value.as_str()).collect();
        assert_eq!(
            values,
            vec![
                "4.0 格",
                "4.0 格（像距 = 物距）",
                "正立、等大、虚像（像与物关于镜面对称）",
                "入射角 θᵢ = 7.1° = 反射角 θᵣ = 7.1°",
                "虚像由反射光线的反向延长线（虚线）相交而成，不能用光屏承接",
            ]
        );
    }

    #[test]
    fn param_spec_matches_the_spec() {
        let mut sim = PlaneMirrorSim::new();
        let specs = sim.param_set().specs();
        assert_eq!(specs.len(), 1);
        let spec = &specs[0];
        assert_eq!(spec.id, "object_distance");
        assert_eq!(spec.label, "物距 (object distance)");
        assert_eq!(spec.min, 2.0);
        assert_eq!(spec.max, 7.0);
        assert_eq!(spec.default, 4.0);
        assert_eq!(spec.step, 0.5);
        assert_eq!(spec.unit, "格");
        assert_eq!(sim.param_set().get(PARAM_DISTANCE), Some(4.0));
        assert_eq!(sim.distance(), 4.0);

        // ParamSet clamps out-of-range writes into [2.0, 7.0] and rejects NaN.
        assert_eq!(sim.param_set_mut().set(PARAM_DISTANCE, 100.0).unwrap(), 7.0);
        assert_eq!(sim.param_set().get(PARAM_DISTANCE), Some(7.0));
        assert_eq!(readout(&sim, "物距"), "7.0 格");
        assert_eq!(sim.param_set_mut().set(PARAM_DISTANCE, 0.5).unwrap(), 2.0);
        assert_eq!(sim.param_set().get(PARAM_DISTANCE), Some(2.0));
        assert_eq!(readout(&sim, "物距"), "2.0 格");
        assert!(sim.param_set_mut().set(PARAM_DISTANCE, f64::NAN).is_err());
        assert_eq!(sim.param_set().get(PARAM_DISTANCE), Some(2.0));
    }

    #[test]
    fn slider_distances_keep_image_distance_equal_to_object_distance() {
        let mut sim = PlaneMirrorSim::new();
        let mut steps = 0;
        let mut d = DISTANCE_MIN;
        while d <= DISTANCE_MAX + 1e-9 {
            sim.param_set_mut().set(PARAM_DISTANCE, d).unwrap();
            let geo = geometry(sim.distance());
            assert!((geo.distance - d).abs() < 1e-12);
            for pair in [&geo.top, &geo.base] {
                assert!((pair.object.0 + d).abs() < 1e-12);
                assert!(
                    (pair.image.0 - d).abs() < 1e-12,
                    "image distance must equal object distance at d={d}"
                );
                assert!(
                    (pair.image.0 + pair.object.0).abs() < 1e-12,
                    "image must be the mirror reflection of the object at d={d}"
                );
                assert!((pair.image.1 - pair.object.1).abs() < 1e-12);
            }
            assert!((geo.top.object.1 - FLAME_TIP_Z).abs() < 1e-12);
            assert!((geo.base.object.1 - CANDLE_BOTTOM_Z).abs() < 1e-12);
            assert_eq!(readout(&sim, "物距"), format!("{d:.1} 格"));
            assert_eq!(readout(&sim, "像距"), format!("{d:.1} 格（像距 = 物距）"));
            steps += 1;
            d += 0.5;
        }
        assert_eq!(steps, 11, "slider covers 2.0..=7.0 in 0.5 steps");
    }

    #[test]
    fn hit_points_lie_on_mirror_plane_within_bounds() {
        for step in 0..=10 {
            let d = DISTANCE_MIN + 0.5 * step as f64;
            let geo = geometry(d);
            let t = d / (8.0 + d);
            for pair in [&geo.top, &geo.base] {
                assert_eq!(pair.hit.0, 0.0, "hit point must lie on mirror plane x = 0");
                assert!(
                    (0.0..=8.0).contains(&pair.hit.1),
                    "hit z {} outside the mirror at d={d}",
                    pair.hit.1
                );
                // H is the intersection of I -> E with x = 0.
                let expected_z = pair.image.1 + t * (EYE_Z - pair.image.1);
                let expected_x = pair.image.0 + t * (EYE_X - pair.image.0);
                assert!(expected_x.abs() < 1e-12);
                assert!((pair.hit.1 - expected_z).abs() < 1e-12);
                // H lies between O and E in the path (x = -d -> 0 -> -8).
                assert!(pair.object.0 < pair.hit.0 && pair.hit.0 > EYE_X);
            }
        }
    }

    #[test]
    fn reflection_law_holds_for_every_distance() {
        for step in 0..=10 {
            let d = DISTANCE_MIN + 0.5 * step as f64;
            let geo = geometry(d);
            for pair in [&geo.top, &geo.base] {
                let inc_len = (pair.object.0 - pair.hit.0).hypot(pair.object.1 - pair.hit.1);
                let ref_len = (EYE_X - pair.hit.0).hypot(EYE_Z - pair.hit.1);
                let expected_i = (d / inc_len).acos().to_degrees();
                let expected_r = (EYE_X.abs() / ref_len).acos().to_degrees();
                assert!((pair.incidence_deg - expected_i).abs() < 1e-9);
                assert!((pair.reflection_deg - expected_r).abs() < 1e-9);
                assert!(
                    (pair.incidence_deg - pair.reflection_deg).abs() < 1e-9,
                    "theta_i must equal theta_r at d={d}"
                );
                assert!(pair.incidence_deg > 0.0 && pair.incidence_deg < 90.0);
            }
        }
    }

    #[test]
    fn angles_shrink_as_object_moves_farther_away() {
        let mut prev_top = f64::INFINITY;
        let mut prev_base = f64::INFINITY;
        for step in 0..=10 {
            let d = DISTANCE_MIN + 0.5 * step as f64;
            let geo = geometry(d);
            assert!(
                geo.top.incidence_deg < prev_top,
                "top angle must decrease as d grows (d={d})"
            );
            assert!(
                geo.base.incidence_deg < prev_base,
                "base angle must decrease as d grows (d={d})"
            );
            assert!((geo.top.incidence_deg - geo.top.reflection_deg).abs() < 1e-9);
            prev_top = geo.top.incidence_deg;
            prev_base = geo.base.incidence_deg;
        }
        assert!((geometry(2.0).top.incidence_deg - 8.53).abs() < 0.02);
        assert!((geometry(7.0).top.incidence_deg - 5.71).abs() < 0.02);
        assert!((geometry(2.0).base.incidence_deg - 21.80).abs() < 0.02);
        assert!((geometry(7.0).base.incidence_deg - 14.93).abs() < 0.02);

        let mut sim = PlaneMirrorSim::new();
        sim.param_set_mut().set(PARAM_DISTANCE, 2.0).unwrap();
        assert_eq!(
            readout(&sim, "反射定律"),
            "入射角 θᵢ = 8.5° = 反射角 θᵣ = 8.5°"
        );
        sim.param_set_mut().set(PARAM_DISTANCE, 7.0).unwrap();
        assert_eq!(
            readout(&sim, "反射定律"),
            "入射角 θᵢ = 5.7° = 反射角 θᵣ = 5.7°"
        );
    }

    #[test]
    fn reflected_direction_is_the_mirror_of_the_incident_direction() {
        for step in 0..=10 {
            let d = DISTANCE_MIN + 0.5 * step as f64;
            let geo = geometry(d);
            for pair in [&geo.top, &geo.base] {
                let ix = pair.hit.0 - pair.object.0;
                let iz = pair.hit.1 - pair.object.1;
                let rx = EYE_X - pair.hit.0;
                let rz = EYE_Z - pair.hit.1;
                let il = ix.hypot(iz);
                let rl = rx.hypot(rz);
                let (iux, iuz) = (ix / il, iz / il);
                let (rux, ruz) = (rx / rl, rz / rl);
                // Reflection across the horizontal normal flips x and keeps z.
                let cross = (-iux) * ruz - iuz * rux;
                assert!(cross.abs() < 1e-9, "direction mismatch at d={d}");
                assert!(
                    (-iux) * rux + iuz * ruz > 0.999999,
                    "reflected ray must follow the mirrored incident direction"
                );
                let incidence_from_dir = iux.clamp(-1.0, 1.0).acos().to_degrees();
                let reflection_from_dir = (-rux).clamp(-1.0, 1.0).acos().to_degrees();
                assert!((incidence_from_dir - pair.incidence_deg).abs() < 1e-9);
                assert!((reflection_from_dir - pair.reflection_deg).abs() < 1e-9);
                assert!((incidence_from_dir - reflection_from_dir).abs() < 1e-9);
                // Incident travels right/up, reflected travels left/up.
                assert!(iux > 0.0 && iuz > 0.0);
                assert!(rux < 0.0 && ruz > 0.0);
            }
        }
    }

    #[test]
    fn toggles_update_labels_active_actions_and_unknown_actions_fail() {
        let mut sim = PlaneMirrorSim::new();
        assert!(sim.show_rays() && sim.show_image());
        assert_eq!(sim.actions().len(), 2);
        assert_eq!(sim.actions()[0].id, "toggle_rays");
        assert_eq!(sim.actions()[0].label, "隐藏光路 (hide rays)");
        assert_eq!(sim.actions()[1].id, "toggle_image");
        assert_eq!(sim.actions()[1].label, "隐藏虚像 (hide virtual image)");
        assert!(!sim.actions()[0].description.is_empty());
        assert!(!sim.actions()[1].description.is_empty());
        assert_eq!(sim.active_actions(), vec!["toggle_rays", "toggle_image"]);

        sim.trigger_action("toggle_rays").unwrap();
        assert!(!sim.show_rays() && sim.show_image());
        assert_eq!(sim.actions()[0].label, "显示光路 (show rays)");
        assert_eq!(sim.actions()[1].label, "隐藏虚像 (hide virtual image)");
        assert_eq!(sim.active_actions(), vec!["toggle_image"]);

        sim.trigger_action("toggle_image").unwrap();
        assert!(!sim.show_rays() && !sim.show_image());
        assert_eq!(sim.actions()[0].label, "显示光路 (show rays)");
        assert_eq!(sim.actions()[1].label, "显示虚像 (show virtual image)");
        assert!(sim.active_actions().is_empty());

        sim.trigger_action("toggle_rays").unwrap();
        assert_eq!(sim.active_actions(), vec!["toggle_rays"]);
        assert_eq!(sim.actions()[0].label, "隐藏光路 (hide rays)");
        assert_eq!(sim.actions()[1].label, "显示虚像 (show virtual image)");

        sim.trigger_action("toggle_image").unwrap();
        assert_eq!(sim.active_actions(), vec!["toggle_rays", "toggle_image"]);
        assert_eq!(sim.actions()[0].label, "隐藏光路 (hide rays)");
        assert_eq!(sim.actions()[1].label, "隐藏虚像 (hide virtual image)");
        assert!(matches!(
            sim.trigger_action("spin"),
            Err(SimError::UnknownAction(_))
        ));
    }

    #[test]
    fn reset_restores_defaults_and_invalid_dt_is_ignored() {
        let mut sim = PlaneMirrorSim::new();
        sim.param_set_mut().set(PARAM_DISTANCE, 6.5).unwrap();
        sim.trigger_action("toggle_rays").unwrap();
        sim.trigger_action("toggle_image").unwrap();
        sim.step(0.02);
        sim.step(0.04);
        assert!((sim.time - 0.06).abs() < 1e-12);
        sim.step(f64::NAN);
        sim.step(f64::INFINITY);
        sim.step(f64::NEG_INFINITY);
        sim.step(0.0);
        sim.step(-1.0);
        assert!((sim.time - 0.06).abs() < 1e-12, "invalid dt ignored");
        sim.step(1e9);
        assert!((sim.time - 0.11).abs() < 1e-12, "dt clamped to 0.05 s");

        sim.reset(7);
        assert_eq!(sim.time, 0.0);
        assert_eq!(sim.param_set().get(PARAM_DISTANCE), Some(4.0));
        assert_eq!(sim.distance(), 4.0);
        assert!(sim.show_rays() && sim.show_image());
        assert_eq!(sim.active_actions(), vec!["toggle_rays", "toggle_image"]);
        assert_eq!(sim.actions()[0].label, "隐藏光路 (hide rays)");
        assert_eq!(sim.actions()[1].label, "隐藏虚像 (hide virtual image)");
        let first = sim.output();
        let second = sim.output();
        assert_eq!(first, second, "output is deterministic");
        sim.step(0.01);
        assert!((sim.time - 0.01).abs() < 1e-12);
        assert_eq!(first.readouts, sim.output().readouts);
    }

    #[test]
    fn geometry_is_finite_and_clamps_or_falls_back_for_bad_distances() {
        let nan = geometry(f64::NAN);
        assert_eq!(nan.distance, DISTANCE_DEFAULT);
        let inf = geometry(f64::INFINITY);
        assert_eq!(inf.distance, DISTANCE_DEFAULT);
        let high = geometry(99.0);
        assert_eq!(high.distance, DISTANCE_MAX);
        let low = geometry(-3.0);
        assert_eq!(low.distance, DISTANCE_MIN);
        for geo in [nan, inf, high, low] {
            for pair in [&geo.top, &geo.base] {
                assert!(pair.object.0.is_finite() && pair.object.1.is_finite());
                assert!(pair.image.0.is_finite() && pair.image.1.is_finite());
                assert!(pair.hit.0.is_finite() && pair.hit.1.is_finite());
                assert!(pair.incidence_deg.is_finite() && pair.reflection_deg.is_finite());
                assert!((pair.incidence_deg - pair.reflection_deg).abs() < 1e-9);
                assert!((0.0..=MIRROR_HEIGHT).contains(&pair.hit.1));
            }
        }
    }
}
