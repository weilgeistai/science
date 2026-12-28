### Task 4: 3D 玻璃瓶 + 3D 球形气球 + 到达的 CO₂ 在气球里漂浮（用户追加）

**Files:**
- Modify: `crates/sci-sims/src/reaction/mod.rs`（瓶壁 3D 旋转体、液体 3D 盘/侧面、气球改 `Sphere`、相关测试改写）
- Modify: `crates/sci-app/src/simulation.rs`（只改 `co2_balloon_label_stays_inside_the_canvas_at_full_inflation` 里的场景包围盒扫描：把 `scene.spheres` 也纳入 min_z/max_z）
- Modify: `README.md`（只把该模拟的瓶子/气球描述改成 3D 玻璃瓶 / 3D 球形气球；可 grep `气球` / `瓶` 找相关句子）
- 不动 `.superpowers/` 台账（控制器写）。

**Interfaces:**
- Consumes: Task 1 的 `reaction/mod.rs` 常量（`BOTTLE_HALF_W 8.5`、`BOTTLE_BODY_TOP 13.5`、`NECK_HALF_W 1.6`、`NECK_TOP_Z 17.0`、`LIQUID_TOP_Z 10.5`、`BALLOON_RADIUS_MIN 1.4`、`BALLOON_RADIUS_GAIN 3.4`、`BALLOON_LABEL_GAP 1.0`、`COLOR_GLASS`、`COLOR_LIQUID`、`COLOR_BALLOON_FILL`）与 `add_scene`。
- Produces: 3D 玻璃瓶线框（112 条 `COLOR_GLASS` 线：3 圈 32 段圆环 + 8 条瓶身竖线 + 8 条肩部斜线）、液面 XY 圆盘 + 12 片半透明侧面四边形 + 液面圆环（32 条 `COLOR_GLASS` 线）、气球 `Sphere`（半径 = 1.4+3.4×frac，圆心 `(0,0,NECK_TOP_Z+radius)`，色 `COLOR_BALLOON_FILL`）；删除旧 2D 液体 XZ 多边形、16 边形气球多边形与 `COLOR_BALLOON_RIM` 边线、`BALLOON_SIDES`、`COLOR_BALLOON_RIM` 常量。相机预设不变（yaw 0 / pitch 0.30 / distance 40 / target (0,0,13.5)）。

**几何（钉死）**
- 辅助 `fn push_ring(scene: &mut Scene3D, z: f32, radius: f32, color: Rgba, width: f32)`：32 段闭合 XY 圆环，线段 `from=(r cos a_i, r sin a_i, z)`、`to=(r cos a_{i+1}, r sin a_{i+1}, z)`。
- 瓶壁（始终画）：`push_ring(scene, 0.0, 8.5, COLOR_GLASS, 0.22)`、`push_ring(scene, 13.5, 8.5, COLOR_GLASS, 0.22)`、`push_ring(scene, 17.0, 1.6, COLOR_GLASS, 0.22)`；8 个角度 `a = i/8·TAU`：
  - 竖线 `(8.5 cos a, 8.5 sin a, 0) → (8.5 cos a, 8.5 sin a, 13.5)`，`COLOR_GLASS`，宽 0.18；
  - 肩线 `(8.5 cos a, 8.5 sin a, 13.5) → (1.6 cos a, 1.6 sin a, 17.0)`，`COLOR_GLASS`，宽 0.18。
  - 合计 `COLOR_GLASS` 线 = 3×32 + 16 = 112 条（无液体时）。
