//! Audio output layer: a pure-logic synthesizer plus a rodio-backed engine.
//!
//! [`SynthCore`] holds all the musical logic and never touches a device, so
//! it can be unit tested headlessly. [`AudioEngine`] wraps it in a rodio sink
//! and is only created by the interactive app shell.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use rodio::{ChannelCount, DeviceSinkBuilder, MixerDeviceSink, SampleRate, Source};
use sci_core::{Noise, NoiseKind, SoundState, Tone};

/// Attack time of a note, in seconds.
const ATTACK_SECS: f64 = 0.015;
/// Release time of a note, in seconds.
const RELEASE_SECS: f64 = 0.025;
/// Gain applied to the summed oscillator output before soft clipping.
const MASTER_GAIN: f32 = 0.6;
/// Maximum number of tones mixed at the same time.
const MAX_TONES: usize = 32;
/// Low-pass cutoff of the rumbling noise channel, in hertz.
const LOWPASS_CUTOFF_HZ: f32 = 400.0;
/// High-pass cutoff of the hissing noise channel, in hertz.
const HIGHPASS_CUTOFF_HZ: f32 = 1_500.0;
/// Average number of sparse impact triggers per second.
const IMPULSE_RATE_HZ: f32 = 30.0;
/// Exponential decay time constant of one sparse impact, in seconds.
const IMPULSE_DECAY_SECS: f32 = 0.008;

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

/// Advances a deterministic splitmix64 generator and returns the next value.
fn next_u64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Next uniform sample in `0.0..1.0` from the generator.
fn next_unit(state: &mut u64) -> f32 {
    ((next_u64(state) >> 40) as f32) * (1.0 / 16_777_216.0)
}

/// Fixed starting seed for a noise kind, so every core produces the same
/// sequence for the same kind.
fn noise_seed(kind: NoiseKind) -> u64 {
    match kind {
        NoiseKind::White => 0x5EED_0001,
        NoiseKind::LowPass => 0x5EED_0002,
        NoiseKind::HighPass => 0x5EED_0003,
        NoiseKind::SparseImpulses => 0x5EED_0004,
    }
}

/// One-pole low-pass smoothing coefficient for `cutoff_hz` at `sample_rate`.
fn one_pole_alpha(cutoff_hz: f32, sample_rate: f32) -> f32 {
    1.0 - (-std::f32::consts::TAU * cutoff_hz / sample_rate).exp()
}

/// One shaped-noise generator with a smoothed amplitude.
struct NoiseChannel {
    /// Noise character to synthesize.
    kind: NoiseKind,
    /// Current amplitude, ramped towards `target`.
    gain: f32,
    /// Amplitude the channel is ramping towards.
    target: f32,
    /// Deterministic generator state for this channel.
    rng: u64,
    /// One-pole filter state used by the low-pass and high-pass kinds.
    lowpass: f32,
    /// Current decaying impulse amplitude for `SparseImpulses`.
    impulse: f32,
}

impl NoiseChannel {
    fn new(kind: NoiseKind, target: f32) -> Self {
        Self {
            kind,
            gain: 0.0,
            target,
            rng: noise_seed(kind),
            lowpass: 0.0,
            impulse: 0.0,
        }
    }

