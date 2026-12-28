//! egui panels: auto-generated parameter sliders, readout cards and transport controls.

use egui::{RichText, Ui};
use sci_core::{ActionSpec, ParamSet, Readout};

use crate::theme::{ACCENT, CARD_BG, HINT_TEXT, TITLE_COLOR};

/// Generates one slider per [`sci_core::ParamSpec`], plus a reset-to-default button.
pub struct ParamPanel;

impl ParamPanel {
    /// Shows all parameters of `params`; returns `true` if any value changed.
    pub fn show(ui: &mut Ui, params: &mut ParamSet) -> bool {
        let specs = params.specs().to_vec();
        let mut changed = false;
        for spec in specs {
            let mut value = params.get(spec.id).unwrap_or(spec.default);
            ui.label(
                RichText::new(spec.label)
                    .strong()
                    .size(16.0)
                    .color(TITLE_COLOR),
            );
            if !spec.description.is_empty() {
                ui.label(RichText::new(spec.description).size(12.0).color(HINT_TEXT));
            }
            let suffix = if spec.unit.is_empty() {
                String::new()
            } else {
                format!(" {}", spec.unit)
            };
            let slider = egui::Slider::new(&mut value, spec.min..=spec.max)
                .step_by(spec.step)
                .fixed_decimals(2)
                .suffix(suffix);
            let response = ui.add(slider);
            if response.changed() && params.set(spec.id, value).is_ok() {
                changed = true;
            }
            if (value - spec.default).abs() > spec.step * 0.5
                && ui
                    .small_button(format!("恢复默认 ({:.2})", spec.default))
                    .clicked()
                && params.set(spec.id, spec.default).is_ok()
            {
                changed = true;
            }
            ui.add_space(8.0);
        }
        changed
    }
}

/// Shows numeric readout cards in a wrapping row.
pub struct ReadoutStrip;

impl ReadoutStrip {
    /// Renders each readout as a full-width card with the label left and value right.
    pub fn show(ui: &mut Ui, readouts: &[Readout]) {
        let row_width = ui.available_width();
        ui.vertical(|ui| {
            for readout in readouts {
                egui::Frame::NONE
                    .fill(CARD_BG)
                    .corner_radius(8.0)
                    .inner_margin(4.0)
                    .show(ui, |ui| {
                        ui.set_min_width((row_width - 20.0).max(80.0));
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&readout.label).size(12.0).color(HINT_TEXT));
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        RichText::new(&readout.value)
                                            .size(15.0)
                                            .strong()
                                            .color(TITLE_COLOR),
                                    );
                                },
                            );
                        });
                    });
                ui.add_space(3.0);
            }
        });
    }
}

/// Row of one-shot action buttons declared by a simulation.
pub struct ActionBar;

impl ActionBar {
    /// Shows the action buttons; returns the id of the clicked action, if any.
    ///
    /// Buttons whose id appears in `active` are drawn with the amber active fill.
    pub fn show(ui: &mut Ui, actions: &[ActionSpec], active: &[&str]) -> Option<&'static str> {
        let mut clicked = None;
        ui.horizontal_wrapped(|ui| {
            for action in actions {
                let fill = if active.contains(&action.id) {
                    egui::Color32::from_rgb(217, 119, 6)
                } else {
                    egui::Color32::from_rgb(37, 99, 235)
                };
                let button = egui::Button::new(
                    RichText::new(action.label)
                        .size(17.0)
                        .strong()
                        .color(TITLE_COLOR),
                )
                .min_size(egui::vec2(128.0, 38.0))
                .fill(fill)
                .stroke(egui::Stroke::new(1.2, ACCENT));
                if ui.add(button).on_hover_text(action.description).clicked() {
                    clicked = Some(action.id);
                }
            }
        });
        clicked
    }
}

/// Action requested by the transport controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportAction {
    /// Nothing was clicked.
    None,
    /// Toggle play/pause.
    TogglePause,
    /// Advance exactly one fixed step (only enabled while paused).
    StepOnce,
    /// Reset the simulation.
    Reset,
}

/// Playback controls: play/pause, single step, reset and speed selection.
pub struct TransportBar;

