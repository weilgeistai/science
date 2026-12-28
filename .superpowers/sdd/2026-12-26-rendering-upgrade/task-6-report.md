# Task 6 报告：全站视觉巡检 + README

**状态：** DONE

## 改动文件

- `docs/superpowers/visual-audit-2026-12-27.md`（新建，视觉巡检报告）
- `README.md`（「渲染与视觉」新章节 + 两处旧措辞修正 + 测试计数与覆盖清单）
- `crates/sci-core/src/lib.rs`（T5 review L1：根 re-export `Shadow`）
- `crates/sci-viz/src/scene.rs`（改用 `sci_core::Shadow`；修正 `shadow_falloff` 注释 —— T5 review N1）
- `crates/sci-viz/src/theme.rs`（文档链接从 `sci_core::output::Shadow` 改为 `sci_core::Shadow`，配合 L1）
- 本报告

未改动任何模拟源码（`crates/sci-sims/` 零改动）、未改 `progress.md`、未新拍截图。

---

## 1. 视觉巡检报告摘要

`docs/superpowers/visual-audit-2026-12-27.md` 逐条覆盖 catalog 全部 **18 个模拟**（按 catalog 顺序：
water / fire_drill / mixtures / co2_balloon / metal_rust / circuits / series_parallel / transformer /
wind_tunnel / sound_waves / solar_models / yangtze_delta / bacteria / mitosis / whale_fall / base_pairing /
dna_cut / shape_nets），每条给出：现状一句话、具体「形体糙」点（含文件/函数/行号引用）、影响、建议做法、
是否值得单独开项目。报告开头先写「渲染升级已经改善了什么」与 5 条全站共性缺口（G1–G5），末尾是
按性价比排序的决策汇总表（P0–P3）。

**最值得先看的结论：**

- **G1：`Scene3D.shadows` 目前 0 个模拟声明** → 接触阴影已实现但全站画面里看不到；给落地物体各加 1–2 行
  `Shadow` 是成本最低、全站观感收益最直接的后续（几何 7 种立体、金属块、烧杯/瓶子、木板等）。
- **G2：`Scene3D.unlit_polygons` 目前 0 个模拟声明** → 摩擦生火的三层三角形火焰仍走受光多边形，
  被照成「实心卡片」；按 spec Q4 原意应放入免光照通道，随火焰视觉项目做。
- **G3：线图元不参与光照** → 线框玻璃器皿、风洞洞体、变压器铁芯/线圈、DNA 骨架、纺锤丝、鲸骨、剪刀
  在升级后仍是平面线稿。
- **G4：7 个平面/剖面式模拟的多边形法线同向**（`dnacut`/`basepair`/`mitosis`/`whalefall`/`delta`/三套电路/键盘），
  光照只带整体明度变化、不产生面间明暗；体积感全靠球。
- **G5**：球的两条路径观感不同（解析带描边环、网格无），每帧网格预算 300；多数场景远未触碰，记录备查。

**用户点名/最突出的「像球堆出来 / 形体糙」项（均已写进报告）：**

- 风洞车模是粗凸块（赛车 6 个挤出棱柱无车轮/轮拱、客机/F-16/歼-20 平板机翼与圆柱机身、面包车 1 个棱柱）；
  球体试验件 `sphere_mesh` 极盖有重合顶点退化（14×6 分段）；烟雾是 420 颗带描边小珠 + 拖尾线；黑障是
  18 颗紫色半透明球。→ **是，已排期 A 项目**。
- 摩擦生火：火棍是 14 颗球叠成的「木珠串」；火焰是 3 个共面三角形（侧视会消失、受光像纸板）；烟是
  10 颗半透明球。→ **是，已排期火焰视觉项目**。
- 金属：219/284 颗 r0.55 球在默认缩放下走解析路径（带黑环）像珠子/葡萄串，晶胞线框 alpha 30 几乎看不见，
  BCC/FCC 主要靠文字读数区分；钝化膜只是表面原子变色而非连续膜面。**另发现**：图例文字
  `COLOR_LABEL = rgb(30,41,59)`（`metals/scene.rs:36`）画在深蓝背景上，对比度很低（近黑压近黑）——
  这是既有配色问题，建议单独确认。→ **候选小项目「晶体结构可读性」**。
- 声学：键盘是 7 张 `y=0` 平面矩形卡片，按下只是面板缩短（没有键帽厚度/侧面），没有黑键、没有琴身。
  → **候选小项目「3D 键盘」**。
