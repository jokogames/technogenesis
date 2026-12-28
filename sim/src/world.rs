//! The lab: a square of water where life forms drift, touch, fuse and get struck by rays.
//!
//! It advances in fixed steps, so the same seed and the same settings always grow the same lab
//! whatever the speed it is watched at.

use crate::dna::{Atom, Dna, FusionNotes, fuse};
use crate::life::{Around, DISSOLVE_TIME, Dying, Fate, GROWTH_TIME, LifeForm, LifeId};
use crate::params::Params;
use crate::rays::Ray;
use crate::rng::Rng;
use crate::traits::Traits;
use crate::water::Water;
use glam::Vec2;
use std::f32::consts::PI;

/// Seconds of lab time in one step.
pub const STEP: f32 = 1.0 / 60.0;

/// Side of the cells life forms are sorted into to find who touches whom: wider than any two
/// radii, so touching life forms are always in the same cell or neighboring ones.
const CELL: f32 = 48.0;

/// How different two random strands are on average, which a diversity of 1 means.
const RANDOM_DIFFERENCE: f32 = 0.51;

/// How quickly the water turns life forms about, in radians per square root of a second.
const JOSTLE: f32 = 0.5;
/// The rays' mutagenic power is given for a strand of this many atoms; a longer one takes more.
const RAY_SHARE: f32 = 1.0 / 54.0;
/// Chance that an atom a ray harms is torn out rather than swapped.
const TEAR_CHANCE: f32 = 0.4;
/// Atoms the warmest water shakes out of a strand each second, before stability.
const WARM_TEARS: f32 = 0.05;
/// Share of its atoms a dead life form leaves in the water.
const REMAINS: f32 = 0.35;
/// Steps between two looks for a loose atom to catch.
const CATCH_EVERY: u64 = 6;

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Born {
        id: LifeId,
        position: Vec2,
        parents: (LifeId, LifeId),
        notes: FusionNotes,
    },
    /// A ray swapped an atom of its strand.
    Mutated {
        id: LifeId,
        position: Vec2,
        site: usize,
    },
    /// A ray or the warmth tore an atom out of its strand.
    Torn {
        id: LifeId,
        position: Vec2,
        site: usize,
    },
    /// A loose atom took the place of a hole.
    Filled {
        id: LifeId,
        position: Vec2,
        site: usize,
    },
    Ruptured {
        id: LifeId,
        position: Vec2,
    },
    Faded {
        id: LifeId,
        position: Vec2,
    },
    Ray {
        id: u64,
    },
}

/// Everything that happened since the lab began.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Totals {
    pub births: u64,
    pub mutations: u64,
    pub torn: u64,
    pub filled: u64,
    pub ruptures: u64,
    pub fadings: u64,
    pub rays: u64,
}

/// A picture of the living population.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Census {
    pub population: usize,
    pub mean_generation: f32,
    pub max_generation: u32,
    /// How different the codes are, from 0 (all alike) to about 1 (as different as random ones).
    pub diversity: f32,
    pub mean_health: f32,
    pub mean_radius: f32,
    /// Mean length of the codes, in instructions.
    pub mean_length: f32,
    /// Holes in all the strands.
    pub holes: usize,
}

pub struct World {
    params: Params,
    rng: Rng,
    lives: Vec<LifeForm>,
    rays: Vec<Ray>,
    water: Water,
    time: f64,
    steps: u64,
    next_id: LifeId,
    next_ray: u64,
    totals: Totals,
    events: Vec<Event>,
    /// Reused from step to step: which life forms are in each cell.
    grid: Vec<Vec<usize>>,
    /// Reused too: where everyone is, for those who look around.
    others: Vec<Option<(Vec2, f32)>>,
}

