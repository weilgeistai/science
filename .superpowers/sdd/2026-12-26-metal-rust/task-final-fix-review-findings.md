# Metal-rust final follow-up fix review findings (LOW-1 / LOW-2 / LOW-4)

- Date: 2026-12-27
- Reviewer: fresh independent reviewer (read-only on the repo; only this file written;
  probes/mutations built under `/tmp/metal_fix_probe` and `/tmp/metal_fix_mut` copies, repo
  source untouched)
- Scope reviewed: `crates/sci-sims/src/metals/mod.rs`, `crates/sci-sims/src/metals/scene.rs`
  against `task-final-review-findings.md` (LOW-1, LOW-2, LOW-4) and `task-final-fix-report.md`.
- Files modified since the final review (`find -newer task-final-review-findings.md`):
  `metals/mod.rs` (17:28), `metals/scene.rs` (17:27) — the two files in scope. `metals/inset.rs`
  untouched (13:12). Other newer files (`sci-core/src/lib.rs`, `acoustics/mod.rs`,
  `sci-viz/src/{scene,theme}.rs`, `docs/.../2026-12-27-home-menu-subject-only-design.md`,
  `README.md`) are concurrent work by other agents, not part of this fix.

## Verdict: **Accept fix round**

LOW-1, LOW-2 and LOW-4 are all implemented correctly and verified independently. No HIGH,
MEDIUM, or LOW findings. 0 blocking; 1 minor test-fragility NIT and 2 INFO notes below.

---

## 1. Commands actually run (this review, from repo root)

```
cargo fmt --all -- --check
  → no output, FMT_EXIT=0

cargo clippy -p sci-sims --all-targets -- -D warnings
  → Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.08s
  → CLIPPY_EXIT=0 (0 warnings)

cargo test -p sci-sims metals
  → running 39 tests
  → (all 39 names listed ok, incl. the 3 new ones)
  → test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 261 filtered out; finished in 0.00s
  → TEST_EXIT=0

# extra sanity (out of required set, because the fix changes stainless pre-film rendering)
cargo test -p sci-app metal_rust
  → 4 passed; 0 failed; 35 filtered out; finished in 0.76s; APP_TEST_EXIT=0
```

Non-test code scan (`awk` before `#[cfg(test)]`) in `mod.rs` / `scene.rs`: no `unwrap(`,
`expect(`, `panic!`, `todo!`, `unsafe`. No public API change (`oxidation_order`, `film_drift`
are private; constants and `pub(crate)` fields unchanged).

`metals` test count: 36 → 39 (+3). Breakdown: mod.rs tests 18 → 20, scene.rs tests 12 → 13,
inset.rs tests 6 unchanged. `sci-sims --lib` total = 39 + 261 = 300, matching the fix report.

---

## 2. Independent verification (not based on repo test assertions)

### 2.1 Independent lattice / cap calculation (`/tmp/metal_fix_check/independent.py`)

Re-implemented the plan rules from scratch (BCC 5×5×3, FCC 4×4×3, `SURFACE_SKIN=0.35`,
C excluded, Cr `idx%8==0`, Ni every 15th non-Cr, corner-distance tie-by-index):

```
Iron:         total=219  kinds={Fe:219}            surface_len=112 surface_Fe=112 old_order_len=112 new_order_len=112 same_order=True
CarbonSteel:  total=231  kinds={Fe:219, C:12}      surface_len=112 surface_Fe=112 old_order_len=112 new_order_len=112 same_order=True
Stainless:    total=284  kinds={Fe:231, Cr:36, Ni:17} surface_len=162 surface_Fe=124
              old_order_len=162 new_order_len=124 same_order=False
              surface kinds = {Fe:124, Cr:28, Ni:10}  (sum 162)
              first 3 new Fe-only entries: idx100 (-3.9,-3.9,0.2) d=1.838;
                                            idx164 (-3.9,-5.2,1.5) d=1.838;
                                            idx4   (-5.2,-2.6,0.2) d=2.6
cap = min(3, 162*0.015) = 2.4299999999999997; |cap - 2.43| = 4.441e-16
2.4299999999999997 / 162 * 100 = 1.4999999999999998  →  Rust "{:.0}" = "1 %"
```

