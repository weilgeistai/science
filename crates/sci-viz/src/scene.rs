//! Painter-based 3D scene renderer (depth-sorted spheres, line segments and
//! filled planar polygons).

use crate::camera::Camera3D;
use crate::lighting::{LIGHT_DIR, face_normal, shade};
use crate::textures::TextureCache;
use crate::theme::{CANVAS_BG_CENTER, CANVAS_BG_EDGE, HINT_TEXT, lighten, to_color32};
use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Stroke, pos2, vec2};
use sci_core::{Label, Rgba, Scene3D, Shadow, Vec3};

/// Default canvas control hint used by [`draw_scene`].
pub const DEFAULT_HINT: &str = "Shift/右键拖拽旋转视角 · 滚轮缩放 · 双击复位";

/// Projected radius (px) at or below which a sphere uses the analytic path.
pub(crate) const SMALL_SPHERE_PX: f32 = 12.0;
/// Projected radius (px) above which a mesh sphere uses the detailed tessellation.
pub(crate) const DETAIL_SPHERE_PX: f32 = 40.0;
/// Projected radius (px) above which a mesh sphere uses the finest
/// tessellation (large spheres when zoomed in close, up to 2×).
pub(crate) const FINE_SPHERE_PX: f32 = 90.0;
/// Maximum number of mesh spheres drawn in one frame; the smallest spheres
/// beyond the budget fall back to the analytic path.
pub(crate) const MESH_SPHERE_BUDGET: usize = 300;
/// Number of triangles in the radial background gradient fan.
pub(crate) const BACKGROUND_FAN_TRIANGLES: usize = 32;
/// Number of sides of a contact shadow's projected ground ellipse (smooth
/// even when zoomed in).
pub(crate) const SHADOW_SIDES: usize = 32;
/// Height (world units) above the ground at which a shadow's radius and
/// opacity halve.
pub(crate) const SHADOW_FALLOFF_HEIGHT: f32 = 4.0;

/// How a sphere is rendered: the cheap 3-part analytic shading for small
/// spheres, a Gouraud triangle mesh for large ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SphereMode {
    /// Base circle + lit circle + outline ring (no mesh).
    Analytic,
    /// Gouraud triangle mesh with `lon × lat` segments.
    Mesh { lon: usize, lat: usize },
}

/// Chooses the render mode for a sphere from its projected radius in pixels.
pub(crate) fn sphere_render_mode(radius_px: f32) -> SphereMode {
    if !radius_px.is_finite() || radius_px <= SMALL_SPHERE_PX {
        SphereMode::Analytic
    } else if radius_px > FINE_SPHERE_PX {
        SphereMode::Mesh { lon: 36, lat: 24 }
    } else if radius_px > DETAIL_SPHERE_PX {
        SphereMode::Mesh { lon: 24, lat: 16 }
    } else {
        SphereMode::Mesh { lon: 12, lat: 8 }
    }
}

/// Per-frame render modes for the projected radii of all visible spheres.
///
/// Small spheres are analytic; larger ones use a mesh while the frame's
/// [`MESH_SPHERE_BUDGET`] lasts. When more spheres want a mesh than the budget
/// allows, the smallest projected radii fall back to the analytic path.
pub(crate) fn sphere_modes_for_frame(radii: &[f32]) -> Vec<SphereMode> {
    let mut modes: Vec<SphereMode> = radii.iter().map(|&r| sphere_render_mode(r)).collect();
    let mut mesh_indices: Vec<usize> = modes
        .iter()
        .enumerate()
        .filter_map(|(i, mode)| matches!(mode, SphereMode::Mesh { .. }).then_some(i))
        .collect();
    if mesh_indices.len() > MESH_SPHERE_BUDGET {
        mesh_indices.sort_by(|&a, &b| radii[a].total_cmp(&radii[b]));
        let surplus = mesh_indices.len() - MESH_SPHERE_BUDGET;
        for &index in &mesh_indices[..surplus] {
            modes[index] = SphereMode::Analytic;
        }
    }
    modes
}

#[derive(Debug, Clone)]
enum ItemKind {
    Sphere {
        radius: f32,
        color: Rgba,
        /// World-space sphere centre, kept for view-dependent shading.
        world_center: Vec3,
        /// World-space sphere radius, kept for mesh tessellation.
        world_radius: f32,
    },
    Line {
        width: f32,
        color: Rgba,
        dashed: bool,
    },
    Polygon {
        points: Vec<Pos2>,
        /// World space corners, kept for the lighting normal.
        world: Vec<Vec3>,
        color: Rgba,
        /// Unlit polygons skip the lighting step.
        unlit: bool,
    },
    Label {
        text: &'static str,
        color: Rgba,
        size: f32,
    },
}

#[derive(Debug, Clone)]
struct Item {
    depth: f32,
    a: Pos2,
    b: Pos2,
    kind: ItemKind,
}

/// Projects, filters and depth-sorts scene primitives (far to near).
fn collect_items(scene: &Scene3D, camera: &Camera3D, rect: Rect) -> Vec<Item> {
    let mut items =
        Vec::with_capacity(scene.spheres.len() + scene.lines.len() + scene.polygons.len());

    for sphere in &scene.spheres {
        if !sphere.center.is_finite() || !sphere.radius.is_finite() || sphere.radius <= 0.0 {
            continue;
        }
        let Some(projected) = camera.project(sphere.center, rect) else {
            continue;
        };
        let radius = (sphere.radius * projected.pixels_per_world).clamp(0.05, 400.0);
        if !radius.is_finite() {
            continue;
        }
        items.push(Item {
            depth: projected.depth,
            a: projected.pos,
            b: projected.pos,
            kind: ItemKind::Sphere {
                radius,
                color: sphere.color,
                world_center: sphere.center,
                world_radius: sphere.radius,
            },
        });
    }

    for line in &scene.lines {
        if !line.from.is_finite() || !line.to.is_finite() || !line.width.is_finite() {
            continue;
        }
        let Some(from) = camera.project(line.from, rect) else {
            continue;
        };
        let Some(to) = camera.project(line.to, rect) else {
            continue;
        };
        let scale = (from.pixels_per_world + to.pixels_per_world) * 0.5;
        let width = (line.width.clamp(0.005, 4.0) * scale).clamp(0.5, 24.0);
        if !width.is_finite() {
            continue;
        }
        items.push(Item {
            depth: (from.depth + to.depth) * 0.5,
            a: from.pos,
            b: to.pos,
            kind: ItemKind::Line {
                width,
                color: line.color,
                dashed: line.dashed,
            },
        });
    }

    for polygon in &scene.polygons {
        if let Some(item) = polygon_item(polygon, camera, rect, false) {
            items.push(item);
        }
    }

    // Unlit polygons take the same route (same depth rule, same sorting) and
    // only skip the lighting step when they are drawn.
    for polygon in &scene.unlit_polygons {
        if let Some(item) = polygon_item(polygon, camera, rect, true) {
            items.push(item);
        }
    }

    // Labels are pushed after spheres/lines so that, for equal depth, the
    // stable sort draws them on top of the atom they mark.
    for label in &scene.labels {
        if let Some(item) = label_item(label, camera, rect) {
            items.push(item);
        }
    }

    items.sort_by(|left, right| right.depth.total_cmp(&left.depth));
    items
}

/// Projects a polygon into the viewport and turns it into a draw item.
///
/// Polygons with fewer than three corners, non-finite corners, corners behind
/// the camera or non-finite projections are skipped.
fn polygon_item(
    polygon: &sci_core::Polygon,
    camera: &Camera3D,
    rect: Rect,
    unlit: bool,
) -> Option<Item> {
    if polygon.corners.len() < 3 {
        return None;
    }
    let mut points = Vec::with_capacity(polygon.corners.len());
    let mut depth = 0.0_f32;
    for corner in &polygon.corners {
        if !corner.is_finite() {
            return None;
        }
        let projected = camera.project(*corner, rect)?;
        depth += projected.depth;
        points.push(projected.pos);
    }
    if points.iter().any(|p| !p.x.is_finite() || !p.y.is_finite()) {
        return None;
    }
    depth /= points.len() as f32;
    Some(Item {
        depth,
        a: points[0],
        b: points[points.len() - 1],
        kind: ItemKind::Polygon {
            points,
            world: polygon.corners.clone(),
            color: polygon.color,
            unlit,
        },
    })
}

fn label_item(label: &Label, camera: &Camera3D, rect: Rect) -> Option<Item> {
    if !label.at.is_finite()
        || !label.size.is_finite()
        || label.size <= 0.0
        || label.text.is_empty()
    {
        return None;
    }
    let projected = camera.project(label.at, rect)?;
    Some(Item {
        depth: projected.depth,
        a: projected.pos,
        b: projected.pos,
        kind: ItemKind::Label {
            text: label.text,
            color: label.color,
            size: label.size.clamp(4.0, 72.0),
        },
    })
}

/// A projected sphere ready to be drawn.
#[derive(Debug, Clone, Copy)]
struct SphereDraw {
    /// Screen-space centre.
    screen_center: Pos2,
    /// Projected radius in screen points.
    radius_px: f32,
    /// World-space centre, used for view-dependent shading.
    world_center: Vec3,
    /// World-space radius, used to tessellate mesh spheres.
    world_radius: f32,
    /// Base colour (preserved by shading).
    color: Rgba,
}

/// Builds the draw shapes for one sphere in its [`SphereMode`].
///
/// Fully transparent spheres draw nothing (in particular no outline ring).
fn sphere_shapes(
    sphere: &SphereDraw,
    camera: &Camera3D,
    rect: Rect,
    mode: SphereMode,
) -> Vec<egui::Shape> {
    if sphere.color.a == 0 {
        return Vec::new();
    }
    match mode {
        SphereMode::Analytic => analytic_sphere_shapes(sphere, camera),
        SphereMode::Mesh { lon, lat } => mesh_sphere_shape(sphere, camera, rect, lon, lat)
            .into_iter()
            .collect(),
    }
}

/// Analytic 3-part sphere: base circle, dark outline ring and a lit circle
/// shifted towards the key light.
///
/// The key light is fixed in world space, so the highlight's screen offset is
/// its projection onto the camera's right/up basis, recomputed every frame.
fn analytic_sphere_shapes(sphere: &SphereDraw, camera: &Camera3D) -> Vec<egui::Shape> {
    let (eye, right, up, _) = camera.basis();
    let center = sphere.screen_center;
    let radius = sphere.radius_px;
    let color = sphere.color;
    let view = (eye - sphere.world_center).normalized_or(Vec3::new(0.0, 0.0, 1.0));

    let mut shapes = Vec::with_capacity(4);
    shapes.push(egui::Shape::circle_filled(
        center,
        radius,
        to_color32(color),
    ));
    // The outline ring follows the sphere's alpha (alpha 0 draws no ring).
    let ring_alpha = ((90u16 * u16::from(color.a)) / 255) as u8;
    if ring_alpha > 0 {
        shapes.push(egui::Shape::circle_stroke(
            center,
            radius,
            Stroke::new(
                (radius * 0.06).max(0.6),
                Color32::from_rgba_unmultiplied(0, 0, 0, ring_alpha),
            ),
        ));
    }
    let lit = shade(color, LIGHT_DIR, view);
    // Screen-space direction of the world-fixed key light: project it onto
    // the camera basis (screen y points down).
    let screen_light = vec2(LIGHT_DIR.dot(right), -LIGHT_DIR.dot(up));
    let highlight = center + screen_light * (radius * 0.44);
    shapes.push(egui::Shape::circle_filled(
        highlight,
        radius * 0.56,
        to_color32(lit),
    ));
    shapes.push(egui::Shape::circle_filled(
        highlight + screen_light * (radius * 0.17),
        radius * 0.22,
        to_color32(lighten(lit, 0.5)),
    ));
    shapes
}

