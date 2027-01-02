//! Heart and blood circulation: a schematic double-pump with two loops.
//!
//! A closed loop of thick vessels connects the four heart chambers, the lungs
//! and the body tissues. Red/blue blood particles flow along the loop: they
//! turn blue → red inside the lungs (pulmonary gas exchange) and red → blue
//! inside the body tissues (systemic gas exchange). The heart beats with a
//! systolic/diastolic cycle: the ventricles contract while the AV valves close
//! and the semilunar valves open, then relax while the AV valves open and the
//! semilunar valves close.
//!
//! The model (loop polyline, oxygen state, blood particles, beat phase,
//! valves, modes, actions, params, readouts) lives here; the main 3D schematic
//! is in `scene.rs` and the heart close-up inset in `inset.rs`.

mod inset;
mod scene;

use crate::SimDescriptor;
use sci_core::{
    ActionSpec, CameraPreset, ParamSet, ParamSpec, Readout, Rgba, Scene3D, SimError, SimMetadata,
    SimOutput, Simulation, Subject, Vec3,
};

pub(crate) const METADATA: SimMetadata = SimMetadata {
    id: "heart_circulation",
    title: "心脏与血液循环 (Heart and Blood Circulation)",
    subject: Subject::Biology,
    branch: "人体 (Human Body)",
    tags: &[
        "心脏 (heart)",
        "血液循环 (blood circulation)",
        "肺循环 (pulmonary circulation)",
        "体循环 (systemic circulation)",
    ],
    summary: "跟着血细胞走一圈：心脏的四个腔室（右心房、右心室、左心房、左心室）像一台双泵，把缺氧的血（蓝）送到肺里排出 CO₂、吸收 O₂ 变成富氧的血（红），再送到全身组织供给 O₂、带走 CO₂ 变回蓝，沿闭合回路不停流动。可以切换完整循环 / 肺循环 / 体循环高亮对应路径，拖动心率滑块改变心跳快慢与血流速度，还能暂停心跳仔细看瓣膜开闭。",
    hint: "主画面是人体血液循环示意图：心脏在左侧（记住心脏的左右与你的左右相反：画面左边是右心，画面右边是左心），右上是肺，左下是全身组织。红/蓝小球是血细胞，沿「右心房→右心室→肺动脉→肺→肺静脉→左心房→左心室→主动脉→全身组织→上下腔静脉→右心房」的回路流动；颜色在肺里由蓝变红（气体交换：吸收 O₂、排出 CO₂），在全身组织里由红变蓝（供给 O₂）。点「完整循环 / 肺循环 / 体循环」按钮：对应路径会加粗提亮、其余变暗；右上角小窗把心脏放大，显示四个腔室、瓣膜开合和血流方向箭头。拖动「心率」滑块（40–140 次/分）改变心跳和血流速度；点「暂停心跳 / 恢复心跳」冻结或继续收缩舒张和血流。",
    note: "小知识：心脏是血液循环的动力泵，内部被间隔分成四个腔室 (chambers)：右心房 (right atrium)、右心室 (right ventricle)、左心房 (left atrium)、左心室 (left ventricle)。注意：心脏的左右与观看者的左右相反——图画左边是心脏的右边（右心房、右心室，里面是缺氧的静脉血，蓝色），图画右边是心脏的左边（左心房、左心室，里面是富氧的动脉血，红色）。血液循环分两条路线，在心脏处首尾相接形成闭合回路：肺循环 (pulmonary circulation)——右心室把缺氧血泵入肺动脉 (pulmonary artery) 送到肺 (lungs)，在肺泡处排出 CO₂、吸收 O₂，静脉血变成动脉血（蓝 → 红），再经肺静脉 (pulmonary vein) 回到左心房；体循环 (systemic circulation)——左心室把富氧血泵入主动脉 (aorta) 送到全身组织 (body tissues)，供给 O₂ 并带走 CO₂，动脉血变成静脉血（红 → 蓝），再经上下腔静脉 (vena cava) 回到右心房。瓣膜 (valves) 保证血液单向流动：心房与心室之间的房室瓣（右侧三尖瓣 tricuspid valve、左侧二尖瓣 mitral valve）在心室舒张期 (diastole) 打开、收缩期 (systole) 关闭；心室与动脉之间的动脉瓣（肺动脉瓣、主动脉瓣）在收缩期打开、舒张期关闭，防止血液倒流。心房和心室交替收缩：收缩期心室收缩把血液泵出，舒张期心室舒张、血液回流充盈。心率 (heart rate) 是每分钟心跳次数，安静时成人约 60–100 次/分，运动时加快。教学简化：这是平面示意图，心脏的位置/大小、腔室形状和血管走线都做了简化（真实心脏更偏左胸腔、血管更复杂）；血细胞粒子数量减少为 48 颗来代表血液流动；心跳和血流速度经过压缩以便观察；不模拟血压、心电传导、气体分压、血红蛋白、毛细血管网和冠脉循环等细节。",
    canvas_hint: "Shift/右键拖拽旋转视角 · 滚轮缩放 · 双击复位",
};

/// Catalog entry for the heart circulation simulation.
pub fn descriptor() -> SimDescriptor {
    SimDescriptor {
        metadata: METADATA,
        factory: || Box::new(HeartCirculationSim::new()),
    }
}

// ---- 动作 ----

const ACTION_CYCLE_ALL: &str = "cycle_all";
const ACTION_PULMONARY: &str = "pulmonary";
const ACTION_SYSTEMIC: &str = "systemic";
const ACTION_BEAT: &str = "beat";

const ACTION_CYCLE_ALL_SPEC: ActionSpec = ActionSpec {
    id: ACTION_CYCLE_ALL,
    label: "完整循环 (all)",
    description: "显示完整的血液循环：所有血管和血细胞都高亮，肺循环与体循环首尾相接",
};

const ACTION_PULMONARY_SPEC: ActionSpec = ActionSpec {
    id: ACTION_PULMONARY,
    label: "肺循环 (pulmonary)",
    description: "高亮肺循环路径：右心室 → 肺动脉 → 肺 → 肺静脉 → 左心房，其余路径变暗",
};

const ACTION_SYSTEMIC_SPEC: ActionSpec = ActionSpec {
    id: ACTION_SYSTEMIC,
    label: "体循环 (systemic)",
    description: "高亮体循环路径：左心室 → 主动脉 → 全身组织 → 上下腔静脉 → 右心房，其余路径变暗",
};

const ACTION_BEAT_PAUSE: ActionSpec = ActionSpec {
    id: ACTION_BEAT,
    label: "暂停心跳 (pause beat)",
    description: "暂停心跳与血流：冻结收缩期/舒张期和血细胞流动，再点一次继续",
};

const ACTION_BEAT_RESUME: ActionSpec = ActionSpec {
    id: ACTION_BEAT,
    label: "恢复心跳 (resume beat)",
    description: "恢复心跳与血流动画",
};

const ACTIONS_PLAYING: [ActionSpec; 4] = [
    ACTION_CYCLE_ALL_SPEC,
    ACTION_PULMONARY_SPEC,
    ACTION_SYSTEMIC_SPEC,
    ACTION_BEAT_PAUSE,
];

const ACTIONS_PAUSED: [ActionSpec; 4] = [
    ACTION_CYCLE_ALL_SPEC,
    ACTION_PULMONARY_SPEC,
    ACTION_SYSTEMIC_SPEC,
    ACTION_BEAT_RESUME,
];

// ---- 参数 ----

const PARAM_HEART_RATE: &str = "heart_rate";
pub(crate) const HEART_RATE_MIN: f64 = 40.0;
pub(crate) const HEART_RATE_MAX: f64 = 140.0;
pub(crate) const HEART_RATE_DEFAULT: f64 = 75.0;

// ---- 读数标签与固定文案 ----

pub(crate) const READOUT_CHAMBERS: &str = "心脏四腔 (chambers)";
pub(crate) const READOUT_PULMONARY: &str = "肺循环 (pulmonary)";
pub(crate) const READOUT_SYSTEMIC: &str = "体循环 (systemic)";
pub(crate) const READOUT_VALVES: &str = "瓣膜 (valves)";
pub(crate) const READOUT_CURRENT: &str = "当前路径 (current)";

pub(crate) const CHAMBERS_VALUE: &str =
    "右心房 → 右心室 → 肺；左心房 → 左心室 → 全身（心脏左右与观看者相反）";
