# 火焰与火绒形体重做（fire_drill 视觉升级）Implementation Plan

> **本仓库特例**：`.superpowers/sdd/2026-12-26-fire-visuals/` 手建 `progress.md` 台账（已 gitignore，不提交）；
> 每个 Task 派全新实现者，完成后写 `task-N-report.md`；复审由协调者内联或派 subagent（subagent 挂起则内联）。
> **每个 Task 收尾必须全绿**：`cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`。

**Goal:** 把钻木取火（fire_drill）的示意形体重做成有体积的 3D 物体：纤维火绒束、三层渐变立体火焰（顺带教「内焰最热、外焰最冷」）、碎炭/碎屑灰尘、蓬松半透明烟（免光照通道 `unlit_polygons`）、锥形木棍、倒角木板+木纹、共面双椭圆洞口。

**Architecture:** 只改 `crates/sci-sims/src/fire/mod.rs`（`add_scene` + 几何/颜色常量 + 纯视觉燃烧蔓延派生量）；不改物理（摩擦生热/炭化/吹气/燃烧三要素判定/温度曲线）；不改 `sci-core`/`sci-viz`；烟/灰走既有 `Scene3D.unlit_polygons`（渲染升级 B 已落地）。

**Tech Stack:** Rust workspace；egui/epaint（不直接使用）。

**Spec:** `docs/superpowers/specs/2026-12-26-fire-visuals-design.md`（含 builder check 7 问裁定）。

## Global Constraints

- 只改 `crates/sci-sims/src/fire/mod.rs`（+ README.md + 台账/报告）。不改 `sci-core`/`sci-viz`/`sci-app` 任何东西；不新增依赖；`unsafe_code` forbid；clippy `-D warnings`；非测试代码无 unwrap/expect/panic。
- 坐标：z 竖直向上；相机 yaw=0 在 **−y 侧上方**（前方 = 小 y）。板面 `z = BOARD_TOP_Z = 1.2`。
- egui 多边形从第 0 角扇形三角化 → 轮廓必须**凸形或对第 0 角星形**（烟/炭/灰/洞口）。
- **不新增物理状态**：只允许纯视觉派生量 `lit_at: Option<f64>`（点燃时刻，`step` 里 `lit` 首次变 true 时记录 `Some(self.time)`）与由 `time − lit_at` 推出的蔓延进度。抖动/呼吸全是 `self.time` 的纯函数（不用 `SimRng`）。布局仍由 `reset(seed)` 用 `self.rng` 生成（`same_seed_same_result` 保持）。
- **多边形预算 ≥ ≤600/帧**（`scene.polygons.len() + scene.unlit_polygons.len()` 在点燃后、冒烟时、火种时都 ≤ 600；lines/spheres 不计入但 spheres 仅剩火星/发光粒子）。
- 既有火模拟测试全绿；按本计划更新清单改写旧断言（不得降级为恒真）。
- METADATA note 追加教学句；读数恒为 6 条。

## Review Focus

1. **扇形三角化安全**：所有新多边形（烟团、碎炭、灰尘、小椭圆、火焰环带四边形、木板梯形）凸或对第 0 角星形。
2. **深度排序**：洞口两椭圆**同一 z**（共面、内层后 push）；火焰小火舌与本体屏幕不重叠或在小 y 侧（近侧）。
3. **不破坏物理**：`same_seed_same_result`、`rubbing_heats_then_produces_ember`、`blowing_an_ember_lights_the_fire`、`ember_smolders_out_without_blowing` 等行为不变（`lit`/`ember`/温度曲线零改动）。
4. **预算**：≤600 多边形，且不靠刻意缩减爆炸式数量达成（纤维 14 根带 2 绒毛是 spec 硬要求）。

---

### Task 1: 木板倒角+木纹、锥形木棍+压帽、共面双椭圆洞口

**Files:** Modify `crates/sci-sims/src/fire/mod.rs`

