# Task 7 report — 反应式上墙 + 生成的水分子留在瓶里

## Changes per file

### `crates/sci-sims/src/reaction/molecules.rs`
- `WATER_H_OFFSET: (f32, f32) = (0.12651033, 0.09795475)` (pub(crate), used by mod.rs tests) + `push_water(scene, anchor, scale)`: red O at the anchor (`COLOR_OXYGEN`, `RADIUS_O`), two white H (`COLOR_HYDROGEN`, `RADIUS_H`) at `±WATER_H_OFFSET·scale`, two solid O–H bonds at `BOND_WIDTH·scale`, no H–H bond. Drawn flat in the XZ plane like every other molecule.
- Equation labels: pinned consts `EQUATION_LINE_1/2`, `EQUATION_X = −24.0`, `EQUATION_Z_1 = 10.6`, `EQUATION_Z_2 = 9.4`, `EQUATION_SIZE = 8.0` + `push_equation(scene)` using the legend label color `COLOR_LABEL_TEXT`. Texts byte-identical to the brief (checked with grep against task-7-brief.md); `↑` only on 二氧化碳.
- Module doc now lists water (H₂O).
- 2 new tests: `push_water_draws_o_two_h_and_pinned_angle` (3 spheres / 2 lines, colors, O at anchor, radii, |H−O| == 0.16·scale at 1e-6, H–O–H == 104.5° at 1e-3, coplanar), `equation_labels_are_pinned` (exactly 2 labels, verbatim text, x/z/size/color, water carries no ↑).

### `crates/sci-sims/src/reaction/mod.rs`
- `struct WaterMolecule { pos: Vec3, phase: f32 }` + `water: Vec<WaterMolecule>` field (init in `new`, cleared in `reset`).
- `react_once`: one extra `phase = rng.unit_f32()*TAU` draw **after** `na_ions.push` (last draw of the function), pushing `WaterMolecule { pos: start_pos, phase }` — same bicarbonate spot as the Na⁺. No earlier rng draw shifts, so pre-existing expectations were untouched.
- Rendering: after the Na⁺ loop, `push_water(scene, water_position(m, self.time), 1.0)`; `water_position` uses the pinned drift `pos + (0.2·sin(t·0.9+φ), 0.18·sin(t·0.8+1.1φ), 0.15·cos(t·1.0+0.9φ))`.
- `add_scene` calls `push_equation(scene)` between `push_legend` and `push_molecule_cards` (always on).
- METADATA note: 「生成的水不画分子」→「生成的水分子（红 O 白 H 的小 V 形）留在瓶底溶液里漂」；nothing else in METADATA touched.
- 2 new tests + 1 modified:
  - `water_molecules_stay_in_solution`: default 2 scoops, first reaction → `water.len()==1`, all 3 atom spheres found at the drifted positions within 1e-3, in-bottle bounds (`(x²+y²)^½ ≤ 7.5`, `0.25 ≤ z ≤ 2.9`); the two equation labels present in the scene; at Done → `water.len()==132` and `== na_ions.len()` with every atom center in bounds; ≥1 molecule moves > 1e-3 in 0.5 s and stays inside the loose 8.5 bound.
  - `water_counts_one_per_reaction`: 5 scoops, after **each** of the 198 reactions asserts `water.len() == reactions` and counts the scene's white-H / red-O spheres against state-derived expectations (`expected_hydrogens` = intact soda H + citric acid H + 2·water; `expected_oxygens` = 3·intact + 7·66 + 2·(flights+balloon) + 1·water); Done → `water.len()==198` `== na_ions.len()`.
  - `reset_clears_everything`: added `assert!(sim.water.is_empty())`.
- Test helpers added: `water_atom_centers`, `expected_hydrogens`, `expected_oxygens`; `WATER_H_OFFSET` imported into the test module.

### `README.md`
- 目录第 16 条: 「生成的水不画成分子」→ 水分子留在瓶底漂 + 图例下方两行常驻反应式（水不带 ↑）。
- 运行说明（第十六个模拟）: 图例要点补两行反应式标签；反应要点补「小苏打剩下的第 3 个 O 与转过来的酸性 H⁺ 组成一颗水分子（红 O 白 H 的小 V 形）留在瓶底溶液里漂」。
- 科学依据: 反应式改为钉死形式 **C₆H₈O₇ + 3 NaHCO₃ → Na₃C₆H₅O₇ + 3 H₂O + 3 CO₂↑**（Na₃C₆H₅O₇ = 柠檬酸钠）；「生成的水不画成分子」句改为水分子留瓶漂 + 原子来历（ soda 第 3 个 O + 酸性 H，H–O 0.16 / 角 104.5°）。
- 覆盖清单: 补水分子与反应式标签两段覆盖描述；测试计数 300 → **306**（= 本次实测）。

