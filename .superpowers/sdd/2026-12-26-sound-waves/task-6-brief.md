### Task 6: catalog 登记 + home.rs 物理分组测试

**Files:**
- Modify: `crates/sci-sims/src/lib.rs`（`catalog()` 在 `flow::descriptor(),` 之后插 `acoustics::descriptor(),`）
- Modify: `crates/sci-sims/src/acoustics/mod.rs`（加 `descriptor()` 与 catalog 测试）
- Modify: `crates/sci-app/src/home.rs`（`subjects_present_are_ordered_and_grouped_by_branch` 物理断言 3→4 组）

**Interfaces:**
- Consumes: `PianoWaveSim::new()`、`METADATA`（Task 4）、`SimDescriptor`
- Produces: `acoustics::descriptor() -> SimDescriptor { metadata: METADATA, factory: || Box::new(PianoWaveSim::new()) }`；catalog 顺序：… `flow::descriptor()`（wind_tunnel）→ `acoustics::descriptor()`（sound_waves）→ `space::descriptor()` …

- [ ] **Step 1: 登记与测试**

`acoustics/mod.rs`：
```rust
pub fn descriptor() -> SimDescriptor {
    SimDescriptor { metadata: METADATA, factory: || Box::new(PianoWaveSim::new()) }
}

#[test]
fn catalog_exposes_sound_waves_after_flow() {
    let catalog = crate::catalog();
    let index = catalog.iter().position(|d| d.metadata.id == "sound_waves").expect("sound_waves in catalog");
    assert_eq!(catalog[index].metadata.subject, Subject::Physics);
    assert_eq!(catalog[index].metadata.branch, "声学 (Acoustics)");
    assert_eq!(catalog[index - 1].metadata.id, "wind_tunnel");
    let sim = (catalog[index].factory)();
    assert_eq!(sim.metadata(), catalog[index].metadata);
}
```
`home.rs` 测试里（注释改为 `热学, 电学, 流体 and 声学`）：
```rust
assert_eq!(physics.len(), 4);
assert_eq!(physics[3].0, "声学 (Acoustics)");
assert_eq!(physics[3].1.len(), 1);
assert_eq!(physics[3].1[0].1.metadata.id, "sound_waves");
```

- [ ] **Step 2: 全量验证**

Run:
```bash
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
```
Expected: 全绿；新增计数 = 237 + sci-core 2 + sci-viz 1 + sci-app(audio 5) + sci-sims(23 + 1) = 269（以实际输出为准，记入台账和 Task 8）。

---

