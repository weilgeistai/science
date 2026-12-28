//! Space / astronomy simulations.

pub mod solar;

pub use solar::SolarModelsSim;

use crate::SimDescriptor;

/// Catalog entry for the heliocentric vs geocentric solar-system comparison.
pub fn descriptor() -> SimDescriptor {
    SimDescriptor {
        metadata: solar::METADATA,
        factory: || Box::new(SolarModelsSim::new()),
    }
}
