//! Solid geometry for the shape-net simulation: hinge-tree models for
//! polyhedra (cube, tetrahedron, octahedron, square pyramid) and parametric
//! roll-out models for the cylinder and cone.
//!
//! Every polyhedron face stores its fully folded 3D vertices; the flat net
//! layout and the hinge fold angle are derived once at construction. Folding
//! by amount `s` (0 = flat net, 1 = solid) rotates each face about its hinge
//! edge (in the flat frame) and then applies its ancestors' rotations, which
//! reproduces a rigid simultaneous fold exactly.

use sci_core::{Rgba, Vec3};

/// The six solids the simulation can unfold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SolidKind {
    /// 立方体 (cube)
    Cube,
    /// 正四面体 (regular tetrahedron)
    Tetrahedron,
    /// 正八面体 (regular octahedron)
    Octahedron,
    /// 四棱锥 (square pyramid)
    Pyramid,
    /// 圆柱 (cylinder)
    Cylinder,
    /// 圆锥 (cone)
    Cone,
    /// 球体 (sphere)
    Sphere,
}

pub const ALL_KINDS: [SolidKind; 7] = [
    SolidKind::Cube,
    SolidKind::Tetrahedron,
    SolidKind::Octahedron,
    SolidKind::Pyramid,
    SolidKind::Cylinder,
    SolidKind::Cone,
    SolidKind::Sphere,
];

impl SolidKind {
    /// Action-button id for this solid.
    pub fn id(self) -> &'static str {
        match self {
            SolidKind::Cube => "cube",
            SolidKind::Tetrahedron => "tetrahedron",
            SolidKind::Octahedron => "octahedron",
            SolidKind::Pyramid => "pyramid",
            SolidKind::Cylinder => "cylinder",
            SolidKind::Cone => "cone",
            SolidKind::Sphere => "sphere",
        }
    }

    /// Display name shown in readouts and action buttons.
    pub fn name(self) -> &'static str {
        match self {
            SolidKind::Cube => "立方体 (cube)",
            SolidKind::Tetrahedron => "正四面体 (tetrahedron)",
            SolidKind::Octahedron => "正八面体 (octahedron)",
            SolidKind::Pyramid => "四棱锥 (pyramid)",
            SolidKind::Cylinder => "圆柱 (cylinder)",
            SolidKind::Cone => "圆锥 (cone)",
            SolidKind::Sphere => "球体 (sphere)",
        }
    }

    /// What the surface is made of, for the readout card.
    pub fn face_facts(self) -> &'static str {
        match self {
            SolidKind::Cube => "6 个全等正方形 (6 congruent squares)",
            SolidKind::Tetrahedron => "4 个全等正三角形 (4 congruent equilateral triangles)",
            SolidKind::Octahedron => "8 个全等正三角形 (8 congruent equilateral triangles)",
            SolidKind::Pyramid => {
                "1 个正方形底面 + 4 个等腰三角形 (1 square + 4 isosceles triangles)"
            }
            SolidKind::Cylinder => "2 个圆 + 1 个侧面 (2 circles + 1 rolled side)",
            SolidKind::Cone => "1 个圆 + 1 个扇形侧面 (1 circle + 1 sector)",
            SolidKind::Sphere => {
                "1 个球面：无法精确摊平 (1 curved surface — cannot be flattened exactly)"
            }
        }
    }

    /// (faces, edges, vertices) of the folded solid.
    pub fn counts(self) -> (usize, usize, usize) {
        match self {
            SolidKind::Cube => (6, 12, 8),
            SolidKind::Tetrahedron => (4, 6, 4),
            SolidKind::Octahedron => (8, 12, 6),
            SolidKind::Pyramid => (5, 8, 5),
            SolidKind::Cylinder => (3, 2, 0),
            SolidKind::Cone => (2, 1, 1),
            SolidKind::Sphere => (1, 0, 0),
        }
    }
}

/// One face of a polyhedron net.
///
/// Convention: for a child face, `folded[0] == parent.folded[hinge[0]]` and
/// `folded[1] == parent.folded[hinge[1]]` — the hinge edge comes first.
pub struct FaceDef {
    /// Vertex positions when fully folded (the 3D solid).
    pub folded: Vec<Vec3>,
    /// Indices into the parent face's `folded` list (None for the root face).
    pub hinge: [usize; 2],
    /// Parent face index; parents must be listed before children.
    pub parent: Option<usize>,
    /// Fill color of the face.
    pub color: Rgba,
}

