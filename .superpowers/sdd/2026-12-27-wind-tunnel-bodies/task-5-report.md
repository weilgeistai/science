# Task 5 Report: 面包车 + 民航客机加细 + 试验件描边线调细

**Status:** DONE（含复审 fix round：面包车改超椭圆方厢截面 + 贴片离面收紧 + 去掉裙板台阶 + 轮毂盖缩小；客机未动）

## Files changed
- `/Users/weltgeist.ai/dev/yzak_adventure/science/crates/sci-sims/src/flow/bodies.rs`
- `/Users/weltgeist.ai/dev/yzak_adventure/science/crates/sci-sims/src/flow/mod.rs`
- 报告：`/Users/weltgeist.ai/dev/yzak_adventure/science/.superpowers/sdd/2026-12-27-wind-tunnel-bodies/task-5-report.md`

未改 README、`progress.md`、其他 crate/sim；未新增/删除 profile id（仍 14 个）；未修改任何既有测试/期望值；fix round 只改 `bodies.rs`（`mod.rs` 保持原 0.07 描边与 `body_outline_lines_are_thin` 测试不变）。

---

## Fix round（review I1 Important + M1/M2/M4 + N2）

### 1. 超椭圆放样（方厢 MPV 截面，review I1）
- 新增 `loft_point(section, phi, exponent, lift)`：超椭圆参数化 `|y/half_w|^n + |z/half_h|^n = 1`，用 `y = half_w·sgn(cosφ)|cosφ|^(2/n)`、`z = z_center + half_h·sgn(sinφ)|sinφ|^(2/n)`。**`exponent = 2.0` 走特判直接返回 `(cosφ, sinφ)`，与旧椭圆逐点完全一致**。
- `loft_x_super(sections, segments, exponent)`；`loft_x` / `loft_x_segments` 委托它用 `exponent = 2.0`（F1、客机、短舱、既有 loft 测试结果不变）。
- `loft_patch_super(a, b, phis, lift, exponent)`；`loft_patch` 委托它用 `exponent = 2.0`（客机不改）。
- 面包车 6 个截面全部用 **n = 5** 超椭圆（`van_exponent = 5.0`），侧壁近竖直、车顶较平，前后端面从椭圆变成圆角矩形（格栅/灯/保险杠/尾窗全部落在圆角矩形内）。
- `loft_faces_are_planar_and_convex` 扩展：断言 `loft_x(sections) == loft_x_super(sections, 16, 2.0)`（逐点相等）、n=5 仍逐面平面凸、车厢截面 90% 高度处宽度占比：椭圆 <0.65（实测 0.568）、n=5 >0.85（实测 0.907）。

### 2. 方厢尺寸与侧窗（review I1 连带）
- 车厢 S4/S5：`half_w` 1.73 → **1.64**，`half_h` 1.425，`z_center` 0.075（n=5）；S1/S2/S3/S6 同步略收窄（1.36/1.54/1.62/1.56）。
- 侧窗从「4 条水平窄带（φ 11.25°..56.25°）」改为**车厢侧壁那一整格（φ 0°..22.5°，左侧镜像 157.5°..180°）的单张四边形**：每侧 3 段（前门 / 侧滑门 / 后侧窗）共 **6 面 Glass**，不再有内部横向描边线；玻璃面 z 0.075..1.046（腰线 ~0.93 m 到窗上沿 ~1.48 m 实车尺度）、y 1.589..1.64（近竖直侧壁）。
- 车顶/肩部：φ 22.5° 处 z=1.046、φ 45° 处 z=1.316、顶 1.50，侧面到窗上沿后平滑收肩；**车身在 90% 车高处宽度占最大宽度 90.7%**（旧椭圆实测 56.8%；钉死阈值 ≥85%）。
- 移除下裙板 `van_rocker`（review M4）：超椭圆下部本来就是圆角方底（z 最低 −1.35，离地 0.20 基准 ≈ 11 cm），轮胎内侧直接埋进近竖直车身（轮心高度车身半宽 1.57–1.58 > 轮胎内面 1.36，嵌入 ~0.22 基准），尾部不再有 0.105 基准的外凸台阶。Body 材质面 = 放样车身 146 面。

