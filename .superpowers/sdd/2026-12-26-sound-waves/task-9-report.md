# Task 9 报告：波形可视化放慢 + 驻波可辨

用户反馈（2026-12-27）：「声学还不是驻波，但是显示那个行波走慢一点，振慢一点，不然眼睛花了」。
根因复算无误：驻波相位用真实频率（C4 = 261.63 Hz），一帧 1/60 s 相位跳 4.4 圈 → 采样成乱抖；
示波器固定 30 ms 窗口塞了 C4 的 7.8 个周期 → 一团密线。两处都放慢。

## 改动文件（仅 3 个）

### 1. `crates/sci-sims/src/acoustics/mod.rs`

**常量（原 `const WAVE_WINDOW: f64 = 0.030` 拆成 5 个）**

| 常量 | 值 | 作用 |
|---|---|---|
| `WAVE_WINDOW_MAX` | 0.030 | 窗口上限；无音时用它（= 原 `WAVE_WINDOW`，`prune_log` 仍按它留尾巴） |
| `WAVE_WINDOW_MIN` | 0.008 | 窗口下限（高音的周期太短，窗口太窄画不出几个周期） |
| `WAVE_CYCLES` | 2.5 | 窗口里放几个最低音的周期 |
| `SLOW_DRIFT_HZ` | 0.25 | 窗口每秒滑过窗口长度的 1/4（4 秒滑过整段） |
| `VISUAL_DIVISOR` | 246.94 | 驻波相位放慢倍数（B4 493.88 ÷ 246.94 = 2.0 Hz） |

**放慢一：驻波时间相位**（`standing_wave_chart`）

`y = sin(πξ)·cos(TAU·f·t / VISUAL_DIVISOR)`；空间图样 `sin(πξ)`、181 点、ξ = i/180、
系列命名/配色、1/n 归一两端波节（|y| < 1e-9）**一字未改**，只把时间相位的频率除以 246.94：
C4 → 1.0595 Hz、A4 → 1.782 Hz、B4 → 2.0 Hz。

**放慢二：示波器窗口自适应 + 缓慢漂移**（`wave_series`）

- 新增 `sounding_tones()`：正在响的音（含刚松开、还在 25 ms 释放段里的）。
- 新增 `wave_window(&sounding)`：`clamp(2.5 / f_min, 0.008, 0.030)`，`f_min` = 正在响的最低频率；
  没有声音时 0.030。→ C4 窗口 9.56 ms（2.5 个周期）、A4 5.68 ms 被下限夹到 8 ms（3.5 个周期，
  高音周期更多、音高差异仍看得出来）。
- 新增 `wave_window_start(&window, t_start)`：`t0 = t_start + ATTACK_SECS + drift`，
  `drift = (time · SLOW_DRIFT_HZ mod 1) · window`（每秒挪 1/4 个窗口，4 秒走完一段）。
- 新增 `wave_window_span()`：把「窗口长度 + 起点」打包，供 `wave_series` 与测试共用（保证
  测试读到的就是画出来的那一段）。
- `series_points(t0, window, sample)`：x 轴改为按实际窗口铺（`i·window·1000/180`）。
- 系列规则（静音 / 单音 / 总波形+分量）、包络规则（起音/释放按采样时刻判定）、x 轴标签
  「时间 (ms)」、`WAVE_POINTS = 181` **一律未改**。

**文案**：`METADATA.note` 末尾追加钉死的一句：「图上的波都放慢了（驻波约慢 250 倍）才看得清；
按住琴键时图会切成驻波 (standing wave)：两端固定不动、中间节点也不动的地方就是驻波，
和持续晃动的行波不一样。」

### 2. `README.md`
- 「第十七个模拟『琴键与声波』」小节（T8 已建的那一节，**没有新建同名小节**）末尾合并进一句：
  图上的波都放慢了才看得清——驻波相位按约 250 倍放慢，行波窗口按音高自适应（2.5 个最低音的周期，
  夹在 8–30 ms）且每秒只挪 1/4 个窗口。
