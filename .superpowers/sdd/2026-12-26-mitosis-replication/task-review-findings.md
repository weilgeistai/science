# 评审 findings — 有丝分裂间期 DNA 复制特写小窗（mitosis replication inset）

日期：2026-12-27　评审者：独立评审 agent　范围：`crates/sci-sims/src/biology/mitosis.rs`、
`crates/sci-sims/src/biology/basepair.rs`、`README.md`（工作区非 git 仓库，按磁盘文件评审）

## 0. 总评

**规格符合性：✅ 通过**（钉死项全部落地并逐条复核；标题/说明逐字节一致；只在间期出现；
五阶段分界 0.2/0.4/0.8/0.9 与简报一致；12 对、锚点球、basepair 零外观变化 + 13 个既有测试全绿）
**质量：⚠️ 有条件通过**——几何逻辑正确、测试诚实，但小窗有两个可见的视觉缺陷
（F1 碱基字母重叠、F2 氢键连错对象）和一个节奏问题（F3 五段故事只演 0.58 s）。
F1/F2 建议在合入前修；F3 是简报自身映射造成的，需协调者拍板。

实现质量其余部分：helper 抽取干净（无行为变化）、basepair 未被侵入、README 写实（含测试计数）、
`emit_replication_inset` 是纯函数、动画相位划分清楚。**没有发现越界改动、没有发现伪造测试。**

## 1. 规格逐条核对（钉死项）

| 钉死项 | 结果 | 证据 |
| --- | --- | --- |
| 只在间期 `phase_progress() < 0.18` 出现 | ✅ | mitosis.rs:66 `REPL_PHASE_LIMIT = 0.18`；mitosis.rs:997-1001 `inset = if phase < REPL_PHASE_LIMIT { Some(...) } else { None }`；`q = phase / 0.18` |
| 非间期 `inset = None` | ✅ | mitosis.rs:1000-1001；测试 mitosis.rs:1180-1183 覆盖 p=0.5 与 p=0.9 |
| 标题逐字节「DNA 半保留复制 (semi-conservative replication)」 | ✅ | mitosis.rs:895；测试 mitosis.rs:1172-1175 精确 `assert_eq!` |
| 说明逐字节「老链做模板，A 配 T、C 配 G，一条变两条」 | ✅ | mitosis.rs:896；测试 mitosis.rs:1176 |
| 五阶段 q 分界 [0,0.2)/[0.2,0.4)/[0.4,0.8)/[0.8,0.9)/[0.9,1.0) | ✅ | mitosis.rs:90-93 常量；分支判定在 `repl_point`(178,190)、`repl_pairing`(205,215)、氢键绘制(790,806)、等待行(828) |
| 12 对碱基、序列固定 | ✅ | `REPL_PAIRS = 12`；`REPL_TEMPLATE = ATGCATGCATGC`（mitosis.rs:68-71） |
| A–T 2 条 / C–G 3 条氢键 | ✅ | 复用 `basepair::bond_count`（mitosis.rs:801,821） |
| 复用 basepair 的 helper、外观零变化 | ✅ | basepair.rs:204-281 新增 `base_color/bond_count/complement_letter/push_base/draw_hydrogen_bonds`；常量仅加 `pub(crate)`，数值未动；basepair 13 个既有测试断言全部未改且全绿 |
| 取景锚点球 | ✅ | mitosis.rs:737-745：4 个 `radius 0.01 / alpha 0` 透明球，与 `crates/sci-sims/src/reaction/molecules.rs:446-455` 的做法完全一致；sci-viz 的 `Camera3D::framing_scene`（crates/sci-viz/src/camera.rs:61-118）用它们定框，所以各阶段取景稳定 |
| README 段落 + 小知识 + 覆盖清单 + 计数 | ✅ | README.md:454-462（运行说明）、README.md:764-766（小知识）、README.md:1005（覆盖清单）、README.md:993（计数 341） |
| 只动 3 个文件 | ✅ | 磁盘上仅 mitosis.rs / basepair.rs / README.md 有本任务痕迹（.superpowers 台账除外） |

## 2. Findings（按严重度）

### F1 [高] 双螺旋段与 X 形段：同一个位置画出两个不同字母的碱基球，文字完全重叠

- 位置：`crates/sci-sims/src/biology/mitosis.rs:122-134`（`repl_helix` 只吃 `top`）、
  `:137-155`（`repl_x_target` 完全不看链号 `s`）、`:158-199`（`repl_point` 只用 `s/2` 与 `s%2`）
