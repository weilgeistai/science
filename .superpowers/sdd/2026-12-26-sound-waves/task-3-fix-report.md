# Task 3 修复报告（fix round 1）

**状态：DONE** — 两条 Important 全部落地，验证全绿。

## 起点（重要说明）

接手时发现 `audio.rs`（18:58）与 `app.rs`（18:54）里**两条修复的代码已在了**（应为上一轮中断的实现运行所留），但台账仍记「修复未开始」、且没有任何测试证据与本报告。处理方式：不盲目信任——先按 brief 逐条审计在盘代码，确认实现正确后，补齐 brief 要求的全部测试覆盖（原实现留了 2 个音频测试，还缺 3 项），并把 Fix 2 改造成可无头测试的纯 helper。RED 证据用**变异检查（mutation check）**产生：临时把实现退回修复前行为跑测试看它失败，再恢复实现跑绿（与 Task 2 fix round 的做法一致）。

---

## Fix 1（Important I1）：`SynthCore::set_targets` 按唯一频率折叠振荡器

### 旧行为（被裁决的缺陷）

每个 tone 认领自己的振荡器（按频率复用已存在的振荡器以保留相位，同一调用内新增 tone 各建一个新振荡器）。两次 `set_targets` 之间，两个本应同相的同频振荡器可能一个在跑、一个从相位 0 重新开始 → 半周期错开 → 相互抵消，音量取决于内部记账顺序而非请求的增益。

### 新行为（brief 逐条对照）

- **每个唯一频率一个振荡器**：先把清洗后的 tones 折叠成 `targets: Vec<(f64, f32)>`，同频增益求和（`*sum = (*sum + gain).min(1.0)`），**钳到 1.0**。f32 逐次 min 与最终 min 等价（增益全为正），无溢出风险。
- **相位连续性**：已存在的振荡器只更新 `target`，`phase` 永不触碰；新频率以 `gain = 0.0, target = 折叠增益, phase = 0.0` 插入；请求中缺席的频率 `target = 0.0` 走原有淡出/移除机制（未改）。
- **输入清洗保留**：`is_finite && > 0` 过滤、gain 钳 `0.0..=1.0`、`take(MAX_TONES)`，全部原样。
- **pinned 测试不受影响**：`synth_sums_two_tones_without_overflow` 两个 440 Hz × 0.3 → 折叠和 0.6 < 1.0 直通 → tanh(0.6×0.6) ≈ 0.345，原样通过。

`next_sample` / `is_silent` / `AudioEngine` 完全未动（除 `set_targets` 文档注释补了「clamped to 1」一词）。

### 新增/调整测试（全部只用 `SynthCore::new(48_000.0)`，无头）

1. `synth_folds_same_frequency_tones_into_one_clamped_target`（新增）：0.3+0.3 → 1 个振荡器、`target == 0.6`（和，未触钳）；0.8+0.8 → 仍 1 个、`target == 1.0`（**钳位直接断言**）；稳态峰值 ≈ tanh(0.6×1.0) ≈ 0.537。
2. `synth_keeps_one_oscillator_per_frequency_across_calls`（上轮已建，本轮加强）：405 Hz 跑 0.1 s（恰 40.5 周期，相位领先半周期）后再发同频双 tone，新增**相位逐位不变断言**——`set_targets` 后 `phase == phase_before`。
3. `synth_third_frequency_fades_in_and_out_without_resetting_the_others`（新增）：第三频率加入 → 振荡器数 3、新振荡器 `gain == 0.0 && phase == 0.0`、既有振荡器相位/目标不变；移除 → `target == 0.0` → 淡出后移除剩 2 个、剩余两频继续发声。

### 测试证据（RED → GREEN，变异检查法）

**RED**：临时把 `set_targets` 换回修复前的逐 tone 认领行为（只复用调用前已存在的振荡器、同调用内每个 tone 各建一个新振荡器、无求和无钳位——即被裁决的旧行为的忠实还原）：

```
$ cargo test -p sci-app audio
test audio::tests::synth_sums_two_tones_without_overflow ... ok      # 旧行为下 pinned 仍过（新建双振荡器恰同相），与上轮 GREEN 记录一致
failures:
    audio::tests::synth_folds_same_frequency_tones_into_one_clamped_target
        同频率折叠为一个振荡器, left: 2, right: 1
    audio::tests::synth_keeps_one_oscillator_per_frequency_across_calls
        同频率只能有一个振荡器, left: 2, right: 1                     # I1 缺陷本体：第二振荡器相位 0 对抗已跑振荡器
test result: FAILED. 7 passed; 2 failed
```

关键点：pinned 测试在旧行为下依然通过（新建的两个振荡器恰好同相），所以 pinned 测试**抓不住** I1；抓它靠的是跨调用相位测试。这正解释了 review 的发现。

**GREEN**：恢复折叠实现后：

```
$ cargo test -p sci-app audio
running 9 tests
test audio::tests::synth_folds_same_frequency_tones_into_one_clamped_target ... ok
test audio::tests::synth_third_frequency_fades_in_and_out_without_resetting_the_others ... ok
test audio::tests::synth_keeps_one_oscillator_per_frequency_across_calls ... ok
test audio::tests::synth_sums_two_tones_without_overflow ... ok
（其余 5 项同 ok）
test result: ok. 9 passed; 0 failed
```

（变异代码已全部还原，`grep MUTATION crates/sci-app/src` 无命中。）

---

## Fix 2（Important I2）：音频启动失败按会话锁存

