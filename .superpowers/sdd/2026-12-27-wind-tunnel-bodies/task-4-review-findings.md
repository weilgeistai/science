# Task 4 Review Findings — F1 赛车（替换 `race_car`）

Reviewer: fresh independent reviewer (read-only except this file; no source files modified)
Scope reviewed: `crates/sci-sims/src/flow/bodies.rs`, `crates/sci-sims/src/flow/mod.rs` vs brief `.superpowers/sdd/2026-12-27-wind-tunnel-bodies/task-4-brief.md`（及 plan 同名 Task 4 段、design spec 的 F1 条目）。
Verification method: 逐行读代码 + mtime 界定改动范围 + 在仓库外 `/tmp/f1review` 建临时 path 依赖 harness（只调用 `sci_sims::flow::bodies::profiles()` / `WindTunnelSim`，不改仓库）独立复算几何/材质/姿态/线数 + 跑 fmt/clippy/test。

## Verdicts

- **Spec compliance: ✅** — brief 与全局约束逐项核实全部满足；唯一偏离（两条既有测试的单件线条上限 `1500 → 3000`）经独立复算属必要且可接受，见「Deviation review」。
- **Quality: Needs fixes** — 无正确性/测试/物理/性能缺陷，但存在 1 个 Important 视觉结构缺陷：**四个车轮与 halo 完全悬空、与车身及彼此无任何连接件**（独立测得前轮内侧距车体 1.25 世界单位 ≈ 轮径的 62%，默认机位下仍清晰可见），与 design spec「一眼能认出是哪种车」及用户此前「很难看」的反馈相悖。修复代价很小（+24～48 面，仍在 420 面 / 3000 线预算内），且不触碰任何钉死断言。另有 7 项 Minor 非阻塞观察。

## Scope check

无 git，用 mtime 核对：

- `crates/sci-sims/src/flow/bodies.rs` — `12-27 19:28:33`
- `crates/sci-sims/src/flow/mod.rs` — `12-27 19:28:20`
- `crates/sci-sims/src/flow/` 下无其他文件；`README.md` — `12-27 19:02:40`（未动，按 report 留待 Task 9）；`crates/sci-sims/src/biology/mitosis.rs` — `19:02:49`（旧并发任务，未动）
- `crates/sci-viz/src/scene.rs` — `12-27 19:36:41`（**任务报告后**由并发代理改动的多边形描边/三角化 spike 修复，与本任务无关；`cargo fmt --all -- --check` 的失败全部出自该文件，见命令输出）
- 未新增依赖：`Cargo.toml` 未变；未新增 `sci-core` 类型；`bodies.rs` / `mod.rs` 无新增外部 crate 引用；逐面颜色只走 `Polygon.color`（`mod.rs:679-704`）。

## Spec checklist with evidence

### 1. 渲染几何（全部基于放大前基准 × `BODY_SCALE = 1.35`，`bodies.rs:15`）

