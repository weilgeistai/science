//! Geometry simulations: unfolding 3D solids into their flat nets (展开图).
//!
//! Seven shapes (cube, tetrahedron, octahedron, square pyramid, cylinder,
//! cone, sphere) rest on the floor and swing open as the "unfold amount"
//! goes from 0 (folded solid) to 1 (flat net) — polyhedra rotate rigidly
//! around their hinge edges, the cylinder/cone sides roll out flat, and the
//! sphere peels into orange-peel gores (a sphere cannot be flattened
//! exactly). Labels are auto-placed outside the shape's sweep volume. A
//! single 「展开 / 折叠」 button animates between folded and flat; the
//! action bar also switches shapes directly.

pub mod solids;

pub use solids::{ALL_KINDS, SolidKind};

use crate::SimDescriptor;

use sci_core::{
    ActionSpec, CameraPreset, Label, Line, ParamSet, Polygon, Readout, Rgba, Scene3D, Shadow,
    SimError, SimMetadata, SimOutput, Simulation, Subject, Vec3,
};

use solids::{ConeNet, CylinderNet, PolyNet};

/// Catalog entry for the 3D shape net unfolding simulation.
pub fn descriptor() -> SimDescriptor {
    SimDescriptor {
        metadata: METADATA,
        factory: || Box::new(NetSim::new()),
    }
}

pub(crate) const METADATA: SimMetadata = SimMetadata {
    id: "shape_nets",
    title: "立体展开图 (3D Shape Nets)",
    subject: Subject::Math,
    branch: "几何 (Geometry)",
    tags: &["展开图 (net)", "立体图形 (solids)", "折叠 (folding)"],
    summary: "把立方体、正四面体、正八面体、四棱锥、圆柱、圆锥沿棱展开摊平，看看每个立体图形的平面展开图：点「展开 / 折叠」按钮，按一下展开、再按一下折回；球体试一试就知道——球面根本没法摊平！",
    hint: "点「展开 / 折叠」按钮把立体沿棱摊平成展开图，再点一下折回立体；按钮还可以随时切换七种立体。注意看：立方体的展开图是十字形；圆柱侧面摊平是一个长方形，长正好等于底面周长 2πr；圆锥侧面摊平是一个扇形 (sector)；球体只能像剥橘子皮一样剪成一条条瓣来近似。",
    note: "小知识：沿棱剪开立体图形的表面得到的平面图形叫展开图 (net)。同一个立体可以有多种展开图：立方体共有 11 种不同的展开图（都是 6 个正方形组成），正四面体有 2 种，正八面体有 11 种。圆柱的侧面展开是长方形：一条边 = 底面周长 (circumference) 2πr，另一条边 = 高 h；圆锥的侧面展开是扇形：半径 = 母线 (slant height) L，弧长 = 底面圆周长 2πr，圆心角 = 360°×r/L。反过来，会看展开图就能折出立体——这也是包装盒设计的原理。球面是「不可展曲面」：不管沿哪里剪，都不可能不拉伸、不撕开地把它摊成平面——所以剥橘子皮总会皱，地球仪只能用一条条经向瓣（gores）近似，任何地图投影都必然变形。教学简化：圆柱侧面从底面圆周上剥离后再摊平（真实的展开图沿一条母线剪开）；动画用刚性旋转演示各面绕棱转动，圆面与侧面在展开过程中做了示意化处理，不算严格的等距展开 (isometric unfolding)。",
    canvas_hint: "Shift/右键拖拽旋转视角 · 滚轮缩放 · 双击复位",
};

const ACTION_UNFOLD: &str = "unfold_toggle";

const RIM_SEGMENTS: usize = 36;
const EDGE_COLOR: Rgba = Rgba::rgb(30, 41, 59);
/// Thin auxiliary outline stroke (~0.65 px on screen) so faces stay readable
/// instead of being swallowed by heavy black edges.
const EDGE_WIDTH: f32 = 0.065;
const COLOR_NAME: Rgba = Rgba::with_alpha(148, 163, 184, 235);
const COLOR_WARN: Rgba = Rgba::rgb(250, 100, 40);

/// Face fill opacity: slightly translucent so hinge-edge strokes stay
/// visible where faces overlap while folding.
const FACE_ALPHA: u8 = 215;

fn translucent(color: Rgba) -> Rgba {
    Rgba::with_alpha(color.r, color.g, color.b, FACE_ALPHA)
}

/// Seconds for a full folded (0) ↔ flat (1) unfold animation.
const UNFOLD_SECONDS: f64 = 1.5;

