### Task 8 修复波 1/1（复审 Important-1 + Minor-1/2；用户批准的「像真琴键回弹」为准）

**Files:** `crates/sci-sims/src/acoustics/mod.rs`（公式 + 断言 + 文档）、`README.md`（仅当覆盖清单措辞需跟随机动）
**不动：** 其它文件、既有测试的断言值（除下面明确指出的）、progress.md 台账（由协调者写）

**Fix 1（Important-1，回弹不可见）——换成连续回弹公式：**
现状 `spring(r) = 1 + 0.4·(1−r)·sin(π·r)`、`top = 24.0 − 1.5·(1 − spring(r))` ⇒ `spring(0)=1`
⇒ 键在松开那一帧从 22.5 直接跳到 24.0，22.5–24.0 之间从未出现（回弹不可见）。
**改为**（复审员给出，钉死）：
```
u(r) = 1 − (1 − r)² + 0.9·(1 − r)·sin(π·r)
top(r) = 22.5 + 1.5·u(r)        // r ∈ [0,1]
```
性质（须成立）：u(0)=0 → top=22.5；u(0.5)=1.2 → top=24.3；u(1)=1 → top=24.0；
峰值 ≈24.301 @ r≈0.516；从 22.5 **连续上升**（无跳变）。r ≥ 1 时 top 恒 24.0；
按住时 top 恒 22.5。删掉旧的 `spring()`（或改为 u 的实现并重命名、更新 doc）。

**Fix 2（新增能区分两公式的断言）**：
`key_dips_and_springs_back` 增加：**松开后不推进 time** 立刻断言键顶 == 22.5（公式版此处是 24.0 → 旧实现红），
再加一条：推进到 r≈0.5（0.09 s）断言 24.3±0.01，且断言 r∈(0,1) 期间键顶**从未低于 22.5**（连续上升）。

**Fix 3（Minor-1：reset 断言不敏感 —— 真 bug）**：
现状：删掉 `reset()` 里 `key_released_at` 的清理，337 个测试仍全绿，但线上 reset 后残留旧
`at` ⇒ r 为负（−1.056）⇒ 键渲染成 24.215 并在 ~0.37 s 内持续错渲（reset 后幽灵下沉动画）。
- 确认 `reset()` 确实清空 `key_released_at`（或把它置为等价于「无回弹中」的状态）；
- 补**敏感断言**：按下 key_c → 松开（进入回弹）→ `reset()` → 断言 `key_released_at` 全为 None
  **且**键顶渲染 == 24.0（不是 24.215）——即删掉清理代码后此断言必须变红。
- README 覆盖清单里「重置清空回弹状态」那句保留（修复后成立）。

**Fix 4（Minor-2：文档措辞）**：
`key_top_z` / 回弹相关 doc 注释改写准确：说明「松开瞬间仍在 22.5，随后 0.18 s 内连续弹回
并轻微过冲（峰值 ≈24.3 @ r≈0.52），最终停在 24.0」；不要保留把 `spring(0)=1` 说成「下沉深度最大」的句子。

**Minor-3（T9 合并指令，写进台账即可、代码不动）**：T9 的 README 步骤 2/6 **合并进 T8 已建的
小节**（README.md:409 `**第十七个模拟「琴键与声波」**`）与已有覆盖条目，勿再插同名小节/近义条目。

**验证**：
```
cd /Users/weltgeist.ai/dev/yzak_adventure/science
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings \
  && cargo test -p sci-sims acoustics && cargo test -p sci-app && cargo test --workspace
```
预期：全绿；acoustics 31（+可能新增 1 个测试）；README 计数 = 实测。
**并发提示**：金属 T2 复审员与有丝分裂实现者正在跑（metals/ 与 biology/ 文件）——文件不相交，
cargo 竞争正常，非你文件的瞬时失败等 60 s 重试一次。
