# Review package — 摩擦生火（钻木取火）模拟

No git in this repo: review the files directly on disk (they contain the complete change).

## What was implemented

New simulation #15 「摩擦生火·钻木取火」(fire drill) for the Rust/egui children's science platform,
following the platform's established model/viz separation (sim outputs plain data; UI is generic).

## Files to review (complete change)

- **New:** `crates/sci-sims/src/fire/mod.rs` — the whole simulation: heat model
  (Q = pressure·μ·distance, Newton cooling), stage machine (idle→rubbing→smoking→ember→lit),
  blow action, chart + 5 readouts, initial camera preset, 3D scene rendering
  (board/spindle/cap/socket/dust/smoke/ember/tinder/flame), 19 unit tests.
- **Modified:** `crates/sci-sims/src/lib.rs` — `pub mod fire;` + `fire::descriptor()` in `catalog()`
  (right after water, same 热学 branch).
- **Modified:** `crates/sci-app/src/home.rs` — group test: 热学 branch now asserts 2 sims
  `[water, fire_drill]`.
- **Modified:** `crates/sci-app/src/simulation.rs` — new headless full-sequence screen test
  `fire_drill_screen_renders_headlessly_through_full_sequence`.
- **Modified:** `README.md` — 6 spots: count 14→15, catalog item 15, 运行说明 section,
  architecture fire line, 科学依据「### 摩擦生火（钻木取火）」subsection, 开发与验证
  test count 197→217 + coverage list.
- Design doc: `docs/superpowers/specs/2026-12-26-friction-fire-design.md`
- Plan: `docs/superpowers/plans/2026-12-26-friction-fire.md`

## Verification (already run, you may re-run)

`cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`
→ 217 passed (sci-app 21 / sci-core 13 / sci-sims 161 / sci-viz 22).

## Plan's Review Focus (inputs the plan's tests do NOT exercise — check each deliberately)

1. **极端/非有限拖动输入**（NaN、一帧几万 px）——期望：非有限分量被忽略、温度保持有限有界，
   不 panic 不 NaN → covered by `non_finite_drag_is_ignored` + `extreme_rubbing_stays_finite`.
2. **没有火种时狂点吹气**——期望：永远点不着、点燃进度不受影响，读数提示「吹气无效」→
   `blow_without_ember_does_not_light`.
3. **火种存续与温度解耦**——温度掉回阈值下火种不瞬间消失，仍可吹燃，直到 life 耗尽 →
   `ember_survives_cooling_and_can_still_light`.
4. **transport 重置后一切归零** → `reset_clears_everything`.
5. **长时间连续运行** → `history_stays_bounded`.

## Executor rulings made during execution (weigh these)

1. Two planned test values contradicted the pinned constants (rub_to_ember overheats to ~790°C):
   cooling test idle 60 s→120 s; ember_survives test now stops rubbing right after crossing the
   threshold. Spec intent unchanged.
2. `ember_smolders_out_without_blowing` same root cause: while contact ≥300°C an ember legitimately
   re-forms; test now uses stop-at-threshold setup.
3. Four COLOR_* constants moved from Task 1 to Task 2 (dead_code deny in Task 1).
4. `pub mod fire;` placed alphabetically (after earth, before flow), not "after biology" as the plan said.
5. Non-test NaN/≤0 dt guard added in `step()` (platform 非有限值防护 norm).

## Read-only review

Do not mutate the working tree or any file. Running `cargo test`/`cargo clippy` is allowed.
Do not dispatch subagents; review everything yourself.
