# Task report — shape_nets 辅助线细化 (2026-12-27)

Status: DONE

## Files changed
- `crates/sci-sims/src/geometry/mod.rs`

## Changes
Introduced `const EDGE_WIDTH: f32 = 0.065;` and applied it to every dark
`EDGE_COLOR` (30, 41, 59) `Line` the shape-net sim emits (all 12 `Line`
sites in `mod.rs`; `geometry/solids.rs` emits no lines). Colors,
`EDGE_COLOR`, face polygons, unfold/fold animation, labels, and readouts
are unchanged. No other modules or crates touched (`sci-viz` untouched).

Per-site width changes old → new:
- `emit_poly` — each face edge outline: 0.22 → 0.065
- `emit_cylinder` — side vertical generator edges (36): 0.16 → 0.065
- `emit_cylinder` — bottom rim outline (36): 0.2 → 0.065
- `emit_cylinder` — top rim outline (36): 0.2 → 0.065
- `emit_cylinder` — unfolded top-circle outline (36): 0.2 → 0.065
- `emit_cone` — base rim outline (36): 0.2 → 0.065
- `emit_cone` — sector straight edge, lower (`beta_a == -half`): 0.2 → 0.065
- `emit_cone` — sector straight edge, upper (`beta_b == half`): 0.2 → 0.065
- `emit_cone` — sector outer arc (14 segments per convex chunk): 0.2 → 0.065
- `emit_sphere` — gore meridian outline: 0.18 → 0.065
- `emit_sphere` — polar cap circle outline: 0.2 → 0.065
- `emit_sphere` — polar cap ring moving outline: 0.18 → 0.065

All widths now 0.065 (target ≈ 0.06–0.07, ~0.65 px on screen, down from
1.6–2.2 px). Every line in the module was a dark outline/edge stroke; there
were no bright/highlight line strokes to preserve proportions for.

## Test
Added pinned test `geometry::tests::edge_outlines_are_thin` in
`crates/sci-sims/src/geometry/mod.rs`. For `cube`, `cylinder`, `cone`, and
`sphere`, in both folded (0.0) and unfolded (1.0) states (via param set +
`step(0.05)`), it collects all `output().scene.lines` whose color equals
`EDGE_COLOR`, asserts the set is non-empty, and asserts each has
`0.0 < width <= 0.1`.

RED (new test against old widths, before changing widths):
```
running 1 test
test geometry::tests::edge_outlines_are_thin ... FAILED
thread 'geometry::tests::edge_outlines_are_thin' panicked at crates/sci-sims/src/geometry/mod.rs:941:21:
cube unfold 0: edge width 0.22 should be thin (<= 0.1)
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 314 filtered out
```

GREEN:
```
cargo test -p sci-sims geometry
running 22 tests
...
test geometry::tests::edge_outlines_are_thin ... ok
test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 293 filtered out
```
(22 includes 20 geometry module/solids tests plus 2 unrelated tests whose
names contain "geometry".) All pre-existing geometry tests pass unchanged.

## Verification
- `cargo fmt --all -- --check` — clean (exit 0).
- `cargo clippy -p sci-sims --all-targets -- -D warnings` — clean, no warnings.
- `cargo test -p sci-sims geometry` — 22 passed, 0 failed.
- `cargo test --workspace` — all pass:
  - sci-app 39 passed
  - sci-core 17 passed
  - sci-sims 315 passed (77.62s)
  - sci-viz 52 passed
  - doc-tests 0.
  Total 423 passed, 0 failed.

## Deviations / concerns
- None functional. Used a single shared `EDGE_WIDTH = 0.065` constant instead
  of keeping the old 0.16/0.18/0.20/0.22 relative spread; at sub-pixel scale
  the differences were not meaningful and one constant is easier to tune.
- `sci-viz/src/scene.rs` spike/miter fix handled by concurrent task; untouched
  here.
