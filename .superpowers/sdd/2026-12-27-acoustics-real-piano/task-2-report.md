# Task 2 Report: 声学 36 键模型、真实钢琴几何与射线拾取

**Status:** DONE_WITH_CONCERNS（实现与全部测试绿；仅有一处与 Task 3 回退射线的 Drag 边界行为提醒，见末尾）

## Files changed

- `crates/sci-sims/src/acoustics/mod.rs`（唯一改动的源文件；未触碰 sci-core / sci-viz / sci-app / flow / geometry / progress.md）

## 最终常量

键盘模型：

| 常量 | 值 | 说明 |
|---|---|---|
| `FIRST_MIDI` / `LAST_MIDI` | `48` / `83` | C3–B5，MIDI 48..=83 |
| `KEY_COUNT` | `36` | 键下标 = `midi − 48` |
| `WHITE_COUNT` | `21` | 白键音级 {0,2,4,5,7,9,11} |
| 黑键数 | `15` | 音级 {1,3,6,8,10}（C♯ D♯ F♯ G♯ A♯） |
| `WHITE_W` / `WHITE_GAP` / `WHITE_STEP` | `5.6` / `0.15` / `5.75` | 白键宽 / 缝 / 步距 |
| `WHITE_LEN` / `WHITE_TOP` | `30.0` / `1.2` | 白键纵深（+y 0→30）/ 顶面高 |
| `BLACK_W` / `BLACK_LEN` / `BLACK_Y0` / `BLACK_TOP` | `3.4` / `18.0` / `12.0` / `2.6` | 黑键靠后 y 12→30，比白键高 1.4 |
| `BLACK_SHIFT` | `0.35` | 黑键中心相对白键缝偏移：C♯/F♯ −0.35、D♯/A♯ +0.35、G♯ 0 |
| `KEYBOARD_WIDTH` / `X_LEFT` | `120.6` / `−60.3` | 21×5.75−0.15，居中 |
| `PRESS_DIP` | `0.45` | 按下下沉量（白 1.2→0.75，黑 2.6→2.15） |
| `SPRING_SECS` | `0.18` | 沿用原弹簧回弹曲线 `spring_u`（r=0.5 过冲 +0.2×dip，峰 ≈ r=0.516） |
| `KEY_EDGE_WIDTH` | `0.10` | 描边细线宽（0.08–0.12；不是旧 0.35） |
| `EDGE_LIFT_Z` / `EDGE_LIFT_Y` | `0.05` / `0.05` | 描边线略抬向相机，避免与共面多边形深度打平被画家算法盖住 |
| `INITIAL_DISTANCE` | `230.0` | 默认相机距离 |
| 标签 | 字母 y=2 size 8；C 键八度标号 y=3 size 11；z = top_z + 0.6 | `KEY_LABEL_Y` / `C_LABEL_Y` / `LABEL_LIFT` |

声音/谱面常量不变：`BEAT_SECONDS=0.6`、`SONG_BEATS=25`（15 s）、`NOTE_GAP=0.06`、`MIN_GATE=0.1`、`ATTACK_SECS=0.015`、`RELEASE_SECS=0.025`、`ENVELOPE_SLOWMO=20`、`KEY_GAIN=0.30`、`MELODY_GAIN=0.30`、`CHORD_GAIN=0.15`、`WAVE_*`、`SLOW_PHASE_HZ=0.25`、`VISUAL_DIVISOR=246.94`、`WAVE_POINTS=181`。
频率用既有 `note_frequency(midi)`（A4=MIDI 69=440 Hz）：C3≈130.81、C♯4=277.18、C4≈261.63、C5≈523.25、B5≈987.77 Hz。

## 键布局表（MIDI = 键下标 + 48；白键序号从左到右 0..20）

