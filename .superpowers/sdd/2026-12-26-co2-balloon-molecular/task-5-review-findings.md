# Task 5 review findings — Na⁺ 留在溶液里漂 + 图例球/文字分开 + 特写小窗 Na⁺

Reviewer: fresh read-only subagent, 2026-12-26. All commands run by me in this session (no retries needed; the concurrent sound-waves agent had not touched the build during my runs — no `acoustics/` dir existed at check time, and no acoustics/lib.rs/simulation.rs failures appeared).

## Verdict

- **Spec: ✅** — every pinned constant, formula, coordinate, count, phase behavior and test assertion in `task-5-brief.md` is implemented verbatim; no numerical deviations found.
- **Quality: Approved** — 0 Critical / 0 Important / 2 Minor (both informational, no action required).

## Measured numbers (my own runs)

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | clean (exit 0) |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean (no diagnostics) |
| `cargo test --workspace` | **272 passed, 0 failed** — sci-app 34 / sci-core 15 / sci-sims 200 / sci-viz 23 |
| `cargo test -p sci-app co2_balloon` | **2 passed** (`co2_balloon_screen_renders_headlessly_through_full_reaction`, `co2_balloon_label_stays_inside_the_canvas_at_full_inflation`), 32 filtered |
| `cargo test -p sci-sims reaction` | **38 passed** (mod.rs 31 + molecules.rs 7; baseline 37 + 1 new) |

README's 272 (README.md:960) matches my measured workspace total exactly. sci-app's 34 vs progress.md baseline 30 is the concurrent sound-waves work, as the implementer report already disclosed — not a Task 5 discrepancy.

## Pinned items checked (all ✅)

**Na⁺ ions (mod.rs)**
- `struct SodiumIon { pos: Vec3, phase: f32 }` + field `na_ions: Vec<SodiumIon>` — mod.rs:170-175, 221; init in `new()` mod.rs:265; `reset` clears mod.rs:809.
- rng draw order: `react_once` draws the 4 flight-slot draws via `random_slot()` (mod.rs:451) and THEN the ion phase `let ion_phase = self.rng.unit_f32() * TAU` (mod.rs:460) — exactly the pinned order. `pos` = `molecule_pos(converted.pos, converted.phase, self.time)` (mod.rs:447, 462) = the soda's current jittered position. Downstream flight slot values shift as the report notes; I confirmed no test asserts slot values (`five_scoops_all_fly_into_balloon_and_stay_in_it` asserts only `slot.length() <= 0.72 + 1e-3`; `same_seed_same_result` is stream-shift-invariant). Report's claim is accurate.
- Rendering: one sphere per ion, `center = sodium_ion_position(ion, self.time)`, `radius = RADIUS_NA (0.26)`, `color = COLOR_SODIUM`, no bond lines — mod.rs:597-603. Drift formula verbatim: `0.25·sin(t·0.8+φ), 0.25·sin(t·0.7+1.3φ), 0.2·cos(t·0.9+0.7φ)` — mod.rs:722-731.
- Conservation: `sodium_ions_stay_in_solution` (mod.rs:1136-1187) asserts Na-colored sphere count 132 before reaction, 132 after 1 reaction (131 intact + 1 ion), 132 at Done with `na_ions.len()==132`; `five_scoops_is_limited_by_acid` asserts 330 spheres and `na_ions.len()==198` (mod.rs:1320-1326); pre-reaction `molecular_counts_match_stoichiometry` keeps Na==132 (mod.rs:1128). Counting is leak-proof: `atom_spheres` filters `radius < 0.36`, so the 0.40-radius legend Na sphere and the 0.5-radius powder sphere never pollute the counts; Na⁺ (0.26) is counted; no other scene object uses COLOR_SODIUM. Bound: every ion `(x²+y²)^½ ≤ 7.5`, `0.25 ≤ z ≤ 2.9` — consistent with the geometry (base z ∈ [0.55, 2.5] mod.rs:376, radial ≤ 7.2 mod.rs:372, jitter ≤ 0.08, drift ≤ 0.25/0.2 → worst z ∈ [0.27, 2.78]).
- Drift assertion: recorded positions, `run_seconds(0.5)`, at least one ion displacement > 1e-3, all still in bottle — mod.rs:1165-1186. **This test does NOT have Task 4's drift-freeze weakness** (see judgment below).
- METADATA note rewritten — mod.rs:43: "简化的部分：小苏打反应后 Na⁺ 留在溶液里漂（每次反应留下一颗紫色 Na⁺ 离子小球）；柠檬酸失去 3 个酸性 H 后变成柠檬酸根留在溶液里；生成的水不画分子。" The old "Na⁺ 与柠檬酸根省略" phrasing is gone (grep of reaction/ and the co2 README sections finds no stale omission wording; the only remaining "省略" at README.md:735 is the unrelated mitosis sim).