### 3. 贴片离面收紧（review M1，全部 ≤ 0.02 世界单位）
所有玻璃/门缝/把手角度都对齐车身环顶点（φ 为 22.5° 整数倍），贴片与车身对应面是同心位似关系，离面间隙 = `(lift − 1) × 面到轴心距离`：

| 贴片 | lift | 实测最小距离（世界 / 基准） |
|---|---|---|
| 侧窗 ×6（φ 0..22.5°） | 1.007 | **0.0155 / 0.0115** |
| 侧滑门缝 ×2（4 格：φ −45°..45°） | 1.007 | **0.0155 / 0.0115** |
| 挡风玻璃（4 格 ×2 三角，φ 45°..135°） | 1.014 | **0.0110 / 0.0081** |
| 门把手（平面 y=1.648） | — | **0.0111 / 0.0082** |
| 尾窗（x=4.454 贴尾端面） | — | **0.0054 / 0.0040** |

（用 10×10 重心网格采样 + 点到车身三角面精确距离测量；全部 > 0（不沉入/不共面）且 ≤ 0.02 world。对照复审旧值 0.034–0.054 world。）
门缝由 φ −22.5..45° 延伸到 **φ −45°..45°**（4 格/缝，共 8 面），下沿 z=−1.166 一直到门槛附近（缓解 M6）。

### 4. 轮毂盖（review M2）
- 轮胎 `cylinder_y_at(0.61, …, 24)` 的 24 个侧面 + 两端 24 边形封口全部改用 **Tire**（侧视是黑色胎侧，不再整面灰）；外侧再贴一块半径 0.32（≈52% 胎半径）的 **16 边形 Engine 轮毂盖**（y=±1.644，外凸 0.004 基准 = 0.0054 world）。
- 轮拱梯形：`y_center = ±1.67`，`half_y 0.08`（y 1.59..1.75；内缘嵌入近竖直车身 0.02–0.03 基准，外缘盖过轮胎外侧 0.05 并外凸 0.13）。
- 轮拱/轮胎与车身均相交（采样点落在车身内部：轮胎 10859/24288、轮拱 1902/4752），无悬空。

### fix round 实测（面包车）
- 渲染面 **309** ≤ 420（原 327；去裙板 −6，侧窗 24→6 −18，加 4 个轮毂盖 +4）。
- 材质：**Body 146 / Tire 104 / Dark 36 / Engine 4 / Glass 15 / Light 4**（六种齐全；Glass 15 ≥2、Tire 104 ≥4、Dark 36 ≥3）。
- 面边线和 **1332**；放大后 bbox x ±6.01、y ±2.36、z −2.09..2.03；`frontal_width(0,0)=4.72`、`frontal_height(0,0)=4.12`、`body_sdf(0,0,0)=−1.053`（体内）。
- 最大平面偏差（Newell，缩放后）**1.43e-6**；全部面 `assert_planar_convex` 通过；Body 三角 128 ≥32。
- 姿态扫描（15° 网格 yaw ∈ {−180..180} × tilt ∈ {−90..90}）最大 `|y|=6.470`、`|z|=6.013` < 10；±45° 组合绿。
- 风洞线数全扫描最坏 **1890**（wind=680, yaw=0, tilt=0）< 3000（客机仍 2090）。
- 14 个 profile 合计渲染面 **1693**（原 1711；309 − 327 = −18）≤ 3200。

### fix round 测试（钉死扩展 + 变异验证）
- `van_has_glass_wheels_and_loft_body` 新增方厢断言：取 Body 材质面在「车身总高 90%」处做水平切片，宽度 / 车身最大宽度 ≥ 0.85（实测 **0.907**）。
  - **非空转变异验证**：临时把 `van_exponent` 改回 2.0（椭圆），测试变红：`cabin should be boxy: width at 90% of body height is 56.8% of full width`；恢复 5.0 后绿。
