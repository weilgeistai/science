# Task 6 review findings — catalog 登记 + home.rs 物理分组测试

## Verdict: APPROVED

Spec ✅（descriptor / catalog 位置 / 钉死测试 / home.rs 分组断言全部与 brief 一致）。Quality: Approved.
0 Critical / 0 Important / 0 new Minor。2 条 Info（均为 pre-existing 观察而非本任务缺陷，不阻塞）。

## Findings

### Info-1 — chemistry 组内条目数未钉死（pre-existing，非本任务缺陷）
`crates/sci-app/src/home.rs:287-292` — `chemistry.len() == 2` 与每组 `[0]` 的 id 有断言，但 `溶液` / `化学反应` 组的条目数没有 `len()` 断言：向既有化学组追加一个新 sim 测试不会红（新建分支才会红）。该段为 Task 6 之前的既有写法，本任务未触碰；且 chemistry 正被分子化任务并发改动（见 Concurrency），此刻钉死只会制造假红。留给 Task 8 / 后续任务决定是否补。

### Info-2 — physics 流体组条目数未钉死（brief 钉死范围如此）
`crates/sci-app/src/home.rs:276-277` — `physics[2]` 只断言组名与 `[0]` = wind_tunnel，无 `len()`。brief Step 1 钉死的正是这 4 行断言（len 4 / [3].0 / [3].1.len / [3].1[0].id），实现逐字照做；热学(2)、电学(ids)、声学(1) 各组均已钉死，只流体组沿用旧断言。brief 级选择，非实现者引入。

## Deviations ruling（3/3 采纳）

1. **钉死测试 rustfmt 展开** — Accept。`crates/sci-sims/src/acoustics/mod.rs:1418-1421` 的 `let index = catalog.iter().position(...).expect(...)` 按方法链展开为 4 行；token 逐字一致，与 `reaction/mod.rs:1969-1974`（co2_balloon）及 fire 的 catalog 测试排版相同；单行超 fmt 宽度，不展开 `cargo fmt --check` 会挂。
2. **`use crate::SimDescriptor;`（acoustics/mod.rs:15）** — Accept。`SimDescriptor` 定义在 sci-sims 根 lib.rs，不引入无法编译；`use crate::SimDescriptor;` 是全部 10 个 sim 模块（flow/biology/circuits/earth/fire/geometry/mixtures/reaction/acoustics…）的统一先例。
3. **模块文档末句更新（acoustics/mod.rs:11）** — Accept。原句「descriptor() 和 catalog 测试属于 Task 6」（将来时）被本任务证伪，改为「由 Task 6 完成」；属本任务修改的直接后果，surgical。

## Checked items（全部通过）

- **descriptor()**（acoustics/mod.rs:33-39）：`pub fn`，字段 `metadata: METADATA, factory: || Box::new(PianoWaveSim::new())` 与 brief 逐字一致；doc comment「Catalog entry for the piano & sound waves simulation.」与 fire/flow/space 同款先例。
- **可见性**：`METADATA` 为 `pub(crate) const`（mod.rs:21），descriptor() 同模块可直接引用，无可见性改动/hack。`SimMetadata` derive `Debug, Clone, Copy, PartialEq, Eq`（sci-core/src/output.rs:9-10），`assert_eq!(sim.metadata(), catalog[index].metadata)` 成立；`PianoWaveSim::metadata()` 返回 `METADATA`（mod.rs:760-762），factory 断言是真校验。`PianoWaveSim::new()` 存在（mod.rs:488）。
- **catalog 顺序**（sci-sims/src/lib.rs:52-54）：`flow::descriptor()` → `acoustics::descriptor()` → `space::descriptor()`，与 brief 钉死一致；catalog 其余 14 项未动。
- **钉死测试**（acoustics/mod.rs:1415-1427）：5 条断言与 brief Step 1 逐字一致（除偏离 1 的换行）。
- **home.rs**：注释（:263）改「热学, 电学, 流体 and 声学」✅；`physics.len()==4`（:265）、`physics[3]` = 声学 (Acoustics)/1 项/sound_waves（:278-280）与 brief 钉死 4 行逐字一致；physics[0..2]（热学 water+fire_drill / 电学 circuits+series_parallel+transformer / 流体 wind_tunnel）、math、earth、space、`subjects_present` 序、`section_heading` 断言全部原样未动且与盘上 catalog 事实相符。biology 4 组照旧。
- **绑定证据**：report 的 RED（catalog 测试 panic "sound_waves in catalog"、home left 3 / right 4）即突变级证据，两条新断言都真实绑定，无需对保护树做突变。
- **Scope**：仅 3 个文件。mtime 显示 reaction/mod.rs、reaction/molecules.rs、README.md 改于 20:03–20:10（分子化任务窗口），Task 6 三文件 20:16–20:19；co2 钉死（reaction/mod.rs:32,1969-1974）完好。
- **并发**：分子 Task 7 期间未遇 transient 编译态失败，未重试（一次通过）。

## Measured（本机实测 2026-12-26）

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | 通过（退出码 0） |
| `cargo clippy --workspace --all-targets -- -D warnings` | 通过，0 warning |
| `cargo test -p sci-sims acoustics` | **25 passed**, 0 failed（204 filtered） |
| `cargo test -p sci-app home` | **3 passed**, 0 failed（31 filtered） |
| `cargo test --workspace` | **301 passed, 0 failed**（sci-app 34 + sci-core 15 + sci-sims 229 + sci-viz 23） |

301 / sci-sims 229 与 report 及台账一致（Task 5 后 300/228，本任务 +1 catalog 测试）；brief 旧估 269 为分子化落地前数字，以实测为准 — Task 8 README 填 301。
