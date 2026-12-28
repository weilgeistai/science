# Metal-rust FINAL review findings

- Plan: `docs/superpowers/plans/2026-12-26-metal-rust.md` (T1–T6)
- Spec: `docs/superpowers/specs/2026-12-26-metal-rust-design.md`
- Date: 2026-12-27
- Reviewer: fresh independent final reviewer (read-only on the repo; only this file written;
  independent probes built in `/tmp/metal_probe` against the repo by path dependency)
- Files inspected: `crates/sci-sims/src/metals/{mod.rs,scene.rs,inset.rs}`,
  `crates/sci-sims/src/lib.rs`, `crates/sci-app/src/{home.rs,simulation.rs}`, `README.md`,
  `crates/sci-core/src/{sim.rs,output.rs}`, `crates/sci-viz/src/camera.rs`,
  ledger `progress.md` + all `task-*-report.md` / `task-*-review-findings.md`.

## Verdict: **READY**

All T1–T6 plan requirements are delivered and internally consistent; every task review was
PASS/Approved and the recorded deviations are legitimate (adopted in the ledger, mostly forced by
plan-internal arithmetic contradictions). The full verification triple is green in this review
(fmt exit 0, clippy exit 0, **396 passed / 0 failed**, matching `README.md:1132`). README claims match
code/behavior, including "化学 3 组 / 材料 (Materials)" (`home.rs:287-294`), except for two wording
precision nits noted below. **0 HIGH / 0 MEDIUM release-blocking findings.** There is one new LOW
(stainless: a Chromium corner atom is drawn/counted as rust-coloured for 0–3 s; spec/plan/README
wording says only iron atoms change colour), plus the already-recorded LOW/NIT residuals (hint not
rendered, `film_drift` arrival radius pop, stale comments). None of them breaks a teaching point,
test, invariant, or release criterion; all are one-line follow-ups if strict fidelity is wanted.

---

## 1. Verification run (this review, 2026-12-27)

Command run from `/Users/weltgeist.ai/dev/yzak_adventure/science` (background job, no concurrent
source edits observed during the run; log `/tmp/metal_final_verify.log`):

```
cargo fmt --all -- --check
  → FMT_EXIT=0 (no output)

cargo clippy --workspace --all-targets -- -D warnings
  → Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.16s
  → CLIPPY_EXIT=0 (0 warnings)

cargo test --workspace
  → sci-app  : 39 passed; 0 failed
  → sci-core : 17 passed; 0 failed
  → sci-sims : 295 passed; 0 failed (99.38s)
  → sci-viz  : 45 passed; 0 failed
  → doc-tests: 0 passed (3 targets)
  → TOTAL    : 396 passed; 0 failed; TEST_EXIT=0
```

Targeted re-runs:

```
cargo test -p sci-sims metals        → 36 passed; 0 failed (261 filtered)
cargo test -p sci-app metal_rust     → 4 passed; 0 failed (35 filtered)
cargo test -p sci-app home::tests    → 3 passed; 0 failed (36 filtered)
```

No failures in or outside metal-rust. README count (`README.md:1132` "396 个测试覆盖") matches the
measured 396 exactly. Non-test code in the three metals files contains no
`unwrap(` / `expect(` / `panic!` / `todo!` / `unsafe` (awk scan before `#[cfg(test)]`).

---

## 2. Coverage matrix per task

### T1 — model (`crates/sci-sims/src/metals/mod.rs`)