impl TransportBar {
    /// Draws the transport bar; clicking a speed button updates `speed`.
    pub fn show(ui: &mut Ui, paused: bool, speed: &mut f64, sim_time: f64) -> TransportAction {
        let mut action = TransportAction::None;
        ui.horizontal(|ui| {
            let play_label = if paused { "播放" } else { "暂停" };
            if ui.button(play_label).clicked() {
                action = TransportAction::TogglePause;
            }
            if ui.add_enabled(paused, egui::Button::new("单步")).clicked() {
                action = TransportAction::StepOnce;
            }
            if ui.button("重置").clicked() {
                action = TransportAction::Reset;
            }
            ui.separator();
            ui.label(RichText::new("速度").color(HINT_TEXT));
            for option in [0.5_f64, 1.0, 2.0, 4.0] {
                let selected = (*speed - option).abs() < 0.01;
                let label = if (option - option.round()).abs() < 1e-9 {
                    format!("{option:.0}×")
                } else {
                    format!("{option}×")
                };
                if ui.selectable_label(selected, label).clicked() {
                    *speed = option;
                }
            }
            ui.separator();
            let time = if sim_time.is_finite() { sim_time } else { 0.0 };
            ui.label(RichText::new(format!("模拟时间 t = {time:.1} s")).color(ACCENT));
        });
        action
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sci_core::{ParamSpec, Readout};

    fn render(mut ui_fn: impl FnMut(&mut Ui)) {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            egui::CentralPanel::default().show(ui, |ui| ui_fn(ui));
        });
        output.textures_delta.clear();
    }

    /// Renders once and returns the painted shapes, so tests can inspect fill colors.
    fn render_shapes(mut ui_fn: impl FnMut(&mut Ui)) -> Vec<egui::epaint::Shape> {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            egui::CentralPanel::default().show(ui, |ui| ui_fn(ui));
        });
        output.textures_delta.clear();
        output
            .shapes
            .into_iter()
            .map(|clipped| clipped.shape)
            .collect()
    }

    /// Counts how many painted rects use exactly `color` as their fill.
    fn count_rect_fill(shapes: &[egui::epaint::Shape], color: egui::Color32) -> usize {
        shapes
            .iter()
            .filter(|shape| matches!(shape, egui::epaint::Shape::Rect(rect) if rect.fill == color))
            .count()
    }

    #[test]
    fn param_panel_and_readouts_render() {
        let mut params = ParamSet::new(vec![ParamSpec {
            id: "heat",
            label: "加热 / 冷却",
            description: "向右加热",
            min: -1.0,
            max: 1.0,
            default: 0.0,
            step: 0.05,
            unit: "",
        }])
        .expect("valid");
        let readouts = vec![
            Readout {
                label: "温度".to_owned(),
                value: "-15.0 °C".to_owned(),
            },
            Readout {
                label: "状态".to_owned(),
                value: "固态（冰）".to_owned(),
            },
        ];
        render(|ui| {
            let _ = ParamPanel::show(ui, &mut params);
            ReadoutStrip::show(ui, &readouts);
            let mut speed = 1.0;
            let action = TransportBar::show(ui, true, &mut speed, 0.0);
            assert_eq!(action, TransportAction::None);
            let action = TransportBar::show(ui, false, &mut speed, f64::NAN);
            assert_eq!(action, TransportAction::None);
            let actions = [ActionSpec {
                id: "shake",
                label: "摇一摇",
                description: "晃一晃瓶子",
            }];
            assert_eq!(ActionBar::show(ui, &actions, &[]), None);
            assert_eq!(ActionBar::show(ui, &[], &[]), None);
        });
    }

    #[test]
    fn action_bar_renders_active_buttons_headlessly() {
        let actions = [
            ActionSpec {
                id: "key_c",
                label: "C (do)",
                description: "按下 / 松开 C4（261.6 Hz）",
            },
            ActionSpec {
                id: "play_song",
                label: "播放歌曲",
                description: "播歌",
            },
        ];
        let inactive_fill = egui::Color32::from_rgb(37, 99, 235);
        let active_fill = egui::Color32::from_rgb(217, 119, 6);

        let shapes = render_shapes(|ui| {
            assert_eq!(ActionBar::show(ui, &actions, &[]), None);
        });
        assert_eq!(count_rect_fill(&shapes, active_fill), 0);
        assert_eq!(count_rect_fill(&shapes, inactive_fill), 2);

        let shapes = render_shapes(|ui| {
            assert_eq!(ActionBar::show(ui, &actions, &["key_c"]), None);
        });
        assert_eq!(count_rect_fill(&shapes, active_fill), 1);
        assert_eq!(count_rect_fill(&shapes, inactive_fill), 1);

        let shapes = render_shapes(|ui| {
            assert_eq!(ActionBar::show(ui, &actions, &["key_c", "play_song"]), None);
        });
        assert_eq!(count_rect_fill(&shapes, active_fill), 2);
        assert_eq!(count_rect_fill(&shapes, inactive_fill), 0);
    }
}