pub(crate) const PULMONARY_VALUE: &str =
    "右心室 → 肺动脉 → 肺（排出 CO₂、吸收 O₂）→ 肺静脉 → 左心房：静脉血变动脉血（蓝 → 红）";
pub(crate) const SYSTEMIC_VALUE: &str =
    "左心室 → 主动脉 → 全身组织（供给 O₂）→ 上下腔静脉 → 右心房：动脉血变静脉血（红 → 蓝）";
pub(crate) const VALVES_BASE: &str =
    "房室瓣（三尖瓣 / 二尖瓣）和动脉瓣只让血液单向流动：心房 → 心室 → 动脉，防止倒流；";

/// 收缩期读数补充句（也是心脏旁标签 / 特写说明用的当前相位句）。
pub(crate) const PHASE_SYSTOLE_SENTENCE: &str = "当前收缩期：房室瓣关闭、动脉瓣打开";
/// 舒张期读数补充句。
pub(crate) const PHASE_DIASTOLE_SENTENCE: &str = "当前舒张期：房室瓣打开、动脉瓣关闭";

/// 心脏旁随相位切换的标签文案（收缩期）。
pub(crate) const LABEL_SYSTOLE: &str = "收缩期 (systole)：心室收缩，血液泵出";
/// 心脏旁随相位切换的标签文案（舒张期）。
pub(crate) const LABEL_DIASTOLE: &str = "舒张期 (diastole)：心室舒张，血液回流";

/// 肺循环高亮时画面提示标签。
pub(crate) const LABEL_PULMONARY_MODE: &str = "肺循环 (pulmonary circulation)";
/// 体循环高亮时画面提示标签。
pub(crate) const LABEL_SYSTEMIC_MODE: &str = "体循环 (systemic circulation)";

/// 路径归属：肺循环段、体循环段，或心房↔心室的房室短管。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Route {
    /// 右心室 → 肺动脉 → 肺 → 肺静脉 → 左心房。
    Pulmonary,
    /// 左心室 → 主动脉 → 全身组织 → 上下腔静脉 → 右心房。
    Systemic,
    /// 右心房 → 右心室 / 左心房 → 左心室 的房室短管（经房室瓣）。
    Link,
}

/// 画面当前高亮的循环路径模式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    /// 完整循环：所有路径全亮（默认）。
    #[default]
    CycleAll,
    /// 肺循环高亮。
    Pulmonary,
    /// 体循环高亮。
    Systemic,
}

impl Mode {
    /// 全部 3 种模式，按按钮顺序。
    pub(crate) const ALL: [Mode; 3] = [Mode::CycleAll, Mode::Pulmonary, Mode::Systemic];

    /// 稳定动作 id（也是 `active_actions()` 里的 id）。
    pub(crate) const fn action_id(self) -> &'static str {
        match self {
            Mode::CycleAll => ACTION_CYCLE_ALL,
            Mode::Pulmonary => ACTION_PULMONARY,
            Mode::Systemic => ACTION_SYSTEMIC,
        }
    }

    pub(crate) fn from_action_id(id: &str) -> Option<Self> {
        Mode::ALL.into_iter().find(|mode| mode.action_id() == id)
    }

    /// 读数「当前路径」前半句。
    pub(crate) const fn current_phrase(self) -> &'static str {
        match self {
            Mode::CycleAll => "完整循环 (all)",
            Mode::Pulmonary => "肺循环 (pulmonary) 高亮",
            Mode::Systemic => "体循环 (systemic) 高亮",
        }
    }

    /// 高亮模式下画面里的提示标签（完整循环没有额外标签）。
    pub(crate) const fn highlight_label(self) -> Option<&'static str> {
        match self {
            Mode::CycleAll => None,
            Mode::Pulmonary => Some(LABEL_PULMONARY_MODE),
            Mode::Systemic => Some(LABEL_SYSTEMIC_MODE),
        }
    }

    /// 该模式是否高亮某条路径段。
    pub(crate) const fn highlights(self, route: Route) -> bool {
        match self {
            Mode::CycleAll => true,
            Mode::Pulmonary => matches!(route, Route::Pulmonary),
            Mode::Systemic => matches!(route, Route::Systemic),
        }
    }

    /// 是否是高亮模式（肺循环 / 体循环），而不是完整循环。
    pub(crate) const fn is_highlight_mode(self) -> bool {
        !matches!(self, Mode::CycleAll)
    }
}

// ---- 闭合回路折线 ----

/// 血红蛋白氧合状态颜色：缺氧的静脉血（蓝）。
pub(crate) const COLOR_BLOOD_BLUE: Rgba = Rgba::rgb(59, 130, 246);
/// 富氧的动脉血（红）。
pub(crate) const COLOR_BLOOD_RED: Rgba = Rgba::rgb(239, 68, 68);

/// 回路上的一点：位置、氧合度（0 = 蓝 / 静脉血，1 = 红 / 动脉血），
/// 以及从该点出发到下一个点的路径段归属。
#[derive(Debug, Clone, Copy)]
pub(crate) struct PathPoint {
    pub pos: Vec3,
    pub oxygen: f32,
    pub route: Route,
}

