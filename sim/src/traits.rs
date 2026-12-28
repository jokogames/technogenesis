//! The body a strand of DNA makes: what the strand is made of gives its size, its color, how tough
//! it is. What it does is another matter: that is the strand read as instructions (`life`).

use crate::code::{INSTRUCTION_COUNT, Instruction};
use crate::dna::{Dna, MAX_INSTRUCTIONS, MIN_INSTRUCTIONS};
use glam::Vec2;
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Traits {
    /// Mean radius when grown, in lab units.
    pub radius: f32,
    /// Bumps around the membrane, 0 for a round one.
    pub lobes: u32,
    /// How deep the bumps go, relative to the radius.
    pub lobe_depth: f32,
    /// How far the outline wanders from a regular shape, relative to the radius.
    pub irregularity: f32,
    /// How much a ray must wear the membrane before it ruptures.
    pub membrane: f32,
    /// Degrees.
    pub hue: f32,
    /// Color saturation, from 0 to 1.
    pub vividness: f32,
    /// Breaths per second.
    pub pulse: f32,
    /// Instructions read per second in cold water.
    pub reading: f32,
    /// Seconds to rest after a fusion before the next.
    pub fusion_rest: f32,
    /// From 0 to 1: how much of the harm done to its atoms the strand shrugs off.
    pub stability: f32,
    /// Seconds before the life form fades of old age.
    pub lifespan: f32,
    /// Radians per second.
    pub spin: f32,
    /// Phases of the outline's irregular waves, so each strand has its own.
    pub phases: [f32; 3],
}

fn lerp(low: f32, high: f32, t: f32) -> f32 {
    low + (high - low) * t
}

/// Where a share stands between two bounds random strands seldom leave, from 0 to 1.
fn between(low: f32, high: f32, share: f32) -> f32 {
    ((share - low) / (high - low)).clamp(0.0, 1.0)
}

impl Traits {
    pub fn of(dna: &Dna) -> Self {
        let print = dna.fingerprint();
        let phase = |shift: u32| ((print >> shift) & 0xffff) as f32 / 65535.0 * TAU;
        let [a, c, g, t] = dna.composition().map(|n| n as f32);
        let atoms = (a + c + g + t).max(1.0);
        let tally = dna.tally();
        let count = |i: Instruction| tally[i.index()] as f32;
        let instructions = dna.instructions() as f32;

        // A long code makes a large body with a strong membrane, but takes long to read and copy.
        let length = between(
            MIN_INSTRUCTIONS as f32,
            MAX_INSTRUCTIONS as f32,
            instructions,
        );
        // C and G hold tight: they resist, but read slowly.
        let tight = between(0.3, 0.7, (c + g) / atoms);
        // A and G thicken the membrane, C and T make it last.
        let thick = between(0.3, 0.7, (a + g) / atoms);
        // The balance of the atoms, as a direction and how far it leans.
        let balance = Vec2::new(a - g, c - t) / atoms;
        let kinds = tally.iter().filter(|&&n| n > 0).count() as f32;
        let senses: u32 = Instruction::ALL
            .iter()
            .filter(|i| i.senses())
            .map(|i| tally[i.index()])
            .sum();
        let turns = count(Instruction::TurnLeft) - count(Instruction::TurnRight);
        Self {
            radius: lerp(7.0, 20.0, length),
            lobes: senses.min(7),
            lobe_depth: lerp(0.05, 0.2, between(0.0, 0.5, senses as f32 / instructions)),
            irregularity: lerp(0.02, 0.14, kinds / INSTRUCTION_COUNT as f32),
            membrane: lerp(30.0, 110.0, thick) * lerp(0.6, 2.2, length),
            hue: balance.to_angle().to_degrees().rem_euclid(360.0),
            vividness: lerp(0.45, 0.95, between(0.0, 0.3, balance.length())),
            pulse: lerp(0.2, 1.4, 1.0 - length),
            reading: lerp(9.0, 5.0, tight),
            fusion_rest: lerp(9.0, 14.0, length),
            stability: lerp(0.0, 0.85, tight),
            lifespan: lerp(220.0, 60.0, thick),
            spin: (turns * 0.2).clamp(-0.8, 0.8),
            phases: [phase(0), phase(16), phase(32)],
        }
    }

    /// The outline's distance from the center at an angle (relative to the body's own rotation),
    /// as a multiple of the radius, at a moment of its breathing.
    pub fn outline_factor(&self, angle: f32, time: f32) -> f32 {
        let lobes = self.lobe_depth * (self.lobes as f32 * angle).cos();
        let [p0, p1, p2] = self.phases;
        let waves = self.irregularity
            * (0.5 * (2.0 * angle + p0).sin()
                + 0.3 * (3.0 * angle + p1).sin()
                + 0.2 * (5.0 * angle + p2).sin());
        let breath = 0.05 * (TAU * self.pulse * time + p0).sin();
        (1.0 + lobes + waves + breath).max(0.3)
    }

    /// Points around the membrane, counterclockwise, for a body at `center` turned by `rotation`
    /// and grown to `scale`.
    pub fn outline(
        &self,
        center: Vec2,
        rotation: f32,
        scale: f32,
        time: f32,
        points: usize,
    ) -> impl Iterator<Item = Vec2> + '_ {
        let radius = self.radius * scale;
        (0..points).map(move |i| {
            let angle = i as f32 / points as f32 * TAU;
            let r = radius * self.outline_factor(angle, time);
            center + Vec2::from_angle(angle + rotation) * r
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    #[test]
    fn traits_stay_in_their_ranges() {
        let mut rng = Rng::new(11);
        for _ in 0..500 {
            let t = Traits::of(&Dna::random(&mut rng));
            assert!((7.0..=20.0).contains(&t.radius));
            assert!(t.lobes <= 7);
            assert!((5.0..=9.0).contains(&t.reading));
            assert!((18.0..=242.0).contains(&t.membrane));
            assert!((0.0..=360.0).contains(&t.hue));
            assert!((9.0..=14.0).contains(&t.fusion_rest));
            assert!((0.0..=0.85).contains(&t.stability));
            for i in 0..64 {
                let f = t.outline_factor(i as f32 / 64.0 * TAU, i as f32 * 0.1);
                assert!((0.3..=1.6).contains(&f), "outline factor {f}");
            }
        }
    }

    #[test]
    fn outline_surrounds_the_center() {
        let mut rng = Rng::new(12);
        let t = Traits::of(&Dna::random(&mut rng));
        let center = Vec2::new(10.0, -5.0);
        let points: Vec<Vec2> = t.outline(center, 0.3, 1.0, 0.0, 32).collect();
        assert_eq!(points.len(), 32);
        for p in points {
            let d = p.distance(center);
            assert!(d > t.radius * 0.29 && d < t.radius * 1.61);
        }
    }

    #[test]
    fn same_strand_same_body() {
        let mut rng = Rng::new(13);
        let dna = Dna::random(&mut rng);
        assert_eq!(Traits::of(&dna), Traits::of(&dna.clone()));
    }
}
