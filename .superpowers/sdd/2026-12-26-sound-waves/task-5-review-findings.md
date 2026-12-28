# Task 5 review findings — acoustics 键盘场景与初始视角

Reviewer: fresh independent reviewer (static conformance + mutation-thinking + measured runs).
Files reviewed: `crates/sci-sims/src/acoustics/mod.rs` only (reviewed read-only; not a git repo, so
untouched-ness of other files verified by mtime + content scope instead of diff).

## Verdict

**Spec ✅ / Quality: Approved. 0 Critical / 0 Important / 0 new blocking Minor.**
1 deferred Minor (brief-inherent test-coverage note). 2 recorded deviations both ruled benign.

## Pinned conformance (static, vs task-5-brief.md)

Brief pinned values → mod.rs (file:line):

| Item | Brief | Code | OK |
|---|---|---|---|
| `KEY_WIDTH` 9.0 / `KEY_GAP` 0.8 / `KEY_HEIGHT` 24.0 | brief:12-14 | mod.rs:76-78 | ✅ |
| `KEY_LETTERS` ["C","D","E","F","G","A","B"] | brief:15 | mod.rs:79 | ✅ |
| `COLOR_KEY_WHITE` (250,248,240) | brief:16 | mod.rs:80 | ✅ |
| `COLOR_KEY_ACTIVE` (59,130,246) | brief:17 | mod.rs:81 | ✅ |
| `COLOR_KEY_EDGE` (30,41,59) | brief:18 | mod.rs:82 | ✅ |
| `COLOR_KEY_TEXT_DARK` (30,41,59) | brief:19 | mod.rs:83 | ✅ |
| `COLOR_KEY_TEXT_LIT` (255,255,255) | brief:20 | mod.rs:84 | ✅ |
| total width 7×9.0+6×0.8 = 67.8, `x_left` −33.9 | brief:22 | mod.rs:534-535 (computed) | ✅ (deviation 1, benign — see below) |
| per-key `x0`/`x1` formula | brief:22 | mod.rs:537-538 | ✅ (key0 = [−33.9,−24.9] … key6 = [24.9,33.9], symmetric) |
| polygon corner order (x0,0,0)→(x1,0,0)→(x1,0,H)→(x0,0,H) | brief:23 | mod.rs:544-552 | ✅ |
| fill `lit_keys()[i]` ? ACTIVE : WHITE | brief:23 | mod.rs:539-543 | ✅ |
| 4 lines per key (bottom/right/top/left), EDGE, width 0.35, `dashed: false` | brief:24 | mod.rs:553-570 | ✅ (deviation 2, benign — see below); 7×4 = 28 |
| label `at` ((x0+x1)/2, 0.1, 6.0), letter, lit ? TEXT_LIT : TEXT_DARK, size 26.0 | brief:25 | mod.rs:571-580 | ✅ |
| `initial_view()` yaw 0 / pitch 0 / distance 72 / target (0,0,12) | brief:26 | mod.rs:943-950 | ✅ exact struct fields |
| `output()` calls `add_scene(&mut scene)` | brief Step 2 | mod.rs:789-791 | ✅ |

Corner order, line winding (bottom→right→top→left, counterclockwise closing), z range 0→24 on the
y=0 plane, and label y=0.1 (in front of the face, avoids z-fighting) all match the brief exactly.

## Test integrity (4 pinned tests)

All 4 present in `mod.rs` tests (rustfmt-wrapped but semantically verbatim vs brief):
- `keyboard_scene_draws_seven_keys_with_labels` — mod.rs:1325-1345. Counts 7/28/7, letter order
  C→B, polygon color WHITE + 4 finite corners, label color DARK + finite at, labels[0].x < labels[6].x.
- `pressed_key_lights_only_that_key` — mod.rs:1347-1371. key_c → lit == [0], label 0 LIT /
  label 1 DARK, second trigger → all WHITE (release path covered).
- `song_lights_melody_letter_key_and_chord_keys` — mod.rs:1373-1390. 0.7 s → lit == [0,2,4]
  (melody C5 + chord C4/E4/G4 → letter keys C, E, G).
- `initial_view_is_front_on_keyboard` — mod.rs:1392-1404. Exact `CameraPreset` equality.

Mutation-thinking (static, no mutation run by reviewer):
- **lit-color inversion** → caught 3 ways: rest-state WHITE assert (mod.rs:1335), lit == [0]
  (mod.rs:1360), lit == [0,2,4] (mod.rs:1389). Implementer's recorded mutation run (branch inverted
  → 3 red, restored → 24 green) is consistent with this static analysis.
- **lost label** → caught by labels.len()==7 + letters order (mod.rs:1331-1333).
- **wrong z-range / line width / edge color / label z=6.0 / exact x coordinates** → NOT caught by
  the pinned tests (they only pin counts, colors, finiteness, x ordering, letters). Verified
  statically against the brief instead; the brief chose these tests, so this is brief-inherent.
  Recorded as deferred Minor (a) below.