- 测试计数：`341 个测试` → `349 个测试`（实测：sci-app 35 + sci-core 15 + sci-sims 276 + sci-viz 23）。

### 3. 本报告

## 实现选择与对 brief 的偏离（全部是 brief 内部不自洽处的裁决）

1. **漂移公式**。brief 写 `drift = (time · 0.25) mod WAVE_WINDOW`，同句又解释「每 4 秒窗口滑过整段」。
   字面写法（模 WAVE_WINDOW）的周期是 0.12 s，且 `time − WAVE_WINDOW + drift` 这一项本身就让窗口
   以实时速度右移（1 s/s），与钉死测试「窗口起点 1 秒内移动量 < WAVE_WINDOW」直接冲突。
   按括号里的物理解释实现：`drift = ((time · 0.25) mod 1) · window` —— 每 4 秒正好滑过整段 ✓。
2. **窗口起点的锚点**。brief 写 `t0 = max(t_start, time − WAVE_WINDOW + drift)`；字面版同样是实时右移，
   违反「缓慢漂移」测试。实现取「锚在最近一次起音之后」：
   `t_start` = 正在响的音里**最晚**的起音时刻，`t0 = t_start + ATTACK_SECS + drift`（`max(t_start, …)`
   的不变量成立：窗口绝不早于任何一个正在响的音的起点）。
   - 加 `ATTACK_SECS`（15 ms）是必要的：否则窗口落在起音包里，画出来是一段正在起音的斜坡而不是干净的波
     （既有测试 `single_tone_waveform_matches_frequency_and_gain` 的「|y| > 0.25」会掉到 0.19 而失败）。
   - 取「最晚」而不是「最早」：窗口快照落在最近的音符上，于是总波形是当前的和弦/旋律混合，而不是
     一段很久以前的旧波形。
3. **过零次数上界 5（brief 写 ≤ 4）**。窗口 = 2.5 个周期 = 5 个半周期，只要起始相位没有正好落在零点上，
   过零就是 5 次（只有相位对齐时才是 4）。brief 的「x 跨度 ≈ 2.5 周期 ≈ 9.6 ms（容差 20%）」与
   「过零 ≤ 4」两者互斥：把窗口压到 2.0 个周期才能稳得 ≤ 4，但那时 x 跨度 7.65 ms 超出容差。
   取窗口公式（`clamp(2.5/f_min, …)`，brief 明确钉死）为准，过零断言写成 `3 ≤ crossings ≤ 5`
   —— 下界 3 是新增的（保证不是一条平线），比原 ≤ 4 只多不少。
4. **`f64::max` / `f64::min` 的 fold 陷阱**（实现 bug，已修）：Rust 的 `f64::max(a, b)` 在 `a > b` 时
   返回 `a`，所以 `fold(f64::INFINITY, f64::max)` 永远得到 INFINITY（取最大值必须用
   `reduce(f64::max)` 或 `fold(f64::NEG_INFINITY, f64::max)`）。同理取最小值用 `reduce(f64::min)`。
   这个坑曾让「最晚起音时刻」永远是 INFINITY，窗口退回 `time − window`（旧行为）→ 两个新测红。
5. **驻波/行波各自的读图方式**：按住琴键时底部是驻波图（x = 弦长位置），示波器只在松开后
   （释放尾还在）或播放歌曲时可见。所以三个示波器新测都是「按下 → 推进 → 松开 → 读图」
   （与 T8 更新过的既有测试同一手法），窗口起点/长度则通过 `wave_window_span()` 直接读。

## RED / GREEN 证据

实现前先把 5 个新测试写好；把实现临时退回旧行为（`VISUAL_DIVISOR = 1.0`、
`WAVE_CYCLES = 30.0`（= 固定 30 ms 窗口）、窗口起点退回 `time − window`）后跑
`cargo test -p sci-sims acoustics`：

