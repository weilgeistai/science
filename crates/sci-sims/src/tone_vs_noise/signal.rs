//! Deterministic signal model for the tone-vs-noise acoustics simulation.
//!
//! Every example has a pure waveform sampler over a fixed 10 ms display window
//! and a 16-bin relative spectrum (0–4000 Hz, tallest bin normalized to 1.0):
//!
//! - 乐音 (musical tone): an analytic sum of integer harmonics of a fixed
//!   fundamental, so `sample(t) == sample(t + 1/f0)` exactly — periodic.
//! - 非乐音 (noise): a cached fixed-seed pseudo-random sample array (white,
//!   low-passed, high-passed or sparse decaying bursts) — aperiodic.
//!
//! The spectrum of musical examples is the discrete harmonic energy per bin;
//! the spectrum of noise examples is a smooth deterministic band-energy profile
//! (flat for white noise, low-pass for thunder, high-pass for chalk, high-leaning
//! broadband for glass) with a small fixed random ripple. This is a teaching
//! model (see the metadata note for simplifications).

use std::f64::consts::TAU;

use sci_core::SimRng;

use crate::tone_vs_noise::Example;

/// Display window length in seconds (10 ms, slowed down for the screen).
pub(crate) const WINDOW_SECONDS: f64 = 0.010;
/// Display window length in milliseconds.
pub(crate) const WINDOW_MS: f64 = 10.0;
/// Number of spectrum bins spanning 0–4000 Hz.
pub(crate) const SPECTRUM_BINS: usize = 16;
/// Width of one spectrum bin in Hz.
pub(crate) const SPECTRUM_BIN_HZ: f64 = 250.0;
/// Upper edge of the spectrum in Hz.
pub(crate) const SPECTRUM_MAX_HZ: f64 = 4000.0;
/// Display scroll speed in windows per second (one window every 4 s).
pub(crate) const SCROLL_HZ: f64 = 0.25;
/// Cached noise samples per 10 ms display window.
pub(crate) const NOISE_SAMPLES: usize = 1024;
/// Peak absolute amplitude of every normalized display waveform.
pub(crate) const PEAK_AMPLITUDE: f64 = 0.88;

/// Fundamental frequency of the tuning fork example (Hz).
pub(crate) const TUNING_FORK_HZ: f64 = 440.0;
/// Fundamental frequency of the violin example (Hz).
pub(crate) const VIOLIN_HZ: f64 = 440.0;
/// Fundamental frequency of the flute example (Hz).
pub(crate) const FLUTE_HZ: f64 = 440.0;
/// Fundamental frequency of the voice example (Hz).
pub(crate) const VOICE_HZ: f64 = 220.0;

/// Tuning fork: pure sine at the fundamental (clearest tone).
pub(crate) const TUNING_FORK_HARMONICS: &[(u32, f64)] = &[(1, 1.0)];
/// Violin: rich integer harmonics, all within 4000 Hz (9 × 440 = 3960 Hz).
pub(crate) const VIOLIN_HARMONICS: &[(u32, f64)] = &[
    (1, 1.0),
    (2, 0.55),
    (3, 0.42),
    (4, 0.30),
    (5, 0.24),
    (6, 0.17),
    (7, 0.13),
    (8, 0.10),
    (9, 0.08),
];
/// Flute: fundamental with weak upper harmonics (smooth wave).
pub(crate) const FLUTE_HARMONICS: &[(u32, f64)] = &[(1, 1.0), (2, 0.18), (3, 0.06)];
/// Voice 「啊」: harmonics shaped by formants (12 × 220 = 2640 Hz), periodic.
pub(crate) const VOICE_HARMONICS: &[(u32, f64)] = &[
    (1, 1.0),
    (2, 0.70),
    (3, 0.45),
    (4, 0.75),
    (5, 0.55),
    (6, 0.30),
    (7, 0.22),
    (8, 0.35),
    (9, 0.20),
    (10, 0.12),
    (11, 0.08),
    (12, 0.05),
];

