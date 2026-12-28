# ### Task 5: 面包车 + 民航客机加细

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

### Task 5: 面包车 + 民航客机加细

**Files:** Modify `bodies.rs`（`van`、`airliner` 段）

**面包车：** 车头 3 段 `loft_x` 放样（前保险杠、斜挡风玻璃、直立车厢）；侧窗带（Glass）/挡风玻璃（Glass）；4 轮胎（Tire，圆柱 24 段）+ 轮拱（Dark）；前格栅/保险杠（Dark）、前后灯（Light）；侧滑门缝与把手（Dark 细面）。物理块：3–4 个粗略凸块（车头楔 + 车厢盒 + 底盘）。`cd_base = 0.7`、`streamline = 0.0` 不变；`face_materials` 用 Body/Glass/Tire/Dark/Light/Engine。

**客机：** 机身 `loft_x` 旋转体（圆机头 → 等径机身 → 尾段收细上翘 → 尾锥尖）；驾驶舱窗带（Glass）；NACA 四位机翼 `naca4_loop(0.12, 0.02, 0.4, 10)` + `wing_from_airfoil` 左右翼（后掠、小上反、翼梢小翼竖片）、平尾、垂尾（StripeBlue 或 Body）；2 个发动机短舱（`loft_x` 圆柱 + 进气唇环，Dark 内壁）挂翼下；主色 `BLUE` + Glass 窗带 + StripeBlue 尾翼条纹。物理块：机身粗圆柱近似 + 翼薄板 + 尾翼薄板。`cd_base = 0.38`、`streamline = 0.8`、`nose_angle = Some(0.0)` 不变。

**测试（钉死）：**
- `van_has_glass_wheels_and_loft_body`：Glass 面 ≥2、Tire 面 ≥4、Dark 面 ≥3，渲染面 ≤420，物理块 ≤ 5。
- `airliner_uses_airfoil_wings_and_nacelles`：渲染面含三角形翼面 + Dark/Glass/StripeBlue 材质；face total ≤420；`body_sdf` 中心在体内；翼展 `frontal_width(&p, 0.0, 0.0) ≥ 6.4`（1.35×4.8 左右）。
- 既有 `streamlined_shapes_reduce_vortex_shedding` 对 airliner 仍绿。

---

## 追加要求（用户 2026-12-27）

1. **辅助黑线调细**：`flow/mod.rs` `emit_body` 给每个面画的深色轮廓线（`EDGE_COLOR`，当前 `width: 0.22`，在画面上约 2px，24 分段的圆锥等多面体因此发黑）改细到 `width: 0.07`（颜色可保持 `EDGE_COLOR` 或半透明 ~200）。不改隧道线框的宽度。可加一条测试断言试验件描边线 width ≤ 0.1（非空转）。
2. **形状尽量接近真实**：车辆/飞机/火箭的外形与比例尽量贴近真实型号（按真实的长/宽/高比例与标志性特征：如 F-16 单发单垂尾、J-20 鸭翼双垂尾、客机翼身比例、火箭多级+整流罩、面包车方厢等），不要为了省面数做得像积木；在 420 面上限内优先保证轮廓可辨识度与真实比例。科幻 IP 机体按公开设定外形近似（白帝可变后掠翼；雪风 Super Sylph 的 W 翼与翼上短舱；Mave 无垂尾前掠翼）。
