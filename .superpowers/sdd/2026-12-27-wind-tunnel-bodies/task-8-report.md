# Task 8 Report: 战斗妖精雪风两代（Super Sylph + Mave）

**Status:** DONE

## Files changed
- `/Users/weltgeist.ai/dev/yzak_adventure/science/crates/sci-sims/src/flow/bodies.rs`
- `/Users/weltgeist.ai/dev/yzak_adventure/science/crates/sci-sims/src/flow/mod.rs`
- 报告：`/Users/weltgeist.ai/dev/yzak_adventure/science/.superpowers/sdd/2026-12-27-wind-tunnel-bodies/task-8-report.md`

未改 README（Task 9）、`progress.md`、METADATA 文案（Task 9）、其他 crate / sim / 测试；未改 `body_sdf` / `drag_coefficient` / `wake_factor` / 粒子 / 涡街 / 激波 / 黑障逻辑；未改隧道线框 / 描边线。

---

## 1. 新增两个 profile（顺序：`baidi` → `super_sylph` → `mave` → `rocket`）

### 1.1 `super_sylph`（超极希露芙 FFR-31MR/D · 雪风前代）
- `id = "super_sylph"`
- `name = "超极希露芙 FFR-31MR/D (Super Sylph · 雪风前代)"`
- `color = Rgba::rgb(203, 213, 225)`、`cd_base = 0.42`、`nose_angle = Some(0.0)`、`streamline = 0.68`
- `face_materials = Some(...)`（5 种材质）、`planes = []`、`parts.len() = 4`
- 动作按钮（`ACTIONS` 15 → **17**，`baidi` 后 `rocket` 前）：
  - `label: "超极希露芙 (Super Sylph)"`
  - `description: "动画《战斗妖精雪风》中的虚构战机（雪风前代）：W 形翼（内段后掠 + 外段前掠）+ 翼面上方的发动机短舱"`

### 1.2 `mave`（雪风 FFR-41MR Mave · 雪风后继）
- `id = "mave"`
- `name = "雪风 FFR-41MR Mave (Mave · 雪风后继)"`
- `color = Rgba::rgb(226, 232, 240)`、`cd_base = 0.38`、`nose_angle = Some(0.0)`、`streamline = 0.82`
- `face_materials = Some(...)`（5 种材质）、`planes = []`、`parts.len() = 4`
- 动作按钮：
  - `label: "雪风 FFR-41MR Mave"`
  - `description: "动画《战斗妖精雪风》中的虚构战机（雪风后继）：无垂尾、前掠可折翼、机身四周 4 个进气口、双发二维矢量喷口"`

---

## 2. 渲染面数 / 材质

| Profile | 渲染面数 | 物理块 | 材质种数 | 最大平面偏差（Newell，缩放后） |
|---|---:|---:|---:|---:|
| super_sylph | **301** | 4 | 5 | 2.384e-6 |
| mave | **247** | 4 | 5 | 2.101e-6 |
| **合计新增** | **548** | | | |

**全部 17 个 profile 渲染面合计：3145**（2597 + 548）≤ 3200（余量 55 面）。

### 2.1 Super Sylph 材质分解（301 面）
| 材质 | 面数 | 部位 |
|---|---:|---|
| Body | 194 | 机身放样 74、内段主翼 36、外段主翼 28、腹鳍 20、短舱×2 36 |
| Glass | 25 | 风挡 8 + 主气泡 17 |
| Dark | 38 | 座舱舱框 8、短舱挂架 12、喷口内腔×2 18 |
| StripeBlue | 28 | 双垂尾×2（14/片） |
| Engine | 16 | 短舱尾喷口外套×2（8/侧） |

### 2.2 Mave 材质分解（247 面）
| 材质 | 面数 | 部位 |
|---|---:|---|
| Body | 146 | 机身放样 74、前掠主翼 44、左右进气道外壳 14、机背进气口 7、机腹进气口 7 |
| Dark | 56 | 座舱舱框 8、左右进气道内壁 14、机背内壁 7、机腹内壁 7、喷口内腔×2 18、机头传感器窗 2 |
| Glass | 25 | 风挡 8 + 主气泡 17 |
| Engine | 16 | 二维喷口外套×2（8/侧） |
| StripeRed | 4 | 机身前段两肩各 1 + 中后段两肩各 1 |