| Requirement (plan) | Evidence | Status |
|---|---|---|
| `Material` (+ `ALL`, `label`, `crystal_label`, `action_id`, Copy/Clone/PartialEq/Debug) | `mod.rs:73-112` | ✅ |
| `AtomKind`, `LatticeAtom { pos, kind, oxidized }` | `mod.rs:114-136` | ✅ |
| `MetalRustSim` + 13 `pub(crate)` fields, `new`, `Default` | `mod.rs:139-159`, `357-394` | ✅ |
| 14 pinned constants (`CELL_A` 2.2, `CELL_A_FCC` 2.6, `BLOCK_BASE_Z` 0.2, cell dims, `STEEL_INTERSTITIAL_C` 12, `SURFACE_SKIN` 0.35, `OXIDIZE_PER_SEC` [7,12,1], `PASSIVATION_SECS` 3, `RUST_CAP_STAINLESS` 3, `ACID_WINDOW_SECS` 8, `ACID_DISSOLVE_PER_SEC` 20, both hint strings) | `mod.rs:44-60` (extras `61-70` documented) | ✅ |
| BCC generation order: corner grid (i,j,k), then body center; translate center x=y=0, z base 0.2 → 219 Fe | `mod.rs:193-228`; `lattice_counts_are_pinned` (`710-742`) | ✅ |
| Steel: 12 interstitial C at `(i+1)a, j a+a/2, k a+a/2`, `(i+j+k)` even, first 12 lexicographic | `mod.rs:229-247`; same test (219 Fe + 12 C) | ✅ |
| FCC generation: corners 100 → z-faces 64 → y-faces 60 → x-faces 60 = 284 | `mod.rs:254-310`; test | ✅ |
| Cr `idx % 8 == 0` = 36; Ni = 17; Fe = 231 | `mod.rs:311-323`; test `716-719` (Ni rule deviation accepted — see §6) | ✅ |
| `is_surface` (`SURFACE_SKIN`, C excluded) & `surface_len` = 112/112/162 | `mod.rs:176-188`, `334-337`; `surface_len_matches_rule_and_positive` (`744-751`) | ✅ |
| `surface_order`: distance to corner `(-nx·a/2, -ny·a/2, BLOCK_BASE_Z)`, tie by index, deterministic | `mod.rs:343-355`; `oxidation_order_is_deterministic` (`753-766`) | ✅ |
| METADATA byte-exact (id `metal_rust`, Chemistry, `材料 (Materials)`, tags, summary, hint, note, canvas_hint) | `mod.rs:24-34`; script diff vs plan = **identical** | ✅ |
| 4 actions (3 materials + `pour_acid`) with pinned labels/descriptions | `mod.rs:357-376` | ✅ |
| `trigger_action`: material → rebuild/reset; pour: stainless hint + no window; clean iron/steel window + hint; else window, clear hint; unknown → `UnknownAction` | `mod.rs:579-601`; `pour_on_clean_iron_gives_hint`, `pour_on_stainless_gives_hint_and_no_window`, `material_switch_resets_everything`, `unknown_action_is_rejected` | ✅ |
| `step`: guard non-finite/≤0, `dt.min(0.05)`, hint timer, acid window (dissolve 20/s, no rusting), stainless film phase (cap min(3, 1.5% surface)), iron/steel rates, sync oxidation, 0.5 s samples cap 600 | `mod.rs:458-496`, `418-438`; `rusting_progresses_and_conserves_iron`, `steel_rusts_faster_than_iron`, `stainless_passivates_and_caps`, `acid_dissolves_then_rust_resumes`, `non_finite_or_zero_dt_is_ignored`, `chart_samples_every_half_second_and_caps`, `deterministic_same_steps_same_output` | ✅ |
| `reset(seed)` rebuilds current material | `mod.rs:454-456` | ✅ |
| `output()` chart (title "锈蚀百分比 (Rust)", labels, series rgb(178,74,58), ref line 100 "锈满 (full)", y_range (0,105), placeholder when empty) | `mod.rs:498-521`; `chart_samples_every_half_second_and_caps` (`917-946`) | ✅ |
| 5 readouts (材料 / 晶体结构 / 锈蚀百分比 / 表面状态 / 已倒酸) | `mod.rs:522-560`; `default_is_iron_and_reads_pinned` + state assertions in other tests | ✅ |
| `active_actions()` = current material id | `mod.rs:603-605`; `active_actions_reflects_material` (`888-893`) | ✅ |
| 16 pinned tests | all present (`710-993`); 17 + catalog = 18 in mod.rs | ✅ |

### T2 — main scene (`crates/sci-sims/src/metals/scene.rs`)