**几何（钉死）：**
- 木板：顶面内缩 `BOARD_BEVEL = 0.6`：顶面四边形 `x∈±(hx-0.6), y∈±(hy-0.6)` 于 `z=zt`（1 面）；4 块**梯形**倒角斜面连接内缩顶边与外侧顶边（外缘仍在 `z=zt`，但外扩 0.6：即斜面向外向下？——统一为：顶面在 `z=zt` 内缩，外缘在 `z=zt-0.35`，4 梯形），4 侧板从 `z=zt-0.35` 垂到 `z=0`。总计 1+4+4=9 面（颜色：顶面 `COLOR_BOARD_TOP`，倒角 `COLOR_BOARD_BEVEL=rgb(160,110,66)`，侧板 `COLOR_BOARD_SIDE`）。
- 木纹线（`scene.lines`，`width: 0.06`，颜色 `rgb(146,100,58)`）：顶面沿 x 方向 5 条，y ∈ {−4.4,−2.2,0,2.2,4.4}，每条用 3 段折线（中点 y 偏移 ±0.15 呈微弯），x 从 `-(hx-1.2)` 到 `hx-1.2`；避开洞口（x=-3 处 y=0 那条切两段跳过洞口半径 1.4）可简化为所有线在 `|y| < 1.5` 时 x 从 `-hx+1.2` 到 `SOCKET_X-1.6` 再 `SOCKET_X+1.6` 到 `hx-1.2`。8–10 条 Line 即可。
- 钻木棍：`SPINDLE_SEGMENTS = 16` 的锥形圆台：底半径 `SPINDLE_BOTTOM_R = 0.95`（z=zt），顶半径 `SPINDLE_TOP_R = 0.55`（z=SPINDLE_TOP_Z=13.4），2 段（中间 z 取 `(zt+top)/2`，3 圈环：r = 0.95, 0.74, 0.55），略带弯：中心 x = `SOCKET_X + tilt_shift(z) + BEND * sin(π * (z-zt)/(top-zt))`，`BEND = 0.18`（纯固定弯 + 既有搓动 tilt 沿用：`tilt = 0.10 * (rub_speed.clamp(0,60)/60) * sin(time*8)`，x 偏移 `tilt * sin * (z-zt)` 改为 `tilt * (z-zt)*0.35` 同量级即可）。每段 16 四边形 → 32 面（颜色 `COLOR_WOOD`，顶部一段略亮 `COLOR_WOOD_LIGHT=rgb(170,120,76)` 可选）。顶/底封口：顶部用 16 边形单面（`COLOR_WOOD`）于 `SPINDLE_TOP_Z`（底部被压帽/洞口遮住，加 16 边形底面于 `z=zt` 也可，1 面）。
- 压帽（在木棍顶）：圆盘 `CAP_RADIUS=2.2` 的 12 边形于 `z=SPINDLE_TOP_Z`（1 面，`COLOR_WOOD_LIGHT`）+ 凸台：半径 `1.0` 的 12 边形圆盘于 `z=SPINDLE_TOP_Z+0.55`（1 面）+ 侧面 12 四边形环（12 面）连接两圆（`COLOR_WOOD`）。顶心 x 随木棍顶端。
- 洞口：替换 `scene.spheres.push(Sphere{...socket...})` 为**两个共面嵌套椭圆**（z 同为 `BOARD_TOP_Z + 0.02`，同一中心 `(SOCKET_X, 0)`，16 边形椭圆 `rx=1.45, ry=1.05`）：先 push 外层 `COLOR_SOCKET`，再 push 内层（scale 0.62，颜色 `COLOR_SOCKET_DEEP = rgb(34,22,12)`）。**两椭圆 z 必须完全相等**。

