# Task 5 review — sci-app headless 渲染测试

Reviewer: fresh subagent（只审不改；仓内零改动，仅写本 findings 文件）
Plan: `docs/superpowers/plans/2026-12-26-metal-rust.md` Task 5（第 312–336 行）
Spec: `docs/superpowers/specs/2026-12-26-metal-rust-design.md`
Files under review: `crates/sci-app/src/simulation.rs`（tests 模块新增 `use` + 4 测）

## Verdict: **Approved**

0 Critical / 0 Important / 3 Minor / 6 Info。4 个测试与 plan Task 5 表逐条一致；每条钉死值都有实测断言，
且在 `/tmp` 复制仓做 8 组变异，逐条确认回归时对应断言会变红。既有 35 测全部原样保留且通过；
`cargo test -p sci-app` 39/39、`cargo clippy -p sci-app --all-targets -- -D warnings`、`cargo fmt --all -- --check` 全绿。

## 1. Plan ↔ 测试逐条核对

| Plan Task 5 钉死项（plan:324–331） | 实现位置（simulation.rs） | 实测（独立 probe，见 §3） | 结论 |
|---|---|---|---|
| 测试名 `metal_rust_screen_renders_headlessly_through_rusting` | :1130 | — | ✅ 逐字一致 |
| 碳素钢跑 20 s：帧输出无 panic | :1139–1143 切碳素钢；:1144–1155 共 5 帧 show（t≈0.02/5.03/10.05/15.07/20.08 s），每帧 `assert!(!back)` | 5 帧无 panic；最终 t=20.0833 s | ✅（`show` 每帧 `runner.advance(dt)`，simulation.rs:25，故实际 20.08 s ≥ 20 s） |
| 场景球数 `>= 261` | :1158–1162 `spheres.len() >= 261` | 261（231 晶格 + 6 图例 + 24 漂浮） | ✅ 非空洞（见变异 M2：去图例 → 255 红） |
| 锈色球 `> 100` | :1163–1169 `color == COLOR_FE_RUST` 计数 `> 100` | 112（12 原子/s × 20 s 封顶 112） | ✅ 非空洞（变异 M1：锈色改回 Fe 色 → 0 红） |
| 读数「锈蚀百分比」非 0 % | :1170–1175 `find(label.contains("锈蚀百分比"))` + `assert_ne!(value, "0 %")` | `"100 %"` | ✅ 与 plan 口径一致（见 Minor-1） |
| 测试名 `metal_rust_camera_preset_applies_headlessly` | :1179 | — | ✅ 逐字一致 |
| `session.view.camera` == yaw 0.5 / pitch 0.28 / distance 42 / target (0,0,7.5) | :1187–1191 渲染一帧；:1193–1206 五个分量各 1e-6 容差 | `initial_view() = Some(CameraPreset { yaw: 0.5, pitch: 0.28, distance: 42.0, target: (0,0,7.5) })`；`Camera3D::default` 是 yaw 0.6 / pitch 0.22 / distance 116 / target (0,0,31)（sci-viz/src/camera.rs:45–57），故断言非空洞；preset 由 simulation.rs:137–143 经 `Camera3D::from_preset`（camera.rs:128–144，0.28/42 均在 clamp 范围内且精确）落到 `session.view.camera` | ✅（变异 M6：yaw 0.5→0.6 → 红色） |
| 测试名 `metal_rust_acid_derust_renders_headlessly` | :1210 | — | ✅ 逐字一致 |
| 锈到 ~40% | :1225–1232 224 帧 + 1 帧 show = 3.75 s | 45 个锈色球 = 45/112 = 40.18 %，读数 `"40 %"`；:1242–1246 额外断言 `> 40` | ✅（`before_count > 40` 严于 plan，且有余量 5） |
| `pour_acid` ×1 | :1247–1251 `trigger_action("pour_acid")` | — | ✅ |
| 跑 3 s | :1252–1259 180 帧 + 1 帧 show = 3.0167 s | 溶解 20/s × 3.0167 = 60.3 > 45 | ✅ |
| 锈色球数比倒酸前少 | :1260–1265 `after_count < before_count` | 45 → **0**；倒酸前 45 个锈色球来自 225 帧 × 12/s；若酸窗未开，锈继续涨到 81 > 45 也会红 | ✅ 非空洞（变异 M3：溶解量置 0 → 45→45 红） |
| 读数「已倒酸」=「1 份」 | :1266–1271 `label.contains("已倒酸")` + `assert_eq!(value, "1 份")` | `"1 份"`；倒酸后表面状态 `"酸抑制生锈"`（窗口余 ~4.98 s，已倒酸计数/窗口均正确） | ✅（变异 M7：单位改「次」→ 红） |
| 测试名 `metal_rust_stainless_passivates_headlessly` | :1275 | — | ✅ 逐字一致 |
| 不锈钢 6 s | :1283–1295 360 帧 + 1 帧 show = 6.0167 s | t=6.0167 s | ✅ |
| 读数「表面状态」=「钝化膜完好」 | :1297–1302 `label.contains("表面状态")` + `assert_eq!(value, "钝化膜完好")` | `"钝化膜完好"` | ✅（变异 M8：PASSIVATION_SECS 3→10 → `"成膜中"` 红） |
| `COLOR_FILM` 球 `> 50` | :1303–1309 `color == COLOR_FILM` 计数 `> 50` | 162（= 不锈钢 surface_len，全部表面原子染膜色）；图例/漂浮/酸滴不用 `COLOR_FILM`，不会误计 | ✅ 非空洞（变异 M4：膜色分支删掉 → 0 红） |
| 特写标题含「钝化特写」 | :1310–1315 `output.inset.as_ref().expect(...)` + `title.contains("钝化特写")` | `"钝化特写：铬 + 氧气 → Cr₂O₃ 保护膜"`（inset.rs:32, :119–125） | ✅（变异 M5：换回生锈标题 → 红） |

