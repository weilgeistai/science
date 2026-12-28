//! Application shell: screens, catalog loading and the per-frame loop.

use std::time::Instant;

use eframe::CreationContext;
use egui::{RichText, Ui};
use sci_core::{CameraPreset, SimRunner, Subject};
use sci_sims::{SimDescriptor, catalog};
use sci_viz::theme::TITLE_COLOR;
use sci_viz::{InsetView, Scene3DView};

use crate::audio::AudioEngine;
use crate::{home, simulation};

pub(crate) const SIM_SEED: u64 = 0x5EED_1234;

/// An active simulation session, created when entering a simulation from the main menu.
pub(crate) struct SimSession {
    pub(crate) runner: SimRunner,
    pub(crate) view: Scene3DView,
    pub(crate) inset_view: InsetView,
    /// Independent orbit cameras for optional side panels (e.g. the
    /// geocentric sub-view next to the heliocentric main view).
    pub(crate) panel_views: Vec<Scene3DView>,
    /// Camera preset last applied to the main view. When a simulation's
    /// preferred view depends on its parameters (e.g. DNA length, tunnel
    /// width), the screen re-applies the new preset on the next frame.
    pub(crate) view_preset: Option<CameraPreset>,
}

impl SimSession {
    pub(crate) fn new(descriptor: &SimDescriptor) -> Self {
        let runner = SimRunner::new((descriptor.factory)(), SIM_SEED);
        let mut view = Scene3DView::default();
        let view_preset = runner.sim().initial_view();
        if let Some(preset) = view_preset {
            view.set_reset_camera(sci_viz::Camera3D::from_preset(preset));
        }
        Self {
            runner,
            view,
            inset_view: InsetView::default(),
            panel_views: Vec::new(),
            view_preset,
        }
    }
}

/// Which top-level screen is visible.
pub(crate) enum Screen {
    /// Main menu grouped by subject.
    Home,
    /// One running simulation.
    Simulation(Box<SimSession>),
}

/// Top-level application state.
pub struct ScienceApp {
    catalog: Vec<SimDescriptor>,
    selected_subject: Option<Subject>,
    screen: Screen,
    last_frame: Instant,
    load_error: Option<String>,
    /// Audio output, created lazily once a simulation asks for sound.
    audio: Option<AudioEngine>,
    /// Whether opening the audio device has already been attempted.
    ///
    /// Opening a device is slow and may fail (no device, headless CI), so it
    /// is tried at most once per session instead of on every frame.
    audio_attempted: bool,
}

impl ScienceApp {
    /// Builds the application, installs the bundled CJK font and loads the catalog.
    pub fn new(cc: &CreationContext<'_>) -> Self {
        install_fonts(&cc.egui_ctx);
        let catalog = catalog();
        let load_error = if catalog.is_empty() {
            Some("暂时没有可用的模拟。".to_owned())
        } else {
            None
        };
        Self {
            catalog,
            selected_subject: None,
            screen: Screen::Home,
            last_frame: Instant::now(),
            load_error,
            audio: None,
            audio_attempted: false,
        }
    }
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "cjk_kuaile".to_owned(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/fonts/ZCOOLKuaiLe-Regular.ttf"
        ))),
    );
    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .push("cjk_kuaile".to_owned());
    fonts
        .families
        .entry(egui::FontFamily::Monospace)
        .or_default()
        .push("cjk_kuaile".to_owned());
    ctx.set_fonts(fonts);
    ctx.set_visuals(egui::Visuals::dark());
}

/// Starts the audio engine at most once per session.
///
/// Opening a device is slow and may fail (no device, headless CI), so the
/// attempt is latched: once made, it is never retried — whether it succeeded
/// (the engine in `audio` is kept) or failed (`audio` stays `None` and the
/// session stays silent).
fn ensure_audio_started<E>(
    audio: &mut Option<E>,
    attempted: &mut bool,
    start: impl FnOnce() -> Option<E>,
) {
    if !*attempted {
        *attempted = true;
        *audio = start();
    }
}

