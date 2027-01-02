//! Cell structure: explore the organelles of an animal or plant cell.
//!
//! An interactive 3D cell: pick an organelle button (nucleus, mitochondrion,
//! ...) to highlight it in the main scene, enlarge it in the inset close-up and
//! read its one-line function; switch between an animal cell (7 organelles) and
//! a plant cell (10: adds cell wall, large vacuole and chloroplast).
//!
//! The model (cell type, selection, actions, readouts) lives here; the 3D
//! scene is in `scene.rs` and the inset close-up in `inset.rs`.

mod inset;
mod scene;

use crate::SimDescriptor;
use sci_core::{
    ActionSpec, CameraPreset, ParamSet, Readout, Scene3D, SimError, SimMetadata, SimOutput,
    Simulation, Subject, Vec3,
};

pub(crate) const METADATA: SimMetadata = SimMetadata {
    id: "cell_structure",
    title: "细胞的结构 (Cell Structure)",
    subject: Subject::Biology,
    branch: "细胞 (Cell)",
    tags: &[
        "细胞 (cell)",
        "细胞器 (organelle)",
        "动植物细胞 (animal & plant cells)",
    ],
    summary: "认识细胞这座「小工厂」：默认是动物细胞，点侧栏的细胞器按钮，看它在主画面高亮脉冲、右上角特写小窗放大、读数说出它的一句话功能；切换到植物细胞，场景会多出细胞壁、大液泡和叶绿体（共 10 种细胞器）。",
    hint: "点一个细胞器按钮（如细胞核、线粒体、高尔基体…）：主画面里它会被高亮脉冲、右上角特写小窗放大显示它的结构、读数显示它的功能；再点一次取消选中。点「动物细胞 / 植物细胞」切换：植物细胞多出细胞壁、大液泡和叶绿体。未选中时特写小窗显示整细胞全景。",
    note: "小知识：细胞是生命活动的基本单位，细胞里的各种结构叫细胞器 (organelle)，各司其职：细胞核储存遗传物质 DNA、指挥细胞的活动；线粒体把有机物氧化分解、释放能量（呼吸作用）；内质网运输和加工蛋白质、合成脂质；核糖体合成蛋白质 (protein synthesis)；高尔基体给蛋白质分类、包装和运输；溶酶体含消化酶，分解废物和老化结构；中心体参与细胞分裂时纺锤体形成、牵引染色体。植物细胞和动物细胞的主要区别：植物细胞最外层还有坚固的细胞壁（纤维素），中央有大液泡储存水分和养料、撑住细胞保持挺立，绿色部分有叶绿体进行光合作用 (photosynthesis)，把光能变成化学能；动物细胞没有细胞壁、大液泡和叶绿体。教学简化：细胞与细胞器的比例、形状和位置都做了放大与简化；真实植物细胞里的中心体/溶酶体并不典型，这里保留它们是为了和动物细胞对照；模拟只展示结构与一句话功能，不模拟细胞器内部的生理过程。",
    canvas_hint: "Shift/右键拖拽旋转视角 · 滚轮缩放 · 双击复位",
};

/// Catalog entry for the cell structure simulation.
pub fn descriptor() -> SimDescriptor {
    SimDescriptor {
        metadata: METADATA,
        factory: || Box::new(CellStructureSim::new()),
    }
}

const ACTION_ANIMAL_CELL: &str = "animal_cell";
const ACTION_PLANT_CELL: &str = "plant_cell";

const ACTION_ANIMAL_BUTTON: ActionSpec = ActionSpec {
    id: ACTION_ANIMAL_CELL,
    label: "动物细胞 (animal cell)",
    description: "切换到动物细胞（7 种细胞器），并清空当前选中",
};

const ACTION_PLANT_BUTTON: ActionSpec = ActionSpec {
    id: ACTION_PLANT_CELL,
    label: "植物细胞 (plant cell)",
    description: "切换到植物细胞（10 种细胞器，多出细胞壁、大液泡和叶绿体），并清空当前选中",
};

/// 一种细胞器：稳定 id、按钮/读数名称、一句话功能。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Organelle {
    /// 稳定 id（动作 id）。
    pub id: &'static str,
    /// 名称（按钮 label 与「当前选中」读数）。
    pub name: &'static str,
    /// 一句话功能（按钮 description 与「功能」读数）。
    pub function: &'static str,
}

