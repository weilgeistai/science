# Task report — 有丝分裂主窗口：等 DNA 复制特写演完才拉开染色单体（2026-12-27）

Status: DONE

## Files changed

- `crates/sci-sims/src/biology/mitosis.rs`
- `README.md`（仅第 9 个模拟「有丝分裂」说明、教学简化、复制期特写说明、开发与验证测试清单中的有丝分裂短语；测试总数未动）
- `.superpowers/sdd/2026-12-27-mitosis-replication-gate/task-report.md`（本报告）

未改 `progress.md`、`basepair.rs`、`flow/`、`acoustics` 及其他 crate。

## What changed（mitosis.rs）

- 新增 `DIVISION_SECONDS = 3.2`、`ROUND_SECONDS = INSET_STORY_SECONDS + DIVISION_SECONDS`（= 13.2 s）；删除 `CYCLE_SECONDS = 6.4` 与 `REPL_VISIBLE_UNTIL = 0.35`。
- `phase_progress()` 分段：
  - `cycle_time < INSET_STORY_SECONDS` → `0.5 * cycle_time / 10.0`
  - 否则 → `0.5 + 0.5 * (cycle_time − 10.0) / 3.2`，整体 clamp 到 0..1。
- 新增 `in_replication_stage()`：`round < MAX_ROUNDS && cycle_time < INSET_STORY_SECONDS`。
- `step()` 轮次推进改按 `ROUND_SECONDS`（保持原 while 循环结构与 `1e-9` 容差）；删掉 `inset_visible_time` 字段、初始化、reset 及可见时间累积逻辑。
- `output()` 的 inset：复制期内 `Some`，`q = cycle_time / INSET_STORY_SECONDS`（不 rem_euclid、不跨轮累积，每轮从 0 重新开始）；分裂期及 8 轮完成后 `None`。
- 阶段阈值/文案（0.35 / 0.50 / 0.62 / 0.80、五段文字）、特写内部五相位边界（0.2/0.4/0.8/0.9）、标题/说明、`REPL_PAIRS=6`、模板 `ATGCAC`、像素/标签测试全部未改。
- 注释同步：常量/特写/step/output 的旧「可见时间累积」「每 10 s 循环」说明改为两段式每轮从头演一遍。

## New timing mapping

| 阶段 | 相位 p | cycle_time（每轮） | inset |
|---|---|---|---|
| 复制期（整体） | 0 → 0.50 | 0 → 10.0 s | `Some`，q = t/10，0 → 1 |
| 间期 | 0 ≤ p < 0.35 | 0 ≤ t < 7.0 s | `Some` |
| 前期 | 0.35 ≤ p < 0.50 | 7.0 ≤ t < 10.0 s | `Some`（故事末段 X 形） |
| 分裂期（整体） | 0.50 → 1.00 | 10.0 → 13.2 s | `None` |
| 中期 | 0.50 ≤ p < 0.62 | 10.0 ≤ t < 10.768 s | `None` |
| 后期 | 0.62 ≤ p < 0.80 | 10.768 ≤ t < 11.92 s | `None` |
| 末期 / 胞质分裂 | 0.80 ≤ p ≤ 1.00 | 11.92 ≤ t ≤ 13.2 s | `None` |

- 故事 q 在 p = 0.50（t = 10.0 s，中期开始）恰好走完；后期最早在 t = 10.768 s 开始，即故事演完后约 0.77 s。
- 轮次边界 13.2 s；8 轮完成 105.6 s。

## TDD evidence

### RED

先把新钉死测试 `anaphase_starts_only_after_replication_story_completes` 加到旧实现上（只引用旧代码已有的 `INSET_STORY_SECONDS` / `phase_progress()` / `output()` 等），运行：

```
cargo test -p sci-sims biology::mitosis::tests::anaphase_starts_only_after_replication_story_completes
```

结果：

```
test biology::mitosis::tests::anaphase_starts_only_after_replication_story_completes ... FAILED
panicked at crates/sci-sims/src/biology/mitosis.rs:1884:17:
复制期相位映射不对：p=0.0078125 q=0.005
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 309 filtered out
```

