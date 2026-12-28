//! Audio output layer: a pure-logic synthesizer plus a rodio-backed engine.
//!
//! [`SynthCore`] holds all the musical logic and never touches a device, so
//! it can be unit tested headlessly. [`AudioEngine`] wraps it in a rodio sink
//! and is only created by the interactive app shell.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use rodio::{ChannelCount, DeviceSinkBuilder, MixerDeviceSink, SampleRate, Source};
use sci_core::Tone;

/// Attack time of a note, in seconds.
const ATTACK_SECS: f64 = 0.015;
/// Release time of a note, in seconds.
const RELEASE_SECS: f64 = 0.025;
/// Gain applied to the summed oscillator output before soft clipping.
const MASTER_GAIN: f32 = 0.6;
/// Maximum number of tones mixed at the same time.
const MAX_TONES: usize = 32;

/// One sine oscillator with a smoothed amplitude.
struct Oscillator {
    /// Tone frequency in hertz.
    frequency: f64,
    /// Current amplitude, ramped towards `target`.
    gain: f32,
    /// Amplitude the oscillator is ramping towards.
    target: f32,
    /// Current phase in radians, kept in `0..=TAU`.
    phase: f64,
}

/// Device-independent synthesizer: an oscillator bank with attack/release
/// envelopes and a soft-clipping master stage.
pub(crate) struct SynthCore {
    sample_rate: f64,
    oscillators: Vec<Oscillator>,
}

impl SynthCore {
    /// Creates a silent core for the given sample rate.
    pub(crate) fn new(sample_rate: f64) -> Self {
        Self {
            sample_rate,
            oscillators: Vec::new(),
        }
    }

    /// Sets the tones the core should sound.
    ///
    /// Invalid tones (non-finite or non-positive frequency or gain) are
    /// dropped, gains are clamped to `0..=1` and at most [`MAX_TONES`] tones
    /// are mixed. Tones that are no longer requested fade out and their
    /// oscillators are removed once they are inaudible.
    ///
    /// There is exactly one oscillator per unique frequency. Several tones at
    /// the same frequency are folded into a single oscillator whose target is
    /// the sum of their gains clamped to 1; two independent sines at the same
    /// frequency would slowly drift apart and partially cancel.
    pub(crate) fn set_targets(&mut self, tones: &[Tone]) {
        // Fold the requested tones into one target per unique frequency.
        let mut targets: Vec<(f64, f32)> = Vec::new();
        for tone in tones
            .iter()
            .filter(|tone| {
                tone.frequency.is_finite()
                    && tone.frequency > 0.0
                    && tone.gain.is_finite()
                    && tone.gain > 0.0
            })
            .take(MAX_TONES)
        {
            let gain = tone.gain.clamp(0.0, 1.0);
            match targets
                .iter_mut()
                .find(|(frequency, _)| *frequency == tone.frequency)
            {
                Some((_, sum)) => *sum = (*sum + gain).min(1.0),
                None => targets.push((tone.frequency, gain)),
            }
        }

        // Aim the existing oscillators at their (new) targets.
        for oscillator in &mut self.oscillators {
            oscillator.target = targets
                .iter()
                .find(|(frequency, _)| *frequency == oscillator.frequency)
                .map(|(_, gain)| *gain)
                .unwrap_or(0.0);
        }
        // Add oscillators for frequencies that were not sounding before.
        for (frequency, gain) in targets {
            if !self
                .oscillators
                .iter()
                .any(|oscillator| oscillator.frequency == frequency)
            {
                self.oscillators.push(Oscillator {
                    frequency,
                    gain: 0.0,
                    target: gain,
                    phase: 0.0,
                });
            }
        }
    }