impl Organelle {
    const fn action(self) -> ActionSpec {
        ActionSpec {
            id: self.id,
            label: self.name,
            description: self.function,
        }
    }
}

const NUCLEUS: Organelle = Organelle {
    id: "nucleus",
    name: "细胞核 (nucleus)",
    function: "细胞的「控制中心」：储存遗传物质 DNA，指挥细胞的活动",
};

const MITOCHONDRION: Organelle = Organelle {
    id: "mitochondrion",
    name: "线粒体 (mitochondrion)",
    function: "细胞的「动力工厂」：把有机物氧化分解，释放能量（呼吸作用）",
};

const ENDOPLASMIC_RETICULUM: Organelle = Organelle {
    id: "er",
    name: "内质网 (endoplasmic reticulum)",
    function: "运输和加工蛋白质、合成脂质的膜状通道网络",
};

const RIBOSOME: Organelle = Organelle {
    id: "ribosome",
    name: "核糖体 (ribosome)",
    function: "合成蛋白质 (protein synthesis) 的「小工厂」",
};

const GOLGI: Organelle = Organelle {
    id: "golgi",
    name: "高尔基体 (Golgi apparatus)",
    function: "给蛋白质分类、包装和运输的「邮局」",
};

const LYSOSOME: Organelle = Organelle {
    id: "lysosome",
    name: "溶酶体 (lysosome)",
    function: "含消化酶的「清洁工」，分解废物和老化结构",
};

const CENTROSOME: Organelle = Organelle {
    id: "centrosome",
    name: "中心体 (centrosome)",
    function: "参与细胞分裂时纺锤体形成、牵引染色体",
};

const CELL_WALL: Organelle = Organelle {
    id: "cell_wall",
    name: "细胞壁 (cell wall)",
    function: "植物细胞最外层的坚固保护层（纤维素），维持形状、保护细胞",
};

const VACUOLE: Organelle = Organelle {
    id: "vacuole",
    name: "大液泡 (large vacuole)",
    function: "植物细胞中央的大液泡：储存水分和养料，撑住细胞保持挺立",
};

const CHLOROPLAST: Organelle = Organelle {
    id: "chloroplast",
    name: "叶绿体 (chloroplast)",
    function: "植物绿色细胞里的「食物工厂」：进行光合作用 (photosynthesis)，把光能变成化学能",
};

/// 7 种共享细胞器（动物细胞全部拥有）。
const SHARED_ORGANELLES: &[Organelle] = &[
    NUCLEUS,
    MITOCHONDRION,
    ENDOPLASMIC_RETICULUM,
    RIBOSOME,
    GOLGI,
    LYSOSOME,
    CENTROSOME,
];

/// 全部 10 种细胞器（植物细胞 = 7 种共享 + 3 种植物专属）。
pub(crate) const ORGANELLES: &[Organelle] = &[
    NUCLEUS,
    MITOCHONDRION,
    ENDOPLASMIC_RETICULUM,
    RIBOSOME,
    GOLGI,
    LYSOSOME,
    CENTROSOME,
    CELL_WALL,
    VACUOLE,
    CHLOROPLAST,
];

const ACTIONS_ANIMAL: [ActionSpec; 9] = [
    ACTION_ANIMAL_BUTTON,
    ACTION_PLANT_BUTTON,
    NUCLEUS.action(),
    MITOCHONDRION.action(),
    ENDOPLASMIC_RETICULUM.action(),
    RIBOSOME.action(),
    GOLGI.action(),
    LYSOSOME.action(),
    CENTROSOME.action(),
];

const ACTIONS_PLANT: [ActionSpec; 12] = [
    ACTION_ANIMAL_BUTTON,
    ACTION_PLANT_BUTTON,
    NUCLEUS.action(),
    MITOCHONDRION.action(),
    ENDOPLASMIC_RETICULUM.action(),
    RIBOSOME.action(),
    GOLGI.action(),
    LYSOSOME.action(),
    CENTROSOME.action(),
    CELL_WALL.action(),
    VACUOLE.action(),
    CHLOROPLAST.action(),
];

