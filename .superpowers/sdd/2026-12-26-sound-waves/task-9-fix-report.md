# Task 9 修复报告（波 1/1）

**范围：** `crates/sci-sims/src/acoustics/mod.rs`（示波器窗口 + 慢速行波 + 测试）、`README.md`（覆盖条目 + 运行小节 + 测试计数）、本报告。
**未改动：** 驻波分支（公式、系列、颜色、pinned 的 METADATA 句子）、`.superpowers/` 台账（progress.md 由协调者写）、`sci-app`、`metals/`、`biology/`、`sci-core/`（其它 agent 在改）。
**仓库不是 git 仓库**，全程无 git 操作；未新增依赖。

---

## F1（Major）示波器画的是「起音后的过时快照」 → 改成慢速行波

### 旧行为

```rust
fn wave_window_start(&self, window: f64, t_start: f64) -> f64 {
    let phase = (self.time * SLOW_DRIFT_HZ).rem_euclid(2.0);   // 三角波，周期 8 s
    let drift = if phase <= 1.0 { phase * window } else { (2.0 - phase) * window };
    (t_start + ATTACK_SECS + drift).max(t_start)               // 锚在最近一次起音
}
// 窗口内取值：tone_sample(record, t0 + i·Δt) —— 采样的是「窗口起点 + Δt」那个时刻
```

窗口起点 = `t_start + 15 ms + drift`，**丢掉了 brief 里的 `time − WAVE_WINDOW` 项**。后果：

1. **快照永远滞后 17–27 ms**：窗口起点在起音之后 15 ms（再加漂移），画的是那段声音；
   起音包络（15 ms 升、25 ms 降）被整段跳过 —— **包络永远看不见**。
   实测（旧实现，按下 C4 后每 3 ms 采一次窗口幅度）：
   `[0.29989066, 0.29996526, 0.29999823, 0.29998956, 0.29993925]` —— 恒为 0.2999，**完全不涨**。
2. **歌曲里波形不流动**：每次起音窗口就跳一段（起点重锚），曲线看起来一跳一跳；
   漂移还是三角波，每 4 s 掉头一次 → 波峰**来回走**。旧实现四次采样的波峰位置
   `[0.6445, 0.0496, −0.5438, 2.6760] ms` —— **非单调，会掉头**。
3. **已停止的音仍可能画出全零「死线」分量**：参与者的过滤条件是
   `r.start <= time && r.stop.is_none_or(|s| s + RELEASE_SECS >= t0)`，`t0` 是窗口起点
   （很旧），早就放完的音仍被算进去，在窗口里画成一条恒 0 的直线。

### 新行为（慢速行波）

窗口**不再移动**（固定相位空间切片 `[0, W]`），「慢」挪到**相位**上：

```rust
const SLOW_PHASE_HZ: f64 = 0.25;          // 原 SLOW_DRIFT_HZ，值不变，改作相位速率

fn wave_window_span(&self) -> (f64, f64) {
    let sounding = self.sounding_tones();
    (self.wave_window(&sounding), 0.0)     // 起点恒为 0
}

/// 慢速行波：value(x) = gain · env(time) · sin(TAU · f · (x_ms/1000) − TAU · SLOW_PHASE_HZ · time)
fn traveling_value(record: &ToneRecord, x_ms: f64, time: f64) -> f64 {
    let phase = TAU * SLOW_PHASE_HZ * time;
    tone_envelope(record, time) * (TAU * record.frequency * (x_ms / 1000.0) - phase).sin()
}
```

- **空间频率仍是真实频率 f** → 波长在屏幕上 ∝ 1/f，**音高差异照旧看得见**
  （C4 窗口 2.5 个周期、A4 在同一个 8 ms 窗口里 3.5 个周期）。
- **相位单调推进**（每 0.25 s 推进 `TAU·0.25·0.25 = 0.3927 rad`）→ **波峰单向缓慢右移**：
  速度 `SLOW_PHASE_HZ / f`，C4 = 0.25 / 261.63 = **0.955 mm/s**，即**每 4 秒走过一个波长**
  （C4 波长 3.822 ms），永远不会掉头。
- **幅度取真实时间 `time` 的包络**（`tone_envelope` = 起音 × 释放 × 增益）→ **起音/释放看得见**。
- **只画 env(time) > 0 的音** → 没有全零「死线」分量了；无声时仍是 `静音 (silence)` 单系列 181 点全 0。

重算后的数值：

| 时刻（按下后） | 包络因子 | 窗口幅度（C4, gain 0.30） |
|---|---|---|
| 0 ms | 0.00000 | 0.00000（音还没响 ⇒ 静音系列） |
| 3 ms | 0.09549 | **0.02865** |
| 6 ms | 0.34549 | **0.10365** |
| 9 ms | 0.65451 | **0.19635** |
| 12 ms | 0.90451 | **0.27135** |
| 15 ms | 1.00000 | **0.30000**（满幅） |