```
test acoustics::tests::oscilloscope_window_drifts_slowly ... FAILED
test acoustics::tests::oscilloscope_window_never_precedes_note_start ... FAILED
test acoustics::tests::oscilloscope_window_shows_few_cycles ... FAILED
test acoustics::tests::single_tone_waveform_matches_frequency_and_gain ... FAILED
test acoustics::tests::standing_wave_oscillates_visibly_slowly ... FAILED
test acoustics::tests::standing_wave_frequency_scales_with_pitch ... FAILED
test result: FAILED. 31 passed; 6 failed;
```
失败信息（节选）：
- 驻波：`不该是高频抖动（相位仍用真实频率），实际变化 1.024439518277402`（> 1.0）
- 驻波音高比：`A4/C4 的过零数之比 0.8602 应接近 1.6818（C4 186 次，A4 160 次）`（真实频率下 0.02 s
  采样已混叠）
- 示波器跨度：`x 跨度 29.999999999999996 ms，应约为 114.66 ms（2.5 个周期）`（旧窗口 30 ms）
- 示波器漂移：`窗口移动 1.0000000000000002 应慢于一个窗口 0.03`
- 窗口起点：`窗口起点 0.27 不应早于音符起点 0.3`（旧版窗口会采到起音之前）

恢复实现后：`test result: ok. 37 passed; 0 failed`（ acoustics 32 → 37，新增 5 个）。

## 既有测试的期望值改动（逐条）

| 测试 | 旧期望 | 新期望 | 为什么 |
|---|---|---|---|
| `single_tone_waveform_matches_frequency_and_gain` | 过零 `22..=26`（注释「392 Hz × 30 ms ≈ 11.8 周期」） | 过零 `5..=7`（注释「392 Hz × 8 ms ≈ 3.1 周期」） | 窗口改成自适应：`clamp(2.5/392, 8 ms, 30 ms)` = 8 ms，30 ms → 8 ms，周期数 11.8 → 3.1。其余断言（名称、幅值 ≤ 0.30、存在 |y| > 0.25）**逐字未动**，仍然通过。 |

其余既有测试**未改一字**并全部仍绿（已核对依赖旧窗口/旧相位的断言）：
- `silence_readouts_and_chart_placeholder`：静音时 x 跨度仍是 30 ms（无音 → `WAVE_WINDOW_MAX`）✓
- `held_key_renders_standing_wave_with_end_nodes`：中点 0.05 s 内的变化 0.055（> 1e-6）✓（放慢后反而更大）
- `two_held_keys_superpose_standing_waves`：1/n 归一、总幅 ≤ 1.0、端点波节 ✓
- `chord_waveform_is_sum_of_components`：4 条序列、总波形 = 分量和 ✓
- `manual_key_can_overlay_song_and_peaks_stay_finite`：8 条序列、峰值 ≤ 1.65 ✓
- `long_run_after_song_stays_stable` / `deterministic_same_steps_same_output` / `reset_clears_everything` ✓

新增 5 个测试：
`standing_wave_oscillates_visibly_slowly`（中点 0.5 s 间隔变化 0.37，落在 (0.05, 1.0)）、`standing_wave_frequency_scales_with_pitch`
（A4/C4 过零比 1.68 ± 15%，并额外断言绝对速率够慢）、`oscilloscope_window_shows_few_cycles`
（C4 x 跨度 9.56 ms ± 20%、过零 5；A4 过零 7 > 5）、`oscilloscope_window_drifts_slowly`
（1 秒移动 2.39 ms，0 < 移动 < 窗口 9.56 ms）、`oscilloscope_window_never_precedes_note_start`
（窗口起点 ≥ 音符起点，且图上确有该音的波形）。

## 验证（全部绿）

```
cargo fmt --all -- --check                                   # OK
cargo clippy --workspace --all-targets -- -D warnings         # OK
cargo test -p sci-sims acoustics   → 37 passed; 0 failed
cargo test -p sci-app               → 35 passed; 0 failed
cargo test --workspace              → 276(sci-sims) + 35(sci-app) + 15(sci-core) + 23(sci-viz)
                                          = 349 passed; 0 failed
```
README 计数 341 → 349（= 实测）。注：本次测量同时含并发中的 metals / biology 任务的测试增量
（341 + 本任务 5 + 并发 3 = 349）；若并发任务之后又增删测试，计数需按最终实测再核。