/// 细胞类型：动物细胞（默认）或植物细胞。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CellType {
    /// 动物细胞（7 种细胞器）。
    #[default]
    Animal,
    /// 植物细胞（10 种细胞器：多细胞壁、大液泡、叶绿体）。
    Plant,
}

impl CellType {
    /// 细胞类型按钮 / `active_actions()` 的动作 id。
    pub const fn action_id(self) -> &'static str {
        match self {
            CellType::Animal => ACTION_ANIMAL_CELL,
            CellType::Plant => ACTION_PLANT_CELL,
        }
    }

    /// 读数「细胞类型」文案。
    pub const fn label(self) -> &'static str {
        match self {
            CellType::Animal => "动物细胞 (animal cell)",
            CellType::Plant => "植物细胞 (plant cell)",
        }
    }

    fn from_action_id(id: &str) -> Option<Self> {
        if id == ACTION_ANIMAL_CELL {
            Some(CellType::Animal)
        } else if id == ACTION_PLANT_CELL {
            Some(CellType::Plant)
        } else {
            None
        }
    }
}

/// 当前细胞类型拥有的细胞器（动物 7 种 / 植物 10 种）。
pub(crate) fn available_organelles(cell_type: CellType) -> &'static [Organelle] {
    match cell_type {
        CellType::Animal => SHARED_ORGANELLES,
        CellType::Plant => ORGANELLES,
    }
}

/// 按稳定 id 在所有 10 种细胞器中查找。
pub(crate) fn find_organelle(id: &str) -> Option<&'static Organelle> {
    ORGANELLES.iter().find(|organelle| organelle.id == id)
}

/// 细胞的结构模拟。
pub struct CellStructureSim {
    params: ParamSet,
    pub(crate) time: f64,
    pub(crate) cell_type: CellType,
    pub(crate) selected: Option<&'static str>,
}

impl Default for CellStructureSim {
    fn default() -> Self {
        Self::new()
    }
}

impl CellStructureSim {
    /// 创建默认模拟：动物细胞、未选中任何细胞器。
    pub fn new() -> Self {
        Self {
            params: ParamSet::new(Vec::new()).unwrap_or_default(),
            time: 0.0,
            cell_type: CellType::Animal,
            selected: None,
        }
    }

    fn organelle_count(&self) -> usize {
        available_organelles(self.cell_type).len()
    }
}