颜色常量来源正确：`crates/sci-sims/src/metals/scene.rs:20` `pub const COLOR_FE_RUST: Rgba = Rgba::rgb(178, 74, 58)`、
`:32` `pub const COLOR_FILM: Rgba = Rgba::rgb(110, 190, 180)`；`metals/mod.rs:22` `pub mod scene;` —— Task 2 fix
的可见性修复已被 Task 5 真实消费（若回退 `pub(crate)`，simulation.rs:273 会 E0603 编译失败）。

## 2. 既有测试未改动 / 范围核对

- `cargo test -p sci-app -- --list` 实测 **39** 测 = 基线 **35**（sound-waves 台账 `task-9-fix-review-findings.md:147`
  与 rendering-upgrade 台账 `progress.md` Conventions 均记 sci-app 基线 35；Task 4 台账 `progress.md:32` 记 sci-app 35）
  + 新增 4。既有的 19 个 simulation 测试名逐一在位且全部 ok（本次完整输出见 §4），无改名/删除/`ignored`。
- 无 git，无法做逐行 diff；旁证：metal-rust 范围内文件 mtime —— `home.rs` / `lib.rs` / `metals/mod.rs` 均为 15:24
  （Task 4），`metals/scene.rs` / `metals/inset.rs` 为 13:12（Task 3），**唯 `simulation.rs` 15:32**（Task 5）。
  更晚的 `README.md`（15:36）与 `crates/sci-viz/src/scene.rs`（15:30）属并行的 rendering-upgrade 计划
  （其台账 `2026-12-26-rendering-upgrade/progress.md` 记 Task 4 fix 于 15:35 收尾、workspace 396「sci-app 39 含金属 T5 的 4 测」），
  非 Task 5 改动；`task-5-report.md:27` 也自述未动模型 / home.rs / README / 台账。
- 非测试代码零改动：`simulation.rs` 的改动只有 `mod tests` 内 :273 的 `use` 一行（仅测试编译单元）与 :1128–1317
  追加的 4 个测试；`show()` 等生产路径未动。
- 测试文件的 4 个测试与 `task-5-report.md` 的「断言用到的实测/核算值」逐项吻合（261 / 112 / 45 / 0 / 162 / 标题），
  本复审用独立 probe 复算一致（§3）。

## 3. 独立实测与非空洞（变异）验证

方法：在 `/tmp/t5_probe` 复制 `sci-core` + `sci-sims` + 独立 `probe` crate（不碰仓内文件；运行后已删除），
用与 4 测相同的时间线（`SimRunner::new`、`advance(1/60)`、`show` 对应额外一帧 `advance(1/60)`）读取
`sim.output()` 与 `initial_view()`：