impl eframe::App for ScienceApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let now = Instant::now();
        let dt = (now - self.last_frame).as_secs_f64();
        self.last_frame = now;
        ui.ctx().request_repaint();

        if let Some(error) = &self.load_error {
            egui::CentralPanel::default_margins().show(ui, |ui| {
                ui.centered_and_justified(|ui| {
                    ui.label(RichText::new(error).size(18.0).color(TITLE_COLOR));
                });
            });
            return;
        }

        let Self {
            catalog,
            selected_subject,
            screen,
            last_frame,
            audio,
            audio_attempted,
            ..
        } = self;
        let mut transition = None;
        match &mut *screen {
            Screen::Home => {
                if let Some(index) = home::show(ui, catalog, selected_subject)
                    && let Some(descriptor) = catalog.get(index)
                {
                    transition = Some(Screen::Simulation(Box::new(SimSession::new(descriptor))));
                }
            }
            Screen::Simulation(session) => {
                if simulation::show(ui, session, dt) {
                    transition = Some(Screen::Home);
                }
                if let Some(state) = session.runner.sim().sound() {
                    // Open the device at most once per session; retrying every
                    // frame would stall the UI on machines without audio.
                    ensure_audio_started(audio, audio_attempted, AudioEngine::start);
                    if let Some(engine) = audio.as_ref() {
                        engine.set_tones(&state.tones);
                    }
                } else if let Some(engine) = audio.as_ref() {
                    engine.silence();
                }
            }
        }
        if let Some(next) = transition {
            // Always silence before switching screens.
            if let Some(engine) = audio.as_ref() {
                engine.silence();
            }
            *screen = next;
            // Avoid a large dt spike on the first frame after switching screens.
            *last_frame = Instant::now();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::collections::HashSet;

    #[test]
    fn audio_start_failure_is_latched_for_the_session() {
        // Simulates a machine without an audio device.
        let attempts = Cell::new(0_usize);
        let start = || {
            attempts.set(attempts.get() + 1);
            None::<()>
        };
        let mut audio = None;
        let mut attempted = false;
        // One "frame" with a sounding simulation per call: the device must
        // be opened once, never retried every frame.
        ensure_audio_started(&mut audio, &mut attempted, start);
        ensure_audio_started(&mut audio, &mut attempted, start);
        ensure_audio_started(&mut audio, &mut attempted, start);
        assert_eq!(attempts.get(), 1, "打开失败后不得每帧重试");
        assert!(attempted);
        assert!(audio.is_none());
    }

    #[test]
    fn audio_start_success_keeps_the_engine_without_restarting() {
        let attempts = Cell::new(0_usize);
        let start = || {
            attempts.set(attempts.get() + 1);
            Some(())
        };
        let mut audio = None;
        let mut attempted = false;
        ensure_audio_started(&mut audio, &mut attempted, start);
        ensure_audio_started(&mut audio, &mut attempted, start);
        assert_eq!(attempts.get(), 1, "成功后也不得重启引擎");
        assert_eq!(audio, Some(()));
    }

    #[test]
    fn bundled_font_is_present_and_loads() {
        let bytes = include_bytes!("../assets/fonts/ZCOOLKuaiLe-Regular.ttf");
        assert!(bytes.len() > 100_000);
        let ctx = egui::Context::default();
        install_fonts(&ctx);
    }

    #[test]
    fn catalog_metadata_is_valid_and_matches_factories() {
        let catalog = catalog();
        assert!(!catalog.is_empty());
        let mut ids = HashSet::new();
        for descriptor in &catalog {
            let meta = descriptor.metadata;
            assert!(ids.insert(meta.id), "duplicate simulation id: {}", meta.id);
            assert!(!meta.title.is_empty());
            assert!(!meta.branch.is_empty());
            assert!(!meta.summary.is_empty());
            assert!(!meta.hint.is_empty());
            assert!(!meta.note.is_empty());
            assert!(!meta.canvas_hint.is_empty());
            let sim = (descriptor.factory)();
            assert_eq!(sim.metadata(), meta, "factory metadata must match catalog");
        }
        let first = &catalog[0];
        assert_eq!(first.metadata.id, "water");
        assert_eq!(first.metadata.subject, Subject::Physics);
        assert_eq!(first.metadata.branch, "热学 (Thermal Physics)");
        assert!(first.metadata.tags.contains(&"化学 (chemistry)"));
    }
}