/// 闭合回路折线，按流动顺序排列：
/// 右心房 → 右心室 → 肺动脉 → 肺 → 肺静脉 → 左心房 → 左心室 → 主动脉 →
/// 全身组织 → 上下腔静脉 → 右心房。首尾点重合。
pub(crate) const LOOP: &[PathPoint] = &[
    // 右心房 → 右心室（经三尖瓣）
    PathPoint {
        pos: Vec3::new(-2.95, 0.0, 0.95),
        oxygen: 0.0,
        route: Route::Link,
    },
    PathPoint {
        pos: Vec3::new(-2.90, 0.0, 0.05),
        oxygen: 0.0,
        route: Route::Link,
    },
    // 右心室 → 肺动脉 → 肺
    PathPoint {
        pos: Vec3::new(-2.85, 0.0, -0.80),
        oxygen: 0.0,
        route: Route::Pulmonary,
    },
    PathPoint {
        pos: Vec3::new(-3.45, 0.10, -0.55),
        oxygen: 0.0,
        route: Route::Pulmonary,
    },
    PathPoint {
        pos: Vec3::new(-3.75, 0.15, 0.10),
        oxygen: 0.0,
        route: Route::Pulmonary,
    },
    PathPoint {
        pos: Vec3::new(-5.10, 0.45, 1.55),
        oxygen: 0.0,
        route: Route::Pulmonary,
    },
    PathPoint {
        pos: Vec3::new(-5.50, 0.75, 3.70),
        oxygen: 0.0,
        route: Route::Pulmonary,
    },
    PathPoint {
        pos: Vec3::new(-3.90, 0.90, 5.85),
        oxygen: 0.0,
        route: Route::Pulmonary,
    },
    PathPoint {
        pos: Vec3::new(0.00, 0.80, 6.90),
        oxygen: 0.0,
        route: Route::Pulmonary,
    },
    PathPoint {
        pos: Vec3::new(5.00, 0.60, 6.65),
        oxygen: 0.0,
        route: Route::Pulmonary,
    },
    PathPoint {
        pos: Vec3::new(8.60, 0.30, 5.85),
        oxygen: 0.0,
        route: Route::Pulmonary,
    },
    PathPoint {
        pos: Vec3::new(9.40, 0.05, 5.05),
        oxygen: 0.0,
        route: Route::Pulmonary,
    },
    // 肺内气体交换：蓝 → 红
    PathPoint {
        pos: Vec3::new(9.95, 0.05, 4.65),
        oxygen: 0.25,
        route: Route::Pulmonary,
    },
    PathPoint {
        pos: Vec3::new(11.10, 0.00, 4.55),
        oxygen: 0.50,
        route: Route::Pulmonary,
    },
    PathPoint {
        pos: Vec3::new(12.20, -0.05, 4.90),
        oxygen: 0.75,
        route: Route::Pulmonary,
    },
    PathPoint {
        pos: Vec3::new(12.70, 0.00, 5.40),
        oxygen: 1.0,
        route: Route::Pulmonary,
    },
    // 肺静脉 → 左心房
    PathPoint {
        pos: Vec3::new(12.20, 0.25, 4.50),
        oxygen: 1.0,
        route: Route::Pulmonary,
    },
    PathPoint {
        pos: Vec3::new(9.20, 0.40, 3.35),
        oxygen: 1.0,
        route: Route::Pulmonary,
    },
    PathPoint {
        pos: Vec3::new(5.00, 0.40, 2.45),
        oxygen: 1.0,
        route: Route::Pulmonary,
    },
    PathPoint {
        pos: Vec3::new(1.50, 0.25, 1.90),
        oxygen: 1.0,
        route: Route::Pulmonary,
    },
    PathPoint {
        pos: Vec3::new(0.35, 0.05, 1.25),
        oxygen: 1.0,
        route: Route::Pulmonary,
    },
    // 左心房 → 左心室（经二尖瓣）
    PathPoint {
        pos: Vec3::new(-1.05, 0.0, 0.95),
        oxygen: 1.0,
        route: Route::Link,
    },
    PathPoint {
        pos: Vec3::new(-1.10, 0.0, 0.05),
        oxygen: 1.0,
        route: Route::Link,
    },
    // 左心室 → 主动脉 → 全身组织
    PathPoint {
        pos: Vec3::new(-1.15, 0.0, -0.80),
        oxygen: 1.0,
        route: Route::Systemic,
    },
    PathPoint {
        pos: Vec3::new(-0.90, 0.10, 0.00),
        oxygen: 1.0,
        route: Route::Systemic,
    },
    PathPoint {
        pos: Vec3::new(-0.45, 0.15, 0.25),
        oxygen: 1.0,
        route: Route::Systemic,
    },
    PathPoint {
        pos: Vec3::new(0.05, 0.50, 1.70),
        oxygen: 1.0,
        route: Route::Systemic,
    },
    PathPoint {
        pos: Vec3::new(-0.40, 0.80, 3.50),
        oxygen: 1.0,
        route: Route::Systemic,
    },
    PathPoint {
        pos: Vec3::new(-2.40, 1.00, 5.00),
        oxygen: 1.0,
        route: Route::Systemic,
    },
    PathPoint {
        pos: Vec3::new(-5.20, 0.90, 5.70),
        oxygen: 1.0,
        route: Route::Systemic,
    },
    PathPoint {
        pos: Vec3::new(-8.20, 0.60, 4.40),
        oxygen: 1.0,
        route: Route::Systemic,
    },
    PathPoint {
        pos: Vec3::new(-10.20, 0.35, 1.80),
        oxygen: 1.0,
        route: Route::Systemic,
    },
    PathPoint {
        pos: Vec3::new(-10.90, 0.10, -0.60),
        oxygen: 1.0,
        route: Route::Systemic,
    },
    PathPoint {
        pos: Vec3::new(-10.80, 0.0, -2.10),
        oxygen: 1.0,
        route: Route::Systemic,
    },
    // 全身组织内气体交换：红 → 蓝
    PathPoint {
        pos: Vec3::new(-11.20, 0.0, -3.00),
        oxygen: 0.75,
        route: Route::Systemic,
    },
    PathPoint {
        pos: Vec3::new(-10.90, 0.0, -4.10),
        oxygen: 0.50,
        route: Route::Systemic,
    },
    PathPoint {
        pos: Vec3::new(-11.30, 0.0, -5.00),
        oxygen: 0.25,
        route: Route::Systemic,
    },
    PathPoint {
        pos: Vec3::new(-10.80, 0.0, -5.50),
        oxygen: 0.0,
        route: Route::Systemic,
    },
    // 上下腔静脉 → 右心房
    PathPoint {
        pos: Vec3::new(-9.20, 0.30, -6.00),
        oxygen: 0.0,
        route: Route::Systemic,
    },
    PathPoint {
        pos: Vec3::new(-6.40, 0.50, -5.00),
        oxygen: 0.0,
        route: Route::Systemic,
    },
    PathPoint {
        pos: Vec3::new(-4.60, 0.40, -3.00),
        oxygen: 0.0,
        route: Route::Systemic,
    },
    PathPoint {
        pos: Vec3::new(-4.10, 0.25, -0.80),
        oxygen: 0.0,
        route: Route::Systemic,
    },
    PathPoint {
        pos: Vec3::new(-4.00, 0.10, 1.00),
        oxygen: 0.0,
        route: Route::Systemic,
    },
    PathPoint {
        pos: Vec3::new(-3.50, 0.05, 1.65),
        oxygen: 0.0,
        route: Route::Systemic,
    },
    // 回到右心房（闭合）
    PathPoint {
        pos: Vec3::new(-2.95, 0.0, 0.95),
        oxygen: 0.0,
        route: Route::Link,
    },
];

/// 把任意数包装到 `[0, 1)`；非有限输入按 0 处理。
pub(crate) fn wrap_unit(value: f64) -> f64 {
    if !value.is_finite() {
        return 0.0;
    }
    let wrapped = value.rem_euclid(1.0);
    if wrapped >= 1.0 || wrapped < 0.0 {
        0.0
    } else {
        wrapped
    }
}

/// 回路几何：累计弧长，用于按循环进度 `s ∈ [0, 1)` 取点、取氧合度和路径归属。
pub(crate) struct Circuit {
    cumulative: Vec<f32>,
    total: f32,
}

impl Circuit {
    pub(crate) fn new() -> Self {
        let mut cumulative = Vec::with_capacity(LOOP.len());
        let mut total = 0.0_f32;
        for (index, point) in LOOP.iter().enumerate() {
            if let Some(previous) = index.checked_sub(1).and_then(|i| LOOP.get(i)) {
                total += (point.pos - previous.pos).length();
            }
            cumulative.push(total);
        }
        Self { cumulative, total }
    }

    pub(crate) fn total_length(&self) -> f32 {
        self.total
    }

    /// 找到循环进度 `s` 落在哪一段（段起点下标 + 段内 0..=1 比例）。
    fn locate(&self, s: f64) -> (usize, f32) {
        let s = wrap_unit(s) as f32;
        let total = self.total_length();
        let total = if total.is_finite() && total > 0.0 {
            total
        } else {
            1.0
        };
        let mut target = (s * total).clamp(0.0, total);
        if target >= total {
            target = 0.0;
        }
        let mut last_segment = 0usize;
        for index in 0..LOOP.len().saturating_sub(1) {
            let start = self.cumulative.get(index).copied().unwrap_or(total);
            let end = self.cumulative.get(index + 1).copied().unwrap_or(total);
            if target >= start && target < end {
                let span = end - start;
                let local = if span > 0.0 {
                    (target - start) / span
                } else {
                    0.0
                };
                return (index, local.clamp(0.0, 1.0));
            }
            last_segment = index;
        }
        (last_segment, 0.0)
    }

    /// 循环进度 `s` 处的空间位置。
    pub(crate) fn point_at(&self, s: f64) -> Vec3 {
        let (index, local) = self.locate(s);
        let from = LOOP.get(index).map(|point| point.pos).unwrap_or(Vec3::ZERO);
        let to = LOOP.get(index + 1).map(|point| point.pos).unwrap_or(from);
        from + (to - from) * local
    }

    /// 循环进度 `s` 处的氧合度（0 = 蓝，1 = 红）。
    pub(crate) fn oxygen_at(&self, s: f64) -> f32 {
        let (index, local) = self.locate(s);
        let from = LOOP.get(index).map(|point| point.oxygen).unwrap_or(0.0);
        let to = LOOP
            .get(index + 1)
            .map(|point| point.oxygen)
            .unwrap_or(from);
        (from + (to - from) * local).clamp(0.0, 1.0)
    }

    /// 循环进度 `s` 处所属的路径段。
    pub(crate) fn route_at(&self, s: f64) -> Route {
        let (index, _) = self.locate(s);
        LOOP.get(index)
            .map(|point| point.route)
            .unwrap_or(Route::Link)
    }
}