    /// Produces the next unit-amplitude sample of this noise kind.
    fn next_value(&mut self, sample_rate: f32) -> f32 {
        match self.kind {
            NoiseKind::White => next_unit(&mut self.rng) * 2.0 - 1.0,
            NoiseKind::LowPass => {
                let white = next_unit(&mut self.rng) * 2.0 - 1.0;
                let alpha = one_pole_alpha(LOWPASS_CUTOFF_HZ, sample_rate);
                self.lowpass += alpha * (white - self.lowpass);
                // Restore roughly the RMS of white noise so the rumble is heard.
                let norm = ((2.0 - alpha) / alpha).max(1.0).sqrt();
                self.lowpass * norm
            }
            NoiseKind::HighPass => {
                let white = next_unit(&mut self.rng) * 2.0 - 1.0;
                let alpha = one_pole_alpha(HIGHPASS_CUTOFF_HZ, sample_rate);
                self.lowpass += alpha * (white - self.lowpass);
                let high = white - self.lowpass;
                // Compensate the variance removed by the low-pass stage.
                let ratio = (1.0 - 2.0 * alpha + alpha / (2.0 - alpha)).max(0.05);
                high / ratio.sqrt()
            }
            NoiseKind::SparseImpulses => {
                if next_unit(&mut self.rng) < IMPULSE_RATE_HZ / sample_rate {
                    let amplitude = 0.55 + 0.45 * next_unit(&mut self.rng);
                    let sign = if next_u64(&mut self.rng) & 1 == 0 {
                        1.0
                    } else {
                        -1.0
                    };
                    self.impulse = sign * amplitude;
                }
                let value = self.impulse;
                self.impulse *= (-1.0 / (IMPULSE_DECAY_SECS * sample_rate)).exp();
                value
            }
        }
    }
}

/// Device-independent synthesizer: an oscillator bank plus shaped-noise
/// channels, with attack/release envelopes and a soft-clipping master stage.
pub(crate) struct SynthCore {
    sample_rate: f64,
    oscillators: Vec<Oscillator>,
    noises: Vec<NoiseChannel>,
}