fn ease(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

enum Model {
    Poly(PolyNet),
    Cylinder(CylinderNet),
    Cone(ConeNet),
    Sphere(solids::SphereNet),
}

/// Shape-net unfolding simulation.
pub struct NetSim {
    params: ParamSet,
    time: f64,
    unfold: f32,
    /// Animation goal set by the 「展开 / 折叠」 button: 0 = folded, 1 = flat.
    unfold_target: f32,
    kind: SolidKind,
    model: Model,
    /// 名称标签的高度：始终高于立体折叠/展开过程中所有形状的最高点。
    title_z: f32,
    /// 「展开图」标签的 y 位置：在展开图包围盒之外（更低）。
    net_label_y: f32,
}

impl Default for NetSim {
    fn default() -> Self {
        Self::new()
    }
}

impl NetSim {
    pub fn new() -> Self {
        let mut sim = Self {
            params: ParamSet::default(),
            time: 0.0,
            unfold: 0.0,
            unfold_target: 0.0,
            kind: SolidKind::Cube,
            model: Model::Poly(solids::cube_net()),
            title_z: 0.0,
            net_label_y: 0.0,
        };
        sim.reset(0);
        sim
    }

    fn rebuild_model(&mut self) {
        self.model = match self.kind {
            SolidKind::Cube => Model::Poly(solids::cube_net()),
            SolidKind::Tetrahedron => Model::Poly(solids::tetrahedron_net()),
            SolidKind::Octahedron => Model::Poly(solids::octahedron_net()),
            SolidKind::Pyramid => Model::Poly(solids::pyramid_net()),
            SolidKind::Cylinder => Model::Cylinder(CylinderNet::new(3.5, 8.0)),
            SolidKind::Cone => Model::Cone(ConeNet::new(4.5, 7.0)),
            SolidKind::Sphere => Model::Sphere(solids::SphereNet::new(5.0)),
        };
        // 文字避让：名称标签放到「任何展开程度下所有形状最高点」之上，
        // 「展开图」标签放到展开图包围盒之外。逐立体计算一次。
        self.title_z = match &self.model {
            Model::Poly(net) => {
                let mut max_z = 0.0_f32;
                for step in 0..=10 {
                    let s = step as f32 / 10.0;
                    for i in 0..net.faces.len() {
                        for p in net.face_world(i, s) {
                            max_z = max_z.max(p.z);
                        }
                    }
                }
                max_z + 2.8
            }
            Model::Cylinder(cyl) => cyl.height + 2.8,
            Model::Cone(cone) => cone.height + 2.8,
            Model::Sphere(sphere) => sphere.top_z() + 2.8,
        };
        self.net_label_y = match &self.model {
            Model::Poly(net) => {
                let mut min_y = 0.0_f32;
                for i in 0..net.faces.len() {
                    for p in net.face_world(i, 0.0) {
                        min_y = min_y.min(p.y);
                    }
                }
                min_y - 2.8
            }
            Model::Cylinder(cyl) => -(cyl.radius * 2.0 + cyl.height + cyl.radius) - 2.8,
            Model::Cone(cone) => -cone.radius - 2.8,
            Model::Sphere(sphere) => sphere.flat_min_y() - 2.8,
        };
    }

    fn fold_amount(&self) -> f32 {
        1.0 - ease(self.unfold as f64) as f32
    }

    fn emit_poly(&self, net: &PolyNet, scene: &mut Scene3D) {
        let s = self.fold_amount();
        // 每个面就是一个真实的平面多边形（刚体旋转，不变形）。
        for i in 0..net.faces.len() {
            let world = net.face_world(i, s);
            scene.polygons.push(Polygon {
                corners: world.clone(),
                color: translucent(net.faces[i].color),
            });
            for (j, p) in world.iter().enumerate() {
                scene.lines.push(Line {
                    from: *p,
                    to: world[(j + 1) % world.len()],
                    color: EDGE_COLOR,
                    width: EDGE_WIDTH,
                    dashed: false,
                });
            }
        }
    }

    fn emit_cylinder(&self, cyl: &CylinderNet, scene: &mut Scene3D) {
        // u = 展开比例：0 = 折叠圆筒，1 = 摊平矩形。插值从折叠位置指向展开位置。
        let u = 1.0 - self.fold_amount();
        let lerp = |folded: Vec3, flat: Vec3| folded + (flat - folded) * u;
        // 底面圆：固定的 36 边形平面。
        let rim = cyl.rim(RIM_SEGMENTS, 0.0);
        scene.polygons.push(Polygon {
            corners: rim.clone(),
            color: translucent(AMBER_COLOR),
        });
        // 侧面：36 个细长四边形条面，在「平面矩形条」与「圆筒条」之间插值。
        // 注意不取模：平面侧第 i+1 条边在 x=+πr（圆筒侧才回绕到起点）。
        for i in 0..RIM_SEGMENTS {
            let j = i + 1;
            let [fb_i, ft_i, bb_i, bt_i] = cyl.generator(i, RIM_SEGMENTS);
            let [fb_j, ft_j, bb_j, bt_j] = cyl.generator(j, RIM_SEGMENTS);
            scene.polygons.push(Polygon {
                corners: vec![
                    lerp(bb_i, fb_i),
                    lerp(bb_j, fb_j),
                    lerp(bt_j, ft_j),
                    lerp(bt_i, ft_i),
                ],
                color: translucent(TEAL_COLOR),
            });
            let bottom_i = lerp(bb_i, fb_i);
            let top_i = lerp(bt_i, ft_i);
            scene.lines.push(Line {
                from: bottom_i,
                to: top_i,
                color: EDGE_COLOR,
                width: EDGE_WIDTH,
                dashed: false,
            });
        }
        // 底面圆周与顶面圆周描边。
        for i in 0..RIM_SEGMENTS {
            let j = (i + 1) % RIM_SEGMENTS;
            let phi_i = i as f32 / RIM_SEGMENTS as f32 * std::f32::consts::TAU;
            let phi_j = j as f32 / RIM_SEGMENTS as f32 * std::f32::consts::TAU;
            scene.lines.push(Line {
                from: rim[i],
                to: rim[j],
                color: EDGE_COLOR,
                width: EDGE_WIDTH,
                dashed: false,
            });
            let top = Vec3::new(
                cyl.radius * phi_i.cos(),
                cyl.radius * phi_i.sin(),
                cyl.height,
            );
            let top_j = Vec3::new(
                cyl.radius * phi_j.cos(),
                cyl.radius * phi_j.sin(),
                cyl.height,
            );
            scene.lines.push(Line {
                from: top,
                to: top_j,
                color: EDGE_COLOR,
                width: EDGE_WIDTH,
                dashed: false,
            });
        }
        // 顶面圆：36 边形平面，圆心在「筒顶」与「展开位置」之间移动。
        let (flat_c, folded_c) = cyl.circle_centers();
        let center = lerp(folded_c, flat_c);
        let circle: Vec<Vec3> = (0..RIM_SEGMENTS)
            .map(|i| {
                let phi = i as f32 / RIM_SEGMENTS as f32 * std::f32::consts::TAU;
                center + Vec3::new(cyl.radius * phi.cos(), cyl.radius * phi.sin(), 0.0)
            })
            .collect();
        scene.polygons.push(Polygon {
            corners: circle.clone(),
            color: translucent(AMBER_COLOR),
        });
        for (i, p) in circle.iter().enumerate() {
            scene.lines.push(Line {
                from: *p,
                to: circle[(i + 1) % circle.len()],
                color: EDGE_COLOR,
                width: EDGE_WIDTH,
                dashed: false,
            });
        }
    }

    fn emit_cone(&self, cone: &ConeNet, scene: &mut Scene3D) {
        // u = 展开比例：0 = 折叠锥面，1 = 摊平扇形。插值从折叠位置指向展开位置。
        let u = 1.0 - self.fold_amount();
        let lerp = |folded: Vec3, flat: Vec3| folded + (flat - folded) * u;
        // 底面圆：固定的 36 边形平面 + 圆周描边。
        let rim = cone.rim(RIM_SEGMENTS);
        scene.polygons.push(Polygon {
            corners: rim.clone(),
            color: translucent(AMBER_COLOR),
        });
        for (i, p) in rim.iter().enumerate() {
            scene.lines.push(Line {
                from: *p,
                to: rim[(i + 1) % rim.len()],
                color: EDGE_COLOR,
                width: EDGE_WIDTH,
                dashed: false,
            });
        }
        // 侧面扇形：拆成不超过 180° 的凸块（每块 = 顶点 + 一段弧）。
        let half = cone.sector_angle * 0.5;
        let arc_samples = 14;
        let (apex_folded, apex_flat) = cone.apex_positions();
        let apex = lerp(apex_folded, apex_flat);
        let ranges: [(f32, f32); 2] = if cone.sector_angle > std::f32::consts::PI {
            [(-half, 0.0), (0.0, half)]
        } else {
            [(-half, half), (0.0, 0.0)]
        };
        for (beta_a, beta_b) in ranges {
            if beta_a == beta_b {
                continue;
            }
            let mut corners = vec![apex];
            let mut arc: Vec<Vec3> = Vec::with_capacity(arc_samples + 1);
            for j in 0..=arc_samples {
                let beta = beta_a + (beta_b - beta_a) * j as f32 / arc_samples as f32;
                let (flat, folded) = cone.sector_point(cone.slant, beta);
                let p = lerp(folded, flat);
                arc.push(p);
                corners.push(p);
            }
            scene.polygons.push(Polygon {
                corners,
                color: translucent(ORANGE_COLOR),
            });
            // 扇形两条直边 + 外弧描边。
            if beta_a == -half {
                scene.lines.push(Line {
                    from: apex,
                    to: arc[0],
                    color: EDGE_COLOR,
                    width: EDGE_WIDTH,
                    dashed: false,
                });
            }
            if beta_b == half {
                scene.lines.push(Line {
                    from: apex,
                    to: arc[arc.len() - 1],
                    color: EDGE_COLOR,
                    width: EDGE_WIDTH,
                    dashed: false,
                });
            }
            for (k, p) in arc.iter().enumerate() {
                if k == 0 {
                    continue;
                }
                scene.lines.push(Line {
                    from: arc[k - 1],
                    to: *p,
                    color: EDGE_COLOR,
                    width: EDGE_WIDTH,
                    dashed: false,
                });
            }
        }
    }

    /// 球体：球面是不可展曲面，用「橘子瓣」(orange-peel gores) 近似展开——
    /// 16 条经向瓣从球面剥落到地面排成一排，两端再放两个极帽小圆。
    fn emit_sphere(&self, sphere: &solids::SphereNet, scene: &mut Scene3D) {
        let u = 1.0 - self.fold_amount();
        let lerp = |folded: Vec3, flat: Vec3| folded + (flat - folded) * u;
        // 橘子瓣：每瓣按纬度分段成小条面（球面近似）。
        for k in 0..sphere.gores {
            for band in 0..sphere.bands {
                let (folded, flat) = sphere.gore_quad(k, band);
                let corners: Vec<Vec3> = folded
                    .iter()
                    .zip(flat.iter())
                    .map(|(f, p)| lerp(*f, *p))
                    .collect();
                scene.polygons.push(Polygon {
                    corners,
                    color: translucent(ORANGE_COLOR),
                });
            }
            // 瓣的一条经线描边。
            let mut prev: Option<Vec3> = None;
            for band in 0..=sphere.bands {
                let (folded, flat) = sphere.gore_quad(k, band.min(sphere.bands - 1));
                let edge = if band == sphere.bands {
                    [folded[3], folded[2], flat[3], flat[2]]
                } else {
                    [folded[0], folded[1], flat[0], flat[1]]
                };
                let p = lerp(edge[0], edge[2]);
                if let Some(q) = prev {
                    scene.lines.push(Line {
                        from: q,
                        to: p,
                        color: EDGE_COLOR,
                        width: EDGE_WIDTH,
                        dashed: false,
                    });
                }
                prev = Some(p);
            }
        }
        // 两个极帽小圆。
        for north in [true, false] {
            let (fold_center, flat_center, r_cap, ring_pts) = sphere.cap(north);
            let center = lerp(fold_center, flat_center);
            let circle: Vec<Vec3> = (0..sphere.cap_points)
                .map(|i| {
                    let phi = i as f32 / sphere.cap_points as f32 * std::f32::consts::TAU;
                    center + Vec3::new(r_cap * phi.cos(), r_cap * phi.sin(), 0.0)
                })
                .collect();
            scene.polygons.push(Polygon {
                corners: circle.clone(),
                color: translucent(ORANGE_COLOR),
            });
            for (i, p) in circle.iter().enumerate() {
                scene.lines.push(Line {
                    from: *p,
                    to: circle[(i + 1) % circle.len()],
                    color: EDGE_COLOR,
                    width: EDGE_WIDTH,
                    dashed: false,
                });
            }
            // 极帽圈描边：从球面上的圈移动到摊平位置。
            let n = sphere.cap_points;
            for i in 0..n {
                let j = (i + 1) % n;
                scene.lines.push(Line {
                    from: lerp(ring_pts[i], circle[i]),
                    to: lerp(ring_pts[j], circle[j]),
                    color: EDGE_COLOR,
                    width: EDGE_WIDTH,
                    dashed: false,
                });
            }
        }
    }
}

const TEAL_COLOR: Rgba = Rgba::rgb(45, 212, 191);
const ORANGE_COLOR: Rgba = Rgba::rgb(251, 146, 60);
const AMBER_COLOR: Rgba = Rgba::rgb(250, 204, 21);

impl Simulation for NetSim {
    fn metadata(&self) -> SimMetadata {
        METADATA
    }

    fn initial_view(&self) -> Option<CameraPreset> {
        Some(CameraPreset {
            yaw: 0.45,
            pitch: 0.42,
            distance: 56.0,
            target: Vec3::new(0.0, -4.0, 2.0),
        })
    }

    fn param_set(&self) -> &ParamSet {
        &self.params
    }

    fn param_set_mut(&mut self) -> &mut ParamSet {
        &mut self.params
    }

    fn reset(&mut self, _seed: u64) {
        self.time = 0.0;
        self.unfold = 0.0;
        self.unfold_target = 0.0;
        self.kind = SolidKind::Cube;
        self.rebuild_model();
    }

    fn step(&mut self, dt: f64) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        self.time += dt;
        if !self.time.is_finite() {
            self.time = 0.0;
        }
        // Constant-rate animation toward the button target, clamped so it
        // reaches the target exactly and never overshoots.
        let delta = (dt / UNFOLD_SECONDS) as f32;
        if self.unfold < self.unfold_target {
            self.unfold = (self.unfold + delta).min(self.unfold_target);
        } else if self.unfold > self.unfold_target {
            self.unfold = (self.unfold - delta).max(self.unfold_target);
        }
    }

    fn output(&self) -> SimOutput {
        let mut scene = Scene3D::default();
        match &self.model {
            Model::Poly(net) => self.emit_poly(net, &mut scene),
            Model::Cylinder(cyl) => self.emit_cylinder(cyl, &mut scene),
            Model::Cone(cone) => self.emit_cone(cone, &mut scene),
            Model::Sphere(sphere) => self.emit_sphere(sphere, &mut scene),
        }
        // Contact shadow under the solid / flat net resting on the floor:
        // a soft ground ellipse covering the XY bounding box of the emitted
        // geometry.
        if let Some(shadow) = floor_shadow(&scene.polygons) {
            scene.shadows.push(shadow);
        }
        // 文字避让：名称标签在所有形状扫掠范围之上，「展开图」标签在展开图之外。
        scene.labels.push(Label {
            at: Vec3::new(0.0, 0.0, self.title_z),
            text: self.kind.name(),
            color: COLOR_NAME,
            size: 13.0,
        });
        if self.unfold > 0.55 {
            scene.labels.push(Label {
                at: Vec3::new(0.0, self.net_label_y, 0.6),
                text: "展开图 (net)",
                color: COLOR_WARN,
                size: 13.0,
            });
        }
        let (f, e, v) = self.kind.counts();
        let readouts = vec![
            Readout {
                label: "当前立体 (current solid)".to_owned(),
                value: format!("{}（{} 面、{} 棱、{} 顶点）", self.kind.name(), f, e, v),
            },
            Readout {
                label: "展开程度 (unfold)".to_owned(),
                value: format!("{:.0} %", self.unfold * 100.0),
            },
            Readout {
                label: "面的形状 (faces)".to_owned(),
                value: self.kind.face_facts().to_owned(),
            },
            Readout {
                label: "展开状态 (state)".to_owned(),
                value: if self.unfold_target == 1.0 && self.unfold >= 1.0 {
                    "已展开".to_owned()
                } else if self.unfold_target == 0.0 && self.unfold <= 0.0 {
                    "折叠".to_owned()
                } else if self.unfold_target == 1.0 {
                    "展开中".to_owned()
                } else {
                    "折叠中".to_owned()
                },
            },
        ];
        SimOutput {
            scene,
            inset: None,
            chart: None,
            histogram: None,
            panels: Vec::new(),
            readouts,
        }
    }

    fn actions(&self) -> &[ActionSpec] {
        &ACTIONS
    }

    fn trigger_action(&mut self, id: &str) -> Result<(), SimError> {
        if id == ACTION_UNFOLD {
            self.unfold_target = if self.unfold_target == 0.0 { 1.0 } else { 0.0 };
            return Ok(());
        }
        for kind in ALL_KINDS {
            if kind.id() == id {
                self.kind = kind;
                self.unfold = 0.0;
                self.unfold_target = 0.0;
                self.rebuild_model();
                return Ok(());
            }
        }
        Err(SimError::UnknownAction(id.to_owned()))
    }
}

