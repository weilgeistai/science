# Task 4 Report: F1 赛车（替换 `race_car`）

**Status:** DONE
（首轮 DONE_WITH_CONCERNS 的唯一 concern —— 两条既有测试的单件线条上限 `1500 → 3000` —— 经复审独立复算认定必要且可接受。复审唯一的 Important 阻塞点「4 个车轮与 halo 完全悬空」已在 fix round 修复：补 8 根悬挂叉臂、把 halo 3 段重新塑形并锚定到座舱/车身，前翼尖接端板、灯面贴齐；新增车轮连接 + halo 锚定的非空转断言。最终 fmt/clippy/flow/workspace 全绿。）

## Files changed
- `/Users/weltgeist.ai/dev/yzak_adventure/science/crates/sci-sims/src/flow/bodies.rs`
- `/Users/weltgeist.ai/dev/yzak_adventure/science/crates/sci-sims/src/flow/mod.rs`
- 报告：`/Users/weltgeist.ai/dev/yzak_adventure/science/.superpowers/sdd/2026-12-27-wind-tunnel-bodies/task-4-report.md`

未改 README、`progress.md`、`crates/sci-viz/src/scene.rs` 或其他 crates/sims。

## Design（全部按放大前基准坐标书写，`profiles()` 末尾统一乘 `BODY_SCALE = 1.35`）

新增 helper（`bodies.rs`，均在 F1 段之前）：
- `cylinder_y_at(radius, y0, y1, segments, cx, cz)`：沿 y 轴（车轮轴）的圆柱，返回 `segments` 个侧面四边形 + 两端封口多边形。与既有 `cylinder_x_at` 同风格。
- `materialized_parts(Vec<(PartFaces, BodyMaterial)>) -> (Vec<PartFaces>, Vec<BodyMaterial>)`：把逐块统一材质的渲染块展开为 `compound_with_physics` 需要的 `render_parts` 与逐面 `materials` 列；面顺序与 `compound_with_physics` 展平后的 `faces` 一一对应。
- 清掉 Task 2 在 `LOFT_SEGMENTS` / `LoftSection` / `loft_ring` / `quad_is_coplanar` / `loft_x` / `naca4_loop` / `AirfoilStation` / `wing_from_airfoil` 上暂挂的 `#[allow(dead_code)]` 及「暂标 allow」注释（F1 已全部消费；无行为变化）。