**Legend (molecules.rs)**
- Sphere x = −28.0, label x = −24.0, rows z 24.0/21.8/19.6/17.4, radius 0.40, label size 13.0, y = 0 — molecules.rs:244-262. Test asserts per-row pairing by z, sphere x == −28.0 (1e-6), label x == −24.0 (1e-6), and `label.x − sphere.x == 4.0` (1e-6) — molecules.rs:516-537.

**Inset close-up (molecules.rs)**
- Anchors (±3.2, 0, ±1.5), radius 0.01, alpha 0 — molecules.rs:336-344; bounds test pins x ∈ [−3.21, 3.21], z ∈ [−1.51, 1.51] across 8 in-cycle times + the no-acid preview (1e-4) — molecules.rs:698-715. I verified no drawn atom can exceed the anchor box: the extreme Na⁺ at soda_anchor(1.6, −0.5) + (1.05, −0.55) reaches x = 3.001 / z = −1.401, and the widest acid atoms (H1B/H5B at ±1.70) stay inside.
- `push_deforming_bicarbonate`: Na slides `(0.86, −0.20) → (1.05, −0.55)` linearly in q at FULL radius `RADIUS_NA` — molecules.rs:279-280, 291, 296; dashed Na–O bond drawn only when `q <= 0` — molecules.rs:323-325; H_left/O_left still fade by (1−q) — molecules.rs:297-307, 317-320.
- Phase table in `build_inset_scene`: p<0.15 and 0.15–0.40 unchanged (complete NaHCO₃ incl. Na); 0.40–0.65 deform; 0.65–0.90 CO₂ rises + Na⁺ at `soda_anchor + (1.05, 0, −0.55)` full radius; ≥0.90 acid (hiding `slot` H) + Na⁺ — molecules.rs:359-407. Na⁺ stays at full radius through both late phases (INSET_SCALE 1.35).
- Non-anchor sphere counts pinned and asserted: t=0.12→27 (molecules.rs:572), 0.6→27 (:577), 1.0→26 (:594, plus Na radius == RADIUS_NA·INSET_SCALE at 1e-6 :602, Na position == lerp at 1e-3 :606-618, no dashed line :620, exactly 1 fading O + 1 fading H :623-640), 1.8→24 (:644, Na⁺ at anchor+(1.05,−0.55) full radius :651-659), 2.3→21 (:671), 2.52→27 (:675). `inset_soda_preview_shows_six_atom_bicarbonate` unchanged (6 atoms + 4 anchors).

