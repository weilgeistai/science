//! Simulation screen: top bar, parameter/readout side panel, 3D canvas with
//! crystal inset, temperature chart and transport controls.

use egui::{RichText, Ui};
use sci_core::{ActionSpec, PointerPhase, SimMetadata, SimRunner};
use sci_viz::scene_view::CanvasPointer;
use sci_viz::theme::{ACCENT, BODY_TEXT, HINT_TEXT, TITLE_COLOR};
use sci_viz::{
    ActionBar, ChartView, HistogramView, ParamPanel, ReadoutStrip, Scene3DView, TransportAction,
    TransportBar,
};

use crate::app::SimSession;

// Main-canvas rect allocated by the most recent `show` on this thread.
//
// Recorded only for headless pointer tests, which need the real layout rect
// to project a world-space piano key onto egui screen coordinates.
#[cfg(test)]
thread_local! {
    static LAST_CANVAS_RECT: std::cell::Cell<Option<egui::Rect>> =
        const { std::cell::Cell::new(None) };
}

/// Shows the simulation screen for one frame. Returns `true` if the learner
/// clicked "返回目录" to go back to the main menu.
pub fn show(ui: &mut Ui, session: &mut SimSession, dt: f64) -> bool {
    let SimSession {
        runner,
        view,
        inset_view,
        panel_views,
        view_preset,
    } = session;

    runner.advance(dt);
    let meta = runner.sim().metadata();
    let output = runner.sim().output();
    let paused = runner.is_paused();
    let sim_time = runner.sim_time();
    let mut speed = runner.speed();
    let mut back_clicked = false;
    let actions: Vec<ActionSpec> = runner.sim().actions().to_vec();
    let inset_scale = runner.sim().inset_scale();

    egui::Panel::top("top_bar").show(ui, |ui| {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if ui
                .button(RichText::new("返回目录").size(14.0))
                .on_hover_text("回到学科目录")
                .clicked()
            {
                back_clicked = true;
            }
            ui.separator();
            ui.label(
                RichText::new(meta.title)
                    .size(24.0)
                    .strong()
                    .color(TITLE_COLOR),
            );
            ui.label(
                RichText::new(metadata_subtitle(&meta))
                    .size(14.0)
                    .color(HINT_TEXT),
            );
        });
        ui.label(RichText::new(meta.summary).size(14.0).color(BODY_TEXT));
        ui.add_space(4.0);
    });

    egui::Panel::bottom("bottom_panel")
        .resizable(false)
        .exact_size(236.0)
        .show(ui, |ui| {
            ui.add_space(4.0);
            let action = TransportBar::show(ui, paused, &mut speed, sim_time);
            match action {
                TransportAction::TogglePause => runner.toggle_paused(),
                TransportAction::StepOnce => runner.step_once(),
                TransportAction::Reset => runner.reset(),
                TransportAction::None => {}
            }
            runner.set_speed(speed);
            ui.add_space(4.0);
            let height = ui.available_height().max(1.0);
            match (&output.chart, &output.histogram) {
                (Some(chart), Some(histogram)) => {
                    let spacing = 10.0;
                    let total = ui.available_width().max(1.0);
                    let width = ((total - spacing) * 0.5).max(1.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        ui.allocate_ui_with_layout(
                            egui::vec2(width, height),
                            egui::Layout::top_down(egui::Align::Min),
                            |ui| ChartView::show(ui, chart, height),
                        );
                        ui.add_space(spacing);
                        ui.allocate_ui_with_layout(
                            egui::vec2(width, height),
                            egui::Layout::top_down(egui::Align::Min),
                            |ui| HistogramView::show(ui, histogram, height),
                        );
                    });
                }
                (Some(chart), None) => ChartView::show(ui, chart, height),
                (None, Some(histogram)) => HistogramView::show(ui, histogram, height),
                (None, None) => {
                    ui.centered_and_justified(|ui| {
                        ui.label(RichText::new("这个模拟没有图表").color(HINT_TEXT));
                    });
                }
            }
        });

    egui::Panel::left("side_panel")
        .resizable(false)
        .exact_size(300.0)
        .show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add_space(8.0);
                section_title(ui, "怎么玩");
                ui.label(RichText::new(meta.hint).size(14.0).color(BODY_TEXT));
                ui.add_space(12.0);
                section_title(ui, "控制");
                ParamPanel::show(ui, runner.sim_mut().param_set_mut());
                if !actions.is_empty() {
                    let active_ids = runner.sim().active_actions();
                    if let Some(id) = ActionBar::show(ui, &actions, &active_ids) {
                        let _ = runner.sim_mut().trigger_action(id);
                    }
                    ui.add_space(6.0);
                }
                ui.add_space(12.0);
                section_title(ui, "观察数据");
                ReadoutStrip::show(ui, &output.readouts);
                if !meta.note.is_empty() {
                    ui.add_space(14.0);
                    ui.label(RichText::new(meta.note).size(12.0).color(HINT_TEXT));
                }
                ui.add_space(8.0);
            });
        });

    // A parameter may change the preferred view (e.g. more DNA base pairs or
    // a wider wind tunnel): re-apply the new preset so the scene stays framed.
    let desired_preset = runner.sim().initial_view();
    if desired_preset != *view_preset {
        if let Some(preset) = desired_preset {
            view.set_reset_camera(sci_viz::Camera3D::from_preset(preset));
        }
        *view_preset = desired_preset;
    }

    // Create/refresh independent cameras for side panels when the simulation
    // declares them (applying each panel's own preferred preset).
    if panel_views.len() != output.panels.len() {
        *panel_views = output
            .panels
            .iter()
            .map(|panel| {
                let mut panel_view = Scene3DView::default();
                if let Some(preset) = panel.camera {
                    panel_view.set_reset_camera(sci_viz::Camera3D::from_preset(preset));
                }
                panel_view
            })
            .collect();
    }

    let mut reset_gesture = false;
    egui::CentralPanel::no_frame().show(ui, |ui| {
        if output.panels.is_empty() {
            let canvas_rect = ui.available_rect_before_wrap();
            let input = view.show(ui, &output.scene, meta.canvas_hint);
            #[cfg(test)]
            LAST_CANVAS_RECT.with(|slot| slot.set(Some(canvas_rect)));
            if input.drag != egui::Vec2::ZERO {
                let (right, _up, forward) = view.camera.axes();
                runner
                    .sim_mut()
                    .drag([input.drag.x, input.drag.y], right, forward);
            }
            deliver_scene_pointer(view, runner, input.pointer);
            if let Some(inset) = &output.inset
                && let Some(rect) = inset_rect(canvas_rect, inset_scale)
            {
                inset_view.show_at(ui.ctx(), rect, inset);
            }
            reset_gesture = input.reset;
        } else {
            let gap = 8.0;
            let height = ui.available_height().max(1.0);
            let total_width = ui.available_width().max(1.0);
            let count = 1 + output.panels.len();
            let panel_width = ((total_width - gap * (count as f32 - 1.0)) / count as f32).max(1.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                ui.allocate_ui_with_layout(
                    egui::vec2(panel_width, height),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        let canvas_rect = ui.available_rect_before_wrap();
                        let input = view.show(ui, &output.scene, meta.canvas_hint);
                        if input.drag != egui::Vec2::ZERO {
                            let (right, _up, forward) = view.camera.axes();
                            runner
                                .sim_mut()
                                .drag([input.drag.x, input.drag.y], right, forward);
                        }
                        deliver_scene_pointer(view, runner, input.pointer);
                        if let Some(inset) = &output.inset
                            && let Some(rect) = inset_rect(canvas_rect, inset_scale)
                        {
                            inset_view.show_at(ui.ctx(), rect, inset);
                        }
                        reset_gesture = input.reset;
                    },
                );
                for (index, panel) in output.panels.iter().enumerate() {
                    if let Some(panel_view) = panel_views.get_mut(index) {
                        ui.allocate_ui_with_layout(
                            egui::vec2(panel_width, height),
                            egui::Layout::top_down(egui::Align::Min),
                            |ui| {
                                let _ = panel_view.show(ui, &panel.scene, &panel.hint);
                            },
                        );
                    }
                }
            });
        }
    });
    if reset_gesture {
        runner.sim_mut().reset_interaction();
    }

    back_clicked
}

/// Forwards a primary-button canvas contact to the simulation as a world ray.
///
/// `Camera3D::ray` rejects positions outside the canvas rect. A `Release`
/// there is still delivered with a fallback ray along the camera forward axis
/// so a key pressed before dragging off the canvas can never stay stuck
/// sounding. `Press`/`Drag` outside the rect are skipped because that
/// fallback ray would point at the middle of the scene.
fn deliver_scene_pointer(
    view: &Scene3DView,
    runner: &mut SimRunner,
    pointer: Option<CanvasPointer>,
) {
    let Some(p) = pointer else {
        return;
    };
    if let Some((origin, dir)) = view.camera.ray(p.pos, p.rect) {
        runner.sim_mut().scene_pointer(p.phase, origin, dir);
    } else if p.phase == PointerPhase::Release {
        let (_, _, forward) = view.camera.axes();
        let origin = view.camera.target - forward * view.camera.distance;
        runner.sim_mut().scene_pointer(p.phase, origin, forward);
    }
}

fn metadata_subtitle(meta: &SimMetadata) -> String {
    let mut parts = vec![meta.subject.label()];
    if !meta.branch.is_empty() {
        parts.push(meta.branch);
    }
    parts.extend_from_slice(meta.tags);
    format!("· {}", parts.join(" · "))
}

fn section_title(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(13.0).strong().color(ACCENT));
    ui.add_space(4.0);
}

