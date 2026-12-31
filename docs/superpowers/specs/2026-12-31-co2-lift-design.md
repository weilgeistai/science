# CO₂ 气球提篮（co2_lift）设计文档

日期：2026-12-31
状态：待实施（用户 2026-12-31 要求：「柠檬酸+苏打水粉倒在一起，然后上面做个气球，相当于生成的二氧化碳推气球把整个篮子提起来了，这里要考虑到那个瓶子/篮子要把副产物漏出去，不然太重了」）
规模：项目级（新增一个模拟 `co2_lift`，新模块 `crates/sci-sims/src/lift/`；catalog/home.rs/headless/README）

## 意图

把「柠檬酸 + 小苏打」产气反应装进吊在气球下面的小篮子里的小瓶子：反应生成的 CO₂ 沿着管子进入上方气球，
气球鼓大产生的**浮力**逐渐增大；同时反应生成的副产物（水 + 柠檬酸钠溶液）从篮子/瓶底的**漏孔漏出去**，
篮子变轻。当浮力 > 总重时整个气球篮升空（教学建模）。
关键对比：
- **漏孔打开（默认）**：副产物漏出 → 总重随反应下降 → 2 勺及以上能升起来；
- **漏孔堵住**：副产物留在篮子里 → 总重不变（最大浮力也不够）→ 永远升不起来（太重整不动）；
- **1 勺**：气太少，即使漏孔打开也升不起来（限制试剂）。
归入 **化学 · 化学反应 (Chemical Reactions)**（与 co2_balloon、co2_cart 同分支第三张卡）。

## 目标

### 物理/化学模型（教学简化，钉死）

- 反应引擎沿用气球版：`REACTION_INTERVAL = 0.08 s` 生成 1 个 CO₂；柠檬酸固定 66 个分子（198 个酸性 H⁺），
  1 勺小苏打 = 66 个 NaHCO₃，滑块 1–5 勺默认 2；最多 198 个 CO₂（`CO2_CAP=198`）。
- 每个 CO₂ 从瓶子出发，沿管子飞进气球：`FLIGHT_SECS = 0.6`；到达后 `co2_in_balloon += 1`、气球半径变大。
- **质量/浮力（单位任意，教学示意）**：
  * `DRY_MASS = 15.0`（篮子 + 空瓶 + 气球皮），`LOAD_MASS = 45.0`（装填反应物总质量，固定）
    → 初始总重 `WEIGHT_INITIAL = 60.0`；
  * 每生成 1 个 CO₂ 产生 `BYPRODUCT_MASS = 0.25` 的副产物：漏孔打开时立刻漏出（`leaked += 0.25`）；
    漏孔堵住时留在篮内（`retained += 0.25`）；之后若重新打开漏孔，`retained` 以 `DRAIN_RATE = 6.0 /s` 漏完；
  * 当前总重 `weight() = DRY_MASS + LOAD_MASS - leaked`；
  * 当前浮力 `buoyancy() = BUOYANCY_PER_CO2 * co2_in_balloon`（`BUOYANCY_PER_CO2 = 0.30`）；
  * 升空条件 `buoyancy > weight`（严格大于）：满足时 `height += (buoyancy - weight) * RISE_GAIN * dt`
    （`RISE_GAIN = 0.25`，clamp 到 `CEILING_HEIGHT = 8.0`）；不满足时高度保持在原地（不会掉回）。
  * 数值结果（可验证）：1 勺最多 66 CO₂ → 浮力 19.8 < 最小总重 43.5 → 永不升空；
    2 勺开着漏孔：第 110 个 CO₂ 到达后（~9.5 s）浮力 > 总重 → 升空；堵住漏孔：最大浮力 39.6 < 60 → 永不升空；
    3 勺及以上：开着漏孔同样在约第 110 个 CO₂ 到达时升空（酸限制最多 198 个 CO₂ → 浮力最大 59.4 < 60，堵住也永不升空）。
- 阶段（读数显示，派生）：
  * 未倒酸：「待加料 (waiting)」
  * 倒酸后且还在反应或还有 CO₂ 在飞：「反应推进中 (reacting)」
  * `height >= CEILING_HEIGHT`：「飞到顶了 (ceiling)」
  * `height > 0`：「升起来了 (lifting)」
  * 反应结束（不能再反应且无飞行中 CO₂）且 `height == 0`：「太重升不起来 (too heavy)」
  优先级：ceiling > lifting > reacting（若 height>0 且仍在反应，显示 lifting）/ too heavy > waiting。
