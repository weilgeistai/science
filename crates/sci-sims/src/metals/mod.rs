//! Metals: 金属与生锈 (iron, carbon steel, stainless steel and rusting).
//!
//! Three materials — 铁单质 (pure iron, BCC), 碳素钢 (carbon steel, BCC +
//! interstitial carbon) and 不锈钢 (stainless steel, FCC with Cr/Ni) — each
//! rendered as a lattice of atom spheres. Surface atoms oxidize one by one
//! into red-brown rust (Fe₂O₃), fastest for carbon steel, slow for pure iron
//! and almost never for stainless steel once its chromium passivation film
//! forms. 「倒一些酸」 pours hydrochloric acid (HCl): Fe₂O₃ + 6HCl → 2FeCl₃ + 3H₂O
//! window, then rusting resumes.
//!
//! The model (lattice generation, rust/acid/passivation dynamics, actions,
//! readouts, chart) lives here; the main 3D scene (`add_scene` +
//! `initial_view`) is drawn by `scene.rs`; the inset close-up (three chemistry
//! loops) lives in `inset.rs`.

use crate::SimDescriptor;
use sci_core::{
    ActionSpec, CameraPreset, Chart, InsetScene, ParamSet, Readout, ReferenceLine, Rgba, Scene3D,
    Series, SimError, SimMetadata, SimOutput, Simulation, Subject, Vec3,
};

mod inset;
pub mod scene;

pub(crate) const METADATA: SimMetadata = SimMetadata {
    id: "metal_rust",
    title: "金属与生锈 (Metals & Rusting)",
    subject: Subject::Chemistry,
    branch: "材料 (Materials)",
    tags: &["晶体结构 (crystal)", "生锈 (rust)", "钝化膜 (passivation)"],
    summary: "选一块铁单质、碳素钢或不锈钢，看它们的晶体结构（体心立方 / 面心立方）；金属会自动慢慢生锈——表面原子一个个变成红棕色的铁锈，碳素钢最快、纯铁慢、不锈钢几乎不生锈（铬钝化膜的功劳）；点「倒一些酸」，滴下盐酸 (HCl) 把红锈溶解成水和氯化铁 (FeCl₃) 流走、露出金属，锈蚀曲线先回落再重新爬升。",
    hint: "侧栏选材料：铁单质 / 碳素钢 / 不锈钢（切换会重新开始）。生锈自动开始（1 秒 ≈ 1 天）：看表面原子变红、锈蚀百分比爬升；不锈钢几秒后长出钝化膜就几乎不锈了。「倒一些酸」溶解红锈——趁曲线回落观察特写小窗里 H+ 怎么把锈「吃掉」。",
    note: "小知识：铁在潮湿的空气里和氧气、水慢慢反应，变成红棕色的铁锈（主要成分 Fe₂O₃）；碳素钢里的碳让生锈更快；不锈钢里的铬会在表面形成一层致密的 Cr₂O₃ 钝化膜，把里面的金属和氧气、水隔开，所以几乎不生锈。盐酸 (HCl) 可以溶解铁锈：Fe₂O₃ + 6HCl -> 2FeCl₃ + 3H₂O——H+ 和 O 变成水，Cl- 和 Fe 变成氯化铁 (FeCl₃) 随溶液流走，露出新金属；但钝化膜耐盐酸，不锈钢「倒一些酸」基本没反应。教学简化：铁锈其实含结晶水（Fe₂O₃·xH₂O），这里画成 Fe₂O₃；电子转移不画，分子产物在特写小窗里示意。",
    canvas_hint: "Shift/右键拖拽旋转视角 · 滚轮缩放 · 双击复位",
};

/// Catalog entry for the metals & rusting simulation.
pub fn descriptor() -> SimDescriptor {
    SimDescriptor {
        metadata: METADATA,
        factory: || Box::new(MetalRustSim::new()),
    }
}

const CELL_A: f64 = 2.2; // BCC 晶胞边长
const CELL_A_FCC: f64 = 2.6; // FCC（不锈钢）晶胞边长
pub(crate) const BLOCK_BASE_Z: f64 = 0.2; // 金属块底面 z（scene.rs 画晶胞线框用）
const IRON_CELLS: [usize; 3] = [5, 5, 3]; // 铁单质 / 碳素钢
const STEEL_CELLS: [usize; 3] = [5, 5, 3]; // 同铁，加 12 个间隙 C
const STAINLESS_CELLS: [usize; 3] = [4, 4, 3]; // FCC
const STEEL_INTERSTITIAL_C: usize = 12;
const SURFACE_SKIN: f64 = 0.35; // 距块表面 ≤ 0.35 算表面原子
const OXIDIZE_PER_SEC: [f64; 3] = [7.0, 12.0, 1.0]; // Iron / CarbonSteel / Stainless(成膜期)
pub(crate) const PASSIVATION_SECS: f64 = 3.0; // 不锈钢成膜时长（scene.rs 膜染色判定用）
const RUST_CAP_STAINLESS: f64 = 3.0; // 不锈钢锈蚀原子数封顶（与下一行的 1.5% 取小）
const STAINLESS_SURFACE_FRACTION_CAP: f64 = 0.015; // 且不超过表面原子的 1.5%
const ACID_WINDOW_SECS: f64 = 8.0; // 一份酸窗口时长
const ACID_DISSOLVE_PER_SEC: f64 = 20.0;
const HINT_SECS: f64 = 4.0; // 提示停留时长
const HINT_NO_RUST: &str = "现在还没有锈可以除，酸在表面待一会儿";
const HINT_STAINLESS: &str = "钝化膜耐盐酸，不锈钢表面基本无变化";
const SAMPLE_DT: f64 = 0.5; // 曲线采样间隔
const SAMPLE_CAP: usize = 600; // 曲线采样上限（超出丢最旧）
const ACTION_POUR_ACID: &str = "pour_acid";
/// 不锈钢镍替换：按钉死计数 17 个，在「非铬原子序列」上每 15 个取 1 个恰好 17 个。
/// （plan 文案的「全局下标 idx % 16 == 8」与 idx % 8 == 0 全部重合，无法同时给出
/// 36 Cr + 17 Ni——见 task-1-report 偏差记录。）
const STAINLESS_NICKEL: usize = 17;
const NICKEL_SPACING: usize = 15;
const COLOR_RUST_SERIES: Rgba = Rgba::rgb(178, 74, 58);
const COLOR_REFERENCE: Rgba = Rgba::rgb(148, 163, 184);

