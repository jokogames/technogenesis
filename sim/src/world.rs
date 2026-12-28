//! The lab: water where life forms drift, eat, touch, make children and get struck by rays.
//!
//! It advances in fixed steps, so the same seed and the same settings always grow the same lab
//! whatever the speed it is watched at. Everything that grows takes its atoms from something else:
//! only rays destroy some, and only the warm spots bring new ones, up to a limit.

use crate::ancestors::ancestor;
use crate::basin::Basin;
use crate::cell::{PLATES, SIDES, Stock, plate_angle, plate_at};
use crate::code::{ATOMS_PER_INSTRUCTION, Op, copies_itself};
use crate::dna::{Atom, Dna, FusionNotes, fuse};
use crate::life::{DISSOLVE_TIME, Dying, Fate, LifeForm, LifeId};
use crate::params::Params;
use crate::rays::Ray;
use crate::rng::Rng;
use crate::water::{Piece, Water};
use glam::Vec2;
use std::f32::consts::PI;

/// Seconds of lab time in one step.
pub const STEP: f32 = 1.0 / 60.0;

/// Side of the cells life forms are sorted into to find who touches whom: wider than any two
/// radii, so touching life forms are always in the same cell or neighboring ones.
const CELL: f32 = 48.0;

/// How different two random strands are on average, which a diversity of 1 means.
const RANDOM_DIFFERENCE: f32 = 0.51;

/// How quickly the water turns life forms about, in radians per square root of a second...
const JOSTLE: f32 = 0.5;
/// ...and pushes them, in lab units.
const SHOVE: f32 = 4.0;
/// How hard a wall turns away who leans on it, in radians per second, each second.
const WALL_TURN: f32 = 5.0;
/// The rays' mutagenic power is given for a strand of this many atoms; a longer one takes more.
const RAY_SHARE: f32 = 1.0 / 54.0;
/// Chance that an atom a ray harms is torn out rather than swapped.
const TEAR_CHANCE: f32 = 0.4;
/// Atoms the warmest water shakes out of a strand each second, before stability.
const WARM_TEARS: f32 = 0.05;
/// Steps between two times the same life form feels what is around, and is fed.
const FEEL_EVERY: u64 = 6;
/// How far from a ray's edge light is felt.
const GLARE: f32 = 50.0;
/// How bright the sun is for those that feel it, at noon, compared to a ray.
const SUN: f32 = 0.35;
/// How close another membrane, or a wall, is felt as a touch.
const FEELER: f32 = 6.0;