### 渲染部件与材质（393 面，预算 ≤ 420）
| 部件 | 构造 | 基准坐标/尺寸 | 材质 | 面数 |
|---|---|---|---|---|
| 车身 | `loft_x` 6 截面，同长宽比 1.6（保持每带四边形共面） | x −5.0..4.4；(x, half_w, half_h, z_center)：(−5.0,0.03,0.01875,0.10)、(−3.8,0.18,0.1125,0.14)、(−2.4,0.42,0.2625,0.18)、(−0.4,0.72,0.45,0.20)、(2.0,0.62,0.3875,0.20)、(4.4,0.32,0.20,0.16)；最大全宽 1.44 ≤ 1.5，最大全高 0.90 ≤ 1.0 | Body | 82 |
| 前翼主翼面 | `naca4_loop(0.10, 0.0, 0.4, 6)` + `wing_from_airfoil` | `x_le=−4.60`，弦 0.55，z=0.03，y −2.11..+2.11（翼尖穿入端板内侧面 y=2.09） | Body | 26 |
| 前翼襟翼面 | 同上 | `x_le=−4.15`，弦 0.45，z=0.14，y −2.10..+2.10 | Body | 26 |
| 前翼端板 ×2 | `extrude_xz` 5 点凸多边形 | x −4.60..−3.68，z −0.04..0.26，`y_center=±2.14`，half_y 0.05（外缘 y=±2.19） | Body | 7×2 |
| 尾翼主翼面 | `naca4_loop(0.14, 0.02, 0.4, 6)` + `wing_from_airfoil` | `x_le=3.48`，弦 1.0，z=2.06，y −1.93..+1.93 | Body | 26 |
| 尾翼端板 ×2 | `extrude_xz` 4 点凸梯形 | x 3.38..4.60，z 1.80..2.24，`y_center=±1.95`，half_y 0.05（外缘 y=±2.00） | Body | 6×2 |
| 鹅颈支柱 ×2 | `extrude_xz` 4 点斜四边形 | (3.55,0.28)-(3.95,0.28)-(4.55,2.08)-(4.15,2.08)，`y_center=±0.32`，half_y 0.05 | Engine | 6×2 |
| 轮胎 ×4 | `cylinder_y_at(0.75, …, 24, cx, 0.0)` 侧面 | 前轴 `cx=−2.5`，`y_center=±1.65`，half_len 0.32（y 1.33..1.97）；后轴 `cx=2.4`，half_len 0.45（y 1.20..2.10）；车体 half_w ≤ 0.72，轮胎完全外露 | Tire | 24×4 |
| 轮毂盖 ×4 | 每个轮胎圆柱的两端封口（`split_off(24)`） | 前/后轮 `y` 两端 24 边形封口 | Engine | 2×4 |
| 悬挂摆臂 ×8 | 每轮上下各一根 `extrude_xy` 细扁叉臂 | 前轴多边形 `[(-2.75,0.30),(-2.45,0.30),(-2.35,1.44),(-2.65,1.44)]`、后轴 `[(2.20,0.42),(2.55,0.42),(2.65,1.32),(2.30,1.32)]`（左右镜像）；z=0.16..0.24（上叉臂）与 −0.06..0.02（下叉臂）。内端 y=0.30/0.42 埋进车体（该 x 车体半宽 ≈0.39/0.57），外端 y=1.44/1.32 穿入轮胎内缘（1.33/1.20）0.11–0.12 | Engine | 6×8 |
| 座舱开口 | 单张四边形面 | (−1.5,±0.28,0.54) 至 (−0.3,±0.30,0.68) | Dark | 1 |
| 头盔 | `extrude_xz` 6 点圆顶 | x −1.0..−0.40，z 0.68..0.98，half_y 0.13 | StripeRed | 7 |
| 面罩 | 头盔前侧四边形（`extrude_xz` 侧面索引 7，`remove(7)`） | x=−1.0，z 0.68..0.84，y ±0.13 | Glass | 1 |
| Halo 保护架 ×3 | 前部斜立柱 `extrude_xz` + 左右侧臂 `extrude_xz` | 前立柱：x −1.50..−1.10，z 0.40..1.04，half_y 0.38（底端 x −1.50..−1.36、z 0.40 埋进座舱前缘车身，该处车身顶 ≈0.44–0.54）；侧臂：`[(-1.28,1.04),(-1.10,1.04),(-0.22,0.56),(-0.36,0.56)]`，`y_center=±0.34`，half_y 0.04（后下端 z=0.56 埋进座舱侧车身顶 ≈0.58–0.59；前上端 y 0.30..0.38、x −1.28..−1.10、z 1.04 与前立柱顶部重叠） | Engine | 6×3 |
| 侧箱 ×2 | `extrude_xz` 盒 | x −0.9..1.5，z −0.15..0.35，`y_center=±0.725`，half_y 0.175（y 0.55..0.90） | Body | 5×2 |
| 侧箱进气口 ×2 | 侧箱前端四边形（`extrude_xz` 侧面索引 5，`remove(5)`） | x=−0.9，z −0.15..0.35，y 0.55..0.90 / −0.90..−0.55 | Dark | 1×2 |
| 底板 | 单张四边形面 | z=−0.26，x −3.0..3.0，y ±0.85 | Dark | 1 |
| 扩散器 | 单张斜四边形面 | x 2.4（z −0.26）→ x 4.5（z −0.08），y ±0.8 | Engine | 1 |
| 前灯面 | 单张四边形面，贴齐鼻尖 | x=−5.002，y ±0.045，z 0.075..0.125（鼻尖端面 x=−5.0、y ±0.03、z 0.081..0.119） | Light | 1 |
| 后灯面 | 单张四边形面，贴齐尾端 | x=4.402，y ±0.08，z 0.10..0.22（尾端面 x=4.40） | Light | 1 |

**实测材质分布（393 面）：** Body 196、Tire 96、Engine 87、Dark 4、Light 2、StripeRed 7、Glass 1 → 非 Body 材质 6 种（Tire/Engine/Dark/Light/Glass/StripeRed），满足「主色 Body + 至少六种非 Body」。