/// Fixed random seeds (one per noise example, so every opening is identical).
const SEED_WHITE_NOISE: u64 = 0x5EED_0001;
const SEED_THUNDER: u64 = 0x5EED_0002;
const SEED_CHALK: u64 = 0x5EED_0003;
const SEED_GLASS: u64 = 0x5EED_0004;
/// Fixed seeds for the small deterministic ripple of each noise spectrum.
const SEED_SPECTRUM_WHITE: u64 = 0x5EED_1001;
const SEED_SPECTRUM_THUNDER: u64 = 0x5EED_1002;
const SEED_SPECTRUM_CHALK: u64 = 0x5EED_1003;
const SEED_SPECTRUM_GLASS: u64 = 0x5EED_1004;
/// Fixed seed for the inset's reference irregular trace.
pub(crate) const SEED_INSET_NOISE: u64 = 0x5EED_0A11;

/// Low-pass cutoff (Hz) shared by the thunder waveform and its spectrum shape.
const THUNDER_CUTOFF_HZ: f64 = 1400.0;
/// High-pass cutoff (Hz) for the chalk spectrum shape.
const CHALK_CUTOFF_HZ: f64 = 900.0;

/// Harmonic scan density used to normalize the display peak.
const PEAK_SCAN: usize = 4096;
/// Number of random impact bursts in the glass example.
const GLASS_BURSTS: usize = 6;
/// Samples per impact burst (3.75 ms at [`NOISE_SAMPLES`] / 10 ms).
const GLASS_BURST_LEN: usize = 384;

/// Fundamental frequency of a periodic (musical) example, or `None` for noise.
#[cfg(test)]
pub(crate) const fn fundamental_hz(example: Example) -> Option<f64> {
    match example {
        Example::TuningFork => Some(TUNING_FORK_HZ),
        Example::Violin => Some(VIOLIN_HZ),
        Example::Flute => Some(FLUTE_HZ),
        Example::Voice => Some(VOICE_HZ),
        Example::WhiteNoise | Example::Thunder | Example::Chalk | Example::Glass => None,
    }
}

/// A periodic sum of sine harmonics sharing one fundamental.
#[derive(Debug, Clone, PartialEq)]
struct Harmonics {
    /// Fundamental frequency in Hz (the common period is `1 / f0`).
    f0: f64,
    /// `(frequency_hz, amplitude)` sine components, all integer multiples of `f0`.
    partials: Vec<(f64, f64)>,
}

/// The source of an example's display waveform.
#[derive(Debug, Clone, PartialEq)]
enum Source {
    /// Periodic sum of harmonics (evaluated through the common fundamental period).
    Harmonics(Harmonics),
    /// Cached pseudo-random samples spanning one 10 ms window.
    Noise(Vec<f64>),
}

/// A single example's cached waveform source and normalized spectrum.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct WaveTable {
    source: Source,
    spectrum: [f64; SPECTRUM_BINS],
}

impl WaveTable {
    /// Builds the waveform source and spectrum for `example`.
    fn build(example: Example) -> Self {
        match example {
            Example::TuningFork => Self::from_harmonics(TUNING_FORK_HZ, TUNING_FORK_HARMONICS),
            Example::Violin => Self::from_harmonics(VIOLIN_HZ, VIOLIN_HARMONICS),
            Example::Flute => Self::from_harmonics(FLUTE_HZ, FLUTE_HARMONICS),
            Example::Voice => Self::from_harmonics(VOICE_HZ, VOICE_HARMONICS),
            Example::WhiteNoise => Self::from_noise(
                white_noise_samples(),
                noise_spectrum(SEED_SPECTRUM_WHITE, |_| 1.0),
            ),
            Example::Thunder => Self::from_noise(
                thunder_samples(),
                noise_spectrum(SEED_SPECTRUM_THUNDER, |freq| {
                    let r = freq / THUNDER_CUTOFF_HZ;
                    1.0 / (1.0 + r * r)
                }),
            ),
            Example::Chalk => Self::from_noise(
                chalk_samples(),
                noise_spectrum(SEED_SPECTRUM_CHALK, |freq| {
                    let r = freq / CHALK_CUTOFF_HZ;
                    let r2 = r * r;
                    r2 / (1.0 + r2)
                }),
            ),
            Example::Glass => Self::from_noise(
                glass_samples(),
                noise_spectrum(SEED_SPECTRUM_GLASS, |freq| {
                    0.40 + 0.60 * freq / SPECTRUM_MAX_HZ
                }),
            ),
        }
    }