| 八度 | MIDI | 键下标 | 白键序号 | C 键 | 黑键（键下标 / 名称 / 夹在白键对） |
|---|---|---|---|---|---|
| 低 C3–B3 | 48–59 | 0–11 | 0–6 | 0 / C3 | 1 C♯3 (0,1)、3 D♯3 (1,2)、6 F♯3 (3,4)、8 G♯3 (4,5)、10 A♯3 (5,6) |
| 中 C4–B4 | 60–71 | 12–23 | 7–13 | 12 / C4 | 13 C♯4 (7,8)、15 D♯4 (8,9)、18 F♯4 (10,11)、20 G♯4 (11,12)、22 A♯4 (12,13) |
| 高 C5–B5 | 72–83 | 24–35 | 14–20 | 24 / C5 | 25 C♯5 (14,15)、27 D♯5 (15,16)、30 F♯5 (17,18)、32 G♯5 (18,19)、34 A♯5 (19,20) |

每八度黑键白键对恰为 `{0,1},{1,2},{3,4},{4,5},{5,6}`，E–F（2–3）与 B–C（6–0）无黑键。黑键盒体 x 范围跨在相邻白键的缝上（同时压住两侧白键，符合真实钢琴）。
`KEY_NAMES[36]`：`C3, C♯3, D3, …, A♯5, B5`（`♯` 为 U+266F）；`note_name(midi)` 在 48..=83 内查表，范围外 `"?"`。

## 包围盒与几何

`KeyBox { key, x0, x1, y0, y1, z0, z1 }` + `key_boxes() -> [KeyBox; 36]` + `layout_box(key)`：

- 白键（白键序号 w）：`x0 = -60.3 + w*5.75`、`x1 = x0 + 5.6`、`y 0..30`、`z 0..1.2`。
- 黑键（键 k，下方白键序号 w = `white_ordinal(k-1)`）：缝中心 `= -60.3 + (w+1)*5.75 - 0.075`，中心 `= 缝中心 + black_shift(pc)`；`x0 = center - 1.7`、`x1 = center + 1.7`、`y 12..30`、`z 0..2.6`。

渲染（`add_scene`，按键下标 0..35 顺序、每键多边形连续一组）：

- 白键 7 个四边形：顶面前段（y 0..12）、顶面后段（y 12..30）、正面（y=0, z 0..top）、左侧面前/后段、右侧面前/后段；9 条描边线（正面顶边、正面底边、正面左右竖边、顶面左右边各分前/后段、后边）。
- 黑键 4 个四边形：顶面、正面（y=12）、左侧面、右侧面；6 条描边线（顶面 4 边、正面左右竖边）。
- 总量：多边形 `21×7 + 15×4 = 207`；描边线 `21×9 + 15×6 = 279`；标签 `21`（C3/C4/C5 三个 size 11，其余 18 个白键字母 D/E/F/G/A/B 各 3 次 size 8）。
- 顶面在 y=12 处分段与抬高线：保证画家算法（按多边形平均深度排序）下黑键顶面/正面压在白键后段之上，且白键后段描边线在 y≥12 不会盖到黑键上。
- 按下/回弹：所有面与描边线随 `key_top_z(key)` 一起上下；`key_top_z` 静止白=1.2/黑=2.6，按=base−0.45，松开用原 `spring_u` 在 0.18 s 内过冲（白峰 1.29、黑峰 2.69）回到静止；歌曲点亮不下沉。

默认视角：`CameraPreset { yaw: 0.0, pitch: 0.85, distance: 230.0, target: (0, 15, 0) }`。按 sci-viz 同一透视公式（fov_y=45°）在 800×600 投影：36 键包围盒角点全部在视口内（留白 > 20 px），键盘屏幕包围盒约 400×77 px（约 50% 宽），水平居中。

## 材质/颜色

| 用途 | 常量 | 颜色 |
|---|---|---|
| 白键（未亮） | `COLOR_KEY_WHITE` | rgb(250,248,240) |
| 黑键（未亮） | `COLOR_KEY_BLACK` | rgb(30,30,34) |
| 正在响的键（手动按住或歌曲点亮，整键所有面） | `COLOR_KEY_ACTIVE` | rgb(59,130,246) |
| 描边细线 | `COLOR_KEY_EDGE` | rgb(30,41,59)，宽 0.10 |
| 标签（未亮） | `COLOR_KEY_TEXT_DARK` | rgb(30,41,59) |
| 标签（亮键） | `COLOR_KEY_TEXT_LIT` | rgb(255,255,255) |