**测试（改写/新增）：**
- `idle_scene_has_board_spindle_and_tinder`：改写断言：idle `scene.spheres.is_empty()`（火棍/洞口/火绒都不再是球）；`polygons.len()` 等于空闲基线（木板 9 + 木棍 32+2 + 压帽 14 + 洞口 2 + 火绒束（T2 后为 ~292，**本任务先按实际写死并在 T2 同步更新，或用分类断言** —— 建议本任务先把断言改为 `>= 60`，T2 再钉精确值）；木纹 `lines.len() >= 5`。
- 新增 `socket_is_two_coplanar_nested_ellipses`：取洞口两个多边形（颜色 `COLOR_SOCKET`/`COLOR_SOCKET_DEEP`），断言都 16 顶点、所有顶点 z 相等且两多边形 z 相等、内层顶点到中心距离均 < 外层；内层在 `polygons` 中索引大于外层（后画在上）。
- 新增 `board_has_bevel_trapezoids_and_grain_lines`：4 个倒角面各 4 顶点且 z 范围含内外两层（`zt` 与 `zt-0.35`）；`lines` 中存在颜色为木纹色且 width ≤ 0.1 的线。
- 新增 `spindle_is_tapered_frustum_not_spheres`：木棍主体面（`COLOR_WOOD`/`COLOR_WOOD_LIGHT`）不含球；底部环半径 > 顶部环半径；面数 16 段（存在 16 四边形环带）。

---

### Task 2: 火绒束（14 根纤维 + 绒毛 + 扎绳 + 炭化/烧尽视觉）

**Files:** Modify `crates/sci-sims/src/fire/mod.rs`

**数据/常量（钉死）：**
```rust
const TINDER_FIBERS: usize = 14;
const TINDER_FIBER_SEGMENTS: usize = 3;
const TINDER_FIBER_LEN: f32 = 5.4;           // 纤维长（世界单位）
const TINDER_BASE_RADII: [f32; 4] = [0.13, 0.105, 0.075, 0.04]; // 纤维 4 个截面半径：束腰粗 → 端细
const TINDER_SPLAY: f32 = 2.4;               // 顶端相对束腰的散开半径
const TINDER_FLUFF_PER_FIBER: usize = 2;
const TINDER_FLUFF_LEN: f32 = 0.9;
const TINDER_FLUFF_RADIUS: f32 = 0.035;
const TINDER_ROPE_Z: f32 = 1.95;             // 麻绳环高度（束腰）
pub(crate) const BURN_DURATION_S: f64 = 14.0; // 点燃后火绒烧尽（纯视觉）
const COLOR_TINDER_DRY: Rgba = Rgba::rgb(214, 184, 118);
const COLOR_TINDER_TIP: Rgba = Rgba::rgb(234, 214, 158);
const COLOR_TINDER_CHAR: Rgba = Rgba::rgb(42, 36, 32);
const COLOR_ROPE: Rgba = Rgba::rgb(158, 108, 62);
```
- 新增纯视觉字段 `lit_at: Option<f64>`（`new`/`reset` 置 None；`step` 末尾 `if self.lit && self.lit_at.is_none() { self.lit_at = Some(self.time); }`——注意 `lit` 由吹气置 true 后同帧记录，不改变任何物理量）。
- 新增 `TinderFiber { angle: f32, radius: f32, height: f32, lean: f32 }`（`reset` 用 `self.rng` 生成 14 个：`angle = i/14*TAU + rng.gaussian()*0.18`，`radius = 0.75 + rng.unit_f32()*0.5`，`height = 0.85 + rng.unit_f32()*0.3`，`lean = rng.gaussian()*0.35`），存 `tinder_fibers: Vec<TinderFiber>`；删除 `tinder_offsets`（或替换为 `tinder_fibers`）。
- 每根纤维几何：在束腰 `(TINDER_CENTER.0, TINDER_CENTER.1, TINDER_ROPE_Z)` 附近按 `angle` 放射；纤维中心线从束腰（半径 `radius*0.15`）向上沿 `angle` 方向逐渐散开到 `radius * TINDER_SPLAY * (height)`；高度 `TINDER_FIBER_LEN * height`；3 段（4 个高度点 t=0, 1/3, 2/3, 1）→ 4 个截面各 4 顶点（正方形截面，方向沿径向/切向），每段 4 侧面 → 每根 12 四边形。**颜色**：下端两段 `COLOR_TINDER_DRY`，顶段 `COLOR_TINDER_TIP`（未燃；tip 更浅）。
- 每根纤维末端 2 根绒毛：从末段端部向前上方伸出，方向 = 纤维方向 ± 侧向 25°，长度 `TINDER_FLUFF_LEN`，4 边形单段锥（半径 `TINDER_FLUFF_RADIUS` → 0.01），4 面/根 → 28×4=112 面。颜色 `COLOR_TINDER_TIP`（未燃）。
- 扎绳：在 `z = TINDER_ROPE_Z` 一圈 12 段环绕绳条的细环（每段 1 个四边形，半径 `1.35`，高 0.22，颜色 `COLOR_ROPE`）→ 12 面（凸四边形）。
- 炭化/烧尽（**纯视觉**，仅 `lit_at.is_some()` 时生效）：
  - `burn = ((self.time - lit_at.unwrap()) / BURN_DURATION_S).clamp(0.0, 1.0) as f32`。
  - 炭化前沿从束腰（t=0）向顶（t=1）推进：`front = burn * 1.6`（burn=0.625 时整根黑完）；段中心 `t_mid ∈ {1/6, 1/2, 5/6}`：若 `front >= t_mid` → 段色 `COLOR_TINDER_CHAR`；否则原色。
  - 绒毛同理整体在 `front > 0.95` 后变 `COLOR_TINDER_CHAR`。
  - 烧尽缩短/卷曲：段顶点高度缩放 `rem = (1.0 - ((burn - 0.55) / 0.45).clamp(0.0, 1.0) * 0.65).max(0.35)`（burn>0.55 后纤维缩到 35% 高）；卷曲：顶端向 `lean` 方向下垂偏移 `curl = ((burn - 0.55) / 0.45).clamp(0,1) * 0.9 * t^2` 朝 −z 及切向。
  - 扎绳始终保留。