```
IRON-T0 spheres=249 rust=0 readouts=["材料=铁单质", "晶体结构=体心立方 BCC", "锈蚀百分比=0 %", "表面状态=未生锈", "已倒酸=0 份"]
PRESET Some(CameraPreset { yaw: 0.5, pitch: 0.28, distance: 42.0, target: Vec3 { x: 0.0, y: 0.0, z: 7.5 } })
T1 time=20.0833 spheres=261 (>=261: true) rust=112 (>100: true) pct="100 %" (!="0 %": true)
T3 t_before=3.7500 before=45 (>40: true) pct_before="40 %" | after=0 (<before: true) pct_after="0 %" acid="1 份" (=="1 份": true) state="酸抑制生锈" t_after=6.7667
T4 time=6.0167 state="钝化膜完好" (=="钝化膜完好": true) film=162 (>50: true) title="钝化特写：铬 + 氧气 → Cr₂O₃ 保护膜" (contains 钝化特写: true) pct="1 %" spheres=314
```

在 `/tmp` 副本上对 `metals/` 做 8 组单点变异后重跑 probe（每组后恢复副本；仓本体零改动）：

| # | 变异 | 翻转的断言 |
|---|---|---|
| M1 | scene.rs `atom_color` 锈色改回 `COLOR_FE` | T1 `rust=0`（`>100` 红）；T3 `before=0`（`>40` 红） |
| M2 | `push_legend` 提前返回（少 6 球） | T1 `spheres=255`（`>=261` 红）；T4 308 |
| M3 | mod.rs 酸溶解量 ×0 | T3 `before=45, after=45`（`after<before` 红，状态 `"除锈中"`） |
| M4 | scene.rs 膜染色分支返回 `COLOR_FE` | T4 `film=0`（`>50` 红） |
| M5 | inset.rs 钝化标题换成生锈标题 | T4 `title` 不含「钝化特写」（红） |
| M6 | mod.rs `initial_view` yaw 0.5→0.6 | `PRESET` yaw=0.6（对 yaw 0.5 的 1e-6 断言红） |
| M7 | mod.rs 已倒酸读数单位「份」→「次」 | T3 `acid="1 次"`（`=="1 份"` 红） |
| M8 | mod.rs `PASSIVATION_SECS` 3→10 | T4 `state="成膜中"`、`film=0`（两断言红） |

推论：4 测对「锈色渲染 / 场景组成（晶格+图例+漂浮）/ 相机预设 / 酸窗是否开启 / 酸是否真的溶解 / 倒酸读数 /
钝化成膜与膜染色 / 钝化特写选择」八类行为回归均会变红，非空洞。

## 4. 验证命令与实测输出

- `cargo test -p sci-app metal_rust` → **4 passed; 0 failed**（35 filtered out，1.05 s）：
  `metal_rust_screen_renders_headlessly_through_rusting` / `metal_rust_camera_preset_applies_headlessly` /
  `metal_rust_acid_derust_renders_headlessly` / `metal_rust_stainless_passivates_headlessly` 全 ok。
- `cargo test -p sci-app` → **39 passed; 0 failed**（1.38 s）；既有 19 个 simulation 测试（含
  `co2_balloon_*`、`sound_waves_screen_renders_headlessly_through_song`、`fire_drill_*` 等）逐一 ok。
- `cargo clippy -p sci-app --all-targets -- -D warnings` → **exit 0**（无 warning）。
- `cargo fmt --all -- --check` → **exit 0**。
- 未跑 `cargo test --workspace`（任务只要求 sci-app；且并行线在写 README/sci-viz；Task 5 report 记 workspace 396
  与其时 rendering-upgrade 台账 `progress.md`「workspace 396 (sci-app 39 含金属 T5 的 4 测)」一致）。

## 5. Findings

### Critical
无。

### Important
无。

### Minor（均不阻塞，且不偏离 plan 钉死表）