## 交互与动作

- 状态：`held_key: Option<usize>`、`key_released_at: [Option<f64>; 36]`、`song`、`song_origin`、`tone_log`（`ToneRecord` 新增 `midi: u8`，`key` 为 0..36 下标）。
- `scene_pointer(phase, origin, dir)`：`pick_key` 用 slab 法对 36 个 AABB 取最近正 t（等距时黑键优先）；`Press` 命中→`press_manual_key`（若已有别的键先松开旧键；推入 `ToneRole::Key` 记录，`note_frequency(midi)`、gain `KEY_GAIN`）；`Drag` 命中不同键→松旧按新，命中同键幂等无操作，未命中（离开键盘）→松开；`Release` 无视射线松开手动键。非法/零方向射线按下无操作。
- 侧栏动作：只有 `play_song`（`actions[0]`，标签 `播放歌曲`/`停止播放`）；`trigger_action` 其它 id（含旧 `key_*`、`release_all`）返回 `UnknownAction`；`active_actions` 仅歌曲播放中返回 `["play_song"]`（否则空）。
- 歌曲：`MELODY_EVENTS` 30 条 MIDI 67–77 不变；`CHORD_DEFS` 10 段、时值/增益/名称不变，但三个音各降一个八度到 48..59（C3–B3，见偏差）；`key = midi − 48` 按真实八度点亮；`lit_keys() -> [bool; 36]`。
- 读数：5 个标签与格式保留（正在响的音 / 频率 / 波长 / 和弦 / 播放歌曲），正在响的音含 `(旋律)` 后缀、按频率升序（活动音最多 5 个：歌曲 4 + 手动 1）。
- `reset` 清空 time/held_key/key_released_at/song/song_origin/tone_log 并把按钮标签复原。

## 和弦算法

`chord_readout()`：取 `active_tones()`（`stop.is_none() && start <= time`，含手动 + 歌曲全部正在响的音，不包释放尾）→ 构造 `present[12]`，对每条记录 `present[midi % 12] = true`（去八度、去重）→ 升序音级集合与六集合精确比较：

- `[0,4,7]` → C 大三和弦 (C major)
- `[2,5,9]` → D 小三和弦 (D minor)
- `[4,7,11]` → E 小三和弦 (E minor)
- `[0,5,9]` → F 大三和弦 (F major)
- `[2,7,11]` → G 大三和弦 (G major)
- `[0,4,9]` → A 小三和弦 (A minor)

否则：无任何正在响的音 → `"—"`；有音但不恰好是三和弦（含单音、两音、四音、非和弦三音）→ `"未识别"`。标签名从 `CHORD_DEFS` 逐条取同一字符串（单一来源）。

## 测试更新清单（42 既有全部保留 + 5 钉死新测 = 47）

既有测试（全部通过；未删测、断言未削弱，多数还加强）：

