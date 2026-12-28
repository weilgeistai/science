# Task 4 Fix-Round Review Findings — F1 赛车（`race_car`）

Reviewer: fresh independent re-reviewer (read-only except this file; no source files modified)
Scope: Round-1 findings `.superpowers/sdd/2026-12-27-wind-tunnel-bodies/task-4-review-findings.md`（Important 1 轮胎/halo 悬空；Minor M1 前翼尖缝、M2 灯片悬空）、`task-4-brief.md`、更新后的 `task-4-report.md`、`progress.md`、`crates/sci-sims/src/flow/bodies.rs`（race_car 段与测试）、`crates/sci-sims/src/flow/mod.rs`（测试）。
Verification method: 逐行读代码 + 在 `/tmp/f1fixreview` 建独立 path 依赖 harness（只读调用 `sci_sims::flow::bodies::profiles/body_sdf/rotated_faces` 与 `WindTunnelSim`，未改仓库）：
- 从 6 个 `LoftSection` 独立重建 16 边形放样截面（按 x 线性插值环顶点；先验证与源码三角化/四边形面在任意 x 的截面一致），对真实倾斜叉臂多边形（非 bbox）与 halo 棱柱做 3D 网格布尔体积，量测「车体—摆臂 / 车体—halo / halo 段间」嵌入与重叠；
- 按共享顶点把 87 个 Engine 面独立聚类（8 叉臂×6、3 halo×6、2 鹅颈支柱×6、4 轮毂盖×1、1 扩散器×1）；
- 重算材质/平面/凸性/45° 入洞/线条数/渲染色数；模拟变异（去掉叉臂面、回退旧 halo）验证测试非空转。

## Verdict: **Accept fix round**

Round-1 唯一 Important（轮胎/halo 悬空）与 M1/M2 均已实质修复；无新增 Critical/Important；无正确性、测试非空转、物理、预算或性能问题。仅余若干非阻塞 Minor（见下）。验证三件套全绿。

## Round-1 finding resolution

| Round-1 item | Status | Independent evidence (base × 1.35 = world) |
|---|---|---|
| **Important 1a** 四轮悬空 | ✅ Fixed | 8 根上下叉臂（`bodies.rs:749-785`，`extrude_xy` 6 四边形 ×8 = +48 面，Engine）。每个象限 2 根（上 z[0.16,0.24]、下 z[-0.06,0.02] base）；前轴根 y=0.30、外端 y=1.44（穿入胎内缘 1.33 共 **0.110 base = 0.149 world**）；后轴根 y=0.42、外端 y=1.32（穿入胎内缘 1.20 共 **0.120 base = 0.162 world**）；外端在轮胎半径内（外角到轮心最大 r=0.283/0.347 base < 0.75），不穿出胎外侧。根顶点 `body_sdf` 全负（−0.16…−0.28 base = −0.216…−0.378 world）。上臂根面 100% 在放样车体内（前上 6.84%、后上 16.07% 臂体积嵌入）；后下臂根面 79–80% 嵌入；**前下臂仅角部轻触车底（根面 2.0%、体积 0.01%、最大深度 0.017 base = 0.023 world）**——见 Minor 1（不阻塞：上臂完整承力、仍与车体几何相交、默认视角残隙 ≤0.045 world≈0.6 px）。轮-体原净空仍在（前 1.252、后 0.8505 world），现由叉臂桥接；臂尺寸 0.40–0.54 × 1.54 × 0.108 world，不是碎条。 |
| **Important 1b** halo 悬空 | ✅ Fixed | 3 段仍 18 面 Engine（`bodies.rs:807-816`），改为前斜立柱 + 左右侧臂。**前立柱**（x −1.50..−1.10、z 0.40..1.04、y ±0.38 base）：棱柱体积 **17.9%** 嵌入放样车体；底角落在车身顶 0.439–0.536 base 以下 0.04–0.14 base（0.054–0.189 world）。**两侧臂**（y 0.30..0.38 base）：后下端 z=0.56 嵌入座舱侧车顶 0.571–0.600 base 以下（外 y 0.38 处 0.011–0.017 base = 0.015–0.023 world，内 y 0.30 处最多 0.04 base = 0.054 world）；臂体积 **4.9%** 嵌入车体。臂前上端与前立柱**共享顶点** `(-1.10, ±0.38, 1.04)` 且体积重叠 **8.7% 臂体积**。三段各自有 `body_sdf<0` 顶点（立柱 min −0.1234、每臂 min −0.0583 base）。旧 halo 全部角点 `body_sdf` min **+0.3532 base**（>0，旧版必红）。 |
| **M1** 前翼尖未接端板 | ✅ Fixed | 主翼展 ±2.11、襟翼 ±2.10 base（`bodies.rs:682,687,692,704`）；端板内侧面 ±2.09 base（外 ±2.19）。主翼尖穿入端板 **0.020 base = 0.027 world**，襟翼穿入 **0.010 base = 0.0135 world**（原缝 0.054/0.122 world 已闭合）。翼尖处 z 范围（主 0.0028–0.0572、襟 0.1177–0.1623 base）均在端板 z 轮廓内（x=−4.60→z[−0.04,0.18]、x=−4.15→[−0.04,0.229]、x=−3.70→[−0.04,0.182]）。 |
| **M2** 灯片悬空 | ✅ Fixed | 前灯 x=−5.002（鼻尖端面 x=−5.0）→ 在鼻尖**外侧** 0.002 base = 0.0027 world，y ±0.045 / z 0.075..0.125 完全覆盖鼻尖截面（y ±0.03 / z 0.08125..0.11875）；后灯 x=4.402（尾端面 x=4.4）→ 在尾端外侧 0.0027 world，y ±0.08 / z 0.10..0.22 位于尾端截面（y ±0.32 / z −0.04..0.36）内。未被车体吞没、肉眼贴齐、0.0027 world 防 z-fighting。 |

