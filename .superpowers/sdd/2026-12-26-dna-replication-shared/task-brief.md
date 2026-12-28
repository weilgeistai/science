### Task: 把「DNA 复制」特写抽成共享模块 + DNA 碱基配对模拟加「播放复制过程」按钮

**用户需求（2026-12-27）：** 「DNA Base Pairing 里面加一个按钮，按了之后可以模拟 dna 复制过程（即有丝分裂里面的小窗口）」

**Files:**
- Create: `crates/sci-sims/src/biology/replication.rs`（共享的复制特写几何 + 故事时钟）
- Modify: `crates/sci-sims/src/biology/mitosis.rs`（改为调用共享模块；**它自己的行为与测试期望一律不变**）
- Modify: `crates/sci-sims/src/biology/basepair.rs`（新增按钮 + 接线特写）
- Modify: `crates/sci-sims/src/biology/mod.rs`（若需要登记新模块）
- Modify: `README.md`（碱基配对模拟的运行说明 + 覆盖清单 + 测试计数实测）
- 不动：其它模拟、`.superpowers/` 台账

**门槛：** 本任务必须等有丝分裂 fix round 2 落地并复审通过后再开工（`mitosis.rs` 同文件不得并发写）。

**共享模块的接口（钉死）：**
```rust
// crates/sci-sims/src/biology/replication.rs
pub(crate) const REPLICATION_STORY_SECONDS: f64 = 10.0; // 一轮五段故事 10 秒（可见时间计）
pub(crate) const REPLICATION_PAIRS: usize = 6;            // 碱基对数（12→6，见有丝分裂 fix round 2）
pub(crate) const REPLICATION_DEFAULT_SEQ: &str = "ATGCAT";  // 缺省序列

/// 复制特写场景。visible_time = 已累积的**可见**时间（秒，见下）；sequence = 碱基序列（长度 ≥ 12）。
pub(crate) fn build_replication_inset(visible_time: f64, sequence: &str) -> InsetScene;

/// 碱基对序列（按 REPLICATION_PAIRS 取 sequence 的前 12 个字符，超长截断、不足则循环补齐）。
pub(crate) fn replication_sequence(sequence: &str) -> String;
```
- 共享模块内含从 `mitosis.rs` 搬来的全部几何与相位逻辑：五段相位
  （双螺旋 / 解旋摊平 / 游离碱基逐个配对 / 一条变两条 / X 形染色体）、
  氢键只在同一子分子内配对（A–T 2 条、C–G 3 条）、6 对版本、字号与取景常量、
  标题与说明文案（沿用有丝分裂那两句，逐字不变）。
- **故事时钟语义（与有丝分裂 fix round 2 一致）**：相位 `q = (visible_time / REPLICATION_STORY_SECONDS).rem_euclid(1.0)`；
  `visible_time` **只在特写可见时累积**（隐藏时冻结）→ 可见段连续、不从头开始。

**有丝分裂侧改造：**
- `mitosis.rs` 删掉自己的 `repl_*` / `emit_replication_inset` 实现，改为调用共享模块；
- **它自己的相位边界、标题/说明、可见窗口（p<0.35）、`INSET_STORY_SECONDS`、减速后的
  `CYCLE_SECONDS 6.4`、以及既有测试的期望值全部保持不变**（共享模块的常量要与它现在的值一致）；
- 既有 mitosis 测试必须**逐字不改**地继续通过（允许把断言指向共享模块的常量，但断言数值不变）。

**碱基配对侧（basepair）改造：**
- 新增一个动作按钮：id `play_replication`、label 「播放复制过程 (replication)」、
  description 「播放 DNA 复制（半保留复制）的过程：双螺旋解开 → 碱基逐个配对 → 一条变两条 → 染色体」；
- 按下 → **开始播放**（并把按钮切换为「停止复制」；再次按下停止）——toggle 语义，与其它模拟的
  一次性动作按钮区分开（说明文案里写明「再点一次停止」）；
- 播放期间：右上角出现**特写小窗**，内容 = 共享模块的复制故事；
  主场景**继续**自己的碱基配对动画（可以对照：特写里是「一条变两条」的完整故事，主场景是单个碱基怎么配对）；
- 特写里的序列 = basepair 当前序列的前 6 对（`replication_sequence`），即「这一段 DNA 正在复制」；
- 停止后特写消失，状态清零（下次播放从头开始）；
- basepair 的 METADATA 的 hint 里补一句说明这个按钮。

**测试（钉死）：**
- 共享模块（`replication.rs` 内）：
  - `replication_sequence_takes_first_six_pairs_and_pads`（取前 12 字符、循环补齐）
  - `replication_inset_has_stable_bounds_across_phases`（各相位包围盒不变）
  - `replication_story_phase_advances_with_visible_time`（q 随 visible_time 单调推进，5→10 秒处回绕）
- basepair：
  - `play_replication_toggles_the_inset_on_and_off`（按一次 → inset 为 Some；再按 → None；按钮 label 切换）
  - `replication_inset_uses_the_current_dna_sequence`（特写里的碱基数与 basepair 当前序列前 6 对一致）
  - `basepair_main_animation_still_runs_while_replication_plays`（播放期间主场景仍在推进）
- mitosis：
  - 既有测试**逐字不改**通过；补一个测试断言它与共享模块用的是同一套常量（防止两边漂移）。

**验证：**
```bash
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings \
  && cargo test -p sci-sims biology && cargo test --workspace
```
全绿；README 计数 = 实测。

**注意：** 本仓库无 git；不得改 `crates/sci-sims/src/biology/basepair.rs` 之外的任何模拟；
basepair 自己的 13 个既有测试断言不得改动。
