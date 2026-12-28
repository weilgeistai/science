# Task 10 report — README 最终收口（原 Task 8）

Date: 2026-12-27 (15:49–15:58 local)
Files touched: `README.md` only (+ this report). No code / Cargo.toml / ledger edits.

## Arrival state

- `task-10-brief.md` (still titled “Task 8” inside; README task) was already largely applied to `README.md`
  by an interrupted prior run (`README.md` mtime 2026-12-27 15:36:57; ledger `Task 10: dispatched` at 15:26:30;
  no `task-10-report.md` existed).
- At arrival `README.md` already contained: item 17 count/entry, run-notes subsection, architecture lines,
  `新增一个模拟` sentence, `### 琴键与声波（声学）`, T8/T9 coverage items, count `396`, rodio dep line,
  and the Low-1 limitation in the run-notes.
- I audited all 7 brief spots + T8/T9 additions + Low-1 against the brief, plan, spec and code, made
  3 surgical corrections (below), re-ran the full verification, and recorded measured counts.

## README change locations (final line numbers)

| Brief spot | Location | Content | Changed in this session? |
|---|---|---|---|
| 1 | `README.md:7` | `内置十八个模拟（主菜单按学科 → 分支分类）：` (18 not 17 — see deviation D4) | no (pre-existing) |
| 1 | `README.md:99-105` | item `17. **物理 · 琴键与声波**` (T8/T9-updated: dip/rebound, adaptive window 2.5–4 cycles, slow one-way traveling wave 4 s/wavelength, held-key standing wave ~250×, envelope 20×, song 15 s, G4–F5, silent fallback) | **yes — line 99**: `点侧栏琴键按钮或画布键` → `点侧栏琴键按钮` (D1) |
| 2 | `README.md:420-447` | `**第十七个模拟「琴键与声波」**` run-notes subsection (merged into existing single subsection, not duplicated) | **yes — line 430**: added `跟着弹叠加时峰顶会被裁剪；` (D2) |
| 3 | `README.md:573` | sci-core: `SoundState/Tone 声音输出、sound()/active_actions() 激活态钩子` | no |
| 3 | `README.md:579` | sci-viz: `动作按钮 ActionBar（支持按 id 高亮的激活态）` | no |
| 3 | `README.md:593-596` | sci-sims `acoustics（琴键与声波：…）` after `reaction`, incl. T8/T9 items (自适应窗口、慢放行波、驻波、琴键下沉/回弹、rodio `List<Tone>`) | no |
| 3 | `README.md:617-619` | sci-app: `audio.rs 音频输出（rodio 连续正弦合成：SynthCore 振荡器表、同频折叠、15/25 ms 淡入淡出、tanh 软限幅、无输出设备时静默降级）` | no |
| 4 | `README.md:631-632` | `新增一个模拟` step 1: `sound()` returns `Tone` list + `active_actions()` returns lit toggle button ids; audio output统一由 `sci-app` | no |
| 5 | `README.md:1019-1038` | `### 琴键与声波（声学）` after `### 小苏打 + 柠檬酸吹气球…`; includes sound=vibration wave, C4≈261.6/A4=440 12-TET formula, λ=340/f, superposition, song 3/4 8 bars 25 beats 100 BPM=15 s G4–F5 CDEFGAB chords C F Dm G Em Am, pure sine / continuous-phase + fade simplification, plus T8/T9 standing/traveling + slow-motion notes | no |
| 6 | `README.md:1053` | `- 396 个测试覆盖：` | no (matches measured 396; see below) |
| 6 | `README.md:1115-1129` | coverage list appended after 气球反应 entries; includes brief's list + T8 (key dip 24.0→22.5, rebound 0.18 s ≈24.3, held-key standing wave, 1/n normalization, restore) + T9 (window 2.5–4 cycles, slow one-way traveling wave 0.25 Hz, stationary window, x-label, envelope 20×) + 主菜单物理分支分组（热学、电学、流体、声学） + 无头整屏渲染 | **yes — line 1127**: `刚按下时幅度从 0 递增` → `起音段幅度从 0 递增` (D5) |
| 7 | `README.md:1130-1131` | `依赖仅 eframe / egui / rand / thiserror / rodio（rodio 0.23 仅 playback 特性，用于琴键与声波的音频合成；没有输出设备时静默降级）` | no |