1. `key_frequencies_follow_equal_temperament` — 不变。
2. `pressing_a_key_toggles_held_tone` → **`pressing_a_key_presses_and_releases_held_tone`**：指针 Press/Release 取代旧锁存键动作；增加 `held_key`/`active_actions` 空断言。
3. `chord_readout_recognizes_common_triads` — 三键同按不再可达，改由歌曲播到六个和弦段（0.3/2.5/4.3/6.1/7.9/9.7 s）验证同名和弦 + 2.15 s 旋律非和弦音 → `未识别`；另用注入音验证 C-D-E、两音、四音 → `未识别`（原“两音/四音”语义保留）。
4. `frequency_and_wavelength_readouts` — 两音读数改由 `inject_tones` 构造（保持 `C4 · A4`、`262 / 440 Hz`、`1.30 / 0.77 m` 精确期望），并新增主画面按住 C4 的单音读数检查。
5. `silence_readouts_and_chart_placeholder` — 不变。
6. `single_tone_waveform_matches_frequency_and_gain` — 旧 `key_g` 动作改主画面按 G4; 其余窗口/过零/增益断言不变。
7. `chord_waveform_is_sum_of_components` — 三音 C4/E4/G4 改由 `inject_tones` 构造（单手动键不可能三键同按）；叠加/幅值≤0.9/名称断言不变。
8. `playing_song_starts_with_pickup_and_chord` — 和弦低八度：增加精确读数 `C3 · E3 · G3 · G4(旋律)`；`actions()[0]`。
9. `song_plays_through_and_stops_after_15_seconds` — `actions()[0]`，其余时间和停止断言不变。
10. `starting_song_releases_manual_keys` — 指针按键；增加 `held_key == None`。
11. `stopping_song_midway_returns_to_idle` — `actions()[0]`，其余不变。
12. `release_all_releases_keys_but_keeps_song` → **`pointer_release_releases_keys_but_keeps_song`**：`release_all` 已删，改指针 Release；保留歌曲继续、手动叠加 5→4 音、重复 Release 幂等与 song 不被影响的断言。
13. `manual_key_can_overlay_song_and_peaks_stay_finite` — 旧 3 手动键改 1 手动键（G4 与旋律 G4 同相叠加）：保留驻波→松开→总波形=分量和、有界、有限；峰值阈值从旧 `>1.0`（单手动键不可达）改为 `>0.8`（实测 ≈0.878，歌曲单独 ≈0.58）并断言 `≤` 分量幅值和 1.05。
14. `song_melody_uses_high_octave_and_letter_key` → **`song_melody_uses_high_octave_keys`**：按真实八度验证 `lit_keys()` 与场景高亮恰为键 0,4,7（C3 E3 G3 和弦）+ 24（C5 旋律）。
15. `unknown_action_is_rejected` — 除 `nope` 外新增验证旧动作 `key_c/key_e/release_all/auto` 均被拒、`actions()` 仅 1 个 `play_song`。
16. `non_finite_or_zero_dt_is_ignored` — 指针按键；其余不变。
17. `reset_clears_everything` — 指针按键；增加 `held_key`/`key_released_at`/`lit_keys` 清空断言；`actions()[0]`。
18. `long_run_after_song_stays_stable` — 不变（日志 ≤80、图谱有限）。
19. `deterministic_same_steps_same_output` — 指针按 C4；增加精确读数 `C3 · E3 · G3 · C5(旋律)`；重复名/系列数 ≤12 断言保留。
20. `song_schedule_table_is_consistent` — 和弦范围改为 48..=59；增加所有旋律在 48..=83、每个和弦音级集合与名称一致、时值/连续/总数不变断言。
21. `keyboard_scene_draws_seven_keys_with_labels` → **`keyboard_scene_draws_36_keys_with_labels`**：验证 207 多边形 / 279 线 / 21 标签、C3/C4/C5 与 D..B×3、白 147 + 黑 60 面、标签字号/颜色、线宽 0.08–0.12/颜色/非虚线、标签从左到右递增。
22. `pressed_key_lights_only_that_key` — 指针按 C4：恰 7 个高亮面（键 12 组）、C4 标签亮、C3/C5 暗；Release 全恢复；新增按黑键 C♯4 恰 4 个高亮面。
23. `song_lights_melody_letter_key_and_chord_keys` → **`song_lights_melody_and_chord_keys_in_real_octaves`**：0.7 s 高亮键 0,4,7,24（真实八度），C3/C5 标签亮 C4 暗。
24. `initial_view_is_front_on_keyboard` → **`initial_view_is_top_down_front_on_keyboard`**：期望改为 yaw 0 / pitch 0.85 / distance 230 / target (0,15,0)。
25. `catalog_exposes_sound_waves_after_flow` — 不变。
26. `held_key_renders_standing_wave_with_end_nodes` — 指针按 C4；驻波标题/波节/中点随时间变化断言不变。
27. `two_held_keys_superpose_standing_waves` → **`standing_wave_chart_superposes_two_keys`**：新交互一次仅一个手动键，改为直接调用 `standing_wave_chart(&[C4, E4])` 验证同一叠加数学（3 系列、和=总、幅值≤1、两端波节）。
28. `oscilloscope_x_label_says_slowed` — 指针按/松 C4；标签断言不变。
29. `released_key_restores_oscilloscope` — 指针按/松 C4、再按/松 D4 取代 `release_all`；切回波形断言不变。
30. `key_dips_and_springs_back` — 白键 0.75→松开瞬间 0.75→r=0.5 过冲 1.29→静止 1.2；并新增黑键 2.15→2.69→2.6 同曲线检查；reset 回 1.2。
31. `reset_clears_spring_state` — 指针按/松；回弹时刻清空、`held_key` 空、顶面回 1.2。
32. `song_lit_keys_do_not_dip` — 验证歌曲高亮集合 {0,4,7,24}，且全部 36 键顶面均在静止高度（白 1.2/黑 2.6）。
33. `spring_only_runs_after_release` — 指针按 C4；按住 10 步保持 0.75。
34. `standing_wave_oscillates_visibly_slowly` — 指针按 C4；其余不变。
35. `standing_wave_frequency_scales_with_pitch` — 指针按 C4 / A4；过零比与放慢上限不变。
36. `oscilloscope_window_shows_few_cycles` — 指针按/松 C4、A4；窗口/过零断言不变。
37. `oscilloscope_phase_travels_one_way` — 指针按 C4；相位速率/单向/波峰右移断言不变。
38. `oscilloscope_window_is_stationary` — 指针按 C4；其余不变。
39. `oscilloscope_shows_attack_envelope` — 指针按/松 C4；起音/释放慢放与音频立即停断言不变。
40. `oscilloscope_window_is_not_anchored_at_note_start` — 指针按/松 C4；其余不变。
41. `restarted_song_does_not_reuse_stopped_records` — 读数期望改 `C3 · E3 · G3 · G4(旋律)`；4 音/和弦 C/无复用断言不变。
42. `song_started_after_t0_stays_clean` — 四个检查点读数/系列数：`C3 · E3 · G3 · G4(旋律)`/5、`C3 · E3 · G3 · C5(旋律)`/6、`D3 · F3 · A3 · D5(旋律)`/6、`C3 · E3 · A3 · C5(旋律)`/9；t=0/1/30/60 起播全一致。