（旧实现 p = t/6.4 = 0.0078125，新设计应为 0.5·q = 0.0025，测试随即也会在后期门控、13.2 s 轮界、105.6 s 总时长处失败。）

### GREEN

实现后：

```
cargo test -p sci-sims biology
test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 262 filtered out
```

新增测试在实现后的运行中为 `ok`（见下方完整 biology 通过列表中的
`test biology::mitosis::tests::anaphase_starts_only_after_replication_story_completes ... ok`）。

## Test changes（逐项）

1. **新增** `anaphase_starts_only_after_replication_story_completes`（pinned）：
   - 以 0.05 s 步长走 2 轮多（跨 2 个轮界）：任何 p ≥ 0.62 的时刻都断言 `cycle_time >= 10.0` 且 `output().inset.is_none()`；两轮都出现过后期的时刻（`anaphase_rounds.len() >= 2`）。
   - 复制期内（`cycle_time < 10.0`）断言 inset 为 `Some`、`q = cycle_time/10 < 1`、`p == 0.5*q`、画面阶段标签 `repl_phase_text(q)` 一致、p < 0.62（故事没演完绝不到后期）；分裂期断言 inset 为 `None`、p ∈ [0.5, 1]。
   - `cycle_time = 9.999`（复制期刚结束前）：p < 0.5、inset 为 `Some`、q ∈ (0.999, 1)、标签为「X 形染色体」。
   - 263 步（13.15 s）仍在第 0 轮分裂期末且无 inset；再一步到 13.2 s 进入第 1 轮、cycle_time 回 0 附近。
   - 每轮 264 步 × 8：逐轮断言 round / cells，总时间 105.6 s、256 个细胞。
2. `stages_appear_in_order_within_a_cycle`：按新两段映射重算五个探针时刻（3.0 / 8.5 / 10.4 / 11.4 / 12.5 s，分别对应 p = 0.15 / 0.425 / 0.5625 / 0.71875 / 0.890625），仍按顺序检查五段文案。
3. `eight_rounds_double_cells_to_256_and_stop`：每轮 `run` 改为 `ROUND_SECONDS`，并新增总时长断言 `(sim.time - 8*ROUND_SECONDS).abs() < 1e-6`。
4. `sim_at_inset_q` 辅助函数：改为直接设 `cycle_time = q * INSET_STORY_SECONDS`（不再设 `inset_visible_time`）。依赖它的像素间距 / 标签 / 碰撞 / 确定性测试全部保持原样并通过。
5. `inset_present_only_during_interphase` → 重命名为 `inset_present_only_during_replication_stage`：时间改用 t = 0.5、8.0、10.0、10.4、12.5、13.0 s；断言复制期（间期、前期）有 inset，t ≥ 10.0（中期起）及末期无 inset；标题/说明/非空场景断言保留。
6. `replication_inset_story_runs_on_its_own_clock`：五段文案探针改为设 `sim.cycle_time = t`（1.0 / 3.0 / 6.0 / 8.4 / 9.6 s）；尾部从「10 s 后循环回 q=0」改为「t = 10.0 inset 为 None；下一轮（run ROUND_SECONDS 后）inset 与全新实例 q=0 相同」，即每轮重新演。
7. `replication_inset_story_clock_advances_only_while_the_inset_is_visible`：重写为 3 轮步进：复制期内 inset 在图、标签等于 `repl_phase_text(q)`、q 在轮内单调不减且 < 1；分裂期 inset 为 None；跨轮后 q 重置（`last_q = None`），并断言至少跨 2 轮、复制期/分裂期步数都 > 0；另检查 t = 10−1e−6 时 p 略小于 0.5 且有 inset、t = 10.0 时 p = 0.5 且无 inset。
8. `mitosis_pace_is_slowed_down`：断言 `INSET_STORY_SECONDS == 10.0`、`DIVISION_SECONDS == 3.2`、`ROUND_SECONDS == 13.2`、`ROUND_SECONDS == INSET_STORY_SECONDS + DIVISION_SECONDS`；步进 0.05 s 后 p = 0.5·0.05/10；run ROUND_SECONDS 后 round == 1。
9. `reset_restores_one_cell_and_simulation_is_deterministic`：`2.0 * CYCLE_SECONDS` → `2.0 * ROUND_SECONDS`。
10. 未改（仍绿）：`initial_state_is_one_cell_in_interphase`、`grid_geometry_alternates_splits_and_stays_in_field`、`replication_inset_pairs_bases_progressively`、`replication_inset_helix_draws_one_duplex_with_two_separate_strands`、`replication_inset_daughters_never_coincide`、`replication_inset_hydrogen_bonds_stay_inside_one_duplex`、`replication_inset_letters_of_a_base_pair_are_separated_on_screen`、`replication_inset_phase_label_clears_the_waiting_row`、`replication_inset_phase_label_never_touches_molecules`、`replication_inset_is_deterministic`。

