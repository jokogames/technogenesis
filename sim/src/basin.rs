//! The shape of the water, what happens at its edges, and how it flows.

use crate::rng::Rng;
use glam::{Vec2, vec2};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Shape {
    #[default]
    Square,
    Disc,
    Corridor,
    Ring,
    /// Two round pools and a narrow passage between them.
    Pools,
}

impl Shape {
    pub const ALL: [Shape; 5] = [
        Shape::Square,
        Shape::Disc,
        Shape::Corridor,
        Shape::Ring,
        Shape::Pools,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Shape::Square => "carré",
            Shape::Disc => "rond",
            Shape::Corridor => "couloir",
            Shape::Ring => "anneau",
            Shape::Pools => "bassins",
        }
    }

    pub fn label_en(self) -> &'static str {
        match self {
            Shape::Square => "square",
            Shape::Disc => "round",
            Shape::Corridor => "corridor",
            Shape::Ring => "ring",
            Shape::Pools => "pools",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Current {
    #[default]
    Calm,
    /// From left to right.
    Stream,
    Whirl,
}

impl Current {
    pub const ALL: [Current; 3] = [Current::Calm, Current::Stream, Current::Whirl];

    pub fn label(self) -> &'static str {
        match self {
            Current::Calm => "calme",
            Current::Stream => "traverse",
            Current::Whirl => "tourne",
        }
    }

    pub fn label_en(self) -> &'static str {
        match self {
            Current::Calm => "calm",
            Current::Stream => "stream",
            Current::Whirl => "whirl",
        }
    }
}

/// Fastest flow, in lab units per second.
const FLOW: f32 = 14.0;
/// Of the half side: half the height of the corridor.
const CORRIDOR: f32 = 0.28;
/// Of the half side: the middle of the ring, and half its width.
const RING: (f32, f32) = (0.7, 0.3);
/// Of the half side: a pool's radius, and half the height of the passage.
const POOL: f32 = 0.48;
const PASSAGE: f32 = 0.09;

/// The water's outline: everything fits in the square from minus `half` to `half`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Basin {
    pub shape: Shape,
    /// Out on one side, in on the other. Only straight sides can: the square's four, the
    /// corridor's two ends.
    pub endless: bool,
    pub current: Current,
    pub half: f32,
}

fn box_distance(p: Vec2, size: Vec2) -> f32 {
    let q = p.abs() - size;
    q.max(Vec2::ZERO).length() + q.max_element().min(0.0)
}

impl Basin {
    /// How far a point is from the edge: negative inside.
    pub fn distance(&self, p: Vec2) -> f32 {
        let half = self.half;
        match self.shape {
            Shape::Square => box_distance(p, Vec2::splat(half)),
            Shape::Disc => p.length() - half,
            Shape::Corridor => box_distance(p, vec2(half, half * CORRIDOR)),
            Shape::Ring => (p.length() - half * RING.0).abs() - half * RING.1,
            Shape::Pools => {
                let pool = vec2(p.x.abs() - half * (1.0 - POOL), p.y).length() - half * POOL;
                pool.min(box_distance(p, vec2(half * 0.3, half * PASSAGE)))
            }
        }
    }

    /// The way out of the water from a point.
    fn outward(&self, p: Vec2) -> Vec2 {
        let e = 0.05;
        vec2(
            self.distance(p + vec2(e, 0.0)) - self.distance(p - vec2(e, 0.0)),
            self.distance(p + vec2(0.0, e)) - self.distance(p - vec2(0.0, e)),
        )
        .normalize_or(Vec2::X)
    }

    /// Whether going out on x, then on y, comes back in on the other side.
    pub fn wraps(&self) -> (bool, bool) {
        match self.shape {
            Shape::Square => (self.endless, self.endless),
            Shape::Corridor => (self.endless, false),
            _ => (false, false),
        }
    }

    /// Keeps a disc in the water. Returns where it now is, and which way the wall it met pushes
    /// it back, if it met one.
    pub fn hold(&self, mut p: Vec2, radius: f32) -> (Vec2, Option<Vec2>) {
        let (across, up) = self.wraps();
        let side = self.half * 2.0;
        if across {
            p.x = (p.x + self.half).rem_euclid(side) - self.half;
        }
        if up {
            p.y = (p.y + self.half).rem_euclid(side) - self.half;
        }
        let mut wall = None;
        // A corner takes a few rounds.
        for _ in 0..4 {
            // Where the water wraps, there is no wall: only the other axis counts.
            let q = vec2(if across { 0.0 } else { p.x }, if up { 0.0 } else { p.y });
            let deep = self.distance(q) + radius;
            if (across && up) || deep <= 0.0 {
                break;
            }
            let outward = self.outward(q);
            p -= outward * (deep + 0.01);
            wall = Some(-outward);
        }
        (p, wall)
    }