---

## 3. 几何部件清单与尺寸（放大前基准坐标；最终 ×1.35）

### 3.1 Super Sylph FFR-31MR/D

#### 机身 / 机头（Body，74 面）
- `loft_x_segments(&sylph_body_sections, 12)`：椭圆截面（指数 2）12 周向段，7 截面（**w/h 恒 1.25** 保证相邻环共面四边形），6 带 ×12 = 72 面 + 首尾封口 2 = 74 面。
- 截面 `(x, half_w, half_h = half_w/1.25, z_center)`：
  - `(-5.30, 0.030, 0.024, 0.00)` 长尖鼻
  - `(-4.75, 0.200, 0.160, 0.00)`
  - `(-3.90, 0.400, 0.320, 0.02)`
  - `(-2.60, 0.550, 0.440, 0.05)`
  - `(-0.60, 0.640, 0.512, 0.08)` 最大半宽 0.640
  - `(1.90, 0.600, 0.480, 0.06)`
  - `(4.30, 0.380, 0.304, 0.04)` 尾锥

#### 分块 Glass 座舱盖（25 Glass + 8 Dark）
- 8 周向段、半宽/半高恒 0.75：
  - 风挡 Glass：`x −3.95 (h 0.060, zc 0.33) → −3.55 (h 0.200, zc 0.44)`，去两端封口 → 8 面。
  - Dark 舱框环：`x −3.55 (h 0.210, zc 0.45) → −3.48 (h 0.214, zc 0.46)`，去两端封口 → 8 面。
  - 主气泡 Glass：`−3.48 (h 0.214, zc 0.46) → −2.45 (h 0.360, zc 0.55；顶 z≈0.91) → −1.30 (h 0.110, zc 0.44)`，去前端封口、保留尾封口 → 17 面。

#### W 形主翼 ×2（Body，内 18 + 外 14 = 32 面/侧 = 64 面）
- **内段（后掠）**：`naca4_loop(0.07, 0.0, 0.4, 4)`（NACA 0007，8 点闭环，18 面/段）+ `wing_from_airfoil`。
  - 根：`x_le = −0.20, y = ±0.50, z = 0.02, chord = 3.00`（后缘 x=2.80）
  - 转折/翼中：`x_le = 1.10, y = ±2.20, z = 0.00, chord = 1.90`（后缘 x=3.00）
  - 前缘后掠 = `atan(1.30 / 1.70)` = **37.4°**
- **外段（前掠）**：`naca4_loop(0.07, 0.0, 0.4, 3)`（NACA 0007，6 点闭环，14 面/段）+ `wing_from_airfoil`。
  - 根（与内段翼梢重合）：`x_le = 1.10, y = ±2.20, z = 0.00, chord = 1.90`
  - 翼梢：`x_le = −0.90, y = ±4.60, z = 0.10, chord = 0.95`（后缘 x=0.05）
  - 前缘**前掠** = `atan(2.00 / 2.40)` = **39.8°**（翼梢前缘比翼中靠前 2.00）
- 翼尖可见厚度：翼尖剖面 z 跨度 ≈ 0.0665 base = 0.090 world（非零厚度、圆前缘尖后缘）。

#### 双垂尾 ×2（StripeBlue，14 面/片 = 28 面）
- `naca4_loop(0.05, 0.0, 0.4, 3)`（NACA 0005，14 面/片）+ `wing_from_airfoil`。
- 根：`x_le = 2.05, y = ±0.42, z = 0.18, chord = 1.15`；尖：`x_le = 2.85, y = ±0.88, z = 2.00, chord = 0.68`。
- 后掠 ≈ 35.6°，根弦/根高点经解析验算均落在机身截面内（无悬空）。