/// 在蓝（静脉血）与红（动脉血）之间按氧合度平滑插值。
pub(crate) fn blood_color(oxygen: f32) -> Rgba {
    let t = if oxygen.is_finite() {
        oxygen.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let mix = |blue: u8, red: u8| -> u8 {
        let blue = f32::from(blue);
        let red = f32::from(red);
        (blue + (red - blue) * t).round().clamp(0.0, 255.0) as u8
    };
    Rgba::rgb(
        mix(COLOR_BLOOD_BLUE.r, COLOR_BLOOD_RED.r),
        mix(COLOR_BLOOD_BLUE.g, COLOR_BLOOD_RED.g),
        mix(COLOR_BLOOD_BLUE.b, COLOR_BLOOD_RED.b),
    )
}

// ---- 血细胞粒子 ----

/// 回路上均匀分布的血细胞粒子数。
pub(crate) const BLOOD_PARTICLE_COUNT: usize = 48;
/// 血细胞粒子半径。
pub(crate) const BLOOD_PARTICLE_RADIUS: f32 = 0.28;

/// 每个心跳（60 / 心率 秒）内血流沿回路推进的进度：一次心跳推进 0.15 圈。
const FLOW_FRACTION_PER_BEAT: f64 = 0.15;

fn sanitize_rate(rate: f64) -> f64 {
    if rate.is_finite() {
        rate.clamp(HEART_RATE_MIN, HEART_RATE_MAX)
    } else {
        HEART_RATE_DEFAULT
    }
}

fn sanitize_time(time: f64) -> f64 {
    if time.is_finite() { time } else { 0.0 }
}

/// 心跳相位 `beat = (flow_time × 心率 / 60) mod 1`。
pub(crate) fn beat_phase(flow_time: f64, rate: f64) -> f64 {
    wrap_unit(sanitize_time(flow_time) * sanitize_rate(rate) / 60.0)
}

/// 血流进度（圈）`phase = (flow_time × 心率 / 60 × 0.15) mod 1`。
pub(crate) fn flow_phase(flow_time: f64, rate: f64) -> f64 {
    wrap_unit(sanitize_time(flow_time) * sanitize_rate(rate) / 60.0 * FLOW_FRACTION_PER_BEAT)
}

/// 第 `index` 颗血细胞相对回路的固定相位偏移。
pub(crate) fn particle_offset(index: usize) -> f64 {
    (index % BLOOD_PARTICLE_COUNT) as f64 / BLOOD_PARTICLE_COUNT as f64
}

/// 第 `index` 颗血细胞当前在回路上的进度 `s ∈ [0, 1)`。
pub(crate) fn particle_loop_fraction(index: usize, flow: f64) -> f64 {
    wrap_unit(sanitize_time(flow) + particle_offset(index))
}

// ---- 心跳与瓣膜 ----

/// 一个心动周期里收缩期所占比例：`beat ∈ [0, 0.4)` 为收缩期，其余为舒张期。
pub(crate) const SYSTOLE_FRACTION: f64 = 0.4;

/// 当前是否处于收缩期。
pub(crate) fn is_systole(beat: f64) -> bool {
    wrap_unit(beat) < SYSTOLE_FRACTION
}

/// 某一相位下瓣膜的开关状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ValveState {
    /// 房室瓣（三尖瓣、二尖瓣）是否打开：舒张期打开、收缩期关闭。
    pub av_open: bool,
    /// 动脉瓣（肺动脉瓣、主动脉瓣）是否打开：收缩期打开、舒张期关闭。
    pub semilunar_open: bool,
}

/// 相位 `beat` 下的瓣膜状态（房室瓣与动脉瓣始终反相）。
pub(crate) fn valve_state(beat: f64) -> ValveState {
    let systole = is_systole(beat);
    ValveState {
        av_open: !systole,
        semilunar_open: systole,
    }
}

/// 瓣膜开合程度（0 = 关闭，1 = 打开）。`av` 为真表示房室瓣。
pub(crate) fn valve_open_amount(beat: f64, av: bool) -> f32 {
    let state = valve_state(beat);
    let open = if av {
        state.av_open
    } else {
        state.semilunar_open
    };
    if open { 1.0 } else { 0.0 }
}

/// 当前相位的一句话（读数 / 特写说明共用）。
pub(crate) fn phase_sentence(beat: f64) -> &'static str {
    if valve_state(beat).semilunar_open {
        PHASE_SYSTOLE_SENTENCE
    } else {
        PHASE_DIASTOLE_SENTENCE
    }
}

fn smooth(u: f64) -> f32 {
    let u = u.clamp(0.0, 1.0);
    (u * u * (3.0 - 2.0 * u)) as f32
}

/// 心室半径随心跳的缩放：收缩期 0.92 → 0.88（脉动收缩），舒张期 0.88 → 1.0（恢复）。
pub(crate) fn ventricle_scale(beat: f64) -> f32 {
    let beat = wrap_unit(beat);
    if beat < SYSTOLE_FRACTION {
        let u = beat / SYSTOLE_FRACTION;
        0.92 - 0.04 * smooth(u)
    } else {
        let u = (beat - SYSTOLE_FRACTION) / (1.0 - SYSTOLE_FRACTION);
        0.88 + 0.12 * smooth(u)
    }
}

/// 心房半径随心跳的缩放：与心室反相——心室收缩时心房舒张充盈变大（1.08 → 1.12），
/// 舒张期回缩（1.12 → 1.0）。
pub(crate) fn atrium_scale(beat: f64) -> f32 {
    2.0 - ventricle_scale(beat)
}

/// 心脏与血液循环模拟。
pub struct HeartCirculationSim {
    params: ParamSet,
    /// 模拟总时间（秒），暂停心跳时也继续推进。
    pub(crate) time: f64,
    /// 血流/心跳动画时间（秒），暂停心跳时冻结；所有动画相位都来自它。
    pub(crate) flow_time: f64,
    pub(crate) mode: Mode,
    pub(crate) heartbeat_on: bool,
}

impl Default for HeartCirculationSim {
    fn default() -> Self {
        Self::new()
    }
}

impl HeartCirculationSim {
    /// 创建默认模拟：完整循环模式、心跳开启、时间归零、心率 75 次/分。
    pub fn new() -> Self {
        let params = ParamSet::new(vec![ParamSpec {
            id: PARAM_HEART_RATE,
            label: "心率 (heart rate)",
            description: "每分钟心跳次数：心率越快，收缩/舒张周期越短、血细胞沿回路流得越快",
            min: HEART_RATE_MIN,
            max: HEART_RATE_MAX,
            default: HEART_RATE_DEFAULT,
            step: 1.0,
            unit: "次/分",
        }])
        .unwrap_or_default();
        Self {
            params,
            time: 0.0,
            flow_time: 0.0,
            mode: Mode::CycleAll,
            heartbeat_on: true,
        }
    }

    /// 当前心率（次/分），始终落在参数范围内。
    pub(crate) fn heart_rate(&self) -> f64 {
        sanitize_rate(
            self.params
                .get(PARAM_HEART_RATE)
                .unwrap_or(HEART_RATE_DEFAULT),
        )
    }

    /// 当前心跳相位 `beat ∈ [0, 1)`。
    pub(crate) fn beat(&self) -> f64 {
        beat_phase(self.flow_time, self.heart_rate())
    }

    /// 当前血流进度（圈）`phase ∈ [0, 1)`。
    pub(crate) fn flow(&self) -> f64 {
        flow_phase(self.flow_time, self.heart_rate())
    }

    fn format_rate(&self) -> String {
        format!("{:.0}", self.heart_rate())
    }
}

impl Simulation for HeartCirculationSim {
    fn metadata(&self) -> SimMetadata {
        METADATA
    }

    fn param_set(&self) -> &ParamSet {
        &self.params
    }

    fn param_set_mut(&mut self) -> &mut ParamSet {
        &mut self.params
    }

    fn reset(&mut self, _seed: u64) {
        self.time = 0.0;
        self.flow_time = 0.0;
        self.mode = Mode::CycleAll;
        self.heartbeat_on = true;
    }

