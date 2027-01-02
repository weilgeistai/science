//! Inset close-up of the hydrogen atom simulation: the selected quantum
//! electron cloud magnified around the origin.
//!
//! Six transparent anchor spheres pin the framing cube so switching orbitals
//! (1s / 2s / 2p) never wobbles the inset camera. The inset always shows the
//! quantum cloud — it is the quantum side that is hard to read in the
//! side-by-side main scene.

use crate::atomic::HydrogenAtomSim;
use crate::atomic::cloud::push_cloud;
use crate::atomic::scene::{COLOR_LABEL, COLOR_PROTON, push_sampled_electron};
use sci_core::{InsetScene, Label, Rgba, Scene3D, Sphere, Vec3};

/// Inset title (pinned copy).
pub(crate) const INSET_TITLE: &str = "电子云特写 (electron cloud close-up)";
/// Inset caption (pinned copy).
pub(crate) const INSET_CAPTION: &str = "亮点越密 = 电子出现的概率 |ψ|² 越大；电子没有确定轨道";

/// Magnification of the cloud inside the inset.
pub(crate) const INSET_CLOUD_SCALE: f32 = 1.35;
/// Half edge of the transparent anchor cube; pins the inset framing. Large
/// enough to contain the scaled cloud plus the dynamic electron glow.
pub(crate) const INSET_ANCHOR_HALF: f32 = 7.2;
/// Schematic proton radius inside the inset.
const INSET_NUCLEUS_RADIUS: f32 = 0.40;
/// Transparent anchor sphere radius / colour.
const ANCHOR_RADIUS: f32 = 0.01;
const ANCHOR_COLOR: Rgba = Rgba::with_alpha(0, 0, 0, 0);
/// Orbital label size at the top of the inset.
const LABEL_SIZE: f32 = 12.0;

/// Transparent anchors: four xz corners + two y poles; together they pin the
/// bounding cube of half edge `half` regardless of the cloud inside.
fn push_anchors(scene: &mut Scene3D, half: f32) {
    for &x in &[-half, half] {
        for &z in &[-half, half] {
            scene.spheres.push(Sphere {
                center: Vec3::new(x, 0.0, z),
                radius: ANCHOR_RADIUS,
                color: ANCHOR_COLOR,
            });
        }
    }
    for &y in &[-half, half] {
        scene.spheres.push(Sphere {
            center: Vec3::new(0.0, y, 0.0),
            radius: ANCHOR_RADIUS,
            color: ANCHOR_COLOR,
        });
    }
}

