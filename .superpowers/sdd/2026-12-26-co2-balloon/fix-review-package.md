# Fix wave review package — CO₂ balloon final-review findings (C1, I1, I2, M1, M2, M3)

No git in this repo: review the files directly on disk.
Findings list: `.superpowers/sdd/2026-12-26-co2-balloon/final-review-findings.md`
Fix report: `.superpowers/sdd/2026-12-26-co2-balloon/fix-report.md`

## Files changed by the fix wave
- `crates/sci-sims/src/reaction/mod.rs` — C1 (balloon 16-gon moved to XZ plane, y==0, bottom on mouth z = NECK_TOP_Z + radius; connector line dropped), I1 (CO₂ series now co2/ACID_AMOUNT*100 labelled 柠檬酸用掉 %; balloon stays co2/CAP), I2 (spoon assertions on COLOR_SPOON polygon+line, positive in Empty, absent after adding), M2 (camera target z 9.0→13.0, label gap +1.0), M3 (four module-only consts → plain const), plus new/extended tests (claimed 3 sci-sims tests + camera preset test).
- `crates/sci-app/src/simulation.rs` — headless co2 test assertions adjusted/added (claimed 1 test, projection check using real Camera3D).
- `README.md` — M1 (1-scoop ≈37%, 10–13 秒), chart/series wording, test count → 244, coverage list.

## Implementer-reported verification
`cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`
→ 244 passed (sci-app 23 / sci-core 15 / sci-sims 184 / sci-viz 22), 0 failed, pristine. (sci-core 15 includes 2 new tests from the separate sound-waves Task 1.)

Read-only review: do not mutate the working tree; do not dispatch subagents.
