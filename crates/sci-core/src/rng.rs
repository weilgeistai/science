//! Deterministic random numbers for simulations.

use rand::rngs::SmallRng;
use rand::{Rng, SeedableRng};

use crate::geom::Vec3;

/// A small, seedable PRNG wrapper with simulation-friendly helpers.
#[derive(Debug, Clone)]
pub struct SimRng {
    rng: SmallRng,
}

impl SimRng {
    /// Creates a deterministic generator from a 64-bit seed.
    pub fn from_seed(seed: u64) -> Self {
        Self {
            rng: SmallRng::seed_from_u64(seed),
        }
    }

    /// Uniform float in `[0, 1)`.
    pub fn unit(&mut self) -> f64 {
        self.rng.random::<f64>()
    }

    /// Uniform float in `[0, 1)` with `f32` precision.
    pub fn unit_f32(&mut self) -> f32 {
        self.unit() as f32
    }

    /// Uniform float in `[-1, 1)`.
    pub fn signed(&mut self) -> f32 {
        self.unit_f32() * 2.0 - 1.0
    }

    /// Uniform float in `[lo, hi]`; returns `lo` (or 0) when the range is empty or non-finite.
    pub fn range(&mut self, lo: f64, hi: f64) -> f64 {
        if !lo.is_finite() || !hi.is_finite() || hi <= lo {
            return if lo.is_finite() { lo } else { 0.0 };
        }
        lo + (hi - lo) * self.unit()
    }

    /// Uniformly distributed unit vector on the sphere.
    pub fn unit_vec3(&mut self) -> Vec3 {
        let z = self.range(-1.0, 1.0) as f32;
        let angle = (self.unit() * std::f64::consts::TAU) as f32;
        let r = (1.0 - z * z).max(0.0).sqrt();
        Vec3::new(r * angle.cos(), r * angle.sin(), z)
    }

    /// Standard normal random number (Box–Muller).
    pub fn gaussian(&mut self) -> f32 {
        let u1 = self.unit().max(1e-12);
        let u2 = self.unit();
        ((-2.0 * u1.ln()).sqrt() * (std::f64::consts::TAU * u2).cos()) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_sequence() {
        let mut a = SimRng::from_seed(7);
        let mut b = SimRng::from_seed(7);
        let mut c = SimRng::from_seed(8);
        let seq_a: Vec<f64> = (0..8).map(|_| a.unit()).collect();
        let seq_b: Vec<f64> = (0..8).map(|_| b.unit()).collect();
        let mut c_seq = Vec::new();
        for _ in 0..8 {
            c_seq.push(c.unit());
        }
        assert_eq!(seq_a, seq_b);
        assert_ne!(seq_a, c_seq);
        assert!(seq_a.iter().all(|v| (0.0..1.0).contains(v)));
    }

    #[test]
    fn ranges_and_helpers_are_safe() {
        let mut rng = SimRng::from_seed(1);
        for _ in 0..100 {
            let v = rng.range(-2.0, 5.0);
            assert!((-2.0..=5.0).contains(&v));
            let u = rng.unit_vec3();
            assert!((u.length() - 1.0).abs() < 1e-4);
            assert!(u.is_finite());
            assert!(rng.gaussian().is_finite());
        }
        assert_eq!(rng.range(3.0, 1.0), 3.0);
        assert_eq!(rng.range(f64::NAN, 1.0), 0.0);
        assert_eq!(rng.range(1.0, f64::INFINITY), 1.0);
    }
}