/// Rotation about an arbitrary axis through `origin` (Rodrigues).
pub fn rotate_about(p: Vec3, origin: Vec3, axis: Vec3, angle: f32) -> Vec3 {
    let rel = p - origin;
    let axis = axis.normalized_or(Vec3::new(0.0, 0.0, 1.0));
    let c = angle.cos();
    let s = angle.sin();
    origin + rel * c + axis.cross(rel) * s + axis * (axis.dot(rel) * (1.0 - c))
}

/// Rotates/translates the solid so the given triangle lies in the z = 0 plane
/// (centroid at the origin), with the vertex `outside` on the positive side.
pub fn orient_face_to_floor(pts: &mut [Vec3], face: [usize; 3], outside: usize) {
    let (a, b, c) = (pts[face[0]], pts[face[1]], pts[face[2]]);
    let mut n = (b - a).cross(c - a);
    let centroid = (a + b + c) * (1.0 / 3.0);
    if n.dot(pts[outside] - centroid) < 0.0 {
        n = -n;
    }
    let up = Vec3::new(0.0, 0.0, 1.0);
    let n_unit = n.normalized_or(up);
    let axis = n_unit.cross(up);
    let angle = n_unit.dot(up).clamp(-1.0, 1.0).acos();
    for p in pts.iter_mut() {
        *p = rotate_about(*p, Vec3::ZERO, axis, angle);
    }
    // Recompute the face centroid after rotation, then shift it to the origin.
    let (a, b, c) = (pts[face[0]], pts[face[1]], pts[face[2]]);
    let centroid = (a + b + c) * (1.0 / 3.0);
    for p in pts.iter_mut() {
        *p = *p - centroid;
    }
}

/// A polyhedron net: face list plus the derived flat layout, hinge axes and
/// fold angles needed to animate a rigid fold/unfold.
pub struct PolyNet {
    /// Face definitions (folded vertices, hinge, parent, color).
    pub faces: Vec<FaceDef>,
    /// Derived flat layout per face (z = 0 plane).
    flat: Vec<Vec<Vec3>>,
    /// Hinge origin/axis in the flat frame and the total fold angle per face.
    origins: Vec<Vec3>,
    axes: Vec<Vec3>,
    angles: Vec<f32>,
    /// Ancestor chain per face, parent first.
    ancestors: Vec<Vec<usize>>,
}

impl PolyNet {
    /// Builds the net from face definitions (parents before children).
    pub fn new(faces: Vec<FaceDef>) -> Self {
        let mut flat: Vec<Vec<Vec3>> = Vec::with_capacity(faces.len());
        let mut origins = Vec::with_capacity(faces.len());
        let mut axes = Vec::with_capacity(faces.len());
        let mut angles = Vec::with_capacity(faces.len());
        let mut ancestors = Vec::with_capacity(faces.len());
        for face in faces.iter() {
            match face.parent {
                None => {
                    // Root face: the net plane passes through it unchanged.
                    flat.push(face.folded.clone());
                    origins.push(face.folded[0]);
                    axes.push(Vec3::new(0.0, 0.0, 1.0));
                    angles.push(0.0);
                    ancestors.push(Vec::new());
                }
                Some(parent) => {
                    // The child's hinge indices address the parent's vertex list.
                    let hinge_f = [flat[parent][face.hinge[0]], flat[parent][face.hinge[1]]];
                    flat.push(layout_child(&hinge_f, &face.folded, &flat[parent]));
                    let t = (hinge_f[1] - hinge_f[0]).normalized_or(Vec3::new(1.0, 0.0, 0.0));
                    origins.push(hinge_f[0]);
                    axes.push(t);
                    let mut chain: Vec<usize> = ancestors[parent].clone();
                    chain.push(parent);
                    ancestors.push(chain);
                    angles.push(0.0); // filled below, after ancestors are known
                }
            }
        }
        // Fold angles: top-down, each face maps its flat layout onto its
        // folded layout given the ancestors' full rotations.
        for i in 0..faces.len() {
            if faces[i].parent.is_none() {
                continue;
            }
            // Undo the ancestors' full rotations (root-most first, i.e. the
            // reverse of how face_world applies them) to obtain where the
            // folded vertices must land right after the face's own rotation:
            // R_self(flat) = A^-1(folded).
            let mut needed = faces[i].folded.clone();
            for &anc in &ancestors[i] {
                for p in needed.iter_mut() {
                    *p = rotate_about(*p, origins[anc], axes[anc], -angles[anc]);
                }
            }
            let origin = origins[i];
            let axis = axes[i];
            let u = flat[i][2] - origin;
            let w = needed[2] - origin;
            let u_p = u - axis * u.dot(axis);
            let w_p = w - axis * w.dot(axis);
            angles[i] = axis.dot(u_p.cross(w_p)).atan2(u_p.dot(w_p));
        }
        Self {
            faces,
            flat,
            origins,
            axes,
            angles,
            ancestors,
        }
    }