    /// Produces the next sample of the mix.
    pub(crate) fn next_sample(&mut self) -> f32 {
        let attack = 1.0_f32 / (ATTACK_SECS * self.sample_rate) as f32;
        let release = 1.0_f32 / (RELEASE_SECS * self.sample_rate) as f32;
        let mut sum = 0.0_f32;
        for oscillator in &mut self.oscillators {
            let step = if oscillator.target > oscillator.gain {
                attack
            } else {
                release
            };
            if oscillator.gain < oscillator.target {
                oscillator.gain = (oscillator.gain + step).min(oscillator.target);
            } else if oscillator.gain > oscillator.target {
                oscillator.gain = (oscillator.gain - step).max(oscillator.target);
            }
            if oscillator.target == 0.0 && oscillator.gain <= 1e-6 {
                continue;
            }
            oscillator.phase += std::f64::consts::TAU * oscillator.frequency / self.sample_rate;
            if oscillator.phase > std::f64::consts::TAU {
                oscillator.phase -= std::f64::consts::TAU;
            }
            sum += oscillator.gain * oscillator.phase.sin() as f32;
        }
        self.oscillators
            .retain(|oscillator| !(oscillator.target == 0.0 && oscillator.gain <= 1e-6));
        (sum * MASTER_GAIN).tanh()
    }

    /// Whether the core currently has no oscillators at all.
    ///
    /// Not called by the app shell yet; it is part of the synthesizer
    /// interface the sound simulations are built against.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn is_silent(&self) -> bool {
        self.oscillators.is_empty()
    }
}

/// The rodio source that pulls samples from the shared [`SynthCore`].
struct SynthSource {
    core: Arc<Mutex<SynthCore>>,
    sample_rate: SampleRate,
}

impl Iterator for SynthSource {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        let mut core = match self.core.lock() {
            Ok(core) => core,
            // A poisoned lock must not cut the stream; play silence instead.
            Err(_) => return Some(0.0),
        };
        Some(core.next_sample())
    }
}

