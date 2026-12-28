# Task 4 复审报告 — 3D 玻璃瓶 + 3D 球形气球 + 到达的 CO₂ 在气球里漂浮

复审人：独立 fresh reviewer（只读，未改任何源文件）
日期：2026-12-26
结论：**spec ✅（所有钉死项逐条核对无偏差）· 质量 Approved**
发现：**0 Critical / 0 Important / 4 Minor**（全部为测试强度或 brief 固有视觉 nit，不阻塞）

---

## 验证结果（本机实跑）

```
cargo fmt --all -- --check          → 无 diff（exit 0）
cargo clippy --workspace --all-targets -- -D warnings → 无输出，Finished
cargo test --workspace              → 267 passed / 0 failed
  sci-app 30 / sci-core 15 / sci-sims 199 / sci-viz 23
```

- 267 vs README 265：已知跨计划偏差（sound-waves 计划在 T4 之后给 sci-app 加了 2 个测试），按指示不作为 T4 发现，归入 README 修复波。
- `cargo test -p sci-sims reaction::` → 37 passed（mod.rs 30 + molecules.rs 7），含全部新测试
  `bottle_is_three_dimensional` / `liquid_is_three_dimensional` /
  `arrived_co2_stays_and_drifts_inside_balloon` / `five_scoops_all_fly_into_balloon_and_stay_in_it`。

---

## Brief 钉死项逐条核对（全部 ✅）

### 常量（`crates/sci-sims/src/reaction/mod.rs`）
| 钉死值 | 代码 | 行 |
|---|---|---|
| `LIQUID_RADIUS 8.35` | 同 | mod.rs:75 |
| `LIQUID_BOTTOM_Z 0.2` | 同 | mod.rs:77 |
| `RING_SEGMENTS 32` | 同 | mod.rs:79 |
| `LIQUID_SIDES 12` | 同 | mod.rs:81 |
| 玻璃圈宽 0.22 / 竖线肩线 0.18 / 液面圈 0.15 | `GLASS_RING_WIDTH/GLASS_WALL_WIDTH/LIQUID_RING_WIDTH` | mod.rs:83-87 |
| `BALLOON_SLOT_RADIUS 0.72` | 同 | mod.rs:94 |
| `BALLOON_CO2_SCALE 0.65` | 同 | mod.rs:96 |
| `COLOR_LIQUID_SIDE rgba(250,240,200,36)` | 同 | mod.rs:100 |
| `COLOR_BALLOON_FILL → with_alpha(252,165,165,200)` | 同 | mod.rs:103 |
| 删除 `BALLOON_SIDES` / `COLOR_BALLOON_RIM` / `balloon_corners` / `balloon_span` | grep 全 workspace 无命中 | — |

### 几何
- `push_ring(scene, z, radius, color, width)`：32 段闭合 XY 圆环，端点 `(r·cos, r·sin, z)`，签名与 brief 一致 — mod.rs:727-741 ✅
- 瓶壁 3 圈环：z 0.0/13.5(BOTTLE_BODY_TOP)/17.0(NECK_TOP_Z)，半径 8.5/8.5/1.6，宽 0.22 — mod.rs:461-475 ✅
- 8 角竖线（z 0→13.5）+ 8 条肩线（(8.5cos,8.5sin,13.5)→(1.6cos,1.6sin,17.0)），宽 0.18 — mod.rs:476-496 ✅；`COLOR_GLASS` 线 112 条，测试钉死（mod.rs:1514-1522、1582）✅
- 液面圆盘：32 角 `(8.35cos, 8.35sin, 10.5)`、`COLOR_LIQUID` — mod.rs:501-513 ✅；旧 XZ 单多边形已不存在 ✅
- 液面圆环 `push_ring(10.5, 8.35, COLOR_GLASS, 0.15)` → 有液体共 144 条玻璃线（测试 mod.rs:1553-1561 钉死 144）✅
- 12 片侧面四边形，角序 (a0,0.2)→(a1,0.2)→(a1,10.5)→(a0,10.5)，色 rgba(250,240,200,36)；液体多边形共 13（测试 mod.rs:1543、1621）✅
- 气球 `Sphere{center:(0,0,NECK_TOP_Z+radius), radius, COLOR_BALLOON_FILL}`，`radius = 1.4+3.4·frac`（mod.rs:283-286、601-605）；不再 push 气球多边形/边线 ✅
- 标签 `at = center_z + radius + BALLOON_LABEL_GAP` ≡ `NECK_TOP_Z + 2·radius + 1.0` — mod.rs:614-619 ✅
- 相机预设 yaw 0 / pitch 0.30 / distance 40 / target (0,0,13.5) 不变（mod.rs:928-937，测试 initial_view_frames_the_inflated_balloon 钉死）✅

