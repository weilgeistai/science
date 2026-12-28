# Task 2 review package — sci-viz ActionBar 激活态

No git in this repo: review the files directly on disk (they contain the complete change).
Task brief: `.superpowers/sdd/2026-12-26-sound-waves/task-2-brief.md`
Implementer report: `.superpowers/sdd/2026-12-26-sound-waves/task-2-report.md`

## Files changed
- MODIFIED: `crates/sci-viz/src/panel.rs` — `ActionBar::show(ui, actions, active: &[&str])`; id in `active` → fill `Color32::from_rgb(217, 119, 6)` (amber), else `rgb(37, 99, 235)`; existing test call sites updated to `&[]`; new test `action_bar_renders_active_buttons_headlessly`.
- MODIFIED: `crates/sci-app/src/simulation.rs` — only line ~118: `ActionBar::show(ui, &actions, &[])`. (The same file was also modified at its END by a separate co2-balloon fix wave — not part of this task; ignore changes outside the ActionBar call.)

## Verification (implementer ran; you may spot-check)
`cargo fmt --all -- --check && cargo clippy -p sci-viz -p sci-app --all-targets -- -D warnings && cargo test -p sci-viz && cargo test -p sci-app`
→ sci-viz 23 passed, sci-app 23 passed, output pristine.

Read-only review: do not mutate the working tree; do not dispatch subagents.