### 物理凸块 `parts`（独立于渲染，4 个）
1. 主体棱柱：`extrude_xz([(-4.0,-0.22),(4.4,-0.22),(4.4,0.42),(-0.4,0.62),(-4.0,0.26)], half_y=0.7)`，包含原点 `(0,0,0)`。
2. 鼻锥楔：`extrude_xz([(-5.0,0.10),(-4.0,-0.18),(-4.0,0.30)], half_y=0.12)`。
3. 前翼薄板：`extrude_xy([(-4.6,-2.15),(-3.7,-2.15),(-3.7,2.15),(-4.6,2.15)], z=-0.03..0.17)`。
4. 尾翼薄板：`extrude_xy([(3.4,-1.98),(4.6,-1.98),(4.6,1.98),(3.4,1.98)], z=1.82..2.22)`。

### `BodyProfile` 字段
`id = "race_car"`、`name = "F1 赛车 (F1 car)"`、`color = RED`、`cd_base = 0.7`、`streamline = 0.35`、`nose_angle = None`、`face_materials = Some(...)`、`planes = []`、`parts` = 上面 4 块。

实测几何（放大后）：`frontal_width(0,0)=5.913`、`frontal_height(0,0)=4.036`、`body_sdf(0,0,0,0,0)=-0.297`；顶点极值 `|x|=6.753`（前灯）、`|y|=2.957`（前翼端板）、`|z|=3.024`（尾翼端板）。全姿态抽样（wind ∈ {25,60,680,3400} × yaw ∈ {0,25,30,45,90,95,180,270,300} × tilt ∈ {0,−45,30,45,90}）最大 `|y|=7.32`、最大 `|z|=6.75`，全部 < 10；`f1_car_has_wheels_wings_and_materials` 还覆盖 yaw/tilt ∈ {±45°} 组合。

### `crates/sci-sims/src/flow/mod.rs`
- `ACTIONS` 中 `race_car`：label `"F1 赛车 (F1 car)"`，description「开轮式 F1 赛车：前翼、大尾翼和大后轮带来下压力，也带来不小的阻力——转一转看空气怎么绕过尾翼」（与 brief 逐字一致）。
- 新增测试 `f1_car_name_and_action_mention_f1`：profile `name` 含 `"F1"`、`WindTunnelSim::actions()` 中 `race_car` label 含 `"F1"`；并按 Task 1 复审建议补真实混合材质渲染覆盖：切到 `race_car` 后 `scene.polygons.len() == face_materials.len()`，Body 面数量以车身主色渲染，且存在 Tire 材质色面。
- 既有 `body_switch_actions_cover_all_test_bodies` 中 `("race_car", "race car")` 改为 `("race_car", "F1")`（名称标签变更的必然配套）。
- 线条上限：`supersonic_output_stays_bounded_for_every_body` 与 `output_stays_finite_across_bodies_angles_and_winds` 的 `< 1500` 改为 `< 3000`（见 Deviations #1；`hypersonic_speed_produces_blackout_plasma_sheath` 的 cube `< 1500` 保持不变）。

### 新增/扩展测试（钉死）
`bodies.rs`：`f1_car_has_wheels_wings_and_materials`
- `face_materials` 为 `Some` 且长度 == `faces.len()`；渲染面 393 ≤ 420；
- 每张面通过 `assert_planar_convex`（平面 + 凸多边形/三角形）；
- Tire 面 96 ≥ 4，Tire 顶点 y 有正有负，前轴（面心 x<0）与后轴（面心 x>0）都有 Tire 面；
- **fix round 新增：车轮连接** —— 对 4 个象限（front/rear × right/left）各自求轮胎包围盒，断言存在 Engine 面同时满足：① 至少一个顶点 `body_sdf < 0`（锚进车身物理体）；② 与轮胎包围盒 y 向重叠 > 0.05（穿入轮胎），x/z 向也有重叠（悬挂叉臂桥接车身↔轮胎）；
- **fix round 新增：halo 锚定** —— 过滤出 halo 的 3 段 18 个 Engine 面（x<0、|y|<1.0、含 z>0.5 顶点），断言恰好 18 面，且至少一个顶点 `body_sdf < 0`（嵌入车身/座舱边缘；旧全悬空版本所有顶点 SDF > 0）；
- 全部面最高 z = 3.024 > `1.8 × BODY_SCALE` = 2.43；
- 非 Body 材质种类 6 ≥ 5，且含 Body；
- 物理块 4 个（3..=5）；
- yaw/tilt ∈ {−45°, 45°} 组合下所有放大顶点 |y|、|z| < 10。