impl Simulation for CellStructureSim {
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
        self.cell_type = CellType::Animal;
        self.selected = None;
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
    }

    fn output(&self) -> SimOutput {
        let selected = self.selected.and_then(find_organelle);
        let selected_value = selected.map(|o| o.name).unwrap_or("未选中 (none)");
        let function_value = selected
            .map(|o| o.function)
            .unwrap_or("点一个细胞器按钮，看看它做什么");
        let readouts = vec![
            Readout {
                label: "当前选中 (selected)".to_owned(),
                value: selected_value.to_owned(),
            },
            Readout {
                label: "功能 (function)".to_owned(),
                value: function_value.to_owned(),
            },
            Readout {
                label: "细胞类型 (cell type)".to_owned(),
                value: self.cell_type.label().to_owned(),
            },
            Readout {
                label: "细胞器数量 (organelle kinds)".to_owned(),
                value: format!("{} 种", self.organelle_count()),
            },
        ];
        let mut scene = Scene3D::default();
        scene::add_cell_scene(self, &mut scene);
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
        match self.cell_type {
            CellType::Animal => &ACTIONS_ANIMAL,
            CellType::Plant => &ACTIONS_PLANT,
        }
    }

    fn trigger_action(&mut self, id: &str) -> Result<(), SimError> {
        if let Some(cell_type) = CellType::from_action_id(id) {
            // 点当前类型：无操作（不清选中）；点另一类型：切换并清空选中。
            if cell_type != self.cell_type {
                self.cell_type = cell_type;
                self.selected = None;
            }
            return Ok(());
        }
        if let Some(organelle) = available_organelles(self.cell_type)
            .iter()
            .find(|organelle| organelle.id == id)
        {
            self.selected = if self.selected == Some(organelle.id) {
                None
            } else {
                Some(organelle.id)
            };
            return Ok(());
        }
        Err(SimError::UnknownAction(id.to_owned()))
    }

    fn active_actions(&self) -> Vec<&'static str> {
        let mut active = vec![self.cell_type.action_id()];
        if let Some(organelle) = self.selected.and_then(find_organelle) {
            active.push(organelle.id);
        }
        active
    }

    fn initial_view(&self) -> Option<CameraPreset> {
        Some(CameraPreset {
            yaw: 0.25,
            pitch: 0.30,
            distance: 30.0,
            target: Vec3::new(0.0, 0.0, 0.0),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_sim() -> CellStructureSim {
        let mut sim = CellStructureSim::new();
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

    const SELECTED_LABEL: &str = "当前选中 (selected)";
    const FUNCTION_LABEL: &str = "功能 (function)";
    const TYPE_LABEL: &str = "细胞类型 (cell type)";
    const COUNT_LABEL: &str = "细胞器数量 (organelle kinds)";
    const NONE_VALUE: &str = "未选中 (none)";
    const FUNCTION_HINT: &str = "点一个细胞器按钮，看看它做什么";

    #[test]
    fn default_animal_cell_readouts_and_actions() {
        let sim = make_sim();
        let output = sim.output();
        assert_eq!(output.readouts.len(), 4);
        let pairs: Vec<(&str, &str)> = output
            .readouts
            .iter()
            .map(|r| (r.label.as_str(), r.value.as_str()))
            .collect();
        assert_eq!(
            pairs,
            vec![
                (SELECTED_LABEL, NONE_VALUE),
                (FUNCTION_LABEL, FUNCTION_HINT),
                (TYPE_LABEL, "动物细胞 (animal cell)"),
                (COUNT_LABEL, "7 种"),
            ]
        );
        assert!(sim.param_set().specs().is_empty());
        assert_eq!(sim.cell_type, CellType::Animal);
        assert_eq!(sim.selected, None);
        assert_eq!(sim.active_actions(), vec!["animal_cell"]);
        assert_eq!(sim.actions().len(), 9);
        assert_eq!(sim.actions()[0].id, "animal_cell");
        assert_eq!(sim.actions()[0].label, "动物细胞 (animal cell)");
        assert_eq!(sim.actions()[1].id, "plant_cell");
        assert_eq!(sim.actions()[1].label, "植物细胞 (plant cell)");
        for (action, organelle) in sim.actions()[2..].iter().zip(SHARED_ORGANELLES) {
            assert_eq!(action.id, organelle.id);
            assert_eq!(action.label, organelle.name);
            assert_eq!(action.description, organelle.function);
        }
        let mut expected_scene = Scene3D::default();
        scene::add_cell_scene(&sim, &mut expected_scene);
        assert_eq!(output.scene, expected_scene);
        assert_eq!(output.inset, Some(inset::build_inset(&sim)));
        assert_eq!(output.chart, None);
        assert_eq!(output.histogram, None);
        assert!(output.panels.is_empty());
    }

    #[test]
    fn selecting_nucleus_updates_readouts_and_active_actions() {
        let mut sim = make_sim();
        sim.trigger_action("nucleus").expect("select nucleus");
        assert_eq!(sim.selected, Some("nucleus"));
        let output = sim.output();
        assert_eq!(readout(&output, SELECTED_LABEL), "细胞核 (nucleus)");
        assert_eq!(
            readout(&output, FUNCTION_LABEL),
            "细胞的「控制中心」：储存遗传物质 DNA，指挥细胞的活动"
        );
        assert_eq!(readout(&output, TYPE_LABEL), "动物细胞 (animal cell)");
        assert_eq!(readout(&output, COUNT_LABEL), "7 种");
        assert_eq!(sim.active_actions(), vec!["animal_cell", "nucleus"]);

        // 点另一个细胞器直接选中新的；再点当前细胞类型按钮不清选中。
        sim.trigger_action("mitochondrion")
            .expect("select mitochondrion");
        assert_eq!(sim.selected, Some("mitochondrion"));
        assert_eq!(sim.active_actions(), vec!["animal_cell", "mitochondrion"]);
        let output = sim.output();
        assert_eq!(readout(&output, SELECTED_LABEL), "线粒体 (mitochondrion)");
        assert_eq!(
            readout(&output, FUNCTION_LABEL),
            "细胞的「动力工厂」：把有机物氧化分解，释放能量（呼吸作用）"
        );
        sim.trigger_action("animal_cell").expect("same type no-op");
        assert_eq!(sim.cell_type, CellType::Animal);
        assert_eq!(sim.selected, Some("mitochondrion"));
    }

    #[test]
    fn clicking_selected_organelle_again_clears_selection() {
        let mut sim = make_sim();
        sim.trigger_action("nucleus").expect("select nucleus");
        sim.trigger_action("nucleus").expect("toggle nucleus off");
        assert_eq!(sim.selected, None);
        assert_eq!(sim.active_actions(), vec!["animal_cell"]);
        let output = sim.output();
        assert_eq!(readout(&output, SELECTED_LABEL), NONE_VALUE);
        assert_eq!(readout(&output, FUNCTION_LABEL), FUNCTION_HINT);
        assert_eq!(readout(&output, COUNT_LABEL), "7 种");
    }

    #[test]
    fn switching_to_plant_shows_ten_organelles_and_clears_selection() {
        let mut sim = make_sim();
        sim.trigger_action("nucleus").expect("select nucleus");
        sim.trigger_action("plant_cell").expect("switch to plant");
        assert_eq!(sim.cell_type, CellType::Plant);
        assert_eq!(sim.selected, None);
        assert_eq!(sim.active_actions(), vec!["plant_cell"]);
        assert_eq!(sim.actions().len(), 12);
        assert_eq!(sim.actions()[0].id, "animal_cell");
        assert_eq!(sim.actions()[1].id, "plant_cell");
        assert!(sim.actions()[1].description.contains("清空当前选中"));
        let ids: Vec<&str> = sim.actions()[2..].iter().map(|a| a.id).collect();
        assert_eq!(
            ids,
            vec![
                "nucleus",
                "mitochondrion",
                "er",
                "ribosome",
                "golgi",
                "lysosome",
                "centrosome",
                "cell_wall",
                "vacuole",
                "chloroplast",
            ]
        );
        let output = sim.output();
        assert_eq!(readout(&output, SELECTED_LABEL), NONE_VALUE);
        assert_eq!(readout(&output, FUNCTION_LABEL), FUNCTION_HINT);
        assert_eq!(readout(&output, TYPE_LABEL), "植物细胞 (plant cell)");
        assert_eq!(readout(&output, COUNT_LABEL), "10 种");
    }

    #[test]
    fn plant_only_organelle_can_be_selected_and_toggled() {
        let mut sim = make_sim();
        sim.trigger_action("plant_cell").expect("switch to plant");
        sim.trigger_action("chloroplast")
            .expect("select chloroplast");
        assert_eq!(sim.selected, Some("chloroplast"));
        assert_eq!(sim.active_actions(), vec!["plant_cell", "chloroplast"]);
        let output = sim.output();
        assert_eq!(readout(&output, SELECTED_LABEL), "叶绿体 (chloroplast)");
        assert_eq!(
            readout(&output, FUNCTION_LABEL),
            "植物绿色细胞里的「食物工厂」：进行光合作用 (photosynthesis)，把光能变成化学能"
        );
        // 点当前类型按钮：无操作，也不清选中。
        sim.trigger_action("plant_cell").expect("same type no-op");
        assert_eq!(sim.selected, Some("chloroplast"));
        assert_eq!(sim.active_actions(), vec!["plant_cell", "chloroplast"]);
        // 再点一次取消。
        sim.trigger_action("chloroplast").expect("toggle off");
        assert_eq!(sim.selected, None);
        assert_eq!(sim.active_actions(), vec!["plant_cell"]);
        let output = sim.output();
        assert_eq!(readout(&output, SELECTED_LABEL), NONE_VALUE);
        assert_eq!(readout(&output, FUNCTION_LABEL), FUNCTION_HINT);
    }

    #[test]
    fn switching_back_to_animal_clears_plant_selection() {
        let mut sim = make_sim();
        sim.trigger_action("plant_cell").expect("switch to plant");
        sim.trigger_action("cell_wall").expect("select cell wall");
        assert_eq!(sim.selected, Some("cell_wall"));
        sim.trigger_action("animal_cell").expect("switch to animal");
        assert_eq!(sim.cell_type, CellType::Animal);
        assert_eq!(sim.selected, None);
        assert_eq!(sim.active_actions(), vec!["animal_cell"]);
        assert_eq!(sim.actions().len(), 9);
        let output = sim.output();
        assert_eq!(readout(&output, SELECTED_LABEL), NONE_VALUE);
        assert_eq!(readout(&output, FUNCTION_LABEL), FUNCTION_HINT);
        assert_eq!(readout(&output, TYPE_LABEL), "动物细胞 (animal cell)");
        assert_eq!(readout(&output, COUNT_LABEL), "7 种");
    }

    #[test]
    fn unknown_action_and_plant_only_action_in_animal_mode_are_rejected() {
        let mut animal = make_sim();
        assert!(matches!(
            animal.trigger_action("nope"),
            Err(SimError::UnknownAction(message)) if message == "nope"
        ));
        for id in ["cell_wall", "vacuole", "chloroplast"] {
            assert!(
                matches!(animal.trigger_action(id), Err(SimError::UnknownAction(_))),
                "animal cell should reject {id}"
            );
        }
        assert_eq!(animal.selected, None);
        assert_eq!(animal.actions().len(), 9);

        let mut plant = make_sim();
        plant.trigger_action("plant_cell").expect("switch to plant");
        assert!(matches!(
            plant.trigger_action("nope"),
            Err(SimError::UnknownAction(_))
        ));
        assert!(matches!(
            plant.trigger_action("animal_cell_2"),
            Err(SimError::UnknownAction(_))
        ));
    }

    #[test]
    fn reset_and_non_finite_dt() {
        let mut sim = make_sim();
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, -0.5] {
            sim.step(bad);
        }
        assert_eq!(sim.time, 0.0);
        sim.step(1e9);
        assert!((sim.time - 0.05).abs() < 1e-12);
        sim.step(0.02);
        assert!((sim.time - 0.07).abs() < 1e-12);

        sim.trigger_action("plant_cell").expect("switch to plant");
        sim.trigger_action("vacuole").expect("select vacuole");
        assert_eq!(sim.selected, Some("vacuole"));
        sim.step(0.05);

        sim.reset(99);
        assert_eq!(sim.time, 0.0);
        assert_eq!(sim.cell_type, CellType::Animal);
        assert_eq!(sim.selected, None);
        assert_eq!(sim.active_actions(), vec!["animal_cell"]);
        assert_eq!(sim.actions().len(), 9);
        sim.reset(0);
        assert_eq!(sim.time, 0.0);
        assert_eq!(sim.cell_type, CellType::Animal);
        assert_eq!(sim.selected, None);
        sim.step(f64::MAX);
        assert!((sim.time - 0.05).abs() < 1e-12);
    }

    #[test]
    fn all_organelle_names_and_functions_are_pinned() {
        const EXPECTED: [(&str, &str, &str, bool); 10] = [
            (
                "nucleus",
                "细胞核 (nucleus)",
                "细胞的「控制中心」：储存遗传物质 DNA，指挥细胞的活动",
                false,
            ),
            (
                "mitochondrion",
                "线粒体 (mitochondrion)",
                "细胞的「动力工厂」：把有机物氧化分解，释放能量（呼吸作用）",
                false,
            ),
            (
                "er",
                "内质网 (endoplasmic reticulum)",
                "运输和加工蛋白质、合成脂质的膜状通道网络",
                false,
            ),
            (
                "ribosome",
                "核糖体 (ribosome)",
                "合成蛋白质 (protein synthesis) 的「小工厂」",
                false,
            ),
            (
                "golgi",
                "高尔基体 (Golgi apparatus)",
                "给蛋白质分类、包装和运输的「邮局」",
                false,
            ),
            (
                "lysosome",
                "溶酶体 (lysosome)",
                "含消化酶的「清洁工」，分解废物和老化结构",
                false,
            ),
            (
                "centrosome",
                "中心体 (centrosome)",
                "参与细胞分裂时纺锤体形成、牵引染色体",
                false,
            ),
            (
                "cell_wall",
                "细胞壁 (cell wall)",
                "植物细胞最外层的坚固保护层（纤维素），维持形状、保护细胞",
                true,
            ),
            (
                "vacuole",
                "大液泡 (large vacuole)",
                "植物细胞中央的大液泡：储存水分和养料，撑住细胞保持挺立",
                true,
            ),
            (
                "chloroplast",
                "叶绿体 (chloroplast)",
                "植物绿色细胞里的「食物工厂」：进行光合作用 (photosynthesis)，把光能变成化学能",
                true,
            ),
        ];
        for (id, name, function, plant_only) in EXPECTED {
            if !plant_only {
                let mut animal = make_sim();
                animal.trigger_action(id).expect("select animal organelle");
                let output = animal.output();
                assert_eq!(readout(&output, SELECTED_LABEL), name, "animal {id}");
                assert_eq!(readout(&output, FUNCTION_LABEL), function, "animal {id}");
                assert_eq!(animal.active_actions(), vec!["animal_cell", id]);
            }
            let mut plant = make_sim();
            plant.trigger_action("plant_cell").expect("switch to plant");
            plant.trigger_action(id).expect("select plant organelle");
            let output = plant.output();
            assert_eq!(readout(&output, SELECTED_LABEL), name, "plant {id}");
            assert_eq!(readout(&output, FUNCTION_LABEL), function, "plant {id}");
            assert_eq!(plant.active_actions(), vec!["plant_cell", id]);
            let action = plant
                .actions()
                .iter()
                .find(|action| action.id == id)
                .expect("organelle action");
            assert_eq!(action.label, name);
            assert_eq!(action.description, function);
        }
        assert_eq!(available_organelles(CellType::Animal).len(), 7);
        assert_eq!(available_organelles(CellType::Plant).len(), 10);
        assert_eq!(ORGANELLES.len(), 10);
    }

    #[test]
    fn metadata_initial_view_and_descriptor_match_the_plan() {
        let sim = make_sim();
        let metadata = sim.metadata();
        assert_eq!(metadata, METADATA);
        assert_eq!(metadata.id, "cell_structure");
        assert_eq!(metadata.title, "细胞的结构 (Cell Structure)");
        assert_eq!(metadata.subject, Subject::Biology);
        assert_eq!(metadata.branch, "细胞 (Cell)");
        assert_eq!(
            metadata.tags,
            &[
                "细胞 (cell)",
                "细胞器 (organelle)",
                "动植物细胞 (animal & plant cells)",
            ]
        );
        assert!(metadata.summary.contains("细胞器"));
        assert!(metadata.hint.contains("细胞器"));
        assert!(metadata.note.contains("细胞壁"));
        assert!(metadata.note.contains("大液泡"));
        assert!(metadata.note.contains("叶绿体"));
        assert!(metadata.note.contains("中心体"));
        assert!(metadata.note.contains("溶酶体"));
        assert!(metadata.note.contains("教学简化"));
        assert!(metadata.note.contains("呼吸作用"));
        assert!(metadata.note.contains("光合作用"));
        assert!(metadata.canvas_hint.contains("旋转视角"));

        let view = sim.initial_view().expect("initial view");
        assert!((view.yaw - 0.25).abs() < 1e-6, "yaw {}", view.yaw);
        assert!((view.pitch - 0.30).abs() < 1e-6, "pitch {}", view.pitch);
        assert!(
            (view.distance - 30.0).abs() < 1e-6,
            "distance {}",
            view.distance
        );
        assert_eq!(view.target, Vec3::new(0.0, 0.0, 0.0));

        let entry = descriptor();
        assert_eq!(entry.metadata, METADATA);
        let fresh = (entry.factory)();
        assert_eq!(fresh.metadata(), METADATA);
        let output = fresh.output();
        assert_eq!(readout(&output, SELECTED_LABEL), NONE_VALUE);
        assert_eq!(readout(&output, TYPE_LABEL), "动物细胞 (animal cell)");
        assert_eq!(readout(&output, COUNT_LABEL), "7 种");
        assert!(!output.scene.spheres.is_empty());
        assert!(output.inset.is_some());
        assert_eq!(output.chart, None);
    }
}