| Requirement | Evidence | Status |
|---|---|---|
| `pub mod scene;`, `pub const` colours (Fe, rust, C, Cr, Ni, O, H, film, lattice line, label, acid droplet alpha 170) | `mod.rs:22`; `scene.rs:18-38`; `simulation.rs:273` imports them | ✅ |
| `add_scene` pure read | `scene.rs:385-393` | ✅ |
| `initial_view()` yaw 0.5 / pitch 0.28 / distance 42 / target (0,0,7.5) | `mod.rs:607-615`; `camera_preset_is_pinned` (`949-959`); T5 headless test | ✅ |
| Lattice spheres, kind colours, rust recolour, film recolours surface when `film_progress ≥ 3` | `scene.rs:147-174`; `lattice_spheres_pinned_counts_and_colors`, `oxidized_atoms_turn_rust_color`, `passivation_film_colors_surface_when_done` | ✅ (rust-colour bug LOW-1) |
| Unique-edge wireframes 348 / 348 / 235, alpha 30, width 0.06, every cell's 12 edges covered | `scene.rs:180-210`; `cell_wireframes_faint_and_complete` (`607-664`) | ✅ |
| Legend 6 spheres x=-28, labels x=-24, z rows 24…13, r 0.40, size 13, exact texts | `scene.rs:60-67`, `213-227`; `legend_six_atoms_and_labels_separated` (`667-700`) | ✅ |
| Drift: 6 O₂ (spacing 0.6) + 4 H₂O; spawn z∈[9,13], xy ±6; 1.5 u/s; fade at surface 0.4; deterministic; hover +0.6 above film on stainless | `scene.rs:69-99`, `236-364`; `drift_molecules_exist_and_move`, `drift_stops_at_film_on_stainless`, `drift_speed_is_pinned_at_1_5_units_per_second`, `water_hydrogens_are_visible_around_oxygen`, `drift_respawn_fades_to_zero_on_both_sides` | ✅ (radius pop LOW-2) |
| Acid droplets: exactly 3, top-down loop `(time·3 + i)`, only in window | `scene.rs:367-382`, `390-392`; `acid_droplets_appear_in_window` | ✅ |
| 9 pinned tests + 3 extra | scene.rs 12 tests + `camera_preset_is_pinned` | ✅ |

### T3 — inset close-up (`crates/sci-sims/src/metals/inset.rs`)

| Requirement | Evidence | Status |
|---|---|---|
| `INSET_CYCLE_SECS = 2.4`, `INSET_LOOP_SECS = 7.2`, `build_inset_scene(sim, t_inset)` | `inset.rs:26-28`, `271-281` | ✅ |
| Selection: stainless → passivation; iron/steel acid window → derusting; else rusting | `inset.rs:108-116`; `inset_cycle_selection_follows_state` | ✅ |
| Rusting loop: 1 Fe + O₂ + H₂O; Fe turns rust on contact | `inset.rs:54-59`, `200-208`; `rusting_cycle_shows_iron_oxidizing` | ✅ |
| Passivation loop: 2 Cr + 3 O cluster + O₂ bounce | `inset.rs:63-80`, `211-234`; `passivation_cycle_shows_film_and_bounce` | ✅ |
| Derusting loop: 2 rust Fe + 3 O + 3 H⁺; 3 H₂O scatter, 2 Fe metallic retreat | `inset.rs:84-97`, `237-268`; `acid_cycle_shows_h_plus_dissolving_rust` | ✅ |
| Pinned titles byte-exact (3) | `inset.rs:31-33`; `inset_titles_are_pinned` | ✅ |
| Transparent anchors ±4.0/±2.0 r 0.01 alpha 0, stable bounds x∈[-4.01,4.01] z∈[-2.01,2.01] | `inset.rs:42-45`, `155-161`; `inset_bounds_are_stable_across_phases` | ✅ |
| Self-driven clock (`self.time`), loop 7.2 = 3×2.4 | `mod.rs:563-567`; `inset_titles_are_pinned` (`612-620`) | ✅ |
| Respawn fade to 0 both sides (Task 3 extra fix) | `scene.rs:266-297`; `drift_respawn_fades_to_zero_on_both_sides` | ✅ |
| 6 pinned tests | all present (`381-621`) | ✅ |

