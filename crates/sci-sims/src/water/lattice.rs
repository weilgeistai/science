//! Hexagonal ice Ih lattice and container geometry.
//!
//! Ice Ih has a hexagonal unit cell (a = 4.52 Å, c = 7.36 Å) with four oxygen
//! positions forming a wurtzite (tetrahedrally coordinated) network:
//! fractional coordinates (0,0,0), (2/3,1/3,1/2), (0,0,3/8), (2/3,1/3,7/8)
//! using hexagonal basis vectors at 120°.

use sci_core::Vec3;

use super::thermo::NUM_MOLECULES;

/// Inner radius of the beaker, Å.
pub const BEAKER_RADIUS: f32 = 27.0;
/// Height of the beaker (bottom to lid), Å.
pub const BEAKER_HEIGHT: f32 = 72.0;
/// Maximum horizontal distance of a molecule center from the axis, Å.
pub const MOLECULE_RADIUS_LIMIT: f32 = 25.5;
/// Maximum horizontal distance of a lattice site from the axis, Å.
pub const LATTICE_MAX_RADIUS: f32 = 24.5;
/// Minimum z of a molecule center, Å.
pub const BASE_Z: f32 = 0.8;
/// Maximum z of a molecule center (just below the lid), Å.
pub const LID_Z: f32 = 71.0;
/// Hexagonal lattice parameter a, Å.
pub const ICE_A: f32 = 4.52;
/// Hexagonal lattice parameter c, Å.
pub const ICE_C: f32 = 7.36;
/// Covalent O–H bond length, Å.
pub const O_H_LENGTH: f32 = 0.9584;
/// H–O–H bond angle, degrees.
pub const HOH_ANGLE_DEG: f32 = 104.5;

/// Fractional basis positions of the four oxygen atoms in the ice Ih cell.
const BASIS: [(f32, f32, f32); 4] = [
    (0.0, 0.0, 0.0),
    (2.0 / 3.0, 1.0 / 3.0, 0.5),
    (0.0, 0.0, 3.0 / 8.0),
    (2.0 / 3.0, 1.0 / 3.0, 7.0 / 8.0),
];

/// One oxygen lattice site with its four tetrahedral bond directions.
#[derive(Debug, Clone)]
pub struct LatticeSite {
    /// Equilibrium position in world space.
    pub position: Vec3,
    /// Four unit vectors pointing to the tetrahedrally coordinated neighbours.
    pub directions: [Vec3; 4],
}

/// Converts hexagonal fractional coordinates (120° basis) to Cartesian space.
fn frac_to_cart(fx: f32, fy: f32, fz: f32) -> Vec3 {
    let x = ICE_A * (fx - 0.5 * fy);
    let y = ICE_A * (0.5 * 3.0_f32.sqrt() * fy);
    let z = ICE_C * fz;
    Vec3::new(x, y, z)
}

/// Number of lattice sites generated in the ice Ih structure (≈200).
pub fn ice_lattice_sites() -> Vec<LatticeSite> {
    let mut candidates: Vec<Vec3> = Vec::new();
    for i in -8..=8 {
        for j in -8..=8 {
            for k in -1..=10 {
                for (bx, by, bz) in BASIS {
                    let pos = frac_to_cart(i as f32 + bx, j as f32 + by, k as f32 + bz);
                    candidates.push(pos);
                }
            }
        }
    }

    let mut inside: Vec<Vec3> = candidates
        .iter()
        .copied()
        .filter(|p| {
            let r = (p.x * p.x + p.y * p.y).sqrt();
            r <= LATTICE_MAX_RADIUS && p.z >= -1e-3 && p.z <= 42.0
        })
        .collect();
    inside.sort_by(|a, b| {
        a.z.total_cmp(&b.z)
            .then(a.x.total_cmp(&b.x))
            .then(a.y.total_cmp(&b.y))
    });
    inside.truncate(NUM_MOLECULES);

    let z_shift = inside.iter().map(|p| p.z).fold(f32::INFINITY, f32::min);
    let z_shift = if z_shift.is_finite() {
        BASE_Z - z_shift
    } else {
        BASE_Z
    };

    inside
        .into_iter()
        .map(|p| {
            let directions = tetrahedral_directions(p, &candidates);
            let position = Vec3::new(p.x, p.y, p.z + z_shift);
            LatticeSite {
                position,
                directions,
            }
        })
        .collect()
}