/// Gouraud sphere mesh: per-vertex normals give per-vertex lit colours.
///
/// Each large sphere builds its own mesh so the painter's depth order is never
/// disturbed by batching. Vertices behind the camera are dropped together with
/// the triangles that use them; returns `None` when nothing is visible.
///
/// epaint neither culls back faces nor depth-tests mesh triangles, and both
/// hemispheres of the sphere project onto the whole disk. Triangles are
/// therefore emitted in painter order: back-facing triangles first, then
/// view-facing ones, each group sorted far to near. Because the sphere is
/// convex the visible front surface is then drawn last and wins every pixel,
/// whether the camera sits above or below the sphere.
fn mesh_sphere_shape(
    sphere: &SphereDraw,
    camera: &Camera3D,
    rect: Rect,
    lon: usize,
    lat: usize,
) -> Option<egui::Shape> {
    let lon = lon.max(3);
    let lat = lat.max(2);
    let (eye, _, _, _) = camera.basis();
    let cols = lon + 1;
    let mut mesh = egui::Mesh::default();
    let mut indices: Vec<Option<u32>> = vec![None; cols * (lat + 1)];
    // World-space position, outward normal and camera depth per mesh vertex.
    let mut positions: Vec<Vec3> = Vec::with_capacity(cols * (lat + 1));
    let mut normals: Vec<Vec3> = Vec::with_capacity(cols * (lat + 1));
    let mut depths: Vec<f32> = Vec::with_capacity(cols * (lat + 1));

    for row in 0..=lat {
        let theta = std::f32::consts::PI * row as f32 / lat as f32;
        let (sin_theta, cos_theta) = theta.sin_cos();
        for col in 0..=lon {
            let phi = std::f32::consts::TAU * col as f32 / lon as f32;
            let (sin_phi, cos_phi) = phi.sin_cos();
            let normal = Vec3::new(sin_theta * cos_phi, sin_theta * sin_phi, cos_theta);
            let point = sphere.world_center + normal * sphere.world_radius;
            let Some(projected) = camera.project(point, rect) else {
                continue;
            };
            if !projected.pos.x.is_finite() || !projected.pos.y.is_finite() {
                continue;
            }
            let view = (eye - point).normalized_or(Vec3::new(0.0, 0.0, 1.0));
            let shaded = shade(sphere.color, normal, view);
            indices[row * cols + col] = Some(mesh.vertices.len() as u32);
            positions.push(point);
            normals.push(normal);
            depths.push(projected.depth);
            mesh.vertices.push(egui::epaint::Vertex {
                pos: projected.pos,
                uv: Pos2::ZERO,
                // epaint vertex colours are premultiplied; `to_color32`
                // premultiplies the sphere's alpha.
                color: to_color32(shaded),
            });
        }
    }

    let mut triangles: Vec<([u32; 3], f32, bool)> = Vec::with_capacity(lon * lat * 2);
    let mut push_triangle = |a: u32, b: u32, c: u32| {
        let (ia, ib, ic) = (a as usize, b as usize, c as usize);
        // Geometric face normal oriented outwards by the vertex normals
        // (the mesh winding must not be relied on).
        let raw = (positions[ib] - positions[ia]).cross(positions[ic] - positions[ia]);
        let outward = normals[ia] + normals[ib] + normals[ic];
        let len = raw.length();
        let face = if len.is_finite() && len > 1e-9 {
            let unit = raw * (1.0 / len);
            if unit.dot(outward) < 0.0 { -unit } else { unit }
        } else {
            outward.normalized_or(Vec3::new(0.0, 0.0, 1.0))
        };
        let centroid = (positions[ia] + positions[ib] + positions[ic]) * (1.0 / 3.0);
        let view = (eye - centroid).normalized_or(Vec3::new(0.0, 0.0, 1.0));
        let front_facing = face.dot(view) > 0.0;
        let depth = (depths[ia] + depths[ib] + depths[ic]) / 3.0;
        triangles.push(([a, b, c], depth, front_facing));
    };
    for row in 0..lat {
        for col in 0..lon {
            let i00 = row * cols + col;
            let i10 = i00 + 1;
            let i01 = i00 + cols;
            let i11 = i01 + 1;
            if let (Some(a), Some(b), Some(c), Some(d)) =
                (indices[i00], indices[i10], indices[i11], indices[i01])
            {
                push_triangle(a, b, c);
                push_triangle(a, c, d);
            }
        }
    }
    // Back-facing (far) first, then view-facing (near); within each group
    // farther triangles first so translucent spheres blend back to front.
    triangles.sort_by(|left, right| {
        left.2
            .cmp(&right.2)
            .then_with(|| right.1.total_cmp(&left.1))
    });
    for ([a, b, c], _, _) in triangles {
        mesh.add_triangle(a, b, c);
    }

    if mesh.vertices.is_empty() || mesh.indices.is_empty() {
        return None;
    }
    Some(egui::Shape::mesh(mesh))
}

/// Fills a projected polygon.
///
/// The colour is the lit colour (see [`polygon_color`]); the shape is the
/// anti-aliased path fill for convex polygons and an ear-clipped triangle mesh
/// for concave ones (egui's path fill mis-renders concave polygons).
fn draw_polygon(
    painter: &Painter,
    points: &[Pos2],
    world: &[Vec3],
    color: Rgba,
    eye: Vec3,
    unlit: bool,
) {
    let color = polygon_color(world, color, eye, unlit);
    if let Some(shape) = polygon_shape(points, color) {
        painter.add(shape);
    }
}

/// Shades a polygon's base colour with the key light.
///
/// Degenerate polygons (no usable normal) keep their base colour instead of
/// being dropped, so they never leave a hole in the picture. Unlit polygons
/// always keep their base colour and are only alpha blended.
fn polygon_color(world: &[Vec3], base: Rgba, eye: Vec3, unlit: bool) -> Rgba {
    if unlit {
        return base;
    }
    let Some(normal) = face_normal(world) else {
        return base;
    };
    let count = world.len() as f32;
    let center = world.iter().fold(Vec3::ZERO, |acc, c| acc + *c) * (1.0 / count);
    let view = (eye - center).normalized_or(Vec3::new(0.0, 0.0, 1.0));
    shade(base, normal, view)
}

/// Screen-space distance (points) below which polygon corners are treated as
/// duplicates. epaint normalises consecutive edge vectors; near-zero edges
/// would otherwise produce huge or non-finite miter normals.
const POLYGON_POINT_EPSILON: f32 = 1e-3;

/// Minimum allowed dot product between the unit edge vectors meeting at a
/// polygon corner before epaint's miter join becomes unsafe.
///
/// epaint 0.38.1 (`Tessellator::add_line_loop`) builds the join normal
/// `n = (n0 + n1) / 2` from the two rotated edge unit normals and emits
/// feather vertices at `n / |n|²`. With `θ` the turn angle between the edges
/// (`n0 · n1 = cos θ`), `|n|² = (1 + cos θ) / 2 = cos²(θ/2)`, so the miter
/// magnitude is `|n| / |n|² = 1 / cos(θ/2) = sec(θ/2)` and the feather
/// vertices sit `0.5 · feather · sec(θ/2)` away from the corner. At `θ = 120°`
/// `sec(θ/2) = 2` (`|n|² = 0.25`); sharper corners grow without bound, and
/// needle-like corners (`θ -> 180°`, `|n|² -> 0`) shoot vertices thousands of
/// pixels away. Requiring `cos θ ≥ -0.5` bounds the join.
const MIN_MITER_CORNER_DOT: f32 = -0.5;

/// Drops consecutive duplicate corners, including a closing corner equal to
/// the first one, so epaint never sees a zero-length edge.
fn dedup_polygon_points(points: &[Pos2]) -> Vec<Pos2> {
    let mut deduped: Vec<Pos2> = Vec::with_capacity(points.len());
    for &point in points {
        if deduped
            .last()
            .is_none_or(|last| last.distance(point) > POLYGON_POINT_EPSILON)
        {
            deduped.push(point);
        }
    }
    while let Some(&last) = deduped.last() {
        if deduped.len() < 2 || deduped[0].distance(last) > POLYGON_POINT_EPSILON {
            break;
        }
        deduped.pop();
    }
    deduped
}

/// True when every corner is safe for epaint's miter join: both edges are
/// non-degenerate and the turn angle is at most 120° (see
/// [`MIN_MITER_CORNER_DOT`]).
fn has_safe_miter_corners(points: &[Pos2]) -> bool {
    let n = points.len();
    for i in 0..n {
        let prev = points[(i + n - 1) % n];
        let current = points[i];
        let next = points[(i + 1) % n];
        let incoming = current - prev;
        let outgoing = next - current;
        let incoming_len = incoming.length();
        let outgoing_len = outgoing.length();
        if incoming_len <= POLYGON_POINT_EPSILON || outgoing_len <= POLYGON_POINT_EPSILON {
            return false;
        }
        let dot = incoming.dot(outgoing) / (incoming_len * outgoing_len);
        if !dot.is_finite() || dot < MIN_MITER_CORNER_DOT {
            return false;
        }
    }
    true
}

/// Fills a convex polygon as a triangle fan around its first corner.
///
/// Mesh triangles have no AA feather and no stroke, so they can never shoot
/// stray vertices; a fan exactly covers a convex polygon.
fn triangle_fan_mesh(points: &[Pos2], fill: Color32) -> egui::Shape {
    let mut mesh = egui::Mesh::default();
    mesh.vertices.reserve(points.len());
    for &point in points {
        mesh.vertices.push(egui::epaint::Vertex {
            pos: point,
            uv: Pos2::ZERO,
            color: fill,
        });
    }
    for i in 1..points.len().saturating_sub(1) {
        mesh.add_triangle(0, i as u32, (i + 1) as u32);
    }
    egui::Shape::mesh(mesh)
}

/// Builds the fill shape of a projected polygon, or `None` when fewer than
/// three distinct corners remain.
///
/// Convex polygons with only safe corners (turn ≤ 120°) use the anti-aliased
/// path fill (with a thin self-colored stroke that smooths the seams between
/// adjacent faces). Convex polygons with sharper corners use a triangle-fan
/// mesh: epaint's miter join would otherwise shoot feather vertices far
/// outside the polygon (see [`MIN_MITER_CORNER_DOT`]). Concave polygons are
/// triangulated with [`ear_clip`] and drawn as a mesh.
fn polygon_shape(points: &[Pos2], color: Rgba) -> Option<egui::Shape> {
    let points = dedup_polygon_points(points);
    if points.len() < 3 {
        return None;
    }
    let fill = to_color32(color);
    if is_convex(&points) {
        if has_safe_miter_corners(&points) {
            return Some(egui::Shape::convex_polygon(
                points,
                fill,
                Stroke::new(0.6, fill),
            ));
        }
        return Some(triangle_fan_mesh(&points, fill));
    }
    let triangles = ear_clip(&points);
    if triangles.is_empty() {
        return Some(triangle_fan_mesh(&points, fill));
    }
    let mut mesh = egui::Mesh::default();
    for triangle in triangles {
        let base = mesh.vertices.len() as u32;
        for point in triangle {
            mesh.vertices.push(egui::epaint::Vertex {
                pos: point,
                uv: Pos2::ZERO,
                color: fill,
            });
        }
        mesh.add_triangle(base, base + 1, base + 2);
    }
    Some(egui::Shape::mesh(mesh))
}

