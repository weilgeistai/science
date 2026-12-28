# ### Task 2: 声学 36 键模型、真实钢琴几何与射线拾取

## Global Constraints（本任务同样适用）

- 验证三件套每任务收尾全绿：`cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`。
- 既有声学行为不回退：歌曲时间表 15 s / 自动停止 / `song_origin` 去重 / 重置 / 确定性 / 示波器慢放行波 + 驻波 + 包络慢放 / 音频无设备静默；既有 42 个 acoustics 测试按新键模型改写期望但不得删弱。
- 键盘：MIDI 48（C3）–83（B5）共 36 键 = 21 白键 + 15 黑键；八度 3 个；黑键可弹；频率用既有 `note_frequency(midi)`（A4=440）。
- 交互：主画布主键（左键，无 Shift）按下命中琴键 → 发声并下沉高亮；按住移动到别的键 → 旧键松开、新键按下；松开 → 停声回弹；一次最多一个手动键。侧栏动作只剩 `play_song`（动态标签 播放歌曲/停止播放），无 `key_*`、无 `release_all`、无 `auto`。
- 和弦读数：由全部正在响的音（手动 + 歌曲）的音级集合（mod 12 去重）识别六个三和弦 C(0,4,7) / Dm(2,5,9) / Em(4,7,11) / F(5,9,0) / G(7,11,2) / Am(9,0,4)；集合恰好相等才显示名字，其余「未识别」/「—」。
- 指针契约对其它模拟默认空实现，不改变原有拖拽/旋转/缩放行为。

---

### Task 2: 声学 36 键模型、真实钢琴几何与射线拾取

**Files:** Modify `crates/sci-sims/src/acoustics/mod.rs`（及必要时 `crates/sci-sims/src/lib.rs` 无改动）

**键盘常量：**
- `const FIRST_MIDI: u8 = 48; const LAST_MIDI: u8 = 83; const KEY_COUNT: usize = 36;`
- 键音级 `midi % 12`：白键音级 {0,2,4,5,7,9,11}（C D E F G A B），黑键 {1,3,6,8,10}（C♯ D♯ F♯ G♯ A♯）。
- 白键索引 0..21 从左到右（C3 起每个八度 7 个白键）；黑键位于除 E–F（4→5）、B–C（11→0）之外的相邻白键交界处（每组 2-3 排列）。
- 名称：白/黑键 `C3`…`B5`/`C♯3`…`A♯5`；频率 `note_frequency(midi)`。
- 几何（水平钢琴，底面 z=0，键沿 +y 纵深）：`WHITE_W = 5.6`、`WHITE_GAP = 0.15`、`WHITE_LEN = 30.0`、`WHITE_TOP = 1.2`；`BLACK_W = 3.4`、`BLACK_LEN = 18.0`（靠后 y 从 12.0 到 30.0）、`BLACK_TOP = 2.6`；总宽 21·5.75−0.15=120.6、居中 x_left=−60.3。每键定义一个 AABB（`KeyBox { key, x0, x1, y0, y1, z0, z1 }`，白键含整块 [0,WHITE_LEN]×[0,PRESS_DIP? no]，黑键 [12,30]×[0,BLACK_TOP]），常量表或函数 `key_boxes()`。
- 场景：白键画顶面（z=WHITE_TOP）与前侧面/两侧细面（可用简化多边形块，颜色 `COLOR_KEY_WHITE` 或按下/点亮时 `COLOR_KEY_ACTIVE`）；黑键画顶面（z=BLACK_TOP）与前侧面（颜色近黑 `COLOR_KEY_BLACK = rgb(30,30,34)`，点亮时 `COLOR_KEY_ACTIVE`）；按下的键：白键顶面 z 下沉 `PRESS_DIP`（黑键同理），松开用现有弹簧曲线回弹。描边细线颜色 `COLOR_KEY_EDGE`，宽度 0.08–0.12（别用旧 0.35）。标签：每个 C 键标 `C3`/`C4`/`C5`（size ~11，放在键前端 y≈2、z 略高于键面），可选每个白键标音名字母（size 8，白键前部）；按下/点亮文字用 `COLOR_KEY_TEXT_LIT`。
- `initial_view`：`yaw 0.0`、`pitch ≈ 0.85`（俯视键盘）、`distance` 按键盘宽度与视口比例自动算（例如 210–240，保证 120.6 宽全入画且四周留白）、`target = (0, 15, 0)`；测试同步改。
- 状态：`held_key: Option<usize>`（手动按下的一个键）、`released_at: Option<(usize, f64)>`（回弹动画用，或每键 `key_released_at: [Option<f64>; 36]`）、`tone_log` 的 `key` 字段范围 0..36；按下：若已有别的键先松开旧键；记录 `ToneRole::Key` 记录（频率 `note_frequency(midi)`、gain `KEY_GAIN`）。
- `scene_pointer(phase, origin, dir)`：`Press` → 射线与 `key_boxes()` 最近正 t 相交的键 → 按下该键；`Drag` → 若仍按住且命中键变化，松旧按新；命中无键不改变（或松开？规则：Drag 离开键盘 → 松开手动键）；`Release` → 松开手动键。`reset` 清空。
- `trigger_action`：只处理 `play_song`（切换播放/停止，沿用 `song_origin`/sync_song 逻辑）；其它 id 返回 `UnknownAction`。`actions()` 只含 `play_song` 一个。`active_actions` 可空。
- 歌曲：`MELODY_EVENTS`（MIDI 67–77）与和弦事件（例如 C3–C4 区 MIDI 48..60）直接映射 `key = (midi − FIRST_MIDI)` 高亮；`lit_keys() -> [bool; 36]`；示波器/驻波/读数逻辑沿用按频率从 active tones 计算；不再有「同名琴键」映射。
- 和弦：`chord_name()` 取 `active_tones()` 的 `midi`（ToneRecord 需带 midi：midi = 69 + 12*log2(f/440) 或用记录里新加的 `midi: u8` 字段）音级集合；恰好等于六集合之一返回对应名字，否则「未识别」/「—」（保持既有读数文案风格；单音也显示未识别或「—」）。手动按住单键时显示未识别。
- 读数：正在响的音（用新键名，按频率升序，最多显示合理数量，如前 6 个 + …）、频率、波长 λ=340/f、和弦、播放歌曲进度 —— 保持原有 5 个读数标签与格式（"正在响的音 (notes)" 等按现状）。
- METADATA：summary/hint/note 更新（3 八度、黑键、直接点主画布琴键按住响松开停、播放歌曲按钮）；note 末尾教学句保留。