impl World {
    pub fn new(params: Params) -> Self {
        let mut rng = Rng::new(params.seed);
        let mut world = Self {
            water: Water::new(params.arena * 0.5, &mut rng),
            rng,
            params,
            lives: Vec::new(),
            rays: Vec::new(),
            time: 0.0,
            steps: 0,
            next_id: 1,
            next_ray: 1,
            totals: Totals::default(),
            events: Vec::new(),
            grid: Vec::new(),
            others: Vec::new(),
        };
        world.populate();
        world
    }

    /// The first life forms: random strands spread over the square, of all ages, so they do not
    /// all fade at once.
    fn populate(&mut self) {
        let half = self.half();
        for _ in 0..self.params.initial_population {
            let dna = Dna::random(&mut self.rng);
            let mut position = Vec2::ZERO;
            for _ in 0..20 {
                let margin = half - 24.0;
                position = Vec2::new(
                    self.rng.range(-margin, margin),
                    self.rng.range(-margin, margin),
                );
                if self
                    .lives
                    .iter()
                    .all(|l| l.position.distance(position) > 44.0)
                {
                    break;
                }
            }
            let heading = self.rng.angle();
            let lifespan = Traits::of(&dna).lifespan * self.params.lifespan;
            let age = self
                .rng
                .range(GROWTH_TIME, (lifespan * 0.6).max(GROWTH_TIME));
            let mut life = LifeForm::grown(0, dna, position, heading, age);
            life.rest = self.rng.range(0.0, life.traits.fusion_rest);
            self.insert(life);
        }
    }

    pub fn params(&self) -> &Params {
        &self.params
    }

    /// New settings, from the next step on.
    pub fn set_params(&mut self, params: Params) {
        self.params = params;
    }

    /// Half the side of the square: it spans from minus this to this on both axes.
    pub fn half(&self) -> f32 {
        self.params.arena * 0.5
    }

    pub fn time(&self) -> f64 {
        self.time
    }

    pub fn lives(&self) -> &[LifeForm] {
        &self.lives
    }

    pub fn rays(&self) -> &[Ray] {
        &self.rays
    }

    pub fn water(&self) -> &Water {
        &self.water
    }

    pub fn totals(&self) -> Totals {
        self.totals
    }

    pub fn get(&self, id: LifeId) -> Option<&LifeForm> {
        self.lives.iter().find(|l| l.id == id)
    }

    /// Adds a life form, giving it the lab's next id; returns that id.
    pub fn insert(&mut self, mut life: LifeForm) -> LifeId {
        life.id = self.next_id;
        self.next_id += 1;
        let id = life.id;
        self.lives.push(life);
        id
    }

    /// Adds a ray, giving it the lab's next id.
    pub fn insert_ray(&mut self, mut ray: Ray) {
        ray.id = self.next_ray;
        self.next_ray += 1;
        self.totals.rays += 1;
        self.events.push(Event::Ray { id: ray.id });
        self.rays.push(ray);
    }

