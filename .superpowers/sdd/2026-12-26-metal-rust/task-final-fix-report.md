# Metal-rust final follow-up fix report

- Scope: `crates/sci-sims/src/metals/mod.rs`, `crates/sci-sims/src/metals/scene.rs` only
  (new tests in `#[cfg(test)]` of those two files; no README / sci-app / acoustics / mitosis /
  sci-viz edits; `progress.md` untouched; no git repo)
- Input: `task-final-review-findings.md` (verdict READY; LOW-1, LOW-2, LOW-4, NIT-1/NIT-2 comments)
- Date: 2026-12-27

## Changes

### LOW-1 — only Iron atoms oxidize / turn rust-coloured

- `mod.rs` `oxidation_order`: filter changed from `is_surface(...)` to
  `is_surface(...) && atoms[i].kind == AtomKind::Iron`.
  - `is_surface` and `surface_len` are unchanged (still all non-C surface atoms):
    iron 112, carbon steel 112, stainless 162; 1.5 % cap stays `162 × 0.015 = 2.43`
    and the readout stays `"1 %"`.
  - Iron / carbon steel contain no Cr/Ni, so their `surface_order` is byte-identical to before
    (C was already excluded); rates 7 / 12 / 1 atoms/s and all pinned counts unchanged.
  - Stainless `surface_order` now contains only surface Fe atoms. During the 0–3 s film phase
    the capped 1–2 oxidized atoms are Fe (spec: "表面**铁**原子按确定性顺序逐个氧化"); Cr/Ni
    keep `COLOR_CR` / `COLOR_NI` for the whole run.
- Updated test helper `rule_surface_order` to the same Iron-only filter (it still recomputes
  the surface membership via `rule_surface_len` independently).
- Updated docs/comments: `oxidation_order` doc explains Cr/Ni count toward `surface_len`/film
  but never oxidize.
- No change needed in `scene.rs::atom_color`: with Fe-only `surface_order`, a Cr/Ni atom can
  never have `oxidized == true`, so the rust branch is only reachable for Fe.

### LOW-2 — `film_drift` arrival radius continuity

- `scene.rs` `film_drift`: moved `grow = (t_rel / FADE_SECS).clamp(0.0, 1.0)` and
  `scale = film_scale + (1.0 - film_scale) * grow` before the `if t_rel < travel` branch and
  returned `scale` in both branches (arrival branch previously returned `1.0`). Position and
  1.5 u/s speed unchanged; at `t_rel == travel` both branches now yield the same scale, and
  the grow continues to 1.0 until `t_rel = FADE_SECS`.

### LOW-4 — pin the 1.5 % cap; stale comments

- `stainless_passivates_and_caps`: added exact-cap assertions
  `cap = min(3.0, 162 × 0.015) = 2.43`, `sim.rusted == cap` (`< 3.0`), plus `surface_len == 162`.
  Removing `STAINLESS_SURFACE_FRACTION_CAP` (cap would become 3.0) or widening it now fails.
- Stale comments fixed:
  - `mod.rs:13` "The inset close-up is Task 3." → describes `inset.rs` three chemistry loops.
  - `mod.rs:54` `RUST_CAP_STAINLESS` comment "（约 1.4%）" → "（与下一行的 1.5% 取小）".
  - `mod.rs:479` (same stale "约 1.4%" claim on the step branch) →
    "封在 min(3 原子, 表面 1.5%) 之后"; this extra comment line is adjacent to the changed
    behavior and was missed in the findings list.
  - `mod.rs:789` "171 表面原子 ÷ 12 原子/s ≈ 14.25 s" → "112 表面原子 ÷ 12 原子/s ≈ 9.33 s".
- Public API unchanged.

### New tests (+3 total)

1. `metals::tests::stainless_only_iron_atoms_turn_rust_color` (LOW-1) — spins stainless to
   t = 1.0 / 2.0 / 3.0 s; asserts `rusted > 0`, every rust-coloured sphere is at an Iron atom
   position, Cr count = 36 and Ni count = 17 (all keep their colour), every `oxidized` atom is
   Iron, and rust-sphere count equals oxidized-Fe count (≥ 1).
2. `metals::tests::iron_and_steel_rust_behavior_unchanged` — at 1.05 s asserts
   `rusted = 7.35` (iron, 7/s) and `12.6` (steel, 12/s), rust spheres = 7 / 12, all oxidized
   atoms are Iron.
