//! Interactive egui canvas hosting the 3D scene renderer.

use egui::{PointerButton, Pos2, Rect, Sense, Ui, Vec2, vec2};
use sci_core::{PointerPhase, Scene3D};

use crate::camera::Camera3D;
use crate::scene::draw_scene_with_textures;
use crate::textures::TextureCache;

/// Primary-button pointer contact on the 3D canvas.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CanvasPointer {
    /// Press, drag or release phase.
    pub phase: PointerPhase,
    /// Pointer position in egui points.
    pub pos: Pos2,
    /// Canvas rect, to be paired with [`Camera3D::ray`].
    pub rect: Rect,
}

/// Pointer and wheel input collected by [`Scene3DView`] during one frame.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SceneInput {
    /// Primary-button drag delta in screen points (direct manipulation gesture).
    pub drag: Vec2,
    /// Camera orbit delta in screen points (from Shift+primary, secondary or middle drag).
    pub orbit: Vec2,
    /// Wheel scroll delta (positive zooms in).
    pub zoom: f32,
    /// A double-click requested resetting camera and direct-manipulation state.
    pub reset: bool,
    /// Primary-button (non-Shift) pointer contact on the canvas; hovering,
    /// Shift+primary, secondary and middle drags produce `None`.
    pub pointer: Option<CanvasPointer>,
}

/// A 3D canvas widget owning its orbit camera.
///
/// - Drag with the primary button: direct manipulation (returned in [`SceneInput::drag`];
///   a model such as the water simulation tilts its beaker in response).
/// - Primary press/drag/release without Shift also fills [`SceneInput::pointer`] for
///   models that map the pointer ray onto the scene (e.g. clicking piano keys).
/// - Shift+drag, right-drag or middle-drag: orbit the camera.
/// - Scroll: zoom. Double-click: reset the camera and request an interaction reset.
#[derive(Debug, Default)]
pub struct Scene3DView {
    /// Orbit camera controlled by user input.
    pub camera: Camera3D,
    /// Camera restored when the user double-clicks the canvas.
    reset_camera: Camera3D,
    /// Whether a non-Shift primary press started on the canvas and is still held.
    pointer_active: bool,
    /// GPU textures for textured scene quads (loaded lazily).
    textures: TextureCache,
}

impl Scene3DView {
    /// Sets the camera view (and the view restored on double-click), e.g. from
    /// a simulation's preferred [`sci_core::CameraPreset`].
    pub fn set_reset_camera(&mut self, camera: Camera3D) {
        self.camera = camera.clone();
        self.reset_camera = camera;
    }
}