- `loft_faces_are_planar_and_convex` 新增：`loft_x == loft_x_super(..., 2.0)` 逐点相等、n=5 平面凸、车厢截面 90% 高宽度占比椭圆 0.568 < 0.65、n=5 0.907 > 0.85。
- 客机所有断言/数字不变（374 面、80 翼面三角、12.38 翼展、`streamlined_shapes_reduce_vortex_shedding` 绿）。

---

## 首轮实现内容（保留；面包车数字以上面 fix round 为准）

### Helpers（`bodies.rs`）
- `loft_x_super` / `loft_x_segments` / `loft_x`；`loft_point` / `loft_ring_n`；`lerp_loft_section`；`loft_patch_super` / `loft_patch`；`translated`；复用 `materialized_parts`、`compound_with_physics`、`cylinder_y_at`、`naca4_loop`、`wing_from_airfoil`。

## 面包车（van，fix 后 309 面）

主色 `AMBER`；`cd_base = 0.7`、`streamline = 0.0`、`nose_angle = None` 不变；`face_materials = Some(...)` 仅用 Body/Glass/Tire/Dark/Light/Engine。

### 放样车身（`loft_x_super` n=5，6 截面，16 周向段）
| # | x | half_w | half_h | z_center | 部位 |
|---|---|---|---|---|---|
| S1 | −4.45 | 1.36 | 0.58 | −0.67 | 前保险杠端面（z −1.25..−0.09） |
| S2 | −4.18 | 1.54 | 0.64 | −0.60 | 保险杠上沿/短引擎盖前缘（顶 0.04） |
| S3 | −3.60 | 1.62 | 0.86 | −0.46 | 引擎盖后缘/挡风玻璃底（顶 0.40） |
| S4 | −2.35 | 1.64 | 1.425 | 0.075 | 挡风玻璃顶/直立车厢前缘（顶 1.50） |
| S5 | 3.85 | 1.64 | 1.425 | 0.075 | 车厢后缘（顶 1.50） |
| S6 | 4.45 | 1.56 | 1.26 | 0.06 | 圆角矩形尾门端面（z −1.20..1.32） |

截面沿 x 递增；除 S4–S5 等截面车厢带（16 四边形）外，其余 4 带扭曲拆成三角形（4×32=128 三角），首尾 16 边形封口 → **146 面**（Body）。无裙板。