#### 腹鳍 ×2（Body，10 面/片 = 20 面）
- `naca4_loop(0.05, 0.0, 0.4, 2)`（NACA 0005 4 点菱形，10 面/片）+ `wing_from_airfoil`。
- 根：`x_le = 2.05, y = ±0.26, z = −0.24, chord = 0.95`；尖：`x_le = 2.85, y = ±0.66, z = −1.15, chord = 0.55`。

#### 翼面上方双发短舱 ×2（Body，18 面/侧 = 36 面）
- `loft_x_segments(..., 8)`，3 截面、w/h 恒 0.857，`z_center = 1.05`，整体平移 `y = ±1.00`：
  - `(-1.00, half_h 0.163 / half_w 0.140)`
  - `(0.60, half_h 0.350 / half_w 0.300)` → z 范围 **0.70..1.40**
  - `(3.30, half_h 0.303 / half_w 0.260)`
- 短舱顶点实际 z 范围：**0.70..1.40 base = 0.945..1.890 world**；测试实测短舱/挂架区域 `raised_min_z = 0.945 world > 0.5·scale = 0.675`（144 个顶点）。

#### 短舱挂架薄板 ×2（Dark，6 面/侧 = 12 面）
- `extrude_xz([(-0.30, 0.02), (1.80, 0.02), (1.50, 0.76), (0.00, 0.76)], half_y 0.04, y_center ±1.00)`。
- 下缘 z=0.02 埋入机翼上表面，上缘 z=0.76 埋入短舱底部（短舱底 0.70）。

#### 短舱尾喷口 ×2（Engine 16 + Dark 18）
- 8 周向段、与短舱同 w/h 比 0.857、`z_center = 1.05`、平移 `y = ±1.00`：
  - Engine 外套：`x 3.15 (half_h 0.255) → 3.85 (half_h 0.300)`，去两端封口 → 8 面/侧。
  - Dark 内腔：`x 3.35 (half_h 0.200) → 3.83 (half_h 0.270)`，去尾端封口、保留前端喉道封口 → 9 面/侧。

#### 物理凸块 `parts`（4 个，独立于渲染）
1. 机身粗圆柱：`cylinder_x_at(0.48, −3.60, 3.90, 10, 0.0, 0.05)`。
2. W 翼薄板（凸六边形）：`extrude_xy([(-0.90,-4.60),(0.05,-4.60),(2.80,-0.50),(2.80,0.50),(0.05,4.60),(-0.90,4.60)], z −0.10..0.14)`。
3. 右短舱盒：右短舱封闭放样体（`.clone()`）。
4. 左短舱盒：左短舱封闭放样体（`.clone()`）。

原点 `(0,0,0)` 在机身粗圆柱内：`body_sdf(0) = −0.549` (< 0)。

#### 总体尺寸（实测）
- 基准（放大前）：x **−5.300..4.300**（长 9.600），y **±4.600**（翼展 9.200），z **−1.155..2.004**（总高 3.159）。
- 世界（×1.35）：长 **12.960** × 宽 **12.424** × 高 **4.265**；`frontal_width(0,0) = 12.424`、`frontal_height(0,0) = 4.265`。
- **W 翼前掠断言实测**：`min_x(y = 2.0·scale) = 1.279 world`，翼梢 `y > 4.0·scale` 最小 x = **−1.215 world**（−1.215 < 1.279 ✓，差值 2.494）。
- 45° 偏航/俯仰四组合全部顶点 |y|、|z| < 10 ✓。

### 3.2 Mave FFR-41MR

#### 机身 / 机头（Body，74 面）
- `loft_x_segments(&mave_body_sections, 12)`：椭圆截面 12 周向段，7 截面（**w/h 恒 1.35**），6 带 ×12 + 2 封口 = 74 面。
- 截面 `(x, half_w, half_h = half_w/1.35, z_center)`：
  - `(-5.40, 0.030, 0.022, 0.00)` 尖削机头
  - `(-4.85, 0.200, 0.148, 0.00)`
  - `(-3.90, 0.440, 0.326, 0.03)`
  - `(-2.20, 0.620, 0.459, 0.06)`
  - `(0.40, 0.700, 0.519, 0.07)` 最大半宽 0.700
  - `(2.60, 0.640, 0.474, 0.05)`
  - `(4.20, 0.400, 0.296, 0.03)`