### 旧行为（被裁决的缺陷）

每帧 `sound()` 返回 `Some(_)` 且 `audio` 为 `None` 时就再调 `AudioEngine::start()` → 无音频设备的机器上 `open_default_sink()` 整个会话每帧重试。

### 新行为

`ScienceApp` 有 `audio_attempted: bool`（`new()` 里 `false`）；启动尝试收进纯 helper：

```rust
fn ensure_audio_started<E>(audio: &mut Option<E>, attempted: &mut bool,
                           start: impl FnOnce() -> Option<E>) {
    if !*attempted {
        *attempted = true;
        *audio = start();
    }
}
```

`ui()` 里一行 `ensure_audio_started(audio, audio_attempted, AudioEngine::start);`。无论成败，尝试至多一次；成功时引擎照常复用（有设备行为不变）；失败时 `audio` 保持 `None`、整会话静音但不重试。泛型 `<E>` 只为让测试用 `Option<()>` 替代无法构造的 `AudioEngine`。

### 无头测试可行性（brief 明确要求交代）

直接对 `AudioEngine::start()` 做无头测试不可行（需要真的没有设备的机器，且不能在测试里开设备）。按 brief 的许可加了上述纯 helper，使锁存逻辑本身完全可测：

- `audio_start_failure_is_latched_for_the_session`：`start` 闭包计数并返回 `None`（模拟无设备），连调三次「帧」→ `attempts == 1`、`attempted == true`、`audio == None`。
- `audio_start_success_keeps_the_engine_without_restarting`：`start` 返回 `Some(())`，连调两次 → `attempts == 1`、引擎不被重建。

「有真实设备时行为不变」无法无头测（要真设备）；风险被锁存逻辑的单向性压住（成功路径与失败路径走同一分支，`attempted` 置位后不再进入）。

### 测试证据（标准 TDD + 变异检查）

**RED（test-first 编译失败）**：

```
$ cargo test -p sci-app audio
error[E0425]: cannot find function `ensure_audio_started` in this scope
error: could not compile `sci-app` (bin "sci-app" test) due to 5 previous errors
```

**GREEN**（加上 helper 与调用点改造后）：

```
$ cargo test -p sci-app audio
test app::tests::audio_start_failure_is_latched_for_the_session ... ok
test app::tests::audio_start_success_keeps_the_engine_without_restarting ... ok
（9 项 audio::tests 同 ok）
test result: ok. 11 passed; 0 failed
```

**变异检查（证明测试抓得住回归）**：临时把 helper 改成每帧必调 `start()`：

```
$ cargo test -p sci-app audio
app::tests::audio_start_failure_is_latched_for_the_session ... FAILED
    打开失败后不得每帧重试, left: 3, right: 1
app::tests::audio_start_success_keeps_the_engine_without_restarting ... FAILED
    成功后也不得重启引擎, left: 2, right: 1
test result: FAILED. 9 passed; 2 failed
```

恢复锁存后全绿（见下）。变异代码已还原。

---

## 完整验证（本机实跑）

```
$ cargo fmt --all -- --check          # 通过，无输出
$ cargo clippy --workspace --all-targets -- -D warnings
    Finished `dev` profile ... in 0.47s   # 零警告
$ cargo test -p sci-app audio         # 11 passed; 0 failed
$ cargo test --workspace
    sci-app   34 passed   （23 原有 + 5 pinned + 4 音频折叠/相位 + 2 锁存）
    sci-core  15 passed
    sci-sims 199 passed
    sci-viz   23 passed
    合计 271 passed; 0 failed   （brief 预期 267+）
```

`unsafe_code = forbid`、clippy `-D warnings`、`main.rs` 非 test 代码 unwrap/expect/panic denies 均未触碰且保持通过。

## 文件改动

- `crates/sci-app/src/audio.rs`：新增 2 个测试（折叠钳位、第三频率淡入淡出）、加强 1 个测试（405 Hz 相位逐位断言）、`set_targets` 文档注释补「clamped to 1」。实现本身与接手时一致（审计通过，未改逻辑）。
- `crates/sci-app/src/app.rs`：启动尝试收进纯 helper `ensure_audio_started`（泛型 `<E>`），`ui()` 调用点一行化，新增 2 个锁存测试。`audio_attempted` 字段语义与接手时一致。

未触碰 `sci-core`、`sci-viz`、`sci-sims`、`crates/sci-app/src/simulation.rs`、`main.rs`、`Cargo.toml`、brief、`progress.md`、README。

## 偏离 brief 的地方及理由

1. **Fix 2 的 helper 做成了泛型 `<E>`**（brief 示例是 `audio_start_failed: bool`）。锁存字段沿用上轮已落盘的 `audio_attempted: bool`（语义等价且能区分「未尝试/尝试过」，实现被审计确认正确）；泛型只为让无头测试能用 `Option<()>` 顶替无法构造的 `AudioEngine`，覆盖成败两条路径，未增加运行时复杂度。
2. **RED 通过变异检查产生**而非直接对着坏实现跑：接手时代码已被修好（上一轮中断的实现），旧行为只能临时重建。变异是对旧行为的忠实还原（变异下 pinned 测试仍过、跨调用相位测试失败，与台账记录的旧行为表现完全吻合）。变异代码已全部还原。
3. 接手时在盘的两个测试（`synth_keeps_one_oscillator_per_frequency_across_calls`、`synth_mixes_two_different_frequencies`）来自上轮中断的运行，审计后保留；前者按 brief 要求加强了相位断言。
