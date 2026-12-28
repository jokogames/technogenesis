//! A life form: a strand of DNA given a body. It reads its own strand, one instruction after
//! another, over and over, and that is all its behavior; nobody steers it.

use crate::code::{Instruction, Op, Reader};
use crate::dna::{Atom, Dna};
use crate::fold::fold;
use crate::rays::Ray;
use crate::traits::Traits;
use crate::water::Water;
use glam::Vec2;
use std::f32::consts::{PI, TAU};

pub type LifeId = u64;

/// Seconds a newborn takes to reach its full size; it cannot fuse before.
pub const GROWTH_TIME: f32 = 4.0;
/// The size a newborn starts at, relative to its grown size.
pub const BIRTH_SCALE: f32 = 0.45;
/// Seconds a life form takes to dissolve once its membrane is gone or its time is up.
pub const DISSOLVE_TIME: f32 = 1.6;

/// The radius of the folded strand, relative to the body's.
const STRAND_SHARE: f32 = 0.62;
/// What is left of that radius when the strand is curled up.
const CURLED_SHARE: f32 = 0.55;
/// Fastest swimming speed, in lab units per second, before the settings.
const TOP_SPEED: f32 = 60.0;
/// The water carries even who does not swim.
const IDLE_SPEED: f32 = 3.0;
/// How far it can tell where another life form is, from its own center.
pub const SIGHT: f32 = 160.0;
/// Another one is near when this close, between membranes.
const NEAR: f32 = 45.0;
/// How far from a ray's edge light is felt.
const GLARE: f32 = 40.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    /// A ray wore the membrane through.
    Ruptured,
    /// Old age.
    Faded,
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
    pub position: Vec2,
    /// The direction it swims in, in radians.
    pub heading: f32,
    /// How far its body has turned, in radians.
    pub rotation: f32,
    pub age: f32,
    /// What is left of the membrane, from 0 to `traits.membrane`.
    pub integrity: f32,
    /// Seconds before it can fuse again.
    pub rest: f32,
    /// 0 for the first life forms of a lab, one more than its elder parent's for a child.
    pub generation: u32,
    pub parents: Option<(LifeId, LifeId)>,
    /// Atoms of its own strand swapped by rays.
    pub mutations: u32,
    /// Where each atom sits, for a strand of radius 1 (`fold`).
    pub fold: Vec<Vec2>,
    /// Where it is in the reading of its code.
    pub reader: Reader,
    /// Swimming speed now.
    pub speed: f32,
    /// Seconds it stays open to fusion.
    pub open: f32,
    /// Seconds it keeps its strand curled.
    pub curling: f32,
    /// How curled the strand is, from 0 to 1.
    pub curl: f32,
    pub dying: Option<Dying>,
}

impl LifeForm {
    pub fn new(id: LifeId, dna: Dna, position: Vec2, heading: f32) -> Self {
        let traits = Traits::of(&dna);
        Self {
            id,
            integrity: traits.membrane,
            rest: traits.fusion_rest,
            fold: fold(dna.sites()),
            dna,
            traits,
            position,
            heading,
            rotation: heading,
            age: 0.0,
            generation: 0,
            parents: None,
            mutations: 0,
            reader: Reader::default(),
            speed: IDLE_SPEED,
            open: 0.0,
            curling: 0.0,
            curl: 0.0,
            dying: None,
        }
    }

    /// A life form of the first generation, already grown.
    pub fn grown(id: LifeId, dna: Dna, position: Vec2, heading: f32, age: f32) -> Self {
        let mut life = Self::new(id, dna, position, heading);
        life.age = age;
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
        self.is_alive() && self.is_grown() && self.rest <= 0.0 && self.open > 0.0
    }

    /// What is left of the membrane, from 0 to 1.
    pub fn health(&self) -> f32 {
        (self.integrity / self.traits.membrane).clamp(0.0, 1.0)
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
        self.radius() * STRAND_SHARE * (1.0 - (1.0 - CURLED_SHARE) * self.curl)
    }

    /// Where an atom of the strand is in the lab at this moment.
    pub fn atom_position(&self, at: usize, time: f32) -> Vec2 {
        // The line sways in the body, neighbors together.
        let wave = time * 1.4 + at as f32 * 0.5 + self.traits.phases[0];
        let sway = Vec2::new(wave.sin(), (wave * 0.83 + 1.0).cos()) * 0.035;
        self.position
            + Vec2::from_angle(self.rotation).rotate(self.fold[at] + sway) * self.strand_radius()
    }

    /// An atom that touched the body takes the place of the hole nearest to it; returns which.
    pub fn catch(&mut self, atom: Atom, from: Vec2, time: f32) -> Option<usize> {
        let hole = (0..self.fold.len())
            .filter(|&i| self.dna.sites()[i].is_none())
            .min_by(|&i, &j| {
                let distance = |k| self.atom_position(k, time).distance_squared(from);
                distance(i).total_cmp(&distance(j))
            })?;
        self.dna.fill(hole, atom);
        self.express();
        Some(hole)
    }

