# 潜望镜原理（Periscope）Implementation Plan

**Spec:** `docs/superpowers/specs/2026-12-31-periscope-design.md`（用户 2026-12-31 要求新增）。
**台账:** `.superpowers/sdd/2026-12-31-periscope/progress.md`（gitignore）；每任务写 `task-N-report.md`。
**前置**：co2_cart T5 落地后基线约 491 测试、catalog 19 个模拟；本计划新增第 **20** 个模拟 `periscope`。

## Global Constraints

- 新模块 `crates/sci-sims/src/optics/`（`mod.rs` + `scene.rs` + `inset.rs`）；改 `lib.rs`、`sci-app/src/home.rs`、`sci-app/src/simulation.rs`（只加测试）、`README.md`。
- 零新依赖；`unsafe_code` forbid；非测试代码无 unwrap/expect/panic（lib.rs 有 deny）；clippy `-D warnings`。
- 坐标：xz 平面，x 右、z 上；相机初始 yaw 0、pitch 0.30。1 世界单位 = 1。
- 验证三件套每 Task 全绿：`cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`。
- `Label.text` 是 `&'static str`（不能格式化动态数字；动态角度只进 readout）。
- 既有测试只允许 `home.rs` 物理分组断言按新结构改写；其余既有测试不改。

## 协调者裁定（2026-12-31）

1. **模块**：`crates/sci-sims/src/optics/mod.rs`（`pub struct PeriscopeSim`、`pub(crate) const METADATA`、`pub fn descriptor()`）、`mod scene;`、`mod inset;`（私有子模块）。`lib.rs` 加 `pub mod optics;`（字母序在 `metals` 之后 `mixtures` 之前）；catalog 在 `acoustics::descriptor(),` 后插 `optics::descriptor(),`（T3 才做）。
2. **入射/反射角定义**：入射角 = 光线与法线夹角 = 90° − θ（θ 为镜面与水平面夹角）；反射角恒等。θ=45° → 45°/45°。
3. **几何常量钉死**：
   - 物体中心 (-12.5, 0, 16.0)，主光线沿 z=16 水平向右；上镜中心 (0, 0, 16.0)，下镜中心 (0, 0, 4.5)，两镜半长 2.5；
   - 竖直管 x∈[-2.4, 2.4]，z∈[2.0, 18.0]；顶部横箱 x∈[-4.5, 2.4]，z∈[14.4, 17.6]（左口 x=-4.5）；底部横箱 x∈[-2.4, 4.5]，z∈[2.9, 6.1]（右口 x=4.5 目镜）；
   - 眼睛中心 (7.5, 0, 4.5)；砖墙 x∈[2.5, 4.0]，z∈[0, 10.0]；
   - 镜面方向 `u=(cosθ, -sinθ)`，法线 `n=(sinθ, cosθ)`；d1=(cos2θ, -sin2θ)，d2=(1,0)；
   - 射线追踪判定见 spec（命中下镜线段 s∈[-2.5,2.5] 且不先撞竖直管壁；出目镜要求命中点 z 在底部横箱窗口且 `|z_hit - 4.5| <= 1.5`）。实现放 `ray_trace(theta_deg: f64) -> RayTrace`，`RayTrace { theta_deg, incidence_deg, reflection_deg, reaches_eye: bool, blocked_reason: Option<BlockedReason>, path: Vec<Vec3>, hit_lower: Option<Vec3> }`；`BlockedReason { Wall, MissedMirror, MissedEye }`（上镜中心必中，无需 MissedTop）。
4. **参数**：`PARAM_ANGLE = "mirror_angle"` min 20 max 70 default 45 step 1 unit "°" label `"镜子角度 (mirror angle)"`。角度取值用 `params.get().filter(finite).map(clamp).unwrap_or(45.0)`（与其它模拟一致）。
5. **动作**：`ACTION_ALIGN = "align"` label `"对准 45° (align)"` description `"把两面平行镜子一起转回 45°（入射角 = 反射角 = 45°）"`，`trigger_action` 时把参数设为 45.0（`let _ =` 处理 Result 或 if is_err 忽略；不得 unwrap）。
6. **读数钉死**（5 条顺序固定）：见 spec。
7. **图表钉死**：title `"镜子角度与到达眼睛的光"`；x_label `"镜子角度 (°)"`；y_label `"到达眼睛的光 (%)"`；series 1 条 `name "到达眼睛的光 (%)"` color `rgb(253,224,71)`，points = (20..=70) 每个整数角 `[θ, if reaches_eye {100.0} else {0.0}]`（51 点）；reference_lines 可选 y=100 label `"全部到达 (all)"`；`y_range: Some((0.0, 105.0))`。
8. **初始视角**：`CameraPreset { yaw: 0.0, pitch: 0.30, distance: 42.0, target: Vec3::new(0.0, 0.0, 9.0) }`（实施时若取景不合适可微调并同步测试）。
9. **特写小窗**：`inset::build_inset(time: f64, reaches_eye: bool) -> InsetScene`；title `"眼睛看到的画面 (eye view)"`；caption visible `"光到达眼睛：看到物体了！"` / blocked `"光没到眼睛：什么也看不到"`；透明锚点 x±3.2、z±2.2 固定取景；visible 画星星（见下）+ 标签 `"看到了！"`；blocked 画空框 + 标签 `"看不到"` + 红色叉线。
10. **星星几何**：主场景物体与 inset 可共用 helper `push_star(scene, center, radius, color)`：10 个顶点（外半径 r 与内半径 0.42r 交替，从角 -π/2 起），填充多边形（凹星形对第 0 角 → egui 扇形三角化对星形轮廓安全：选内/外顶点顺序使对第 0 角星形；若担心凹形渲染问题可改用 2 个三角形叠成的四角星或圆点+8 条射线，测试只要求有黄色物体形状；建议画 8 条尖角三角形 + 中心圆盘，凸多边形安全）。

