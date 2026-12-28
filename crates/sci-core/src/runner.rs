//! Fixed-timestep simulation runner decoupled from the render frame rate.

use crate::sim::Simulation;

/// Fixed simulation timestep in seconds (120 Hz).
pub const FIXED_DT: f64 = 1.0 / 120.0;
/// Upper bound on simulation steps executed in one rendered frame.
pub const MAX_STEPS_PER_FRAME: usize = 32;
/// Upper bound on the real-time frame delta fed to [`SimRunner::advance`].
pub const MAX_FRAME_DT: f64 = 0.1;
/// Slowest supported playback speed.
pub const MIN_SPEED: f64 = 0.25;
/// Fastest supported playback speed.
pub const MAX_SPEED: f64 = 4.0;

/// Owns a simulation and advances it with a deterministic fixed timestep.
pub struct SimRunner {
    sim: Box<dyn Simulation>,
    paused: bool,
    speed: f64,
    accumulator: f64,
    sim_time: f64,
    seed: u64,
}

impl SimRunner {
    /// Wraps `sim` and immediately resets it with `seed`.
    pub fn new(mut sim: Box<dyn Simulation>, seed: u64) -> Self {
        sim.reset(seed);
        Self {
            sim,
            paused: false,
            speed: 1.0,
            accumulator: 0.0,
            sim_time: 0.0,
            seed,
        }
    }

    /// Immutable access to the simulation.
    pub fn sim(&self) -> &dyn Simulation {
        self.sim.as_ref()
    }

    /// Mutable access to the simulation (parameter updates, single step, ...).
    pub fn sim_mut(&mut self) -> &mut dyn Simulation {
        self.sim.as_mut()
    }

    /// Simulated time elapsed since the last reset, in seconds.
    pub fn sim_time(&self) -> f64 {
        self.sim_time
    }

    /// Whether simulation time is currently frozen.
    pub fn is_paused(&self) -> bool {
        self.paused
    }

    /// Toggles the paused state.
    pub fn toggle_paused(&mut self) {
        self.paused = !self.paused;
    }