    pub fn is_hurt(&self) -> bool {
        self.health() < 0.6 || self.dna.holes() > 0
    }

    /// Slows down in the water and lets go of what lasts only a while.
    pub fn coast(&mut self, dt: f32) {
        self.speed = (self.speed * (1.0 - 0.5 * dt)).max(IDLE_SPEED);
        self.open = (self.open - dt).max(0.0);
        self.curling = (self.curling - dt).max(0.0);
        let wanted = if self.curling > 0.0 { 1.0 } else { 0.0 };
        self.curl += (wanted - self.curl) * (6.0 * dt).min(1.0);
    }

    /// How fast it moves, curled or not.
    pub fn pace(&self) -> f32 {
        self.speed * (1.0 - 0.6 * self.curl)
    }

    /// Reads its code for a while: this many instructions, or parts of one kept for later.
    pub fn read(&mut self, amount: f32, around: &mut Around) {
        self.reader.progress += amount;
        while self.reader.progress >= 1.0 {
            self.reader.progress -= 1.0;
            let length = self.dna.instructions();
            match self.dna.read(self.reader.head) {
                Some(op) => self.execute(op, length, around),
                None => self.reader.advance(0, length),
            }
        }
    }

    fn execute(&mut self, op: Op, length: usize, around: &mut Around) {
        let strength = f32::from(op.strength);
        // What a false condition skips.
        let mut skip = 0;
        let mut unless = |condition: bool| {
            if !condition {
                skip = usize::from(op.strength);
            }
        };
        match op.instruction {
            Instruction::Swim => self.speed = (self.speed + 9.0 * strength).min(TOP_SPEED),
            Instruction::TurnLeft => self.heading += 0.35 * strength,
            Instruction::TurnRight => self.heading -= 0.35 * strength,
            Instruction::Brake => self.speed *= 1.0 - 0.22 * strength,
            Instruction::Mend => {
                self.integrity = (self.integrity + 3.5 * strength).min(self.traits.membrane);
            }
            Instruction::Open => self.open = self.open.max(1.2 * strength),
            Instruction::Attract => {
                let reach = self.radius() + 25.0 * strength;
                around.water.attract(self.position, reach, 30.0);
            }
            Instruction::Curl => self.curling = self.curling.max(0.6 * strength),
            Instruction::FaceOther => {
                if let Some((other, _)) = around.nearest(self.position) {
                    self.face(other - self.position, strength);
                }
            }
            Instruction::FleeLight => {
                if let Some(ray) = around.light(self.position, self.radius()) {
                    let across = ray.direction().perp();
                    let side = across.dot(self.position - ray.origin);
                    self.face(across * if side < 0.0 { -1.0 } else { 1.0 }, strength);
                }
            }
            Instruction::FaceWarm => self.face(around.water.warmer(self.position), strength),
            Instruction::FaceCold => self.face(-around.water.warmer(self.position), strength),
            Instruction::IfLight => {
                unless(around.light(self.position, self.radius()).is_some());
            }
            Instruction::IfNear => {
                let near = around
                    .nearest(self.position)
                    .is_some_and(|(other, radius)| {
                        other.distance(self.position) < radius + self.radius() + NEAR
                    });
                unless(near);
            }
            Instruction::IfHurt => unless(self.is_hurt()),
            Instruction::Repeat => {
                self.reader.go_back(usize::from(op.strength), length);
                return;
            }
        }
        self.reader.advance(skip, length);
    }

    /// Turns towards a direction: all the way at full strength.
    fn face(&mut self, direction: Vec2, strength: f32) {
        if direction.length_squared() > 1e-12 {
            let turn = (direction.to_angle() - self.heading + PI).rem_euclid(TAU) - PI;
            self.heading += turn * strength / 4.0;
        }
    }
}

/// What a life form can feel around it, and act on.
pub struct Around<'a> {
    /// Its own place in `others`.
    pub me: usize,
    /// Center and radius of every life form, `None` for the dying.
    pub others: &'a [Option<(Vec2, f32)>],
    pub rays: &'a [Ray],
    pub water: &'a mut Water,
}

