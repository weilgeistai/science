# Task review findings — 有丝分裂主窗口：等 DNA 复制特写演完才拉开染色单体（2026-12-27）

Reviewer: fresh independent agent（只读，仅写本文件）
Inputs: `task-brief.md`、`task-report.md`、`progress.md`、
`docs/superpowers/specs/2026-12-27-mitosis-replication-gate-design.md`、
`crates/sci-sims/src/biology/mitosis.rs`、`README.md`（有丝分裂相关行）。

> 仓库无 git；无任务前精确快照。`/tmp/mitosis_round3.rs` 是 round-4 标签修复前的备份
> （仍为 `CYCLE_SECONDS = 6.4` 旧时序），用于核对旧行为/测试改动方向，不能当 README 的基线。
> README 中有其他并发任务的改动（如第 1259 行主菜单分组），无法用 diff 隔离本任务改动；
> 只核对了有丝分裂相关行的内容与报告所述一致。

## 结论

- **Spec compliance: ✅**
- **Quality: Approved**（无功能缺陷；仅若干低优先级 nit，不阻塞）

---

## 1. 独立时序重算（不依赖实现/报告）

公式（实现 `mitosis.rs:521-528`）：
- 复制期 `0 ≤ t < 10`：`p = 0.5·t/10 = t/20`，`q = t/10`，`inset = Some`（`t < 10 && round < 8`）
- 分裂期 `10 ≤ t ≤ 13.2`：`p = 0.5 + 0.5·(t−10)/3.2 = 0.5 + (t−10)/6.4`，`inset = None`

| 相位阈值 p | 独立解出 t（秒） | 校验 p(t) | q=t/10 | inset |
|---|---|---|---|---|
| 0.35（间期→前期） | **7.000** | 0.350000 | 0.70 | Some |
| 0.50（前期→中期，故事完成） | **10.000** | 0.500000 | 1.00（隐藏点） | None |
| 0.62（中期→后期，拉开起点） | **10.768** | 0.620000 | 1.0768 | None |
| 0.80（后期→末期） | **11.920** | 0.800000 | 1.192 | None |
| 1.00（本轮结束） | **13.200** | 1.000000 | 1.32 | None |

- `q = cycle_time / 10`；`q = 1` 恰在 `t = 10.0 s`，此时 `p = 0.5`、inset 已隐藏（复制期内实际显示 `q ∈ [0, 1)`，末帧 `t = 9.999…` 已进入「X 形染色体」段；`anaphase_starts…` 测试在 `t = 9.999` 断言标签为「X 形染色体」）。
- 后期最早 `t = 10.768`，即故事完成后 `0.768 s`（报告写「约 0.77 s」正确）。
- `ROUND_SECONDS = 10.0 + 3.2 = 13.2`（f64 与字面量 `13.2` 逐位相等，已用 Python 验证），8 轮 = `105.6 s`。
- 按 0.05 s 步长独立模拟步进（与 `step()` 同逻辑：`while cycle_time + 1e-9 >= ROUND` 进位、`max(x, 0)`）：
  - 第 263 步（13.15 s）仍在 round 0，`cycle_time = 13.15`，`p = 0.9922`，inset None；
  - 第 264 步（13.20 s）进入 round 1，`cycle_time = 5.33e-14`（跨轮余量被 `max(…,0)` 吸收），inset Some；
  - 第一个 `p ≥ 0.62` 的采样点是 t = 10.8 s（`p = 0.625`，`cycle_time = 10.8 ≥ 10`）；t = 10.75 时 `p = 0.6172 < 0.62`；
  - 两轮多（548 步 / 27.4 s）：跨边界 2 次，后期出现于 round 0 与 round 1；
  - 3 轮（792 步 / 39.6 s）：跨边界 3 次，复制期 600 步 / 分裂期 192 步，每轮内 q 单调不减且始终 < 1，跨轮重置；
  - 完成态：`round = 8`、`cycle_time` 归 0，`in_replication_stage()` 的 `round < MAX_ROUNDS` 为假 → `inset = None`；`stage_label()` 优先返回「分裂完成（256 个细胞）」，`emit_cell_layers` 用 `completed = true, p = 0.0`（与旧完成态一致）。