/// Finds the four nearest neighbour directions (~2.77 Å) around a site.
fn tetrahedral_directions(position: Vec3, candidates: &[Vec3]) -> [Vec3; 4] {
    let mut neighbours: Vec<(f32, Vec3)> = candidates
        .iter()
        .filter_map(|candidate| {
            let delta = *candidate - position;
            let dist = delta.length();
            if dist > 2.4 && dist < 3.1 {
                Some((dist, delta))
            } else {
                None
            }
        })
        .collect();
    neighbours.sort_by(|a, b| a.0.total_cmp(&b.0));

    // Ideal tetrahedral fallback directions in case a site is under-coordinated.
    let fallback = [
        Vec3::new(1.0, 1.0, 1.0).normalized_or(Vec3::new(0.0, 0.0, 1.0)),
        Vec3::new(1.0, -1.0, -1.0).normalized_or(Vec3::new(0.0, 0.0, 1.0)),
        Vec3::new(-1.0, 1.0, -1.0).normalized_or(Vec3::new(0.0, 0.0, 1.0)),
        Vec3::new(-1.0, -1.0, 1.0).normalized_or(Vec3::new(0.0, 0.0, 1.0)),
    ];
    let mut directions = [Vec3::ZERO; 4];
    for (index, slot) in directions.iter_mut().enumerate() {
        *slot = neighbours
            .get(index)
            .map(|(_, delta)| delta.normalized_or(fallback[index]))
            .unwrap_or(fallback[index]);
    }
    directions
}

/// Pairs of lattice sites whose oxygens are hydrogen-bond neighbours (2.4–3.1 Å).
pub fn neighbor_pairs() -> Vec<(usize, usize)> {
    let sites = ice_lattice_sites();
    let mut pairs = Vec::new();
    for i in 0..sites.len() {
        for j in (i + 1)..sites.len() {
            let dist = (sites[j].position - sites[i].position).length();
            if (2.4..3.1).contains(&dist) {
                pairs.push((i, j));
            }
        }
    }
    pairs
}

/// Builds the two unit H directions at 104.5° around the bisector of two
/// chosen tetrahedral neighbour directions.
pub fn site_orientation(site: &LatticeSite, choose: [usize; 2]) -> [Vec3; 2] {
    let mut first = choose[0] % site.directions.len();
    let mut second = choose[1] % site.directions.len();
    if first == second {
        second = (first + 1) % site.directions.len();
    }
    if second < first {
        std::mem::swap(&mut first, &mut second);
    }
    let a = site.directions[first];
    let b = site.directions[second];
    let bisector = (a + b).normalized_or(Vec3::new(0.0, 0.0, 1.0));
    let perpendicular = (a - b).normalized_or(Vec3::new(1.0, 0.0, 0.0));
    let half = (HOH_ANGLE_DEG * 0.5).to_radians();
    let h1 = (bisector * half.cos() + perpendicular * half.sin())
        .normalized_or(Vec3::new(0.0, 0.0, 1.0));
    let h2 = (bisector * half.cos() - perpendicular * half.sin())
        .normalized_or(Vec3::new(0.0, 0.0, 1.0));
    [h1, h2]
}

/// Radius of the minimal ice-crystal cluster shown in the demonstration inset, Å.
const CRYSTAL_CLUSTER_RADIUS: f32 = 5.7;

