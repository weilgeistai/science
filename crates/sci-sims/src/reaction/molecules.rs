//! Ball-and-stick geometry for the molecules of the CO₂-balloon simulation:
//! baking soda (NaHCO₃), citric acid (C₆H₈O₇), carbon dioxide (CO₂) and the
//! water (H₂O) that the reactions leave behind in the bottle.
//!
//! Every molecule is drawn as a flat structure in the XZ plane (the plane
//! facing the camera) at the anchor's height, so the bonds stay readable:
//! atoms are small spheres in CPK colors, bonds are thin slate-gray lines and
//! a double bond is drawn as two parallel lines.
//!
//! The `scale` factor of the drawing helpers enlarges the atom radii and the
//! bond widths; the atomic positions are fixed by the geometry above and stay
//! the same in the main canvas and in the inset.

use sci_core::{Label, Line, Rgba, Scene3D, Sphere, Vec3};

/// Carbon atom color (CPK gray).
pub(crate) const COLOR_CARBON: Rgba = Rgba::rgb(107, 114, 128);
/// Oxygen atom color (CPK red).
pub(crate) const COLOR_OXYGEN: Rgba = Rgba::rgb(96, 165, 250);
/// Hydrogen atom color (CPK white).
pub(crate) const COLOR_HYDROGEN: Rgba = Rgba::rgb(241, 245, 249);
/// Sodium atom color (CPK purple).
pub(crate) const COLOR_SODIUM: Rgba = Rgba::rgb(168, 85, 247);
/// Bond line color (slate gray).
pub(crate) const COLOR_BOND: Rgba = Rgba::rgb(148, 163, 184);
/// Display radius of a carbon atom.
pub(crate) const RADIUS_C: f32 = 0.22;
/// Display radius of an oxygen atom.
pub(crate) const RADIUS_O: f32 = 0.20;
/// Display radius of a hydrogen atom.
pub(crate) const RADIUS_H: f32 = 0.13;
/// Display radius of a sodium atom.
pub(crate) const RADIUS_NA: f32 = 0.26;
/// Stroke width of a single bond.
pub(crate) const BOND_WIDTH: f32 = 0.07;
/// Distance between the two lines of a double bond.
pub(crate) const DOUBLE_BOND_GAP: f32 = 0.06;
/// Title of the molecular close-up inset.
pub(crate) const INSET_TITLE: &str = "分子特写 (molecular close-up)";
/// Caption of the inset while only baking soda is present.
pub(crate) const INSET_CAPTION_SODA: &str = "小苏打 NaHCO₃：紫 Na 灰 C 蓝 O 白 H";
/// Caption of the inset once the citric acid has been poured.
pub(crate) const INSET_CAPTION_REACTION: &str = "H+ 转移 · C 与 2 个 O 变成 CO₂（循环）";
/// Length of one full inset loop (three reaction cycles).
pub(crate) const INSET_LOOP_SECS: f64 = 7.2;
/// Length of one inset cycle (one acidic hydrogen transfer).
pub(crate) const INSET_CYCLE_SECS: f64 = 2.4;

/// Zoom factor of the inset molecules (atom radii and bond widths).
const INSET_SCALE: f32 = 1.35;

/// Text color of the scene labels (the legend rows and the molecule cards).
const COLOR_LABEL_TEXT: Rgba = Rgba::rgb(241, 245, 249);
/// Gold of the three acidic hydrogens on the citric-acid reference card.
const COLOR_ACIDIC_H: Rgba = Rgba::rgb(251, 191, 36);
/// Display scale of the three molecule reference cards on the right.
const CARD_SCALE: f32 = 0.65;
/// 卡片分子整体（原子位置）放大倍数——比原来稍大一点。
const CARD_POSITION_SCALE: f32 = 1.25;
/// Anchors of the three reference cards (right of the bottle, top to bottom).
const CARD_ANCHOR_CITRIC: Vec3 = Vec3::new(19.5, 0.0, 21.0);
const CARD_ANCHOR_SODA: Vec3 = Vec3::new(19.5, 0.0, 13.5);
const CARD_ANCHOR_CO2: Vec3 = Vec3::new(19.5, 0.0, 7.5);
/// Vertical gap between a card and its name label.
const CARD_LABEL_GAP: f32 = 3.2;
/// Height of the caption under the citric-acid card.
const CARD_CAPTION_Z: f32 = 16.4;
/// Font size of a card name label and of the acidic-H caption.
const CARD_LABEL_SIZE: f32 = 11.0;
const CARD_CAPTION_SIZE: f32 = 10.0;
/// Pinned texts of the card name labels and of the acidic-H caption.
const CARD_LABEL_CITRIC: &str = "柠檬酸 C₆H₈O₇";
const CARD_LABEL_SODA: &str = "小苏打 NaHCO₃";
const CARD_LABEL_CO2: &str = "二氧化碳 CO₂";
const CARD_CAPTION_ACIDIC_H: &str = "金色 = 3 个酸性 H+";

/// A molecule-local coordinate `(x, z)` relative to the anchor.
type Local = (f32, f32);

/// World position of a molecule-local coordinate.
fn world(anchor: Vec3, local: Local) -> Vec3 {
    Vec3::new(anchor.x + local.0, anchor.y, anchor.z + local.1)
}

/// Pushes one atom sphere at a molecule-local coordinate.
fn push_atom(
    scene: &mut Scene3D,
    anchor: Vec3,
    local: Local,
    radius: f32,
    color: Rgba,
    scale: f32,
) {
    scene.spheres.push(Sphere {
        center: world(anchor, local),
        radius: radius * scale,
        color,
    });
}

/// Pushes one single bond between two molecule-local coordinates.
fn push_bond(scene: &mut Scene3D, anchor: Vec3, from: Local, to: Local, width: f32, dashed: bool) {
    scene.lines.push(Line {
        from: world(anchor, from),
        to: world(anchor, to),
        color: COLOR_BOND,
        width,
        dashed,
    });
}

