//! The water the life forms live in: warm spots that wander through it, and the loose atoms that
//! float there, torn from strands or left by the dead.

use crate::dna::Atom;
use crate::rng::Rng;
use glam::Vec2;
use std::f32::consts::TAU;

pub const WARM_SPOTS: usize = 3;
/// Seconds before a loose atom comes apart.
pub const ATOM_LIFETIME: f32 = 60.0;
/// Seconds before a strand can catch it: torn out, it first flies away.
pub const FLIGHT_TIME: f32 = 1.0;
/// Beyond this many loose atoms, the oldest goes.
pub const MAX_LOOSE: usize = 500;

/// A place where the water is warm. It wanders on a closed path of its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WarmSpot {
    /// Relative to the lab's half side, like the path.
    home: Vec2,
    swing: Vec2,
    rate: Vec2,
    phase: Vec2,
    size: f32,
}

impl WarmSpot {
    fn random(rng: &mut Rng) -> Self {
        Self {
            home: Vec2::new(rng.signed(), rng.signed()) * 0.45,
            swing: Vec2::new(rng.range(0.2, 0.45), rng.range(0.2, 0.45)),
            rate: Vec2::new(rng.range(0.6, 1.4), rng.range(0.6, 1.4)) * TAU / 240.0,
            phase: Vec2::new(rng.angle(), rng.angle()),
            size: rng.range(0.22, 0.36),
        }
    }

    /// Its center and radius at a moment, in a lab of this half side.
    pub fn at(&self, time: f64, half: f32) -> (Vec2, f32) {
        let turn = |rate: f32, phase: f32| {
            ((time * f64::from(rate) + f64::from(phase)) % f64::from(TAU)) as f32
        };
        let sway = Vec2::new(
            turn(self.rate.x, self.phase.x).sin(),
            turn(self.rate.y, self.phase.y).sin(),
        );
        ((self.home + self.swing * sway) * half, self.size * half)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LooseAtom {
    pub atom: Atom,
    pub position: Vec2,
    pub velocity: Vec2,
    pub age: f32,
}

#[derive(Clone, Debug)]
pub struct Water {
    spots: [WarmSpot; WARM_SPOTS],
    /// The spots' centers and radii now, set at each step.
    now: [(Vec2, f32); WARM_SPOTS],
    /// Oldest first.
    loose: Vec<LooseAtom>,
}

impl Water {
    pub fn new(half: f32, rng: &mut Rng) -> Self {
        let spots = std::array::from_fn(|_| WarmSpot::random(rng));
        Self {
            now: spots.map(|s| s.at(0.0, half)),
            spots,
            loose: Vec::new(),
        }
    }

    pub fn spots(&self) -> &[(Vec2, f32); WARM_SPOTS] {
        &self.now
    }

    pub fn loose(&self) -> &[LooseAtom] {
        &self.loose
    }

    /// How warm the water is at a point, from 0 (cold) to 1.
    pub fn warmth(&self, point: Vec2) -> f32 {
        self.now
            .iter()
            .map(|(center, radius)| {
                (-2.0 * center.distance_squared(point) / (radius * radius)).exp()
            })
            .sum::<f32>()
            .min(1.0)
    }

    /// The direction in which the water gets warmer.
    pub fn warmer(&self, point: Vec2) -> Vec2 {
        self.now
            .iter()
            .map(|(center, radius)| {
                let delta = center - point;
                let squared = radius * radius;
                delta * (-2.0 * delta.length_squared() / squared).exp() / squared
            })
            .sum()
    }

    pub fn step(&mut self, dt: f32, time: f64, half: f32) {
        self.now = self.spots.map(|s| s.at(time, half));
        for loose in &mut self.loose {
            loose.age += dt;
            loose.position += loose.velocity * dt;
            // Torn out fast, then only carried by the water.
            let speed = loose.velocity.length();
            if speed > 3.0 {
                loose.velocity *= 1.0 - 1.5 * dt;
            }
            for (p, v) in [
                (&mut loose.position.x, &mut loose.velocity.x),
                (&mut loose.position.y, &mut loose.velocity.y),
            ] {
                if p.abs() > half {
                    *p = p.clamp(-half, half);
                    *v = -*v;
                }
            }
        }
        self.loose.retain(|l| l.age < ATOM_LIFETIME);
    }

    /// Lets an atom go at this place, in any direction.
    pub fn release(&mut self, atom: Atom, position: Vec2, rng: &mut Rng) {
        if self.loose.len() >= MAX_LOOSE {
            self.loose.remove(0);
        }
        self.loose.push(LooseAtom {
            atom,
            position,
            velocity: Vec2::from_angle(rng.angle()) * rng.range(12.0, 36.0),
            age: 0.0,
        });
    }

    #[cfg(test)]
    pub fn put(&mut self, loose: LooseAtom) {
        self.loose.push(loose);
    }

    /// Takes a loose atom within this disc, if there is one.
    pub fn take(&mut self, center: Vec2, radius: f32) -> Option<LooseAtom> {
        let at = self.loose.iter().position(|l| {
            l.age >= FLIGHT_TIME && l.position.distance_squared(center) < radius * radius
        })?;
        Some(self.loose.remove(at))
    }

    /// Draws the loose atoms within reach towards a point.
    pub fn attract(&mut self, center: Vec2, reach: f32, speed: f32) {
        for loose in &mut self.loose {
            let delta = center - loose.position;
            let distance = delta.length();
            if distance < reach && distance > 1e-3 {
                loose.velocity = delta / distance * speed;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn warm_spots_stay_in_the_lab() {
        let mut rng = Rng::new(41);
        for _ in 0..50 {
            let spot = WarmSpot::random(&mut rng);
            for t in 0..200 {
                let (center, radius) = spot.at(f64::from(t) * 7.0, 450.0);
                assert!(center.abs().max_element() <= 450.0);
                assert!(radius > 0.0);
            }
        }
    }

    #[test]
    fn warmer_leads_to_the_warmth() {
        let mut rng = Rng::new(42);
        let water = Water::new(450.0, &mut rng);
        for _ in 0..100 {
            let p = Vec2::new(rng.signed(), rng.signed()) * 400.0;
            let way = water.warmer(p).normalize_or_zero();
            assert!(water.warmth(p + way) >= water.warmth(p) - 1e-5);
        }
    }

    #[test]
    fn loose_atoms_float_then_go() {
        let mut rng = Rng::new(43);
        let mut water = Water::new(100.0, &mut rng);
        for _ in 0..MAX_LOOSE + 20 {
            water.release(Atom::G, Vec2::ZERO, &mut rng);
        }
        assert_eq!(water.loose().len(), MAX_LOOSE);
        assert!(water.take(Vec2::new(90.0, 90.0), 5.0).is_none());
        assert!(water.take(Vec2::ZERO, 5.0).is_none(), "still flying");
        water.put(LooseAtom {
            atom: Atom::C,
            position: Vec2::ZERO,
            velocity: Vec2::ZERO,
            age: FLIGHT_TIME,
        });
        assert!(water.take(Vec2::ZERO, 5.0).is_some());
        for i in 0..(ATOM_LIFETIME * 60.0) as u32 + 2 {
            water.step(1.0 / 60.0, f64::from(i) / 60.0, 100.0);
            for l in water.loose() {
                assert!(l.position.abs().max_element() <= 100.0);
            }
        }
        assert!(water.loose().is_empty());
    }
}
