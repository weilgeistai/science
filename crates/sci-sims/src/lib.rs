//! Concrete science simulations.
//!
//! Simulations depend only on `sci-core` and never on any UI crate.

#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented
    )
)]

pub mod acoustics;
pub mod atomic;
pub mod biology;
pub mod car_drivetrain;
pub mod cart;
pub mod circuits;
pub mod combustion_engine;
pub mod earth;
pub mod electrostatics;
pub mod fire;
pub mod flow;
pub mod geometry;
mod glass;
pub mod heart_circulation;
pub mod lever_pulley;
pub mod lift;
pub mod magnet_field;
pub mod metals;
pub mod mixtures;
pub mod optics;
pub mod plane_mirror;
pub mod prism;
pub mod reaction;
pub mod space;
pub mod tone_vs_noise;
pub mod water;
pub mod water_filter;
pub mod water_molecule;

use sci_core::{SimMetadata, Simulation};

/// Catalog entry: display metadata plus a factory creating a fresh instance.
///
/// The metadata here is the same constant returned by [`Simulation::metadata`],
/// so the main menu can show a card without instantiating the simulation.
#[derive(Clone)]
pub struct SimDescriptor {
    /// Static display metadata.
    pub metadata: SimMetadata,
    /// Factory creating a fresh instance.
    pub factory: fn() -> Box<dyn Simulation>,
}

/// All available simulations, in catalog order.
pub fn catalog() -> Vec<SimDescriptor> {
    vec![
        water::descriptor(),
        fire::descriptor(),
        combustion_engine::descriptor(),
        mixtures::descriptor(),
        reaction::descriptor(),
        metals::descriptor(),
        cart::descriptor(),
        lift::descriptor(),
        water_filter::descriptor(),
        water_molecule::descriptor(),
        circuits::descriptor(),
        circuits::compare_descriptor(),
        circuits::transformer_descriptor(),
        electrostatics::descriptor(),
        flow::descriptor(),
        acoustics::descriptor(),
        tone_vs_noise::descriptor(),
        atomic::descriptor(),
        car_drivetrain::descriptor(),
        lever_pulley::descriptor(),
        magnet_field::descriptor(),
        optics::descriptor(),
        prism::descriptor(),
        plane_mirror::descriptor(),
        space::descriptor(),
        earth::descriptor(),
        biology::descriptor(),
        biology::mitosis_descriptor(),
        biology::whalefall_descriptor(),
        biology::basepair_descriptor(),
        biology::dnacut_descriptor(),
        biology::cell_structure_descriptor(),
        heart_circulation::descriptor(),
        geometry::descriptor(),
    ]
}