## Independent numbers (fix round)

### Render geometry / budgets
- `profiles=14`, 全部渲染面 **1127 ≤ 3200**；`race_car`：**393 面 ≤ 420**（余 27），`face_materials.len() == 393`。
- 面边数：`{3:72, 4:299, 5:4, 6:2, 12:6, 16:2, 24:8}`（较首轮 4 边 +48，恰为 8 叉臂）；面顶点边线和 **1740**。
- 材质计数：**Body 196 / Tire 96 / Engine 87 / Dark 4 / Light 2 / StripeRed 7 / Glass 1**（Engine = 31 旧 + 48 叉臂 四边 + 8 个 24 边轮毂盖；共 6 种非 Body）。真实渲染 `WindTunnelSim` 393 polygons 的颜色计数逐项相同（196/96/87/4/2/7/1），逐面材质无错位。
- 平面/凸/退化：最大 Newell 偏差 **4.77e-7**（<0.05）；全部凸；面内重复顶点对 0；最小 2×面积 0.006277（鼻尖 16 边形封口，未变）。
- 物理块独立：仍 4 块、每块平面数 **[7,5,6,6]**（共 24 面），叉臂未进物理块；`body_sdf(0,0,0) = −0.2970`、胎心 SDF **+1.2825**（与首轮一致）；`frontal_width=5.9130`、`frontal_height=4.0365`。
- 轮胎：前轴 cx=−2.5、y 1.33..1.97（宽 0.64 base = 0.864 world）、24 四边×2；后轴 cx=2.4、y 1.20..2.10（宽 0.90 base = 1.215 world，**后/前 = 1.406**）；z ±0.75 base（world ±1.0125）；世界内缘 1.7955 / 1.62；对应轴处车身半宽 0.544 / 0.7695 world。
- 入洞：yaw/tilt ±45° 四组合 max|y|=6.5262、max|z|=6.5294；yaw∈{−180,−90,−45,0,45,90,180}×tilt∈{−90,−45,0,45,90} 全场最坏 **|y|=|z|=6.7527 < 10**。
- 线条：静置 **2210**（420 烟雾 + 50 风洞 + 1740 面边）；全扫描 4 wind × 9 angle × 5 tilt 最坏 **2286**（wind=680, angle=0, tilt=0）；Mach 2 / yaw 25 / 0.5 s = 2286；若加 2 个旋涡箭头（+24）上限 **2310 < 3000**。测试仍为 `< 3000`（`mod.rs:1728, 1806`），cube `< 1500`（`mod.rs:1670`）未动。

