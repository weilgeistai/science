# Task 4 review package — 3D 玻璃瓶 + 3D 球形气球 + 到达的 CO₂ 在气球里漂浮

No git: review files on disk.
Task brief: `.superpowers/sdd/2026-12-26-co2-balloon-molecular/task-4-brief.md`
Report: `.superpowers/sdd/2026-12-26-co2-balloon-molecular/task-4-report.md`

## Files changed
- MODIFIED `crates/sci-sims/src/reaction/mod.rs` — 3D glass bottle (3×32-segment XY rings at z 0/13.5/17 + 8 vertical body lines + 8 shoulder lines = 112 COLOR_GLASS lines), 3D liquid (XY disc polygon + 12 vertical translucent quads = 13 COLOR_LIQUID polygons + rim ring 32 lines → 144 COLOR_GLASS lines with liquid), balloon changed from 16-gon polygon+rim to a 3D `Sphere` (radius 1.4+3.4*frac, center (0,0,NECK_TOP_Z+radius), COLOR_BALLOON_FILL alpha 200), removed BALLOON_SIDES/COLOR_BALLOON_RIM; new `balloon_co2: Vec<BalloonCo2>` with seeded `slot`/`phase` generated in react_once; flight target = balloon center + slot*radius; arrived CO₂ drift inside balloon (scale 0.65, drift amplitude 0.06*radius); tests updated + 4 new.
- MODIFIED `crates/sci-app/src/simulation.rs` — ONLY co2_balloon_label_stays_inside_the_canvas_at_full_inflation bounds scan includes scene.spheres.
- MODIFIED `README.md` — co2_balloon wording (3D bottle / 3D liquid / 3D sphere balloon / CO₂ drifting inside balloon), test count 261→265.

## Implementer-reported concerns to weigh
1. Balloon alpha 200 (78% opaque): with depth sorting, far-side (y>0) balloon CO₂ half may be occluded; if too faint, lower alpha ~120 (not changed per pinned spec).
2. Worst-case molecule half-width 0.273 + drift ≤0.104·r + slot ≤0.72·r ≈ 1.02·r at smallest balloon (r 1.417) could slightly poke outside; deterministic seed measured max 0.84 at 5 scoops full balloon, tests pass.

## Verification (implementer ran)
`cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace` → 265 passed (sci-app 28 / sci-core 15 / sci-sims 199 / sci-viz 23), pristine.

Read-only review; do not mutate; do not dispatch subagents.
