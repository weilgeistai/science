//! Close-up inset for the CO₂ balloon lift: the same molecular reaction
//! close-up as the CO₂ balloon — baking soda (NaHCO₃) and citric acid
//! (C₆H₈O₇) swapping an acidic H⁺ to make CO₂.

use sci_core::InsetScene;

use crate::reaction::molecules::{
    INSET_CAPTION_REACTION, INSET_CAPTION_SODA, INSET_TITLE, build_inset_scene,
};

/// Builds the soda + citric-acid molecular close-up inset.
pub(crate) fn build_inset(time: f64, acid_present: bool) -> InsetScene {
    InsetScene {
        title: INSET_TITLE.to_owned(),
        caption: if acid_present {
            INSET_CAPTION_REACTION
        } else {
            INSET_CAPTION_SODA
        }
        .to_owned(),
        scene: build_inset_scene(time, acid_present),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sci_core::Simulation;

    use crate::lift::LiftSim;

    #[test]
    fn inset_shows_soda_and_citric_acid_molecule_closeup() {
        // Before pouring the acid: only baking soda is shown.
        let soda = build_inset(0.3, false);
        assert_eq!(soda.title, "分子特写 (molecular close-up)");
        assert_eq!(soda.caption, "小苏打 NaHCO₃：紫 Na 灰 C 红 O 白 H");
        assert!(!soda.scene.spheres.is_empty());
        // After pouring: the H⁺ transfer / CO₂ cycle caption and reactive mix.
        let reacting = build_inset(1.0, true);
        assert_eq!(reacting.title, "分子特写 (molecular close-up)");
        assert_eq!(reacting.caption, "H⁺ 转移 · C 与 2 个 O 变成 CO₂（循环）");
        assert!(!reacting.scene.spheres.is_empty());
        assert_ne!(soda.scene, reacting.scene);
        // Deterministic for the same time; the loop advances with time.
        assert_eq!(reacting, build_inset(1.0, true));
        assert_ne!(reacting.scene, build_inset(3.0, true).scene);

        // The simulation's output uses this inset and switches caption on pour.
        let mut sim = LiftSim::new();
        assert_eq!(
            sim.output().inset.expect("inset").caption,
            "小苏打 NaHCO₃：紫 Na 灰 C 红 O 白 H"
        );
        sim.trigger_action("add_soda").unwrap();
        sim.trigger_action("pour_acid").unwrap();
        let inset = sim.output().inset.expect("inset");
        assert_eq!(inset.caption, "H⁺ 转移 · C 与 2 个 O 变成 CO₂（循环）");
        assert!(inset.scene.spheres.iter().all(|s| s.center.is_finite()));
        assert!(
            inset
                .scene
                .lines
                .iter()
                .all(|l| l.from.is_finite() && l.to.is_finite())
        );
    }
}
