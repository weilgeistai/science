# 细胞的结构（cell_structure）Implementation Plan

**Spec:** `docs/superpowers/specs/2026-12-26-cell-structure-design.md`（含 builder check 3 问裁定）。
**台账:** `.superpowers/sdd/2026-12-26-cell-structure/progress.md`（gitignore）；每任务写 `task-N-report.md`。
**基线（2027-01-02）**：catalog 23 个模拟、workspace 556 测试（app46/core17/sims435/viz58）；本计划新增第 **24** 个模拟 `cell_structure`。

## Global Constraints

- 新模块 `crates/sci-sims/src/biology/cell_structure/`（`mod.rs` + `scene.rs` + `inset.rs`）；改 `biology/mod.rs`、`lib.rs`、`sci-app/src/home.rs`、`sci-app/src/simulation.rs`（只加测试）、`README.md`。
- 零新依赖；`unsafe_code` forbid；非测试代码无 unwrap/expect/panic；clippy `-D warnings`；验证三件套每 Task 全绿。
- 几何 helper 自包含在新模块（不复用其它模拟私有常量；不修改其他模拟）。
- 坐标：xz 平面为主，x 右、z 上、y 深度；相机初始 yaw 0.25、pitch 0.30、distance 30、target (0,0,0)（可微调并同步测试）。
- `Label.text` 为 `&'static str`；动态文字只进 readout / inset title/caption。
- 既有测试只允许 `home.rs` 生物分组断言按新结构改写；其余不改。

## 协调者裁定（2027-01-02）

1. **模块**：`biology/cell_structure/{mod.rs,scene.rs,inset.rs}`；`biology/mod.rs` 加 `pub mod cell_structure;` 与 `pub use cell_structure::CellStructureSim;` + `pub fn cell_structure_descriptor() -> SimDescriptor`；`lib.rs` catalog 在 `biology::dnacut_descriptor(),` 之后插 `biology::cell_structure_descriptor(),`（T3 做）。
2. **细胞类型**：`pub enum CellType { Animal, Plant }`（默认 Animal）。动作 id `animal_cell` / `plant_cell`；点击当前类型无操作（不清选中）；点击另一类型切换并清空选中。
3. **7 个共享细胞器 + 3 个植物专属=植物 10 种**（id / 名称 / 功能文案钉死）：
   - `nucleus`「细胞核 (nucleus)」：`细胞的「控制中心」：储存遗传物质 DNA，指挥细胞的活动`
   - `mitochondrion`「线粒体 (mitochondrion)」：`细胞的「动力工厂」：把有机物氧化分解，释放能量（呼吸作用）`
   - `er`「内质网 (endoplasmic reticulum)」：`运输和加工蛋白质、合成脂质的膜状通道网络`
   - `ribosome`「核糖体 (ribosome)」：`合成蛋白质 (protein synthesis) 的「小工厂」`
   - `golgi`「高尔基体 (Golgi apparatus)」：`给蛋白质分类、包装和运输的「邮局」`
   - `lysosome`「溶酶体 (lysosome)」：`含消化酶的「清洁工」，分解废物和老化结构`
   - `centrosome`「中心体 (centrosome)」：`参与细胞分裂时纺锤体形成、牵引染色体`
   - `cell_wall`「细胞壁 (cell wall)」（植物专属）：`植物细胞最外层的坚固保护层（纤维素），维持形状、保护细胞`
   - `vacuole`「大液泡 (large vacuole)」（植物专属）：`植物细胞中央的大液泡：储存水分和养料，撑住细胞保持挺立`
   - `chloroplast`「叶绿体 (chloroplast)」（植物专属）：`植物绿色细胞里的「食物工厂」：进行光合作用 (photosynthesis)，把光能变成化学能`
   植物也保留中心体/溶酶体（10 = 全部 7 + 3），METADATA note 说明这是教学简化（真实植物细胞中心体/溶酶体不典型）。