- 细菌：细胞壁/膜是单圈平面珠子（README 写磷脂双分子层但只画了一圈），整个细菌是薄片；噬菌体/大锁是线稿。
  → **候选小项目「细菌剖面 3D 化」**。
- 其它：烧杯/瓶子/气球瓶都是线框无玻璃壁及液面盘（建议共用「玻璃器皿套件」）；三套电路的灯都是
  「三颗同心球」、导线是珠子串、变压器铁芯是 4 条线矩形 + 线弹簧线圈（候选「电路视觉润色」）；
  长三角沉积沙仍是 3000 颗小球的点阵、水流不可见（候选「三角洲表面 + 流线」）；有丝分裂染色体是
  交叉直棍（可选小改）；地心说地球是蓝球 + 3 颗绿球（可选小改）；鲸骨是细线稿（可选小改）；剪 DNA
  是纯 2D 剪纸风（保持现状即可）。
- 明确判断**不需要**单独开项目的：水的三态（分子球已受益；烧杯/火焰并入套件/火焰项目）、混合物、
  吹气球、日心说/地心说、鲸落、DNA 碱基配对、剪 DNA、立体展开图（加阴影即可）；串联/并联与交直流仅共用
  电路问题。

巡检方法说明：终端无截图权限，未重新截图；报告基于场景构建代码、几何/配色常量与渲染器实际行为
（`docs/images/*.png` 为渲染升级前的旧图）。

## 2. README 改动（行号：改前 → 改后）

| 位置 | 改前 | 改后 |
|---|---|---|
| 架构图 `sci-core` 一行 | `:617` `SimOutput/Scene3D（含 SceneImage 贴图四边形）/ScenePanel...` | `:616-618` 补「可选 shadows 接触阴影与 unlit_polygons 免光照多边形」 |
| 架构图 `sci-viz` 一行 | `:618` `深度排序球体/线段/填充多边形渲染、2D 折线图、` | `:619-620` 改为「带 CPU 光照/自适应球着色/接触阴影/背景渐变的深度排序球体/线段/填充多边形渲染（见「渲染与视觉」）、2D 折线图、」 |
| 「立体展开图」科学依据 | `:771-774` `Polygon`（填充凸多边形）…sci-viz 用 `egui::Shape::convex_polygon` | `:773-777` `Polygon`（填充平面多边形）…凸多边形用 `convex_polygon`（抗锯齿）、凹多边形走耳切三角化（`Shape::mesh`），统一深度排序并参与光照 |
| 新章节「渲染与视觉」 | （无；`## 开发与验证` 原在 `:1123`） | `:1126-1150` 新增：CPU 光照（Newell 法线/双面 Lambert/Blinn-Phong/轮廓光/退化跳过）、**教学配色按色相保持原则调整亮度**（HSV 只改 V、近灰 RGB 等比、|ΔH|≤2°）、自适应球（12/40 px、解析/网格、独立 mesh、背面前面排序、预算 300、alpha 0）、凸/凹多边形与耳切、`unlit_polygons` 免光照通道、接触阴影（16 边形 XY 椭圆、`4/(4+z)`、`SHADOW_ALPHA=90`、绘制顺序）+ 背景渐变（32 三角扇 `rgb(22,32,56)`→`rgb(8,12,24)`、小窗仍纯色）、边界与性能（线不受光、着色在绘制时计算、无头实测 0.11 s / 0.39 s） |
| 测试覆盖 | `:1133` `402 个测试覆盖：…相机投影/自动取景/初始视角预设与退化输入、` | `:1162-1166` `405 个测试覆盖：…`，并在开头加入渲染升级 5 类覆盖条目：光照数学 9 测、多边形 5 测、自适应球 8 测、背景渐变 1 测、接触阴影 4 测（含背面三角形最后画、预算退回、透明球不占预算、画家顺序等 T4 修复回归测） |

措辞核对（对照代码）：
- 原文 `Polygon` 称为「填充凸多边形」已不准确（凹形由耳切兜底），已改为「填充平面多边形」并说明凸/凹两条路径。
- 架构图不再只说「深度排序球体/线段/填充多边形渲染」，补上光照/阴影/渐变指引。
- 其余涉及几何/渲染的描述（几何模块 36 条面、`Shape::convex_polygon` 的历史叙述改为新行为）经核对与代码一致；
  未发现其它与渲染升级冲突的旧措辞。
