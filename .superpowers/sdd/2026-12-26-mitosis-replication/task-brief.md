### Task: 有丝分裂间期 DNA 复制精细化——特写小窗（用户 2026-12-26 批准）

**Files:**
- Modify: `crates/sci-sims/src/biology/mitosis.rs`（inset 接线 + 复制循环场景 + 测试）
- Modify: `crates/sci-sims/src/biology/basepair.rs`（如需抽 `pub(crate)` 几何 helper；**不得改变 basepair 自身外观与既有测试**）
- Modify: `README.md`（有丝分裂运行说明段落 + 覆盖清单 + 测试计数实测）
- 不动：sci-app、其它模拟、`.superpowers/` 台账

**需求（钉死）：**
1. `MitosisSim::output()` 增加 `inset`：
   - **间期**（`phase_progress() < 0.18`）：`Some`，循环播放**半保留复制**，相位
     `q = (p / 0.18)` 映射循环内进度（每轮间期恰好整循环一遍，循环内四段）：
     - q ∈ [0, 0.2)：**双螺旋**静置自转——几何照搬 basepair：`HELIX_RADIUS 5.2`、
       `TWIST TAU/5`、12 对碱基、骨架球 r 0.42、碱基球带字母；
     - q ∈ [0.2, 0.4)：**解开摊平成梯子**——上下骨架行 + 碱基球居中 + 氢键线（A–T 2 条、C–G 3 条）；
     - q ∈ [0.4, 0.8)：**游离碱基逐个配对**——碱基从等待行飞向自己槽位（按序），就位后氢键生成；
     - q ∈ [0.8, 0.9)：**两条新链分开**（`OLD_SLIDE 3.4` 语义：老链左右各带一条新链）；
     - q ∈ [0.9, 1.0)：盘回两个双螺旋并缩短成 **X 形染色体剪影**，衔接主画面的前期形变。
   - **非间期阶段**：`inset = None`（主画面已表达当期阶段）。
   - 特写标题钉死：「DNA 半保留复制 (semi-conservative replication)」；说明钉死：
     「老链做模板，A 配 T、C 配 G，一条变两条」。
2. 复用方式：优先把 basepair 的螺旋/梯子/碱基球/氢键绘制逻辑抽成 `pub(crate)` helper 供 mitosis
   调用（basepair 自身传原参数，外观零变化、既有测试全绿不改）；若抽取侵入性太大，可在
   mitosis.rs 内以相同常量本地实现——二选一，报告里记录理由。碱基颜色映射照抄 basepair。
3. 不做：错误碱基被弹开桥段（那是 basepair 的教学点）、非间期阶段的特写静帧、主画面逻辑改动。

**测试（钉死）：**
- `mitosis.rs`：
  - `inset_present_only_during_interphase`：p=0.05 → `inset.is_some()` 且场景含梯子/螺旋几何球；
    p=0.5 → `inset.is_none()`。
  - `replication_inset_pairs_bases_progressively`：q=0.3 时氢键线数为 0 段（摊平未配对）；
    q=0.7 时已有部分氢键线（>0 且少于满配 12 对的氢键总数 30 条 = 2×6+3×6 之类，按 12 对固定序列
    的实际 A/T/C/G 组成推）；q=1.0 端 X 剪影存在（多边形）。
  - `replication_inset_is_deterministic`：同相位两次构建 output 相等。
- `basepair.rs`：既有测试全部原样通过（helper 抽取后外观不变——若有按绘制细节断言的测试，
  期望值不得改动）。
- README：有丝分裂段落补「间期特写小窗：半保留复制（解旋→配对→两条）」；覆盖清单 + 实测计数。

**Step 1（TDD）**：先写 3 个新测试 RED → 实现到 GREEN。
**Step 2（验证）**：`cargo fmt --all -- --check && cargo clippy --workspace --all-targets
-- -D warnings && cargo test -p sci-sims biology && cargo test --workspace` 全绿；README 计数=实测。
**并发提示**：金属 T2 实现者正在改 `crates/sci-sims/src/metals/`——文件不相交；cargo 锁竞争正常，
非你文件的瞬时失败等 60 s 重试一次。
