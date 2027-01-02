//! Main menu: simulations grouped by subject with subject filter tabs.

use egui::{Color32, CursorIcon, RichText, Sense, Stroke, StrokeKind, Ui};
use sci_core::Subject;
use sci_sims::SimDescriptor;
use sci_viz::theme::{ACCENT, BODY_TEXT, CARD_BG, HINT_TEXT, TITLE_COLOR};

/// Shows the main menu. Returns the catalog index of a clicked simulation card.
pub fn show(
    ui: &mut Ui,
    catalog: &[SimDescriptor],
    selected_subject: &mut Option<Subject>,
) -> Option<usize> {
    egui::Panel::top("home_top").show(ui, |ui| {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("科学模拟平台")
                    .size(26.0)
                    .strong()
                    .color(TITLE_COLOR),
            );
            ui.label(
                RichText::new(format!("共 {} 个模拟", catalog.len()))
                    .size(13.0)
                    .color(HINT_TEXT),
            );
        });
        ui.label(
            RichText::new("按学科选一个模拟，开始动手探索吧")
                .size(14.0)
                .color(BODY_TEXT),
        );
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            if ui
                .selectable_label(selected_subject.is_none(), RichText::new("全部").size(15.0))
                .clicked()
            {
                *selected_subject = None;
            }
            for subject in subjects_present(catalog) {
                let selected = *selected_subject == Some(subject);
                if ui
                    .selectable_label(selected, RichText::new(subject.label()).size(15.0))
                    .clicked()
                {
                    *selected_subject = Some(subject);
                }
            }
        });
        ui.add_space(6.0);
    });

    egui::CentralPanel::default()
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .show(ui, |ui| {
                    ui.add_space(8.0);
                    let mut clicked = None;
                    let mut any_section = false;
                    let subjects: Vec<Subject> = match selected_subject {
                        Some(subject) => vec![*subject],
                        None => Subject::ALL.to_vec(),
                    };
                    for subject in subjects {
                        let groups = branch_groups_for_subject(catalog, subject);
                        if groups.is_empty() {
                            continue;
                        }
                        for (branch, entries) in groups {
                            any_section = true;
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(section_heading(subject, branch))
                                        .size(21.0)
                                        .strong()
                                        .color(subject_color(subject)),
                                );
                                ui.label(
                                    RichText::new(format!("· {} 个模拟", entries.len()))
                                        .size(13.0)
                                        .color(HINT_TEXT),
                                );
                            });
                            ui.add_space(4.0);
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = egui::vec2(14.0, 14.0);
                                for (index, descriptor) in entries {
                                    if simulation_card(ui, descriptor).clicked() {
                                        clicked = Some(index);
                                    }
                                }
                            });
                            ui.add_space(10.0);
                        }
                    }
                    if !any_section {
                        ui.add_space(24.0);
                        ui.label(
                            RichText::new("这个学科还没有模拟，敬请期待。")
                                .size(15.0)
                                .color(HINT_TEXT),
                        );
                    }
                    clicked
                })
                .inner
        })
        .inner
}

/// Subjects that have at least one simulation, in [`Subject::ALL`] order.
fn subjects_present(catalog: &[SimDescriptor]) -> Vec<Subject> {
    Subject::ALL
        .into_iter()
        .filter(|subject| catalog.iter().any(|d| d.metadata.subject == *subject))
        .collect()
}

