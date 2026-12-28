# Task 8 修复报告（波 1/1）

**范围：** `crates/sci-sims/src/acoustics/mod.rs`（回弹公式 + 断言 + 文档）、`README.md`（覆盖计数）。
**未改动：** 其它文件；`progress.md` 台账（由协调者写）；`sci-app`；`metals/`、`biology/`（其它 agent 在改）。
**仓库不是 git 仓库**，全程无 git 操作。

---

## Fix 1（Important-1）回弹曲线在 r=0 不连续 —— 回弹不可见

### 旧行为

```rust
fn spring(r: f64) -> f64 { 1.0 + 0.4 * (1.0 - r) * (PI * r).sin() }
// key_top_z:
KEY_HEIGHT - PRESS_DIP * (1.0 - spring(r)) as f32
```

`spring(0) = 1` ⇒ 键顶 `24.0 − 1.5·(1−1) = 24.0`。键在「松开」那一帧就从 22.5 直接**跳**到
24.0，22.5–24.0 之间的连续上升过程**从未出现**，approved 设计「松开之后 0.18 秒内高度回弹并带
一点过冲（像真琴键回弹）」没有兑现（回弹不可见）。r=0.5 处恰好也是 24.3，所以旧测试只看
过冲点察觉不到问题。

### 新行为（钉死的连续形式）

```rust
/// 松开琴键后的回弹曲线 u(r)，r 为松开后经过的时间占 SPRING_SECS 的比例（∈ [0,1]）：
/// u(0) = 0（键顶仍在 22.5）、u(0.5) = 1.2（轻微过冲）、u(1) = 1（停在 KEY_HEIGHT）；
/// 峰值 ≈1.2008 @ r ≈ 0.516。u 在 [0,1] 上连续，从 0 连续上升（无跳变）。
fn spring_u(r: f64) -> f64 {
    1.0 - (1.0 - r).powi(2) + 0.9 * (1.0 - r) * (PI * r).sin()
}
```

`key_top_z` 改为：

```rust
KEY_HEIGHT - PRESS_DIP + PRESS_DIP * spring_u(r) as f32   // 22.5 + 1.5·u(r)
```

实测性质（数值扫描 0..1，步长 1e-4）：

| r | u(r) | 键顶 top(r) |
|---|---|---|
| 0 | 0 | **22.5**（松开瞬间，仍在按下位） |
| 0.25 | 0.91480 | 23.8722 |
| 0.5 | 1.2 | **24.3** |
| 0.5161（峰值） | 1.2007938 | **24.30119** |
| 0.75 | 1.09660 | 24.1449 |
| 1 | 1 | **24.0**（最终静止位） |

⇒ 键顶从 22.5 **连续上升**经过 22.5–24.0、轻微过冲到 ≈24.3、最终停在 24.0；
`r ≥ 1` 恒 24.0；按住时恒 22.5。旧 `spring()` 已删除，替换为 `spring_u()`（doc 已重写）。

---

## Fix 2（新增能区分两公式的断言）

`key_dips_and_springs_back` 现在包含：

1. **松开后不推进 time** 立刻断言键顶 == **22.5**（旧公式此处是 24.0 ⇒ 红）；
2. 随后 18 步 × 0.01 s（= SPRING_SECS）逐步断言键顶 **从未低于 22.5**（连续上升）；
3. 其中第 9 步（t = 0.09 s，r = 0.5）断言键顶 == **24.3 ± 0.01**；
4. 原有断言（累计 ≥ SPRING_SECS 后静止 24.0、再按住、reset 后 24.0）保持不变。

---

## Fix 3（Minor-1）`reset()` 清空回弹状态 —— 补敏感断言

**代码本来就正确**：`reset()` 里已有 `self.key_released_at = [None; 7];`（已确认，未改动）。
真正缺的是**能抓住回归的断言**：旧的 `key_dips_and_springs_back` 在 reset 之前刚「按住」过
key_c（此时 `key_released_at[i]` 已是 None），所以**删掉清理代码也能全绿**。

新增测试 `reset_clears_spring_state`：

```rust
sim.trigger_action("key_c").unwrap();   // 按下
sim.step(0.05);
sim.trigger_action("key_c").unwrap();   // 松开 → 进入回弹（有 key_released_at）
sim.reset(1);
assert!(sim.key_released_at.iter().all(|t| t.is_none()), "重置必须清空回弹时间戳");
assert_eq!(corners[2].z, 24.0, "重置后键顶应为 24.0");   // 渲染出来也必须是 24.0
assert_eq!(corners[3].z, 24.0, "重置后键顶应为 24.0");
```

### 敏感性验证（临时删掉清理代码，两条断言都变红）

临时把 `reset()` 里的 `self.key_released_at = [None; 7];` 删掉后：