| 要求 | 代码位置 | 独立实测（世界坐标 = 基准 ×1.35） | 结论 |
|---|---|---|---|
| `loft_x` 6 段扁圆截面，x≈−5.0..4.4，宽≤1.5、高≤1.0 | `bodies.rs:639-676`（6 × `LoftSection`，同长宽比 1.6） | base x −5.0..4.4、全宽 1.44、全高 0.90；82 面（80 四边 + 2 个 16 边封口）；全部四边形共面（Math: 同向径缩放+中心平移的梯形必然共面；实测偏差 ~0） | ✅ |
| 前翼：两片薄翼面 + 左右端板，x≈−4.6..−3.6，y 到 ±2.2 | `bodies.rs:677-716`（`naca4_loop(0.10,0,0.4,6)` + `wing_from_airfoil` ×2；`extrude_xz` 5 边形端板 ×2） | x −4.60..−3.68、y 外缘 ±2.19、z −0.04..0.26；主翼 26 面、襟翼 26 面、端板 7×2 面；两片翼面前后叠置（z 0.00..0.06 / 0.12..0.16） | ✅（翼尖与端板有小缝，见 Minor M1） |
| 尾翼（大、高）：主翼面 + 左右端板 + 鹅颈支柱，x≈3.4..4.6，z≈1.8..2.2，y 到 ±2.0 | `bodies.rs:717-738`（`naca4_loop(0.14,0.02,0.4,6)` + `wing_from_airfoil`；端板梯形 ×2；斜支柱 ×2） | x 3.38..4.60、y 外缘 ±2.00、z 1.80..2.24；主翼 26 面、端板 6×2 面、支柱 6×2 面；**全部面最高 z = 3.024 > 2.43 = 1.8×1.35**；支柱下端 z=0.28 嵌入车体（该 x 处车顶 0.42），上端 z=2.08 穿过主翼 | ✅ |
| 4 个外露轮胎：沿 y 圆柱 24 段，r≈0.75，后轮更宽，y≈±1.65，轮毂盖 Engine | `bodies.rs:739-748`（`cylinder_y_at` 24 段；`split_off(24)` 取两端封口为轮毂盖） | 4×24=96 个 Tire 四边面（前 48 / 后 48，面心 x<0 / x>0 各半）；前轮 y 1.33..1.97（宽 0.64 base = 0.864 world），后轮 y 1.20..2.10（宽 0.90 base = 1.215 world，**更宽 ×1.406**）；z ±1.013 world；8 个 24 边 Engine 端盖位于四轮两端（x=−3.375 与 +3.24 world）；轮胎内缘 1.7955 / 1.62 world 均在车体最大半宽 0.972 world 之外 | ✅（几何规格满足；但完全悬空，见 Important 1） |
| 座舱：开口深色面 Dark、头盔（StripeRed/Light）、halo 3 段细薄凸块跨过座舱上方 | `bodies.rs:749-777` | 开口 1 四边 Dark（z 0.54..0.68 base）；头盔 7 面 StripeRed（`extrude_xz` 6 点圆顶，x −1.0..−0.4、z 0.68..0.98、y ±0.13）；面罩 1 四边 Glass（`f1_helmet.remove(7)` 精确取出 x=−1.0 前面，实测 Glass bbox x≡−1.35 world、z 0.918..1.134）；halo 3 块 ×6 面 = 18 面 Engine（横杆 x −1.25..−1.05 + 左右臂 x −1.25..−0.45，y ±0.30..±0.38，z 0.97..1.05） | ✅（halo 悬空，见 Important 1） |
| 侧箱进气口 Dark、底板/扩散器 Dark/Engine、前后灯面 Light | `bodies.rs:778-815` | 侧箱 2×5 面 Body（`remove(5)` 精确取出 x=−0.9 前面为 Dark 进气口 ×2，实测 Dark bbox 含 x=−1.215、y ±1.215）；底板 1 四边 Dark（z=−0.351 world）；扩散器 1 四边 Engine（x 2.4→4.5，z −0.26→−0.08）；前/后灯 1 四边 Light（x=−6.804 / +6.075 world） | ✅ |
| 材质：主色 `Body`（color=RED）+ ≥6 种非 Body（Tire/Engine/Dark/Light/Glass/StripeRed） | `bodies.rs:816-849`（`materialized_parts`）、`:87-95`（RED） | 345 面分布：**Body 196、Tire 96、Engine 39、Dark 4、Light 2、StripeRed 7、Glass 1**（非 Body 恰 6 种，Body 占比 56.8% 为最多）；逐块材质字典序与 `compound_with_physics` 展平顺序一致（`materialized_parts` 每块先推满足面数再推 faces） | ✅ |
| 物理块 `parts`：3–5 个粗略凸块（主体/前翼/尾翼/鼻锥楔），独立于渲染，原点在体内 | `bodies.rs:850-875` + `compound_with_physics(f1_render_parts, f1_physics)` `:267-277` | 4 块，面数 `[7, 5, 6, 6]` 共 24 面（渲染 345 面 / 32 块，非派生）；几何独立手写坐标（主体 5 边棱柱 half_y 0.7、鼻锥三角楔 half_y 0.12、前翼 0.9×4.3×0.20 薄板、尾翼 1.2×3.96×0.40 薄板）；`body_sdf(0,0,0) = -0.2970`；`body_sdf` 对远点/旋转正常 | ✅ |
| id/name/cd/streamline/nose_angle、action label/description 逐字一致 | `bodies.rs:876-885`；`mod.rs:842-846` | `id="race_car"`、`name="F1 赛车 (F1 car)"`、`cd_base=0.7`、`streamline=0.35`、`nose_angle=None`、`color=RED(248,113,113)`；label `"F1 赛车 (F1 car)"`、description 与 brief 逐字一致；`Simulation::actions()` 与 `scene.labels` 实测匹配 | ✅ |
| 渲染面 ≤ 420；总面数 ≤ 3200；平面（Newell 偏差<0.05）+ 凸/三角；无退化 | `bodies.rs:1437-1453`、`:1709-1758`、`:1392-1434` | **345 面**（≤420）；14 个 profile 合计 1079 面（≤3200）；面边数 `{3:72, 4:251, 5:4, 6:2, 12:6, 16:2, 24:8}`；独立重算 **最大平面偏差 0.000000**（<5e-7），**非凸面 0**，面内重复顶点对 0，最小 2×面积 = 0.006277 world²（鼻尖 16 边形封口，半轴 0.03×0.01875 base，非退化） | ✅ |
| 放大后任意姿态入洞 \|y\|、\|z\| < 10（含 45°） | `bodies.rs:1510-1524`（测试只查 yaw/tilt ±45） | 独立全姿态扫描 yaw∈{−180,−90,−45,0,45,90,180} × tilt∈{−90,−45,0,45,90}：**最大 \|y\|=6.804（yaw −90）、最大 \|z\|=6.804（tilt ±90）**；45°/45° 具体：yaw 45/tilt 45 → \|y\|=6.526、\|z\|=4.954；yaw 45/tilt −45 → \|y\|=5.317、\|z\|=6.529；yaw −45 对称。其余 13 个 profile 在 ±45°/±45° 下也无越界（均 <10） | ✅ |
| 既有通用测试仍绿（平面/中心在体内/迎风尺寸/阻力/旋转） | `bodies.rs:1392-1434`、`flow` 42 测 | 全绿；独立实测 `frontal_width(0,0)=5.913`、`frontal_height(0,0)=4.036`、`drag@25=4750.17 N`、`body_sdf(0)=-0.297` | ✅ |