/// 三种可选金属材料。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Material {
    /// 铁单质（BCC）。
    Iron,
    /// 碳素钢（BCC + 间隙碳）。
    CarbonSteel,
    /// 不锈钢（FCC + 铬/镍，钝化膜）。
    Stainless,
}

impl Material {
    /// 全部材料（侧栏按钮顺序）。
    pub const ALL: [Material; 3] = [Material::Iron, Material::CarbonSteel, Material::Stainless];

    /// 按钮上显示的材料名。
    pub fn label(&self) -> &'static str {
        match self {
            Material::Iron => "铁单质",
            Material::CarbonSteel => "碳素钢",
            Material::Stainless => "不锈钢",
        }
    }

    /// 「晶体结构」读数文案。
    pub fn crystal_label(&self) -> &'static str {
        match self {
            Material::Iron | Material::CarbonSteel => "体心立方 BCC",
            Material::Stainless => "面心立方 FCC",
        }
    }

    /// 材料切换按钮的动作 id。
    pub fn action_id(&self) -> &'static str {
        match self {
            Material::Iron => "metal_iron",
            Material::CarbonSteel => "metal_carbon_steel",
            Material::Stainless => "metal_stainless",
        }
    }
}

/// 晶格上一种原子的种类。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AtomKind {
    /// 铁原子。
    Iron,
    /// 碳素钢的间隙碳原子。
    Carbon,
    /// 不锈钢的铬原子（钝化膜来源）。
    Chromium,
    /// 不锈钢的镍原子。
    Nickel,
}

/// 晶格中的一个原子球（生锈 = `oxidized` 变色，原子不消失）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LatticeAtom {
    /// 块内位置（块中心 x=y=0，底面 z = [`BLOCK_BASE_Z`]）。
    pub pos: Vec3,
    /// 原子种类。
    pub kind: AtomKind,
    /// 是否已氧化成红棕色铁锈。
    pub oxidized: bool,
}