```
---- acoustics::tests::reset_clears_spring_state stdout ----
panicked at crates/sci-sims/src/acoustics/mod.rs:1644:9:
重置必须清空回弹时间戳
```
（把时间戳断言临时注释、只留渲染断言时同样红：）
```
---- acoustics::tests::reset_clears_spring_state stdout ----
panicked at crates/sci-sims/src/acoustics/mod.rs:1646:9:
assertion `left == right` failed: 重置后键顶应为 24.0
  left: 23.412699
 right: 24.0
```
⇒ 两部分断言都对「删掉清理」敏感（残留时间戳使 r < 0，键顶被渲染成 23.41 而非 24.0）。
恢复清理代码后全部 GREEN。线上幽灵下沉（reset 后 r 为负、键错渲）现已由该测试锁死。

---

## Fix 4（Minor-2）文档注释

* `spring()` → `spring_u()`：doc 改为准确描述 u(r) 的取值与峰值（不再把 `spring(0)=1`
  说成「下沉深度最大」）。
* `key_top_z` doc 改为：
  「键 i 当前的键顶 z：手动按住时下沉 PRESS_DIP（22.5）；**松开瞬间仍在 22.5**，随后
  SPRING_SECS（0.18 s）内按 spring_u 连续弹回并轻微过冲（**峰值 ≈24.3 @ r ≈ 0.52**），
  最终停在 KEY_HEIGHT（24.0）；歌曲点亮的键不下沉。」

---

## TDD 证据

### RED

1. 只加断言、代码未改（跑 `cargo test -p sci-sims acoustics`）：

```
---- acoustics::tests::key_dips_and_springs_back stdout ----
panicked at crates/sci-sims/src/acoustics/mod.rs:1615:9:
assertion `left == right` failed: 松开瞬间键顶应仍在 22.5
  left: 24.0
 right: 22.5
test result: FAILED. 31 passed; 1 failed; 0 ignored; 0 measured; 237 filtered out
```

2. 临时删掉 `reset()` 的 `key_released_at` 清理（验证 reset 断言敏感）：

```
---- acoustics::tests::key_dips_and_springs_back stdout ----
  松开瞬间键顶应仍在 22.5  (left: 24.0, right: 22.5)
---- acoustics::tests::reset_clears_spring_state stdout ----
  重置必须清空回弹时间戳
test result: FAILED. 30 passed; 2 failed; 0 ignored; 0 measured; 237 filtered out
```

### GREEN（实现后）

```
cargo fmt --all -- --check                     → FMT OK
cargo clippy --workspace --all-targets -- -D warnings → Finished（0 warning）
cargo test -p sci-sims acoustics               → 32 passed; 0 failed（31 → +1 新测试）
cargo test -p sci-app                          → 35 passed; 0 failed
cargo test --workspace                         → 35 + 15 + 268 + 23 = 341 passed; 0 failed
```

---

## README

* 覆盖清单里「…松开 0.18 s 过冲回弹（r=0.5 → ≈24.3、之后静止 24.0、按住期间任意推进时间不下沉、
  **重置清空回弹状态**）…」**原样保留**（Fix 3 之后该声明由测试真正锁住）。
* README.md:412 附近「第十七个模拟「琴键与声波」」小节的措辞（键顶 24.0 → 22.5、约 0.18 秒带一次
  小过冲（≈24.3）回弹到 24.0 静止）与新行为一致，**未改动**。
* **未新增任何同名小节 / 近义覆盖条目**（T9 合并用）。
* 覆盖清单计数：`337 个测试覆盖` → **`341 个测试覆盖`**（= 实测总数 35+15+268+23）。
  注：其中 +1 是本任务新增的 `reset_clears_spring_state`，另外 +3 来自并发进行中的
  `biology/basepair.rs`、`biology/mitosis.rs` 改动；若其它 agent 之后又增删测试，协调者需要
  重新对一次总数。

## 偏差

1. **Fix 3 的代码部分未改动**：`reset()` 原本就清空了 `key_released_at`（brief 要求的
   「确认清理存在」已确认），本波只补了**敏感断言**——这正是 Minor-1 指出的缺口。
2. **未改 `r < 0` 的行为**：`key_top_z` 对 `r < 1` 一律套用公式（`r < 0` 只在「reset 没清
   状态」这种 bug 态下可能出现）。这样 reset 断言的**渲染部分也是敏感的**；若改成把 `r < 0`
   夹到 0 或直接当 24.0，这条断言就会失去区分力。修复后 `r < 0` 在正常流程中不可达。
3. **未新增 README 小节/条目**，只改了覆盖清单里的一个总数（见上）。

## Minor-3（T9 合并指令，写进台账即可、代码不动）

T9 的 README 步骤 2 / 6 必须**合并进 T8 已建的小节**（README.md:409
`**第十七个模拟「琴键与声波」**`）与已有覆盖条目，**勿再插同名小节 / 近义条目**：

1. 第十七个模拟小节**已存在**，T9 步骤 2 是「合并进它」，不是再插一个同名小节；
2. 覆盖清单末尾 T8 已追加一条「琴键与声波：琴键按下下沉…」（含本次修复后的回弹描述），
   T9 步骤 6 的钉死句应合并进**同一条**（或分成不重复的两句）。