/// Pushes a double bond as two parallel lines around the bond axis.
fn push_double_bond(scene: &mut Scene3D, anchor: Vec3, from: Local, to: Local, width: f32) {
    let axis = Vec3::new(to.0 - from.0, 0.0, to.1 - from.1).normalized_or(Vec3::new(1.0, 0.0, 0.0));
    let perpendicular = Vec3::new(-axis.z, 0.0, axis.x);
    for sign in [-1.0_f32, 1.0] {
        let offset = perpendicular * (DOUBLE_BOND_GAP * sign);
        scene.lines.push(Line {
            from: world(anchor, from) + offset,
            to: world(anchor, to) + offset,
            color: COLOR_BOND,
            width,
            dashed: false,
        });
    }
}

/// Draws a whole baking-soda molecule (NaHCO₃) at the anchor.
///
/// The structure is flat in the XZ plane: carbon in the middle, a double bond
/// to the upper oxygen, a hydroxyl group on the left and a sodium ion on the
/// right joined by a dashed (ionic) bond.
pub(crate) fn push_sodium_bicarbonate(scene: &mut Scene3D, anchor: Vec3, scale: f32) {
    const C: Local = (0.0, 0.0);
    const O_TOP: Local = (0.0, 0.42);
    const O_LEFT: Local = (-0.42, -0.24);
    const H_LEFT: Local = (-0.75, 0.01);
    const O_RIGHT: Local = (0.42, -0.24);
    const NA: Local = (0.86, -0.20);

    push_atom(scene, anchor, C, RADIUS_C, COLOR_CARBON, scale);
    push_atom(scene, anchor, O_TOP, RADIUS_O, COLOR_OXYGEN, scale);
    push_atom(scene, anchor, O_LEFT, RADIUS_O, COLOR_OXYGEN, scale);
    push_atom(scene, anchor, H_LEFT, RADIUS_H, COLOR_HYDROGEN, scale);
    push_atom(scene, anchor, O_RIGHT, RADIUS_O, COLOR_OXYGEN, scale);
    push_atom(scene, anchor, NA, RADIUS_NA, COLOR_SODIUM, scale);

    let width = BOND_WIDTH * scale;
    push_double_bond(scene, anchor, C, O_TOP, width);
    push_bond(scene, anchor, C, O_LEFT, width, false);
    push_bond(scene, anchor, O_LEFT, H_LEFT, width, false);
    push_bond(scene, anchor, C, O_RIGHT, width, false);
    push_bond(scene, anchor, O_RIGHT, NA, width, true);
}

/// Draws a carbon-dioxide molecule (CO₂) at the anchor: linear O=C=O.
pub(crate) fn push_co2(scene: &mut Scene3D, anchor: Vec3, scale: f32) {
    const O_LEFT: Local = (-0.42, 0.0);
    const C: Local = (0.0, 0.0);
    const O_RIGHT: Local = (0.42, 0.0);

    push_atom(scene, anchor, O_LEFT, RADIUS_O, COLOR_OXYGEN, scale);
    push_atom(scene, anchor, C, RADIUS_C, COLOR_CARBON, scale);
    push_atom(scene, anchor, O_RIGHT, RADIUS_O, COLOR_OXYGEN, scale);

    let width = BOND_WIDTH * scale;
    push_double_bond(scene, anchor, C, O_LEFT, width);
    push_double_bond(scene, anchor, C, O_RIGHT, width);
}

/// Draws a whole citric-acid molecule (C₆H₈O₇) at the anchor.
///
/// The three acidic hydrogens sit in slots 0 (left), 1 (right) and 2 (bottom);
/// the slot `i` is drawn only when `i >= 3 - protons_left`.
pub(crate) fn push_citric_acid(scene: &mut Scene3D, anchor: Vec3, protons_left: u8, scale: f32) {
    // The acidic hydrogen of slot `i` is drawn when `i >= 3 - protons_left`,
    // so the reactions remove the left, then the right, then the bottom one.
    let threshold = 3usize.saturating_sub(protons_left.min(3) as usize);
    let hidden: Vec<usize> = (0..3).filter(|slot| *slot < threshold).collect();
    push_citric_acid_hiding(scene, anchor, &hidden, COLOR_HYDROGEN, scale);
}

/// Draws a citric-acid molecule with the given acidic slots hidden.
///
/// `acidic_color` is the color of the three acidic hydrogens: white in the
/// main canvas and the inset, gold on the reference card.
fn push_citric_acid_hiding(
    scene: &mut Scene3D,
    anchor: Vec3,
    hidden: &[usize],
    acidic_color: Rgba,
    scale: f32,
) {
    const C1: Local = (-1.01, -0.12);
    const C2: Local = (-0.59, 0.07);
    const C3: Local = (0.00, -0.16);
    const C4: Local = (0.59, 0.07);
    const C5: Local = (1.01, -0.12);
    const C6: Local = (0.00, -0.63);
    const O1A: Local = (-1.20, 0.21);
    const O1B: Local = (-1.29, -0.45);
    const H1B: Local = (-1.70, -0.36);
    const O5A: Local = (1.20, 0.21);
    const O5B: Local = (1.29, -0.45);
    const H5B: Local = (1.70, -0.36);
    const O3: Local = (0.00, 0.26);
    const H3: Local = (0.00, 0.68);
    const O6A: Local = (-0.35, -0.87);
    const O6B: Local = (0.35, -0.87);
    const H6B: Local = (0.35, -1.29);
    const H2A: Local = (-0.54, 0.49);
    const H2B: Local = (-0.56, -0.35);
    const H4A: Local = (0.54, 0.49);
    const H4B: Local = (0.56, -0.35);

    // The acidic hydrogen of slot `i` is drawn unless that slot is hidden.
    let acidic_visible = |slot: usize| !hidden.contains(&slot);

    for local in [C1, C2, C3, C4, C5, C6] {
        push_atom(scene, anchor, local, RADIUS_C, COLOR_CARBON, scale);
    }
    for local in [O1A, O1B, O5A, O5B, O3, O6A, O6B] {
        push_atom(scene, anchor, local, RADIUS_O, COLOR_OXYGEN, scale);
    }
    for local in [H3, H2A, H2B, H4A, H4B] {
        push_atom(scene, anchor, local, RADIUS_H, COLOR_HYDROGEN, scale);
    }
    if acidic_visible(0) {
        push_atom(scene, anchor, H1B, RADIUS_H, acidic_color, scale);
    }
    if acidic_visible(1) {
        push_atom(scene, anchor, H5B, RADIUS_H, acidic_color, scale);
    }
    if acidic_visible(2) {
        push_atom(scene, anchor, H6B, RADIUS_H, acidic_color, scale);
    }

    let width = BOND_WIDTH * scale;
    push_bond(scene, anchor, C1, C2, width, false);
    push_bond(scene, anchor, C2, C3, width, false);
    push_bond(scene, anchor, C3, C4, width, false);
    push_bond(scene, anchor, C4, C5, width, false);
    push_bond(scene, anchor, C3, C6, width, false);
    push_double_bond(scene, anchor, C1, O1A, width);
    push_bond(scene, anchor, C1, O1B, width, false);
    push_double_bond(scene, anchor, C5, O5A, width);
    push_bond(scene, anchor, C5, O5B, width, false);
    push_bond(scene, anchor, C3, O3, width, false);
    push_bond(scene, anchor, O3, H3, width, false);
    push_double_bond(scene, anchor, C6, O6A, width);
    push_bond(scene, anchor, C6, O6B, width, false);
    push_bond(scene, anchor, C2, H2A, width, false);
    push_bond(scene, anchor, C2, H2B, width, false);
    push_bond(scene, anchor, C4, H4A, width, false);
    push_bond(scene, anchor, C4, H4B, width, false);
    if acidic_visible(0) {
        push_bond(scene, anchor, O1B, H1B, width, false);
    }
    if acidic_visible(1) {
        push_bond(scene, anchor, O5B, H5B, width, false);
    }
    if acidic_visible(2) {
        push_bond(scene, anchor, O6B, H6B, width, false);
    }
}