impl SynthCore {
    /// Creates a silent core for the given sample rate.
    pub(crate) fn new(sample_rate: f64) -> Self {
        Self {
            sample_rate,
            oscillators: Vec::new(),
            noises: Vec::new(),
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

    /// Sets the noise channels the core should sound.
    ///
    /// Invalid noises (non-finite or non-positive gain) are dropped, gains are
    /// clamped to `0..=1` and there is at most one channel per [`NoiseKind`].
    /// Several noises of the same kind are folded into that channel with
    /// their gains summed and clamped to 1. Channels that are no longer
    /// requested fade out and are removed once they are inaudible.
    pub(crate) fn set_noises(&mut self, noises: &[Noise]) {
        // Fold the requested noises into one target per kind.
        let mut targets: Vec<(NoiseKind, f32)> = Vec::new();
        for noise in noises
            .iter()
            .filter(|noise| noise.gain.is_finite() && noise.gain > 0.0)
        {
            let gain = noise.gain.clamp(0.0, 1.0);
            match targets.iter_mut().find(|(kind, _)| *kind == noise.kind) {
                Some((_, sum)) => *sum = (*sum + gain).min(1.0),
                None => targets.push((noise.kind, gain)),
            }
        }

        // Aim the existing channels at their (new) targets.
        for channel in &mut self.noises {
            channel.target = targets
                .iter()
                .find(|(kind, _)| *kind == channel.kind)
                .map(|(_, gain)| *gain)
                .unwrap_or(0.0);
        }
        // Add channels for kinds that were not sounding before.
        for (kind, gain) in targets {
            if !self.noises.iter().any(|channel| channel.kind == kind) {
                self.noises.push(NoiseChannel::new(kind, gain));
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

        for channel in &mut self.noises {
            let step = if channel.target > channel.gain {
                attack
            } else {
                release
            };
            if channel.gain < channel.target {
                channel.gain = (channel.gain + step).min(channel.target);
            } else if channel.gain > channel.target {
                channel.gain = (channel.gain - step).max(channel.target);
            }
            if channel.target == 0.0 && channel.gain <= 1e-6 {
                continue;
            }
            let value = channel.next_value(self.sample_rate as f32);
            sum += channel.gain * value;
        }
        self.noises
            .retain(|channel| !(channel.target == 0.0 && channel.gain <= 1e-6));
        (sum * MASTER_GAIN).tanh()
    }

    /// Whether the core currently has no oscillators or noise channels at all.
    ///
    /// Not called by the app shell yet; it is part of the synthesizer
    /// interface the sound simulations are built against.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn is_silent(&self) -> bool {
        self.oscillators.is_empty() && self.noises.is_empty()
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

    /// Requests the full sound state: tones and noise channels.
    pub(crate) fn set_sound(&self, state: &SoundState) {
        if let Ok(mut core) = self.core.lock() {
            core.set_targets(&state.tones);
            core.set_noises(&state.noise);
        }
    }

    /// Fades out everything that is currently sounding.
    pub(crate) fn silence(&self) {
        self.set_sound(&SoundState::default());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sci_core::Tone;

    /// Samples skipped after starting a noise channel so analyses only see
    /// the steady state (the attack takes 15 ms = 720 samples at 48 kHz).
    const STEADY_START: usize = 960;

    fn render(core: &mut SynthCore, samples: usize) -> Vec<f32> {
        (0..samples).map(|_| core.next_sample()).collect()
    }

    fn render_noise(kind: NoiseKind, gain: f32, samples: usize) -> Vec<f32> {
        let mut core = SynthCore::new(48_000.0);
        core.set_noises(&[Noise { kind, gain }]);
        render(&mut core, samples)
    }

    fn rms(samples: &[f32]) -> f32 {
        let sum: f64 = samples.iter().map(|&s| f64::from(s) * f64::from(s)).sum();
        (sum / samples.len() as f64).sqrt() as f32
    }

    fn mean_abs(samples: &[f32]) -> f32 {
        samples.iter().map(|s| s.abs()).sum::<f32>() / samples.len() as f32
    }

    fn mean_abs_diff(samples: &[f32]) -> f32 {
        let jumps: f32 = samples.windows(2).map(|w| (w[1] - w[0]).abs()).sum();
        jumps / (samples.len() - 1) as f32
    }

    /// Moving-average (32 samples) low-frequency energy as a fraction of the
    /// total RMS: high for rumble, low for hiss.
    fn low_frequency_ratio(samples: &[f32]) -> f32 {
        let window = 32;
        let mut sum = 0.0_f32;
        let mut smoothed = Vec::with_capacity(samples.len());
        for (i, &sample) in samples.iter().enumerate() {
            sum += sample;
            if i >= window {
                sum -= samples[i - window];
            }
            smoothed.push(sum / (i + 1).min(window) as f32);
        }
        rms(&smoothed) / rms(samples)
    }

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

    #[test]
    fn white_noise_is_audible_bounded_and_broadband() {
        let mut core = SynthCore::new(48_000.0);
        core.set_noises(&[Noise {
            kind: NoiseKind::White,
            gain: 0.3,
        }]);
        let first = core.next_sample().abs();
        assert!(first < 0.01, "噪声应淡入，首样本很小: {first}");
        let raw = render(&mut core, 9_600);
        assert!(
            raw.iter()
                .all(|s| s.is_finite() && (-1.0..=1.0).contains(s)),
            "白噪声输出必须有限且有界"
        );
        let steady = &raw[STEADY_START..];
        let level = rms(steady);
        assert!(level > 0.03, "白噪声应可听见，rms={level}");
        assert!(level < 0.3, "白噪声电平应适中，rms={level}");

        // Broadband: consecutive samples jump around instead of following a smooth wave.
        let jump = mean_abs_diff(steady) / mean_abs(steady);
        assert!(jump > 0.9, "白噪声应粗糙，跳变比={jump}");

        // Aperiodic: correlation at a 440 Hz period lag is near zero.
        let lag = 48_000 / 440;
        let n = steady.len() - lag;
        let mut xy = 0.0_f64;
        let mut xx = 0.0_f64;
        let mut yy = 0.0_f64;
        for i in 0..n {
            let a = f64::from(steady[i]);
            let b = f64::from(steady[i + lag]);
            xy += a * b;
            xx += a * a;
            yy += b * b;
        }
        let corr = xy / (xx * yy).sqrt();
        assert!(
            corr.abs() < 0.2,
            "白噪声不得在 440 Hz 周期上重复：corr={corr}"
        );
        assert!(!core.is_silent());
    }

    #[test]
    fn noise_is_deterministic_across_cores_and_kinds_differ() {
        let noises = [
            Noise {
                kind: NoiseKind::White,
                gain: 0.3,
            },
            Noise {
                kind: NoiseKind::LowPass,
                gain: 0.3,
            },
            Noise {
                kind: NoiseKind::HighPass,
                gain: 0.3,
            },
            Noise {
                kind: NoiseKind::SparseImpulses,
                gain: 0.3,
            },
        ];
        let mut a = SynthCore::new(48_000.0);
        let mut b = SynthCore::new(48_000.0);
        a.set_noises(&noises);
        b.set_noises(&noises);
        for i in 0..4_800 {
            assert_eq!(a.next_sample(), b.next_sample(), "第 {i} 个样本应完全一致");
        }
        let rendered: Vec<Vec<f32>> = noises
            .iter()
            .map(|noise| render_noise(noise.kind, noise.gain, 4_800))
            .collect();
        for (i, first) in rendered.iter().enumerate() {
            for (j, second) in rendered.iter().enumerate().skip(i + 1) {
                assert_ne!(first, second, "不同噪声类型应产生不同波形：{i} vs {j}");
            }
        }
    }

    #[test]
    fn low_pass_noise_is_smoother_and_more_low_frequency_than_white() {
        let white = render_noise(NoiseKind::White, 0.3, 19_200);
        let low = render_noise(NoiseKind::LowPass, 0.3, 19_200);
        assert!(
            low.iter()
                .all(|s| s.is_finite() && (-1.0..=1.0).contains(s))
        );
        let white = &white[STEADY_START..];
        let low = &low[STEADY_START..];
        assert!(rms(low) > 0.02, "雷声隆隆声应可听见，rms={}", rms(low));

        let white_jump = mean_abs_diff(white) / rms(white);
        let low_jump = mean_abs_diff(low) / rms(low);
        assert!(
            low_jump < 0.5 * white_jump,
            "低通噪声应更平滑：低通 {low_jump} vs 白噪声 {white_jump}"
        );

        let white_low = low_frequency_ratio(white);
        let low_low = low_frequency_ratio(low);
        assert!(
            low_low > 0.5 && low_low > 2.5 * white_low,
            "低通噪声能量应集中在低频：低通 {low_low} vs 白噪声 {white_low}"
        );
    }

    #[test]
    fn high_pass_noise_has_more_jumps_and_less_low_frequency_than_white() {
        let white = render_noise(NoiseKind::White, 0.3, 19_200);
        let low = render_noise(NoiseKind::LowPass, 0.3, 19_200);
        let high = render_noise(NoiseKind::HighPass, 0.3, 19_200);
        assert!(
            high.iter()
                .all(|s| s.is_finite() && (-1.0..=1.0).contains(s))
        );
        let white = &white[STEADY_START..];
        let low = &low[STEADY_START..];
        let high = &high[STEADY_START..];
        assert!(rms(high) > 0.02, "粉笔高频嘶声应可听见，rms={}", rms(high));

        let white_jump = mean_abs_diff(white) / rms(white);
        let low_jump = mean_abs_diff(low) / rms(low);
        let high_jump = mean_abs_diff(high) / rms(high);
        assert!(
            high_jump > white_jump && high_jump > 2.0 * low_jump,
            "高通噪声应有更大逐样本跳变：高通 {high_jump}, 白 {white_jump}, 低通 {low_jump}"
        );

        let white_low = low_frequency_ratio(white);
        let low_low = low_frequency_ratio(low);
        let high_low = low_frequency_ratio(high);
        assert!(
            high_low < 0.5 * white_low && white_low < low_low,
            "高通噪声低频能量应最少：高通 {high_low}, 白 {white_low}, 低通 {low_low}"
        );
    }

    #[test]
    fn sparse_impulses_are_spiky_with_quiet_gaps() {
        let raw = render_noise(NoiseKind::SparseImpulses, 0.3, 96_000);
        assert!(
            raw.iter()
                .all(|s| s.is_finite() && (-1.0..=1.0).contains(s))
        );
        let steady = &raw[STEADY_START..];
        let peak = steady.iter().fold(0.0_f32, |m, s| m.max(s.abs()));
        assert!(peak > 0.05, "冲击应可听见，peak={peak}");

        let quiet = steady.iter().filter(|s| s.abs() < peak * 0.1).count();
        let quiet_fraction = quiet as f32 / steady.len() as f32;
        assert!(
            quiet_fraction > 0.25,
            "稀疏冲击应有安静间隙，安静占比={quiet_fraction}"
        );
        // Count loud-burst onsets: ~30 triggers/s over 2 s, not continuous hiss.
        let loud: Vec<bool> = steady.iter().map(|s| s.abs() > peak * 0.25).collect();
        let onsets = loud.windows(2).filter(|w| !w[0] && w[1]).count();
        assert!(
            (15..=90).contains(&onsets),
            "2 秒内应出现几十次稀疏冲击，实际 {onsets}"
        );
        assert!(
            mean_abs(steady) < 0.35 * peak,
            "稀疏冲击平均电平应远低于峰值：mean={}, peak={peak}",
            mean_abs(steady)
        );
    }

    #[test]
    fn noise_fades_in_and_out_to_silence() {
        let mut core = SynthCore::new(48_000.0);
        core.set_noises(&[Noise {
            kind: NoiseKind::White,
            gain: 0.3,
        }]);
        let first = core.next_sample().abs();
        assert!(first < 0.01, "噪声应淡入，首样本很小: {first}");
        assert!(!core.is_silent());
        let mut peak = 0.0_f32;
        for _ in 0..4_800 {
            let s = core.next_sample();
            assert!(s.is_finite() && (-1.0..=1.0).contains(&s));
            peak = peak.max(s.abs());
        }
        assert!(peak > 0.05, "白噪声应可听见，peak={peak}");

        core.set_noises(&[]);
        for _ in 0..2_400 {
            let s = core.next_sample();
            assert!(s.is_finite() && (-1.0..=1.0).contains(&s));
        }
        assert!(core.is_silent());
        assert_eq!(core.next_sample(), 0.0);
    }

    #[test]
    fn invalid_noises_are_ignored_and_gains_are_clamped_and_folded() {
        let mut core = SynthCore::new(48_000.0);
        core.set_noises(&[
            Noise {
                kind: NoiseKind::White,
                gain: f32::NAN,
            },
            Noise {
                kind: NoiseKind::LowPass,
                gain: f32::INFINITY,
            },
            Noise {
                kind: NoiseKind::HighPass,
                gain: -0.5,
            },
            Noise {
                kind: NoiseKind::SparseImpulses,
                gain: 0.0,
            },
        ]);
        assert!(core.noises.is_empty(), "无效增益的噪声应被忽略");
        for _ in 0..480 {
            assert_eq!(core.next_sample(), 0.0);
        }
        assert!(core.is_silent());

        // Same kind folds into one channel whose target is the clamped sum.
        core.set_noises(&[
            Noise {
                kind: NoiseKind::White,
                gain: 0.3,
            },
            Noise {
                kind: NoiseKind::White,
                gain: 0.3,
            },
        ]);
        assert_eq!(core.noises.len(), 1, "同一种噪声只保留一个通道");
        assert_eq!(core.noises[0].kind, NoiseKind::White);
        assert!(
            (core.noises[0].target - 0.6).abs() < 1e-6,
            "折叠目标应为 0.6，实际 {}",
            core.noises[0].target
        );
        core.set_noises(&[
            Noise {
                kind: NoiseKind::White,
                gain: 0.8,
            },
            Noise {
                kind: NoiseKind::White,
                gain: 0.8,
            },
            Noise {
                kind: NoiseKind::HighPass,
                gain: 5.0,
            },
        ]);
        assert_eq!(core.noises.len(), 2);
        let white = core
            .noises
            .iter()
            .find(|c| c.kind == NoiseKind::White)
            .expect("white channel");
        assert!((white.target - 1.0).abs() < 1e-6, "丢弃/折叠后应钳到 1.0");
        let high = core
            .noises
            .iter()
            .find(|c| c.kind == NoiseKind::HighPass)
            .expect("high-pass channel");
        assert!((high.target - 1.0).abs() < 1e-6, "超过 1 的增益应钳到 1.0");
    }

    #[test]
    fn mixed_tones_and_noise_stay_bounded() {
        let mut core = SynthCore::new(48_000.0);
        core.set_targets(&[
            Tone {
                frequency: 440.0,
                gain: 0.5,
            },
            Tone {
                frequency: 220.0,
                gain: 0.4,
            },
        ]);
        core.set_noises(&[
            Noise {
                kind: NoiseKind::White,
                gain: 0.8,
            },
            Noise {
                kind: NoiseKind::LowPass,
                gain: 0.9,
            },
            Noise {
                kind: NoiseKind::HighPass,
                gain: 0.6,
            },
            Noise {
                kind: NoiseKind::SparseImpulses,
                gain: 1.0,
            },
        ]);
        assert!(!core.is_silent());
        let mut peak = 0.0_f32;
        for _ in 0..9_600 {
            let s = core.next_sample();
            assert!(s.is_finite() && (-1.0..=1.0).contains(&s), "样本 {s}");
            peak = peak.max(s.abs());
        }
        assert!(peak > 0.2, "混合输出应可听见，peak={peak}");

        core.set_targets(&[]);
        core.set_noises(&[]);
        for _ in 0..4_800 {
            let _ = core.next_sample();
        }
        assert!(core.is_silent());
        assert_eq!(core.next_sample(), 0.0);
    }

    #[test]
    fn switching_noise_kinds_fades_out_the_old_channel() {
        let mut core = SynthCore::new(48_000.0);
        core.set_noises(&[Noise {
            kind: NoiseKind::White,
            gain: 0.3,
        }]);
        for _ in 0..4_800 {
            let _ = core.next_sample();
        }
        assert_eq!(core.noises.len(), 1);
        let rng_before = core.noises[0].rng;

        core.set_noises(&[Noise {
            kind: NoiseKind::HighPass,
            gain: 0.3,
        }]);
        assert_eq!(core.noises.len(), 2, "旧通道淡出期间应仍与新通道并存");
        let white = core
            .noises
            .iter()
            .find(|c| c.kind == NoiseKind::White)
            .expect("white channel");
        let high = core
            .noises
            .iter()
            .find(|c| c.kind == NoiseKind::HighPass)
            .expect("high-pass channel");
        assert_eq!(white.target, 0.0, "旧通道目标应归零");
        assert_eq!(white.rng, rng_before, "切换不得重置旧通道的随机状态");
        assert!((high.target - 0.3).abs() < 1e-6, "新通道目标应为请求增益");
        assert_eq!(high.gain, 0.0, "新通道应从静音淡入");

        for _ in 0..4_800 {
            let s = core.next_sample();
            assert!(s.is_finite() && (-1.0..=1.0).contains(&s));
        }
        assert_eq!(core.noises.len(), 1, "旧通道淡出后应被移除");
        assert_eq!(core.noises[0].kind, NoiseKind::HighPass);
        assert!(!core.is_silent());

        // A tone keeps the core non-silent even with no noise channels.
        core.set_targets(&[Tone {
            frequency: 440.0,
            gain: 0.3,
        }]);
        core.set_noises(&[]);
        for _ in 0..4_800 {
            let _ = core.next_sample();
        }
        assert!(core.noises.is_empty());
        assert!(!core.is_silent());
        core.set_targets(&[]);
        for _ in 0..2_400 {
            let _ = core.next_sample();
        }
        assert!(core.is_silent());
    }
}
