# Task 3 review round 1 — README 修复报告（README-only 波）

执行范围：仅 `README.md`（4 条评审结论 + 1 条测试计数）。未动任何代码文件、未动 `progress.md`。
所有代码事实均在修复前重新核对过源码与测试。

## 1. Critical — 目录第 16 条「66 个小苏打」与默认 2 勺矛盾

- 旧文（README.md:83）：「瓶底漂着 66 个小苏打分子 NaHCO₃」
- 新文（README.md:83）：「瓶底漂着 132 个小苏打分子 NaHCO₃」
- 代码依据：`crates/sci-sims/src/reaction/mod.rs` — `SODA_PER_SCOOP: u32 = 66`（mod.rs:51）、
  `SODA_DEFAULT: f64 = 2.0`（mod.rs:49）、`scoops()` 把默认值钳制后取整（mod.rs:268-274），
  初始粉末数 = `scoops() * SODA_PER_SCOOP`（mod.rs:355）→ 默认 2 × 66 = **132**。
  测试 `default_two_scoops_creates_132_bicarbonates`（mod.rs:1058）断言
  `soda_molecules.len() == 132` 且 C 原子计数 132。README 条目 16 自身也写
  「1 勺 = 66 个 NaHCO₃ 分子」，132 与之一致。

## 2. Important — 科学依据小节缺原子颜色说明

- 旧文（README.md:925-926，原 918–937 小节首条 bullet）：首条 bullet 只写分子式与反应过程，
  全小节无任何颜色说明（颜色只出现在目录条目 16 与 3D 走查小节 line 368-369）。
- 新文（README.md:927-928，小节首条 bullet 末尾新增一句）：
  「画面里的原子是不同颜色的小球（**C 碳灰 / O 氧红 / H 氢白 / Na 钠紫**，左侧常驻原子颜色图例）。」
- 代码依据：`crates/sci-sims/src/reaction/molecules.rs` — `COLOR_CARBON = rgb(107,114,128)`
  （灰）、`COLOR_OXYGEN = rgb(239,68,68)`（红）、`COLOR_HYDROGEN = rgb(241,245,249)`
  （近白）、`COLOR_SODIUM = rgb(168,85,247)`（紫）；`push_legend`（molecules.rs:243-263）
  在 `x = -27`（画面左侧）画 C/O/H/Na 4 个图例原子球并配文字标签。
  措辞与 README 既有描述完全同款式（README.md:368-369「原子是不同颜色的小球
  （**C 碳灰 / O 氧红 / H 氢白 / Na 钠紫**，左侧常驻原子颜色图例）」）；测试
  `empty_scene_shows_spoon_legend_and_limp_balloon`（mod.rs:1495）断言图例常驻 4 球。

## 3. Minor — H⁺ 方向措辞不一致

- 旧文（README.md:924）：「一个 NaHCO₃ 交出 H⁺ 后，其中的 C 原子和两个 O 原子就地重组…」
  —— 与同节上文（line 921「它们交给小苏打」= 酸交出）和目录条目 16（line 85「柠檬酸把一个
  酸性 H⁺ 交给小苏打」）方向相反，HCO₃⁻ 是**接受**方。
- 新文（README.md:924-925）：「柠檬酸把一个酸性 H⁺ 转给一个 NaHCO₃（HCO₃⁻ 接受 H⁺
  生成 H₂CO₃，随即分解出 CO₂ 和 H₂O），小苏打里的 C 原子和两个 O 原子就地重组成
  直线形的 CO₂ 分子…」
- 代码依据：`push_deforming_bicarbonate`（molecules.rs:271-270 附近的文档注释）——
  反应时小苏打里**淡出**的是 H、左侧 O 和 Na，C 与两个 O 滑成直线 CO₂，即小苏打失去 H⁺、
  方向为「酸 → 碱」。全节方向现已统一（line 921 酸交给碱 / line 924 酸转给碱 /
  line 936「质子转移」中性表述），与走查小节 line 374「柠檬酸交出一个酸性 H⁺」一致。

## 4. Minor — 覆盖清单「4 勺 66」无测试断言

- 旧文（README.md:990）：「3:1 真实计量的限制试剂四档（1/2/3/5 勺 → 66/132/198 个 CO₂、
  气球 33 %/67 %/100 %/100 %，**4–5 勺剩 66/132 个 NaHCO₃**）」
  —— 「4 勺剩 66」没有任何测试断言（4 勺档位无测试）。
- 新文（README.md:991-992）：「…气球 33 %/67 %/100 %/100 %，**5 勺剩 132 个 NaHCO₃**）…」
  —— 只保留被断言的事实。
- 代码依据：`crates/sci-sims/src/reaction/mod.rs` tests —
  `one_scoop_exhausts_soda_first`（1170，66 CO₂ / 33 % / 剩 0）、
  `two_scoops_gives_67_percent_balloon`（1185，132 CO₂ / 67 % / 剩 0）、
  `three_scoops_uses_everything_exactly`（1198，198 CO₂ / 100 % / 剩 0）、
  `five_scoops_is_limited_by_acid`（1212，198 CO₂ / 100 % / **剩 132 个 NaHCO₃**，
  并断言瓶里还有 132 个 Na 紫原子球）、`molecular_counts_match_stoichiometry`（1074）。
  测试档位恰为 1/2/3/5 四档，没有 4 勺测试，故删去「4 勺剩 66」这一非断言数字。

## 5. 测试计数 265 → 267

- 旧文（README.md:952）：「265 个测试覆盖：…」
- 新文（README.md:954）：「267 个测试覆盖：…」
- 实测：`cargo test --workspace` → **267 passed, 0 failed**
  （sci-app 30 / sci-core 15 / sci-sims 199 / sci-viz 23；另有 3 个集成测试目标 0 个用例）。
  与 progress.md 记录的基线一致。README 中测试计数只出现这一处，无分 crate 计数需要改。

## 验证

- `cargo test --workspace`：267 passed / 0 failed（本次实测）。
- README-only 改动，fmt/clippy 不受影响，未重跑。
- 并发说明：sound-waves 计划的并行代理同时在改 `crates/sci-app/src/audio.rs` / `app.rs`，
  本次 cargo 编译一次通过，未遇到对方文件的编译错误；若对方后续再往 sci-app 加测试，
  267 这个总数会随之变化（README 该行描述的是测量时点）。
