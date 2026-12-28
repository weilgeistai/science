//! Water phase-change simulation: 200 water molecules in a beaker (3D).
//!
//! See `docs/superpowers/specs/2026-12-19-science-platform-design.md` §8 for
//! the scientific model and its documented simplifications.

pub mod lattice;
pub mod sim;
pub mod thermo;

use crate::SimDescriptor;
pub use sim::WaterSim;

/// Catalog entry for the water simulation.
pub fn descriptor() -> SimDescriptor {
    SimDescriptor {
        metadata: sim::METADATA,
        factory: || Box::new(WaterSim::new()),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn catalog_exposes_water_among_other_simulations() {
        let catalog = crate::catalog();
        assert!(catalog.len() >= 2);
        let water = catalog
            .iter()
            .find(|descriptor| descriptor.metadata.id == "water")
            .expect("water in catalog");
        assert_eq!(water.metadata.subject, sci_core::Subject::Physics);
        let sim = (water.factory)();
        assert_eq!(sim.metadata(), water.metadata);
    }
}