/// What a life form of a new lab has in stock, of each kind of atom.
const FIRST_STOCK: u16 = 14;
/// Chance each second that a spent atom charges: in the warmest water, at noon, in the brightest ray.
const WARM_POWER: f32 = 0.05;
const SUN_POWER: f32 = 0.006;
const RAY_POWER: f32 = 0.5;
/// Share of a ray's strength that wears a membrane: its plates break one by one.
const RAY_WEAR: f32 = 0.45;
/// Loose atoms a ray of strength 100 destroys each second, for each one it crosses.
const RAY_RUIN: f32 = 0.6;
/// Instructions in the pieces a strand breaks into at death, at least and at most.
const SHARDS: (usize, usize) = (3, 6);
/// Membrane that gives way each second without energy, and how much faster chains fall apart.
const UNBOUND: f32 = 5.0;
const UNBOUND_CHAINS: f32 = 12.0;
/// Copy errors in the warmest water, relative to cold water.
const WARM_ERRORS: f32 = 3.0;
/// Membrane worn away each second by itself.
const DECAY: f32 = 0.3;
/// Holes of the strand filled from the stock, each second.
const FILL_RATE: f32 = 0.25;
/// Atoms that fall off the end of a chain by themselves, each second.
const CHAIN_WEAR: f32 = 0.025;
/// Atoms a ray of strength 100 breaks off a chain each second.
const CHAIN_BREAK: f32 = 1.5;
/// Share of what each parent has in stock that goes to the child, once its strand is paid for.
const DOWRY: u16 = 4;
/// How far beyond its end a chain grips, for each T.
const GRIP: f32 = 3.0;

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
    /// An atom of the stock took the place of a hole.
    Filled {
        id: LifeId,
        position: Vec2,
        site: usize,
    },
    Ruptured {
        id: LifeId,
        position: Vec2,
    },
    Crumbled {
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
    /// Children of two, and of one that split.
    pub births: u64,
    pub divisions: u64,
    /// Pieces of code that got into a cell.
    pub taken_in: u64,
    /// Atoms the rays destroyed, and new ones.
    pub destroyed: u64,
    pub welled_up: u64,
    pub mutations: u64,
    pub torn: u64,
    pub filled: u64,
    pub ruptures: u64,
    pub crumbled: u64,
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
    /// Mean atoms in stock, and mean atoms in chains.
    pub mean_stock: f32,
    pub mean_links: f32,
    /// Atoms of each kind in all the chains.
    pub links: [u32; 4],
    /// Mean energy in the cells, and spent atoms in the water.
    pub mean_energy: f32,
    pub spent: usize,
    /// Mean speed, in lab units per second.
    pub mean_speed: f32,
    /// Messengers in all the cells.
    pub messengers: usize,
    /// Pieces of code in the water.
    pub pieces: usize,
    /// Pieces of code that copy themselves whole, in the cells and in the water.
    pub viruses: usize,
    pub loose: usize,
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

    /// The first life forms, spread over the water: half from the strands written by hand, half
    /// from strands drawn at random. Then the loose atoms.
    fn populate(&mut self) {
        let basin = self.params.basin();
        for k in 0..self.params.initial_population as usize {
            let dna = if k % 2 == 0 {
                ancestor(k / 2)
            } else {
                Dna::random(&mut self.rng)
            };
            let mut position = Vec2::ZERO;
            for _ in 0..20 {
                position = basin.place(24.0, &mut self.rng);
                let free = |l: &LifeForm| l.position.distance(position) > 44.0;
                if self.lives.iter().all(free) {
                    break;
                }
            }
            let turn = self.rng.angle();
            let mut life = LifeForm::grown(0, dna, [FIRST_STOCK; 4], position, turn);
            life.rest = self.rng.range(0.0, life.traits.fusion_rest);
            // Not all as fresh, so that they do not all end at once.
            for _ in 0..self.rng.below(8) {
                life.cell.wall[self.rng.below(PLATES)] = None;
            }
            self.insert(life);
        }
        for k in 0..self.params.atoms as usize {
            let position = basin.place(0.0, &mut self.rng);
            self.water.sow(Atom::from_index(k), position, &mut self.rng);
        }
        self.water.count(basin.half);
    }

    pub fn params(&self) -> &Params {
        &self.params
    }

    /// New settings, from the next step on.
    pub fn set_params(&mut self, params: Params) {
        self.params = params;
    }

    /// Half the width of the water: it spans at most from minus this to this on both axes.
    pub fn half(&self) -> f32 {
        self.params.arena * 0.5
    }

    pub fn daylight(&self) -> f32 {
        self.params.daylight(self.time)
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

    /// Every atom of the lab, of each kind.
    pub fn atoms(&self) -> [usize; 4] {
        let mut all = self.water.atoms();
        for life in self.lives.iter().filter(|l| l.is_alive()) {
            for (sum, n) in all.iter_mut().zip(life.atoms()) {
                *sum += usize::from(n);
            }
        }
        all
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
        let basin = self.params.basin();
        self.water.step(dt, self.time, &basin);

        if self.rng.chance(self.params.ray_rate * dt) {
            let ray = Ray::random(0, basin.half, &self.params, &mut self.rng);
            self.insert_ray(ray);
        }
        for ray in &mut self.rays {
            ray.age += dt;
        }
        self.rays.retain(|ray| !ray.is_over());

        self.live(dt);
        self.lives
            .retain(|l| l.dying.is_none_or(|d| d.elapsed < DISSOLVE_TIME));
        self.touch();
        if self.steps.is_multiple_of(FEEL_EVERY) {
            self.feed();
            self.shine();
            self.divide();
            self.water.count(basin.half);
        }
        if self.steps.is_multiple_of(60) {
            self.well_up(&basin);
        }
    }

    /// Each life form feels, reads its code, moves, wears out, and takes what the rays do to it.
    fn live(&mut self, dt: f32) {
        let time = self.time as f32;
        let basin = self.params.basin();
        let sun = self.daylight() * SUN;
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
            life.since_ray += dt;

            if (*steps + life.id).is_multiple_of(FEEL_EVERY) {
                for side in 0..SIDES {
                    let chain = &life.cell.chains[side];
                    if chain.count(Atom::C) == 0 {
                        continue;
                    }
                    let end = life.chain_end(side);
                    let signal = match chain.tune {
                        Atom::A => water.food(end),
                        Atom::C => light(rays, end).max(sun),
                        Atom::G => (water.warmth(end) * params.warmth).min(1.0),
                        Atom::T => {
                            let touched = basin.near_wall(end, FEELER)
                                || others.iter().enumerate().any(|(i, other)| {
                                    i != me
                                        && other.is_some_and(|(center, radius)| {
                                            center.distance(end) < radius + FEELER
                                        })
                                });
                            if touched { 1.0 } else { 0.0 }
                        }
                    };
                    life.cell.chains[side].signal = signal;
                }
            }

            let warmth = water.warmth(life.position) * params.warmth;
            let reading = life.traits.reading * (0.7 + warmth) * dt;
            let errors = params.copy_error * (1.0 + (WARM_ERRORS - 1.0) * warmth);
            life.cell
                .step(dt, reading, errors, &life.dna, &life.fold, rng);
            for messenger in std::mem::take(&mut life.cell.leaving) {
                let out = messenger.at.normalize_or(Vec2::X) * 1.3;
                water.shed(messenger.code, life.place(out), rng);
            }

            life.turning += rng.signed() * JOSTLE * dt.sqrt() * 1.5;
            life.velocity += Vec2::new(rng.signed(), rng.signed()) * SHOVE * dt.sqrt();
            life.swim(
                dt,
                params.drift,
                params.thickness,
                basin.flow(life.position),
            );
            let (position, wall) = basin.hold(life.position, life.radius());
            life.position = position;
            if let Some(wall) = wall {
                life.velocity -= wall * life.velocity.dot(wall).min(0.0);
                // Its front slides along the wall, and comes round.
                let front = Vec2::from_angle(life.rotation);
                life.turning += front.perp_dot(wall) * WALL_TURN * dt;
            }

            wear(life, params.wear, dt, water, rng);
            if life.dna.holes() > 0
                && rng.chance(FILL_RATE * dt)
                && let Some(atom) = life.cell.take_any(None, rng)
                && let Some(site) = life.dna.sites().iter().position(Option::is_none)
            {
                life.dna.fill(site, atom);
                life.express();
                totals.filled += 1;
                events.push(Event::Filled {
                    id: life.id,
                    position: life.atom_position(site, time),
                    site,
                });
            }
            harm(
                life,
                warmth,
                rays,
                params,
                dt,
                time,
                water,
                rng,
                |life, site, atom, water, rng| {
                    let position = life.atom_position(site, time);
                    let id = life.id;
                    match atom {
                        Some(atom) => {
                            water.release(atom, false, position, rng);
                            totals.torn += 1;
                            events.push(Event::Torn { id, position, site });
                        }
                        None => {
                            totals.mutations += 1;
                            events.push(Event::Mutated { id, position, site });
                        }
                    }
                },
            );
            break_chains(life, rays, dt, water, rng);

            if life.is_open() {
                let fate = life.fate();
                let (id, position) = (life.id, life.position);
                match fate {
                    Fate::Ruptured => {
                        totals.ruptures += 1;
                        events.push(Event::Ruptured { id, position });
                    }
                    Fate::Crumbled => {
                        totals.crumbled += 1;
                        events.push(Event::Crumbled { id, position });
                    }
                }
                // Everything goes back to the water; only the stock still holds energy.
                shatter(life, time, water, rng);
                let mut charged = life.cell.charged;
                for (atom, n) in Atom::ALL.into_iter().zip(life.cell.atoms()) {
                    for _ in 0..n {
                        let inside = Vec2::from_angle(rng.angle()) * rng.f32();
                        water.release(atom, charged > 0, life.place(inside), rng);
                        charged = charged.saturating_sub(1);
                    }
                }
                life.dying = Some(Dying { fate, elapsed: 0.0 });
            }
        }
    }

    /// Warmth, the sun and the rays charge the spent atoms of the water: the only way energy comes
    /// into the lab.
    fn shine(&mut self) {
        let seconds = STEP * FEEL_EVERY as f32 * self.params.power;
        let sun = self.daylight() * SUN_POWER;
        let warm = WARM_POWER * self.params.warmth;
        let Self {
            water, rays, rng, ..
        } = self;
        water.charge(
            |place, warmth| (warm * warmth + sun + RAY_POWER * light(rays, place)) * seconds,
            rng,
        );
        let dt = STEP * FEEL_EVERY as f32;
        self.totals.destroyed += water.destroy(
            |place| {
                let crossed = rays.iter().filter(|ray| ray.touches(place, 0.0));
                crossed
                    .map(|ray| RAY_RUIN * ray.strength / 100.0 * ray.intensity() * dt)
                    .sum()
            },
            rng,
        );
    }

    /// A second's worth of new atoms from the warm spots, if the lab has room for them.
    fn well_up(&mut self, basin: &Basin) {
        let all: usize = self.atoms().iter().sum();
        let springs = self.params.springs;
        let new = springs as usize + usize::from(self.rng.chance(springs.fract()));
        let room = (self.params.max_atoms as usize).saturating_sub(all);
        for _ in 0..new.min(room) {
            self.water.well_up(basin, &mut self.rng);
            self.totals.welled_up += 1;
        }
    }

    /// Cells whose daughter strand is whole split in two, if they have the atoms for it.
    fn divide(&mut self) {
        let mut alive = self.lives.iter().filter(|l| l.is_alive()).count();
        let mut children = Vec::new();
        for life in &mut self.lives {
            if alive >= self.params.max_population as usize {
                break;
            }
            if !life.is_alive() || !life.is_grown() {
                continue;
            }
            let Some((dna, notes, cell)) = life.cell.split(&mut self.rng) else {
                continue;
            };
            let behind = -Vec2::from_angle(life.rotation);
            let position = life.position + behind * life.radius() * 0.8;
            let turn = life.rotation + PI;
            let mut child = LifeForm::new(0, dna, [0; 4], position, turn);
            child.cell = cell;
            child.velocity = life.velocity + behind * 12.0;
            child.generation = life.generation + 1;
            child.parents = Some((life.id, life.id));
            children.push((child, notes));
            alive += 1;
        }
        self.totals.divisions += children.len() as u64;
        self.bear(children);
    }

    fn bear(&mut self, children: Vec<(LifeForm, FusionNotes)>) {
        for (child, notes) in children {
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

    /// Loose atoms that touch a body, or come within a grip, go into its stock if there is room.
    /// Uses the cells `touch` just sorted life forms into.
    fn feed(&mut self) {
        let half = self.half();
        let Self {
            water,
            lives,
            grid,
            rng,
            totals,
            ..
        } = self;
        let cells = (grid.len() as f32).sqrt().round() as usize;
        let along = |v: f32| (((v + half) / CELL) as usize).min(cells - 1);
        water.offer(|loose| {
            let (x, y) = (along(loose.position.x), along(loose.position.y));
            for cy in y.saturating_sub(1)..=(y + 1).min(cells - 1) {
                for cx in x.saturating_sub(1)..=(x + 1).min(cells - 1) {
                    for &i in &grid[cy * cells + cx] {
                        let life = &mut lives[i];
                        let kind = loose.atom.index();
                        let room = life.cell.stock[kind] < life.traits.room;
                        let all: u16 = life.cell.stock.iter().sum();
                        // No room: it still takes the energy, if one it holds is spent.
                        let drains = loose.charged && life.cell.charged < all;
                        if !(room || drains) || !reaches(life, loose.position) {
                            continue;
                        }
                        life.cell.charged += u16::from(loose.charged);
                        if room {
                            life.cell.put(loose.atom);
                            return true;
                        }
                        loose.charged = false;
                    }
                }
            }
            false
        });
        // A piece of code gets in through a hole, or where a chain grips it.
        let enters = |piece: &Piece| {
            let (x, y) = (along(piece.position.x), along(piece.position.y));
            for cy in y.saturating_sub(1)..=(y + 1).min(cells - 1) {
                for cx in x.saturating_sub(1)..=(x + 1).min(cells - 1) {
                    for &i in &grid[cy * cells + cx] {
                        let life = &mut lives[i];
                        if !reaches(life, piece.position) {
                            continue;
                        }
                        let away = piece.position - life.position;
                        let local = Vec2::from_angle(-life.rotation).rotate(away) / life.radius();
                        let gripped = local.length() > 1.0;
                        let hole = life.cell.wall[plate_at(local)].is_none();
                        if (gripped || hole) && life.cell.receive(&piece.code, local) {
                            totals.taken_in += 1;
                            return true;
                        }
                    }
                }
            }
            false
        };
        water.offer_pieces(enters, rng);
    }

    /// Life forms that touch push each other apart, and when both are ready and have the atoms
    /// for it, make a child.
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
                let warmth = self.water.warmth(a.position) * self.params.warmth;
                let errors = self.params.copy_error * (1.0 + (WARM_ERRORS - 1.0) * warmth);
                let (dna, notes) = fuse(&a.dna, &b.dna, errors, &mut self.rng);
                if let Some((stock, wall, charged, energy)) = endow(a, b, &dna, &mut self.rng) {
                    let middle = (a.position + b.position) * 0.5;
                    let mut child = LifeForm::new(0, dna, stock, middle, self.rng.angle());
                    child.cell.wall = wall;
                    child.cell.charged = charged;
                    child.cell.energy = energy;
                    child.generation = a.generation.max(b.generation) + 1;
                    child.parents = Some((a.id, b.id));
                    births.push((child, notes));
                    a.rest = a.traits.fusion_rest * self.params.fusion_rest;
                    b.rest = b.traits.fusion_rest * self.params.fusion_rest;
                    alive += 1;
                }
            }
            let push = (reach - distance) * 0.5;
            a.position -= normal * push;
            b.position += normal * push;
            let closing = (a.velocity - b.velocity).dot(normal).max(0.0);
            a.velocity -= normal * closing;
            b.velocity += normal * closing;
        }
        self.bear(births);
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
            mean_stock: alive
                .iter()
                .map(|l| l.cell.stock.iter().map(|&s| f32::from(s)).sum::<f32>())
                .sum::<f32>()
                / n,
            links: Atom::ALL.map(|atom| {
                let chains = alive.iter().flat_map(|l| &l.cell.chains);
                chains.map(|c| c.count(atom) as u32).sum()
            }),
            mean_energy: alive.iter().map(|l| l.cell.energy).sum::<f32>() / n,
            spent: self.water.loose().iter().filter(|l| !l.charged).count(),
            mean_links: alive
                .iter()
                .flat_map(|l| &l.cell.chains)
                .map(|c| c.atoms.len() as f32)
                .sum::<f32>()
                / n,
            mean_speed: alive.iter().map(|l| l.velocity.length()).sum::<f32>() / n,
            messengers: alive.iter().map(|l| l.cell.messengers.len()).sum(),
            pieces: self.water.pieces().len(),
            viruses: {
                let inside = alive.iter().flat_map(|l| &l.cell.messengers);
                let outside = self.water.pieces().iter().map(|p| &p.code);
                let all = inside.map(|m| &m.code).chain(outside);
                all.filter(|code| copies_itself(code)).count()
            },
            loose: self.water.loose().len(),
        }
    }
}

