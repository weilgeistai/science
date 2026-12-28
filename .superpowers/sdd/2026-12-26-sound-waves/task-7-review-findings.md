# Task 7 review findings — sci-app 无头整屏测试 (sound_waves)

**Verdict: APPROVED** — 0 Critical / 0 Important / 0 new Minor. 1 environmental note (molecular task's fmt dirt, not Task 7's).

## Token-level conformance (brief ↔ file)
`crates/sci-app/src/simulation.rs:1042-1126` vs `task-7-brief.md` Step 1 code block, compared with a
string-literal-aware tokenizer (rustfmt-insensitive, byte-sensitive inside literals):
- **660 tokens = 660 tokens, IDENTICAL.** All 20 string literals byte-equal, including the CJK
  assertions `"C 大三和弦"`, `"/ 15.0 s"`, `"未播放"`, `"播放歌曲"`, `"和弦"`.
- Only 4 physical-line expansions vs the brief (stripped-line diff), exactly matching recorded
  deviation 1: `trigger_action(id).expect(...)` chain, the two `assert!(progress.value...)`, the
  final `assert_eq!`. Same class as the Task 6 precedent (CJK width), assertions untouched.

## Deviations ruling
1. **rustfmt expansion (4 sites)** — 采纳. Mechanically verified to be whitespace/line-break only.
2. **No `target.z == 12` assertion** — 采纳. The brief's pinned text genuinely omits it; the z pin
   lives on the model side and is enforced by `acoustics/mod.rs:1402 initial_view_is_front_on_keyboard`
   (preset target z 12.0 at line 957). Adding an assertion would have violated "implement brief
   verbatim". Correct call.

## Non-vacuity (static judgment)
The test would fail on:
- **play_song broke** → `expect("play_song action")` panics (action removed/renamed); if the action
  became a silent no-op, the `"/ 15.0 s"` assertion fails (readout stays "未播放"). The final
  "未播放" assert alone could not catch this — the mid-test playing assert is load-bearing.
- **Song completion logic broke** (`elapsed >= SONG_SECONDS` gate, acoustics/mod.rs:788) → after
  960 frames the readout would still be "… / 15.0 s", not containing "未播放" → fails.
- **Camera preset regressed** → yaw/pitch/distance-72 asserts (file 1051-1053) fail;
  `SimSession::new` applies `initial_view()` (app.rs:35-38), acoustics preset is
  yaw 0 / pitch 0 / distance 72 (acoustics/mod.rs:950-958).
- **Chord readout / active_actions / subject broke** → the three respective asserts fail
  ("C 大三和弦" value exists in acoustics/mod.rs:322; active_actions at 940-948; Subject::Physics
  at METADATA line 24).
Timing math verified: `SimRunner::advance` FIXED_DT = 1/120 (runner.rs:6), so advance(1/60) = 2
steps → 30/60/960 frames = 0.5/1.0/16.0 s; 16 s > SONG_SECONDS 15.0 (acoustics/mod.rs:67). ✓
Not covered by this test *by brief design* (covered elsewhere, no action): waveform-chart absence
(Task 4 unit tests destructure and pin chart contents, acoustics/mod.rs:1048-1093); visual lit keys
in the scene (only action-bar `active_actions` asserted here; Task 5 mutation-verified the lit
branch per progress.md:45).

## Additivity (git-less forensics)
Task 7 window: brief 17:22:25 → report 20:28:09. Exactly **one** code file changed in that window:
`crates/sci-app/src/simulation.rs` (mtime 20:26:07; md5 `bc8ce727…` still current at review end).
- Files at 20:16:19 / 20:17:00 / 20:18:59 (home.rs, sci-sims/lib.rs, acoustics/mod.rs) = Task 6,
  all predate the append. Cargo.lock 18:12:45 (Task 3 rodio), Cargo.toml untouched since 12-19.
- co2 pins intact (file 862-1040): camera distance 40 (875), target z 13.5 (880), pitch 0.30 (873),
  thresholds 1e-3, "67%" (919), "132 / 198 个" (929), inset title (935), Subject::Chemistry (945).
- Diff of `co2_balloon_screen_renders_headlessly_through_full_reaction` vs the OLD
  2026-12-26-co2-balloon.md pinned text shows exactly 4 deltas — all are the *molecular* plan's
  documented changes (distance-40 message, 1200 frames / "20 s 后", 67% instead of 75%, added
  "已生成 132 / 198 个" block). Molecular-era state, untouched by sound-waves T7.
- `grep -i audio crates/sci-app/src/simulation.rs` → 0 hits. `show()` (lines 16-225) only calls
  Simulation methods (advance/output/actions/param/trigger/drag/reset_interaction); audio engine
  stays in app.rs. Headless path never touches the device. ✓

## Measured (this machine, 2026-12-26 ~20:3x)
- `cargo fmt -p sci-app -- --check` → clean. `cargo fmt -p sci-core -p sci-viz -- --check` → clean.
- `cargo fmt --all -- --check` → **fails in `crates/sci-sims/src/reaction/{mod,molecules}.rs`
  only** (2 hunks at first attempt, 3 hunks after retry) — molecular Task 7's live TDD edits,
  outside sound-waves T7's scope. Both measurements noted.
- `cargo clippy --workspace --all-targets -- -D warnings` → first attempt: `sci-sims` failed to
  compile with 9 errors, all unused/never-read items in reaction/molecules.rs + reaction/mod.rs
  (molecular half-state). After the prescribed ~60 s wait, retried once: **clean, 0 warnings**.
- `cargo test -p sci-app` → **35 passed, 0 failed**, incl. `sound_waves_screen_renders_headlessly_
  through_song ... ok` and both co2_balloon tests. Matches the report's 35.
- `cargo test --workspace` → **306 passed, 0 failed** (sci-app 35 / sci-core 15 / sci-sims 233 /
  sci-viz 23). sci-sims was 229 when Task 7 measured (workspace 302); the molecular task landed
  +4 tests during this review — both totals all-green, difference fully accounted for by
  reaction/* growth, not by sound-waves files.

## Checked items
- [x] Brief test token-identical (660/660, 20 literals byte-equal) modulo 4 recorded rustfmt expansions
- [x] Assertions real: camera yaw≈0/pitch≈0/distance 72; "C 大三和弦"; "/ 15.0 s"; "未播放"; Subject::Physics
- [x] Non-vacuity judged statically: play_song, completion, camera, chord, active_actions, subject all would fail
- [x] Additivity: single-file change in task window; co2 pins byte-intact; no other file touched
- [x] `grep -i audio simulation.rs` empty; show() headless path touches no audio
- [x] co2_balloon pinned tests untouched (molecular-era deltas only)
- [x] fmt (sci-app scope) / clippy (workspace) / sci-app 35 / workspace 306 green