- 火焰大小随剩余燃料：本任务暴露 `tinder_fuel(&self) -> f32`（`1.0` 未点燃或 `1.0 - burn`）供 T3 火焰使用（本任务先 `#[allow(dead_code)]` 或仅在测试中调用）。
- `reset` 重新生成 `tinder_fibers`（satisfy `same_seed_same_result` 布局）；更新 `reset_regenerates_dust_and_tinder_layouts`：断言 `tinder_fibers.len() == TINDER_FIBERS` 且同种子相等。

**测试：**
- 改写 `idle_scene_has_board_spindle_and_tinder`：`spheres.is_empty()`；`polygons.len()` 钉死为空闲精确值（9+34+14+2 + 14×12 + 28×4 + 12 = 351，按实现核对后写死）。
- 新增 `tinder_is_fiber_bundle_with_fluff_and_rope`：火绒色系面数 ≥ 14×12；存在 `COLOR_ROPE` 面 12 个；所有火绒面（含绒毛）轮廓为凸四边形/四边形；纤维从束腰向上散开（火绒面顶点 z 范围 > TINDER_FIBER_LEN*0.8，顶部最大水平半径 > 底部 1.5 倍）。
- 新增 `lit_fire_chars_tinder_from_bottom_and_shrinks`：点燃后推进 `time`（`step` 到 burn≈0.5），断言出现 `COLOR_TINDER_CHAR` 面且下段先黑（底部高度带存在炭色、顶部高度带仍是干草色）；再推进到 burn>0.8，火绒顶 max z 显著降低（< 点燃时 70%）；`tinder_fuel` 从 1 降到 <0.3。
- 新增 `polygon_budget_stays_within_600`（可在本任务起写：`polygons.len() + unlit_polygons.len() <= 600`，覆盖 idle/smoking/ember/lit 四态；T4 最终复核）。

---

### Task 3: 3D 旋转体火焰 + 小火舌 + 火星 + 教学标注/读数/METADATA

**Files:** Modify `crates/sci-sims/src/fire/mod.rs`