/// How bright the rays are at a point, from 0 to 1.
fn light(rays: &[Ray], point: Vec2) -> f32 {
    rays.iter()
        .map(|ray| {
            let gap = (ray.distance_to(point) - ray.width * 0.5).max(0.0);
            ray.intensity() * (1.0 - gap / GLARE).max(0.0)
        })
        .fold(0.0, f32::max)
}

/// Whether an atom here touches the body, or the grip of a chain.
fn reaches(life: &LifeForm, point: Vec2) -> bool {
    let radius = life.radius();
    let away = point.distance_squared(life.position);
    if away < radius * radius {
        return true;
    }
    (0..SIDES).any(|side| {
        let grips = life.cell.chains[side].count(Atom::T);
        grips > 0 && point.distance(life.chain_end(side)) < 4.0 + GRIP * grips as f32
    })
}

/// Takes the child's strand and membrane from what both parents have in stock, and a share of the
/// rest to start with; returns that share, the membrane, how many of its atoms are charged and
/// some energy; `None`, and nothing taken, when they lack atoms.
fn endow(
    a: &mut LifeForm,
    b: &mut LifeForm,
    dna: &Dna,
    rng: &mut Rng,
) -> Option<(Stock, [Option<Atom>; PLATES], u16, f32)> {
    let need = dna.composition().map(|n| n as u16);
    let before = a.cell.stock.iter().chain(&b.cell.stock).sum::<u16>();
    let charged = a.cell.charged + b.cell.charged;
    let (from_a, from_b) = (&mut a.cell.stock, &mut b.cell.stock);
    let enough = before >= need.iter().sum::<u16>() + PLATES as u16;
    if !enough || (0..4).any(|k| from_a[k] + from_b[k] < need[k]) {
        return None;
    }
    for k in 0..4 {
        // Each pays half, or what it has.
        let half = (need[k] / 2).min(from_a[k]);
        let paid_by_b = (need[k] - half).min(from_b[k]);
        from_b[k] -= paid_by_b;
        from_a[k] -= need[k] - paid_by_b;
    }
    let mut wall = [None; PLATES];
    for (k, plate) in wall.iter_mut().enumerate() {
        let (first, second) = if k % 2 == 0 {
            (&mut *a, &mut *b)
        } else {
            (&mut *b, &mut *a)
        };
        let atom = first.cell.take_any(None, rng);
        *plate = atom.or_else(|| second.cell.take_any(None, rng));
    }
    let mut stock = [0; 4];
    for parent in [&mut *a, &mut *b] {
        for (given, have) in stock.iter_mut().zip(&mut parent.cell.stock) {
            let share = *have / DOWRY;
            *have -= share;
            *given += share;
        }
    }
    // Charged atoms are shared like the others.
    let share = f32::from(charged) / f32::from(before.max(1));
    let of = |stock: &Stock| (f32::from(stock.iter().sum::<u16>()) * share) as u16;
    a.cell.charged = of(&a.cell.stock);
    b.cell.charged = of(&b.cell.stock);
    let mut energy = 0.0;
    for parent in [a, b] {
        let given = parent.cell.energy / f32::from(DOWRY);
        parent.cell.spend(given);
        energy += given;
    }
    Some((stock, wall, of(&stock), energy))
}