### 2. 材质逐面对齐（无 off-by-one）

独立穷举 345 面按材质的边数分布 / 包围盒 / 序号区间：

- `Body` 196 = 72 三角 + 112 四边 + 4 五边 + 6 十二边 + 2 十六边；bbox x[−6.750, 6.210]、y[±2.957]、z[−0.337, 3.024]（含车体/前翼/端板/尾翼/侧箱）
- `Tire` 96 = 96 四边；bbox x[−4.388, 4.253]、y[±2.835]、z[±1.013] → 恰为四只 24 段轮胎侧面
- `Engine` 39 = 31 四边 + 8 个 24 边；24 边面心恰在 8 个轮端（x=−3.375 / +3.24，y=±1.80/±2.66 与 ±1.62/±2.83）；四边面为 12 支柱 + 18 halo + 1 扩散器
- `Dark` 4 四边 = 座舱开口 + 2 进气口 + 底板；bbox x[−4.050, 4.050]、y[±1.215]、z[−0.351, 0.918]
- `StripeRed` 7 = 5 四边 + 2 六边（头盔侧面/封口）；bbox x[−1.350, −0.540]、y[±0.175]、z[0.918, 1.323]
- `Glass` 1 四边；x≡−1.350、y ±0.175、z 0.918..1.134（头盔前面罩）
- `Light` 2 四边；x=−6.804 / +6.075

