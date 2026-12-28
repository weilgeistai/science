//! Visualization layer for the science simulation platform.
//!
//! Consumes the plain-data contract from `sci-core` and knows nothing about any
//! concrete simulation: a [`Camera3D`] projects world-space geometry onto an
//! egui canvas, [`draw_chart`] renders 2D line charts, [`draw_histogram`] draws
//! bar histograms with overlay curves, and the widgets render
//! auto-generated parameter panels, readouts and playback controls.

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

pub mod camera;
pub mod chart;
pub mod chart_view;
pub mod histogram;
pub mod inset;
pub(crate) mod lighting;
pub mod panel;
pub mod scene;
pub mod scene_view;
pub mod textures;
pub mod theme;

pub use camera::{Camera3D, Projected};
pub use chart::draw_chart;
pub use chart_view::ChartView;
pub use histogram::{HistogramView, draw_histogram};
pub use inset::InsetView;
pub use panel::{ActionBar, ParamPanel, ReadoutStrip, TransportAction, TransportBar};
pub use scene::{DEFAULT_HINT, draw_scene, draw_scene_with_hint};
pub use scene_view::{Scene3DView, SceneInput};
pub use theme::to_color32;
