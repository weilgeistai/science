### Task 2 修复波 1/1（复审 MEDIUM×2 + LOW×3）

**Files:** `crates/sci-sims/src/metals/scene.rs`、`crates/sci-sims/src/metals/mod.rs`
（颜色常量的可见性）、`README.md`（仅覆盖清单若需同步）
**不动：** 其它文件、既有测试的期望值（除下面明确指出的）、progress.md（协调者写）

**Fix 1（MEDIUM-1，阻塞 Task 5）——颜色常量改为 `pub`：**
`scene.rs` 的 11 个颜色常量现为 `pub(crate)` → sci-app 侧的 headless 测试拿不到 `COLOR_FILM`
→ Task 5 断言**编译失败**。平台先例是 `crates/sci-sims/src/mixtures/mod.rs` 用 `pub const`。
**裁定：全部改为 `pub`**（半径/其它常量同理按需）。**改动后必须能编译 sci-app 侧的
`use sci_sims::metals::scene::COLOR_FILM;` 之类引用**（Task 5 会这么用）。

**Fix 2（MEDIUM-2）——水分子的白氢必须看得见：**
现状：H 球心距 = √(0.15² + 0.13²) = 0.198，而相切需 0.30 + 0.18 = 0.48 → 只露出 0.078 u ≈ **1.0 px**，
画面上「一红两白」读不出来。
**改为**：H 偏移 ±0.30 / 0.16（球心距 ≈ 0.34，露出 ≈ 2.8 px）；O–H 键线端点随之更新。

**Fix 3（LOW-1）——晶胞线框只画唯一边：**
现状：逐胞画 12 条边 → 铁/钢 900 条里有 348 条唯一边，内部格线**叠了 4 层**，
alpha 有效值 100/255 vs 外框 30/255 → 内部明显更实（视觉 artifact）。
**改为：只画唯一边**（相邻胞共享的边只画一次）→ 铁/钢 **348 条**、不锈钢 **235 条**。
测试断言随之改为 348 / 235，并保留「每胞 12 条边齐全」的口径（改为断言唯一边集合覆盖每胞的 12 条边）。

**Fix 4（LOW-4）——成膜瞬间的分子跳变：**
`hover_molecule` 用绝对 `sim.time` 判断「是否已过成膜时刻」→ 「飞向膜面」分支永不可达，
导致成膜瞬间 0.403–1.572 u（≈5–20 px）的跳变。
**改为：以 `sim.time - PASSIVATION_SECS` 为基准**判断成膜后行为 → 分子在成膜前正常下漂、
成膜后转为在膜面上方 +0.6 悬停，**消除单帧跳变**。

**Fix 5（LOW-3）——补速度断言：**
现有测试只断言「0.5 s 内位移 > 1e-3」（太弱）。**补：漂移速度 ≈ 1.5 u/s**
（容差 15%；取一个既不悬停也不淡出的时刻采样，位移/时间 ≈ 1.5）。

**同时更正（协调者记账用，plan 表的错）**：
- plan Task 2 的线框数表 180/144 → **900/576**（漏乘 ny；复审已独立用 T1 钉死胞数复算）；
- plan Task 5 的「场景球数 > 400」→ **>= 261**（实测：铁 249 / 碳素钢 261 / 不锈钢 314，
  含 24 漂浮分子球 + 6 图例球；inset 是独立的 `SimOutput.inset`，不计入 scene.spheres）。
  Task 5 其余断言（锈色球 20 s 时 112 > 100；膜色球 162 > 50；锈蚀 100 %）已核算成立。

**验证**：
```
cd /Users/weltgeist.ai/dev/yzak_adventure/science
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings \
  && cargo test -p sci-sims metals && cargo test --workspace
```
预期全绿；metals 25（或 +1 速度断言）；README 计数 = 实测。
**并发提示**：声学 T9 与有丝分裂复审在跑（acoustics/ 与 biology/，与本文件不相交）；cargo 竞争正常，
非你文件的瞬时失败等 60 s 重试一次。