/// Groups a subject's catalog entries into menu sections, preserving
/// first-appearance order. Branches with two or more simulations keep their
/// own section; branches with a single simulation are merged into one
/// subject-only section (empty branch name). A subject with only one branch
/// keeps that branch's heading.
fn branch_groups_for_subject<'a>(
    catalog: &'a [SimDescriptor],
    subject: Subject,
) -> Vec<(&'static str, Vec<(usize, &'a SimDescriptor)>)> {
    let entries: Vec<(usize, &'a SimDescriptor)> = catalog
        .iter()
        .enumerate()
        .filter(|(_, descriptor)| descriptor.metadata.subject == subject)
        .collect();
    let mut counts: Vec<(&'static str, usize)> = Vec::new();
    for (_, descriptor) in &entries {
        let branch = descriptor.metadata.branch;
        if let Some((_, count)) = counts.iter_mut().find(|(name, _)| *name == branch) {
            *count += 1;
        } else {
            counts.push((branch, 1));
        }
    }
    let keep_all_branches = counts.len() <= 1;
    let mut groups: Vec<(&'static str, Vec<(usize, &'a SimDescriptor)>)> = Vec::new();
    for (index, descriptor) in entries {
        let branch = descriptor.metadata.branch;
        let label = if keep_all_branches
            || counts
                .iter()
                .any(|(name, count)| *name == branch && *count >= 2)
        {
            branch
        } else {
            ""
        };
        if let Some((_, section)) = groups.iter_mut().find(|(name, _)| *name == label) {
            section.push((index, descriptor));
        } else {
            groups.push((label, vec![(index, descriptor)]));
        }
    }
    groups
}

/// Section heading such as "物理 · 电学"; falls back to the subject label if
/// a simulation has no branch.
fn section_heading(subject: Subject, branch: &str) -> String {
    if branch.is_empty() {
        subject.label().to_owned()
    } else {
        format!("{} · {}", subject.label(), branch)
    }
}

fn subject_color(subject: Subject) -> Color32 {
    match subject {
        Subject::Math => Color32::from_rgb(96, 165, 250),
        Subject::Physics => Color32::from_rgb(251, 146, 60),
        Subject::Chemistry => Color32::from_rgb(192, 132, 252),
        Subject::Biology => Color32::from_rgb(74, 222, 128),
        Subject::Earth => Color32::from_rgb(45, 212, 191),
        Subject::Economics => Color32::from_rgb(250, 204, 21),
        Subject::Space => Color32::from_rgb(244, 114, 182),
    }
}

/// Draws one clickable simulation card; returns its clickable response.
fn simulation_card(ui: &mut Ui, descriptor: &SimDescriptor) -> egui::Response {
    let meta = descriptor.metadata;
    ui.push_id(meta.id, |ui| {
        let frame = egui::Frame::NONE
            .fill(CARD_BG)
            .corner_radius(10.0)
            .inner_margin(14.0)
            .stroke(Stroke::new(1.0, Color32::from_rgb(44, 58, 90)))
            .show(ui, |ui| {
                ui.set_width(292.0);
                ui.set_min_height(104.0);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(meta.title)
                            .size(18.0)
                            .strong()
                            .color(TITLE_COLOR),
                    );
                    ui.add_space(4.0);
                    if !meta.tags.is_empty() {
                        ui.label(
                            RichText::new(meta.tags.join(" · "))
                                .size(12.0)
                                .color(subject_color(meta.subject)),
                        );
                        ui.add_space(2.0);
                    } else {
                        ui.label(
                            RichText::new(meta.subject.label())
                                .size(12.0)
                                .color(subject_color(meta.subject)),
                        );
                        ui.add_space(2.0);
                    }
                    ui.label(RichText::new(meta.summary).size(13.0).color(BODY_TEXT));
                });
            });
        let rect = frame.response.rect;
        let response = frame
            .response
            .interact(Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        if response.hovered() {
            ui.painter()
                .rect_stroke(rect, 10.0, Stroke::new(1.5, ACCENT), StrokeKind::Inside);
        }
        response
    })
    .inner
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Modifiers, PointerButton, RawInput, Rect};

    fn run_card_frame(
        ctx: &egui::Context,
        descriptor: &SimDescriptor,
        events: Vec<Event>,
        rect_slot: &mut Option<Rect>,
        clicked: &mut bool,
    ) {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(900.0, 700.0),
            )),
            events,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                let response = simulation_card(ui, descriptor);
                *rect_slot = Some(response.rect);
                *clicked = response.clicked();
            });
        });
        output.textures_delta.clear();
    }

    #[test]
    fn subjects_present_are_ordered_and_grouped_by_branch() {
        let catalog = sci_sims::catalog();
        let present = subjects_present(&catalog);
        assert_eq!(
            present,
            vec![
                Subject::Math,
                Subject::Physics,
                Subject::Chemistry,
                Subject::Biology,
                Subject::Earth,
                Subject::Space
            ]
        );

        // Physics keeps its multi-card branches (热学, 电学, 光学); the
        // singleton 流体 and 声学 branches merge into one subject-only section.
        let physics = branch_groups_for_subject(&catalog, Subject::Physics);
        assert_eq!(physics.len(), 5);
        assert_eq!(physics[0].0, "热学 (Thermal Physics)");
        let thermal_ids: Vec<&str> = physics[0].1.iter().map(|(_, d)| d.metadata.id).collect();
        assert_eq!(
            thermal_ids,
            vec!["water", "fire_drill", "combustion_engine"]
        );
        assert_eq!(physics[1].0, "电学 (Electricity)");
        let electricity_ids: Vec<&str> = physics[1].1.iter().map(|(_, d)| d.metadata.id).collect();
        assert_eq!(
            electricity_ids,
            vec![
                "circuits",
                "series_parallel",
                "transformer",
                "static_electricity"
            ]
        );
        assert_eq!(physics[2].0, "");
        let merged_physics_ids: Vec<&str> =
            physics[2].1.iter().map(|(_, d)| d.metadata.id).collect();
        assert_eq!(
            merged_physics_ids,
            vec![
                "wind_tunnel",
                "hydrogen_atom",
                "car_drivetrain",
                "lever_pulley",
                "magnet_field"
            ]
        );
        assert_eq!(physics[3].0, "声学 (Acoustics)");
        let acoustics_ids: Vec<&str> = physics[3].1.iter().map(|(_, d)| d.metadata.id).collect();
        assert_eq!(acoustics_ids, vec!["sound_waves", "tone_vs_noise"]);
        assert_eq!(physics[4].0, "光学 (Optics)");
        let optics_ids: Vec<&str> = physics[4].1.iter().map(|(_, d)| d.metadata.id).collect();
        assert_eq!(optics_ids, vec!["periscope", "prism", "plane_mirror"]);

        // A subject with a single branch keeps its branch heading.
        let math = branch_groups_for_subject(&catalog, Subject::Math);
        assert_eq!(math.len(), 1);
        assert_eq!(math[0].0, "几何 (Geometry)");
        assert_eq!(math[0].1[0].1.metadata.id, "shape_nets");

        // Chemistry has one multi-card branch (co2_balloon + co2_cart, which
        // keeps its heading); singleton branches merge into one subject-only
        // section, preserving catalog order.
        let chemistry = branch_groups_for_subject(&catalog, Subject::Chemistry);
        assert_eq!(chemistry.len(), 2);
        assert_eq!(chemistry[0].0, "");
        let chemistry_ids: Vec<&str> = chemistry[0].1.iter().map(|(_, d)| d.metadata.id).collect();
        assert_eq!(
            chemistry_ids,
            vec!["mixtures", "metal_rust", "water_filter", "water_molecule"]
        );
        assert_eq!(chemistry[1].0, "化学反应 (Chemical Reactions)");
        let reaction_ids: Vec<&str> = chemistry[1].1.iter().map(|(_, d)| d.metadata.id).collect();
        assert_eq!(reaction_ids, vec!["co2_balloon", "co2_cart", "co2_lift"]);
        let biology = branch_groups_for_subject(&catalog, Subject::Biology);
        assert_eq!(biology.len(), 2);
        assert_eq!(biology[0].0, "");
        let merged_biology_ids: Vec<&str> =
            biology[0].1.iter().map(|(_, d)| d.metadata.id).collect();
        assert_eq!(
            merged_biology_ids,
            vec![
                "bacteria",
                "mitosis",
                "whale_fall",
                "cell_structure",
                "heart_circulation"
            ]
        );
        assert_eq!(biology[1].0, "遗传与DNA (Genetics & DNA)");
        let genetics_ids: Vec<&str> = biology[1].1.iter().map(|(_, d)| d.metadata.id).collect();
        assert_eq!(genetics_ids, vec!["base_pairing", "dna_cut"]);

        let earth = branch_groups_for_subject(&catalog, Subject::Earth);
        assert_eq!(earth.len(), 1);
        assert_eq!(earth[0].0, "河流地貌 (River Landforms)");
        assert_eq!(earth[0].1[0].1.metadata.id, "yangtze_delta");

        let space = branch_groups_for_subject(&catalog, Subject::Space);
        assert_eq!(space.len(), 1);
        assert_eq!(space[0].0, "太阳系 (Solar System)");
        assert_eq!(space[0].1[0].1.metadata.id, "solar_models");

        assert_eq!(
            section_heading(Subject::Physics, "电学 (Electricity)"),
            "物理 · 电学 (Electricity)"
        );
        assert_eq!(
            section_heading(Subject::Physics, "热学 (Thermal Physics)"),
            "物理 · 热学 (Thermal Physics)"
        );
        assert_eq!(section_heading(Subject::Physics, ""), "物理");
        assert_eq!(
            section_heading(Subject::Chemistry, "溶液 (Solutions)"),
            "化学 · 溶液 (Solutions)"
        );
    }

    #[test]
    fn home_screen_renders_for_all_and_filtered_views() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        for selection in [
            None,
            Some(Subject::Physics),
            Some(Subject::Chemistry),
            Some(Subject::Biology),
            Some(Subject::Earth),
            Some(Subject::Space),
        ] {
            let mut selected = selection;
            let mut output = ctx.run_ui(RawInput::default(), |ui| {
                let clicked = show(ui, &catalog, &mut selected);
                assert!(clicked.is_none());
            });
            output.textures_delta.clear();
        }
    }

    #[test]
    fn clicking_a_card_reports_a_click() {
        let ctx = egui::Context::default();
        let catalog = sci_sims::catalog();
        let descriptor = &catalog[0];
        let mut rect_slot = None;
        let mut clicked = false;

        run_card_frame(&ctx, descriptor, vec![], &mut rect_slot, &mut clicked);
        let rect = rect_slot.expect("card rect");
        let center = rect.center();
        assert!(rect.width() > 100.0 && rect.height() > 50.0);
        let modifiers = Modifiers::default();
        run_card_frame(
            &ctx,
            descriptor,
            vec![Event::PointerMoved(center)],
            &mut rect_slot,
            &mut clicked,
        );
        run_card_frame(
            &ctx,
            descriptor,
            vec![Event::PointerButton {
                pos: center,
                button: PointerButton::Primary,
                pressed: true,
                modifiers,
            }],
            &mut rect_slot,
            &mut clicked,
        );
        run_card_frame(
            &ctx,
            descriptor,
            vec![Event::PointerButton {
                pos: center,
                button: PointerButton::Primary,
                pressed: false,
                modifiers,
            }],
            &mut rect_slot,
            &mut clicked,
        );
        assert!(
            clicked,
            "releasing a click on the card should report clicked"
        );
    }
}
