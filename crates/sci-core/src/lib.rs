//! Core contracts for the science simulation platform.
//!
//! This crate is UI-agnostic: simulations depend only on these types, and the
//! visualization layer renders the plain data returned by [`Simulation::output`].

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

pub mod action;
pub mod color;
pub mod error;
pub mod geom;
pub mod output;
pub mod params;
pub mod rng;
pub mod runner;
pub mod sim;
pub mod sound;
pub mod subject;

pub use action::ActionSpec;
pub use color::Rgba;
pub use error::SimError;
pub use geom::Vec3;
pub use output::{
    Chart, Histogram, HistogramBin, InsetScene, Label, Line, Polygon, Readout, ReferenceLine,
    Scene3D, SceneImage, ScenePanel, Series, Shadow, SimMetadata, SimOutput, Sphere,
    TEXTURE_DELTA_MAP, TEXTURE_LANDSCAPE, TEXTURE_WHALEFALL_BG, TEXTURE_WHALEFALL_CORAL,
    TEXTURE_WHALEFALL_CRAB, TEXTURE_WHALEFALL_HAGFISH, TEXTURE_WHALEFALL_SHARK,
    TEXTURE_WHALEFALL_TUBEWORM, TEXTURE_WHALEFALL_WHALE,
};
pub use params::{ParamSet, ParamSpec};
pub use rng::SimRng;
pub use runner::{FIXED_DT, MAX_FRAME_DT, MAX_SPEED, MAX_STEPS_PER_FRAME, MIN_SPEED, SimRunner};
pub use sim::{CameraPreset, PointerPhase, Simulation};
pub use sound::{Noise, NoiseKind, SoundState, Tone};
pub use subject::Subject;