    /// Sets the paused state explicitly.
    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
    }

    /// Current playback speed multiplier.
    pub fn speed(&self) -> f64 {
        self.speed
    }

    /// Sets the playback speed, clamped to `[MIN_SPEED, MAX_SPEED]`; non-finite input is ignored.
    pub fn set_speed(&mut self, speed: f64) {
        if speed.is_finite() {
            self.speed = speed.clamp(MIN_SPEED, MAX_SPEED);
        }
    }

    /// Advances the simulation by `wall_dt` real seconds scaled by the playback speed.
    ///
    /// Non-finite or non-positive `wall_dt` does nothing. Large deltas are clamped to
    /// [`MAX_FRAME_DT`], and at most [`MAX_STEPS_PER_FRAME`] steps run per call; any
    /// remaining backlog is dropped to avoid a death spiral.
    ///
    /// Returns the number of fixed steps executed.
    pub fn advance(&mut self, wall_dt: f64) -> usize {
        if self.paused || !wall_dt.is_finite() || wall_dt <= 0.0 {
            return 0;
        }
        let wall_dt = wall_dt.min(MAX_FRAME_DT);
        self.accumulator += wall_dt * self.speed;
        let mut steps = 0;
        while self.accumulator + FIXED_DT * 1e-6 >= FIXED_DT && steps < MAX_STEPS_PER_FRAME {
            self.sim.step(FIXED_DT);
            self.sim_time += FIXED_DT;
            self.accumulator = (self.accumulator - FIXED_DT).max(0.0);
            steps += 1;
        }
        if self.accumulator >= FIXED_DT {
            self.accumulator = 0.0;
        }
        steps
    }

    /// Executes exactly one fixed step regardless of the paused state.
    pub fn step_once(&mut self) {
        self.sim.step(FIXED_DT);
        self.sim_time += FIXED_DT;
    }

    /// Re-initialises the simulation with the original seed and clears time and backlog.
    pub fn reset(&mut self) {
        self.sim.reset(self.seed);
        self.accumulator = 0.0;
        self.sim_time = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::output::{Scene3D, SimMetadata, SimOutput};
    use crate::params::{ParamSet, ParamSpec};

    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    #[derive(Clone, Default)]
    struct StubStats {
        steps: Rc<Cell<usize>>,
        resets: Rc<RefCell<Vec<u64>>>,
    }

    struct StubSim {
        params: ParamSet,
        stats: StubStats,
    }

    impl StubSim {
        fn new(stats: StubStats) -> Self {
            let params = ParamSet::new(vec![ParamSpec {
                id: "x",
                label: "X",
                description: "",
                min: 0.0,
                max: 1.0,
                default: 0.5,
                step: 0.1,
                unit: "",
            }])
            .expect("valid spec");
            Self { params, stats }
        }
    }

    impl Simulation for StubSim {
        fn metadata(&self) -> SimMetadata {
            SimMetadata {
                id: "stub",
                title: "Stub",
                subject: crate::subject::Subject::Math,
                branch: "",
                tags: &[],
                summary: "",
                hint: "",
                note: "",
                canvas_hint: "",
            }
        }

        fn param_set(&self) -> &ParamSet {
            &self.params
        }

        fn param_set_mut(&mut self) -> &mut ParamSet {
            &mut self.params
        }

        fn reset(&mut self, seed: u64) {
            self.stats.resets.borrow_mut().push(seed);
            self.stats.steps.set(0);
        }

        fn step(&mut self, dt: f64) {
            assert!(dt > 0.0 && dt.is_finite());
            self.stats.steps.set(self.stats.steps.get() + 1);
        }

        fn output(&self) -> SimOutput {
            SimOutput {
                scene: Scene3D::default(),
                ..SimOutput::default()
            }
        }
    }

    fn runner() -> (SimRunner, StubStats) {
        let stats = StubStats::default();
        let runner = SimRunner::new(Box::new(StubSim::new(stats.clone())), 42);
        (runner, stats)
    }

    #[test]
    fn default_actions_are_empty_and_reject_unknown_ids() {
        use crate::error::SimError;
        let mut sim = StubSim::new(StubStats::default());
        assert!(sim.actions().is_empty());
        assert_eq!(
            sim.trigger_action("shake"),
            Err(SimError::UnknownAction("shake".to_owned()))
        );
    }

    #[test]
    fn fixed_timestep_accumulates() {
        let (mut r, stats) = runner();
        assert_eq!(r.advance(0.05), 6);
        assert_eq!(stats.steps.get(), 6);
        assert!((r.sim_time() - 6.0 * FIXED_DT).abs() < 1e-12);
        assert_eq!(r.advance(1.0 / 120.0), 1);
    }

    #[test]
    fn speed_scales_steps() {
        let (mut r, _) = runner();
        r.set_speed(2.0);
        assert_eq!(r.advance(0.05), 12);
        r.set_speed(100.0);
        assert_eq!(r.speed(), MAX_SPEED);
        r.set_speed(f64::NAN);
        assert_eq!(r.speed(), MAX_SPEED);
        r.set_speed(0.0);
        assert_eq!(r.speed(), MIN_SPEED);
    }

    #[test]
    fn pause_and_invalid_dt_do_nothing() {
        let (mut r, _) = runner();
        assert_eq!(r.advance(f64::NAN), 0);
        assert_eq!(r.advance(f64::INFINITY), 0);
        assert_eq!(r.advance(-1.0), 0);
        assert_eq!(r.advance(0.0), 0);
        r.set_paused(true);
        assert_eq!(r.advance(0.5), 0);
        r.toggle_paused();
        assert!(!r.is_paused());
        assert_eq!(r.advance(0.01), 1);
    }

    #[test]
    fn drops_backlog_after_step_cap() {
        let (mut r, stats) = runner();
        r.set_speed(MAX_SPEED);
        assert_eq!(r.advance(10.0), MAX_STEPS_PER_FRAME);
        assert_eq!(stats.steps.get(), MAX_STEPS_PER_FRAME);
        assert_eq!(r.advance(0.0), 0);
        assert_eq!(stats.steps.get(), MAX_STEPS_PER_FRAME);
    }

    #[test]
    fn step_once_and_reset() {
        let (mut r, stats) = runner();
        r.step_once();
        r.step_once();
        assert_eq!(stats.steps.get(), 2);
        assert!((r.sim_time() - 2.0 * FIXED_DT).abs() < 1e-12);
        r.reset();
        assert_eq!(stats.steps.get(), 0);
        assert_eq!(r.sim_time(), 0.0);
        assert_eq!(*stats.resets.borrow(), vec![42, 42]);
    }
}
