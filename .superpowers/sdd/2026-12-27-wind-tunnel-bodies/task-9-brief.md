# ### Task 9: 火箭加细 + 动作/标签/METADATA/README 收尾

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

### Task 9: 火箭加细 + 动作/标签/METADATA/README 收尾

**Files:** Modify `bodies.rs`（`rocket` 段）、`flow/mod.rs`（METADATA、测试）、`README.md`

**火箭：** 多级箭体（`loft_x` 变径圆柱：整流罩圆锥 → 上面级 → 级间深色段 → 芯级 → 尾裙）、4 片尾翼薄楔、内凹喷口（`loft_x` 扩张喷管 + Dark 内壁）、机身分段色带（Body/StripeRed/Engine）。物理块：芯级圆柱近似 + 4 尾翼盒（≤6 块）。`cd_base = 0.55`、`streamline = 0.6`、`nose_angle = Some(0.0)` 不变。

**flow/mod.rs 收尾：**
- `body_switch_actions_cover_all_test_bodies` 更新：`race_car` 期望 `"F1"`，新增 `("baidi", "白帝")`、`("super_sylph", "超极希露芙")`、`("mave", "Mave")`；未知 id `"torus"` 仍 `UnknownAction`。`metadata_declares_physics_fluid_sim` 动作数 14→17，并断言存在 `baidi`/`super_sylph`/`mave`。
- METADATA `summary`/`hint` 更新枚举：F1 赛车、面包车、民航客机、F-16、歼-20、白帝（科幻概念）、雪风两代（超极希露芙 / Mave）、火箭、翼型；`hint` 不再提风洞宽度；`note` 教学简化句更新为「车辆与飞机外形是精细多边形，绕流碰撞用少量凸块平面并集近似」；白帝/雪风注明虚构。
- 模块头文档与 `bodies.rs` 陈旧计数更新（「七个立体、五个车辆」→ 17 个试验件的实际描述）。
- **README**：风洞条目（新模型、F1 改名、白帝/雪风虚构注记、试验件整体放大、去掉风洞宽度滑块）、运行说明左侧按钮列表与操作、科学依据/教学简化（渲染精细 vs 碰撞凸块近似、NACA 翼型、可变后掠/前掠翼）、覆盖清单、测试计数改实测。

**测试（钉死）：**
- `rocket_has_nozzle_skirt_and_banded_body`：`face_materials` 含 Dark（喷口内壁）与 Engine/StripeRed，长度对齐；面数 ≤420；物理块 ≤6。
- `all_vehicles_stay_within_face_budget_and_have_materials`：对 9 个车辆逐个断言：`face_materials` Some 且长度 == faces.len()、非 Body 材质 ≥3 种、渲染面 ≤420；全部 17 个 profile 渲染面合计 ≤3200。

---

## 追加要求（用户 2026-12-27）

1. **辅助黑线调细**：`flow/mod.rs` `emit_body` 给每个面画的深色轮廓线（`EDGE_COLOR`，当前 `width: 0.22`，在画面上约 2px，24 分段的圆锥等多面体因此发黑）改细到 `width: 0.07`（颜色可保持 `EDGE_COLOR` 或半透明 ~200）。不改隧道线框的宽度。可加一条测试断言试验件描边线 width ≤ 0.1（非空转）。
2. **形状尽量接近真实**：车辆/飞机/火箭的外形与比例尽量贴近真实型号（按真实的长/宽/高比例与标志性特征：如 F-16 单发单垂尾、J-20 鸭翼双垂尾、客机翼身比例、火箭多级+整流罩、面包车方厢等），不要为了省面数做得像积木；在 420 面上限内优先保证轮廓可辨识度与真实比例。科幻 IP 机体按公开设定外形近似（白帝可变后掠翼；雪风 Super Sylph 的 W 翼与翼上短舱；Mave 无垂尾前掠翼）。

## 追加要求（用户 2026-12-27 晚 2）

用户对面包车满意；要求 **F1、客机、F-16、歼-20、火箭、白帝、雪风两代都尽量接近真实、细节更多**，特别点名：**飞机机翼要做成流线型翼型（有厚度/弯度的 NACA 翼型剖面，不是平板）**。
- 所有飞机/战机/白帝/雪风的主翼、平尾、垂尾、鸭翼等翼面一律用 `naca4_loop` + `wing_from_airfoil`（或用真实翼型剖面放样的薄翼体），要有可见厚度/前缘圆后缘尖；不要用 `extrude_xy` 画零厚度平板翼。
- 细节尽量加：进气道/唇口、座舱盖分块、雷达罩、喷口、发动机短舱与挂架、翼刀/翼尖小翼、面板线/涂装分色、起落架舱线等（在 420 面上限内择优）。
- F1 已在 T4 加了 8 根悬挂叉臂与锚定 halo；如需再补细节（如引擎盖进气口/后视镜/扩散器栅片等）在设计允许的面数内补。