- **initial_view field mutation** (distance/target/yaw) → caught by exact struct equality.

Also confirmed: `deterministic_same_steps_same_output` (mod.rs:1278) compares whole `SimOutput`,
and Polygon/Line/Label are all `PartialEq` (sci-core/src/output.rs:44,64,73) — scene output is
determinism-covered without new assertions, as the report claims.

## Scope hygiene

- Zero `allow(` in `crates/sci-sims/src/acoustics/` (grep exit 1). The Task-4 scoped
  `#[allow(dead_code)]` on `lit_keys` is gone; `lit_keys` is genuinely consumed at mod.rs:533, so
  removal is justified and clippy `-D warnings` stays clean.
- `descriptor()` absent from acoustics (only doc mentions at mod.rs:10-11 saying it belongs to
  Task 6) — correct per progress.md ruling.
- Module doc updated (mod.rs:9-11): scene "was filled by Task 5"; descriptor/catalog = Task 6.
- `crates/sci-app/src/home.rs`: no `sound_waves` entry, mtime 16:04 (pre-Task-5) — untouched ✅.
- `crates/sci-app/src/simulation.rs`: contains exactly the Task-4 wiring
  (`ActionBar::show(ui, &actions, &active_ids)` at :119, `initial_view` → `set_reset_camera` at
  :140) and nothing acoustics-scene-specific; co2 pins intact in
  `crates/sci-sims/src/reaction/mod.rs`:978-981 (`distance: 40.0`, `target` z 13.5) ✅.
- `README.md` mtime 20:10 = concurrent molecular Task 6 (expected per ledger), not Task 5 scope.
- No `MUTATION` residue in acoustics/mod.rs.

## Measured runs (2026-12-26, this machine)

- `cargo fmt --all -- --check` → exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings` → Finished, 0 warnings.
- `cargo test -p sci-sims acoustics` → **24 passed; 0 failed** (204 filtered; 20 Task-4 + 4 new —
  brief said "23 (19+4)"; Task 4 ledger already ruled the brief undercounted 19 vs 20 listed, so
  24 is the correct expectation).
- `cargo test --workspace` → sci-core 15 / sci-viz 23 / sci-sims 228 / sci-app 34 = **300 passed,
  0 failed** on first attempt. Concurrency note: molecular Task 6 was live (reaction/mod.rs mtime
  20:03, molecules.rs 20:04, README 20:10 during this review) but no reaction failure mixed in —
  no retry needed, matches the report's 300 exactly.

## Deviations ruling

1. **`x_left` computed (`-total_width/2`) instead of literal −33.9 — benign, accepted.** Not just
   mathematically equal: in f32, `7.0*9.0 + 6.0*0.8` rounds to the same value as literal `67.8f32`,
   and `/2.0` gives the same bits as literal `-33.9f32`, so there is zero floating-point
   behavioral difference. Single-source-of-truth is arguably better than the literal. Pinned tests
   don't assert exact x, so nothing weakens.
2. **Edge lines via 4-tuple `(from,to)` loop — benign, accepted.** Tuple order is exactly
   bottom → right → top → left, each becoming a `Line` with EDGE color, width 0.35, `dashed: false`;
   7×4 = 28 lines. Equivalent to the brief's enumerated description.

No other deviations found on static comparison.

## Findings list

- **Critical:** none.
- **Important:** none.
- **Minor (deferred):**
  - (a) Pinned tests pin no geometry numbers (key z-range 0→24, line width 0.35, EDGE color,
    label z=6.0 / y=0.1, exact x0/x1 are all unasserted; only counts/colors/finite/ordering are).
    Brief-prescribed test set, so not a Task 5 fault; geometry verified statically this round.
    If a future task edits `add_scene`, a geometry-pinning test (e.g. exact `corners` of key 0 and
    one `Line`) would be the cheapest guard.
- **Info (cosmetic, no action):** mod.rs:9-11 reads "Task 4 scope: … the 3D keyboard scene … was
  filled by Task 5" — the sentence under the "Task 4 scope" heading describing Task 5's work reads
  slightly oddly. Wording only.

## Checked items (checklist)

- [x] 7 polygons, corner order, per-branch colors
- [x] 28 lines (4/key, order bottom/right/top/left, width 0.35, solid, EDGE)
- [x] 7 labels, position/size/letter/lit-dependent color
- [x] Layout math: 67.8 total, x_left −33.9, keys symmetric about x=0
- [x] `initial_view` exact (yaw/pitch/distance/target)
- [x] 4 pinned tests present and asserting pinned values
- [x] Mutation-thinking: inversion/lost-label caught; z-range noted as untested (deferred minor)
- [x] Zero `allow(dead_code)`; `descriptor()` still absent
- [x] catalog/home.rs untouched; simulation.rs Task-4 wiring intact; co2 camera 40/13.5 intact
- [x] fmt / clippy / acoustics 24 / workspace 300 measured
- [x] 2 recorded deviations judged benign