**门控结论**：姐妹染色单体拉开只由 `p ≥ 0.62` 触发（`mitosis.rs:808-817`，`tilt` 在 `p < 0.62` 保持，`mitosis.rs:898`），而 `p ≥ 0.62 ⇔ t ≥ 10.768 > 10.0`；因此拉开严格晚于故事走完（且晚于 inset 隐藏）。语义满足用户需求。

---

## 2. 规格逐项核对

| 要求 | 结果 | 证据 |
|---|---|---|
| 每轮 = 复制期 10.0 s + 分裂期 3.2 s | ✅ | `mitosis.rs:42-45`（`DIVISION_SECONDS = 3.2`, `ROUND_SECONDS = INSET_STORY_SECONDS + DIVISION_SECONDS`）, `521-528` |
| 复制期 inset Some，`q = cycle_time/10` 每轮 0→1 | ✅ | `mitosis.rs:533-535`, `1176-1181`（不再 `rem_euclid`，无跨轮累积） |
| 主画面 `p = 0.5·q` 间期→前期 | ✅ | `mitosis.rs:522-523` |
| 分裂期 inset None，`p = 0.5 + 0.5·(t−10)/3.2` | ✅ | `mitosis.rs:524-526`, `533-535` |
| 中期 0.50–0.62、后期 0.62–0.80、末期 0.80–1.0 | ✅ | 独立重算表；`stage_label` `537-553` 阈值未动 |
| `ROUND_SECONDS = 13.2`，8 轮 105.6 s | ✅ | 独立重算 + `1123-1129` + 测试通过 |
| 完成态不变；完成后 inset None | ✅ | `533-535`, `538-540`, `1127-1129`；`stage_label`「分裂完成」不变 |
| 故事恰在 p=0.5 完成；后期只在故事后 | ✅ | 独立重算；边界面测试 `1842-1849`, `1931-1948` |
| 阶段阈值/五段文案不变 | ✅ | `mitosis.rs:537-553`，与备份 `mitosis_round3.rs:459-474` 逐字一致 |
| 特写五相位边界 0.2/0.4/0.8/0.9 不变 | ✅ | `mitosis.rs:142-145`, `275-287`，未被 diff 触及 |
| 标题/说明、`REPL_PAIRS=6`、模板 `ATGCAC` 不变 | ✅ | `mitosis.rs:77-79`, `1073-1074`, `1581-1584` |
| 像素间距 / 标签测试不变 | ✅ | `2044-2109`, `2112-2198` 与备份无差异（仅经 `sim_at_inset_q` 间接取 q） |
| 死代码清理 | ✅ | `grep -rn "CYCLE_SECONDS\|REPL_VISIBLE_UNTIL\|inset_visible_time" crates/ README.md` 无匹配（exit 1）；字段/初始化/reset/累加逻辑均删除 |
| README 有丝分裂时序准确 | ✅ | `README.md:515-529`, `849-854`, `1181-1182`（每轮 13.2、复制期 10 + 分裂期 3.2、4× ≈ 26.4 s、故事每轮从头演、p=0.5 隐藏、后期门控） |
| 范围仅 mitosis.rs + README | ✅（有保留） | mitosis.rs diff 非测试部分只含时序/inset/注释及 round-4 既有改动；README 无法无基线隔离，但未发现有丝分裂相关之外的疑似本任务改动 |

---

## 3. 测试改动审计（相对 `/tmp/mitosis_round3.rs`，17?→18 个 mitosis 测试）

> 备份 `round3.rs` 共 16 个测试（不含 round-4 新增的 `replication_inset_phase_label_never_touches_molecules`）；当前 18 个 = +新门控测试、+round-4 标签测试、1 个重命名。**无删除、无弱化**。