4. **动作列表**：`ACTIONS_ANIMAL: [ActionSpec; 9]`（2 类型按钮 + 7 细胞器按钮），`ACTIONS_PLANT: [ActionSpec; 12]`（2 类型按钮 + 10 细胞器按钮）；类型按钮 label「动物细胞 (animal cell)」/「植物细胞 (plant cell)」，description 说明切换并清空选中；细胞器按钮 id=细胞器 id，label=名称，description=功能文案。`actions()` 按 `cell_type` 返回对应静态数组。`active_actions()` 返回 `vec![cell_type_id, selected_id?]`（无选中时只返回类型 id；选中时两项，顺序类型在前）。
5. **选择**：`selected: Option<&'static str>`（存细胞器 id）。点击细胞器按钮：若未选中或选的是别人 → 选中；若已经选中该细胞器 → 取消选中（toggle）。切换类型 → `selected=None`。reset(seed) → time=0、Animal、selected=None。未知动作 Err。
6. **读数 4 条**（label/格式钉死）：
   1. `"当前选中 (selected)"`：未选中 `"未选中 (none)"`；选中 `名称`（如 `"细胞核 (nucleus)"`）
   2. `"功能 (function)"`：未选中 `"点一个细胞器按钮，看看它做什么"`；选中=该细胞器功能文案
   3. `"细胞类型 (cell type)"`：`"动物细胞 (animal cell)"` / `"植物细胞 (plant cell)"`
   4. `"细胞器数量 (organelle kinds)"`：`"7 种"` / `"10 种"`
7. **METADATA**：id `"cell_structure"`，title `"细胞的结构 (Cell Structure)"`，Biology，branch `"细胞 (Cell)"`，tags `["细胞 (cell)", "细胞器 (organelle)", "动植物细胞 (animal & plant cells)"]`；summary/hint/note/canvas_hint 按 spec 写全；note 含动植物细胞差异、各细胞器用途、教学简化（比例形状放大、植物保留中心体/溶酶体为示意、不模拟内部生理过程）。
8. **几何（scene.rs，建议常量；形状可辨识即可）**：动物细胞膜半透明大球半径 7.2（浅蓝 alpha ~55）+ 赤道/经线环线；植物细胞壁=线框长方体（半尺寸 8.8×6.4×7.0，绿色 rgb(74,222,128) 线宽 0.4）+ 细胞膜内层半透明球半径 6.5。细胞器（可在 main scene 用 `push_organelle(scene, kind, center, scale, pulse, time)` 统一画，inset 复用）：
   - nucleus 紫球 r1.6 + 核仁粉球 r0.6；
   - mitochondrion 橙色椭球（3 个重叠球半径 .55/.75/.55）+ 3 条嵴折线；
   - er 核周 3 圈折线/弧线（青色）；
   - ribosome 散布小紫球 r0.18（≥8 个）；
   - golgi 4 层弧形/梯片多边形（黄色）+ 小囊泡球；
   - lysosome 2–3 个珊瑚红球 r0.45；
   - centrosome 2 根互相垂直的短棒（粗线）+ 小中心球；
   - cell_wall 线框（植物最外）；
   - vacuole 中央大浅蓝半透明球 r3.0；
   - chloroplast 5 个绿色椭球（重叠球）散在外周。
   位置动物/植物各一套（植物把核偏左上方、vacuole 居中占大空间、chloroplast 外周、其余缩到边缘）；切换类型后动物-only 的叶绿体/液泡/壁不残留（反之动物不画植物专属）。选中细胞器脉冲：`pulse = 1.0 + 0.10 * sin(time * 7.0)` 作用于该细胞器的半径/线宽，颜色向白色提亮 30%。每个细胞器附近有名称标签（`&'static str` 用固定名称如 `"细胞核 (nucleus)"`）。
9. **特写小窗（inset.rs）**：`build_inset(sim) -> InsetScene`；未选中：title `"整细胞全景 (whole cell overview)"`，caption `"点左侧的细胞器按钮，右上角放大看它的结构"`，scene = 整细胞主场景（调用同一 `add_cell_scene` 或缩微版）；选中：title `"细胞器特写 (organelle close-up)"`，caption = `format!("{}：{}", name, function)`，scene 在原点用 2.2 倍放大画该细胞器（复用 push_organelle）+ 顶部名称标签 + 透明锚点保持取景稳定。`output()` 恒 `inset: Some(...)`。
10. 初始视角：`CameraPreset { yaw: 0.25, pitch: 0.30, distance: 30.0, target: Vec3::new(0.0, 0.0, 0.0) }`（可微调并同步测试）。

---

### Task 1: cell_structure 核心模型（类型+动作+选择+读数+METADATA）

**Files:** Create `crates/sci-sims/src/biology/cell_structure/mod.rs`；Modify `biology/mod.rs`（`pub mod cell_structure;` + `pub use cell_structure::CellStructureSim;` + `cell_structure_descriptor()`）；`lib.rs` 暂不进 catalog。