Low-1 wording limitation (T9 re-review): already applied at `README.md:441-443`:
run-notes state 起音 visible during song playback, manual key release tail visible after oscilloscope
restores, and `按住手动琴键期间画的是驻波（没有包络）`. Coverage line 1127 tweaked as D5 for the same reason.
`2.5–4 个周期` already applied at `README.md:431` and `1125`.

## Measured test counts

Command: `cargo test --workspace`
Measured: 2026-12-27 15:50:10 → 15:51:55 local (exit 0, all green)

| Crate / target | Tests |
|---|---|
| sci-app (unittests src/main.rs) | 39 |
| sci-core (unittests src/lib.rs) | 17 |
| sci-sims (unittests src/lib.rs) | 295 |
| sci-viz (unittests src/lib.rs) | 45 |
| doc-tests (3 targets) | 0 |
| **Total** | **396 passed, 0 failed, 0 ignored** |

README line 1053 says `396 个测试覆盖：` → matches. No count edit was needed in this session.
(Note: baseline at T9 re-review was 383/388; `396` was already written by the interrupted prior run and
reflects concurrent metal T5 sci-app +4 and rendering T4 sci-viz 45. Later tasks may reconcile again.)

## Verification outputs

1. `cargo fmt --all -- --check` → exit 0, no output.
2. `cargo clippy --workspace --all-targets -- -D warnings` → exit 0 (`Finished dev profile … in 0.11s`).
3. `cargo test --workspace` → exit 0; totals as above (`396 passed; 0 failed`), log at `/tmp/t10-test.log`.
4. No `.rs` or `Cargo.toml` under `crates/` changed after the test run (`find crates -newer /tmp/t10-test.log` empty);
   only `README.md` edited afterwards.

## Deviations / rulings recorded

- **D1 (accuracy vs brief literal)** Brief item 1 said `点侧栏琴键按钮或画布键`; README now says only `点侧栏琴键按钮`.
  Design spec non-goals explicitly exclude clicking keys on the 3D canvas (`不做在 3D 画布上点琴键`), the model
  implements only `ActionSpec` sidebar actions (no canvas click/drag handler), and METADATA hint names sidebar
  buttons only. README should match reality; noted for final review.
- **D2 (brief item 2 caveat restored)** Brief required `纵轴固定 ±1.0（跟着弹叠加时峰顶会被裁剪）`; the
  interrupted run had dropped the clipping caveat. Verified chart clips to plot rect (`chart.rs` clip rect) and
  gains can exceed 1.0 when manual keys overlay the song (song max 0.30 + 3×0.15 = 0.75, manual keys 0.30 each);
  re-added at line 430.
- **D3 (melody range)** Brief item 2 says `C5–F5`, brief item 5 says `G4–F5`. Actual `MELODY_EVENTS` are
  midi 67–77 = G4–F5 (C5 appears in bar 1; test `song_melody_uses_high_octave_and_letter_key` asserts C5 in bar 1).
  README uses `G4–F5` (lines 104, 445, 1118), matching code. (Code METADATA `note` still says `C5–F5`; out of scope,
  not edited.)
- **D4 (17 vs 18)** Brief item 1 said 17 simulations; README says `内置十八个模拟` with item `18. **化学 · 金属与生锈**`.
  `catalog()` now has 18 entries (`metals::descriptor()` added by the concurrent metal-rust plan, verified in
  `crates/sci-sims/src/lib.rs:46-63`). Left at 18; sound-waves numbering stays item 17 / 「第十七个模拟」.
  I did not add or edit any 金属与生锈 content (metal T6 owns that).
- **D5 (Low-1 consistency)** Coverage line 1127 `刚按下时幅度从 0 递增` → `起音段幅度从 0 递增` so the test list
  does not imply the attack envelope is visible while a manual key is held (standing-wave mode has no envelope).
- Brief/ledger title mismatch: brief file is titled “Task 8” inside; executed as Task 10 per ledger.

## Brief item checklist

- [x] 1 目录条目 + 模拟总数
- [x] 2 运行说明（合并进既有小节；T9 自适应窗口/慢放行波/驻波/包络 20×；Low-1 限定；±1.0 裁剪说明）
- [x] 3 架构代码块（sci-core / sci-viz / sci-sims acoustics / sci-app audio.rs）
- [x] 4 `新增一个模拟` sound()/active_actions() 句
- [x] 5 `### 琴键与声波（声学）`（co2 小节之后）
- [x] 6 测试计数 = 实测 396；覆盖清单含 T8/T9 条目
- [x] 7 依赖行含 rodio 0.23 playback 与静默降级
- [x] Step 2 最终验证：fmt / clippy / test 全绿