1. **新增 `anaphase_starts_only_after_replication_story_completes`**（`mitosis.rs:1853-1989`）
   - 硬钉 `REPLICATION_SECONDS = 10.0` / `ROUND = 13.2`（独立于模块常量，防止常量被误改仍自洽）。
   - 548 步逐帧：`p ≥ 0.62` ⇒ `cycle_time ≥ 10.0` 且 `inset.is_none()`；复制期断言 `inset Some`、`q = t/10 < 1`、`p == 0.5q`（±1e-6）、标签与 `repl_phase_text(q)` 一致、`p < 0.62`；分裂期断言 `inset None`、`p ∈ [0.5,1]`；跨轮 `round` 只 +1 且 `cycle_time ≤ 0.05`。
   - 边界：`t = 9.999` 时 `p<0.5`、inset Some、`q∈(0.999,1)`、标签「X 形染色体」；13.15 s 仍在 round 0 / 13.2 s 跨轮；8×264 步逐轮核对 round/cells，总时间 105.6 s、256 细胞。
   - **非空验证（RED）**：旧实现 `mitosis_round3.rs:456` 为 `p = cycle_time / 6.4`。第一步 `t=0.05` 时旧 `p = 0.0078125`，新测试 `q = 0.005`，断言 `|p − 0.5q| < 1e-6` 实际差 `0.0053125` → 必然失败（与报告报错 `p=0.0078125 q=0.005` 一致）。旧实现在 t=10.0 前就会到后期（p 0.62 在 t=3.968 s）也会撞上 `cycle_time ≥ 10.0` 断言。故非空。
2. **`stages_appear_in_order_within_a_cycle`**（`1242-1260`）：探针换算为 t = 3.0/8.5/10.4/11.4/12.5 → 独立算出 p = 0.15/0.425/0.5625/0.71875/0.890625，均落在五段内；顺序/文案断言保留。**未弱化**。
3. **`eight_rounds_double_cells_to_256_and_stop`**（`1263-1297`）：`CYCLE_SECONDS`→`ROUND_SECONDS`，**新增**总时长 `105.6 s` 断言；其余保留。**加强**。
4. **`sim_at_inset_q`**（`1340-1343`）：改设 `cycle_time = q * INSET_STORY_SECONDS`（新故事时钟即 cycle_time），依赖它的像素间距/标签/碰撞/确定性测试内容未改、全部通过。**等价**。
5. **`inset_present_only_during_replication_stage`**（`1574-1599`，原 `inset_present_only_during_interphase`）：改名 + 6 个时刻（0.5 Some；8.0 Some；10.0/10.4/12.5/13.0 None）；标题/说明/非空场景断言保留。**加强**（新增 t=10.0 精确边界与 t=13.0）。
6. **`replication_inset_story_runs_on_its_own_clock`**（`1760-1788`）：五个探针改为 `sim.cycle_time = 1.0/3.0/6.0/8.4/9.6`（q=0.1/0.3/0.6/0.84/0.96，五段不变）；尾部由「10 s 后循环回 q=0」改为「t=10.0 inset None；下一轮与全新实例 q=0 相同」。**等价/加强**。
7. **`replication_inset_story_clock_advances_only_while_the_inset_is_visible`**（`1791-1850`）：改为 3 轮步进：复制期 inset 在场且标签匹配 `repl_phase_text(q)`、轮内 q 单调不减且 <1；分裂期 inset None；跨轮 q 重置；断言跨 ≥2 轮、复制/分裂步数 >0；边界 `10−1e−6` 与 `10.0`。旧版验证的「可见时间累计/rem_euclid 循环」在新设计中由「cycle_time 即故事时钟」对应断言取代，**无弱化**。
8. **`mitosis_pace_is_slowed_down`**（`1992-2011`）：断言 `INSET_STORY_SECONDS=10.0`、`DIVISION_SECONDS=3.2`、`ROUND_SECONDS=13.2` 及求和关系；首步映射 `p = 0.5·0.05/10`；一整轮后 `round == 1`。**加强**。
9. **`reset_restores_one_cell_and_simulation_is_deterministic`**（`2221-2241`）：`2.0 * CYCLE_SECONDS` → `2.0 * ROUND_SECONDS`，其余断言不变。**等价**。
10. **完全未改的测试**（与备份一致）：`initial_state_is_one_cell_in_interphase`、`grid_geometry_alternates_splits_and_stays_in_field`、`replication_inset_pairs_bases_progressively`、`replication_inset_helix_draws_one_duplex_with_two_separate_strands`、`replication_inset_daughters_never_coincide`、`replication_inset_hydrogen_bonds_stay_inside_one_duplex`、`replication_inset_letters_of_a_base_pair_are_separated_on_screen`、`replication_inset_phase_label_clears_the_waiting_row`、`replication_inset_phase_label_never_touches_molecules`、`replication_inset_is_deterministic`。

