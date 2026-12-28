# Task 2 Report: sci-viz `ActionBar` 激活态

**Status:** DONE
**Date:** 2026-12-26

## What was implemented

1. `crates/sci-viz/src/panel.rs` — `ActionBar::show` signature changed to
   `pub fn show(ui: &mut Ui, actions: &[ActionSpec], active: &[&str]) -> Option<&'static str>`.
   - Buttons whose `action.id` appears in `active` are filled with the amber active color
     `egui::Color32::from_rgb(217, 119, 6)`; all others keep `egui::Color32::from_rgb(37, 99, 235)`.
   - Fill is computed per action inside the `horizontal_wrapped` closure, so the choice is
     per-button, not per-bar.
   - Click semantics unchanged: still returns the clicked action id (`Option<&'static str>`),
     hover text unchanged, min size / stroke / label styling unchanged.
   - Doc comment extended with one English line explaining `active`.
2. `crates/sci-viz/src/panel.rs` — existing test `param_panel_and_readouts_render`: both
   `ActionBar::show` calls updated to pass `&[]` as the new argument.
3. `crates/sci-viz/src/panel.rs` — new test `action_bar_renders_active_buttons_headlessly`
   added verbatim from the brief (two `ActionSpec`s: `key_c` / `play_song`; rendered with
   `&[]`, `&["key_c"]`, `&["key_c", "play_song"]`; each asserts `None`).
4. `crates/sci-app/src/simulation.rs:118` — the only production call site changed to
   `ActionBar::show(ui, &actions, &[])`. Nothing else in that file was touched (the co2 test
   region edited concurrently by another agent was left alone).

No new dependencies. No ledger (`.superpowers/`) files other than this report were modified.
No git operations performed.

## TDD / verification commands and output

Command run (from `/Users/weltgeist.ai/dev/yzak_adventure/science`):

```
cargo fmt --all -- --check && cargo clippy -p sci-viz -p sci-app --all-targets -- -D warnings && cargo test -p sci-viz && cargo test -p sci-app
```

Result: **pristine** (exit code 0).

- `cargo fmt --all -- --check`: no diff. (First attempt failed with a fmt diff on the
  multi-line `assert_eq!` in the new test; the test was reformatted to the single-line form
  rustfmt wants and the command then passed.)
- `cargo clippy -p sci-viz -p sci-app --all-targets -- -D warnings`: `Finished dev profile`,
  no warnings.
- `cargo test -p sci-viz`: `test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`
  — includes `panel::tests::action_bar_renders_active_buttons_headlessly ... ok` and
  `panel::tests::param_panel_and_readouts_render ... ok`. Doc-tests: 0 passed.
- `cargo test -p sci-app`: `test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`
  (the brief predicted 22; the extra test is the concurrently added co2 balloon test, not a
  regression from this task).

## Files changed

- `/Users/weltgeist.ai/dev/yzak_adventure/science/crates/sci-viz/src/panel.rs`
- `/Users/weltgeist.ai/dev/yzak_adventure/science/crates/sci-app/src/simulation.rs`
- `/Users/weltgeist.ai/dev/yzak_adventure/science/.superpowers/sdd/2026-12-26-sound-waves/task-2-report.md` (this report)

## Self-review

- All call sites of `ActionBar::show` in the workspace were re-grepped after the change; the
  only remaining ones are the three in `panel.rs` tests plus the single `simulation.rs`
  production call, and all pass the new third argument.
- `active.contains(&action.id)` — `action.id` is `&'static str`, `active` is `&[&str]`, so
  `contains` compares `&&str` against `&&str`; this compiles and matches the brief exactly.
- Non-test code contains no `unwrap`/`expect`/`panic`/`todo`/`unimplemented`; the new code is
  pure straight-line logic with no panic paths.
- The active fill color was hard-coded inline as in the brief rather than added to
  `theme.rs`, keeping the change surgical. Worth noting for Task 7: if more than one module
  needs the amber, it should move to `theme::ACTIVE_FILL`.
- `simulation.rs` currently always passes `&[]`, so no simulation can yet show the amber
  state. That is intentional per the plan — Task 4 wires real active ids in.

## Concerns

- The sci-app test count is 23, not the 22 stated in the brief, because another agent added
  the co2 balloon test concurrently. Not caused by this task.
- The new test only asserts that rendering with active ids does not click anything; it does
  not assert the fill color itself (egui headless rendering does not expose the button fill
  easily). The amber-vs-blue distinction is therefore covered by code review rather than by
  an automated assertion. This matches the brief as written.
  **Superseded by fix round 1 below** — the reviewer showed the fill color *is* inspectable
  via `FullOutput::shapes`, and the test now asserts it.

---

# Fix round 1

**Status:** DONE

## Reviewer finding addressed

> **Important (crates/sci-viz/src/panel.rs:245-247): the new test asserts nothing about the
> active fill color.** The distinguishing behavior of Task 2 had zero automated coverage —
> replacing the `if active.contains(&action.id)` branch with a constant blue would still pass.

## What changed

Only `/Users/weltgeist.ai/dev/yzak_adventure/science/crates/sci-viz/src/panel.rs` (test module).
No production code changed in this round; `simulation.rs` untouched.