- 现象：链 0（老链 T）与链 2（老链 O）在所有阶段坐标**完全相同**（两者都是偶数链 → `top=true`，
  `repl_helix` 与 `repl_row_z` 的差别被 `q<0.2` 的分支屏蔽）；链 1 与链 3 同理。
- 实测（把 `repl_*` 函数逐行搬到独立程序复算，见"§5 复算方法"）：
  - `q ∈ [0, 0.2]`：24 个碱基球落在 **12 个不同位置**；24 个字母标签里有 **12 个位置被两个不同字母
    精确覆盖**（例如第 0 位 "A" 压着 "T"，第 2 位 "G" 压着 "C"）。也就是"双螺旋静置自转"这一段
    每个碱基位都糊着两个彩色球 + 两个字母。
  - `q ≥ 0.9`（X 形段）：48 个碱基球 → **36 个不同位置**，同样有 **12 个重叠字母位**
    （`repl_x_target` 只按 `d = s/2` 分组，链 0/1 落到同一条对角线、链 2/3 落到另一条）。
- 影响：这是小窗第一段（占循环 20%）和最后一段（占 10%），也是简报明确点名的两段
  （"双螺旋…碱基球带字母"、"X 形染色体剪影"）。当前渲染下这两段的碱基字母不可读。
- 修法建议（最小改动）：给 `repl_helix` / `repl_x_target` 一个真正的链内偏移（例如两条姐妹链在
  半径方向上错开 ±0.35 Å、字母沿链方向错开半格），让 4 条链各占各的位置，而不是靠 `s%2` 复用。

### F2 [中] 前两段的氢键连的是"两个不同子分子的老链"，而且在双螺旋段长度为 0（退化线）

- 位置：`crates/sci-sims/src/biology/mitosis.rs:790-803`
- 现状：`q < 0.4` 时氢键画在 `REPL_STRAND_T`（子分子 1 的老链）与 `REPL_STRAND_O`（子分子 2 的老链）之间。
  这两条链**分属两个子分子**、在展平后相距 16.4 Å（`REPL_DUP2_SHIFT`），所以：
- `q ≤ 0.2`：两个端点坐标完全相同 → `draw_hydrogen_bonds` 退化，画出 1.56 长的竖直小短线，
    埋在半径 0.95 的碱基球里面（实测键长 0.00）；
  - `q ∈ (0.2, 0.3)`：键长被拉长到最多约 **7.2 Å**，横穿整个小窗（实测 q=0.25 时 2.56 Å）；
- 真正代表"碱基对"的氢键（老链↔新链、同一个子分子内）只在 `q ≥ 0.4` 才出现，且键长稳定 2.64 Å
  （实测 q=0.5→0.9 全部 2.64）——这部分是对的。
- 影响：简报说的"解旋时原来的氢键一根根断开"在当前实现里既连错了对象、又在双螺旋段看不见，
  孩子看到的是一堆无意义的短划线/长划线。
- 修法建议：双螺旋段的两条老链应当画成**同一个梯子的上下两行**（即老链 T 在上、老链 O 在下、
  中间画 30 条氢键），解旋时再让它们分开；或者干脆把老链 O 放到子分子 1 那一侧的行位上。

### F3 [中·节奏] 五段故事整个只演 0.576 s，X 形剪影只有约 3.5 帧

- 简报钉死 `q = p / 0.18`，而 `CYCLE_SECONDS = 3.2`（mitosis.rs:42），于是小窗整轮 = 0.18×3.2 = **0.576 s**；
  五段各约 0.115 s，X 形段只有 0.058 s（60 fps 下约 3.5 帧；最慢 0.25× 倍速下也只有约 14 帧）。
- 另外主画面的「间期」标签范围是 `p < 0.35`（mitosis.rs:343），特写却只活到 `p = 0.18`，
  于是主画面还写着"间期"的时候小窗已经没了。
- 说明：**这是简报自身映射带来的，不是实现偏差**（实现严格照做）。但从"给孩子看"的角度，
  一遍半保留复制只有 0.58 s 基本读不懂。建议协调者考虑：把小窗窗口放宽到主画面间期结束
  （p<0.35）、或让 q 用一条更慢的独立时钟推进。列为中等问题，交由协调者拍板。

