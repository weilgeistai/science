# Task 7 review findings — 反应式上墙 + 生成的水分子留在瓶里

Reviewer: fresh read-only reviewer, 2026-12-26. Files read: task-7-brief.md, task-7-report.md, progress.md, `crates/sci-sims/src/reaction/molecules.rs`, `crates/sci-sims/src/reaction/mod.rs`, `README.md`, `crates/sci-app/src/simulation.rs` (co2 tests only).

## Verdict

**Approved — spec ✅, quality Approved.** 0 Critical / 0 Important / 0 actionable Minor. 2 informational Minors (no action requested, both match prior-task precedent) + 1 Info. Both declared deviations are **accepted**, each independently re-derived below.

## Measured numbers (this review's own runs, repo root)

- `cargo fmt --all -- --check` → clean.
- `cargo clippy --workspace --all-targets -- -D warnings` → clean.
- `cargo test -p sci-sims reaction` → **46 passed; 0 failed** (187 filtered).
- `cargo test -p sci-app co2_balloon` → **2 passed; 0 failed** (33 filtered).
- `cargo test --workspace` → **306 passed; 0 failed** (sci-app 35 / sci-core 15 / sci-sims 233 / sci-viz 23) — README count (:972, "306 个测试") == measured. Reaction subset 42 → 46 = exactly the 4 new test functions; `reset_clears_everything` modified only.

## Deviation rulings

### Deviation 1 — trig-exact H offsets `(±0.12651033, 0.09795475)` instead of brief's `(±0.127, 0.098)`: ACCEPTED

Independently recomputed: `0.16·sin(104.5°/2) = 0.126510331…`, `0.16·cos(104.5°/2) = 0.097954764…`. The const as stored gives |H−O| = 0.15999999 (err ≈ 1.05e-8, within the pinned 1e-6) and H–O–H = 104.500° (exact). The brief's own rounded values give |H−O| = **0.1604151** (err 4.15e-4 ≫ 1e-6) and angle **104.6886°** (err 0.189° ≫ 1e-3) — the brief's rounded offsets cannot satisfy the brief's own pinned test tolerances, so the two pinned clauses are mutually unsatisfiable and the implementer honored the verifiable one (the test numbers) while staying within 5e-4 world units of the rounded values. Physics intent (键长 0.16、角 104.5°) is exactly met. Test: `molecules.rs:763-809` asserts both at the pinned tolerances and passes.

### Deviation 2 — brief's 「每反应 H 色球 +3、O 色球 +1」 replaced by「每反应恰 1 个水 + 状态推导 H/O 总数逐反应守恒」: ACCEPTED (crux checked independently)

Per-reaction drawn-sphere ledger, derived from the rendering rules (soda drawn only when `intact` → consumed soda removes 1 H + 3 O + 1 C + 1 Na; `push_citric_acid` draws `5 + protons_left` H → transferred proton removes 1 H; new CO₂ adds 2 O + 1 C; Na⁺ ion adds 1 Na; new water adds 2 H + 1 O):

- **H: −1 (soda) − 1 (acidic H) + 2 (water) = 0**
- **O: −3 (soda) + 2 (CO₂) + 1 (water) = 0**
- C: −1 + 1 = 0; Na: −1 + 1 = 0.

The true deltas are **exactly 0**, which is the brief's own 「守恒严格成立」. The brief's "+3 H / +1 O" is impossible under the brief's own `push_water` spec (2 H per water, not 3) — a test asserting +3/+1 would fail against any implementation consistent with the rest of the brief. The replacement is strictly stronger than a delta check: `water_counts_one_per_reaction` (`mod.rs:1358-1390`) asserts, after **each** of the 198 reactions, `water.len() == reactions` **and** scene H/O counts equal to state-derived expectations, i.e. it pins the full scene↔state atom mapping, not just a delta.

Independent numeric closure of the implementer's formulas (`mod.rs:1143-1158`) after all 198 reactions (5 scoops: 330 soda, acid limiting at 198 protons, 132 soda intact, flights 0 / balloon 198):