材质切换区间（面序号）：`0..186 Body → 186..198 Engine(支柱) → 198..294 Tire → 294..302 Engine(轮毂盖) → 302 Dark(座舱) → 303..310 StripeRed(头盔) → 310 Glass(面罩) → 311..329 Engine(halo) → 329..339 Body(侧箱) → 339..342 Dark(进气口×2+底板) → 342 Engine(扩散器) → 343..345 Light`。与源码部件顺序完全一致。

真实渲染验证（`WindTunnelSim` 切到 `race_car` 后 `output().scene.polygons`）：345 个多边形，颜色计数 **Body 色 196、Tire 色 96、Engine 色 39、Dark 色 4、Light 色 2、StripeRed 色 7、Glass 色 1**，与 `face_materials` 计数逐项相等 → 逐面颜色映射无错位。

### 3. 钉死测试非空转

- `bodies.rs:1436-1525` `f1_car_has_wheels_wings_and_materials`：`face_materials` 存在且 len==faces.len()（1443）；≤420（1445-1449）；逐面 `assert_planar_convex`（1451-1453）；Tire 面 ≥4（实际 96）且 y 有正有负（1463-1467）；前/后轴 Tire 面心 x<0 / x>0（1468-1476）；max_z > 1.8×BODY_SCALE（1478-1488，实际 3.024 > 2.43）；非 Body 材质种类 ≥5（实际 6，1490-1499）；含 Body（1500-1503）；parts ∈ 3..=5（实际 4，1505-1509）；±45° 入洞（1511-1524，实际 ≤6.53）。全部断言非空转：材质缺失/全 Body/无尾翼/无胎/超预算/非平面/越界都会红；独立 RED 由 report 记录（改前 3 测失败：材质、name、label）。
- `mod.rs:1259-1302` `f1_car_name_and_action_mention_f1`：`profile.name` 含 `"F1"`（1265）、action label 含 `"F1"`（1272-1276），并按 Task 1 复审建议补真实混合材质渲染：polygons 数 == materials 数、Body 色面数 == Body 材质面数（196）、存在 Tire 色面（1277-1301）。非空转。
- 既有测试改动**仅 3 处**（与 report 一致，全仓 grep 确认无其他 `race car` 引用）：`mod.rs:1422` `("race_car", "race car") → ("race_car", "F1")`（改名必然配套）；`mod.rs:1726-1728` 与 `:1806` 线条上限 `< 1500 → < 3000`（见 Deviation review）。`hypersonic_speed_produces_blackout_plasma_sheath` 的 cube `< 1500`（`mod.rs:1670`）未动。其余既有测试期望值未改。

## Deviation review — 单件线条上限 1500 → 3000（`mod.rs:1728, 1806`）

**独立复算（Mach 2, wind=680, yaw=25, 0.5 s，与 `supersonic_output_stays_bounded_for_every_body` 同配置）：**

| body | 总 lines | 多边形 | 面顶点边线和 | 固定开销 |
|---|---|---|---|---|
| cube | 570 | 6 | 24 | 546 |
| sphere | 1458 | 240 | 912 | 546 |
| van | 576 | 7 | 30 | 546 |
| race_car | **2094** | 345 | 1548 | 546 |
| airliner | 1034 | 110 | 488 | 546 |
| j20 | 1046 | 113 | 500 | 546 |