/// Pinned offsets of the two hydrogens of a water molecule relative to the
/// oxygen: `0.16·sin/cos` of half the H–O–H angle (104.5° / 2 = 52.25°), so
/// the O–H bond is exactly 0.16 long and the angle between the two O–H bonds
/// is exactly 104.5°.
pub(crate) const WATER_H_OFFSET: (f32, f32) = (0.12651033, 0.09795475);

/// Draws a water molecule (H₂O) at the anchor: a red oxygen with two white
/// hydrogens in the pinned V shape and two O–H bond lines; there is no H–H
/// bond.
pub(crate) fn push_water(scene: &mut Scene3D, anchor: Vec3, scale: f32) {
    const O: Local = (0.0, 0.0);
    let left = (-WATER_H_OFFSET.0 * scale, WATER_H_OFFSET.1 * scale);
    let right = (WATER_H_OFFSET.0 * scale, WATER_H_OFFSET.1 * scale);

    push_atom(scene, anchor, O, RADIUS_O, COLOR_OXYGEN, scale);
    push_atom(scene, anchor, left, RADIUS_H, COLOR_HYDROGEN, scale);
    push_atom(scene, anchor, right, RADIUS_H, COLOR_HYDROGEN, scale);

    let width = BOND_WIDTH * scale;
    push_bond(scene, anchor, O, left, width, false);
    push_bond(scene, anchor, O, right, width, false);
}

/// Position of an acidic hydrogen slot (0 left / 1 right / 2 bottom).
pub(crate) fn acid_hydrogen_position(anchor: Vec3, slot: usize) -> Vec3 {
    match slot {
        0 => world(anchor, (-1.70, -0.36)),
        1 => world(anchor, (1.70, -0.36)),
        2 => world(anchor, (0.35, -1.29)),
        _ => anchor,
    }
}

/// Draws the three always-on molecule reference cards on the right side of
/// the canvas: citric acid (with the 3 acidic hydrogens in gold), baking
/// soda and carbon dioxide, each with its pinned name label.
pub(crate) fn push_molecule_cards(scene: &mut Scene3D) {
    // Scale atom positions about each card anchor so the whole molecule model
    // is a bit larger (atom radii use CARD_SCALE directly).
    let draw_scaled =
        |scene: &mut Scene3D, anchor: Vec3, draw: &dyn Fn(&mut Scene3D, Vec3, f32)| {
            let mut temp = Scene3D::default();
            draw(&mut temp, Vec3::ZERO, CARD_SCALE / CARD_POSITION_SCALE);
            for s in temp.spheres {
                scene.spheres.push(Sphere {
                    center: anchor + s.center * CARD_POSITION_SCALE,
                    radius: s.radius * CARD_POSITION_SCALE,
                    color: s.color,
                });
            }
            for line in temp.lines {
                scene.lines.push(Line {
                    from: anchor + line.from * CARD_POSITION_SCALE,
                    to: anchor + line.to * CARD_POSITION_SCALE,
                    color: line.color,
                    width: line.width * CARD_POSITION_SCALE,
                    dashed: line.dashed,
                });
            }
        };
    draw_scaled(scene, CARD_ANCHOR_CITRIC, &|scene, anchor, scale| {
        push_citric_acid_hiding(scene, anchor, &[], COLOR_ACIDIC_H, scale)
    });
    draw_scaled(scene, CARD_ANCHOR_SODA, &|scene, anchor, scale| {
        push_sodium_bicarbonate(scene, anchor, scale)
    });
    draw_scaled(scene, CARD_ANCHOR_CO2, &|scene, anchor, scale| {
        push_co2(scene, anchor, scale)
    });
    for (anchor, text) in [
        (CARD_ANCHOR_CITRIC, CARD_LABEL_CITRIC),
        (CARD_ANCHOR_SODA, CARD_LABEL_SODA),
        (CARD_ANCHOR_CO2, CARD_LABEL_CO2),
    ] {
        scene.labels.push(Label {
            at: Vec3::new(anchor.x, anchor.y, anchor.z - CARD_LABEL_GAP),
            text,
            color: COLOR_LABEL_TEXT,
            size: CARD_LABEL_SIZE,
        });
    }
    scene.labels.push(Label {
        at: Vec3::new(CARD_ANCHOR_CITRIC.x, 0.0, CARD_CAPTION_Z),
        text: CARD_CAPTION_ACIDIC_H,
        color: COLOR_LABEL_TEXT,
        size: CARD_CAPTION_SIZE,
    });
}