### 其余渲染部件（fix 后）
| 部件 | 构造 | 基准坐标/尺寸 | 材质 | 面数 |
|---|---|---|---|---|
| 轮胎 ×4 | `cylinder_y_at(0.61, …, 24, cx, −0.94)`（侧面+两端封口） | 前轴 cx=−2.75、后轴 cx=2.55；y_center=±1.50，half_len 0.14（y 1.36..1.64；内侧埋入车身 ~0.22，外侧微露 0.02–0.09） | Tire | 26×4 = 104 |
| 轮毂盖 ×4 | 16 边形圆盘 r=0.32 | y=±1.644（外凸 0.004），轮心 (cx, −0.94) | Engine | 4 |
| 轮拱 ×4 | `extrude_xz` 梯形 | `[(cx−0.76,−0.42),(cx−0.58,−0.20),(cx+0.58,−0.20),(cx+0.76,−0.42)]`，y_center ±1.67，half_y 0.08（y 1.59..1.75） | Dark | 6×4 = 24 |
| 侧窗 ×6 | `loft_patch_super` 单格（φ 0..22.5° / 左 157.5..180°），lift 1.007 | 每侧 3 段：x −2.05..−0.55、−0.25..1.65、1.85..3.45；z 0.075..1.046 | Glass | 1×2×3 = 6 |
| 挡风玻璃 | `loft_patch_super`（S3→S4 插值 t 0.15..0.90，φ 45..135 4 格，lift 1.014） | x −3.41..−2.48，z 0.30..1.50 贴斜面 | Glass | 4 格 ×2 三角 = 8 |
| 尾门玻璃 | 单张四边形，尾端面外 0.004 | x=4.454，y ±0.88，z 0.38..1.05（在 S6 圆角矩形内） | Glass | 1 |
| 侧滑门缝 ×2 | `loft_patch_super`（φ −45..45° 4 格，lift 1.007，x 宽 0.04） | 右侧 x=−0.40、x=1.75；z −1.166..1.316 | Dark | 4×2 = 8 |
| 门把手 | 单张四边形 | 右侧 y=1.648（离车身 0.0082 基准），x 0..0.42，z 0.06..0.17 | Dark | 1 |
| 前格栅 | 单张四边形，前端面外 0.004 | x=−4.454，y ±0.52，z −0.44..−0.18 | Dark | 1 |
| 前保险杠 | 单张四边形 | x=−4.454，y ±0.95，z −0.98..−0.72 | Dark | 1 |
| 后保险杠 | 单张四边形 | x=4.454，y ±0.75，z −1.04..−0.85 | Dark | 1 |
| 前灯 ×2 | 单张四边形 | x=−4.454，y ±0.52..±0.84，z −0.34..−0.22 | Light | 2 |
| 尾灯 ×2 | 单张四边形 | x=4.454，y ±1.05..±1.42，z −0.28..0.35 | Light | 2 |

**实测材质（309 面）：** Body 146、Tire 104、Dark 36、Engine 4、Glass 15、Light 4。

### 物理凸块 `parts`（3 个，独立于渲染；未改）
1. 车厢盒 `extrude_xz([(-2.4,-0.78),(4.0,-0.78),(4.0,0.94),(-2.4,0.94)], half_y=1.45)`（含原点）。
2. 车头楔 `extrude_xz([(-4.45,-0.85),(-2.35,-0.75),(-2.35,1.40),(-4.45,-0.15)], half_y=1.55)`。
3. 底盘 `extrude_xz([(-4.0,-1.36),(4.2,-1.36),(4.2,-0.55),(-4.0,-0.55)], half_y=1.50)`。

### 尺寸与比例（fix 后）
- 基准：长 8.90（x −4.45..4.45）× 宽 3.50（轮拱 y ±1.75；车身 3.28）× 高 3.05（z −1.55..1.50）；轴距 5.30，前/后悬 1.70/1.90，轮胎半径 0.61、宽 0.28，离地间隙 0.20；方厢比（90% 车高宽度/最大宽度）= 90.7%。
- 世界（×1.35）：12.02 × 4.72 × 4.12 → 2.55 : 1 : 0.87（MPV 真实约 2.58 : 1 : 0.90）。

## 民航客机（airliner，374 面，fix round 未改动）

主色 `BLUE`，`cd_base 0.38 / streamline 0.8 / nose_angle Some(0.0)` 不变；`face_materials` Body/Glass/Dark/StripeBlue/Engine。

