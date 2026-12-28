# Task 7 Report: 白帝空天战机（新试验件）

**Status:** DONE

## Files changed
- `/Users/weltgeist.ai/dev/yzak_adventure/science/crates/sci-sims/src/flow/bodies.rs`
- `/Users/weltgeist.ai/dev/yzak_adventure/science/crates/sci-sims/src/flow/mod.rs`
- 报告：`/Users/weltgeist.ai/dev/yzak_adventure/science/.superpowers/sdd/2026-12-27-wind-tunnel-bodies/task-7-report.md`

未改 README、`progress.md`、其他 crate / sim / 测试；未改 `body_sdf` / `drag_coefficient` / `wake_factor` / 粒子 / 涡街 / 激波 / 黑障逻辑；未改隧道线框 / 涡旋箭头 / 烟雾线 / 描边线宽度（`emit_body` 描边已是 Task 5 的 0.07，无需再改）。

---

## 1. 新增 profile `baidi`

按 brief 定义原样落位（`profiles()` 中 `j20` 之后、`rocket` 之前）：

- `id = "baidi"`
- `name = "白帝空天战机 (Baidi space fighter · 科幻概念)"`
- `color = Rgba::rgb(203, 213, 225)`（实测存储为 `Rgba { r: 203, g: 213, b: 225, a: 255 }`）
- `cd_base = 0.40`、`nose_angle = Some(0.0)`、`streamline = 0.8`
- `face_materials = Some(...)`（5 种材质）、`planes = []`、`parts.len() = 4`
- 动作按钮（`ACTIONS` 数组 14 → **15**，`j20` 后 `rocket` 前）：
  - `id: "baidi"`
  - `label: "白帝空天战机 (Baidi · 科幻概念)"`
  - `description: "南天门计划科幻 IP 概念机（虚构，不是真实装备）：可变后掠翼 + 隐身棱线机身 + 外倾双垂尾"`
- METADATA 的 `summary` / `hint` 枚举名更新**按 brief 留给 Task 9**，本任务未动。

---

## 2. 渲染面数 / 材质

**白帝渲染面：326**（目标 ~300、≤330；硬上限 ≤420）  
**全部 15 个 profile 渲染面合计：2597**（2271 + 326）≤ 3200，留给 Task 8（超极希露芙 + Mave）**603 面**（约 301/件）。

| 材质 | 面数 | 部位 |
|---|---|---|
| Body | 223 | 机身放样 86、鸭翼 28、主翼 52、垂尾 36、进气道外壳 14、机背整流脊 7 |
| Dark | 58 | 座舱舱框 8、翼根转轴整流块 16、喷口内腔×2 18、进气道内壁×2 14、机头传感器窗 2 |
| Glass | 25 | 风挡 8 + 主座舱气泡 17 |
| Engine | 16 | 双发二维扁喷口外套×2（8×2） |
| StripeRed | 4 | 机身前段两肩各 1 + 中后段两肩各 1 |

- `face_materials.len() == faces.len() == 326`；5 种材质（≥4）。
- `assert_planar_convex` 全部通过；最大平面偏差（Newell，缩放后）**6.32e-6**。

---

## 3. 几何部件清单与尺寸（放大前基准坐标；最终 ×1.35）

### 3.1 机身 / 机头（Body，86 面）
- `loft_x_super(&baidi_body_sections, 12, 3.0)`：超椭圆指数 **n = 3.0**（宽扁隐身棱线截面），12 周向段，8 截面，**w/h 恒 1.62**（保证相邻环共面四边形，7 带 ×12 = 84 面 + 首尾封口 2 = 86 面）。
- 截面 `(x, half_w, half_h = half_w/1.62, z_center)`：
  - `(-5.40, 0.030, 0.0185, 0.00)` 菱形尖鼻（非零鼻尖半径）
  - `(-4.95, 0.210, 0.1296, 0.00)`
  - `(-4.15, 0.500, 0.3086, 0.02)`
  - `(-2.90, 0.640, 0.3951, 0.04)`
  - `(-1.20, 0.780, 0.4815, 0.05)`
  - `(1.00, 0.840, 0.5185, 0.05)` 最大半宽 0.840
  - `(2.70, 0.800, 0.4938, 0.04)`
  - `(4.20, 0.500, 0.3086, 0.02)` 尾锥
- 机头两侧 Dark 传感器窗：`loft_patch_super`（lift 1.015，n = 3.0），x ≈ −4.87..−4.43，φ 0.10..0.34 rad 与镜像，各 1 面（2 面）。