### 气球内 CO₂ 漂浮
- 状态 `balloon_co2: Vec<BalloonCo2{slot,phase}>` — mod.rs:179-186、216 ✅
- `random_slot`：`u/theta/cos_phi` 各一次 `unit_f32()`、`r = u.cbrt()·0.72`、`phase = unit_f32()·TAU`，调用顺序与 brief 完全一致（同 seed 同序列）— mod.rs:292-305 ✅（代码多了 `sin_phi = (1-cos_phi²).max(0.0).sqrt()` 的 0 下界保护，数学上等价，非偏差）
- 飞行目标 `target = (0,0,center_z) + slot·radius`，radius 每帧取当前气球半径 — mod.rs:709、584 ✅
- 到达（`time ≥ spawn_time + FLIGHT_SECS`）：移除 flight、`co2_delivered` 封顶 198、`(slot,phase)` 推入 `balloon_co2` — mod.rs:799-812 ✅
- 漂浮位置解析式：`center + slot·radius + radius·(0.06 sin(t·0.9+φ), 0.06 sin(t·1.1+1.3φ), 0.06 cos(t+0.7φ))` — mod.rs:715-724 ✅；用 `push_co2(pos, BALLOON_CO2_SCALE)` 绘制 — mod.rs:607-613 ✅
- `reset` 清空 `balloon_co2` — mod.rs:773（测试 mod.rs:1372 断言）✅
- `same_seed_same_result` 覆盖 rng 序列（`a.output()==b.output()`，含漂浮原子位置）— mod.rs:1391-1402 ✅
- 碳守恒：`C 球数 == intact + 66·6 + flights + balloon_co2.len()` — mod.rs:1686-1689 ✅
- `atom_spheres` 工具（0.36 上界）自动排除气球球（≥1.4）、图例球（0.40）、粉末球（0.5）✅

### 测试（mod.rs）
- `empty_scene_shows_spoon_legend_and_limp_balloon`：勺子/图例保留、玻璃线 112、液体多边形 0、球半径 1.4±1e-4、球心 `Vec3::new(0,0,17.0+1.4)` 精确相等 — mod.rs:1495-1535 ✅
- `balloon_grows_only_on_arrival`：t=0 与 0.1 s 半径 1.4（未到达不鼓）；到 delivered==1 后半径 `1.4+3.4/198`±1e-4、center.z=17+radius、x=y=0 — mod.rs:1124-1167 ✅
- `done_scene_keeps_liquid_and_balloon`：半径 `1.4+3.4·132/198`±1e-2、玻璃线 144、液体多边形 13、无勺子 — mod.rs:1538-1570 ✅
- `bottle_is_three_dimensional`：112 条、存在 |y|>1 圆环段、恰 8 条 z 13.5→17.0 肩线、z 覆盖 0/13.5/17.0（1e-3）、坐标有限 — mod.rs:1573-1613 ✅
- `liquid_is_three_dimensional`：13 个多边形、恰 1 个全角 z≈10.5 且 y 非零（圆盘）、12 个侧面各 2 角 z≈0.2 + 2 角 z≈10.5 且 y 非零 — mod.rs:1616-1653 ✅
- `arrived_co2_stays_and_drifts_inside_balloon`：`balloon_co2.len()==1`、球心 z=17+radius（±1e-4）、3 原子（C+2O，半径 ≤0.143）距球心 < radius、碳守恒、再跑 0.5 s 位移 >1e-3 且仍在球内 — mod.rs:1656-1727 ✅（强度见 Minor-1）
- `five_scoops_all_fly_into_balloon_and_stay_in_it`：Done、delivered==198、`balloon_co2.len()==198`、槽长 ≤0.72+1e-3、球坐标有限 — mod.rs:1730-1758 ✅
- `reset_clears_everything` 追加 `balloon_co2.is_empty()` — mod.rs:1372 ✅