- 机身 `loft_x` 8 截面（16 段）：r 0.08→0.24→0.40→0.53→0.58→0.58→0.46→0.05；zc 0.10×6 → 0.24 → 0.62（圆机头 → 等径客舱 → 收细上翘尾锥，尖端非零半径）；7 带共面四边 ×16 + 2 封口 = 114 面 Body。
- 机翼 ×2：`naca4_loop(0.12, 0.02, 0.4, 10)` + `wing_from_airfoil`，根 y=0.40/x_le=−0.85/z=−0.20/弦 2.0 → 尖 y=4.55/x_le=1.04/z=0.06/弦 0.55（后掠 24.5°、上反 3.6°）；42×2=84 Body（80 三角翼面 + 4 端盖）。
- 翼梢小翼 ×2：`extrude_xz` 梯形竖片 `[(1.05,0.03),(1.58,0.03),(1.62,0.64),(1.30,0.64)]`，y=±4.55，half_y 0.035；6×2=12 Body。
- 平尾 ×2：`naca4_loop(0.10, 0.0, 0.4, 4)` + `wing_from_airfoil`，根 y=0.16/x_le=3.35/z=0.50/弦 0.75 → 尖 y=1.85/x_le=4.05/z=0.66/弦 0.36；18×2=36 Body。
- 垂尾：`extrude_xz([(2.30,0.45),(4.15,0.55),(4.55,2.35),(3.65,2.35)], half_y 0.07)` 6 Body + 两侧 y=±0.076、x 3.22..4.50、z 1.70..2.35 的 StripeBlue 条纹 2 面。
- 短舱 ×2：`loft_x_segments`（12 段）4 圆截面 x 0→0.22→1.45→1.85，r 0.31→0.35→0.35→0.24；去掉实心前盖，换 12 片 Dark 内壁四边形（r 0.31→0.23 收进 0.28）+ Dark 压气机盘 + Dark 尾喷口盖；外罩移到 x −0.90..0.95、y=±1.90、z=−0.46（36 Engine + 14 Dark，每侧 50）。
- 挂架 ×2：`extrude_xz([(0.05,−0.20),(0.85,−0.20),(1.00,−0.06),(0.20,−0.06)], half_y 0.045, y=±1.90)`；6×2=12 Body。
- 驾驶舱风挡 ×2：`loft_patch`（φ 48..85 / 95..132，lift 1.035）共 4 Glass；客舱窗带 ×4：左右各两段 x −3.5..−1.0、−0.5..0.6（φ=0°/180°±11.25°，lift 1.04）。
- 实测材质（374 面）：Body 264、Engine 72、Dark 28、Glass 8、StripeBlue 2。
- 物理块 4 个：机身圆柱 `cylinder_x_at(0.58, −4.7, 3.2, 16, 0.0, 0.10)`、机翼薄板、平尾薄板、垂尾薄板（均独立凸块）。
- 世界尺寸：13.50 × 12.38 × 4.27（1 : 0.92 : 0.32）；`frontal_width=12.38 ≥ 6.4`；`body_sdf(0)=−0.636`；最大平面偏差 4.0e-6；姿态扫描 max |y|=7.020、|z|=7.020 <10。

## 描边线调细（`flow/mod.rs`，未改）
- `emit_body` 的 `EDGE_COLOR` 轮廓线 `width: 0.22 → 0.07`；颜色仍 `EDGE_COLOR`；隧道线框等其它线宽未动（12 条 `WALL_COLOR` 棱仍 0.3）。
- `body_outline_lines_are_thin`：`EDGE_COLOR` 线数 == 当前试验件所有面边数（立方体 24，防空转）、最大宽 ≤0.1（旧 0.22 必红）、12 条隧道棱仍 0.3。

## RED → GREEN evidence
### 首轮 RED（先写 3 个钉死测试）
```
failures:
    flow::bodies::tests::airliner_uses_airfoil_wings_and_nacelles
    flow::bodies::tests::van_has_glass_wheels_and_loft_body
    flow::tests::body_outline_lines_are_thin
test result: FAILED. 42 passed; 3 failed; 0 ignored; 0 measured; 279 filtered out
```
（`van/airliner should carry per-face materials`；`body outline lines should be thin (≤ 0.1), got 0.22`）

### fix round 变异 RED（验证方厢断言非空转）
临时把 `van_exponent` 改回 2.0（椭圆）：
```
thread 'flow::bodies::tests::van_has_glass_wheels_and_loft_body' panicked at bodies.rs:2302:
cabin should be boxy: width at 90% of body height is 56.8% of full width
test result: FAILED. 0 passed; 1 failed
```
恢复 `van_exponent = 5.0` 后绿（90.7%）。