    /// Face vertex positions at fold amount `s` (0 = flat net, 1 = solid).
    pub fn face_world(&self, i: usize, s: f32) -> Vec<Vec3> {
        let mut pts = self.flat[i].clone();
        let (origin, axis, angle) = (self.origins[i], self.axes[i], self.angles[i] * s);
        for p in pts.iter_mut() {
            *p = rotate_about(*p, origin, axis, angle);
        }
        // Then the ancestors' rotations: parent first, root-most last.
        for &anc in self.ancestors[i].iter().rev() {
            let (o, ax, ang) = (self.origins[anc], self.axes[anc], self.angles[anc] * s);
            for p in pts.iter_mut() {
                *p = rotate_about(*p, o, ax, ang);
            }
        }
        pts
    }
}

/// Places a child face flat next to its parent: hinge vertices stay on the
/// hinge line, every other vertex keeps its (along-hinge, distance) face
/// coordinates and is laid out pointing away from the parent's centroid.
fn layout_child(hinge_flat: &[Vec3; 2], folded: &[Vec3], parent_flat: &[Vec3]) -> Vec<Vec3> {
    let pf0 = folded[0];
    let pf1 = folded[1];
    // Direction of the hinge in the flat (floor) frame — NOT the folded
    // direction, which may be tilted for solids resting on a slanted face.
    let t = (hinge_flat[1] - hinge_flat[0]).normalized_or(Vec3::new(1.0, 0.0, 0.0));
    let n = Vec3::new(-t.y, t.x, 0.0);
    let mid = (hinge_flat[0] + hinge_flat[1]) * 0.5;
    let parent_centroid =
        parent_flat.iter().fold(Vec3::ZERO, |acc, p| acc + *p) * (1.0 / parent_flat.len() as f32);
    let sign = if (mid - parent_centroid).dot(n) < 0.0 {
        -1.0
    } else {
        1.0
    };
    let dir = pf1 - pf0;
    let dir_len = dir.length();
    let dir_unit = dir.normalized_or(dir);
    let mut out = vec![hinge_flat[0], hinge_flat[1]];
    for x in folded.iter().skip(2) {
        // Along-hinge coordinate (preserved) and perpendicular distance d.
        let along = (*x - pf0).dot(dir) / dir_len.max(f32::EPSILON);
        let foot = pf0 + dir_unit * along;
        let d = (*x - foot).length();
        out.push(hinge_flat[0] + t * along + n * (sign * d));
    }
    out
}

// ---------------------------------------------------------------------------
// Per-solid constructors. Polyhedra rest on their root face in the z = 0
// plane; the same plane receives the flat net when unfolded.
// ---------------------------------------------------------------------------

const TEAL: Rgba = Rgba::rgb(45, 212, 191);
const ORANGE: Rgba = Rgba::rgb(251, 146, 60);
const PURPLE: Rgba = Rgba::rgb(167, 139, 250);
const RED: Rgba = Rgba::rgb(248, 113, 113);
const BLUE: Rgba = Rgba::rgb(96, 165, 250);
const GREEN: Rgba = Rgba::rgb(74, 222, 128);
const AMBER: Rgba = Rgba::rgb(250, 204, 21);