### Test non-vacuity (independent mutation simulation)
- 车轮连接断言（`bodies.rs:1525-1572`）：对每象限求 Tire 面 bbox，检查是否存在 rooted（顶点 `body_sdf<0`）且与胎 bbox y 重叠 >0.05、x/z 重叠 >0 的 Engine 面。
  - 独立复算：用全部 Engine 面 → **[FR, FL, RR, RL] = [true, true, true, true]**；**剔除 48 个叉臂面（索引 345..392）→ [false, false, false, false]**。FR 象限其余 Engine 面中与轮胎 bbox 重叠者 **0 个**。→ 去掉叉臂必红，非空转。
- halo 锚定断言（`bodies.rs:1573-1587`）：过滤 x<0、|y|<1.0、含 z>0.5 顶点（源码世界坐标阈值）的 Engine 面。独立复算**恰好 18 面**（无漏无多；叉臂 z 最大 world 0.324 < 0.5 被排除）。
  - 回退首轮 halo（x −1.25..−1.05 横杆 + x −1.25..−0.45 臂，y ±0.30..0.38，z 0.97..1.05 base）：所有角点 `body_sdf` min = **+0.3532 base > 0** → 必红。
  - 当前：前立柱 min −0.1234 base、左右臂各 min −0.0583 base（三段都各有嵌入点）。
- 实现者报告的两条 mutation RED 信息与上述独立复算一致。

## Findings by severity

### Critical
无。

### Important
无。Round-1 Important 1 已由 8 叉臂 + 重塑 halo 实质解决。

### Minor（非阻塞，可留待收尾或不做）

1. **前下叉臂根部仅角部轻触放样车底**（`bodies.rs:750,758`）：对真实倾斜多边形做精确积分，前下臂（z −0.06..0.02 base）与放样车身交集仅 **0.000004 base³ = 0.01% 臂体积**，根面仅 **2.0%** 在车体内（最大穿深 0.017 base = 0.023 world，位于 x≈−2.45, y=0.30）；根面其余部分在车底下方 0.001–0.033 base（≤0.045 world）。原因：车身在该 x 的下表面随 y 外扩上翘（y=0.30 处底 z≈0.021@x=−2.55 → −0.009@x=−2.35），而臂 z 顶=0.02。仍满足 brief/复审标准「root 有 `body_sdf<0` 顶点」「非独立碎条」，且前轮另有上臂 100% 根面/6.84% 体积稳固嵌入；默认视角残隙约 0.6 px，肉眼仍读作相连。可选微调：把前下臂根 y 从 0.30 降到 ~0.22 base（该处车底 z≈−0.04，根可全截面入体），零面数成本。
2. **halo 前立柱为全座舱宽板而非细中央柱**（`bodies.rs:809-813`）：y ±0.38 base（宽 1.026 world，占车宽 17%，略宽于座舱开口 0.81 world），在 x≈−1.44..−1.10 穿过座舱 Dark 四边形前部（该处高 0.19 world 的横条）。x 向厚度 0.14 base = 0.19 world，确实「薄」；作为 halo 前拱/前环视觉上成立，且 brief 只要求「3 段细薄凸块」、Round-1 建议正是「把一段做成前部立柱」。非缺陷，仅造型注记。
3. **halo 锚定断言比注释弱**（`bodies.rs:1573,1582-1586`）：注释写「3 段都必须有支点」，但断言只是 18 面整体 `.any()`；若日后仅一根侧臂脱落而立柱仍在，测试仍会绿（当前三段各自都有负 SDF 顶点，几何无问题）。可改为按 3 段（按连通/位置）分别断言。
4. **车轮连接断言用物理 `body_sdf`，比放样渲染体宽松**（`bodies.rs:1553-1566`）：前下臂在物理块内 root 全负（−0.216..−0.378 world）但渲染体仅 2% 根面相交（见 Minor 1）。断言能抓「无叉臂」，但抓不到「叉臂只碰渲染体一点点」。可选：额外要求臂与放样体近似相交，或把根 y 移入车体（Minor 1）。
5. **M1 端板搭接偏浅**（`bodies.rs:682,687,692,704`）：主翼尖入端板 0.027 world、襟翼 0.0135 world（端板厚 0.135 world，襟翼仅 10%）；已无可见缝，但若想更稳可把襟翼展向改 ±2.12（仍 ≤2.2 brief 上限、零面数）。
6. **报告数字小偏差**（`task-4-report.md:129`）：「两侧臂后下端 z=0.56 落在座舱侧车身顶（≈0.58–0.59）内」——0.58–0.59 是 y≈0.34 中段值；外缘 y=0.38 车顶实测 0.571–0.577 base，嵌入 0.011–0.017 base（0.015–0.023 world），内缘 y=0.30 可达 0.04 base（0.054 world）。仍确实嵌入，仅报告精度。另 report 前车体半宽写 0.39，x=−2.5 处实测 0.4029 base（不影响结论）。
7. **首轮遗留 Minor 未在本轮范围**（按 report 声明保留）：M3 座舱/底板/扩散器分层小缝、M4 物理块不含车轮/叉臂、M6 引擎盖脊线未做、M7 `flow/mod.rs:4` 模块文档与 `METADATA`/README 仍写旧「赛车」、M8 头盔 StripeRed 对比度。均不阻塞，Task 9 或可选。