钉死新测（brief 指定名称，全部存在且通过）：

- `keyboard_has_three_octaves_white_and_black`
- `pointer_ray_presses_and_releases_keys`
- `black_key_wins_over_white_overlap`
- `keyboard_layout_fits_default_view_and_labels`
- `chord_readout_matches_six_triads_by_pitch_class`

## TDD 证据

**RED**（先写新测试、保留旧实现）：`cargo test -p sci-sims acoustics --no-run` → `could not compile sci-sims (lib test) due to 89 previous errors`，包含 `E0425 cannot find function key_boxes / is_black_key / key_midi / pick_key`、`E0425 cannot find value KEY_COUNT / WHITE_TOP / BLACK_TOP / COLOR_KEY_BLACK / …`、`E0609 no field held_key on PianoWaveSim`（13 处）、`E0560 ToneRecord has no field midi`、`E0369`（测试辅助里的 `&Vec3` 解引用，随后修正）。

**首次实现后**：47 个测试 45 通过 / 2 失败（均为测试侧估计错：线数应为 21×9+15×6=279 而非 294；`tone_log` 保留了同测试前几次按键的 Key 记录，断言改为未收尾 Key 记录数=1 且重复 Drag 记录总数不变）。修正后：

```
cargo test -p sci-sims acoustics
test result: ok. 47 passed; 0 failed; 0 ignored; 0 measured; 274 filtered out; finished in 0.01s
```

## 验证输出

