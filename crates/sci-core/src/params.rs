//! Validated, UI-agnostic simulation parameters.
//!
//! Simulations declare their parameters as [`ParamSpec`] values; the UI
//! generates sliders automatically from them, and [`ParamSet`] guards every
//! write against unknown ids, non-finite values and out-of-range values.

use crate::error::SimError;

/// Declaration of a single continuous parameter.
#[derive(Debug, Clone, PartialEq)]
pub struct ParamSpec {
    /// Stable identifier used by the simulation to read the value.
    pub id: &'static str,
    /// Short label shown in the UI.
    pub label: &'static str,
    /// One-line explanation shown as a tooltip.
    pub description: &'static str,
    /// Smallest allowed value.
    pub min: f64,
    /// Largest allowed value.
    pub max: f64,
    /// Initial value, must lie in `[min, max]`.
    pub default: f64,
    /// Slider step, must be positive.
    pub step: f64,
    /// Unit suffix shown next to the value.
    pub unit: &'static str,
}

impl ParamSpec {
    /// Checks that the spec is internally consistent.
    pub fn validate(&self) -> Result<(), SimError> {
        let reason = if !self.min.is_finite()
            || !self.max.is_finite()
            || !self.default.is_finite()
            || !self.step.is_finite()
        {
            Some("min, max, default and step must be finite")
        } else if self.min >= self.max {
            Some("min must be smaller than max")
        } else if self.step <= 0.0 {
            Some("step must be positive")
        } else if self.default < self.min || self.default > self.max {
            Some("default must lie within [min, max]")
        } else {
            None
        };
        match reason {
            Some(reason) => Err(SimError::InvalidParamSpec {
                id: self.id.to_owned(),
                reason: reason.to_owned(),
            }),
            None => Ok(()),
        }
    }
}

/// A validated collection of parameter values paired with their specs.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ParamSet {
    specs: Vec<ParamSpec>,
    values: Vec<f64>,
}

impl ParamSet {
    /// Validates every spec (including duplicate ids) and initialises values to defaults.
    pub fn new(specs: Vec<ParamSpec>) -> Result<Self, SimError> {
        for (index, spec) in specs.iter().enumerate() {
            spec.validate()?;
            if specs[..index].iter().any(|earlier| earlier.id == spec.id) {
                return Err(SimError::InvalidParamSpec {
                    id: spec.id.to_owned(),
                    reason: "duplicate parameter id".to_owned(),
                });
            }
        }
        let values = specs.iter().map(|spec| spec.default).collect();
        Ok(Self { specs, values })
    }

    /// Parameter declarations, in declaration order.
    pub fn specs(&self) -> &[ParamSpec] {
        &self.specs
    }

    /// Current values, aligned with [`Self::specs`].
    pub fn values(&self) -> &[f64] {
        &self.values
    }

    /// Current value of a parameter, or `None` if the id is unknown.
    pub fn get(&self, id: &str) -> Option<f64> {
        let index = self.specs.iter().position(|spec| spec.id == id)?;
        self.values.get(index).copied()
    }

    /// Sets a parameter value, clamping it into the spec range.
    ///
    /// Returns the stored (clamped) value. Rejects unknown ids and non-finite values.
    pub fn set(&mut self, id: &str, value: f64) -> Result<f64, SimError> {
        let Some(index) = self.specs.iter().position(|spec| spec.id == id) else {
            return Err(SimError::UnknownParam(id.to_owned()));
        };
        if !value.is_finite() {
            return Err(SimError::NonFiniteValue {
                id: id.to_owned(),
                value,
            });
        }
        let spec = &self.specs[index];
        let clamped = value.clamp(spec.min, spec.max);
        if let Some(slot) = self.values.get_mut(index) {
            *slot = clamped;
        }
        Ok(clamped)
    }

    /// Resets every parameter to its declared default.
    pub fn reset_to_defaults(&mut self) {
        for (slot, spec) in self.values.iter_mut().zip(&self.specs) {
            *slot = spec.default;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(id: &'static str) -> ParamSpec {
        ParamSpec {
            id,
            label: "Heat",
            description: "",
            min: -1.0,
            max: 1.0,
            default: 0.0,
            step: 0.05,
            unit: "",
        }
    }

    #[test]
    fn rejects_invalid_specs() {
        let mut bad = spec("x");
        bad.min = 2.0;
        assert!(matches!(
            bad.validate(),
            Err(SimError::InvalidParamSpec { .. })
        ));

        let mut bad = spec("x");
        bad.default = 5.0;
        assert!(bad.validate().is_err());

        let mut bad = spec("x");
        bad.step = 0.0;
        assert!(bad.validate().is_err());

        let mut bad = spec("x");
        bad.max = f64::NAN;
        assert!(bad.validate().is_err());

        let duplicate = ParamSet::new(vec![spec("x"), spec("x")]);
        assert!(matches!(duplicate, Err(SimError::InvalidParamSpec { .. })));
    }

    #[test]
    fn clamps_and_validates_writes() {
        let mut set = ParamSet::new(vec![spec("heat")]).expect("valid specs");
        assert_eq!(set.get("heat"), Some(0.0));
        assert_eq!(set.set("heat", 3.0), Ok(1.0));
        assert_eq!(set.get("heat"), Some(1.0));
        assert_eq!(set.set("heat", -3.0), Ok(-1.0));
        assert_eq!(set.set("heat", 0.25), Ok(0.25));
        assert!(matches!(
            set.set("heat", f64::NAN),
            Err(SimError::NonFiniteValue { .. })
        ));
        assert!(matches!(
            set.set("heat", f64::INFINITY),
            Err(SimError::NonFiniteValue { .. })
        ));
        assert_eq!(set.get("heat"), Some(0.25));
        assert_eq!(
            set.set("missing", 0.0),
            Err(SimError::UnknownParam("missing".into()))
        );
        assert_eq!(set.get("missing"), None);
        set.reset_to_defaults();
        assert_eq!(set.get("heat"), Some(0.0));
    }
}
