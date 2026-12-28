# Task 2 报告：`sci-core` 扩展（`Shadow` + 两个可选字段）

**状态：** DONE

## 交付内容

唯一改动文件：`crates/sci-core/src/output.rs`。

### 1. 新增 `Shadow` 结构体（放在 `Scene3D` 之前）

```rust
/// A soft contact shadow cast on the ground plane.
///
/// In this project **z is the vertical axis** (the camera's up vector is
/// `(0, 0, 1)`), so the ground plane is the **XY plane**. The shadow is an
/// ellipse in that plane, hence the two horizontal radii `radius_x` and
/// `radius_y` rather than a single `radius_z`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shadow {
    pub center: Vec3,
    pub radius_x: f32,
    pub radius_y: f32,
    pub alpha: u8,
}
```

- 派生**严格按钉死值**：`Debug, Clone, Copy, PartialEq`（无 `Eq`、无 `Default`、无 `serde`）。
- 文档注释明确写出「**本项目 z 是竖直轴 → 地面在 XY 平面**」，因此是 `radius_x` / `radius_y`
  而不是 `radius_z`。

### 2. `Scene3D` 增加两个字段

```rust
    /// Soft contact shadows on the ground plane (drawn beneath the primitives).
    pub shadows: Vec<Shadow>,
    /// Polygons drawn without lighting (alpha blending only).
    pub unlit_polygons: Vec<Polygon>,
```

- `Scene3D` 已有 `#[derive(..., Default, PartialEq)]` → 两个新字段自动默认空；
  `Shadow` 有 `PartialEq`、`Polygon` 已有 `PartialEq` → `Scene3D` 的 `PartialEq` 仍成立。
- **`Polygon` 未加任何字段**（它无 `Default`，全仓 33 处构造点不受影响）。
- **`Scene3D` 的 9 处字面量构造点零改动**——全部已写 `..Scene3D::default()`，
  新字段走 default 分支，无需改任何一行。

### 3. 测试（2 个钉死测试，`output.rs` 内 `#[cfg(test)] mod tests`）

- `scene3d_default_has_no_shadows_and_no_unlit_polygons`
- `scene3d_literal_with_default_still_compiles`
  —— 用与既有构造点**完全相同**的 `Scene3D { spheres: vec![...], ..Scene3D::default() }`
  写法构造，断言两个新 vector 为空。编译期即证明既有构造点无需修改。

## RED / GREEN 证据

**RED**（先临时把两个字段从 `Scene3D` 移除，只保留测试）：

```
error[E0609]: no field `unlit_polygons` on type `output::Scene3D`
   --> crates/sci-core/src/output.rs:283:23
error[E0609]: no field `shadows` on type `output::Scene3D`
   --> crates/sci-core/src/output.rs:298:23
    = note: available fields are: `spheres`, `lines`, `polygons`, `labels`, `images`
error: could not compile `sci-core` (lib test) due to 4 previous errors
```

**GREEN**（恢复字段后）：

```
test output::tests::scene3d_default_has_no_shadows_and_no_unlit_polygons ... ok
test output::tests::scene3d_literal_with_default_still_compiles ... ok
test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

## 实测验证（全部在我改动落地后重跑）

```
cargo fmt --all -- --check                        → 干净（无 diff）
cargo clippy --workspace --all-targets -- -D warnings → 0 error
cargo test -p sci-core                             → 17 passed / 0 failed
cargo test --workspace                              → 367 passed / 0 failed
```

实测计数（`cargo test --workspace` 各 target 的 `test result` 行相加）：

| target | passed |
|---|---|
| sci-app bin | 35 |
| sci-core lib | 17 |
| sci-sims lib | 283 |
| sci-viz lib | 32 |
| doctests (3 crates) | 0 |
| **合计** | **367** |

`cargo fmt -p sci-core -- --check` 单独跑也是 exit 0 —— 我改的文件本身格式干净。

## 并发说明（不是本任务的失败）

实施期间有多个 agent 并发改同一 workspace，观察到的**非我方**问题：

1. `crates/sci-viz/src/lighting.rs`（Task 1 文件，11:18 被改）一度触发 16 个 `dead_code` clippy 错误
   —— 该文件的函数要到 Task 3/4 才被绘制路径调用。另一 agent 已在
   `crates/sci-viz/src/lib.rs` 的 `pub(crate) mod lighting;` 上加 `#[allow(dead_code)]` 并附注释解决，
   与我的改动无关。
2. `crates/sci-sims/src/acoustics/mod.rs`（另一 agent 在写）一度出现
   `wave_window_span` dead_code 与 `mod tests {` 未闭合分隔符编译错误。
   按指示等待约 60–180 s 重试后自愈，最终 `cargo clippy --workspace --all-targets -- -D warnings`
   与 `cargo test --workspace` 全绿。

**我没有碰 sci-viz、sci-sims、ledger 任何文件**，除本报告外唯一的写入是
`crates/sci-core/src/output.rs`。

## 未做 / 待办

- `shadows` / `unlit_polygons` 目前只是数据契约，**没有任何模拟声明它们**
  （符合全局约束「所有模拟源码一行不改」）；
- 消费方是 Task 3（`unlit_polygons` 走同一条绘制路径但跳过光照）与
  Task 5（`Shadow` → 地面 XY 平面椭圆投影、高度影响半径与 alpha）；
- `Shadow` 未实现 `Default`（非必需：它只出现在 `Vec<Shadow>` 里，`Vec` 的 default 是空）。