### F4 [低] `replication_inset_is_deterministic` 近乎空测

- 位置：`crates/sci-sims/src/biology/mitosis.rs:1234-1246`
- 它比较的是"两次用同样方式构造出的同状态 sim"，而小窗本身完全没有随机源/时间源
  （`emit_replication_inset` 只依赖 `q`）；`assert_eq!(sim.output(), sim.output())` 更是在比较同一个对象
  的两次调用，必然相等。它无法捕获任何现实回归（`reset_restores_one_cell_and_simulation_is_deterministic`
  已经覆盖了整体确定性）。
- 另外两个新测试是**有效**的：inset 缺失时 `expect("inset")` 直接 panic；配对不推进时 `partial > 0`
  失败；未配满时 `partial < full` 失败；X 形用"过中心的线段数 ≥ 4"+"四个对角都有尖端球"双重断言，
  几何上足以约束形状。**测试完整性结论：除 F4 这一条偏弱外，其余均达标。**

### F5 [低] X 形是 Line 段而不是 Polygon；姐妹染色单体不可分辨

- 简报的括号写的是"（多边形）"，实现用 `Line` 段拼出 X（mitosis.rs:754-762 附近的骨架连线）。
  形状上确实读得出 X（见 §3），但严格说不是多边形图元——可以接受，属措辞差异。
- `repl_x_target(d, i)` 不含链号 → 每个子分子的"老链 + 新链"两条链骨架完全重合，
  只有碱基球沿 y 偏了 ±0.3 Å。"一条老链带一条新链"这件事在 X 形段看不出来（也和 F1 同一根因）。

### F6 [低·文档] README 的测试计数已被并行 agent 冲掉

- README.md:993 写「341 个测试」，实测现在是 35(sci-app) + 15(sci-core) + 273(sci-sims) + 23(sci-viz) = **346**。
  实现者写 341 时是准的（sci-sims 265→268，正好 +3），差额来自并行的 acoustics agent 新增的 5 个测试。
  谁最后落盘谁需要再同步一次这一行。
- README.md:1005 的覆盖清单描述与实测一致（"满配 2×(2×6+3×6)=60 条"、"X 形四臂在中心交叉且四个尖端落在四个对角"、
  "解旋摊平后氢键为 0"）✓

### F7 [nit] 相位文字标签可能压住等待行

- 阶段标签放在 `z = REPL_ANCHOR_Z_MIN + 1.2 = -26.8`（mitosis.rs:888），而游离碱基等待行在 `z = -25`
  （REPL_POOL_Z），两者只差 1.8 Å，小窗里可能与半透明等待球叠在一起。属小瑕疵。

## 3. 偏差裁定（1–4）

| # | 实现者的偏差 | 裁定 | 理由 |
| --- | --- | --- | --- |
| 1 | 满配 **60** 条氢键而非 30（画了两个子分子） | **接受，且更符合简报意图** | 简报正文要求"一条变两条"，画出两个 12 对子分子则满配必然是 60；实现同时断言 `full == 60` 与 `full/2 == 30`，两种读法都成立 |
| 2 | 摊平段 **0** 条氢键线 | **接受（按钉死测试实现）** | 简报自身的测试钉死"q=0.3 氢键线为 0"，与散文描述冲突时以测试为准；README 也如实写了"（这一段没有氢键线）"。**但**实现方式有缺陷：见 F2（断开的氢键连的是不同子分子、长度 0～7.2 Å） |
| 3 | X 剪影在 **q=0.999** 验证 | **接受** | inset 只在 p<0.18 存在 ⇒ q<1，q=1.0 不可达；实测 q=0.999 时插值系数 ease(0.99)=0.9997，X 已完全成形（4 条臂过原点、4 个尖端落在四对角） |
| 4 | 等待行只显示接下来 3 个游离碱基 | **接受** | 简报未钉死数量；小窗小，全画会糊。代价是"原料池"概念偏弱 |

## 4. 化学/几何复核（实测数字）

- 序列 `ATGCATGCATGC`：A=3、T=3、G=3、C=3 → 模板上 3 个 A 配 3 个 T（6 个 A–T 对 × 2 键 = 12）、
  3 个 G 配 3 个 C（6 个 C–G 对 × 3 键 = 18），**每条双链 12+18 = 30 条氢键**；
  两个子分子 → 60。测试 mitosis.rs:1197-1198 断言 `full == 60` ✓ 与化学一致。
