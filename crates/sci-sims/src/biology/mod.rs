//! Biology simulations.

pub mod bacteria;
pub mod basepair;
pub mod dnacut;
pub mod mitosis;
pub mod replication;
pub mod whalefall;

pub use bacteria::BacteriaSim;
pub use basepair::BasePairSim;
pub use dnacut::DnaCutSim;
pub use mitosis::MitosisSim;
pub use whalefall::WhaleFallSim;

use crate::SimDescriptor;

/// Catalog entry for the bacteria structure & antibiotic mechanisms simulation.
pub fn descriptor() -> SimDescriptor {
    SimDescriptor {
        metadata: bacteria::METADATA,
        factory: || Box::new(BacteriaSim::new()),
    }
}

/// Catalog entry for the mitosis simulation.
pub fn mitosis_descriptor() -> SimDescriptor {
    SimDescriptor {
        metadata: mitosis::METADATA,
        factory: || Box::new(MitosisSim::new()),
    }
}

/// Catalog entry for the whale-fall diagram simulation.
pub fn whalefall_descriptor() -> SimDescriptor {
    SimDescriptor {
        metadata: whalefall::METADATA,
        factory: || Box::new(WhaleFallSim::new()),
    }
}

/// Catalog entry for the DNA base pairing simulation.
pub fn basepair_descriptor() -> SimDescriptor {
    SimDescriptor {
        metadata: basepair::METADATA,
        factory: || Box::new(BasePairSim::new()),
    }
}

/// Catalog entry for the DNA-cutting morning glory simulation.
pub fn dnacut_descriptor() -> SimDescriptor {
    SimDescriptor {
        metadata: dnacut::METADATA,
        factory: || Box::new(DnaCutSim::new()),
    }
}
