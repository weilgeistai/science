# 立体展开图：去掉「展开程度」滑块，改成按钮一键展开（2026-12-27）

## 意图

用户反馈：「shape_nets 的展开，不要用 scroll bar，就给我一个按钮，按一下它就展开了」。

现状（`crates/sci-sims/src/geometry/mod.rs`）：
- 参数面板有一个 `unfold` 滑块（0–1，「展开程度」）；默认 `auto = true` 自动循环折-展演示，
  另有一个「自动演示 (auto)」动作按钮切换自动/手动。
- 拖动滑块会切到手动模式并直接设定展开量。

## 设计（协调者裁定）

- **删除 `unfold` 滑块参数**（`ParamSet` 变空 = 没有 scroll bar），删除默认自动循环演示。
- **新增唯一展开按钮**（action id `unfold_toggle`，放在动作列表末尾）：
  - 初始状态：折叠（unfold = 0）。
  - 按一下：目标变为 1（完全摊平成展开图），用约 **1.5 s** 的 ease 平滑动画展开；到达后保持展开。
  - 再按一下：目标变为 0，平滑折回。
  - 切换立体（立方体/…/球体）：`unfold = 0`、动画目标 0（保持原有「切换即折叠」）。
  - 重置：同初始状态（折叠）。
- 删除原「自动演示 (auto)」按钮（「就给我一个按钮」）；动作列表 = 7 个立体 + 1 个展开/折叠按钮 = 8 个。
- 读数：「展开程度 (unfold)」保留（%），「演示模式」改为「展开状态 (state)」：
  「折叠」「展开中」「已展开」「折叠中」之一。
- 动作文案：label「展开 / 折叠 (unfold / fold)」，description「按一下把立体沿棱展开摊平，再按一下折回立体」。
- METADATA `summary`/`hint` 去掉滑块与自动演示的说法，改为「点「展开 / 折叠」按钮」；`note` 不变。
- 展开动画继续复用现有的 `unfold` 0..1 渲染逻辑与 `ease`；去掉 `auto_unfold` / `CYCLE_LEN` /
  `last_synced` / `auto` 等不再使用的代码（不留死代码）。

## 测试（钉死）

- `unfold_slider_param_is_gone`：`param_set().specs()` 为空（没有 `unfold` 参数）。
- `unfold_button_toggles_with_smooth_animation`：初始 `unfold == 0`；`trigger_action("unfold_toggle")`
  后逐步推进，1.5 s 内 monotonic 增至 1.0（中间帧 0 < unfold < 1 且非线跳变）；出 `展开图 (net)` 标签；
  再按一次后 1.5 s 内回到 0.0。动作列表含 `unfold_toggle`、不再含 `auto`；未知 id 仍 `UnknownAction`。
- `switching_solid_keeps_unfolded_button_folded`：展开后切到另一种立体，unfold 回到 0（折叠态）。
- 既有几何测（展开图几何、标签避让、球瓣等）保留并更新被删滑块/自动演示影响的断言，不删弱。

## 非目标

- 不改面片/展开几何、取景、标签、细线宽度（EDGE_WIDTH）。
- 不改其他模拟。
