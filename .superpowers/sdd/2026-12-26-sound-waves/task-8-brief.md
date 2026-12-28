### Task 8: 琴键下沉与回弹 + 按住期间驻波模式（用户 2026-12-26 批准「T8可以啊」）

**Files:**
- Modify: `crates/sci-sims/src/acoustics/mod.rs`（琴键下沉/回弹状态 + 驻波图表模式 + METADATA note 补句 + 测试）
- Modify: `crates/sci-app/src/simulation.rs`（**仅当** T7 的 headless 测试断言与新钉死行为冲突时，最小幅度更新该测试的期望并记录；其余不动）
- Modify: `README.md`（琴键/驻波描述补句 + 计数实测——**只补 T8 相关句子，完整 README 七处是 T9 的事**）
- 不动：`.superpowers/` 台账、audio.rs/app.rs、sci-core/sci-viz

**需求（钉死）：**
1. **琴键下沉**：手动按住的键（`key_on[i].is_some()`）在画布上画成**下沉**：键顶 z 从
   `KEY_HEIGHT (24.0)` 变为 `KEY_HEIGHT − PRESS_DIP`（`PRESS_DIP = 1.5`，即 22.5），
   颜色仍 `COLOR_KEY_ACTIVE`。歌曲点亮（旋律/和弦）的键**不下沉**（它们不是被按下的）。
2. **回弹动画**：松开瞬间记录 `key_released_at: [Option<f64>; 7]`；松开后
   `r = (time − release_time) / SPRING_SECS`（`SPRING_SECS = 0.18`）：
   - `r ≥ 1`：键顶回到 24.0（静止）；
   - `r < 1`：键顶 = `24.0 − PRESS_DIP·(1 − spring(r))`，`spring(r) = 1 + 0.4·(1−r)·sin(π·r)`
     （r=0 → 22.5；r≈0.5 → ≈24.3 过冲；r=1 → 24.0）。仅手动键参与；`release_all` 同样触发。
   - toggle 二次点击、`release_all`、（若实现里手动键被歌曲释放——现状不会）都要置 `key_released_at`。
3. **驻波模式**：**任一手动键按住时**，`output().chart` 从示波器切换为驻波：
   - `Chart { title: "驻波 (Standing Wave)", x_label: "弦长位置 (0–1)", y_label: "位移",
     y_range: Some((-1.0, 1.0)), reference_lines: [] }`，`WAVE_POINTS (181)` 个点，
     `ξ_i = i/(WAVE_POINTS−1)`；
   - 单键：1 条系列，`y = sin(π·ξ)·cos(TAU·f·time)`（f = 该键频率），name
     `format!("{} 驻波", name)`，颜色 `COLOR_TOTAL`；**两端 ξ=0/1 恒为节点（|y| < 1e-9）**；
   - 多键：每键 `y_k = sin(π·ξ)·cos(TAU·f_k·time) / n_held`，第 1 条「总波形 (驻波叠加)」
     = 各键之和（≤ 1.0），随后每键一条分量系列（name = 键名如 "C4"，颜色 `COLOR_COMPONENTS` 轮换）；
   - 松开全部手动键 → 恢复示波器（原 `wave_series()` 逻辑一字不动）。
4. METADATA note 末尾追加一句（钉死）：「按住琴键时，示波器会切换成驻波 (standing wave)：两端固定、
   波节不动，这就是弦振动发的音；松开琴键回弹，声音淡出。」
5. 新状态：`key_released_at: [Option<f64>; 7]`（`reset` 清空）。

**测试（钉死）：**
- `held_key_renders_standing_wave_with_end_nodes`：按 key_c → 图 title 驻波、series 1 条、
  首末点 |y| < 1e-9、中间点随 time 变化（两个不同 time 的中点值不同）。
- `two_held_keys_superpose_standing_waves`：按 key_c + key_e → 3 条系列（总 + 2 分量）、
  总 ≤ 1+1e-9、首末点为 0、每点 total == 分量之和（1e-9）。
- `released_key_restores_oscilloscope`：按下再松开 → 图恢复「声波波形 (Waveform)」。
- `key_dips_and_springs_back`：按下 key_c → key 0 多边形顶 z == 22.5；松开后 +0.09 s → ≈24.3
  （过冲 1e-3 容差）；+0.20 s → 24.0。
- `song_lit_keys_do_not_dip`：play_song 期间 lit 键顶 z == 24.0。
- `spring_only_runs_after_release`：按住期间任意推进 time，键顶恒 22.5。

**Step 1（TDD）**：先写 6 个测试 RED → 实现 GREEN。
**Step 2（验证）**：`cargo fmt --all -- --check && cargo clippy --workspace --all-targets
-- -D warnings && cargo test -p sci-sims acoustics && cargo test -p sci-app && cargo test
--workspace` 全绿。acoustics 25 → 31。
**注意**：T7 的 headless 测试（`sound_waves_screen_renders_headlessly_through_song`）走的是
歌曲路径（无手动键按住）→ 示波器模式不受影响，预期无需改动；若确有冲突，只许最小更新其期望并记录。
**并发提示**：金属 T2（metals/）与有丝分裂特写（biology/）两个实现者正在跑——文件不相交；
cargo 竞争正常，非你文件的瞬时失败等 60 s 重试一次。