1. **Minor-1 — 锈蚀百分比断言较弱（plan 原样口径）** — `crates/sci-app/src/simulation.rs:1175`
   T1 只断言 `pct.value != "0 %"`；20 s 碳素钢实际已锈满，实测 `"100 %"`。目前它能抓住「完全没生锈」，
   但抓不住「锈得明显更慢」（例如速率减半到 20 s 仍 > 0）。plan 钉死口径就是「非 0 %」，实现合规；
   若要更紧可断言 `"100 %"`（或数值 ≥ 99）。同样，T4 未断言不锈钢「锈蚀百分比」封顶值（实测 t=6 s 为 `"1 %"`，
   封顶逻辑在 T1 `stainless_passivates_and_caps` 数值钉死 ≤ 3 且 20 s 不变）；plan Review Focus #1 括号里
   写「T5 stainless headless 断言读数封顶」——T4 实际断言的是「表面状态」读数 `"钝化膜完好"`，属膜完成读数，
   不是锈蚀百分比封顶。按 plan Task 5 表（更具体的断言清单）实现无缺项，记为口径提示。
2. **Minor-2 — `>= 261` 只有下界，无上界** — `simulation.rs:1159` 按 plan 钉死写 `>= 261`。
   回归如果丢失组成（少图例 6 球 → 255，少 24 个漂浮球 → 237）会红（变异 M2 已证）；
   但若场景多出球（例如漂浮分子重复生成 6 个 → 267）仍会通过。plan 明确写 `>= 261`，实现一致；
   若需锁死可改 `== 261`。
3. **Minor-3 — 酸测试只断言「变少」未断言「清零/状态读数」** — `simulation.rs:1262–1265`
   按 plan「锈色球数比倒酸前少」实现；实测 45 → 0（3.0167 s × 20/s ≈ 60.3 > 45），
   未断言 `after_count == 0`、也未断言倒酸后表面状态读数（实测 `"酸抑制生锈"`）或 3 颗酸滴出现。
   非阻塞：若溶解速率被大幅调低（例如 10/s → 残留 15 个）断言仍绿，但那是 T1 动力学单测/T2 酸滴测的范围，
   不是 Task 5 plan 要求。

### Info

1. **Info-1 — 时间线含 `show` 的 1/60 s 推进**：`show` 每帧调用 `runner.advance(dt)`（`simulation.rs:25`），
   所以 T1 实际到 20.0833 s、T3 倒酸前恰 3.75 s（45 锈 = 40 %）、倒酸后 3.0167 s、T4 6.0167 s；
   与 `task-5-report.md` 的计算一致。数字里 `before=45` 依赖 runner 固定子步长 1/120（每次 `advance(1/60)` 走 2 步），
   若平台改 runner 子步长，`before_count > 40` 仍有 5 个原子余量，健壮。
2. **Info-2 — 仅追加测试模块内 `use`**：`simulation.rs:273` `use sci_sims::metals::scene::{COLOR_FE_RUST, COLOR_FILM};`
   位于 `#[cfg(test)] mod tests` 内，不影响生产编译；与 Task 2 fix 暴露的 `pub mod scene` / `pub const` 配套。
3. **Info-3 — 无 git 下「既有测试未改」只能间接证明**：基线 35（多处台账一致）→ 现 39（+4），
   既有 19 个 simulation 测试名全在且全过；metal-rust 范围内唯 `simulation.rs` mtime（15:32）落在 Task 4（15:24）之后。
   无更晚的 metal-rust 源文件改动。
4. **Info-4 — 并行线文件噪声**：`README.md` 15:36、`crates/sci-viz/src/scene.rs` 15:30 的 mtime 晚于 Task 5，
   但来自并行的 rendering-upgrade 计划（其台账记录 sci-viz Task 4 fix 15:35 完成、workspace 396 含 sci-app 39）；
   本复审未发现 Task 5 触碰它们。
5. **Info-5 — `sim_output` 取法**：4 测除断言帧不 panic/不返回外，断言读的是 `session.runner.sim().output()`，
   而非 `ctx.run_ui` 返回的 `frame_output.shapes`；这与 `sound_waves_screen_renders_headlessly_through_song`
   （:1070/:1088/:1107）与 co2 先例一致，且 headless 渲染路径已被帧调用覆盖（无 panic / `!back`）。
6. **Info-6 — Task 3 NIT（mod.rs:13 文档陈旧「The inset close-up is Task 3.」）与 Task 4 LOW（home.rs 未断言组内条目数）
   仍为遗留项**，不属 Task 5 范围，未动，符合「不动相邻代码」。