- 固定开销精确拆解：烟雾 420 + `emit_tunnel` 50（12 棱 + 5 底横 + 7 底纵 + 2 远壁 + 8 风向箭头×3） + 激波锥 76（16 辐条 + 3×20 环） = **546**；若画面上出现 2 个旋涡箭头还会 +2×12 = 24（上限 **570**）。`mod.rs:1726-1727` 注释「~550」准确。
- race_car 面顶点边线和 = 1548（72×3 + 251×4 + 4×5 + 2×6 + 6×12 + 2×16 + 8×24），总 2094。独立全扫描（wind∈{25,60,680,3400} × angle∈{0,30,45,90,95,180,270,300} × tilt∈{0,−45,30,45,90}）：**F1 最坏 2118 条**（wind=680, yaw=0, tilt=0，多出 2 个旋涡箭头 24 条）；静置 2018 条（=420+50+1548）。
- **1500 上限必然不兼容 brief 强制规格**：F1 仅边缘线就 1548 > 1500；即使不算其它部件，6 段 16 边放样车身 352 边 + 4×24 段轮胎（96×4 + 48×4 = 576 边）+ 两片翼面 12 边封口等也远超。全局面数预算 420 面/车，若全为四边，最坏边线和 1680，加固定 546 = **2226 > 1500**；Task 5–8 还要继续加车辆。球体 1458 距 1500 仅余 42 条。因此该放宽**是必要的，不是为掩盖实现膨胀**。
- **3000 是否过松**：相对实测最坏 2118 还有 882 条余量，可容纳后续 ≤420 面车辆（平均 ≤5.85 顶点/面仍不越界）；同时仍能抓住失控增长（烟粒子暴增、激波锥/涡旋重复发射、面细分爆炸、非四边面滥用等）。**建议：保留 3000，不要回退 1500**；若想更紧可改 2500（当前最坏 2118 仍过，余 382）或写成 `420 * 5 + 700 = 2800`，但收益很小、且可能卡 Task 5–8 的 24 边轮毂/12 边翼面封口组合。结论：**可接受，不构成不可接受的弱化**。
- 附注：report 写「F1 实测最坏 2094」，独立扫描含旋涡箭头时为 2118（差 24），仍在 3000 内，仅为报告数字精度问题（Minor M5）。

## Findings by severity

### Critical
无。

### Important

1. **四个车轮与 halo 完全悬空，无任何轴/悬挂/支撑连接** — `bodies.rs:739-748`（轮胎）、`bodies.rs:770-777`（halo）、`bodies.rs:639-676`（车身）、`bodies.rs:715-716, 734-735`（端板）、`bodies.rs:778-790`（侧箱）。
   - **独立测量（世界坐标）**：前轴 x=−3.375；此处车身半宽仅 0.403×1.35 = **0.544**，前轮内侧面 y=1.33×1.35 = **1.7955** → **净空 1.252**（= 轮胎直径 2.025 的 62%）；前翼端板最近处在 x≤−4.97、y 2.82..2.96，与轮胎（x −4.388..−2.363、y 1.796..2.660）还有 ≥0.58 x 间隙。后轴 x=3.24；此处车身半宽 0.57×1.35 = **0.7695**，后轮内侧面 y=1.20×1.35 = **1.62** → 净空 **0.8505**；最近的侧箱后外角 (2.025, 1.215) 距轮胎表面仍有 ~0.45；后翼端板 x 从 4.563 起，后轮止于 4.2525 → 0.31 间隙。**四只轮胎与其余 32 个渲染块中任何一块都没有接触/相交**（独立验证：SDF 在两轮心为 +1.283，即完全在物理/车体之外）。
   - **默认视角可见性**：`initial_view`（`mod.rs:884-895`）distance ≈ 95、整个 60 长风洞入画，屏幕高约对应 79 世界单位；前轮 1.25 的间隙在默认 3/4 视角投影约 15–17 px，而轮胎直径仅 ~28 px——不放大就能看出轮胎是四颗漂浮的圆柱。
   - **为何算 Important**：design spec 成败标准要求「9 个车辆在画布上一眼能认出是哪种车…F1 有开轮和前后翼」；用户刚反馈过几何「很难看」。现有全部车辆件都是互相嵌接的（客机翼/发动机、火箭尾翼等），F1 是第一个出现大面积悬空零件的模型。虽然 brief 给的轮胎 y≈±1.65 与车体宽 ≤1.5 本身留下了间隙、且未点名要悬挂，但「位于前后轴」语义上需要轴/连杆，且补上连接件**不违反任何 brief/全局约束**、不动钉死断言。
   - **建议最小修复（任选其一，均留足预算）**：
     - 4 根轴杆（推荐，最省）：每个轮心一根 `extrude_xz` 细盒（或 8 段 `cylinder_y_at` 圆杆）从车体伸入轮胎内侧面：前轴 x∈[−2.62,−2.38]、y∈[0.30, 1.40]、z∈[−0.07,0.07]（y=0.30 在车体内，y=1.40 穿入轮胎 0.07）；后轴 x∈[2.28,2.52]、y∈[0.45, 1.30]、z∈[−0.07,0.07]。4 盒 = **+24 面 → 369 ≤ 420**；边线 +4×24=96 → 最坏 **~2214 < 3000**。材质用 `Engine`（与轮毂/支柱一致）或 `Dark`。若想更像 F1 摆臂：每轮上下两根薄盒（8 根 = +48 面 → **393**，+192 线 → ~2310），仍全在预算内。
     - halo：目前横杆/臂 z 0.97..1.05 base（1.31..1.42 world），其下方车身顶仅 ~0.50..0.56 base（~0.67..0.76 world），**悬空 0.55–0.65 world**；距头盔 x 0.05 base、y 0.17–0.21 base，也不接触。brief 写「3 段细薄凸块」，可在保持 3 段的前提下把其中一段做成前部立柱（落到鼻梁/座舱前缘）+ 两片回弯臂接到座舱侧缘；或经 coordinator 同意补 1 根细前支柱（+6 面）。至少不要让整个护架完全悬浮。
   - 修复后注意重跑：45° 入洞不受影响（新几何 y≤1.40 base = 1.89 world）；`f1_car_has_wheels_wings_and_materials` 的 ≤420 / 材质 / 轮胎断言仍应绿；线数最坏 2214–2310 < 3000。

