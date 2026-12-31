//! The object-safe simulation trait implemented by every science model.

use crate::action::ActionSpec;
use crate::error::SimError;
use crate::geom::Vec3;
use crate::output::{SimMetadata, SimOutput};
use crate::params::ParamSet;
use crate::sound::SoundState;

/// Preferred initial orbit-camera view for a simulation (for example a
/// straight-on front view for a 2D circuit diagram).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraPreset {
    /// Horizontal orbit angle in radians.
    pub yaw: f32,
    /// Vertical orbit angle in radians.
    pub pitch: f32,
    /// Distance from the camera to the look-at target.
    pub distance: f32,
    /// World-space point the camera looks at.
    pub target: Vec3,
}

/// Phase of a primary-button pointer gesture on the 3D canvas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointerPhase {
    /// The primary button was pressed on the canvas.
    Press,
    /// The primary button is held while the pointer moves.
    Drag,
    /// The primary button was released.
    Release,
}

/// A self-contained science simulation driven by [`crate::SimRunner`].
///
/// Implementations must be deterministic given the seed passed to [`Self::reset`]
/// and must not panic on any parameter value accepted by their [`ParamSet`].
pub trait Simulation {
    /// Static catalog metadata.
    fn metadata(&self) -> SimMetadata;

    /// Declared parameters and current values.
    fn param_set(&self) -> &ParamSet;

    /// Mutable access for updating parameter values.
    fn param_set_mut(&mut self) -> &mut ParamSet;

    /// Deterministically returns to the initial state using `seed`.
    fn reset(&mut self, seed: u64);

    /// Advances the model by a small fixed time step `dt` in seconds.
    fn step(&mut self, dt: f64);

    /// Produces the plain-data view of the current state.
    fn output(&self) -> SimOutput;

    /// Optional direct-manipulation gesture from the 3D canvas.
    ///
    /// `drag_pixels` is the pointer delta in screen points (x right, y down);
    /// `camera_right` and `camera_forward` are world-space camera axes so the
    /// model can map screen motion to world-space changes. Models that support
    /// direct manipulation (e.g. tilting a beaker) override this; the default
    /// does nothing.
    fn drag(&mut self, _drag_pixels: [f32; 2], _camera_right: Vec3, _camera_forward: Vec3) {}

    /// Optional direct pointer contact on the 3D canvas (for example pressing
    /// keys of an on-screen piano).
    ///
    /// `ray_origin` is the camera eye in world space and `ray_dir` is the unit
    /// world-space direction through the pointer position. Models that react to
    /// canvas presses override this; the default does nothing.
    fn scene_pointer(&mut self, _phase: PointerPhase, _ray_origin: Vec3, _ray_dir: Vec3) {}

    /// Optional reset of direct-manipulation state (e.g. after a double-click on the canvas).
    fn reset_interaction(&mut self) {}

    /// Optional one-shot command buttons shown in the control panel (e.g. "摇一摇").
    fn actions(&self) -> &[ActionSpec] {
        &[]
    }

    /// Relative size multiplier of the auxiliary inset window (default 1.0).
    fn inset_scale(&self) -> f32 {
        1.0
    }

    /// Executes a declared action button; the default rejects unknown ids.
    fn trigger_action(&mut self, id: &str) -> Result<(), SimError> {
        Err(SimError::UnknownAction(id.to_owned()))
    }

    /// Optional preferred initial camera view; `None` uses the platform's
    /// default three-quarter view.
    fn initial_view(&self) -> Option<CameraPreset> {
        None
    }

    /// Optional audio output of the current state.
    ///
    /// `None` (the default) means the simulation cannot make sound at all,
    /// while `Some(SoundState { tones: vec![] })` means it has sound
    /// capability but is silent at this moment.
    fn sound(&self) -> Option<SoundState> {
        None
    }

    /// Ids of the toggle actions that are currently in the "on" state.
    ///
    /// The default is an empty list, meaning no toggle button is active.
    fn active_actions(&self) -> Vec<&'static str> {
        Vec::new()
    }
}
