//! Sound output contracts shared by simulations and the audio engine.

/// A single sine tone emitted by a simulation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tone {
    /// Frequency in hertz. Non-finite or non-positive values are ignored by
    /// the audio layer.
    pub frequency: f64,
    /// Linear amplitude in the range `0..=1`. Values outside that range are
    /// clamped by the audio layer.
    pub gain: f32,
}

/// The set of tones a simulation currently wants to hear.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SoundState {
    /// Tones to mix together; an empty list means "silent right now".
    pub tones: Vec<Tone>,
}

#[cfg(test)]
mod tests {
    use super::{SoundState, Tone};

    #[test]
    fn tone_and_sound_state_are_plain_data() {
        let tone = Tone {
            frequency: 440.0,
            gain: 0.3,
        };
        assert_eq!(
            tone,
            Tone {
                frequency: 440.0,
                gain: 0.3
            }
        );
        let state = SoundState { tones: vec![tone] };
        assert_eq!(state.tones.len(), 1);
        assert!(SoundState::default().tones.is_empty());
    }

    #[test]
    fn default_sound_and_active_actions_are_inert() {
        use crate::output::SimOutput;
        use crate::params::ParamSet;
        use crate::sim::Simulation;
        use crate::subject::Subject;
        struct Dummy(ParamSet);
        impl Simulation for Dummy {
            fn metadata(&self) -> crate::output::SimMetadata {
                DUMMY_META
            }
            fn param_set(&self) -> &ParamSet {
                &self.0
            }
            fn param_set_mut(&mut self) -> &mut ParamSet {
                &mut self.0
            }
            fn reset(&mut self, _seed: u64) {}
            fn step(&mut self, _dt: f64) {}
            fn output(&self) -> SimOutput {
                SimOutput::default()
            }
        }
        const DUMMY_META: crate::output::SimMetadata = crate::output::SimMetadata {
            id: "dummy",
            title: "Dummy",
            subject: Subject::Physics,
            branch: "测试",
            tags: &[],
            summary: "",
            hint: "",
            note: "",
            canvas_hint: "",
        };
        let mut sim = Dummy(ParamSet::new(Vec::new()).unwrap_or_default());
        assert_eq!(sim.sound(), None);
        assert!(sim.active_actions().is_empty());
        assert_eq!(sim.param_set_mut().values().len(), 0);
    }
}