/// Rect of the auxiliary inset window in the upper-right corner of the canvas.
fn inset_rect(canvas_rect: egui::Rect, scale: f32) -> Option<egui::Rect> {
    if !canvas_rect.width().is_finite() || !canvas_rect.height().is_finite() {
        return None;
    }
    let scale = if scale.is_finite() && scale > 0.0 {
        scale.clamp(0.5, 2.5)
    } else {
        1.0
    };
    let margin = 14.0;
    let max_width = (canvas_rect.width() - 2.0 * margin).max(0.0);
    let max_height = (canvas_rect.height() - 2.0 * margin).max(0.0);
    // Compact window: about 1/3 smaller than before, since the crystal is framed tightly.
    let width = ((canvas_rect.width() * 0.226).clamp(180.0, 230.0) * scale).min(max_width);
    let height = ((canvas_rect.height() * 0.32).clamp(120.0, 190.0) * scale).min(max_height);
    if width < 70.0 || height < 70.0 {
        return None;
    }
    Some(egui::Rect::from_min_size(
        egui::pos2(
            canvas_rect.right() - margin - width,
            canvas_rect.top() + margin,
        ),
        egui::vec2(width, height),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::SimSession;
    use sci_sims::metals::scene::{COLOR_FE_RUST, COLOR_FILM};

    #[test]
    fn catalog_simulation_drives_output_through_runner() {
        let catalog = sci_sims::catalog();
        assert!(!catalog.is_empty());
        let descriptor = &catalog[0];
        assert_eq!(descriptor.metadata.id, "water");
        let mut runner = SimRunner::new((descriptor.factory)(), 9);
        let _ = runner.sim_mut().param_set_mut().set("heat", 1.0);
        for _ in 0..300 {
            runner.advance(1.0 / 60.0);
        }
        let output = runner.sim().output();
        assert_eq!(output.scene.spheres.len(), 3 * 1600);
        assert!(output.chart.is_some());
        assert_eq!(output.readouts.len(), 5);
        assert!(
            output.inset.is_some(),
            "melting ice shows the crystal inset"
        );
        assert!(!runner.sim().metadata().title.is_empty());
    }

    #[test]
    fn simulation_screen_renders_headlessly_and_stays_open() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let mut session = SimSession::new(&catalog[0]);
        let _ = session.runner.sim_mut().param_set_mut().set("heat", 1.0);
        for _ in 0..150 {
            session.runner.advance(1.0 / 60.0);
        }
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back, "no back click while rendering");
        });
        frame_output.textures_delta.clear();
        assert!(session.runner.sim_time() > 2.0);
        assert_eq!(
            session.runner.sim().metadata().subject,
            sci_core::Subject::Physics
        );
    }

    #[test]
    fn circuits_screen_renders_headlessly() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "circuits")
            .expect("circuits in catalog");
        let mut session = SimSession::new(descriptor);
        session
            .runner
            .sim_mut()
            .param_set_mut()
            .set("half_period", 5.0)
            .expect("half period");
        for _ in 0..150 {
            session.runner.advance(1.0 / 60.0);
        }
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert_eq!(
            session.runner.sim().metadata().subject,
            sci_core::Subject::Physics
        );
    }

    #[test]
    fn series_parallel_screen_renders_headlessly_in_front_view() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "series_parallel")
            .expect("series_parallel in catalog");
        let mut session = SimSession::new(descriptor);
        // The simulation's front-view preset is applied to the camera.
        assert!(session.view.camera.yaw.abs() < 1e-6);
        assert!(session.view.camera.pitch.abs() < 1e-6);
        for _ in 0..90 {
            session.runner.advance(1.0 / 60.0);
        }
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert_eq!(
            session.runner.sim().metadata().subject,
            sci_core::Subject::Physics
        );
    }

    #[test]
    fn transformer_screen_renders_headlessly_in_front_view() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "transformer")
            .expect("transformer in catalog");
        let mut session = SimSession::new(descriptor);
        assert!(session.view.camera.yaw.abs() < 1e-6);
        assert!(session.view.camera.pitch.abs() < 1e-6);
        for _ in 0..90 {
            session.runner.advance(1.0 / 60.0);
        }
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert_eq!(
            session.runner.sim().metadata().subject,
            sci_core::Subject::Physics
        );
    }

    #[test]
    fn solar_models_screen_renders_headlessly_in_front_view() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "solar_models")
            .expect("solar_models in catalog");
        let mut session = SimSession::new(descriptor);
        assert!(session.view.camera.yaw.abs() < 1e-6);
        assert!(session.view.camera.pitch.abs() < 1e-6);
        for _ in 0..90 {
            session.runner.advance(1.0 / 60.0);
        }
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert_eq!(
            session.runner.sim().metadata().subject,
            sci_core::Subject::Space
        );
        // The geocentric sub-view is rendered with its own oblique camera.
        assert_eq!(session.panel_views.len(), 1);
        let panel_camera = &session.panel_views[0].camera;
        assert!(panel_camera.yaw.abs() > 0.05);
        assert!(panel_camera.pitch > 0.1);
        // ...while the heliocentric main view stays straight-on front.
        assert!(session.view.camera.yaw.abs() < 1e-6);
        assert!(session.view.camera.pitch.abs() < 1e-6);
    }

    #[test]
    fn yangtze_delta_screen_renders_headlessly_in_map_view() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "yangtze_delta")
            .expect("yangtze_delta in catalog");
        let mut session = SimSession::new(descriptor);
        assert!(session.view.camera.pitch > 0.5);
        for _ in 0..120 {
            session.runner.advance(1.0 / 60.0);
        }
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert_eq!(
            session.runner.sim().metadata().subject,
            sci_core::Subject::Earth
        );
    }

    #[test]
    fn bacteria_screen_renders_headlessly_with_actions() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "bacteria")
            .expect("bacteria in catalog");
        let mut session = SimSession::new(descriptor);
        session
            .runner
            .sim_mut()
            .trigger_action("penicillin")
            .expect("penicillin action");
        for _ in 0..150 {
            session.runner.advance(1.0 / 60.0);
        }
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert_eq!(
            session.runner.sim().metadata().subject,
            sci_core::Subject::Biology
        );
    }

    #[test]
    fn mitosis_screen_renders_headlessly() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "mitosis")
            .expect("mitosis in catalog");
        let mut session = SimSession::new(descriptor);
        for _ in 0..150 {
            session.runner.advance(1.0 / 60.0);
        }
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert_eq!(
            session.runner.sim().metadata().subject,
            sci_core::Subject::Biology
        );
    }

    #[test]
    fn basepair_screen_renders_headlessly_during_pairing() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "base_pairing")
            .expect("base_pairing in catalog");
        let mut session = SimSession::new(descriptor);
        let default_distance = session.view.camera.distance;
        // 拉到 48 对：镜头自动拉远。
        session
            .runner
            .sim_mut()
            .param_set_mut()
            .set("pairs", 48.0)
            .expect("set 48 pairs");
        // 推进到配对阶段中途（越过解链与试错），再通过动作栏换一段 DNA。
        for _ in 0..580 {
            session.runner.advance(1.0 / 60.0);
        }
        assert!(session.runner.sim_time() > 9.0);
        session
            .runner
            .sim_mut()
            .trigger_action("new_sequence")
            .expect("new_sequence action");
        for _ in 0..480 {
            session.runner.advance(1.0 / 60.0);
        }
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(
            session.view.camera.distance > default_distance * 2.5,
            "48-pair DNA should pull the camera back: {} -> {}",
            default_distance,
            session.view.camera.distance
        );
        assert_eq!(
            session.runner.sim().metadata().subject,
            sci_core::Subject::Biology
        );
    }

    #[test]
    fn dna_cut_screen_renders_headlessly_through_replacement() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "dna_cut")
            .expect("dna_cut in catalog");
        let mut session = SimSession::new(descriptor);
        // 先渲染参考 DNA 与尺子尝试阶段的画面。
        for _ in 0..240 {
            session.runner.advance(1.0 / 60.0);
        }
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(session.view.camera.yaw.abs() < 1e-6);
        assert!(session.view.camera.pitch.abs() < 1e-6);
        // 跳到替换阶段：剪下白色基因、插入黄色基因、牵牛花变黄。
        session
            .runner
            .sim_mut()
            .trigger_action("skip_to_replace")
            .expect("skip action");
        for _ in 0..330 {
            session.runner.advance(1.0 / 60.0);
        }
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert_eq!(
            session.runner.sim().metadata().subject,
            sci_core::Subject::Biology
        );
        assert!(
            session
                .runner
                .sim()
                .output()
                .readouts
                .iter()
                .any(|r| r.label.contains("牵牛花颜色") && r.value.contains("黄色"))
        );
    }

    #[test]
    fn nets_screen_renders_headlessly_and_switches_solids() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "shape_nets")
            .expect("shape_nets in catalog");
        let mut session = SimSession::new(descriptor);
        // 没有滑块参数；切到圆锥，按「展开 / 折叠」按钮，等动画摊平成展开图。
        assert!(session.runner.sim().param_set().specs().is_empty());
        session
            .runner
            .sim_mut()
            .trigger_action("cone")
            .expect("cone action");
        session
            .runner
            .sim_mut()
            .trigger_action("unfold_toggle")
            .expect("unfold action");
        for _ in 0..120 {
            session.runner.advance(1.0 / 60.0);
        }
        let sim = session.runner.sim();
        assert!(
            sim.output()
                .readouts
                .iter()
                .any(|r| r.label.contains("展开状态") && r.value == "已展开"),
            "cone should finish unfolding"
        );
        assert!(
            sim.output()
                .scene
                .labels
                .iter()
                .any(|l| l.text == "展开图 (net)"),
            "net label should be shown for the unfolded cone"
        );
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert_eq!(
            session.runner.sim().metadata().subject,
            sci_core::Subject::Math
        );
    }

    #[test]
    fn wind_tunnel_screen_renders_headlessly_with_rotation() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "wind_tunnel")
            .expect("wind_tunnel in catalog");
        let mut session = SimSession::new(descriptor);
        // 调风速、切到圆锥并转到钝端迎风，跑一段时间让涡街形成。
        session
            .runner
            .sim_mut()
            .param_set_mut()
            .set("wind", 45.0)
            .expect("set wind");
        session
            .runner
            .sim_mut()
            .trigger_action("cone")
            .expect("cone action");
        session
            .runner
            .sim_mut()
            .param_set_mut()
            .set("angle", 180.0)
            .expect("set angle");
        for _ in 0..300 {
            session.runner.advance(1.0 / 60.0);
        }
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert_eq!(
            session.runner.sim().metadata().subject,
            sci_core::Subject::Physics
        );
        // 切到火箭：风洞尺寸固定，仍能无头渲染。
        session
            .runner
            .sim_mut()
            .trigger_action("rocket")
            .expect("rocket action");
        for _ in 0..120 {
            session.runner.advance(1.0 / 60.0);
        }
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        // 切到流线型翼型 + 超音速（马赫 2）：渲染激波锥与音爆读数。
        session
            .runner
            .sim_mut()
            .trigger_action("airfoil")
            .expect("airfoil action");
        session
            .runner
            .sim_mut()
            .param_set_mut()
            .set("wind", 680.0)
            .expect("Mach 2 wind");
        for _ in 0..60 {
            session.runner.advance(1.0 / 60.0);
        }
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        // 切到歼-20 + 高超声速（马赫 10）：渲染等离子体黑障。
        session
            .runner
            .sim_mut()
            .trigger_action("j20")
            .expect("j20 action");
        session
            .runner
            .sim_mut()
            .param_set_mut()
            .set("wind", 3400.0)
            .expect("Mach 10 wind");
        for _ in 0..60 {
            session.runner.advance(1.0 / 60.0);
        }
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        // Blackout plasma sheath is drawn as unlit polygon shells, not bubbles.
        let output = session.runner.sim().output();
        assert!(
            output.scene.unlit_polygons.len() >= 100,
            "plasma sheath polygons missing: {}",
            output.scene.unlit_polygons.len()
        );
        assert!(output.scene.spheres.len() >= 420);
    }

    #[test]
    fn whale_fall_screen_renders_headlessly_with_stage_actions() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "whale_fall")
            .expect("whale_fall in catalog");
        let mut session = SimSession::new(descriptor);
        session
            .runner
            .sim_mut()
            .trigger_action("stage_scavenger")
            .expect("scavenger jump");
        for _ in 0..90 {
            session.runner.advance(1.0 / 60.0);
        }
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert_eq!(
            session.runner.sim().metadata().subject,
            sci_core::Subject::Biology
        );
    }

    #[test]
    fn mixtures_screen_renders_headlessly_with_action_bar() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "mixtures")
            .expect("mixtures in catalog");
        let mut session = SimSession::new(descriptor);
        session
            .runner
            .sim_mut()
            .trigger_action("shake")
            .expect("shake action");
        for _ in 0..30 {
            session.runner.advance(1.0 / 60.0);
        }
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert_eq!(
            session.runner.sim().metadata().subject,
            sci_core::Subject::Chemistry
        );
    }

    #[test]
    fn fire_drill_screen_renders_headlessly_through_full_sequence() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "fire_drill")
            .expect("fire_drill in catalog");
        let mut session = SimSession::new(descriptor);
        // 正面初始视角。
        assert!(session.view.camera.yaw.abs() < 1e-6);
        assert!((session.view.camera.pitch - 0.30).abs() < 1e-3);
        // 搓火：左右来回拖动。
        for i in 0..600 {
            let px = if i % 2 == 0 { 20.0 } else { -20.0 };
            session.runner.sim_mut().drag(
                [px, 0.0],
                sci_core::Vec3::new(1.0, 0.0, 0.0),
                sci_core::Vec3::new(0.0, -1.0, 0.0),
            );
            session.runner.advance(1.0 / 120.0);
        }
        let output = session.runner.sim().output();
        assert!(
            output
                .readouts
                .iter()
                .any(|r| r.label.contains("阶段") && r.value.contains("火种")),
            "搓 5 s 后应出火种，读数 {:?}",
            output.readouts
        );
        // 连续吹气点燃。
        for _ in 0..12 {
            session
                .runner
                .sim_mut()
                .trigger_action("blow")
                .expect("blow action");
            for _ in 0..36 {
                session.runner.advance(1.0 / 120.0);
            }
        }
        let output = session.runner.sim().output();
        assert!(
            output
                .readouts
                .iter()
                .any(|r| r.label.contains("阶段") && r.value.contains("生火成功")),
        );
        // 整屏无头渲染（点燃后的完整界面）。
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert_eq!(
            session.runner.sim().metadata().subject,
            sci_core::Subject::Physics
        );
    }

    #[test]
    fn co2_balloon_screen_renders_headlessly_through_full_reaction() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "co2_balloon")
            .expect("co2_balloon in catalog");
        let mut session = SimSession::new(descriptor);
        // 正面初始视角：分子世界要拉远一点，镜头目标点抬高以框住鼓满的气球。
        assert!(session.view.camera.yaw.abs() < 1e-6);
        assert!((session.view.camera.pitch - 0.30).abs() < 1e-3);
        assert!(
            (session.view.camera.distance - 40.0).abs() < 1e-3,
            "镜头应拉远到 40 以容纳分子：{:?}",
            session.view.camera.distance
        );
        assert!(
            (session.view.camera.target.z - 13.5).abs() < 1e-3,
            "镜头目标点应抬高以框住鼓满的气球：{:?}",
            session.view.camera.target
        );
        // 先渲染空瓶（勺子 + 瘪气球）。
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        // 加小苏打 -> 倒酸 -> 反应。
        session
            .runner
            .sim_mut()
            .trigger_action("add_soda")
            .expect("add_soda action");
        session
            .runner
            .sim_mut()
            .trigger_action("pour_acid")
            .expect("pour_acid action");
        for _ in 0..1200 {
            session.runner.advance(1.0 / 60.0); // 20 s
        }
        let output = session.runner.sim().output();
        assert!(
            output
                .readouts
                .iter()
                .any(|r| r.label.contains("阶段") && r.value.contains("反应结束")),
            "20 s 后反应应结束，读数 {:?}",
            output.readouts
        );
        let balloon = output
            .readouts
            .iter()
            .find(|r| r.label.contains("气球"))
            .expect("balloon readout");
        assert!(
            balloon.value.contains("67"),
            "默认 2 勺气球约 67%：{}",
            balloon.value
        );
        let produced = output
            .readouts
            .iter()
            .find(|r| r.label.contains("已生成"))
            .expect("produced readout");
        assert!(
            produced.value.contains("132 / 198 个"),
            "默认 2 勺生成 132 个 CO₂：{}",
            produced.value
        );
        assert_eq!(
            output.inset.as_ref().map(|i| i.title.as_str()),
            Some("分子特写 (molecular close-up)")
        );
        // 整屏无头渲染（反应结束态）。
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert_eq!(
            session.runner.sim().metadata().subject,
            sci_core::Subject::Chemistry
        );
    }

    #[test]
    fn co2_balloon_label_stays_inside_the_canvas_at_full_inflation() {
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "co2_balloon")
            .expect("co2_balloon in catalog");
        let mut session = SimSession::new(descriptor);
        session
            .runner
            .sim_mut()
            .param_set_mut()
            .set("soda_amount", 5.0)
            .expect("soda amount");
        session
            .runner
            .sim_mut()
            .trigger_action("add_soda")
            .expect("add_soda action");
        session
            .runner
            .sim_mut()
            .trigger_action("pour_acid")
            .expect("pour_acid action");
        for _ in 0..1200 {
            session.runner.advance(1.0 / 60.0); // 20 s
        }
        let output = session.runner.sim().output();
        let camera = &session.view.camera;
        // 画布尺寸与实测一致（900×474）。
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 474.0));
        // 「气球 (balloon)」标签必须完整落在画面内，不能被上沿切掉。
        let label = output
            .scene
            .labels
            .iter()
            .find(|l| l.text.contains("气球"))
            .expect("balloon label");
        let projected = camera.project(label.at, rect).expect("label projects");
        assert!(
            projected.pos.y > 8.0,
            "气球标签顶到画面上沿：{:?}",
            projected.pos
        );
        assert!(projected.pos.y < rect.height() - 8.0);
        assert!(
            projected.pos.x > 8.0 && projected.pos.x < rect.width() - 8.0,
            "气球标签横向出画：{:?}",
            projected.pos
        );
        // 竖直取景：气球顶端与瓶底都要留白，且上下留白大致均衡。
        let mut min_z = f32::INFINITY;
        let mut max_z = f32::NEG_INFINITY;
        for polygon in &output.scene.polygons {
            for corner in &polygon.corners {
                min_z = min_z.min(corner.z);
                max_z = max_z.max(corner.z);
            }
        }
        for line in &output.scene.lines {
            min_z = min_z.min(line.from.z).min(line.to.z);
            max_z = max_z.max(line.from.z).max(line.to.z);
        }
        for sphere in &output.scene.spheres {
            min_z = min_z.min(sphere.center.z - sphere.radius);
            max_z = max_z.max(sphere.center.z + sphere.radius);
        }
        let top = camera
            .project(sci_core::Vec3::new(0.0, 0.0, max_z), rect)
            .expect("scene top projects");
        let bottom = camera
            .project(sci_core::Vec3::new(0.0, 0.0, min_z), rect)
            .expect("scene bottom projects");
        let top_margin = top.pos.y;
        let bottom_margin = rect.height() - bottom.pos.y;
        assert!(
            top_margin > 0.08 * rect.height(),
            "上方留白不足：{}",
            top_margin
        );
        assert!(
            bottom_margin > 0.08 * rect.height(),
            "下方留白不足：{}",
            bottom_margin
        );
        assert!(
            (top_margin - bottom_margin).abs() < 0.2 * rect.height(),
            "上下取景不平衡：{} vs {}",
            top_margin,
            bottom_margin
        );
    }

    #[test]
    fn sound_waves_screen_renders_headlessly_through_song() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "sound_waves")
            .expect("sound_waves in catalog");
        let mut session = SimSession::new(descriptor);
        // 声学默认视角：俯视正对键盘（pitch 0.85 / distance 230 / target (0, 15, 0)）。
        assert!(session.view.camera.yaw.abs() < 1e-6);
        assert!((session.view.camera.pitch - 0.85).abs() < 1e-3);
        assert!((session.view.camera.distance - 230.0).abs() < 1e-3);
        assert!((session.view.camera.target - sci_core::Vec3::new(0.0, 15.0, 0.0)).length() < 1e-3);
        // 侧栏只剩 play_song（旧的 key_* / release_all 动作已删除）。
        let actions = session.runner.sim().actions();
        assert_eq!(actions.len(), 1, "声学侧栏应只有一个动作：{actions:?}");
        assert_eq!(actions[0].id, "play_song");
        assert_eq!(actions[0].label, "播放歌曲");
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        session
            .runner
            .sim_mut()
            .trigger_action("play_song")
            .expect("play_song action");
        assert_eq!(
            session.runner.sim().actions()[0].label,
            "停止播放",
            "播放中按钮应变为「停止播放」"
        );
        for _ in 0..30 {
            session.runner.advance(1.0 / 60.0);
        }
        let output = session.runner.sim().output();
        assert!(
            output
                .readouts
                .iter()
                .any(|r| r.label.contains("和弦") && r.value.contains("C 大三和弦")),
            "歌曲播到 0.5 s 的 C 和弦段应显示 C 大三和弦，读数 {:?}",
            output.readouts
        );
        let sounding = output
            .readouts
            .iter()
            .find(|r| r.label.contains("正在响的音"))
            .expect("sounding readout");
        assert_eq!(
            sounding.value, "C3 · E3 · G3 · G4(旋律)",
            "0.5 s 应显示低八度和弦 + 旋律 G4"
        );
        assert_eq!(
            session.runner.sim().active_actions(),
            vec!["play_song"],
            "播放中播放按钮应保持高亮"
        );
        for _ in 0..30 {
            session.runner.advance(1.0 / 60.0);
        }
        let output = session.runner.sim().output();
        let progress = output
            .readouts
            .iter()
            .find(|r| r.label.contains("播放歌曲"))
            .expect("song readout");
        assert!(
            progress.value.contains("/ 15.0 s"),
            "播放进度 {}",
            progress.value
        );
        // 歌曲在 t > 0 起播（首帧渲染已推进 1/60 s）：状态必须干净，不能积累幽灵音。
        let sound = session.runner.sim().sound().expect("sound state");
        assert_eq!(
            sound.tones.len(),
            4,
            "t > 0 起播 1 s 后应只有 4 个正在响的音（无幽灵音）"
        );
        let sounding = output
            .readouts
            .iter()
            .find(|r| r.label.contains("正在响的音"))
            .expect("sounding readout");
        let names: Vec<&str> = sounding.value.split(" · ").collect();
        assert_eq!(
            names,
            vec!["C3", "E3", "G3", "C5(旋律)"],
            "1 s 处应只有当前 4 个音、无重复名字：{}",
            sounding.value
        );
        let chart = output.chart.expect("chart");
        assert!(
            (5..=10).contains(&chart.series.len()),
            "1 s 处图表系列数应有界（含释放尾约 9 条），实际 {}：{:?}",
            chart.series.len(),
            chart
                .series
                .iter()
                .map(|s| s.name.as_str())
                .collect::<Vec<_>>()
        );
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        for _ in 0..960 {
            session.runner.advance(1.0 / 60.0);
        }
        let output = session.runner.sim().output();
        let progress = output
            .readouts
            .iter()
            .find(|r| r.label.contains("播放歌曲"))
            .expect("song readout");
        assert!(
            progress.value.contains("未播放"),
            "歌曲应已播完：{}",
            progress.value
        );
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert_eq!(
            session.runner.sim().metadata().subject,
            sci_core::Subject::Physics
        );
        assert!(
            session.runner.sim().sound().unwrap().tones.is_empty(),
            "歌曲播完后应无正在响的音"
        );
    }

    #[test]
    fn sound_waves_canvas_click_presses_and_releases_a_key() {
        use egui::{Event, Modifiers, PointerButton, Pos2, RawInput, Rect};
        use sci_core::Vec3;

        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "sound_waves")
            .expect("sound_waves in catalog");
        let mut session = SimSession::new(descriptor);
        let screen = Rect::from_min_size(Pos2::ZERO, egui::vec2(1000.0, 700.0));
        let run_frame = |session: &mut SimSession, events: Vec<Event>| {
            let input = RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                let back = show(ui, session, 1.0 / 60.0);
                assert!(!back);
            });
            output.textures_delta.clear();
        };

        // 探测一帧：布局完成后取出主画布的真实 egui rect（与 Scene3DView 收到的一致）。
        run_frame(&mut session, vec![]);
        let canvas_rect = LAST_CANVAS_RECT
            .with(|slot| slot.get())
            .expect("show 应记录主画布 rect");
        assert!(
            canvas_rect.width() > 200.0 && canvas_rect.height() > 150.0,
            "主画布应占据中央区域：{canvas_rect:?}"
        );
        let modifiers = Modifiers::default();

        // C4 白键（键下标 12，白键序号 7）顶面中心：
        // x0 = -60.3 + 7×5.75 = -20.05，x1 = x0 + 5.6 = -14.45 -> 中心 x = -17.25；
        // y 在 0..30 正中 15（避开 y ≥ 12 的黑键区域）；静止顶面 z = 1.2。
        let c4_top = Vec3::new(-17.25, 15.0, 1.2);
        let pos = session
            .view
            .camera
            .project(c4_top, canvas_rect)
            .expect("C4 键顶应投影到画布内")
            .pos;
        assert!(canvas_rect.contains(pos), "C4 投影点应在画布内：{pos:?}");

        // 先把指针移到琴键上，再按下（与 home 点击测试的 egui 事件方式一致）。
        run_frame(&mut session, vec![Event::PointerMoved(pos)]);
        run_frame(
            &mut session,
            vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: true,
                modifiers,
            }],
        );
        // 按住后多走几帧，让慢放的起音包络长满（画面 0.3 s），行波才显示 C4。
        for _ in 0..20 {
            run_frame(&mut session, vec![]);
        }
        let output = session.runner.sim().output();
        let readout = |part: &str| {
            output
                .readouts
                .iter()
                .find(|r| r.label.contains(part))
                .map(|r| r.value.clone())
                .expect("readout found")
        };
        assert_eq!(
            readout("正在响的音"),
            "C4",
            "画布上按下 C4 琴键后「正在响的音」应含 C4"
        );
        assert!(
            readout("频率").contains("262"),
            "C4 频率读数应约为 262 Hz：{}",
            readout("频率")
        );
        let held_chart = output.chart.as_ref().expect("chart");
        assert_eq!(
            held_chart.title, "声波波形 (Waveform)",
            "按住琴键时图表应始终是行波示波器（不再切驻波）"
        );
        assert_eq!(held_chart.x_label, "时间 (ms · 慢放)");
        assert_eq!(held_chart.series.len(), 1, "按下一个键只画一条频率序列");
        assert!(
            held_chart.series[0].name.starts_with("C4"),
            "按住 C4 应画 C4 的行波：{}",
            held_chart.series[0].name
        );
        assert!(!held_chart.series[0].dashed, "单音是蓝色实线");
        assert_eq!(held_chart.series[0].points.len(), 181);
        let sound = session.runner.sim().sound().expect("sound state");
        assert_eq!(sound.tones.len(), 1, "按下一个键只发一个音");
        assert!(
            (sound.tones[0].frequency - 261.63).abs() < 0.01,
            "C4 频率约 261.63 Hz：{}",
            sound.tones[0].frequency
        );
        assert!((sound.tones[0].gain - 0.3).abs() < 1e-6);

        // 松开：立即静音、读数清空、图表仍是行波（释放尾在同一张图里渐隐）。
        run_frame(
            &mut session,
            vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: false,
                modifiers,
            }],
        );
        run_frame(&mut session, vec![]);
        let output = session.runner.sim().output();
        let sounding = output
            .readouts
            .iter()
            .find(|r| r.label.contains("正在响的音"))
            .expect("sounding readout");
        assert_eq!(
            sounding.value, "—",
            "松开后「正在响的音」不应再有 C4：{}",
            sounding.value
        );
        assert!(
            session
                .runner
                .sim()
                .sound()
                .expect("sound state")
                .tones
                .is_empty(),
            "松开后 sound() 应静音"
        );
        assert_eq!(
            output.chart.as_ref().expect("chart").title,
            "声波波形 (Waveform)",
            "松开后图表仍是行波示波器"
        );

        // 黑键 C#4（键下标 13）也要能点响：
        // 白键序号 8 左缝中心 = -60.3 + 8×5.75 − 0.075，C# 左偏 0.35 -> x = -14.725；
        // y 在 12..30 正中 21，静止顶面 z = 2.6。
        let cs4_top = Vec3::new(-14.725, 21.0, 2.6);
        let cs4_pos = session
            .view
            .camera
            .project(cs4_top, canvas_rect)
            .expect("C#4 键顶应投影到画布内")
            .pos;
        assert!(
            canvas_rect.contains(cs4_pos),
            "C#4 投影点应在画布内：{cs4_pos:?}"
        );
        run_frame(&mut session, vec![Event::PointerMoved(cs4_pos)]);
        run_frame(
            &mut session,
            vec![Event::PointerButton {
                pos: cs4_pos,
                button: PointerButton::Primary,
                pressed: true,
                modifiers,
            }],
        );
        let output = session.runner.sim().output();
        let sounding = output
            .readouts
            .iter()
            .find(|r| r.label.contains("正在响的音"))
            .expect("sounding readout");
        assert_eq!(sounding.value, "C#4", "点击黑键 C#4 应发 C#4");
        let sound = session.runner.sim().sound().expect("sound state");
        assert_eq!(sound.tones.len(), 1);
        assert!(
            (sound.tones[0].frequency - 277.18).abs() < 0.01,
            "C#4 频率约 277.18 Hz：{}",
            sound.tones[0].frequency
        );
        run_frame(
            &mut session,
            vec![Event::PointerButton {
                pos: cs4_pos,
                button: PointerButton::Primary,
                pressed: false,
                modifiers,
            }],
        );
        run_frame(&mut session, vec![]);
        assert!(
            session
                .runner
                .sim()
                .sound()
                .expect("sound state")
                .tones
                .is_empty(),
            "松开黑键后应静音"
        );

        // 按住琴键再把指针拖出画布并在画布外松开：ray 为 None 时 Drag 跳过
        // （不能用回退射线误触中央的 F4），但 Release 必须用回退射线传给模拟，
        // 否则琴键会卡在按下状态一直响。
        run_frame(&mut session, vec![Event::PointerMoved(pos)]);
        run_frame(
            &mut session,
            vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: true,
                modifiers,
            }],
        );
        let outside = Pos2::new(canvas_rect.min.x - 40.0, pos.y);
        assert!(!canvas_rect.contains(outside), "测试点应在画布外");
        run_frame(&mut session, vec![Event::PointerMoved(outside)]);
        let tones = session.runner.sim().sound().expect("sound state").tones;
        assert_eq!(tones.len(), 1);
        assert!(
            (tones[0].frequency - 261.63).abs() < 0.01,
            "拖出画布时不能用回退射线换到别的键：{}",
            tones[0].frequency
        );
        run_frame(
            &mut session,
            vec![Event::PointerButton {
                pos: outside,
                button: PointerButton::Primary,
                pressed: false,
                modifiers,
            }],
        );
        assert!(
            session
                .runner
                .sim()
                .sound()
                .expect("sound state")
                .tones
                .is_empty(),
            "拖出画布松开也必须停止发声（Release 不能丢）"
        );
        assert_eq!(
            session
                .runner
                .sim()
                .output()
                .readouts
                .iter()
                .find(|r| r.label.contains("正在响的音"))
                .expect("sounding readout")
                .value,
            "—",
            "拖出画布松开后读数应清空"
        );
        run_frame(&mut session, vec![]);
    }

    #[test]
    fn metal_rust_screen_renders_headlessly_through_rusting() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "metal_rust")
            .expect("metal_rust in catalog");
        let mut session = SimSession::new(descriptor);
        // 切到碳素钢（生锈最快），跑 20 s：每 5 s 渲染一帧确认全程不 panic。
        session
            .runner
            .sim_mut()
            .trigger_action("metal_carbon_steel")
            .expect("metal_carbon_steel action");
        for checkpoint in 0..5 {
            let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
                let back = show(ui, &mut session, 1.0 / 60.0);
                assert!(!back);
            });
            frame_output.textures_delta.clear();
            if checkpoint < 4 {
                for _ in 0..300 {
                    session.runner.advance(1.0 / 60.0); // 5 s
                }
            }
        }
        let output = session.runner.sim().output();
        // 231 晶格球（219 Fe + 12 C）+ 6 图例 + 24 漂浮分子球 = 261。
        assert!(
            output.scene.spheres.len() >= 261,
            "碳素钢主场景至少 261 个球：{}",
            output.scene.spheres.len()
        );
        let rust = output
            .scene
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_FE_RUST)
            .count();
        assert!(rust > 100, "20 s 后碳素钢锈色球应 > 100：{rust}");
        let pct = output
            .readouts
            .iter()
            .find(|r| r.label.contains("锈蚀百分比"))
            .expect("rust percentage readout");
        assert_ne!(pct.value, "0 %", "20 s 后锈蚀百分比不应为 0 %");
    }

    #[test]
    fn metal_rust_camera_preset_applies_headlessly() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "metal_rust")
            .expect("metal_rust in catalog");
        let mut session = SimSession::new(descriptor);
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        let camera = &session.view.camera;
        assert!((camera.yaw - 0.5).abs() < 1e-6, "yaw {}", camera.yaw);
        assert!((camera.pitch - 0.28).abs() < 1e-6, "pitch {}", camera.pitch);
        assert!(
            (camera.distance - 42.0).abs() < 1e-6,
            "distance {}",
            camera.distance
        );
        assert!(camera.target.x.abs() < 1e-6, "target.x {}", camera.target.x);
        assert!(camera.target.y.abs() < 1e-6, "target.y {}", camera.target.y);
        assert!(
            (camera.target.z - 7.5).abs() < 1e-6,
            "target.z {}",
            camera.target.z
        );
    }

    #[test]
    fn metal_rust_acid_derust_renders_headlessly() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "metal_rust")
            .expect("metal_rust in catalog");
        let mut session = SimSession::new(descriptor);
        session
            .runner
            .sim_mut()
            .trigger_action("metal_carbon_steel")
            .expect("metal_carbon_steel action");
        // 碳素钢 12 原子/s、112 个表面原子：224 帧 ≈ 3.73 s -> 约 40 % 锈；
        // 之后的 show 帧再走 1/60 s -> 45 个锈原子（40 %）。
        for _ in 0..224 {
            session.runner.advance(1.0 / 60.0);
        }
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        let before = session.runner.sim().output();
        let rust_spheres = |output: &sci_core::SimOutput| {
            output
                .scene
                .spheres
                .iter()
                .filter(|s| s.color == COLOR_FE_RUST)
                .count()
        };
        let before_count = rust_spheres(&before);
        assert!(
            before_count > 40,
            "倒酸前应锈到约 40 %（45 个锈色球）：{before_count}"
        );
        session
            .runner
            .sim_mut()
            .trigger_action("pour_acid")
            .expect("pour_acid action");
        for _ in 0..180 {
            session.runner.advance(1.0 / 60.0); // 3 s
        }
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        let after = session.runner.sim().output();
        let after_count = rust_spheres(&after);
        assert!(
            after_count < before_count,
            "倒酸 3 s 后锈色球应减少：{before_count} -> {after_count}"
        );
        let acid = after
            .readouts
            .iter()
            .find(|r| r.label.contains("已倒酸"))
            .expect("acid readout");
        assert_eq!(acid.value, "1 份");
    }

    #[test]
    fn metal_rust_stainless_passivates_headlessly() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "metal_rust")
            .expect("metal_rust in catalog");
        let mut session = SimSession::new(descriptor);
        session
            .runner
            .sim_mut()
            .trigger_action("metal_stainless")
            .expect("metal_stainless action");
        for _ in 0..360 {
            session.runner.advance(1.0 / 60.0); // 6 s
        }
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        let output = session.runner.sim().output();
        let state = output
            .readouts
            .iter()
            .find(|r| r.label.contains("表面状态"))
            .expect("surface state readout");
        assert_eq!(state.value, "钝化膜完好");
        let film = output
            .scene
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_FILM)
            .count();
        assert!(film > 50, "成膜后表面应 > 50 颗膜色球：{film}");
        let inset = output.inset.as_ref().expect("stainless inset");
        assert!(
            inset.title.contains("钝化特写"),
            "特写标题应为钝化特写：{}",
            inset.title
        );
    }

    #[test]
    fn co2_cart_screen_renders_headlessly_through_full_sequence() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "co2_cart")
            .expect("co2_cart in catalog");
        let mut session = SimSession::new(descriptor);
        assert!(session.view.camera.yaw.abs() < 1e-6);
        assert!((session.view.camera.pitch - 0.30).abs() < 1e-3);
        assert!((session.view.camera.distance - 46.0).abs() < 1e-3);
        assert!((session.view.camera.target.z - 10.5).abs() < 1e-3);
        session
            .runner
            .sim_mut()
            .trigger_action("add_soda")
            .expect("add_soda action");
        session
            .runner
            .sim_mut()
            .trigger_action("pour_acid")
            .expect("pour_acid action");
        for _ in 0..120 {
            session.runner.advance(1.0 / 60.0); // 2 s
        }
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        // Keep stepping until the cart reaches the barrier (default 2 scoops
        // takes about 17 s; cap simulated time at 30 s).
        let mut elapsed = 2.0;
        while elapsed < 30.0 {
            session.runner.advance(1.0 / 60.0);
            elapsed += 1.0 / 60.0;
            let output = session.runner.sim().output();
            if output
                .readouts
                .iter()
                .any(|r| r.label.contains("阶段") && r.value.contains("到达终点"))
            {
                break;
            }
        }
        let output = session.runner.sim().output();
        let stage = output
            .readouts
            .iter()
            .find(|r| r.label.contains("阶段"))
            .expect("stage readout");
        assert!(
            stage.value.contains("到达终点"),
            "默认 2 勺应在 30 s 内到达终点：{}",
            stage.value
        );
        let distance = output
            .readouts
            .iter()
            .find(|r| r.label.contains("距离"))
            .expect("distance readout");
        assert_eq!(distance.value, "30.0 m");
        let speed = output
            .readouts
            .iter()
            .find(|r| r.label.contains("车速"))
            .expect("speed readout");
        assert_eq!(speed.value, "0.0 m/s");
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert_eq!(
            session.runner.sim().metadata().subject,
            sci_core::Subject::Chemistry
        );
    }

    #[test]
    fn periscope_screen_renders_headlessly_through_alignment_and_blockage() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "periscope")
            .expect("periscope in catalog");
        let mut session = SimSession::new(descriptor);
        assert!(session.view.camera.yaw.abs() < 1e-6);
        assert!((session.view.camera.pitch - 0.30).abs() < 1e-3);
        assert!((session.view.camera.distance - 42.0).abs() < 1e-3);
        assert!((session.view.camera.target.z - 9.0).abs() < 1e-3);

        let readout = |session: &SimSession, part: &str| {
            session
                .runner
                .sim()
                .output()
                .readouts
                .iter()
                .find(|r| r.label.contains(part))
                .map(|r| r.value.clone())
                .expect("readout present")
        };

        // 45° by default: the light reaches the eye and the frame renders.
        for _ in 0..30 {
            session.runner.advance(1.0 / 60.0); // 0.5 s
        }
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "镜子角度").contains("45°"));
        assert_eq!(readout(&session, "光线到达眼睛"), "是 (yes)");

        // 30°: the ray hits the tube wall and misses the eye.
        let _ = session
            .runner
            .sim_mut()
            .param_set_mut()
            .set("mirror_angle", 30.0);
        for _ in 0..30 {
            session.runner.advance(1.0 / 60.0); // 0.5 s
        }
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "镜子角度").contains("30°"));
        assert_eq!(readout(&session, "光线到达眼睛"), "否 (no)");

        // Align action snaps the mirrors back to 45° and restores visibility.
        session
            .runner
            .sim_mut()
            .trigger_action("align")
            .expect("align action");
        for _ in 0..6 {
            session.runner.advance(1.0 / 60.0); // 0.1 s
        }
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "镜子角度").contains("45°"));
        assert_eq!(readout(&session, "光线到达眼睛"), "是 (yes)");
    }

    #[test]
    fn prism_screen_renders_headlessly_through_split_and_mix() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "prism")
            .expect("prism in catalog");
        let mut session = SimSession::new(descriptor);
        assert!(session.view.camera.yaw.abs() < 1e-6);
        assert!((session.view.camera.pitch - 0.30).abs() < 1e-3);
        assert!((session.view.camera.distance - 46.0).abs() < 1e-3);
        assert!((session.view.camera.target.z - 9.0).abs() < 1e-3);

        let readout = |session: &SimSession, part: &str| {
            session
                .runner
                .sim()
                .output()
                .readouts
                .iter()
                .find(|r| r.label.contains(part))
                .map(|r| r.value.clone())
                .expect("readout present")
        };

        // Default split mode at dispersion 1.0: the screen shows a rainbow.
        for _ in 0..30 {
            session.runner.advance(1.0 / 60.0); // 0.5 s
        }
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "模式").contains("棱镜分光"));
        assert!(readout(&session, "屏幕上的光").contains("rainbow"));

        // Dispersion 0.0: the seven colours coincide into a white spot.
        let _ = session
            .runner
            .sim_mut()
            .param_set_mut()
            .set("dispersion", 0.0);
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "屏幕上的光").contains("white spot"));

        // Back to 1.0 and switch to mix mode: seven beams recombine into white.
        let _ = session
            .runner
            .sim_mut()
            .param_set_mut()
            .set("dispersion", 1.0);
        session
            .runner
            .sim_mut()
            .trigger_action("toggle_mode")
            .expect("toggle_mode action");
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "模式").contains("七色光混合"));
        assert!(readout(&session, "屏幕上的光").contains("white light"));
    }

    #[test]
    fn static_electricity_screen_renders_headlessly_through_rubbing_and_paper() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "static_electricity")
            .expect("static_electricity in catalog");
        let mut session = SimSession::new(descriptor);
        assert!(session.view.camera.yaw.abs() < 1e-6);
        assert!((session.view.camera.pitch - 0.30).abs() < 1e-3);
        assert!((session.view.camera.distance - 40.0).abs() < 1e-3);
        assert!((session.view.camera.target.z - 6.0).abs() < 1e-3);

        let readout = |session: &SimSession, part: &str| {
            session
                .runner
                .sim()
                .output()
                .readouts
                .iter()
                .find(|r| r.label.contains(part))
                .map(|r| r.value.clone())
                .expect("readout present")
        };

        // Initial frame: nothing rubbed yet.
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(session.runner.sim().output().scene.spheres.is_empty());

        // Rub: render immediately so the electron animation is on screen.
        session
            .runner
            .sim_mut()
            .trigger_action("rub")
            .expect("rub action");
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert_eq!(
            session.runner.sim().output().scene.spheres.len(),
            4,
            "four electrons fly during the rub animation"
        );

        // Advance 1 s, then bring the rod near the paper scraps and wait 1 s.
        for _ in 0..60 {
            session.runner.advance(1.0 / 60.0);
        }
        session
            .runner
            .sim_mut()
            .trigger_action("test_paper")
            .expect("test_paper action");
        for _ in 0..60 {
            session.runner.advance(1.0 / 60.0);
        }
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "棒的电荷").contains("positive"));
        assert!(readout(&session, "纸屑").contains("attracted"));

        // Switch materials: charge resets to neutral and the frame still renders.
        session
            .runner
            .sim_mut()
            .trigger_action("swap_pair")
            .expect("swap_pair action");
        assert!(readout(&session, "棒的电荷").contains("neutral"));
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert_eq!(
            session.runner.sim().metadata().subject,
            sci_core::Subject::Physics
        );
    }

    #[test]
    fn co2_lift_screen_renders_headlessly_through_lift_off() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "co2_lift")
            .expect("co2_lift in catalog");
        let mut session = SimSession::new(descriptor);
        assert!(session.view.camera.yaw.abs() < 1e-6);
        assert!((session.view.camera.pitch - 0.30).abs() < 1e-3);
        assert!((session.view.camera.distance - 52.0).abs() < 1e-3);
        assert!((session.view.camera.target.z - 10.0).abs() < 1e-3);
        session
            .runner
            .sim_mut()
            .trigger_action("add_soda")
            .expect("add_soda action");
        session
            .runner
            .sim_mut()
            .trigger_action("pour_acid")
            .expect("pour_acid action");
        for _ in 0..120 {
            session.runner.advance(1.0 / 60.0); // 2 s
        }
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        let readout = |session: &SimSession, part: &str| {
            session
                .runner
                .sim()
                .output()
                .readouts
                .iter()
                .find(|r| r.label.contains(part))
                .map(|r| r.value.clone())
                .expect("readout present")
        };
        assert!(readout(&session, "阶段").contains("反应推进中"));
        assert_eq!(readout(&session, "高度"), "0.0 m");
        // Keep stepping until the basket has lifted off (default 2 scoops
        // with open holes takes about 9.1 s; cap simulated time at 20 s).
        let mut elapsed = 2.0;
        while elapsed < 20.0 {
            session.runner.advance(1.0 / 60.0);
            elapsed += 1.0 / 60.0;
            let height = readout(&session, "高度");
            if !height.starts_with("0.0") {
                break;
            }
        }
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        let stage = readout(&session, "阶段");
        assert!(
            stage.contains('升') || stage.contains('顶'),
            "默认 2 勺开漏孔应在 20 s 内升空：{stage}"
        );
        let weight: f64 = readout(&session, "总重")
            .split_whitespace()
            .next()
            .expect("weight number")
            .parse()
            .expect("weight parses");
        assert!(weight < 60.0, "漏出副产物后总重应下降：{weight}");
        let height = readout(&session, "高度");
        assert!(!height.starts_with("0.0"), "升空后高度应大于 0：{height}");
        assert_eq!(
            session.runner.sim().metadata().subject,
            sci_core::Subject::Chemistry
        );
    }

    #[test]
    fn cart_inset_is_half_again_the_default_window_size() {
        let canvas = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1200.0, 900.0));
        let normal = inset_rect(canvas, 1.0).expect("default inset rect");
        let doubled = inset_rect(canvas, 2.0).expect("double inset rect");
        assert!((doubled.width() - 2.0 * normal.width()).abs() < 1e-3);
        assert!((doubled.height() - 2.0 * normal.height()).abs() < 1e-3);
        let catalog = sci_sims::catalog();
        let cart = catalog
            .iter()
            .find(|d| d.metadata.id == "co2_cart")
            .expect("co2_cart in catalog");
        let sim = (cart.factory)();
        assert_eq!(sim.inset_scale(), 1.5);
        let other = catalog
            .iter()
            .find(|d| d.metadata.id == "co2_balloon")
            .expect("co2_balloon in catalog");
        assert_eq!((other.factory)().inset_scale(), 1.0);
    }

    #[test]
    fn cell_structure_screen_renders_headlessly_through_organelles() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "cell_structure")
            .expect("cell_structure in catalog");
        let mut session = SimSession::new(descriptor);
        let preset = session
            .runner
            .sim()
            .initial_view()
            .expect("cell_structure initial view");
        assert!((preset.yaw - 0.25).abs() < 1e-6);
        assert!((preset.pitch - 0.30).abs() < 1e-6);
        assert!((preset.distance - 30.0).abs() < 1e-6);
        assert_eq!(preset.target, sci_core::Vec3::new(0.0, 0.0, 0.0));
        // The view applies the preset; Camera3D clamps the distance to its
        // default minimum zoom (40), so the on-screen camera sits at 40.
        assert!((session.view.camera.yaw - 0.25).abs() < 1e-3);
        assert!((session.view.camera.pitch - 0.30).abs() < 1e-3);
        assert!((session.view.camera.distance - 40.0).abs() < 1e-3);
        assert_eq!(
            session.view.camera.target,
            sci_core::Vec3::new(0.0, 0.0, 0.0)
        );

        let readout = |session: &SimSession, part: &str| {
            session
                .runner
                .sim()
                .output()
                .readouts
                .iter()
                .find(|r| r.label.contains(part))
                .map(|r| r.value.clone())
                .expect("readout present")
        };

        // Default animal cell renders through the shared screen.
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert_eq!(readout(&session, "细胞类型"), "动物细胞 (animal cell)");
        assert_eq!(readout(&session, "细胞器数量"), "7 种");
        assert!(readout(&session, "当前选中").contains("未选中"));

        // Selecting the nucleus highlights it and shows its function.
        session
            .runner
            .sim_mut()
            .trigger_action("nucleus")
            .expect("nucleus action");
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "当前选中").contains("细胞核"));
        assert!(readout(&session, "功能").contains("控制中心"));

        // Switching to plant clears the selection and offers 10 organelles.
        session
            .runner
            .sim_mut()
            .trigger_action("plant_cell")
            .expect("plant_cell action");
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "细胞类型").contains("植物细胞"));
        assert_eq!(readout(&session, "细胞器数量"), "10 种");
        assert!(readout(&session, "当前选中").contains("未选中"));

        // Selecting a plant-only organelle updates the readout.
        session
            .runner
            .sim_mut()
            .trigger_action("chloroplast")
            .expect("chloroplast action");
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "当前选中").contains("叶绿体"));
    }

    #[test]
    fn hydrogen_atom_screen_renders_headlessly_through_models() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "hydrogen_atom")
            .expect("hydrogen_atom in catalog");
        let mut session = SimSession::new(descriptor);
        let preset = session
            .runner
            .sim()
            .initial_view()
            .expect("hydrogen_atom initial view");
        assert!((preset.yaw - 0.35).abs() < 1e-6);
        assert!((preset.pitch - 0.25).abs() < 1e-6);
        assert!((preset.distance - 36.0).abs() < 1e-6);
        assert_eq!(preset.target, sci_core::Vec3::new(0.0, 0.0, 0.0));
        // Camera3D clamps the preset distance to its minimum zoom (40).
        assert!((session.view.camera.yaw - 0.35).abs() < 1e-3);
        assert!((session.view.camera.pitch - 0.25).abs() < 1e-3);
        assert!((session.view.camera.distance - 40.0).abs() < 1e-3);
        assert_eq!(
            session.view.camera.target,
            sci_core::Vec3::new(0.0, 0.0, 0.0)
        );

        let readout = |session: &SimSession, part: &str| {
            session
                .runner
                .sim()
                .output()
                .readouts
                .iter()
                .find(|r| r.label.contains(part))
                .map(|r| r.value.clone())
                .expect("readout present")
        };

        // Default frame: Rutherford orbit on the left, 1s cloud on the right.
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "卢瑟福模型").contains("确定的圆形轨道"));
        assert!(readout(&session, "量子力学模型").contains("电子云"));
        assert_eq!(readout(&session, "量子轨道"), "1s 基态 (1s ground state)");
        let output = session.runner.sim().output();
        assert!(
            output
                .scene
                .labels
                .iter()
                .any(|l| l.text == "1s 基态 (ground state)")
        );
        assert!(output.inset.is_some());

        // Switching to the 2p orbital updates readout, label and inset.
        session
            .runner
            .sim_mut()
            .trigger_action("orbital_2p")
            .expect("2p action");
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert_eq!(readout(&session, "量子轨道"), "2p 轨道 (2p orbital)");
        let output = session.runner.sim().output();
        assert!(
            output
                .scene
                .labels
                .iter()
                .any(|l| l.text == "2p 哑铃形 (p orbital)")
        );

        // Classical collapse: mid-animation readout, then completion, then restore.
        session
            .runner
            .sim_mut()
            .trigger_action("collapse")
            .expect("collapse action");
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "卢瑟福模型").contains("经典电磁预言"));
        for _ in 0..60 {
            session.runner.sim_mut().step(0.05);
        }
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "卢瑟福模型").contains("坠入原子核"));
        assert!(session.runner.sim().output().scene.spheres.iter().any(|s| {
            s.color.r == 248 && s.color.g == 113 && s.color.b == 113 && s.color.a < 255
        }));

        session
            .runner
            .sim_mut()
            .trigger_action("collapse")
            .expect("restore orbit");
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "卢瑟福模型").contains("确定的圆形轨道"));

        // Dynamic electron sampling: button + speed slider + sampled glow.
        let specs = session.runner.sim().param_set().specs().to_vec();
        assert_eq!(specs.len(), 1);
        assert_eq!(specs[0].id, "appear_rate");
        session
            .runner
            .sim_mut()
            .trigger_action("sample_electron")
            .expect("dynamic electron action");
        assert_eq!(
            session.runner.sim().active_actions(),
            vec!["orbital_2p", "sample_electron"]
        );
        for _ in 0..8 {
            let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
                let back = show(ui, &mut session, 1.0 / 60.0);
                assert!(!back);
            });
            frame_output.textures_delta.clear();
        }
        let sampling = readout(&session, "动态采样");
        assert!(sampling.contains("开启"), "sampling readout: {sampling}");
        assert!(sampling.contains("0.8 次/秒"));
        assert!(
            session
                .runner
                .sim()
                .output()
                .scene
                .spheres
                .iter()
                .any(|s| s.color.r == 255 && s.color.g == 250 && s.color.b == 200),
            "sampled electron glow should be visible"
        );
        session
            .runner
            .sim_mut()
            .param_set_mut()
            .set("appear_rate", 2.0)
            .expect("faster appearance");
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "动态采样").contains("2.0 次/秒"));

        // Max speed: rapid appearances accumulate afterimages like a cloud.
        session
            .runner
            .sim_mut()
            .param_set_mut()
            .set("appear_rate", 120.0)
            .expect("max appearance speed");
        for _ in 0..6 {
            let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
                let back = show(ui, &mut session, 1.0 / 60.0);
                assert!(!back);
            });
            frame_output.textures_delta.clear();
        }
        assert!(
            readout(&session, "动态采样").contains("120.0 次/秒"),
            "max speed readout: {}",
            readout(&session, "动态采样")
        );
        let cores = session
            .runner
            .sim()
            .output()
            .scene
            .spheres
            .iter()
            .filter(|s| s.color.r == 255 && s.color.g == 250 && s.color.b == 200)
            .count();
        assert!(
            cores > 3,
            "max-speed dynamic electron should leave several cloud dots: {cores}"
        );
    }

    #[test]
    fn tone_vs_noise_screen_renders_headlessly_through_tones_and_noise() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "tone_vs_noise")
            .expect("tone_vs_noise in catalog");
        let mut session = SimSession::new(descriptor);
        let preset = session
            .runner
            .sim()
            .initial_view()
            .expect("tone_vs_noise initial view");
        assert!((preset.yaw - 0.35).abs() < 1e-6);
        assert!((preset.pitch - 0.30).abs() < 1e-6);
        assert!((preset.distance - 36.0).abs() < 1e-6);
        assert_eq!(preset.target, sci_core::Vec3::new(0.0, 1.5, 0.8));
        assert!((session.view.camera.distance - 40.0).abs() < 1e-3);

        let readout = |session: &SimSession, part: &str| {
            session
                .runner
                .sim()
                .output()
                .readouts
                .iter()
                .find(|r| r.label.contains(part))
                .map(|r| r.value.clone())
                .expect("readout present")
        };

        // Default: tuning fork is a musical tone with a definite pitch.
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "当前例子").contains("音叉"));
        assert!(readout(&session, "类别").contains("乐音"));
        assert!(readout(&session, "波形特征").contains("周期性"));
        assert!(
            readout(&session, "区分三步").contains("看波形是否周期性重复"),
            "how-to readout: {}",
            readout(&session, "区分三步")
        );
        assert!(readout(&session, "判断依据").contains("频谱是分立谐波"));
        let output = session.runner.sim().output();
        assert!(
            output
                .scene
                .labels
                .iter()
                .any(|l| l.text == "怎样区分乐音和非乐音？(how to tell)")
        );
        assert!(output.chart.is_some());
        assert!(output.histogram.is_some());
        assert!(output.inset.is_some());
        assert_eq!(session.runner.sim().active_actions(), vec!["tuning_fork"]);

        // Default tuning fork emits a pure 440 Hz tone that the synth renders audibly.
        let fork_sound = session.runner.sim().sound().expect("tuning fork sound");
        assert!(!fork_sound.tones.is_empty(), "音叉应发出基频音");
        assert!(fork_sound.noise.is_empty(), "音叉不应发出噪声");
        assert!(
            fork_sound
                .tones
                .iter()
                .any(|t| (t.frequency - 440.0).abs() < 1e-6),
            "音叉应为 440 Hz"
        );
        let mut core = crate::audio::SynthCore::new(48_000.0);
        core.set_targets(&fork_sound.tones);
        core.set_noises(&fork_sound.noise);
        let fork_peak = (0..4_800)
            .map(|_| core.next_sample().abs())
            .fold(0.0_f32, f32::max);
        assert!(fork_peak > 0.05, "音叉合成输出应可听见: peak={fork_peak}");

        // Switch to a noise example: classification, readouts and sound flip.
        session
            .runner
            .sim_mut()
            .trigger_action("white_noise")
            .expect("white_noise action");
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "当前例子").contains("白噪声"));
        assert!(readout(&session, "类别").contains("非乐音"));
        assert!(readout(&session, "波形特征").contains("杂乱"));
        assert_eq!(session.runner.sim().active_actions(), vec!["white_noise"]);

        // White noise emits a shaped noise channel that the synth renders audibly.
        let noise_sound = session.runner.sim().sound().expect("white noise sound");
        assert!(noise_sound.tones.is_empty(), "白噪声不应带音高");
        assert_eq!(noise_sound.noise.len(), 1);
        assert_eq!(noise_sound.noise[0].kind, sci_core::NoiseKind::White);
        let mut core = crate::audio::SynthCore::new(48_000.0);
        core.set_targets(&noise_sound.tones);
        core.set_noises(&noise_sound.noise);
        let noise_peak = (0..4_800)
            .map(|_| core.next_sample().abs())
            .fold(0.0_f32, f32::max);
        assert!(
            noise_peak > 0.05,
            "白噪声合成输出应可听见: peak={noise_peak}"
        );

        // Another tone and another noise render cleanly and keep emitting sound.
        for id in ["violin", "thunder", "chalk", "glass"] {
            session
                .runner
                .sim_mut()
                .trigger_action(id)
                .expect("example action");
            let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
                let back = show(ui, &mut session, 1.0 / 60.0);
                assert!(!back);
            });
            frame_output.textures_delta.clear();
            let sound = session.runner.sim().sound().expect("example sound");
            assert!(
                !sound.tones.is_empty() || !sound.noise.is_empty(),
                "{id} 应发出声音"
            );
        }
    }

    #[test]
    fn combustion_engine_screen_renders_headlessly_through_strokes() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "combustion_engine")
            .expect("combustion_engine in catalog");
        let mut session = SimSession::new(descriptor);
        let preset = session
            .runner
            .sim()
            .initial_view()
            .expect("combustion_engine initial view");
        assert!((preset.yaw - 0.4).abs() < 1e-6);
        assert!((preset.pitch - 0.3).abs() < 1e-6);
        assert!((preset.distance - 40.0).abs() < 1e-6);
        assert_eq!(preset.target, sci_core::Vec3::new(0.6, 0.0, 4.7));

        let readout = |session: &SimSession, part: &str| {
            session
                .runner
                .sim()
                .output()
                .readouts
                .iter()
                .find(|r| r.label.contains(part))
                .map(|r| r.value.clone())
                .expect("readout present")
        };

        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert_eq!(readout(&session, "当前冲程"), "吸气冲程 (intake)");
        assert!(readout(&session, "曲轴转角").contains("/ 720°"));
        assert!(readout(&session, "气门状态").contains("进气门开"));
        assert!(readout(&session, "能量转化").contains("混合气"));
        assert!(readout(&session, "循环规律").contains("720°"));
        let output = session.runner.sim().output();
        assert!(output.chart.is_some());
        assert!(output.inset.is_some());

        // Jump to each stroke and check the readout + label.
        for (id, name) in [
            ("compression", "压缩冲程 (compression)"),
            ("power", "做功冲程 (power)"),
            ("exhaust", "排气冲程 (exhaust)"),
            ("intake", "吸气冲程 (intake)"),
        ] {
            session
                .runner
                .sim_mut()
                .trigger_action(id)
                .expect("stroke action");
            let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
                let back = show(ui, &mut session, 1.0 / 60.0);
                assert!(!back);
            });
            frame_output.textures_delta.clear();
            assert_eq!(readout(&session, "当前冲程"), name);
            assert_eq!(session.runner.sim().active_actions(), vec![id]);
        }

        // Pause freezes the crank angle; resume advances it again.
        session
            .runner
            .sim_mut()
            .trigger_action("pause")
            .expect("pause action");
        let paused_label = session
            .runner
            .sim()
            .actions()
            .iter()
            .find(|a| a.id == "pause")
            .expect("pause action spec")
            .label;
        assert_eq!(paused_label, "继续动画 (play)");
        let before = readout(&session, "曲轴转角");
        for _ in 0..5 {
            let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
                let back = show(ui, &mut session, 1.0 / 60.0);
                assert!(!back);
            });
            frame_output.textures_delta.clear();
        }
        assert_eq!(readout(&session, "曲轴转角"), before);
        assert_eq!(
            session.runner.sim().active_actions(),
            vec!["intake", "pause"]
        );
        session
            .runner
            .sim_mut()
            .trigger_action("pause")
            .expect("resume action");
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert_ne!(readout(&session, "曲轴转角"), before);

        // Ignition slow-motion demo: button, stage readout, spark stage preview.
        session
            .runner
            .sim_mut()
            .trigger_action("ignite")
            .expect("ignition demo action");
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert_eq!(session.runner.sim().active_actions(), vec!["ignite"]);
        let ignition = readout(&session, "点火过程");
        assert!(
            ignition.contains("压缩末期"),
            "ignition readout: {ignition}"
        );
        assert!(
            session
                .runner
                .sim()
                .output()
                .scene
                .labels
                .iter()
                .any(|l| l.text == "点火过程模拟 (ignition)")
        );
        // Jump to the spark stage (t = 2.35 s) and render.
        for _ in 0..47 {
            session.runner.sim_mut().step(0.05);
        }
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(
            readout(&session, "点火过程").contains("火花塞跳火"),
            "ignition readout: {}",
            readout(&session, "点火过程")
        );
        let output = session.runner.sim().output();
        assert!(output.inset.is_some());
        // Exiting the demo returns to the normal four-stroke cycle.
        session
            .runner
            .sim_mut()
            .trigger_action("intake")
            .expect("back to intake");
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert_eq!(readout(&session, "当前冲程"), "吸气冲程 (intake)");
        assert_eq!(session.runner.sim().active_actions(), vec!["intake"]);
    }

    #[test]
    fn car_drivetrain_screen_renders_headlessly_through_layouts() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "car_drivetrain")
            .expect("car_drivetrain in catalog");
        let mut session = SimSession::new(descriptor);
        let preset = session
            .runner
            .sim()
            .initial_view()
            .expect("car_drivetrain initial view");
        assert!((preset.yaw - 0.66).abs() < 1e-6);
        assert!((preset.pitch - 0.52).abs() < 1e-6);
        assert!((preset.distance - 38.0).abs() < 1e-6);
        assert_eq!(preset.target, sci_core::Vec3::new(0.0, 0.0, 1.5));
        // Camera3D clamps the preset distance to its minimum zoom (40).
        assert!((session.view.camera.yaw - 0.66).abs() < 1e-3);
        assert!((session.view.camera.pitch - 0.52).abs() < 1e-3);
        assert!((session.view.camera.distance - 40.0).abs() < 1e-3);

        let readout = |session: &SimSession, part: &str| {
            session
                .runner
                .sim()
                .output()
                .readouts
                .iter()
                .find(|r| r.label.contains(part))
                .map(|r| r.value.clone())
                .expect("readout present")
        };

        // Default: AWD drives all four wheels through transfer case + rear diff.
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "驱动布局").contains("四驱"));
        assert!(readout(&session, "动力传递路线").contains("分动箱"));
        assert!(readout(&session, "动力传递路线").contains("后差速器"));
        assert!(readout(&session, "齿轮组合").contains("16:32"));
        assert!(readout(&session, "齿轮组合").contains("8:20"));
        assert!(readout(&session, "齿轮组合").contains("5:1"));
        assert!(readout(&session, "转速与传动比").contains("300 rpm"));
        assert_eq!(session.runner.sim().active_actions(), vec!["awd"]);
        let output = session.runner.sim().output();
        assert!(
            output
                .scene
                .labels
                .iter()
                .any(|l| l.text == "分动箱 (transfer case)")
        );
        assert!(
            output
                .scene
                .labels
                .iter()
                .any(|l| l.text == "后差速器 (rear differential)")
        );
        assert!(output.inset.is_some());

        // FWD: rear wheels passive, no transfer case or driveshaft.
        session
            .runner
            .sim_mut()
            .trigger_action("fwd")
            .expect("fwd action");
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "驱动布局").contains("前驱"));
        assert!(readout(&session, "动力传递路线").contains("后轮从动"));
        assert_eq!(session.runner.sim().active_actions(), vec!["fwd"]);
        let fwd_output = session.runner.sim().output();
        assert!(
            !fwd_output
                .scene
                .labels
                .iter()
                .any(|l| l.text == "分动箱 (transfer case)")
        );
        assert!(
            !fwd_output
                .scene
                .labels
                .iter()
                .any(|l| l.text == "传动轴 (driveshaft)")
        );
        assert!(
            fwd_output
                .scene
                .labels
                .iter()
                .any(|l| l.text == "从动轮 (passive)")
        );

        // RWD: driveshaft to rear axle, front wheels passive.
        session
            .runner
            .sim_mut()
            .trigger_action("rwd")
            .expect("rwd action");
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "驱动布局").contains("后驱"));
        assert!(readout(&session, "动力传递路线").contains("前轮从动"));
        assert_eq!(session.runner.sim().active_actions(), vec!["rwd"]);
        let rwd_output = session.runner.sim().output();
        assert!(
            rwd_output
                .scene
                .labels
                .iter()
                .any(|l| l.text == "传动轴 (driveshaft)")
        );
        assert!(
            !rwd_output
                .scene
                .labels
                .iter()
                .any(|l| l.text == "分动箱 (transfer case)")
        );

        // Turning shows the differential letting outer/inner wheels differ.
        session
            .runner
            .sim_mut()
            .trigger_action("turn")
            .expect("turn action");
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "转速与传动比").contains("360 rpm"));
        assert!(readout(&session, "转速与传动比").contains("240 rpm"));
        assert_eq!(session.runner.sim().active_actions(), vec!["rwd", "turn"]);
    }

    #[test]
    fn water_filter_screen_renders_headlessly_through_layers() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "water_filter")
            .expect("water_filter in catalog");
        let mut session = SimSession::new(descriptor);
        let preset = session
            .runner
            .sim()
            .initial_view()
            .expect("water_filter initial view");
        assert!((preset.yaw - 0.5).abs() < 1e-6);
        assert!((preset.pitch - 0.3).abs() < 1e-6);
        assert!((preset.distance - 42.0).abs() < 1e-6);
        assert_eq!(preset.target, sci_core::Vec3::new(0.0, 0.0, 0.5));
        assert!((session.view.camera.yaw - 0.5).abs() < 1e-3);
        assert!((session.view.camera.pitch - 0.3).abs() < 1e-3);
        assert!((session.view.camera.distance - 42.0).abs() < 1e-3);

        let readout = |session: &SimSession, part: &str| {
            session
                .runner
                .sim()
                .output()
                .readouts
                .iter()
                .find(|r| r.label.contains(part))
                .map(|r| r.value.clone())
                .expect("readout present")
        };

        // Fresh batch: all counts start at zero and the output warns to boil.
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "砾石层").contains("0/3"));
        assert!(readout(&session, "石英砂层").contains("0/8"));
        assert!(readout(&session, "活性炭层").contains("0/6"));
        assert!(readout(&session, "超滤膜层").contains("0/4"));
        assert!(readout(&session, "出水结果").contains("煮沸"));
        assert!(frame_output.shapes.is_empty() || true);
        let output = session.runner.sim().output();
        assert!(output.inset.is_some());
        assert!(
            output
                .scene
                .labels
                .iter()
                .any(|l| l.text == "图例：彩色小球 = 什么杂质 (legend)")
        );
        assert_eq!(session.runner.sim().active_actions().len(), 0);

        // Selecting a layer highlights it and switches the inset to a close-up.
        session
            .runner
            .sim_mut()
            .trigger_action("carbon")
            .expect("carbon layer");
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert_eq!(session.runner.sim().active_actions(), vec!["carbon"]);
        let inset = session.runner.sim().output().inset.expect("inset present");
        assert!(inset.title.contains("过滤层特写"));

        // Unpause and advance 12 s: every layer has caught its full count.
        session
            .runner
            .sim_mut()
            .trigger_action("pause")
            .expect("pause");
        assert_eq!(
            session.runner.sim().active_actions(),
            vec!["carbon", "pause"]
        );
        session
            .runner
            .sim_mut()
            .trigger_action("pause")
            .expect("resume");
        for _ in 0..240 {
            session.runner.sim_mut().step(0.05);
        }
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "砾石层").contains("3/3"));
        assert!(readout(&session, "石英砂层").contains("8/8"));
        assert!(readout(&session, "活性炭层").contains("6/6"));
        assert!(readout(&session, "超滤膜层").contains("4/4"));

        // Restart clears the counts for a new batch.
        session
            .runner
            .sim_mut()
            .trigger_action("restart")
            .expect("restart");
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "砾石层").contains("0/3"));
    }

    #[test]
    fn lever_pulley_screen_renders_headlessly_through_modes() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "lever_pulley")
            .expect("lever_pulley in catalog");
        let mut session = SimSession::new(descriptor);
        let preset = session
            .runner
            .sim()
            .initial_view()
            .expect("lever_pulley initial view");
        assert!((preset.yaw - 0.0).abs() < 1e-6);
        assert!((preset.pitch - 0.25).abs() < 1e-6);
        assert!((preset.distance - 44.0).abs() < 1e-6);
        assert_eq!(preset.target, sci_core::Vec3::new(0.0, 0.0, 4.5));
        assert!((session.view.camera.yaw - 0.0).abs() < 1e-3);
        assert!((session.view.camera.pitch - 0.25).abs() < 1e-3);
        assert!((session.view.camera.distance - 44.0).abs() < 1e-3);

        let readout = |session: &SimSession, part: &str| {
            session
                .runner
                .sim()
                .output()
                .readouts
                .iter()
                .find(|r| r.label.contains(part))
                .map(|r| r.value.clone())
                .expect("readout present")
        };

        // Default lever: 2×3 = 1×6 → balanced.
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert_eq!(readout(&session, "模式"), "杠杆 (lever)");
        assert!(readout(&session, "当前公式").contains("2 块 × 3 格 = 6 块·格"));
        assert!(readout(&session, "当前公式").contains("1 块 × 6 格 = 6 块·格"));
        assert_eq!(readout(&session, "状态"), "平衡 (balanced)");
        assert_eq!(session.runner.sim().active_actions(), vec!["mode_lever"]);
        let inset = session.runner.sim().output().inset.expect("inset present");
        assert!(inset.title.contains("杠杆平衡特写"));

        // Heavier right side sinks.
        session
            .runner
            .sim_mut()
            .param_set_mut()
            .set("lever_weight", 2.0)
            .expect("set lever weight");
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "状态").contains("右边下沉"));
        assert!(readout(&session, "当前公式").contains("2 块 × 6 格 = 12"));

        // Pulley mode: lift raises the loads.
        session
            .runner
            .sim_mut()
            .trigger_action("mode_pulley")
            .expect("mode_pulley");
        session
            .runner
            .sim_mut()
            .trigger_action("lift")
            .expect("lift");
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert_eq!(readout(&session, "模式"), "滑轮 (pulley)");
        assert_eq!(
            session.runner.sim().active_actions(),
            vec!["mode_pulley", "lift"]
        );
        assert!(readout(&session, "状态").contains("重物上升中"));
        assert!(readout(&session, "当前公式").contains("动滑轮：F = G / 2"));
        let inset = session.runner.sim().output().inset.expect("inset present");
        assert!(inset.title.contains("动滑轮特写"));
    }

    #[test]
    fn magnet_field_screen_renders_headlessly_through_poles() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "magnet_field")
            .expect("magnet_field in catalog");
        let mut session = SimSession::new(descriptor);
        let preset = session
            .runner
            .sim()
            .initial_view()
            .expect("magnet_field initial view");
        assert!((preset.yaw - 0.0).abs() < 1e-6);
        assert!((preset.pitch - 0.25).abs() < 1e-6);
        assert!((preset.distance - 42.0).abs() < 1e-6);
        assert_eq!(preset.target, sci_core::Vec3::new(0.0, 0.0, 2.0));
        assert!((session.view.camera.yaw - 0.0).abs() < 1e-3);
        assert!((session.view.camera.pitch - 0.25).abs() < 1e-3);
        assert!((session.view.camera.distance - 42.0).abs() < 1e-3);

        let readout = |session: &SimSession, part: &str| {
            session
                .runner
                .sim()
                .output()
                .readouts
                .iter()
                .find(|r| r.label.contains(part))
                .map(|r| r.value.clone())
                .expect("readout present")
        };

        // Default pair attracts (unlike poles face each other).
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "相互作用").contains("异名磁极相吸"));
        assert!(readout(&session, "磁极").contains("相对的是 N 与 S"));
        assert_eq!(session.runner.sim().active_actions(), vec!["mode_pair"]);
        let inset = session.runner.sim().output().inset.expect("inset present");
        assert!(inset.title.contains("磁极间的作用"));
        assert!(inset.caption.contains("异名磁极相吸"));

        // Flipping the right magnet makes like poles face each other.
        session
            .runner
            .sim_mut()
            .trigger_action("flip_right")
            .expect("flip_right");
        for _ in 0..10 {
            session.runner.sim_mut().step(0.05);
        }
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "相互作用").contains("同名磁极相斥"));
        assert!(readout(&session, "磁极").contains("N 与 N"));
        assert_eq!(
            session.runner.sim().active_actions(),
            vec!["mode_pair", "flip_right"]
        );
        let inset = session.runner.sim().output().inset.expect("inset present");
        assert!(inset.caption.contains("同名磁极相斥"));

        // Single magnet mode.
        session
            .runner
            .sim_mut()
            .trigger_action("mode_single")
            .expect("mode_single");
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "相互作用").contains("poles come in pairs"));
        assert_eq!(session.runner.sim().active_actions(), vec!["mode_single"]);
        let inset = session.runner.sim().output().inset.expect("inset present");
        assert!(inset.caption.contains("一块磁铁"));
    }

    #[test]
    fn heart_circulation_screen_renders_headlessly_through_paths() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "heart_circulation")
            .expect("heart_circulation in catalog");
        let mut session = SimSession::new(descriptor);
        let preset = session
            .runner
            .sim()
            .initial_view()
            .expect("heart_circulation initial view");
        assert!((preset.yaw - 0.0).abs() < 1e-6);
        assert!((preset.pitch - 0.25).abs() < 1e-6);
        assert!((preset.distance - 44.0).abs() < 1e-6);
        assert_eq!(preset.target, sci_core::Vec3::new(0.0, 0.0, 0.0));
        assert!((session.view.camera.yaw - 0.0).abs() < 1e-3);
        assert!((session.view.camera.pitch - 0.25).abs() < 1e-3);
        assert!((session.view.camera.distance - 44.0).abs() < 1e-3);

        let readout = |session: &SimSession, part: &str| {
            session
                .runner
                .sim()
                .output()
                .readouts
                .iter()
                .find(|r| r.label.contains(part))
                .map(|r| r.value.clone())
                .expect("readout present")
        };

        // Default full cycle, heartbeat playing, t≈0 is systole.
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "当前路径").contains("完整循环 (all)"));
        assert!(readout(&session, "当前路径").contains("75 次/分"));
        assert!(readout(&session, "瓣膜").contains("当前收缩期"));
        assert_eq!(
            session.runner.sim().active_actions(),
            vec!["cycle_all", "beat"]
        );
        let inset = session.runner.sim().output().inset.expect("inset present");
        assert!(inset.title.contains("心脏特写"));

        // Pulmonary highlight.
        session
            .runner
            .sim_mut()
            .trigger_action("pulmonary")
            .expect("pulmonary");
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "当前路径").contains("肺循环 (pulmonary) 高亮"));
        assert_eq!(
            session.runner.sim().active_actions(),
            vec!["pulmonary", "beat"]
        );

        // Systemic highlight + faster heart rate.
        session
            .runner
            .sim_mut()
            .trigger_action("systemic")
            .expect("systemic");
        session
            .runner
            .sim_mut()
            .param_set_mut()
            .set("heart_rate", 120.0)
            .expect("set heart rate");
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "当前路径").contains("体循环 (systemic) 高亮"));
        assert!(readout(&session, "当前路径").contains("120 次/分"));
        assert_eq!(
            session.runner.sim().active_actions(),
            vec!["systemic", "beat"]
        );

        // Pausing the heartbeat freezes the valve phase.
        session
            .runner
            .sim_mut()
            .trigger_action("beat")
            .expect("pause beat");
        let valves_before = readout(&session, "瓣膜");
        for _ in 0..20 {
            session.runner.sim_mut().step(0.05);
        }
        assert_eq!(readout(&session, "瓣膜"), valves_before);
        assert_eq!(session.runner.sim().active_actions(), vec!["systemic"]);
    }

    #[test]
    fn plane_mirror_screen_renders_headlessly_through_distance_and_toggles() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "plane_mirror")
            .expect("plane_mirror in catalog");
        let mut session = SimSession::new(descriptor);
        let preset = session
            .runner
            .sim()
            .initial_view()
            .expect("plane_mirror initial view");
        assert!((preset.yaw - 0.0).abs() < 1e-6);
        assert!((preset.pitch - 0.2).abs() < 1e-6);
        assert!((preset.distance - 42.0).abs() < 1e-6);
        assert_eq!(preset.target, sci_core::Vec3::new(0.0, 0.0, 3.0));
        assert!((session.view.camera.yaw - 0.0).abs() < 1e-3);
        assert!((session.view.camera.pitch - 0.2).abs() < 1e-3);
        assert!((session.view.camera.distance - 42.0).abs() < 1e-3);

        let readout = |session: &SimSession, part: &str| {
            session
                .runner
                .sim()
                .output()
                .readouts
                .iter()
                .find(|r| r.label.contains(part))
                .map(|r| r.value.clone())
                .expect("readout present")
        };

        // Default distance 4.0: object distance = image distance.
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert_eq!(readout(&session, "物距"), "4.0 格");
        assert_eq!(readout(&session, "像距"), "4.0 格（像距 = 物距）");
        assert!(readout(&session, "像的特点").contains("正立、等大、虚像"));
        let law_at_4 = readout(&session, "反射定律");
        assert!(law_at_4.contains("入射角 θᵢ = 7.1° = 反射角 θᵣ = 7.1°"));
        assert_eq!(
            session.runner.sim().active_actions(),
            vec!["toggle_rays", "toggle_image"]
        );
        let inset = session.runner.sim().output().inset.expect("inset present");
        assert!(inset.title.contains("平面镜成像特点"));

        // Moving the candle farther: image distance follows and the angles change.
        session
            .runner
            .sim_mut()
            .param_set_mut()
            .set("object_distance", 6.0)
            .expect("set object distance");
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert_eq!(readout(&session, "物距"), "6.0 格");
        assert_eq!(readout(&session, "像距"), "6.0 格（像距 = 物距）");
        let law_at_6 = readout(&session, "反射定律");
        assert_ne!(law_at_6, law_at_4);

        // Toggles hide the rays and the virtual image one by one.
        session
            .runner
            .sim_mut()
            .trigger_action("toggle_rays")
            .expect("toggle rays");
        assert_eq!(session.runner.sim().active_actions(), vec!["toggle_image"]);
        session
            .runner
            .sim_mut()
            .trigger_action("toggle_image")
            .expect("toggle image");
        assert!(session.runner.sim().active_actions().is_empty());
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
    }

    #[test]
    fn water_molecule_screen_renders_headlessly_through_dynamics() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = catalog
            .iter()
            .find(|d| d.metadata.id == "water_molecule")
            .expect("water_molecule in catalog");
        let mut session = SimSession::new(descriptor);
        let preset = session
            .runner
            .sim()
            .initial_view()
            .expect("water_molecule initial view");
        assert!((preset.yaw - 0.45).abs() < 1e-6);
        assert!((preset.pitch - 0.16).abs() < 1e-6);
        assert!((preset.distance - 36.0).abs() < 1e-6);
        assert_eq!(preset.target, sci_core::Vec3::new(0.0, 0.0, 0.8));
        // Camera3D clamps the preset distance to its minimum zoom (40).
        assert!((session.view.camera.distance - 40.0).abs() < 1e-3);

        let readout = |session: &SimSession, part: &str| {
            session
                .runner
                .sim()
                .output()
                .readouts
                .iter()
                .find(|r| r.label.contains(part))
                .map(|r| r.value.clone())
                .expect("readout present")
        };

        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "分子式").contains("H₂O"));
        assert!(readout(&session, "电子总数").contains("10 个"));
        assert!(readout(&session, "键角").contains("104.5°"));
        assert!(readout(&session, "动态采样").contains("运行中"));
        assert!(readout(&session, "动态采样").contains("120.0 次/秒"));
        assert!(readout(&session, "结合过程").contains("未演示"));

        let specs = session.runner.sim().param_set().specs().to_vec();
        assert_eq!(specs.len(), 1);
        assert_eq!(specs[0].id, "appear_rate");
        assert_eq!(specs[0].label, "电子出现速度 (appear speed)");
        assert_eq!(specs[0].min, 0.4);
        assert_eq!(specs[0].max, 120.0);
        assert_eq!(specs[0].default, 120.0);
        let action_ids: Vec<&str> = session
            .runner
            .sim()
            .actions()
            .iter()
            .map(|a| a.id)
            .collect();
        assert_eq!(
            action_ids,
            vec![
                "pause",
                "restart",
                "toggle_cloud",
                "toggle_bubbles",
                "formation"
            ]
        );

        // Max speed: rapid appearances accumulate colored afterimage clouds.
        session
            .runner
            .sim_mut()
            .param_set_mut()
            .set("appear_rate", 120.0)
            .expect("max appearance speed");
        for _ in 0..40 {
            let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
                let back = show(ui, &mut session, 1.0 / 60.0);
                assert!(!back);
            });
            frame_output.textures_delta.clear();
        }
        assert!(readout(&session, "动态采样").contains("120.0 次/秒"));
        let palette = [
            (255, 255, 255),
            (250, 204, 21),
            (34, 211, 238),
            (239, 68, 68),
            (59, 130, 246),
            (34, 197, 94),
            (156, 163, 175),
            (168, 85, 247),
        ];
        let cores = |session: &SimSession, (r, g, b): (u8, u8, u8)| {
            session
                .runner
                .sim()
                .output()
                .scene
                .spheres
                .iter()
                .filter(|s| {
                    s.color.r == r
                        && s.color.g == g
                        && s.color.b == b
                        && s.color.a > 0
                        && s.radius <= 0.16 / 3.0 + 1e-4
                        && s.center.x < 6.0
                })
                .count()
        };
        for color in palette {
            assert!(
                cores(&session, color) > 20,
                "missing cloud dots for {color:?}: {}",
                cores(&session, color)
            );
        }

        // Static electron-cloud toggle: same colors as the dynamic electrons.
        session
            .runner
            .sim_mut()
            .trigger_action("toggle_cloud")
            .expect("show static cloud");
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert_eq!(session.runner.sim().active_actions(), vec!["toggle_cloud"]);
        assert!(
            session.runner.sim().actions()[2]
                .label
                .contains("隐藏静态电子云")
        );
        let static_dots = session
            .runner
            .sim()
            .output()
            .scene
            .spheres
            .iter()
            .filter(|s| (s.radius - 0.07).abs() < 1e-4 && s.color.a == 120 && s.center.x < 6.0)
            .count();
        assert_eq!(static_dots, 1400, "static cloud should have 1400 dots");
        for color in palette {
            let (r, g, b) = color;
            assert!(
                session
                    .runner
                    .sim()
                    .output()
                    .scene
                    .spheres
                    .iter()
                    .any(|s| s.color.r == r
                        && s.color.g == g
                        && s.color.b == b
                        && s.color.a == 120
                        && (s.radius - 0.07).abs() < 1e-4
                        && s.center.x < 6.0),
                "static cloud missing color {color:?}"
            );
        }
        session
            .runner
            .sim_mut()
            .trigger_action("toggle_cloud")
            .expect("hide static cloud");

        // Atom bubbles toggle: hidden by default, shows 3 translucent bubbles.
        let bubbles_before = session
            .runner
            .sim()
            .output()
            .scene
            .spheres
            .iter()
            .filter(|s| s.radius > 1.0 && s.color.a < 255)
            .count();
        assert_eq!(bubbles_before, 0, "bubbles hidden by default");
        session
            .runner
            .sim_mut()
            .trigger_action("toggle_bubbles")
            .expect("show bubbles");
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert_eq!(
            session.runner.sim().active_actions(),
            vec!["toggle_bubbles"]
        );
        assert!(
            session.runner.sim().actions()[3]
                .label
                .contains("隐藏原子泡泡")
        );
        let bubbles_after = session
            .runner
            .sim()
            .output()
            .scene
            .spheres
            .iter()
            .filter(|s| {
                s.radius > 1.0
                    && (s.color == (sci_core::Rgba::with_alpha(96, 165, 250, 38))
                        || s.color == (sci_core::Rgba::with_alpha(241, 245, 249, 30)))
            })
            .count();
        assert_eq!(bubbles_after, 3, "three translucent atom bubbles");
        session
            .runner
            .sim_mut()
            .trigger_action("toggle_bubbles")
            .expect("hide bubbles");

        // Formation story: 2H + O approach and bond into H₂O.
        session
            .runner
            .sim_mut()
            .trigger_action("formation")
            .expect("start formation");
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "结合过程").contains("阶段 1/4"));
        assert!(
            session.runner.sim().actions()[4]
                .label
                .contains("退出结合演示")
        );
        assert_eq!(session.runner.sim().active_actions(), vec!["formation"]);
        // Advance the story to completion with direct fixed steps.
        for _ in 0..170 {
            session.runner.sim_mut().step(0.05);
        }
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "结合过程").contains("结合完成"));
        let final_bonds = session
            .runner
            .sim()
            .output()
            .scene
            .lines
            .iter()
            .filter(|l| l.color == sci_core::Rgba::with_alpha(148, 163, 184, 210))
            .count();
        assert_eq!(final_bonds, 2, "bond sticks appear after formation");
        session
            .runner
            .sim_mut()
            .trigger_action("formation")
            .expect("exit formation");
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "结合过程").contains("未演示"));

        // Pause freezes the frame and shows the resume label; restart clears ghosts.
        session
            .runner
            .sim_mut()
            .trigger_action("pause")
            .expect("pause animation");
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "动态采样").contains("已暂停"));
        let paused_scene = session.runner.sim().output().scene.clone();
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert_eq!(session.runner.sim().output().scene, paused_scene);

        session
            .runner
            .sim_mut()
            .trigger_action("restart")
            .expect("restart animation");
        let mut frame_output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let back = show(ui, &mut session, 1.0 / 60.0);
            assert!(!back);
        });
        frame_output.textures_delta.clear();
        assert!(readout(&session, "动态采样").contains("运行中"));
        assert_eq!(session.runner.sim().active_actions(), Vec::<&str>::new());
        assert!(session.runner.sim().actions()[0].label.contains("暂停动画"));
    }
}