/// Harm to the membrane, that breaks plates off, anywhere or where a ray crosses it. Their atoms go
/// to the water.
fn crack(life: &mut LifeForm, harm: f32, ray: Option<&Ray>, water: &mut Water, rng: &mut Rng) {
    life.strain += harm * PLATES as f32 / life.traits.membrane;
    while life.strain >= 1.0 {
        life.strain -= 1.0;
        let place = |plate: usize| life.place(Vec2::from_angle(plate_angle(plate)));
        let crossed = |plate: usize| ray.is_none_or(|ray| ray.touches(place(plate), 0.0));
        let left: Vec<usize> = (0..PLATES)
            .filter(|&plate| life.cell.wall[plate].is_some() && crossed(plate))
            .collect();
        if left.is_empty() {
            life.strain = 0.0;
            return;
        }
        let plate = left[rng.below(left.len())];
        let at = place(plate);
        if let Some(atom) = life.cell.wall[plate].take() {
            water.release(atom, false, at, rng);
        }
    }
}

/// The strand of the dead, and the daughter strand it was making: the first breaks into pieces that
/// can still be read, except around its holes; the second comes apart.
fn shatter(life: &mut LifeForm, time: f32, water: &mut Water, rng: &mut Rng) {
    let mut run: Vec<Op> = Vec::new();
    let mut wanted = SHARDS.0;
    let mut place = life.position;
    for at in 0..life.dna.instructions() {
        let first = at * ATOMS_PER_INSTRUCTION;
        match life.dna.read(at) {
            Some(op) => run.push(op),
            None => {
                for (k, site) in life.dna.triplet(at).iter().enumerate() {
                    if let Some(atom) = *site {
                        water.release(atom, false, life.atom_position(first + k, time), rng);
                    }
                }
            }
        }
        if life.dna.read(at).is_none() || run.len() >= wanted {
            settle(&mut run, place, water, rng);
            wanted = SHARDS.0 + rng.below(SHARDS.1 - SHARDS.0 + 1);
        }
        place = life.atom_position(first, time);
    }
    settle(&mut run, place, water, rng);
}