/// Builds the ground contact shadow from the XY bounding box of `polygons`.
///
/// Returns `None` when there is no finite geometry (so non-finite inputs can
/// never leak into the shadow).
fn floor_shadow(polygons: &[Polygon]) -> Option<Shadow> {
    let mut min_x = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    for polygon in polygons {
        for corner in &polygon.corners {
            if corner.x.is_finite() && corner.y.is_finite() {
                min_x = min_x.min(corner.x);
                max_x = max_x.max(corner.x);
                min_y = min_y.min(corner.y);
                max_y = max_y.max(corner.y);
            }
        }
    }
    if !(min_x.is_finite() && max_x.is_finite() && min_y.is_finite() && max_y.is_finite()) {
        return None;
    }
    let radius_x = ((max_x - min_x) * 0.5 * 1.05).max(0.4);
    let radius_y = ((max_y - min_y) * 0.5 * 1.05).max(0.4);
    Some(Shadow {
        center: Vec3::new((min_x + max_x) * 0.5, (min_y + max_y) * 0.5, 0.0),
        radius_x,
        radius_y,
        alpha: 90,
    })
}

const ACTIONS: [ActionSpec; 8] = [
    ActionSpec {
        id: "cube",
        label: "立方体 (cube)",
        description: "6 个正方形面，展开图是十字形（共 11 种展开图）",
    },
    ActionSpec {
        id: "tetrahedron",
        label: "正四面体 (tetrahedron)",
        description: "4 个正三角形面，展开图是一个大三角形分成 4 块",
    },
    ActionSpec {
        id: "octahedron",
        label: "正八面体 (octahedron)",
        description: "8 个正三角形面，展开图像两排连着的三角形",
    },
    ActionSpec {
        id: "pyramid",
        label: "四棱锥 (pyramid)",
        description: "正方形底面 + 4 个等腰三角形，展开图像一朵花",
    },
    ActionSpec {
        id: "cylinder",
        label: "圆柱 (cylinder)",
        description: "侧面展开成长方形：长 = 底面周长 2πr，宽 = 高",
    },
    ActionSpec {
        id: "cone",
        label: "圆锥 (cone)",
        description: "侧面展开成扇形：半径 = 母线 L，弧长 = 底面周长 2πr",
    },
    ActionSpec {
        id: "sphere",
        label: "球体 (sphere)",
        description: "球面无法精确摊平！只能像剥橘子皮那样剪成经向瓣近似展开",
    },
    ActionSpec {
        id: ACTION_UNFOLD,
        label: "展开 / 折叠 (unfold / fold)",
        description: "按一下把立体沿棱展开摊平，再按一下折回立体",
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    fn make_sim() -> NetSim {
        let mut sim = NetSim::new();
        sim.reset(7);
        sim
    }

    fn run(sim: &mut NetSim, seconds: f64) {
        let steps = (seconds / 0.05).ceil() as usize;
        for _ in 0..steps {
            sim.step(0.05);
        }
    }

    fn readout<'a>(output: &'a SimOutput, label: &str) -> &'a str {
        output
            .readouts
            .iter()
            .find(|r| r.label == label)
            .map(|r| r.value.as_str())
            .unwrap_or("<missing>")
    }

    #[test]
    fn metadata_declares_math_geometry_sim() {
        let sim = make_sim();
        let meta = sim.metadata();
        assert_eq!(meta.id, "shape_nets");
        assert_eq!(meta.subject, Subject::Math);
        assert_eq!(meta.branch, "几何 (Geometry)");
        assert_eq!(sim.actions().len(), 8);
        assert!(sim.param_set().specs().is_empty());
        for text in [meta.summary, meta.hint] {
            assert!(!text.contains("滑块"), "old slider wording left: {text}");
            assert!(
                !text.contains("自动演示"),
                "old auto-demo wording left: {text}"
            );
            assert!(
                text.contains("展开 / 折叠"),
                "missing unfold button hint: {text}"
            );
        }
    }

    #[test]
    fn unfold_slider_param_is_gone() {
        let mut sim = make_sim();
        assert!(
            sim.param_set().specs().is_empty(),
            "unfold slider parameter must be removed"
        );
        assert!(matches!(
            sim.param_set_mut().set("unfold", 0.5),
            Err(SimError::UnknownParam(_))
        ));
    }

    #[test]
    fn initial_state_is_folded_cube() {
        let sim = make_sim();
        let output = sim.output();
        assert_eq!(sim.unfold, 0.0);
        assert!(readout(&output, "当前立体 (current solid)").contains("立方体 (cube)"));
        assert_eq!(readout(&output, "展开程度 (unfold)"), "0 %");
        assert_eq!(readout(&output, "展开状态 (state)"), "折叠");
        // 每个面就是一个平面多边形：折叠的立方体恰好 6 个面。
        assert_eq!(output.scene.polygons.len(), 6);
        assert!(!output.scene.lines.is_empty());
        assert!(output.chart.is_none());
    }

    #[test]
    fn unfold_button_toggles_with_smooth_animation() {
        let mut sim = make_sim();
        assert_eq!(sim.unfold, 0.0);
        let ids: Vec<&str> = sim.actions().iter().map(|a| a.id).collect();
        assert_eq!(ids.len(), 8);
        assert_eq!(
            ids.last().copied(),
            Some("unfold_toggle"),
            "unfold button must be the last action: {ids:?}"
        );
        assert!(!ids.contains(&"auto"), "auto demo action must be gone");
        let button = sim.actions().last().expect("unfold action");
        assert_eq!(button.label, "展开 / 折叠 (unfold / fold)");
        assert_eq!(
            button.description,
            "按一下把立体沿棱展开摊平，再按一下折回立体"
        );

        // Press once: unfolds smoothly and monotonically.
        sim.trigger_action("unfold_toggle").expect("press unfold");
        assert_eq!(readout(&sim.output(), "展开状态 (state)"), "展开中");
        let mut prev = sim.unfold;
        for _ in 0..15 {
            sim.step(0.05);
            assert!(
                sim.unfold >= prev,
                "unfold went backwards: {prev} -> {}",
                sim.unfold
            );
            assert!(
                sim.unfold - prev < 0.2,
                "unfold jumped in one frame: {prev} -> {}",
                sim.unfold
            );
            prev = sim.unfold;
        }
        // ~0.75 s: halfway, between folded and flat.
        assert!(
            sim.unfold > 0.0 && sim.unfold < 1.0,
            "after 0.75 s unfold should be partial, got {}",
            sim.unfold
        );
        assert_eq!(readout(&sim.output(), "展开状态 (state)"), "展开中");
        run(&mut sim, 0.8);
        assert_eq!(sim.unfold, 1.0, "fully unfolded by 1.5 s");
        assert_eq!(readout(&sim.output(), "展开程度 (unfold)"), "100 %");
        assert_eq!(readout(&sim.output(), "展开状态 (state)"), "已展开");
        let output = sim.output();
        assert!(
            output.scene.labels.iter().any(|l| l.text == "展开图 (net)"),
            "net label should appear when fully unfolded"
        );

        // Press again: folds back monotonically to 0 in 1.5 s.
        sim.trigger_action("unfold_toggle").expect("press fold");
        assert_eq!(readout(&sim.output(), "展开状态 (state)"), "折叠中");
        let mut prev = sim.unfold;
        for _ in 0..15 {
            sim.step(0.05);
            assert!(
                sim.unfold <= prev,
                "fold went backwards: {prev} -> {}",
                sim.unfold
            );
            assert!(
                prev - sim.unfold < 0.2,
                "fold jumped in one frame: {prev} -> {}",
                sim.unfold
            );
            prev = sim.unfold;
        }
        assert!(
            sim.unfold > 0.0 && sim.unfold < 1.0,
            "after 0.75 s folding should be partial, got {}",
            sim.unfold
        );
        assert_eq!(readout(&sim.output(), "展开状态 (state)"), "折叠中");
        run(&mut sim, 0.8);
        assert_eq!(sim.unfold, 0.0, "fully folded by 1.5 s");
        assert_eq!(readout(&sim.output(), "展开状态 (state)"), "折叠");
        assert!(
            !sim.output()
                .scene
                .labels
                .iter()
                .any(|l| l.text == "展开图 (net)"),
            "net label should disappear when folded"
        );
        assert!(matches!(
            sim.trigger_action("torus"),
            Err(SimError::UnknownAction(_))
        ));
    }

    #[test]
    fn switching_solid_keeps_unfolded_button_folded() {
        let mut sim = make_sim();
        sim.trigger_action("unfold_toggle").expect("unfold");
        run(&mut sim, 1.6);
        assert_eq!(sim.unfold, 1.0);
        assert_eq!(readout(&sim.output(), "展开状态 (state)"), "已展开");
        sim.trigger_action("cone").expect("switch solid");
        assert_eq!(sim.kind, SolidKind::Cone);
        assert_eq!(sim.unfold, 0.0);
        assert_eq!(readout(&sim.output(), "展开程度 (unfold)"), "0 %");
        assert_eq!(readout(&sim.output(), "展开状态 (state)"), "折叠");
        // Stays folded until the button is pressed again.
        run(&mut sim, 1.0);
        assert_eq!(sim.unfold, 0.0);
        assert_eq!(readout(&sim.output(), "展开状态 (state)"), "折叠");
    }

    #[test]
    fn actions_switch_solids_and_unknown_action_errs() {
        let mut sim = make_sim();
        for kind in ALL_KINDS {
            sim.trigger_action(kind.id()).expect("switch solid");
            assert_eq!(sim.kind, kind);
            assert_eq!(sim.unfold, 0.0);
            let name = kind.name();
            assert!(readout(&sim.output(), "当前立体 (current solid)").contains(name));
        }
        assert!(matches!(
            sim.trigger_action("torus"),
            Err(SimError::UnknownAction(_))
        ));
    }

    #[test]
    fn output_stays_finite_across_all_solids_and_unfold_amounts() {
        let mut sim = make_sim();
        for kind in ALL_KINDS {
            sim.trigger_action(kind.id()).expect("switch");
            for i in 0..=10 {
                sim.unfold = i as f32 / 10.0;
                let output = sim.output();
                assert!(
                    output
                        .scene
                        .polygons
                        .iter()
                        .all(|p| p.corners.len() >= 3 && p.corners.iter().all(|c| c.is_finite())),
                    "{kind:?} unfold {} polygon not finite",
                    sim.unfold
                );
                assert!(
                    output
                        .scene
                        .lines
                        .iter()
                        .all(|l| l.from.is_finite() && l.to.is_finite()),
                    "{kind:?} unfold {} line not finite",
                    sim.unfold
                );
                assert!(output.scene.polygons.len() < 200);
            }
        }
    }

    #[test]
    fn every_polyhedron_face_is_one_planar_polygon() {
        let mut sim = make_sim();
        for id in ["cube", "tetrahedron", "octahedron", "pyramid"] {
            sim.trigger_action(id).expect("switch");
            for i in 0..=10 {
                sim.unfold = i as f32 / 10.0;
                let output = sim.output();
                // 任意时刻每个多边形的角点都共面（面是平面而不是小球层）。
                for p in &output.scene.polygons {
                    let n = (p.corners[1] - p.corners[0]).cross(p.corners[2] - p.corners[0]);
                    assert!(n.length() > f32::EPSILON, "{id} degenerate face");
                    for c in p.corners.iter().skip(3) {
                        let dist = (*c - p.corners[0]).dot(n.normalized_or(n)).abs();
                        assert!(
                            dist < 0.2,
                            "{id} unfold {} face corner off plane by {dist}",
                            sim.unfold
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn face_counts_in_output_match_the_solid() {
        let mut sim = make_sim();
        let expected = [
            ("cube", 6),
            ("tetrahedron", 4),
            ("octahedron", 8),
            ("pyramid", 5),
        ];
        for (id, faces) in expected {
            sim.trigger_action(id).expect("switch");
            assert_eq!(sim.output().scene.polygons.len(), faces, "{id} faces");
        }
        sim.trigger_action("cylinder").expect("cylinder");
        // 底面圆 + 36 个侧面条面 + 顶面圆。
        assert_eq!(sim.output().scene.polygons.len(), 2 + RIM_SEGMENTS);
        sim.trigger_action("cone").expect("cone");
        // 底面圆 + 扇形两个凸块（圆心角 > 180°）。
        assert_eq!(sim.output().scene.polygons.len(), 3);
        sim.trigger_action("sphere").expect("sphere");
        // 16 条橘子瓣 × 每瓣 6 段 + 2 个极帽。
        assert_eq!(sim.output().scene.polygons.len(), 16 * 6 + 2);
    }

    #[test]
    fn sphere_folds_back_onto_a_real_sphere_and_flattens_into_gores() {
        let mut sim = make_sim();
        sim.trigger_action("sphere").expect("sphere");
        let radius = 5.0_f32;
        // 折叠态：所有条面角点都在球面上（球心在 z = R）。
        assert_eq!(sim.unfold, 0.0);
        let center = Vec3::new(0.0, 0.0, radius);
        for p in &sim.output().scene.polygons {
            for c in &p.corners {
                let dist = (*c - center).length();
                assert!(
                    (dist - radius).abs() < 0.05,
                    "folded corner off sphere surface: {dist} vs {radius}"
                );
            }
        }
        // 展开态：橘子瓣在地面上排成一条横排（z ≈ 0，横向铺开超出球径）。
        sim.trigger_action("unfold_toggle").expect("unfold");
        run(&mut sim, 1.6);
        assert_eq!(sim.unfold, 1.0);
        let output = sim.output();
        let min_x = output
            .scene
            .polygons
            .iter()
            .flat_map(|p| p.corners.iter())
            .map(|c| c.x)
            .fold(f32::MAX, f32::min);
        let max_x = output
            .scene
            .polygons
            .iter()
            .flat_map(|p| p.corners.iter())
            .map(|c| c.x)
            .fold(f32::MIN, f32::max);
        assert!(
            max_x - min_x > 2.0 * radius,
            "gores spread wider than the sphere"
        );
        assert!(
            sim.output()
                .scene
                .polygons
                .iter()
                .all(|p| p.corners.iter().all(|c| c.z.abs() < 0.05))
        );
    }

    #[test]
    fn labels_stay_clear_of_every_shape_at_every_unfold_amount() {
        let mut sim = make_sim();
        for kind in ALL_KINDS {
            sim.trigger_action(kind.id()).expect("switch");
            for i in 0..=10 {
                sim.unfold = i as f32 / 10.0;
                let output = sim.output();
                // 名称标签（output 第一个 label）永远高于所有形状角点。
                let title = &output.scene.labels[0];
                let max_z = output
                    .scene
                    .polygons
                    .iter()
                    .flat_map(|p| p.corners.iter())
                    .map(|c| c.z)
                    .fold(f32::MIN, f32::max);
                assert!(
                    title.at.z > max_z + 1.5,
                    "{kind:?} unfold {}: title z {} vs shape top {max_z}",
                    sim.unfold,
                    title.at.z
                );
                // 展开图标签（unfold > 0.55 时出现）低于所有形状角点。
                if sim.unfold > 0.55 {
                    let net_label = output.scene.labels.last().expect("net label");
                    let min_y = output
                        .scene
                        .polygons
                        .iter()
                        .flat_map(|p| p.corners.iter())
                        .map(|c| c.y)
                        .fold(f32::MAX, f32::min);
                    assert!(
                        net_label.at.y < min_y - 1.5,
                        "{kind:?} unfold {}: net label y {} vs shape bottom {min_y}",
                        sim.unfold,
                        net_label.at.y
                    );
                }
            }
        }
    }

    #[test]
    fn edge_outlines_are_thin() {
        let mut sim = make_sim();
        for id in ["cube", "cylinder", "cone", "sphere"] {
            sim.trigger_action(id).expect("switch");
            for unfolded in [false, true] {
                if unfolded {
                    sim.trigger_action("unfold_toggle").expect("unfold");
                    run(&mut sim, 1.6);
                    assert_eq!(sim.unfold, 1.0);
                } else {
                    assert_eq!(sim.unfold, 0.0);
                }
                let output = sim.output();
                let edges: Vec<&Line> = output
                    .scene
                    .lines
                    .iter()
                    .filter(|l| l.color == EDGE_COLOR)
                    .collect();
                assert!(
                    !edges.is_empty(),
                    "{id} unfolded={unfolded} has no edge lines"
                );
                for line in edges {
                    assert!(
                        line.width > 0.0 && line.width <= 0.1,
                        "{id} unfolded={unfolded}: edge width {} should be thin (<= 0.1)",
                        line.width
                    );
                }
            }
        }
    }

    #[test]
    fn reset_restores_folded_cube_and_is_deterministic() {
        let mut a = make_sim();
        let mut b = make_sim();
        for sim in [&mut a, &mut b] {
            sim.trigger_action("unfold_toggle").expect("unfold");
        }
        run(&mut a, 1.6);
        run(&mut b, 1.6);
        assert_eq!(a.output(), b.output());
        a.reset(7);
        let fresh = make_sim();
        assert_eq!(a.output(), fresh.output());
        assert_eq!(a.kind, SolidKind::Cube);
        assert_eq!(a.unfold, 0.0);
        assert_eq!(readout(&a.output(), "展开状态 (state)"), "折叠");
        // Reset while an unfold is in flight cancels it: stays folded after stepping.
        a.trigger_action("unfold_toggle").expect("unfold");
        run(&mut a, 0.75);
        assert!(a.unfold > 0.0 && a.unfold < 1.0);
        a.reset(7);
        a.step(0.05);
        assert_eq!(a.unfold, 0.0);
        assert_eq!(readout(&a.output(), "展开状态 (state)"), "折叠");
        let before = a.time;
        a.step(f64::NAN);
        a.step(f64::INFINITY);
        a.step(-1.0);
        assert_eq!(a.time, before);
        assert_eq!(a.unfold, 0.0);
    }

    #[test]
    fn unfolding_cylinder_flattens_side_to_circumference_width() {
        let mut sim = make_sim();
        sim.trigger_action("cylinder").expect("cylinder");
        sim.trigger_action("unfold_toggle").expect("unfold");
        run(&mut sim, 1.6);
        assert_eq!(sim.unfold, 1.0);
        let flat_width = x_extent(&sim.output().scene);
        let circumference = std::f32::consts::TAU * 3.5;
        assert!(
            (flat_width - circumference).abs() < 1e-2,
            "flat side width {flat_width} vs 2πr {circumference}"
        );
        // 折叠状态横向跨度只有圆筒直径 2r（验证插值方向没有反转）。
        sim.trigger_action("unfold_toggle").expect("fold");
        run(&mut sim, 1.6);
        assert_eq!(sim.unfold, 0.0);
        let folded_width = x_extent(&sim.output().scene);
        assert!(
            (folded_width - 7.0).abs() < 1e-2,
            "folded tube width {folded_width} vs diameter 7.0"
        );
    }

    fn x_extent(scene: &Scene3D) -> f32 {
        let min_x = scene
            .polygons
            .iter()
            .flat_map(|p| p.corners.iter())
            .map(|c| c.x)
            .fold(f32::MAX, f32::min);
        let max_x = scene
            .polygons
            .iter()
            .flat_map(|p| p.corners.iter())
            .map(|c| c.x)
            .fold(f32::MIN, f32::max);
        max_x - min_x
    }

    #[test]
    fn every_solid_and_net_has_a_finite_floor_contact_shadow() {
        let mut sim = make_sim();
        for kind in ALL_KINDS {
            sim.trigger_action(kind.id()).unwrap();
            let folded = sim.output().scene;
            assert_eq!(folded.shadows.len(), 1, "{kind:?} folded");
            let shadow = folded.shadows[0];
            assert!(shadow.center.is_finite());
            assert!(shadow.radius_x.is_finite() && shadow.radius_x >= 0.4);
            assert!(shadow.radius_y.is_finite() && shadow.radius_y >= 0.4);
            assert_eq!(shadow.center.z, 0.0);
            assert_eq!(shadow.alpha, 90);
            // The shadow covers the XY extent of the emitted polygons.
            let min_x = folded
                .polygons
                .iter()
                .flat_map(|p| p.corners.iter())
                .map(|c| c.x)
                .fold(f32::INFINITY, f32::min);
            let max_x = folded
                .polygons
                .iter()
                .flat_map(|p| p.corners.iter())
                .map(|c| c.x)
                .fold(f32::NEG_INFINITY, f32::max);
            assert!((shadow.center.x - (min_x + max_x) * 0.5).abs() < 1e-4);
            assert!((shadow.radius_x - (max_x - min_x) * 0.525).abs() < 0.05);

            // Flat nets also keep a single finite shadow.
            run(&mut sim, 2.0);
            let flat = sim.output().scene;
            assert_eq!(flat.shadows.len(), 1, "{kind:?} unfolded");
            assert!(flat.shadows[0].center.is_finite());
            assert!(flat.shadows[0].radius_x.is_finite());
            // Re-fold for the next solid.
            sim.trigger_action("unfold_toggle").unwrap();
            run(&mut sim, 2.0);
        }
    }
}