    /// What happened since the last call.
    pub fn drain_events(&mut self) -> std::vec::Drain<'_, Event> {
        self.events.drain(..)
    }

    /// The living life form under a point, if one is close enough.
    pub fn pick(&self, point: Vec2) -> Option<LifeId> {
        self.lives
            .iter()
            .filter(|l| l.is_alive())
            .map(|l| (l.id, l.position.distance(point) - l.radius() * 1.4 - 6.0))
            .filter(|(_, gap)| *gap <= 0.0)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(id, _)| id)
    }

    /// Runs the lab for at least this many seconds; returns the steps taken.
    pub fn run_for(&mut self, seconds: f32) -> u32 {
        let steps = (seconds / STEP).ceil() as u32;
        for _ in 0..steps {
            self.step();
        }
        steps
    }

    pub fn step(&mut self) {
        let dt = STEP;
        self.time += f64::from(dt);
        self.steps += 1;
        let half = self.half();
        self.water.step(dt, self.time, half);

        if self.rng.chance(self.params.ray_rate * dt) {
            let ray = Ray::random(0, half, &self.params, &mut self.rng);
            self.insert_ray(ray);
        }
        for ray in &mut self.rays {
            ray.age += dt;
        }
        self.rays.retain(|ray| !ray.is_over());

        self.live(dt, half);
        self.lives
            .retain(|l| l.dying.is_none_or(|d| d.elapsed < DISSOLVE_TIME));
        self.touch();
    }

    /// Each life form reads its code, moves, and takes what the water and the rays do to it.
    fn live(&mut self, dt: f32, half: f32) {
        let time = self.time as f32;
        self.others.clear();
        self.others.extend(
            self.lives
                .iter()
                .map(|l| l.is_alive().then(|| (l.position, l.radius()))),
        );
        let Self {
            params,
            rng,
            lives,
            rays,
            water,
            events,
            totals,
            others,
            steps,
            ..
        } = self;
        for (me, life) in lives.iter_mut().enumerate() {
            if let Some(dying) = &mut life.dying {
                dying.elapsed += dt;
                continue;
            }
            life.age += dt;
            life.rest -= dt;
            let warmth = water.warmth(life.position) * params.warmth;
            life.coast(dt);
            let mut around = Around {
                me,
                others,
                rays,
                water,
            };
            life.read(life.traits.reading * (0.7 + warmth) * dt, &mut around);

            life.heading += rng.signed() * JOSTLE * dt.sqrt() * 1.5;
            let speed = life.pace() * params.drift;
            life.position += Vec2::from_angle(life.heading) * speed * dt;
            life.rotation += life.traits.spin * dt;
            bounce(life, half);

            harm(
                life,
                warmth,
                rays,
                params,
                dt,
                time,
                rng,
                |life, site, atom, rng| {
                    let position = life.atom_position(site, time);
                    match atom {
                        Some(atom) => {
                            water.release(atom, position, rng);
                            totals.torn += 1;
                            events.push(Event::Torn {
                                id: life.id,
                                position,
                                site,
                            });
                        }
                        None => {
                            totals.mutations += 1;
                            events.push(Event::Mutated {
                                id: life.id,
                                position,
                                site,
                            });
                        }
                    }
                },
            );

            if (*steps + life.id).is_multiple_of(CATCH_EVERY)
                && life.dna.holes() > 0
                && let Some(loose) = water.take(life.position, life.radius())
                && let Some(site) = life.catch(loose.atom, loose.position, time)
            {
                totals.filled += 1;
                events.push(Event::Filled {
                    id: life.id,
                    position: life.atom_position(site, time),
                    site,
                });
            }

            if life.integrity <= 0.0 {
                life.integrity = 0.0;
                life.dying = Some(Dying {
                    fate: Fate::Ruptured,
                    elapsed: 0.0,
                });
                totals.ruptures += 1;
                events.push(Event::Ruptured {
                    id: life.id,
                    position: life.position,
                });
            } else if life.age > life.traits.lifespan * params.lifespan {
                life.dying = Some(Dying {
                    fate: Fate::Faded,
                    elapsed: 0.0,
                });
                totals.fadings += 1;
                events.push(Event::Faded {
                    id: life.id,
                    position: life.position,
                });
            }
            if !life.is_alive() {
                for (i, site) in life.dna.sites().iter().enumerate() {
                    if let Some(atom) = *site
                        && rng.chance(REMAINS)
                    {
                        water.release(atom, life.atom_position(i, time), rng);
                    }
                }
            }
        }
    }

    /// Life forms that touch push each other apart, and when both are ready, make a child.
    fn touch(&mut self) {
        let pairs = self.touching_pairs();
        let mut alive = self.lives.iter().filter(|l| l.is_alive()).count();
        let mut births = Vec::new();
        for (i, j) in pairs {
            let (a, b) = pair_mut(&mut self.lives, i, j);
            let delta = b.position - a.position;
            let distance = delta.length();
            let reach = a.radius() + b.radius();
            if distance >= reach {
                continue;
            }
            let normal = if distance > 1e-4 {
                delta / distance
            } else {
                Vec2::X
            };
            if a.can_fuse() && b.can_fuse() && alive < self.params.max_population as usize {
                let (dna, notes) = fuse(&a.dna, &b.dna, self.params.copy_error, &mut self.rng);
                let mut child =
                    LifeForm::new(0, dna, (a.position + b.position) * 0.5, self.rng.angle());
                child.generation = a.generation.max(b.generation) + 1;
                child.parents = Some((a.id, b.id));
                births.push((child, notes));
                a.rest = a.traits.fusion_rest * self.params.fusion_rest;
                b.rest = b.traits.fusion_rest * self.params.fusion_rest;
                alive += 1;
            }
            let push = (reach - distance) * 0.5;
            a.position -= normal * push;
            b.position += normal * push;
            a.heading = (-normal).to_angle() + self.rng.signed() * 0.6;
            b.heading = normal.to_angle() + self.rng.signed() * 0.6;
        }
        for (child, notes) in births {
            let position = child.position;
            let parents = child.parents.unwrap_or_default();
            let id = self.insert(child);
            self.totals.births += 1;
            self.events.push(Event::Born {
                id,
                position,
                parents,
                notes,
            });
        }
    }

    /// Pairs of living life forms close enough to maybe touch, each pair once.
    fn touching_pairs(&mut self) -> Vec<(usize, usize)> {
        let half = self.half();
        let cells = ((self.params.arena / CELL).ceil() as usize).max(1);
        self.grid.resize_with(cells * cells, Vec::new);
        self.grid.truncate(cells * cells);
        for bucket in &mut self.grid {
            bucket.clear();
        }
        let cell_of = |p: Vec2| {
            let x = (((p.x + half) / CELL) as usize).min(cells - 1);
            let y = (((p.y + half) / CELL) as usize).min(cells - 1);
            (x, y)
        };
        for (i, life) in self.lives.iter().enumerate() {
            if life.is_alive() {
                let (x, y) = cell_of(life.position);
                self.grid[y * cells + x].push(i);
            }
        }
        let mut pairs = Vec::new();
        for y in 0..cells {
            for x in 0..cells {
                let here = &self.grid[y * cells + x];
                for (k, &i) in here.iter().enumerate() {
                    for &j in &here[k + 1..] {
                        pairs.push((i, j));
                    }
                }
                // Each neighbor once: right, and the three cells of the row above.
                for (dx, dy) in [(1, 0), (-1, 1), (0, 1), (1, 1)] {
                    let (nx, ny) = (x as isize + dx, y as isize + dy);
                    if nx < 0 || ny < 0 || nx >= cells as isize || ny >= cells as isize {
                        continue;
                    }
                    let there = &self.grid[ny as usize * cells + nx as usize];
                    for &i in here {
                        for &j in there {
                            pairs.push((i, j));
                        }
                    }
                }
            }
        }
        pairs
    }

    pub fn census(&self) -> Census {
        let alive: Vec<&LifeForm> = self.lives.iter().filter(|l| l.is_alive()).collect();
        let population = alive.len();
        if population == 0 {
            return Census::default();
        }
        let n = population as f32;
        // Each against the one half the population away: seldom its sibling.
        let apart = (0..population)
            .map(|i| {
                let other = alive[(i + population / 2) % population];
                alive[i].dna.difference(&other.dna)
            })
            .sum::<f32>()
            / n;
        Census {
            population,
            mean_generation: alive.iter().map(|l| l.generation as f32).sum::<f32>() / n,
            max_generation: alive.iter().map(|l| l.generation).max().unwrap_or(0),
            diversity: apart / RANDOM_DIFFERENCE,
            mean_health: alive.iter().map(|l| l.health()).sum::<f32>() / n,
            mean_radius: alive.iter().map(|l| l.radius()).sum::<f32>() / n,
            mean_length: alive
                .iter()
                .map(|l| l.dna.instructions() as f32)
                .sum::<f32>()
                / n,
            holes: alive.iter().map(|l| l.dna.holes()).sum(),
        }
    }
}

