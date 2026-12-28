//! Plain-data contract between simulations and the visualization layer.

use crate::color::Rgba;
use crate::geom::Vec3;
use crate::sim::CameraPreset;
use crate::subject::Subject;

/// Static description of a simulation shown in the catalog and UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SimMetadata {
    /// Stable identifier (unique across the catalog).
    pub id: &'static str,
    /// Title shown to the learner.
    pub title: &'static str,
    /// Primary subject used to group simulations in the main menu.
    pub subject: Subject,
    /// Sub-discipline within the subject (e.g. "电学", "热学", "光学"),
    /// used to split each subject into finer sections in the main menu.
    pub branch: &'static str,
    /// Cross-topic tags shown on the card and in the simulation header.
    pub tags: &'static [&'static str],
    /// One-line summary.
    pub summary: &'static str,
    /// Short "how to play" hint.
    pub hint: &'static str,
    /// Teaching note / documented simplifications shown below the readouts.
    pub note: &'static str,
    /// Short hint drawn at the bottom of the 3D canvas (controls for this simulation).
    pub canvas_hint: &'static str,
}

/// A shaded sphere in world space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sphere {
    /// Center position in world space.
    pub center: Vec3,
    /// Radius in world units.
    pub radius: f32,
    /// Fill color.
    pub color: Rgba,
}

/// A straight line segment in world space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Line {
    /// Start point.
    pub from: Vec3,
    /// End point.
    pub to: Vec3,
    /// Stroke color.
    pub color: Rgba,
    /// Stroke width in world units (perspective-scaled by the renderer).
    pub width: f32,
    /// Whether the line is drawn dashed.
    pub dashed: bool,
}

/// A filled convex planar polygon in world space (e.g. the face of a solid).
///
/// Corners must be 3+ points in order around the polygon; the renderer draws
/// them with the same depth sorting as spheres and lines (average corner
/// depth). Polygons with non-finite corners or corners behind the camera are
/// skipped by the renderer, which never panics.
#[derive(Debug, Clone, PartialEq)]
pub struct Polygon {
    /// Corner positions in order around the polygon.
    pub corners: Vec<Vec3>,
    /// Fill color (alpha respected).
    pub color: Rgba,
}

/// A short text marker anchored at a world-space point (always faces the viewer).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Label {
    /// Anchor position in world space.
    pub at: Vec3,
    /// Short text, e.g. "+" or "-".
    pub text: &'static str,
    /// Text color.
    pub color: Rgba,
    /// Approximate screen font size in points.
    pub size: f32,
}

/// Built-in texture id for the CC0 Chinese landscape painting used as the
/// geocentric flat ground in the solar-system comparison.
pub const TEXTURE_LANDSCAPE: &str = "geocentric_landscape";

/// Built-in texture id for the top-down river/sea/land map of the alluvial
/// delta simulation.
pub const TEXTURE_DELTA_MAP: &str = "delta_map";

/// Built-in textures for the whale-fall diagram: ocean background and circular
/// public-domain animal photo medallions.
pub const TEXTURE_WHALEFALL_BG: &str = "whalefall_bg";
pub const TEXTURE_WHALEFALL_WHALE: &str = "whalefall_whale";
pub const TEXTURE_WHALEFALL_SHARK: &str = "whalefall_shark";
pub const TEXTURE_WHALEFALL_HAGFISH: &str = "whalefall_hagfish";
pub const TEXTURE_WHALEFALL_CRAB: &str = "whalefall_crab";
pub const TEXTURE_WHALEFALL_TUBEWORM: &str = "whalefall_tubeworm";
pub const TEXTURE_WHALEFALL_CORAL: &str = "whalefall_coral";

/// A textured quad in world space (an image mapped onto a planar patch, e.g. a
/// painted landscape used as the ground of a diorama).
#[derive(Debug, Clone, PartialEq)]
pub struct SceneImage {
    /// Four world-space corners ordered top-left, top-right, bottom-right,
    /// bottom-left as seen on the image.
    pub corners: [Vec3; 4],
    /// Texture identifier resolved by the visualization layer (e.g.
    /// [`TEXTURE_LANDSCAPE`]); unknown ids are skipped safely.
    pub texture: &'static str,
    /// Opacity in `0..=1`.
    pub opacity: f32,
}

/// A soft contact shadow cast on the ground plane.
///
/// In this project **z is the vertical axis** (the camera's up vector is
/// `(0, 0, 1)`), so the ground plane is the **XY plane**. The shadow is an
/// ellipse in that plane, hence the two horizontal radii `radius_x` and
/// `radius_y` rather than a single `radius_z`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shadow {
    /// Center of the ellipse in world space (its `z` is the height above the
    /// ground plane, used by the renderer to scale and fade the shadow).
    pub center: Vec3,
    /// Radius along the world X axis.
    pub radius_x: f32,
    /// Radius along the world Y axis.
    pub radius_y: f32,
    /// Opacity in `0..=255`.
    pub alpha: u8,
}