- 液体（`acid_present` 时）：
  - 液面圆盘 `Polygon`：32 个角 `(8.35 cos a, 8.35 sin a, 10.5)`，颜色 `COLOR_LIQUID`（半透明）。
  - 液面圆环：`push_ring(scene, 10.5, 8.35, COLOR_GLASS, 0.15)`（+32 条 `COLOR_GLASS` 线 → 有液体时共 144 条）。
  - 12 片竖直侧面四边形（`i in 0..12`，`a0 = i/12·TAU`，`a1 = (i+1)/12·TAU`）：`Polygon` 角 `(8.35 cos a0, 8.35 sin a0, 0.2)`、`(8.35 cos a1, 8.35 sin a1, 0.2)`、`(8.35 cos a1, 8.35 sin a1, 10.5)`、`(8.35 cos a0, 8.35 sin a0, 10.5)`，颜色 `Rgba::with_alpha(250, 240, 200, 36)`。液体多边形总数 = 13（1 圆盘 + 12 侧面）。
  - 原有的单个 XZ 液体多边形删除。
- 气球：`scene.spheres.push(Sphere { center: Vec3::new(0.0, 0.0, NECK_TOP_Z + radius), radius, color: COLOR_BALLOON_FILL })`；不再 push 气球多边形、气球边线。气球标签 `at = (0.0, 0.0, NECK_TOP_Z + 2.0*radius + BALLOON_LABEL_GAP)` 不变。`COLOR_BALLOON_FILL` 改为 `Rgba::with_alpha(252, 165, 165, 200)`。
- 其他（分子、粒子连线、图例、勺子、标签、`flight_position`）不变；勺碗可保持现状。
- 注意 `atom_spheres` 测试工具（半径 `> 0.0 && < 0.36`）自动排除气球球（半径 ≥ 1.4）与图例球（0.40）。

**测试（mod.rs tests 更新/新增）**
- 删除 `balloon_corners`/`balloon_span` 基于多边形气球的辅助函数，改用 `fn balloon_sphere(scene) -> &Sphere`（按 `color == COLOR_BALLOON_FILL` 找）。
- `empty_scene_shows_spoon_legend_and_limp_balloon`：气球球 `radius ≈ 1.4`（容差 1e-4）、`center == (0, 0, 17.0 + 1.4)`；`COLOR_GLASS` 线数 == 112；`COLOR_LIQUID` 多边形数 == 0；勺子、图例断言保留。
- `balloon_grows_only_on_arrival`：add+pour；t=0 气球半径 1.4；step 到 0.1 s 半径仍 1.4（未到达不鼓）；循环 `step(1.0/120.0)` 直到 `co2_delivered == 1` → 半径 ≈ `1.4 + 3.4/198`（容差 1e-4）、`center.z ≈ 17.0 + radius`、`center.x == 0.0 && center.y == 0.0`。
- `done_scene_keeps_liquid_and_balloon`：默认 2 勺 run 30 s：气球球半径 ≈ `1.4 + 3.4*132.0/198.0`（容差 1e-2）、`center.z ≈ 17.0 + radius`；`COLOR_GLASS` 线数 == 144；`COLOR_LIQUID` 多边形数 == 13；无 `COLOR_SPOON` 多边形/线。
- 新 `bottle_is_three_dimensional`：Empty 场景里 `COLOR_GLASS` 线中：存在 y 分量非零的线（|from.y| > 1.0 且 |to.y| > 1.0，如圆环段）/ 存在 8 条从 z≈13.5 到 z≈17.0 的肩线 / `COLOR_GLASS` 线段端点覆盖 z 三档 0.0、13.5、17.0（容差 1e-3）；所有坐标有限。
- 新 `liquid_is_three_dimensional`：add+pour：液体多边形（`color` 的 r==250 && g==240 && b==200 的两类 alpha 都算）数 == 13；其中恰 1 个多边形所有角 z ≈ 10.5 且 y 不全为 0（液面圆盘）；12 个侧面四边形各有两个角 z ≈ 0.2 与两个角 z ≈ 10.5 且 y 不全为 0。
- `simulation.rs` 的 `co2_balloon_label_stays_inside_the_canvas_at_full_inflation`：包围盒扫描除 polygons/lines 外也扫 `scene.spheres`（`min_z = min(center.z - radius)`，`max_z = max(center.z + radius)`）；其余断言不变（预期上留白 ≈ 58 px、下留白 ≈ 53 px，均 > 8% 且差 < 20%）。若因真实投影使上下均衡断言临界失败，只允许把「上下留白差」阈值放宽到物理合理值并在报告说明，不改相机预设 / 气球尺寸。