### 3.2 分块 Glass 座舱盖（25 Glass + 8 Dark）
- 8 周向段，半宽/半高比 0.75：
  - 风挡 Glass：`x −4.05 (h 0.060, zc 0.30) → −3.66 (h 0.205, zc 0.44)`，去两端封口 → 8 面。
  - Dark 舱框环：`x −3.66 (w 0.1635 / h 0.218, zc 0.44) → −3.59 (w 0.1665 / h 0.222, zc 0.45)`，去两端封口 → 8 面。
  - 主气泡 Glass：`−3.59 (h 0.222, zc 0.45) → −2.50 (h 0.408, zc 0.55；顶 z ≈ 0.958) → −1.35 (h 0.110, zc 0.42)`，去前端封口、保留尾封口 → 17 面。

### 3.3 鸭翼 ×2（Body，14 面/侧 = 28 面）
- `naca4_loop(0.05, 0.0, 0.4, 3)`（NACA 0005，6 点闭环，14 面/翼）+ `wing_from_airfoil`。
- 根：`x_le = −2.85, y = ±0.48, z = 0.16, chord = 1.45`；尖：`x_le = −1.80, y = ±1.75, z = 0.10, chord = 0.55`。
- 后掠 ≈ 39.6°，梢根比 0.379，根段埋入机头肩部。

### 3.4 可变后掠主翼 ×2（Body，26 面/侧 = 52 面）
- `naca4_loop(0.07, 0.0, 0.4, 6)`（**NACA 0007**，7% 相对厚度，12 点闭环，24 蒙皮三角 + 根/尖翼型封口 = 26 面/翼）+ `wing_from_airfoil`。
- 根：`x_le = −1.60, y = ±0.76, z = 0.00, chord = 3.65`；尖：`x_le = 1.30, y = ±4.80, z = −0.04, chord = 1.00`。
- 前缘后掠 = `atan(2.90 / 4.04)` = **35.66°**（中间位置 ~35°）；后缘根 x = 2.05 → 尖 x = 2.30；梢根比 0.274。
- 翼尖可见厚度：翼尖剖面 z 跨度 **0.0693 base = 0.0936 world**（非零厚度，前缘圆后缘尖）。
- 翼面三角（|y| > 2.4·scale 的 Body 三角）：**48 个**（左右各 24）。

### 3.5 翼根转轴整流块 ×2（Dark，8 面/侧 = 16 面）
- `loft_x_segments` 6 段，2 截面：`x −0.55 (w 0.22 / h 0.11, zc 0.08) → 0.25 (w 0.18 / h 0.09, zc 0.08)`，平移到 `y = ±0.98`，覆盖翼根约 6%–69% 弦长、标示可变后掠翼转轴位置。

### 3.6 外倾双垂尾 ×2（Body，18 面/侧 = 36 面）
- `naca4_loop(0.06, 0.0, 0.4, 4)`（NACA 0006，8 点闭环，18 面/翼）+ `wing_from_airfoil` 沿外倾轴直接放样。
- 根：`x_le = 1.95, y = ±0.54, z = 0.28, chord = 1.40`（后缘 x = 3.35）；尖：`x_le = 3.05, y = ±1.275, z = 2.30, chord = 0.72`。
- 外倾角 = `atan(0.735 / 2.02)` = **19.99°**（≈ 20°）。
- 垂尾根 8/8 顶点解析验算均落在机身 n = 3 超椭圆内（`|y/w|³ + |(z−zc)/h|³` = 0.363..0.741 < 1）。
- 高 z 测试（world z > 1.5·scale = 2.025）：64 顶点（y 正 32 / 负 32），最小 |y| = **1.697 world** (1.257 base) > 0.9·scale = 1.215 world，余量 0.482 world；最高点 z = 3.114 world (2.307 base)。

### 3.7 双发二维扁喷口 ×2（Engine 16 + Dark 18）
- 超椭圆 **n = 4.0**、8 周向段、w/h 恒 2.0（宽扁二维喷口），平移至 `y = ±0.42, zc = 0.12`：
  - Engine 外套：`x 3.55 (w 0.28 / h 0.14) → 4.65 (w 0.36 / h 0.18)`，去两端封口 → 8 面/侧。
  - Dark 内腔：`x 3.85 (w 0.20 / h 0.10) → 4.63 (w 0.31 / h 0.155)`，去尾端封口、保留喉道封口 → 9 面/侧。

### 3.8 半埋式两侧进气道 ×2（Body 14 + Dark 14）
- 超椭圆 n = 3.0、6 周向段、w/h 恒 1.35，平移至 `y = ±0.56`：
  - 外壳：`x −2.60 (w 0.140 / h 0.1037, zc −0.14) → −1.95 (w 0.240 / h 0.1778, zc −0.18)`，打开前端、保留尾封口 → 7 面/侧。
  - Dark 内壁 + 喉道：`x −2.58 (w 0.128 / h 0.0948, zc −0.14) → −2.10 (w 0.170 / h 0.1259, zc −0.168)`，打开前端、保留喉道封口 → 7 面/侧。

