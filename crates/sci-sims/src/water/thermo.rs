//! Energy-based thermodynamics of water at 1 atm.
//!
//! A single state variable `q` (heat per gram, J/g, with `q = 0` at absolute
//! zero, −273.15 °C) maps monotonically to temperature and solid/liquid/gas
//! fractions. Phase-change plateaus at 0 °C and 100 °C emerge from the real
//! specific heats and latent heats.
//! Reference values: c_ice = 2.09, c_water = 4.18, c_steam = 2.01 J/(g·K),
//! L_fusion = 333.5 J/g, L_vaporization = 2256 J/g.

/// Number of simulated water molecules.
pub const NUM_MOLECULES: usize = 1600;
/// Lowest modelled temperature: absolute zero (°C).
pub const T_MIN_C: f64 = -273.15;
/// Highest modelled temperature (°C).
pub const T_MAX_C: f64 = 140.0;
/// Initial temperature of the simulation (°C).
pub const T_INITIAL_C: f64 = -15.0;
/// Melting point at 1 atm (°C).
pub const MELT_C: f64 = 0.0;
/// Boiling point at 1 atm (°C).
pub const BOIL_C: f64 = 100.0;
/// Specific heat capacity of ice, J/(g·K).
pub const C_ICE: f64 = 2.09;
/// Specific heat capacity of liquid water, J/(g·K).
pub const C_WATER: f64 = 4.18;
/// Specific heat capacity of steam, J/(g·K).
pub const C_STEAM: f64 = 2.01;
/// Latent heat of fusion, J/g.
pub const L_FUSION: f64 = 333.5;
/// Latent heat of vaporization at 100 °C, J/g.
pub const L_VAPOR: f64 = 2256.0;
/// Heating power at `|heat| = 1`, J/(g·s). Full −20->140 °C cycle takes ≈ 60 s at 1×.
pub const HEAT_POWER: f64 = 52.0;

/// Heat needed to warm ice from absolute zero to 0 °C, J/g.
pub const Q_ICE_WARM: f64 = C_ICE * (MELT_C - T_MIN_C);
/// Heat at the end of melting, J/g.
pub const Q_MELT_END: f64 = Q_ICE_WARM + L_FUSION;
/// Heat at the end of warming liquid water to 100 °C, J/g.
pub const Q_WATER_WARM_END: f64 = Q_MELT_END + C_WATER * (BOIL_C - MELT_C);
/// Heat at the end of boiling, J/g.
pub const Q_BOIL_END: f64 = Q_WATER_WARM_END + L_VAPOR;
/// Maximum stored heat (140 °C steam), J/g.
pub const Q_MAX: f64 = Q_BOIL_END + C_STEAM * (T_MAX_C - BOIL_C);

/// Integer molecule counts per phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhaseCounts {
    /// Molecules in the solid (ice) phase.
    pub solid: usize,
    /// Molecules in the liquid phase.
    pub liquid: usize,
    /// Molecules in the gas (vapour) phase.
    pub gas: usize,
}

/// Qualitative stage of the heating/cooling process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhaseStage {
    /// Ice below the melting point.
    SolidIce,
    /// Melting plateau at 0 °C.
    Melting,
    /// Liquid water between 0 °C and 100 °C.
    LiquidWater,
    /// Boiling plateau at 100 °C.
    Boiling,
    /// Steam above the boiling point.
    Steam,
}

/// Complete thermodynamic state derived from stored heat `q`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThermoState {
    /// Heat content (J/g), clamped into `[0, Q_MAX]`.
    pub q: f64,
    /// Temperature in °C.
    pub temperature_c: f64,
    /// Solid fraction in `[0, 1]`.
    pub solid_fraction: f64,
    /// Liquid fraction in `[0, 1]`.
    pub liquid_fraction: f64,
    /// Gas fraction in `[0, 1]`.
    pub gas_fraction: f64,
}