    fn from_harmonics(f0: f64, partials: &[(u32, f64)]) -> Self {
        let raw: Vec<(f64, f64)> = partials
            .iter()
            .map(|&(k, amp)| (f0 * f64::from(k), amp))
            .collect();
        // Normalize the peak over the display window to PEAK_AMPLITUDE.
        let mut peak = 0.0_f64;
        for i in 0..PEAK_SCAN {
            let t = WINDOW_SECONDS * i as f64 / PEAK_SCAN as f64;
            let value: f64 = raw
                .iter()
                .map(|&(freq, amp)| amp * (TAU * freq * t).sin())
                .sum();
            peak = peak.max(value.abs());
        }
        let scale = if peak > 0.0 {
            PEAK_AMPLITUDE / peak
        } else {
            0.0
        };
        let harmonics: Vec<(f64, f64)> = raw
            .into_iter()
            .map(|(freq, amp)| (freq, amp * scale))
            .collect();
        // Musical spectrum: discrete harmonic energy per 250 Hz bin.
        let mut spectrum = [0.0_f64; SPECTRUM_BINS];
        for &(freq, amp) in &harmonics {
            let bin = ((freq / SPECTRUM_BIN_HZ).floor() as usize).min(SPECTRUM_BINS - 1);
            spectrum[bin] += amp * amp;
        }
        normalize_spectrum(&mut spectrum);
        Self {
            source: Source::Harmonics(Harmonics {
                f0,
                partials: harmonics,
            }),
            spectrum,
        }
    }

    fn from_noise(raw: Vec<f64>, mut spectrum: [f64; SPECTRUM_BINS]) -> Self {
        let mut peak = raw.iter().fold(0.0_f64, |m, &v| m.max(v.abs()));
        if !peak.is_finite() || peak <= 0.0 {
            peak = 1.0;
        }
        let scale = PEAK_AMPLITUDE / peak;
        let samples: Vec<f64> = raw.into_iter().map(|v| v * scale).collect();
        normalize_spectrum(&mut spectrum);
        Self {
            source: Source::Noise(samples),
            spectrum,
        }
    }

    /// Pure, deterministic waveform sample at `t_seconds` (periodic for musical
    /// examples, wrapped 10 ms table for noise). Non-finite times read as 0.
    pub(crate) fn sample(&self, t_seconds: f64) -> f64 {
        let t = if t_seconds.is_finite() {
            t_seconds
        } else {
            0.0
        };
        match &self.source {
            Source::Harmonics(harmonics) => {
                // Reduce once by the common period so every harmonic stays phase
                // consistent (and bounded) even for huge finite times.
                let t_mod = t.rem_euclid(1.0 / harmonics.f0);
                let mut sum = 0.0;
                for &(freq, amp) in &harmonics.partials {
                    sum += amp * (TAU * freq * t_mod).sin();
                }
                sum
            }
            Source::Noise(samples) => {
                let n = samples.len();
                if n == 0 {
                    return 0.0;
                }
                let phase = t.rem_euclid(WINDOW_SECONDS) / WINDOW_SECONDS;
                let pos = phase * n as f64;
                let floor = pos.floor();
                let i = (floor as usize) % n;
                let frac = pos - floor;
                let a = samples[i];
                let b = samples[(i + 1) % n];
                a + (b - a) * frac
            }
        }
    }

