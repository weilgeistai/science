# Review package — 小苏打与柠檬酸吹气球 (CO₂ Balloon)

No git in this repo: review the files directly on disk (they contain the complete change).
Note: the friction-fire sim (crates/sci-sims/src/fire/) is a sibling completed earlier — already
reviewed and accepted; review THIS change only, but flag any cross-module inconsistency you see.

## What was implemented

New simulation #16 「小苏打与柠檬酸吹气球」: button-driven acid-base reaction demo. Add baking
soda → pour citric acid → CO₂ bubbles → balloon inflates ∝ gas, capped at 100%. Teaches
limiting reagent (acid fixed at 4 份, soda 1–5 勺 slider; 2 勺 → ~75% balloon in ~12 s;
5 勺 → capped with soda leftover; 1 勺 → soda exhausts first).

## Files to review (complete change)

- **New:** `crates/sci-sims/src/reaction/mod.rs` — whole simulation: exponential-decay reaction
  kinetics on the reactive pair min(soda, acid), Stage machine (Empty→PowderAdded→Reacting→Done),
  guarded actions (add_soda/pour_acid with hints on wrong order/repeats), frozen scoop amount at
  add time, chart (CO₂% + balloon% series, 气球满 reference line), 5 readouts, initial camera
  preset (yaw 0 / pitch 0.30 / distance 42 / target (0,0,9)), scene (bottle lines, liquid polygon,
  soda grains shrinking, bubbles fading with rate, inflating balloon, spoon before adding, labels),
  18 unit tests.
- **Modified:** `crates/sci-sims/src/lib.rs` — `pub mod reaction;` + `reaction::descriptor()` in
  `catalog()` right after mixtures (chemistry branch 2: 化学反应).
- **Modified:** `crates/sci-app/src/home.rs` — chemistry groups now 2 (溶液[mixtures],
  化学反应[co2_balloon]).
- **Modified:** `crates/sci-app/src/simulation.rs` — headless test
  `co2_balloon_screen_renders_headlessly_through_full_reaction` (renders empty state, then
  add_soda + pour_acid, advances 25 s, asserts 反应结束 + ~75% balloon, renders again).
- **Modified:** `README.md` — 6 spots (count 15→16, catalog item 16, 运行说明 section,
  architecture reaction line, 科学依据 subsection, test count 218→237 + coverage list).
- Spec: `docs/superpowers/specs/2026-12-26-co2-balloon-design.md`
- Plan: `docs/superpowers/plans/2026-12-26-co2-balloon.md`

## Verification (already run, you may re-run)

`cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`
→ 237 passed (sci-app 22 / sci-core 13 / sci-sims 180 / sci-viz 22).

## Plan's Review Focus (check each deliberately)

1. 乱序/重复按钮连点（空瓶倒酸、重复加料、重复倒酸）→ hints only, state/numbers unchanged →
   `action_order_and_repeat_are_guarded`.
2. 加料后改「小苏打量」滑块 → frozen amount → `changing_scoop_param_after_adding_freezes_amount`.
3. 反应结束后长期运行 → stable Done, CO₂ frozen, finite → `done_state_is_stable_over_time`.
4. 极端/非有限 dt → ignored → `non_finite_or_zero_dt_is_ignored`.
5. 反应中途重置 → all zeroed → `reset_clears_everything`.

## Executor rulings made during execution (weigh these)

1. Spec contradiction: design doc's Empty state said "已有柠檬酸溶液" while its own button list
   has 「倒入柠檬酸溶液」— resolved toward the button list: bottle starts empty, acid is poured
   by the button (plan header records this).
2. METADATA note: straight quotes 防"炸" broke the string literal → 「炸」; plan's note draft had
   stray English "whichever 更少的那份说了算" → 「哪份先用完就听哪份的」.
3. Plan's test code chained `.find()` off the `sim.output()` temporary (borrow error) in two
   tests → bound to `let out` first.
4. Six scene constants (MAX_SCOOPS/POWDER_GRAINS/COLOR_*/COLOR_SPOON) moved from Task 1 to
   Task 2 (dead_code deny; same precedent as the fire plan).
5. Plan test `powder_scene_shows_grains_and_hides_spoon` contradicted itself (name says the spoon
   hides after adding; assertion said the spoon is still there) → assertion fixed to match the
   name and the drawing rule (spoon only in Empty).
6. clippy manual_clamp: `min(ACID_AMOUNT).max(1e-3)` → `clamp(1e-3, ACID_AMOUNT)` (input is a
   validated slider value, bounds always ordered).

## Read-only review

Do not mutate the working tree or any file. Running `cargo test`/`cargo clippy` is allowed.
Do not dispatch subagents; review everything yourself.