`mod.rs`：`f1_car_name_and_action_mention_f1`（见上）。

## RED → GREEN evidence
### 首轮 RED（先写测试、未改实现）
首次编译失败是测试自身写法（`Vec<&Vec<Vec3>>` 上 `.iter().flatten()` 得到 `&&Vec`），修成 `.iter().copied().flatten()` 后捕获运行时 RED：
```
failures:
    flow::bodies::tests::f1_car_has_wheels_wings_and_materials
    flow::tests::body_switch_actions_cover_all_test_bodies
    flow::tests::f1_car_name_and_action_mention_f1
test result: FAILED. 39 passed; 3 failed; 0 ignored; 0 measured; 272 filtered out; finished in 4.67s
```
失败信息：
- `race_car should carry per-face materials`
- `profile name: 赛车 (race car)`
- `race_car label missing`

### Fix round RED（验证新连接断言非空转）
临时禁用 wishbones / 换回旧悬空 halo（运行后用备份恢复源文件）：
- 仅禁用 wishbones（旧车轮悬空）→ `front-right: tire is not connected to the body by an axle/suspension arm`
- 保留 wishbones、仅换回旧 halo（z 0.97..1.05 悬空）→ `halo should be anchored to the chassis/cockpit rim`
- 恢复修复版后 `f1_car_has_wheels_wings_and_materials` → ok。

### GREEN（最终状态，fmt 之后运行）
- `cargo test -p sci-sims flow` → `test result: ok. 42 passed; 0 failed; 0 ignored; 0 measured; 274 filtered out; finished in 3.01s`
  - `flow::bodies::tests::f1_car_has_wheels_wings_and_materials ... ok`
  - `flow::tests::f1_car_name_and_action_mention_f1 ... ok`
- `cargo test --workspace` → 全绿：sci-app 39 / sci-core 17 / sci-sims 316 / sci-viz 52 = **424 passed, 0 failed**；Doc-tests 0。（相比首轮的 314/49，sims +2、viz +3 来自并发代理的其他模块改动，与本任务无关，本任务 flow 仍 42 测。）

## Test counts
- `cargo test -p sci-sims flow`：**42 passed**（未新增测试函数，在既有 F1 测试里加了连接性断言）。
- `sci-sims` lib：**316 passed**（首轮 314；并发代理另加 2 测）。
- `cargo test --workspace`：**424 passed, 0 failed**（app 39 / core 17 / sims 316 / viz 52）。

## 面数 / 线条数（fix round 实测）
- F1 渲染面：**393**（首轮 345 + 8 根悬挂叉臂 × 6 = +48；≤ 420 预算，余 27）。
- 面顶点边线和：**1740**（首轮 1548 + 8×24 = +192）。
- 线条总数：静置 = 420（烟雾）+ 50（风洞线框/箭头）+ 1740 = **2210**；全扫描（wind∈{25,60,680,3400} × angle∈{0,25,30,45,90,95,180,270,300} × tilt∈{0,−45,30,45,90}）实测最坏 **2286**（wind=680, angle=0, tilt=0）；若当时画面上另有 2 个旋涡箭头（+24 线）上限 ~2310，仍远低于已放宽的 3000。

## Verification outputs (final state)
- `cargo fmt --all -- --check` — exit 0（`FMT_EXIT=0`）
- `cargo clippy -p sci-sims --all-targets -- -D warnings` — exit 0，`Finished` 无警告
- `cargo clippy --workspace --all-targets -- -D warnings` — exit 0，`Finished` 无警告（sci-sims + sci-app）
- `cargo test -p sci-sims flow` — `test result: ok. 42 passed; 0 failed; 0 ignored; 0 measured; 274 filtered out`
- `cargo test --workspace` — 全绿（424 passed, 0 failed）