- 主菜单相关措辞（「按学科 → 分支分类」等）**未改**：`crates/sci-app/src/home.rs` 当前仍按 branch 分组
  （mtime 15:24），与 README 一致；另有一个独立项目 `docs/superpowers/specs/2026-12-27-home-menu-subject-only-design.md`
  计划改主菜单并同步 README，留给该项目处理，避免重复/冲突。

## 3. 实测测试计数（最终验证）

命令：`cargo test --workspace`（2026-12-27 17:45:03–17:46:19 HKT，约 76 s；sci-sims 单测 73.80 s）。

| target | passed | failed |
|---|---|---|
| sci-app bin | 39 | 0 |
| sci-core lib | 17 | 0 |
| sci-sims lib | 300 | 0 |
| sci-viz lib | 49 | 0 |
| doc-tests（core/sims/viz） | 0 | 0 |
| **合计** | **405** | **0** |

与 T5 收尾的 402 相比 +3：全部来自 `sci-sims`（297→300），是并发工作的模拟方新增测试；本次 Task 6
只改了 `sci-core/lib.rs`（re-export）与 `sci-viz/scene.rs`/`theme.rs`（导入/注释/文档链接），没有增删任何测试。
同时刻实测：sci-app 39 / sci-core 17 / sci-viz 49 与 T5 一致；最终运行期间并发的 metals / acoustics / mitosis
源文件均无变更（mtime 均在最终测试前）。

## 4. 验证输出

```
$ cargo fmt --all -- --check                # 17:45:02 HKT
FMT_EXIT=0

$ cargo clippy --workspace --all-targets -- -D warnings   # 17:45:03 HKT
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.42s
CLIPPY_EXIT=0

$ cargo test --workspace                    # 17:45:03–17:46:19 HKT
test result: ok. 39 passed; 0 failed; 0 ignored ...   (sci-app)
test result: ok. 17 passed; 0 failed; 0 ignored ...   (sci-core)
test result: ok. 300 passed; 0 failed; 0 ignored ...  (sci-sims, 73.80s)
test result: ok. 49 passed; 0 failed; 0 ignored ...   (sci-viz)
Doc-tests: 0 passed (sci_core / sci_sims / sci_viz)
TEST_EXIT=0
```

（同一天 17:41:53–17:43:11 也跑过一次同样的全量 `cargo test --workspace`，同样 405 全绿，exit 0。）

## 5. 便宜跟进（T5 review）

- **L1（已做）**：`crates/sci-core/src/lib.rs:35` 的 `pub use output::{…}` 加入 `Shadow`（仍存在于
  `sci_core::output::Shadow`，向后兼容）；`crates/sci-viz/src/scene.rs:9` 改为
  `use sci_core::{Label, Rgba, Scene3D, Shadow, Vec3};`；`crates/sci-viz/src/theme.rs:16` 的文档链接同步改为
  `sci_core::Shadow`，使 rustdoc 可解析。
- **N1（已做）**：`crates/sci-viz/src/scene.rs:700-702` 注释改为准确描述倒数衰减
  「`H / (H + z)` with `H = SHADOW_FALLOFF_HEIGHT`：地面 `z=0` 为 1、`z=H` 减半、`z=2H` 为 1/3」。
- 未做 T5 review 的 L2（可选测试硬化：alpha 0 / 相机后 / 非默认 alpha / inset 顺序等），因任务明确
  「不做其他代码改动」。

## 6. 偏离 / 说明

1. **未做新截图**：终端无截图权限；`docs/images/` 留存的是渲染升级前旧图，README 未引用新图，巡检报告
   基于代码与常量。
2. **`theme.rs` 文档链接**：T5 review L1 只要求 `lib.rs` re-export 与 `scene.rs` 导入；顺手把 `theme.rs:16`
   的 `sci_core::output::Shadow` 链接改成 `sci_core::Shadow`（一行注释），属于同一 re-export 的收尾，
   不改任何行为。
3. **测试计数变动**：README 计数写 405（最终实测）；若之后并发工作再增删测试，由协调者按最终实测核对。
4. **巡检报告的「影响」评估**：为基于代码与几何常量的静态判断（未做像素级/浏览器实测），例如
   `metals` 默认相机下原子投影半径约 9–10 px（走解析路径）是按 `focal/depth` 估算，实际随窗口高度变化；
   报告已按「代码级审计」措辞标注。
5. **未改 `progress.md`**（按任务要求）。