**几何/常量（钉死）：**
```rust
const FLAME_BANDS: usize = 8;
const FLAME_SEGMENTS: usize = 12;
const FLAME_HEIGHT: f32 = 7.0;       // 满燃料时火焰高
const FLAME_RADII: [f32; 9] = [1.55, 1.28, 0.92, 1.12, 1.02, 0.78, 0.48, 0.22, 0.03]; // 9 圈（8 带）剖面 r(z)：底宽→腰收→再鼓→顶尖
const FLAME_SWAY: f32 = 0.45;        // 火焰中心随高度横向摆动幅度
const FLAME_JITTER: f32 = 0.12;      // 半径抖动幅度系数（随高度增大）
const COLOR_FLAME_BANDS: [Rgba; 8] = [
    Rgba::rgb(255, 249, 200), // 带 0 内焰 白黄
    Rgba::rgb(255, 243, 176),
    Rgba::rgb(253, 214, 96),  // 中焰 橙黄
    Rgba::rgb(251, 180, 62),
    Rgba::rgb(249, 130, 32),  // 中焰偏橙红
    Rgba::rgb(236, 98, 26),
    Rgba::rgb(190, 56, 24),   // 外焰 暗红
    Rgba::rgb(150, 38, 26),
];
const FLAME_TONGUE_COUNT: usize = 3;
const FLAME_TONGUE_COLOR: Rgba = Rgba::rgb(255, 252, 224);
```
- 燃料缩放 `fuel = self.tinder_fuel()`（T2）。`fuel <= 0.001` 时**不画火焰/标注/火星**（视觉熄灭；`sim.lit` 物理不变）。
- 火焰本体：以 `(cx, cy) = TINDER_CENTER`、底 `base_z = BOARD_TOP_Z + 0.6` 为基准，高 `H = FLAME_HEIGHT * fuel`。9 圈高度 `z_k = base_z + H * k/8 * (1 - 0.15*(1-k/8))`（可简化为 `base_z + H * k/8`）。每圈半径 `r_k = FLAME_RADII[k] * (0.55 + 0.45*fuel)`，再加圈间半径抖动：`jitter_k = 1 + FLAME_JITTER * (k as f32 / 8.0) * sin(self.time * (5.0 + 0.6*k) + k as f32 * 1.7)`（各圈相位/频率错开、幅度随高度增大）。每圈 12 个顶点：角 `θ = j/12*TAU`，`x = cx + sway_k + r_k*jitter_k*cosθ`，`y = cy + sway_k_y + r_k*jitter_k*sinθ`，其中 `sway_k = FLAME_SWAY * (k/8) * sin(self.time*7.0 + k*0.9)`（y 同理相位差 0.7）。每相邻两圈 × 12 段 = 1 四边形 → 8×12 = 96 面（颜色 `COLOR_FLAME_BANDS[k]`）；底部加 12 边形底面（颜色带 0）1 面；**共 97 面**，push 进 `scene.polygons`。**替换**旧的三个平面三角形火焰。
- 小火舌：底部 2–3 片更亮的小竖向多边形（每片 4 顶点：底宽 0.36、高 0.9–1.3，放在 y = cy − 0.3 的**近侧**小 y 面、x 偏移 −0.55/0/+0.55 交错过火焰底部），颜色 `FLAME_TONGUE_COLOR`，`FLAME_TONGUE_COUNT=3`，抖动高度随 `sin(time*9 + i*1.9)`；push 在火焰本体**之前**（同一 `polygons` 顺序：先火舌后本体；且在小 y 近侧）。面数 3。
- 火星：保留 6 个发光小球（`FLAME_GLOW_COUNT = 6`，色 `COLOR_FLAME_GLOW`），位置随 `fuel` 缩放高度、仅 `fuel > 0.15` 时画。
- 画布标注（`scene.labels`，仅 `fuel > 0.001` 时）：
  - `Label { at: Vec3::new(cx + 2.3, cy - 0.4, base_z + H*0.12), text: "内焰（最热）", color: Rgba::rgb(120, 70, 20), size: 12.0 }`
  - `Label { at: Vec3::new(cx + 1.7, cy - 0.4, base_z + H*0.92), text: "外焰（最冷）", color: Rgba::rgb(120, 45, 30), size: 12.0 }`
  - 注意 `Label.text` 是 `&'static str`。
