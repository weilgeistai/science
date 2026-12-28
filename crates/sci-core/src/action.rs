//! One-shot command buttons declared by simulations (e.g. "摇一摇").

/// Declaration of a simulation action button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActionSpec {
    /// Stable identifier passed back to [`crate::Simulation::trigger_action`].
    pub id: &'static str,
    /// Short button label shown to the learner.
    pub label: &'static str,
    /// One-line explanation shown as a tooltip.
    pub description: &'static str,
}