**气球内 CO₂ 漂浮（用户追加：「CO2 在气球里面也可以漂」）**

- 到达的 CO₂ 不再消失，而是留在气球里慢慢漂：新增状态 `balloon_co2: Vec<BalloonCo2>`，
  `struct BalloonCo2 { slot: Vec3, phase: f32 }`（`slot` 是单位球内一点、|slot| ≤ 0.72）。
- 每个 `Co2Flight` 增加 `slot: Vec3` 与 `phase: f32`：在生成时（`react_once`）用 `rng` 确定性地生成
  （球坐标：`u = rng.unit_f32()`、`theta = rng.unit_f32()*TAU`、`cos_phi = -1.0 + 2.0*rng.unit_f32()`；
  `r = u.cbrt() * 0.72`；`slot = (r*sqrt(1-cos_phi²)*cos(theta), r*sqrt(1-cos_phi²)*sin(theta), r*cos_phi)`；
  `phase = rng.unit_f32()*TAU`）。
- 飞行目标点改为 `target = (0, 0, center_z) + slot * radius`（`center_z = NECK_TOP_Z + radius`，`radius` 为当前气球半径；
  飞行中每帧随半径变化，分子正好落在自己的漂浮位）。
- 到达（`time >= spawn_time + FLIGHT_SECS`）：移除飞行、`co2_delivered += 1`（封顶 198），并把该飞行的
  `(slot, phase)` 推入 `balloon_co2`。
- 漂浮位置（`output()` 解析计算）：`pos = (0, 0, center_z) + slot*radius + radius*Vec3::new(
  0.06*(t*0.9 + phase).sin(), 0.06*(t*1.1 + phase*1.3).sin(), 0.06*(t*1.0 + phase*0.7).cos())`
  （`t = time as f32`；|偏移| ≤ 0.72+0.104 < 1，始终在气球内）；用 `push_co2(scene, pos, BALLOON_CO2_SCALE)` 画，
  常量 `BALLOON_CO2_SCALE = 0.65`（气球里较小，像气体微粒）。
- 重置清空 `balloon_co2`；`same_seed_same_result` 覆盖（rng 序列一致）。
- 测试：
  - `arrived_co2_stays_and_drifts_inside_balloon`：1 勺 add+pour，步进直到 `co2_delivered == 1`：
    `balloon_co2.len() == 1`；气球球心 `(0,0,17+radius)`；该 CO₂ 的三颗原子球（C 色 + 2 O 色，半径 ≤ 0.22*0.65+ε）
    与球心距离 `< radius`；记录这些原子位置，再 `run_seconds(0.5)`：位置发生变化（至少一个原子位移 > 1e-3）
    且新位置与球心的距离仍 < radius；总原子计数自洽：`atom_spheres` 中 C 色球数 == intact 小苏打数 + 66*6
    + 飞行中 CO₂ 数 + `balloon_co2.len()`（找一个只有 1 个漂浮 CO₂、飞行数确定的时刻：比如 1 勺跑到
    `co2_delivered == 1` 且记下 flights.len()` 后立刻断言）。
  - `five_scoops_all_fly_into_balloon_and_stay_in_it`：5 勺 run 30 s 到 Done：`co2_delivered == 198`、
    `balloon_co2.len() == 198`、所有 `slot` 长度 ≤ 0.72 + 1e-3；场景所有球坐标有限。
  - `reset_clears_everything` 追加断言 `balloon_co2.is_empty()`。
  - 其余既有测试里使用 `Co2Flight` 构造/字段的地方同步补 `slot`/`phase`。

- [ ] **Step 1: 实现 3D 瓶与球形气球并更新测试**（README 同步改瓶/气球 3D 描述）。
- [ ] **Step 2: 验证**

Run:
```bash
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
```
Expected: 全绿（sci-sims reaction 测试数与 sci-app 计数以实际为准；如 README 测试总数变化则同步更新 README 的测试数）。

---