### 3.9 机背整流脊（Body，7 面）
- `loft_x_segments` 6 段：`x −1.25 (w 0.168 / h 0.07, zc 0.54) → 2.30 (w 0.144 / h 0.06, zc 0.52)`（w/h 恒 2.4），去前端封口 → 7 面。

### 3.10 StripeRed 标识面（4 面）
- `loft_patch_super`（lift 1.015，n = 3.0），左右对称各 1 面：
  - 前段：机身 S4→S5 段 t 0.18..0.68，φ 0.50..0.84 / 镜像。
  - 后段：机身 S5→S6 段 t 0.12..0.55，φ 0.42..0.74 / 镜像。

### 3.11 物理凸块 `parts`（4 个，独立于渲染）
1. 机身粗圆柱：`cylinder_x_at(0.62, −3.00, 4.20, 12, 0.0, 0.04)`。
2. 主翼薄板：`extrude_xy([(-1.60,-0.76),(-1.60,0.76),(2.35,4.80),(2.35,-4.80)], z −0.08..0.10)`。
3. 右外倾垂尾薄板：`canted_fin_xz([(1.95,0.28),(3.35,0.28),(3.77,2.30),(3.05,2.30)], y0=0.54, half_thick=0.08, cant=+20°)`。
4. 左外倾垂尾薄板：同多边形，`y0=−0.54, cant=−20°`。

原点 `(0,0,0)` 在机身粗圆柱内：`body_sdf(0) = −0.756` (< 0)。

### 3.12 总体尺寸（实测）
- 基准（放大前）：x **−5.400..4.650**（长 10.050），y **±4.800**（翼展 9.600），z **−0.469..2.307**（总高 2.776）。
- 世界（×1.35）：长 **13.568** × 宽 **12.961** × 高 **3.746**；`frontal_width(0,0) = 12.961`（> 8.0×1.35 = 10.8 ✓）、`frontal_height(0,0) = 3.746`。
- 翼展/长 = 0.955（按 brief 钉死 |y|≈4.8 的宽翼展设定）、高/长 = 0.276。
- 45° 偏航/俯仰四组合全部顶点 |y|、|z| < 10（实际最大约 5.5 world）。

---

## 4. 测试更新

`bodies.rs`：
- `profiles_cover_solids_and_vehicles`：14 → **15** 个 id，新增 `baidi`（`j20` 后、`rocket` 前）。
- `vehicle_profiles_are_built_from_convex_planar_blocks`：循环列表加入 `baidi`。
- 新增钉死测试 **`baidi_is_fictional_stealth_fighter_with_swept_wings`**：
  - `profiles()` 中位于 `j20` 后、`rocket` 前；
  - `name` 含「白帝」与「科幻」；
  - 动作 label 含「白帝」，label/description 含「科幻」或「虚构」；
  - `face_materials` 与 `faces` 对齐且材质种数 ≥ 4；
  - 渲染面 ≤ 420；所有面 `assert_planar_convex`；
  - `frontal_width(&p, 0, 0) > 8.0 * BODY_SCALE`；
  - 垂尾高 z 顶点（z > 1.5·scale）y 有正有负且 |y| > 0.9·scale；
  - 原点在体内（`body_sdf < 0`）；45° 偏航/俯仰四组合不逃出风洞；
  - 全部 15 个 profile 渲染面合计 ≤ 3200。

`mod.rs`：
- `metadata_declares_physics_fluid_sim`：`actions().len()` 14 → **15**，并断言存在 `baidi` 动作。
- `body_switch_actions_cover_all_test_bodies`：加入 `("baidi", "白帝")`（`j20` 后、`rocket` 前）。
- `supersonic_output_stays_bounded_for_every_body`：id 列表加入 `"baidi"`。
- `output_stays_finite_across_bodies_angles_and_winds`：id 列表加入 `"baidi"`。

---

## 5. TDD 证据（RED → GREEN）

### RED（先写测试，未实现 profile / action）
- `cargo test -p sci-sims --lib baidi_is_fictional_stealth_fighter_with_swept_wings`：
  `panicked at crates/sci-sims/src/flow/bodies.rs:3323:64: baidi`（`ids.position("baidi").expect("baidi")` 失败：profile 尚不存在；同时 action 测试也在缺失路径内）。
- 更新后的 `profiles_cover_solids_and_vehicles` / `body_switch_actions_cover_all_test_bodies` 同样因缺 `baidi` 必红（由上述新测试统一先红确认）。