### Quality / self-intersection check
- 叉臂穿入轮胎内侧 0.11–0.12 base、穿入车体、halo 三段互叠并嵌入车顶、前翼尖入端板、前立柱穿过座舱开口前缘 Dark 面：均为 brief 允许/预期的嵌接式建模（既有车辆同样以重叠块拼接）。
- 叉臂上/下臂在轮心附近 z=0.16..0.24 / −0.06..0.02 base（世界 0.216..0.324 / −0.081..0.027），相对轮半径 0.75 base 位置合理；与底板（z=−0.26 base）、扩散器（x≥2.4 base）、侧箱（x≤1.5 base）无意外穿插；叉臂全部四边形平面凸，无退化面。
- z 范围：世界 −1.0125（胎底）..3.0240（尾翼端板顶）；尾翼 > 2.43 要求满足（3.024）。

## Commands run (actual outputs)

```
$ cargo fmt --all -- --check ; echo FMT_EXIT=$?
FMT_EXIT=0

$ cargo clippy -p sci-sims --all-targets -- -D warnings ; echo CLIPPY_SIMS_EXIT=$?
    Checking sci-sims v0.1.0 (/Users/weltgeist.ai/dev/yzak_adventure/science/crates/sci-sims)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.62s
CLIPPY_SIMS_EXIT=0

$ cargo clippy --workspace --all-targets -- -D warnings ; echo CLIPPY_WS_EXIT=$?
    Checking sci-viz v0.1.0 (.../crates/sci-viz)
    Checking sci-sims v0.1.0 (.../crates/sci-sims)
    Checking sci-core v0.1.0 (.../crates/sci-core)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.60s
CLIPPY_WS_EXIT=0

$ cargo test -p sci-sims flow
running 42 tests
...
test flow::bodies::tests::f1_car_has_wheels_wings_and_materials ... ok
test flow::tests::f1_car_name_and_action_mention_f1 ... ok
...
test result: ok. 42 passed; 0 failed; 0 ignored; 0 measured; 274 filtered out; finished in 3.14s
TEST_FLOW_EXIT=0

$ cargo test --workspace
test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; ... (sci-app)
test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; ... (sci-core)
test result: ok. 316 passed; 0 failed; 0 ignored; 0 measured; ... (sci-sims)
test result: ok. 56 passed; 0 failed; 0 ignored; 0 measured; ... (sci-viz)
test result: ok. 0 passed; ... (doc-tests ×3)
TEST_WS_EXIT=0
# 合计 428 passed / 0 failed；viz 56（report 收尾时 52）为并发代理新增测试，与本任务无关。
```

Scoped files / mtimes at review time: `crates/sci-sims/src/flow/bodies.rs` 19:49:50、`crates/sci-sims/src/flow/mod.rs` 19:49:10（fix 后未再被并发改写）；`crates/sci-app/src/simulation.rs` 19:48:15（早于 fix，为 Task 3 裁定改动，非本轮）。