/// What the rays and the warmth do to a membrane and to each atom, where it is. `tell` hears of
/// every atom harmed: which one, and the atom itself when it was torn out.
#[allow(clippy::too_many_arguments)]
fn harm(
    life: &mut LifeForm,
    warmth: f32,
    rays: &[Ray],
    params: &Params,
    dt: f32,
    time: f32,
    rng: &mut Rng,
    mut tell: impl FnMut(&LifeForm, usize, Option<Atom>, &mut Rng),
) {
    let exposure = 1.0 - life.traits.stability;
    if rng.chance(WARM_TEARS * warmth * exposure * dt) {
        let site = rng.below(life.fold.len());
        if let Some(atom) = life.dna.tear(site) {
            life.express();
            tell(life, site, Some(atom), rng);
        }
    }
    let radius = life.radius();
    for ray in rays {
        let intensity = ray.intensity();
        if intensity <= 0.0 || !ray.touches(life.position, radius) {
            continue;
        }
        life.integrity -= ray.strength * intensity * dt;
        let chance =
            params.ray_mutagen * ray.strength / 100.0 * intensity * exposure * RAY_SHARE * dt;
        for site in 0..life.fold.len() {
            if !rng.chance(chance) || !ray.touches(life.atom_position(site, time), 0.0) {
                continue;
            }
            if rng.chance(TEAR_CHANCE) {
                if let Some(atom) = life.dna.tear(site) {
                    life.express();
                    tell(life, site, Some(atom), rng);
                }
            } else if life.dna.swap(site, rng) {
                life.mutations += 1;
                life.express();
                tell(life, site, None, rng);
            }
        }
    }
}