### T4 — catalog + home.rs

| Requirement | Evidence | Status |
|---|---|---|
| `catalog()` inserts `metals::descriptor()` after `reaction::descriptor()` | `crates/sci-sims/src/lib.rs:49-50` (metals = 5th of 18) | ✅ |
| `descriptor()` | `mod.rs:37-42` | ✅ |
| Pinned catalog test (id/subject/branch/prev id `co2_balloon`/factory metadata) | `mod.rs:976-992` | ✅ |
| `home.rs` chemistry 2 → 3 groups, group 3 `材料 (Materials)` → `metal_rust` | `home.rs:287-294`; `home::tests` 3 passed | ✅ |

### T5 — headless UI tests (`crates/sci-app/src/simulation.rs`)

| Test | Evidence | Status |
|---|---|---|
| `metal_rust_screen_renders_headlessly_through_rusting` (20 s, spheres ≥ 261, rust > 100, pct ≠ 0 %) | `simulation.rs:1129-1176` | ✅ |
| `metal_rust_camera_preset_applies_headlessly` (yaw 0.5 / pitch 0.28 / dist 42 / target (0,0,7.5)) | `simulation.rs:1178-1207`; default camera is (0.6, 0.22, 116, z=31) (`sci-viz/src/camera.rs:45-57`) → non-vacuous | ✅ |
| `metal_rust_acid_derust_renders_headlessly` (rust before > 40, after fewer, `已倒酸` "1 份") | `simulation.rs:1209-1272` | ✅ |
| `metal_rust_stainless_passivates_headlessly` (state 钝化膜完好, film > 50, inset title contains 钝化特写) | `simulation.rs:1274-1316` | ✅ |
| Existing tests untouched | sci-app 35 → 39 (+4), 35 filtered in targeted run | ✅ |

### T6 — README

| Requirement | Evidence | Status |
|---|---|---|
| 18 simulations + TOC item 18 (corrected close-up wording) | `README.md:7`, `106-110` | ✅ |
| Run notes "第十八个模拟「金属与生锈」" | `README.md:450-488` | ✅ |
| Architecture `metals` block after `reaction` | `README.md:634-636` | ✅ |
| Science section "### 金属与生锈（晶体结构与钝化）" | `README.md:1084-1117` | ✅ |
| Coverage-list metal entry + chemistry grouping updated to 3 groups | `README.md:1193`, `1209-1222` | ✅ (minor overclaim LOW-4) |
| Test count = measured 396 | `README.md:1132`; measured 396 | ✅ |
| Numbering decision (sound_waves 17 / metal_rust 18) | `task-6-report.md` §编号决策; README TOC is append-order (already mixed subjects) | ✅ documented |

---

## 3. Findings by severity

### HIGH
None.

### MEDIUM
None blocking.

### LOW

#### LOW-1 (new) — Stainless: a **Chromium** atom is drawn and counted as rust-coloured during 0–3 s film formation
- Evidence:
  - `crates/sci-sims/src/metals/mod.rs:176-188` — `is_surface` admits **all non-carbon** atoms, so stainless `surface_order` (`mod.rs:343-355`) includes Cr/Ni.
  - `crates/sci-sims/src/metals/mod.rs:313-323` — FCC index 0 (corner `(-5.2, -5.2, 0.2)`) is **Chromium**.
  - `crates/sci-sims/src/metals/scene.rs:147-163` — `atom_color` returns `COLOR_FE_RUST` for any `atom.oxidized` atom (film check only applies once `film_progress ≥ 3`), regardless of `AtomKind`.