**测试（钉死，名称）：**
- `keyboard_has_three_octaves_white_and_black`：36 键 = 21 白 + 15 黑；黑键位置符合 2-3 分组（例如每八度黑键白键索引对 {0,1},{1,2},{3,4},{4,5},{5,6} 且没有 2–3、6–0 处黑键）；`note_frequency(48)≈130.81`、`note_frequency(83)≈987.77`、`note_frequency(69)=440`。
- `pointer_ray_presses_and_releases_keys`：用 `scene_pointer(Press, camera_ray_at_key_center, dir)` 命中某白键（如 C4）→ `sound()` 含 261.63 Hz、读数「正在响的音」含 C4、键高亮；`Release` → 之后无声、读数清空；命中黑键（如 C♯4）→ 277.18 Hz 且命名 C♯4；按白键后 Drag 到相邻键（把射线从 C4 移到 E4）→ C4 停、E4 响；Drag 到键盘外 → 松开；Press 空白处 → 无声。
- `black_key_wins_over_white_overlap`：取黑键与白键投影重叠处的射线（命中黑键盒体的点）→ 命中黑键而不是白键。
- `keyboard_layout_fits_default_view_and_labels`：默认 `initial_view` 下所有 36 键角点 `project` 都在视口内且标签 C3/C4/C5 存在；几何面全平面凸多边形/三角；像素/尺寸合理。
- `chord_readout_matches_six_triads_by_pitch_class`：通过直接注入/构造 active tones（或测试辅助）验证：{C,E,G} 任意八度→C；{D,F,A}→Dm；{E,G,B}→Em；{F,A,C}→F；{G,B,D}→G；{A,C,E}→Am；{C,E,G,B}→未识别；{C,E,G♯}→未识别；单音→未识别。
- 既有 42 个 acoustics 测试逐条按新模型更新：键动作测试改为 `scene_pointer`/直接构造射线；歌曲高亮按实际八度；键顶 z/弹簧测试改为新几何/新键索引；`song_started_after_t0_stays_clean`、determinism、T7 相关按新读数；不得删弱。

---