/// Pinned text of the two always-on reaction-equation labels (below the
/// legend; the water carries no up arrow because it stays in the bottle).
const EQUATION_LINE_1: &str = "反应式：柠檬酸 + 3 小苏打 ->";
const EQUATION_LINE_2: &str = "柠檬酸钠 + 3 水 + 3 二氧化碳（气体）";
/// Anchor x of the equation labels (same column as the legend labels).
const EQUATION_X: f32 = -24.0;
/// Anchor z of the two equation labels.
const EQUATION_Z_1: f32 = 10.6;
const EQUATION_Z_2: f32 = 9.4;
/// Font size of the equation labels.
const EQUATION_SIZE: f32 = 8.0;

/// Draws the two always-on reaction-equation labels below the legend, in the
/// same label color as the legend rows.
pub(crate) fn push_equation(scene: &mut Scene3D) {
    for (text, z) in [
        (EQUATION_LINE_1, EQUATION_Z_1),
        (EQUATION_LINE_2, EQUATION_Z_2),
    ] {
        scene.labels.push(Label {
            at: Vec3::new(EQUATION_X, 0.0, z),
            text,
            color: COLOR_LABEL_TEXT,
            size: EQUATION_SIZE,
        });
    }
}

/// Draws the atom color legend on the left of the canvas.
#[cfg(test)]
pub(crate) fn push_legend(scene: &mut Scene3D) {
    push_legend_scaled(scene, 0.40, 13.0);
}

/// Draws the atom color legend with custom ball radius and label size.
pub(crate) fn push_legend_scaled(scene: &mut Scene3D, radius: f32, label_size: f32) {
    const ROWS: [(Rgba, &str, f32); 4] = [
        (COLOR_CARBON, "C 碳 (carbon)", 24.0),
        (COLOR_OXYGEN, "O 氧 (oxygen)", 21.8),
        (COLOR_HYDROGEN, "H 氢 (hydrogen)", 19.6),
        (COLOR_SODIUM, "Na 钠 (sodium)", 17.4),
    ];
    for (color, text, z) in ROWS {
        scene.spheres.push(Sphere {
            center: Vec3::new(-28.0, 0.0, z),
            radius,
            color,
        });
        scene.labels.push(Label {
            at: Vec3::new(-24.0, 0.0, z),
            text,
            color: COLOR_LABEL_TEXT,
            size: label_size,
        });
    }
}

/// Where the water molecule (the leaving O–H group plus the transferred H+)
/// ends up, relative to the baking-soda anchor.
const INSET_WATER_OFFSET: Local = (-1.25, -0.65);

/// Draws the baking-soda molecule while it turns into CO₂.
///
/// `q` runs from 0 (unchanged molecule) to 1 (carbon and both oxygens have
/// slid into the linear CO₂ shape): the carbon stays in place, the upper and
/// right oxygens slide towards the CO₂ positions, the sodium slides out as a
/// free Na+ ion, and the leftover O–H group plus the transferred acidic H+
/// slide away to form a water molecule (never fading out).
fn push_deforming_bicarbonate(scene: &mut Scene3D, anchor: Vec3, q: f32, scale: f32) {
    const C: Local = (0.0, 0.0);
    const O_TOP: Local = (0.0, 0.42);
    const O_LEFT: Local = (-0.42, -0.24);
    const H_LEFT: Local = (-0.75, 0.01);
    const O_RIGHT: Local = (0.42, -0.24);
    const NA: Local = (0.86, -0.20);
    const NA_ION: Local = (1.05, -0.55);
    const CO2_LEFT: Local = (-0.42, 0.0);
    const CO2_RIGHT: Local = (0.42, 0.0);
    // The transferred acidic H+ arrives at the hydroxyl oxygen.
    const H_INCOMING: Local = (-0.42, -0.24);
    let water_h_left = (
        INSET_WATER_OFFSET.0 - WATER_H_OFFSET.0 * scale,
        INSET_WATER_OFFSET.1 + WATER_H_OFFSET.1 * scale,
    );
    let water_h_right = (
        INSET_WATER_OFFSET.0 + WATER_H_OFFSET.0 * scale,
        INSET_WATER_OFFSET.1 + WATER_H_OFFSET.1 * scale,
    );

    let q = q.clamp(0.0, 1.0);
    let slide = |from: Local, to: Local| -> Local {
        (from.0 + (to.0 - from.0) * q, from.1 + (to.1 - from.1) * q)
    };
    let o_top = slide(O_TOP, CO2_LEFT);
    let o_right = slide(O_RIGHT, CO2_RIGHT);
    let na = slide(NA, NA_ION);
    let water_o = slide(O_LEFT, INSET_WATER_OFFSET);
    let water_h1 = slide(H_LEFT, water_h_left);
    let water_h2 = slide(H_INCOMING, water_h_right);

    push_atom(scene, anchor, C, RADIUS_C, COLOR_CARBON, scale);
    push_atom(scene, anchor, o_top, RADIUS_O, COLOR_OXYGEN, scale);
    push_atom(scene, anchor, o_right, RADIUS_O, COLOR_OXYGEN, scale);
    push_atom(scene, anchor, na, RADIUS_NA, COLOR_SODIUM, scale);
    // Leaving O–H group + incoming H+ -> water molecule, full size (never fades).
    push_atom(scene, anchor, water_o, RADIUS_O, COLOR_OXYGEN, scale);
    push_atom(scene, anchor, water_h1, RADIUS_H, COLOR_HYDROGEN, scale);
    push_atom(scene, anchor, water_h2, RADIUS_H, COLOR_HYDROGEN, scale);

    let width = BOND_WIDTH * scale;
    push_double_bond(scene, anchor, C, o_top, width);
    if q < 0.5 {
        push_bond(scene, anchor, C, o_right, width, false);
    } else {
        push_double_bond(scene, anchor, C, o_right, width);
    }
    // The old C–O bond fades while the new water O–H bonds form.
    if q < 1.0 {
        push_bond(scene, anchor, C, water_o, width * (1.0 - q), false);
    }
    push_bond(scene, anchor, water_o, water_h1, width, false);
    if q > 0.0 {
        push_bond(scene, anchor, water_o, water_h2, width * q, false);
    }
    // The dashed ionic bond is only there while the sodium still sits in the
    // molecule; as soon as it slides out (q > 0) it is a free Na+ ion.
    if q <= 0.0 {
        push_bond(scene, anchor, O_RIGHT, NA, width, true);
    }
}