- `cargo fmt -p sci-sims -- --check` → 通过（`FMT_OK`）
- `cargo clippy -p sci-sims --all-targets -- -D warnings` → 通过（`Finished dev profile`，修掉 `obfuscated_if_else` 与一处 `needless_range_loop` 后干净）
- `cargo test -p sci-sims acoustics` → 47 passed, 0 failed
- `cargo test -p sci-sims`（整个 crate 回归）→ `test result: ok. 321 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`（83.89 s）；doc-tests 0
- **未运行/未改动 `sci-app`**：`crates/sci-app/src/simulation.rs:1063` 仍触发 `key_c/key_e/key_g`、`:1082` 仍断言 `active_actions` 含 `key_c`，在 Task 3 接线前该测试会如预期失败（编译不报错，仅测试语义过期）。并发 agent 可能仍在改 `crates/sci-viz/src/scene.rs`，全仓 fmt 未作为本任务门禁。

## 偏差与决定

1. **和弦伴奏降一个八度**：`CHORD_DEFS` 的 midis 从 60..71（C4–B4）降为 48..59（C3–B3，每和弦三音各 −12），落实 spec「和弦伴奏（C3–C4 区）」并让三八度键盘区分低音伴奏与高音旋律；和弦名/时值/增益/总数（10 段、25 拍、15 s）不变，相关读数测试同步更新。
2. **未识别文案**：无音 → `"—"`；有音但非恰好三和弦 → `"未识别"`（brief 允许「未识别」/「—」，钉死测试用「未识别」）。
3. **黑键横向偏移**：`BLACK_SHIFT=0.35`（C♯/F♯ 左偏、D♯/A♯ 右偏、G♯ 居中），更接近真实钢琴；仍在白键缝附近并同时压住相邻两白键，钉死测试按「最近白键交界距离 ≤ 0.35」验证 2-3 分组。
4. **几何细分与线抬升**：白键顶面/侧面在 y=12 分为前后两段、描边线沿外法线抬 0.05（z 上 / 前侧 y−0.05），解决画家算法按平均深度排序时大平面盖住黑键、同面线被盖的问题；黑键也画了左右侧面（4 面/键，brief 只要求顶+前），并因此黑键描边为 6 条（顶 4 边 + 正面 2 竖边，无底面边）。总面数 207、线数 279。
5. **标签策略**：C 键只标 `C3/C4/C5`（size 11），其余白键标字母 D–B（size 8），避免 C 键上字母与八度标号重叠；共 21 标签。
6. **`active_actions`**：歌曲播放时返回 `["play_song"]`（保留原按钮 toggle 高亮语义），空闲为空；brief 允许「可空」，未新增键动作。
7. **`manual_key_can_overlay_song_and_peaks_stay_finite`**：单手动键 + 歌曲最大幅值和 1.05，旧 `peak > 1.0` 阈值不再可达（实测手动 G4 叠加峰值 0.878，歌曲单独约 0.58）；改为断言 `peak > 0.8`、`peak <= 1.05`、总=分量和、有限，仍验证叠加峰值行为。
8. **`standing_wave_chart_superposes_two_keys`**：因一次最多一个手动键，改为直接调用同一 `standing_wave_chart` helper 验证叠加数学（非删弱）。
9. **`scene_pointer` Drag 无先前 Press**：采用「指针下=按住的键」语义（命中即按、离开即松）；Release 永远释放且幂等。
10. **Task 3 回退射线提醒（唯一 concern）**：Task 3 复审备注要求在 `Camera3D::ray(pos, rect) == None`（指针拖出画布 rect）时给 Drag/Release 用目标中心回退射线。对 `Release` 无影响（本实现忽略射线、总是松开）；但 `Drag` 的回退射线恰好命中键盘中心 F4 键（x=0, y=15），会把手动音从原键切到 F4（直到松手停止，不会卡住）。建议 Task 3 在 ray 为 None 时**只回退转发 Release、跳过 Drag**；若必须转发 Drag，可在 Task 3 侧用指针位置判断是否仍在画布内。本任务按 brief 实现了幂等 Drag，无法区分「真实射线命中 F4」与「回退射线」。
11. README 未改（Task 4 范围）；`progress.md` 未改。