独立 harness（`/tmp/f1fixreview`，path 依赖 sci-sims/sci-core，未改仓库）关键输出：

```
profiles=14 total_render_faces=1127
race_car: faces=393 materials_len=393 parts=4 planes_per_block=[7, 5, 6, 6] BODY_SCALE=1.35
material counts (393): {"Body":196,"Tire":96,"Engine":87,"Dark":4,"Light":2,"StripeRed":7,"Glass":1}
face lengths: {3:72, 4:299, 5:4, 6:2, 12:6, 16:2, 24:8}
bbox world x[-6.7527,6.2100] y[-2.9565,2.9565] z[-1.0125,3.0240]
max planarity dev=0.000000477 all_convex=true min 2*area=0.006277 duplicate pairs=0
tires: front y 1.33..1.97 base (world 1.7955..2.6595), rear y 1.20..2.10 (world 1.6200..2.8350), z ±0.75
Engine comps: 8 wishbones×6, 3 halo×6 (shared-vertex cluster), 2 pillars×6, 4 hubs×1, diffuser×1
EXACT arm prism vs loft body:
  front upper R/L: root-slab inside 100.0%, isect 6.84% arm vol
  front lower R/L: root-slab inside 2.0%,  isect 0.01% arm vol
  rear  upper R/L: root-slab inside 100.0%, isect 16.07% arm vol
  rear  lower R/L: root-slab inside 79.3/80.5%, isect 3.28% arm vol
  tire penetration: front 0.110 base = 0.1485 world, rear 0.120 base = 0.1620 world
HALO:
  exact source test filter match = 18 (no false pos/neg)
  front pillar prism: 17.9% volume inside loft body; arm_R/L: 4.9% each; pillar∩arm_R = 8.7% arm vol
  current vertex SDF min: pillar -0.1234, arm_R -0.0583, arm_L -0.0583 (base)
  old round-1 halo vertex SDF min = +0.3532 (base)
FRONT WING:
  main tip |y|=2.1100 base (2.8485 world), flap tip=2.1000 (2.8350), endplate inner=2.0900 (2.8215)
  overlaps: main 0.0200 base (0.0270 world), flap 0.0100 base (0.0135 world)
LIGHTS:
  front x=-5.002 vs cap x=-5.0 => 0.002 base (0.0027 world) upstream, covers cap
  rear  x= 4.402 vs cap x= 4.4 => 0.002 base (0.0027 world) aft, inside cap
PHYSICS: parts=4 planes [7,5,6,6]; sdf(origin)=-0.2970; sdf(tire centers)=+1.2825
TUNNEL: worst |y|=6.7527 (yaw -90), worst |z|=6.7527 (tilt -90); 45/45 combos max|y|=6.5262 max|z|=6.5294
SIM: rest polygons=393 lines=2210 edges=1740; colors match materials exactly
     worst sweep lines=2286 (wind=680 angle=0 tilt=0); Mach2 yaw25 0.5s = 2286
TEST NON-VACUITY:
  connection [FR,FL,RR,RL] all Engine = [true,true,true,true]
  connection WITHOUT wishbone faces = [false,false,false,false]
  non-wishbone FR Engine faces overlapping FR tire bbox = []
```

## 结论与给 coordinator 的建议

1. **Verdict: Accept fix round.** Round-1 唯一阻塞点已解决：4 个车轮各由上下两根全尺寸叉臂接到车体（前/后上臂 100% 根面埋入车体；后下臂 ~80%），halo 三段重做成「前斜柱 + 左右侧臂」并同时锚进座舱前缘/侧车顶、段间共享顶点且体积重叠；M1/M2 已闭合/贴齐；预算、材质对齐、物理独立、平面凸性、45° 入洞、线条上限（最坏 2286，理论上限 2310 < 3000）全部满足；三件套 fmt/clippy/flow/workspace 全绿。
2. 非阻塞 Minor 可留到 Task 9 或忽略；若收尾想再顺一手，建议只做两处零面数微调：前下叉臂根 y 0.30→0.22 使根面全嵌入车底（Minor 1），襟翼展向 ±2.10→±2.12 加深端板搭接（Minor 5）；另可选把 halo 锚定断言按 3 段分别断言（Minor 3）。