    /// Relative spectrum (16 bins, 0–4000 Hz, tallest bin = 1.0).
    pub(crate) fn spectrum(&self) -> &[f64; SPECTRUM_BINS] {
        &self.spectrum
    }
}

/// All eight cached example signals.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SignalBank {
    tables: [WaveTable; Example::COUNT],
}

impl SignalBank {
    /// Builds all example tables deterministically (fixed seeds, no state).
    pub(crate) fn new() -> Self {
        Self {
            tables: Example::ALL.map(WaveTable::build),
        }
    }

    pub(crate) fn table(&self, example: Example) -> &WaveTable {
        &self.tables[example.index()]
    }

    /// Pure sample of `example`'s display waveform at `t_seconds`.
    pub(crate) fn sample(&self, example: Example, t_seconds: f64) -> f64 {
        self.table(example).sample(t_seconds)
    }

    /// Relative spectrum of `example` (16 bins, 0–4000 Hz).
    pub(crate) fn spectrum(&self, example: Example) -> &[f64; SPECTRUM_BINS] {
        self.table(example).spectrum()
    }
}

/// Normalizes the spectrum so its largest finite entry is 1.0.
fn normalize_spectrum(spectrum: &mut [f64; SPECTRUM_BINS]) {
    let max = spectrum
        .iter()
        .filter(|v| v.is_finite())
        .fold(0.0_f64, |m, &v| m.max(v));
    if max > 0.0 {
        for v in spectrum.iter_mut() {
            *v = if v.is_finite() {
                (*v / max).clamp(0.0, 1.0)
            } else {
                0.0
            };
        }
    }
}

/// Deterministic band-energy spectrum for a noise example: `shape(freq)` is
/// evaluated at each bin center and multiplied by a small fixed random ripple
/// (0.94–1.06), then normalized so the tallest bin is 1.0.
fn noise_spectrum(seed: u64, shape: impl Fn(f64) -> f64) -> [f64; SPECTRUM_BINS] {
    let mut rng = SimRng::from_seed(seed);
    let mut spectrum = [0.0_f64; SPECTRUM_BINS];
    for (b, slot) in spectrum.iter_mut().enumerate() {
        let freq = (b as f64 + 0.5) * SPECTRUM_BIN_HZ;
        let ripple = 0.94 + 0.12 * rng.unit();
        *slot = shape(freq) * ripple;
    }
    spectrum
}

fn uniform_noise(seed: u64) -> Vec<f64> {
    let mut rng = SimRng::from_seed(seed);
    (0..NOISE_SAMPLES).map(|_| rng.unit() * 2.0 - 1.0).collect()
}

/// Cascaded one-pole low-pass filter (passes = 1, 2 or 3 poles).
fn one_pole_lowpass(input: &[f64], cutoff_hz: f64, passes: usize) -> Vec<f64> {
    let sample_rate = NOISE_SAMPLES as f64 / WINDOW_SECONDS;
    let alpha = 1.0 - (-TAU * cutoff_hz / sample_rate).exp();
    let mut data = input.to_vec();
    for _ in 0..passes {
        let mut y = data.first().copied().unwrap_or(0.0);
        for sample in &mut data {
            y += alpha * (*sample - y);
            *sample = y;
        }
    }
    data
}

/// White noise: raw uniform pseudo-random samples (broadband, flat spectrum).
fn white_noise_samples() -> Vec<f64> {
    uniform_noise(SEED_WHITE_NOISE)
}

/// Thunder: low-passed random samples (low-frequency rumbling).
fn thunder_samples() -> Vec<f64> {
    let raw = uniform_noise(SEED_THUNDER);
    one_pole_lowpass(&raw, THUNDER_CUTOFF_HZ, 1)
}

