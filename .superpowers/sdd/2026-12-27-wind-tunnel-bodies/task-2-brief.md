# ### Task 2: 几何辅助库（放样 / NACA 翼型 / 物理凸块解耦 / 球极盖修复）

## Global Constraints（本任务同样适用）

- 只改 `crates/sci-sims/src/flow/bodies.rs` 与 `crates/sci-sims/src/flow/mod.rs`（以及 README 与台账）；不改 `body_sdf` / `drag_coefficient` / `wake_factor` / 粒子 / 涡街 / 激波 / 黑障计算逻辑（`BODY_SCALE` 只是把已算好的几何统一放大）。
- 不新增 `sci-core` 类型；逐面颜色只用现有 `Polygon.color`；不导入 glTF/贴图/新依赖。
- 每个渲染面必须是**平面凸多边形或三角形**（Newell 法线与顶点偏差 < 0.05，三角化保证平面）；面数预算：单个车辆渲染面 ≤ 420，全部 17 个试验件渲染面合计 ≤ 3200。
- 每个车辆 `parts`（物理凸块）非空、原点 `(0,0,0)` 在体内（`body_sdf < 0`）、`faces` 非空、`face_materials` 若为 `Some` 则长度 == `faces.len()`。
- 所有放大后的试验件顶点必须落在固定风洞内：|y| < 10、|z| < 10（半宽/半高 10，边长 20）。
- 科幻 IP 注记：白帝/超极希露芙/Mave 的名字或动作说明中必须出现「科幻」或「虚构」字样（白帝：科幻 IP 概念机；雪风：动画《战斗妖精雪风》虚构机体）。
- 验证三件套每个任务收尾全绿：`cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`。
- README 计数一律实测（本计划开工基线 405：app 39 / core 17 / sims 300 / viz 49）。

---

### Task 2: 几何辅助库（放样 / NACA 翼型 / 物理凸块解耦 / 球极盖修复）

**Files:** Modify `crates/sci-sims/src/flow/bodies.rs`

**Interfaces:**
- Produces:
  ```rust
  const LOFT_SEGMENTS: usize = 16;
  pub(crate) struct LoftSection { pub x: f32, pub half_w: f32, pub half_h: f32, pub z_center: f32 }
  fn loft_x(sections: &[LoftSection]) -> PartFaces; // 椭圆环沿 x 放样：相邻环四边若共面(<1e-4)用四边形，否则拆两个三角形；首尾用椭圆环多边形封口
  fn naca4_loop(thickness: f32, camber: f32, camber_pos: f32, n: usize) -> Vec<(f32, f32)>; // 闭合翼型环，x∈[0,1] 弦向、y 厚度，n 为每表面点数，首尾在尾缘相接（不重复点）
  pub(crate) struct AirfoilStation { pub x_le: f32, pub y: f32, pub z: f32, pub chord: f32 }
  fn wing_from_airfoil(loop_: &[(f32, f32)], root: AirfoilStation, tip: AirfoilStation) -> PartFaces; // 每环点对应 root→tip 的蒙皮拆三角形，两端面用翼型环多边形封口
  fn compound_with_physics(render_parts: Vec<PartFaces>, physics_blocks: Vec<PartFaces>) -> (Vec<Vec<Vec3>>, Vec<PartPlanes>); // faces 来自 render_parts，planes 来自 physics_blocks
  ```
- `sphere_mesh` 极盖改为 `lons` 个三角形（单一极点顶点 + 环上相邻两点），不再拼重复顶点多边形；简单立体分段：`prism_faces` 圆柱 16→24、`cone_faces` 圆锥 12→24、`sphere_mesh` 14×6 → 24×10（几何/物理语义不变：圆柱仍 r3 长 8，圆锥仍 −4.5..3.0 r3，球 SDF 仍精确半径 3）。
- `compound_parts` 保留给翼型（或内部委托 `compound_with_physics(parts.clone(), parts)`）。

**测试（钉死）：**
- `loft_faces_are_planar_and_convex`：三截面放样，每个面顶点数 ≥3、顶点到自身平面 < 0.05、投影到法线平面后为凸（叉积同号；三角形天然通过）。
- `naca4_loop_matches_thickness_and_is_closed`：`naca4_loop(0.12, 0.0, 0.4, 12)` 点数 24、最大 |y| 在 0.06±0.005、最大 x 与最小 x 分别接近 1.0 与 0.0（1e-3），无相邻重复点。
- `wing_from_airfoil_has_planar_triangles_and_taper`：根弦 2.0 梢弦 1.0、半展 4：存在三角形且全部平面；梢部顶点 y≈4、根≈0，梢端弦向跨度约为根的 1/2（容差 10%）。
- `compound_with_physics_ignores_render_faces_for_sdf`：渲染面片是远离原点（x=8..9）的盒子，物理块是 |x|≤2 的盒子；`body_sdf((6,0,0))` ≈ +4（物理块决定）、`(0,0,0)` 在体内。
- `sphere_mesh_polar_caps_have_no_degenerate_faces`：所有面 Newell 法线长度 > 1e-4 且面内无重复顶点（旧极盖会红）。

- [ ] RED（写测试先跑 `cargo test -p sci-sims bodies`）→ 实现 → GREEN（含既有 `profiles_cover_solids_and_vehicles` 与 `frontal_width_matches_geometry` 仍绿）。

---
