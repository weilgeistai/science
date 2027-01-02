//! Water filter: a four-layer gravity filter that turns dirty water into
//! clear (but not necessarily safe) water.
//!
//! Dirty water is poured into the top of a transparent 3D filter column and
//! passes through four layers from top to bottom: gravel (粗滤), quartz sand
//! (细滤), activated carbon (吸附) and an ultrafiltration membrane (精滤).
//! Each layer traps its own kind of contaminant, the readouts count how many
//! particles each layer has caught in the current batch, and clean water drips
//! into a beaker below. Selecting a layer button highlights that layer in the
//! main scene and enlarges it — together with its trapped contaminants — in
//! the inset close-up.
//!
//! The model (layers, selection, pause, actions, readouts) lives here; the
//! deterministic batch timeline and layout are in `batch.rs`, the 3D scene in
//! `scene.rs` and the inset close-up in `inset.rs`.

mod batch;
mod inset;
mod scene;

use crate::SimDescriptor;
use sci_core::{
    ActionSpec, CameraPreset, ParamSet, Readout, Scene3D, SimError, SimMetadata, SimOutput,
    Simulation, Subject, Vec3,
};

pub(crate) const METADATA: SimMetadata = SimMetadata {
    id: "water_filter",
    title: "滤水器 (Water Filter)",
    subject: Subject::Chemistry,
    branch: "水的净化 (Water Purification)",
    tags: &[
        "滤水器 (water filter)",
        "过滤 (filtration)",
        "活性炭 (activated carbon)",
        "水的净化 (water purification)",
    ],
    summary: "一杯脏水从上面倒进有 4 层滤料的透明滤水器：砾石 (gravel) 粗滤挡住树叶、树枝和大颗粒泥沙，石英砂 (sand) 细滤拦住细小泥沙和悬浮颗粒，活性炭 (activated carbon) 吸附色素、异味、余氯和部分有机物，超滤膜 (ultrafiltration membrane) 精滤挡住细菌、微生物和极细颗粒，最后从底部滴出清澈的净水。点左侧按钮可以放大看每一层挡住了什么，读数会实时统计每层拦截了多少污染物。",
    hint: "拖动旋转 3D 视角，看脏水从顶部流下、一层层被过滤，最后滴进下面的烧杯。点「砾石层 / 石英砂层 / 活性炭层 / 超滤膜层」按钮：选中的层会在主画面里高亮脉冲，右上角小窗放大显示这一层和它挡住的东西；再点一次取消选中，小窗恢复滤水器全景。点「重新过滤」重新倒一杯脏水，点「暂停动画」可以停下来仔细看水走到了哪一层。读数会实时显示每层拦截的数量；主画面右侧图例标出每种颜色小球分别是什么杂质（绿=树叶、深棕=树枝、棕=泥沙、品红/黄/青=色素、异味、余氯、亮绿双球=细菌、浅蓝白=干净水滴）。",
    note: "小知识：这个滤水器从上到下共 4 层，水靠重力往下流 (gravity downflow)：(1) 砾石/小卵石 (gravel) —— 粗滤，挡住树叶、树枝、大颗粒泥沙 (leaves, twigs, coarse debris)；(2) 石英砂 (fine sand) —— 细滤，拦住细小泥沙和悬浮颗粒 (fine sediment, suspended particles)；(3) 活性炭 (activated carbon) —— 吸附 (adsorption) 色素、异味、余氯和部分溶解有机物 (color, odor, chlorine, some dissolved organics)；(4) 超滤膜/蓬松棉 (ultrafiltration membrane / cotton) —— 精滤，挡住细菌、微生物和极细颗粒 (bacteria, microbes, very fine particles)，最后从底部流出清澈的水。注意：活性炭不是靠「用孔筛掉」脏东西，而是靠吸附 (adsorption)——污染物分子粘在活性炭巨大的内表面上。过滤后的水看起来清澈透明 (clear)，但可能还溶着滤网挡不住的盐类 (dissolved salts)，病毒 (viruses) 比细菌小得多：超滤膜的孔径约 0.01-0.1 微米，能挡住大部分细菌却挡不住溶解的离子和病毒（数字为示意），所以家用滤水壶过滤出来的水不能直接当安全饮用水，喝之前要煮沸 (boil before drinking) 或消毒；自来水厂还会用沉淀/混凝 (sedimentation/coagulation) 和消毒 (disinfection) 等多道工序。教学简化：滤柱是剖面示意，各层厚度、颗粒大小都被夸大（真实滤芯里石英砂和活性炭颗粒小得多、层更薄）；污染物颗粒的大小和颜色只是示意，不代表真实尺寸；活性炭吸附用粘在炭粒上的彩色小点表示；整批过滤动画压缩到约 24 秒并自动循环；不是真实滤芯的结构，也不是流体力学 (CFD) 模拟。",
    canvas_hint: "Shift/右键拖拽旋转视角 · 滚轮缩放 · 双击复位",
};

/// Catalog entry for the water filter simulation.
pub fn descriptor() -> SimDescriptor {
    SimDescriptor {
        metadata: METADATA,
        factory: || Box::new(WaterFilterSim::new()),
    }
}

const ACTION_RESTART: &str = "restart";
const ACTION_PAUSE: &str = "pause";

/// 出水结果读数的标签与文案（钉死）。
pub(crate) const OUTPUT_LABEL: &str = "出水结果 (output)";
pub(crate) const OUTPUT_VALUE: &str =
    "清澈透明 (clear)，但可能还有病毒和溶解盐，喝前要煮沸 (boil before drinking)";

const ACTION_RESTART_BUTTON: ActionSpec = ActionSpec {
    id: ACTION_RESTART,
    label: "重新过滤 (restart)",
    description: "把这一批水重置到 t=0，重新倒脏水并清零拦截计数（保留当前选中的过滤层和暂停状态）",
};

const ACTION_PAUSE_BUTTON: ActionSpec = ActionSpec {
    id: ACTION_PAUSE,
    label: "暂停动画 (pause)",
    description: "暂停过滤动画，方便观察水走到哪一层；再点一次继续",
};

const ACTION_RESUME_BUTTON: ActionSpec = ActionSpec {
    id: ACTION_PAUSE,
    label: "继续动画 (play)",
    description: "继续播放过滤动画",
};

