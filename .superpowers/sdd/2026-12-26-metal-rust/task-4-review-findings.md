# Task 4 review findings — catalog + home.rs 登记

Reviewer: fresh independent review · plan `docs/superpowers/plans/2026-12-26-metal-rust.md` Task 4
(:290–308) · report `task-4-report.md` · reviewed on disk (no git), 2026-12-27.

## Verdict

- **Spec: ✅** — all three files changed exactly as the plan says; pinned test present with real
  assertions; home.rs chemistry grouping updated as pinned; no out-of-scope edits.
- **Quality: Approved** — 0 HIGH / 0 MEDIUM. 1 LOW / 2 NIT / 2 INFO, none blocking.

## Per-item verification

### 1. Catalog insertion (`crates/sci-sims/src/lib.rs:57–64`)

```
reaction::descriptor(),      // :57
metals::descriptor(),        // :58
circuits::descriptor(),      // :59
```

- `metals::descriptor(),` sits immediately after `reaction::descriptor(),` and immediately
  before `circuits::descriptor(),` (the previous next entry). Exactly one line added.
- Catalog order is otherwise intact: `water, fire (fire_drill), mixtures, reaction, metals,
  circuits×3, flow, acoustics, space, earth, biology×5, geometry` = 18 entries; matches all
  branch/order expectations pinned by `home.rs` (physics thermal/electricity/fluids/acoustics,
  chemistry solutions/reactions/materials, biology 4 groups, math, earth, space).
- `metals::descriptor()` (`crates/sci-sims/src/metals/mod.rs:37–42`) returns
  `SimDescriptor { metadata: METADATA, factory: || Box::new(MetalRustSim::new()) }`;
  `METADATA` (:24–34) has `id: "metal_rust"`, `subject: Subject::Chemistry`,
  `branch: "材料 (Materials)"`; `MetalRustSim::metadata()` (:443) returns `METADATA`. ✅

### 2. Pinned catalog test (`crates/sci-sims/src/metals/mod.rs:976–992`)

Name `catalog_exposes_metal_rust_after_reaction` matches plan. Assertions are real:

- `.position(|d| d.metadata.id == "metal_rust").expect("metal_rust in catalog")` → fails if the
  entry is missing (matches RED evidence message).
- `subject == Subject::Chemistry`, `branch == "材料 (Materials)"`.
- `catalog[index - 1].metadata.id == "co2_balloon"` → fails if metal_rust is moved anywhere
  except right after the chemical-reactions entry (e.g. after circuits / at tail).
- `(catalog[index].factory)()` → `sim.metadata() == catalog[index].metadata` (platform
  precedent, same style as reaction/fire/acoustics catalog tests).
- Under `#[cfg(test)] mod tests` (:618), inside `mod tests`, imports `Subject` at :18. ✅

### 3. `home.rs` (`crates/sci-app/src/home.rs:287–294`)

```
let chemistry = branch_groups_for_subject(&catalog, Subject::Chemistry);
assert_eq!(chemistry.len(), 3);
assert_eq!(chemistry[0].0, "溶液 (Solutions)");
assert_eq!(chemistry[0].1[0].1.metadata.id, "mixtures");
assert_eq!(chemistry[1].0, "化学反应 (Chemical Reactions)");
assert_eq!(chemistry[1].1[0].1.metadata.id, "co2_balloon");
assert_eq!(chemistry[2].0, "材料 (Materials)");
assert_eq!(chemistry[2].1[0].1.metadata.id, "metal_rust");
```

- chemistry 2 → 3 groups; 3rd group pinned branch 「材料 (Materials)」 containing `metal_rust`;
  group index 2 after group index 1 pins reaction → metals order. ✅
- Other subjects untouched and consistent with current file: present-vector 6 subjects, physics 4
  branches (thermal 2 / electricity 3 / fluids / acoustics 1 — acoustics plan work, not attributed
  here), math 1, biology 4 groups with genetics `["base_pairing", "dna_cut"]`, earth 1, space 1,
  section_heading checks. ✅

### 4. Scope

- Files modified at Task 4 time (mtime 27 12 15:24, the only files newer than
  `task-3-review-findings.md` at 15:23): `crates/sci-sims/src/lib.rs` (1 line),
  `crates/sci-sims/src/metals/mod.rs` (catalog test), `crates/sci-app/src/home.rs` (chemistry
  block). No README, no `simulation.rs`, no simulation code touched (README mtime 15:18 predates
  Task 4 and contains no `metal_rust`). ✅

### 5. Commands measured (2026-12-27)

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0, no output |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean, exit 0 |
| `cargo test -p sci-sims metals` | **36 passed; 0 failed** (259 filtered) |
| `cargo test -p sci-app home` | **3 passed; 0 failed** (32 filtered) |
| `cargo test --workspace` | **389 passed; 0 failed** — sci-app 35, sci-core 17, sci-sims 295, sci-viz 42 |

Numbers match the report exactly.

## Findings

- **LOW** — `crates/sci-app/src/home.rs:293–294`: the new group's length is not asserted
  (`chemistry[2].1.len() == 1`), nor is `chemistry[1].1.len() == 1`. A stray extra card in
  材料 or 化学反应 would not fail the test as long as index 0 matched. Plan only asks for
  presence + order, so this is non-blocking; adding the two `len()` asserts would tighten it.
- **NIT** — `crates/sci-sims/src/metals/mod.rs:991`: the factory check asserts metadata equality
  only; it would not catch a factory returning a different sim type that happens to share the
  same metadata constant. Consistent with platform precedent (reaction/fire/acoustics), and
  effectively strong because each sim's `metadata()` is its own private const. No change needed.
- **NIT** — `crates/sci-sims/src/metals/mod.rs:986`: `catalog[index - 1]` underflows (panic)
  rather than failing an assertion if `metal_rust` were ever first in catalog. Still RED; fine.
- **INFO** — Ledger wording (`progress.md` Task 4 dispatch line) says "chemical reactions 组含
  co2_balloon + metal_rust", but the implementation follows the plan and report (separate 3rd
  group 材料 (Materials)). The report is accurate; the ledger line is just loosely worded.
- **INFO** — Pre-existing from Task 3, not touched here: `crates/sci-sims/src/metals/mod.rs:13`
  doc comment still says "The inset close-up is Task 3." (already noted as NIT-1 in Task 3
  review; Task 4 correctly did not touch it).

## Verdict detail

Spec ✅ / Quality Approved. No action required.