---

### Task 1: optics 核心模型 + 解析射线追踪 + 参数/动作/读数/图表

**Files:** Create `crates/sci-sims/src/optics/mod.rs`；Modify `crates/sci-sims/src/lib.rs`（`pub mod optics;`，**暂不进 catalog**、T2 前 scene/inset 为空）。

- METADATA：id `"periscope"`，title `"潜望镜 (Periscope)"`，subject Physics，branch `"光学 (Optics)"`，tags：`["光的反射 (reflection)", "平面镜 (plane mirror)", "潜望镜 (periscope)"]`，summary / hint / note / canvas_hint 写全：summary 讲清物体→上镜→下镜→眼睛、入射角=反射角；hint 提滑块改变镜子角度（只有接近 45° 光线才能到眼睛）+「对准 45°」按钮；note 含反射定律、光的直线传播、潜望镜应用（潜艇/战壕/障碍物后观察）、教学简化（理想镜面/无折射/无像差/不演示像的倒正）。
- `ray_trace(theta_deg: f64) -> RayTrace` 按裁定 3/4 实现（纯函数，可单独测）。
- `PeriscopeSim` 状态最小化：`params, time`；`step(dt)` 只是 `time += dt`（忽略非有限/≤0，clamp 0.05）；`output()` chart/readouts 按裁定 6/7；`scene` 空、`inset: None`；`reset(seed)` 重置 time=0（参数回到默认 45.0 或不重置参数？裁定：reset 把参数保留或复位都行——定为 reset 不改 params，仅 time=0；但 `new()` 默认 45）；`initial_view` 按裁定 8；`descriptor()`。
- **测试（mod.rs 内至少 6 条）**：
  1. `forty_five_degrees_reaches_the_eye`：ray_trace(45) reaches_eye true，path 终点接近眼睛 (7.5,4.5)，incidence=reflection=45；output 读数精确：镜子角度 "45°"、入射角 "45°"、反射角 "45°"、到达眼睛 "是 (yes)"、现象 "看到物体！(visible)"。
  2. `misaligned_mirrors_block_the_light`：ray_trace(30)/ray_trace(60) reaches_eye false 且有 blocked_reason；读数到达眼睛 "否 (no)"、现象含 "blocked" 或 "missed"；入射角=反射角=60°/30°。
  3. `reflection_law_holds_for_every_angle`：对 20..=70 每个整数角：incidence == reflection == 90.0 - θ（误差<1e-6）；若 reaches_eye 则 path 自 (0,16) 到眼睛单调（x 向下后向右）且 hit_lower 在下镜线段上（到下镜中心距离≤2.5+eps）；否则 path 有限且止于挡点。
  4. `visibility_band_is_narrow_around_45`：实测并钉死：45 可见；40、50 不可见；44、46 可见（若实测不同按实际范围断言，但必须断言 45 可见、35/55 不可见且可见角集合 ⊆ 40..=50 且非空连续）。同时 chart：series 1 条 51 点、y_range (0,105)、可见点值 100 否则 0，至少有一个 100 点且 100 的点数 < 15。
  5. `actions_and_param_clamp`：参数 min/max/default/step；set 100 → 钳到 70 或 Err？与平台 ParamSet 语义一致（参考其他模拟测试）；动作 align 把任意角设回 45、未知动作 Err；readout 角度跟着变。
  6. `reset_and_non_finite_dt`：time 归零；NAN/0/负 dt 忽略；same output 确定。
- 三件套全绿（基线 491 + 新增）。

---

### Task 2: 主场景 + 特写小窗

**Files:** Create `crates/sci-sims/src/optics/scene.rs`、`crates/sci-sims/src/optics/inset.rs`；Modify `optics/mod.rs`（`mod scene; mod inset;` + output 接入）。

