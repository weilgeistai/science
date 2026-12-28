# ### Task 4: F1 赛车（替换 `race_car`）

## Global Constraints（本任务同样适用）

- 只改 `crates/sci-sims/src/flow/bodies.rs` 与 `crates/sci-sims/src/flow/mod.rs`（以及 README 与台账）；不改 `body_sdf` / `drag_coefficient` / `wake_factor` / 粒子 / 涡街 / 激波 / 黑障计算逻辑（`BODY_SCALE` 只是把已算好的几何统一放大）。
- 不新增 `sci-core` 类型；逐面颜色只用现有 `Polygon.color`；不导入 glTF/贴图/新依赖。
- 每个渲染面必须是**平面凸多边形或三角形**（Newell 法线与顶点偏差 < 0.05，三角化保证平面）；面数预算：单个车辆渲染面 ≤ 420，全部 17 个试验件渲染面合计 ≤ 3200。
- 每个车辆 `parts`（物理凸块）非空、原点 `(0,0,0)` 在体内（`body_sdf < 0`）、`faces` 非空、`face_materials` 若为 `Some` 则长度 == `faces.len()`。
- 所有放大后的试验件顶点必须落在固定风洞内：|y| < 10、|z| < 10（半宽/半高 10，边长 20）。
- 科幻 IP 注记：白帝/超极希露芙/Mave 的名字或动作说明中必须出现「科幻」或「虚构」字样（白帝：科幻 IP 概念机；雪风：动画《战斗妖精雪风》虚构机体）。
- 验证三件套每个任务收尾全绿：`cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`。
- README 计数一律实测（本计划开工基线 405：app 39 / core 17 / sims 300 / viz 49）。

---

### Task 4: F1 赛车（替换 `race_car`）

**Files:** Modify `crates/sci-sims/src/flow/bodies.rs`（`race_car` 段）、`crates/sci-sims/src/flow/mod.rs`（动作标签/说明）

**要求（渲染 `faces`，全部用 Task 2 辅助；坐标按放大前基准写，统一由 `BODY_SCALE` 放大）：**
- 车身：`loft_x` 6 段扁圆截面（鼻锥细 → 座舱段宽 → 引擎盖收窄 → 尾段），x 约 −5.0..4.4，宽 ≤1.5、高 ≤1.0。
- 前翼：两片薄翼面 + 左右端板（x≈−4.6..−3.6，y 到 ±2.2）；鼻锥从车体伸出。
- 尾翼（大、高）：主翼面 + 左右端板 + 鹅颈支柱（x≈3.4..4.6，z≈1.8..2.2，y 到 ±2.0）。
- 4 个外露轮胎：沿 y 的圆柱（24 段，半径约 0.75，后轮更宽），位于前后轴、车体外侧 y≈±1.65，配轮毂盖（Engine）。
- 座舱：开口深色面（Dark）、头盔小凸块（StripeRed 或 Light）、halo 保护架（3 段细薄凸块跨过座舱上方）。
- 侧箱进气口（Dark）、底板/扩散器（Dark/Engine）、前后灯面（Light）。
- 物理块 `parts`（独立于渲染）：3–5 个粗略凸块（主体棱柱 / 前翼薄板 / 尾翼薄板 / 鼻锥楔），原点在体内。
- `face_materials`：主色 `Body`（`color = RED`）+ 至少用到 Tire、Engine、Dark、Light、Glass、StripeRed 六种非 Body 材质。
- `id` 保持 `"race_car"`；`name` 改 `"F1 赛车 (F1 car)"`；`cd_base = 0.7`、`streamline = 0.35`、`nose_angle = None`；flow/mod.rs 动作 label `"F1 赛车 (F1 car)"`、description「开轮式 F1 赛车：前翼、大尾翼和大后轮带来下压力，也带来不小的阻力——转一转看空气怎么绕过尾翼」。

**测试（钉死）：**
- `f1_car_has_wheels_wings_and_materials`：Tire 面 ≥ 4 且 Tire 顶点 y 有正有负、x 有前后（后轮更宽：后轴 Tire 顶点 x 跨度 > 前轴？按实际实现断言「前轴与后轴都能找到 Tire 面」即可）；全部面最高 z > 1.8·BODY_SCALE（尾翼）；非 Body 材质种类 ≥ 5；渲染面 ≤ 420。
- `f1_car_name_and_action_mention_f1`：`race_car.name` 含 `"F1"`，`WindTunnelSim::actions()` 里 `race_car` label 含 `"F1"`。
- 既有通用测试（平面/中心在体内/迎风尺寸/阻力/旋转）对 `race_car` 仍绿。

---