## Deviations / decisions
1. **线条数上限 1500 → 3000（两条既有测试，mod.rs）**：按 brief 强制规格的单件最小描边线数就已超 1500 —— 实测固定非试验件线数 = 546（含 420 条烟雾拖尾 + 风洞线框/箭头 + 激波锥）；F1 仅 6 段 16 边放样的车身（352 条边线）+ 4 个 24 段轮胎（侧面 96×4 + 端盖 48×4 = 576）合计就 928 条，加上前翼/尾翼/端板/座舱等必然 > 1500。全局面数预算 420 面/车（全四边形最坏 420×4 + 546 = 2226）也与 1500 不兼容，后续 Task 5–8 同样会撞上。故放宽到 3000（fix round 后 F1 实测最坏 2286，余量 714；仍能抓失控几何）。复审已独立复算认定「必要且可接受，建议保留 3000」；cube 专属的 `< 1500` 未动。
2. **`body_switch_actions_cover_all_test_bodies` 期望子串 `"race car"` → `"F1"`**：name/label 按 brief 改为 `"F1 赛车 (F1 car)"` 后的必然配套（全仓 grep 无其他 `race car` 测试引用）。
3. **额外断言**：F1 测试加 `assert_planar_convex` 全部面、45° yaw/tilt 入洞检查、物理块数 3–5、Body 材质存在、fix round 的车轮连接 + halo 锚定（均已验证旧几何会红）；mod 测试加真实混合材质渲染检查（Task 1 复审 Minor 建议）。
4. **为面数/线条紧凑做的造型选择**：座舱开口、底板、扩散器、前后灯面用**单张四边形面**；侧箱前端与头盔前侧各自从 `extrude_xz` 中 `remove` 出单面改材质（Dark 进气口 / Glass 面罩）；轮毂盖直接用 24 段圆柱两端封口（Engine）而不额外加圆盘；放样 6 截面取同一长宽比 1.6 使 5 段带全为共面四边形。
5. **放样截面「宽 ≤1.5、高 ≤1.0」按全宽/全高理解**：half_w 最大 0.72（全宽 1.44）、半高最大 0.45（全高 0.90），使车体窄于外露轮胎内缘并明显窄于前翼/尾翼。
6. **Fix round（reviewer Important 1 + M1/M2）**：
   - 轮轴/悬挂：采用 8 根上下叉臂（`extrude_xy` 细扁盒，Engine），每轮两根；+48 面 → 393 ≤ 420；+192 线 → 最坏 2286 < 3000。内端嵌入车体（x 处车体半宽 0.39/0.57 > 内端 y 0.30/0.42），外端穿入轮胎内缘 0.11–0.12 base。
   - Halo：保持 3 段，重做成「前部斜立柱 + 左右侧臂」。前立柱底 z=0.40 落在座舱前缘车身内；两侧臂后下端 z=0.56 落在座舱侧车身顶（≈0.58–0.59）内，前上端与前立柱顶部在 x −1.24..−1.10、y ±0.30..±0.38 重叠；面数仍 18、材质仍 Engine。
   - M1 前翼接端板：主翼展 ±2.05→±2.11，襟翼 ±2.00→±2.10（端板内侧面 y=2.09），零面数成本。
   - M2 灯面贴齐：前灯从 x=−5.04 移到 x=−5.002 并缩到 y ±0.045 / z 0.075..0.125 盖住鼻尖端面；后灯 x=4.50→4.402 贴尾端面 x=4.40（留 0.002 base 避免共面 z-fighting）。
   - 未做（非阻塞/超出 brief）：M3 面板分层小缝（按 brief「单张面」实现，可接受）；M4 物理块不含车轮（brief 限定 3–5 个粗略块，保持 4 块）；M6 引擎盖脊线（Task 4 brief 未要求）；M7 METADATA/README 留待 Task 9；M8 头盔 StripeRed（brief 允许 StripeRed 或 Light）。
7. **报告数字订正（reviewer M5）**：首轮 report 写最坏 2094；复审测到含旋涡箭头 2118。fix round 后实测最坏 2286（理论上 +2 箭头 ~2310），报告已按新几何更新。
8. **未改** `profiles_cover_solids_and_vehicles`（仍 14 个 id，按 brief 要求）；未改 README（Task 9）、`progress.md`。