impl Scene3DView {
    /// Draws `scene` filling the remaining space of `ui`, updates the camera for
    /// orbit/zoom/reset gestures and returns the input collected this frame.
    ///
    /// `hint` is the control hint shown in the bottom-left corner of the canvas.
    pub fn show(&mut self, ui: &mut Ui, scene: &Scene3D, hint: &str) -> SceneInput {
        let available = ui.available_size();
        let size = vec2(available.x.max(1.0), available.y.max(1.0));
        let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
        let mut input = SceneInput::default();

        let (primary_pressed, primary_released, primary_down, shift, latest_pos) =
            ui.input(|state| {
                (
                    state.pointer.primary_pressed(),
                    state.pointer.primary_released(),
                    state.pointer.primary_down(),
                    state.modifiers.shift,
                    state.pointer.latest_pos(),
                )
            });
        if primary_pressed && !shift {
            if let Some(pos) = response
                .interact_pointer_pos()
                .filter(|pos| rect.contains(*pos))
            {
                self.pointer_active = true;
                input.pointer = Some(CanvasPointer {
                    phase: PointerPhase::Press,
                    pos,
                    rect,
                });
            }
        } else if self.pointer_active {
            let pos = response.interact_pointer_pos().or(latest_pos);
            if primary_released {
                self.pointer_active = false;
                if let Some(pos) = pos {
                    input.pointer = Some(CanvasPointer {
                        phase: PointerPhase::Release,
                        pos,
                        rect,
                    });
                }
            } else if primary_down {
                if let Some(pos) = pos {
                    input.pointer = Some(CanvasPointer {
                        phase: PointerPhase::Drag,
                        pos,
                        rect,
                    });
                }
            } else {
                // A press and release may arrive in the same frame, or the
                // release event may not have been observed; close the gesture.
                self.pointer_active = false;
                if let Some(pos) = pos {
                    input.pointer = Some(CanvasPointer {
                        phase: PointerPhase::Release,
                        pos,
                        rect,
                    });
                }
            }
        }

        if response.double_clicked() {
            self.camera = self.reset_camera.clone();
            input.reset = true;
        }
        if response.dragged() {
            let delta = response.drag_delta();
            let orbit_mode = response.dragged_by(PointerButton::Secondary)
                || response.dragged_by(PointerButton::Middle)
                || ui.input(|state| state.modifiers.shift);
            if orbit_mode {
                self.camera.orbit(delta.x, delta.y);
                input.orbit = delta;
            } else {
                input.drag = delta;
            }
        }
        if response.hovered() {
            let scroll = ui.input(|state| state.smooth_scroll_delta.y);
            if scroll != 0.0 {
                self.camera.zoom(scroll);
                input.zoom = scroll;
            }
        }
        if rect.width() > 0.0 && rect.height() > 0.0 {
            let painter = ui.painter_at(rect);
            draw_scene_with_textures(
                &painter,
                rect,
                scene,
                &self.camera,
                hint,
                &mut self.textures,
            );
        }
        input
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{
        Event, Modifiers, MouseWheelSource, MouseWheelUnit, Pos2, RawInput, Rect, TouchPhase, pos2,
    };
    use sci_core::PointerPhase;

    fn screen_rect() -> Rect {
        Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0))
    }

    fn run_frame(ctx: &egui::Context, view: &mut Scene3DView, events: Vec<Event>) -> SceneInput {
        let input = RawInput {
            screen_rect: Some(screen_rect()),
            events,
            ..Default::default()
        };
        let mut collected = SceneInput::default();
        let mut output = ctx.run_ui(input, |ui| {
            egui::CentralPanel::no_frame().show(ui, |ui| {
                collected = view.show(ui, &Scene3D::default(), "");
            });
        });
        output.textures_delta.clear();
        collected
    }

    fn warm_up(ctx: &egui::Context, view: &mut Scene3DView, pos: Pos2) {
        for _ in 0..2 {
            run_frame(ctx, view, vec![Event::PointerMoved(pos)]);
        }
    }

    #[test]
    fn scene_input_reports_primary_pointer_phases() {
        let ctx = egui::Context::default();
        let mut view = Scene3DView::default();
        let start = pos2(400.0, 300.0);
        let moved = pos2(448.0, 332.0);
        let delta = vec2(moved.x - start.x, moved.y - start.y);

        warm_up(&ctx, &mut view, start);
        let idle = run_frame(&ctx, &mut view, vec![]);
        assert!(idle.pointer.is_none(), "hovering alone reports no pointer");

        let press = run_frame(
            &ctx,
            &mut view,
            vec![Event::PointerButton {
                pos: start,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::default(),
            }],
        );
        let pressed = press.pointer.expect("primary press reported");
        assert_eq!(pressed.phase, PointerPhase::Press);
        assert!(pressed.pos.distance(start) < 1e-3);
        assert!(pressed.rect.contains(start));
        assert!(pressed.rect.width() > 0.0 && pressed.rect.height() > 0.0);
        assert_eq!(press.drag, Vec2::ZERO);
        assert_eq!(press.orbit, Vec2::ZERO);

        let drag = run_frame(&ctx, &mut view, vec![Event::PointerMoved(moved)]);
        let dragged = drag.pointer.expect("primary drag reported");
        assert_eq!(dragged.phase, PointerPhase::Drag);
        assert!(dragged.pos.distance(moved) < 1e-3);
        assert_eq!(dragged.rect, pressed.rect);
        assert!(
            (drag.drag - delta).length() < 1e-3,
            "direct manipulation delta unchanged: {:?}",
            drag.drag
        );
        assert_eq!(drag.orbit, Vec2::ZERO);

        let release = run_frame(
            &ctx,
            &mut view,
            vec![Event::PointerButton {
                pos: moved,
                button: PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::default(),
            }],
        );
        let released = release.pointer.expect("primary release reported");
        assert_eq!(released.phase, PointerPhase::Release);
        assert!(released.pos.distance(moved) < 1e-3);
        assert_eq!(released.rect, pressed.rect);

        let after = run_frame(&ctx, &mut view, vec![]);
        assert!(after.pointer.is_none(), "no pointer after release");

        // Wheel zoom is unchanged and does not produce a pointer event.
        let before_zoom = view.camera.distance;
        let zoom = run_frame(
            &ctx,
            &mut view,
            vec![Event::MouseWheel {
                unit: MouseWheelUnit::Point,
                delta: vec2(0.0, 20.0),
                phase: TouchPhase::Move,
                source: MouseWheelSource::Unknown,
                modifiers: Modifiers::default(),
            }],
        );
        assert!(zoom.zoom != 0.0, "wheel sets the zoom delta");
        assert_ne!(
            view.camera.distance, before_zoom,
            "wheel moves the camera distance"
        );
        assert!(zoom.pointer.is_none());

        // Shift+primary drag still orbits and never reports a pointer.
        let ctx = egui::Context::default();
        let mut view = Scene3DView::default();
        let shift = Modifiers {
            shift: true,
            ..Modifiers::default()
        };
        let before = view.camera.clone();
        warm_up(&ctx, &mut view, start);
        run_frame(
            &ctx,
            &mut view,
            vec![Event::ModifiersChanged(shift), Event::PointerMoved(start)],
        );
        let press = run_frame(
            &ctx,
            &mut view,
            vec![Event::PointerButton {
                pos: start,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: shift,
            }],
        );
        assert!(press.pointer.is_none());
        let drag = run_frame(&ctx, &mut view, vec![Event::PointerMoved(moved)]);
        assert!(
            drag.pointer.is_none(),
            "Shift+primary drag must not produce a pointer event"
        );
        assert_eq!(
            drag.drag,
            Vec2::ZERO,
            "Shift+drag is orbit, not direct drag"
        );
        assert!((drag.orbit - delta).length() < 1e-3);
        assert!((view.camera.yaw - before.yaw).abs() > 1e-4);
        assert!((view.camera.pitch - before.pitch).abs() > 1e-4);
        let release = run_frame(
            &ctx,
            &mut view,
            vec![Event::PointerButton {
                pos: moved,
                button: PointerButton::Primary,
                pressed: false,
                modifiers: shift,
            }],
        );
        assert!(release.pointer.is_none());

        // Secondary drag still orbits and never reports a pointer.
        let ctx = egui::Context::default();
        let mut view = Scene3DView::default();
        let before = view.camera.clone();
        warm_up(&ctx, &mut view, start);
        let press = run_frame(
            &ctx,
            &mut view,
            vec![Event::PointerButton {
                pos: start,
                button: PointerButton::Secondary,
                pressed: true,
                modifiers: Modifiers::default(),
            }],
        );
        assert!(press.pointer.is_none());
        let drag = run_frame(&ctx, &mut view, vec![Event::PointerMoved(moved)]);
        assert!(
            drag.pointer.is_none(),
            "secondary drag must not produce a pointer event"
        );
        assert!((drag.orbit - delta).length() < 1e-3);
        assert!((view.camera.yaw - before.yaw).abs() > 1e-4);
        let release = run_frame(
            &ctx,
            &mut view,
            vec![Event::PointerButton {
                pos: moved,
                button: PointerButton::Secondary,
                pressed: false,
                modifiers: Modifiers::default(),
            }],
        );
        assert!(release.pointer.is_none());
    }
}
