# Task 1 报告：lighting.rs 光照数学（协调者代记）

**状态：** DONE（代码与测试已落地；实现者在写自己的报告前被账号 Token Plan 上限掐断，
本报告由协调者根据盘上代码与实测补记。）

## 交付内容

`crates/sci-viz/src/lighting.rs`（新，11.5 KB）+ `crates/sci-viz/src/lib.rs` 注册模块：

- `pub(crate) const LIGHT_DIR`（世界空间主光，左上前方，已归一化）、`AMBIENT 0.35`、
  `DIFFUSE 0.85`、`SPECULAR 0.35`、`SHININESS 24.0`、`RIM 0.25`、`RIM_POWER 2.0`；
- `face_normal(corners: &[Vec3]) -> Option<Vec3>`——Newell 法线，退化（法线长度 < 1e-6）返回 `None`；
- `adjust_value(base: Rgba, factor: f32) -> Rgba`——走 `egui::Hsva` 只改 V（近灰 S<0.2 走 RGB 等比缩放）；
- `shade(base: Rgba, normal: Vec3, view: Vec3) -> Rgba`——环境补光 + 双面 Lambert（`abs(n·l)`）
  + Blinn-Phong 高光（法线翻向相机）+ 轮廓光，且所有提亮步骤保色相。

## 测试（9 个钉死测试，全部落地并通过）

`face_normal_is_independent_of_winding` · `face_normal_of_degenerate_polygon_is_none` ·
`face_normal_of_non_planar_quad_is_finite_and_normalized` · `shading_preserves_hue_for_saturated_colors` ·
`shading_preserves_rgb_for_near_gray` · `specular_is_hue_preserving_and_brightens` ·
`backface_is_not_black` · `flipped_winding_gives_same_diffuse` ·
`adjust_value_never_changes_hue_or_saturation_direction`

## 协调者实测

```
cargo fmt --all -- --check          → 干净
cargo clippy --workspace --all-targets -- -D warnings → 0 warning
cargo test -p sci-viz               → 32 passed（原 23 + 本任务 9）
cargo test --workspace              → 358 passed / 0 failed
```

## 未做 / 待办

- 本任务只交付纯函数光照数学，**未改 `scene.rs`**（绘制接入是 Task 3–5）；
- `unlit_polygons` 与 `shadows` 字段属 Task 2；
- 实现者原定的 RED 证据未留存（进程被限流中断），协调者以「9 个钉死测试存在且全绿 +
  变异敏感断言由复审承担」替代；**Task 2 起每个任务须留存 RED/GREEN 输出**。