- Independent probe (`/tmp/metal_probe`, path dep on repo `sci-sims`), stainless at 0.05 s steps:
  ```
  t=1.00s rust_spheres=1 (Cr-kind=1 Ni-kind=0) film=0   pct="1 %" state="成膜中"
  t=1.50s rust_spheres=1 (Cr-kind=1 Ni-kind=0) film=0   pct="1 %" state="成膜中"
  t=2.00s rust_spheres=2 (Cr-kind=1 Ni-kind=0) film=0   pct="1 %" state="成膜中"
  t=2.50s rust_spheres=2 (Cr-kind=1 Ni-kind=0) film=0   pct="1 %" state="成膜中"
  t=3.00s rust_spheres=2 (Cr-kind=1 Ni-kind=0) film=0   pct="1 %" state="成膜中"
  t=3.05s rust_spheres=0 (Cr-kind=0 Ni-kind=0) film=162 pct="1 %" state="钝化膜完好"
  t=6.00s rust_spheres=0 (Cr-kind=0 Ni-kind=0) film=162 pct="1 %" state="钝化膜完好"
  ```
  So from t≈1.0 s to t≈3.0 s the blue Cr corner atom turns red-brown (at t=1–2 s it is the *only*
  "rusted" atom; 1 Cr + 1 Fe at 2–3 s); after the film forms all 162 surface atoms are `COLOR_FILM`
  and rust-colour count is 0 (Review Focus 4 satisfied).