### Minor（非阻塞）

- **M1 前翼两片翼面未接到端板**（`bodies.rs:677-716`）：主翼尖 y=2.05 base（2.768 world）vs 端板内侧面 y=2.09 base（2.822 world）→ **0.054 world 缝**；襟翼尖 2.00 base（2.70 world）→ **0.122 world 缝**。后翼与端板已重叠 0.03 base（接触）。建议把前翼展向改到 ±2.10~±2.12 base（端板内侧面 2.09）即可闭合，零面数成本、不越 y≤2.2。
- **M2 前/后灯是浮在车头/车尾外的零厚度单面**（`bodies.rs:804-815`）：前灯 x=−5.04 vs 鼻尖 x=−5.0（0.054 world 间隙），且灯面 0.16×0.09 base 大于鼻尖端面 0.06×0.0375 base；后灯 x=4.50 vs 尾端 4.40（0.135 world 间隙）。建议贴到 x=−4.99 / x=4.41 或顺车身斜度贴合；可选。
- **M3 座舱/头盔/底板的分层小缝与重叠**（`bodies.rs:750-803`）：座舱 Dark 四边面四角比其下方车身面高 0.05–0.07 base；头盔底 z=0.68 高于车体顶约 0.03–0.09 base（x=−0.4 处 0.03、x=−1.0 处 0.09）；底板四边 z=−0.26 距车体底 0.01–0.18 base、距侧箱底 0.11 base；扩散器（x 2.4→4.5）在 x∈[2.4,3.0] 与底板平面重合后上穿。近看像叠放的薄片；按 brief「单张面」实现，可接受；若顺手可把底板抬到贴车底、扩散器起点移到 x=3.0。
- **M4 物理块不含车轮（与 halo/头盔、侧箱外沿 0.2 base 条带）**（`bodies.rs:850-875`）：独立测得两轴轮心 `body_sdf = +1.283`，烟粒子会直接穿过四只轮胎；halo/头盔在 z>0.62 base 亦在 SDF 之外。这是 brief 明确列出的 4 个粗略块（且限 3–5 块）的必然取舍，**算合规**，report 也未声称包含车轮；仅提示：对「开轮式」风洞演示，若希望绕流能绕过轮胎，可在后续任务经 coordinator 裁定后加轴/轮粗块。
- **M5 report 数字精度**：report 写「F1 实测最坏 2094」；含 2 个旋涡箭头（`mod.rs:977-979` → `emit_vortex_arrows` 每箭头 12 线）时独立扫描最坏 **2118**（wind=680, yaw=0, tilt=0）。仍 <3000，不影响结论。
- **M6 design spec 的「引擎盖脊线」未实现**（design spec :56）：Task 4 brief 未列入要求，不算本任务缺陷；若后续想让 F1 更像真车可作为可选装饰（细长凸棱，Dark/Body）。
- **M7 陈旧文档与「长刺」归因**：
  - `mod.rs:4` 模块文档仍写 "race car"；`METADATA.hint` 仍是「赛车（带尾翼）」；`README.md:61,276,655,742,1192` 仍描述旧赛车——report 已声明 `METADATA`/README 留待 Task 9，不算本任务缺陷。
  - 用户说的「几何有刺」**不是本任务几何问题**：独立检查 F1 345 面全部平面/凸、偏差 <5e-7、无重复顶点、无退化面（最小 2×面积 0.006277，为鼻尖 16 边封口）；「刺」来自 sci-viz 的 epaint miter join 在尖锐屏幕角上飞出（`crates/sci-viz/src/scene.rs:486-584` 新加的 `has_safe_miter_corners`/mesh 回退，文件 mtime 19:36 晚于本任务报告），属并发代理的渲染修复。