Confirms: surface_len stays **112 / 112 / 162**, cap stays **2.43**, iron/steel oxidation
order is **element-for-element identical** under old (all non-C surface) and new (surface Fe)
rules (they contain no Cr/Ni and C was already excluded), so iron/steel rates and ordering are
unchanged. Stainless loses the 28 surface Cr + 10 surface Ni from the order (162 → 124 Fe).

### 2.2 Independent probe against the repo crate (`/tmp/metal_fix_probe`, path dep on `sci-sims`)

Probe drives only the public `Simulation` API (`trigger_action`, `step`, `output().scene.spheres`,
`output().readouts`) with `step(0.05)`:

```
stainless t=1.00s steps=20  rust=1 cr=36 ni=17 fe=230 pct="1 %" state="成膜中" rust_centers=[(-3.9, -3.9, 0.2)]
stainless t=2.00s steps=40  rust=2 cr=36 ni=17 fe=229 pct="1 %" state="成膜中" rust_centers=[(-3.9, -3.9, 0.2), (-3.9, -5.2, 1.5)]
stainless t=2.45s steps=49  rust=2 cr=36 ni=17 fe=229 pct="1 %" state="成膜中" rust_centers=[(-3.9, -3.9, 0.2), (-3.9, -5.2, 1.5)]
stainless t=3.00s steps=60  rust=2 cr=36 ni=17 fe=229 pct="1 %" state="成膜中" rust_centers=[(-3.9, -3.9, 0.2), (-3.9, -5.2, 1.5)]
stainless t=3.05s steps=61  rust=0 cr=8  ni=7  fe=107 pct="1 %" state="钝化膜完好" rust_centers=[]
stainless t=6.00s steps=120 rust=0 cr=8  ni=7  fe=107 pct="1 %" state="钝化膜完好" rust_centers=[]
stainless t=8.00s steps=160 rust=0 cr=8  ni=7  fe=107 pct="1 %" state="钝化膜完好" rust_centers=[]
stainless t=20.00s steps=400 rust=0 cr=8 ni=7  fe=107 pct="1 %" state="钝化膜完好" rust_centers=[]
iron    t=1.05s steps=21  rust=7  cr=0 ni=0 fe=212 pct="7 %"  state="生锈中"
iron    t=16.05s steps=321 rust=112 cr=0 ni=0 fe=107 pct="100 %" state="生锈中"
steel   t=1.05s steps=21  rust=12 cr=0 ni=0 fe=207 pct="11 %"  state="生锈中"
steel   t=16.05s steps=321 rust=112 cr=0 ni=0 fe=107 pct="100 %" state="生锈中"
```

Cross-check against §2.1:
- Stainless rust centres at 1.0 s = Fe idx100 `(-3.9,-3.9,0.2)`; at 2.0/3.0 s = Fe idx100 +
  Fe idx164 `(-3.9,-5.2,1.5)` — **only Fe atoms**, matching the independent Fe-only order.
  Cr stays 36 and Ni stays 17 at all pre-film samples (never rust-coloured/never oxidized).
- At 3.05 s film covers all 162 surface atoms; remaining metal-coloured drawings are the
  122 interior atoms: 8 Cr + 7 Ni + 107 Fe = 122; 28 Cr + 10 Ni + 124 Fe = 162 surface. No rust
  spheres on film. Readout stays `"1 %"` at cap and never rises after film.