/// Build the inset scene (pure function of the selected orbital).
pub(crate) fn build_inset(sim: &HydrogenAtomSim) -> InsetScene {
    let mut scene = Scene3D::default();
    push_anchors(&mut scene, INSET_ANCHOR_HALF);
    // Dynamic-electron mode hides the static probability cloud: the small
    // sampled electron (and its afterimages when fast) stands in for it.
    if !sim.sample_electron {
        push_cloud(
            &mut scene,
            Vec3::ZERO,
            sim.cloud_points(),
            INSET_CLOUD_SCALE,
        );
    }
    if let Some((local, envelope)) = sim.sampled_electron_visual() {
        push_sampled_electron(&mut scene, Vec3::ZERO, local, envelope, INSET_CLOUD_SCALE);
    }
    for (local, envelope) in sim.sample_afterimages() {
        push_sampled_electron(&mut scene, Vec3::ZERO, local, envelope, INSET_CLOUD_SCALE);
    }
    scene.spheres.push(Sphere {
        center: Vec3::ZERO,
        radius: INSET_NUCLEUS_RADIUS,
        color: COLOR_PROTON,
    });
    scene.labels.push(Label {
        at: Vec3::new(0.0, 0.0, INSET_ANCHOR_HALF + 0.5),
        text: sim.orbital.short_label(),
        color: COLOR_LABEL,
        size: LABEL_SIZE,
    });
    InsetScene {
        title: INSET_TITLE.to_owned(),
        caption: INSET_CAPTION.to_owned(),
        scene,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atomic::Orbital;
    use crate::atomic::cloud::{CLOUD_MAX_RADIUS, CLOUD_POINT_RADIUS, CLOUD_POINTS};
    use sci_core::Simulation;

    fn sim_of(orbital: Orbital) -> HydrogenAtomSim {
        let mut sim = HydrogenAtomSim::new();
        sim.reset(3);
        match orbital {
            Orbital::OneS => {}
            Orbital::TwoS => sim.trigger_action("orbital_2s").expect("2s"),
            Orbital::TwoP => sim.trigger_action("orbital_2p").expect("2p"),
        }
        sim
    }

    fn anchor_centers(scene: &Scene3D) -> Vec<Vec3> {
        scene
            .spheres
            .iter()
            .filter(|s| {
                s.color == Rgba::with_alpha(0, 0, 0, 0) && (s.radius - ANCHOR_RADIUS).abs() < 1e-6
            })
            .map(|s| s.center)
            .collect()
    }

    fn cloud_spheres(scene: &Scene3D) -> Vec<&Sphere> {
        scene
            .spheres
            .iter()
            .filter(|s| s.color != ANCHOR_COLOR && s.color != COLOR_PROTON)
            .collect()
    }

    /// Same bounds convention as `sci-viz::scene_bounds` (spheres + line ends).
    fn bounds(scene: &Scene3D) -> ([f32; 6], f32) {
        let mut min = Vec3::new(f32::INFINITY, f32::INFINITY, f32::INFINITY);
        let mut max = Vec3::new(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
        let mut extend = |point: Vec3, pad: f32| {
            min = Vec3::new(
                min.x.min(point.x - pad),
                min.y.min(point.y - pad),
                min.z.min(point.z - pad),
            );
            max = Vec3::new(
                max.x.max(point.x + pad),
                max.y.max(point.y + pad),
                max.z.max(point.z + pad),
            );
        };
        for sphere in &scene.spheres {
            extend(sphere.center, sphere.radius.max(0.0));
        }
        for line in &scene.lines {
            extend(line.from, 0.0);
            extend(line.to, 0.0);
        }
        let center = (min + max) * 0.5;
        let mut radius = 0.5_f32;
        for sphere in &scene.spheres {
            radius = radius.max((sphere.center - center).length() + sphere.radius.max(0.0));
        }
        for line in &scene.lines {
            for point in [line.from, line.to] {
                radius = radius.max((point - center).length());
            }
        }
        ([min.x, min.y, min.z, max.x, max.y, max.z], radius)
    }

    fn assert_scene_finite(scene: &Scene3D, context: &str) {
        for sphere in &scene.spheres {
            assert!(
                sphere.center.is_finite(),
                "{context}: 球心非有限 {:?}",
                sphere.center
            );
            assert!(
                sphere.radius.is_finite() && sphere.radius >= 0.0,
                "{context}: 球半径非有限 {}",
                sphere.radius
            );
        }
        for label in &scene.labels {
            assert!(
                label.at.is_finite(),
                "{context}: 标签锚点非有限 {:?}",
                label.at
            );
            assert!(label.size.is_finite() && label.size > 0.0);
        }
    }

    #[test]
    fn inset_always_shows_enlarged_cloud_with_pinned_copy() {
        for orbital in [Orbital::OneS, Orbital::TwoS, Orbital::TwoP] {
            let sim = sim_of(orbital);
            let inset = build_inset(&sim);
            assert_eq!(inset.title, INSET_TITLE);
            assert_eq!(inset.caption, INSET_CAPTION);
            assert_eq!(sim.output().inset, Some(inset.clone()));

            assert_eq!(inset.scene.spheres.len(), CLOUD_POINTS + 1 + 6);
            assert!(inset.scene.lines.is_empty());
            assert!(inset.scene.polygons.is_empty());
            assert_eq!(inset.scene.labels.len(), 1);
            let label = inset.scene.labels[0];
            assert_eq!(label.text, orbital.short_label());
            assert_eq!(label.at, Vec3::new(0.0, 0.0, INSET_ANCHOR_HALF + 0.5));
            assert_eq!(label.size, LABEL_SIZE);

            // Cloud is scaled 1.35× around the origin and stays inside anchors.
            let cloud = cloud_spheres(&inset.scene);
            assert_eq!(cloud.len(), CLOUD_POINTS);
            let max_reach = (CLOUD_MAX_RADIUS + CLOUD_POINT_RADIUS) * INSET_CLOUD_SCALE;
            assert!(
                max_reach <= INSET_ANCHOR_HALF + 1e-3,
                "cloud reach {max_reach} exceeds anchor {INSET_ANCHOR_HALF}"
            );
            for point in &cloud {
                assert!(
                    point.center.length() + point.radius <= INSET_ANCHOR_HALF + 1e-3,
                    "云点超出锚点 {:?}",
                    point.center
                );
                assert!((point.radius - CLOUD_POINT_RADIUS * INSET_CLOUD_SCALE).abs() < 1e-5);
                assert!(
                    (70..=170).contains(&point.color.a),
                    "cloud point alpha {}",
                    point.color.a
                );
            }
            // Proton at the origin
            let proton = inset
                .scene
                .spheres
                .iter()
                .find(|s| s.color == COLOR_PROTON)
                .expect("inset proton");
            assert_eq!(proton.center, Vec3::ZERO);
            assert!((proton.radius - INSET_NUCLEUS_RADIUS).abs() < 1e-6);

            // Six anchors: xz corners + y poles
            let anchors = anchor_centers(&inset.scene);
            assert_eq!(anchors.len(), 6);
            for &x in &[-INSET_ANCHOR_HALF, INSET_ANCHOR_HALF] {
                for &z in &[-INSET_ANCHOR_HALF, INSET_ANCHOR_HALF] {
                    assert!(
                        anchors
                            .iter()
                            .any(|a| (*a - Vec3::new(x, 0.0, z)).length() < 1e-5),
                        "缺少锚点 ({x}, 0, {z})"
                    );
                }
            }
            for &y in &[-INSET_ANCHOR_HALF, INSET_ANCHOR_HALF] {
                assert!(
                    anchors
                        .iter()
                        .any(|a| (*a - Vec3::new(0.0, y, 0.0)).length() < 1e-5),
                    "缺少锚点 (0, {y}, 0)"
                );
            }
            assert_scene_finite(&inset.scene, "inset");
        }
    }

    #[test]
    fn inset_shows_dynamic_electron_within_stable_anchors() {
        let mut sim = sim_of(Orbital::OneS);
        sim.trigger_action("sample_electron").expect("sampling on");
        // Advance into the hold window at the default 0.8/s rate.
        for _ in 0..8 {
            sim.step(0.05);
        }
        let inset = build_inset(&sim);
        // Dynamic-electron mode hides the 560-point cloud: 6 anchors + nucleus
        // + sampled core + glow.
        assert_eq!(inset.scene.spheres.len(), 6 + 1 + 2);
        let core = inset
            .scene
            .spheres
            .iter()
            .find(|s| s.color.r == 255 && s.color.g == 250 && s.color.b == 200)
            .expect("inset sampled core");
        let local = sim.sampled_cloud_point().expect("sampled point");
        let expected = local * INSET_CLOUD_SCALE;
        assert!((core.center - expected).length() < 1e-4);
        assert!(
            core.center.length() + core.radius <= INSET_ANCHOR_HALF + 1e-3,
            "dynamic electron must stay inside anchor cube: {:?}",
            core.center
        );
        assert_scene_finite(&inset.scene, "inset sampled electron");
        // Anchors keep the inset framing fixed even as the electron fades/moves.
        let reference = bounds(&inset.scene);
        for time in [0.0, 0.1, 0.4, 0.9, 1.2] {
            sim.sample_time = time;
            let current = build_inset(&sim);
            assert_eq!(bounds(&current.scene), reference, "t={time}");
            assert_scene_finite(&current.scene, "inset sampled fade");
        }
        // Sampling off removes the two dynamic-electron spheres again.
        sim.trigger_action("sample_electron").expect("sampling off");
        assert_eq!(build_inset(&sim).scene.spheres.len(), CLOUD_POINTS + 1 + 6);
    }

    #[test]
    fn fast_dynamic_electron_in_inset_stays_framed_with_many_dots() {
        let mut sim = sim_of(Orbital::OneS);
        sim.trigger_action("sample_electron").expect("sampling on");
        sim.param_set_mut()
            .set(
                crate::atomic::PARAM_APPEAR_RATE,
                crate::atomic::APPEAR_RATE_MAX,
            )
            .expect("max rate");
        for _ in 0..4 {
            sim.step(0.05);
        }
        let inset = build_inset(&sim);
        let cores: Vec<&Sphere> = inset
            .scene
            .spheres
            .iter()
            .filter(|s| s.color.r == 255 && s.color.g == 250 && s.color.b == 200)
            .collect();
        assert!(
            cores.len() > 5,
            "fast sampling leaves several afterimage dots in the inset: {}",
            cores.len()
        );
        for core in &cores {
            assert!(
                core.center.length() + core.radius <= INSET_ANCHOR_HALF + 1e-3,
                "dynamic electron dot must stay inside the anchor cube: {:?}",
                core.center
            );
        }
        assert_scene_finite(&inset.scene, "fast inset dynamic electron");
    }

    #[test]
    fn inset_framing_is_stable_across_orbitals_and_time() {
        let mut reference = None;
        for orbital in [Orbital::OneS, Orbital::TwoS, Orbital::TwoP] {
            let mut sim = sim_of(orbital);
            for time in [0.0, 0.4, 1.7, 3.3] {
                sim.time = time;
                let inset = build_inset(&sim);
                let current = bounds(&inset.scene);
                match reference {
                    None => reference = Some(current),
                    Some(expected) => {
                        assert_eq!(current, expected, "{orbital:?} t={time} 取景漂移");
                    }
                }
            }
        }
        let (min, max, radius) = {
            let ([a, b, c, d, e, f], r) = reference.expect("bounds");
            ([a, b, c], [d, e, f], r)
        };
        for axis in 0..3 {
            assert!((min[axis] + INSET_ANCHOR_HALF + ANCHOR_RADIUS).abs() < 1e-4);
            assert!((max[axis] - INSET_ANCHOR_HALF - ANCHOR_RADIUS).abs() < 1e-4);
        }
        assert!(radius.is_finite() && radius > INSET_ANCHOR_HALF);
    }

    #[test]
    fn switching_orbitals_changes_the_inset_cloud_and_label() {
        let one_s = build_inset(&sim_of(Orbital::OneS));
        let two_s = build_inset(&sim_of(Orbital::TwoS));
        let two_p = build_inset(&sim_of(Orbital::TwoP));
        assert_ne!(one_s.scene, two_s.scene);
        assert_ne!(one_s.scene, two_p.scene);
        assert_ne!(two_s.scene, two_p.scene);
        assert_eq!(one_s.scene.labels[0].text, "1s 基态 (ground state)");
        assert_eq!(two_s.scene.labels[0].text, "2s 激发态 (excited state)");
        assert_eq!(two_p.scene.labels[0].text, "2p 哑铃形 (p orbital)");
        // 2p lobes remain along z in the inset.
        let cloud = cloud_spheres(&two_p.scene);
        let max_z = cloud
            .iter()
            .map(|s| s.center.z.abs())
            .fold(0.0_f32, f32::max);
        assert!(max_z > 3.0, "inset 2p lobes along z: {max_z}");
        // Non-finite time does not change the inset (it has no time dependence).
        let mut sim = sim_of(Orbital::TwoP);
        sim.time = f64::NAN;
        assert_eq!(build_inset(&sim), two_p);
    }
}