3. `metals::scene::tests::film_drift_radius_is_continuous_at_arrival` (LOW-2) — for every
   stainless drift slot whose `film_scale < 1` with `travel < FADE_SECS`, samples
   `film_drift` at `travel ± 1e-6` s and asserts position and scale changes < 1e-3; requires
   at least one such slot (non-vacuous).

## RED → GREEN evidence

RED (new tests run against old code, before the fixes):

```
cargo test -p sci-sims --lib metals::tests::stainless_only_iron_atoms_turn_rust_color -- --exact
thread 'metals::tests::stainless_only_iron_atoms_turn_rust_color' panicked at crates/sci-sims/src/metals/mod.rs:855:
assertion `left == right` failed: 1.0 s 锈色球是 Chromium，不是 Fe
  left: Chromium
 right: Iron
test result: FAILED. 0 passed; 1 failed; 299 filtered out
```

```
cargo test -p sci-sims --lib metals::scene::tests::film_drift_radius_is_continuous_at_arrival -- --exact
thread 'metals::scene::tests::film_drift_radius_is_continuous_at_arrival' panicked at crates/sci-sims/src/metals/scene.rs:940:
slot 0 到位半径缩放 0.5271535 → 1 跳变（到位分支绕过了 grow）
test result: FAILED. 0 passed; 1 failed; 299 filtered out
```

LOW-4 extension was GREEN on old code as expected (it pins already-correct code):
`stainless_passivates_and_caps ... ok`.

The first version of `iron_and_steel_rust_behavior_unchanged` sampled t = 1.0 s, where f64
accumulation leaves rusted just below 7.0 (`6.999999999999999 as usize == 6`); changed to
1.05 s (7.35 / 12.6) so the floor is unambiguous. Model behavior was unchanged.

GREEN (after fixes):

```
cargo test -p sci-sims metals
test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 261 filtered out; finished in 0.00s
```

All three new tests pass; the 36 pre-existing metals tests pass unchanged.

## Verification (2026-12-27, after fixes)

```
cargo fmt --all -- --check
  → FMT_EXIT=0 (no output)

cargo clippy -p sci-sims --all-targets -- -D warnings
  → Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.09s
  → CLIPPY_EXIT=0

cargo test -p sci-sims metals
  → 39 passed; 0 failed; 261 filtered out; 0.00s

cargo test --workspace
  → sci-app  : 39 passed; 0 failed (1.04s)
  → sci-core : 17 passed; 0 failed (0.00s)
  → sci-sims : 300 passed; 0 failed (91.46s)
  → sci-viz  : 49 passed; 0 failed (0.05s)
  → doc-tests: 0 passed (3 targets)
  → TOTAL    : 405 passed; 0 failed; EXIT=0
  → wall time: 1:33.04 (warm build; first run after compile 2:01.82)
```

Notes on counts: +3 tests from this fix (metals 36 → 39). Workspace total 396 → 405 also
includes +6 tests added concurrently by other agents in sci-sims (+2) and sci-viz (+4) during
this session; 0 failures anywhere. README was intentionally not edited (its "396 个测试覆盖"
count is now stale and should be refreshed by whoever owns README).

## Deviations / notes

- **LOW-1 test wording vs model semantics**: the follow-up prompt said to assert stainless has
  "no rust-coloured atom at t=1.0/2.0/3.0 s". That is incompatible with the accepted model
  (spec: surface Fe atoms oxidize one by one; `stainless_passivates_and_caps` asserts
  `rusted > 0`; cap 1.5 % = 2.43 atoms; README readout ≈ 1 %). With `oxidation_order`
  restricted to Iron (the preferred fix), stainless at t = 1/2/3 s legitimately draws 1–2
  rust-coloured **Fe** atoms and zero rust-coloured Cr/Ni. The test therefore pins the actual
  requirement — rust colour only ever on Iron atoms, Cr = 36 / Ni = 17 keep their colours, all
  oxidized flags are Fe — which is non-vacuous and fails on old code (old code drew the Cr
  corner atom in `COLOR_FE_RUST`).
- Chose `oxidation_order` restriction over colour-gating in `atom_color` because it also keeps
  the model invariant "only Iron is marked oxidized" consistent with the spec, with no change
  to `surface_len`, caps, readouts, or Fe/steel counts; colour-gating alone would still leave
  Cr counted as oxidized internally.
- Fixed one extra stale comment (`mod.rs:479` "约 1.4%") beyond the three listed, since it
  states the same stale cap value on the exact branch being fixed.
- No changes to public API, README, sci-app, acoustics, mitosis, sci-viz, or `progress.md`.