**sci-app headless tests unchanged vs Task 4 pins**
- camera distance 40 / pitch 0.30 / yaw 0 / target z 13.5 (simulation.rs:871-882, also pinned in the sim's `initial_view` mod.rs:971-980), 20 s loop (1200 × 1/60, :900-902 and :972-974), balloon "67" and "132 / 198 个" (:917-931), inset title (:932-935), 5-scoop label test with 8 px / 0.08-height / 0.2-height thresholds (:978-1034). No Task 5 edits in sci-app.

**README**
- 目录第 16 条: Na⁺ 留在溶液里漂 + 柠檬酸根留下 + 水不画 (README.md:83-96, legend "彩色小球与文字错开" :94); 第十六个模拟段落: "钠不消失——变成紫色的 Na⁺ 离子留在溶液里漂" (:378-379), "图例小球与文字错开不重合" (:372), 小窗 "钠不淡出：变成留在小窗里的紫色 Na⁺ 离子（满半径）" (:389-391); 科学依据: Na⁺ 留在溶液里漂/钠守恒 + 柠檬酸根留下 + 水不画 + 结合成柠檬酸钠不画 (:939-942); coverage list adds 图例间距 4.0 (:996), Na⁺ 守恒 132/330 + 漂动不出瓶 (:1001-1002), 小窗 Na⁺ 满半径滑出 (:1003-1004). All statements match the implementation I read.

## Test non-vacuity (all regressions caught)

- Legend x back to −27/−26.2: all three assertions (sphere x, label x, 4.0 gap) fail at 1e-6 tolerance.
- Inset Na fade restored: t=1.0 radius assertion fails (old fade gives 0.3276 vs pinned 0.351) and the position assertion fails (old Na never leaves (0.86, −0.20)); dropping the late-phase Na⁺ entirely fails the 24 / 21 count assertions.
- Ions dropped: `na_ions.len()==1` fails at runtime (or fails to compile if the field is removed).
- Drift frozen (formula deleted): at Done the ion position depends *only* on `time` and the drift formula — no balloon-radius scaling, no other term — so displacement over the extra 0.5 s would be exactly 0 for all 132 ions and the > 1e-3 assertion fails. Verified there is no confounding motion in that window.
- Anchors back to ±3.01/±1.41: bounds test fails at 1e-4.

## The two implementer notes — judged

- **Note (a): pinned `≤ 7.5` ion bound vs theoretical worst ≈ 7.53 — acceptable.** The value is brief-pinned (the brief's own margin), the layout is deterministic (seed 0's 132 ions never reach it), and even the theoretical worst (~7.2 base + 0.08 jitter + 0.25 drift) stays well inside the actual bottle wall at 8.5, so nothing visually escapes the bottle. A doubled drift amplitude (a plausible regression) would push ions past 7.5 and be caught. No fix needed; worth remembering only if the drift amplitude is ever tuned upward.
- **Note (b): the added parenthetical in the METADATA note — acceptable.** "（每次反应留下一颗紫色 Na⁺ 离子小球）" is factually exact (1 ion per reaction, `COLOR_SODIUM` (168,85,247) purple, one sphere each) and the design spec explicitly grants 文案润色 with terms/numbers unchanged. The "小苏打反应后" prefix likewise clarifies without changing any pinned term.

## Minor findings (no action required)

- **Minor-1 (informational, brief-inherent): radial bound margin.** `sodium_ions_stay_in_solution` mod.rs:1161 asserts `distance <= 7.5` while the geometry allows ≈ 7.53–7.65 in an aligned worst case that the seeded layouts never produce. Same substance as the implementer's note (a); accepted, no code change. Concrete failure scenario if it ever bit: an ion sphere rendering ≤ 0.15 world units outside the 7.5 ring — still ~1.0 inside the glass wall, purely cosmetic.
- **Minor-2 (informational): post-drift "in bottle" bound is the loose one.** mod.rs:1185 re-checks `distance <= 8.5` (bottle half-width) after the drift window; the brief pinned "仍在瓶内" without a number, so this is a valid reading, and the pre-check at ≤ 7.5 plus drift ≤ 0.25 already bounds positions ≤ ~7.7. A stricter 7.5 re-check would be marginally stronger; not worth a round trip.

## Observations (not findings)

- README architecture table's reaction line (README.md:530-533) does not mention Na⁺ drift; the Task 5 brief did not require it and the line remains accurate, so leaving it untouched is consistent with surgical-change discipline.
- `push_deforming_bicarbonate` draws the dashed bond at exactly `q == 0` (p == 0.40), which matches the pinned "only at q ≤ 0"; the t=1.0 assertion (`!any dashed`) samples q ≈ 0.067 where it must be absent.