- 读数（5 条，label 钉死）：
  1. `"阶段 (stage)"`（hint 期间显示 hint）
  2. `"气球里的 CO₂ (CO₂ in balloon)"` → `format!("{} / {} 个", co2_in_balloon, CO2_CAP)`
  3. `"浮力 (buoyancy)"` → `format!("{:.1} 单位", buoyancy)`
  4. `"总重 (weight)"` → `format!("{:.1} 单位", weight)`
  5. `"高度 (height)"` → `format!("{:.1} m", height)`
- 图表（钉死）：title `"浮力与总重随时间变化"`；x_label `"时间 (s)"`；y_label `"浮力 / 总重 (单位)"`；
  2 条系列：`"浮力 (buoyancy)"` 色 `rgb(56,189,248)`、`"总重 (weight)"` 色 `rgb(239,68,68)`；
  points `[time, buoyancy]` / `[time, weight]`；每 0.1 s 采样（上限 600 点）；`y_range: Some((0.0, 120.0))`；无参考线。
- 参数：`PARAM_SODA = "soda_amount"`「小苏打量 (baking soda)」1–5 勺默认 2、步长 1、单位「勺」。
- 动作（4 个）：
  1. `add_soda`「加小苏打 (add baking soda)」：仅当还没加料且未倒酸时把（scoops × 66）个小苏打分子放进瓶子；否则 hint「瓶里已经加过小苏打了 (already added)」。
  2. `pour_acid`「倒入柠檬酸溶液 (pour citric acid)」：没加小苏打 → hint「先加小苏打 (add baking soda first)」；已倒过 → hint「柠檬酸溶液已经倒过了 (already poured)」；否则倒入 66 个柠檬酸分子开始反应。
  3. `toggle_plug`：toggle 漏孔开关（默认打开）。打开时 label「堵住漏孔 (plug holes)」；堵住时 label「打开漏孔 (open holes)」；description 说明副产物留在篮里会变重。
  4. `restart`「重新开始 (restart)」：清空一切回到初始等待状态（副产物、气体、高度、高度速度、曲线、插头恢复打开、hint 清除）。
- 初始视角：`CameraPreset { yaw: 0.0, pitch: 0.30, distance: 52.0, target: Vec3::new(0.0, 0.0, 10.0) }`。

### 主场景（xz 平面）

- 地面线 z=0，x∈[-16,16]；`CEILING_HEIGHT = 8.0`（篮子底离地最高 8 m）；气球最大半径 4.6，气球中心在篮子底上方约 9.5 → 最高约 8 + 9.5 + 4.6 = 22.1，初始视角 distance 52 target z 10 可框住。
- 篮子：位于 `(0, height)` 底部着地（height=0 时篮底 z=0）：梯形/圆角矩形篮身 w 5.6、h 2.2，柳条棕 `rgb(180,138,90)`，画 3 条横织纹线；篮底下方画漏孔小口（深色短线）；标签「篮子 (basket)」。
- 瓶子：篮子里央一个小透明瓶（宽 2.0、高 2.2），有白色小苏打粉末（倒酸前/后底部白色小椭圆）和柠檬酸液柱（倒酸后半透明浅黄）；反应中瓶里冒出小气泡（浅蓝半透明小圆，确定性 time 动画）。
- 管道：瓶子顶到气球底部一条细管/线（灰白），CO₂ 小分子（`push_co2` 缩小或浅蓝小球）沿管从瓶飞入气球（`FLIGHT_SECS=0.6` 飞行，到达后进入气球）。
- 气球：位于篮子正上方；中心 `z = height + BASKET_H + BALLOON_OFFSET`（如 height + 2.2 + 7.0 = height+9.2），半径 `BALLOON_MIN_R (1.2) + BALLOON_GAIN_R (3.4) * sqrt(co2_in_balloon / CO2_CAP)`；半透明粉红/红色球（如 `rgba(252,165,165,200)`），带标签「气球 (balloon)」；吊绳：篮子两侧顶角到气球底/颈的两条灰线（随 height 整体上移）；球内可画少量小 CO₂ 标记（`min(co2_in_balloon/6, 24)` 个浅色小球）。
- 副产物漏出：当漏孔打开且有副产物正在漏（`leak_active`：本步有反应漏出或 retained>0 正在 drain）时，篮子/瓶底下方画 4–6 颗浅蓝水滴（小球 `rgba(125,211,252,200)` radius 0.18）向下掉落（按 time 确定相位，从篮底到地面/下方 3 格）；漏孔堵住时不画水滴，画漏孔处一个小红叉/塞子（小圆点）表示堵住。标签：漏时「副产物漏出 (byproducts leak)」，堵时「漏孔堵住 (plugged)」。
- 升空时篮子上方/旁加标签「升起来了！(lift off!)」（height>0）；太重时（too heavy）标签「太重整不动 (too heavy)」可选。
- 所有顶点有限；标签 `&'static str`。