#### 分块 Glass 座舱盖（25 Glass + 8 Dark）
- 8 周向段、w/h 恒 0.75：
  - 风挡 Glass：`x −4.10 (h 0.060, zc 0.32) → −3.68 (h 0.200, zc 0.44)`，8 面。
  - Dark 舱框：`x −3.68 (h 0.210, zc 0.45) → −3.61 (h 0.214, zc 0.46)`，8 面。
  - 气泡 Glass：`−3.61 (h 0.214, zc 0.46) → −2.55 (h 0.360, zc 0.55；顶 z≈0.91) → −1.55 (h 0.110, zc 0.44)`，17 面。

#### 前掠主翼 ×2（Body，22 面/侧 = 44 面）
- `naca4_loop(0.06, 0.0, 0.4, 5)`（NACA 0006，10 点闭环，22 面/翼）+ `wing_from_airfoil`。
- 根：`x_le = −1.30, y = ±0.62, z = 0.02, chord = 3.40`（后缘 x=2.10）
- 翼梢：`x_le = −2.90, y = ±4.40, z = 0.28, chord = 0.95`（后缘 x=−1.95）
- 前掠角 = `atan(1.60 / 3.78)` = **22.9°**；上反角 = `atan(0.26 / 3.78)` = **3.94°**；翼尖 z 最大 0.308 base = 0.416 world。

#### 左右半埋式进气口 ×2（Body 14 + Dark 14）
- 6 周向段、超椭圆 n = 3.0、w/h 恒 1.30，平移 `y = ±0.52`：
  - 外壳 Body：`x −2.65 (w 0.140 / h 0.1077, zc −0.04) → −1.95 (w 0.260 / h 0.200, zc −0.06)`，打开前端、保留尾封口 → 7 面/侧。
  - Dark 内壁 + 喉道：`x −2.63 (w 0.128 / h 0.0985, zc −0.04) → −2.15 (w 0.185 / h 0.1423, zc −0.056)`，打开前端、保留喉道封口 → 7 面/侧。

#### 机背 / 机腹进气口 ×2（Body 14 + Dark 14）
- 6 周向段、n = 3.0、w/h 恒 1.30，`z_center` 乘以 `z_sign = ±1`：
  - 外壳 Body：`x −2.55 (w 0.150 / h 0.1154, zc ±0.48) → −1.65 (w 0.270 / h 0.2077, zc ±0.50)`，打开前端 → 7 面/个；实际 z 顶 0.708 base = 0.956 world（不触发无垂尾测试阈值 1.2·scale = 1.62）。
  - Dark 内壁 + 喉道：`x −2.53 (w 0.138 / h 0.1062, zc ±0.48) → −1.85 (w 0.200 / h 0.1538, zc ±0.50)`，打开前端 → 7 面/个。

#### 双发二维扁平矢量喷口 ×2（Engine 16 + Dark 18）
- 超椭圆 **n = 4.0**、8 周向段、w/h 恒 2.0、`z_center = 0.03`、平移 `y = ±0.30`：
  - Engine 外套：`x 3.30 (w 0.200 / h 0.100) → 4.65 (w 0.270 / h 0.135)`，去两端封口 → 8 面/侧。
  - Dark 内腔：`x 3.55 (w 0.150 / h 0.075) → 4.63 (w 0.230 / h 0.115)`，去尾端封口、保留喉道封口 → 9 面/侧。

#### StripeRed 条纹（4 面）与 Dark 传感器窗（2 面）
- `loft_patch`（lift 1.015）：
  - 前段：机身 S2→S3 段 t 0.25..0.65，φ 0.55..0.90 / 镜像 [π−0.90, π−0.55]。
  - 后段：机身 S4→S5 段 t 0.15..0.55，φ 0.45..0.80 / 镜像 [π−0.80, π−0.45]。
  - 机头传感器窗：S1→S2 段 t 0.10..0.55，φ 0.10..0.34 / 镜像。

