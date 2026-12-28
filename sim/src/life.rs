//! A life form: a strand of DNA, the cell that lives by it, and the body the water carries. The
//! chains planted in its membrane push it: that is all the movement there is.

use crate::cell::{Cell, STRAND_SHARE, Stock, side_direction};
use crate::dna::Dna;
use crate::fold::fold;
use crate::traits::Traits;
use glam::Vec2;

pub type LifeId = u64;

/// Seconds a newborn takes to reach its full size; it cannot fuse before.
pub const GROWTH_TIME: f32 = 4.0;
/// The size a newborn starts at, relative to its grown size.
pub const BIRTH_SCALE: f32 = 0.45;
/// Seconds a life form takes to dissolve once its membrane is gone.
pub const DISSOLVE_TIME: f32 = 1.6;
/// A membrane that gives way this long after a ray touched it was ruptured by it.
const RAY_MEMORY: f32 = 2.0;

/// Lab units between two atoms of a chain.
pub const LINK: f32 = 2.4;
/// Speed one pushing atom gives each second, in lab units per second.
const THRUST: f32 = 11.0;
/// Turning speed one pushing atom gives each second when it is planted on a side.
const TORQUE: f32 = 1.3;
/// What the water takes back of the speed, and of the turning, each second.
const DRAG: f32 = 1.4;
const TURN_DRAG: f32 = 2.2;
/// The body the two above are given for; a larger one is slower.
const USUAL_RADIUS: f32 = 12.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    /// A ray wore the membrane through.
    Ruptured,
    /// It could no longer hold itself together.
    Crumbled,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dying {
    pub fate: Fate,
    pub elapsed: f32,
}

impl Dying {
    /// From 0 when it starts to 1 when the life form is gone.
    pub fn progress(&self) -> f32 {
        (self.elapsed / DISSOLVE_TIME).min(1.0)
    }
}

#[derive(Clone, Debug)]
pub struct LifeForm {
    pub id: LifeId,
    pub dna: Dna,
    pub traits: Traits,
    /// What is inside.
    pub cell: Cell,
    pub position: Vec2,
    pub velocity: Vec2,
    /// Where its front is, in radians.
    pub rotation: f32,
    /// Radians per second.
    pub turning: f32,
    pub age: f32,
    /// What is left of the membrane, from 0 to `traits.membrane`.
    pub integrity: f32,
    /// Part of the next atom the membrane takes to mend itself, from 0 to 1.
    pub mending: f32,
    /// Seconds before it can fuse again.
    pub rest: f32,
    /// Seconds since a ray last touched its membrane.
    pub since_ray: f32,
    /// 0 for the first life forms of a lab, one more than its elder parent's for a child.
    pub generation: u32,
    pub parents: Option<(LifeId, LifeId)>,
    /// Atoms of its own strand swapped by rays.
    pub mutations: u32,
    /// Where each atom sits, for a strand of radius 1 (`fold`).
    pub fold: Vec<Vec2>,
    pub dying: Option<Dying>,
}

impl LifeForm {
    pub fn new(id: LifeId, dna: Dna, stock: Stock, position: Vec2, rotation: f32) -> Self {
        let traits = Traits::of(&dna);
        Self {
            id,
            integrity: traits.membrane,
            rest: traits.fusion_rest,
            fold: fold(dna.sites()),
            dna,
            traits,
            cell: Cell::new(stock),
            position,
            velocity: Vec2::ZERO,
            rotation,
            turning: 0.0,
            age: 0.0,
            mending: 0.0,
            since_ray: f32::INFINITY,
            generation: 0,
            parents: None,
            mutations: 0,
            dying: None,
        }
    }

    /// A life form of the first generation, already grown.
    pub fn grown(id: LifeId, dna: Dna, stock: Stock, position: Vec2, rotation: f32) -> Self {
        let mut life = Self::new(id, dna, stock, position, rotation);
        life.age = GROWTH_TIME;
        life.rest = 0.0;
        life
    }

    /// Its size relative to grown, from `BIRTH_SCALE` to 1.
    pub fn scale(&self) -> f32 {
        let t = (self.age / GROWTH_TIME).min(1.0);
        BIRTH_SCALE + (1.0 - BIRTH_SCALE) * t * (2.0 - t)
    }

    pub fn radius(&self) -> f32 {
        self.traits.radius * self.scale()
    }

    pub fn is_alive(&self) -> bool {
        self.dying.is_none()
    }

    pub fn is_grown(&self) -> bool {
        self.age >= GROWTH_TIME
    }

    pub fn can_fuse(&self) -> bool {
        self.is_alive() && self.is_grown() && self.rest <= 0.0
    }

    /// What is left of the membrane, from 0 to 1.
    pub fn health(&self) -> f32 {
        (self.integrity / self.traits.membrane).clamp(0.0, 1.0)
    }

    /// Every atom it is made of: its strand's and what is inside.
    pub fn atoms(&self) -> Stock {
        let mut all = self.cell.atoms();
        for (sum, n) in all.iter_mut().zip(self.dna.composition()) {
            *sum += n as u16;
        }
        all
    }

    /// How it ends, if its membrane gives way now.
    pub fn fate(&self) -> Fate {
        if self.since_ray < RAY_MEMORY {
            Fate::Ruptured
        } else {
            Fate::Crumbled
        }
    }