- **M8 头盔配色对比**：`StripeRed (239,68,68)` 与车体 `RED (248,113,113)` 同属红系，对比中等；brief 明确允许「StripeRed 或 Light」，不构成偏差；若想让头盔更跳可用 Light。

## Commands run（actual outputs）

```
$ cargo fmt -p sci-sims -- --check ; echo FMT_SIMS_EXIT=$?
FMT_SIMS_EXIT=0

$ cargo fmt --all -- --check
Diff in .../crates/sci-viz/src/scene.rs:1365
Diff in .../crates/sci-viz/src/scene.rs:1377
Diff in .../crates/sci-viz/src/scene.rs:1395
Diff in .../crates/sci-viz/src/scene.rs:1445
FMT_EXIT=1
# 仅并发代理的 sci-viz/src/scene.rs（新增测试块的 rustfmt 排版）；sci-sims 两文件 fmt 干净。

$ cargo clippy -p sci-sims --all-targets -- -D warnings ; echo CLIPPY_SIMS_EXIT=$?
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.11s
CLIPPY_SIMS_EXIT=0

$ cargo clippy --workspace --all-targets -- -D warnings ; echo CLIPPY_WS_EXIT=$?
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.33s
CLIPPY_WS_EXIT=0

$ cargo test -p sci-sims flow
running 42 tests
test flow::bodies::tests::f1_car_has_wheels_wings_and_materials ... ok
test flow::bodies::tests::loft_faces_are_planar_and_convex ... ok
test flow::bodies::tests::compound_with_physics_ignores_render_faces_for_sdf ... ok
test flow::bodies::tests::materialized_profiles_align_with_faces ... ok
test flow::bodies::tests::vehicle_profiles_are_built_from_convex_planar_blocks ... ok
test flow::tests::f1_car_name_and_action_mention_f1 ... ok
test flow::tests::face_materials_color_the_rendered_polygons ... ok
test flow::tests::body_switch_actions_cover_all_test_bodies ... ok
test flow::tests::supersonic_output_stays_bounded_for_every_body ... ok
test flow::tests::output_stays_finite_across_bodies_angles_and_winds ... ok
...
test result: ok. 42 passed; 0 failed; 0 ignored; 0 measured; 272 filtered out; finished in 3.04s
TEST_FLOW_EXIT=0

$ cargo test --workspace
test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; ...   (sci-app)
test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; ...   (sci-core)
test result: ok. 314 passed; 0 failed; 0 ignored; 0 measured; ...  (sci-sims)
test result: ok. 52 passed; 0 failed; 0 ignored; 0 measured; ...  (sci-viz)
test result: ok. 0 passed ... (doc-tests ×3)
TEST_WS_EXIT=0
# 合计 422 passed / 0 failed。report 记 419（viz 49）为其收尾时实测；现 viz 52 是并发代理新增测试，与本任务无关。
```