/// Everything the 3D canvas should draw this frame.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Scene3D {
    /// Spheres (atoms).
    pub spheres: Vec<Sphere>,
    /// Depth-sorted line segments (bonds, glassware, ...).
    pub lines: Vec<Line>,
    /// Depth-sorted filled planar polygons (solid faces).
    pub polygons: Vec<Polygon>,
    /// Short text labels anchored to world points (drawn with depth sorting).
    pub labels: Vec<Label>,
    /// Textured quads drawn behind the 3D primitives (e.g. a painted ground).
    pub images: Vec<SceneImage>,
    /// Soft contact shadows on the ground plane (drawn beneath the primitives).
    pub shadows: Vec<Shadow>,
    /// Polygons drawn without lighting (alpha blending only).
    pub unlit_polygons: Vec<Polygon>,
}

/// One named line series of a 2D chart.
#[derive(Debug, Clone, PartialEq)]
pub struct Series {
    /// Legend name.
    pub name: String,
    /// Line color.
    pub color: Rgba,
    /// Sample points `[x, y]`; non-finite points are skipped by the renderer.
    pub points: Vec<[f64; 2]>,
    /// Whether the line is drawn dashed (screen-space dashes in the chart).
    pub dashed: bool,
}

/// A labeled horizontal reference line on a chart.
#[derive(Debug, Clone, PartialEq)]
pub struct ReferenceLine {
    /// Y position of the line.
    pub y: f64,
    /// Label drawn next to the line.
    pub label: String,
    /// Line color.
    pub color: Rgba,
}

/// A 2D line chart.
#[derive(Debug, Clone, PartialEq)]
pub struct Chart {
    /// Chart title.
    pub title: String,
    /// Horizontal axis label including unit.
    pub x_label: String,
    /// Vertical axis label including unit.
    pub y_label: String,
    /// Data series.
    pub series: Vec<Series>,
    /// Horizontal guide lines (e.g. melting/boiling points).
    pub reference_lines: Vec<ReferenceLine>,
    /// Fixed vertical range, or `None` for auto-ranging.
    pub y_range: Option<(f64, f64)>,
}

/// One bin of a histogram: the interval `[lo, hi]` with its value.
#[derive(Debug, Clone, PartialEq)]
pub struct HistogramBin {
    /// Lower edge of the bin.
    pub lo: f64,
    /// Upper edge of the bin.
    pub hi: f64,
    /// Bin value (e.g. percentage of molecules in the interval).
    pub value: f64,
}

/// A 2D bar histogram with optional overlaid curves (e.g. a theoretical
/// Maxwell-Boltzmann distribution shown on top of measured speed bins).
#[derive(Debug, Clone, PartialEq)]
pub struct Histogram {
    /// Chart title.
    pub title: String,
    /// Horizontal axis label including unit.
    pub x_label: String,
    /// Vertical axis label including unit.
    pub y_label: String,
    /// Bar fill color.
    pub color: Rgba,
    /// Histogram bins.
    pub bins: Vec<HistogramBin>,
    /// Optional overlay curves (same point contract as [`Series`]).
    pub curves: Vec<Series>,
    /// Fixed horizontal range, or `None` to fit the bins.
    pub x_range: Option<(f64, f64)>,
    /// Fixed vertical range, or `None` to auto-range from bins and curves.
    pub y_range: Option<(f64, f64)>,
}

/// A text label/value pair shown as a numeric readout card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Readout {
    /// Short label.
    pub label: String,
    /// Formatted value text.
    pub value: String,
}

/// An auxiliary 3D view shown in a small side window next to the main canvas
/// (for example a demonstration of the crystal structure).
#[derive(Debug, Clone, PartialEq)]
pub struct InsetScene {
    /// Short heading of the inset window.
    pub title: String,
    /// One-line caption shown under the inset scene.
    pub caption: String,
    /// Geometry to render (same contract as the main scene).
    pub scene: Scene3D,
}

/// An additional 3D panel shown beside the main scene with its own independent
/// orbit camera (for example a side-by-side comparison of two models).
#[derive(Debug, Clone, PartialEq)]
pub struct ScenePanel {
    /// Geometry of this panel.
    pub scene: Scene3D,
    /// Short hint drawn at the bottom of the panel.
    pub hint: String,
    /// Preferred initial/reset camera for this panel; `None` uses the default view.
    pub camera: Option<CameraPreset>,
}

/// Complete per-frame output of a simulation.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SimOutput {
    /// 3D scene for the main canvas.
    pub scene: Scene3D,
    /// Optional small auxiliary 3D window (e.g. a crystal-structure demo).
    pub inset: Option<InsetScene>,
    /// Optional 2D chart.
    pub chart: Option<Chart>,
    /// Optional 2D histogram (e.g. a particle speed distribution).
    pub histogram: Option<Histogram>,
    /// Optional side panels rendered next to the main scene, each with its own
    /// independent camera.
    pub panels: Vec<ScenePanel>,
    /// Numeric readouts.
    pub readouts: Vec<Readout>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scene3d_default_has_no_shadows_and_no_unlit_polygons() {
        let scene = Scene3D::default();
        assert!(scene.shadows.is_empty());
        assert!(scene.unlit_polygons.is_empty());
    }

    #[test]
    fn scene3d_literal_with_default_still_compiles() {
        // The 9 existing `Scene3D { .. }` literal sites in the workspace all
        // write `..Scene3D::default()`; adding fields must not require edits.
        let scene = Scene3D {
            spheres: vec![Sphere {
                center: Vec3::ZERO,
                radius: 1.0,
                color: Rgba::rgb(255, 0, 0),
            }],
            ..Scene3D::default()
        };
        assert!(scene.shadows.is_empty());
        assert!(scene.unlit_polygons.is_empty());
    }
}
