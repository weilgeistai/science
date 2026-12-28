# ### Task 8: 战斗妖精雪风两代（Super Sylph + Mave）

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

### Task 8: 战斗妖精雪风两代（Super Sylph + Mave）

**Files:** Modify `bodies.rs`（新增两个 profile，顺序 `super_sylph`、`mave` 位于 `baidi` 后 `rocket` 前）、`flow/mod.rs`（动作按钮）

**FFR-31MR/D 超极希露芙：** `id = "super_sylph"`，`name = "超极希露芙 FFR-31MR/D (Super Sylph · 雪风前代)"`，`color = Rgba::rgb(203, 213, 225)`，`cd_base = 0.42`，`nose_angle = Some(0.0)`，`streamline = 0.68`。
- 渲染：长尖机头 + 放样机身（x ≈ −5.3..4.3）；**W 形主翼**：左右各两段——内段**后掠**（NACA 薄翼，翼根到 y≈2.2）、外段**前掠**（前缘在翼梢处更靠前，y≈2.2..4.6）；座舱与双发短舱**架在翼面上方**（两个细长放样短舱 z≈0.7..1.4，y≈±1.0，配支柱薄板；喷口 Engine/Dark）；双垂尾（薄，StripeBlue）+ 腹鳍；Glass 座舱。物理块：机身 + W 翼薄板 + 短舱盒（3–5 块）。
- 动作：`label: "超极希露芙 (Super Sylph)"`, `description: "动画《战斗妖精雪风》中的虚构战机（雪风前代）：W 形翼（内段后掠 + 外段前掠）+ 翼面上方的发动机短舱"`。

**FFR-41MR Mave：** `id = "mave"`，`name = "雪风 FFR-41MR Mave (Mave · 雪风后继)"`，`color = Rgba::rgb(226, 232, 240)`，`cd_base = 0.38`，`nose_angle = Some(0.0)`，`streamline = 0.82`。
- 渲染：**无垂直尾翼**；**前掠主翼**（左右 NACA 薄翼，翼尖前缘 x < 翼根前缘 x，轻微上反）；机身上下左右 4 个进气口（Dark 内壁面）；双发**二维扁平矢量喷口**（两片扁矩形盒，Engine/Dark）；尖削机头 + Glass 座舱；浅灰白主色 + StripeRed 条纹。物理块：机身 + 前掠翼薄板 + 双喷口盒（3–5 块）。
- 动作：`label: "雪风 FFR-41MR Mave"`, `description: "动画《战斗妖精雪风》中的虚构战机（雪风后继）：无垂尾、前掠可折翼、机身四周 4 个进气口、双发二维矢量喷口"`。

**测试（钉死）：**
- `super_sylph_has_w_wing_and_raised_nacelles`：`name` 含「超极希露芙」；动作 description 含「虚构」；face_materials 对齐且 ≥4 种；外段前掠：y>4.0·scale 的最小 x < y≈2.0·scale 处的最小 x；短舱顶点最低 z > 0.5·scale；面数 ≤420。
- `mave_is_tailless_forward_swept`：`name` 含「Mave」；description 含「虚构」；前掠：y>4.0·scale 的最小 x < y≈1.0·scale 的最小 x；无垂尾：z > 1.2·scale 且 |y| < 0.4·scale 的顶点数 == 0；材质含 Dark 与 StripeRed；面数 ≤420。
- `profiles_cover_solids_and_vehicles` 更新为 17 个 id：`cube, tetrahedron, octahedron, pyramid, cylinder, cone, sphere, race_car, van, airliner, f16, j20, baidi, super_sylph, mave, rocket, airfoil`。
- `vehicle_profiles_are_built_from_convex_planar_blocks` 循环列表加入 `baidi, super_sylph, mave`。

---

## 追加要求（用户 2026-12-27）

1. **辅助黑线调细**：`flow/mod.rs` `emit_body` 给每个面画的深色轮廓线（`EDGE_COLOR`，当前 `width: 0.22`，在画面上约 2px，24 分段的圆锥等多面体因此发黑）改细到 `width: 0.07`（颜色可保持 `EDGE_COLOR` 或半透明 ~200）。不改隧道线框的宽度。可加一条测试断言试验件描边线 width ≤ 0.1（非空转）。
2. **形状尽量接近真实**：车辆/飞机/火箭的外形与比例尽量贴近真实型号（按真实的长/宽/高比例与标志性特征：如 F-16 单发单垂尾、J-20 鸭翼双垂尾、客机翼身比例、火箭多级+整流罩、面包车方厢等），不要为了省面数做得像积木；在 420 面上限内优先保证轮廓可辨识度与真实比例。科幻 IP 机体按公开设定外形近似（白帝可变后掠翼；雪风 Super Sylph 的 W 翼与翼上短舱；Mave 无垂尾前掠翼）。

## 追加要求（用户 2026-12-27 晚 2）

用户对面包车满意；要求 **F1、客机、F-16、歼-20、火箭、白帝、雪风两代都尽量接近真实、细节更多**，特别点名：**飞机机翼要做成流线型翼型（有厚度/弯度的 NACA 翼型剖面，不是平板）**。
- 所有飞机/战机/白帝/雪风的主翼、平尾、垂尾、鸭翼等翼面一律用 `naca4_loop` + `wing_from_airfoil`（或用真实翼型剖面放样的薄翼体），要有可见厚度/前缘圆后缘尖；不要用 `extrude_xy` 画零厚度平板翼。
- 细节尽量加：进气道/唇口、座舱盖分块、雷达罩、喷口、发动机短舱与挂架、翼刀/翼尖小翼、面板线/涂装分色、起落架舱线等（在 420 面上限内择优）。
- F1 已在 T4 加了 8 根悬挂叉臂与锚定 halo；如需再补细节（如引擎盖进气口/后视镜/扩散器栅片等）在设计允许的面数内补。

## 面数预算提醒（Task 7 落地后）

15 个试验件当前总面数 2597（上限 3200），**两架新机合计最多 603 面（平均 ~300/架，单架尽量 ≤310）**；`all_vehicles...`/总量断言会在 Task 9 加，本任务先测各自 ≤420 即可但请守住总量。
