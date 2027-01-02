//! Small interactive auxiliary 3D window drawn beside the main canvas (e.g. a
//! crystal-structure demonstration).
//!
//! The inset lives in an egui foreground [`Area`], so dragging inside it rotates
//! the inset camera instead of reaching the main canvas underneath.

use egui::{
    Align2, Area, Color32, Context, FontId, Id, Order, Painter, Rect, Sense, Stroke, StrokeKind,
    pos2, vec2,
};
use sci_core::{InsetScene, Scene3D, Vec3};

use crate::camera::{Camera3D, scene_bounds};
use crate::scene::draw_items;
use crate::theme::{ACCENT, CARD_BG, HINT_TEXT, TITLE_COLOR};

/// Interactive floating window for an [`InsetScene`].
///
/// Drag inside the window to rotate its view, scroll to zoom, double-click to
/// re-frame the scene. The camera is framed automatically when the scene bounds
/// change.
#[derive(Debug, Default)]
pub struct InsetView {
    camera: Camera3D,
    bounds: Option<(Vec3, f32)>,
    framed: bool,
}

impl InsetView {
    /// Shows the inset as a foreground floating window occupying `rect` (in
    /// screen coordinates). Pointer input over the window rotates/zooms it and
    /// does not reach the main canvas underneath.
    pub fn show_at(&mut self, ctx: &Context, rect: Rect, inset: &InsetScene) {
        if !valid_rect(rect) {
            return;
        }
        self.sync_bounds(&inset.scene);
        Area::new(Id::unique("science_inset_view"))
            .order(Order::Foreground)
            .fixed_pos(rect.min)
            .constrain(false)
            .show(ctx, |ui| {
                let (actual_rect, response) =
                    ui.allocate_exact_size(rect.size(), Sense::click_and_drag());
                if response.double_clicked() {
                    self.frame_to(&inset.scene);
                }
                if response.dragged() {
                    let delta = response.drag_delta();
                    self.camera.orbit(delta.x, delta.y);
                }
                if response.hovered() {
                    let scroll = ui.input(|state| state.smooth_scroll_delta.y);
                    if scroll != 0.0 {
                        self.camera.zoom(scroll);
                    }
                }
                paint_inset(ui.painter(), actual_rect, inset, &self.camera);
            });
    }

    /// Stateless, non-interactive rendering (auto-framed) for tests and previews.
    pub fn show(painter: &Painter, rect: Rect, inset: &InsetScene) {
        if !valid_rect(rect) {
            return;
        }
        let camera = Camera3D::framing_scene(&inset.scene);
        paint_inset(painter, rect, inset, &camera);
    }

    fn frame_to(&mut self, scene: &Scene3D) {
        let mut camera = Camera3D::framing_scene(scene);
        let base = camera.distance;
        if base.is_finite() && base > 0.0 {
            // Zoom-in up to 2× of the framed inset view.
            camera.min_distance = (base * 0.5).max(0.2);
            camera.max_distance = (base * 2.6).max(camera.min_distance + 1.0);
        }
        self.camera = camera;
        self.bounds = scene_bounds(scene);
        self.framed = true;
    }

    fn sync_bounds(&mut self, scene: &Scene3D) {
        let bounds = scene_bounds(scene);
        let changed = match (self.bounds, bounds) {
            (Some((old_center, old_radius)), Some((new_center, new_radius))) => {
                (old_center - new_center).length() > 1e-3 || (old_radius - new_radius).abs() > 1e-3
            }
            (None, None) => false,
            _ => true,
        };
        if !self.framed || changed {
            self.frame_to(scene);
        }
    }
}

fn valid_rect(rect: Rect) -> bool {
    rect.width().is_finite()
        && rect.height().is_finite()
        && rect.width() >= 40.0
        && rect.height() >= 40.0
}