impl Around<'_> {
    /// Center and radius of the closest other life form in sight.
    fn nearest(&self, from: Vec2) -> Option<(Vec2, f32)> {
        self.others
            .iter()
            .enumerate()
            .filter(|&(i, _)| i != self.me)
            .filter_map(|(_, other)| *other)
            .map(|other| (other, other.0.distance_squared(from)))
            .filter(|&(_, squared)| squared < SIGHT * SIGHT)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(other, _)| other)
    }

    /// A ray that shines on this disc or close to it.
    fn light(&self, center: Vec2, radius: f32) -> Option<&Ray> {
        self.rays.iter().find(|r| r.touches(center, radius + GLARE))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    #[test]
    fn newborns_grow_to_full_size() {
        let mut rng = Rng::new(21);
        let mut life = LifeForm::new(1, Dna::random(&mut rng), Vec2::ZERO, 0.0);
        assert_eq!(life.scale(), BIRTH_SCALE);
        assert!(!life.can_fuse());
        life.age = GROWTH_TIME;
        life.rest = 0.0;
        assert_eq!(life.scale(), 1.0);
        assert!(!life.can_fuse(), "its code has not opened it yet");
        life.open = 1.0;
        assert!(life.can_fuse());
    }

    #[test]
    fn expression_keeps_the_wear() {
        let mut rng = Rng::new(22);
        let mut life = LifeForm::grown(1, Dna::random(&mut rng), Vec2::ZERO, 0.0, 10.0);
        life.integrity = life.traits.membrane * 0.5;
        for at in 0..20 {
            life.dna.swap(at, &mut rng);
        }
        life.express();
        assert!((life.health() - 0.5).abs() < 1e-4);
    }

    fn living(code: &str) -> LifeForm {
        let dna = Dna::parse(code).expect("a strand");
        LifeForm::grown(1, dna, Vec2::ZERO, 0.0, 10.0)
    }

    /// Reads the whole strand once, alone or beside another, under a ray or not.
    fn read_all(life: &mut LifeForm, other: Option<Vec2>, rays: &[Ray]) {
        let mut water = Water::new(450.0, &mut Rng::new(1));
        let others = [None, other.map(|p| (p, 10.0))];
        let mut around = Around {
            me: 0,
            others: &others,
            rays,
            water: &mut water,
        };
        life.read(1.0, &mut around);
        while life.reader.head != 0 {
            life.read(1.0, &mut around);
        }
    }

    fn ray(y: f32) -> Ray {
        Ray {
            id: 0,
            origin: Vec2::new(0.0, y),
            angle: 0.0,
            width: 20.0,
            strength: 10.0,
            duration: 1.0,
            age: 0.5,
        }
    }

    #[test]
    fn the_code_is_the_behavior() {
        // The example of docs/design.md, turning at full strength.
        let code = "TAG GCT AAT CTC TGA CAG GAT CCC AAA";
        let mut calm = living(code);
        read_all(&mut calm, Some(Vec2::new(0.0, 100.0)), &[]);
        assert!((calm.heading - PI / 2.0).abs() < 1e-3, "it faces the other");
        assert!(calm.open > 0.0);
        assert_eq!(calm.curling, 0.0);

        let mut lit = living(code);
        read_all(&mut lit, None, &[ray(10.0)]);
        assert!((lit.heading + PI / 2.0).abs() < 1e-3, "away from the ray");
        assert!(lit.curling > 0.0);
        assert!(lit.speed > calm.speed + 20.0, "it runs");
    }

    #[test]
    fn only_the_hurt_mend_when_the_code_says_so() {
        let mut life = living("TGA CAT AAA AAA AAA AAA");
        life.integrity = life.traits.membrane * 0.5;
        let before = life.integrity;
        read_all(&mut life, None, &[]);
        assert_eq!(life.integrity, (before + 14.0).min(life.traits.membrane));
        life.integrity = life.traits.membrane * 0.7;
        let before = life.integrity;
        read_all(&mut life, None, &[]);
        assert_eq!(life.integrity, before);
    }

    #[test]
    fn a_hole_silences_an_instruction() {
        let mut life = living("CCT ACA ACA ACA ACA ACA");
        life.dna.tear(1);
        read_all(&mut life, None, &[]);
        assert_eq!(life.open, 0.0);
        let hole = life.catch(Atom::C, Vec2::ZERO, 0.0);
        assert_eq!(hole, Some(1));
        read_all(&mut life, None, &[]);
        assert!(life.open > 0.0);
        assert_eq!(life.catch(Atom::C, Vec2::ZERO, 0.0), None);
    }

    #[test]
    fn a_repeat_reads_again_once() {
        let mut life = living("AAA ACA TTA AAA AAA AAA");
        read_all(&mut life, None, &[]);
        assert!((life.heading - 0.7).abs() < 1e-5, "turned twice");
    }

    #[test]
    fn atoms_stay_inside_the_body() {
        let mut rng = Rng::new(23);
        for _ in 0..100 {
            let life = LifeForm::grown(1, Dna::random(&mut rng), Vec2::new(50.0, 9.0), 1.0, 10.0);
            for i in 0..life.fold.len() {
                let offset = life.atom_position(i, 3.0) - life.position;
                let angle = offset.to_angle() - life.rotation;
                let edge = life.radius() * life.traits.outline_factor(angle, 3.0);
                assert!(offset.length() < edge);
            }
        }
    }
}
