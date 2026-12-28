# ### Task 7: 白帝空天战机（新试验件）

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

### Task 7: 白帝空天战机（新试验件）

**Files:** Modify `bodies.rs`（新增 profile，插在 `j20` 之后）、`flow/mod.rs`（动作按钮 + METADATA 文案）

**定义：** `id = "baidi"`，`name = "白帝空天战机 (Baidi space fighter · 科幻概念)"`，`color = Rgba::rgb(203, 213, 225)`，`cd_base = 0.40`，`nose_angle = Some(0.0)`，`streamline = 0.8`。
- 渲染：菱形棱线机头 + 宽扁隐身机身放样（`loft_x`，x ≈ −5.4..4.2）；**可变后掠主翼**：左右各一片 NACA 薄翼（后掠角取中间位置 ~35°，翼根转轴位置用深色小凸块标出）；鸭翼（小三角薄翼）；**外倾双垂尾**（`canted_fin_xz` ±20°）；双发二维扁喷口（薄盒，Dark/Engine）；半埋式进气道（Dark）；Glass 座舱盖；浅灰主色 + StripeRed 标识面；翼展 |y| 约 4.8（放大前）。
- 物理块：机身粗棱柱 + 翼薄板 + 尾翼薄板（3–5 块，原点在体内）。
- 动作：`ActionSpec { id: "baidi", label: "白帝空天战机 (Baidi · 科幻概念)", description: "南天门计划科幻 IP 概念机（虚构，不是真实装备）：可变后掠翼 + 隐身棱线机身 + 外倾双垂尾" }`。METADATA `summary`/`hint` 只做枚举名更新（见 Task 9）。

**测试（钉死）：**
- `baidi_is_fictional_stealth_fighter_with_swept_wings`：`profiles()` 中位于 `j20` 后、`rocket` 前；`name` 含 `"白帝"` 与 `"科幻"`；动作 label/description 含「科幻」或「虚构」；face_materials 对齐且 ≥4 种；渲染面 ≤420；`frontal_width(&p,0,0) > 8.0·1.35`；垂尾顶点（z > 1.5·scale）y 有正有负且 |y| > 0.9·scale。
- `profiles_cover_solids_and_vehicles` 更新为 15 个 id 顺序（含 `baidi`，Task 8 再改 17）。

---

## 追加要求（用户 2026-12-27）

1. **辅助黑线调细**：`flow/mod.rs` `emit_body` 给每个面画的深色轮廓线（`EDGE_COLOR`，当前 `width: 0.22`，在画面上约 2px，24 分段的圆锥等多面体因此发黑）改细到 `width: 0.07`（颜色可保持 `EDGE_COLOR` 或半透明 ~200）。不改隧道线框的宽度。可加一条测试断言试验件描边线 width ≤ 0.1（非空转）。
2. **形状尽量接近真实**：车辆/飞机/火箭的外形与比例尽量贴近真实型号（按真实的长/宽/高比例与标志性特征：如 F-16 单发单垂尾、J-20 鸭翼双垂尾、客机翼身比例、火箭多级+整流罩、面包车方厢等），不要为了省面数做得像积木；在 420 面上限内优先保证轮廓可辨识度与真实比例。科幻 IP 机体按公开设定外形近似（白帝可变后掠翼；雪风 Super Sylph 的 W 翼与翼上短舱；Mave 无垂尾前掠翼）。

## 追加要求（用户 2026-12-27 晚 2）

用户对面包车满意；要求 **F1、客机、F-16、歼-20、火箭、白帝、雪风两代都尽量接近真实、细节更多**，特别点名：**飞机机翼要做成流线型翼型（有厚度/弯度的 NACA 翼型剖面，不是平板）**。
- 所有飞机/战机/白帝/雪风的主翼、平尾、垂尾、鸭翼等翼面一律用 `naca4_loop` + `wing_from_airfoil`（或用真实翼型剖面放样的薄翼体），要有可见厚度/前缘圆后缘尖；不要用 `extrude_xy` 画零厚度平板翼。
- 细节尽量加：进气道/唇口、座舱盖分块、雷达罩、喷口、发动机短舱与挂架、翼刀/翼尖小翼、面板线/涂装分色、起落架舱线等（在 420 面上限内择优）。
- F1 已在 T4 加了 8 根悬挂叉臂与锚定 halo；如需再补细节（如引擎盖进气口/后视镜/扩散器栅片等）在设计允许的面数内补。