impl ThermoState {
    /// Maps stored heat to temperature and phase fractions (piecewise linear, continuous).
    ///
    /// Non-finite `q` is treated as 0; out-of-range values are clamped.
    pub fn from_q(q: f64) -> Self {
        let q = if q.is_finite() {
            q.clamp(0.0, Q_MAX)
        } else {
            0.0
        };
        if q <= Q_ICE_WARM {
            Self {
                q,
                temperature_c: T_MIN_C + q / C_ICE,
                solid_fraction: 1.0,
                liquid_fraction: 0.0,
                gas_fraction: 0.0,
            }
        } else if q <= Q_MELT_END {
            let melted = ((q - Q_ICE_WARM) / L_FUSION).clamp(0.0, 1.0);
            Self {
                q,
                temperature_c: MELT_C,
                solid_fraction: 1.0 - melted,
                liquid_fraction: melted,
                gas_fraction: 0.0,
            }
        } else if q <= Q_WATER_WARM_END {
            Self {
                q,
                temperature_c: MELT_C + (q - Q_MELT_END) / C_WATER,
                solid_fraction: 0.0,
                liquid_fraction: 1.0,
                gas_fraction: 0.0,
            }
        } else if q <= Q_BOIL_END {
            let vaporized = ((q - Q_WATER_WARM_END) / L_VAPOR).clamp(0.0, 1.0);
            Self {
                q,
                temperature_c: BOIL_C,
                solid_fraction: 0.0,
                liquid_fraction: 1.0 - vaporized,
                gas_fraction: vaporized,
            }
        } else {
            Self {
                q,
                temperature_c: BOIL_C + (q - Q_BOIL_END) / C_STEAM,
                solid_fraction: 0.0,
                liquid_fraction: 0.0,
                gas_fraction: 1.0,
            }
        }
    }

    /// Heat content of the initial state (−15 °C ice), J/g.
    pub fn q_initial() -> f64 {
        (T_INITIAL_C - T_MIN_C) * C_ICE
    }

    /// Qualitative stage at the current heat content.
    pub fn stage(&self) -> PhaseStage {
        if self.q <= Q_ICE_WARM {
            PhaseStage::SolidIce
        } else if self.q < Q_MELT_END {
            PhaseStage::Melting
        } else if self.q <= Q_WATER_WARM_END {
            PhaseStage::LiquidWater
        } else if self.q < Q_BOIL_END {
            PhaseStage::Boiling
        } else {
            PhaseStage::Steam
        }
    }

    /// Integer phase counts for `total` molecules; counts always sum to `total`.
    pub fn counts(&self, total: usize) -> PhaseCounts {
        let n = total as f64;
        let solid = ((n * self.solid_fraction).round() as usize).min(total);
        let gas = ((n * self.gas_fraction).round() as usize).min(total - solid);
        let liquid = total - solid - gas;
        PhaseCounts { solid, liquid, gas }
    }
}

