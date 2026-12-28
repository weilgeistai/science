### Task 9: 波形可视化放慢 + 驻波可辨（用户 2026-12-27 反馈「还不是驻波 / 走太快、振太快，眼睛花」）

**Files:**
- Modify: `crates/sci-sims/src/acoustics/mod.rs`（驻波相位频率、示波器窗口自适应与缓慢漂移、文案、测试）
- Modify: `README.md`（声学小节补「波形放慢才看得清」一句——**合并进 T8 已建的小节**，勿再插同名小节）
- 不动：sci-app、audio/app.rs、`.superpowers/` 台账

**根因（复算过）**：驻波相位用的是真实频率（C4 = 261.6 Hz），一帧 1/60 s 相位跳 4.4 圈 → 采样成乱抖，
看不出驻波；示波器 30 ms 窗口塞了 C4 的 7.8 个周期 → 一团密线。两处都要放慢。

**需求（钉死）：**
1. **驻波模式的时间相位放慢**：
   - `φ_k(t) = TAU · f_k · t / VISUAL_DIVISOR`，`VISUAL_DIVISOR = 246.94`
     （= 最高音 B4 493.88 Hz ÷ 目标 2.0 Hz）→ C4 ≈ **1.06 Hz**、A4 ≈ 1.78 Hz、B4 ≈ 2.0 Hz；
     肉眼可辨的缓慢起伏，不再是高频抖动；
   - **空间图样不变**：单键 `y = sin(πξ)·cos(φ)`；多键 `y = (1/n)·Σ sin(πξ)·cos(φ_k)`；
     两端 ξ=0/1 仍严格为节点（|y| < 1e-9）；节点/腹点位置不变，只有高度缓慢变 → 一眼是驻波；
   - 现有驻波公式的其余部分（181 点、ξ=i/180、名称、配色、1/n 归一）**一字不改**。
2. **示波器（行波）模式不眼花**：
   - **窗口自适应**：`WAVE_WINDOW` 由固定 0.030 改为
     `clamp(2.5 / f_min, 0.008, 0.030)` 秒（`f_min` = 当前在响音的最低频率；无音时仍 0.030）——
     C4 显示约 2.5 个周期、A4 约 4 个周期：**音高差异仍看得出来，但不再是 8 圈密线**；
   - **窗口缓慢右移（波在"走"）**：`t0 = max(t_start, time − WAVE_WINDOW + drift)`，
     其中 `drift = (time · SLOW_DRIFT_HZ) mod WAVE_WINDOW`，`SLOW_DRIFT_HZ = 0.25`
     （每 4 秒窗口滑过整段）→ 波形缓慢游走而非静止/乱跳；
     窗口**不得早于音符开始**（`max(t_start, …)`），否则会采样到起音之前出现整段零；
   - `WAVE_POINTS` 181、x 轴「时间 (ms)」、系列规则（静音 / 单音 / 总波形+分量）**一律不变**；
     包络规则（起音/释放）沿用现有实现，按采样时刻判定。
3. **文案**：METADATA note 追加一句（钉死）：
   「图上的波都放慢了（驻波约慢 250 倍）才看得清；按住琴键时图会切成驻波 (standing wave)：
   两端固定不动、中间节点也不动的地方就是驻波，和持续晃动的行波不一样。」
4. **测试（钉死）**：
   - `standing_wave_oscillates_visibly_slowly`：按 key_c → 间隔 0.5 s 的两次采样，中点值变化
     **> 0.05 且 < 1.0**（不是高频抖动：若相位仍用真实频率，两次采样差会随机接近满幅）；
     且首末点仍 |y| < 1e-9。
   - `standing_wave_frequency_scales_with_pitch`：key_a（A4 440 Hz）的振荡快于 key_c（C4）
     （单位时间内的零交叉数之比 ≈ 440/261.6，容差 15%）。
   - `oscilloscope_window_shows_few_cycles`：按 key_c → 图表 x 跨度 ≈ 2.5 周期（≈9.6 ms，容差 20%），
     过零次数 ≤ 4；按 key_a → 过零次数明显更多（周期更多）。
   - `oscilloscope_window_drifts_slowly`：窗口起点在 1 秒内移动量 **< WAVE_WINDOW**（缓慢）且 **> 0**（在动）。
   - `oscilloscope_window_never_precedes_note_start`：起音后立刻读图，窗口起点 ≥ 该音的 start。
   - **既有测试需相应更新**（口径变了）：T8 的 6 个驻波测试中依赖"相位随时间快速变化"的断言、
     T4 的 3 个示波器测试里写死 30 ms 窗口/过零 22..=26 的断言 —— 实现者逐条核对并**按新口径改写
     断言值**（不得删测试、不得削弱断言强度），改动清单写进报告。

**Step 1（TDD）**：先写 5 个新测试（RED）→ 实现 → GREEN。
**Step 2（验证）**：`cargo fmt --all -- --check && cargo clippy --workspace --all-targets
-- -D warnings && cargo test -p sci-sims acoustics && cargo test -p sci-app && cargo test
--workspace` 全绿；README 计数 = 实测。
**并发提示**：金属复审、有丝分裂实现、C builder 审查正在跑（metals/ 与 biology/ 与本文件不相交）；
cargo 竞争正常，非你文件的瞬时失败等 60 s 重试一次。
