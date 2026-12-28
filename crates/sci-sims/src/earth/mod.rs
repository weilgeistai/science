//! Geography / Earth-science simulations.

pub mod delta;

pub use delta::DeltaSim;

use crate::SimDescriptor;

/// Catalog entry for the Yangtze alluvial delta simulation.
pub fn descriptor() -> SimDescriptor {
    SimDescriptor {
        metadata: delta::METADATA,
        factory: || Box::new(DeltaSim::new()),
    }
}