    /// Whether a point is this close to a wall.
    pub fn near_wall(&self, p: Vec2, reach: f32) -> bool {
        let (across, up) = self.wraps();
        let q = vec2(if across { 0.0 } else { p.x }, if up { 0.0 } else { p.y });
        !(across && up) && self.distance(q) > -reach
    }

    /// How the water flows at a point.
    pub fn flow(&self, p: Vec2) -> Vec2 {
        match self.current {
            Current::Calm => Vec2::ZERO,
            Current::Stream => Vec2::X * FLOW,
            // Each pool has its own.
            Current::Whirl if self.shape == Shape::Pools => {
                let center = vec2(self.half * (1.0 - POOL) * p.x.signum(), 0.0);
                (p - center).perp() / (self.half * POOL) * FLOW
            }
            Current::Whirl => p.perp() / self.half * FLOW,
        }
    }

    /// A place in the water, `margin` from its edge when there is room.
    pub fn place(&self, margin: f32, rng: &mut Rng) -> Vec2 {
        let mut p = Vec2::ZERO;
        for _ in 0..60 {
            p = vec2(rng.signed(), rng.signed()) * self.half;
            if self.distance(p) < -margin {
                return p;
            }
        }
        self.hold(p, 0.0).0
    }

    /// The edges, as closed lines.
    pub fn outline(&self) -> Vec<Vec<Vec2>> {
        let half = self.half;
        let rectangle = |s: Vec2| vec![vec2(-s.x, -s.y), vec2(s.x, -s.y), s, vec2(-s.x, s.y)];
        let circle = |radius: f32| -> Vec<Vec2> {
            (0..128)
                .map(|k| Vec2::from_angle(k as f32 / 128.0 * TAU) * radius)
                .collect()
        };
        match self.shape {
            Shape::Square => vec![rectangle(Vec2::splat(half))],
            Shape::Corridor => vec![rectangle(vec2(half, half * CORRIDOR))],
            Shape::Disc => vec![circle(half)],
            Shape::Ring => vec![
                circle(half * (RING.0 + RING.1)),
                circle(half * (RING.0 - RING.1)),
            ],
            Shape::Pools => {
                // Round the right pool from the passage's top corner back to its bottom one.
                let radius = half * POOL;
                let opening = (PASSAGE / POOL).asin();
                let right: Vec<Vec2> = (0..=96)
                    .map(|k| {
                        let turn = -(TAU / 2.0 - opening) + (TAU - 2.0 * opening) * k as f32 / 96.0;
                        vec2(half * (1.0 - POOL), 0.0) + Vec2::from_angle(turn) * radius
                    })
                    .collect();
                let left = right.iter().map(|p| -*p);
                vec![right.iter().copied().chain(left).collect()]
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn basins() -> Vec<Basin> {
        let mut all = Vec::new();
        for shape in Shape::ALL {
            for endless in [false, true] {
                all.push(Basin {
                    shape,
                    endless,
                    current: Current::Calm,
                    half: 450.0,
                });
            }
        }
        all
    }

    #[test]
    fn everything_stays_in_the_water() {
        let mut rng = Rng::new(5);
        for basin in basins() {
            for _ in 0..400 {
                let p = vec2(rng.signed(), rng.signed()) * 460.0;
                let (held, _) = basin.hold(p, 12.0);
                assert!(basin.distance(held) <= 0.1, "{basin:?} {p} {held}");
                assert!(basin.distance(basin.place(20.0, &mut rng)) <= 0.0);
            }
        }
    }

    #[test]
    fn endless_water_comes_round() {
        let mut basin = basins()[1];
        assert_eq!(
            basin.hold(vec2(451.0, 0.0), 10.0),
            (vec2(-449.0, 0.0), None)
        );
        basin.shape = Shape::Corridor;
        let (p, wall) = basin.hold(vec2(451.0, 300.0), 10.0);
        assert!(p.x < 0.0 && p.y < 450.0 * CORRIDOR);
        assert!(wall.is_some_and(|w| w.y < -0.9));
    }

    #[test]
    fn the_outline_is_where_the_water_ends() {
        for basin in basins() {
            for p in basin.outline().concat() {
                assert!(basin.distance(p).abs() < 1.0, "{:?} {p}", basin.shape);
            }
        }
    }

    #[test]
    fn the_whirl_turns_and_the_stream_crosses() {
        let mut basin = basins()[0];
        assert_eq!(basin.flow(vec2(3.0, 4.0)), Vec2::ZERO);
        basin.current = Current::Stream;
        assert!(basin.flow(vec2(3.0, 4.0)).x > 0.0);
        basin.current = Current::Whirl;
        assert!(basin.flow(vec2(300.0, 0.0)).y > 0.0 && basin.flow(vec2(0.0, 300.0)).x < 0.0);
    }
}
