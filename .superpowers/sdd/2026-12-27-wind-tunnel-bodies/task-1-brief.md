# ### Task 1: 材质数据契约与渲染接线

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

### Task 1: 材质数据契约与渲染接线

**Files:**
- Modify: `crates/sci-sims/src/flow/bodies.rs`（`BodyProfile` 加字段 + `BodyMaterial` + `material_color`）
- Modify: `crates/sci-sims/src/flow/mod.rs`（`emit_body` 逐面上色）

**Interfaces:**
- Produces:
  ```rust
  #[derive(Debug, Clone, Copy, PartialEq, Eq)]
  pub enum BodyMaterial { Body, Glass, Tire, Light, Engine, Dark, StripeBlue, StripeRed }
  pub fn material_color(m: BodyMaterial) -> Rgba; // Body 以外的固定色；Body 由调用方用 profile.color
  pub struct BodyProfile { /* 既有字段不变 */ pub face_materials: Option<Vec<BodyMaterial>> }
  ```
- 固定色（`material_color`；`Body` 分支返回 `Rgba::rgb(0, 0, 0)` 且不被使用）：`Glass = rgb(30, 58, 95)`、`Tire = rgb(26, 26, 30)`、`Light = rgb(253, 224, 71)`、`Engine = rgb(100, 116, 139)`、`Dark = rgb(45, 55, 72)`、`StripeBlue = rgb(59, 130, 246)`、`StripeRed = rgb(239, 68, 68)`。
- `emit_body`：有 `face_materials` 且 `index < len` 时 `Body => self.body_color`、其余 `material_color(m)`；否则 `self.body_color`；最终仍 `translucent(color, 210)`。描边线不变。

- [ ] **Step 1: 写失败测试**（bodies.rs tests）
  - `material_colors_are_distinct`：7 个非 `Body` 材质的 RGB 两两不同，且都 ≠ `profiles()` 里所有车辆主色。
  - `materialized_profiles_align_with_faces`：`profiles()` 中凡 `face_materials.is_some()`，其长度 == `faces.len()`（当前恒为空过；后续任务变成真护栏）。
- [ ] **Step 2: 写失败测试**（flow/mod.rs tests）
  - `face_materials_color_the_rendered_polygons`：拿 `race_car`，直接把 `sim.body_body.face_materials = Some(vec![BodyMaterial::Tire; faces.len()])`，`output()` 断言试验件多边形颜色全为 `translucent(material_color(Tire), 210)`；再设回 `None` 断言全部为 `translucent(body_color, 210)`。先跑 `cargo test -p sci-sims flow` 确认 RED。
- [ ] **Step 3: 实现** 枚举、`material_color`、`BodyProfile.face_materials: Option<Vec<BodyMaterial>>`（14 个现有构造点全部填 `None`）、`emit_body` 逐面上色。
- [ ] **Step 4: 验证** —— 三件套全绿；bodies/flow 既有测试零改动。

---