### sci-app 改动范围
- 只在 `co2_balloon_label_stays_inside_the_canvas_at_full_inflation` 的包围盒扫描追加 spheres（`min_z=min(center.z−radius)`、`max_z=max(center.z+radius)`）— simulation.rs:1011-1014 ✅。且该改动是**必要的**：气球从 16 边形改成 Sphere 后，若不扫 spheres，max_z 只会来自玻璃口环 z=17，对气球的取景断言就变空转；扫 spheres 后 max_z=26.6（气球球顶），与旧 2D 多边形口径一致，阈值（>8%、差<20%）无需放宽即通过 — simulation.rs:1023-1038 ✅
- 另一测试 `co2_balloon_screen_renders_headlessly_through_full_reaction` 与 Task 2 钉死口径一致：camera yaw≈0/pitch 0.30/distance 40/target.z 13.5（simulation.rs:871-882）、1200×1/60=20 s（:900-902）、反应结束/67/`132 / 198 个`/小窗标题断言、阈值未动 ✅（无 git 可 diff，以当前文本与 Task 2 ledger 记载吻合为据）

### README 准确性（T4 新句 vs 实现）
- 目录第 16 条（README.md:83-93）「3D 球形气球里慢慢飘」「3D 玻璃瓶（圆环瓶身 + 肩部）」「3D 液柱」— 与实现一致 ✅
- 「第十六个模拟」（README.md:371-378）：三圈圆环+8 竖线+8 肩线、液面圆盘+12 侧面、气球 3D 球体半径 1.4→4.8、飞抵 CO₂ 不消失按槽位漂浮 — 全部与代码一致 ✅
- 科学依据（README.md:925-926）、目录树 reaction 行（README.md:525-528）、覆盖清单（README.md:995-997：112 条玻璃线、13 个多边形、槽位 ≤0.72、5 勺 198 个全在内、会漂动）— 全部与实现/测试一致 ✅
- 测试总数 265：已知偏差，不作为 T4 发现（见上）。

---

## 发现清单

### Critical
无。

### Important
无。

### Minor

**Minor-1（测试强度）：漂移冻结不被位移断言捕获（brief 固有，非实现偏差）**
- 位置：`crates/sci-sims/src/reaction/mod.rs:1691-1712`
- 场景：若把 `balloon_co2_position` 的 wobble 整个删掉（漂移冻结），0.5 s 内气球半径因新到达仍增长约 0.10（1 勺约 +6 个到达 → Δr=3.4·6/198≈0.103），`slot·Δradius ≈ 0.407·0.103 ≈ 0.042 > 1e-3`，断言 `(after−before).length() > 1e-3` 仍通过。
- 缓解：代码比 brief 多做了一步「渲染出的 C 原子位置 ≈ 解析位置（0.02）」（mod.rs:1715-1719），能抓「渲染层丢了 wobble」；但两边共用同一函数，函数本身冻结则无人报警。
- 判定：brief 钉死的就是这个测试口径（位移>1e-3），T4 按钉死实现，不算违规；记录供将来加固（例如固定 delivered 后对比，或直接对解析式断言）。

**Minor-2（视觉 nit，brief 固有）：到达瞬间有 ≤0.104·radius 的位置跳变**
- 位置：mod.rs:709（飞行终点= center+slot·radius）vs mod.rs:723（漂浮起点= 同点 + wobble·radius）
- 场景：满气球（r=4.8）时 wobble 最大 0.50 世界单位（≈7 px），每个 CO₂ 到达瞬间分子会从槽位点「跳」到带 wobble 的漂浮点。brief 同时钉死了这两个公式，实现只能如此；量级小、每 0.08 s 一次、不连贯但不易察觉。记录为 brief 内在矛盾（brief 说「分子正好落在自己的漂浮位」但其漂浮式含 wobble），如要修需先改 brief。