#### 物理凸块 `parts`（4 个，独立于渲染）
1. 机身粗圆柱：`cylinder_x_at(0.50, −3.90, 4.00, 10, 0.0, 0.06)`。
2. 前掠翼薄板（凸六边形）：`extrude_xy([(-2.90,-4.40),(-1.95,-4.40),(2.10,-0.62),(2.10,0.62),(-1.95,4.40),(-2.90,4.40)], z −0.10..0.14)`。
3. 右二维喷口盒：封闭 2 截面超椭圆 n=4 放样（含前后封口，`y = +0.30`）。
4. 左二维喷口盒：同上 `y = −0.30`。

原点 `(0,0,0)` 在机身粗圆柱内：`body_sdf(0) = −0.561` (< 0)。

#### 总体尺寸（实测）
- 基准（放大前）：x **−5.400..4.650**（长 10.050），y **±4.402**（翼展 8.804），z **−0.689..0.910**（总高 1.599）。
- 世界（×1.35）：长 **13.568** × 宽 **11.885** × 高 **2.158**；`frontal_width(0,0) = 11.885`、`frontal_height(0,0) = 2.158`。
- **前掠断言实测**：`min_x(y = 1.0·scale) = −1.972 world`，翼梢 `y > 4.0·scale` 最小 x = **−3.915 world**（−3.915 < −1.972 ✓，差值 1.943）。
- **无垂尾断言实测**：`z > 1.2·scale (1.62)` 且 `|y| < 0.4·scale (0.54)` 的顶点数 = **0**；整机最高 z = 1.229 world（座舱气泡顶，0.910 base）。
- 45° 偏航/俯仰四组合全部顶点 |y|、|z| < 10 ✓。

---

## 4. 测试更新

`bodies.rs`：
- `profiles_cover_solids_and_vehicles`：15 → **17** 个 id，新增 `super_sylph`、`mave`（`baidi` 后、`rocket` 前）。
- `vehicle_profiles_are_built_from_convex_planar_blocks`：循环列表加入 `super_sylph`、`mave`（列表现含 `race_car, van, airliner, f16, j20, baidi, super_sylph, mave, rocket, airfoil`）。
- 新增测试辅助 `min_x_at_y` / `min_x_at_abs_y`（截面 y = 目标值与面边交点的最小 x；因 `wing_from_airfoil` 只有翼根/翼梢两排顶点，中间展向位置需按边插值取截面）。
- 新增钉死测试 **`super_sylph_has_w_wing_and_raised_nacelles`**：
  - `profiles()` 中 `baidi < super_sylph < mave < rocket`；
  - `name` 含「超极希露芙」；动作 label 含「超极希露芙」、description 含「虚构」；
  - `face_materials` 与 `faces` 对齐且材质种数 ≥ 4；面数 ≤ 420；所有面 `assert_planar_convex`；
  - W 形翼：`min_x_at_abs_y(2.0·scale) = 1.279` > 翼梢 `y > 4.0·scale` 最小 x `−1.215` ✓；
  - 短舱架在翼面上方：y∈(0.6,1.5)·scale、x∈(−2.0,3.0)·scale、z>0.25·scale 的 144 个顶点最低 z = 0.945 > 0.5·scale = 0.675 ✓；
  - 原点在体内；45° 偏航/俯仰四组合顶点在风洞内；全部 17 个 profile 渲染面合计 ≤ 3200。
- 新增钉死测试 **`mave_is_tailless_forward_swept`**：
  - `name` 含「Mave」；动作 label 含「Mave」、description 含「虚构」；
  - 面数 ≤ 420；所有面 `assert_planar_convex`；
  - 前掠：`min_x_at_abs_y(1.0·scale) = −1.972` > 翼梢 `y > 4.0·scale` 最小 x `−3.915` ✓；
  - 无垂尾：`z > 1.2·scale && |y| < 0.4·scale` 顶点数 == 0 ✓；
  - 材质含 `Dark` 与 `StripeRed`；`face_materials.len() == faces.len()`；
  - 原点在体内；45° 偏航/俯仰四组合顶点在风洞内。