/// Cross product of the vectors `b - a` and `c - a` (twice the signed area).
fn cross3(a: Pos2, b: Pos2, c: Pos2) -> f32 {
    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
}

/// Signed area of a closed polygon (positive for counter-clockwise).
fn signed_area(points: &[Pos2]) -> f32 {
    let n = points.len();
    let mut sum = 0.0;
    for i in 0..n {
        let a = points[i];
        let b = points[(i + 1) % n];
        sum += a.x * b.y - b.x * a.y;
    }
    sum * 0.5
}

/// True when every corner turns the same way (collinear corners are allowed).
pub(crate) fn is_convex(points: &[Pos2]) -> bool {
    let n = points.len();
    if n < 3 {
        return true;
    }
    let mut sign = 0.0_f32;
    for i in 0..n {
        let cross = cross3(points[i], points[(i + 1) % n], points[(i + 2) % n]);
        if cross.abs() <= 1e-9 {
            continue;
        }
        let turn = if cross > 0.0 { 1.0 } else { -1.0 };
        if sign == 0.0 {
            sign = turn;
        } else if sign != turn {
            return false;
        }
    }
    true
}

/// True when `point` lies inside the triangle `a`, `b`, `c` or on its edge.
///
/// A vertex that touches the candidate ear blocks it: clipping an ear whose
/// edge runs through another vertex produces overlapping triangles.
fn point_in_triangle(point: Pos2, a: Pos2, b: Pos2, c: Pos2) -> bool {
    let sign = if cross3(a, b, c) >= 0.0 { 1.0 } else { -1.0 };
    cross3(a, b, point) * sign >= -1e-9
        && cross3(b, c, point) * sign >= -1e-9
        && cross3(c, a, point) * sign >= -1e-9
}

/// Ear clipping triangulation of a simple polygon.
///
/// Returns `n - 2` triangles for an `n`-gon; the triangles cover the polygon
/// exactly. Self-intersecting input may fall back to a best-effort split, but
/// the function always terminates and never panics.
pub(crate) fn ear_clip(points: &[Pos2]) -> Vec<[Pos2; 3]> {
    let n = points.len();
    if n < 3 {
        return Vec::new();
    }
    let mut vertices: Vec<Pos2> = points.to_vec();
    // Work in counter-clockwise order so the convexity test has a fixed sign.
    if signed_area(&vertices) < 0.0 {
        vertices.reverse();
    }
    let mut triangles = Vec::with_capacity(n - 2);
    while vertices.len() > 3 {
        let m = vertices.len();
        let mut ear = None;
        for i in 0..m {
            let prev = vertices[(i + m - 1) % m];
            let current = vertices[i];
            let next = vertices[(i + 1) % m];
            // A reflex corner cannot be an ear.
            if cross3(prev, current, next) < -1e-9 {
                continue;
            }
            let blocked = (0..m).any(|j| {
                if j == i || j == (i + m - 1) % m || j == (i + 1) % m {
                    return false;
                }
                point_in_triangle(vertices[j], prev, current, next)
            });
            if !blocked {
                ear = Some(i);
                break;
            }
        }
        // No ear found (self-intersecting or otherwise broken input): clip the
        // most convex corner so the loop always terminates.
        let i = ear.unwrap_or_else(|| {
            (0..m)
                .max_by(|a, b| {
                    let ca = cross3(
                        vertices[(a + m - 1) % m],
                        vertices[*a],
                        vertices[(a + 1) % m],
                    );
                    let cb = cross3(
                        vertices[(b + m - 1) % m],
                        vertices[*b],
                        vertices[(b + 1) % m],
                    );
                    ca.total_cmp(&cb)
                })
                .unwrap_or(0)
        });
        let m = vertices.len();
        triangles.push([
            vertices[(i + m - 1) % m],
            vertices[i],
            vertices[(i + 1) % m],
        ]);
        vertices.remove(i);
    }
    if vertices.len() == 3 {
        triangles.push([vertices[0], vertices[1], vertices[2]]);
    }
    triangles
}

fn draw_line(painter: &Painter, a: Pos2, b: Pos2, width: f32, color: Rgba, dashed: bool) {
    let stroke = Stroke::new(width, to_color32(color));
    if !dashed {
        painter.line_segment([a, b], stroke);
        return;
    }
    let delta = b - a;
    let length = delta.length();
    if !length.is_finite() || length <= 1e-3 {
        painter.circle_filled(a, (width * 0.5).max(0.4), stroke.color);
        return;
    }
    let direction = delta / length;
    let dash = 6.0_f32.max(width * 3.0);
    let gap = 4.0_f32.max(width * 2.0);
    let stride = dash + gap;
    let mut start = 0.0;
    while start < length {
        let end = (start + dash).min(length);
        painter.line_segment([a + direction * start, a + direction * end], stroke);
        start += stride;
    }
}

/// Builds the canvas background as a vertex-coloured radial gradient fan:
/// [`BACKGROUND_FAN_TRIANGLES`] opaque triangles sharing a bright centre vertex
/// and a darker rim that circumscribes `rect` (so every corner is covered).
///
/// Returns `None` for degenerate or non-finite rects.
pub(crate) fn background_shape(rect: Rect) -> Option<egui::Shape> {
    if !rect.width().is_finite()
        || !rect.height().is_finite()
        || rect.width() <= 0.0
        || rect.height() <= 0.0
    {
        return None;
    }
    let center = rect.center();
    let half_diagonal = (rect.width() * rect.width() + rect.height() * rect.height()).sqrt() * 0.5;
    // Circumscribe the fan polygon around the rectangle (its apothem equals
    // the half diagonal), so no corner of the rect can fall outside it.
    let radius = half_diagonal / (std::f32::consts::PI / BACKGROUND_FAN_TRIANGLES as f32).cos();
    if !radius.is_finite() || radius <= 0.0 {
        return None;
    }
    let mut mesh = egui::Mesh::default();
    mesh.vertices.push(egui::epaint::Vertex {
        pos: center,
        uv: Pos2::ZERO,
        color: CANVAS_BG_CENTER,
    });
    for i in 0..BACKGROUND_FAN_TRIANGLES {
        let angle = std::f32::consts::TAU * i as f32 / BACKGROUND_FAN_TRIANGLES as f32;
        let (sin, cos) = angle.sin_cos();
        mesh.vertices.push(egui::epaint::Vertex {
            pos: center + vec2(cos * radius, sin * radius),
            uv: Pos2::ZERO,
            color: CANVAS_BG_EDGE,
        });
    }
    for i in 0..BACKGROUND_FAN_TRIANGLES {
        let next = (i + 1) % BACKGROUND_FAN_TRIANGLES;
        mesh.add_triangle(0, 1 + i as u32, 1 + next as u32);
    }
    Some(egui::Shape::mesh(mesh))
}

/// Reciprocal height falloff for a contact shadow: `H / (H + z)` with
/// `H = SHADOW_FALLOFF_HEIGHT`, so it is `1` at ground level (`z = 0`), halves
/// at `z = H`, and is `1/3` at `z = 2H`.
fn shadow_falloff(height: f32) -> f32 {
    let height = height.max(0.0);
    SHADOW_FALLOFF_HEIGHT / (SHADOW_FALLOFF_HEIGHT + height)
}

/// Projects a contact shadow onto the ground: a [`SHADOW_SIDES`]-gon ellipse
/// in the world XY plane (`z = 0`) plus its effective opacity.
///
/// The shadow's `center.z` is its height above the ground; higher shadows get
/// smaller radii and lower alpha (both scaled by [`shadow_falloff`]). Returns
/// `None` when the shadow is non-finite, degenerate or has faded out.
pub(crate) fn shadow_ellipse(shadow: &Shadow) -> Option<(Vec<Vec3>, u8)> {
    if !shadow.center.is_finite()
        || !shadow.radius_x.is_finite()
        || !shadow.radius_y.is_finite()
        || shadow.radius_x <= 0.0
        || shadow.radius_y <= 0.0
    {
        return None;
    }
    let falloff = shadow_falloff(shadow.center.z);
    if !falloff.is_finite() || falloff <= 0.0 {
        return None;
    }
    let radius_x = shadow.radius_x * falloff;
    let radius_y = shadow.radius_y * falloff;
    let alpha = (f32::from(shadow.alpha) * falloff)
        .round()
        .clamp(0.0, 255.0) as u8;
    if alpha == 0 || !radius_x.is_finite() || !radius_y.is_finite() {
        return None;
    }
    let points = (0..SHADOW_SIDES)
        .map(|i| {
            let angle = std::f32::consts::TAU * i as f32 / SHADOW_SIDES as f32;
            let (sin, cos) = angle.sin_cos();
            Vec3::new(
                shadow.center.x + radius_x * cos,
                shadow.center.y + radius_y * sin,
                0.0,
            )
        })
        .collect();
    Some((points, alpha))
}

/// Draws the scene's contact shadows as translucent black ground ellipses.
///
/// Called before any primitive so every object paints over its shadow.
/// Shadows that are non-finite, degenerate or have a vertex behind the camera
/// are skipped.
fn draw_shadows(painter: &Painter, rect: Rect, scene: &Scene3D, camera: &Camera3D) {
    for shadow in &scene.shadows {
        let Some((world_points, alpha)) = shadow_ellipse(shadow) else {
            continue;
        };
        let mut points = Vec::with_capacity(world_points.len());
        let mut visible = true;
        for world in world_points {
            match camera.project(world, rect) {
                Some(projected) if projected.pos.x.is_finite() && projected.pos.y.is_finite() => {
                    points.push(projected.pos);
                }
                _ => {
                    visible = false;
                    break;
                }
            }
        }
        if !visible || points.len() < 3 {
            continue;
        }
        if let Some(shape) = polygon_shape(&points, Rgba::with_alpha(0, 0, 0, alpha)) {
            painter.add(shape);
        }
    }
}

/// Renders `scene` into `rect` using `camera`.
///
/// Degenerate rects, non-finite primitives and points behind the camera are
/// skipped; the function never panics.
pub fn draw_scene(painter: &Painter, rect: Rect, scene: &Scene3D, camera: &Camera3D) {
    draw_scene_with_hint(painter, rect, scene, camera, DEFAULT_HINT);
}

/// Renders `scene` into `rect` like [`draw_scene`], using a simulation-specific
/// control hint shown in the bottom-left corner (empty string hides the hint).
pub fn draw_scene_with_hint(
    painter: &Painter,
    rect: Rect,
    scene: &Scene3D,
    camera: &Camera3D,
    hint: &str,
) {
    draw_scene_internal(painter, rect, scene, camera, hint, None);
}

/// Renders `scene` including its textured image quads using `textures`.
pub(crate) fn draw_scene_with_textures(
    painter: &Painter,
    rect: Rect,
    scene: &Scene3D,
    camera: &Camera3D,
    hint: &str,
    textures: &mut TextureCache,
) {
    draw_scene_internal(painter, rect, scene, camera, hint, Some(textures));
}

fn lerp_vec3(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    Vec3::new(
        a.x + (b.x - a.x) * t,
        a.y + (b.y - a.y) * t,
        a.z + (b.z - a.z) * t,
    )
}