释放（松开后，RELEASE_SECS = 25 ms）：

| 时刻（松开后） | 释放因子 | 窗口幅度 |
|---|---|---|
| 0 ms | 1.00000 | 0.30000 |
| 6 ms | 0.86451 | 0.25935 |
| 12 ms | 0.53136 | 0.15941 |
| 18 ms | 0.18128 | 0.05438 |
| 24 ms | 0.00395 | 0.00118 |
| ≥ 25 ms | 0 | 0（该音不再参与，静音系列） |

实测采样（C4 按住 4 次，间隔 1.25 s）：幅度恒 0.2997–0.3000，窗口内正采样点 77–99 / 181
（干净的 2.5 个正弦周期），解出的相位 **−1.5708 → −3.534 → −5.497 → −7.460 rad**（严格单调），
对应波峰位置 **1.911 → 3.106 → 4.301 → 5.496 ms**（每 1.25 s 右移 1.195 mm = 单向右移）。

窗口长度公式**未改**：`W = clamp(2.5 / f_min, 0.008, 0.030)` ⇒ C4 9.556 ms、G4/A4 取下限 8 ms。

### 结构改动

| 旧 | 新 |
|---|---|
| `fn tone_sample(record, t)`（包络 + 正弦，含年龄相位） | 拆成 `fn tone_envelope(record, t) -> f64`（只算包络）与 `fn traveling_value(record, x_ms, time)`（行波） |
| `fn series_points(t0, window, sample)`（x 与 t 一起走） | `fn series_points(window, sample)`（x = i·W·1000/180 ms，采样时刻固定为 `time`） |
| `fn wave_window_start(window, t_start)`（锚起音 + 三角漂移） | **删除** |
| `fn sounding_tones()`（按 start/stop 过滤） | 改为按 **包络 > 0** 过滤（起音中/持续中/释放中都算） |
| `fn wave_series()` 的参与者过滤（`s + RELEASE_SECS >= t0`） | 参与者 = `sounding_tones()`（env > 0）⇒ 不再有全零死线分量 |

多音规则不变：`总波形 (sum)` + 每音一条分量，**总波形恒等于各分量之和**
（既有测试 `chord_waveform_is_sum_of_components` 仍通过）；1/n 归一仍然只在**驻波分支**里（未改）。
静音时仍是 `静音 (silence)` 单系列 181 点全 0（`silence_readouts_and_chart_placeholder` 仍通过）。

---

## F2（Medium）单向行波 —— 删除窗口漂移机制

`wave_window_start` 与它的三角波漂移整体删除，`SLOW_DRIFT_HZ` 更名为 `SLOW_PHASE_HZ`
（值仍是 0.25，改作相位速率）。窗口不再「每 4 s 掉头」，相位也不再折返 ⇒ 波峰单向走。
「整周期平移的整数性问题」（是否整数倍周期）随之消失。

---

## F3（Low）补三条断言

新测试（`crates/sci-sims/src/acoustics/mod.rs`）：

1. **`oscilloscope_phase_travels_one_way`** —— 每 0.25 s 采一次窗口波形，按真实频率做正交投影
   解出相位 p（`wave_phase` 辅助函数），断言：相邻相位差**同号**、量级 ∈ (0, π)、
   且波峰位置**单调右移**。
2. **`oscilloscope_window_is_stationary`** —— 窗口起点恒为 0（不再锚在起音处）、
   窗口长度仍等于 `clamp(2.5/f_min, 8 ms, 30 ms)`、且不随时间变化；并断言当前时间已远大于窗口长度
   （窗口是相位空间切片，不是「最近 W 秒」的时间切片）。
3. **`oscilloscope_shows_attack_envelope`** —— 按下后每 3 ms 采一次窗口幅度，断言前 15 ms 内
   **幅度严格递增**、3 ms 时仍接近 0、15 ms 时接近满幅；随后再加一段**释放衰减**断言
   （松开后每 6 ms 采一次，幅度严格递减）。

同时**替换**了两条与新行为直接矛盾的旧测试：

- `oscilloscope_window_drifts_slowly`（断言窗口会移动）→ 删除，由 `oscilloscope_window_is_stationary` 取代；
- `oscilloscope_window_never_precedes_note_start`（断言窗口起点 ≥ 音符起点）→ 改写为
  `oscilloscope_window_is_not_anchored_at_note_start`（断言窗口起点 = 0，**不再**锚在起音处，
  同时保留「图上看得见这个音的波形」的断言）。

### RED / GREEN 证据

把实现临时还原成修复前的旧版本（`wave_window_start` 锚起音 + 三角漂移、`tone_sample` 采样）后跑
`cargo test -p sci-sims acoustics`：