/// Lets a run of instructions go, whole if it is long enough to be a piece.
fn settle(run: &mut Vec<Op>, place: Vec2, water: &mut Water, rng: &mut Rng) {
    if run.len() >= SHARDS.0 {
        water.shed(std::mem::take(run), place, rng);
    } else {
        for atom in run.drain(..).flat_map(Op::atoms) {
            water.release(atom, false, place, rng);
        }
    }
}

/// What time does: the membrane and the chains lose atoms, and energy is burnt.
fn wear(life: &mut LifeForm, pace: f32, dt: f32, water: &mut Water, rng: &mut Rng) {
    if let Some(atom) = life.cell.burn(dt, rng) {
        let out = Vec2::from_angle(rng.angle()) * 1.2;
        water.release(atom, false, life.place(out), rng);
    }
    // Bonds cost energy: without any, everything lets go, but one charged atom can still save it.
    let spent = life.cell.is_spent();
    let harm = DECAY * pace * dt + if spent { UNBOUND * dt } else { 0.0 };
    crack(life, harm, None, water, rng);
    let loose = if spent { UNBOUND_CHAINS } else { 1.0 };
    for side in 0..SIDES {
        let length = life.cell.chains[side].atoms.len() as f32;
        if length > 0.0 && rng.chance(CHAIN_WEAR * length * pace * loose * dt) {
            drop_end(life, side, water, rng);
        }
    }
}

fn drop_end(life: &mut LifeForm, side: usize, water: &mut Water, rng: &mut Rng) {
    let end = life.chain_end(side);
    if let Some(atom) = life.cell.chains[side].atoms.pop() {
        water.release(atom, false, end, rng);
    }
}