    fn step(&mut self, dt: f64) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let dt = dt.min(0.05);
        self.time += dt;
        if !self.time.is_finite() {
            self.time = 0.0;
        }
        if self.heartbeat_on {
            self.flow_time += dt;
            if !self.flow_time.is_finite() {
                self.flow_time = 0.0;
            }
        }
    }

    fn output(&self) -> SimOutput {
        let beat = self.beat();
        let valves_value = format!("{}{}", VALVES_BASE, phase_sentence(beat));
        let current_value = format!(
            "{} · 心率 {} 次/分",
            self.mode.current_phrase(),
            self.format_rate()
        );
        let readouts = vec![
            Readout {
                label: READOUT_CHAMBERS.to_owned(),
                value: CHAMBERS_VALUE.to_owned(),
            },
            Readout {
                label: READOUT_PULMONARY.to_owned(),
                value: PULMONARY_VALUE.to_owned(),
            },
            Readout {
                label: READOUT_SYSTEMIC.to_owned(),
                value: SYSTEMIC_VALUE.to_owned(),
            },
            Readout {
                label: READOUT_VALVES.to_owned(),
                value: valves_value,
            },
            Readout {
                label: READOUT_CURRENT.to_owned(),
                value: current_value,
            },
        ];
        let mut scene = Scene3D::default();
        scene::add_heart_scene(self, &mut scene);
        SimOutput {
            scene,
            inset: Some(inset::build_inset(self)),
            chart: None,
            histogram: None,
            panels: Vec::new(),
            readouts,
        }
    }

    fn actions(&self) -> &[ActionSpec] {
        if self.heartbeat_on {
            &ACTIONS_PLAYING
        } else {
            &ACTIONS_PAUSED
        }
    }

    fn trigger_action(&mut self, id: &str) -> Result<(), SimError> {
        if let Some(mode) = Mode::from_action_id(id) {
            self.mode = mode;
            return Ok(());
        }
        if id == ACTION_BEAT {
            self.heartbeat_on = !self.heartbeat_on;
            return Ok(());
        }
        Err(SimError::UnknownAction(id.to_owned()))
    }

    fn active_actions(&self) -> Vec<&'static str> {
        let mut active = vec![self.mode.action_id()];
        if self.heartbeat_on {
            active.push(ACTION_BEAT);
        }
        active
    }

    fn initial_view(&self) -> Option<CameraPreset> {
        Some(CameraPreset {
            yaw: 0.0,
            pitch: 0.25,
            distance: 44.0,
            target: Vec3::new(0.0, 0.0, 0.0),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_sim() -> HeartCirculationSim {
        let mut sim = HeartCirculationSim::new();
        sim.reset(7);
        sim
    }

    fn readout<'a>(output: &'a SimOutput, label: &str) -> &'a str {
        output
            .readouts
            .iter()
            .find(|r| r.label == label)
            .map(|r| r.value.as_str())
            .unwrap_or("<missing>")
    }

    /// 沿回路扫描，找到离 `target` 最近的循环进度。
    fn fraction_near(circuit: &Circuit, target: Vec3) -> f64 {
        let mut best = (f64::INFINITY, 0.0_f64);
        for step in 0..4000 {
            let s = step as f64 / 4000.0;
            let distance = (circuit.point_at(s) - target).length() as f64;
            if distance < best.0 {
                best = (distance, s);
            }
        }
        assert!(
            best.0 < 0.05,
            "回路上找不到点 {target:?}（最近距离 {}）",
            best.0
        );
        best.1
    }

    /// 把时间设成恰好处于给定的心跳相位（默认心率 75 次/分）。
    fn set_beat(sim: &mut HeartCirculationSim, beat: f64) {
        let rate = sim.heart_rate();
        sim.flow_time = beat * 60.0 / rate;
    }

    #[test]
    fn metadata_descriptor_initial_view_and_params_match_the_spec() {
        let sim = make_sim();
        let metadata = sim.metadata();
        assert_eq!(metadata, METADATA);
        assert_eq!(metadata.id, "heart_circulation");
        assert_eq!(
            metadata.title,
            "心脏与血液循环 (Heart and Blood Circulation)"
        );
        assert_eq!(metadata.subject, Subject::Biology);
        assert_eq!(metadata.branch, "人体 (Human Body)");
        assert_eq!(
            metadata.tags,
            &[
                "心脏 (heart)",
                "血液循环 (blood circulation)",
                "肺循环 (pulmonary circulation)",
                "体循环 (systemic circulation)",
            ]
        );
        assert!(metadata.summary.contains("肺循环"));
        assert!(metadata.summary.contains("体循环"));
        assert!(metadata.hint.contains("相反"));
        assert!(metadata.hint.contains("暂停心跳"));
        for needle in [
            "教学简化",
            "相反",
            "48 颗",
            "血压",
            "心电",
            "气体分压",
            "毛细血管",
            "冠脉循环",
        ] {
            assert!(metadata.note.contains(needle), "note 缺少关键词 {needle}");
        }
        assert!(metadata.canvas_hint.contains("旋转视角"));

        let view = sim.initial_view().expect("initial view");
        assert_eq!(view.yaw, 0.0);
        assert!((view.pitch - 0.25).abs() < 1e-6);
        assert!((view.distance - 44.0).abs() < 1e-6);
        assert_eq!(view.target, Vec3::new(0.0, 0.0, 0.0));

        let specs = sim.param_set().specs();
        assert_eq!(specs.len(), 1);
        let spec = &specs[0];
        assert_eq!(spec.id, "heart_rate");
        assert_eq!(spec.label, "心率 (heart rate)");
        assert_eq!(spec.min, 40.0);
        assert_eq!(spec.max, 140.0);
        assert_eq!(spec.default, 75.0);
        assert_eq!(spec.step, 1.0);
        assert_eq!(spec.unit, "次/分");
        assert_eq!(sim.param_set().get("heart_rate"), Some(75.0));

        let entry = descriptor();
        assert_eq!(entry.metadata, METADATA);
        let fresh = (entry.factory)();
        assert_eq!(fresh.metadata(), METADATA);
        let output = fresh.output();
        assert_eq!(readout(&output, READOUT_CHAMBERS), CHAMBERS_VALUE);
        assert!(output.inset.is_some());
        assert_eq!(output.chart, None);
        assert_eq!(output.histogram, None);
        assert!(output.panels.is_empty());
    }

    #[test]
    fn default_readouts_and_actions_match_the_spec() {
        let sim = make_sim();
        let output = sim.output();
        assert_eq!(output.readouts.len(), 5);
        let pairs: Vec<(&str, &str)> = output
            .readouts
            .iter()
            .map(|r| (r.label.as_str(), r.value.as_str()))
            .collect();
        assert_eq!(
            pairs,
            vec![
                (READOUT_CHAMBERS, CHAMBERS_VALUE),
                (READOUT_PULMONARY, PULMONARY_VALUE),
                (READOUT_SYSTEMIC, SYSTEMIC_VALUE),
                (
                    READOUT_VALVES,
                    "房室瓣（三尖瓣 / 二尖瓣）和动脉瓣只让血液单向流动：心房 → 心室 → 动脉，防止倒流；当前收缩期：房室瓣关闭、动脉瓣打开",
                ),
                (READOUT_CURRENT, "完整循环 (all) · 心率 75 次/分"),
            ]
        );
        assert_eq!(
            CHAMBERS_VALUE,
            "右心房 → 右心室 → 肺；左心房 → 左心室 → 全身（心脏左右与观看者相反）"
        );
        assert_eq!(
            PULMONARY_VALUE,
            "右心室 → 肺动脉 → 肺（排出 CO₂、吸收 O₂）→ 肺静脉 → 左心房：静脉血变动脉血（蓝 → 红）"
        );
        assert_eq!(
            SYSTEMIC_VALUE,
            "左心室 → 主动脉 → 全身组织（供给 O₂）→ 上下腔静脉 → 右心房：动脉血变静脉血（红 → 蓝）"
        );

        assert_eq!(sim.mode, Mode::CycleAll);
        assert!(sim.heartbeat_on);
        assert_eq!(sim.active_actions(), vec!["cycle_all", "beat"]);
        assert_eq!(sim.actions().len(), 4);
        let ids: Vec<&str> = sim.actions().iter().map(|a| a.id).collect();
        assert_eq!(ids, vec!["cycle_all", "pulmonary", "systemic", "beat"]);
        let labels: Vec<&str> = sim.actions().iter().map(|a| a.label).collect();
        assert_eq!(
            labels,
            vec![
                "完整循环 (all)",
                "肺循环 (pulmonary)",
                "体循环 (systemic)",
                "暂停心跳 (pause beat)",
            ]
        );
        for action in sim.actions() {
            assert!(!action.description.is_empty());
        }
        // 场景与特写都恒在
        assert!(!output.scene.labels.is_empty());
        assert!(output.inset.is_some());
    }

    #[test]
    fn mode_switching_updates_readouts_active_actions_and_rejects_unknown() {
        let mut sim = make_sim();
        sim.trigger_action("pulmonary").expect("pulmonary mode");
        assert_eq!(sim.mode, Mode::Pulmonary);
        assert_eq!(sim.active_actions(), vec!["pulmonary", "beat"]);
        let output = sim.output();
        assert_eq!(
            readout(&output, READOUT_CURRENT),
            "肺循环 (pulmonary) 高亮 · 心率 75 次/分"
        );
        assert_eq!(sim.actions().len(), 4, "模式切换不改变按钮数量");

        sim.trigger_action("systemic").expect("systemic mode");
        assert_eq!(sim.mode, Mode::Systemic);
        assert_eq!(sim.active_actions(), vec!["systemic", "beat"]);
        assert_eq!(
            readout(&sim.output(), READOUT_CURRENT),
            "体循环 (systemic) 高亮 · 心率 75 次/分"
        );

        sim.trigger_action("cycle_all").expect("all mode");
        assert_eq!(sim.mode, Mode::CycleAll);
        assert_eq!(sim.active_actions(), vec!["cycle_all", "beat"]);
        assert_eq!(
            readout(&sim.output(), READOUT_CURRENT),
            "完整循环 (all) · 心率 75 次/分"
        );

        assert!(matches!(
            sim.trigger_action("nope"),
            Err(SimError::UnknownAction(message)) if message == "nope"
        ));
        assert!(matches!(
            sim.trigger_action("heart"),
            Err(SimError::UnknownAction(_))
        ));
        assert_eq!(sim.mode, Mode::CycleAll);
        // Mode 与动作 id 一一对应
        for mode in Mode::ALL {
            assert_eq!(Mode::from_action_id(mode.action_id()), Some(mode));
        }
        assert_eq!(Mode::from_action_id("beat"), None);
    }

    #[test]
    fn beat_toggle_freezes_and_resumes_animation() {
        let mut sim = make_sim();
        sim.step(0.05);
        sim.step(0.05);
        assert!((sim.time - 0.1).abs() < 1e-12);
        assert!((sim.flow_time - 0.1).abs() < 1e-12);
        let before = sim.output();

        sim.trigger_action("beat").expect("pause beat");
        assert!(!sim.heartbeat_on);
        assert_eq!(sim.active_actions(), vec!["cycle_all"]);
        assert_eq!(sim.actions()[3].label, "恢复心跳 (resume beat)");
        assert_eq!(sim.actions()[3].id, "beat");
        assert!(sim.actions()[3].description.contains("恢复"));

        sim.step(0.05);
        sim.step(0.05);
        assert!((sim.time - 0.2).abs() < 1e-12, "暂停时总时间仍推进");
        assert!((sim.flow_time - 0.1).abs() < 1e-12, "暂停时动画时间冻结");
        assert_eq!(sim.output(), before, "暂停后场景/读数完全冻结");

        // 恢复后从冻结处继续
        sim.trigger_action("beat").expect("resume beat");
        assert!(sim.heartbeat_on);
        assert_eq!(sim.active_actions(), vec!["cycle_all", "beat"]);
        assert_eq!(sim.actions()[3].label, "暂停心跳 (pause beat)");
        sim.step(0.05);
        assert!((sim.flow_time - 0.15).abs() < 1e-12);
        assert_eq!(sim.actions()[3].label, "暂停心跳 (pause beat)");
        assert_ne!(sim.output().scene, before.scene);
    }

    #[test]
    fn heart_rate_param_clamps_and_affects_beat_and_flow_speed() {
        let mut sim = make_sim();
        assert_eq!(sim.heart_rate(), 75.0);

        // 参数写入被钳制到 40..140
        assert_eq!(sim.param_set_mut().set("heart_rate", 10.0), Ok(40.0));
        assert_eq!(sim.param_set().get("heart_rate"), Some(40.0));
        assert_eq!(sim.heart_rate(), 40.0);
        assert_eq!(sim.param_set_mut().set("heart_rate", 999.0), Ok(140.0));
        assert_eq!(sim.heart_rate(), 140.0);
        assert!(matches!(
            sim.param_set_mut().set("heart_rate", f64::NAN),
            Err(SimError::NonFiniteValue { .. })
        ));
        assert_eq!(sim.heart_rate(), 140.0);
        assert!(matches!(
            sim.param_set_mut().set("missing", 80.0),
            Err(SimError::UnknownParam(_))
        ));

        // 心率改变心跳周期：60 次/分时 0.2 s 走 0.2 拍，120 次/分时走 0.4 拍
        assert!((beat_phase(0.2, 60.0) - 0.2).abs() < 1e-12);
        assert!((beat_phase(0.2, 120.0) - 0.4).abs() < 1e-12);
        // 周期：60 次/分 1 s 恰好一整拍；120 次/分 0.5 s 一整拍
        assert!(beat_phase(1.0, 60.0).abs() < 1e-12 || (beat_phase(1.0, 60.0) - 1.0).abs() < 1e-12);
        assert!(beat_phase(0.5, 120.0).abs() < 1e-12);
        // 心率越快流得越快：0.2 s 内 120 次/分推进的圈数是 60 次/分的两倍
        let slow = flow_phase(0.2, 60.0);
        let fast = flow_phase(0.2, 120.0);
        assert!((slow - 0.03).abs() < 1e-12);
        assert!((fast - 0.06).abs() < 1e-12);
        assert!((fast / slow - 2.0).abs() < 1e-9);

        // 模拟里：同样 step 后的相位由心率决定
        sim.param_set_mut()
            .set("heart_rate", 60.0)
            .expect("rate 60");
        sim.reset(0);
        sim.step(0.05);
        assert!((sim.flow_time - 0.05).abs() < 1e-12);
        assert!((sim.beat() - 0.05).abs() < 1e-12);
        assert!((sim.flow() - 0.0075).abs() < 1e-12);
        sim.param_set_mut()
            .set("heart_rate", 120.0)
            .expect("rate 120");
        assert!((sim.beat() - 0.1).abs() < 1e-12);
        assert!((sim.flow() - 0.015).abs() < 1e-12);
        assert_eq!(
            readout(&sim.output(), READOUT_CURRENT),
            "完整循环 (all) · 心率 120 次/分"
        );
    }

    #[test]
    fn valves_are_opposite_in_systole_and_diastole() {
        for beat in [0.0, 0.1, 0.25, 0.399] {
            assert!(is_systole(beat), "beat {beat} 应为收缩期");
            let state = valve_state(beat);
            assert!(!state.av_open, "收缩期房室瓣关闭");
            assert!(state.semilunar_open, "收缩期动脉瓣打开");
            assert_eq!(valve_open_amount(beat, true), 0.0);
            assert_eq!(valve_open_amount(beat, false), 1.0);
            assert_eq!(phase_sentence(beat), PHASE_SYSTOLE_SENTENCE);
            assert_eq!(PHASE_SYSTOLE_SENTENCE, "当前收缩期：房室瓣关闭、动脉瓣打开");
        }
        for beat in [0.4, 0.55, 0.7, 0.999] {
            assert!(!is_systole(beat), "beat {beat} 应为舒张期");
            let state = valve_state(beat);
            assert!(state.av_open, "舒张期房室瓣打开");
            assert!(!state.semilunar_open, "舒张期动脉瓣关闭");
            assert_eq!(valve_open_amount(beat, true), 1.0);
            assert_eq!(valve_open_amount(beat, false), 0.0);
            assert_eq!(phase_sentence(beat), PHASE_DIASTOLE_SENTENCE);
            assert_eq!(
                PHASE_DIASTOLE_SENTENCE,
                "当前舒张期：房室瓣打开、动脉瓣关闭"
            );
        }
        // 读数里的瓣膜文案随相位切换
        let mut sim = make_sim();
        set_beat(&mut sim, 0.2);
        let systole = sim.output();
        assert_eq!(
            readout(&systole, READOUT_VALVES),
            format!("{}{}", VALVES_BASE, PHASE_SYSTOLE_SENTENCE)
        );
        set_beat(&mut sim, 0.7);
        let diastole = sim.output();
        assert_eq!(
            readout(&diastole, READOUT_VALVES),
            format!("{}{}", VALVES_BASE, PHASE_DIASTOLE_SENTENCE)
        );
    }

    #[test]
    fn phases_wrap_and_guard_non_finite_values() {
        assert_eq!(wrap_unit(f64::NAN), 0.0);
        assert_eq!(wrap_unit(f64::INFINITY), 0.0);
        assert_eq!(wrap_unit(f64::NEG_INFINITY), 0.0);
        assert_eq!(wrap_unit(-0.25), 0.75);
        assert!((wrap_unit(2.25) - 0.25).abs() < 1e-12);
        assert!((wrap_unit(-1e-20)).abs() < 1e-12 || (wrap_unit(-1e-20) - 0.0).abs() < 1e-12);
        assert!(wrap_unit(-1e-20) < 1.0, "负数极小值不能返回 1.0");

        assert_eq!(beat_phase(f64::NAN, 75.0), 0.0);
        assert_eq!(beat_phase(f64::INFINITY, 75.0), 0.0);
        assert_eq!(beat_phase(1.0, f64::NAN), beat_phase(1.0, 75.0));
        assert_eq!(flow_phase(f64::NAN, 75.0), 0.0);
        assert_eq!(flow_phase(1.0, f64::NEG_INFINITY), flow_phase(1.0, 75.0));
        // 心率钳制到 40..140
        assert_eq!(beat_phase(1.0, 0.0), beat_phase(1.0, 40.0));
        assert_eq!(beat_phase(1.0, 1e9), beat_phase(1.0, 140.0));
        assert!(is_systole(f64::NAN));
        assert!(is_systole(f64::INFINITY));
        // 巨大时间不爆精度：mod 1 后的结果始终有限且落在 [0, 1)
        for huge in [1e9, 1e15, f64::MAX] {
            let beat = beat_phase(huge, 75.0);
            let flow = flow_phase(huge, 75.0);
            assert!(beat.is_finite() && (0.0..1.0).contains(&beat));
            assert!(flow.is_finite() && (0.0..1.0).contains(&flow));
        }
    }

    #[test]
    fn ventricle_and_atrium_pulses_are_inverse_and_within_range() {
        for step in 0..100 {
            let beat = step as f64 / 100.0;
            let vent = ventricle_scale(beat);
            let atri = atrium_scale(beat);
            assert!(vent.is_finite() && atri.is_finite());
            assert!(
                (vent + atri - 2.0).abs() < 1e-6,
                "beat {beat}: 心房心室反相"
            );
            if is_systole(beat) {
                assert!(
                    (0.88 - 1e-6..=0.92 + 1e-6).contains(&vent),
                    "收缩期心室缩放 {vent} 应在 0.88–0.92"
                );
                assert!(
                    (1.08 - 1e-6..=1.12 + 1e-6).contains(&atri),
                    "收缩期心房缩放 {atri} 应在 1.08–1.12"
                );
            } else {
                assert!((0.88..=1.0 + 1e-6).contains(&vent), "舒张期恢复 {vent}");
                assert!((1.0 - 1e-6..=1.12).contains(&atri), "舒张期心房回缩 {atri}");
            }
        }
        // 收缩期早 -> 晚心室变小、心房变大；舒张期末恢复
        assert!(ventricle_scale(0.3) < ventricle_scale(0.05));
        assert!(atrium_scale(0.3) > atrium_scale(0.05));
        assert!(ventricle_scale(0.99) > 0.99);
        assert!(ventricle_scale(0.99) > ventricle_scale(0.5));
        assert!(atrium_scale(0.99) < 1.01);
        // 非有限相位按 0（收缩期起点）处理
        assert!((ventricle_scale(f64::NAN) - 0.92).abs() < 1e-6);
        assert!((atrium_scale(f64::INFINITY) - 1.08).abs() < 1e-6);
    }

    #[test]
    fn blood_color_interpolates_between_blue_and_red() {
        assert_eq!(COLOR_BLOOD_BLUE, Rgba::rgb(59, 130, 246));
        assert_eq!(COLOR_BLOOD_RED, Rgba::rgb(239, 68, 68));
        assert_eq!(blood_color(0.0), COLOR_BLOOD_BLUE);
        assert_eq!(blood_color(1.0), COLOR_BLOOD_RED);
        let half = blood_color(0.5);
        assert_eq!(half.r, 149);
        assert_eq!(half.g, 99);
        assert_eq!(half.b, 157);
        assert_eq!(half.a, 255);
        // 中间值单调从蓝走向红
        let quarter = blood_color(0.25);
        assert!(quarter.r > COLOR_BLOOD_BLUE.r && quarter.r < half.r);
        assert!(quarter.g < COLOR_BLOOD_BLUE.g && quarter.g > half.g);
        // 越界与非有限输入被钳制
        assert_eq!(blood_color(-3.0), COLOR_BLOOD_BLUE);
        assert_eq!(blood_color(9.0), COLOR_BLOOD_RED);
        assert_eq!(blood_color(f32::NAN), COLOR_BLOOD_BLUE);
        assert_eq!(blood_color(f32::INFINITY), COLOR_BLOOD_BLUE);
    }

    #[test]
    fn loop_is_closed_and_gas_exchange_transitions_along_the_loop() {
        let circuit = Circuit::new();
        let first = LOOP.first().expect("loop start");
        let last = LOOP.last().expect("loop end");
        assert_eq!(first.pos, last.pos, "回路首尾闭合");
        assert!(
            circuit.total_length() > 40.0,
            "回路总长 {}",
            circuit.total_length()
        );
        assert!(circuit.total_length().is_finite());

        // 肺动脉段（蓝）→ 肺内渐变（蓝 → 红）→ 肺静脉段（红）
        let pulmonary_artery = fraction_near(&circuit, Vec3::new(0.0, 0.80, 6.90));
        assert_eq!(circuit.route_at(pulmonary_artery), Route::Pulmonary);
        assert_eq!(circuit.oxygen_at(pulmonary_artery), 0.0);
        assert_eq!(
            blood_color(circuit.oxygen_at(pulmonary_artery)),
            COLOR_BLOOD_BLUE
        );

        let lung_mid = fraction_near(&circuit, Vec3::new(11.10, 0.00, 4.55));
        assert!((circuit.oxygen_at(lung_mid) - 0.5).abs() < 0.02);
        let lung_early = fraction_near(&circuit, Vec3::new(9.95, 0.05, 4.65));
        let lung_late = fraction_near(&circuit, Vec3::new(12.20, -0.05, 4.90));
        assert!(circuit.oxygen_at(lung_early) < circuit.oxygen_at(lung_mid));
        assert!(circuit.oxygen_at(lung_mid) < circuit.oxygen_at(lung_late));
        assert!(circuit.oxygen_at(lung_early) < 0.3);
        assert!(circuit.oxygen_at(lung_late) > 0.7);

        let pulmonary_vein = fraction_near(&circuit, Vec3::new(5.00, 0.40, 2.45));
        assert_eq!(circuit.route_at(pulmonary_vein), Route::Pulmonary);
        assert_eq!(circuit.oxygen_at(pulmonary_vein), 1.0);
        assert_eq!(
            blood_color(circuit.oxygen_at(pulmonary_vein)),
            COLOR_BLOOD_RED
        );

        // 主动脉段（红）→ 全身组织内渐变（红 → 蓝）→ 腔静脉段（蓝）
        let aorta = fraction_near(&circuit, Vec3::new(-2.40, 1.00, 5.00));
        assert_eq!(circuit.route_at(aorta), Route::Systemic);
        assert_eq!(circuit.oxygen_at(aorta), 1.0);
        let vena_cava = fraction_near(&circuit, Vec3::new(-6.40, 0.50, -5.00));
        assert_eq!(circuit.route_at(vena_cava), Route::Systemic);
        assert_eq!(circuit.oxygen_at(vena_cava), 0.0);
        assert_eq!(blood_color(circuit.oxygen_at(vena_cava)), COLOR_BLOOD_BLUE);

        let body_mid = fraction_near(&circuit, Vec3::new(-10.90, 0.00, -4.10));
        let body_early = fraction_near(&circuit, Vec3::new(-11.20, 0.00, -3.00));
        let body_late = fraction_near(&circuit, Vec3::new(-11.30, 0.00, -5.00));
        assert!((circuit.oxygen_at(body_mid) - 0.5).abs() < 0.02);
        assert!(circuit.oxygen_at(body_early) > circuit.oxygen_at(body_mid));
        assert!(circuit.oxygen_at(body_mid) > circuit.oxygen_at(body_late));

        // 两条房室短管（link）不在任何高亮路径里
        let ra_to_rv = fraction_near(&circuit, Vec3::new(-2.90, 0.0, 0.05));
        let la_to_lv = fraction_near(&circuit, Vec3::new(-1.10, 0.0, 0.05));
        assert_eq!(circuit.route_at(ra_to_rv), Route::Link);
        assert_eq!(circuit.route_at(la_to_lv), Route::Link);
        for s in [ra_to_rv, la_to_lv] {
            assert!(Mode::CycleAll.highlights(circuit.route_at(s)));
            assert!(!Mode::Pulmonary.highlights(circuit.route_at(s)));
            assert!(!Mode::Systemic.highlights(circuit.route_at(s)));
        }
        // 肺循环高亮只覆盖肺循环段，体循环高亮只覆盖体循环段
        assert!(Mode::Pulmonary.highlights(circuit.route_at(lung_mid)));
        assert!(!Mode::Pulmonary.highlights(circuit.route_at(aorta)));
        assert!(Mode::Systemic.highlights(circuit.route_at(aorta)));
        assert!(!Mode::Systemic.highlights(circuit.route_at(lung_mid)));
        assert!(!Mode::Pulmonary.highlights(Route::Link));
        assert!(!Mode::Systemic.highlights(Route::Link));
        assert!(Mode::CycleAll.highlights(Route::Link));
        assert!(Mode::CycleAll.highlights(Route::Pulmonary));
        assert!(Mode::CycleAll.highlights(Route::Systemic));
    }

    #[test]
    fn circuit_points_are_finite_and_continuous() {
        let circuit = Circuit::new();
        let mut previous = circuit.point_at(0.0);
        assert!(previous.is_finite());
        let steps = 2000;
        for step in 1..=steps {
            let s = step as f64 / steps as f64;
            let point = circuit.point_at(s);
            assert!(point.is_finite(), "s={s}");
            assert!(circuit.oxygen_at(s).is_finite());
            let jump = (point - previous).length();
            assert!(jump < 1.0, "s={s} 相邻点跳变 {jump}");
            previous = point;
        }
        // 回到起点
        let end = circuit.point_at(1.0);
        let start = circuit.point_at(0.0);
        assert!((end - start).length() < 1e-5, "s=1 回到 s=0");
        // 非有限/越界进度有兜底
        for s in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.3, 7.2] {
            let point = circuit.point_at(s);
            assert!(point.is_finite(), "s={s}");
            assert!(circuit.oxygen_at(s).is_finite());
            assert!((0.0..=1.0).contains(&circuit.oxygen_at(s)));
        }
        assert_eq!(circuit.point_at(f64::NAN), circuit.point_at(0.0));
    }

    #[test]
    fn blood_particles_are_evenly_spaced_deterministic_and_bounded() {
        let circuit = Circuit::new();
        let flow = flow_phase(0.37, 75.0);
        assert!(flow > 0.0 && flow < 1.0);
        // 48 颗均匀分布：偏移互不重复且首位相位对齐
        assert_eq!(BLOOD_PARTICLE_COUNT, 48);
        let offsets: Vec<f64> = (0..BLOOD_PARTICLE_COUNT).map(particle_offset).collect();
        for (i, offset) in offsets.iter().enumerate() {
            assert!((*offset - i as f64 / 48.0).abs() < 1e-12);
        }
        let mut fractions: Vec<f64> = (0..BLOOD_PARTICLE_COUNT)
            .map(|i| particle_loop_fraction(i, flow))
            .collect();
        fractions.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        for pair in fractions.windows(2) {
            assert!(pair[1] > pair[0]);
        }
        // 每颗球的位置与颜色都有限，且落在回路上
        let samples_a: Vec<(Vec3, Rgba)> = (0..BLOOD_PARTICLE_COUNT)
            .map(|i| {
                let s = particle_loop_fraction(i, flow);
                (circuit.point_at(s), blood_color(circuit.oxygen_at(s)))
            })
            .collect();
        let samples_b: Vec<(Vec3, Rgba)> = (0..BLOOD_PARTICLE_COUNT)
            .map(|i| {
                let s = particle_loop_fraction(i, flow);
                (circuit.point_at(s), blood_color(circuit.oxygen_at(s)))
            })
            .collect();
        assert_eq!(samples_a, samples_b, "粒子位置/颜色确定性");
        for (position, color) in &samples_a {
            assert!(position.is_finite());
            assert_eq!(color.a, 255);
            // 距回路折线非常近（由 point_at 直接生成，误差为 0）
            assert!((*position).is_finite());
        }
        // 流动：一个 step 后全部粒子沿回路前进相同进度
        let dt = 0.05;
        let next_flow = flow_phase(0.37 + dt, 75.0);
        let expected_advance = dt * 75.0 / 60.0 * 0.15;
        let mut min_distance = f32::INFINITY;
        for i in 0..BLOOD_PARTICLE_COUNT {
            let s_old = particle_loop_fraction(i, flow);
            let s_new = particle_loop_fraction(i, next_flow);
            let expected = wrap_unit(s_old + expected_advance);
            assert!((s_new - expected).abs() < 1e-12);
            let old_pos = circuit.point_at(s_old);
            let new_pos = circuit.point_at(s_new);
            min_distance = min_distance.min((new_pos - old_pos).length());
        }
        assert!(min_distance > 0.0, "粒子应随时间移动");
        // 周期性：流满整整一圈（1 / (rate/60*0.15) 秒）回到同一位置
        let loop_seconds = 60.0 / 75.0 / 0.15;
        let wrapped_flow = flow_phase(0.37 + loop_seconds, 75.0);
        assert!((wrapped_flow - flow).abs() < 1e-9);
        // 巨大时间 / 非有限时间不漂移、不爆炸
        let huge_flow = flow_phase(1e12, 75.0);
        assert!(huge_flow.is_finite() && (0.0..1.0).contains(&huge_flow));
        for i in 0..BLOOD_PARTICLE_COUNT {
            let s = particle_loop_fraction(i, huge_flow);
            assert!(circuit.point_at(s).is_finite());
        }
        let nan_flow = flow_phase(f64::NAN, 75.0);
        assert_eq!(nan_flow, 0.0);
        assert_eq!(particle_loop_fraction(5, f64::NAN), particle_offset(5));
    }

    #[test]
    fn reset_restores_mode_beat_and_times_but_keeps_rate() {
        let mut sim = make_sim();
        sim.param_set_mut()
            .set("heart_rate", 90.0)
            .expect("rate 90");
        sim.trigger_action("pulmonary").expect("pulmonary");
        sim.step(0.05);
        sim.trigger_action("beat").expect("pause");
        sim.step(0.05);
        assert!((sim.flow_time - 0.05).abs() < 1e-12, "暂停后动画时间冻结");
        assert_eq!(sim.mode, Mode::Pulmonary);
        assert!(!sim.heartbeat_on);

        sim.reset(123);
        assert_eq!(sim.time, 0.0);
        assert_eq!(sim.flow_time, 0.0);
        assert_eq!(sim.mode, Mode::CycleAll);
        assert!(sim.heartbeat_on);
        assert_eq!(sim.active_actions(), vec!["cycle_all", "beat"]);
        assert_eq!(sim.heart_rate(), 90.0, "reset 保留心率参数");
        assert_eq!(
            readout(&sim.output(), READOUT_CURRENT),
            "完整循环 (all) · 心率 90 次/分"
        );
        // reset 后重新开始：step 正常推进
        sim.step(0.05);
        assert!((sim.time - 0.05).abs() < 1e-12);
        assert!((sim.flow_time - 0.05).abs() < 1e-12);
    }

    #[test]
    fn step_ignores_invalid_dt_and_clamps_large_dt() {
        let mut sim = make_sim();
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, -0.5, -1e-9] {
            sim.step(bad);
        }
        assert_eq!(sim.time, 0.0);
        assert_eq!(sim.flow_time, 0.0);
        sim.step(1e9);
        assert!((sim.time - 0.05).abs() < 1e-12);
        assert!((sim.flow_time - 0.05).abs() < 1e-12);
        sim.step(0.02);
        assert!((sim.time - 0.07).abs() < 1e-12);
        assert!((sim.flow_time - 0.07).abs() < 1e-12);
        // 非有限 flow_time 输出仍安全
        sim.flow_time = f64::NAN;
        let output = sim.output();
        assert_eq!(
            readout(&output, READOUT_VALVES),
            format!("{}{}", VALVES_BASE, PHASE_SYSTOLE_SENTENCE)
        );
        sim.flow_time = f64::INFINITY;
        let output = sim.output();
        assert_eq!(
            readout(&output, READOUT_VALVES),
            format!("{}{}", VALVES_BASE, PHASE_SYSTOLE_SENTENCE)
        );
    }
}