fn paint_inset(painter: &Painter, rect: Rect, inset: &InsetScene, camera: &Camera3D) {
    let background = Color32::from_rgba_unmultiplied(CARD_BG.r(), CARD_BG.g(), CARD_BG.b(), 238);
    painter.rect(
        rect,
        10.0,
        background,
        Stroke::new(1.4, ACCENT),
        StrokeKind::Inside,
    );
    painter.text(
        rect.left_top() + vec2(12.0, 8.0),
        Align2::LEFT_TOP,
        &inset.title,
        FontId::proportional(14.0),
        TITLE_COLOR,
    );
    painter.text(
        rect.right_top() + vec2(-10.0, 10.0),
        Align2::RIGHT_TOP,
        "拖拽旋转",
        FontId::proportional(10.0),
        HINT_TEXT,
    );
    painter.text(
        rect.left_bottom() + vec2(12.0, -8.0),
        Align2::LEFT_BOTTOM,
        &inset.caption,
        FontId::proportional(11.0),
        HINT_TEXT,
    );

    let scene_rect = Rect::from_min_max(
        pos2(rect.left() + 10.0, rect.top() + 30.0),
        pos2(rect.right() - 10.0, rect.bottom() - 28.0),
    );
    if scene_rect.width() < 16.0 || scene_rect.height() < 16.0 {
        return;
    }
    painter.rect_filled(scene_rect, 6.0, Color32::from_rgb(8, 13, 26));
    draw_items(painter, scene_rect, &inset.scene, camera);
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Modifiers, PointerButton, RawInput};
    use sci_core::{Rgba, Sphere};

    fn sample_inset() -> InsetScene {
        InsetScene {
            title: "冰的晶体结构（示范）".to_owned(),
            caption: "每个水分子与 4 个邻居成六边形环".to_owned(),
            scene: Scene3D {
                spheres: vec![
                    Sphere {
                        center: Vec3::new(-1.0, 0.0, 0.0),
                        radius: 0.5,
                        color: Rgba::rgb(255, 0, 0),
                    },
                    Sphere {
                        center: Vec3::new(1.0, 0.0, 1.0),
                        radius: 0.5,
                        color: Rgba::rgb(0, 0, 255),
                    },
                ],
                ..Scene3D::default()
            },
        }
    }

    fn screen_rect() -> Rect {
        Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 600.0))
    }

    #[test]
    fn stateless_inset_draws_without_panicking_on_degenerate_input() {
        let inset = InsetScene {
            title: "冰的晶体结构（示范）".to_owned(),
            caption: "每个水分子与 4 个邻居成六边形环".to_owned(),
            scene: Scene3D::default(),
        };
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(RawInput::default(), |ui| {
            let painter = ui.painter();
            let normal = Rect::from_min_size(pos2(10.0, 10.0), vec2(300.0, 220.0));
            InsetView::show(painter, normal, &inset);
            let tiny = Rect::from_min_size(pos2(0.0, 0.0), vec2(20.0, 20.0));
            InsetView::show(painter, tiny, &inset);
            let nan = Rect::from_min_max(pos2(f32::NAN, 0.0), pos2(10.0, 10.0));
            InsetView::show(painter, nan, &inset);
            InsetView::show(painter, normal, &sample_inset());
        });
        output.textures_delta.clear();
    }

    fn run_frame(
        ctx: &egui::Context,
        view: &mut InsetView,
        inset: &InsetScene,
        rect: Rect,
        events: Vec<Event>,
    ) {
        let input = RawInput {
            screen_rect: Some(screen_rect()),
            events,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                view.show_at(ui.ctx(), rect, inset);
            });
        });
        output.textures_delta.clear();
    }

    #[test]
    fn dragging_inside_the_inset_rotates_its_camera() {
        let ctx = egui::Context::default();
        let inset = sample_inset();
        let mut view = InsetView::default();
        let rect = Rect::from_min_size(pos2(100.0, 100.0), vec2(200.0, 160.0));
        let start = rect.center();

        // An egui Area needs two warm-up frames (sizing + visibility) before it
        // accepts pointer interaction.
        for _ in 0..3 {
            run_frame(
                &ctx,
                &mut view,
                &inset,
                rect,
                vec![Event::PointerMoved(start)],
            );
        }
        run_frame(
            &ctx,
            &mut view,
            &inset,
            rect,
            vec![Event::PointerButton {
                pos: start,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::default(),
            }],
        );
        let before = view.camera.clone();
        run_frame(
            &ctx,
            &mut view,
            &inset,
            rect,
            vec![Event::PointerMoved(pos2(start.x + 25.0, start.y + 10.0))],
        );
        run_frame(
            &ctx,
            &mut view,
            &inset,
            rect,
            vec![Event::PointerMoved(pos2(start.x + 50.0, start.y + 20.0))],
        );
        assert_ne!(
            view.camera.yaw, before.yaw,
            "horizontal drag should orbit yaw"
        );
        assert_ne!(
            view.camera.pitch, before.pitch,
            "vertical drag should orbit pitch"
        );
        assert_ne!(view.camera.target, Camera3D::default().target);

        // Releasing the pointer keeps the user's chosen view.
        let after_drag = view.camera.clone();
        run_frame(
            &ctx,
            &mut view,
            &inset,
            rect,
            vec![Event::PointerButton {
                pos: pos2(start.x + 50.0, start.y + 20.0),
                button: PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::default(),
            }],
        );
        assert_eq!(view.camera.yaw, after_drag.yaw);
        assert_eq!(view.camera.pitch, after_drag.pitch);
    }

    #[test]
    fn dragging_the_inset_does_not_move_the_main_canvas() {
        use crate::scene_view::Scene3DView;

        let ctx = egui::Context::default();
        let inset = sample_inset();
        let mut main_view = Scene3DView::default();
        let mut inset_view = InsetView::default();
        let inset_rect = Rect::from_min_size(pos2(500.0, 120.0), vec2(200.0, 160.0));
        let start = inset_rect.center();
        let main_before = main_view.camera.clone();

        let seq: Vec<Vec<Event>> = vec![
            vec![Event::PointerMoved(start)],
            vec![Event::PointerMoved(start)],
            vec![Event::PointerMoved(start)],
            vec![Event::PointerButton {
                pos: start,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::default(),
            }],
            vec![Event::PointerMoved(pos2(start.x - 30.0, start.y + 12.0))],
            vec![Event::PointerMoved(pos2(start.x - 60.0, start.y + 24.0))],
        ];
        for events in seq {
            let input = RawInput {
                screen_rect: Some(screen_rect()),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                egui::CentralPanel::no_frame().show(ui, |ui| {
                    let _ = main_view.show(ui, &Scene3D::default(), "");
                    inset_view.show_at(ui.ctx(), inset_rect, &inset);
                });
            });
            output.textures_delta.clear();
        }
        assert_eq!(main_view.camera, main_before, "main camera must not move");
        assert_ne!(
            inset_view.camera.yaw,
            Camera3D::default().yaw,
            "inset camera should have rotated"
        );
    }

    #[test]
    fn inset_zooms_in_up_to_twice_its_framed_view() {
        let inset = sample_inset();
        let mut view = InsetView::default();
        view.frame_to(&inset.scene);
        let framed = view.camera.distance;
        assert!(framed.is_finite() && framed > 0.0);
        view.camera.zoom(1e9);
        assert!((view.camera.distance - framed / 2.0).abs() < 1e-4);
        assert!((framed / view.camera.distance - 2.0).abs() < 1e-4);
        view.camera.zoom(-1e9);
        assert!((view.camera.distance - framed * 2.6).abs() < 1e-3);

        // Re-framing on double-click restores the 2× zoom-in limit.
        view.frame_to(&inset.scene);
        assert!((view.camera.min_distance - framed / 2.0).abs() < 1e-4);
    }
}
