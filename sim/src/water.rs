//! The water the life forms live in: warm spots that wander through it, and the loose atoms that
//! float there: what every life form is made of, eats, and gives back when it dies.

use crate::basin::Basin;
use crate::code::Op;
use crate::dna::Atom;
use crate::rng::Rng;
use glam::Vec2;
use std::f32::consts::TAU;

pub const WARM_SPOTS: usize = 3;
/// Seconds before a piece of code comes apart.
const PIECE_LIFE: f32 = 45.0;
/// Speed under which the water no longer slows a loose atom.
const SETTLED: f32 = 2.0;
/// Seconds before a body can take it in: torn out, it first flies away.
pub const FLIGHT_TIME: f32 = 1.0;
/// The side of the squares food is counted in.
const PATCH: f32 = 28.0;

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
    /// Whether it holds energy. Burnt, it is spent, until warmth or light charges it again.
    pub charged: bool,
    pub position: Vec2,
    pub velocity: Vec2,
    pub age: f32,
}

/// A piece of a strand in the water, that a cell can take in and read.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub id: u64,
    pub code: Vec<Op>,
    pub position: Vec2,
    pub velocity: Vec2,
    pub age: f32,
}

#[derive(Clone, Debug)]
pub struct Water {
    pieces: Vec<Piece>,
    next_piece: u64,
    spots: [WarmSpot; WARM_SPOTS],
    /// The spots' centers and radii now, set at each step.
    now: [(Vec2, f32); WARM_SPOTS],
    loose: Vec<LooseAtom>,
    /// Charged atoms in each square of the lab, as last counted.
    patches: Vec<u16>,
    across: usize,
    half: f32,
}

impl Water {
    pub fn new(half: f32, rng: &mut Rng) -> Self {
        let spots = std::array::from_fn(|_| WarmSpot::random(rng));
        Self {
            pieces: Vec::new(),
            next_piece: 1,
            now: spots.map(|s| s.at(0.0, half)),
            spots,
            loose: Vec::new(),
            patches: Vec::new(),
            across: 0,
            half,
        }
    }

    pub fn spots(&self) -> &[(Vec2, f32); WARM_SPOTS] {
        &self.now
    }

    pub fn pieces(&self) -> &[Piece] {
        &self.pieces
    }

    /// Lets a piece of code go at this place.
    pub fn shed(&mut self, code: Vec<Op>, position: Vec2, rng: &mut Rng) {
        self.pieces.push(Piece {
            id: self.next_piece,
            code,
            position,
            velocity: Vec2::from_angle(rng.angle()) * rng.range(8.0, 20.0),
            age: 0.0,
        });
        self.next_piece += 1;
    }

    /// Offers each piece, once its flight is over; those `wanted` takes leave the water. The old
    /// ones come apart.
    pub fn offer_pieces(&mut self, mut wanted: impl FnMut(&Piece) -> bool, rng: &mut Rng) {
        let old;
        (old, self.pieces) = std::mem::take(&mut self.pieces)
            .into_iter()
            .filter(|p| p.age < FLIGHT_TIME || !wanted(p))
            .partition(|p| p.age >= PIECE_LIFE);
        let old: Vec<Piece> = old;
        for piece in old {
            for atom in piece.code.iter().flat_map(|op| op.atoms()) {
                self.release(atom, false, piece.position, rng);
            }
        }
    }

    /// Atoms at the places `ruin` gives a chance to are gone for good; returns how many.
    pub fn destroy(&mut self, ruin: impl Fn(Vec2) -> f32, rng: &mut Rng) -> u64 {
        let before = self.loose.len();
        self.loose.retain(|l| {
            let chance = ruin(l.position);
            chance <= 0.0 || !rng.chance(chance)
        });
        (before - self.loose.len()) as u64
    }