1. **New test helper `render_shapes`** (sibling of the existing `render` helper). It runs
   `egui::Context::run_ui` exactly like `render`, but instead of discarding the output it
   returns the painted shapes:
   ```rust
   fn render_shapes(mut ui_fn: impl FnMut(&mut Ui)) -> Vec<egui::epaint::Shape> {
       let ctx = egui::Context::default();
       let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
           egui::CentralPanel::default().show(ui, |ui| ui_fn(ui));
       });
       output.textures_delta.clear();
       output.shapes.into_iter().map(|clipped| clipped.shape).collect()
   }
   ```
   (`textures_delta.clear()` is required — dropping an unapplied `TexturesDelta` panics inside
   epaint. The first run of this fix failed with
   `Dropped TexturesDelta with 1 unapplied deltas` until the clear was added.)

2. **New test helper `count_rect_fill`** — counts painted `egui::epaint::Shape::Rect` shapes
   whose `fill` equals a given `egui::Color32`. This filters out the CentralPanel background
   rect and any non-rect (text mesh) shapes, so only the button frames are counted.

3. **Test `action_bar_renders_active_buttons_headlessly` rewritten** to assert the fill
   colors, not just the no-click result. It renders the same two actions
   (`key_c`, `play_song`) three times and checks:
   - `active = &[]` → 0 amber rects, 2 blue rects (both buttons inactive).
   - `active = &["key_c"]` → exactly 1 amber rect, exactly 1 blue rect (only `key_c` is active;
     `play_song` stays blue).
   - `active = &["key_c", "play_song"]` → exactly 2 amber rects, 0 blue rects.

   Colors are taken verbatim from the implementation contract:
   `active_fill = egui::Color32::from_rgb(217, 119, 6)` (amber),
   `inactive_fill = egui::Color32::from_rgb(37, 99, 235)` (blue).
   Each render still asserts `ActionBar::show(...) == None` (no accidental clicks), so the
   original no-click coverage is preserved alongside the new color coverage.

   Test name kept — it now verifies the active rendering as the name claims.

## Covering test / mutation check

To prove the new assertions actually cover the distinguishing behavior, the implementation was
temporarily mutated in-place (`let fill = egui::Color32::from_rgb(37, 99, 235);` replacing the
`if active.contains(&action.id)` branch) and the test re-run:

```
running 1 test
test panel::tests::action_bar_renders_active_buttons_headlessly ... FAILED
panicked at crates/sci-viz/src/panel.rs:275:9:
assertion `left == right` failed
  left: 0
 right: 1
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 22 filtered out
```

The mutation was then reverted from a backup copy and the full verification re-run green.
With the correct implementation in place the same assertion yields 1 amber rect for
`active = &["key_c"]`, so the test is neither vacuous nor order-dependent.

## Verification command and output

```
cargo fmt --all -- --check && cargo clippy -p sci-viz -p sci-app --all-targets -- -D warnings && cargo test -p sci-viz && cargo test -p sci-app
```

Result: **pristine** (exit code 0).

- `cargo fmt --all -- --check`: no diff. (First attempt wanted the `output.shapes.into_iter()...`
  chain split across lines; it was reformatted as rustfmt wants and then passed.)
- `cargo clippy -p sci-viz -p sci-app --all-targets -- -D warnings`: `Finished dev profile`, no
  warnings.
- `cargo test -p sci-viz`: `test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`
  — includes `panel::tests::action_bar_renders_active_buttons_headlessly ... ok` and
  `panel::tests::param_panel_and_readouts_render ... ok`. Doc-tests: 0 passed.
- `cargo test -p sci-app`: `test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`
  (unchanged from before this round; the extra test vs. the brief's 22 is the concurrently
  added co2 balloon test).

## Files changed (fix round 1)

- `/Users/weltgeist.ai/dev/yzak_adventure/science/crates/sci-viz/src/panel.rs` (test module only:
  two new helpers + rewritten test)
- `/Users/weltgeist.ai/dev/yzak_adventure/science/.superpowers/sdd/2026-12-26-sound-waves/task-2-report.md` (this fix report)

## Self-review (fix round 1)

- `render` (the original helper) is unchanged and still used by
  `param_panel_and_readouts_render`; `render_shapes` is an additive sibling, so no existing
  test lost coverage.
- `count_rect_fill` matches only `Shape::Rect` with an exactly-equal fill, which is robust to
  the panel background color and to text (drawn as mesh shapes).
- The count-based assertions (0/2, 1/1, 2/0) pin down both halves of the behavior: an id in
  `active` turns amber, and it does not affect the other buttons.
- All new code is in `#[cfg(test)] mod tests`, so the "no unwrap/expect/panic in non-test code"
  constraint is unaffected. No new dependencies. No git operations. Ledger untouched.

## Concerns (fix round 1)

- The amber fill is still hard-coded inline in `ActionBar::show` rather than shared via
  `theme.rs`. The test duplicates the two RGB literals, which means a change to the production
  colors requires updating the test too — acceptable here (a deliberate contract lock), but if
  Task 7 needs the amber elsewhere it should move to `theme::ACTIVE_FILL` and the test should
  reference that constant instead.
- The assertions assume egui paints each button frame as exactly one `Shape::Rect` with the
  requested fill. That is true for egui 0.38.1 (the pinned version), and the mutation check
  above confirms the coupling to the implementation is real rather than accidental.

