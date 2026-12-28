# Fix report — CO₂ balloon (sim #16)

Wave: single fix wave for `final-review-findings.md` (C1, I1, I2, M1, M2, M3).
No git (repo is not a git repo); no new dependencies. Workspace lints unchanged.

## Files changed

| File | Change |
|---|---|
| `crates/sci-sims/src/reaction/mod.rs` | C1 balloon geometry, I1 chart series, I2 tests, M2 camera preset + label, M3 const visibility, new unit tests |
| `crates/sci-app/src/simulation.rs` | M2 headless assertions (camera target z, new label/framing projection test) |
| `README.md` | M1 wording fix, chart-series wording, test count, coverage bullets |

## Per-finding changes

### C1 — balloon was a flat horizontal lens (critical)

`reaction/mod.rs` now builds the 16-gon in the **vertical XZ plane** (the same plane as
the bottle, the liquid and the labels):

```rust
let radius = BALLOON_RADIUS_MIN + BALLOON_RADIUS_GAIN * frac;   // 1.2 + 4.0·frac (unchanged)
let center_z = NECK_TOP_Z + radius;                              // 15.0 + radius
circle.push(Vec3::new(angle.cos() * radius, 0.0, center_z + angle.sin() * radius));
```

* Every corner now has `y == 0`; the polygon spans `z ∈ [15.0, 15.0 + 2·radius]`.
* The balloon's **bottom edge rests on the bottle mouth** (`min z == NECK_TOP_Z == 15.0`),
  exactly as prescribed. Radius formula (`1.2 + 4.0·frac`) and the `BALLOON_CAP_CO2`
  readout are unchanged, so the 100 % readout still matches the drawn size.
* The old neck→balloon **connector line was dropped**: with the bottom on the mouth the
  line degenerated to zero length (it used to point down into the bottle body). The
  16 rim segments still provide the red outline.
* Screen effect at 900×474 (front camera): the balloon is now ~83×120 px at 2 scoops and
  ~145×150 px at 5 scoops (was 123×13 px / 153×13 px — a flat lens).

New test `reaction::tests::balloon_is_built_in_the_vertical_xz_plane` pins: 16 corners,
`y == 0` for all corners, bottom at `NECK_TOP_Z`, vertical extent > 1.0 world unit
(empty bottle), and that both the top and the vertical extent grow after inflation.

### I1 — the two chart curves were the same number / CO₂ left the plot (important)

* `record_history` now stores the CO₂ curve as `co2 / ACID_AMOUNT * 100` (the share of the
  fixed 4 份 citric acid charge that has reacted), not `co2 / BALLOON_CAP_CO2 * 100`.
  The balloon curve stays `co2 / BALLOON_CAP_CO2` (capped at 1).
* Series renamed to keep the meaning explicit:
  * `"CO₂ 产量 (柠檬酸用掉 %)"` (was `"CO₂ 产量 (%)"`)
  * `"气球大小 (%)"` (unchanged)
  * y-axis label: `"CO₂ 产量 / 气球大小 (%)"` (was `"产量 / 气球 (%)"`)
* `y_range` stays `(0.0, 105.0)`, and the `"气球满 (full)"` reference line at 100 still
  marks the balloon's full point.
* Values now: 1 scoop → CO₂ 23.8 % / balloon 36.5 %; 2 scoops → 48.8 % / 75 %;
  5 scoops → 98.8 % / 100 % (capped). All inside 0–105 and the two curves differ.