/// Chalk on a blackboard: high-passed random samples (harsh high frequencies).
fn chalk_samples() -> Vec<f64> {
    let raw = uniform_noise(SEED_CHALK);
    let low = one_pole_lowpass(&raw, CHALK_CUTOFF_HZ, 2);
    raw.iter()
        .zip(low.iter())
        .map(|(high, low)| high - low)
        .collect()
}

/// Glass breaking: a few sparse, decaying random impact bursts.
fn glass_samples() -> Vec<f64> {
    let mut rng = SimRng::from_seed(SEED_GLASS);
    let mut out = vec![0.0_f64; NOISE_SAMPLES];
    for _ in 0..GLASS_BURSTS {
        let center = (rng.range(0.04, 0.62) * NOISE_SAMPLES as f64) as usize;
        let sign = if rng.unit() < 0.5 { -1.0 } else { 1.0 };
        let amp = sign * rng.range(0.6, 1.0);
        let f1 = rng.range(1500.0, 3500.0);
        let f2 = rng.range(2300.0, 3900.0);
        let phase2 = rng.range(0.0, TAU);
        let tau = rng.range(0.00045, 0.0014);
        let grit_gain = rng.range(0.25, 0.5);
        let grit: Vec<f64> = (0..GLASS_BURST_LEN)
            .map(|_| rng.unit() * 2.0 - 1.0)
            .collect();
        let len = GLASS_BURST_LEN.min(NOISE_SAMPLES.saturating_sub(center));
        for (j, &grit_sample) in grit.iter().take(len).enumerate() {
            let dt = j as f64 / NOISE_SAMPLES as f64 * WINDOW_SECONDS;
            let env = (-dt / tau).exp();
            let value = amp
                * env
                * (0.55 * (TAU * f1 * dt).sin()
                    + 0.35 * (TAU * f2 * dt + phase2).sin()
                    + grit_gain * grit_sample);
            out[center + j] += value;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tone_vs_noise::Kind;

    fn bank() -> SignalBank {
        SignalBank::new()
    }

    /// Pearson correlation between x(t) and x(t + lag) over the display window.
    fn self_similarity(table: &WaveTable, lag_seconds: f64, samples: usize) -> f64 {
        let mut xy = 0.0;
        let mut xx = 0.0;
        let mut yy = 0.0;
        for i in 0..samples {
            let t = WINDOW_SECONDS * (i as f64 + 0.5) / samples as f64;
            let a = table.sample(t);
            let b = table.sample(t + lag_seconds);
            xy += a * b;
            xx += a * a;
            yy += b * b;
        }
        let denom = (xx * yy).sqrt();
        if denom > 0.0 { xy / denom } else { 0.0 }
    }

    #[test]
    fn musical_examples_repeat_at_their_pitch_period() {
        let bank = bank();
        for example in Example::ALL {
            let Some(f0) = fundamental_hz(example) else {
                continue;
            };
            let table = bank.table(example);
            let period = 1.0 / f0;
            for t in [0.0, 0.00037, 0.0011, 0.0041, 0.0089, -0.0023] {
                let a = table.sample(t);
                let b = table.sample(t + period);
                let c = table.sample(t + 3.0 * period);
                assert!(
                    (a - b).abs() < 1e-9,
                    "{example:?} t={t}: {a} vs {b} (period {period})"
                );
                assert!((a - c).abs() < 1e-9, "{example:?} t={t}: 3 periods");
                // A quarter or half a period away the wave is not constant.
                let quarter = (a - table.sample(t + 0.25 * period)).abs();
                let half = (a - table.sample(t + 0.5 * period)).abs();
                assert!(
                    quarter.max(half) > 1e-4,
                    "{example:?} t={t}: wave looks constant over a period"
                );
            }
        }
    }

    #[test]
    fn musical_waves_are_normalized_distinct_and_tuning_fork_is_pure_sine() {
        let bank = bank();
        let fork = bank.table(Example::TuningFork);
        for i in 0..200 {
            let t = WINDOW_SECONDS * i as f64 / 200.0;
            let expected = PEAK_AMPLITUDE * (TAU * TUNING_FORK_HZ * t).sin();
            assert!(
                (fork.sample(t) - expected).abs() < 1e-6,
                "tuning fork must be a pure 440 Hz sine"
            );
        }
        for example in [
            Example::TuningFork,
            Example::Violin,
            Example::Flute,
            Example::Voice,
        ] {
            let table = bank.table(example);
            let peak = (0..4096)
                .map(|i| table.sample(WINDOW_SECONDS * i as f64 / 4096.0).abs())
                .fold(0.0_f64, f64::max);
            assert!(
                (peak - PEAK_AMPLITUDE).abs() < 0.01,
                "{example:?} peak {peak}"
            );
        }
        // Flute is closer to a pure sine than the violin (weak upper harmonics).
        let error = |example: Example| -> f64 {
            let table = bank.table(example);
            (0..200)
                .map(|i| {
                    let t = WINDOW_SECONDS * i as f64 / 200.0;
                    let sine = PEAK_AMPLITUDE * (TAU * 440.0 * t).sin();
                    (table.sample(t) - sine).abs()
                })
                .sum::<f64>()
                / 200.0
        };
        assert!(error(Example::Flute) < error(Example::Violin));
        assert!(error(Example::Violin) > 0.02);
    }

    #[test]
    fn noise_examples_are_aperiodic_with_low_self_similarity() {
        let bank = bank();
        let lags = [1.0 / 440.0, 1.0 / 220.0, 1.0 / 660.0, 1.0 / 140.0];
        for example in Example::ALL {
            if example.info().kind != Kind::Noise {
                continue;
            }
            let table = bank.table(example);
            for lag in lags {
                let r = self_similarity(table, lag, 256);
                assert!(
                    r.abs() < 0.5,
                    "{example:?} lag {lag:.5}s: self-similarity {r}"
                );
            }
            // A periodic tone would have similarity ~1 at its own period; noise does not.
            assert!(
                self_similarity(table, 1.0 / 440.0, 256).abs() < 0.5,
                "{example:?} must not repeat at a musical period"
            );
            // Noise still has a real, non-degenerate peak.
            let peak = (0..4096)
                .map(|i| table.sample(WINDOW_SECONDS * i as f64 / 4096.0).abs())
                .fold(0.0_f64, f64::max);
            assert!(
                (peak - PEAK_AMPLITUDE).abs() < 0.01,
                "{example:?} peak {peak}"
            );
        }
        // Musical tones really do have similarity ~1 at their own period.
        let fork = bank.table(Example::TuningFork);
        assert!(self_similarity(fork, 1.0 / 440.0, 256) > 0.999);
        let voice = bank.table(Example::Voice);
        assert!(self_similarity(voice, 1.0 / 220.0, 256) > 0.999);
    }

    #[test]
    fn noise_examples_are_fixed_seed_deterministic_and_distinct() {
        let a = bank();
        let b = bank();
        assert_eq!(a, b);
        for example in Example::ALL {
            for t in [0.0, 0.0017, 0.0059, 0.0093] {
                assert_eq!(a.sample(example, t), b.sample(example, t));
            }
        }
        let noise_examples = [
            Example::WhiteNoise,
            Example::Thunder,
            Example::Chalk,
            Example::Glass,
        ];
        for (i, &first) in noise_examples.iter().enumerate() {
            for &second in &noise_examples[i + 1..] {
                let differs = (0..200).any(|k| {
                    let t = WINDOW_SECONDS * k as f64 / 200.0;
                    (a.sample(first, t) - a.sample(second, t)).abs() > 1e-3
                });
                assert!(differs, "{first:?} and {second:?} must differ");
            }
        }
        // Thunder is low-frequency dominated (smoother) than chalk (harsh highs).
        let roughness = |example: Example| -> f64 {
            (1..400)
                .map(|i| {
                    let t0 = WINDOW_SECONDS * (i - 1) as f64 / 400.0;
                    let t1 = WINDOW_SECONDS * i as f64 / 400.0;
                    (a.sample(example, t1) - a.sample(example, t0)).abs()
                })
                .sum::<f64>()
                / 399.0
        };
        assert!(
            roughness(Example::Thunder) < roughness(Example::Chalk),
            "thunder {} vs chalk {}",
            roughness(Example::Thunder),
            roughness(Example::Chalk)
        );
        // Glass is sparse: most samples sit near the zero line between bursts.
        let quiet = (0..500)
            .filter(|&i| {
                a.sample(Example::Glass, WINDOW_SECONDS * i as f64 / 500.0)
                    .abs()
                    < 0.05
            })
            .count();
        assert!(quiet > 100, "glass should have quiet gaps, quiet={quiet}");
    }

    #[test]
    fn spectra_are_finite_normalized_and_separate_tones_from_noise() {
        let bank = bank();
        for example in Example::ALL {
            let spectrum = bank.spectrum(example);
            assert!(
                spectrum
                    .iter()
                    .all(|v| v.is_finite() && (0.0..=1.0).contains(v)),
                "{example:?} spectrum must be finite and in 0..=1"
            );
            let max = spectrum.iter().fold(0.0_f64, |m, &v| m.max(v));
            assert!((max - 1.0).abs() < 1e-9, "{example:?} max {max}");
        }

        for example in Example::ALL {
            let spectrum = bank.spectrum(example);
            let kind = example.info().kind;
            let significant = spectrum.iter().filter(|&&v| v >= 0.20).count();
            let total: f64 = spectrum.iter().sum();
            let mut sorted: Vec<f64> = spectrum.to_vec();
            sorted.sort_by(|a, b| b.total_cmp(a));
            let top5: f64 = sorted.iter().take(5).sum();
            let top5_fraction = if total > 0.0 { top5 / total } else { 0.0 };
            if kind == Kind::Tone {
                assert!(
                    significant <= 5,
                    "{example:?}: musical tone should concentrate in <= 5 bins, got {significant}"
                );
                assert!(
                    top5_fraction >= 0.75,
                    "{example:?}: top-5 energy fraction {top5_fraction} < 0.75"
                );
            } else {
                assert!(
                    significant >= 8,
                    "{example:?}: broadband noise should raise >= 8 bins, got {significant}: {spectrum:?}"
                );
                assert!(
                    top5_fraction < 0.85,
                    "{example:?}: noise should not concentrate in 5 bins ({top5_fraction})"
                );
            }
        }
        // Tuning fork: exactly one nonzero bin (the 440 Hz fundamental, bin 1).
        let fork = bank.spectrum(Example::TuningFork);
        assert!((fork[1] - 1.0).abs() < 1e-9);
        assert_eq!(fork.iter().filter(|&&v| v > 1e-9).count(), 1);
        // Thunder leans low (bin 0 > bin 15); chalk leans high (bin 15 > bin 0).
        let thunder = bank.spectrum(Example::Thunder);
        assert!(thunder[0] > thunder[15]);
        let chalk = bank.spectrum(Example::Chalk);
        assert!(chalk[15] > chalk[0]);
    }

    #[test]
    fn sampling_is_safe_on_non_finite_and_extreme_times() {
        let bank = bank();
        for example in Example::ALL {
            let zero = bank.sample(example, 0.0);
            for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let value = bank.sample(example, bad);
                assert!(value.is_finite(), "{example:?} {bad} -> {value}");
                assert!((value - zero).abs() < 1e-12);
            }
            for extreme in [1e300, -1e300, f64::MAX, f64::MIN, -0.004] {
                let value = bank.sample(example, extreme);
                assert!(
                    value.is_finite() && value.abs() <= PEAK_AMPLITUDE + 1e-6,
                    "{example:?} t={extreme} -> {value}"
                );
            }
            assert_eq!(bank.spectrum(example).len(), SPECTRUM_BINS);
        }
    }
}