```
---- oscilloscope_window_is_not_anchored_at_note_start stdout ----
assertion `left == right` failed: 窗口起点不再锚在起音处（音符起于 0.3）
  left: 0.3158361185947125
 right: 0.0
---- oscilloscope_phase_travels_one_way stdout ----
波峰应单调右移：[0.0006445019468815814, 4.958622453141113e-5, -0.0005438147410385399, 0.002675972796217829]
---- oscilloscope_window_is_stationary stdout ----
assertion `left == right` failed: 窗口起点应恒为 0（相位空间切片），实际 0.3158361185947125
  left: 0.3158361185947125
 right: 0.0
---- oscilloscope_shows_attack_envelope stdout ----
起音幅度应递增：[0.2998906621089732, 0.2999652609319569, 0.2999982276643721, 0.2999895577307757, 0.29993925233446506]
test result: FAILED. 35 passed; 4 failed;
```

（旧实现的窗口起点 = 0.3 s 起音 + 15 ms 起音包络 + 三角漂移 = 0.3158 s；旧幅度恒为 0.2999 —— 无包络；
旧波峰位置来回走 —— 掉头。）

还原新实现后：

```
cargo test -p sci-sims acoustics
test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 244 filtered out
```

---

## F4（Low）过零期望 3..=5 保留

brief 钉的「过零 ≤ 4」与它自己的「2.5 个周期」自相矛盾（2.5 周期 = 5 次过零），
实现（复审前就已是）放宽为 `3..=5` 是对的。**按裁定保留 3..=5，实现未改**，并在此记入台账。
实测：新公式下 C4 窗口 9.556 ms / 2.5 周期 → 过零 **5** 次；A4（8 ms / 3.52 周期）→ **7** 次。

---

## F5（Low）README

1. 覆盖清单「琴键与声波」条目补 T9 条目：
   驻波慢放（时间相位按约 250 倍放慢，C4 ≈ 1.06 Hz、B4 ≈ 2.0 Hz，两端与波节固定）、
   示波器窗口按音高自适应（2–3 个周期，夹在 8–30 ms）、
   慢速单向行波（窗口固定在相位空间，相位每秒推进 0.25 圈 → 波峰每 4 秒单向走过一个波长，窗口起点恒为 0）、
   起音/释放包络可见（刚按下时幅度从 0 递增、15 ms 后接近满幅；松开后 25 ms 内衰减到 0）。
2. 运行小节（`README.md:409` 「第十七个模拟『琴键与声波』」）：把旧句「并且每秒只挪 1/4 个窗口——波形缓慢游走」
   换成「**波峰在屏幕上慢慢向右走**（慢放，每 4 秒走过一个波长），不是实时滚动——
   同时刚按下时幅度从 0 慢慢长起来（起音）、松开后慢慢淡出（释放）都看得见。」
3. 测试总数：`README.md:997` 的「349 个测试覆盖」→ **367**（本次实测，见下）。

---

## 偏差（1 处，需要裁决者知晓）

**行波公式里相位的符号与 brief 字面写法相反。**
brief 写的是 `sin(TAU·f·(x_ms/1000) + φ_slow)`，本实现是 `sin(TAU·f·(x_ms/1000) − φ_slow)`。

原因：brief 自己的**验收标准（用户口径）**写的是「**波峰缓慢单向右移**」，
协调者的 README 要求也是「波形在屏幕上慢慢**向右**走」；
而字面公式 `+ φ_slow` 的波峰位置 `x = (π/2 − φ)/(TAU·f)` 是**随 φ 增大而左移**的 —— 三处要求里两处说「向右」，
只有公式的代数符号说「向左」。故取「向右」为准（相减号）。
`φ_slow = TAU·SLOW_PHASE_HZ·time` 本身仍然**单调递增**（行进相位单调推进），只是它在正弦里带负号。
若复审坚持字面公式，只需把 `traveling_value` 里的 `- phase` 改回 `+ phase`（一个字符），
届时波峰改为左移，README 与验收标准里的「向右」也要同步改成「向左」。

其余按 brief 执行，无其它偏差：1/n 归一仍只存在于驻波分支（示波器分支原本就没有归一，
既有测试「总波形 = 分量之和」要求保持不变）；驻波分支与 pinned 的 METADATA 句子一字未动。

---

## 实测计数

- `crates/sci-sims/src/acoustics/mod.rs`：37 → **39** 条测试（新增 3 条 + 改写 1 条、删除 1 条）。
- 工作区（`cargo test --workspace`）：sci-app 35 + sci-core 17 + sci-sims 283 + sci-viz 32 = **367** 条，全绿。
  README 写的 367 是本次实测值；metals/、biology/、sci-core/ 有其它 agent 并发改动，
  最终总数请协调者统一校准。

## 验证

```
cargo fmt --all -- --check                       → 通过
cargo clippy --workspace --all-targets -- -D warnings → 通过（0 warning）
cargo test -p sci-sims acoustics                 → 39 passed; 0 failed
cargo test -p sci-app                            → 35 passed; 0 failed
cargo test --workspace                            → 367 passed; 0 failed
```
