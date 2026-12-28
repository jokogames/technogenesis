//! Where each atom of a strand is: the line folds on itself in a shape its own atoms give, one
//! bond after another, and fits inside the body. That place is real: a ray only harms the atoms
//! it crosses.

use crate::dna::{Atom, Site};
use glam::Vec2;

/// Rounds of settling after the first fold.
const ROUNDS: usize = 120;
/// How close two atoms that are not neighbors on the strand may come, for bonds of length 1.
const SPACE: f32 = 1.35;

/// How much the line bends at an atom, in radians: each kind has its own angle.
fn bend(site: Site) -> f32 {
    match site {
        Some(Atom::A) | None => 0.15,
        Some(Atom::C) => 0.9,
        Some(Atom::G) => -0.9,
        Some(Atom::T) => -1.7,
    }
}

/// Pushes apart the atoms closer than `space` that are not neighbors on the strand; `share` of the
/// way.
fn part(points: &mut [Vec2], space: f32, share: f32) {
    for i in 0..points.len() {
        for j in i + 2..points.len() {
            let delta = points[j] - points[i];
            let squared = delta.length_squared();
            if squared < space * space {
                let distance = squared.sqrt().max(1e-3);
                let push = delta * ((space - distance) * share * 0.5 / distance);
                points[i] -= push;
                points[j] += push;
            }
        }
    }
}

/// The folded line, one point per atom, centered on zero and within a circle of radius 1.
pub fn fold(sites: &[Site]) -> Vec<Vec2> {
    let mut heading = 0.0f32;
    let mut at = Vec2::ZERO;
    let mut points: Vec<Vec2> = sites
        .iter()
        .enumerate()
        .map(|(i, &site)| {
            heading += bend(site);
            at += Vec2::from_angle(heading);
            // A hair apart, so that two atoms never sit exactly on each other.
            at + Vec2::from_angle(i as f32 * 2.4) * 0.05
        })
        .collect();
    let n = points.len();
    // The circle all the atoms fit in with the space they need.
    let room = SPACE * 0.7 * (n as f32).sqrt();
    for _ in 0..ROUNDS {
        for i in 1..n {
            let delta = points[i] - points[i - 1];
            let distance = delta.length().max(1e-3);
            let pull = delta * ((distance - 1.0) * 0.5 / distance);
            points[i - 1] += pull;
            points[i] -= pull;
        }
        part(&mut points, SPACE, 0.8);
        let center = points.iter().sum::<Vec2>() / n.max(1) as f32;
        for p in &mut points {
            *p -= center;
            let distance = p.length();
            if distance > room {
                *p *= 1.0 - 0.3 * (distance - room) / distance;
            }
        }
    }
    // Where the line crosses itself, two atoms can still be stuck together.
    for _ in 0..20 {
        part(&mut points, 0.85, 1.0);
    }
    let reach = points.iter().map(|p| p.length()).fold(1e-3, f32::max);
    for p in &mut points {
        *p /= reach;
    }
    points
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dna::Dna;
    use crate::rng::Rng;

    #[test]
    fn a_fold_is_a_line_that_fits() {
        let mut rng = Rng::new(31);
        for _ in 0..40 {
            let dna = Dna::random(&mut rng);
            let points = fold(dna.sites());
            assert_eq!(points.len(), dna.sites().len());
            assert!(points.iter().all(|p| p.length() <= 1.001));
            let mut bonds: Vec<f32> = points.windows(2).map(|w| w[0].distance(w[1])).collect();
            bonds.sort_by(f32::total_cmp);
            let median = bonds[bonds.len() / 2];
            assert!(bonds.iter().all(|&b| b > median * 0.3 && b < median * 3.0));
        }
    }

    #[test]
    fn atoms_do_not_pile_up() {
        let mut rng = Rng::new(32);
        for _ in 0..40 {
            let points = fold(Dna::random(&mut rng).sites());
            let mut bonds: Vec<f32> = points.windows(2).map(|w| w[0].distance(w[1])).collect();
            bonds.sort_by(f32::total_cmp);
            let bond = bonds[bonds.len() / 2];
            for i in 0..points.len() {
                for j in i + 2..points.len() {
                    let gap = points[i].distance(points[j]) / bond;
                    assert!(gap > 0.6, "{gap}");
                }
            }
        }
    }

    #[test]
    fn the_atoms_give_the_shape() {
        let a = Dna::parse(&"AAA".repeat(10)).expect("a strand");
        let b = Dna::parse(&"ACG".repeat(10)).expect("a strand");
        assert_eq!(fold(a.sites()), fold(a.sites()));
        assert_ne!(fold(a.sites()), fold(b.sites()));
    }
}