/// Rays break the chains they cross, and knock ribosomes off their line.
fn break_chains(life: &mut LifeForm, rays: &[Ray], dt: f32, water: &mut Water, rng: &mut Rng) {
    for ray in rays {
        let power = ray.strength / 100.0 * ray.intensity() * CHAIN_BREAK * dt;
        if power <= 0.0 || !ray.touches(life.position, life.radius() * 3.0) {
            continue;
        }
        for side in 0..SIDES {
            let crossed = ray.touches(life.chain_end(side), 0.0);
            if !life.cell.chains[side].atoms.is_empty() && crossed && rng.chance(power) {
                drop_end(life, side, water, rng);
            }
        }
        for i in 0..life.cell.ribosomes.len() {
            let at = life.place(life.cell.ribosomes[i].at);
            if ray.touches(at, 0.0) && rng.chance(power) {
                life.cell.ribosomes[i].knock();
            }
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
    water: &mut Water,
    rng: &mut Rng,
    mut tell: impl FnMut(&LifeForm, usize, Option<Atom>, &mut Water, &mut Rng),
) {
    let exposure = 1.0 - life.traits.stability;
    if rng.chance(WARM_TEARS * warmth * exposure * dt) {
        let site = rng.below(life.fold.len());
        if let Some(atom) = life.dna.tear(site) {
            life.express();
            tell(life, site, Some(atom), water, rng);
        }
    }
    let radius = life.radius();
    for ray in rays {
        let intensity = ray.intensity();
        if intensity <= 0.0 || !ray.touches(life.position, radius) {
            continue;
        }
        crack(
            life,
            RAY_WEAR * ray.strength * intensity * dt,
            Some(ray),
            water,
            rng,
        );
        life.since_ray = 0.0;
        let chance =
            params.ray_mutagen * ray.strength / 100.0 * intensity * exposure * RAY_SHARE * dt;
        for site in 0..life.fold.len() {
            if !rng.chance(chance) || !ray.touches(life.atom_position(site, time), 0.0) {
                continue;
            }
            if rng.chance(TEAR_CHANCE) {
                if let Some(atom) = life.dna.tear(site) {
                    life.express();
                    tell(life, site, Some(atom), water, rng);
                }
            } else if swap(life, site, rng) {
                life.mutations += 1;
                life.express();
                tell(life, site, None, water, rng);
            }
        }
    }
}

/// Swaps an atom of the strand for one of another kind from the stock; false when there is none.
fn swap(life: &mut LifeForm, site: usize, rng: &mut Rng) -> bool {
    let Some(old) = life.dna.sites()[site] else {
        return false;
    };
    let Some(new) = life.cell.take_any(Some(old), rng) else {
        return false;
    };
    life.dna.swap(site, new);
    life.cell.put(old);
    true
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
    use crate::basin::{Current, Shape};
    use crate::cell::Cell;
    use crate::life::GROWTH_TIME;
    use glam::vec2;

    fn quiet() -> Params {
        Params {
            springs: 0.0,
            initial_population: 0,
            atoms: 0,
            ray_rate: 0.0,
            day: 0.0,
            ..Params::default()
        }
    }

    fn grown_life(seed: u64, position: Vec2) -> LifeForm {
        let dna = Dna::random(&mut Rng::new(seed));
        LifeForm::grown(0, dna, [30; 4], position, 0.0)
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
        let basin = world.params().basin();
        for life in world.lives() {
            assert!(basin.distance(life.position) <= 0.0 && life.is_grown());
        }
        assert_eq!(world.water().loose().len(), 3_000);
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
        assert_ne!(a.lives()[1].dna, other.lives()[1].dna);
    }

    #[test]
    fn no_atom_is_ever_made_or_lost() {
        let mut world = World::new(Params {
            ray_rate: 0.5,
            ray_strength: 60.0,
            warmth: 3.0,
            wear: 2.0,
            springs: 0.0,
            ..Params::default()
        });
        let before = world.atoms().iter().sum::<usize>();
        world.run_for(60.0);
        let totals = world.totals();
        assert!(
            totals.births > 0 && totals.ruptures > 0 && totals.torn > 0,
            "{totals:?}"
        );
        let left = world.atoms().iter().sum::<usize>();
        assert!(totals.destroyed > 0);
        assert_eq!(left + totals.destroyed as usize, before);
    }

    #[test]
    fn new_atoms_come_up_to_a_limit() {
        let mut world = World::new(Params {
            springs: 20.0,
            max_atoms: 150,
            ..quiet()
        });
        world.run_for(3.0);
        assert_eq!(world.atoms().iter().sum::<usize>(), 60);
        world.run_for(20.0);
        assert_eq!(world.atoms().iter().sum::<usize>(), 150);
        assert_eq!(world.totals().welled_up, 150);
    }

    #[test]
    fn a_cell_that_copies_itself_splits() {
        let mut world = World::new(quiet());
        let dna = Dna::parse("TTC CGT CAG CCA TAA TAA").expect("a strand");
        let id = world.insert(LifeForm::grown(0, dna, [40; 4], Vec2::ZERO, 0.0));
        let before = world.atoms();
        world.run_for(12.0);
        assert!(world.totals().divisions > 0);
        let child = &world.lives()[1];
        assert_eq!(child.parents, Some((id, id)));
        assert_eq!(child.generation, 1);
        assert_eq!(world.atoms(), before);
    }

    #[test]
    fn the_dead_leave_pieces_of_code_that_get_in_through_a_hole() {
        let taken = |hole: bool| {
            let mut world = World::new(Params {
                warmth: 0.0,
                ..quiet()
            });
            let mut life = grown_life(4, Vec2::ZERO);
            life.dna = Dna::parse(&"TAA ".repeat(12)).expect("a strand");
            life.express();
            if hole {
                life.cell.wall[..12].fill(None);
            }
            world.insert(life);
            let mut dead = grown_life(5, Vec2::new(300.0, 0.0));
            shatter(&mut dead, 0.0, &mut world.water, &mut Rng::new(1));
            assert!(world.water.pieces().len() >= 2);
            for k in 0..12 {
                let place = Vec2::from_angle(plate_angle(k)) * 5.0;
                world
                    .water
                    .shed(vec![Op::read([Atom::T; 3])], place, &mut Rng::new(k as u64));
            }
            world.run_for(6.0);
            world.totals().taken_in
        };
        assert_eq!(taken(false), 0);
        assert!(taken(true) > 0);
    }

    #[test]
    fn touching_life_forms_make_a_child() {
        let mut world = World::new(quiet());
        let a = world.insert(grown_life(1, Vec2::new(0.0, 0.0)));
        let b = world.insert(grown_life(2, Vec2::new(5.0, 0.0)));
        let before = world.atoms();
        world.step();
        assert_eq!(world.lives().len(), 3);
        let child = &world.lives()[2];
        assert_eq!(child.parents, Some((a, b)));
        assert_eq!(child.generation, 1);
        assert!(!child.is_grown());
        assert!(world.get(a).is_some_and(|l| l.rest > 0.0));
        assert_eq!(world.atoms(), before);
        assert_eq!(world.totals().births, 1);
    }

    #[test]
    fn who_rests_or_lacks_atoms_makes_no_child() {
        for poor in [false, true] {
            let mut world = World::new(quiet());
            let mut a = grown_life(1, Vec2::ZERO);
            let mut b = grown_life(2, Vec2::new(5.0, 0.0));
            if poor {
                a.cell.stock = [2; 4];
                b.cell.stock = [2; 4];
            } else {
                a.rest = 10.0;
            }
            world.insert(a);
            world.insert(b);
            world.step();
            assert_eq!(world.lives().len(), 2);
            let gap = world.lives()[0]
                .position
                .distance(world.lives()[1].position);
            assert!(gap > 5.0, "they were pushed apart");
        }
    }

    #[test]
    fn a_strong_ray_ruptures_then_dissolves() {
        let mut world = World::new(quiet());
        let id = world.insert(grown_life(3, Vec2::ZERO));
        let before = world.atoms();
        world.insert_ray(band(100.0, 100_000.0, 2.0));
        world.step();
        let life = world.get(id).expect("still dissolving");
        assert_eq!(life.dying.map(|d| d.fate), Some(Fate::Ruptured));
        assert_eq!(world.totals().ruptures, 1);
        assert_eq!(world.atoms(), before, "all in the water");
        world.run_for(DISSOLVE_TIME + 0.1);
        assert!(world.get(id).is_none());
    }

    #[test]
    fn who_does_not_eat_crumbles() {
        let crumbled = |stock: Stock| {
            let mut world = World::new(Params {
                warmth: 0.0,
                ..quiet()
            });
            let mut life = grown_life(3, Vec2::ZERO);
            life.cell = Cell::new(stock);
            world.insert(life);
            let seconds = world.lives()[0].traits.membrane / DECAY + 1.0;
            world.run_for(seconds);
            world.totals().crumbled
        };
        assert_eq!(crumbled([0; 4]), 1);
        assert_eq!(crumbled([30; 4]), 0);
    }

    #[test]
    fn without_energy_a_body_falls_apart_and_a_charged_atom_saves_it() {
        let crumbled = |charged: u16| {
            let mut world = World::new(Params {
                warmth: 0.0,
                ..quiet()
            });
            let mut life = grown_life(3, Vec2::ZERO);
            life.cell = Cell::new([20; 4]);
            (life.cell.charged, life.cell.energy) = (charged, 0.0);
            life.cell.chains[0].atoms = vec![Atom::G; 4];
            life.cell.wall[..6].fill(None);
            world.insert(life);
            world.run_for(20.0);
            world.totals().crumbled
        };
        assert_eq!(crumbled(0), 1, "all its atoms are spent");
        assert_eq!(crumbled(80), 0);
    }

    #[test]
    fn only_warmth_and_light_charge_spent_atoms() {
        let charged = |warmth: f32, day: f32| {
            let mut world = World::new(Params {
                warmth,
                day,
                ..quiet()
            });
            for _ in 0..500 {
                let place = vec2(
                    world.rng.range(-400.0, 400.0),
                    world.rng.range(-400.0, 400.0),
                );
                world.water.release(Atom::A, false, place, &mut world.rng);
            }
            world.run_for(60.0);
            world.water.loose().iter().filter(|l| l.charged).count()
        };
        assert_eq!(charged(0.0, 0.0), 0);
        assert!(charged(1.0, 0.0) > 30);
        assert!(charged(0.0, 60.0) > 30);
    }

    #[test]
    fn a_body_takes_in_what_it_touches_and_a_grip_reaches_further() {
        let stock = |grip: bool, at: Vec2| {
            let mut world = World::new(Params {
                wear: 0.0,
                ..quiet()
            });
            let mut life = grown_life(4, Vec2::ZERO);
            life.dna = Dna::parse(&"TAA ".repeat(12)).expect("a strand");
            life.express();
            life.cell.stock = [0; 4];
            if grip {
                life.cell.chains[0].atoms = vec![Atom::T; 4];
            }
            world.insert(life);
            world.water.sow(Atom::G, at, &mut Rng::new(1));
            world.run_for(0.15);
            world.lives()[0].cell.stock[Atom::G.index()]
        };
        let near = Vec2::new(3.0, 0.0);
        let far = Vec2::new(26.0, 0.0);
        assert_eq!((stock(false, near), stock(false, far)), (1, 0));
        assert_eq!(stock(true, far), 1);
    }

    #[test]
    fn rays_harm_the_atoms_they_cross_and_no_other() {
        let mut world = World::new(Params {
            ray_mutagen: 1e9,
            warmth: 0.0,
            drift: 0.0,
            ..quiet()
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
    }

    #[test]
    fn warm_water_shakes_atoms_out() {
        let torn = |warmth| {
            let mut world = World::new(Params {
                ray_rate: 0.0,
                warmth,
                ..Params::default()
            });
            world.run_for(30.0);
            world.totals().torn
        };
        assert_eq!(torn(0.0), 0);
        assert!(torn(4.0) > torn(1.0));
    }

    #[test]
    fn a_hole_is_filled_from_the_stock() {
        let mut world = World::new(Params {
            warmth: 0.0,
            ..quiet()
        });
        let mut life = grown_life(4, Vec2::ZERO);
        life.dna.tear(7);
        let id = world.insert(life);
        world.run_for(30.0);
        assert_eq!(world.get(id).expect("alive").dna.holes(), 0);
        assert_eq!(world.totals().filled, 1);
    }

    #[test]
    fn the_ancestor_that_flees_the_light_gets_away_from_it() {
        // Side by side with a long ray on its left, against one that feels nothing.
        let distance = |code: &str| {
            let mut sum = 0.0;
            for seed in 0..12 {
                let mut world = World::new(Params {
                    seed,
                    warmth: 0.0,
                    ray_mutagen: 0.0,
                    ..quiet()
                });
                let dna = Dna::parse(code).expect("a strand");
                let life = LifeForm::grown(0, dna, [40; 4], Vec2::ZERO, 0.0);
                let id = world.insert(life);
                world.run_for(8.0);
                let place = world.get(id).expect("alive").position;
                let mut ray = band(10.0, 0.0, 12.0);
                ray.origin = place + Vec2::Y * 25.0;
                world.insert_ray(ray);
                world.run_for(8.0);
                let now = world.get(id).expect("alive").position;
                sum += (now.y - place.y - 25.0).abs();
            }
            sum / 12.0
        };
        let flees = distance(crate::ancestors::ANCESTORS[0].code);
        let blind = distance(&"TAA ".repeat(12));
        assert!(flees > blind + 15.0, "{flees} against {blind}");
    }

    #[test]
    fn every_ancestor_moves_by_what_it_built() {
        // Mean speed in rich water, under the noon sun.
        let speed = |code: &str| {
            let mut world = World::new(Params {
                atoms: 3_000,
                day: 40.0,
                ..quiet()
            });
            let dna = Dna::parse(code).expect("a strand");
            let life = LifeForm::grown(0, dna, [20; 4], Vec2::ZERO, 0.0);
            let id = world.insert(life);
            let mut sum = 0.0;
            for _ in 0..60 {
                // How it feeds is another matter.
                world.lives[0].cell.energy = 80.0;
                world.run_for(1.0);
                sum += world.get(id).expect("alive").velocity.length();
            }
            sum / 60.0
        };
        let still = speed(&"TAA ".repeat(12));
        for ancestor in &crate::ancestors::ANCESTORS {
            let speed = speed(ancestor.code);
            println!("{}: {speed} against {still}", ancestor.name);
            assert!(
                speed > still * 2.0,
                "{}: {speed} against {still}",
                ancestor.name
            );
        }
    }

    #[test]
    fn two_random_strands_are_as_different_as_expected() {
        let mut rng = Rng::new(6);
        let mean = (0..400)
            .map(|_| Dna::random(&mut rng).difference(&Dna::random(&mut rng)))
            .sum::<f32>()
            / 400.0;
        assert!((mean / RANDOM_DIFFERENCE - 1.0).abs() < 0.1, "{mean}");
    }

    #[test]
    fn everyone_follows_when_the_water_changes_shape() {
        let mut world = World::new(Params {
            drift: 3.0,
            ..Params::default()
        });
        for (k, shape) in Shape::ALL.into_iter().enumerate() {
            let mut params = world.params().clone();
            params.shape = shape;
            params.endless = k % 2 == 0;
            params.current = Current::ALL[k % 3];
            params.arena = [300.0, 2_000.0, 900.0][k % 3];
            world.set_params(params);
            world.run_for(2.0);
            let basin = world.params().basin();
            for life in world.lives().iter().filter(|l| l.is_alive()) {
                // Pushing each other, they can lean a little over the edge.
                assert!(basin.distance(life.position) <= 30.0, "{shape:?}");
            }
            for loose in world.water().loose() {
                assert!(basin.distance(loose.position) <= 1.0, "{shape:?}");
            }
        }
    }

    #[test]
    fn the_day_comes_and_goes() {
        let params = Params {
            day: 100.0,
            ..Params::default()
        };
        assert!(params.daylight(25.0) > 0.99);
        assert_eq!(params.daylight(75.0), 0.0);
        let never = Params { day: 0.0, ..params };
        assert_eq!(never.daylight(25.0), 0.0);
    }

    #[test]
    fn picking_finds_who_is_under_the_pointer() {
        let mut world = World::new(quiet());
        let id = world.insert(grown_life(1, Vec2::new(50.0, 0.0)));
        assert_eq!(world.pick(Vec2::new(52.0, 1.0)), Some(id));
        assert_eq!(world.pick(Vec2::new(-50.0, 0.0)), None);
        assert!(world.lives()[0].age >= GROWTH_TIME);
    }
}