独立 harness（`/tmp/f1review`，path 依赖 sci-sims/sci-core，未改仓库）关键输出：

```
profiles=14 total_render_faces=1079
  race_car     faces= 345 parts= 4 mats=Some(345)
car name="F1 赛车 (F1 car)" color=Rgba { r: 248, g: 113, b: 113, a: 255 } cd=0.7 stream=0.35 nose=None
material counts (345 faces): {"Body": 196, "Dark": 4, "Engine": 39, "Glass": 1, "Light": 2, "StripeRed": 7, "Tire": 96}
face lengths: {3: 72, 4: 251, 5: 4, 6: 2, 12: 6, 16: 2, 24: 8}
max planarity dev=0.000000 non_convex=0
bbox x[-6.804,6.210] y[-2.957,2.957] z[-1.013,3.024]
max z=3.024 (face 174, len 4) 1.8*scale=2.430
tire faces=96 front=48 rear=48 tire bbox x[-4.388,4.253] y[-2.835,2.835] z[-1.013,1.013]
BODY_SCALE=1.35 frontal_width(0,0)=5.913 frontal_height(0,0)=4.036
body_sdf(0)=-0.2970 normal=Vec3 { x: 0.0, y: -0.0, z: -1.0 }
drag@25=4750.17
yaw -45 tilt -45: max|y|=5.317 max|z|=6.529
yaw -45 tilt 45:  max|y|=6.526 max|z|=4.954
yaw 45 tilt -45:  max|y|=5.317 max|z|=6.529
yaw 45 tilt 45:   max|y|=6.526 max|z|=4.954
worst |y|=6.804 at (-90.0, 0.0) worst |z|=6.804 (limit 10)
physics parts=4 faces per block=[7, 5, 6, 6]
  sdf at origin = -0.297
  sdf at front tire (-3.375, 2.2275, 0) = 1.283
  sdf at rear tire (3.24, 2.2275, 0) = 1.283
  sdf at rear wing top (5.265, 0, 2.97) = -0.027
sim cube         lines= 570 polygons=   6 poly_edges=  24 spheres=420
sim sphere       lines=1458 polygons= 240 poly_edges= 912 spheres=420
sim race_car     lines=2094 polygons= 345 poly_edges=1548 spheres=420
race_car rest polygons=345 colors={Engine:39, StripeRed:7, Body:196, Light:2, Tire:96, Glass:1, Dark:4}
race_car lines at rest=2018
F1 Mach2 yaw45 tilt45: lines=2094 polygons=345
F1 worst lines over sweep = 2118 at wind=680 angle=0 tilt=0
action label="F1 赛车 (F1 car)"
  desc="开轮式 F1 赛车：前翼、大尾翼和大后轮带来下压力，也带来不小的阻力——转一转看空气怎么绕过尾翼"
labels=["F1 赛车 (F1 car)", "风 (wind)"]
duplicate vertex pairs (<1e-4) across faces: 0
min pairwise vertex distance within a face: 0.009448
min 2*area=0.006277 max 2*area=37.179
```

## 结论与给 coordinator 的建议

1. Spec 全部满足，可记为 **Spec compliance ✅**；线条上限 1500→3000 的偏离经独立复算**属必要且合理**，建议接受（保留 3000；不必回退，最多可收紧到 2500）。
2. Quality 判 **Needs fixes**，唯一阻塞点是 **Important 1**：补轮轴/悬挂连接件（推荐 4 根细轴杆，+24 面 → 369，最坏 ~2214 线），并顺带处理 halo 悬空（保持 3 段改形，或经裁定补 1 根前支柱）；M1（前翼尖接端板，零成本）可一并做。其余 Minor 可留到 Task 9 收尾或不做。
3. 「长刺」不是本任务几何缺陷；`cargo fmt --all` 当前红是并发 sci-viz 改动所致，`cargo fmt -p sci-sims -- --check` 绿。
