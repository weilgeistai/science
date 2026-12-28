# Task 1 Review Findings — 材质数据契约与渲染接线

Reviewer: fresh independent reviewer (read-only; only this findings file written)
Date: 2026-12-27
Workspace: `/Users/weltgeist.ai/dev/yzak_adventure/science` (no git; no textual diff available)

## Verdicts

- **Spec compliance: ✅** — every brief requirement is implemented verbatim, including the coordinator ruling (`Light = rgb(253, 224, 71)`, van kept `AMBER`), and the three pinned tests exist, pass, and are non-vacuous for the wiring they target.
- **Quality: Approved** — minimal, surgical change; fmt/clippy/tests all green; no regressions. Only non-blocking test-strength gaps noted below.

## Findings by severity

### Critical
None.

### Important
None.

### Minor

1. **Exact material RGB literals are not locked by any test.**
   - Evidence: `crates/sci-sims/src/flow/bodies.rs:903-931` checks only (a) pairwise distinctness of the 7 non-`Body` colors and (b) inequality against vehicle body colors. `face_materials_color_the_rendered_polygons` (`crates/sci-sims/src/flow/mod.rs:1215-1236`) computes its expected color as `translucent(material_color(Tire), 210)`, i.e. the same function under test.
   - Mutation consequence: swapping e.g. `Glass` and `Tire` values, or changing any material to any other distinct non-vehicle RGB, leaves all tests green. The literal palette is verified here only by manual inspection (values below).
   - Why non-blocking: the brief pins exactly these test assertions and does not ask for literal RGB assertions. Optional hardening: assert the 7 literal RGB values once in `material_colors_are_distinct` (or in T9's materials test).

2. **`Some(BodyMaterial::Body)` and out-of-range fallback branches in `emit_body` are untested.**
   - Evidence: `crates/sci-sims/src/flow/mod.rs:1215-1236` only exercises `Some(vec![Tire; n])` and `None`. `crates/sci-sims/src/flow/mod.rs:699-708` implements both correctly (`get(i)` → `None` fallback; `Some(Body)` → `self.body_color`), but a mutation mapping `Some(Body)` to `material_color(Body)` (black) or removing the short-vector fallback would pass the entire suite.
   - Why non-blocking: implementation matches the brief verbatim; T1 has no profile with `Some` materials yet, and the brief's pinned test does not cover these cases. Recommend covering them when T4-T9 populate real `face_materials` (e.g. assert a mixed `[Body, Tire, Glass]` slice and a short slice), since plan Review Focus #3 expects a `Body` color regression to be caught automatically.

3. **`material_colors_are_distinct` detects "vehicles" via `!p.parts.is_empty()`.**
   - Evidence: `crates/sci-sims/src/flow/bodies.rs:919-923`.
   - Matches current architecture (all 7 compound profiles have `parts`, all 7 solids have empty `parts`; verified by `profiles()` at `bodies.rs:327-719`), so correct for T1. A future vehicle constructed without `parts` would be silently excluded from the body-color collision check. Non-blocking.

### Nit

- `Light = rgb(253, 224, 71)` now coincides with the pre-existing smoke-trail `COLOR_FAST` constant (`crates/sci-sims/src/flow/mod.rs:90`) and several unrelated sim colors. This is expected from the ruling (only vehicle body colors must be distinct) and is not a spec violation; noted for visual awareness only.
- The implementer report states `cargo test --workspace` was run before the Light-color ruling. This review re-ran fmt/clippy/tests after the final state and everything is green (409 tests total).
- No git and no pre-change source snapshot exist, so a textual diff of "no unintended changes" is not possible. Evidence used: file mtimes (only `flow/bodies.rs` 18:36 and `flow/mod.rs` 18:32 among task-scope sources; `biology/mitosis.rs` 18:35 is the known concurrent agent; plan/brief docs 18:36 updated per ruling; README untouched), symbol census (no `BodyProfile` literals outside `bodies.rs`; no `material_color` call except `emit_body` and tests; no new Cargo dependencies), and test counts (sims 304 = 300 baseline + 3 new + 1 concurrent mitosis test).

## Spec compliance matrix

| Requirement | Evidence | Result |
|---|---|---|
| `pub enum BodyMaterial { Body, Glass, Tire, Light, Engine, Dark, StripeBlue, StripeRed }`, derives `Debug, Clone, Copy, PartialEq, Eq` | `crates/sci-sims/src/flow/bodies.rs:28-39` | ✅ |
| `pub fn material_color(m: BodyMaterial) -> Rgba` | `bodies.rs:41-53` | ✅ |
| `Body => rgb(0,0,0)` and not used as a material color | `bodies.rs:44`; `mod.rs:705-708` maps `Body` to `self.body_color` before calling `material_color` | ✅ |
| `Glass = rgb(30,58,95)` | `bodies.rs:45` | ✅ |
| `Tire = rgb(26,26,30)` | `bodies.rs:46` | ✅ |
| `Light = rgb(253,224,71)` (coordinator ruling) | `bodies.rs:47` | ✅ |
| `Engine = rgb(100,116,139)` | `bodies.rs:48` | ✅ |
| `Dark = rgb(45,55,72)` | `bodies.rs:49` | ✅ |
| `StripeBlue = rgb(59,130,246)` | `bodies.rs:50` | ✅ |
| `StripeRed = rgb(239,68,68)` | `bodies.rs:51` | ✅ |
| `BodyProfile.face_materials: Option<Vec<BodyMaterial>>`; existing fields unchanged | `bodies.rs:56-82` (field at `:68-69`) | ✅ |
| All 14 existing profiles set `face_materials: None` | 14 occurrences at `bodies.rs:337,350,363,376,389,402,415,476,503,556,597,648,680,716`; `profiles()` ids at `:329-708` (14 ids) | ✅ |
| Van color restored to `AMBER` | `AMBER = rgb(250, 204, 21)` at `bodies.rs:87`; van `color: AMBER` at `bodies.rs:497`; no `245,158,11`/`158` remnants anywhere in `flow/` | ✅ |
| `emit_body`: `Some` and `index < len` → `Body => body_color`, else `material_color(m)`; else `body_color`; final `translucent(color, 210)`; outlines unchanged | `crates/sci-sims/src/flow/mod.rs:694-722`; lookup/fallback `:699-708`; `translucent(color, 210)` `:711`; outline `:713-721` uses unchanged `EDGE_COLOR`/width 0.22 | ✅ |
| Pinned test `material_colors_are_distinct` in bodies.rs | `bodies.rs:902-931` — 7 non-Body pairwise distinct + not any vehicle body color + non-empty vehicle guard | ✅ |
| Pinned test `materialized_profiles_align_with_faces` in bodies.rs | `bodies.rs:933-945` — `if let Some(materials)` then `len == faces.len()`; vacuous-all-None by design for T1, correctly structured to become a real guard once any profile sets `Some` | ✅ |
| Pinned test `face_materials_color_the_rendered_polygons` in flow/mod.rs | `mod.rs:1214-1236` — race_car, `Some(vec![Tire; faces.len()])` → all `translucent(material_color(Tire), 210)`; then `None` → all `translucent(body_color, 210)`; asserts polygon count equals face count | ✅ |
| No new `sci-core` types; colors via existing `Polygon.color`; no new deps | `BodyMaterial` lives in `sci-sims`; `Polygon { corners, color }` unchanged (`mod.rs:709-712`); Cargo manifests/lock unchanged | ✅ |
| Only `flow/bodies.rs` + `flow/mod.rs` source modified (plus plan/brief per ruling) | mtime census; `rg "BodyProfile\s*\{"` outside bodies.rs returns none; `rg` shows no other consumers of new symbols | ✅ |
| No existing tests modified / no regressions | `cargo test -p sci-sims flow`: 33 passed; full sims: 304 passed; workspace: exit 0; total 409 (app 39 / core 17 / sims 304 / viz 49) | ✅ |

## Actual command outputs

### `cargo fmt --all -- --check`
```
FMT_EXIT=0
```
(no output)

### `cargo clippy -p sci-sims --all-targets -- -D warnings`
```
    Checking sci-sims v0.1.0 (/Users/weltgeist.ai/dev/yzak_adventure/science/crates/sci-sims)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.77s
CLIPPY_EXIT=0
```

### `cargo clippy --workspace --all-targets -- -D warnings`
```
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.29s
CLIPPY_WS_EXIT=0
```

### `cargo test -p sci-sims flow`
```
running 33 tests
...
test flow::bodies::tests::material_colors_are_distinct ... ok
test flow::bodies::tests::materialized_profiles_align_with_faces ... ok
test flow::tests::face_materials_color_the_rendered_polygons ... ok
...
test result: ok. 33 passed; 0 failed; 0 ignored; 0 measured; 271 filtered out; finished in 4.11s
TEST_EXIT=0
```

### `cargo test -p sci-sims`
```
test result: ok. 304 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 116.81s
SIMS_EXIT=0
```

### `cargo test -p sci-app -p sci-core -p sci-viz`
```
sci-app  test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.71s
sci-core test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
sci-viz  test result: ok. 49 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
EXIT=0
```

### `cargo test --workspace`
```
WORKSPACE_TEST_EXIT=0
```

Total observed: 39 + 17 + 304 + 49 = 409, matching the implementer report (sims 300 baseline + 3 new tests + 1 concurrent `biology/mitosis.rs` test).

## Mutation analysis (static; no source files modified)

- **`emit_body` ignores `face_materials` / always uses body color** → killed by `face_materials_color_the_rendered_polygons` (race_car body is `RED (248,113,113)`, Tire is `(26,26,30)`).
- **`emit_body` uses wrong alpha (not 210)** → killed by the same test's equality against `translucent(..., 210)`.
- **`emit_body` mis-indexes materials (e.g. always index 0)** → not killed by the all-`Tire` slice; would only be killed by a mixed-material slice (covered under Minor #2).
- **`material_color` collides two materials or collides with a vehicle body color** → killed by `material_colors_are_distinct`.
- **`material_color` returns a wrong-but-distinct non-vehicle RGB, or swaps two materials** → not killed (Minor #1).
- **`Some(Body)` maps to `material_color(Body)` black** → not killed (Minor #2).
- **`face_materials` length mismatch (`Some` with wrong length)** → killed by `materialized_profiles_align_with_faces` once any profile uses `Some`.
- **Out-of-range index panics via `materials[i]`** → not killed (Minor #2); current implementation correctly uses `.get(i)`.