- 读数：`readouts` 恒 6 条，新增第 6 条：
  `Readout { label: "火焰分层 (flame layers)".to_owned(), value: "内焰最热 · 外焰最冷".to_owned() }`（位置放最后）。
- METADATA `note` 末尾追加：「火焰也分三层：**内焰最热**（贴近可燃物、烧得最旺）、外焰最冷（火柴朝外那侧先灭）。」并在 `note` 的教学简化句补「火焰为示意动画，不模拟燃烧化学反应与火势蔓延」保持；`metadata_declares` 若有断言同步。

**测试：**
- 新增 `lit_scene_flame_is_3d_banded_revolution_with_labels`：点燃后 `polygons` 增量 ≥ 97（火焰本体 + 火舌）；存在 `COLOR_FLAME_BANDS` 全部 8 色且各 ≥ 12 面；火焰面顶点 z 覆盖 8 个带高、xy 跨度底圈半径 > 顶圈；火焰最高顶点 z 明显高于板面。
- 新增 `flame_jitter_is_deterministic_function_of_time`：同 `time` 两次 `output()` 火焰多边形逐顶点相等；不同 `time` 半径抖动不同（面不同）。
- 新增 `flame_shrinks_as_tinder_burns_out`：点燃后推进到 burn≈0.5 火焰高度（火焰顶点 z span）明显小于刚点燃；推进到 burn≈1.0 后火焰面数为 0、无「内焰」「外焰」标签；火星球为 0；`sim.lit` 仍为 true（物理未改）。
- `output_has_chart_and_readouts`：`readouts.len() == 6`，第 6 条 label 含「火焰分层」且 value 含「内焰」「外焰」。
- `lit_scene_adds_flame_polygons_and_glow` 改写：`polygons` 增量 ≥ 97；仍有 `COLOR_FLAME_GLOW` 球；新增 labels 断言（内焰/外焰）。
- `idle` 场景无标签（labels 为空）。

---

### Task 4: 火种碎炭、连续灰尘、免光照烟团 + README 收尾

**Files:** Modify `crates/sci-sims/src/fire/mod.rs`、`README.md`

**几何/常量（钉死）：**
```rust
const EMBER_CHARKS: usize = 6;          // 5–7 块不规则碎炭
const DUST_MAX: usize = 24;             // 保留
const DUST_RADIUS: f32 = 0.35;          // 保留
const EMBER_GLOW_RGB: (u8, u8, u8) = (255, 110, 32);
const SMOKE_LAYERS: [f32; 3] = [1.0, 0.66, 0.38]; // 3 层嵌套缩放
const SMOKE_LAYER_ALPHA: [u8; 3] = [58, 46, 34];  // alpha 递减（外层最大→内层最小）
```
- **火种**（`self.ember.is_some()` 时）：在 `DUST_CENTER` 附近画 `EMBER_CHARKS` 块暗色不规则凸多边形（颜色 `rgb(52, 44, 40)`，带固定随机旋转/尺寸来自 `ember` 布局槽或由 `time` 无关的确定性位置：用 `self.dust_offsets` 前 6 个投影到板面附近，5–6 顶点凸多边形，平铺/微倾在板面 `z∈[zt+0.1, zt+0.9]`，按 billboard 小多边形）；再在缝隙中画 **1 块明亮橙红发光多边形**（颜色 `Rgba::with_alpha(255, 110, 32, a)`，`a = 150 + 90*(0.5+0.5*sin(self.time*6.0))` 呼吸式明暗；位置在炭堆中央、比炭块略靠前/小 y 或更高 z 保证可见；凸五边形）。**替换**旧的 5 个 `COLOR_EMBER` 球。
- **灰尘**（连续渐变）：不再用球；改为 `self.dust_offsets` 每块一个不规则凸多边形碎屑（5 顶点，尺寸/方向由索引确定性派生，位置同 offset 但 z 贴板面 `zt+0.05..zt+0.5`）。随 `char_amount` 连续：
  `local = (self.char_amount * DUST_MAX as f64 - i as f64).clamp(0.0, 1.0) as f32`；
  若 `local <= 0.0` 跳过（数量连续）；否则缩放 `0.45 + 0.55*local`、颜色按 `local` 在 `COLOR_DUST` (214,178,122) 与 `rgb(92, 72, 54)` 间线性插值（连续变深）。每块 1 面、最多 24 面。