/// 滤水器的 4 个过滤层，按水从上到下的顺序排列。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    /// 砾石/小卵石层：粗滤，挡住树叶、树枝、大颗粒泥沙。
    Gravel,
    /// 石英砂层：细滤，拦住细小泥沙、悬浮颗粒。
    Sand,
    /// 活性炭层：吸附色素、异味、余氯和部分有机物。
    Carbon,
    /// 超滤膜/蓬松棉层：精滤，挡住细菌、微生物、极细颗粒。
    Membrane,
}

impl Layer {
    /// 从上到下的全部 4 层。
    pub(crate) const ALL: [Layer; 4] = [Layer::Gravel, Layer::Sand, Layer::Carbon, Layer::Membrane];

    /// 稳定动作 id（也是 `active_actions()` 里的 id）。
    pub(crate) const fn action_id(self) -> &'static str {
        match self {
            Layer::Gravel => "gravel",
            Layer::Sand => "sand",
            Layer::Carbon => "carbon",
            Layer::Membrane => "membrane",
        }
    }

    /// 根据动作 id 查找过滤层。
    pub(crate) fn from_action_id(id: &str) -> Option<Self> {
        Layer::ALL.into_iter().find(|layer| layer.action_id() == id)
    }

    /// 名称（读数标签与特写标签）：中文 + 英文括号。
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Layer::Gravel => "砾石层 (gravel)",
            Layer::Sand => "石英砂层 (sand)",
            Layer::Carbon => "活性炭层 (carbon)",
            Layer::Membrane => "超滤膜层 (membrane)",
        }
    }

    /// 左侧按钮文案（过滤方式 + 英文）。
    pub(crate) const fn button_label(self) -> &'static str {
        match self {
            Layer::Gravel => "砾石层 · 粗滤 (gravel)",
            Layer::Sand => "石英砂层 · 细滤 (sand)",
            Layer::Carbon => "活性炭层 · 吸附 (carbon)",
            Layer::Membrane => "超滤膜层 · 精滤 (membrane)",
        }
    }

    /// 主场景里的层名标签。
    pub(crate) const fn scene_label(self) -> &'static str {
        match self {
            Layer::Gravel => "砾石 · 粗滤 (gravel)",
            Layer::Sand => "石英砂 · 细滤 (sand)",
            Layer::Carbon => "活性炭 · 吸附 (carbon)",
            Layer::Membrane => "超滤膜 · 精滤 (membrane)",
        }
    }

    /// 这一层挡住什么（读数里的完整短句）。
    pub(crate) const fn removes(self) -> &'static str {
        match self {
            Layer::Gravel => "挡住树叶、树枝、大颗粒泥沙",
            Layer::Sand => "拦住细小泥沙、悬浮颗粒",
            Layer::Carbon => "吸附色素、异味、余氯、部分有机物",
            Layer::Membrane => "挡住细菌、微生物、极细颗粒",
        }
    }

    /// 这一层挡住什么（更短的名词短语，特写说明用）。
    pub(crate) const fn removes_short(self) -> &'static str {
        match self {
            Layer::Gravel => "树叶、树枝、大颗粒泥沙",
            Layer::Sand => "细小泥沙、悬浮颗粒",
            Layer::Carbon => "色素、异味、余氯、部分有机物",
            Layer::Membrane => "细菌、微生物、极细颗粒",
        }
    }

    /// 计数动词：活性炭是「吸附」，其余三层是「拦截」。
    pub(crate) const fn verb(self) -> &'static str {
        match self {
            Layer::Gravel | Layer::Sand | Layer::Membrane => "已拦截",
            Layer::Carbon => "已吸附",
        }
    }

    /// 每批水被这一层截留 / 吸附的污染物总数。
    pub(crate) const fn total(self) -> usize {
        match self {
            Layer::Gravel => 3,
            Layer::Sand => 8,
            Layer::Carbon => 6,
            Layer::Membrane => 4,
        }
    }

    /// 完整描述（按钮 tooltip）。
    pub(crate) const fn description(self) -> &'static str {
        match self {
            Layer::Gravel => "粗滤：挡住树叶、树枝、大颗粒泥沙 (leaves, twigs, coarse debris)",
            Layer::Sand => "细滤：拦住细小泥沙和悬浮颗粒 (fine sediment, suspended particles)",
            Layer::Carbon => {
                "吸附 (adsorption)：吸附色素、异味、余氯和部分溶解有机物 (color, odor, chlorine, some dissolved organics)"
            }
            Layer::Membrane => {
                "精滤：挡住细菌、微生物和极细颗粒 (bacteria, microbes, very fine particles)"
            }
        }
    }

    /// 层的代表色（高亮环、特写标签等）。
    pub(crate) const fn color(self) -> sci_core::Rgba {
        match self {
            Layer::Gravel => sci_core::Rgba::rgb(148, 163, 184),
            Layer::Sand => sci_core::Rgba::rgb(245, 158, 11),
            Layer::Carbon => sci_core::Rgba::rgb(71, 85, 105),
            Layer::Membrane => sci_core::Rgba::rgb(56, 189, 248),
        }
    }

    /// 读数文字：`<挡住什么>（已拦截/已吸附 X/N）`。
    pub(crate) fn readout_value(self, captured: usize) -> String {
        format!(
            "{}（{} {}/{}）",
            self.removes(),
            self.verb(),
            captured,
            self.total()
        )
    }

    const fn action(self) -> ActionSpec {
        ActionSpec {
            id: self.action_id(),
            label: self.button_label(),
            description: self.description(),
        }
    }
}

const ACTIONS_RUNNING: [ActionSpec; 6] = [
    Layer::Gravel.action(),
    Layer::Sand.action(),
    Layer::Carbon.action(),
    Layer::Membrane.action(),
    ACTION_RESTART_BUTTON,
    ACTION_PAUSE_BUTTON,
];

const ACTIONS_PAUSED: [ActionSpec; 6] = [
    Layer::Gravel.action(),
    Layer::Sand.action(),
    Layer::Carbon.action(),
    Layer::Membrane.action(),
    ACTION_RESTART_BUTTON,
    ACTION_RESUME_BUTTON,
];

/// 滤水器模拟。
pub struct WaterFilterSim {
    params: ParamSet,
    pub(crate) time: f64,
    pub(crate) selected: Option<Layer>,
    pub(crate) paused: bool,
}

