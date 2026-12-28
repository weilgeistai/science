### Task 2: sci-app 两个 co2 无头测试改到新口径

**Files:**
- Modify: `crates/sci-app/src/simulation.rs`（只改 `co2_balloon_screen_renders_headlessly_through_full_reaction` 与 `co2_balloon_label_stays_inside_the_canvas_at_full_inflation` 两个测试，约在文件末尾；文件别处可能被声学任务改过，先读最新内容、只改这两个函数）

**Interfaces:**
- Consumes: Task 1 的 `co2_balloon`（新相机预设 distance 40 / target z 13.5；默认 2 勺 → 132 CO₂、67%、约 13 s Done；`output().inset` 为 Some；图例在画布左侧）。

- [ ] **Step 1: 更新两个测试**

`co2_balloon_screen_renders_headlessly_through_full_reaction`：
- 相机断言：yaw≈0、pitch≈0.30、`distance ≈ 40.0`、`target.z ≈ 13.5`；
- 渲染空瓶一帧；
- add_soda + pour_acid；推进 20 s（`for _ in 0..1200 { session.runner.advance(1.0/60.0); }`）；
- 读数断言：阶段含「反应结束」；气球读数含 `"67"`（默认 2 勺 132/198）；已生成读数含 `"132 / 198 个"`；
- `output.inset.as_ref().map(|i| i.title.as_str()) == Some("分子特写 (molecular close-up)")`；
- 再渲染结束态一帧；subject == Chemistry。

`co2_balloon_label_stays_inside_the_canvas_at_full_inflation`：
- 设滑块 5.0 → add + pour → 推进 20 s（1200 步 1/60）；
- 后续投影断言保持（气球标签在画布内 y>8、x 在 8..width-8；场景上下留白 > 8% 画布高、上下差 < 20% 画布高）。注意现在场景最大 z 包含气球标签与图例（图例在 z≤24，标签顶 ~27.6），min z=0；新相机 distance 40 / target z 13.5 / pitch 0.30 下应通过（预计上留白 ≈ 44 px、下留白 ≈ 53 px）。若某断言临界失败，微调该断言阈值只许放宽到物理合理值并在报告里说明，不许改相机预设。

- [ ] **Step 2: 验证**

Run:
```bash
cargo fmt --all -- --check && cargo clippy -p sci-app --all-targets -- -D warnings && cargo test -p sci-app co2_balloon
```
Expected: 2 passed；再跑 `cargo test -p sci-app` 全绿。

---

