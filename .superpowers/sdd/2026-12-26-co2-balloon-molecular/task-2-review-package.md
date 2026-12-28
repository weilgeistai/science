# Task 2 review package — sci-app co2 headless tests to new scale

No git: read files on disk.
Task brief: `.superpowers/sdd/2026-12-26-co2-balloon-molecular/task-2-brief.md`
Report: `.superpowers/sdd/2026-12-26-co2-balloon-molecular/task-2-report.md`

## Files changed
- MODIFIED `crates/sci-app/src/simulation.rs` — ONLY the two test functions `co2_balloon_screen_renders_headlessly_through_full_reaction` and `co2_balloon_label_stays_inside_the_canvas_at_full_inflation`:
  - first test: camera asserts yaw 0 / pitch 0.30 / distance ≈ 40.0 / target.z ≈ 13.5; advance 1200×1/60 (20 s); balloon readout contains "67"; new "已生成" readout contains "132 / 198 个"; `output.inset` title == "分子特写 (molecular close-up)".
  - second test: 5 scoops, advance 1200 steps; projection/margin assertions unchanged (none relaxed, none failed).

## Verification (implementer ran)
`cargo fmt --all -- --check` clean; `cargo clippy -p sci-app --all-targets -- -D warnings` clean; `cargo test -p sci-app co2_balloon` → 2 passed; `cargo test -p sci-app` → 28 passed (includes concurrent sound-waves tests/audio module).

Read-only review; do not mutate; do not dispatch subagents.