### GREEN（最终状态，fmt 后）
- `cargo test -p sci-sims flow` → `ok. 45 passed; 0 failed; 0 ignored; 0 measured; 280 filtered out`
  （滤波同时命中名称含 flow 子串的其它模块 5 个测试；纯 flow = bodies 19 + tests 21 = 40；测试函数总数未增，扩展在既有 `van_has_glass_wheels_and_loft_body` 与 `loft_faces_are_planar_and_convex` 内）
- `cargo test -p sci-sims flow::bodies` → 19 passed；`flow::tests` → 21 passed。

## Test counts
- `cargo test -p sci-sims flow`：**45 passed**（filter 含其它模块 5 个；flow 模块 40 = bodies 19 + tests 21）。
- `sci-sims` lib：**325 passed**（本次任务 +3 测试函数；325 中另有 1 个来自并发代理）。
- `cargo test --workspace`：**440 passed, 0 failed**（sci-app 40 / sci-core 17 / sci-sims 325 / sci-viz 58；app/viz/sims 较首轮的增长来自并发代理）。Doc-tests 0。

## Verification outputs (final state)
- `cargo fmt --all -- --check` — exit 0（仅 `rustfmt --edition 2024` 格式化本任务两个文件）
- `cargo clippy -p sci-sims --all-targets -- -D warnings` — exit 0，无警告
- `cargo clippy --workspace --all-targets -- -D warnings` — exit 0，无警告
- `cargo test -p sci-sims flow` — `ok. 45 passed; 0 failed; 0 ignored; 280 filtered out`
- `cargo test --workspace` — 全绿 440 passed, 0 failed

## Deviations / decisions
1. **面包车用 6 截面 + 超椭圆 n=5**：首轮椭圆截面被复审判 Important（穹顶/椭圆脸），fix round 加 `loft_point` 指数参数；`loft_x` 默认 n=2 逐点不变，面包车用 n=5。仍是 6 截面、16 段、146 面车身。
2. **移除下裙板**：超椭圆下部近竖直，轮胎直接埋入车身即可相接；同时消除裙板尾部 0.105 基准台阶（复审 M4）。物理块仍 3 个（车厢盒/车头楔/底盘）不变。
3. **侧窗改为侧壁整格单四边形**（6 面，φ 0..22.5°）：跟随超椭圆竖直侧壁、去掉内部横向描边线；腰线在车身中线高度，窗上沿正好落在肩线。
4. **贴片 lift 收紧**：角度对齐环顶点使贴片与车身面对应面位似，lift 1.007–1.014；实测最小离面 0.0054–0.0155 world（全部 ≤0.02，且 >0 不沉入）；尾端面贴片保持 0.004 基准（0.0054 world）。
5. **尾门玻璃为平贴尾端面四边形**；格栅/保险杠/灯面同样贴端面外 0.004（防 z-fighting）；超椭圆下所有角点均深入端面多边形内。
6. **轮毂盖改小**（review M2）：车胎侧面/封口全 Tire，外贴 r=0.32 的 16 边形 Engine 盘（+4 面）；轮拱 inner 嵌入车身、outer 1.75 盖过轮胎。
7. **侧滑门缝/把手仅右侧**；门缝延伸到 φ −45°..45°（下沿 z=−1.166），缓解 M6。
8. **客机保持首轮实现不变**（包括短舱偏长/窗带高度等 M7/M8 观察项，按协调者裁定不改）；
9. **首轮其他决定仍有效**：客机短舱 12 段 loft、平尾 NACA 0010 n=4、垂尾薄片 + StripeBlue 条纹、物理块 4 个（机身圆柱 + 机翼薄板 + 平尾薄板 + 垂尾薄板）、未改任何既有测试/期望值与 14 个 id、未动 README/progress。
10. **报告订正（review N2）**：fix round 后 van 15° 网格姿态扫描最大 |y|=6.470（旧椭圆版 6.094 为 30° 网格值，复审 15° 网格 6.371 已更新）；风洞最坏线数 van 1890、airliner 2090。