- `scene.rs`：`pub(crate) fn add_scene(sim: &PeriscopeSim, scene: &mut Scene3D)`：按 spec 画地面、砖墙（+砖缝线）、物体（黄色星 + 标签「物体 (object)」）、眼睛（白眼球多边形 + 蓝/黑虹膜圆 + 标签「眼睛 (eye)」）、Z 形潜望镜玻璃管（半透明填充 + 描边 + 上下开口）、两面银灰粗线镜子 + 标签「上镜 (top mirror)」「下镜 (bottom mirror)」、法线虚线（上镜中心沿 n ±1.8，浅灰 dashed width 0.1）、label「入射角 = 反射角 (law of reflection)」、光线折线（发光黄 rgb(253,224,71) width 0.28，按 ray_trace 的 path 画每个线段）+ 沿 path 循环移动的亮光点（白黄小球 radius 0.28，周期 2.4 s，用 `self.time` 算弧长参数位置；路径总长 0 时跳过）；visible 时在眼睛旁标签 `"看到物体！(visible)"`；blocked 时在 path 终点画红点（radius 0.25, rgb(239,68,68)）+ 标签 `"光线被挡住 (blocked)"`。所有顶点有限。
- `inset.rs`：按裁定 9/10 实现 `build_inset(time, reaches_eye)`：透明锚点 x±3.2 z±2.2；画取景框（12 边形环线 浅灰）；visible 时画黄色星（同 helper，中心 (0,0)） + 标签 `"看到了！"`；blocked 时画红叉（两条交叉线）+ 标签 `"看不到"`；title/caption 按裁定 9。
- `optics/mod.rs`：`output()` 填 scene 与 `inset: Some(inset::build_inset(self.time, trace.reaches_eye))`；T1 测试中的 `inset.is_none()` 若存在改为按新事实断言（最小改动，报告说明）。
- **测试（scene.rs/inset.rs 内至少 5 条）**：
  1. `scene_has_periscope_mirrors_walls_and_labels`：默认 45°：存在标签 上镜/下镜/物体/眼睛/墙/「入射角 = 反射角 (law of reflection)」；两镜线（银灰粗线）顶点有限且在正确中心附近（上镜 z≈16、下镜 z≈4.5）；玻璃管线/多边形存在并在 x/z 约定范围。
  2. `ray_path_is_drawn_to_the_eye_when_aligned`：45°：发光黄线首尾连接成路径，最后一段终点 x ≥ 6.5 接近眼睛，且标签含「看到物体」而不含「被挡住」；30°：黄线不延伸到眼睛（最大 x < 4.5 或终点远离眼睛），有红点与「光线被挡住」标签，无「看到物体」标签。
  3. `inset_shows_star_when_visible_and_cross_when_blocked`：45° inset caption 含「看到」且场景有黄色星球/多边形与标签「看到了！」；30° inset caption 含「看不到」且无黄色星、有红叉线与标签「看不到」；inset title 两种状态相同。
  4. `moving_light_pulse_follows_the_ray_path`：同角度不同 time 输出不同（光点位置变）；45° 时任意 time 光点在 path 包络内；30° 时光点不超过挡点；time 变化不影响 static 读数。
  5. `all_scene_primitives_are_finite`：多角度（20/30/45/60/70）+ 多 time 下所有 spheres/lines/polygons/labels 顶点有限。

收尾三件套全绿。

---

### Task 3: catalog + home.rs + sci-app headless + README 收尾

**Files:** Modify `crates/sci-sims/src/lib.rs`（catalog 在 `acoustics::descriptor(),` 之后插 `optics::descriptor(),`）；Modify `crates/sci-app/src/home.rs`（物理分组测试）；Modify `crates/sci-app/src/simulation.rs`（追加 headless 测试）；Modify `README.md`。

- **home.rs**：物理分组测试中 subject-only 合并组 `physics[2]` 的 ids 变为 `["wind_tunnel", "sound_waves", "periscope"]`（按实际分支分组逻辑核；光学是单卡分支并入）。其余断言不动。
- **simulation.rs**：追加 `periscope_screen_renders_headlessly_through_alignment_and_blockage`：新 session 断言 initial_view（yaw 0、pitch 0.30、distance 42.0、target z 9.0）；advance 0.5 s 渲染一帧（45° 可见）；设置参数 `mirror_angle` 30.0、advance 0.5 s 再渲染一帧（被挡）；点击 `align` 动作后再渲染一帧；断言读数恢复 "45°"/"是 (yes)"。
- **README**：
  * 「内置十九个模拟」→「内置二十个模拟」；编号列表加第 20 条（物理 · 潜望镜）。
  * 新运行小节「第二十个模拟「潜望镜」」：滑块/动作/5 条读数/图表/小窗/阶段可见与遮挡说明。
  * 架构树 `sci-sims/src/` 加 `optics`（periscope：Z 形潜望镜、两面平行 45° 平面镜、解析反射追踪、角度滑块、入射角=反射角读数、眼睛视野小窗、可见性-角度曲线）。
  * 科学依据新增「潜望镜」：光的直线传播、反射定律（入射角=反射角、入射光线/反射光线/法线共面且分居法线两侧）、两面平行 45° 镜两次反射使光线平移转折 90°+90° 回到水平、潜望镜应用（潜艇/坦克/战壕/障碍物后观察）、教学简化（理想镜面、无折射/像差、不演示像的倒正与左右变换）。
  * 覆盖清单补新测试；测试计数改实测（跑完三件套）。
- 三件套全绿并记录计数。

---

## 收尾

协调者终审（内联或 subagent）：核对 spec 成败标准、README 数字、catalog/home 分组；提交并推送。