fn v3(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// 立方体 (cube), side 8: bottom face is the root of the cross-shaped net.
pub fn cube_net() -> PolyNet {
    let (s, h) = (4.0_f32, 8.0_f32);
    let bottom = vec![
        v3(-s, -s, 0.0),
        v3(s, -s, 0.0),
        v3(s, s, 0.0),
        v3(-s, s, 0.0),
    ];
    let faces = vec![
        FaceDef {
            folded: bottom,
            hinge: [0, 1],
            parent: None,
            color: TEAL,
        },
        FaceDef {
            folded: vec![v3(-s, -s, 0.0), v3(s, -s, 0.0), v3(s, -s, h), v3(-s, -s, h)],
            hinge: [0, 1],
            parent: Some(0),
            color: ORANGE,
        },
        FaceDef {
            folded: vec![v3(-s, s, 0.0), v3(s, s, 0.0), v3(s, s, h), v3(-s, s, h)],
            hinge: [3, 2],
            parent: Some(0),
            color: ORANGE,
        },
        FaceDef {
            folded: vec![v3(-s, -s, 0.0), v3(-s, s, 0.0), v3(-s, s, h), v3(-s, -s, h)],
            hinge: [0, 3],
            parent: Some(0),
            color: PURPLE,
        },
        FaceDef {
            folded: vec![v3(s, -s, 0.0), v3(s, s, 0.0), v3(s, s, h), v3(s, -s, h)],
            hinge: [1, 2],
            parent: Some(0),
            color: PURPLE,
        },
        FaceDef {
            folded: vec![v3(-s, -s, h), v3(s, -s, h), v3(s, s, h), v3(-s, s, h)],
            hinge: [3, 2],
            parent: Some(1),
            color: TEAL,
        },
    ];
    PolyNet::new(faces)
}

/// 正四面体 (regular tetrahedron), edge 9: one face rests on the floor.
pub fn tetrahedron_net() -> PolyNet {
    let s = 9.0 / (2.0 * std::f32::consts::SQRT_2);
    let mut pts = vec![v3(s, s, s), v3(s, -s, -s), v3(-s, s, -s), v3(-s, -s, s)];
    orient_face_to_floor(&mut pts, [1, 2, 3], 0);
    let (b, c, d, top) = (pts[1], pts[2], pts[3], pts[0]);
    let faces = vec![
        FaceDef {
            folded: vec![b, c, d],
            hinge: [0, 1],
            parent: None,
            color: TEAL,
        },
        FaceDef {
            folded: vec![b, c, top],
            hinge: [0, 1],
            parent: Some(0),
            color: ORANGE,
        },
        FaceDef {
            folded: vec![c, d, top],
            hinge: [1, 2],
            parent: Some(0),
            color: PURPLE,
        },
        FaceDef {
            folded: vec![d, b, top],
            hinge: [2, 0],
            parent: Some(0),
            color: GREEN,
        },
    ];
    PolyNet::new(faces)
}

/// 正八面体 (regular octahedron), edge 7: one face rests on the floor.
pub fn octahedron_net() -> PolyNet {
    let c = 7.0 / std::f32::consts::SQRT_2;
    let mut pts = vec![
        v3(0.0, 0.0, c),  // 0: top vertex
        v3(0.0, 0.0, -c), // 1: bottom vertex
        v3(c, 0.0, 0.0),  // 2: equator 0
        v3(0.0, c, 0.0),  // 3: equator 1
        v3(-c, 0.0, 0.0), // 4: equator 2
        v3(0.0, -c, 0.0), // 5: equator 3
    ];
    orient_face_to_floor(&mut pts, [1, 3, 2], 0); // face bottom-E1-E0 onto the floor
    let (t, b, e0, e1, e2, e3) = (pts[0], pts[1], pts[2], pts[3], pts[4], pts[5]);
    let faces = vec![
        FaceDef {
            folded: vec![b, e1, e0],
            hinge: [0, 1],
            parent: None,
            color: RED,
        },
        FaceDef {
            folded: vec![e0, e1, t],
            hinge: [2, 1],
            parent: Some(0),
            color: BLUE,
        },
        FaceDef {
            folded: vec![b, e1, e2],
            hinge: [0, 1],
            parent: Some(0),
            color: ORANGE,
        },
        FaceDef {
            folded: vec![b, e0, e3],
            hinge: [0, 2],
            parent: Some(0),
            color: GREEN,
        },
        FaceDef {
            folded: vec![e1, e2, t],
            hinge: [1, 2],
            parent: Some(2),
            color: GREEN,
        },
        FaceDef {
            folded: vec![b, e2, e3],
            hinge: [0, 2],
            parent: Some(2),
            color: BLUE,
        },
        FaceDef {
            folded: vec![e2, e3, t],
            hinge: [1, 2],
            parent: Some(5),
            color: RED,
        },
        FaceDef {
            folded: vec![e3, e0, t],
            hinge: [2, 1],
            parent: Some(3),
            color: ORANGE,
        },
    ];
    PolyNet::new(faces)
}

/// 四棱锥 (square pyramid): base 8×8, height 7.
pub fn pyramid_net() -> PolyNet {
    let (s, h) = (4.0_f32, 7.0_f32);
    let apex = v3(0.0, 0.0, h);
    let faces = vec![
        FaceDef {
            folded: vec![
                v3(-s, -s, 0.0),
                v3(s, -s, 0.0),
                v3(s, s, 0.0),
                v3(-s, s, 0.0),
            ],
            hinge: [0, 1],
            parent: None,
            color: AMBER,
        },
        FaceDef {
            folded: vec![v3(-s, -s, 0.0), v3(s, -s, 0.0), apex],
            hinge: [0, 1],
            parent: Some(0),
            color: ORANGE,
        },
        FaceDef {
            folded: vec![v3(s, -s, 0.0), v3(s, s, 0.0), apex],
            hinge: [1, 2],
            parent: Some(0),
            color: ORANGE,
        },
        FaceDef {
            folded: vec![v3(s, s, 0.0), v3(-s, s, 0.0), apex],
            hinge: [2, 3],
            parent: Some(0),
            color: ORANGE,
        },
        FaceDef {
            folded: vec![v3(-s, s, 0.0), v3(-s, -s, 0.0), apex],
            hinge: [3, 0],
            parent: Some(0),
            color: ORANGE,
        },
    ];
    PolyNet::new(faces)
}

/// 圆柱 (cylinder) parameters: radius, height and the derived flat net.
pub struct CylinderNet {
    pub radius: f32,
    pub height: f32,
}

impl CylinderNet {
    pub fn new(radius: f32, height: f32) -> Self {
        Self { radius, height }
    }

    /// Bottom rim (the fixed root "face"): circle in the z = 0 plane.
    pub fn rim(&self, segments: usize, z: f32) -> Vec<Vec3> {
        ring(0.0, 0.0, self.radius, z, segments)
    }

    /// Side generator `i` of `segments`:
    /// (flat bottom, flat top, folded bottom, folded top).
    pub fn generator(&self, i: usize, segments: usize) -> [Vec3; 4] {
        let phi = i as f32 / segments as f32 * std::f32::consts::TAU;
        let x = -std::f32::consts::PI * self.radius
            + std::f32::consts::TAU * self.radius * i as f32 / segments as f32;
        [
            v3(x, -self.radius, 0.0),
            v3(x, -self.radius - self.height, 0.0),
            v3(self.radius * phi.cos(), self.radius * phi.sin(), 0.0),
            v3(
                self.radius * phi.cos(),
                self.radius * phi.sin(),
                self.height,
            ),
        ]
    }

    /// Circle face center: flat (beyond the rectangle) and folded (top rim).
    pub fn circle_centers(&self) -> (Vec3, Vec3) {
        (
            v3(0.0, -self.radius - self.height - self.radius, 0.0),
            v3(0.0, 0.0, self.height),
        )
    }
}

/// 圆锥 (cone) parameters: base radius, height, slant and sector angle.
pub struct ConeNet {
    pub radius: f32,
    pub height: f32,
    /// Slant height L = √(r² + h²) — also the sector radius.
    pub slant: f32,
    /// Sector angle Θ = 2πr / L.
    pub sector_angle: f32,
}

impl ConeNet {
    pub fn new(radius: f32, height: f32) -> Self {
        let slant = (radius * radius + height * height).sqrt();
        let sector_angle = std::f32::consts::TAU * radius / slant;
        Self {
            radius,
            height,
            slant,
            sector_angle,
        }
    }

    /// Base rim (the fixed root "face"): circle in the z = 0 plane.
    pub fn rim(&self, segments: usize) -> Vec<Vec3> {
        ring(0.0, 0.0, self.radius, 0.0, segments)
    }

    /// Sector point at slant distance `d` from the apex and sector angle
    /// `beta` (in [-Θ/2, Θ/2]): returns (flat position, folded position).
    pub fn sector_point(&self, d: f32, beta: f32) -> (Vec3, Vec3) {
        // Flat: apex beyond the rim at +y, sector pointing toward -y so its
        // arc midpoint touches the rim circle at (0, r).
        let apex_flat = v3(0.0, self.radius + self.slant, 0.0);
        let flat = apex_flat - v3(d * beta.sin(), d * beta.cos(), 0.0);
        // Folded: apex on top, azimuth ψ = β·L/r from the tangency direction.
        let psi = beta * self.slant / self.radius;
        let sin_half = self.radius / self.slant;
        let cos_half = self.height / self.slant;
        let folded = v3(
            d * sin_half * psi.cos(),
            d * sin_half * psi.sin(),
            self.height - d * cos_half,
        );
        (flat, folded)
    }

    /// Apex: folded (top) and flat (floor, beyond the sector).
    pub fn apex_positions(&self) -> (Vec3, Vec3) {
        (
            v3(0.0, 0.0, self.height),
            v3(0.0, self.radius + self.slant, 0.0),
        )
    }
}

fn ring(cx: f32, cy: f32, r: f32, z: f32, segments: usize) -> Vec<Vec3> {
    (0..segments)
        .map(|i| {
            let phi = i as f32 / segments as f32 * std::f32::consts::TAU;
            v3(cx + r * phi.cos(), cy + r * phi.sin(), z)
        })
        .collect()
}

/// 球体 (sphere)：球面是不可展曲面，用「橘子瓣」(orange-peel gores) 近似展开。
pub struct SphereNet {
    pub radius: f32,
    /// 经向瓣数（瓣越少 faceted 越明显）。
    pub gores: usize,
    /// 每瓣沿纬度的分段数。
    pub bands: usize,
    /// 极帽圈的采样数。
    pub cap_points: usize,
}

impl SphereNet {
    pub fn new(radius: f32) -> Self {
        Self {
            radius,
            gores: 16,
            bands: 6,
            cap_points: 12,
        }
    }

    /// 球心在 z = radius（球放在地面上）。
    fn point(&self, theta: f32, phi: f32) -> Vec3 {
        let r = self.radius;
        v3(
            r * theta.cos() * phi.sin(),
            r * theta.cos() * phi.cos(),
            r + r * theta.sin(),
        )
    }

    /// 瓣 k 的经度中心与半宽。
    fn gore_phi(&self, k: usize) -> (f32, f32) {
        let width = std::f32::consts::TAU / self.gores as f32;
        let left = -std::f32::consts::PI + k as f32 * width;
        (left + width * 0.5, width * 0.5)
    }

    /// 瓣 k 在展开图里一排中的中心 x。
    fn gore_flat_x(&self, k: usize) -> f32 {
        let (_, half) = self.gore_phi(k);
        ((k as f32 + 0.5) - self.gores as f32 * 0.5) * half * 2.0 * self.radius
    }

    /// 瓣 k 第 band 段的四角四边形：返回 (折叠：球面上的条带, 摊平：橘子瓣条带)。
    pub fn gore_quad(&self, k: usize, band: usize) -> ([Vec3; 4], [Vec3; 4]) {
        let (phi_c, half) = self.gore_phi(k);
        let theta_lo =
            -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * band as f32 / self.bands as f32;
        let theta_hi = -std::f32::consts::FRAC_PI_2
            + std::f32::consts::PI * (band + 1) as f32 / self.bands as f32;
        // 折叠：球面上瓣的两条经线边。
        let folded = [
            self.point(theta_lo, phi_c - half),
            self.point(theta_lo, phi_c + half),
            self.point(theta_hi, phi_c + half),
            self.point(theta_hi, phi_c - half),
        ];
        // 摊平：纬度圈弧长摊直，瓣呈「两头尖的柳叶」。
        let xc = self.gore_flat_x(k);
        let r = self.radius;
        let flat = |theta: f32, off: f32| v3(xc + r * off * theta.cos(), r * theta.sin(), 0.0);
        let flat_quad = [
            flat(theta_lo, -half),
            flat(theta_lo, half),
            flat(theta_hi, half),
            flat(theta_hi, -half),
        ];
        (folded, flat_quad)
    }

    /// 极帽的 12 边形：折叠位置（绕极点的纬度圈）与摊平位置（排在瓣排两端的小圆）。
    /// 返回 (折叠圆心, 摊平圆心, 圆帽半径, 折叠圈点集)。
    pub fn cap(&self, north: bool) -> (Vec3, Vec3, f32, Vec<Vec3>) {
        let theta_cap = 72.0_f32.to_radians();
        let r_cap = self.radius * theta_cap.cos();
        let z_cap = self.radius + self.radius * theta_cap.sin();
        let ring_pts: Vec<Vec3> = (0..self.cap_points)
            .map(|i| {
                let phi = i as f32 / self.cap_points as f32 * std::f32::consts::TAU;
                v3(
                    r_cap * phi.cos(),
                    r_cap * phi.sin(),
                    if north {
                        z_cap
                    } else {
                        self.radius * 2.0 - z_cap
                    },
                )
            })
            .collect();
        let row_half =
            self.gores as f32 * 0.5 * std::f32::consts::TAU / self.gores as f32 * self.radius;
        let y_cap = self.radius * 0.93 * if north { 1.0 } else { -1.0 };
        let flat_center = v3(
            if north {
                -row_half - r_cap - 1.4
            } else {
                row_half + r_cap + 1.4
            },
            y_cap,
            0.0,
        );
        let fold_center = if north {
            v3(0.0, 0.0, z_cap)
        } else {
            v3(0.0, 0.0, self.radius * 2.0 - z_cap)
        };
        (fold_center, flat_center, r_cap, ring_pts)
    }

    /// 摊平状态下橘子瓣排在地面上的最低 y（用于文字避让）。
    pub fn flat_min_y(&self) -> f32 {
        -self.radius - (self.radius * 0.93 + self.radius * 72.0_f32.to_radians().cos())
    }

    /// 球的最高点（用于文字避让）。
    pub fn top_z(&self) -> f32 {
        self.radius * 2.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-3
    }

    fn quant(p: Vec3) -> (i64, i64, i64) {
        ((p.x * 1e4) as i64, (p.y * 1e4) as i64, (p.z * 1e4) as i64)
    }

    fn unique_edges(faces: &[Vec<Vec3>]) -> usize {
        let mut edges = std::collections::HashSet::new();
        for face in faces {
            for (i, p) in face.iter().enumerate() {
                let q = face[(i + 1) % face.len()];
                let key = if quant(*p) <= quant(q) {
                    (quant(*p), quant(q))
                } else {
                    (quant(q), quant(*p))
                };
                edges.insert(key);
            }
        }
        edges.len()
    }

    fn poly_cases() -> Vec<(&'static str, PolyNet, usize, usize)> {
        vec![
            ("cube", cube_net(), 6, 12),
            ("tetra", tetrahedron_net(), 4, 6),
            ("octa", octahedron_net(), 8, 12),
            ("pyramid", pyramid_net(), 5, 8),
        ]
    }

    #[test]
    fn folded_state_matches_solid_geometry() {
        for (name, net, face_count, edge_count) in poly_cases() {
            assert_eq!(net.faces.len(), face_count, "{name} face count");
            let folded: Vec<Vec<Vec3>> = net.faces.iter().map(|f| f.folded.clone()).collect();
            assert_eq!(unique_edges(&folded), edge_count, "{name} edge count");
            for i in 0..net.faces.len() {
                for (w, f) in net.face_world(i, 1.0).iter().zip(&net.faces[i].folded) {
                    assert!(
                        approx(w.x, f.x) && approx(w.y, f.y) && approx(w.z, f.z),
                        "{name} face {i}: {w:?} vs {f:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn flat_state_is_coplanar_net_on_floor() {
        for (name, net, ..) in poly_cases() {
            for i in 0..net.faces.len() {
                for p in net.face_world(i, 0.0) {
                    assert!(p.z.abs() < 1e-3, "{name} face {i} not flat: {p:?}");
                }
            }
        }
    }

    #[test]
    fn folding_preserves_face_edge_lengths() {
        for (name, net, ..) in poly_cases() {
            for s in [0.15_f32, 0.5, 0.85] {
                for i in 0..net.faces.len() {
                    let world = net.face_world(i, s);
                    let folded = &net.faces[i].folded;
                    for k in 0..world.len() {
                        let a = world[k] - world[(k + 1) % world.len()];
                        let b = folded[k] - folded[(k + 1) % folded.len()];
                        assert!(
                            approx(a.length(), b.length()),
                            "{name} s={s} face {i} edge {k}: {} vs {}",
                            a.length(),
                            b.length()
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn cube_net_forms_a_cross_laid_out_on_the_floor() {
        let net = cube_net();
        let mut xs = Vec::new();
        let mut ys = Vec::new();
        for i in 0..net.faces.len() {
            for p in net.face_world(i, 0.0) {
                xs.push(p.x);
                ys.push(p.y);
            }
        }
        let min_x = xs.iter().cloned().fold(f32::MAX, f32::min);
        let max_x = xs.iter().cloned().fold(f32::MIN, f32::max);
        let min_y = ys.iter().cloned().fold(f32::MAX, f32::min);
        let max_y = ys.iter().cloned().fold(f32::MIN, f32::max);
        assert!(
            approx(min_x, -12.0) && approx(max_x, 12.0),
            "cross x {min_x}..{max_x}"
        );
        assert!(
            approx(min_y, -20.0) && approx(max_y, 12.0),
            "cross y {min_y}..{max_y}"
        );
    }

    #[test]
    fn cylinder_rectangle_matches_circumference() {
        let cyl = CylinderNet::new(3.5, 8.0);
        let first = cyl.generator(0, 36);
        let last = cyl.generator(36, 36);
        let width = last[0].x - first[0].x;
        let circumference = std::f32::consts::TAU * cyl.radius;
        assert!(
            approx(width, circumference),
            "rect width {width} vs 2πr {circumference}"
        );
        assert!(approx(last[1].z - last[0].z, 0.0));
        assert!(approx(first[1].y - first[0].y, -cyl.height));
    }

    #[test]
    fn cone_sector_wraps_onto_the_base_rim_when_folded() {
        let cone = ConeNet::new(4.5, 7.0);
        let expected = std::f32::consts::TAU * cone.radius / cone.slant;
        assert!(approx(cone.sector_angle, expected));
        let (_, arc_folded) = cone.sector_point(cone.slant, 0.0);
        assert!(approx(arc_folded.z, 0.0));
        assert!(approx(arc_folded.x.hypot(arc_folded.y), cone.radius));
        let (flat, _) = cone.sector_point(cone.slant, cone.sector_angle / 2.0);
        let apex_flat = cone.apex_positions().1;
        assert!(approx((flat - apex_flat).length(), cone.slant));
        let (apex_folded, _) = cone.apex_positions();
        assert!(approx(apex_folded.z, cone.height));
    }

    #[test]
    fn solid_kinds_expose_ids_names_and_counts() {
        assert_eq!(SolidKind::Cube.id(), "cube");
        assert_eq!(SolidKind::Cube.counts(), (6, 12, 8));
        assert_eq!(SolidKind::Cone.counts(), (2, 1, 1));
        assert_eq!(SolidKind::Sphere.counts(), (1, 0, 0));
        assert_eq!(ALL_KINDS.len(), 7);
        for kind in ALL_KINDS {
            assert!(!kind.id().is_empty());
            assert!(kind.name().contains('('));
            assert!(!kind.face_facts().is_empty());
            let (f, _e, _v) = kind.counts();
            assert!(f >= 1);
        }
        // 球的橘子瓣：折叠四角都在球面上、摊平四角贴地。
        let sphere = SphereNet::new(5.0);
        let (folded, flat) = sphere.gore_quad(3, 2);
        let center = v3(0.0, 0.0, 5.0);
        for c in &folded {
            assert!((*c - center).length() - 5.0 < 0.02 || (5.0 - (*c - center).length()) < 0.02);
        }
        assert!(flat.iter().all(|c| c.z.abs() < 1e-4));
        let (fold_center, flat_center, r_cap, ring) = sphere.cap(true);
        assert!(fold_center.z > 5.0, "north cap on the upper hemisphere");
        assert_eq!(ring.len(), sphere.cap_points);
        assert!(flat_center.z.abs() < 1e-4 && r_cap > 0.0);
    }
}
