# Task 4 report — acoustics 模块（模型、歌曲表、动作、声音、波形、读数）

## What changed per file

1. **`crates/sci-sims/src/acoustics/mod.rs` (new, ~1250 lines with tests)**
   - `pub(crate) const METADATA` — 钉死文案逐字（sound_waves / Physics / 声学 / tags / summary / hint / note / canvas_hint）。
   - 钉死常量全部原样：`ACTION_KEY_IDS`(7) / `ACTION_PLAY_SONG` / `ACTION_RELEASE_ALL` / `LABEL_PLAY` / `LABEL_STOP` / `KEY_NAMES` / `KEY_LABELS` / `KEY_MIDIS` / `KEY_DESCRIPTIONS` / `PLAY_DESCRIPTION` / `RELEASE_DESCRIPTION` / `BEAT_SECONDS=0.6` / `SONG_BEATS=25` / `SONG_SECONDS=15` / `NOTE_GAP=0.06` / `MIN_GATE=0.1` / `ATTACK_SECS=0.015` / `RELEASE_SECS=0.025` / `KEY_GAIN=0.30` / `MELODY_GAIN=0.30` / `CHORD_GAIN=0.15` / `WAVE_WINDOW=0.030` / `WAVE_POINTS=181` / `COLOR_TOTAL` / `COLOR_COMPONENTS[4]` / `COLOR_SILENCE`。
   - 钉死类型：`ToneRole{Key,Melody,Chord}`、`SongEvent`、`ChordDef`（name/label/midis/start/dur）、私有 `ToneRecord`；`pub(crate) BEAT_SECONDS` 供 Task 5。
   - `MELODY_EVENTS: [SongEvent; 30]`、`CHORD_DEFS: [ChordDef; 10]` 逐事件按表录入（含 name C/C/F/Dm/G/Em/Am/Dm/G/C、label 同字面量）。
   - 辅助函数：`note_frequency`（A4=440 十二平均律）、`note_name`（60–77 白名单，其余 "?"）、`key_index_for_midi`（midi%12 映射）、`gate_len`（dur×0.6−0.06，min 0.1）、`tone_sample`（起音/释放余弦包络 × 正弦）、`series_points`（181 点，x 为 ms）。
   - `pub struct PianoWaveSim` + `new()` + `Default`；字段按钉死：`time / key_on:[Option<f64>;7] / song:Option<f64> / tone_log:Vec<ToneRecord> / actions:Vec<ActionSpec> / params:ParamSet`。
   - 方法：`trigger_action`（7 键 toggle + `play_song` 起/停（起歌先松手动键、label 切换 播放歌曲↔停止播放，下标 7）+ `release_all`（只松手动键，不停歌）+ 未知 id 报 `UnknownAction`）；`step`（守卫非有限/≤0、dt≤0.05、推进 `song`、`>=SONG_SECONDS` → `stop_song`，否则 `sync_song`，最后 `prune_log`）；`sync_song`（`origin = time - elapsed`；旋律事件 + 每个和弦每音一个 Chord 记录；闸门 `time∈[gate_start,gate_end)` 且无 `(role, start==gate_start, frequency)` 记录才 push；`time>=gate_end` 把未停记录 stop 在 gate_end）；`prune_log`（`stop + RELEASE_SECS + WAVE_WINDOW >= time` 保留）；`sound()` 总是 `Some`（`stop.is_none() && start<=time` 的 Tone，gain as f32）；`active_actions()`（按下的键 C→B 顺序 + 播放中 push `play_song`）；`output()`（scene `Scene3D::default()` + 波形图「声波波形 (Waveform)」/「时间 (ms)」/「振幅」/ y_range (-1,1) + 5 个钉死读数）；`active_tones()`（频率 `total_cmp` 升序）；`lit_keys()`；`add_scene()` 空实现（output 里调用，Task 5 填充）；`manual_chord_label`（恰 3 键按下，6 组下标集合 → CHORD_DEFS 的 label）；`wave_series()`（0 条 → 静音序列；1 条 → `{name} ({:.1} Hz)` 用 COLOR_TOTAL；≥2 条 → 「总波形 (sum)」+ 逐条分量序列，颜色 `COLOR_COMPONENTS[idx%4]`，名字按 role：旋律/和弦/裸名）。
   - `impl Simulation`：metadata/param_set(_mut)/reset/step/output/actions/trigger_action/sound/active_actions；**`initial_view` 未覆写**（默认 None，Task 5）；**`descriptor()` 未定义**（Task 6，按裁定）。
   - `#[cfg(test)]` 20 个钉死测试逐字落盘 + `press` / `readout` 两个辅助（readout 按 label `contains` 匹配，`expect`）。