New tests: `chart_series_are_two_different_quantities` (2 scoops: 48.75 % vs 75 %,
separated by > 5 points, meaningful series names) and
`five_scoop_chart_stays_inside_the_plot_range` (every point of every series inside the
chart's own `y_range`; CO₂ ≈ 98.75 %, balloon = 100 %, curves not identical).

### I2 — "spoon disappears" assertion was vacuous (important)

The spoon is a polygon (bowl) + a line (handle), never a sphere. Now:

* `empty_scene_shows_spoon_and_limp_balloon` asserts **positive presence** of a
  `COLOR_SPOON` polygon (勺头) and a `COLOR_SPOON` line (勺柄).
* `powder_scene_shows_grains_and_hides_spoon` asserts **absence** of a `COLOR_SPOON`
  polygon and of a `COLOR_SPOON` line after the soda is added (the old sphere assertion
  was removed because it could never fail).

### M1 — README overstated the 1-scoop balloon (minor)

* "1 勺小苏打先耗尽、气球只到约 35 %" → "**约 37 %**" (model yields 36.5 %, rendered 37 %).
* "2 勺（默认）约 10–12 秒反应完" → "约 10–13 秒反应完" (measured 12.27 s).

### M2 — label clipped at the top of the canvas, framing bottom-heavy (minor)

* `initial_view` target raised from `z = 9.0` to `z = 13.0` (pitch 0.30 and distance 42
  unchanged), so the whole scene (bottle bottom 0 → balloon top 25.4 at full inflation)
  sits inside the frame.
* The balloon label offset above the balloon was reduced from `+1.5` to `+1.0`
  (`BALLOON_LABEL_GAP`), keeping it clear of the balloon top.
* Measured at 900×474 with the new preset: balloon top → screen y ≈ 60, label → y ≈ 44
  (text is drawn centred, so ≈ 38–51 px, well inside the canvas), bottle bottom → y ≈ 392.
  Top margin ≈ 60 px, bottom margin ≈ 82 px — the framing is no longer bottom-heavy.
* The headless app test now also asserts the camera target z (`13.0`), and a new test
  `co2_balloon_label_stays_inside_the_canvas_at_full_inflation` projects the label and
  the scene extents through `sci_viz::Camera3D` into a 900×474 viewport at 5 scoops and
  asserts: the label is inside the canvas on all sides, the scene keeps > 8 % of the
  canvas height free above and below, and the top/bottom margins differ by < 20 % of the
  canvas height.

### M3 — cosmetic visibility (minor)

`POWDER_GRAINS`, `COLOR_POWDER`, `COLOR_LIQUID`, `COLOR_BUBBLE_RGB` were `pub(crate)`
but are only used inside `reaction/mod.rs` → changed to plain `const`. Verified with a
workspace-wide grep that nothing else references them.

## Tests

New tests (5):

| Test | Crate | Pins |
|---|---|---|
| `reaction::tests::balloon_is_built_in_the_vertical_xz_plane` | sci-sims | C1 |
| `reaction::tests::chart_series_are_two_different_quantities` | sci-sims | I1 |
| `reaction::tests::five_scoop_chart_stays_inside_the_plot_range` | sci-sims | I1 |
| `reaction::tests::initial_view_frames_the_inflated_balloon` | sci-sims | M2 |
| `simulation::tests::co2_balloon_label_stays_inside_the_canvas_at_full_inflation` | sci-app | M2 |

Extended tests: `reaction::tests::empty_scene_shows_spoon_and_limp_balloon` (I2),
`reaction::tests::powder_scene_shows_grains_and_hides_spoon` (I2),
`simulation::tests::co2_balloon_screen_renders_headlessly_through_full_reaction`
(M2, camera target z assertion).

### Test count

Before this wave: **239** (sci-app 22, sci-core 15, sci-sims 180, sci-viz 22).
After: **244** (sci-app 23, sci-core 15, sci-sims 184, sci-viz 22).
README's test count was stale (237) and is now **244**.

### Commands and output

```
$ cargo fmt --all -- --check
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.25s

$ cargo clippy --workspace --all-targets -- -D warnings
    Checking sci-core v0.1.0 (/Users/weltgeist.ai/dev/yzak_adventure/science/crates/sci-core)
    Checking sci-viz v0.1.0 (/Users/weltgeist.ai/dev/yzak_adventure/science/crates/sci-viz)
    Checking sci-sims v0.1.0 (/Users/weltgeist.ai/dev/yzak_adventure/science/crates/sci-sims)
    Checking sci-app v0.1.0 (/Users/weltgeist.ai/dev/yzak_adventure/science/crates/sci-app)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.53s

$ cargo test --workspace
     Running unittests src/main.rs (.../sci-app-...)
test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.75s
     Running unittests src/lib.rs (.../sci-core-...)
test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
     Running unittests src/lib.rs (.../sci-sims-...)
test result: ok. 184 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 84.97s
     Running unittests src/lib.rs (.../sci-viz-...)
test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
   Doc-tests sci_core / sci_sims / sci_viz
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

All green, no warnings, output pristine.

## Concerns / notes for the controller

1. **Camera target is 13.0, not the reviewer's "≈ 11.0".** The reviewer's 11.0 was
   estimated before the balloon was moved onto the mouth: with the prescribed
   `center_z = 15.0 + radius` the balloon top reaches z = 25.4 at full inflation, and a
   target of 11.0 still leaves the balloon rim at screen y ≈ 28 with the label at ≈ 4
   (i.e. clipped). 13.0 is the value that actually satisfies "label not clipped +
   balanced framing" (top margin 60 px, bottom margin 82 px in a 474 px canvas).
   The finding allowed this ("Lower camera target … and/or place label below balloon top
   edge; keep framing balanced") — the target was raised rather than the label moved
   below the top edge, because the label still reads as "above the balloon" that way.
2. **The connector line was dropped rather than re-targeted** (the review allowed either).
   With the balloon bottom exactly on the mouth (`min z == 15.0`) a connector line would
   have zero length.
3. **CO₂ curve semantics changed**: it is now "% of the 4 份 citric acid charge used up"
   rather than "% of the balloon capacity". The readouts are untouched
   (`累计二氧化碳 … 份`), so nothing in the panel copy contradicts the chart.
4. The balloon is now a large shape (radius up to 5.2 world units against a 6-unit-wide
   bottle body) — the same exaggerated radius as before, but now fully visible above the
   neck instead of overlapping the bottle. This is intentional per the design spec
   ("气球体积 ∝ CO₂ 量为示意放大").
5. No screenshot was possible from the terminal (no display); the visual claims above
   were verified numerically by projecting the scene through the real camera code
   (`sci_viz::Camera3D::project`) into a 900×474 viewport, which is the same method the
   review used.
