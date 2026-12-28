# Task 4 报告：3D 玻璃瓶 + 3D 球形气球 + 到达的 CO₂ 在气球里漂浮

**状态：** DONE

## 改了什么

### `crates/sci-sims/src/reaction/mod.rs`

**几何（全部按 brief 钉死的数值）**

- 新常量：`LIQUID_RADIUS = 8.35`、`LIQUID_BOTTOM_Z = 0.2`、`RING_SEGMENTS = 32`、
  `LIQUID_SIDES = 12`、`GLASS_RING_WIDTH = 0.22`、`GLASS_WALL_WIDTH = 0.18`、
  `LIQUID_RING_WIDTH = 0.15`、`BALLOON_SLOT_RADIUS = 0.72`、`BALLOON_CO2_SCALE = 0.65`、
  `COLOR_LIQUID_SIDE = rgba(250,240,200,36)`。
- 删除：`BALLOON_SIDES`、`COLOR_BALLOON_RIM`。
- 改：`COLOR_BALLOON_FILL` → `Rgba::with_alpha(252, 165, 165, 200)`。
- 新 helper `fn push_ring(scene, z, radius, color, width)`：32 段闭合 XY 圆环。
- **瓶壁改为 3D**：3 圈 32 段圆环（z = 0 / 13.5 / 17.0，半径 8.5 / 8.5 / 1.6，宽 0.22）
  + 8 条瓶身竖线（宽 0.18）+ 8 条肩部斜线 = **112 条 `COLOR_GLASS` 线**。
- **液体改为 3D**：液面圆盘（32 角，z = 10.5，`COLOR_LIQUID`）+ 液面圆环（`push_ring`，宽 0.15）
  + 12 片竖直侧面四边形（`COLOR_LIQUID_SIDE`）= **13 个液体多边形**、有液体时共 **144 条玻璃线**。
  旧的单个 XZ 液体多边形删除。
- **气球改为 `Sphere`**：`center = (0, 0, NECK_TOP_Z + radius)`，`radius = 1.4 + 3.4·frac`，
  色 `COLOR_BALLOON_FILL`；16 边形多边形与红色边线删除。标签位置不变
  （`NECK_TOP_Z + 2·radius + BALLOON_LABEL_GAP`）。
- **到达的 CO₂ 留在气球里漂**：
  - 新状态 `balloon_co2: Vec<BalloonCo2>`（`{ slot: Vec3, phase: f32 }`）。
  - `Co2Flight` 增加 `slot` / `phase`；在 `react_once` 里用 `rng` 确定性生成
    （`u`、`theta`、`cos_phi` 各一次 `unit_f32()`，`r = u.cbrt()·0.72`，`phase = unit_f32()·TAU`）。
  - `flight_position` 的目标点改为 `center + slot·radius`（每帧随半径变化）。
  - `step` 里到达时：移除飞行、`co2_delivered += 1`（封顶 198）、把 `(slot, phase)` 推进
    `balloon_co2`。
  - `output()` 解析计算漂浮位置
    `center + slot·radius + radius·(0.06·sin(t·0.9+φ), 0.06·sin(t·1.1+1.3φ), 0.06·cos(t+0.7φ))`，
    用 `push_co2(scene, pos, 0.65)` 画成小 CO₂ 微粒。
  - `reset` 清空 `balloon_co2`。
- 模块文档补一句「到达的 CO₂ 留在气球里继续漂」。

**测试（mod.rs 内）**

- 删掉 `balloon_corners` / `balloon_span`；新增 `balloon_sphere(scene)`（按
  `COLOR_BALLOON_FILL` 找 `Sphere`）、`liquid_polygons(scene)`（r=250/g=240/b=200 的多边形）、
  `balloon_co2_atoms(scene)`（半径 < 0.16 的 C/O 原子，即气球内的小 CO₂）。
- 改写：`empty_scene_shows_spoon_legend_and_limp_balloon`（球半径 1.4、球心 (0,0,18.4)、
  玻璃线 112、液体多边形 0）、`balloon_grows_only_on_arrival`（半径 1.4 → 1.4+3.4/198，
  球心 z = 17+radius，x = y = 0）、`done_scene_keeps_liquid_and_balloon`（半径 ≈ 1.4+3.4·132/198、
  玻璃线 144、液体多边形 13、无勺子）。