/// Draws textured quads with a subdivided projective mesh (affine per cell, so
/// perspective foreshortening of a flat ground looks smooth).
fn draw_images(
    painter: &Painter,
    rect: Rect,
    scene: &Scene3D,
    camera: &Camera3D,
    textures: &mut TextureCache,
) {
    if scene.images.is_empty() {
        return;
    }
    let clipped = painter.with_clip_rect(rect);
    let subdivisions = 10usize;
    let side = subdivisions + 1;
    for image in &scene.images {
        if !image.corners.iter().all(|corner| corner.is_finite()) {
            continue;
        }
        let opacity = if image.opacity.is_finite() {
            image.opacity.clamp(0.0, 1.0)
        } else {
            0.0
        };
        if opacity <= 0.0 {
            continue;
        }
        let Some(texture_id) = textures.texture_id(painter.ctx(), image.texture) else {
            continue;
        };
        let [tl, tr, br, bl] = image.corners;
        let mut vertices: Vec<Option<Pos2>> = vec![None; side * side];
        for j in 0..side {
            let v = j as f32 / subdivisions as f32;
            for i in 0..side {
                let u = i as f32 / subdivisions as f32;
                let top = lerp_vec3(tl, tr, u);
                let bottom = lerp_vec3(bl, br, u);
                let world = lerp_vec3(top, bottom, v);
                if let Some(projected) = camera.project(world, rect)
                    && projected.pos.x.is_finite()
                    && projected.pos.y.is_finite()
                {
                    vertices[j * side + i] = Some(projected.pos);
                }
            }
        }
        let alpha = (opacity * 255.0).round().clamp(0.0, 255.0) as u8;
        let tint = Color32::from_white_alpha(alpha);
        let mut mesh = egui::Mesh::with_texture(texture_id);
        let mut indices: Vec<Option<u32>> = vec![None; side * side];
        for j in 0..side {
            let v = j as f32 / subdivisions as f32;
            for i in 0..side {
                let cell = j * side + i;
                let Some(position) = vertices[cell] else {
                    continue;
                };
                let u = i as f32 / subdivisions as f32;
                indices[cell] = Some(mesh.vertices.len() as u32);
                mesh.vertices.push(egui::epaint::Vertex {
                    pos: position,
                    uv: pos2(u, v),
                    color: tint,
                });
            }
        }
        for j in 0..subdivisions {
            for i in 0..subdivisions {
                let i00 = j * side + i;
                let i10 = i00 + 1;
                let i01 = i00 + side;
                let i11 = i01 + 1;
                if let (Some(a), Some(b), Some(c), Some(d)) =
                    (indices[i00], indices[i10], indices[i11], indices[i01])
                {
                    mesh.add_triangle(a, b, c);
                    mesh.add_triangle(a, c, d);
                }
            }
        }
        if !mesh.vertices.is_empty() && !mesh.indices.is_empty() {
            clipped.add(egui::Shape::mesh(mesh));
        }
    }
}

fn draw_scene_internal(
    painter: &Painter,
    rect: Rect,
    scene: &Scene3D,
    camera: &Camera3D,
    hint: &str,
    textures: Option<&mut TextureCache>,
) {
    if !rect.width().is_finite()
        || !rect.height().is_finite()
        || rect.width() <= 0.0
        || rect.height() <= 0.0
    {
        return;
    }
    if let Some(background) = background_shape(rect) {
        painter.with_clip_rect(rect).add(background);
    }
    if let Some(textures) = textures {
        draw_images(painter, rect, scene, camera, textures);
    }
    draw_items(painter, rect, scene, camera);
    if !hint.is_empty() {
        painter.text(
            rect.left_bottom() + vec2(12.0, -10.0),
            Align2::LEFT_BOTTOM,
            hint,
            FontId::proportional(12.0),
            HINT_TEXT,
        );
    }
}

