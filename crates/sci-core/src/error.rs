//! Error type shared by the core contracts.

use thiserror::Error;

/// Errors produced when validating simulation parameters.
#[derive(Debug, Clone, PartialEq, Error)]
pub enum SimError {
    /// A parameter id was not registered in the [`crate::ParamSet`].
    #[error("unknown parameter: {0}")]
    UnknownParam(String),

    /// A non-finite value was supplied for a parameter.
    #[error("parameter '{id}' received a non-finite value: {value}")]
    NonFiniteValue {
        /// Parameter id.
        id: String,
        /// Rejected value.
        value: f64,
    },

    /// A [`crate::ParamSpec`] is internally inconsistent.
    #[error("invalid parameter spec '{id}': {reason}")]
    InvalidParamSpec {
        /// Parameter id.
        id: String,
        /// Human-readable reason.
        reason: String,
    },

    /// An action id was not declared by the simulation.
    #[error("unknown action: {0}")]
    UnknownAction(String),
}