2. **`crates/sci-sims/src/lib.rs`** — 只加一行 `pub mod acoustics;`（字母序最前、`biology` 之前）。catalog 未动（Task 6）。

3. **`crates/sci-app/src/simulation.rs`** — 动作栏调用点（`crates/sci-app/src/simulation.rs:118` 附近）：`if !actions.is_empty()` 分支内、`ActionBar::show` 前取 `let active_ids = runner.sim().active_actions();`，调用改为 `ActionBar::show(ui, &actions, &active_ids)`，替换 Task 2 的临时 `&[]`。其余未动。

## TDD evidence

- **RED**：先落「模块骨架（内部 helper 已成、trait 行为打桩：trigger_action 全 Err / step 无歌曲逻辑 / sound 空 / active_actions 空 / output 读数为空）+ 全部钉死测试」+ lib.rs 一行，跑 `cargo test -p sci-sims acoustics`：
  `test result: FAILED. 3 passed; 17 failed; 0 ignored`（通过的是纯表/纯函数/未知动作三测；17 个行为测试全部因 `UnknownAction(...)` / `readout found` panic 失败）。
- **GREEN**：实现 5 个 trait 方法后 `cargo test -p sci-sims acoustics`：
  `test result: ok. 20 passed; 0 failed; 0 ignored`。
  中途单红一次：读数「频率」实现成每项带 Hz（`262 Hz / 440 Hz`）与钉死测试 `262 / 440 Hz` 不符（见偏差 1），改为数值 join、单位结尾一次后全绿。

## Verification (measured)

```
cargo fmt --all -- --check                                   # OK
cargo clippy -p sci-sims -p sci-app --all-targets -- -D warnings  # clean
cargo test -p sci-sims acoustics                             # 20 passed, 0 failed
cargo test -p sci-app                                        # 34 passed, 0 failed
cargo test --workspace                                       # 34+15+220+23 = 292 passed, 0 failed
```

（brief 里 sci-app 22 / 19 acoustics 的预期是陈旧的；按「全绿」判定。sci-sims 总数 200 → 220 = +20。）

## Deviations (with reasons)

1. **读数「频率」/「波长」格式**：brief 正文写「每个 `format!("{:.0} Hz")` 以 " / " 连接」，但其钉死测试要求 `"262 / 440 Hz"`、`"1.30 / 0.77 m"`（单位只在结尾出现一次）。以钉死测试为准（与 Task 3 同频折叠先例一致）：数值 join，单位补在末尾。
2. **`#[allow(dead_code)]` ×1**：`lit_keys`（Task 4 只有测试用，Task 5 场景消费；brief 把它钉在 Task 4 产出）。范围只在该方法 + 注释说明。除它之外零 allow——`SongEvent.role` 改为在 `sync_song` 里真实读取 `e.role`（不再硬编码 Melody）消除「field never read」。
3. **钉死测试的机械适配**：`deterministic_same_steps_same_output` 里 `let mut run` → `let run`（闭包无可变捕获，`unused_mut` 被 `-D warnings` 拒绝）。
4. **辅助 `fn wave(...)` 未写**：brief 辅助函数列表提到它，但 20 个钉死测试无一调用；未使用的测试 helper 会触发 `-D warnings`。`press` / `readout`（有调用）已写。
5. **`add_scene` 空实现并在 `output()` 调用**：按 brief「Task 5 预留」与裁定「output 的 scene 保持空 `Scene3D::default()`」；Task 5 直接填方法体即可。
6. **测试数 19 → 20**：brief 声称 19 passed，但其钉死测试清单实际含 20 个 `#[test]`（key_frequencies…song_schedule_table 逐一清点）。20 全部落盘，20 全绿。
7. 未触碰：`descriptor()`（Task 6）、`initial_view`（Task 5）、README（Task 8）、home.rs（Task 6）、progress.md、audio.rs/app.rs。

## Concurrency

与分子化 Task 5 的并发 cargo 竞争只表现为构建变慢；全程未出现 reaction/* 相关失败，无需重试。未触碰 reaction/*、README。
