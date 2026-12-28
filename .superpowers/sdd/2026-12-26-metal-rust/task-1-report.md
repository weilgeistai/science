# Task 1 report — metals 模型（材料 / 晶格 / 生锈 / 酸洗 / 动作 / 读数 / 曲线）

Plan: `docs/superpowers/plans/2026-12-26-metal-rust.md` Task 1 · 无 git（人工台账）

## Changes

- **Create** `crates/sci-sims/src/metals/mod.rs`
  - `Material`（Iron/CarbonSteel/Stainless，`ALL`/`label`/`crystal_label`/`action_id` 全按 plan 钉死）
  - `AtomKind`、`LatticeAtom { pos, kind, oxidized }`
  - `MetalRustSim`：`new`/`Default` + pub(crate) 字段（material/atoms/time/rusted/surface_len/
    film_progress/acid_left/acid_pours/hint/samples/surface_order/actions/params）
  - 晶格生成：BCC 角点网格+体心（219 Fe；碳素钢 +12 间隙 C，(i+j+k) 偶数晶胞字典序前 12）、
    FCC 角点+z/y/x 面心（284）+ Cr/Ni 替换（见偏差 1）
  - `is_surface`（SURFACE_SKIN 规则，C 不计）、`oxidation_order`（距块角距离，同距按下标，total_cmp）
  - step：守卫（非有限/≤0 忽略，dt.min(0.05)）→ hint 计时 → 酸窗口（溶解 20/s、抑制生锈）→
    不锈钢成膜期（封顶 min(3.0, 表面 1.5%)，成膜后不动）→ 铁/碳素钢按速率生锈 →
    `sync_oxidation`（变色守恒）→ 0.5 s 采样（600 条上限，丢最旧）
  - trigger_action：材料 id → 重建重置；pour_acid → 份数+1，不锈钢只提示不进窗口，
    无锈铁/钢进窗口 + 提示，其余进窗口清 hint；未知 id → `UnknownAction`
  - output：`Scene3D::default()`、`inset: None`（T2/T3 填）、锈蚀曲线（占位折线、参考线 100「锈满 (full)」、
    y (0,105)）、5 个钉死读数（材料/晶体结构/锈蚀百分比/表面状态/已倒酸）
  - `active_actions()` = 当前材料按钮 id；`reset(seed)` = 按当前材料重建；无 `sound()`/`initial_view` 覆写
  - METADATA 全文按 plan 逐字
- **Modify** `crates/sci-sims/src/lib.rs`：+1 行 `pub mod metals;`（字母序：geometry 之后 mixtures 之前）
- 16 个钉死测试全在 `mod.rs` `#[cfg(test)]` 内

## TDD evidence

- **RED**（骨架 + 16 测试先行，`cargo test -p sci-sims metals`）：
  `4 passed; 12 failed`（lattice_counts / surface_len / oxidation_order / default_reads /
  rusting_progresses / steel_faster / stainless_passivates / acid_dissolves / pour_clean_iron /
  pour_stainless / material_switch / chart_samples 全失败，均为断言失败而非 panic）
- **GREEN**：`16 passed; 0 failed`
- **收尾三件套**（实测）：
  - `cargo fmt --all -- --check` → OK
  - `cargo clippy --workspace --all-targets -- -D warnings` → 干净（修了一处
    `manual_is_multiple_of`：`non_chromium_rank % NICKEL_SPACING == 0` → `.is_multiple_of(..)`）
  - `cargo test --workspace` → **322 passed**（sci-app 35 / sci-core 15 / **sci-sims 249**（233+16）/
    sci-viz 23），基线 306 + 16，与 progress.md 台账一致

## Measured counts（临时断言实测后删除）

- 铁：219 Fe（角点 6·6·4=144 + 体心 5·5·3=75）；碳素钢：219 Fe + 12 C
- 不锈钢：284（Cr 36 + Ni 17 + Fe 231；角点 100 + z 面 64 + y 面 60 + x 面 60）
- `surface_len`：铁 112 / 碳素钢 112 / 不锈钢 162（均 > 50，且与测试内独立重算规则逐位相等）
- 不锈钢锈蚀实际封顶 = 162 × 1.5% = 2.43 原子（< RUST_CAP_STAINLESS 3.0）

## Deviations（附原因）

1. **Ni 替换规则**：plan 文案「`idx % 8 == 0` → Cr，否则 `idx % 16 == 8` → Ni（17 个）」自相矛盾——
   所有 `idx % 16 == 8` 的下标都满足 `idx % 8 == 0`，字面规则 Ni 恒为 0；任何优先级排列也无法同时给出
   钉死计数 36 Cr + 17 Ni（两者下标池重叠且 36+17 > 36）。按「测试计数权威」实现：Cr 照文案
   `idx % 8 == 0`（恰 36）；Ni 在**非铬原子序列**上每 `NICKEL_SPACING = 15` 个取 1 个（248 个非铬原子
   → 恰 17 个）。钉死计数 36/17/231/284 全部满足，规则确定性不变。
2. **`surface_order` 字段**：plan 晶格规则里点名但不在钉死字段清单里，作为 pub(crate) 字段补上
   （测试与 T2/T3 都要读）。
3. **额外常量**（plan 未列但 step 规则需要）：`STAINLESS_SURFACE_FRACTION_CAP = 0.015`（「表面占比
   1.5% 上限」）、`HINT_SECS = 4.0`、`SAMPLE_DT = 0.5`、`SAMPLE_CAP = 600`、`ACTION_POUR_ACID`、
   `COLOR_RUST_SERIES = rgb(178,74,58)`（曲线色，plan 钉死值）、`COLOR_REFERENCE = rgb(148,163,184)`
   （参考线色 plan 未钉，沿用 reaction 同款灰）。
4. **`cell_dims` / `is_surface` 设为 pub(crate)**：plan 要求 T2「表面判定复用 T1 规则」，提前暴露；
   均已在本 Task 使用，无 dead_code，无 `#[allow]`。
5. **lib.rs 插入位置**：plan 说「flow 之后 mixtures 之间」，实际字母序在 `geometry` 与 `mixtures` 之间
   （geometry 恰好夹在中间），语义一致。
6. 不锈钢封顶 ≈1.5%（2.43/162），plan 常量注释写「约 1.4%」——以 step 公式（min(3.0, 表面 1.5%)）为准。