---

## 4. 实际命令输出（本次复审运行）

```
$ cargo fmt --all -- --check
fmt exit=0（无输出）

$ cargo clippy -p sci-sims --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.22s
clippy exit=0

$ cargo test -p sci-sims biology
running 48 tests
...（含 mitosis 全部 18 项：anaphase_starts_only_after_replication_story_completes ... ok、
     inset_present_only_during_replication_stage ... ok、mitosis_pace_is_slowed_down ... ok 等）
test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 262 filtered out; finished in 0.02s
test exit=0
```

未复跑 `cargo test --workspace`（报告称 415 全绿；本任务只涉 mitosis.rs / README，biology 全绿已覆盖受影响面）。

---

## 5. Findings（按严重度）

### High / Medium
无。

### Low / Nits（不阻塞）

1. **陈旧注释/文案（仅文字，不影响行为）**
   - `mitosis.rs:66`：`// ---- 间期特写小窗：DNA 半保留复制 ----`——小窗现在覆盖复制期（间期+前期）。
   - `mitosis.rs:141`：`/// 特写循环里五个阶段的分界（q 进度）。`——故事每轮只走一遍，不再循环。
   - `mitosis.rs:1620`：测试注释「循环末端：缩成 X 形染色体剪影」——README 已改成「故事末端」，代码遗留。
   - `mitosis.rs:2131`：`.expect("interphase inset")`——建议 `replication-stage inset`。
   - 报告说注释「常量/特写/step/output」已同步，但漏了上述几处；建议顺手清理。
2. **8 轮完成后 `inset == None` 无测试覆盖**（`mitosis.rs:533-535` 的 `round < MAX_ROUNDS` 分支）
   - 需求含「completion state unchanged (inset None after completion)」，实现正确（独立推演 + `in_replication_stage` 明确判 round），但现有测试没有在完成态断言 `output().inset.is_none()`。可在 `eight_rounds_double_cells_to_256_and_stop` 完成断言后补一行，或在 `anaphase_starts…` 第 4 段末尾补一行。
3. **README `README.md:515`**：「4× 约 26 秒看完 8 轮」；105.6/4 = 26.4 s。「约 26 秒」属口语近似，可写「约 26.4 秒」或「约 26 秒半」以免细究（报告本身给的是 26.4）。
4. **`replication_inset_story_runs_on_its_own_clock` 的尾断言略脆**（`mitosis.rs:1779-1787`）：`run(&mut next, ROUND_SECONDS)` 后 `cycle_time ≈ 5.3e-14`，`q ≈ 5.3e-15`；与全新实例 `q = 0` 的 `InsetScene` 相等依赖 f32 舍入把 5e-15 吸收为同一值。当前确定性地通过，但若未来步长/累积方式改动可能变噪；建议改为 `assert!((next.cycle_time).abs() < 1e-9)` + 或把 `q` 量化。属健壮性建议。
5. **报告与台账小出入**：`task-report.md:11` 称「未改 `progress.md`」，但 `progress.md:15` 已有本轮 `Task: implemented …` 记录（可能由协调者写入）。仅流程记录，无代码影响。
6. **README 测试计数**：`README.md:1165` 仍写 405，实测报告为 415；报告已说明为先前遗留且本任务按要求未改。预存在项，不计入本任务。

### 说明 / 复审局限

- science/ 非 git 仓库，无任务前完整快照；`/tmp/mitosis_round3.rs` 早于 round-4 标签修复（含 `REPL_DUP2_SHIFT = -14.0` 等旧值），因此「非测试 diff」中包含 round-4 既有改动；本任务相关 diff 已逐段核对为：常量/`phase_progress`/`in_replication_stage`/`step`/`output`/注释 + 测试更新，与报告一致。
- README 有并发任务改动，无法无基线逐行归因；有丝分裂相关行（第 515-529、849-854、1181-1182 行）措辞与时序均准确。
- 代码中不再引用 `CYCLE_SECONDS` / `REPL_VISIBLE_UNTIL` / `inset_visible_time`；`in_replication_stage()` 在复制期、分裂期、完成态三种状态的行为均正确。