impl Default for WaterFilterSim {
    fn default() -> Self {
        Self::new()
    }
}

impl WaterFilterSim {
    /// 创建默认模拟：时间 0、未选中任何层、动画播放中。
    pub fn new() -> Self {
        Self {
            params: ParamSet::new(Vec::new()).unwrap_or_default(),
            time: 0.0,
            selected: None,
            paused: false,
        }
    }

    fn readouts(&self) -> Vec<Readout> {
        let layout = batch::layout();
        let t = batch::cycle_time(self.time);
        let mut readouts: Vec<Readout> = Layer::ALL
            .iter()
            .map(|layer| Readout {
                label: layer.name().to_owned(),
                value: layer.readout_value(layout.captured_count(*layer, t)),
            })
            .collect();
        readouts.push(Readout {
            label: OUTPUT_LABEL.to_owned(),
            value: OUTPUT_VALUE.to_owned(),
        });
        readouts
    }
}

impl Simulation for WaterFilterSim {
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
        self.selected = None;
        self.paused = false;
    }

    fn step(&mut self, dt: f64) {
        if self.paused || !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let dt = dt.min(0.05);
        self.time += dt;
        if !self.time.is_finite() {
            self.time = 0.0;
        } else {
            self.time = self.time.rem_euclid(batch::CYCLE_SECS);
        }
    }

    fn output(&self) -> SimOutput {
        let mut scene = Scene3D::default();
        scene::add_filter_scene(self, &mut scene);
        SimOutput {
            scene,
            inset: Some(inset::build_inset(self)),
            chart: None,
            histogram: None,
            panels: Vec::new(),
            readouts: self.readouts(),
        }
    }

    fn actions(&self) -> &[ActionSpec] {
        if self.paused {
            &ACTIONS_PAUSED
        } else {
            &ACTIONS_RUNNING
        }
    }

    fn trigger_action(&mut self, id: &str) -> Result<(), SimError> {
        if let Some(layer) = Layer::from_action_id(id) {
            self.selected = if self.selected == Some(layer) {
                None
            } else {
                Some(layer)
            };
            return Ok(());
        }
        if id == ACTION_RESTART {
            self.time = 0.0;
            return Ok(());
        }
        if id == ACTION_PAUSE {
            self.paused = !self.paused;
            return Ok(());
        }
        Err(SimError::UnknownAction(id.to_owned()))
    }

    fn active_actions(&self) -> Vec<&'static str> {
        let mut active = Vec::new();
        if let Some(layer) = self.selected {
            active.push(layer.action_id());
        }
        if self.paused {
            active.push(ACTION_PAUSE);
        }
        active
    }

    fn initial_view(&self) -> Option<CameraPreset> {
        Some(CameraPreset {
            yaw: 0.5,
            pitch: 0.3,
            distance: 42.0,
            target: Vec3::new(0.0, 0.0, 0.5),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::water_filter::batch::{
        ADSORBATE_COLORS, BEAKER_WATER_MAX_Z, BEAKER_WATER_MIN_Z, CARBON_SPAWNS,
        CLEAN_DROPLET_COUNT, CLEAN_END_Z, CLEAN_FIRST_SPAWN, CLEAN_SPAWN_INTERVAL,
        CLEAN_TRAVEL_SECS, CYCLE_SECS, DEBRIS_COLORS, DIRTY_POUR_SECS, FALL_SPEED, GERM_COLORS,
        GRAVEL_SPAWNS, INLET_Z, MEMBRANE_SPAWNS, SAND_SPAWNS, SILT_COLORS, beaker_fill,
        beaker_water_level, capture_z, clean_droplet_position, clean_droplet_progress,
        contaminant_position, cycle_time, dirty_pool_alpha, layer_band, layout,
    };
    use sci_core::Simulation;

    fn make_sim() -> WaterFilterSim {
        let mut sim = WaterFilterSim::new();
        sim.reset(7);
        sim
    }

    fn move_sim(sim: &mut WaterFilterSim, seconds: f64) {
        let mut left = seconds;
        while left > 1e-12 {
            let dt = left.min(0.05);
            sim.step(dt);
            left -= dt;
        }
    }

    fn readout<'a>(output: &'a SimOutput, label: &str) -> &'a str {
        output
            .readouts
            .iter()
            .find(|r| r.label == label)
            .map(|r| r.value.as_str())
            .unwrap_or("<missing>")
    }

    const GRAVEL_LABEL: &str = "砾石层 (gravel)";
    const SAND_LABEL: &str = "石英砂层 (sand)";
    const CARBON_LABEL: &str = "活性炭层 (carbon)";
    const MEMBRANE_LABEL: &str = "超滤膜层 (membrane)";

    const GRAVEL_ZERO: &str = "挡住树叶、树枝、大颗粒泥沙（已拦截 0/3）";
    const SAND_ZERO: &str = "拦住细小泥沙、悬浮颗粒（已拦截 0/8）";
    const CARBON_ZERO: &str = "吸附色素、异味、余氯、部分有机物（已吸附 0/6）";
    const MEMBRANE_ZERO: &str = "挡住细菌、微生物、极细颗粒（已拦截 0/4）";

    const GRAVEL_FULL: &str = "挡住树叶、树枝、大颗粒泥沙（已拦截 3/3）";
    const SAND_FULL: &str = "拦住细小泥沙、悬浮颗粒（已拦截 8/8）";
    const CARBON_FULL: &str = "吸附色素、异味、余氯、部分有机物（已吸附 6/6）";
    const MEMBRANE_FULL: &str = "挡住细菌、微生物、极细颗粒（已拦截 4/4）";

    #[test]
    fn metadata_initial_view_and_descriptor_match_the_plan() {
        let sim = make_sim();
        let metadata = sim.metadata();
        assert_eq!(metadata, METADATA);
        assert_eq!(metadata.id, "water_filter");
        assert_eq!(metadata.title, "滤水器 (Water Filter)");
        assert_eq!(metadata.subject, Subject::Chemistry);
        assert_eq!(metadata.branch, "水的净化 (Water Purification)");
        assert_eq!(
            metadata.tags,
            &[
                "滤水器 (water filter)",
                "过滤 (filtration)",
                "活性炭 (activated carbon)",
                "水的净化 (water purification)",
            ]
        );
        assert!(metadata.summary.contains("砾石"));
        assert!(metadata.summary.contains("石英砂"));
        assert!(metadata.summary.contains("活性炭"));
        assert!(metadata.summary.contains("超滤膜"));
        assert!(metadata.summary.contains("清澈"));
        assert!(metadata.hint.contains("砾石层"));
        assert!(metadata.hint.contains("放大"));
        assert!(metadata.hint.contains("暂停动画"));
        for needle in [
            "教学简化",
            "砾石",
            "粗滤",
            "石英砂",
            "细滤",
            "活性炭",
            "吸附",
            "超滤膜",
            "精滤",
            "煮沸",
            "病毒",
            "溶解",
            "沉淀",
            "消毒",
            "0.01-0.1 微米",
            "24 秒",
        ] {
            assert!(metadata.note.contains(needle), "note 缺少 {needle}");
        }
        // No superscript minus (not in the font stack).
        for text in [
            metadata.title,
            metadata.branch,
            metadata.summary,
            metadata.hint,
            metadata.note,
            metadata.canvas_hint,
        ] {
            assert!(!text.contains('⁻'), "不应出现上标负号: {text}");
        }
        assert!(metadata.canvas_hint.contains("旋转视角"));

        let view = sim.initial_view().expect("initial view");
        assert!((view.yaw - 0.5).abs() < 1e-6, "yaw {}", view.yaw);
        assert!((view.pitch - 0.3).abs() < 1e-6, "pitch {}", view.pitch);
        assert!(
            (view.distance - 42.0).abs() < 1e-6,
            "distance {}",
            view.distance
        );
        assert_eq!(view.target, Vec3::new(0.0, 0.0, 0.5));
        assert!((0.45..=0.6).contains(&view.yaw));
        assert!((0.25..=0.35).contains(&view.pitch));
        assert!((38.0..=46.0).contains(&view.distance));

        let entry = descriptor();
        assert_eq!(entry.metadata, METADATA);
        let fresh = (entry.factory)();
        assert_eq!(fresh.metadata(), METADATA);
        let output = fresh.output();
        assert_eq!(output.readouts.len(), 5);
        assert!(!output.scene.spheres.is_empty());
        assert!(output.inset.is_some());
        assert_eq!(output.chart, None);
        assert_eq!(output.histogram, None);
        assert!(output.panels.is_empty());
    }

    #[test]
    fn default_readouts_actions_and_output_shape() {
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
                (GRAVEL_LABEL, GRAVEL_ZERO),
                (SAND_LABEL, SAND_ZERO),
                (CARBON_LABEL, CARBON_ZERO),
                (MEMBRANE_LABEL, MEMBRANE_ZERO),
                (OUTPUT_LABEL, OUTPUT_VALUE),
            ]
        );
        assert!(OUTPUT_VALUE.contains("清澈透明 (clear)"));
        assert!(OUTPUT_VALUE.contains("溶解盐"));
        assert!(OUTPUT_VALUE.contains("病毒"));
        assert!(OUTPUT_VALUE.contains("煮沸"));
        assert!(sim.param_set().specs().is_empty());
        assert_eq!(sim.time, 0.0);
        assert_eq!(sim.selected, None);
        assert!(!sim.paused);
        assert!(sim.active_actions().is_empty());

        assert_eq!(sim.actions().len(), 6);
        let ids: Vec<&str> = sim.actions().iter().map(|a| a.id).collect();
        assert_eq!(
            ids,
            vec!["gravel", "sand", "carbon", "membrane", "restart", "pause"]
        );
        let labels: Vec<&str> = sim.actions().iter().map(|a| a.label).collect();
        assert_eq!(
            labels,
            vec![
                "砾石层 · 粗滤 (gravel)",
                "石英砂层 · 细滤 (sand)",
                "活性炭层 · 吸附 (carbon)",
                "超滤膜层 · 精滤 (membrane)",
                "重新过滤 (restart)",
                "暂停动画 (pause)",
            ]
        );
        for action in sim.actions() {
            assert!(!action.description.is_empty(), "{} 缺少描述", action.id);
        }
        let mut expected_scene = Scene3D::default();
        scene::add_filter_scene(&sim, &mut expected_scene);
        assert_eq!(output.scene, expected_scene);
        assert_eq!(output.inset, Some(inset::build_inset(&sim)));
        assert_eq!(output.chart, None);
        assert_eq!(output.histogram, None);
        assert!(output.panels.is_empty());
    }

    #[test]
    fn four_layers_are_pinned_top_to_bottom() {
        const EXPECTED: [(&str, &str, &str, &str, &str, &str, usize); 4] = [
            (
                "gravel",
                "砾石层 (gravel)",
                "砾石层 · 粗滤 (gravel)",
                "砾石 · 粗滤 (gravel)",
                "挡住树叶、树枝、大颗粒泥沙",
                "树叶、树枝、大颗粒泥沙",
                3,
            ),
            (
                "sand",
                "石英砂层 (sand)",
                "石英砂层 · 细滤 (sand)",
                "石英砂 · 细滤 (sand)",
                "拦住细小泥沙、悬浮颗粒",
                "细小泥沙、悬浮颗粒",
                8,
            ),
            (
                "carbon",
                "活性炭层 (carbon)",
                "活性炭层 · 吸附 (carbon)",
                "活性炭 · 吸附 (carbon)",
                "吸附色素、异味、余氯、部分有机物",
                "色素、异味、余氯、部分有机物",
                6,
            ),
            (
                "membrane",
                "超滤膜层 (membrane)",
                "超滤膜层 · 精滤 (membrane)",
                "超滤膜 · 精滤 (membrane)",
                "挡住细菌、微生物、极细颗粒",
                "细菌、微生物、极细颗粒",
                4,
            ),
        ];
        let mut colors = Vec::new();
        for (layer, (id, name, button, scene_label, removes, short, total)) in
            Layer::ALL.into_iter().zip(EXPECTED)
        {
            assert_eq!(layer.action_id(), id);
            assert_eq!(layer.name(), name);
            assert_eq!(layer.button_label(), button);
            assert_eq!(layer.scene_label(), scene_label);
            assert_eq!(layer.removes(), removes);
            assert_eq!(layer.removes_short(), short);
            assert_eq!(layer.total(), total);
            assert_eq!(Layer::from_action_id(id), Some(layer));
            assert!(!layer.description().is_empty());
            assert!(
                layer.description().contains('('),
                "{} 描述应有英文括号",
                layer.name()
            );
            colors.push(layer.color());
        }
        for i in 0..colors.len() {
            for j in (i + 1)..colors.len() {
                assert_ne!(colors[i], colors[j], "层颜色应互不相同");
            }
        }
        assert_eq!(Layer::from_action_id("nope"), None);
        assert_eq!(
            Layer::Gravel.readout_value(0),
            "挡住树叶、树枝、大颗粒泥沙（已拦截 0/3）"
        );
        assert_eq!(
            Layer::Carbon.readout_value(6),
            "吸附色素、异味、余氯、部分有机物（已吸附 6/6）"
        );
        assert_eq!(Layer::Gravel.verb(), "已拦截");
        assert_eq!(Layer::Sand.verb(), "已拦截");
        assert_eq!(Layer::Carbon.verb(), "已吸附");
        assert_eq!(Layer::Membrane.verb(), "已拦截");
    }

    #[test]
    fn layer_buttons_select_toggle_and_switch() {
        let mut sim = make_sim();
        for layer in Layer::ALL {
            sim.trigger_action(layer.action_id()).expect("select layer");
            assert_eq!(sim.selected, Some(layer));
            assert_eq!(sim.active_actions(), vec![layer.action_id()]);
            // 选中层不影响读数。
            let output = sim.output();
            assert_eq!(readout(&output, GRAVEL_LABEL), GRAVEL_ZERO);
            // 点已选中的层再次取消。
            sim.trigger_action(layer.action_id()).expect("toggle off");
            assert_eq!(sim.selected, None);
            assert!(sim.active_actions().is_empty());
        }
        // 直接点另一层会切换选中。
        sim.trigger_action("gravel").expect("gravel");
        sim.trigger_action("membrane").expect("membrane");
        assert_eq!(sim.selected, Some(Layer::Membrane));
        assert_eq!(sim.active_actions(), vec!["membrane"]);
        // 暂停时 active_actions：选中层在前，pause 在后。
        sim.trigger_action("carbon").expect("carbon");
        sim.trigger_action("pause").expect("pause");
        assert_eq!(sim.active_actions(), vec!["carbon", "pause"]);
        sim.trigger_action("carbon").expect("toggle carbon off");
        assert_eq!(sim.active_actions(), vec!["pause"]);
    }

    #[test]
    fn readouts_count_progressively_to_full_by_twelve_seconds() {
        let mut sim = make_sim();
        // t = 1.2 s：只有第一件砾石杂物被挡住。
        move_sim(&mut sim, 1.2);
        let output = sim.output();
        assert_eq!(
            readout(&output, GRAVEL_LABEL),
            "挡住树叶、树枝、大颗粒泥沙（已拦截 1/3）"
        );
        assert_eq!(readout(&output, SAND_LABEL), SAND_ZERO);
        assert_eq!(readout(&output, CARBON_LABEL), CARBON_ZERO);
        assert_eq!(readout(&output, MEMBRANE_LABEL), MEMBRANE_ZERO);

        // t = 3.0 s：砾石 3/3，石英砂 2/8。
        move_sim(&mut sim, 1.8);
        let output = sim.output();
        assert_eq!(readout(&output, GRAVEL_LABEL), GRAVEL_FULL);
        assert_eq!(
            readout(&output, SAND_LABEL),
            "拦住细小泥沙、悬浮颗粒（已拦截 2/8）"
        );
        assert_eq!(readout(&output, CARBON_LABEL), CARBON_ZERO);
        assert_eq!(readout(&output, MEMBRANE_LABEL), MEMBRANE_ZERO);

        // t = 7.0 s：活性炭已全部吸附，超滤膜挡到第 2 个。
        move_sim(&mut sim, 4.0);
        let output = sim.output();
        assert_eq!(readout(&output, GRAVEL_LABEL), GRAVEL_FULL);
        assert_eq!(readout(&output, SAND_LABEL), SAND_FULL);
        assert_eq!(readout(&output, CARBON_LABEL), CARBON_FULL);
        assert_eq!(
            readout(&output, MEMBRANE_LABEL),
            "挡住细菌、微生物、极细颗粒（已拦截 2/4）"
        );

        // t = 12 s：全部拦截完成，出水结果文案不变。
        move_sim(&mut sim, 5.0);
        let output = sim.output();
        assert_eq!(readout(&output, GRAVEL_LABEL), GRAVEL_FULL);
        assert_eq!(readout(&output, SAND_LABEL), SAND_FULL);
        assert_eq!(readout(&output, CARBON_LABEL), CARBON_FULL);
        assert_eq!(readout(&output, MEMBRANE_LABEL), MEMBRANE_FULL);
        assert_eq!(readout(&output, OUTPUT_LABEL), OUTPUT_VALUE);
        assert_eq!(output.readouts.len(), 5);

        // 读数与 batch 里的计数一致。
        let layout = layout();
        let t = cycle_time(sim.time);
        for layer in Layer::ALL {
            assert_eq!(layout.captured_count(layer, t), layer.total());
        }
    }

    #[test]
    fn restart_resets_batch_time_and_counts_keeping_selection_and_pause() {
        let mut sim = make_sim();
        sim.trigger_action("carbon").expect("select carbon");
        move_sim(&mut sim, 12.0);
        assert!((sim.time - 12.0).abs() < 1e-6);
        assert_eq!(readout(&sim.output(), CARBON_LABEL), CARBON_FULL);

        sim.trigger_action("pause").expect("pause");
        sim.trigger_action("restart").expect("restart");
        assert_eq!(sim.time, 0.0);
        assert_eq!(sim.selected, Some(Layer::Carbon));
        assert!(sim.paused);
        assert_eq!(sim.active_actions(), vec!["carbon", "pause"]);
        assert_eq!(sim.actions()[5].label, "继续动画 (play)");
        let output = sim.output();
        assert_eq!(readout(&output, GRAVEL_LABEL), GRAVEL_ZERO);
        assert_eq!(readout(&output, SAND_LABEL), SAND_ZERO);
        assert_eq!(readout(&output, CARBON_LABEL), CARBON_ZERO);
        assert_eq!(readout(&output, MEMBRANE_LABEL), MEMBRANE_ZERO);
        // 暂停状态下重新过滤仍停在 t=0。
        sim.step(0.05);
        assert_eq!(sim.time, 0.0);

        // 运行状态下 restart 也不清选中、不改变暂停标志。
        sim.trigger_action("pause").expect("resume");
        move_sim(&mut sim, 15.0);
        assert_eq!(readout(&sim.output(), GRAVEL_LABEL), GRAVEL_FULL);
        sim.trigger_action("restart").expect("restart again");
        assert_eq!(sim.time, 0.0);
        assert_eq!(sim.selected, Some(Layer::Carbon));
        assert!(!sim.paused);
        assert_eq!(sim.active_actions(), vec!["carbon"]);
        assert_eq!(readout(&sim.output(), GRAVEL_LABEL), GRAVEL_ZERO);
    }

    #[test]
    fn pause_toggles_label_freezes_time_and_orders_active_actions() {
        let mut sim = make_sim();
        assert_eq!(sim.actions()[5].id, "pause");
        assert_eq!(sim.actions()[5].label, "暂停动画 (pause)");

        sim.trigger_action("sand").expect("select sand");
        sim.trigger_action("pause").expect("pause");
        assert!(sim.paused);
        assert_eq!(sim.actions()[5].id, "pause");
        assert_eq!(sim.actions()[5].label, "继续动画 (play)");
        assert_eq!(sim.active_actions(), vec!["sand", "pause"]);
        for _ in 0..40 {
            sim.step(0.05);
        }
        assert_eq!(sim.time, 0.0);
        assert_eq!(readout(&sim.output(), SAND_LABEL), SAND_ZERO);
        // 暂停时其它按钮仍可操作：选层、restart 都有效。
        sim.trigger_action("membrane").expect("select membrane");
        assert_eq!(sim.active_actions(), vec!["membrane", "pause"]);

        sim.trigger_action("pause").expect("resume");
        assert!(!sim.paused);
        assert_eq!(sim.actions()[5].label, "暂停动画 (pause)");
        assert_eq!(sim.active_actions(), vec!["membrane"]);
        sim.step(0.05);
        assert!((sim.time - 0.05).abs() < 1e-12);
    }

    #[test]
    fn unknown_action_is_rejected_without_mutating_state() {
        let mut sim = make_sim();
        sim.trigger_action("gravel").expect("select gravel");
        sim.trigger_action("pause").expect("pause");
        for id in ["nope", "gravel ", "restart_all", "GRAVEL"] {
            assert!(
                matches!(sim.trigger_action(id), Err(SimError::UnknownAction(message)) if message == id),
                "应拒绝未知动作 {id}"
            );
        }
        assert_eq!(sim.selected, Some(Layer::Gravel));
        assert!(sim.paused);
        assert_eq!(sim.time, 0.0);
        assert_eq!(sim.active_actions(), vec!["gravel", "pause"]);
    }

    #[test]
    fn step_clamps_dt_and_ignores_bad_values() {
        let mut sim = make_sim();
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, -0.5] {
            sim.step(bad);
        }
        assert_eq!(sim.time, 0.0);
        sim.step(1e9);
        assert!((sim.time - 0.05).abs() < 1e-12);
        sim.step(0.02);
        assert!((sim.time - 0.07).abs() < 1e-12);
        sim.step(f64::MAX);
        assert!((sim.time - 0.12).abs() < 1e-12);
        // 时间始终有限。
        assert!(sim.time.is_finite());
        // 暂停后 step 完全冻结。
        sim.trigger_action("pause").expect("pause");
        sim.step(0.05);
        assert!((sim.time - 0.12).abs() < 1e-12);
        sim.trigger_action("pause").expect("resume");
        sim.step(0.05);
        assert!((sim.time - 0.17).abs() < 1e-12);
    }

    #[test]
    fn cycle_wraps_at_24_seconds_and_resets_counts() {
        let mut sim = make_sim();
        move_sim(&mut sim, 12.0);
        assert_eq!(readout(&sim.output(), GRAVEL_LABEL), GRAVEL_FULL);
        assert_eq!(readout(&sim.output(), MEMBRANE_LABEL), MEMBRANE_FULL);
        // 到 23.95 s 仍然全部拦截。
        move_sim(&mut sim, 11.95);
        assert!((sim.time - 23.95).abs() < 1e-6, "time {}", sim.time);
        assert_eq!(readout(&sim.output(), MEMBRANE_LABEL), MEMBRANE_FULL);
        // 再走一步（+0.05 s）越过 24 s：循环回到开头，计数清零。
        sim.step(0.05);
        assert!(
            sim.time < 1e-6 || (sim.time - CYCLE_SECS).abs() < 1e-6,
            "time {}",
            sim.time
        );
        let output = sim.output();
        assert_eq!(readout(&output, GRAVEL_LABEL), GRAVEL_ZERO);
        assert_eq!(readout(&output, SAND_LABEL), SAND_ZERO);
        assert_eq!(readout(&output, CARBON_LABEL), CARBON_ZERO);
        assert_eq!(readout(&output, MEMBRANE_LABEL), MEMBRANE_ZERO);

        // 直接设置时间：24.0 等价于 0；24.5 等价于 0.5；36 与 12 相同。
        let mut direct = make_sim();
        direct.time = 24.0;
        assert_eq!(readout(&direct.output(), GRAVEL_LABEL), GRAVEL_ZERO);
        direct.time = 24.5;
        let half = direct.output();
        direct.time = 0.5;
        let half_wrapped = direct.output();
        assert_eq!(half.readouts, half_wrapped.readouts);
        direct.time = 36.0;
        assert_eq!(readout(&direct.output(), MEMBRANE_LABEL), MEMBRANE_FULL);
        direct.time = 48.0 + 12.0;
        assert_eq!(readout(&direct.output(), CARBON_LABEL), CARBON_FULL);

        // 非有限时间不崩溃，按周期起点处理。
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            direct.time = bad;
            let output = direct.output();
            assert_eq!(readout(&output, GRAVEL_LABEL), GRAVEL_ZERO);
            assert_eq!(readout(&output, CARBON_LABEL), CARBON_ZERO);
            assert_eq!(readout(&output, MEMBRANE_LABEL), MEMBRANE_ZERO);
        }
    }

    #[test]
    fn reset_clears_time_selection_and_pause() {
        let mut sim = make_sim();
        sim.trigger_action("plant").ok();
        sim.trigger_action("sand").expect("select sand");
        sim.trigger_action("pause").expect("pause");
        move_sim(&mut sim, 2.0);
        sim.trigger_action("pause").expect("resume");
        move_sim(&mut sim, 10.0);
        assert_eq!(readout(&sim.output(), SAND_LABEL), SAND_FULL);

        sim.trigger_action("pause").expect("pause");
        sim.reset(99);
        assert_eq!(sim.time, 0.0);
        assert_eq!(sim.selected, None);
        assert!(!sim.paused);
        assert!(sim.active_actions().is_empty());
        assert_eq!(sim.actions()[5].label, "暂停动画 (pause)");
        let output = sim.output();
        assert_eq!(readout(&output, GRAVEL_LABEL), GRAVEL_ZERO);
        assert_eq!(readout(&output, SAND_LABEL), SAND_ZERO);
        assert_eq!(readout(&output, CARBON_LABEL), CARBON_ZERO);
        assert_eq!(readout(&output, MEMBRANE_LABEL), MEMBRANE_ZERO);

        sim.reset(0);
        assert_eq!(sim.time, 0.0);
        assert_eq!(sim.selected, None);
        assert!(!sim.paused);
        sim.step(f64::MAX);
        assert!((sim.time - 0.05).abs() < 1e-12);
    }

    #[test]
    fn capture_timeline_is_pinned_monotonic_and_deterministic() {
        let data = layout();
        let layout = data;
        assert_eq!(layout.contaminants.len(), 3 + 8 + 6 + 4);
        for (layer, expected) in [
            (Layer::Gravel, 3usize),
            (Layer::Sand, 8),
            (Layer::Carbon, 6),
            (Layer::Membrane, 4),
        ] {
            assert_eq!(layer.total(), expected);
            let count = layout.contaminants_of(layer).count();
            assert_eq!(count, expected, "{} 污染物数量", layer.name());
            let spawns: &[f64] = match layer {
                Layer::Gravel => &GRAVEL_SPAWNS,
                Layer::Sand => &SAND_SPAWNS,
                Layer::Carbon => &CARBON_SPAWNS,
                Layer::Membrane => &MEMBRANE_SPAWNS,
            };
            assert_eq!(count, spawns.len());
        }
        assert_eq!(
            layout
                .contaminants_of(Layer::Gravel)
                .next()
                .map(|c| c.shape),
            Some(crate::water_filter::batch::ContaminantShape::Leaf)
        );
        let debris_shapes: Vec<_> = layout
            .contaminants_of(Layer::Gravel)
            .map(|c| c.shape)
            .collect();
        use crate::water_filter::batch::ContaminantShape::*;
        assert_eq!(debris_shapes, vec![Leaf, Twig, Chunk]);
        assert!(
            layout
                .contaminants_of(Layer::Gravel)
                .zip(DEBRIS_COLORS)
                .all(|(c, color)| c.color == color)
        );
        for (c, color) in layout
            .contaminants_of(Layer::Sand)
            .zip(SILT_COLORS.iter().cycle())
        {
            assert_eq!(c.shape, Silt);
            assert_eq!(c.color, *color);
        }
        for (c, color) in layout
            .contaminants_of(Layer::Carbon)
            .zip(ADSORBATE_COLORS.iter().cycle())
        {
            assert_eq!(c.shape, Dot);
            assert_eq!(c.color, *color);
        }
        for (c, color) in layout.contaminants_of(Layer::Membrane).zip(GERM_COLORS) {
            assert_eq!(c.shape, Germ);
            assert_eq!(c.color, color);
        }

        // 生成时刻在 0..=4 s 内交错；截留时刻全局严格递增；8 s 前全部截留完。
        let mut previous_capture = 0.0_f64;
        for c in &layout.contaminants {
            assert!(
                (0.0..=4.0).contains(&c.spawn_time),
                "spawn {}",
                c.spawn_time
            );
            assert!(c.capture_time > c.spawn_time);
            let expected_travel = (INLET_Z - capture_z(c.layer)) / FALL_SPEED;
            assert!(((c.capture_time - c.spawn_time) - f64::from(expected_travel)).abs() < 1e-9);
            assert!(
                c.capture_time > previous_capture,
                "截留时刻应递增: {} <= {}",
                c.capture_time,
                previous_capture
            );
            previous_capture = c.capture_time;
            assert!(c.capture_time < 8.0, "截留太晚 {}", c.capture_time);
            // 截留位置在对应层的区间里，且在柱半径内。
            let (lo, hi) = layer_band(c.layer);
            assert!(
                c.capture.z >= lo && c.capture.z <= hi,
                "{} 截留 z={} 不在 [{lo}, {hi}]",
                c.layer.name(),
                c.capture.z
            );
            assert_eq!(c.capture.z, capture_z(c.layer));
            assert!(c.capture.x.hypot(c.capture.y) <= 2.5);
            assert!(c.start.z == INLET_Z);
            assert!(c.start.x.hypot(c.start.y) <= 1.0);
        }
        // 层序：砾石截留高度 > 石英砂 > 活性炭 > 超滤膜。
        assert!(capture_z(Layer::Gravel) > capture_z(Layer::Sand));
        assert!(capture_z(Layer::Sand) > capture_z(Layer::Carbon));
        assert!(capture_z(Layer::Carbon) > capture_z(Layer::Membrane));

        // 计数：t=0 全 0；t=12 全满；循环回绕后重新归零；非有限时间按 0。
        for layer in Layer::ALL {
            assert_eq!(layout.captured_count(layer, 0.0), 0);
            assert_eq!(layout.captured_count(layer, 12.0), layer.total());
            assert_eq!(layout.captured_count(layer, CYCLE_SECS), 0);
            assert_eq!(
                layout.captured_count(layer, CYCLE_SECS + 12.0),
                layer.total()
            );
            assert_eq!(layout.captured_count(layer, f64::NAN), 0);
            assert_eq!(layout.captured_count(layer, f64::INFINITY), 0);
        }
        assert_eq!(layout.captured_count(Layer::Gravel, 1.2), 1);
        assert_eq!(layout.captured_count(Layer::Sand, 3.0), 2);
        assert_eq!(layout.captured_count(Layer::Carbon, 7.0), 6);
        assert_eq!(layout.captured_count(Layer::Membrane, 7.0), 2);

        // 粒子轨迹：出现前不可见，出现时在入口，截留后固定在 capture。
        for c in &layout.contaminants {
            assert!(contaminant_position(c, 0.0).is_none());
            assert!(contaminant_position(c, f64::NAN).is_none());
            let at_spawn = contaminant_position(c, c.spawn_time).expect("spawn pos");
            assert!((at_spawn - c.start).length() < 1e-4);
            let mid =
                contaminant_position(c, (c.spawn_time + c.capture_time) * 0.5).expect("mid pos");
            assert!(mid.is_finite());
            assert!(mid.z > c.capture.z && mid.z < INLET_Z);
            assert!(mid.x.hypot(mid.y) <= 3.1, "下落中应留在滤柱内: {mid:?}");
            let trapped = contaminant_position(c, c.capture_time + 0.1).expect("trapped");
            assert_eq!(trapped, c.capture);
            // 截留后一直留在原处，直到周期结束。
            assert_eq!(contaminant_position(c, 23.9).expect("late"), c.capture);
        }

        // 确定性：同一时间重复求值完全一致。
        for c in &layout.contaminants {
            let a = contaminant_position(c, 3.3);
            let b = contaminant_position(c, 3.3);
            assert_eq!(a, b);
        }
        assert_eq!(layout, batch::layout());
        let mut sim = make_sim();
        sim.time = 3.3;
        let output_a = sim.output();
        let mut other = make_sim();
        other.time = 3.3;
        assert_eq!(output_a.readouts, other.output().readouts);
        assert_eq!(cycle_time(-1.0), CYCLE_SECS - 1.0);
    }

    #[test]
    fn clean_droplets_and_beaker_follow_the_second_half_of_the_batch() {
        let layout = layout();
        assert_eq!(CLEAN_DROPLET_COUNT, 10);
        assert_eq!(layout.clean_droplets.len(), CLEAN_DROPLET_COUNT);
        assert_eq!(layout.clean_droplets[0].spawn_time, CLEAN_FIRST_SPAWN);
        assert_eq!(CLEAN_FIRST_SPAWN, 8.0);
        for (i, d) in layout.clean_droplets.iter().enumerate() {
            let expected = CLEAN_FIRST_SPAWN + i as f64 * CLEAN_SPAWN_INTERVAL;
            assert!((d.spawn_time - expected).abs() < 1e-12);
            assert!(d.spawn_time >= 8.0);
            assert!(d.spawn_time + CLEAN_TRAVEL_SECS <= CYCLE_SECS);
        }
        assert!((layout.clean_droplets[9].spawn_time - 19.25).abs() < 1e-12);

        for d in &layout.clean_droplets {
            assert!(clean_droplet_progress(d, d.spawn_time - 0.01).is_none());
            assert!(clean_droplet_progress(d, d.spawn_time + CLEAN_TRAVEL_SECS).is_none());
            assert!(clean_droplet_progress(d, f64::NAN).is_none());
            let start = clean_droplet_progress(d, d.spawn_time).expect("start");
            assert!(start.abs() < 1e-6);
            let mid =
                clean_droplet_progress(d, d.spawn_time + CLEAN_TRAVEL_SECS * 0.5).expect("mid");
            assert!((mid - 0.5).abs() < 1e-6);
            let p_start = clean_droplet_position(d, 0.0);
            assert!((p_start.z - INLET_Z).abs() < 1e-6);
            let p_quarter = clean_droplet_position(d, 0.25);
            let p_mid = clean_droplet_position(d, 0.5);
            assert!(p_quarter.z < p_start.z && p_mid.z < p_quarter.z);
            let p_end = clean_droplet_position(d, 1.0);
            assert!((p_end.z - CLEAN_END_Z).abs() < 1e-6);
            assert!(p_end.z < -6.0, "终点应在烧杯里/烧杯口以下: {}", p_end.z);
            // 前段贴着滤柱前侧（y 为负）穿过各层，后段收拢到出口中心滴落。
            assert!(
                p_quarter.y < -2.0,
                "穿过介质时应贴着前侧可见: {p_quarter:?}"
            );
            assert!(
                p_mid.y > -0.6 && p_mid.x.abs() < 0.6,
                "过膜后收拢到出口: {p_mid:?}"
            );
            assert!(p_end.x.abs() < 0.6 && p_end.y.abs() < 0.6);
            for p in [0.0, 0.25, 0.5, 0.75, 1.0, f32::NAN, -1.0, 2.0] {
                let point = clean_droplet_position(d, p);
                assert!(point.is_finite(), "p={p} 位置非有限");
                assert!(point.x.hypot(point.y) <= 3.1, "p={p} 越出滤柱: {point:?}");
            }
        }

        // 烧杯水位：8 s 开始上升，22 s 装满，之后保持满载直到循环回绕。
        assert_eq!(beaker_fill(0.0), 0.0);
        assert_eq!(beaker_fill(7.9), 0.0);
        assert_eq!(beaker_fill(8.0), 0.0);
        assert!((beaker_fill(15.0) - 0.5).abs() < 1e-6);
        assert_eq!(beaker_fill(22.0), 1.0);
        assert_eq!(beaker_fill(23.9), 1.0);
        assert_eq!(beaker_fill(f64::NAN), 0.0);
        assert!((beaker_water_level(8.0) - BEAKER_WATER_MIN_Z).abs() < 1e-6);
        assert!((beaker_water_level(22.0) - BEAKER_WATER_MAX_Z).abs() < 1e-6);
        assert!(beaker_water_level(15.0) > beaker_water_level(10.0));
        assert!(beaker_water_level(22.0) < -8.0);
        assert!(beaker_water_level(0.0) > -10.3);

        // 脏水水洼：0..5 s 保持，5..7 s 淡出，7 s 后消失。
        assert_eq!(dirty_pool_alpha(0.0), 100);
        assert_eq!(dirty_pool_alpha(5.0), 100);
        assert_eq!(dirty_pool_alpha(6.0), 50);
        assert_eq!(dirty_pool_alpha(DIRTY_POUR_SECS), 0);
        assert_eq!(dirty_pool_alpha(8.0), 0);
        assert_eq!(dirty_pool_alpha(f64::NAN), 0);
        assert!(dirty_pool_alpha(5.5) < dirty_pool_alpha(5.1));
    }
}