`mod.rs`：
- `ACTIONS` 数组 15 → **17**，在 `baidi` 后、`rocket` 前新增 `super_sylph`、`mave` 两个动作。
- `metadata_declares_physics_fluid_sim`：`actions().len()` 15 → **17**，并断言存在 `super_sylph` 与 `mave` 动作。
- `body_switch_actions_cover_all_test_bodies`：加入 `("super_sylph", "超极希露芙")`、`("mave", "Mave")`（`baidi` 后、`rocket` 前）。
- `supersonic_output_stays_bounded_for_every_body`：id 列表加入 `"super_sylph"`、`"mave"`。
- `output_stays_finite_across_bodies_angles_and_winds`：id 列表加入 `"super_sylph"`、`"mave"`。

---

## 5. TDD 证据（RED → GREEN）

### RED（先写测试，未实现 profile / action）
- `cargo test -p sci-sims --lib flow::bodies::tests::super_sylph`：
  `panicked at crates/sci-sims/src/flow/bodies.rs:3858:14: super_sylph`（`ids.position("super_sylph").expect(...)` 失败：profile 尚不存在）。
- `cargo test -p sci-sims --lib flow::bodies::tests::mave`：
  `panicked at crates/sci-sims/src/flow/bodies.rs:2968:32: missing profile mave`。
- 更新后的 `profiles_cover_solids_and_vehicles` / `body_switch_actions_cover_all_test_bodies` / `metadata_declares_physics_fluid_sim` 同样因缺两个 id 与动作必红。

### 实现中调试（记录）
- 首轮 GREEN 除 `vehicle_profiles_are_built_from_convex_planar_blocks` 外全绿：Mave 远点 `(25,0,0)` 的 SDF 报 `−0.586`（应 > 0）。
  - 定位：Mave 物理喷口盒最初直接复用渲染用 `mave_nozzle_r`，而渲染喷口外壳为露出尾喷口移除了前后封口；开放圆台侧面半空间在 +x 远端无界（外扩斜面法线带 −x 分量），导致 `(25,0,0)` 仍判在「体内」。
  - 修复：物理块改用独立的**封闭**2 截面超椭圆 n=4 放样盒（含前后封口），`mave_nozzle_block(±0.30)`；渲染喷口不变（247 面不变）。Super Sylph 物理块用的是带封口的短舱，无此问题。
  - 修复后 `vehicle_profiles_are_built_from_convex_planar_blocks` 通过。

### GREEN
- 新测试 `super_sylph_has_w_wing_and_raised_nacelles`：**ok**（301 面 / 5 材质 / 4 物理块；W 翼前掠差值 2.494 world；短舱区 144 顶点最低 z 0.945 > 0.675；45° 隧道与总面数 3145 ≤ 3200 均通过）。
- 新测试 `mave_is_tailless_forward_swept`：**ok**（247 面 / 5 材质 / 4 物理块；前掠差值 1.943 world；高 z 中线顶点 0；含 Dark 与 StripeRed）。
- 既有测试全部保持绿：`profiles_cover_solids_and_vehicles`、`vehicle_profiles_are_built_from_convex_planar_blocks`、`body_switch_actions_cover_all_test_bodies`、`metadata_declares_physics_fluid_sim`、`baidi_is_fictional_stealth_fighter_with_swept_wings` 等。

---

## 6. 验证输出（最终）