/// Draws the scene's contact shadows followed by its primitives (no background
/// or control hint), clipped to `rect`. Shared by the main canvas and
/// [`crate::InsetView`].
pub(crate) fn draw_items(painter: &Painter, rect: Rect, scene: &Scene3D, camera: &Camera3D) {
    if !rect.width().is_finite()
        || !rect.height().is_finite()
        || rect.width() <= 0.0
        || rect.height() <= 0.0
    {
        return;
    }
    let clipped = painter.with_clip_rect(rect);
    // Contact shadows are painted first so every primitive covers them.
    draw_shadows(&clipped, rect, scene, camera);
    let (eye, _, _, _) = camera.basis();
    let items = collect_items(scene, camera, rect);
    // Decide mesh vs analytic per sphere before drawing: the budget depends on
    // the whole frame, while each sphere still draws in its depth slot.
    // Fully transparent spheres draw nothing, so they take no budget slot.
    let sphere_radii: Vec<f32> = items
        .iter()
        .filter_map(|item| match &item.kind {
            ItemKind::Sphere { radius, color, .. } if color.a != 0 => Some(*radius),
            _ => None,
        })
        .collect();
    let mut sphere_modes = sphere_modes_for_frame(&sphere_radii).into_iter();
    for item in items {
        match item.kind {
            ItemKind::Sphere {
                radius,
                color,
                world_center,
                world_radius,
            } => {
                if color.a == 0 {
                    continue;
                }
                let mode = sphere_modes.next().unwrap_or(SphereMode::Analytic);
                let sphere = SphereDraw {
                    screen_center: item.a,
                    radius_px: radius,
                    world_center,
                    world_radius,
                    color,
                };
                clipped.extend(sphere_shapes(&sphere, camera, rect, mode));
            }
            ItemKind::Line {
                width,
                color,
                dashed,
            } => draw_line(&clipped, item.a, item.b, width, color, dashed),
            ItemKind::Polygon {
                points,
                world,
                color,
                unlit,
            } => draw_polygon(&clipped, &points, &world, color, eye, unlit),
            ItemKind::Label { text, color, size } => {
                clipped.text(
                    item.a,
                    Align2::CENTER_CENTER,
                    text,
                    FontId::proportional(size),
                    to_color32(color),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::SHADOW_ALPHA;
    use egui::vec2;
    use sci_core::{Line, Sphere, Vec3};

    fn viewport() -> Rect {
        Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0))
    }

    fn render_scene(scene: &Scene3D, camera: &Camera3D, rect: Rect) {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let painter = ui.painter();
            draw_scene(painter, rect, scene, camera);
        });
        output.textures_delta.clear();
    }

    #[test]
    fn far_spheres_are_drawn_before_near_ones() {
        let camera = Camera3D::default();
        let (_, _, _, forward) = camera.basis();
        let near_center = camera.target - forward * 25.0;
        let far_center = camera.target + forward * 25.0;
        let scene = Scene3D {
            spheres: vec![
                Sphere {
                    center: near_center,
                    radius: 1.0,
                    color: Rgba::rgb(255, 0, 0),
                },
                Sphere {
                    center: far_center,
                    radius: 1.0,
                    color: Rgba::rgb(0, 0, 255),
                },
            ],
            ..Scene3D::default()
        };
        let items = collect_items(&scene, &camera, viewport());
        assert_eq!(items.len(), 2);
        assert!(items[0].depth > items[1].depth);
        let ItemKind::Sphere { color, .. } = items[0].kind else {
            panic!("expected sphere");
        };
        assert_eq!(color, Rgba::rgb(0, 0, 255));
    }

    #[test]
    fn polygons_are_depth_sorted_and_degenerate_ones_skipped() {
        let camera = Camera3D::default();
        let (_, _, _, forward) = camera.basis();
        let make_quad = |offset: f32| sci_core::Polygon {
            corners: vec![
                camera.target - forward * offset + Vec3::new(-2.0, 0.0, -2.0),
                camera.target - forward * offset + Vec3::new(2.0, 0.0, -2.0),
                camera.target - forward * offset + Vec3::new(2.0, 0.0, 2.0),
                camera.target - forward * offset + Vec3::new(-2.0, 0.0, 2.0),
            ],
            color: Rgba::rgb(45, 212, 191),
        };
        // 默认相机距离目标 116，位于 target - forward·distance；放到相机身后。
        let behind = camera.target - forward * 130.0;
        let scene = Scene3D {
            polygons: vec![
                make_quad(10.0), // 远
                make_quad(25.0), // 更远
                make_quad(0.0),  // 最近
                sci_core::Polygon {
                    corners: vec![Vec3::ZERO],
                    color: Rgba::rgb(0, 0, 0),
                },
                sci_core::Polygon {
                    corners: vec![
                        Vec3::new(f32::NAN, 0.0, 0.0),
                        camera.target,
                        camera.target + Vec3::new(1.0, 0.0, 0.0),
                    ],
                    color: Rgba::rgb(0, 0, 0),
                },
                sci_core::Polygon {
                    corners: vec![
                        behind,
                        behind + Vec3::new(1.0, 0.0, 0.0),
                        behind + Vec3::new(0.0, 1.0, 0.0),
                    ],
                    color: Rgba::rgb(0, 0, 0),
                },
            ],
            ..Scene3D::default()
        };
        let items = collect_items(&scene, &camera, viewport());
        assert_eq!(
            items.len(),
            3,
            "degenerate / behind-camera polygons are skipped"
        );
        // 远 -> 近排序：最远的多边形排在最前。
        let depths: Vec<f32> = items.iter().map(|i| i.depth).collect();
        assert!(depths[0] > depths[1] && depths[1] > depths[2]);
        let ItemKind::Polygon { points, .. } = &items[2].kind else {
            panic!("expected polygon");
        };
        assert_eq!(points.len(), 4);
        // 渲染不 panic。
        render_scene(&scene, &camera, viewport());
    }

    #[test]
    fn drawing_degenerate_scenes_never_panics() {
        let camera = Camera3D::default();
        render_scene(&Scene3D::default(), &camera, viewport());

        let bad = Scene3D {
            spheres: vec![
                Sphere {
                    center: Vec3::new(f32::NAN, 0.0, 0.0),
                    radius: 1.0,
                    color: Rgba::rgb(255, 255, 255),
                },
                Sphere {
                    center: camera.target,
                    radius: -2.0,
                    color: Rgba::rgb(255, 255, 255),
                },
                Sphere {
                    center: camera.target,
                    radius: f32::INFINITY,
                    color: Rgba::rgb(255, 255, 255),
                },
            ],
            lines: vec![
                Line {
                    from: Vec3::new(f32::NAN, 0.0, 0.0),
                    to: camera.target,
                    color: Rgba::rgb(255, 255, 255),
                    width: 1.0,
                    dashed: false,
                },
                Line {
                    from: camera.target,
                    to: camera.target,
                    color: Rgba::rgb(255, 255, 255),
                    width: 0.0,
                    dashed: true,
                },
                Line {
                    from: camera.target,
                    to: camera.target,
                    color: Rgba::rgb(255, 255, 255),
                    width: 0.2,
                    dashed: true,
                },
            ],
            labels: vec![
                Label {
                    at: camera.target,
                    text: "+",
                    color: Rgba::rgb(0, 0, 0),
                    size: 12.0,
                },
                Label {
                    at: Vec3::new(f32::NAN, 0.0, 0.0),
                    text: "-",
                    color: Rgba::rgb(0, 0, 0),
                    size: 12.0,
                },
                Label {
                    at: camera.target,
                    text: "+",
                    color: Rgba::rgb(0, 0, 0),
                    size: f32::NAN,
                },
            ],
            ..Scene3D::default()
        };
        render_scene(&bad, &camera, viewport());
        let zero = Rect::from_min_size(Pos2::ZERO, vec2(0.0, 0.0));
        render_scene(&bad, &camera, zero);
        let nan_rect = Rect::from_min_max(Pos2::new(f32::NAN, 0.0), Pos2::new(f32::NAN, f32::NAN));
        render_scene(&Scene3D::default(), &camera, nan_rect);
    }

    /// A convex quad in screen space.
    fn convex_points() -> Vec<Pos2> {
        vec![
            pos2(0.0, 0.0),
            pos2(40.0, 0.0),
            pos2(40.0, 30.0),
            pos2(0.0, 30.0),
        ]
    }

    /// An L-shaped (concave) hexagon in screen space.
    fn concave_points() -> Vec<Pos2> {
        vec![
            pos2(0.0, 0.0),
            pos2(40.0, 0.0),
            pos2(40.0, 20.0),
            pos2(20.0, 20.0),
            pos2(20.0, 40.0),
            pos2(0.0, 40.0),
        ]
    }

    /// A flat quad in world space (lying in the XY plane).
    fn flat_world() -> Vec<Vec3> {
        vec![
            Vec3::new(-1.0, -1.0, 0.0),
            Vec3::new(1.0, -1.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
            Vec3::new(-1.0, 1.0, 0.0),
        ]
    }

    #[test]
    fn convex_polygon_uses_antialiased_shape() {
        let points = convex_points();
        assert!(is_convex(&points), "the test quad must be convex");
        let shape = polygon_shape(&points, Rgba::rgb(200, 30, 30));
        assert!(
            matches!(shape, Some(egui::Shape::Path(_))),
            "convex polygons must use the anti-aliased path fill"
        );
    }

    /// Tessellates `shape` once through an egui context and returns every
    /// emitted mesh vertex.
    fn tessellated_vertices(shape: egui::Shape, rect: Rect) -> Vec<Pos2> {
        let ctx = egui::Context::default();
        let mut boot = ctx.run_ui(egui::RawInput::default(), |_ui| {});
        boot.textures_delta.clear();
        let primitives = ctx.tessellate(
            vec![egui::epaint::ClippedShape {
                clip_rect: rect,
                shape,
                transform_after_tessellation: egui::emath::TSTransform::IDENTITY,
            }],
            1.0,
        );
        let mut vertices = Vec::new();
        for primitive in primitives {
            if let egui::epaint::Primitive::Mesh(mesh) = primitive.primitive {
                vertices.extend(mesh.vertices.iter().map(|vertex| vertex.pos));
            }
        }
        vertices
    }

    /// Tessellates `shape` and asserts every output vertex stays within the
    /// screen bbox of `points` expanded by a small AA margin.
    fn assert_tessellation_stays_within(points: &[Pos2], shape: egui::Shape, rect: Rect) {
        let vertices = tessellated_vertices(shape, rect);
        assert!(
            !vertices.is_empty(),
            "the shape must tessellate to vertices"
        );
        let margin = 8.0;
        let min_x = points.iter().map(|p| p.x).fold(f32::INFINITY, f32::min) - margin;
        let max_x = points.iter().map(|p| p.x).fold(f32::NEG_INFINITY, f32::max) + margin;
        let min_y = points.iter().map(|p| p.y).fold(f32::INFINITY, f32::min) - margin;
        let max_y = points.iter().map(|p| p.y).fold(f32::NEG_INFINITY, f32::max) + margin;
        for vertex in &vertices {
            assert!(
                vertex.x.is_finite() && vertex.y.is_finite(),
                "tessellation produced a non-finite vertex {vertex:?}"
            );
            assert!(
                vertex.x >= min_x && vertex.x <= max_x && vertex.y >= min_y && vertex.y <= max_y,
                "vertex {vertex:?} escaped the polygon bbox ({min_x}..{max_x}, {min_y}..{max_y})"
            );
        }
    }

    #[test]
    fn sharp_projected_polygon_does_not_spike_after_tessellation() {
        let rect = viewport();
        let color = Rgba::rgb(45, 212, 191);
        let cases: Vec<(&str, Vec<Pos2>)> = vec![
            // Wind tunnel cone side triangle; the old path fill shot a feather
            // vertex out to (-758.2, 594.2).
            (
                "cone triangle",
                vec![pos2(362.0, 293.0), pos2(427.0, 275.0), pos2(431.0, 274.0)],
            ),
            (
                "thin sliver",
                vec![pos2(100.0, 100.0), pos2(300.0, 120.0), pos2(301.0, 121.0)],
            ),
            (
                "needle",
                vec![pos2(200.0, 200.0), pos2(260.0, 200.0), pos2(261.0, 200.5)],
            ),
            (
                "duplicate closing point",
                vec![
                    pos2(40.0, 40.0),
                    pos2(120.0, 40.0),
                    pos2(120.0, 90.0),
                    pos2(40.0, 90.0),
                    pos2(40.0, 40.0),
                ],
            ),
            (
                "adjacent duplicates",
                vec![
                    pos2(40.0, 40.0),
                    pos2(40.0, 40.0),
                    pos2(120.0, 40.0),
                    pos2(120.0, 90.0),
                    pos2(40.0, 90.0),
                ],
            ),
            (
                "collinear",
                vec![pos2(0.0, 0.0), pos2(50.0, 0.0), pos2(100.0, 0.0)],
            ),
        ];
        for (name, points) in cases {
            let Some(shape) = polygon_shape(&points, color) else {
                panic!("{name}: a visible polygon must produce a shape");
            };
            assert_tessellation_stays_within(&points, shape, rect);
        }
    }

    #[test]
    fn sharp_convex_polygon_uses_mesh_shape() {
        let points = vec![pos2(362.0, 293.0), pos2(427.0, 275.0), pos2(431.0, 274.0)];
        assert!(is_convex(&points), "the needle triangle is convex");
        assert!(
            !has_safe_miter_corners(&points),
            "the needle corner must be classified as unsafe"
        );
        assert!(
            matches!(
                polygon_shape(&points, Rgba::rgb(200, 30, 30)),
                Some(egui::Shape::Mesh(_))
            ),
            "sharp convex polygons must avoid the anti-aliased path"
        );

        // A 110° turn (dot ≈ -0.34) is safe; a 130° turn (dot ≈ -0.64) is not.
        let safe = vec![
            pos2(-100.0, 0.0),
            pos2(0.0, 0.0),
            pos2(-27.36, 75.18),
            pos2(-127.36, 75.18),
        ];
        assert!(is_convex(&safe));
        assert!(
            has_safe_miter_corners(&safe),
            "corners turning at most 120° are safe"
        );
        let sharp = vec![
            pos2(-100.0, 0.0),
            pos2(0.0, 0.0),
            pos2(-51.42, 61.28),
            pos2(-151.42, 61.28),
        ];
        assert!(is_convex(&sharp));
        assert!(
            !has_safe_miter_corners(&sharp),
            "corners turning more than 120° are unsafe"
        );
    }

    #[test]
    fn near_ground_plane_shadow_does_not_spike_after_tessellation() {
        let rect = viewport();
        let shadow = Shadow {
            center: Vec3::ZERO,
            radius_x: 6.0,
            radius_y: 4.0,
            alpha: SHADOW_ALPHA,
        };
        let (world_points, _) = shadow_ellipse(&shadow).expect("the shadow is projectable");
        let scene = Scene3D {
            shadows: vec![shadow],
            ..Scene3D::default()
        };
        // A camera whose eye nears the ground plane sees the polygon shadow
        // ellipse almost edge-on, with needle-like tips.
        for pitch_deg in [-15.5_f32, -15.6, -15.0] {
            let camera = Camera3D {
                pitch: pitch_deg.to_radians(),
                ..Camera3D::default()
            };
            let projected: Vec<Pos2> = world_points
                .iter()
                .map(|world| {
                    camera
                        .project(*world, rect)
                        .expect("the shadow sits in front of the camera")
                        .pos
                })
                .collect();

            let ctx = egui::Context::default();
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                draw_shadows(ui.painter(), rect, &scene, &camera);
            });
            output.textures_delta.clear();
            let primitives = ctx.tessellate(output.shapes, 1.0);
            let mut vertices = Vec::new();
            for primitive in primitives {
                if let egui::epaint::Primitive::Mesh(mesh) = primitive.primitive {
                    vertices.extend(mesh.vertices.iter().map(|vertex| vertex.pos));
                }
            }
            assert!(!vertices.is_empty(), "the shadow must draw something");

            let margin = 8.0;
            let min_x = projected.iter().map(|p| p.x).fold(f32::INFINITY, f32::min) - margin;
            let max_x = projected
                .iter()
                .map(|p| p.x)
                .fold(f32::NEG_INFINITY, f32::max)
                + margin;
            let min_y = projected.iter().map(|p| p.y).fold(f32::INFINITY, f32::min) - margin;
            let max_y = projected
                .iter()
                .map(|p| p.y)
                .fold(f32::NEG_INFINITY, f32::max)
                + margin;
            for vertex in &vertices {
                assert!(
                    vertex.x.is_finite() && vertex.y.is_finite(),
                    "pitch {pitch_deg}°: tessellation produced a non-finite shadow vertex {vertex:?}"
                );
                assert!(
                    vertex.x >= min_x
                        && vertex.x <= max_x
                        && vertex.y >= min_y
                        && vertex.y <= max_y,
                    "pitch {pitch_deg}°: shadow vertex {vertex:?} escaped the projected bbox ({min_x}..{max_x}, {min_y}..{max_y})"
                );
            }
        }
    }

    #[test]
    fn degenerate_polygon_after_dedup_emits_no_shape() {
        let color = Rgba::rgb(200, 30, 30);
        assert!(polygon_shape(&[], color).is_none());
        assert!(polygon_shape(&[pos2(10.0, 10.0); 2], color).is_none());
        assert!(
            polygon_shape(&[pos2(10.0, 10.0); 3], color).is_none(),
            "a polygon made only of repeated corners draws nothing"
        );
        assert!(
            polygon_shape(
                &[pos2(10.0, 10.0), pos2(20.0, 20.0), pos2(10.0001, 10.0)],
                color
            )
            .is_none(),
            "near-coincident corners count as duplicates"
        );
    }

    #[test]
    fn concave_polygon_is_triangulated_into_correct_triangles() {
        let points = concave_points();
        assert!(!is_convex(&points), "the test shape must be concave");
        let triangles = ear_clip(&points);
        assert_eq!(
            triangles.len(),
            points.len() - 2,
            "a simple n-gon splits into n-2 triangles"
        );
        let area: f32 = triangles
            .iter()
            .map(|t| cross3(t[0], t[1], t[2]).abs() * 0.5)
            .sum();
        let expected = signed_area(&points).abs();
        assert!(expected > 0.0, "the test shape must have an area");
        let error = (area - expected).abs() / expected;
        assert!(error <= 0.01, "triangles cover {area} of {expected}");
        assert!(
            matches!(
                polygon_shape(&points, Rgba::rgb(200, 30, 30)),
                Some(egui::Shape::Mesh(_))
            ),
            "concave polygons must be drawn as a mesh"
        );
    }

    #[test]
    fn degenerate_polygon_keeps_base_color() {
        let base = Rgba::rgb(120, 30, 200);
        // Coincident corners: zero area, no normal.
        let world = vec![Vec3::new(1.0, 2.0, 3.0); 5];
        assert!(face_normal(&world).is_none(), "the polygon is degenerate");
        let color = polygon_color(&world, base, Vec3::new(0.0, 0.0, 10.0), false);
        assert_eq!(color, base, "a degenerate polygon keeps its base color");
    }

    #[test]
    fn lit_polygon_color_differs_from_base() {
        let base = Rgba::rgb(120, 30, 200);
        let color = polygon_color(&flat_world(), base, Vec3::new(0.0, 0.0, 10.0), false);
        assert_ne!(color, base, "a lit polygon must differ from its base color");
    }

    #[test]
    fn unlit_polygon_keeps_base_color() {
        let base = Rgba::rgb(30, 200, 90);
        let color = polygon_color(&flat_world(), base, Vec3::new(0.0, 0.0, 10.0), true);
        assert_eq!(color, base, "an unlit polygon keeps its base color");

        // Unlit polygons travel through the same collection path.
        let camera = Camera3D::default();
        let scene = Scene3D {
            polygons: vec![sci_core::Polygon {
                corners: flat_world(),
                color: base,
            }],
            unlit_polygons: vec![sci_core::Polygon {
                corners: flat_world(),
                color: base,
            }],
            ..Scene3D::default()
        };
        let items = collect_items(&scene, &camera, viewport());
        assert_eq!(items.len(), 2, "the unlit polygon is collected too");
    }

    fn sphere_scene(spheres: &[(Vec3, f32, Rgba)]) -> Scene3D {
        Scene3D {
            spheres: spheres
                .iter()
                .map(|&(center, radius, color)| Sphere {
                    center,
                    radius,
                    color,
                })
                .collect(),
            ..Scene3D::default()
        }
    }

    fn sphere_from_item(item: &Item) -> (SphereDraw, f32) {
        let ItemKind::Sphere {
            radius,
            color,
            world_center,
            world_radius,
        } = item.kind
        else {
            panic!("expected a sphere item");
        };
        (
            SphereDraw {
                screen_center: item.a,
                radius_px: radius,
                world_center,
                world_radius,
                color,
            },
            radius,
        )
    }

    fn rendered_shapes(scene: &Scene3D, camera: &Camera3D) -> Vec<egui::Shape> {
        let mut shapes = all_rendered_shapes(scene, camera);
        // `draw_scene` paints the radial gradient background mesh first; the
        // tests below count only scene primitives and their own meshes.
        if shapes.first().is_some_and(|shape| {
            matches!(shape, egui::Shape::Mesh(mesh)
                if mesh.vertices.len() == BACKGROUND_FAN_TRIANGLES + 1
                    && mesh.indices.len() == BACKGROUND_FAN_TRIANGLES * 3)
        }) {
            let _ = shapes.remove(0);
        }
        shapes
    }

    #[test]
    fn small_spheres_use_analytic_path() {
        assert_eq!(sphere_render_mode(4.0), SphereMode::Analytic);
        assert_eq!(sphere_render_mode(SMALL_SPHERE_PX), SphereMode::Analytic);
        assert_eq!(
            sphere_render_mode(SMALL_SPHERE_PX + 0.1),
            SphereMode::Mesh { lon: 12, lat: 8 }
        );

        let camera = Camera3D::default();
        // World radius 1 projects to ~6.2 px at the default camera distance.
        let scene = sphere_scene(&[(camera.target, 1.0, Rgba::rgb(30, 90, 220))]);
        let items = collect_items(&scene, &camera, viewport());
        assert_eq!(items.len(), 1);
        let (sphere, radius) = sphere_from_item(&items[0]);
        assert!(
            radius <= SMALL_SPHERE_PX,
            "projected radius {radius} must be small"
        );
        let mode = sphere_render_mode(radius);
        assert_eq!(mode, SphereMode::Analytic);

        let shapes = sphere_shapes(&sphere, &camera, viewport(), mode);
        assert!(!shapes.is_empty());
        assert!(
            shapes.iter().all(|s| !matches!(s, egui::Shape::Mesh(_))),
            "the analytic path must not emit a mesh"
        );
        assert!(shapes.iter().any(|s| matches!(s, egui::Shape::Circle(_))));

        // The lit circle uses `shade(base, light direction, view)`.
        let (eye, _, _, _) = camera.basis();
        let view = (eye - sphere.world_center).normalized_or(Vec3::new(0.0, 0.0, 1.0));
        let expected_lit = to_color32(shade(sphere.color, LIGHT_DIR, view));
        assert!(
            shapes.iter().any(|s| matches!(
                s,
                egui::Shape::Circle(circle)
                    if circle.stroke.is_empty() && circle.fill == expected_lit
            )),
            "the lit circle must carry the shaded colour"
        );

        let shapes = rendered_shapes(&scene, &camera);
        assert!(
            shapes.iter().all(|s| !matches!(s, egui::Shape::Mesh(_))),
            "a small sphere must not draw a mesh"
        );
    }

    #[test]
    fn large_spheres_use_mesh_path() {
        assert_eq!(
            sphere_render_mode(SMALL_SPHERE_PX + 0.1),
            SphereMode::Mesh { lon: 12, lat: 8 }
        );
        assert_eq!(
            sphere_render_mode(DETAIL_SPHERE_PX),
            SphereMode::Mesh { lon: 12, lat: 8 }
        );
        assert_eq!(
            sphere_render_mode(DETAIL_SPHERE_PX + 0.1),
            SphereMode::Mesh { lon: 24, lat: 16 }
        );

        let camera = Camera3D::default();
        // World radius 3 projects to ~18.7 px at the default camera distance.
        let scene = sphere_scene(&[(camera.target, 3.0, Rgba::rgb(200, 40, 40))]);
        let items = collect_items(&scene, &camera, viewport());
        assert_eq!(items.len(), 1);
        let (sphere, radius) = sphere_from_item(&items[0]);
        assert!(
            radius > SMALL_SPHERE_PX && radius <= DETAIL_SPHERE_PX,
            "projected radius {radius} must be in the coarse mesh band"
        );
        let mode = sphere_render_mode(radius);
        assert_eq!(mode, SphereMode::Mesh { lon: 12, lat: 8 });

        let shapes = sphere_shapes(&sphere, &camera, viewport(), mode);
        assert_eq!(shapes.len(), 1);
        let egui::Shape::Mesh(mesh) = &shapes[0] else {
            panic!("a large sphere must use the mesh path");
        };
        // 12 × 8 segments -> 13 × 9 vertices and 12 × 8 × 2 triangles.
        assert_eq!(mesh.vertices.len(), 13 * 9);
        assert_eq!(mesh.indices.len(), 12 * 8 * 2 * 3);

        // Each large sphere is its own mesh: no cross-sphere batching.
        let scene = sphere_scene(&[
            (
                camera.target + Vec3::new(6.0, 0.0, 0.0),
                3.0,
                Rgba::rgb(200, 40, 40),
            ),
            (
                camera.target - Vec3::new(6.0, 0.0, 0.0),
                3.0,
                Rgba::rgb(40, 200, 40),
            ),
        ]);
        let shapes = rendered_shapes(&scene, &camera);
        let meshes = shapes
            .iter()
            .filter(|s| matches!(s, egui::Shape::Mesh(_)))
            .count();
        assert_eq!(meshes, 2, "each large sphere must be its own mesh");
    }

    #[test]
    fn very_large_spheres_use_fine_mesh() {
        assert_eq!(
            sphere_render_mode(FINE_SPHERE_PX),
            SphereMode::Mesh { lon: 24, lat: 16 }
        );
        assert_eq!(
            sphere_render_mode(FINE_SPHERE_PX + 0.1),
            SphereMode::Mesh { lon: 36, lat: 24 }
        );

        let camera = Camera3D::default();
        // World radius 16 projects to > 90 px at the default camera distance.
        let scene = sphere_scene(&[(camera.target, 16.0, Rgba::rgb(200, 40, 40))]);
        let items = collect_items(&scene, &camera, viewport());
        assert_eq!(items.len(), 1);
        let (sphere, radius) = sphere_from_item(&items[0]);
        assert!(
            radius > FINE_SPHERE_PX,
            "projected radius {radius} must be fine"
        );
        let mode = sphere_render_mode(radius);
        assert_eq!(mode, SphereMode::Mesh { lon: 36, lat: 24 });
        let shapes = sphere_shapes(&sphere, &camera, viewport(), mode);
        assert_eq!(shapes.len(), 1);
        let egui::Shape::Mesh(mesh) = &shapes[0] else {
            panic!("a very large sphere must use the mesh path");
        };
        assert_eq!(mesh.vertices.len(), 37 * 25);
        assert_eq!(mesh.indices.len(), 36 * 24 * 2 * 3);
    }

    #[test]
    fn transparent_sphere_draws_no_outline() {
        let camera = Camera3D::default();
        let scene = sphere_scene(&[(camera.target, 1.0, Rgba::with_alpha(40, 40, 40, 0))]);
        let items = collect_items(&scene, &camera, viewport());
        assert_eq!(items.len(), 1);
        let (sphere, _) = sphere_from_item(&items[0]);

        for mode in [SphereMode::Analytic, SphereMode::Mesh { lon: 12, lat: 8 }] {
            let shapes = sphere_shapes(&sphere, &camera, viewport(), mode);
            assert!(
                shapes.is_empty(),
                "a fully transparent sphere must emit no shapes ({mode:?})"
            );
            assert!(
                shapes.iter().all(|shape| match shape {
                    egui::Shape::Circle(circle) => circle.stroke.is_empty(),
                    _ => true,
                }),
                "a fully transparent sphere must not draw an outline ring"
            );
        }

        // An opaque sphere of the same size still gets its outline ring.
        let opaque = SphereDraw {
            color: Rgba::rgb(40, 40, 40),
            ..sphere
        };
        let shapes = sphere_shapes(&opaque, &camera, viewport(), SphereMode::Analytic);
        assert!(
            shapes.iter().any(|shape| matches!(
                shape,
                egui::Shape::Circle(circle) if !circle.stroke.is_empty()
            )),
            "an opaque sphere keeps its outline ring"
        );

        // The ring's alpha scales with the sphere's alpha.
        let subtle = SphereDraw {
            color: Rgba::with_alpha(40, 40, 40, 128),
            ..sphere
        };
        let shapes = sphere_shapes(&subtle, &camera, viewport(), SphereMode::Analytic);
        let ring_alpha = shapes.iter().find_map(|shape| match shape {
            egui::Shape::Circle(circle) if !circle.stroke.is_empty() => {
                Some(circle.stroke.color.a())
            }
            _ => None,
        });
        let Some(alpha) = ring_alpha else {
            panic!("a translucent sphere still gets a ring");
        };
        assert!(
            alpha > 0 && alpha < 90,
            "ring alpha {alpha} must be attenuated by the sphere alpha"
        );
    }

    #[test]
    fn sphere_highlight_offsets_with_camera() {
        let first = Camera3D::default();
        let second = Camera3D {
            yaw: first.yaw + 2.2,
            ..Camera3D::default()
        };
        let sphere = SphereDraw {
            screen_center: viewport().center(),
            radius_px: 10.0,
            world_center: first.target,
            world_radius: 1.6,
            color: Rgba::rgb(220, 80, 40),
        };
        let highlight_offset = |camera: &Camera3D| -> egui::Vec2 {
            let shapes = sphere_shapes(&sphere, camera, viewport(), SphereMode::Analytic);
            let mut filled: Vec<(f32, Pos2)> = shapes
                .iter()
                .filter_map(|shape| match shape {
                    egui::Shape::Circle(circle) if circle.stroke.is_empty() => {
                        Some((circle.radius, circle.center))
                    }
                    _ => None,
                })
                .collect();
            filled.sort_by(|a, b| b.0.total_cmp(&a.0));
            assert!(filled.len() >= 2, "expected a body circle and a lit circle");
            assert!(
                (filled[0].1 - sphere.screen_center).length() < 1e-4,
                "the largest circle is the sphere body"
            );
            filled[1].1 - filled[0].1
        };
        let a = highlight_offset(&first);
        let b = highlight_offset(&second);
        assert!(
            a.length() > 0.5,
            "the lit circle must be offset from the body"
        );
        // The key light is at upper-left in world space and `camera.project`
        // maps screen y downwards, so the default view's offset is (−x, −y).
        assert!(
            a.x < 0.0 && a.y < 0.0,
            "the default view must put the highlight at the upper-left (a={a:?})"
        );
        assert!(
            (a - b).length() > 0.5,
            "orbiting the camera must move the highlight (a={a:?}, b={b:?})"
        );
    }

    #[test]
    fn mesh_budget_falls_back_to_analytic() {
        // Small spheres never consume the mesh budget.
        let mut radii = vec![SMALL_SPHERE_PX; 50];
        radii.extend(vec![20.0; MESH_SPHERE_BUDGET]);
        let modes = sphere_modes_for_frame(&radii);
        assert_eq!(
            modes
                .iter()
                .filter(|m| matches!(m, SphereMode::Analytic))
                .count(),
            50
        );
        assert_eq!(
            modes
                .iter()
                .filter(|m| matches!(m, SphereMode::Mesh { .. }))
                .count(),
            MESH_SPHERE_BUDGET
        );

        // Over budget: the smallest mesh candidates fall back first.
        let mut radii = vec![13.0; 5];
        radii.extend(vec![30.0; MESH_SPHERE_BUDGET]);
        let modes = sphere_modes_for_frame(&radii);
        for (i, mode) in modes.iter().enumerate() {
            if i < 5 {
                assert_eq!(
                    *mode,
                    SphereMode::Analytic,
                    "the smallest sphere {i} must fall back to analytic"
                );
            } else {
                assert!(
                    matches!(mode, SphereMode::Mesh { .. }),
                    "the larger sphere {i} must keep its mesh"
                );
            }
        }
        assert_eq!(
            modes
                .iter()
                .filter(|m| matches!(m, SphereMode::Mesh { .. }))
                .count(),
            MESH_SPHERE_BUDGET
        );

        // End to end: 305 large spheres produce exactly the budget in meshes.
        let camera = Camera3D::default();
        let spheres: Vec<Sphere> = (0..(MESH_SPHERE_BUDGET + 5))
            .map(|i| Sphere {
                center: camera.target
                    + Vec3::new(
                        (i % 20) as f32 * 0.1 - 1.0,
                        (i / 20) as f32 * 0.1 - 0.8,
                        0.0,
                    ),
                radius: 3.0,
                color: Rgba::rgb(80, 160, 220),
            })
            .collect();
        let scene = Scene3D {
            spheres,
            ..Scene3D::default()
        };
        assert_eq!(
            collect_items(&scene, &camera, viewport()).len(),
            MESH_SPHERE_BUDGET + 5
        );
        let shapes = rendered_shapes(&scene, &camera);
        let meshes = shapes
            .iter()
            .filter(|s| matches!(s, egui::Shape::Mesh(_)))
            .count();
        assert_eq!(
            meshes, MESH_SPHERE_BUDGET,
            "the smallest spheres beyond the budget fall back to analytic"
        );
    }

    /// World-space position and outward normal of the grid vertex emitted at
    /// `vertex` (row-major over `cols`) by `mesh_sphere_shape`.
    fn mesh_grid_vertex(
        vertex: usize,
        cols: usize,
        lat: usize,
        sphere: &SphereDraw,
    ) -> (Vec3, Vec3) {
        let row = vertex / cols;
        let col = vertex % cols;
        let theta = std::f32::consts::PI * row as f32 / lat as f32;
        let (sin_theta, cos_theta) = theta.sin_cos();
        let phi = std::f32::consts::TAU * col as f32 / (cols - 1) as f32;
        let (sin_phi, cos_phi) = phi.sin_cos();
        let normal = Vec3::new(sin_theta * cos_phi, sin_theta * sin_phi, cos_theta);
        (sphere.world_center + normal * sphere.world_radius, normal)
    }

    /// Classifies every emitted triangle as front-facing (`Some(true)`),
    /// back-facing (`Some(false)`) or degenerate (`None`), using the outward
    /// geometric face normal oriented via the vertex normals (never the
    /// winding order).
    fn mesh_triangle_facing(
        mesh: &egui::Mesh,
        sphere: &SphereDraw,
        camera: &Camera3D,
        lon: usize,
        lat: usize,
    ) -> Vec<Option<bool>> {
        let (eye, _, _, _) = camera.basis();
        let cols = lon + 1;
        let (points, normals): (Vec<Vec3>, Vec<Vec3>) = (0..mesh.vertices.len())
            .map(|i| mesh_grid_vertex(i, cols, lat, sphere))
            .unzip();
        mesh.indices
            .as_chunks::<3>()
            .0
            .iter()
            .map(|tri| {
                let [a, b, c] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
                let (pa, pb, pc) = (points[a], points[b], points[c]);
                let raw = (pb - pa).cross(pc - pa);
                let len = raw.length();
                if !len.is_finite() || len < 1e-9 {
                    return None;
                }
                let mut normal = raw * (1.0 / len);
                if normal.dot(normals[a] + normals[b] + normals[c]) < 0.0 {
                    normal = -normal;
                }
                let centroid = (pa + pb + pc) * (1.0 / 3.0);
                let view = (eye - centroid).normalized_or(Vec3::new(0.0, 0.0, 1.0));
                Some(normal.dot(view) > 0.0)
            })
            .collect()
    }

    #[test]
    fn mesh_sphere_front_faces_are_painted_last() {
        // epaint neither culls nor depth-tests mesh triangles, and both
        // hemispheres of the UV sphere project onto the whole disk. Whether the
        // camera sits above (default pitch 0.22) or below the sphere, the
        // visible front surface must be the last thing covering every pixel.
        let cameras = [
            Camera3D::default(),
            Camera3D {
                pitch: -0.3,
                ..Camera3D::default()
            },
        ];
        for camera in &cameras {
            let items = collect_items(
                &sphere_scene(&[(camera.target, 3.0, Rgba::rgb(200, 40, 40))]),
                camera,
                viewport(),
            );
            assert_eq!(items.len(), 1);
            let (sphere, _) = sphere_from_item(&items[0]);
            let shapes = sphere_shapes(
                &sphere,
                camera,
                viewport(),
                SphereMode::Mesh { lon: 12, lat: 8 },
            );
            assert_eq!(shapes.len(), 1);
            let egui::Shape::Mesh(mesh) = &shapes[0] else {
                panic!("a large sphere must use the mesh path");
            };
            assert_eq!(mesh.vertices.len(), 13 * 9);
            let facing = mesh_triangle_facing(mesh, &sphere, camera, 12, 8);
            assert_eq!(facing.len(), 12 * 8 * 2);

            // Painter order: no back-facing triangle is emitted after a
            // front-facing one.
            let mut seen_front = false;
            for (index, face) in facing.iter().enumerate() {
                match face {
                    Some(true) => seen_front = true,
                    Some(false) => assert!(
                        !seen_front,
                        "back-facing triangle {index} is drawn after a front-facing one"
                    ),
                    None => {}
                }
            }
            assert!(facing.contains(&Some(true)));
            assert!(facing.contains(&Some(false)));

            // Sampled rasterisation: at every sample pixel inside the disk the
            // last triangle covering it must be front-facing.
            let triangle_screen_area = |tri: &[u32; 3]| {
                let a = mesh.vertices[tri[0] as usize].pos;
                let b = mesh.vertices[tri[1] as usize].pos;
                let c = mesh.vertices[tri[2] as usize].pos;
                cross3(a, b, c).abs() * 0.5
            };
            let triangles: Vec<(&[u32; 3], Option<bool>)> = mesh
                .indices
                .as_chunks::<3>()
                .0
                .iter()
                .zip(facing.iter().copied())
                .filter(|&(tri, _)| triangle_screen_area(tri) > 1e-6)
                .collect();
            let reach = sphere.radius_px * 0.66;
            let samples = 11;
            let mut covered = 0;
            for iy in 0..samples {
                for ix in 0..samples {
                    let offset = vec2(
                        (ix as f32 + 0.5) / samples as f32 * 2.0 - 1.0,
                        (iy as f32 + 0.5) / samples as f32 * 2.0 - 1.0,
                    ) * reach;
                    let sample = sphere.screen_center + offset;
                    let last = triangles.iter().rev().find(|&&(tri, _)| {
                        let a = mesh.vertices[tri[0] as usize].pos;
                        let b = mesh.vertices[tri[1] as usize].pos;
                        let c = mesh.vertices[tri[2] as usize].pos;
                        point_in_triangle(sample, a, b, c)
                    });
                    if let Some((tri, face)) = last {
                        covered += 1;
                        assert_eq!(
                            *face,
                            Some(true),
                            "sample {sample:?} is last covered by non-front triangle {tri:?}"
                        );
                    }
                }
            }
            assert_eq!(
                covered,
                samples * samples,
                "every interior sample pixel must be covered"
            );
        }
    }

    #[test]
    fn transparent_spheres_do_not_consume_mesh_budget() {
        let camera = Camera3D::default();
        let (_, _, _, forward) = camera.basis();
        let mut spheres: Vec<Sphere> = (0..MESH_SPHERE_BUDGET)
            .map(|i| Sphere {
                center: camera.target
                    + Vec3::new(
                        (i % 20) as f32 * 0.1 - 1.0,
                        (i / 20) as f32 * 0.1 - 0.8,
                        0.0,
                    ),
                radius: 3.0,
                color: Rgba::rgb(80, 160, 220),
            })
            .collect();
        // Large alpha-0 spheres are farther away (collected first) and would
        // otherwise take mesh slots without drawing anything.
        for i in 0..5 {
            spheres.push(Sphere {
                center: camera.target + forward * 10.0 + Vec3::new(i as f32 * 0.5, 0.0, 0.0),
                radius: 8.0,
                color: Rgba::with_alpha(40, 40, 40, 0),
            });
        }
        let scene = Scene3D {
            spheres,
            ..Scene3D::default()
        };
        assert_eq!(
            collect_items(&scene, &camera, viewport()).len(),
            MESH_SPHERE_BUDGET + 5
        );
        let shapes = rendered_shapes(&scene, &camera);
        let meshes = shapes
            .iter()
            .filter(|s| matches!(s, egui::Shape::Mesh(_)))
            .count();
        assert_eq!(
            meshes, MESH_SPHERE_BUDGET,
            "alpha-0 spheres must not consume mesh budget slots"
        );
        assert!(
            shapes.iter().all(|s| !matches!(s, egui::Shape::Circle(_))),
            "no opaque sphere may be pushed down to the analytic path"
        );
    }

    #[test]
    fn mesh_sphere_keeps_painter_order_with_polygons() {
        let camera = Camera3D::default();
        let (_, right, up, forward) = camera.basis();
        let quad = |center: Vec3, color: Rgba| sci_core::Polygon {
            corners: vec![
                center - right * 2.0 - up * 2.0,
                center + right * 2.0 - up * 2.0,
                center + right * 2.0 + up * 2.0,
                center - right * 2.0 + up * 2.0,
            ],
            color,
        };
        let scene = Scene3D {
            polygons: vec![
                quad(camera.target + forward * 10.0, Rgba::rgb(200, 10, 10)),
                quad(camera.target - forward * 10.0, Rgba::rgb(10, 10, 200)),
            ],
            spheres: vec![Sphere {
                center: camera.target,
                radius: 3.0,
                color: Rgba::rgb(30, 200, 60),
            }],
            ..Scene3D::default()
        };
        let shapes = rendered_shapes(&scene, &camera);
        let drawn: Vec<&egui::Shape> = shapes
            .iter()
            .filter(|s| matches!(s, egui::Shape::Mesh(_) | egui::Shape::Path(_)))
            .collect();
        assert_eq!(drawn.len(), 3, "two polygons and one mesh sphere");
        assert!(
            matches!(drawn[0], egui::Shape::Path(_)),
            "the far polygon is drawn first"
        );
        assert!(
            matches!(drawn[1], egui::Shape::Mesh(_)),
            "the mesh sphere stays between the polygons"
        );
        assert!(
            matches!(drawn[2], egui::Shape::Path(_)),
            "the near polygon is drawn last"
        );
        let fill = |shape: &egui::Shape| match shape {
            egui::Shape::Path(path) => path.fill,
            _ => panic!("expected a polygon path"),
        };
        assert!(
            fill(drawn[0]).r() > fill(drawn[0]).b(),
            "the far polygon is the red one"
        );
        assert!(
            fill(drawn[2]).b() > fill(drawn[2]).r(),
            "the near polygon is the blue one"
        );
    }

    /// Renders `scene` with its background and returns every shape in draw order.
    fn all_rendered_shapes(scene: &Scene3D, camera: &Camera3D) -> Vec<egui::Shape> {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            draw_scene(ui.painter(), viewport(), scene, camera);
        });
        output.textures_delta.clear();
        output
            .shapes
            .into_iter()
            .map(|clipped| clipped.shape)
            .collect()
    }

    /// Index of the first translucent black shadow polygon in `shapes`.
    fn shadow_shape_index(shapes: &[egui::Shape]) -> Option<usize> {
        shapes.iter().position(|shape| {
            matches!(shape, egui::Shape::Path(path)
                if path.fill.a() > 0
                    && path.fill.r() == 0
                    && path.fill.g() == 0
                    && path.fill.b() == 0)
        })
    }

    fn luma(color: Color32) -> u32 {
        2126 * u32::from(color.r()) + 7152 * u32::from(color.g()) + 722 * u32::from(color.b())
    }

    #[test]
    fn background_is_drawn_as_a_gradient_fan() {
        let rect = viewport();
        let shapes = all_rendered_shapes(&Scene3D::default(), &Camera3D::default());
        let Some(egui::Shape::Mesh(mesh)) = shapes.first() else {
            panic!("the background must be the first shape and a mesh");
        };
        assert_eq!(
            mesh.indices.len(),
            BACKGROUND_FAN_TRIANGLES * 3,
            "the background fan must contain {BACKGROUND_FAN_TRIANGLES} triangles"
        );
        assert_eq!(mesh.vertices.len(), BACKGROUND_FAN_TRIANGLES + 1);
        for triangle in mesh.indices.as_chunks::<3>().0 {
            assert!(
                triangle.contains(&0),
                "every fan triangle must touch the shared centre vertex"
            );
        }
        let center = &mesh.vertices[0];
        assert_eq!(center.pos, rect.center());
        assert_eq!(center.color, CANVAS_BG_CENTER);
        assert!(
            mesh.vertices.iter().all(|vertex| vertex.color.a() == 255),
            "background mesh colours are opaque and need no premultiplication"
        );
        assert!(
            mesh.vertices[1..]
                .iter()
                .all(|vertex| vertex.color == CANVAS_BG_EDGE),
            "rim vertices use the darker edge colour"
        );
        assert!(
            luma(center.color) > luma(CANVAS_BG_EDGE),
            "the centre vertex must be brighter than the rim"
        );
        // The fan must cover the whole canvas, corners included.
        for corner in [
            rect.left_top(),
            rect.right_top(),
            rect.right_bottom(),
            rect.left_bottom(),
            rect.center(),
        ] {
            let covered = mesh.indices.as_chunks::<3>().0.iter().any(|triangle| {
                let [a, b, c] = [
                    triangle[0] as usize,
                    triangle[1] as usize,
                    triangle[2] as usize,
                ];
                point_in_triangle(
                    corner,
                    mesh.vertices[a].pos,
                    mesh.vertices[b].pos,
                    mesh.vertices[c].pos,
                )
            });
            assert!(covered, "the background fan must cover {corner:?}");
        }
    }

    #[test]
    fn shadows_are_drawn_before_primitives() {
        let camera = Camera3D::default();
        let scene = Scene3D {
            spheres: vec![Sphere {
                center: Vec3::new(0.0, 0.0, 2.0),
                radius: 1.0,
                color: Rgba::rgb(200, 60, 40),
            }],
            shadows: vec![Shadow {
                center: Vec3::new(0.0, 0.0, 0.0),
                radius_x: 6.0,
                radius_y: 4.0,
                alpha: SHADOW_ALPHA,
            }],
            ..Scene3D::default()
        };
        let shapes = all_rendered_shapes(&scene, &camera);
        assert!(
            matches!(
                shapes.first(),
                Some(egui::Shape::Mesh(mesh))
                    if mesh.indices.len() == BACKGROUND_FAN_TRIANGLES * 3
            ),
            "the gradient background is painted first"
        );
        let shadow_index = shadow_shape_index(&shapes)
            .expect("the shadow must be drawn as a translucent black polygon");
        let primitive_index = shapes
            .iter()
            .position(|shape| matches!(shape, egui::Shape::Circle(_)))
            .expect("the analytic sphere must be drawn");
        assert_eq!(
            shadow_index, 1,
            "the shadow sits right above the background, before every primitive"
        );
        assert!(
            shadow_index < primitive_index,
            "shadow index {shadow_index} must precede primitive index {primitive_index}"
        );
        let egui::Shape::Path(shadow) = &shapes[shadow_index] else {
            panic!("the shadow is a polygon path");
        };
        assert_eq!(shadow.points.len(), SHADOW_SIDES);
        assert_eq!(shadow.fill.a(), SHADOW_ALPHA);
    }

    #[test]
    fn shadow_scales_and_fades_with_height() {
        let base = Shadow {
            center: Vec3::new(0.0, 0.0, 0.0),
            radius_x: 4.0,
            radius_y: 2.0,
            alpha: SHADOW_ALPHA,
        };
        let mut previous_rx = f32::INFINITY;
        let mut previous_ry = f32::INFINITY;
        let mut previous_alpha = u8::MAX;
        for height in [0.0_f32, 2.0, 8.0] {
            let shadow = Shadow {
                center: Vec3::new(base.center.x, base.center.y, height),
                ..base
            };
            let (points, alpha) = shadow_ellipse(&shadow).expect("a finite shadow is projectable");
            let radius_x = points
                .iter()
                .map(|p| (p.x - shadow.center.x).abs())
                .fold(0.0_f32, f32::max);
            let radius_y = points
                .iter()
                .map(|p| (p.y - shadow.center.y).abs())
                .fold(0.0_f32, f32::max);
            if height == 0.0 {
                assert!((radius_x - base.radius_x).abs() < 1e-4);
                assert!((radius_y - base.radius_y).abs() < 1e-4);
                assert_eq!(alpha, SHADOW_ALPHA, "ground level keeps full opacity");
            }
            assert!(
                radius_x < previous_rx && radius_y < previous_ry,
                "height {height}: shadow radii ({radius_x}, {radius_y}) must shrink"
            );
            assert!(
                alpha < previous_alpha,
                "height {height}: shadow alpha {alpha} must fade below {previous_alpha}"
            );
            previous_rx = radius_x;
            previous_ry = radius_y;
            previous_alpha = alpha;
        }

        // The drawn polygon follows the same radius and alpha falloff.
        let camera = Camera3D::default();
        let shadow_path = |height: f32| -> egui::epaint::PathShape {
            let scene = Scene3D {
                shadows: vec![Shadow {
                    center: Vec3::new(0.0, 0.0, height),
                    ..base
                }],
                ..Scene3D::default()
            };
            let shapes = all_rendered_shapes(&scene, &camera);
            let index = shadow_shape_index(&shapes).expect("shadow path");
            let egui::Shape::Path(path) = &shapes[index] else {
                panic!("the shadow is a polygon path");
            };
            path.clone()
        };
        let bounds = |path: &egui::epaint::PathShape| -> (f32, f32) {
            let (mut min_x, mut max_x) = (f32::INFINITY, f32::NEG_INFINITY);
            let (mut min_y, mut max_y) = (f32::INFINITY, f32::NEG_INFINITY);
            for point in &path.points {
                min_x = min_x.min(point.x);
                max_x = max_x.max(point.x);
                min_y = min_y.min(point.y);
                max_y = max_y.max(point.y);
            }
            (max_x - min_x, max_y - min_y)
        };
        let low = shadow_path(0.0);
        let high = shadow_path(8.0);
        let (low_w, low_h) = bounds(&low);
        let (high_w, high_h) = bounds(&high);
        assert!(
            high_w < low_w && high_h < low_h,
            "the high shadow ({high_w}×{high_h}) must project smaller than the low one ({low_w}×{low_h})"
        );
        assert!(
            high.fill.a() < low.fill.a(),
            "the high shadow must be fainter ({} vs {})",
            high.fill.a(),
            low.fill.a()
        );
    }

    #[test]
    fn shadow_projects_to_a_flat_ellipse() {
        let shadow = Shadow {
            center: Vec3::new(1.0, -2.0, 3.0),
            radius_x: 4.0,
            radius_y: 2.0,
            alpha: SHADOW_ALPHA,
        };
        let (points, alpha) = shadow_ellipse(&shadow).expect("a finite shadow is projectable");
        assert_eq!(points.len(), SHADOW_SIDES);
        assert!(
            points.iter().all(|p| p.z.abs() <= 1e-6),
            "every shadow vertex must lie on the XY ground plane (z = 0)"
        );
        let count = points.len() as f32;
        let mean_x = points.iter().map(|p| p.x).sum::<f32>() / count;
        let mean_y = points.iter().map(|p| p.y).sum::<f32>() / count;
        assert!((mean_x - shadow.center.x).abs() < 1e-4);
        assert!((mean_y - shadow.center.y).abs() < 1e-4);
        let max_x = points
            .iter()
            .map(|p| (p.x - shadow.center.x).abs())
            .fold(0.0_f32, f32::max);
        let max_y = points
            .iter()
            .map(|p| (p.y - shadow.center.y).abs())
            .fold(0.0_f32, f32::max);
        assert!(max_x > 0.0 && max_y > 0.0 && alpha > 0);
        assert!(max_x < shadow.radius_x, "height shrinks the shadow");
        assert!(
            (max_x / max_y - shadow.radius_x / shadow.radius_y).abs() < 1e-3,
            "the ellipse keeps the radius_x:radius_y aspect ratio"
        );
        for p in &points {
            let x = (p.x - shadow.center.x) / max_x;
            let y = (p.y - shadow.center.y) / max_y;
            assert!(
                (x * x + y * y - 1.0).abs() < 1e-3,
                "vertex {p:?} must lie on the ellipse"
            );
        }
        // Degenerate shadows are skipped instead of producing NaN geometry.
        let broken = Shadow {
            center: Vec3::new(f32::NAN, 0.0, 0.0),
            ..shadow
        };
        assert!(shadow_ellipse(&broken).is_none());
        let flat = Shadow {
            radius_x: 0.0,
            ..shadow
        };
        assert!(shadow_ellipse(&flat).is_none());
    }
}