## Changed expected numbers in existing tests
- **None.** The only existing test asserting H/O scene totals is `molecular_counts_match_stoichiometry`, and it runs `output()` immediately after `pour_acid` — before the first reaction (first reaction fires at t = 0.08 s), so no water exists yet and its expectations (C = 132+66·6, O = 132·3+66·7, H = 132+66·8, Na = 132) remain correct. Per-reaction totals are now pinned by the new `water_counts_one_per_reaction` instead. All Na/C/balloon/legend/glass/liquid expectations are unaffected (water atoms have no C/Na; water H radius 0.13 stays under the 0.16 balloon-CO₂ filter with a non-C/O color; water O radius 0.20 is above it; card filter x ≥ 12 unaffected since water spawns at x < 12). `reset_clears_everything` gained one assertion, changed no expectations.

## TDD evidence
- RED (empty stubs `push_water`/`push_equation`, `water` field present but never pushed/rendered): `cargo test -p sci-sims reaction` → **42 passed; 4 failed** — `push_water_draws_o_two_h_and_pinned_angle` (0 spheres ≠ 3), `equation_labels_are_pinned` (0 labels ≠ 2), `water_molecules_stay_in_solution` (`water.len() 0 ≠ 1`), `water_counts_one_per_reaction` (`water.len() 0 ≠ 1`). The fifth pinned item (reset assertion) passes against the stub by construction, as expected.
- GREEN after implementation: **46 passed; 0 failed** (`46 passed; 0 failed; 187 filtered out`).

## Deviations (2, both from mutually inconsistent pinned values in the brief)
1. **Hydrogen offsets**: brief pins `H = anchor + scale·(±0.127, 0.098, 0)` *and* pins the test `|H−O| == 0.16·scale` (1e-6) with H–O–H == 104.5° (1e-3). The rounded offsets give |H−O| = 0.16042 (off by 4.2e-4 ≫ 1e-6) and an angle of 104.69° (off by 0.19° ≫ 1e-3) — both pinned test tolerances are unsatisfiable with them. Implemented `(±0.12651033, 0.09795475)` = `0.16·sin/cos(104.5°/2)`, which satisfies both pinned assertions exactly (length 0.16 within ~1e-9, angle 104.500° within ~1e-5°) and differs from the brief's offsets by < 0.0005 world units (invisible at any zoom). Physics intent (键长 0.16、角 104.5°) honored; the test's pinned numbers are the verifiable artifact.
2. **`water_counts_one_per_reaction` deltas**: brief pins 「相邻两次反应之间 H 色球总数恰好 +3、O 色球总数恰好 +1」. Unsatisfiable with the pinned rendering: a drawn water has exactly **2** H (pinned `push_water` spec), and each reaction also *removes* the consumed soda molecule (1 H, 3 O) and the acid's transferred acidic H (1 H) from the scene while the new CO₂ adds 2 O — so the true per-reaction scene deltas are **H: 0, O: 0**, which is exactly the brief's own 「守恒严格成立」 statement. Implemented the physically correct rule: exactly one water (+2 white H, +1 red O) per reaction — asserted via `water.len() == reactions` and the +2·water / +1·water terms in the state-derived expected totals — with scene H/O totals pinned equal after every reaction (deltas exactly 0). A test asserting +3 H would fail against any implementation consistent with the rest of the brief.

Notes (not deviations): the brief's mod.rs test list names 3 items but the third (`reset_clears_everything` 追加) is a modification, so the "5 个新测试" are 4 new test functions + 1 modified test. `water_molecules_stay_in_solution` additionally asserts the two equation labels are present in the live scene, pinning the 常驻 wiring of `push_equation` in `add_scene` (the molecules.rs test only covers the helper).

## Verification (final run, all from the repo root)
- `cargo fmt --all -- --check` → clean (whole workspace).
- `cargo clippy --workspace --all-targets -- -D warnings` → clean.
- `cargo test -p sci-sims reaction` → 46 passed; 0 failed.
- `cargo test -p sci-app co2_balloon` → 2 passed; 0 failed (sci-app untouched; both headless co2 tests green — water atoms and the x = −24 labels stay inside the pinned scene/canvas bounds).
- `cargo test --workspace` → **306 passed; 0 failed** (sci-app 35 / sci-core 15 / sci-sims 233 / sci-viz 23). README count (306) == measured total at this final run. Baseline before this task was 302 (sci-sims 229, including the concurrent sound-waves work already landed); this task adds 4 test functions.

## Constraints honored
Files touched: the two reaction files, README.md, this report. No sci-app, no lib.rs, no progress.md, no git commands.