- `expected_hydrogens = 132·1 + 66·(5+0) + 2·198 = 132 + 330 + 396 = 858`; scene = 132 soda H + 66·5 acid H + 198·2 water H = 858 ✓ (= initial atoms 330 soda H + 528 acid H = 858 ✓).
- `expected_oxygens = 3·132 + 7·66 + 2·198 + 198 = 396 + 462 + 396 + 198 = 1452`; scene = 396 + 462 + 396 + 198 = 1452 ✓ (= initial 990 + 462 = 1452 ✓).
- Rendering rules the formulas encode all verified in code: soda 1 H/3 O (`molecules.rs:131-152`), acid `5 + protons_left` H / 7 O (`molecules.rs:173-179`, `217-262`), CO₂ 2 O, water 2 H + 1 O; C and Na also close (726/264). Count filters exclude legend (r 0.40 ≥ 0.36), powder (0.5), balloon (≥1.4), and card corridor (x ≥ 12) — water atoms (0.13/0.20, x < 12) are inside the counted set ✓.
- At most one reaction per 1/120 s step (REACTION_INTERVAL 0.08), so `reactions_done > before` ⇒ exactly one; `water.len() == reactions` is a real one-per-reaction assertion ✓.

## Checked items (all pass)

1. **`push_water`** (`molecules.rs:274-286`): red O at anchor (`COLOR_OXYGEN`/`RADIUS_O`), two white H at `±WATER_H_OFFSET·scale` (`COLOR_HYDROGEN`/`RADIUS_H`), exactly 2 solid O–H bonds at `BOND_WIDTH·scale`, no H–H; flat in XZ (`world()` keeps y). Test asserts 3 spheres / 2 lines / colors / anchor / radii / 0.16·scale @1e-6 / 104.5° @1e-3 / coplanar.
2. **`WaterMolecule { pos, phase }` + `water: Vec`** (`mod.rs:180-185`, `:232`, init `:277`).
3. **rng order** (`mod.rs:463-484`): per react_once — `random_slot()` (flight), then ion phase, then **water phase last**, immediately after `na_ions.push`. No earlier draw shifted, so pre-existing stream-derived assertions (nearest-soda, timing, counts) are unaffected; downstream flight slot values change, which the brief explicitly sanctions (无按值断言 — confirmed: no test asserts slot/phase values).
4. **Drift render** (`mod.rs:764-773`): exactly `pos + (0.2·sin(t·0.9+φ), 0.18·sin(t·0.8+1.1φ), 0.15·cos(t·1.0+0.9φ))`, `t = time as f32`; drawn via `push_water(scene, pos, 1.0)` with no extra elements (`mod.rs:627-629`).
5. **Bounds** pinned `(x²+y²)^½ ≤ 7.5`, `0.25 ≤ z ≤ 2.9` asserted at first reaction and at Done over all 132×3 atom centers (`mod.rs:1297-1304`, `:1321-1330`); drift recheck uses the loose 8.5 bound (Na⁺ test precedent).
6. **Reset** clears water (`mod.rs:852`); `reset_clears_everything` asserts `water.is_empty()` (`:1673`).
7. **Equation labels** (`molecules.rs:327-351` + `mod.rs:736` wired between `push_legend` and `push_molecule_cards`, always on): texts **byte-identical** to the brief — grep confirms the exact UTF-8 byte sequences 「反应式：柠檬酸 + 3 小苏打 →」 and 「柠檬酸钠 + 3 水 + 3 二氧化碳 ↑」 (ASCII spaces only, no U+3000; `↑` = e2 86 91 exactly once, on 二氧化碳 only; `→` only on line 1) appear once in the brief and twice in molecules.rs (const + test). x = −24.0, z = 10.6/9.4, size 8.0, color `COLOR_LABEL_TEXT` (same constant the legend/card labels use). Water carries no ↑ (test `:837-838`).
8. **METADATA note** (`mod.rs:43`): old 「生成的水不画分子」 byte-gone; new 「生成的水分子（红 O 白 H 的小 V 形）留在瓶底溶液里漂」 byte-identical to brief; Na⁺ sentence and all other 口径 untouched.
9. **`water_molecules_stay_in_solution`** (`mod.rs:1276-1355`): 1 water after first reaction, 3 atom spheres found at drifted positions within 1e-3, bounds, both equation labels present in the live scene, Done → 132 == `na_ions.len()`, drift > 1e-3 in 0.5 s (time advances unconditionally in `step` even at Done, `mod.rs:873`, so a frozen drift genuinely fails).
10. **Zero pre-existing expected numbers changed** — verified by grep: the only pre-existing H/O total assertions are `mod.rs:1213-1214` (`molecular_counts_match_stoichiometry`), which calls `output()` right after `start_reaction` with no `step` in between, i.e. before the first reaction at t = 0.08 s, when no water exists; its expectations (C 132+66·6, O 132·3+66·7, H 132+66·8, Na 132) remain valid. Other `atom_spheres` uses are `any`/finiteness/bounds checks that extra water spheres cannot break; balloon-CO₂ filter keeps excluding water (H: radius 0.13 < 0.16 but non-C/O color; O: radius 0.20 fails radius < 0.16); water spawns at x < 12 so the card filter is intact. Report's claim is accurate.
11. **README**: TOC item 16 (:89-91 water + 两行反应式, 水不带 ↑), 运行说明 (:374-376 labels, :383-384 water origin + V 形留瓶), 科学依据 full pinned equation **C₆H₈O₇ + 3 NaHCO₃ → Na₃C₆H₅O₇ + 3 H₂O + 3 CO₂↑** (:936, with 柠檬酸钠 gloss), old 「水不画分子」 phrasing gone everywhere, coverage list water + equation sentences (:1018-1022), count 306 == measured.
12. **sci-app untouched in behavior**: both co2 headless tests keep camera 40 / target z 13.5 / 20 s / 67 % / 132-198 / inset title assertions and pass; no water references added there.