/// 金属与生锈模拟。
pub struct MetalRustSim {
    pub(crate) material: Material,
    pub(crate) atoms: Vec<LatticeAtom>,
    pub(crate) time: f64,
    pub(crate) rusted: f64,
    pub(crate) surface_len: usize,
    pub(crate) film_progress: f64,
    pub(crate) acid_left: f64,
    pub(crate) acid_pours: u32,
    pub(crate) hint: Option<(&'static str, f64)>,
    pub(crate) samples: Vec<(f64, f64)>,
    pub(crate) surface_order: Vec<usize>,
    pub(crate) actions: Vec<ActionSpec>,
    pub(crate) params: ParamSet,
}

impl Default for MetalRustSim {
    fn default() -> Self {
        Self::new()
    }
}

/// f64 计算结果收进 f32 向量。
fn vec3(x: f64, y: f64, z: f64) -> Vec3 {
    Vec3::new(x as f32, y as f32, z as f32)
}

/// 材料的晶胞边长与晶胞数 (nx, ny, nz)。
pub(crate) fn cell_dims(material: Material) -> (f64, [usize; 3]) {
    match material {
        Material::Iron => (CELL_A, IRON_CELLS),
        Material::CarbonSteel => (CELL_A, STEEL_CELLS),
        Material::Stainless => (CELL_A_FCC, STAINLESS_CELLS),
    }
}

/// 表面原子判定：距块任一外表面 ≤ [`SURFACE_SKIN`]（C 不算表面原子）。
pub(crate) fn is_surface(material: Material, atom: &LatticeAtom) -> bool {
    if atom.kind == AtomKind::Carbon {
        return false;
    }
    let (a, [nx, ny, nz]) = cell_dims(material);
    let x = f64::from(atom.pos.x);
    let y = f64::from(atom.pos.y);
    let z = f64::from(atom.pos.z);
    x.abs() >= nx as f64 * a / 2.0 - SURFACE_SKIN
        || y.abs() >= ny as f64 * a / 2.0 - SURFACE_SKIN
        || z <= BLOCK_BASE_Z + SURFACE_SKIN
        || z >= BLOCK_BASE_Z + nz as f64 * a - SURFACE_SKIN
}

/// BCC 晶格：角点网格（i,j,k 字典序）+ 体心（i,j,k 字典序）；碳素钢再给
/// (i+j+k) 为偶数的晶胞按字典序前 `carbon_count` 个嵌一个间隙 C。
/// 整体平移使块中心 x=y=0、z 底 = [`BLOCK_BASE_Z`]。
fn bcc_atoms(cells: [usize; 3], carbon_count: usize) -> Vec<LatticeAtom> {
    let [nx, ny, nz] = cells;
    let a = CELL_A;
    let cx = nx as f64 * a / 2.0;
    let cy = ny as f64 * a / 2.0;
    let mut atoms = Vec::new();
    for i in 0..=nx {
        for j in 0..=ny {
            for k in 0..=nz {
                atoms.push(LatticeAtom {
                    pos: vec3(
                        i as f64 * a - cx,
                        j as f64 * a - cy,
                        k as f64 * a + BLOCK_BASE_Z,
                    ),
                    kind: AtomKind::Iron,
                    oxidized: false,
                });
            }
        }
    }
    for i in 0..nx {
        for j in 0..ny {
            for k in 0..nz {
                atoms.push(LatticeAtom {
                    pos: vec3(
                        (i as f64 + 0.5) * a - cx,
                        (j as f64 + 0.5) * a - cy,
                        (k as f64 + 0.5) * a + BLOCK_BASE_Z,
                    ),
                    kind: AtomKind::Iron,
                    oxidized: false,
                });
            }
        }
    }
    let mut placed = 0;
    for i in 0..nx {
        for j in 0..ny {
            for k in 0..nz {
                if placed < carbon_count && (i + j + k) % 2 == 0 {
                    atoms.push(LatticeAtom {
                        pos: vec3(
                            (i as f64 + 1.0) * a - cx,
                            (j as f64 + 0.5) * a - cy,
                            (k as f64 + 0.5) * a + BLOCK_BASE_Z,
                        ),
                        kind: AtomKind::Carbon,
                        oxidized: false,
                    });
                    placed += 1;
                }
            }
        }
    }
    atoms
}

/// FCC 晶格：角点网格 + 三组面心（z 面 -> y 面 -> x 面，各自 i,j,k 字典序），
/// 再按生成序替换 Cr（下标 % 8 == 0）/ Ni（非铬序列每 [`NICKEL_SPACING`] 个，
/// 共 [`STAINLESS_NICKEL`] 个）。
fn fcc_atoms(cells: [usize; 3]) -> Vec<LatticeAtom> {
    let [nx, ny, nz] = cells;
    let a = CELL_A_FCC;
    let cx = nx as f64 * a / 2.0;
    let cy = ny as f64 * a / 2.0;
    let mut atoms = Vec::new();
    let mut push = |x: f64, y: f64, z: f64| {
        atoms.push(LatticeAtom {
            pos: vec3(x, y, z),
            kind: AtomKind::Iron,
            oxidized: false,
        });
    };
    for i in 0..=nx {
        for j in 0..=ny {
            for k in 0..=nz {
                push(
                    i as f64 * a - cx,
                    j as f64 * a - cy,
                    k as f64 * a + BLOCK_BASE_Z,
                );
            }
        }
    }
    for i in 0..nx {
        for j in 0..ny {
            for k in 0..=nz {
                push(
                    (i as f64 + 0.5) * a - cx,
                    (j as f64 + 0.5) * a - cy,
                    k as f64 * a + BLOCK_BASE_Z,
                );
            }
        }
    }
    for i in 0..nx {
        for j in 0..=ny {
            for k in 0..nz {
                push(
                    (i as f64 + 0.5) * a - cx,
                    j as f64 * a - cy,
                    (k as f64 + 0.5) * a + BLOCK_BASE_Z,
                );
            }
        }
    }
    for i in 0..=nx {
        for j in 0..ny {
            for k in 0..nz {
                push(
                    i as f64 * a - cx,
                    (j as f64 + 0.5) * a - cy,
                    (k as f64 + 0.5) * a + BLOCK_BASE_Z,
                );
            }
        }
    }
    let mut nickel = 0;
    let mut non_chromium_rank = 0usize;
    for (idx, atom) in atoms.iter_mut().enumerate() {
        if idx % 8 == 0 {
            atom.kind = AtomKind::Chromium;
        } else if non_chromium_rank.is_multiple_of(NICKEL_SPACING) && nickel < STAINLESS_NICKEL {
            atom.kind = AtomKind::Nickel;
            nickel += 1;
        }
        if idx % 8 != 0 {
            non_chromium_rank += 1;
        }
    }
    atoms
}

/// 生成晶格：原子列表 + 表面原子数 + 确定性氧化顺序。
fn build(material: Material) -> (Vec<LatticeAtom>, usize, Vec<usize>) {
    let atoms = match material {
        Material::Iron => bcc_atoms(IRON_CELLS, 0),
        Material::CarbonSteel => bcc_atoms(STEEL_CELLS, STEEL_INTERSTITIAL_C),
        Material::Stainless => fcc_atoms(STAINLESS_CELLS),
    };
    let surface_len = atoms
        .iter()
        .filter(|atom| is_surface(material, atom))
        .count();
    let surface_order = oxidation_order(material, &atoms);
    (atoms, surface_len, surface_order)
}

/// 氧化顺序：表面**铁**原子按「到块角 (−nx·a/2, −ny·a/2, 底面) 的距离，同距按下标」升序。
/// 不锈钢表面的 Cr/Ni 计入 `surface_len` 与钝化膜，但只有 Fe 会氧化变锈色。
fn oxidation_order(material: Material, atoms: &[LatticeAtom]) -> Vec<usize> {
    let (a, [nx, ny, _]) = cell_dims(material);
    let corner = vec3(-(nx as f64) * a / 2.0, -(ny as f64) * a / 2.0, BLOCK_BASE_Z);
    let mut order: Vec<usize> = (0..atoms.len())
        .filter(|&i| is_surface(material, &atoms[i]) && atoms[i].kind == AtomKind::Iron)
        .collect();
    order.sort_by(|&p, &q| {
        let dp = (atoms[p].pos - corner).length();
        let dq = (atoms[q].pos - corner).length();
        dp.total_cmp(&dq).then(p.cmp(&q))
    });
    order
}

impl MetalRustSim {
    pub fn new() -> Self {
        let mut actions = Vec::with_capacity(4);
        for material in Material::ALL {
            let description = match material {
                Material::Iron => "切换到铁单质：体心立方晶格，生锈较慢",
                Material::CarbonSteel => "切换到碳素钢：体心立方 + 间隙碳，生锈最快",
                Material::Stainless => "切换到不锈钢：面心立方 + 铬/镍，钝化膜几乎不生锈",
            };
            actions.push(ActionSpec {
                id: material.action_id(),
                label: material.label(),
                description,
            });
        }
        actions.push(ActionSpec {
            id: ACTION_POUR_ACID,
            label: "倒一些酸",
            description: "滴一份盐酸 (HCl)：溶解红锈生成水和氯化铁 (FeCl₃) 流走，暂时抑制生锈（8 s 窗口）",
        });
        let mut sim = Self {
            material: Material::Iron,
            atoms: Vec::new(),
            time: 0.0,
            rusted: 0.0,
            surface_len: 0,
            film_progress: 0.0,
            acid_left: 0.0,
            acid_pours: 0,
            hint: None,
            samples: Vec::new(),
            surface_order: Vec::new(),
            actions,
            params: ParamSet::new(Vec::new()).unwrap_or_default(),
        };
        sim.rebuild();
        sim
    }