/// A finite fragment of the ice Ih lattice around one central molecule: the
/// minimal crystal structure used for the side-window demonstration.
///
/// Returns the cluster sites (index 0 is the central molecule at the origin) and
/// the hydrogen-bond pairs between them.
pub fn crystal_cluster() -> (Vec<LatticeSite>, Vec<(usize, usize)>) {
    let mut candidates = Vec::new();
    for i in -4..=4 {
        for j in -4..=4 {
            for k in -2..=4 {
                for (bx, by, bz) in BASIS {
                    candidates.push(frac_to_cart(i as f32 + bx, j as f32 + by, k as f32 + bz));
                }
            }
        }
    }
    let Some(center) = candidates
        .iter()
        .copied()
        .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))
    else {
        return (Vec::new(), Vec::new());
    };
    let mut sites: Vec<LatticeSite> = candidates
        .iter()
        .filter_map(|&position| {
            let relative = position - center;
            if relative.length() <= CRYSTAL_CLUSTER_RADIUS {
                Some(LatticeSite {
                    position: relative,
                    directions: tetrahedral_directions(position, &candidates),
                })
            } else {
                None
            }
        })
        .collect();
    sites.sort_by(|a, b| {
        a.position
            .length_squared()
            .total_cmp(&b.position.length_squared())
            .then(a.position.z.total_cmp(&b.position.z))
            .then(a.position.x.total_cmp(&b.position.x))
            .then(a.position.y.total_cmp(&b.position.y))
    });
    let mut pairs = Vec::new();
    for i in 0..sites.len() {
        for j in (i + 1)..sites.len() {
            let distance = (sites[j].position - sites[i].position).length();
            if (2.4..3.1).contains(&distance) {
                pairs.push((i, j));
            }
        }
    }
    (sites, pairs)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: f32, b: f32, eps: f32) -> bool {
        (a - b).abs() <= eps
    }

    #[test]
    fn lattice_is_complete_and_inside_beaker() {
        let sites = ice_lattice_sites();
        assert_eq!(sites.len(), NUM_MOLECULES);
        let mut prev_z = f32::NEG_INFINITY;
        for site in &sites {
            let p = site.position;
            let r = (p.x * p.x + p.y * p.y).sqrt();
            assert!(r <= LATTICE_MAX_RADIUS + 1e-3, "radius {r}");
            assert!(p.z >= BASE_Z - 1e-3 && p.z <= BASE_Z + 40.0);
            assert!(p.z >= prev_z - 1e-4);
            prev_z = p.z;
        }
        assert!(approx(
            sites
                .iter()
                .map(|s| s.position.z)
                .fold(f32::INFINITY, f32::min),
            BASE_Z,
            1e-3
        ));
        // Volume check: ice column ≈ 32 Å tall (density 0.917 g/cm³).
        let max_z = sites
            .iter()
            .map(|s| s.position.z)
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(max_z > 22.0 && max_z < 40.0, "ice column height {max_z}");
        for i in 0..sites.len() {
            for j in (i + 1)..sites.len() {
                let d = (sites[j].position - sites[i].position).length();
                assert!(d > 2.0, "sites {i} and {j} too close: {d}");
            }
        }
    }

    #[test]
    fn directions_are_tetrahedral() {
        let sites = ice_lattice_sites();
        for site in &sites {
            for d in site.directions {
                assert!(approx(d.length(), 1.0, 1e-4));
                assert!(d.is_finite());
            }
            for i in 0..4 {
                for j in (i + 1)..4 {
                    let cos = site.directions[i].dot(site.directions[j]).clamp(-1.0, 1.0);
                    let deg = cos.acos().to_degrees();
                    // 109.47° ideal tetrahedral angle (lattice is nearly ideal).
                    assert!((deg - 109.47).abs() < 1.5, "angle {deg}");
                }
            }
        }
        let pairs = neighbor_pairs();
        assert!(pairs.len() >= 2000, "pairs {}", pairs.len());
        for (i, j) in pairs {
            assert!(i < j && j < sites.len());
            let d = (sites[j].position - sites[i].position).length();
            assert!(d > 2.6 && d < 2.9, "O-O neighbour distance {d}");
        }
    }

    #[test]
    fn site_orientation_has_water_bond_angle() {
        let sites = ice_lattice_sites();
        let dirs = site_orientation(&sites[0], [0, 1]);
        assert!(approx(dirs[0].length(), 1.0, 1e-4));
        assert!(approx(dirs[1].length(), 1.0, 1e-4));
        let cos = dirs[0].dot(dirs[1]).clamp(-1.0, 1.0);
        let deg = cos.acos().to_degrees();
        assert!((deg - HOH_ANGLE_DEG).abs() < 0.5, "H-O-H angle {deg}");
        // Duplicate choices must still give a valid oriented molecule.
        let dirs = site_orientation(&sites[0], [2, 2]);
        let cos = dirs[0].dot(dirs[1]).clamp(-1.0, 1.0);
        let deg = cos.acos().to_degrees();
        assert!((deg - HOH_ANGLE_DEG).abs() < 0.5, "H-O-H angle {deg}");
    }

    fn graph_girth(node_count: usize, pairs: &[(usize, usize)]) -> Option<usize> {
        let mut adjacency = vec![Vec::new(); node_count];
        for &(a, b) in pairs {
            adjacency[a].push(b);
            adjacency[b].push(a);
        }
        let mut best: Option<usize> = None;
        for &(start, goal) in pairs {
            let mut distance = vec![usize::MAX; node_count];
            let mut queue = std::collections::VecDeque::new();
            distance[start] = 0;
            queue.push_back(start);
            while let Some(node) = queue.pop_front() {
                if best.is_some_and(|current| distance[node] + 2 >= current) {
                    continue;
                }
                for &next in &adjacency[node] {
                    if (node == start && next == goal) || (node == goal && next == start) {
                        continue;
                    }
                    if distance[next] == usize::MAX {
                        distance[next] = distance[node] + 1;
                        if next == goal {
                            let cycle = distance[next] + 1;
                            best = Some(best.map_or(cycle, |current| current.min(cycle)));
                        } else {
                            queue.push_back(next);
                        }
                    }
                }
            }
        }
        best
    }

    #[test]
    fn crystal_cluster_is_a_hexagonal_ice_fragment() {
        let (sites, pairs) = crystal_cluster();
        assert!(
            (15..=45).contains(&sites.len()),
            "unexpected cluster size: {}",
            sites.len()
        );
        assert_eq!(sites[0].position, Vec3::ZERO, "centre molecule at origin");
        let first_shell = sites
            .iter()
            .filter(|site| (site.position.length() - 2.77).abs() < 0.1)
            .count();
        assert_eq!(
            first_shell, 4,
            "central molecule has four tetrahedral neighbours"
        );
        for site in &sites {
            for direction in site.directions {
                assert!((direction.length() - 1.0).abs() < 1e-4);
            }
        }
        for &(a, b) in &pairs {
            let distance = (sites[b].position - sites[a].position).length();
            assert!((2.6..2.9).contains(&distance), "bond length {distance}");
        }
        // The signature structural motif of ice Ih: six-membered rings (girth 6).
        assert_eq!(
            graph_girth(sites.len(), &pairs),
            Some(6),
            "ice Ih has six-membered rings and no smaller cycles"
        );
    }
}