/// Builds the molecular close-up inset scene.
///
/// The scene is a pure function of `time` and `acid_present`: without acid it
/// shows one baking-soda molecule, with acid it loops through the transfer of
/// an acidic hydrogen, the rearrangement into CO₂ and the rise of the CO₂.
pub(crate) fn build_inset_scene(time: f64, acid_present: bool) -> Scene3D {
    let mut scene = Scene3D::default();
    // Transparent anchors keep the inset framing stable across the phases.
    for x in [-3.2_f32, 3.2] {
        for z in [-1.5_f32, 1.5] {
            scene.spheres.push(Sphere {
                center: Vec3::new(x, 0.0, z),
                radius: 0.01,
                color: Rgba::with_alpha(0, 0, 0, 0),
            });
        }
    }
    if !acid_present {
        push_sodium_bicarbonate(&mut scene, Vec3::new(0.0, 0.0, 0.1), INSET_SCALE);
        return scene;
    }

    let acid_anchor = Vec3::new(-1.0, 0.0, 0.4);
    let soda_anchor = Vec3::new(1.6, 0.0, -0.5);
    // Where the free Na+ ion of the converted molecule sits (relative to the
    // baking-soda anchor); it stays in the close-up until the cycle restarts.
    const NA_ION: Local = (1.05, -0.55);
    let phase = time.rem_euclid(INSET_LOOP_SECS);
    let slot = ((phase / INSET_CYCLE_SECS).floor() as usize) % 3;
    let p = (phase % INSET_CYCLE_SECS) / INSET_CYCLE_SECS;
    // The acidic hydrogen of the current slot is the one being transferred.
    if p < 0.15 {
        push_citric_acid_hiding(&mut scene, acid_anchor, &[], COLOR_HYDROGEN, INSET_SCALE);
        push_sodium_bicarbonate(&mut scene, soda_anchor, INSET_SCALE);
    } else if p < 0.40 {
        let t = (p - 0.15) / 0.25;
        push_citric_acid_hiding(
            &mut scene,
            acid_anchor,
            &[slot],
            COLOR_HYDROGEN,
            INSET_SCALE,
        );
        push_sodium_bicarbonate(&mut scene, soda_anchor, INSET_SCALE);
        let from = acid_hydrogen_position(acid_anchor, slot);
        let to = world(soda_anchor, (-0.42, -0.24));
        scene.spheres.push(Sphere {
            center: from + (to - from) * t as f32,
            radius: RADIUS_H * INSET_SCALE,
            color: COLOR_HYDROGEN,
        });
    } else if p < 0.65 {
        let q = (p - 0.40) / 0.25;
        push_citric_acid_hiding(
            &mut scene,
            acid_anchor,
            &[slot],
            COLOR_HYDROGEN,
            INSET_SCALE,
        );
        push_deforming_bicarbonate(&mut scene, soda_anchor, q as f32, INSET_SCALE);
    } else if p < 0.90 {
        let s = (p - 0.65) / 0.25;
        push_citric_acid_hiding(
            &mut scene,
            acid_anchor,
            &[slot],
            COLOR_HYDROGEN,
            INSET_SCALE,
        );
        let scale = INSET_SCALE * (1.0 - s as f32).max(0.05);
        push_co2(
            &mut scene,
            soda_anchor + Vec3::new(0.0, 0.0, s as f32),
            scale,
        );
        // The CO₂ rises away but the Na+ ion and the water molecule stay
        // behind, full size (the water never disappears).
        push_atom(
            &mut scene,
            soda_anchor,
            NA_ION,
            RADIUS_NA,
            COLOR_SODIUM,
            INSET_SCALE,
        );
        push_water(
            &mut scene,
            world(soda_anchor, INSET_WATER_OFFSET),
            INSET_SCALE,
        );
    } else {
        push_citric_acid_hiding(
            &mut scene,
            acid_anchor,
            &[slot],
            COLOR_HYDROGEN,
            INSET_SCALE,
        );
        // The Na+ ion and the water molecule of the last conversion stay until
        // the next cycle restarts with a complete baking-soda molecule.
        push_atom(
            &mut scene,
            soda_anchor,
            NA_ION,
            RADIUS_NA,
            COLOR_SODIUM,
            INSET_SCALE,
        );
        push_water(
            &mut scene,
            world(soda_anchor, INSET_WATER_OFFSET),
            INSET_SCALE,
        );
    }
    scene
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Counts the spheres of one color in a scene.
    fn count_color(scene: &Scene3D, color: Rgba) -> usize {
        scene.spheres.iter().filter(|s| s.color == color).count()
    }

    /// Spheres of the inset scene without the transparent framing anchors.
    fn inset_atoms(scene: &Scene3D) -> Vec<&Sphere> {
        scene
            .spheres
            .iter()
            .filter(|s| s.color != Rgba::with_alpha(0, 0, 0, 0))
            .collect()
    }

    #[test]
    fn sodium_bicarbonate_has_six_atoms_and_six_bond_lines() {
        let mut scene = Scene3D::default();
        push_sodium_bicarbonate(&mut scene, Vec3::ZERO, 1.0);
        assert_eq!(scene.spheres.len(), 6);
        assert_eq!(count_color(&scene, COLOR_CARBON), 1);
        assert_eq!(count_color(&scene, COLOR_OXYGEN), 3);
        assert_eq!(count_color(&scene, COLOR_HYDROGEN), 1);
        assert_eq!(count_color(&scene, COLOR_SODIUM), 1);
        assert_eq!(scene.lines.len(), 6);
        assert!(scene.lines.iter().all(|l| l.color == COLOR_BOND));
        assert_eq!(
            scene.lines.iter().filter(|l| l.dashed).count(),
            1,
            "只有 Na–O 离子键是虚线"
        );
        let carbon = scene
            .spheres
            .iter()
            .find(|s| s.color == COLOR_CARBON)
            .expect("carbon atom");
        assert_eq!(carbon.center, Vec3::ZERO);
    }

    #[test]
    fn co2_is_linear_three_atoms_with_two_double_bonds() {
        let mut scene = Scene3D::default();
        push_co2(&mut scene, Vec3::ZERO, 1.0);
        assert_eq!(scene.spheres.len(), 3);
        assert_eq!(count_color(&scene, COLOR_CARBON), 1);
        assert_eq!(count_color(&scene, COLOR_OXYGEN), 2);
        assert_eq!(scene.lines.len(), 4, "两个双键共 4 条线");
        assert!(scene.lines.iter().all(|l| l.color == COLOR_BOND));
        let z = scene.spheres[0].center.z;
        let y = scene.spheres[0].center.y;
        for sphere in &scene.spheres {
            assert_eq!(sphere.center.z, z, "CO₂ 是直线形");
            assert_eq!(sphere.center.y, y, "CO₂ 画在同一平面内");
        }
    }

    #[test]
    fn citric_acid_has_21_atoms_and_loses_acidic_hydrogens() {
        let mut scene = Scene3D::default();
        push_citric_acid(&mut scene, Vec3::ZERO, 3, 1.0);
        assert_eq!(scene.spheres.len(), 21);
        assert_eq!(count_color(&scene, COLOR_CARBON), 6);
        assert_eq!(count_color(&scene, COLOR_OXYGEN), 7);
        assert_eq!(count_color(&scene, COLOR_HYDROGEN), 8);
        assert_eq!(scene.lines.len(), 23, "20 条键 + 3 条双键多出的线");

        for (protons, atoms, lines) in [(2u8, 20usize, 22usize), (1, 19, 21), (0, 18, 20)] {
            let mut scene = Scene3D::default();
            push_citric_acid(&mut scene, Vec3::ZERO, protons, 1.0);
            assert_eq!(scene.spheres.len(), atoms, "{} 个酸性 H 时", protons);
            assert_eq!(
                count_color(&scene, COLOR_HYDROGEN),
                5 + protons as usize,
                "白色氢随酸性氢减少"
            );
            assert_eq!(scene.lines.len(), lines);
        }
    }

    #[test]
    fn legend_has_four_colored_atoms_and_labels() {
        let mut scene = Scene3D::default();
        push_legend(&mut scene);
        let legend: Vec<&Sphere> = scene
            .spheres
            .iter()
            .filter(|s| (s.radius - 0.40).abs() < 1e-6)
            .collect();
        assert_eq!(legend.len(), 4);
        let mut colors: Vec<Rgba> = legend.iter().map(|s| s.color).collect();
        colors.sort_by(|a, b| a.r.cmp(&b.r).then(a.g.cmp(&b.g)).then(a.b.cmp(&b.b)));
        let mut expected = vec![COLOR_CARBON, COLOR_OXYGEN, COLOR_HYDROGEN, COLOR_SODIUM];
        expected.sort_by(|a, b| a.r.cmp(&b.r).then(a.g.cmp(&b.g)).then(a.b.cmp(&b.b)));
        assert_eq!(colors, expected);
        assert_eq!(scene.labels.len(), 4);
        for text in ["C 碳", "O 氧", "H 氢", "Na 钠"] {
            assert!(
                scene.labels.iter().any(|l| l.text.contains(text)),
                "图例缺少 {}",
                text
            );
        }
        // 球与文字分开：球心 x = -28.0，标签锚点 x = -24.0，间距 4.0。
        for label in &scene.labels {
            let sphere = legend
                .iter()
                .find(|s| (s.center.z - label.at.z).abs() < 1e-6)
                .expect("同一行的图例球");
            assert!(
                (sphere.center.x + 28.0).abs() < 1e-6,
                "图例球心 x = -28.0：{}",
                sphere.center.x
            );
            assert!(
                (label.at.x + 24.0).abs() < 1e-6,
                "标签锚点 x = -24.0：{}",
                label.at.x
            );
            assert!(
                (label.at.x - sphere.center.x - 4.0).abs() < 1e-6,
                "标签与图例球的间距是 4.0：{}",
                label.at.x - sphere.center.x
            );
        }
    }

    #[test]
    fn molecule_cards_have_pinned_atoms_and_colors() {
        let mut scene = Scene3D::default();
        push_molecule_cards(&mut scene);
        let cards: Vec<&Sphere> = scene
            .spheres
            .iter()
            .filter(|s| s.center.x >= 12.0)
            .collect();
        assert_eq!(cards.len(), 30, "柠檬酸 21 + 小苏打 6 + CO₂ 3");
        let gold: Vec<&Sphere> = cards
            .iter()
            .copied()
            .filter(|s| s.color == Rgba::rgb(251, 191, 36))
            .collect();
        assert_eq!(gold.len(), 3, "卡区恰好 3 个金色的酸性 H");
        for sphere in &gold {
            assert!(
                (sphere.radius - CARD_SCALE * RADIUS_H).abs() < 1e-6,
                "金色球半径 = CARD_SCALE × 氢半径：{}",
                sphere.radius
            );
        }
        for sphere in &cards {
            assert!(
                sphere.center.x.is_finite()
                    && sphere.center.y.is_finite()
                    && sphere.center.z.is_finite(),
                "卡片原子坐标有限"
            );
            // corridor：x  in  [12.0, 26.0] 且 z  in  [0.5, 24.4]。
            assert!(
                (12.0..=26.0).contains(&sphere.center.x),
                "卡片原子 x 跑出走廊：{}",
                sphere.center.x
            );
            assert!(
                (0.5..=24.4).contains(&sphere.center.z),
                "卡片原子 z 跑出走廊：{}",
                sphere.center.z
            );
        }
    }

    #[test]
    fn molecule_card_labels_present() {
        let mut scene = Scene3D::default();
        push_molecule_cards(&mut scene);
        let labels: Vec<&Label> = scene.labels.iter().filter(|l| l.at.x >= 12.0).collect();
        assert_eq!(labels.len(), 4, "三个化学式名称标签 + 一条金色说明");
        for text in ["柠檬酸 C₆H₈O₇", "小苏打 NaHCO₃", "二氧化碳 CO₂"] {
            let label = labels
                .iter()
                .find(|l| l.text == text)
                .expect("卡区名称标签逐字一致");
            assert!(
                (label.size - CARD_LABEL_SIZE).abs() < 1e-6,
                "{} 的字号 {}",
                text,
                label.size
            );
            assert_eq!(label.color, COLOR_LABEL_TEXT, "{} 与图例标签同色", text);
        }
        let caption = labels
            .iter()
            .find(|l| l.text == "金色 = 3 个酸性 H+")
            .expect("柠檬酸卡下方有金色说明");
        assert!(
            (caption.size - CARD_CAPTION_SIZE).abs() < 1e-6,
            "说明字号 {}",
            caption.size
        );
        // 标签锚点也要落在卡片走廊里。
        for label in &labels {
            assert!(
                (12.0..=26.0).contains(&label.at.x),
                "标签 x 跑出走廊：{}",
                label.at.x
            );
            assert!(
                (0.5..=24.4).contains(&label.at.z),
                "标签 z 跑出走廊：{}",
                label.at.z
            );
        }
    }

    #[test]
    fn push_water_draws_o_two_h_and_pinned_angle() {
        let mut scene = Scene3D::default();
        let anchor = Vec3::new(2.0, 0.0, 3.0);
        let scale = 1.35;
        push_water(&mut scene, anchor, scale);
        assert_eq!(scene.spheres.len(), 3, "1 个 O + 2 个 H");
        assert_eq!(count_color(&scene, COLOR_OXYGEN), 1, "蓝 O");
        assert_eq!(count_color(&scene, COLOR_HYDROGEN), 2, "白 H");
        assert_eq!(scene.lines.len(), 2, "两条 O–H 键，没有 H–H 键");
        assert!(
            scene
                .lines
                .iter()
                .all(|l| l.color == COLOR_BOND && !l.dashed)
        );
        let oxygen = scene
            .spheres
            .iter()
            .find(|s| s.color == COLOR_OXYGEN)
            .expect("水分子有 1 个蓝 O");
        assert_eq!(oxygen.center, anchor, "O 画在锚点上");
        assert!((oxygen.radius - RADIUS_O * scale).abs() < 1e-6);
        let hydrogens: Vec<&Sphere> = scene
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_HYDROGEN)
            .collect();
        for h in &hydrogens {
            assert!(
                ((h.center - anchor).length() - 0.16 * scale).abs() < 1e-6,
                "O–H 键长 0.16·scale：{}",
                (h.center - anchor).length()
            );
            assert!((h.center.y - anchor.y).abs() < 1e-6, "水分子画在同一平面内");
            assert!(
                (h.radius - RADIUS_H * scale).abs() < 1e-6,
                "白 H 半径：{}",
                h.radius
            );
        }
        // 两个 O–H 键向量的点积给出 H–O–H 夹角。
        let v0 = hydrogens[0].center - anchor;
        let v1 = hydrogens[1].center - anchor;
        let cos = v0.dot(v1) / (v0.length() * v1.length());
        let angle = cos.acos().to_degrees();
        assert!((angle - 104.5).abs() < 1e-3, "H–O–H 角是 104.5°：{}", angle);
    }

    #[test]
    fn equation_labels_are_pinned() {
        let mut scene = Scene3D::default();
        push_equation(&mut scene);
        assert_eq!(scene.labels.len(), 2, "恰两行反应式标签");
        let first = scene
            .labels
            .iter()
            .find(|l| l.text == "反应式：柠檬酸 + 3 小苏打 ->")
            .expect("第一行反应式");
        let second = scene
            .labels
            .iter()
            .find(|l| l.text == "柠檬酸钠 + 3 水 + 3 二氧化碳（气体）")
            .expect("第二行反应式");
        for (label, z) in [(first, 10.6_f32), (second, 9.4)] {
            assert!(
                (label.at.x + 24.0).abs() < 1e-6,
                "反应式标签 x = −24.0：{}",
                label.at.x
            );
            assert!((label.at.z - z).abs() < 1e-6, "z = {z}：{}", label.at.z);
            assert!((label.size - 8.0).abs() < 1e-6, "字号 8.0：{}", label.size);
            assert_eq!(label.color, COLOR_LABEL_TEXT, "与图例标签同色");
        }
        // 水留在瓶里：气体箭头只标在二氧化碳后面。
        assert!(second.text.ends_with("二氧化碳（气体）"));
        assert!(!second.text.contains("水（气体）"));
    }

    #[test]
    fn inset_soda_preview_shows_six_atom_bicarbonate() {
        let scene = build_inset_scene(0.0, false);
        let anchors = scene.spheres.iter().filter(|s| s.color.a == 0).count();
        assert_eq!(anchors, 4, "四个透明锚点球固定取景");
        assert_eq!(inset_atoms(&scene).len(), 6);
        assert_eq!(count_color(&scene, COLOR_CARBON), 1);
    }

    /// The white hydrogen that travels from an acidic slot to the baking soda.
    fn flying_hydrogen(scene: &Scene3D, from: Vec3, to: Vec3) -> Option<Vec3> {
        let axis = to - from;
        let length = axis.length();
        scene
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_HYDROGEN)
            .map(|s| s.center - from)
            .find(|d| {
                let t = d.dot(axis) / (length * length);
                t > 0.05 && t < 0.95 && (*d - axis * t).length() < 0.02
            })
    }

    #[test]
    fn inset_cycle_moves_hydrogen_reforms_co2_and_rises() {
        let acid_anchor = Vec3::new(-1.0, 0.0, 0.4);
        let soda_anchor = Vec3::new(1.6, 0.0, -0.5);
        let target = world(soda_anchor, (-0.42, -0.24));

        // p < 0.15：柠檬酸 21 个原子 + 小苏打 6 个原子。
        let scene = build_inset_scene(0.12, true);
        assert_eq!(inset_atoms(&scene).len(), 27);
        assert_eq!(count_color(&scene, COLOR_CARBON), 7);

        // 转移中：酸少 1 个氢，多 1 个飞行的白氢。
        let scene = build_inset_scene(0.6, true);
        assert_eq!(inset_atoms(&scene).len(), 27);
        let start = acid_hydrogen_position(acid_anchor, 0);
        assert!(
            flying_hydrogen(&scene, start, target).is_some(),
            "白氢在酸性 H 槽位与小苏打之间移动"
        );
        assert!(
            !scene
                .spheres
                .iter()
                .filter(|s| s.color == COLOR_HYDROGEN)
                .any(|s| (s.center - start).length() < 0.02),
            "飞行的 H+ 已经离开酸性 H 槽位"
        );

        // 变形中：钠滑向自由 Na+；剩下的 O–H 与转移来的 H+ 变成水分子，
        // 没有任何原子淡出缩小。
        let scene = build_inset_scene(1.0, true);
        assert_eq!(
            inset_atoms(&scene).len(),
            27,
            "酸 20 + 变形中 7 个原子（含新水分子）"
        );
        let sodium: Vec<&Sphere> = scene
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_SODIUM)
            .collect();
        assert_eq!(sodium.len(), 1);
        assert!(
            (sodium[0].radius - RADIUS_NA * INSET_SCALE).abs() < 1e-6,
            "钠离子保持满半径，不再缩小：{}",
            sodium[0].radius
        );
        let q = ((1.0_f64 / 2.4) - 0.40) / 0.25;
        let expected_na = world(
            soda_anchor,
            (
                0.86 + (1.05 - 0.86) * q as f32,
                -0.20 + (-0.55 - -0.20) * q as f32,
            ),
        );
        assert!(
            (sodium[0].center - expected_na).length() < 1e-3,
            "钠滑向自由 Na+ 的位置：{:?}",
            sodium[0].center
        );
        assert!(
            !scene.lines.iter().any(|l| l.dashed),
            "钠滑出后它与 O_right 的离子键不再画"
        );
        assert!(
            scene
                .spheres
                .iter()
                .filter(|s| s.color.a != 0)
                .all(|s| s.radius >= RADIUS_H * INSET_SCALE - 1e-6),
            "no atom fades out (water molecule keeps full size)"
        );

        // 升起：柠檬酸 + CO₂ + 留在小窗里的 Na+ 离子 + 水分子。
        let scene = build_inset_scene(1.8, true);
        assert_eq!(
            inset_atoms(&scene).len(),
            27,
            "酸 20 + CO₂ 3 + Na+ 1 + H₂O 3"
        );
        let water_anchor = world(soda_anchor, INSET_WATER_OFFSET);
        let water_atoms = |scene: &Scene3D| {
            scene
                .spheres
                .iter()
                .filter(|s| {
                    s.color.a != 0
                        && (s.color == COLOR_OXYGEN || s.color == COLOR_HYDROGEN)
                        && (s.center - water_anchor).length() < 0.6
                })
                .count()
        };
        assert_eq!(
            water_atoms(&scene),
            3,
            "water molecule (O + 2 H) stays in the inset"
        );
        let sodium: Vec<&Sphere> = scene
            .spheres
            .iter()
            .filter(|s| s.color == COLOR_SODIUM)
            .collect();
        assert_eq!(sodium.len(), 1);
        assert!(
            (sodium[0].center - world(soda_anchor, (1.05, -0.55))).length() < 1e-4,
            "Na+ 留在特写小窗里：{:?}",
            sodium[0].center
        );
        assert!(
            (sodium[0].radius - RADIUS_NA * INSET_SCALE).abs() < 1e-6,
            "Na+ 满半径、不淡出"
        );
        assert!(
            scene
                .spheres
                .iter()
                .filter(|s| s.color == COLOR_OXYGEN)
                .any(|s| s.center.z > soda_anchor.z),
            "CO₂ 已经升到小苏打分子之上"
        );

        // 循环末尾：柠檬酸 + 留下的 Na+ + 水分子（水分子不消失）。
        let scene = build_inset_scene(2.3, true);
        assert_eq!(inset_atoms(&scene).len(), 24, "酸 20 + Na+ 1 + H₂O 3");
        assert_eq!(
            water_atoms(&scene),
            3,
            "water molecule persists until the cycle restarts"
        );

        // 下一个周期：又是完整的两个分子。
        let scene = build_inset_scene(2.4 + 0.12, true);
        assert_eq!(inset_atoms(&scene).len(), 27);

        // 三个酸性 H 依次轮换：每个周期转移的是不同的那个 H。
        for (slot, cycle_start) in [(0usize, 0.0_f64), (1, 2.4), (2, 4.8)] {
            let scene = build_inset_scene(cycle_start + 0.6, true);
            let slot_pos = acid_hydrogen_position(acid_anchor, slot);
            assert!(
                !scene
                    .spheres
                    .iter()
                    .filter(|s| s.color == COLOR_HYDROGEN)
                    .any(|s| (s.center - slot_pos).length() < 0.02),
                "槽位 {} 的酸性 H 已经离开",
                slot
            );
            assert!(
                flying_hydrogen(&scene, slot_pos, target).is_some(),
                "槽位 {} 的 H+ 正在飞向小苏打",
                slot
            );
        }
    }

    #[test]
    fn inset_bounds_are_stable_across_phases() {
        let times = [0.0, 0.36, 0.96, 1.56, 2.16, 2.5, 3.6, 5.2];
        for &t in &times {
            let scene = build_inset_scene(t, true);
            let (min_x, max_x, min_z, max_z) = bounds(&scene);
            assert!((min_x + 3.21).abs() < 1e-4, "t={} 的 x 下界", t);
            assert!((max_x - 3.21).abs() < 1e-4, "t={} 的 x 上界", t);
            assert!((min_z + 1.51).abs() < 1e-4, "t={} 的 z 下界", t);
            assert!((max_z - 1.51).abs() < 1e-4, "t={} 的 z 上界", t);
        }
        let scene = build_inset_scene(0.0, false);
        let (min_x, max_x, min_z, max_z) = bounds(&scene);
        assert!((min_x + 3.21).abs() < 1e-4);
        assert!((max_x - 3.21).abs() < 1e-4);
        assert!((min_z + 1.51).abs() < 1e-4);
        assert!((max_z - 1.51).abs() < 1e-4);
    }

    /// Bounding box `(min x, max x, min z, max z)` of the spheres in a scene.
    fn bounds(scene: &Scene3D) -> (f32, f32, f32, f32) {
        let mut min_x = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        let mut min_z = f32::INFINITY;
        let mut max_z = f32::NEG_INFINITY;
        for sphere in &scene.spheres {
            min_x = min_x.min(sphere.center.x - sphere.radius);
            max_x = max_x.max(sphere.center.x + sphere.radius);
            min_z = min_z.min(sphere.center.z - sphere.radius);
            max_z = max_z.max(sphere.center.z + sphere.radius);
        }
        (min_x, max_x, min_z, max_z)
    }
}
