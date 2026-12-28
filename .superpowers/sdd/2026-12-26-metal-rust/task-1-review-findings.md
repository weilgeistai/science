# Task 1 review findings — metals 模型（material / lattice / rust-acid-passivation / actions / readouts / chart）

Reviewer: fresh independent reviewer · Files on disk (science/ 无 git) · Date 2026-12-26
Scope reviewed: `crates/sci-sims/src/metals/mod.rs` (944 lines) + `crates/sci-sims/src/lib.rs` (1 line) vs
`docs/superpowers/plans/2026-12-26-metal-rust.md` Task 1 + implementer report deviations 1–6.

## Verdict: PASS

Task 1 conforms to the plan's pinned surface on every axis I could measure. The two plan bugs found by
the implementer are real and their resolutions are correct (independently verified by arithmetic, below).
Measured: fmt clean, clippy `-D warnings` clean, `cargo test -p sci-sims metals` → **16 passed; 0 failed**
(233 filtered), `cargo test --workspace` → **322 passed** (sci-app 35 / sci-core 15 / sci-sims 249 / sci-viz 23)
= baseline 306 + 16, matching the report.

## Per-finding

| # | Severity | Location | Finding |
|---|---|---|---|
| 1 | **LOW** (scope) | `metals/mod.rs:33-39` | `pub fn descriptor()` is implemented in Task 1, but the plan assigns `descriptor()` to Task 4 ("Modify metals/mod.rs — pub fn descriptor() + catalog 测试"). Harmless: it is a `pub` fn in a `pub` module (no dead_code warning; clippy clean) and `catalog()` in `lib.rs` does **not** reference it, so Task 4's catalog ordering is untouched. However it is ahead-of-scope and **not recorded** in the report's deviation list. Ruling: benign; Task 4 must still add the catalog test + home.rs grouping. |
| 2 | INFO | `mod.rs:744-747` | `oxidation_order_is_deterministic` asserts the head of `surface_order` is *a* surface atom, not literally that it is *the nearest-to-corner* one (plan outline wording). Coverage is nonetheless adequate: the same test asserts bitwise equality with `rule_surface_order`, which sorts by the corner distance. |
| 3 | INFO (plan-level gap, not implementer error) | `mod.rs:790-802` | `stainless_passivates_and_caps` pins `rusted ≤ 3.0` per the plan's own assertion outline. The 1.5%-of-surface cap alone is not numerically pinned: removing `STAINLESS_SURFACE_FRACTION_CAP` would leave `rusted = 3.0 ≤ 3.0` and still pass. Removing *both* caps fails the test. Effective cap is 2.43 atoms (162 × 0.015), 1.5% — consistent with Review Focus 1's intent (small, bounded, never rises). |
| 4 | INFO | `mod.rs:518-524` | 「表面状态」uses `rusted > 0.0` where the plan text says "dissolved>0". Behaviorally equivalent in every reachable state (dissolution only progresses while `rusted > 0`; clean-iron window shows 酸抑制生锈 as the plan's fallback intends). No action needed. |
| 5 | INFO | `mod.rs:640-668` | Test helper `cell_dims` shadows the crate fn of the same name (identical body), and `rule_surface_len`/`rule_surface_order` restate the same formula as `is_surface`/`oxidation_order` — "independent recalculation" shares the rule by construction. Adequate pinning (counts/order of the real generator are still compared bit-for-bit), noted for honesty. |
| 6 | INFO | `mod.rs:51, 476` | Comments keep the plan's 「约 1.4%」 wording while the effective cap is 1.5% (2.43/162). Deliberate (plan text preserved verbatim); deviation 6 in the report documents that the formula wins. No code change needed. |

No HIGH/MEDIUM findings. Non-test code has no unwrap/expect/panic/todo (only `ParamSet::new(..).unwrap_or_default()`,
allowed by the crate lints; clippy `-D warnings` confirms).

## Per-deviation ruling

**Deviation 1 — plan's Ni rule (plan bug). Plan bug CONFIRMED; resolution ACCEPTED.**
Independent arithmetic over 284 atoms:
- Literal subset relation: every `idx % 16 == 8` index (8, 24, …, 280) satisfies `idx % 8 == 0` → the plan's
  "否则 idx % 16 == 8" branch is unreachable whenever Cr is checked first.
- No priority ordering can hit the pinned counts: Cr-first gives **Cr 36 / Ni 0 / Fe 248**; Ni-first gives
  **Cr 18 / Ni 18 / Fe 248**. Pinned 36/17/231 is unreachable from the literal text — the plan is
  self-contradictory, as the implementer claims.
- Implementer's rule as coded (`mod.rs:308-320`): Cr = `idx % 8 == 0` → indices {0, 8, …, 280} = **exactly 36**;
  Ni = every 15th **non-Cr** atom → non-Cr atoms = 248 (ranks 0…247), ranks {0, 15, …, 240} = **exactly 17**
  (the `nickel < 17` cap never binds since rank 255 > 247); Fe = 248 − 17 = **231**; total 284. Deterministic
  (pure function of generation order, no rng). Reproduced by independent Python arithmetic and pinned by
  `lattice_counts_are_pinned` asserting `(Fe, C, Cr, Ni) == (231, 0, 36, 17)` and `atoms.len() == 284`.

**Deviation 2 — `surface_order` as pub(crate) field. ACCEPTED.** The plan's lattice section names the
`surface_order` rule and requires determinism tests, but omits it from the pinned field list; exposing it
pub(crate) is the only way tests (and T2's oxide-coloring) can read it.

**Deviation 3 — extra constants. ACCEPTED.** Each is forced by pinned plan text: 0.015 (「1.5% 上限」),
HINT_SECS 4.0 (「Some((HINT_…, 4.0))」), SAMPLE_DT 0.5 / SAMPLE_CAP 600 (采样规则), ACTION_POUR_ACID
(pinned id `pour_acid`), STAINLESS_NICKEL 17 / NICKEL_SPACING 15 (deviation 1 mechanism),
COLOR_RUST_SERIES rgb(178,74,58) (pinned in plan), COLOR_REFERENCE rgb(148,163,184) (unpinned; follows
reaction precedent — the only genuinely free choice, cosmetic).

**Deviation 4 — `cell_dims`/`is_surface` pub(crate). ACCEPTED.** Task 2's spec says 「表面判定复用 T1 规则」;
both are used inside Task 1 itself, no dead code, no `#[allow]`.

**Deviation 5 — lib.rs position. ACCEPTED (plan bug).** Actual module list in `lib.rs:16-27` is acoustics,
biology, circuits, earth, fire, flow, **geometry**, **metals**, mixtures, reaction, space, water — strictly
alphabetical, so `metals` correctly lands between `geometry` and `mixtures`; the plan's "flow 之后" skipped
that `geometry` precedes `metals` alphabetically. `pub mod metals;` is at line 23, exactly there, and
`catalog()` is untouched (registration is Task 4).

**Deviation 6 — 1.4% vs 1.5%. ACCEPTED.** min(3.0, 162 × 0.015) = **2.43 atoms = 1.5%** of surface; the
plan's own constant comment (约 1.4%) is inconsistent with its own step formula. Implementation follows the
formula; Review Focus 1's teaching point (small bounded cap, never rises) is preserved.

## Checked items (all conform)

- **Constants** (14 pinned, verbatim): CELL_A 2.2 / CELL_A_FCC 2.6 / BLOCK_BASE_Z 0.2 / IRON_CELLS [5,5,3] /
  STEEL_CELLS [5,5,3] / STAINLESS_CELLS [4,4,3] / STEEL_INTERSTITIAL_C 12 / SURFACE_SKIN 0.35 /
  OXIDIZE_PER_SEC [7.0,12.0,1.0] / PASSIVATION_SECS 3.0 / RUST_CAP_STAINLESS 3.0 / ACID_WINDOW_SECS 8.0 /
  ACID_DISSOLVE_PER_SEC 20.0 / HINT_NO_RUST + HINT_STAINLESS strings — all byte-identical to plan.
- **Lattice generation**: BCC corners 6·6·4=144 + body 5·5·3=75 = **219 Fe**, corner grid then body centers,
  lexicographic, translated so block center x=y=0 / z base 0.2; steel adds **12 C** at body-center + (a/2,0,0)
  on (i+j+k)-even cells, first 12 in dictionary order; FCC corners 5·5·4=100 + z-faces 4·4·4=64 + y-faces
  4·5·3=60 + x-faces 5·4·3=60 = **284**, in corner→z→y→x order.
- **Surface rule** (`mod.rs:173-185`): exact SURFACE_SKIN predicate (|x|,|y| ≥ n·a/2 − 0.35, z ≤ base+0.35,
  z ≥ base+nz·a−0.35), C excluded. Measured surface_len: iron **112** (hand-checked: 144−4·4·2 interior),
  steel **112** (C excluded), stainless **162** (hand-checked: corners 82 + z-faces 32 + y-faces 24 + x-faces 24).
- **Oxidation order** (`mod.rs:340-352`): distance to block corner via `total_cmp`, tie by index — deterministic,
  no rng; test asserts bitwise reproduction across two constructions.
- **step dynamics**: guards (non-finite/≤0 ignored, dt.min(0.05)) → time += dt → hint timer (decrement, clear at
  ≤0) → acid window (acid_left = max(0, −dt); dissolve = min(20·dt, rusted); rusting suppressed) → stainless
  film period (film_progress += dt; rusted = min(min(rusted + 1·dt, 3.0), 1.5%·surface) = 2.43 effective; frozen
  after film) → iron/steel `rusted = min(rusted + rate·dt, surface_len)` → `sync_oxidation` (colors only,
  conservation) → 0.5 s sampling (grid-snapped x; 600 cap drop-oldest; grid never skipped since dt ≤ 0.05).
- **Actions**: 3 material buttons with pinned ids/labels/descriptions + `pour_acid` (label 「倒一些酸」, pinned
  description). Material id → full rebuild (time 0, rusted 0, film 0, acid 0, pours 0, hint None, samples
  cleared, lattice regenerated). pour_acid: stainless → hint only, **no window** (acid_left stays 0); clean
  iron/steel → window **and** HINT_NO_RUST; else window + hint cleared; unknown id → `SimError::UnknownAction`.
- **active_actions()** = `vec![current material action_id()]` — matches trait signature
  (`sci-core/src/sim.rs:87`).
- **output()**: `Scene3D::default()`, `inset: None`; chart title 「锈蚀百分比 (Rust)」 / x 「时间 (s)」 /
  y 「锈蚀 (%)」, series name 「锈蚀 (%)」 color rgb(178,74,58), reference 100 「锈满 (full)」, y_range (0.0, 105.0),
  placeholder [(0,0);2] when empty; 5 readouts with pinned labels 「材料」「晶体结构」「锈蚀百分比」「表面状态」
  「已倒酸」 and pinned formats (`{:.0} %`, `{:.0} %`=「0 %」initially, `{}` 份). 「表面状态」 strings are exactly the
  plan's metals set: 未生锈 / 生锈中 / 除锈中 / 酸抑制生锈 / 成膜中 / 钝化膜完好 (the 待加料/反应推进中/匀速滑行/
  到达终点 strings belong to the cart sim, not this one — confirmed against the plan's readout rule).
- **METADATA byte-exact**: all 9 fields (id/title/subject/branch/tags/summary/hint/note/canvas_hint) compared
  programmatically against the plan block — identical, including subscripts Fe₂O₃/Cr₂O₃/H⁺/C₆H₈O₇ and fullwidth
  punctuation.
- **Trait surface**: no `sound()` override (trait default `None`, `sci-core/src/sim.rs:80`), no `initial_view`
  override (default `None`, `sim.rs:71`) — correctly deferred to Tasks 2/3. `descriptor()` exists (finding #1)
  but is not registered in `catalog()`.
- **Test integrity**: all 16 plan tests present with pinned names (`lattice_counts_are_pinned`,
  `surface_len_matches_rule_and_positive`, `oxidation_order_is_deterministic`, `default_is_iron_and_reads_pinned`,
  `rusting_progresses_and_conserves_iron`, `steel_rusts_faster_than_iron`, `stainless_passivates_and_caps`,
  `acid_dissolves_then_rust_resumes`, `pour_on_clean_iron_gives_hint`, `pour_on_stainless_gives_hint_and_no_window`,
  `material_switch_resets_everything`, `active_actions_reflects_material`, `unknown_action_is_rejected`,
  `non_finite_or_zero_dt_is_ignored`, `chart_samples_every_half_second_and_caps`,
  `deterministic_same_steps_same_output`).
- **Non-vacuity spot-checks** (by hand from the constants): rate swap → steel 21.4% vs iron 12.5% at 2 s →
  `steel_rusts_faster_than_iron` fails; zeroed rates → 100%-by-18 s assertion fails; suppression removed →
  clean-iron pour gains 7 atoms in 1 s (6.25%) instead of 0% → fails; window never ends → rise-after-window
  assertion (t=14.0 > 12.5) fails; both caps removed → unbounded rust → `stainless_passivates_and_caps` fails
  (only the 1.5% cap alone is unpinned — finding #3); switch not resetting samples/pours → reset test fails.
- **Scope**: `metals/` contains only `mod.rs` (35,346 bytes) — no scene.rs/inset.rs; `lib.rs` change is exactly
  the one `pub mod metals;` line, catalog order untouched; no co2_balloon/acoustics edits attributable to this
  task (acoustics files are the concurrent sound-waves plan's territory per progress.md).

## Measured numbers

- `cargo fmt --all -- --check` → clean.
- `cargo clippy --workspace --all-targets -- -D warnings` → clean (Finished, no diagnostics).
- `cargo test -p sci-sims metals` → **16 passed; 0 failed** (233 filtered out).
- `cargo test --workspace` → **322 passed; 0 failed** (35 + 15 + 249 + 23) = baseline 306 + 16, as reported.
- Lattice counts: iron 219 Fe; steel 219 Fe + 12 C; stainless 284 = Cr 36 + Ni 17 + Fe 231.
- surface_len: 112 / 112 / 162; stainless effective cap 162 × 1.5% = 2.43 atoms (RUST_CAP 3.0 = 1.85% not binding).