- Why it is not blocking: limited to 1 of 284 atoms for ≤ 2 s on one material; the plan's own
  `surface_len`/`surface_order` rule explicitly includes all metal atoms (C excluded), which creates
  the ambiguity; readout (`1 %`) and visual stay consistent; the teaching outcome ("stainless barely
  rusts, then teal film stops it") is unaffected; no test is wrong.
- Spec/README drift:
  - Spec `2026-12-26-metal-rust-design.md:60` "表面**铁**原子按确定性顺序逐个氧化".
  - Plan `2026-12-26-metal-rust.md:219-220` scene rule: "Fe 未锈 `COLOR_FE`、锈 `COLOR_FE_RUST`；C/Cr/Ni 各配色"
    → an oxidized Cr should keep `COLOR_CR`.
  - `README.md:462` "生锈只把铁原子**变色**" is therefore not strictly true for stainless 0–3 s.
- Suggested one-line follow-up: restrict `oxidation_order` to `AtomKind::Iron` (then the 2.43 cap
  shows 2 Fe rust atoms and the readout stays "1 %"; update `rule_surface_order` in the test helper
  accordingly and add a mid-film stainless test), or at minimum gate `COLOR_FE_RUST` on
  `atom.kind == AtomKind::Iron` in `scene.rs:154` (+ test). No change to counts/caps required by the
  plan if only the colour is gated.

#### LOW-2 (recorded, task-3 LOW-1) — `film_drift` radius pops to 1.0 on arrival at the hover point (stainless, t≈3.05–3.15 s)
- `crates/sci-sims/src/metals/scene.rs:317-334`: the `t_rel < travel` branch applies
  `film_scale + (1 - film_scale) * grow` (`:322-323`), but the arrived branch returns scale `1.0`
  (`:333`), bypassing `grow`. If `travel < FADE_SECS` and `film_scale < 1`, radius snaps to 1.0 at
  arrival.
- Probe (stainless O sphere radii, world units; base radius 0.30):
  ```
  t=3.00s [0.0044, 0.0384, 0.0725×2, 0.1066×2, 0.2010×2, 0.2711×2, 0.3×6]
  t=3.05s [0.0340, 0.0646, 0.0953×2, 0.1259×2, 0.2109×2, 0.3×8]
  t=3.10s [0.0635, 0.0908, 0.1180×2, 0.1453×2, 0.2208×2, 0.3×8]
  t=3.15s [0.2307×2, 0.3×14]
  ```
  Matches the T3 review's exact per-slot computation (`task-3-review-findings.md:173-189`): slots
  0/3/6/9 snap 0.527/0.444/0.361/0.277 → 1.0, slots 1/4 0.810/0.911 → 1.0. Position and 1.5 u/s speed
  are continuous; it happens once per stainless run during 0.1 s.
- Not blocking. Suggested one-line fix (same as T3 review): return
  `(center + offset, film_scale + (1.0 - film_scale) * (t_rel / FADE_SECS).clamp(0.0, 1.0))` in the
  arrived branch too, plus a radius-continuity assertion across `travel`.

#### LOW-3 (recorded) — `MetalRustSim.hint` is never displayed by sci-app (spec↔plan gap)
- `mod.rs:59-60`, `148`, `586-597` set `HINT_NO_RUST` / `HINT_STAINLESS` with a 4 s timer; `step`
  expires it (`mod.rs:464-471`). Nothing renders it: `SimOutput` has no dynamic hint field
  (`crates/sci-core/src/output.rs:262-276`); the side panel shows only static `meta.hint`
  (`crates/sci-app/src/simulation.rs:113`) and `meta.note` (`:127-129`); `ActionBar` returns only the
  clicked id. The spec's builder-check #3 (`spec:42-45`) and 特写/酸 section (`spec:70-71`) mention a
  提示 text, but no plan task assigned rendering it and Task 5 forbids changing sci-app except tests.
- Mitigation already in place: `README.md:470-474` deliberately does not claim a popup/toast; the
  observable feedback is still adequate — clean-iron pour opens the 8 s window (acid droplets appear,
  readout "酸抑制生锈", 已倒酸 +1); stainless pour increments 已倒酸 and leaves the film/inset
  untouched while the static `meta.note` explains citric acid inertness.
- Not blocking; it is a plan/spec channel gap, not an implementation defect. Optional follow-up:
  surface `hint` via a readout or side-panel line if a dynamic hint channel is ever added to sci-core.

#### LOW-4 (new, minor) — Test-coverage wording overclaims / small unpinned branches
- The 1.5 % stainless cap is implemented (`mod.rs:481-484`) but not numerically pinned:
  `stainless_passivates_and_caps` (`mod.rs:808-820`) asserts only `rusted ≤ 3.0` and "unchanged
  after 20 s"; removing `STAINLESS_SURFACE_FRACTION_CAP` leaves `rusted = 3.0 ≤ 3.0` and still passes
  (also noted by T1 review INFO-3). `README.md:1212` lists "≤ 表面 1.5 %" among covered items and
  `README.md:1103` states 1.5 %; code is correct, only the pin is missing. One-line addition:
  `assert!(sim.rusted <= sim.surface_len as f64 * 0.015)`.
- The hint timer expiry (4 s) has no test (`mod.rs:464-471`); `pour_on_stainless...` compares
  `film_progress` with the plain run but not `rusted`.
- `README.md:462` "生锈只把铁原子变色" (see LOW-1).
- `README.md:467` "读数约 1 %" is **verified correct**: probe shows `"1 %"` at cap (2.43/162 = 1.5 %
  but the f64 accumulation yields ≈1.4999999999999998, formatted `{:.0}` → `"1 %"`). No fix needed.

### NIT

- **NIT-1** — `crates/sci-sims/src/metals/mod.rs:13`: stale module doc "The inset close-up is Task 3."
  (now `inset.rs`; recorded since T3 NIT-1).
- **NIT-2** — `mod.rs:54` comment "（约 1.4%）" vs effective 1.5 % (162 × 0.015 = 2.43); `mod.rs:789`
  comment "171 表面原子 ÷ 12 原子/s ≈ 14.25 s 锈满" vs actual `surface_len = 112` (9.33 s). Comments
  only; test passes.
- **NIT-3** — `crates/sci-app/src/home.rs:293-294`: group length not asserted (`chemistry[2].1` has
  one card; a second accidental Materials card would not fail the group assertion). Recorded T4 LOW.
- **NIT-4** — `crates/sci-sims/src/metals/inset.rs:48-51`: local copies of `O2_SPACING` /
  `WATER_H_X` / `WATER_H_Z` duplicate `scene.rs:87-91` (values match; recorded T3 NIT-2).

### INFO

- **INFO-1 (spec internal contradiction, resolved by plan)** — Spec builder-check #1 (`spec:30-35`)
  promised "特写小窗放单个晶胞 BCC 8 角 + 体心 vs FCC 8 角 + 6 面心" + "headless 断言单晶胞角/面心
  原子数", while the spec's own 特写小窗 section (`spec:74-78`) and plan T3 (`plan:255-287`) specify the
  three chemistry loops. Implementation follows the plan's T3 and spec's 特写小窗 section; the
  `README.md:107` wording was aligned in T6 (`task-6-report.md:50-53`). Stale "单晶胞特写" text remains
  in `plan:20`, `plan:351`, `spec:30`, `spec:35` (documentation only). The "three lattices clearly
  distinguishable" criterion is still met via BCC/FCC wireframe geometry, atom positions, Cr/Ni colors,
  5×5×3 vs 4×4×3 cells, and the pinned 晶体结构 readout; it would be stronger with a unit-cell inset if
  ever desired.
- **INFO-2 (numbering)** — `README.md` uses sound_waves = 17, metal_rust = 18 (title "第十八个模拟"),
  matching `task-6-report.md` §编号决策, `task-10-report.md` D4, and the catalog order (metals 5th,
  acoustics 10th; neither supports 17). Plan Goal/spec still say "第 17 个" — documented deviation,
  consistent README, no action needed.
- **INFO-3 (accepted plan deviations)** — all recorded and independently confirmed:
  Ni rule (plan's `idx % 16 == 8 ⊂ idx % 8 == 0` contradiction → non-Cr rank every 15 = exactly 17,
  `mod.rs:64-68`, `311-323`); unique-edge wireframes 348/235 (`scene.rs:180-210`; 5·6·4+6·5·4+6·6·3=348,
  4·5·4+5·4·4+5·5·3=235; plan corrected); acid-droplet alpha 170 (`scene.rs:38`); water H offsets
  ±0.30/0.16 (`scene.rs:89-91`); film-drift re-based to `time - PASSIVATION_SECS` (`scene.rs:306-335`);
  non-pinned constants documented.
- **INFO-4 (film completes at ≈3.05 s under 0.05 s probe steps)** — float sum of 0.05×60 is
  2.9999999999999996 (< 3.0), so probe shows "成膜中" at t=3.00 s and "钝化膜完好" at 3.05 s; with the
  app's 1/120 substeps it completes at 3.0000…; "约 3 秒" in README/plan is accurate.
- **INFO-5 (tests are non-vacuous)** — independent review mutation evidence already exists in
  T2/T3/T5 reviews; this review additionally confirmed: camera preset differs from default; probe
  confirmed rust/film counts and readout; `drift_respawn...` checks exact fade boundaries for all 10
  molecules × 3 cycles; `water_hydrogens...` checks visible protrusion > 0.20 u; wireframe test checks
  unique count + every cell's 12 edges + endpoints on grid; `inset_bounds...` checks 8 phases per
  state + 7.2 s period; T5 acid test measures 45 → 0 rust spheres and "1 份".

---

## 4. README ↔ code behavior audit (spot checks)

| README claim | Code / measured | Match |
|---|---|---|
| 18 simulations, catalog 18 entries | `catalog()` 18 descriptors; 39 app tests pass | ✅ |
| TOC item 18 "右上角特写小窗按状态循环演示生锈 / 钝化 / 除锈" | `inset.rs:108-116` | ✅ |
| Camera yaw 0.5 / pitch 0.28 / distance 42 / target (0,0,7.5) → legend row 1 ≈ top edge | `mod.rs:607-615`; projection calc gives legend top at ≈0.94 of half-height (in frame), block centered | ✅ |
| 4 buttons, material highlighted, switch resets everything, pour acid momentary | `active_actions` `mod.rs:603-605`; `rebuild` `397-410` | ✅ |
| Lattice counts 219 ; 219+12C ; 284 = 231Fe+36Cr+17Ni | `mod.rs:710-720`; probe (36/17/231 + legend) | ✅ |
| Wireframes unique edges alpha 30 | `scene.rs:34`, `180-210`; test | ✅ |
| Legend x −28 / −24 spacing 4.0; six texts | `scene.rs:54-67`; test | ✅ |
| Rates: steel 12/s ≈9 s, iron 7/s ≈16 s, stainless 1/s capped min(3, 1.5%) ≈2.4 atoms, readout ≈1 % | `mod.rs:52-55`, `477-492`; 112/12=9.33, 112/7=16.0; probe readout "1 %" | ✅ |
| Film ~3 s, readout 成膜中 → 钝化膜完好, O₂/H₂O hover +0.6 | `mod.rs:477-485`, `528-533`; `scene.rs:306-335`; probe | ✅ |
| 8 s acid window 3 phases, 20/s, droplets 3, clean-iron window, stainless no window | `mod.rs:472-476`, `585-598`; `scene.rs:367-382`; tests | ✅ |
| Inset 3 × 2.4 s cycles + exact titles | `inset.rs:26-33`, `108-116`; tests | ✅ |
| 5 readouts + 6 surface states | `mod.rs:522-560` | ✅ |
| Chart 0–105, ref 100, 0.5 s sample, 600 cap | `mod.rs:61-62`, `426-438`, `506-521`; test | ✅ |
| Teaching simplifications | `metals/mod.rs:32` note; README §教学简化 | ✅ |
| Test count 396 | measured 396 | ✅ |
| Chemistry menu 3 groups (溶液, 化学反应, 材料 (Materials)) | `home.rs:287-294`; `home::tests` 3 passed | ✅ |
| "生锈只把铁原子变色" | stainless 0–3 s turns 1 Cr atom rust-coloured | ⚠️ LOW-1 (wording) |
| Coverage "≤ 表面 1.5 %" pinned | code correct; test pins only ≤ 3 | ⚠️ LOW-4 (wording) |
| No audio dependency claim | `sound()` default None; no new deps in `crates/sci-sims/Cargo.toml` | ✅ |

---

## 5. Release-blocking assessment of recorded residuals

| Residual | Blocking? | Reason |
|---|---|---|
| `MetalRustSim.hint` not rendered by sci-app | **No** | No dynamic hint channel exists in `SimOutput`; plan pinned only the model field; README does not claim a prompt; acid count/window/droplets/readouts/note still communicate outcome. Spec↔plan gap. |
| `mod.rs:13` stale doc "The inset close-up is Task 3." | **No** | Comment only. |
| `task-3 LOW-1` `film_drift` grow jump | **No** | Radius-only pop on 1–4 small drift spheres for one frame at ~3.1 s, once per stainless run; positions and speed continuous; no test/spec assertion violated; one-line fix available. |
| `mod.rs:54` 1.4 % / `mod.rs:789` 171 comment drift | **No** | Comments only. |
| `home.rs` Materials group length unasserted | **No** | Single card; catalog test pins `metal_rust` and order; mutation would still be caught by catalog/home ids. |
| Plan/spec stale "单晶胞特写" text | **No** | Plan T3 + spec 特写小窗 section + README all align on three chemistry loops; recorded in T6 report. |
| Numbering 17 vs 18 | **No** | Documented decision, internally consistent README + sound-waves T10; 4-line change if ever reversed. |

---

## 6. Recommended (optional, non-blocking) follow-ups

1. Gate rust colour / oxidation order to iron atoms on stainless (LOW-1) and add a mid-film
   stainless test (e.g., at 2 s: rust spheres are Fe only; Cr corner stays `COLOR_CR`); update
   `README.md:462` if left as is.
2. Apply `grow` in the `film_drift` arrived branch (LOW-2) + radius-continuity test.
3. Pin the 1.5 % cap numerically in `stainless_passivates_and_caps` (LOW-4).
4. Fix stale comments: `mod.rs:13`, `mod.rs:54`, `mod.rs:789`; optionally assert the Materials group
   length in `home.rs`.
5. If a dynamic hint channel is ever added to `SimOutput`, render `MetalRustSim.hint`.