    /// 按当前材料重建初态（材料切换 / 重置共用）。
    fn rebuild(&mut self) {
        let (atoms, surface_len, surface_order) = build(self.material);
        self.atoms = atoms;
        self.surface_len = surface_len;
        self.surface_order = surface_order;
        self.time = 0.0;
        self.rusted = 0.0;
        self.film_progress = 0.0;
        self.acid_left = 0.0;
        self.acid_pours = 0;
        self.hint = None;
        self.samples.clear();
        self.sync_oxidation();
    }

    /// 当前锈蚀百分比（0–100）。
    pub fn rust_fraction(&self) -> f64 {
        self.rusted / self.surface_len as f64 * 100.0
    }

    /// 把 `rusted` 累计量同步到表面原子的 `oxidized` 变色上（守恒：只变色）。
    fn sync_oxidation(&mut self) {
        let oxidized_count = self.rusted as usize;
        for (rank, &atom_idx) in self.surface_order.iter().enumerate() {
            self.atoms[atom_idx].oxidized = rank < oxidized_count;
        }
    }

    /// 每跨过 0.5 s 整数倍记一个曲线采样点，上限 600 条（超出丢最旧）。
    fn record_sample(&mut self) {
        let next = match self.samples.last() {
            Some(&(t, _)) => t + SAMPLE_DT,
            None => SAMPLE_DT,
        };
        if self.time + 1e-9 >= next {
            let fraction = self.rust_fraction();
            self.samples.push((next, fraction));
            if self.samples.len() > SAMPLE_CAP {
                self.samples.remove(0);
            }
        }
    }
}

impl Simulation for MetalRustSim {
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
        self.rebuild();
    }

