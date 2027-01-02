# 视觉打磨：接触阴影 + 玻璃器皿半透明壁设计文档

日期：2027-01-02
状态：实施中（用户 2027-01-02 要求做视觉巡检遗留的 G1 接触阴影 + G3 玻璃器皿半透明壁）

来源：`docs/superpowers/visual-audit-2026-12-27.md` 的 G1（全站 0 个模拟声明 `Scene3D.shadows`）与 G3（烧杯/瓶子是线框笼子）。

## 目标 A：接触阴影（G1）

`sci-viz` 已实现 `Shadow`（地面 XY 平面软椭圆，`center.z` 为离地高度，按 `H/(H+z)` 缩小淡出；`SHADOW_ALPHA = 90`）。本项在**落地物体**所在模拟的 `output()` 里声明 `scene.shadows`：

| 模拟 | 阴影 |
|---|---|
| fire_drill | 木板底部 1 块：center (0,0,0)，radius (BOARD_HALF_X×1.05, BOARD_HALF_Y×1.05)，alpha 90 |
| water | 烧杯底部 1 块：center (0,0,0)，radius 27×1.02 圆形，alpha 90（随烧杯倾斜仍在地面，不随 transform 旋转） |
| mixtures | 左右两个瓶子各 1 块：center (±20.25,0,0)，radius BOTTLE_RADIUS×1.02 圆形，alpha 90 |
| co2_balloon | 瓶子底部 1 块：center (0,0,0)，radius BOTTLE_HALF_W×1.02，alpha 90 |
| metal_rust | 金属块 1 块：center (0,0,0)，radius (hx×1.05, hy×1.05)（按当前材料晶格尺寸），alpha 90 |
| co2_cart | 小车 1 块（小车始终居中 x=0）：center (0,0,0)，radius (CART_FRAME_HALF_WIDTH+0.4, 1.9)，alpha 90 |
| co2_lift | 篮子 1 块：center (0,0,height)，radius (BASKET_BOTTOM_HALF_WIDTH+0.5, 1.4)，alpha 90（升空时由渲染器自动淡出） |
| car_drivetrain | 四个轮胎接地各 1 块：center (±3.4, ±2.6, 0)，radius (0.8, 0.55)，alpha 90 |
| shape_nets | 当前立体/展开图 1 块：由输出多边形 XY 包围盒计算（center 为包围盒中心，radius 为半宽×1.05，下限 0.4），alpha 90 |
| sound_waves | 钢琴键盘 1 块：center (0, WHITE_LEN/2, 0)，radius (KEYBOARD_WIDTH/2+1.2, WHITE_LEN/2+1.2)，alpha 70 |
| static_electricity | 玻璃棒/橡胶棒 1 块（center z=ROD_CZ）+ 丝绸/毛皮 1 块（center z=CLOTH_REST_Z）+ 6 片纸屑各 1 块（center=(cx,0,cz)，随纸屑被吸起上升，渲染器自动淡出），alpha 90 |
| periscope | 砖墙底部 1 块：center (3.25,0,0)，radius (1.35, 1.8)，alpha 90 |

不适用（无 z=0 地面 / 悬空 / 平面图）：combustion_engine、water_filter（地面在 z=-10.5，渲染器只画 z=0 平面）、wind_tunnel、tone_vs_noise、hydrogen_atom、solar_models、yangtze_delta、生物平面/剖面图、shape 以外的 2D 图。新增的 4 个模拟（lever_pulley / magnet_field / heart_circulation / plane_mirror）在各自规格里同样声明落地物体阴影。

## 目标 B：玻璃器皿半透明壁（G3）

新增 `crates/sci-sims/src/glass.rs`（crate 私有 `mod glass`，只依赖 `sci-core`）：

- `GlassCylinder { center_x, center_y, radius, z_bottom, z_top, sides }`
- `push_glass_wall(scene, transform, &cylinder, color)`：`sides` 片竖直四边形写到 `scene.unlit_polygons`（免光照，仅 alpha 混合）；`transform: &impl Fn(Vec3)->Vec3` 让倾斜的烧杯玻璃跟随旋转。
- `push_glass_bottom(scene, transform, &cylinder, segments, color)`：底面圆盘（unlit 多边形）。
- `GlassFrustum { … }` + `push_glass_frustum`：瓶肩斜锥台侧壁。
- 非有限/退化参数（半径 ≤0、NaN、sides<3、z_top≤z_bottom）不生成任何图元。

接入：
- **水的三态**：烧杯壁 24 片（`rgb(148,197,255)` alpha 24）+ 底面 32 边形（alpha 40），经 `transform` 随烧杯倾斜；保留原线框环与竖线（描边）。
- **油水不溶与盐的溶解**：两个瓶子各 20 片壁（alpha 24）+ 底面 24 边形（alpha 40）；保留原线框。
- **小苏打与柠檬酸吹气球**：瓶身 16 片壁（`rgb(148,197,231)` alpha 22）+ 瓶肩锥台 16 片（alpha 16）+ 底面 20 边形（alpha 38）；保留原线框与已有液体柱。
- **气泡动力小车**：横躺瓶补两片免光照半透明玻璃轮廓——胶囊瓶身多边形（alpha 22）+ 瓶口矩形（alpha 18），在既有轮廓线后面。

## 约束

- 不改 `sci-core` / `sci-viz` 契约；不改既有线框（测试依赖现有线条数量）；所有改动三件套全绿（fmt / clippy -D warnings / cargo test --workspace）。
- 每个接入的模拟补一条模块测试断言新图元（unlit 玻璃片数量、阴影位置/半径/alpha；lift 升空后阴影 center.z 跟随高度；纸屑阴影随吸起上升）。

## 成败标准

- 落地物体在画面上有柔和接触阴影（不再「飘」）；玻璃烧杯/瓶子有半透明玻璃壁与底面（不再只是铁丝网）；全部测试绿。