### 特写小窗（提篮原理）

- `inset::build_inset(buoyancy: f64, weight: f64, plug_closed: bool, leaking: bool) -> InsetScene`：
  * title `"提篮原理 (how the lift works)"`；
  * caption 动态：plug_closed → `"漏孔堵住了：副产物留在篮里，篮子太重升不起来"`；
    buoyancy > weight → `"浮力大于总重：副产物漏出去变轻，篮子升起来了！"`；
    否则 → `"副产物从漏孔漏出去，篮子变轻，浮力慢慢变大"`。
  * 画面（透明锚点 x±4 z±3）：上方圆形气球（半径 1.0，粉红）；下方小篮子（矩形 + 提手线）；
    气球处向上青色箭头（长度 `0.8 + buoyancy / 20.0` 截断到 2.6，色 `rgb(56,189,248)`）+ 标签「浮力 (buoyancy)」；
    篮子处向下红色箭头（长度 `0.8 + weight / 20.0` 截断到 2.6，色 `rgb(239,68,68)`）+ 标签「总重 (weight)」；
    plug_closed → 篮子下方画红色小叉 + 标签「堵住了 (plugged)」；否则画 3 颗向下水滴 + 标签「副产物漏出 (leak)」；
    `buoyancy > weight` 时加标签「升起来！(lift off)」。
  * 纯参数函数，确定性；顶点有限。

## 非目标

- 不做真实气体密度/摩尔质量（CO₂ 实际比空气重——教学简化为「气体撑大气球产生浮力」的示意模型）；不模拟浮力随高度/气压变化；
- 不模拟真实动量/热力学、气球爆破、风；不改 co2_balloon/co2_cart 或其他模拟；不新增依赖；不改 sci-core。

## 约束（平台隐藏耦合点）

1. `crates/sci-sims/src/lib.rs`：`pub mod lift;`（字母序 geometry 之后 metals 之前？`l` 在 `g` 之后 `m` 之前）；
   catalog 在 `cart::descriptor(),` 之后插 `lift::descriptor(),`（化学组：react（co2_balloon）、metal_rust、co2_cart、co2_lift）。
2. `crates/sci-app/src/home.rs` 化学分组测试：`chemistry` 仍 2 组：
   `[0] ""` = `["mixtures","metal_rust"]`；`[1] "化学反应 (Chemical Reactions)"` = `["co2_balloon","co2_cart","co2_lift"]`。
3. `sci-app/src/simulation.rs` 追加 `co2_lift_screen_renders_headlessly_through_lift_off`。
4. README：总数 → 二十三、列表 +1、新运行小节、架构树、科学依据（浮力/副产物排出对总重的影响/教学简化 CO₂ 密度示意）、覆盖清单、测试计数实测。
5. 全程验证三件套全绿。

## 成败标准

- 默认 2 勺：加小苏打→倒酸：CO₂ 进气球、气球变大；漏孔打开时水滴漏出、总重下降；浮力超过总重后篮子升空直至顶；
- 堵住漏孔：总重不变、浮力最大也不够，高度保持 0、阶段「太重升不起来」；
- 1 勺即使开着漏孔也升不起来；
- 小窗里浮力/总重箭头长度随状态变化并显示对应说明；全部测试绿。

## 2026-12-31 用户反馈追加（已实现）

1. **篮子透明**：篮子本体换成半透明柳条棕 `rgba(180,138,90,85)`，透过篮子能看清瓶里的分子。
2. **瓶内画分子结构**：瓶子加宽到宽 3.1、高 2.4；瓶内用整体缩放的球棍分子模型画出小苏打 NaHCO₃（左侧 6 个）与
   柠檬酸 C₆H₈O₇（右侧 6 个，酸性 H 随反应逐个消失），CO₂ 以 O=C=O 球棍分子沿管飞进气球（`lift/molecules.rs`）。
3. **小窗口改成小苏打 + 柠檬酸分子特写**：特写小窗改用与吹气球相同的分子反应循环（加小苏打前显示 NaHCO₃；
   倒酸后 H⁺ 转移 → CO₂ 循环，7.2 s 一轮、每 2.4 s 一次），取代原「提篮原理」箭头小窗。