- **烟**（`self.temp_c > SMOKE_TEMP_C` 时）：`SMOKE_COUNT = 10` 团，每团 3 层嵌套多边形（`SMOKE_LAYERS`），**push 进 `scene.unlit_polygons`**（免光照通道），不再用球。每团位置沿用上升相位公式（`phase = time*0.9 + i*0.37`，`z = 4.0 + (phase*2.2)%8.0`，`fade = ((z-4.0)/8.0).clamp(0,1)`）；轮廓为 7 边形不规则**星形（对第 0 角）** billboard 在 xz 平面（y = 固定 `cy_i`，圆心 `(sx, sy)`，半径 `0.9 + fade*1.2` 乘以 layer 缩放，7 个角半径 `base_r * (0.82 + 0.18*cos(3θ + i))`），颜色 `Rgba::with_alpha(148,163,184, alpha)`，`alpha = (SMOKE_LAYER_ALPHA[l] as f32 + (1.0 - fade) * 30.0) * smoke_intensity`，`fade` 增大时变小/变淡（半径大而 alpha 小）。`smoke_intensity`：随温度从 SMOKE_TEMP_C 到 EMBER_TEMP_C 线性 1→0.6 可选；简化为 `1.0 - 0.45*fade`。
- **预算**：最终统计 `polygons + unlit_polygons` ≤ 600（idle = 355；lit 火焰 97+3 + 火绒 292+...；smoking 加烟 30；ember 加 7 + 灰尘 ≤24）。若不满足，最先砍：灰尘减到 ≤16、烟层 2 层，仍须保留纤维/绒毛/火焰硬要求。

**测试（改写）：**
- `smoking_scene_has_translucent_smoke` 改写：冒烟时 `scene.unlit_polygons` 非空、存在 `(148,163,184)` 且 `a < 255` 的多边形，数量 ≥ 10×3 层（按实现钉）；`scene.spheres` 无烟球；`polygons` 中无烟色。
- 新增 `smoke_puffs_are_star_shaped_unlit_polygons`：每个烟多边形 7 顶点，检查对第 0 角的星形性（任意角与第 0 角连线不与边相交 → 用扇形角单调/三角面积覆盖或凸性即可）。
- `ember_scene_has_glowing_ember_spheres` 改写为 `ember_scene_has_charcoal_chunks_and_breathing_glow`：火种时存在 ≥6 块暗炭多边形与 ≥1 块 `(255,110,32)` 且 alpha<255 的发光多边形；无 `COLOR_EMBER` 球；不同 time 发光 alpha 不同（呼吸）。
- 新增 `dust_fragments_grow_continuously_not_in_integer_steps`：`char_amount` 取 0.05/0.2/0.5/0.9 时，灰尘多边形数量、平均尺寸、平均颜色亮度单调变化（连续，不是 24 块整数跳变），且全部为凸多边形（Newell 平面/凸检查或顶点数 5）。
- `polygon_budget_stays_within_600` 四态全覆盖。
- `idle_scene_has_board_spindle_and_tinder` 若 T2 后精确值被 T4 改动（idle 灰尘 0 面、无烟），确认仍一致。
- `README.md`：第 16（或对应）钻木取火条目更新视觉描述（纤维火绒束、三层立体火焰+内焰/外焰标注与教学、碎炭/灰尘/免光照烟团、木纹倒角木板、锥形木棍），新增读数「火焰分层」说明，测试计数实测更新。

---

## 验证收尾

每个 Task：`cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace` 全绿；workspace 计数写进报告（当前基线 450：app 40 / core 17 / sims 335 / viz 58）。