- 新增：`bottle_is_three_dimensional`（112 条线、有 y 分量的圆环段、8 条肩线、
  端点覆盖 z = 0/13.5/17.0、坐标有限）、`liquid_is_three_dimensional`（13 个多边形、
  恰 1 个 z≈10.5 的液面、12 个侧面各 2 角 z≈0.2 / 2 角 z≈10.5）。
- 新增：`arrived_co2_stays_and_drifts_inside_balloon`（到达 1 个后 `balloon_co2.len() == 1`、
  3 个原子都在球内、碳原子总数自洽 `intact + 66·6 + flights + balloon_co2`、
  再跑 0.5 s 后位置漂动且仍在球内）、`five_scoops_all_fly_into_balloon_and_stay_in_it`
  （198 个全部留在气球里、槽位长度 ≤ 0.72、球坐标有限）。
- `reset_clears_everything` 追加 `balloon_co2.is_empty()`。

### `crates/sci-app/src/simulation.rs`
只改了 `co2_balloon_label_stays_inside_the_canvas_at_full_inflation` 的包围盒扫描：
新增 `scene.spheres`（`min_z = min(center.z - radius)`、`max_z = max(center.z + radius)`）。
其余断言、相机预设、气球尺寸全部未动；上下留白断言仍按原阈值通过（未放宽）。

### `README.md`
只改 co2_balloon 相关句子：目录第 16 条、「第十六个模拟」小节（新增 3D 玻璃瓶 / 3D 液柱 /
3D 球形气球 / CO₂ 留在气球里漂）、科学背景小节、目录树里的 `reaction` 说明、测试覆盖清单
（新增 3D 与漂浮相关描述），以及测试总数 `261` → `265`。

## 验证

```
$ cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
```
全部通过，输出无 warning：

| crate | 测试数 |
|---|---|
| sci-app | 28 |
| sci-core | 15 |
| sci-sims | 199 |
| sci-viz | 23 |
| **合计** | **265**（README 已从 261 更新为 265） |

`cargo fmt --all -- --check` 无 diff；`cargo clippy --workspace --all-targets -- -D warnings` 无输出；
`cargo test --workspace` 265 passed / 0 failed。

## 涉及文件

- `crates/sci-sims/src/reaction/mod.rs`
- `crates/sci-app/src/simulation.rs`
- `README.md`
- `.superpowers/sdd/2026-12-26-co2-balloon-molecular/task-4-report.md`（本文件）

未动 `molecules.rs`、`sci-core`、`sci-viz`、`sci-sims/src/lib.rs`、台账 `progress.md`；未用 git。

## 顾虑

1. **气球半透明度会让"远侧"的 CO₂ 几乎看不见。** 渲染器按深度排序，气球球体是 alpha 200
   （78% 不透明）的实心圆；相机在 -y 侧，所以位于球心 y > 0 一侧的那约一半 CO₂ 会先于气球
   绘制、被盖住（约剩 5–22% 可见度），靠相机一侧的那一半清晰可见。brief 把
   `COLOR_BALLOON_FILL` 的 alpha 钉死为 200，故按 spec 实现；若实际观感太淡，把 alpha 降到
   ~120 即可让全部 198 个都透出来（未擅自改动）。
2. **槽位最坏情况下 CO₂ 分子可能略微探出球面。** 分子半宽是 0.273（`0.42·0.65`），漂移偏移
   ≤ 0.104·半径，槽位 ≤ 0.72·半径。半径最小时（1 勺、气球半径 1.417）理论最坏比值约
   1.02。当前确定性种子下 1 勺实测槽位长 0.407（比值 ≈ 0.57），5 勺满气球实测最坏比值 0.84，
   均在球内，测试也断言了"原子始终在球内"。
3. 气球从 2D 平面多边形换成 3D 球体后，`sci-app` 的取景断言未放宽即通过，说明包围盒变化
   对上下留白无影响。