- `cargo fmt --all -- --check` → **FMT_OK**
- `cargo clippy -p sci-sims --all-targets -- -D warnings` → **Finished**（0 warning）
- `cargo clippy --workspace --all-targets -- -D warnings` → **Finished**（0 warning）
- `cargo test -p sci-sims flow` → **50 passed; 0 failed**（原 48 + 新增 2；330 total sims tests 中 flow 50）
- `cargo test --workspace` → 全部绿：
  - sci-app: **40 passed**
  - sci-core: **17 passed**
  - sci-sims: **330 passed**
  - sci-viz: **58 passed**
  - 合计 **445 passed; 0 failed**（doc-tests 0）

---

## 7. 偏差 / 实现说明

1. **两类喷口造型**：Super Sylph 短舱尾喷口为圆形 8 段放样（与短舱 0.857 w/h 比一致）；Mave 二维矢量喷口沿用白帝的超椭圆 n=4、w/h=2.0 宽扁盒（Engine 外套 + Dark 内腔/喉道），外观比直角矩形盒更接近二维收敛喷口，也符合 brief「扁矩形盒或低-n 超椭圆放样」的说明。
2. **Mave 物理喷口盒使用独立封闭块**（见 §5 调试）。该封闭块与渲染喷口外套尺寸相同，仅多了前后封口，不改变 SDF 外形。
3. **Mave 机背/机腹进气口**以 z=0 为轴上下镜像（`z_center` × ±1），结构对称；实际位置略高于/低于机身椭圆中心（机身 zc≈0.05），外凸约 0.11–0.24 base，可见 4 个进气口。
4. **Super Sylph 垂尾与腹鳍根弦缩短**（垂尾根弦 1.15、腹鳍根弦 0.95）并降低垂尾根 z 至 0.18，使翼根全部埋入逐渐收窄的后机身（解析验算后缘/前缘/最大厚度点均在机身椭圆截面内），避免悬空；垂尾仍高 2.00 base（世界 z=2.70），外观修长。
5. **Super Sylph W 翼建模为两段独立翼面**（内段根→转折点、外段转折点→翼梢，转折点站位完全重合），非单一连续网格；翼面厚度为对称 NACA 0007（外段 n=3 采样省面）。前掠/后掠角见 §3.1。
6. **Mave 主翼前掠 22.9°**（真实设定为中等前掠），上反 3.94°；NACA 0006 对称翼型，n=5 采样，翼尖可见厚度约 0.057 base = 0.077 world。
7. **翼面测试的截面取法**：`wing_from_airfoil` 只在翼根/翼梢各放一圈翼型点（中间展向无顶点），因此测试用面边与平面 `y = target` 的交点求最小 x（`min_x_at_y` / `min_x_at_abs_y`），满足 brief「外段前掠：y>4.0·scale 的最小 x < y≈2.0·scale 处的最小 x」与「前掠：y>4.0·scale 的最小 x < y≈1.0·scale 的最小 x」的语义。
8. **面数分配**：两架合计 548 ≤ 603（Super Sylph 301、Mave 247），全部 17 个 profile 合计 3145 ≤ 3200。
9. **未做视觉截图验证**：本机终端无截图权限；按仓库惯例依赖几何/材质/平面凸/尺寸/W 翼与无垂尾方向断言 / 隧道/全 workspace 测试验证。
10. **METADATA 文案**：按 brief 本任务只做 profile + 动作按钮；`METADATA.summary/hint/note` 的雪风枚举更新留给 **Task 9**。

## 8. 风险 / 关注点
- 新增两个 profile 后共 17 个，全部渲染面 3145（距 3200 仅 55 面余量）；若后续任务继续加面需先削减旧件或新件面数。
- Mave 无垂尾测试阈值 `z > 1.2·scale` 目前座舱顶为 1.229 world（0.910 base，低于阈值 1.62 world），余量充足；若后续加高座舱需注意该断言。
- Mave 机腹进气口下探到 z=-0.689 base（世界 -0.930），俯仰旋转仍远在 ±10 隧道内。
- Super Sylph 翼上短舱/挂架区域测试筛选条件（y∈(0.6,1.5)·scale、x∈(−2.0,3.0)·scale、z>0.25·scale）依赖当前短舱/挂架/垂尾几何位置；如后续移动短舱需同步调整该筛选窗。