- 氢键计数复算（独立复现 `repl_pairing` + 绘制逻辑）：
  q=0.00/0.05/0.10/0.15/0.199 → 30（键长 0，退化）；q=0.25 → 30（键长 2.56）；
  q=0.30/0.35/0.40 → 0；q=0.50 → 14；q=0.60 → 28；q=0.70 → 44；q=0.75 → 51；q=0.79 → 57；
  q=0.80/0.85/0.90 → 60（键长 2.64）；q=0.95 → 60（键长 1.35，向 X 收拢）；q=0.999/1.0 → 0（淡出）。
  → 简报钉死的「30 → 0 → 部分 → 60」序列成立 ✓
- 碱基球数量：q<0.4 恒 24；配对中 30 → 36 → 42 → 45 → 47；q≥0.8 恒 48（24 老 + 24 新）✓
- X 形（q=0.999）：4 条臂的骨架折线穿过原点，尖端球在 (±9, 0, ±9)（hypot 12.73 > 10.5），
  四个对角各命中一次 ✓ —— **读得出"两条姐妹染色单体在着丝点交叉"的 X 形染色体剪影**（F5 指出两条链本身重合）。

## 5. 复算方法（可复现）

- 编译/测试（本机）：
  `cargo clippy --workspace --all-targets -- -D warnings` → Finished，0 warning ✓
  `cargo test -p sci-sims biology` → 38 passed / 0 failed ✓（含 basepair 13 个既有测试）
  `cargo test --workspace` → sci-app 35 + sci-core 15 + sci-sims 273 + sci-viz 23 = **346 passed, 0 failed**
    （中途一次 acoustics 3 个失败，是并行 agent 的在途改动，稍后重跑已全绿）
  `rustfmt --check --edition 2024` 于本次改动的两个文件 → OK。
  ⚠️ `cargo fmt --all -- --check` 目前**失败**，diff 全在 `crates/sci-sims/src/acoustics/mod.rs`（并行 agent 的文件），
    与本任务无关；本任务的两个文件本身格式干净。
- 几何复算：把 mitosis.rs 的 `repl_slot_x/repl_letter/repl_row_z/repl_helix/repl_x_target/repl_point/repl_pairing`
  与氢键绘制逻辑逐行抄进 `/tmp/replcheck.rs`（独立 mini-Vec3，`rustc` 直编），打印每个 q 的
  碱基球/不同坐标数/重叠标签数/氢键数/键长，得到 §2 F1、F2 与 §4 的全部数字。
  （该文件在 /tmp，不在仓库内。）

## 6. 主画面与既有行为

- `emit_cell_layers` / `emit_chromosomes` / `stage_label` / `chart` / `readouts` 均未改动；
  `output()` 只新增了一个 `inset` 字段的计算（`phase_progress()` 是纯函数）。
- mitosis 既有 5 个测试断言未改且全绿（initial_state / stages_appear_in_order / eight_rounds /
  grid_geometry / reset_restores_one_cell）。
- basepair.rs 的改动逐条核对：`push_base` 由方法提升为 `pub(crate) fn`，参数 `Base` → `&'static str`，
  内部仍用 `BASE_RADIUS` 与 `COLOR_LETTER`，颜色由调用点显式传入 `Base::color()`——与原实现等价；
  `draw_hydrogen_bonds` 函数体逐字未动；`base_color/bond_count/complement_letter` 内部直接调
  `Base::color()/hydrogen_bonds()/complement()`，只有一份真值 ✓。**未发现外观变化。**

## 7. 建议（按优先级）

1. **修 F1**：让 4 条链在双螺旋段与 X 形段各占各的位置（给 `repl_helix`/`repl_x_target` 加链内偏移），
   否则两段的碱基字母是叠字。
2. **修 F2**：双螺旋/解旋段的氢键应画在同一个梯子的上下两行之间（老链 T ↔ 老链 O），
   而不是跨子分子；顺带把双螺旋段那 30 条退化短线去掉。
3. **F3 请协调者拍板**：是否把小窗窗口从 `p<0.18` 放宽到主画面间期结束（`p<0.35`），
   或改用更慢的独立时钟推进 q，让五段故事读得懂。
4. **F6**：谁最后落盘谁把 README.md:993 的计数改成实测值（当前 346）。
5. F4/F5/F7 可选。
