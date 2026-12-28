# Final review findings — CO₂ balloon (sim #16)

Verdict: No — not ready to accept. Fix wave (one fix subagent, then one scoped re-review).

## Critical

**C1. Balloon polygon is built in the horizontal XY plane → renders as a flat horizontal lens on the front camera, not a balloon.**
`crates/sci-sims/src/reaction/mod.rs:325-336` builds the 16-gon as `Vec3::new(cos*r, sin*r, center_z)` (constant z). Bottle/liquid/labels are in XZ (vertical); sibling fire sim draws shapes in XZ. Measured in the app canvas (900×474): at 5 scoops bbox 153×13 px; at 2 scoops 123×13 px — height barely changes. Also the neck→balloon connector line (`reaction/mod.rs:350-356`) runs from z=15 down to `center_z - radius` (12.8 at 100%), pointing down into the bottle body while the disc floats above the neck at z=18.
Fix: build polygon in XZ plane, e.g. corners `Vec3::new(cos*r, 0.0, center_z + sin*r)`; place so the balloon's bottom rests on the neck mouth (`center_z = NECK_TOP_Z + radius`, i.e. `15.0 + 1.2 + 4.0*frac` — keep the actual radius formula consistent with existing constants/readouts); drop or re-target the connector line to the balloon's lower edge. Add/extend a test that pins the plane/vertical extent (e.g. corners have y == 0 and z-range grows with inflation, or top corner z > NECK_TOP_Z + 1.0).

## Important

**I1. Chart series are numerically identical below the cap and CO₂ series is clipped out of the plot at ≥3 scoops.**
`reaction/mod.rs:192-199` records `[time, co2/BALLOON_CAP_CO2*100, frac*100]` and `reaction/mod.rs:454-465` plots them as "CO₂ 产量 (%)" and "气球大小 (%)"; since `frac = min(co2/CAP, 1)`, below the cap they're one line twice. Max y per series (measured): 1 scoop 36.5/36.5; 2 scoops 75/75; 5 scoops 151.9/100. With `y_range: Some((0.0, 105.0))` (`reaction/mod.rs:471`) the CO₂ curve leaves the plot at 3/4/5 scoops. Spec asks for two different quantities.
Fix: plot CO₂ against its own ceiling (e.g. `co2 / ACID_AMOUNT * 100`, max ≈ 99%) or as 份, so both curves differ and stay inside 0–105. Keep the two series names meaningful and update the default-2-scoop assertions in tests accordingly (2 scoops: CO₂ ≈ 1.95/4 → ~49%, balloon 75%); README/note wording if it quotes percentages.

**I2. "spoon hides after adding" assertion is vacuous.**
`reaction/mod.rs:798-801` asserts on `scene.spheres` with `COLOR_SPOON`, but the spoon is a polygon (bowl, :373-381) and a line (handle, :366-372) — never a sphere. Assertion passes regardless.
Fix: assert on the real primitives: after adding, `!out.scene.polygons.iter().any(|p| p.color == COLOR_SPOON)` and `!out.scene.lines.iter().any(|l| l.color == COLOR_SPOON)`; in the Empty-state scene test assert positive presence of both a `COLOR_SPOON` polygon and a `COLOR_SPOON` line.

## Minor

**M1. README overstates 1-scoop balloon size.** `README.md:363`: "1 勺小苏打先耗尽、气球只到约 35%" — model yields 36.5% rendered "37 %". Change to 约 37 %. Also "约 10–12 秒反应完" measured 12.27 s — acceptable; may widen to 10–13 秒 or leave.

**M2. "气球 (balloon)" label clipped at top of canvas at high inflation; vertical framing bottom-heavy.** Label anchor `center_z + radius + 1.5` (:357-362) projects to screen y = 7.3 at 5 scoops in 900×474. Lower camera target (`initial_view` target z 9.0 → ≈ 11.0, `reaction/mod.rs:545-552`) and/or place label below balloon top edge; keep framing balanced. If initial_view target changes, update the headless test assertion (`simulation.rs` co2 test asserts camera pitch 0.30; check whether it asserts target z) and any reaction unit test.

**M3. `POWDER_GRAINS / COLOR_POWDER / COLOR_LIQUID / COLOR_BUBBLE_RGB` are `pub(crate)` but used only inside reaction module** (:57-60) → plain `const`. Cosmetic.

## Verification required

`cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace` (all green, pristine). Update test counts in README only if the total changes. No git — do not commit. Report to `.superpowers/sdd/2026-12-26-co2-balloon/fix-report.md`.