    fn step(&mut self, dt: f64) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let dt = dt.min(0.05);
        self.time += dt;
        let mut expire_hint = false;
        if let Some((_, left)) = self.hint.as_mut() {
            *left -= dt;
            expire_hint = *left <= 0.0;
        }
        if expire_hint {
            self.hint = None;
        }
        if self.acid_left > 0.0 {
            // 酸窗口：盐酸 (HCl) 的 H+ 溶解红锈生成水，Cl- 与 Fe 生成 FeCl₃ 流走，同时抑制生锈
            self.acid_left = (self.acid_left - dt).max(0.0);
            let dissolve = (ACID_DISSOLVE_PER_SEC * dt).min(self.rusted);
            self.rusted -= dissolve;
        } else if self.material == Material::Stainless {
            if self.film_progress < PASSIVATION_SECS {
                // 成膜期：可少量生锈，封在 min(3 原子, 表面 1.5%) 之后不再变化（钝化膜挡住氧气和水）
                self.film_progress += dt;
                let surface_cap = self.surface_len as f64 * STAINLESS_SURFACE_FRACTION_CAP;
                self.rusted = (self.rusted + OXIDIZE_PER_SEC[2] * dt)
                    .min(RUST_CAP_STAINLESS)
                    .min(surface_cap);
            }
        } else {
            let rate = match self.material {
                Material::Iron => OXIDIZE_PER_SEC[0],
                Material::CarbonSteel => OXIDIZE_PER_SEC[1],
                Material::Stainless => OXIDIZE_PER_SEC[2],
            };
            self.rusted = (self.rusted + rate * dt).min(self.surface_len as f64);
        }
        self.sync_oxidation();
        self.record_sample();
    }

    fn output(&self) -> SimOutput {
        let mut scene = Scene3D::default();
        scene::add_scene(self, &mut scene);
        let points: Vec<[f64; 2]> = if self.samples.is_empty() {
            vec![[0.0, 0.0], [0.0, 0.0]]
        } else {
            self.samples.iter().map(|&(x, y)| [x, y]).collect()
        };
        let chart = Chart {
            title: "锈蚀百分比 (Rust)".to_owned(),
            x_label: "时间 (s)".to_owned(),
            y_label: "锈蚀 (%)".to_owned(),
            series: vec![Series {
                name: "锈蚀 (%)".to_owned(),
                color: COLOR_RUST_SERIES,
                points,
                dashed: false,
            }],
            reference_lines: vec![ReferenceLine {
                y: 100.0,
                label: "锈满 (full)".to_owned(),
                color: COLOR_REFERENCE,
            }],
            y_range: Some((0.0, 105.0)),
        };
        let surface_state = if self.acid_left > 0.0 {
            if self.rusted > 0.0 {
                "除锈中"
            } else {
                "酸抑制生锈"
            }
        } else if self.material == Material::Stainless {
            if self.film_progress >= PASSIVATION_SECS {
                "钝化膜完好"
            } else {
                "成膜中"
            }
        } else if self.rust_fraction() == 0.0 {
            "未生锈"
        } else {
            "生锈中"
        };
        let readouts = vec![
            Readout {
                label: "材料".to_owned(),
                value: self.material.label().to_owned(),
            },
            Readout {
                label: "晶体结构".to_owned(),
                value: self.material.crystal_label().to_owned(),
            },
            Readout {
                label: "锈蚀百分比".to_owned(),
                value: format!("{:.0} %", self.rust_fraction()),
            },
            Readout {
                label: "表面状态".to_owned(),
                value: surface_state.to_owned(),
            },
            Readout {
                label: "已倒酸".to_owned(),
                value: format!("{} 份", self.acid_pours),
            },
        ];
        SimOutput {
            scene,
            inset: Some(InsetScene {
                title: inset::inset_title(self).to_owned(),
                caption: inset::inset_caption(self).to_owned(),
                scene: inset::build_inset_scene(self, self.time),
            }),
            chart: Some(chart),
            histogram: None,
            panels: Vec::new(),
            readouts,
        }
    }

    fn actions(&self) -> &[ActionSpec] {
        &self.actions
    }

    fn trigger_action(&mut self, id: &str) -> Result<(), SimError> {
        if let Some(material) = Material::ALL.iter().copied().find(|m| m.action_id() == id) {
            self.material = material;
            self.rebuild();
            return Ok(());
        }
        if id == ACTION_POUR_ACID {
            self.acid_pours += 1;
            if self.material == Material::Stainless {
                // 钝化膜耐盐酸：不进酸窗口，只提示
                self.hint = Some((HINT_STAINLESS, HINT_SECS));
            } else {
                self.acid_left = ACID_WINDOW_SECS;
                if self.rust_fraction() == 0.0 {
                    self.hint = Some((HINT_NO_RUST, HINT_SECS));
                } else {
                    self.hint = None;
                }
            }
            return Ok(());
        }
        Err(SimError::UnknownAction(id.to_owned()))
    }

    fn active_actions(&self) -> Vec<&'static str> {
        vec![self.material.action_id()]
    }

    fn initial_view(&self) -> Option<CameraPreset> {
        Some(CameraPreset {
            yaw: 0.5,
            pitch: 0.28,
            distance: 42.0,
            // 瞄准块顶上方的漂浮分子区，让整块晶格与图例都进画面。
            target: Vec3::new(0.0, 0.0, 7.5),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 指定材料的模拟（走公开的材料切换路径）。
    fn sim_of(material: Material) -> MetalRustSim {
        let mut sim = MetalRustSim::new();
        sim.trigger_action(material.action_id()).expect("switch");
        sim
    }

    /// 以 0.05 s 步长推进 `steps` 步。
    fn steps(sim: &mut MetalRustSim, step_count: usize) {
        for _ in 0..step_count {
            sim.step(0.05);
        }
    }

    fn readout(sim: &MetalRustSim, label: &str) -> String {
        sim.output()
            .readouts
            .iter()
            .find(|r| r.label == label)
            .map(|r| r.value.clone())
            .unwrap_or_default()
    }

    fn count_kinds(sim: &MetalRustSim) -> (usize, usize, usize, usize) {
        let mut counts = (0, 0, 0, 0); // (Fe, C, Cr, Ni)
        for atom in &sim.atoms {
            match atom.kind {
                AtomKind::Iron => counts.0 += 1,
                AtomKind::Carbon => counts.1 += 1,
                AtomKind::Chromium => counts.2 += 1,
                AtomKind::Nickel => counts.3 += 1,
            }
        }
        counts
    }

    fn cell_dims(material: Material) -> (f64, [usize; 3]) {
        match material {
            Material::Iron => (CELL_A, IRON_CELLS),
            Material::CarbonSteel => (CELL_A, STEEL_CELLS),
            Material::Stainless => (CELL_A_FCC, STAINLESS_CELLS),
        }
    }

    /// 按 plan 的 SURFACE_SKIN 规则独立重算表面原子数（C 不计入）。
    fn rule_surface_len(material: Material, atoms: &[LatticeAtom]) -> usize {
        let (a, [nx, ny, nz]) = cell_dims(material);
        let hx = nx as f64 * a / 2.0;
        let hy = ny as f64 * a / 2.0;
        let z_lo = BLOCK_BASE_Z + SURFACE_SKIN;
        let z_hi = BLOCK_BASE_Z + nz as f64 * a - SURFACE_SKIN;
        atoms
            .iter()
            .filter(|atom| atom.kind != AtomKind::Carbon)
            .filter(|atom| {
                let x = f64::from(atom.pos.x);
                let y = f64::from(atom.pos.y);
                let z = f64::from(atom.pos.z);
                x.abs() >= hx - SURFACE_SKIN
                    || y.abs() >= hy - SURFACE_SKIN
                    || z <= z_lo
                    || z >= z_hi
            })
            .count()
    }

    /// 按 plan 规则独立重算氧化顺序：表面铁原子按「到块角的距离，同距按下标」升序。
    /// （Cr/Ni 计入表面但与碳一样不会氧化。）
    fn rule_surface_order(material: Material, atoms: &[LatticeAtom]) -> Vec<usize> {
        let (a, [nx, ny, _nz]) = cell_dims(material);
        let corner = Vec3::new(
            (-(nx as f64) * a / 2.0) as f32,
            (-(ny as f64) * a / 2.0) as f32,
            BLOCK_BASE_Z as f32,
        );
        let mut surface: Vec<usize> = (0..atoms.len())
            .filter(|&i| {
                atoms[i].kind == AtomKind::Iron && rule_surface_len(material, &atoms[i..i + 1]) == 1
            })
            .collect();
        surface.sort_by(|&a_idx, &b_idx| {
            let da = (atoms[a_idx].pos - corner).length();
            let db = (atoms[b_idx].pos - corner).length();
            da.total_cmp(&db).then(a_idx.cmp(&b_idx))
        });
        surface
    }

    #[test]
    fn lattice_counts_are_pinned() {
        let (fe, c, cr, ni) = count_kinds(&sim_of(Material::Iron));
        assert_eq!((fe, c, cr, ni), (219, 0, 0, 0));
        let (fe, c, cr, ni) = count_kinds(&sim_of(Material::CarbonSteel));
        assert_eq!((fe, c, cr, ni), (219, 12, 0, 0));
        let stainless = sim_of(Material::Stainless);
        let (fe, c, cr, ni) = count_kinds(&stainless);
        assert_eq!((fe, c, cr, ni), (231, 0, 36, 17));
        assert_eq!(stainless.atoms.len(), 284);
        // 坐标有限且在块包围盒内
        for material in Material::ALL {
            let sim = sim_of(material);
            let (a, [nx, ny, nz]) = cell_dims(material);
            let hx = nx as f64 * a / 2.0;
            let hy = ny as f64 * a / 2.0;
            let z_top = BLOCK_BASE_Z + nz as f64 * a;
            for atom in &sim.atoms {
                assert!(atom.pos.is_finite());
                let (x, y, z) = (
                    f64::from(atom.pos.x),
                    f64::from(atom.pos.y),
                    f64::from(atom.pos.z),
                );
                assert!(x.abs() <= hx + 1e-4, "{material:?} x={x}");
                assert!(y.abs() <= hy + 1e-4, "{material:?} y={y}");
                assert!(
                    (BLOCK_BASE_Z - 1e-4..=(z_top + 1e-4)).contains(&z),
                    "{material:?} z={z}"
                );
            }
        }
    }

    #[test]
    fn surface_len_matches_rule_and_positive() {
        for material in Material::ALL {
            let sim = sim_of(material);
            assert_eq!(sim.surface_len, rule_surface_len(material, &sim.atoms));
            assert!(sim.surface_len > 50, "{material:?} = {}", sim.surface_len);
        }
    }

    #[test]
    fn oxidation_order_is_deterministic() {
        for material in Material::ALL {
            let first = sim_of(material);
            let second = sim_of(material);
            assert_eq!(first.surface_order, second.surface_order);
            let expected = rule_surface_order(material, &first.atoms);
            assert_eq!(first.surface_order, expected);
            // 首元素是距块角最近的表面原子
            let head = first.surface_order.first().copied().unwrap_or_default();
            assert!(head < first.atoms.len());
            assert!(rule_surface_len(material, &first.atoms[head..=head]) == 1);
        }
    }

    #[test]
    fn default_is_iron_and_reads_pinned() {
        let sim = MetalRustSim::new();
        assert_eq!(sim.material, Material::Iron);
        assert_eq!(sim.metadata().id, "metal_rust");
        assert_eq!(readout(&sim, "材料"), "铁单质");
        assert_eq!(readout(&sim, "晶体结构"), "体心立方 BCC");
        assert_eq!(readout(&sim, "锈蚀百分比"), "0 %");
        assert_eq!(readout(&sim, "表面状态"), "未生锈");
        assert_eq!(readout(&sim, "已倒酸"), "0 份");
    }

    #[test]
    fn rusting_progresses_and_conserves_iron() {
        let mut sim = sim_of(Material::CarbonSteel);
        let total = sim.atoms.len();
        let (fe_before, c_before, _, _) = count_kinds(&sim);
        steps(&mut sim, 40); // 2 s
        assert!(sim.rust_fraction() > 0.0);
        assert_eq!(sim.atoms.len(), total);
        assert_eq!(count_kinds(&sim), (fe_before, c_before, 0, 0));
        // 112 表面原子 ÷ 12 原子/s ≈ 9.33 s 锈满；累计 18 s 足够
        steps(&mut sim, 320);
        assert!((sim.rust_fraction() - 100.0).abs() < 1e-9);
        assert_eq!(
            sim.atoms.iter().filter(|atom| atom.oxidized).count(),
            sim.surface_len
        );
    }

    #[test]
    fn steel_rusts_faster_than_iron() {
        let mut steel = sim_of(Material::CarbonSteel);
        let mut iron = sim_of(Material::Iron);
        steps(&mut steel, 40);
        steps(&mut iron, 40);
        assert!(steel.rust_fraction() > iron.rust_fraction());
    }

    #[test]
    fn stainless_passivates_and_caps() {
        let mut sim = sim_of(Material::Stainless);
        steps(&mut sim, 40); // 2 s：仍在成膜期
        assert_eq!(readout(&sim, "表面状态"), "成膜中");
        assert!(sim.rusted > 0.0);
        steps(&mut sim, 80); // 6 s：成膜完成
        assert_eq!(readout(&sim, "表面状态"), "钝化膜完好");
        assert!(sim.film_progress >= PASSIVATION_SECS);
        // 1.5% 封顶生效：min(3, 162 × 0.015 = 2.43)（只断言 ≤ 3 无法区分）
        assert_eq!(sim.surface_len, 162);
        let cap = RUST_CAP_STAINLESS.min(sim.surface_len as f64 * STAINLESS_SURFACE_FRACTION_CAP);
        assert!((cap - 2.43).abs() < 1e-12, "cap = {cap}");
        assert!(sim.rusted < RUST_CAP_STAINLESS, "1.5% 封顶先于 3 原子生效");
        assert!(
            (sim.rusted - cap).abs() < 1e-12,
            "rusted = {} 应封顶在 {cap}",
            sim.rusted
        );
        let capped = sim.rusted;
        steps(&mut sim, 400); // 再跑 20 s：封顶不动
        assert_eq!(sim.rusted, capped);
    }

    #[test]
    fn stainless_only_iron_atoms_turn_rust_color() {
        let mut sim = sim_of(Material::Stainless);
        let mut done = 0usize;
        for (target, label) in [(20usize, "1.0 s"), (40, "2.0 s"), (60, "3.0 s")] {
            while done < target {
                sim.step(0.05);
                done += 1;
            }
            assert!(sim.rusted > 0.0, "{label} 成膜期应有少量表面 Fe 氧化");
            let mut scene = Scene3D::default();
            scene::add_scene(&sim, &mut scene);
            let rust: Vec<_> = scene
                .spheres
                .iter()
                .filter(|s| s.color == scene::COLOR_FE_RUST && s.radius == scene::RADIUS_ATOM)
                .collect();
            // 锈色球只能落在 Fe 原子位置：Cr/Ni 保持本色
            for sphere in &rust {
                let atom = sim
                    .atoms
                    .iter()
                    .find(|a| a.pos == sphere.center)
                    .unwrap_or_else(|| panic!("{label} 锈色球不在原子位置"));
                assert_eq!(
                    atom.kind,
                    AtomKind::Iron,
                    "{label} 锈色球是 {:?}，不是 Fe",
                    atom.kind
                );
            }
            let count_color = |color: Rgba| {
                scene
                    .spheres
                    .iter()
                    .filter(|s| s.color == color && s.radius == scene::RADIUS_ATOM)
                    .count()
            };
            assert_eq!(count_color(scene::COLOR_CR), 36, "{label} Cr 保持蓝色");
            assert_eq!(count_color(scene::COLOR_NI), 17, "{label} Ni 保持银色");
            assert!(
                sim.atoms
                    .iter()
                    .filter(|a| a.oxidized)
                    .all(|a| a.kind == AtomKind::Iron),
                "{label} 只有 Fe 原子会被标记氧化"
            );
            let oxidized_fe = sim
                .atoms
                .iter()
                .filter(|a| a.oxidized && a.kind == AtomKind::Iron)
                .count();
            assert!(oxidized_fe >= 1, "{label} 至少 1 个表面 Fe 氧化");
            assert_eq!(rust.len(), oxidized_fe, "{label} 锈色球数 = 氧化 Fe 数");
        }
    }

    #[test]
    fn iron_and_steel_rust_behavior_unchanged() {
        let mut iron = sim_of(Material::Iron);
        let mut steel = sim_of(Material::CarbonSteel);
        steps(&mut iron, 21); // 1.05 s：铁 7/s -> 7.35
        steps(&mut steel, 21); // 1.05 s：碳素钢 12/s -> 12.6
        assert!(
            (iron.rusted - 7.35).abs() < 1e-9,
            "iron rusted = {}",
            iron.rusted
        );
        assert!(
            (steel.rusted - 12.6).abs() < 1e-9,
            "steel rusted = {}",
            steel.rusted
        );
        for (sim, rust_atoms) in [(&iron, 7usize), (&steel, 12usize)] {
            let mut scene = Scene3D::default();
            scene::add_scene(sim, &mut scene);
            let rust = scene
                .spheres
                .iter()
                .filter(|s| s.color == scene::COLOR_FE_RUST && s.radius == scene::RADIUS_ATOM)
                .count();
            assert_eq!(rust, rust_atoms);
            assert_eq!(sim.atoms.iter().filter(|a| a.oxidized).count(), rust_atoms);
            assert!(
                sim.atoms
                    .iter()
                    .filter(|a| a.oxidized)
                    .all(|a| a.kind == AtomKind::Iron)
            );
        }
    }

    #[test]
    fn acid_dissolves_then_rust_resumes() {
        let mut sim = sim_of(Material::CarbonSteel);
        steps(&mut sim, 90); // 4.5 s -> ~31 %
        let before = sim.rust_fraction();
        assert!(before > 25.0);
        sim.trigger_action(ACTION_POUR_ACID).expect("pour");
        assert_eq!(sim.acid_left, ACID_WINDOW_SECS);
        steps(&mut sim, 40); // 2 s：明显回落
        let dipped = sim.rust_fraction();
        assert!(dipped < before - 10.0, "{dipped} vs {before}");
        assert_eq!(readout(&sim, "表面状态"), "除锈中");
        steps(&mut sim, 80); // +4 s，仍在窗口内（t=10.5 < 12.5）：暂停在 0
        assert_eq!(sim.rust_fraction(), 0.0);
        assert_eq!(readout(&sim, "表面状态"), "酸抑制生锈");
        steps(&mut sim, 70); // +3.5 s -> t=14.0，窗口（至 12.5）已过：重新上升
        assert!(sim.rust_fraction() > 0.0);
        assert_eq!(readout(&sim, "表面状态"), "生锈中");
    }

    #[test]
    fn pour_on_clean_iron_gives_hint() {
        let mut sim = sim_of(Material::Iron);
        assert_eq!(sim.rusted, 0.0);
        sim.trigger_action(ACTION_POUR_ACID).expect("pour");
        assert_eq!(sim.acid_pours, 1);
        assert_eq!(sim.hint.map(|(text, _)| text), Some(HINT_NO_RUST));
        assert_eq!(sim.acid_left, ACID_WINDOW_SECS);
        steps(&mut sim, 20); // 窗口内不生锈
        assert_eq!(sim.rust_fraction(), 0.0);
    }

    #[test]
    fn pour_on_stainless_gives_hint_and_no_window() {
        let mut sim = sim_of(Material::Stainless);
        sim.trigger_action(ACTION_POUR_ACID).expect("pour");
        assert_eq!(sim.acid_pours, 1);
        assert_eq!(sim.hint.map(|(text, _)| text), Some(HINT_STAINLESS));
        assert_eq!(sim.acid_left, 0.0);
        // 膜的进程不受倒酸影响（与未倒酸的对照一致）
        let mut plain = sim_of(Material::Stainless);
        steps(&mut sim, 40);
        steps(&mut plain, 40);
        assert!((sim.film_progress - plain.film_progress).abs() < 1e-12);
        assert_eq!(sim.acid_left, 0.0);
    }

    #[test]
    fn material_switch_resets_everything() {
        let mut sim = sim_of(Material::CarbonSteel);
        steps(&mut sim, 90);
        sim.trigger_action(ACTION_POUR_ACID).expect("pour");
        sim.trigger_action("metal_iron").expect("switch");
        assert_eq!(sim.material, Material::Iron);
        assert_eq!(sim.atoms.len(), 219);
        assert_eq!(sim.time, 0.0);
        assert_eq!(sim.rusted, 0.0);
        assert_eq!(sim.film_progress, 0.0);
        assert_eq!(sim.acid_left, 0.0);
        assert_eq!(sim.acid_pours, 0);
        assert!(sim.samples.is_empty());
        assert_eq!(sim.hint, None);
        assert_eq!(readout(&sim, "锈蚀百分比"), "0 %");
    }

    #[test]
    fn active_actions_reflects_material() {
        for material in Material::ALL {
            let sim = sim_of(material);
            assert_eq!(sim.active_actions(), vec![material.action_id()]);
        }
    }

    #[test]
    fn unknown_action_is_rejected() {
        let mut sim = MetalRustSim::new();
        assert!(matches!(
            sim.trigger_action("nope"),
            Err(SimError::UnknownAction(_))
        ));
    }

    #[test]
    fn non_finite_or_zero_dt_is_ignored() {
        let mut sim = MetalRustSim::new();
        for bad in [f64::NAN, f64::INFINITY, 0.0, -0.5] {
            sim.step(bad);
        }
        assert_eq!(sim.time, 0.0);
        assert_eq!(sim.rusted, 0.0);
        sim.step(1e9);
        assert!((sim.time - 0.05).abs() < 1e-12);
    }

    #[test]
    fn chart_samples_every_half_second_and_caps() {
        let mut sim = sim_of(Material::CarbonSteel);
        steps(&mut sim, 20); // 1 s -> 0.5 / 1.0 两个采样点
        assert_eq!(sim.samples.len(), 2);
        assert_eq!(sim.samples[0].0, 0.5);
        assert_eq!(sim.samples[1].0, 1.0);
        let chart = sim.output().chart.expect("chart");
        assert_eq!(chart.title, "锈蚀百分比 (Rust)");
        assert_eq!(chart.x_label, "时间 (s)");
        assert_eq!(chart.y_label, "锈蚀 (%)");
        assert_eq!(chart.series.len(), 1);
        assert_eq!(chart.series[0].name, "锈蚀 (%)");
        assert_eq!(chart.y_range, Some((0.0, 105.0)));
        assert_eq!(chart.reference_lines.len(), 1);
        assert_eq!(chart.reference_lines[0].y, 100.0);
        assert_eq!(chart.reference_lines[0].label, "锈满 (full)");
        // 无样本时给占位折线
        let fresh = sim_of(Material::Stainless);
        let points = fresh.output().chart.expect("chart").series[0]
            .points
            .clone();
        assert_eq!(points, vec![[0.0, 0.0], [0.0, 0.0]]);
        // 600 条上限（0.5 s × 600 = 300 s；跑到 351 s）
        steps(&mut sim, 7020);
        assert_eq!(sim.samples.len(), 600);
        for pair in sim.samples.windows(2) {
            assert!((pair[1].0 - pair[0].0 - SAMPLE_DT).abs() < 1e-9);
        }
        assert!(sim.samples.last().copied().unwrap_or_default().0 <= sim.time);
    }

    #[test]
    fn camera_preset_is_pinned() {
        let preset = MetalRustSim::new().initial_view().expect("preset");
        assert!((preset.yaw - 0.5).abs() < 1e-6, "yaw {}", preset.yaw);
        assert!((preset.pitch - 0.28).abs() < 1e-6, "pitch {}", preset.pitch);
        assert!(
            (preset.distance - 42.0).abs() < 1e-6,
            "distance {}",
            preset.distance
        );
        assert_eq!(preset.target, Vec3::new(0.0, 0.0, 7.5));
    }

    #[test]
    fn deterministic_same_steps_same_output() {
        fn script(sim: &mut MetalRustSim) {
            sim.trigger_action("metal_carbon_steel").expect("switch");
            steps(sim, 100); // 5 s
            sim.trigger_action(ACTION_POUR_ACID).expect("pour");
            steps(sim, 60); // 3 s
        }
        let mut a = MetalRustSim::new();
        script(&mut a);
        let mut b = MetalRustSim::new();
        script(&mut b);
        assert_eq!(a.output(), b.output());
    }

    #[test]
    fn catalog_exposes_metal_rust_after_reaction() {
        let catalog = crate::catalog();
        let index = catalog
            .iter()
            .position(|d| d.metadata.id == "metal_rust")
            .expect("metal_rust in catalog");
        assert_eq!(catalog[index].metadata.subject, Subject::Chemistry);
        assert_eq!(catalog[index].metadata.branch, "材料 (Materials)");
        assert_eq!(
            catalog[index - 1].metadata.id,
            "co2_balloon",
            "化学目录在 co2_balloon 之后"
        );
        let sim = (catalog[index].factory)();
        assert_eq!(sim.metadata(), catalog[index].metadata);
    }
}