    /// A new atom comes up, charged, from one of the warm spots.
    pub fn well_up(&mut self, basin: &Basin, rng: &mut Rng) {
        let (center, radius) = self.now[rng.below(WARM_SPOTS)];
        let place = center + Vec2::from_angle(rng.angle()) * radius * rng.f32() * 0.6;
        let (place, _) = basin.hold(place, 0.0);
        self.sow(Atom::random(rng), place, rng);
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

    pub fn step(&mut self, dt: f32, time: f64, basin: &Basin) {
        self.now = self.spots.map(|s| s.at(time, basin.half));
        for piece in &mut self.pieces {
            piece.age += dt;
            piece.position += (piece.velocity + basin.flow(piece.position)) * dt;
            if piece.velocity.length_squared() > SETTLED * SETTLED {
                piece.velocity *= 1.0 - 1.5 * dt;
            }
            (piece.position, _) = basin.hold(piece.position, 0.0);
        }
        for loose in &mut self.loose {
            loose.age += dt;
            loose.position += (loose.velocity + basin.flow(loose.position)) * dt;
            // Torn out fast, then almost still: who stays in place empties the water around.
            if loose.velocity.length_squared() > SETTLED * SETTLED {
                loose.velocity *= 1.0 - 1.5 * dt;
            }
            let (position, wall) = basin.hold(loose.position, 0.0);
            loose.position = position;
            if let Some(wall) = wall {
                loose.velocity -= wall * 2.0 * loose.velocity.dot(wall).min(0.0);
            }
        }
    }

    /// Lets an atom go at this place, in any direction.
    pub fn release(&mut self, atom: Atom, charged: bool, position: Vec2, rng: &mut Rng) {
        self.loose.push(LooseAtom {
            atom,
            charged,
            position,
            velocity: Vec2::from_angle(rng.angle()) * rng.range(12.0, 36.0),
            age: 0.0,
        });
    }

    /// Adds an atom that floats there already.
    pub fn sow(&mut self, atom: Atom, position: Vec2, rng: &mut Rng) {
        self.loose.push(LooseAtom {
            atom,
            charged: true,
            position,
            velocity: Vec2::from_angle(rng.angle()) * rng.range(0.2, 0.5),
            age: FLIGHT_TIME,
        });
    }

    /// Counts the charged atoms in each square, for `food`.
    pub fn count(&mut self, half: f32) {
        self.half = half;
        self.across = ((half * 2.0 / PATCH).ceil() as usize).max(1);
        self.patches.clear();
        self.patches.resize(self.across * self.across, 0);
        for i in 0..self.loose.len() {
            if !self.loose[i].charged {
                continue;
            }
            let patch = self.patch(self.loose[i].position);
            self.patches[patch] += 1;
        }
    }

    fn patch(&self, point: Vec2) -> usize {
        let along = |v: f32| (((v + self.half) / PATCH) as usize).min(self.across - 1);
        along(point.y) * self.across + along(point.x)
    }

    /// How much there is to eat around a point, from 0 to 1.
    pub fn food(&self, point: Vec2) -> f32 {
        if self.across == 0 {
            return 0.0;
        }
        (f32::from(self.patches[self.patch(point)]) / 5.0).min(1.0)
    }

    /// Offers each loose atom, once its flight is over; those `wanted` takes leave the water.
    pub fn offer(&mut self, mut wanted: impl FnMut(&mut LooseAtom) -> bool) {
        self.loose.retain_mut(|l| l.age < FLIGHT_TIME || !wanted(l));
    }

    /// Spent atoms take energy again where it is warm or light: `power` says how likely each is to,
    /// this time, at a place this warm.
    pub fn charge(&mut self, power: impl Fn(Vec2, f32) -> f32, rng: &mut Rng) {
        for i in 0..self.loose.len() {
            if self.loose[i].charged {
                continue;
            }
            let place = self.loose[i].position;
            let chance = power(place, self.warmth(place));
            if rng.chance(chance) {
                self.loose[i].charged = true;
            }
        }
    }

    /// How many atoms of each kind, loose or in pieces.
    pub fn atoms(&self) -> [usize; 4] {
        let mut count = [0; 4];
        for loose in &self.loose {
            count[loose.atom.index()] += 1;
        }
        for op in self.pieces.iter().flat_map(|p| &p.code) {
            for atom in op.atoms() {
                count[atom.index()] += 1;
            }
        }
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::basin::{Current, Shape};

    fn basin(half: f32) -> Basin {
        Basin {
            shape: Shape::Disc,
            endless: false,
            current: Current::Calm,
            half,
        }
    }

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
    fn loose_atoms_float_and_never_vanish() {
        let mut rng = Rng::new(43);
        let mut water = Water::new(100.0, &mut rng);
        for _ in 0..200 {
            water.release(Atom::G, true, Vec2::ZERO, &mut rng);
        }
        water.offer(|_| panic!("still flying"));
        for i in 0..6_000 {
            water.step(1.0 / 60.0, f64::from(i) / 60.0, &basin(100.0));
        }
        assert_eq!(water.atoms(), [0, 0, 200, 0]);
        for l in water.loose() {
            assert!(l.position.length() <= 100.1);
        }
        let mut left = 3;
        water.offer(|_| {
            left -= 1;
            left >= 0
        });
        assert_eq!(water.atoms(), [0, 0, 197, 0]);
    }

    #[test]
    fn food_is_felt_where_atoms_are() {
        let mut rng = Rng::new(44);
        let mut water = Water::new(200.0, &mut rng);
        assert_eq!(water.food(Vec2::ZERO), 0.0);
        for _ in 0..10 {
            water.sow(Atom::A, Vec2::new(100.0, 100.0), &mut rng);
        }
        water.count(200.0);
        assert_eq!(water.food(Vec2::new(100.0, 100.0)), 1.0);
        assert_eq!(water.food(Vec2::new(-100.0, 100.0)), 0.0);
    }
}