- 按裁定 2–7 实现 `CellStructureSim { params(空), time, cell_type, selected }`；`step(dt)` 推进 time（非有限/≤0 忽略，clamp 0.05）；`reset(seed)` 重置；`actions()`/`active_actions()`/`trigger_action`；`output()` chart None、scene 空、inset None（T2 接）、readouts 4 条按格式；`initial_view` 按裁定 10；`descriptor()`。
- **测试（mod.rs 内至少 7 条）**：默认动物读数精确（4 label/值、selected none、功能提示、类型动物、7 种）；点选 nucleus → 当前选中「细胞核 (nucleus)」、功能文案、active_actions = ["animal_cell","nucleus"]；再点取消；切植物 → 类型植物、数量 10 种、selected 清空、active_actions=["plant_cell"]、动作数 12；点叶绿体 → 选中且 active 含 plant_cell+chloroplast；点 animal_cell 切回动物后植物专属选中清空且 actions 数 9；未知动作 Err；reset 与 nonfinite dt。先 RED 后 GREEN。
- 三件套全绿（基线 556 + 新增）。

---

### Task 2: 主场景（动植物细胞与 10 种细胞器）+ 特写小窗 + 高亮脉冲

**Files:** Create `biology/cell_structure/scene.rs`、`inset.rs`；Modify `mod.rs`（`mod scene; mod inset;` + output 接入）。

- 按裁定 8/9 实现 `scene::add_cell_scene(sim, scene)` / `push_organelle` 与 `inset::build_inset(sim)`；几何/颜色/位置按 plan；细胞器名称标签齐全；选中脉冲生效；植物 wall/vacuole/chloroplast 仅植物出现；inset 未选中全景 / 选中放大 + 标题说明。
- **测试（scene.rs/inset.rs 内至少 5 条）**：动物场景包含 7 种细胞器标签、无细胞壁/大液泡/叶绿体标签；植物场景包含 10 种标签 + 绿色细胞壁线/大液泡球/叶绿体球；切回动物后植物专属几何消失；选中 nucleus 后场景出现脉冲高亮（不同 time 该细胞器颜色/半径变化，未选中时不变；选中不同细胞器高亮转移）；inset 未选中 title/caption 与选中 title/caption 动态正确、选中时 scene 有该细胞器放大几何与名称标签；所有图元有限（多状态多 time）。
- 三件套全绿。

---

### Task 3: catalog + home.rs + sci-app headless + README 收尾

**Files:** Modify `lib.rs`（catalog 在 `biology::dnacut_descriptor(),` 后插 `biology::cell_structure_descriptor(),`）；`sci-app/src/home.rs`；`sci-app/src/simulation.rs`；`README.md`。

- **home.rs**：`cell_structure` 的 branch「细胞 (Cell)」是单卡分支 → 并入 biology 的 subject-only 合并组（`biology[0].0 == ""`），ids 变为 `["bacteria", "mitosis", "whale_fall", "cell_structure"]`；genetics 组不变；biology.len() 仍 2（按实际 `cargo test -p sci-app home` 核对；若实际不同以代码为准并报告）。
- **simulation.rs**：追加 `cell_structure_screen_renders_headlessly_through_organelles`：新 session 断言 initial_view（yaw 0.25、pitch 0.30、distance 30、target 0,0,0）；渲染默认动物一帧；trigger_action("nucleus") 后渲染一帧（读数当前选中含「细胞核」）；trigger_action("plant_cell") 后渲染一帧（类型植物、10 种、当前选中未选中）；trigger_action("chloroplast") 后渲染一帧（当前选中含「叶绿体」）；既有测试不改。
- **README**：「内置二十三个模拟」→「内置二十四个模拟」；开篇编号列表新增第 24 条（生物 · 细胞的结构）；新增运行小节「第二十四个模拟「细胞的结构」」：2 类型按钮 + 7/10 细胞器按钮、点选高亮+特写+功能读数、动植物差异（细胞壁/大液泡/叶绿体）、4 条读数、小窗（未选中全景 / 选中特写）；架构树 `sci-sims/src/` biology 行加 cell_structure；科学依据新增「细胞的结构」节（细胞是生命活动基本单位；动物细胞 vs 植物细胞；各细胞器功能；中心体/溶酶体在植物中保留为示意简化）；覆盖清单补新测试；测试计数实测。
- 三件套全绿并记录计数。

---

## 收尾

协调者终审（内联或 subagent）：核对 spec 成败标准、README 数字、catalog/home 分组；提交并推送。