- Iron/steel at 1.05 s: 7.35 / 12.6 rusted → 7 / 12 rust spheres; at 16.05 s both reach
  112 rust spheres = `surface_len` 112, pct `"100 %"`. Matches independent expectation
  (`7.349999999999997` / `12.599999999999996` within the test's 1e-9 tolerance).

Drift radius / position continuity (probe over stainless t = 3.00 → 3.40 s at 0.002 s steps,
O spheres):

```
max |dradius| per 0.002 s step = 0.001182 at t=3.262  (expected ≤ RADIUS_O * (1/0.5) * 0.002 = 0.0012)
max |dpos|    per 0.002 s step = 0.003000 at t=3.006  (expected = DRIFT_SPEED * 0.002 = 0.003)
stainless O-sphere speeds 2.95 -> 3.05 s: 9/16 exactly 1.50 u/s, rest 1.33/0.75/0.00
  (existing drift_speed_is_pinned test requires >= half conforming: 9*2 >= 16; passes)
```

Independent re-implementation of `film_drift` (same hash01/generic_drift formulas) shows the
exact slots affected by the old arrival bug and the new continuous values:

```
slot 0: film_scale=0.355210 travel=0.133333 arrival=3.133333 scale_before=0.527153 old_after=1.0 new_after=0.527156  old_jump=0.472847
slot 1: film_scale=0.669964 travel=0.212338 arrival=3.212338 scale_before=0.810122 old_after=1.0 new_after=0.810123  old_jump=0.189878
slot 3: film_scale=0.241684 travel=0.133333 arrival=3.133333 scale_before=0.443900 old_after=1.0 new_after=0.443903  old_jump=0.556100
slot 4: film_scale=0.903681 travel=0.038716 arrival=3.038716 scale_before=0.911139 old_after=1.0 new_after=0.911139  old_jump=0.088861
slot 6: film_scale=0.128157 travel=0.133333 arrival=3.133333 scale_before=0.360647 old_after=1.0 new_after=0.360650  old_jump=0.639353
slot 9: film_scale=0.014631 travel=0.133333 arrival=3.133333 scale_before=0.277394 old_after=1.0 new_after=0.277398  old_jump=0.722606
(slots 2,5,7,8 film_scale=1.0 → no grow needed; all 10 slots covered by probe + test invariant)
```

New code: scale is continuous to ~1e-6 across `travel` for all 6 affected slots; grow reaches
1.0 at `t_rel = FADE_SECS`; position/speed formulas untouched. Probe confirms no visible step.

### 2.3 Mutation verification in a throwaway copy (`/tmp/metal_fix_mut`, repo untouched)

Baseline (unmutated copy): all four targeted tests `ok`. Then:

| Mutation (old behavior restored) | Test run | Result |
|---|---|---|
| A. `mod.rs:349` drop `&& atoms[i].kind == AtomKind::Iron` (old all-non-C surface order) | `stainless_only_iron_atoms_turn_rust_color` | **FAILED** `1.0 s 锈色球是 Chromium，不是 Fe` (`left: Chromium, right: Iron`) |
| A. same | `iron_and_steel_rust_behavior_unchanged` | ok (expected — iron/steel unchanged by design) |
| A. same | `oxidation_order_is_deterministic` | **FAILED** (helper now expects Fe-only) |
| B. `scene.rs:335` arrived branch returns `1.0` instead of `scale` | `film_drift_radius_is_continuous_at_arrival` | **FAILED** `slot 0 到位半径缩放 0.5271535 → 1 跳变（到位分支绕过了 grow）` |
| C. replace `surface_cap` with `RUST_CAP_STAINLESS` (disable 1.5 % cap → 3.0) | `stainless_passivates_and_caps` | **FAILED** `1.5% 封顶先于 3 原子生效` |

Copy restored and `diff -q` against repo = identical after each mutation.

---

## 3. Requirement-by-requirement verdict

### LOW-1 — only Iron atoms oxidize / turn rust-coloured: FIXED

- `crates/sci-sims/src/metals/mod.rs:343-357`: `oxidation_order` filters
  `is_surface(material, &atoms[i]) && atoms[i].kind == AtomKind::Iron` (`:349`); doc (`:343-344`)
  now states Cr/Ni count toward `surface_len`/film but only Fe oxidizes.
- `is_surface` (`:177-189`) and `surface_len` (`:335-338`) unchanged → 112/112/162, cap 2.43.
- Stainless pre-film oxidation picks only surface Fe (indices 100, 164 per independent calc);
  `scene.rs:147-163` `atom_color` rust branch is unreachable for Cr/Ni because `sync_oxidation`
  (`mod.rs:420-425`) only marks `surface_order` ranks, which are Fe-only. Invariant verified by
  probe: Cr=36 / Ni=17 drawn at all pre-film samples and zero Cr/Ni rust centres.
- Iron / carbon steel: old and new orders identical (independent Python `same_order=True`),
  rates 7 / 12 atoms/s, rusted 7.35 / 12.6 at 1.05 s, 112 atoms full — unchanged.
- Test `stainless_only_iron_atoms_turn_rust_color` (`mod.rs:834-888`): sound, non-vacuous,
  matches accepted model. It requires rusted > 0 and ≥ 1 oxidized Fe (model: 1–2 surface Fe in
  film phase), verifies every rust sphere maps to an Iron atom position (`a.pos == sphere.center`),
  all oxidized flags are Fe, rust sphere count == oxidized Fe count, Cr=36/Ni=17 keep colours.
  RED on old behavior (mutation A + reported RED). Verified values: 1 at 1.0 s; 2 at 2.0/3.0 s.
- Guard test `iron_and_steel_rust_behavior_unchanged` (`mod.rs:890-923`): pins exact rusted
  (7.35 / 12.6 within 1e-9), rust spheres (7 / 12), oxidized count and all-Fe. Non-vacuous
  regression guard; passes on old and new as intended (only 2 of the 3 new tests are RED on old
  behavior — see NIT-1).

### LOW-2 — `film_drift` arrival radius continuity: FIXED

- `crates/sci-sims/src/metals/scene.rs:319-320`: `grow` and `scale` hoisted before the branch;
  travel branch (`:321-325`) and arrived branch (`:326-336`) both return `scale` (`:335`).
  Position (`at_film + (center - at_film) * f`, orbit ramp from 0) and `DRIFT_SPEED` formulas
  unchanged. At `t_rel = travel` both branches yield the same scale; grow continues to 1.0 at
  `t_rel = FADE_SECS`.
- Test `film_drift_radius_is_continuous_at_arrival` (`scene.rs:921-950`): checks travel ± 1e-6 s
  for every slot with `film_scale < 1 && travel < FADE_SECS` (6 of 10 slots: 0,1,3,4,6,9),
  asserts position and scale deltas < 1e-3, and `checked >= 1` makes it non-vacuous. RED with
  mutation B; probe confirms max |dradius| 0.001182/0.002 s and max |dpos| 0.003000/0.002 s over
  3.00–3.40 s.

### LOW-4 — cap pinned numerically + stale comments: FIXED

- `crates/sci-sims/src/metals/mod.rs:810-831` `stainless_passivates_and_caps`: pins
  `surface_len == 162`, `cap = min(3.0, 162*0.015) = 2.43` (within 1e-12; measured 4.44e-16),
  `rusted < RUST_CAP_STAINLESS` (1.5 % cap binds before 3 atoms), `|rusted - cap| < 1e-12`, and
  unchanged after a further 20 s. Mutation C (remove 1.5 % cap) fails. Note this test passes on
  old code by design (it pins already-correct implementation); mutation confirms it detects
  regression.
- Stale comments fixed: `mod.rs:13-14` (no longer "Task 3"; now describes inset.rs three loops),
  `mod.rs:55-56` ("与下一行的 1.5% 取小"), `mod.rs:481` ("封在 min(3 原子, 表面 1.5%) 之后"),
  `mod.rs:791` ("112 表面原子 ÷ 12 原子/s ≈ 9.33 s"). Grep for `1.4%`, `171`, `Task 3`,
  `14.25` in `crates/sci-sims/src/metals/` returns nothing.
- README wording now accurate: `README.md:462` "生锈只把铁原子**变色**" holds for stainless
  0–3 s; `README.md:467` "约 2.4 个原子、读数约 1 %" confirmed by probe (`pct="1 %"`);
  `README.md:1103-1104` "允许极少量表面原子氧化（封顶 ≤ 3 个原子且不超过表面原子的 1.5 %）"
  matches `min(3, 162×0.015) = 2.43` on 162 surface atoms; `README.md:1211-1212` coverage list
  matches. No README edit was needed for this round.

---

## 4. Findings by severity

### HIGH
None.

### MEDIUM
None.

### LOW
None (LOW-1, LOW-2, LOW-4 from the final review are resolved; LOW-3 hint-rendering remains
  the previously accepted spec↔plan channel gap, out of scope for this fix round).

### NIT

- **NIT-1 (non-blocking, test boundary fragility)** — `crates/sci-sims/src/metals/mod.rs:837,842,886`:
  `stainless_only_iron_atoms_turn_rust_color` samples at exactly 60 steps of 0.05 s ("3.0 s").
  The summed `film_progress` is `2.9999999999999996` (< 3.0), so the film branch has not yet
  fired and the 2 oxidized Fe still draw as `COLOR_FE_RUST`; `rust.len() == oxidized_fe` holds.
  Under exact arithmetic t = 3.0 s is film completion, when `atom_color` draws all 162 surface
  atoms as `COLOR_FILM` while the 2 Fe stay flagged `oxidized` — then `rust.len()` would be 0
  vs `oxidized_fe` 2 and the assertion would fail. Passes deterministically today under the
  fixed 0.05 s test stepping; if touched, sampling 2.9–2.95 s (e.g. 58 steps; cap is already
  reached at step 49) avoids the boundary and makes intent clearer.
- **NIT-2 (wording precision, no code impact)** — of the three new tests, only
  `stainless_only_iron_atoms_turn_rust_color` and `film_drift_radius_is_continuous_at_arrival`
  fail on old buggy behavior. `iron_and_steel_rust_behavior_unchanged` is an unchanged-behavior
  guard that passes on both old and new (verified by mutation A), and the new assertions in
  `stainless_passivates_and_caps` also pass old code because the old code already applied the
  1.5 % cap correctly. Their value is regression protection, demonstrated by mutation A/C.

### INFO

- **INFO-1 (scope)** — fix touched only `crates/sci-sims/src/metals/{mod.rs,scene.rs}` (mtimes
  17:28 / 17:27). Other files newer than the final review (`sci-core/src/lib.rs`,
  `acoustics/mod.rs`, `sci-viz/src/{scene,theme}.rs`, README, a home-menu spec doc) belong to
  concurrent agents; the implementer's "README untouched" claim is consistent with README mtime
  17:25 before the fix report. `README.md:1133` now reads "402 个测试覆盖" while the fix report
  measured 405 workspace tests (sci-sims currently has 300 lib tests, 39 metals) — README test
  count is stale/owned by other agents, not a finding against this fix.
- **INFO-2 (defense-in-depth not required)** — `scene.rs:154` still returns `COLOR_FE_RUST` for
  any `atom.oxidized` regardless of kind. Since `oxidation_order` is Fe-only and `rebuild`/`sync_oxidation`
  are the only writers of `oxidized`, Cr/Ni cannot become oxidized any more. Gating on
  `kind == Iron` in `atom_color` would add a second line of defence but is unnecessary and was
  intentionally not done.
- **INFO-3 (accepted model boundary)** — film completes at 3.05 s under 0.05 s probe steps
  (60 × 0.05 sums to 2.9999999999999996) and at ~3.0 s under the app's 1/120 substeps; unchanged
  from the final review (INFO-4) and consistent with "约 3 秒". At 3.05 s+ the 2 oxidized Fe
  remain marked internally but are drawn in `COLOR_FILM`; probe confirms rust sphere count 0
  and readout `"1 %"`.

---

## 5. Release-blocking assessment

None of the follow-up items remains open in scope. The fix is minimal, matches the accepted
model, leaves `surface_len` (112/112/162), caps (2.43), iron/steel behavior, public API, and
other modules unchanged, and all three verification commands plus the 4 headless metal-rust UI
tests pass. **Accept fix round.**