## Non-vacuity (static mutation analysis — would the tests fail?)

- Water dropped from `react_once` / render → `water.len()==1/132/198` and `== na_ions.len()` fail (`mod.rs:1282`, `:1319-1320`, `:1371`, `:1388-1389`).
- Drift frozen (position = pos) → the 0.5 s displacement `any(> 1e-3)` fails (`:1344-1350`); time still advances at Done.
- Bond length or angle wrong → `1e-6` length / `1e-3` angle asserts fail (`molecules.rs:792`, `:808`).
- Labels missing or unwired in `add_scene` → `equation_labels_are_pinned` (exactly 2) and the live-scene count==2 in `water_molecules_stay_in_solution` fail.
- Equation text typo'd (incl. moving ↑ to 水) → byte-equality `find(...).expect(...)` fails; the ↑ placement has explicit asserts (`:837-838`).
- Wrong water atom composition (e.g. 3 H, wrong color) → the per-reaction state-derived H/O equality fails.

## Informational notes (no action requested)

- **Minor (informational, matches Task 5 precedent): theoretical worst case vs the pinned 7.5 bound.** A water H center adds the x offset 0.1265 to the worst alignment: spawn radius 7.2 + molecule jitter 0.08 + drift 0.2 + 0.1265 ≈ 7.61 > 7.5 — but reaching it needs measure-zero simultaneous maxima (sqrt(unit)=1, all sin/cos at peak). Same shape as the Task 5 Na⁺ note (7.53); loose 8.5 post-drift bound always holds (≤ 7.61). Tests are green; pinned values are the brief's own.
- **Info: water-atom-origin wording names one H, not both.** README :952-953 and the code comment (`mod.rs:477-479`) say water = soda's 3rd O + the transferred acidic H, matching the brief verbatim; the water's second H is in fact the soda's own H (README :939's H₂CO₃ decomposition is consistent). Brief-pinned wording, carried through faithfully — noted only for a future wording pass.
- **Info: sci-app canvas-label test scans only the balloon label** (`simulation.rs:981-998`); the new equation labels are not individually scanned. No new exposure: they share the legend column (x = −24) at size 8.0, smaller than the pre-existing legend labels (10–13) in the same column, and the headless render passes.

## Constraints

Files touched: `molecules.rs`, `reaction/mod.rs`, `README.md`, task-7-report.md — matches the brief's file list. No sci-app / sci-viz / lib.rs / progress.md changes observed.