/// Keeps a life form inside the square, turning it back from the wall it reached.
fn bounce(life: &mut LifeForm, half: f32) {
    let limit = (half - life.radius()).max(0.0);
    if life.position.x.abs() > limit {
        life.position.x = life.position.x.clamp(-limit, limit);
        life.heading = PI - life.heading;
    }
    if life.position.y.abs() > limit {
        life.position.y = life.position.y.clamp(-limit, limit);
        life.heading = -life.heading;
    }
}

/// Two different elements of a slice, both mutable.
fn pair_mut<T>(items: &mut [T], i: usize, j: usize) -> (&mut T, &mut T) {
    if i < j {
        let (left, right) = items.split_at_mut(j);
        (&mut left[i], &mut right[0])
    } else {
        let (left, right) = items.split_at_mut(i);
        (&mut right[0], &mut left[j])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::water::LooseAtom;

    fn empty_lab() -> World {
        World::new(Params {
            initial_population: 0,
            ray_rate: 0.0,
            ..Params::default()
        })
    }

    fn grown_life(seed: u64, position: Vec2) -> LifeForm {
        let mut rng = Rng::new(seed);
        let dna = Dna::random(&mut rng);
        let mut life = LifeForm::grown(0, dna, position, 0.0, GROWTH_TIME + 1.0);
        life.open = 1.0;
        life
    }

    fn band(width: f32, strength: f32, duration: f32) -> Ray {
        Ray {
            id: 0,
            origin: Vec2::ZERO,
            angle: 0.0,
            width,
            strength,
            duration,
            age: duration * 0.2,
        }
    }

    #[test]
    fn a_new_lab_holds_its_population() {
        let world = World::new(Params::default());
        assert_eq!(world.lives().len(), 100);
        let half = world.half();
        for life in world.lives() {
            assert!(life.position.x.abs() <= half && life.position.y.abs() <= half);
            assert!(life.is_grown());
        }
        let ids: std::collections::HashSet<_> = world.lives().iter().map(|l| l.id).collect();
        assert_eq!(ids.len(), 100);
    }

    #[test]
    fn the_same_seed_grows_the_same_lab() {
        let mut a = World::new(Params::default());
        let mut b = World::new(Params::default());
        a.run_for(20.0);
        b.run_for(20.0);
        assert_eq!(a.census(), b.census());
        assert_eq!(a.totals(), b.totals());
        let other = World::new(Params {
            seed: 2,
            ..Params::default()
        });
        assert_ne!(a.lives()[0].dna, other.lives()[0].dna);
    }

    #[test]
    fn touching_life_forms_make_a_child() {
        let mut world = empty_lab();
        let a = world.insert(grown_life(1, Vec2::new(0.0, 0.0)));
        let b = world.insert(grown_life(2, Vec2::new(5.0, 0.0)));
        world.step();
        assert_eq!(world.lives().len(), 3);
        let child = &world.lives()[2];
        assert_eq!(child.parents, Some((a, b)));
        assert_eq!(child.generation, 1);
        assert!(!child.is_grown());
        assert!(world.get(a).is_some_and(|l| l.rest > 0.0));
        let events: Vec<Event> = world.drain_events().collect();
        assert!(matches!(events[..], [Event::Born { parents, .. }] if parents == (a, b)));
        assert_eq!(world.totals().births, 1);
    }

    #[test]
    fn resting_or_crowded_life_forms_do_not_fuse() {
        let mut world = World::new(Params {
            initial_population: 0,
            ray_rate: 0.0,
            max_population: 2,
            ..Params::default()
        });
        world.insert(grown_life(1, Vec2::ZERO));
        world.insert(grown_life(2, Vec2::new(5.0, 0.0)));
        world.step();
        assert_eq!(world.lives().len(), 2);

        let mut world = empty_lab();
        let mut tired = grown_life(1, Vec2::ZERO);
        tired.rest = 10.0;
        world.insert(tired);
        world.insert(grown_life(2, Vec2::new(5.0, 0.0)));
        world.step();
        assert_eq!(world.lives().len(), 2);
        let gap = world.lives()[0]
            .position
            .distance(world.lives()[1].position);
        assert!(gap > 5.0, "they were pushed apart");
    }

    #[test]
    fn a_strong_ray_ruptures_then_dissolves() {
        let mut world = empty_lab();
        let id = world.insert(grown_life(3, Vec2::ZERO));
        world.insert_ray(Ray {
            id: 0,
            origin: Vec2::ZERO,
            angle: 0.0,
            width: 100.0,
            strength: 100_000.0,
            duration: 2.0,
            age: 0.5,
        });
        world.step();
        let life = world.get(id).expect("still dissolving");
        assert!(matches!(
            life.dying,
            Some(Dying {
                fate: Fate::Ruptured,
                ..
            })
        ));
        assert_eq!(world.totals().ruptures, 1);
        world.run_for(DISSOLVE_TIME + 0.1);
        assert!(world.get(id).is_none());
    }

    #[test]
    fn rays_harm_the_atoms_they_cross_and_no_other() {
        let mut world = World::new(Params {
            initial_population: 0,
            ray_rate: 0.0,
            ray_mutagen: 1e9,
            warmth: 0.0,
            drift: 0.0,
            ..Params::default()
        });
        let life = grown_life(4, Vec2::ZERO);
        let before = life.dna.clone();
        let id = world.insert(life);
        let width = 5.0;
        world.insert_ray(band(width, 0.1, 2.0));
        world.step();
        let time = world.time() as f32;
        let life = world.get(id).expect("alive");
        let mut touched = 0;
        for (i, (now, then)) in life.dna.sites().iter().zip(before.sites()).enumerate() {
            let crossed = life.atom_position(i, time).y.abs() < width * 0.5;
            assert_eq!(now != then, crossed, "atom {i}");
            touched += usize::from(crossed);
        }
        assert!(touched > 0 && touched < before.sites().len());
        let totals = world.totals();
        assert_eq!(totals.mutations + totals.torn, touched as u64);
        assert_eq!(totals.torn as usize, life.dna.holes());
        assert_eq!(world.water().loose().len(), life.dna.holes());
    }

    #[test]
    fn warm_water_shakes_atoms_out() {
        let torn = |warmth| {
            let mut world = World::new(Params {
                ray_rate: 0.0,
                warmth,
                ..Params::default()
            });
            world.run_for(40.0);
            world.totals().torn
        };
        assert_eq!(torn(0.0), 0);
        assert!(torn(4.0) > torn(1.0));
    }

    #[test]
    fn a_loose_atom_fills_a_hole() {
        let mut world = empty_lab();
        world.params.warmth = 0.0;
        let mut life = grown_life(4, Vec2::ZERO);
        life.dna.tear(7);
        let id = world.insert(life);
        world.water.put(LooseAtom {
            atom: Atom::G,
            position: Vec2::ZERO,
            velocity: Vec2::ZERO,
            age: 5.0,
        });
        world.run_for(0.2);
        let life = world.get(id).expect("alive");
        assert_eq!(life.dna.sites()[7], Some(Atom::G));
        assert_eq!(world.totals().filled, 1);
        assert!(world.water().loose().is_empty());
    }

    #[test]
    fn the_dead_leave_atoms() {
        let mut world = empty_lab();
        world.insert(grown_life(3, Vec2::ZERO));
        world.insert_ray(band(100.0, 100_000.0, 2.0));
        world.step();
        assert!(world.water().loose().len() > 5);
    }

    #[test]
    fn two_random_labs_strands_are_as_different_as_expected() {
        let world = World::new(Params {
            initial_population: 400,
            ..Params::default()
        });
        let diversity = world.census().diversity;
        assert!((0.9..1.1).contains(&diversity), "{diversity}");
    }

    #[test]
    fn the_water_can_shrink_and_grow_around_everyone() {
        let mut world = World::new(Params::default());
        for arena in [300.0, 3_000.0, 900.0] {
            let mut params = world.params().clone();
            params.arena = arena;
            world.set_params(params);
            world.run_for(3.0);
            for life in world.lives().iter().filter(|l| l.is_alive()) {
                assert!(life.position.abs().max_element() <= arena * 0.5 + 40.0);
            }
        }
    }

    #[test]
    fn old_age_fades() {
        let mut world = World::new(Params {
            initial_population: 0,
            ray_rate: 0.0,
            lifespan: 0.2,
            ..Params::default()
        });
        let id = world.insert(grown_life(5, Vec2::ZERO));
        world.run_for(50.0);
        assert!(world.get(id).is_none());
        assert_eq!(world.totals().fadings, 1);
    }

    #[test]
    fn walls_hold_everyone_in() {
        let mut world = World::new(Params {
            drift: 4.0,
            ..Params::default()
        });
        let half = world.half();
        for _ in 0..1_200 {
            world.step();
            for life in world.lives() {
                assert!(life.position.x.abs() <= half && life.position.y.abs() <= half);
            }
        }
    }

    #[test]
    fn the_lab_evolves() {
        let mut world = World::new(Params::default());
        world.run_for(120.0);
        let census = world.census();
        assert!(world.totals().births > 0);
        assert!(census.max_generation >= 1);
        assert!(census.population <= world.params().max_population as usize);
        assert!(census.diversity > 0.0 && census.diversity < 1.5);
    }

    #[test]
    fn picking_finds_the_life_form_under_the_point() {
        let mut world = empty_lab();
        let id = world.insert(grown_life(6, Vec2::new(100.0, 100.0)));
        assert_eq!(world.pick(Vec2::new(102.0, 99.0)), Some(id));
        assert_eq!(world.pick(Vec2::new(-200.0, 0.0)), None);
    }
}