**Minor-3（报告数字修正）：顾虑 (b) 的最坏比值被低估 — 原子中心不随 BALLOON_CO2_SCALE 缩放**
- 位置：`crates/sci-sims/src/reaction/molecules.rs:60-73`（`push_atom` 只缩放 radius 与键宽，`center = anchor + local` 不缩放）；CO₂ 的 O 原子中心距锚点 ±0.42（molecules.rs:132-134）
- 场景：报告写「分子半宽 0.273（0.42·0.65）→ 最坏比值约 1.02」。实际原子**中心**偏移是 0.42（不缩放），最坏比值 = 0.72 + 0.104 + 0.42/radius：最小气球（r≈1.417）时 ≈ **1.12**（超出 0.17 世界单位 ≈ 2 px），满气球（r=4.8）时 ≈ 0.91。
- 判定：结论不变、无需改代码——槽位/wobble/朝向三者同时对齐才触发，确定性种子下实测最坏 0.84，测试全部通过；就算触发也只是气球边缘一个 ~1-2 px 的小凸点。仅报告里的算术应更正（若台账引用）。

**Minor-4（deferred，需用户/产品决定）：alpha 200 使远侧 CO₂ 仅剩 ≤22% 可见度（顾虑 (a) 属实，按 spec 正确）**
- 位置：`crates/sci-viz/src/scene.rs:139`（按投影中心深度 far→near 稳定排序的 painter's algorithm）+ mod.rs:103（`COLOR_BALLOON_FILL` alpha 200，brief 钉死）
- 场景：相机在 −y 侧，气球内 y>0 一半的 CO₂ 原子比气球球心更深，先画、后被 78% 不透明的气球盖住（残余约 5–22%），y<0 一半清晰可见。
- 判定：**不强制改 alpha**——alpha 200 是 brief 明文钉死值，T4 改了反而是违规；孩子仍能看到近半数清晰漂动的气体微粒，远半数留下淡淡痕迹也符合「隔着半透明气球」的直觉。若用户实际观感后觉得太淡，可在后续小改动里把 alpha 降到 ~120（一行常量 + 更新受影响断言），属产品决定。

---

## 对实现者 2 个自报顾虑的裁决

1. **顾虑 (a)（alpha 200 遮远侧 CO₂）：属实，按 spec 处理正确，接受。** 已实读 sci-viz 渲染器确认深度排序 painter's algorithm（scene.rs:139）。brief 钉死 alpha 200，实现无偏差；不建议在本任务强制改，留作可选后续（见 Minor-4）。
2. **顾虑 (b)（最坏 1.02·r 可能探出）：方向正确、结论正确，但数字低估。** 原子中心偏移不随 0.65 缩放（是 0.42 不是 0.273），理论最坏比值在最小气球约 1.12 而非 1.02（见 Minor-3）。当前种子下实测全在球内、测试钉死「原子始终在球内」，不需要改常量。

---

## 四条 Task 3 已裁定 README 项在 T4 新文本中的现状（供 README 修复波参考，非 T4 发现）

1. 目录第 16 条仍写「瓶底漂着 **66 个**小苏打分子」（README.md:83）——T4 重写了该条但保留 66，与默认 2 務=132 的矛盾仍在。
2. 科学依据小节（README.md:918-937）——T4 加了 3D 玻璃瓶/3D 球体/漂浮句（:925-926），但仍未提「原子颜色图例」。
3. H⁺ 方向措辞：README.md:924 仍是「一个 NaHCO₃ 交出 H⁺ 后」，与目录/第十六个模拟的「柠檬酸交出酸性 H⁺」方向表述不一致。
4. 覆盖清单（README.md:989-990）写「4–5 勺剩 66/132 个」——4 勺的 66 无直接测试断言（测试覆盖 1/2/3/5 勺），描述性文字，非断言。

（测试总数 265 → 实测 267：已知跨计划偏差，归 README 修复波。）
