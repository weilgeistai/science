//! AC vs DC: comparing how alternating current and direct current light a lamp.

pub mod compare;
pub mod sim;
pub mod transformer;

pub use compare::SeriesParallelSim;
pub use sim::CircuitsSim;
pub use transformer::TransformerSim;

use crate::SimDescriptor;

/// Catalog entry for the AC/DC circuits simulation.
pub fn descriptor() -> SimDescriptor {
    SimDescriptor {
        metadata: sim::METADATA,
        factory: || Box::new(CircuitsSim::new()),
    }
}

/// Catalog entry for the series vs parallel circuits simulation.
pub fn compare_descriptor() -> SimDescriptor {
    SimDescriptor {
        metadata: compare::METADATA,
        factory: || Box::new(SeriesParallelSim::new()),
    }
}

/// Catalog entry for the transformer and high-voltage transmission simulation.
pub fn transformer_descriptor() -> SimDescriptor {
    SimDescriptor {
        metadata: transformer::METADATA,
        factory: || Box::new(TransformerSim::new()),
    }
}