    /// Makes the body again after the strand changed; the membrane keeps its share of wear, and
    /// its outline.
    pub fn express(&mut self) {
        let health = self.health();
        let phases = self.traits.phases;
        self.traits = Traits {
            phases,
            ..Traits::of(&self.dna)
        };
        self.integrity = self.traits.membrane * health;
    }

    /// The radius the folded strand takes in the body now.
    pub fn strand_radius(&self) -> f32 {
        self.radius() * STRAND_SHARE
    }

    /// Where a place in the body, of radius 1, is in the lab.
    pub fn place(&self, local: Vec2) -> Vec2 {
        self.position + Vec2::from_angle(self.rotation).rotate(local) * self.radius()
    }

    /// Where an atom of the strand is in the lab at this moment.
    pub fn atom_position(&self, at: usize, time: f32) -> Vec2 {
        // The line sways in the body, neighbors together.
        let wave = time * 1.4 + at as f32 * 0.5 + self.traits.phases[0];
        let sway = Vec2::new(wave.sin(), (wave * 0.83 + 1.0).cos()) * 0.035;
        self.place((self.fold[at] + sway) * STRAND_SHARE)
    }

    /// Where a chain is planted: on the membrane, whose outline is not quite round.
    fn foot(&self, side: usize) -> Vec2 {
        let direction = side_direction(side);
        let bump = self.traits.outline_factor(direction.to_angle(), 0.0);
        self.place(direction * bump)
    }

    /// Where an atom of a chain is in the lab: `link` atoms from the foot, 0 at the membrane.
    pub fn link_position(&self, side: usize, link: f32, time: f32) -> Vec2 {
        let out = Vec2::from_angle(self.rotation).rotate(side_direction(side));
        let beat = (self.cell.chains[side].excitement * 4.0).min(1.0);
        let wave = (time * 22.0 - link * 1.1).sin() * 0.45 * beat * link.min(3.0)
            + (time * 1.7 - link * 0.8 + side as f32).sin() * 0.15 * link.min(3.0);
        self.foot(side) + out * (link * LINK) + out.perp() * wave
    }

    /// The end of a chain, where it feels and grips.
    pub fn chain_end(&self, side: usize) -> Vec2 {
        let out = Vec2::from_angle(self.rotation).rotate(side_direction(side));
        let links = self.cell.chains[side].atoms.len() as f32;
        self.foot(side) + out * (links * LINK)
    }

    /// The chains push, the water holds back. Those on the sides push their side forward, which
    /// turns the body; the front one pushes backwards, the back one forwards.
    pub fn swim(&mut self, dt: f32, strength: f32, thickness: f32, flow: Vec2) {
        let [front, left, right, back] = [0, 1, 2, 3].map(|side| self.cell.chains[side].push());
        let small = USUAL_RADIUS / self.traits.radius;
        let ahead = back + left + right - front;
        let forward = Vec2::from_angle(self.rotation);
        self.velocity += forward * ahead * THRUST * small * strength * dt;
        self.turning += (right - left) * TORQUE * small * strength * dt;
        // Held by the water, which itself moves.
        self.velocity += (flow - self.velocity) * (DRAG * thickness * dt).min(1.0);
        self.turning *= 1.0 - (TURN_DRAG * thickness * dt).min(1.0);
        self.position += self.velocity * dt;
        self.rotation += self.turning * dt;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cell::Chain;
    use crate::dna::Atom;

    fn still() -> LifeForm {
        let dna = Dna::parse(&"TAA ".repeat(12)).expect("a strand");
        LifeForm::grown(1, dna, [10; 4], Vec2::ZERO, 0.0)
    }

    fn pushed(sides: &[usize]) -> LifeForm {
        let mut life = still();
        for &side in sides {
            life.cell.chains[side] = Chain {
                atoms: vec![Atom::A; 3],
                excitement: 2.0,
                ..Chain::default()
            };
        }
        for _ in 0..30 {
            life.swim(1.0 / 60.0, 1.0, 1.0, Vec2::ZERO);
        }
        life
    }

    #[test]
    fn a_tail_pushes_straight_ahead_and_a_front_chain_backwards() {
        let life = pushed(&[3]);
        assert!(life.position.x > 1.0 && life.position.y == 0.0);
        assert!(pushed(&[0]).position.x < -1.0);
        assert_eq!(still().position, Vec2::ZERO);
    }

    #[test]
    fn one_side_turns_the_body_away_and_both_go_ahead() {
        assert!(pushed(&[1]).rotation < -0.05, "left pushes, it turns right");
        assert!(pushed(&[2]).rotation > 0.05);
        let both = pushed(&[1, 2]);
        assert_eq!(both.rotation, 0.0);
        assert!(both.position.x > 1.0);
    }

    #[test]
    fn who_does_not_push_goes_with_the_water() {
        let mut life = still();
        for _ in 0..600 {
            life.swim(1.0 / 60.0, 1.0, 1.0, Vec2::X * 10.0);
        }
        assert!((life.velocity.x - 10.0).abs() < 0.1);
    }

    #[test]
    fn a_change_of_strand_keeps_the_wear() {
        let mut life = still();
        life.integrity *= 0.5;
        life.dna.tear(0);
        life.express();
        assert!((life.health() - 0.5).abs() < 1e-4);
    }

    #[test]
    fn growth_goes_from_birth_size_to_full() {
        let mut life = still();
        life.age = 0.0;
        assert_eq!(life.scale(), BIRTH_SCALE);
        assert!(!life.can_fuse());
        life.age = GROWTH_TIME;
        assert_eq!(life.scale(), 1.0);
    }
}