/// Integrates stored heat with heater power `heat  in  [-1, 1]` over `dt` seconds.
///
/// Non-finite `heat`, non-finite or non-positive `dt` leave the (sanitized) heat unchanged.
pub fn advance_q(q: f64, heat: f64, dt: f64) -> f64 {
    let q = if q.is_finite() {
        q.clamp(0.0, Q_MAX)
    } else {
        0.0
    };
    if !heat.is_finite() || !dt.is_finite() || dt <= 0.0 {
        return q;
    }
    let heat = heat.clamp(-1.0, 1.0);
    (q + heat * HEAT_POWER * dt).clamp(0.0, Q_MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: f64, b: f64, eps: f64) -> bool {
        (a - b).abs() <= eps
    }

    #[test]
    fn boundary_states_use_real_constants() {
        assert!(approx(Q_ICE_WARM, 570.8835, 1e-6));
        assert!(approx(Q_MELT_END, 904.3835, 1e-6));
        assert!(approx(Q_WATER_WARM_END, 1322.3835, 1e-6));
        assert!(approx(Q_BOIL_END, 3578.3835, 1e-6));
        assert!(approx(Q_MAX, 3658.7835, 1e-6));
        assert!(approx(ThermoState::q_initial(), 539.5335, 1e-6));

        let s = ThermoState::from_q(0.0);
        assert!(approx(s.temperature_c, T_MIN_C, 1e-9));
        assert!(approx(s.temperature_c, -273.15, 1e-9));
        assert_eq!(s.solid_fraction, 1.0);

        let s = ThermoState::from_q(ThermoState::q_initial());
        assert!(approx(s.temperature_c, -15.0, 1e-9));
        assert_eq!(s.solid_fraction, 1.0);

        let s = ThermoState::from_q(Q_ICE_WARM * 0.5);
        assert!(approx(s.temperature_c, -273.15 + 136.575, 1e-6));
        assert_eq!(s.solid_fraction, 1.0);

        let s = ThermoState::from_q(Q_ICE_WARM);
        assert!(approx(s.temperature_c, 0.0, 1e-9));
        assert_eq!(s.solid_fraction, 1.0);
        assert_eq!(s.stage(), PhaseStage::SolidIce);

        let s = ThermoState::from_q(Q_ICE_WARM + L_FUSION * 0.5);
        assert!(approx(s.temperature_c, 0.0, 1e-9));
        assert!(approx(s.solid_fraction, 0.5, 1e-9));
        assert!(approx(s.liquid_fraction, 0.5, 1e-9));
        assert_eq!(s.stage(), PhaseStage::Melting);

        let s = ThermoState::from_q(Q_MELT_END);
        assert!(approx(s.temperature_c, 0.0, 1e-9));
        assert_eq!(s.liquid_fraction, 1.0);
        assert_eq!(s.stage(), PhaseStage::LiquidWater);

        let s = ThermoState::from_q(Q_MELT_END + 209.0);
        assert!(approx(s.temperature_c, 50.0, 1e-9));
        assert_eq!(s.liquid_fraction, 1.0);

        let s = ThermoState::from_q(Q_WATER_WARM_END);
        assert!(approx(s.temperature_c, 100.0, 1e-9));
        assert_eq!(s.liquid_fraction, 1.0);
        assert_eq!(s.stage(), PhaseStage::LiquidWater);

        let s = ThermoState::from_q(Q_WATER_WARM_END + L_VAPOR * 0.5);
        assert!(approx(s.temperature_c, 100.0, 1e-9));
        assert!(approx(s.liquid_fraction, 0.5, 1e-9));
        assert!(approx(s.gas_fraction, 0.5, 1e-9));
        assert_eq!(s.stage(), PhaseStage::Boiling);

        let s = ThermoState::from_q(Q_BOIL_END);
        assert!(approx(s.temperature_c, 100.0, 1e-9));
        assert_eq!(s.gas_fraction, 1.0);
        assert_eq!(s.stage(), PhaseStage::Steam);

        let s = ThermoState::from_q(Q_MAX);
        assert!(approx(s.temperature_c, 140.0, 1e-9));
        assert_eq!(s.gas_fraction, 1.0);
    }

    #[test]
    fn sweep_is_monotonic_and_consistent() {
        let mut prev_t = f64::NEG_INFINITY;
        for step in 0..=2000 {
            let q = Q_MAX * step as f64 / 2000.0;
            let s = ThermoState::from_q(q);
            assert!(s.temperature_c >= prev_t - 1e-9);
            prev_t = s.temperature_c;
            assert!(s.solid_fraction >= 0.0 && s.solid_fraction <= 1.0);
            assert!(s.liquid_fraction >= 0.0 && s.liquid_fraction <= 1.0);
            assert!(s.gas_fraction >= 0.0 && s.gas_fraction <= 1.0);
            assert!(approx(
                s.solid_fraction + s.liquid_fraction + s.gas_fraction,
                1.0,
                1e-9
            ));
        }
        assert_eq!(ThermoState::from_q(-100.0).q, 0.0);
        assert_eq!(ThermoState::from_q(1e12).q, Q_MAX);
        assert_eq!(ThermoState::from_q(f64::NAN).q, 0.0);
        assert_eq!(ThermoState::from_q(f64::INFINITY).q, 0.0);
    }

    #[test]
    fn counts_always_sum_to_total() {
        for step in 0..=400 {
            let q = Q_MAX * step as f64 / 400.0;
            let c = ThermoState::from_q(q).counts(NUM_MOLECULES);
            assert_eq!(c.solid + c.liquid + c.gas, NUM_MOLECULES);
        }
        let all_solid = ThermoState::from_q(Q_ICE_WARM * 0.5).counts(NUM_MOLECULES);
        assert_eq!(
            all_solid,
            PhaseCounts {
                solid: 1600,
                liquid: 0,
                gas: 0
            }
        );
        let half = ThermoState::from_q(Q_ICE_WARM + L_FUSION * 0.5).counts(NUM_MOLECULES);
        assert_eq!(
            half,
            PhaseCounts {
                solid: 800,
                liquid: 800,
                gas: 0
            }
        );
        let half_gas = ThermoState::from_q(Q_WATER_WARM_END + L_VAPOR * 0.25).counts(1600);
        assert_eq!(
            half_gas,
            PhaseCounts {
                solid: 0,
                liquid: 1200,
                gas: 400
            }
        );
        let all_gas = ThermoState::from_q(Q_BOIL_END).counts(NUM_MOLECULES);
        assert_eq!(
            all_gas,
            PhaseCounts {
                solid: 0,
                liquid: 0,
                gas: 1600
            }
        );
    }

    #[test]
    fn advance_q_respects_clamps_and_pacing() {
        let q0 = ThermoState::q_initial();
        assert!(approx(advance_q(q0, 0.0, 1.0), q0, 1e-12));
        assert!(approx(advance_q(q0, 1.0, 1.0), q0 + HEAT_POWER, 1e-12));
        assert!(approx(
            advance_q(q0, -1.0, 1.0),
            (q0 - HEAT_POWER).max(0.0),
            1e-12
        ));
        assert_eq!(advance_q(q0, 5.0, 100.0), Q_MAX);
        assert_eq!(advance_q(q0, -5.0, 100.0), 0.0);
        assert_eq!(advance_q(q0, f64::NAN, 1.0), q0);
        assert_eq!(advance_q(q0, 1.0, f64::NAN), q0);
        assert_eq!(advance_q(q0, 1.0, 0.0), q0);
        assert_eq!(advance_q(f64::NAN, 0.0, 1.0), 0.0);

        // Starting from the default −15 °C ice, heating to 140 °C at full power
        // takes about 60 s; cooling from −15 °C to absolute zero takes ~10.4 s.
        let heating_time = (Q_MAX - ThermoState::q_initial()) / HEAT_POWER;
        assert!(approx(heating_time, 59.99, 0.05));
        let cooling_to_zero_time = ThermoState::q_initial() / HEAT_POWER;
        assert!(approx(cooling_to_zero_time, 10.38, 0.05));
        // From absolute zero to 140 °C takes Q_MAX / HEAT_POWER seconds.
        assert!(approx(Q_MAX / HEAT_POWER, 70.36, 0.05));

        // Heating then cooling at full power reaches both clamps (absolute zero).
        let mut q = q0;
        for _ in 0..6020 {
            q = advance_q(q, 1.0, 0.01);
        }
        assert_eq!(q, Q_MAX);
        for _ in 0..8000 {
            q = advance_q(q, -1.0, 0.01);
        }
        assert_eq!(q, 0.0);
    }
}