## README changes（有丝分裂相关）

- 第 9 个模拟「有丝分裂」：每轮 6.4 s → 每轮 13.2 s（复制期 10 s + 分裂期 3.2 s）；4× 倍速约 26 秒看完 8 轮（105.6 / 4 ≈ 26.4）。
- 五阶段列表前注明「复制期 10 s 走完间期+前期，分裂期 3.2 s 走完中期+后期+末期」；括号内相位百分比保留（阈值未变）。
- 特写小窗说明：从「只在间期（前 35%）出现、故事独立 10 秒时钟接着播」改为「每轮复制期（前 10 s）出现、每轮从头完整播放一遍、10 秒故事恰好在复制期结束时演完，小窗隐藏后主画面才进入分裂期并在后期拉开姐妹染色单体」。
- 生物学解释段「教学简化」：每轮 6.4 s → 每轮 13.2 s（复制期 10 s + 分裂期 3.2 s）；特写段同步改为每轮复制期从头完整演完、p=0.5 后关闭。
- 「开发与验证」测试清单中与旧行为直接矛盾的短语更新：「间期特写」→「复制期特写」、「只在间期出现」→「只在复制期出现」、「循环末端」→「故事末端」、「故事时钟只在特写可见时推进」→「故事每轮从头演完才进入分裂（后期门控）」。
- **测试总数未改**（README 仍写 405，实测 workspace 现在共 415 个测试：sci-app 39 + sci-core 17 + sci-sims 310 + sci-viz 49；其中本次新增 1 个。README 的计数原本已落后于其他任务，按要求未动）。

## Verification

```
$ cargo fmt --all -- --check
（无输出，通过）

$ cargo clippy -p sci-sims --all-targets -- -D warnings
    Checking sci-sims v0.1.0 (/Users/weltgeist.ai/dev/yzak_adventure/science/crates/sci-sims)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.81s

$ cargo test -p sci-sims biology
test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 262 filtered out

$ cargo test --workspace
running 39 tests   (sci-app)  → 39 passed; 0 failed
running 17 tests   (sci-core) → 17 passed; 0 failed
running 310 tests  (sci-sims) → 310 passed; 0 failed
running 49 tests   (sci-viz)  → 49 passed; 0 failed
doc-tests sci_core / sci_sims / sci_viz → 0 passed; 0 failed
PIPESTATUS: 0 0（全部通过）
```

## Deviations / notes

- `CYCLE_SECONDS` 和 `REPL_VISIBLE_UNTIL` 已删除（不是保留的兼容常量）；`ROUND_SECONDS` 与 `in_replication_stage()`（`cycle_time < INSET_STORY_SECONDS`）取代它们。
- `in_replication_stage()` 额外要求 `round < MAX_ROUNDS`：8 轮完成后不再显示（冻结在 q=0 的）特写。旧实现在完成后因 `cycle_time` 归零仍继续循环显示特写；新设计下已没有「下一轮复制期」，故完成后返回 `None`。此点未影响任何既有测试；新增测试中 8 轮完成的检查在 `round < MAX_ROUNDS` 分支外，不受影响。
- 旧测试 `inset_present_only_during_interphase` 因语义已变为「复制期内可见（间期+前期）」而重命名，其余测试名均保留。
- 未测得有失败或不属于本任务的风险；clippy 与全 workspace 测试均绿。