### 实现中调试（记录）
- 首版按 326 面构建后，新测试报 `non-convex face: cross products change sign`：
  - 定位为 4 张主翼翼型封口多边形（左右翼根/尖，12 顶点 NACA 环）——`naca4_loop` 的尾缘闭合方式（上表面尾缘单点闭合）在**带弯度**（camber 0.02）时尾缘附近出现极小凹角（python 复算 n = 6/8 camber 0.02 均有 2–3 个负叉积）；
  - 改为对称 **NACA 0007**（camber 0.0，保持 7% 厚度）后所有面平面凸，326 面不变，测试 GREEN。（未改公共 `naca4_loop`，保持手术式修改。）

### GREEN
- `baidi_is_fictional_stealth_fighter_with_swept_wings`：**ok**（326 面 / 5 材质 / 4 物理块；高 z 64 顶点正负各 32，min |y| = 1.697 world > 1.215；frontal_width = 12.961 > 10.8；45° 隧道与总面数 2597 ≤ 3200 均通过）。
- 既有测试全部保持绿：`f16_and_j20_are_refined_with_distinct_materials`、`profiles_cover_solids_and_vehicles`、`vehicle_profiles_are_built_from_convex_planar_blocks`、`body_switch_actions_cover_all_test_bodies`、`metadata_declares_physics_fluid_sim` 等。

---

## 6. 验证输出（最终）

- `cargo fmt --all -- --check` → **FMT_OK**
- `cargo clippy -p sci-sims --all-targets -- -D warnings` → **Finished**（0 warning）
- `cargo clippy --workspace --all-targets -- -D warnings` → **Finished**（0 warning）
- `cargo test -p sci-sims flow` → **48 passed; 0 failed**（原 47 + 新增 1；含 `flow::bodies::tests` 与 `flow::tests` 全部）
- `cargo test --workspace` → 全部绿：
  - sci-app: **40 passed**
  - sci-core: **17 passed**
  - sci-sims: **328 passed**
  - sci-viz: **58 passed**
  - 合计 **443 passed; 0 failed**（doc-tests 0）

---

## 7. 偏差 / 实现说明

1. **主翼翼型弯度**：因 `naca4_loop` 尾缘单点闭合在 camber > 0 时会产生非凸翼型环（过不了 `assert_planar_convex`），主翼改用对称 **NACA 0007**（7% 厚度、圆前缘、尖后缘、可见翼尖厚度 0.0936 world），与 F-16 / J-20 / 客机一致；未修改公共翼型函数。
2. **二维扁喷口造型**：用超椭圆 n = 4.0、w/h = 2.0 的 8 段扁盒放样（Engine 外套 + Dark 内腔/喉道，17 面/侧），而不是 `extrude_xz` 直角薄盒，外观更接近二维矢量喷口且与机身曲面衔接；如需严格直角薄盒可后续替换（面数接近）。
3. **鸭翼面数**：为把总面数控制在 326（≤330，给 Task 8 留 603 面），鸭翼 NACA 0005 用每表面 3 段（6 点闭环，14 面/翼）；主翼 n = 6、垂尾 n = 4。
4. **垂尾外倾**：渲染翼型从根 `y=±0.54, z=0.28` 到尖 `y=±1.275, z=2.30`，外倾 19.99°；物理 `canted_fin_xz` 传 ±20.0°（该辅助函数 pivot_z 固定 0.3，与渲染略差几毫米，属既有接口约定）。垂尾根部 8/8 顶点解析在机身内，无悬空。
5. **METADATA 文案**：按 brief 本任务只做动作按钮 + profile 枚举；`METADATA.summary/hint/note` 的「白帝」枚举更新留给 **Task 9**。
6. **翼展/机长比**：模型 9.60/10.05 = 0.955，大于真实战机 ~0.66；这是按 brief 钉死的翼展 |y|≈4.8 与 `frontal_width > 8.0·scale` 测试要求，属概念机宽翼展设定。
7. **未做截图视觉验证**：本机终端无截图权限；按仓库惯例依赖几何/材质/平面凸/尺寸/隧道断言与全 workspace 测试（含 sci-app 40 项）验证。

## 8. 风险 / 关注点
- 15 个 profile 合计 **2597** 面，Task 8 两个新试验件（super_sylph、mave）可用 **603** 面（约 301/件）才会守住 3200；建议 Task 8 每件控制在 ~300 面。
- 主翼前缘后掠 35.66°、翼尖弦 1.0 为「中间位置」静态建模，未做可变后掠动画（brief 只要求中间位置 + 转轴小凸块标记）。
- 新增测试中 `total <= 3200` 断言对 Task 8 面数同样生效，Task 8 不得超预算。