impl Source for SynthSource {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        ChannelCount::MIN
    }

    fn sample_rate(&self) -> SampleRate {
        self.sample_rate
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

/// Plays the tones requested by the running simulation.
///
/// The engine owns the output device; dropping it stops the sound. It is
/// created lazily by the app shell and never by the headless test path.
pub(crate) struct AudioEngine {
    /// Keeps the sink (and therefore the audio thread) alive.
    _sink: MixerDeviceSink,
    core: Arc<Mutex<SynthCore>>,
}

impl AudioEngine {
    /// Opens the default output device, or returns `None` when no device is
    /// available (the app then stays silent but keeps running).
    pub(crate) fn start() -> Option<Self> {
        let mut sink = DeviceSinkBuilder::open_default_sink().ok()?;
        sink.log_on_drop(false);
        let sample_rate = sink.config().sample_rate();
        let core = Arc::new(Mutex::new(SynthCore::new(f64::from(sample_rate.get()))));
        sink.mixer().add(SynthSource {
            core: Arc::clone(&core),
            sample_rate,
        });
        Some(Self { _sink: sink, core })
    }

    /// Requests the given tones; an empty list fades everything out.
    pub(crate) fn set_tones(&self, tones: &[Tone]) {
        if let Ok(mut core) = self.core.lock() {
            core.set_targets(tones);
        }
    }

    /// Fades out everything that is currently sounding.
    pub(crate) fn silence(&self) {
        self.set_tones(&[]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sci_core::Tone;

    #[test]
    fn synth_starts_silent() {
        let mut core = SynthCore::new(48_000.0);
        assert!(core.is_silent());
        assert_eq!(core.next_sample(), 0.0);
    }

    #[test]
    fn synth_fades_in_to_requested_gain_and_stays_bounded() {
        let mut core = SynthCore::new(48_000.0);
        core.set_targets(&[Tone {
            frequency: 440.0,
            gain: 0.3,
        }]);
        let first = core.next_sample().abs();
        assert!(first < 0.01, "起音应淡入，首样本很小: {first}");
        let mut peak = 0.0_f32;
        for _ in 0..4_800 {
            let s = core.next_sample();
            assert!(s.is_finite() && (-1.0..=1.0).contains(&s));
            peak = peak.max(s.abs());
        }
        assert!(
            (0.16..=0.19).contains(&peak),
            "tanh(0.6*0.3)≈0.178，实际 {peak}"
        );
        assert!(!core.is_silent());
    }

    #[test]
    fn synth_fades_out_to_silence() {
        let mut core = SynthCore::new(48_000.0);
        core.set_targets(&[Tone {
            frequency: 440.0,
            gain: 0.3,
        }]);
        for _ in 0..2_400 {
            let _ = core.next_sample();
        }
        core.set_targets(&[]);
        for _ in 0..2_400 {
            let _ = core.next_sample();
        }
        assert!(core.is_silent());
        assert_eq!(core.next_sample(), 0.0);
    }

    #[test]
    fn synth_ignores_invalid_tones() {
        let mut core = SynthCore::new(48_000.0);
        core.set_targets(&[
            Tone {
                frequency: f64::NAN,
                gain: 0.3,
            },
            Tone {
                frequency: -5.0,
                gain: 0.3,
            },
            Tone {
                frequency: 440.0,
                gain: f32::NAN,
            },
            Tone {
                frequency: 440.0,
                gain: 0.0,
            },
        ]);
        for _ in 0..480 {
            let _ = core.next_sample();
        }
        assert!(core.is_silent());
    }

    #[test]
    fn synth_sums_two_tones_without_overflow() {
        let mut core = SynthCore::new(48_000.0);
        core.set_targets(&[
            Tone {
                frequency: 440.0,
                gain: 0.3,
            },
            Tone {
                frequency: 440.0,
                gain: 0.3,
            },
        ]);
        let mut peak = 0.0_f32;
        for _ in 0..4_800 {
            let s = core.next_sample();
            assert!(s.is_finite() && (-1.0..=1.0).contains(&s));
            peak = peak.max(s.abs());
        }
        // 同相叠加：tanh(0.6 * 0.6) ≈ 0.345
        assert!((0.30..=0.40).contains(&peak), "实际 {peak}");
    }

    #[test]
    fn synth_keeps_one_oscillator_per_frequency_across_calls() {
        let mut core = SynthCore::new(48_000.0);
        // 405 Hz over 0.1 s is exactly 40.5 cycles, so the running oscillator
        // ends up half a cycle ahead of a fresh one. A second oscillator for
        // the same frequency would then cancel the first instead of adding
        // to it.
        core.set_targets(&[Tone {
            frequency: 405.0,
            gain: 0.3,
        }]);
        for _ in 0..4_800 {
            let _ = core.next_sample();
        }
        // The same frequency is requested twice in one call. It must reuse
        // the running oscillator instead of starting a second one at phase
        // zero, which would beat against the first and partly cancel it.
        let phase_before = core.oscillators[0].phase;
        core.set_targets(&[
            Tone {
                frequency: 405.0,
                gain: 0.3,
            },
            Tone {
                frequency: 405.0,
                gain: 0.3,
            },
        ]);
        assert_eq!(core.oscillators.len(), 1, "同频率只能有一个振荡器");
        assert_eq!(
            core.oscillators[0].phase, phase_before,
            "重复 set_targets 不得重置相位"
        );
        let mut peak = 0.0_f32;
        for _ in 0..4_800 {
            let s = core.next_sample();
            assert!(s.is_finite() && (-1.0..=1.0).contains(&s));
            peak = peak.max(s.abs());
        }
        // The summed gain still sounds at full strength: tanh(0.6 * 0.6) ≈ 0.345.
        assert!((0.30..=0.40).contains(&peak), "实际 {peak}");
    }

    #[test]
    fn synth_folds_same_frequency_tones_into_one_clamped_target() {
        let mut core = SynthCore::new(48_000.0);
        // Two tones at one frequency fold into a single oscillator whose
        // target is the sum of their gains.
        core.set_targets(&[
            Tone {
                frequency: 440.0,
                gain: 0.3,
            },
            Tone {
                frequency: 440.0,
                gain: 0.3,
            },
        ]);
        assert_eq!(core.oscillators.len(), 1, "同频率折叠为一个振荡器");
        assert!(
            (core.oscillators[0].target - 0.6).abs() < 1e-6,
            "折叠目标应为增益之和 0.6，实际 {}",
            core.oscillators[0].target
        );
        // The folded sum is clamped to 1.0 instead of overdriving the mix.
        core.set_targets(&[
            Tone {
                frequency: 440.0,
                gain: 0.8,
            },
            Tone {
                frequency: 440.0,
                gain: 0.8,
            },
        ]);
        assert_eq!(core.oscillators.len(), 1, "折叠后仍只有一个振荡器");
        assert!(
            (core.oscillators[0].target - 1.0).abs() < 1e-6,
            "增益之和应钳到 1.0，实际 {}",
            core.oscillators[0].target
        );
        let mut peak = 0.0_f32;
        for _ in 0..4_800 {
            let s = core.next_sample();
            assert!(s.is_finite() && (-1.0..=1.0).contains(&s));
            peak = peak.max(s.abs());
        }
        // Steady state at the clamped sum: tanh(0.6 * 1.0) ≈ 0.537.
        assert!((0.50..=0.57).contains(&peak), "实际 {peak}");
    }

    #[test]
    fn synth_third_frequency_fades_in_and_out_without_resetting_the_others() {
        let mut core = SynthCore::new(48_000.0);
        core.set_targets(&[
            Tone {
                frequency: 440.0,
                gain: 0.3,
            },
            Tone {
                frequency: 660.0,
                gain: 0.2,
            },
        ]);
        for _ in 0..4_800 {
            let _ = core.next_sample();
        }
        let phases_before: Vec<f64> = core.oscillators.iter().map(|osc| osc.phase).collect();

        // A third frequency joins: it starts silent at phase zero while the
        // running oscillators keep both phase and target.
        core.set_targets(&[
            Tone {
                frequency: 440.0,
                gain: 0.3,
            },
            Tone {
                frequency: 660.0,
                gain: 0.2,
            },
            Tone {
                frequency: 880.0,
                gain: 0.4,
            },
        ]);
        assert_eq!(core.oscillators.len(), 3, "新频率应新增一个振荡器");
        let third = core
            .oscillators
            .iter()
            .find(|osc| osc.frequency == 880.0)
            .expect("第三个频率应有自己的振荡器");
        assert_eq!(third.gain, 0.0, "新频率应从静音淡入");
        assert_eq!(third.phase, 0.0, "新频率应从零相位开始");
        for (osc, before) in core.oscillators.iter().zip(&phases_before) {
            assert_eq!(osc.phase, *before, "set_targets 不得重置运行中振荡器的相位");
        }
        let osc440 = core
            .oscillators
            .iter()
            .find(|osc| osc.frequency == 440.0)
            .expect("440 Hz 应仍在");
        let osc660 = core
            .oscillators
            .iter()
            .find(|osc| osc.frequency == 660.0)
            .expect("660 Hz 应仍在");
        assert!((osc440.target - 0.3).abs() < 1e-6, "既有频率目标不应改变");
        assert!((osc660.target - 0.2).abs() < 1e-6, "既有频率目标不应改变");
        for _ in 0..4_800 {
            let _ = core.next_sample();
        }

        // The third frequency leaves again: its target drops to zero and the
        // oscillator is removed once inaudible.
        core.set_targets(&[
            Tone {
                frequency: 440.0,
                gain: 0.3,
            },
            Tone {
                frequency: 660.0,
                gain: 0.2,
            },
        ]);
        assert_eq!(core.oscillators.len(), 3, "淡出完成前振荡器仍在");
        let third = core
            .oscillators
            .iter()
            .find(|osc| osc.frequency == 880.0)
            .expect("淡出中的振荡器应仍在表里");
        assert_eq!(third.target, 0.0, "移除的频率目标应归零");
        for _ in 0..4_800 {
            let _ = core.next_sample();
        }
        assert_eq!(core.oscillators.len(), 2, "淡出后振荡器应被移除");
        assert!(!core.is_silent());
        let mut peak = 0.0_f32;
        for _ in 0..4_800 {
            let s = core.next_sample();
            assert!(s.is_finite() && (-1.0..=1.0).contains(&s));
            peak = peak.max(s.abs());
        }
        // The two survivors still sound: tanh(0.6 * 0.5) ≈ 0.29 envelope.
        assert!((0.10..=0.35).contains(&peak), "实际 {peak}");
    }

    #[test]
    fn synth_mixes_two_different_frequencies() {
        let mut core = SynthCore::new(48_000.0);
        core.set_targets(&[
            Tone {
                frequency: 440.0,
                gain: 0.3,
            },
            Tone {
                frequency: 660.0,
                gain: 0.2,
            },
        ]);
        assert_eq!(core.oscillators.len(), 2, "两个不同频率应有两个振荡器");
        assert!(!core.is_silent());
        let mut peak = 0.0_f32;
        for _ in 0..4_800 {
            let s = core.next_sample();
            assert!(s.is_finite() && (-1.0..=1.0).contains(&s));
            peak = peak.max(s.abs());
        }
        // tanh(0.6 * 0.5) ≈ 0.29, and the two tones never peak together.
        assert!((0.10..=0.35).contains(&peak), "实际 {peak}");
    }
}
