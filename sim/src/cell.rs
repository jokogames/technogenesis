//! What goes on inside a life form. Ribosomes read the strand, or messengers copied from it, one
//! instruction after another. All they can do is attach atoms to four chains planted in the
//! membrane, release grains, and copy. Nothing here knows how to swim.
//!
//! What a chain does comes from its atoms: each A pushes while the chain is excited, each C feels
//! what the chain is tuned to, each G burns atoms of the stock for energy, each T grips the loose
//! atoms at its end. A chain that feels excites itself and releases grains of its kind; a grain that
//! drifts onto a chain tuned to it excites it too. Where things are is how they are wired.
//!
//! The membrane is a ring of plates, one atom each. What falls off leaves a hole: a grain that drifts
//! there plugs it, a messenger that drifts there gets out. A strand told to copy itself whole grows a
//! daughter, atom by atom, and the cell can then split in two.
//!
//! No atom is ever made or lost here: everything is built from the stock and goes back to it.
//! Energy is: everything done costs some, and without it the ribosomes stop and bonds let go.

use crate::code::{ATOMS_PER_INSTRUCTION, Instruction, Op, find_marker};
use crate::dna::{Atom, Dna, FusionNotes, Site};
use crate::rng::Rng;
use glam::Vec2;
use std::f32::consts::TAU;

pub const SIDES: usize = 4;
/// Atoms in the longest chain.
pub const MAX_CHAIN: usize = 6;
pub const MAX_GRAINS: usize = 24;
/// Atoms in a whole membrane, one for each plate, from the front and counterclockwise.
pub const PLATES: usize = 24;
pub const MAX_MESSENGERS: usize = 3;
/// Instructions in the longest messenger.
pub const MAX_COPY: usize = 12;
/// A ribosome cannot carry more.
pub const MAX_CHARGE: u8 = 9;
/// The radius of the folded strand, relative to the body's.
pub const STRAND_SHARE: f32 = 0.62;

/// Seconds before a grain falls back into the stock.
const GRAIN_LIFE: f32 = 3.0;
/// How far a grain drifts in a second, for a body of radius 1.
const GRAIN_DRIFT: f32 = 0.8;
/// How far inside the membrane things stay.
const INNER: f32 = 0.9;
/// How close a grain must come to the foot of a chain to excite it.
const TOUCH: f32 = 0.3;
/// How close a grain must be for a ribosome to notice it.
const HEARING: f32 = 0.45;
/// Seconds of beating a grain, or a feeling, gives a chain...
const EXCITEMENT: f32 = 0.7;
/// ...and the most it keeps.
const MAX_EXCITEMENT: f32 = 2.5;
/// Feelings per second of each C, at the strongest.
const FEELING: f32 = 1.5;
/// The most energy a cell holds, and what a charged atom gives when burnt.
pub const MAX_ENERGY: f32 = 100.0;
pub const ATOM_ENERGY: f32 = 10.0;
/// Atoms burnt each second with no G at all, and by each G.
const SLOW_BURN: f32 = 0.10;
const G_BURN: f32 = 0.12;
/// Above this share of `MAX_ENERGY`, nothing burns.
const ENOUGH: f32 = 0.8;
/// What things cost: an instruction, a grain, an atom attached or copied, a second of each A that
/// pushes, a second of life, and of each atom held in a chain.
const COST_READ: f32 = 0.03;
const COST_GRAIN: f32 = 0.05;
const COST_BOND: f32 = 0.2;
const COST_PUSH: f32 = 0.35;
const COST_LIFE: f32 = 0.5;
const COST_LINK: f32 = 0.01;
const COST_PLUG: f32 = 0.3;
/// Atoms a daughter strand takes each second.
const COPYING: f32 = 3.0;
/// Holes that loose atoms of the stock plug by chance each second, with no grain at all.
const CHANCE_PLUG: f32 = 0.08;
/// How far from the center something is at the membrane.
const AT_THE_EDGE: f32 = 0.72;
/// Atoms each half keeps in stock, at least, when a cell splits.
const HALF: u16 = 20;
const MESSENGER_LIFE: f32 = 25.0;
const MESSENGER_READS: u8 = 4;

/// How many free atoms of each kind, in the order of `Atom::ALL`.
pub type Stock = [u16; 4];

/// The direction of each side in the body: front, left, right, back.
pub fn side_direction(side: usize) -> Vec2 {
    [Vec2::X, Vec2::Y, Vec2::NEG_Y, Vec2::NEG_X][side % SIDES]
}

/// A chain of atoms planted in the membrane, from its foot to its end.
#[derive(Clone, Debug, PartialEq)]
pub struct Chain {
    pub atoms: Vec<Atom>,
    /// The grains it answers to, and what its C atoms feel.
    pub tune: Atom,
    /// Seconds it goes on beating.
    pub excitement: f32,
    /// How strongly what it is tuned to is there, from 0 to 1: the lab says.
    pub signal: f32,
}

impl Default for Chain {
    fn default() -> Self {
        Self {
            atoms: Vec::new(),
            tune: Atom::A,
            excitement: 0.0,
            signal: 0.0,
        }
    }
}

impl Chain {
    pub fn count(&self, atom: Atom) -> usize {
        self.atoms.iter().filter(|&&a| a == atom).count()
    }

    /// How hard it pushes now: one for each A while it beats.
    pub fn push(&self) -> f32 {
        self.count(Atom::A) as f32 * (self.excitement * 4.0).min(1.0)
    }
}

/// One free atom that carries a signal. Places here are relative to the body, of radius 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grain {
    pub atom: Atom,
    pub at: Vec2,
    pub age: f32,
}

/// A copy of a few instructions, that drifts in the body until a ribosome reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct Messenger {
    pub id: u32,
    pub code: Vec<Op>,
    pub at: Vec2,
    pub age: f32,
    pub reads: u8,
}

/// A strand being copied whole: what it is copied from, and the atoms already in place.
#[derive(Clone, Debug, PartialEq)]
pub struct Daughter {
    model: Vec<Site>,
    pub atoms: Vec<Atom>,
    pub notes: FusionNotes,
    progress: f32,
}

impl Daughter {
    /// From 0 to 1.
    pub fn share(&self) -> f32 {
        self.atoms.len() as f32 / self.model.len().max(1) as f32
    }

    pub fn is_whole(&self) -> bool {
        self.atoms.len() == self.model.len()
    }
}

/// The plate of the membrane in this direction.
pub fn plate_at(local: Vec2) -> usize {
    let turn = local.to_angle().rem_euclid(TAU) / TAU;
    ((turn * PLATES as f32) as usize).min(PLATES - 1)
}

/// The middle of a plate, as an angle from the front.
pub fn plate_angle(plate: usize) -> f32 {
    (plate as f32 + 0.5) / PLATES as f32 * TAU
}

/// What a ribosome is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Track {
    Strand,
    Messenger(u32),
    Free,
}

/// A thread: it slides along a line of instructions and does what each says.
#[derive(Clone, Debug, PartialEq)]
pub struct Ribosome {
    pub track: Track,
    /// The next instruction to read.
    pub head: usize,
    /// Part of the next reading already done, from 0 to 1.
    pub progress: f32,
    /// The only number it has.
    pub charge: u8,
    /// The side it makes chains on.
    pub aim: usize,
    pub tune: Atom,
    pub at: Vec2,
}

impl Ribosome {
    fn on(track: Track) -> Self {
        Self {
            track,
            head: 0,
            progress: 0.0,
            charge: 0,
            aim: 0,
            tune: Atom::A,
            at: Vec2::ZERO,
        }
    }

    /// Knocked off its line: it forgets everything and starts again.
    pub fn knock(&mut self) {
        let track = match self.track {
            Track::Strand => Track::Strand,
            _ => Track::Free,
        };
        *self = Self {
            at: self.at,
            ..Self::on(track)
        };
    }
}

#[derive(Clone, Debug)]
pub struct Cell {
    pub stock: Stock,
    /// How many atoms of the stock hold energy, whatever their kind.
    pub charged: u16,
    pub energy: f32,
    /// The membrane; `None` is a hole.
    pub wall: [Option<Atom>; PLATES],
    pub chains: [Chain; SIDES],
    pub grains: Vec<Grain>,
    pub messengers: Vec<Messenger>,
    /// Messengers on their way out, for the water to take.
    pub leaving: Vec<Messenger>,
    pub daughter: Option<Daughter>,
    /// The first reads the strand, the second the messengers.
    pub ribosomes: [Ribosome; 2],
    next_messenger: u32,
}

impl Cell {
    pub fn new(stock: Stock) -> Self {
        Self {
            charged: stock.iter().sum(),
            energy: MAX_ENERGY * 0.6,
            stock,
            wall: std::array::from_fn(|k| Some(Atom::from_index(k))),
            chains: Default::default(),
            grains: Vec::new(),
            messengers: Vec::new(),
            leaving: Vec::new(),
            daughter: None,
            ribosomes: [Ribosome::on(Track::Strand), Ribosome::on(Track::Free)],
            next_messenger: 1,
        }
    }

    /// Every atom inside, the strand's apart.
    pub fn atoms(&self) -> Stock {
        let mut all = self.stock;
        let chains = self.chains.iter().flat_map(|c| c.atoms.iter().copied());
        let grains = self.grains.iter().map(|g| g.atom);
        let copies = self
            .messengers
            .iter()
            .chain(&self.leaving)
            .flat_map(|m| m.code.iter().flat_map(|op| op.atoms()));
        let wall = self.wall.iter().copied().flatten();
        let daughter = self.daughter.iter().flat_map(|d| d.atoms.iter().copied());
        let held = chains.chain(grains).chain(copies);
        for atom in held.chain(wall).chain(daughter) {
            all[atom.index()] += 1;
        }
        all
    }

    pub fn put(&mut self, atom: Atom) {
        self.stock[atom.index()] += 1;
    }

    /// Takes an atom of this kind from the stock; false when there is none.
    pub fn take(&mut self, atom: Atom) -> bool {
        let count = &mut self.stock[atom.index()];
        let any = *count > 0;
        if any {
            *count -= 1;
            // The spent ones go first.
            self.charged = self.charged.min(self.stock.iter().sum());
        }
        any
    }

    /// Takes any atom, each as likely as another; `except` one kind when given.
    pub fn take_any(&mut self, except: Option<Atom>, rng: &mut Rng) -> Option<Atom> {
        let count = |atom: Atom| {
            if Some(atom) == except {
                0
            } else {
                usize::from(self.stock[atom.index()])
            }
        };
        let total: usize = Atom::ALL.into_iter().map(count).sum();
        if total == 0 {
            return None;
        }
        let mut pick = rng.below(total);
        let atom = Atom::ALL.into_iter().find(|&atom| {
            let n = count(atom);
            let here = pick < n;
            pick = pick.saturating_sub(n);
            here
        })?;
        self.take(atom).then_some(atom)
    }

    pub fn is_spent(&self) -> bool {
        self.energy <= 0.0
    }

    /// Uses energy up, down to none.
    pub fn spend(&mut self, energy: f32) {
        self.energy = (self.energy - energy).max(0.0);
    }

    /// Burns a charged atom now and then, faster with G in the chains; returns it, spent: it
    /// leaves the cell.
    pub fn burn(&mut self, dt: f32, rng: &mut Rng) -> Option<Atom> {
        let burners: usize = self.chains.iter().map(|c| c.count(Atom::G)).sum();
        let rate = SLOW_BURN + G_BURN * burners as f32;
        if self.charged == 0 || self.energy > MAX_ENERGY * ENOUGH || !rng.chance(rate * dt) {
            return None;
        }
        let atom = self.take_any(None, rng)?;
        self.charged = self.charged.saturating_sub(1);
        self.energy = (self.energy + ATOM_ENERGY).min(MAX_ENERGY);
        Some(atom)
    }

    /// Plates still in place.
    pub fn plates(&self) -> usize {
        self.wall.iter().flatten().count()
    }

    fn plug(&mut self, plate: usize, atom: Atom) {
        self.wall[plate] = Some(atom);
        self.spend(COST_PLUG);
    }

    /// A piece of code from outside joins the messengers; false when there are enough.
    pub fn receive(&mut self, code: &[Op], at: Vec2) -> bool {
        let room = self.messengers.len() < MAX_MESSENGERS;
        if room {
            self.messengers.push(Messenger {
                id: self.next_messenger,
                code: code.to_vec(),
                at: at.clamp_length_max(INNER * 0.6),
                age: 0.0,
                reads: 0,
            });
            self.next_messenger += 1;
        }
        room
    }

    /// Splits in two once the daughter strand is whole and the stock holds a second membrane:
    /// returns the daughter strand and the cell around it. Each messenger goes to either side.
    pub fn split(&mut self, rng: &mut Rng) -> Option<(Dna, FusionNotes, Cell)> {
        let all: u16 = self.stock.iter().sum();
        let ready = self.daughter.as_ref().is_some_and(Daughter::is_whole);
        if !ready || self.is_spent() || all < PLATES as u16 + HALF * 2 {
            return None;
        }
        let daughter = self.daughter.take()?;
        let share = f32::from(self.charged) / f32::from(all);
        let mut wall = [None; PLATES];
        for plate in &mut wall {
            *plate = self.take_any(None, rng);
        }
        let stock = self.stock.map(|n| n / 2);
        for (have, given) in self.stock.iter_mut().zip(stock) {
            *have -= given;
        }
        let charged = |stock: &Stock| (f32::from(stock.iter().sum::<u16>()) * share) as u16;
        self.charged = charged(&self.stock);
        self.energy *= 0.5;
        let mut cell = Cell::new(stock);
        (cell.wall, cell.charged, cell.energy) = (wall, charged(&stock), self.energy);
        let (kept, given) = self.messengers.drain(..).partition(|_| rng.chance(0.5));
        (self.messengers, cell.messengers) = (kept, given);
        cell.next_messenger = self.next_messenger;
        Some((Dna::from_atoms(&daughter.atoms), daughter.notes, cell))
    }

    /// The daughter strand takes the next atoms of its model from the stock, with a chance of
    /// `errors` for each to be another one. A hole of the model is filled at random.
    fn grow_daughter(&mut self, dt: f32, errors: f32, rng: &mut Rng) {
        let Some(mut daughter) = self.daughter.take() else {
            return;
        };
        daughter.progress += COPYING * dt;
        while daughter.progress >= 1.0 && !daughter.is_whole() {
            let faithful = daughter.model[daughter.atoms.len()].filter(|_| !rng.chance(errors));
            let atom = faithful.unwrap_or_else(|| Atom::random(rng));
            if !self.take(atom) {
                // It waits for that atom.
                daughter.progress = 1.0;
                break;
            }
            self.spend(COST_BOND);
            daughter.progress -= 1.0;
            let place = daughter.atoms.len();
            daughter.notes.copy_errors += u32::from(daughter.model[place] != Some(atom));
            daughter.atoms.push(atom);
        }
        self.daughter = Some(daughter);
    }

    /// One moment of the life inside. `reading` is how many instructions each ribosome gets
    /// through in this time, `errors` the chance to miscopy each atom of a daughter strand.
    pub fn step(
        &mut self,
        dt: f32,
        reading: f32,
        errors: f32,
        dna: &Dna,
        fold: &[Vec2],
        rng: &mut Rng,
    ) {
        let links: usize = self.chains.iter().map(|c| c.atoms.len()).sum();
        let pushing: f32 = self.chains.iter().map(Chain::push).sum();
        self.spend((COST_LIFE + COST_LINK * links as f32 + COST_PUSH * pushing) * dt);
        // Without energy no thread runs and no chain feels or beats.
        let reading = if self.is_spent() { 0.0 } else { reading };
        if self.is_spent() {
            for chain in &mut self.chains {
                chain.excitement = 0.0;
            }
        } else {
            self.feel(dt, rng);
            self.grow_daughter(dt, errors, rng);
            if rng.chance(CHANCE_PLUG * dt)
                && let Some(hole) = self.wall.iter().position(Option::is_none)
                && let Some(atom) = self.take_any(None, rng)
            {
                self.plug(hole, atom);
            }
        }
        self.drift(dt, rng);
        for i in 0..self.ribosomes.len() {
            // Out of its place while it works, so that it can reach the rest.
            let mut ribosome = self.ribosomes[i].clone();
            self.run(&mut ribosome, reading, dna, rng);
            let there = match ribosome.track {
                Track::Strand => fold
                    .get(ribosome.head * ATOMS_PER_INSTRUCTION + 1)
                    .map(|p| *p * STRAND_SHARE),
                Track::Messenger(id) => self.messenger(id).map(|m| m.at),
                Track::Free => None,
            };
            if let Some(there) = there {
                ribosome.at += (there - ribosome.at) * (12.0 * dt).min(1.0);
            }
            self.ribosomes[i] = ribosome;
        }
        self.recycle();
    }

    fn messenger(&self, id: u32) -> Option<&Messenger> {
        self.messengers.iter().find(|m| m.id == id)
    }

    /// Chains feel what they are tuned to.
    fn feel(&mut self, dt: f32, rng: &mut Rng) {
        for side in 0..SIDES {
            let chain = &mut self.chains[side];
            chain.excitement = (chain.excitement - dt).max(0.0);
            let sense = chain.count(Atom::C) as f32 * chain.signal;
            if sense > 0.0 && rng.chance(FEELING * sense * dt) {
                chain.excitement = (chain.excitement + EXCITEMENT).min(MAX_EXCITEMENT);
                let atom = chain.tune;
                self.release(atom, side_direction(side) * INNER);
            }
        }
    }

    /// Lets a grain go from the stock.
    fn release(&mut self, atom: Atom, at: Vec2) -> bool {
        let released = self.grains.len() < MAX_GRAINS && self.take(atom);
        if released {
            self.spend(COST_GRAIN);
            self.grains.push(Grain { atom, at, age: 0.0 });
        }
        released
    }

    fn drift(&mut self, dt: f32, rng: &mut Rng) {
        let mut wander = |at: Vec2, pace: f32| {
            let step = Vec2::new(rng.signed(), rng.signed()) * 1.3 * pace * dt.sqrt();
            (at + step).clamp_length_max(INNER)
        };
        for messenger in &mut self.messengers {
            messenger.age += dt;
            messenger.at = wander(messenger.at, GRAIN_DRIFT * 0.3);
        }
        for grain in &mut self.grains {
            grain.age += dt;
            grain.at = wander(grain.at, GRAIN_DRIFT);
        }
        let mut plugged = 0;
        let Self {
            grains,
            chains,
            stock,
            wall,
            messengers,
            leaving,
            ..
        } = self;
        // Through a hole, or carried by a chain that grips it and pushes.
        let (out, kept) = messengers.drain(..).partition(|m| {
            let hole = m.at.length() > AT_THE_EDGE && wall[plate_at(m.at)].is_none();
            hole || (0..SIDES).any(|side| {
                chains[side].push() > 0.0
                    && chains[side].count(Atom::T) > 0
                    && m.at.distance(side_direction(side) * INNER) < TOUCH
            })
        });
        *messengers = kept;
        leaving.extend::<Vec<Messenger>>(out);
        grains.retain(|grain| {
            let plate = &mut wall[plate_at(grain.at)];
            if grain.at.length() > AT_THE_EDGE && plate.is_none() {
                *plate = Some(grain.atom);
                plugged += 1;
                return false;
            }
            // Only a chain that can beat has a use for a grain.
            let touched = (0..SIDES).find(|&side| {
                let chain = &chains[side];
                chain.tune == grain.atom
                    && chain.count(Atom::A) > 0
                    && grain.at.distance(side_direction(side) * INNER) < TOUCH
            });
            if let Some(side) = touched {
                let chain = &mut chains[side];
                chain.excitement = (chain.excitement + EXCITEMENT).min(MAX_EXCITEMENT);
            }
            let gone = touched.is_some() || grain.age >= GRAIN_LIFE;
            if gone {
                stock[grain.atom.index()] += 1;
            }
            !gone
        });
        self.spend(COST_PLUG * plugged as f32);
    }

    /// Messengers read enough, or too old, go back to the stock.
    fn recycle(&mut self) {
        let Self {
            messengers, stock, ..
        } = self;
        messengers.retain(|m| {
            let kept = m.reads < MESSENGER_READS && m.age < MESSENGER_LIFE;
            if !kept {
                for atom in m.code.iter().flat_map(|op| op.atoms()) {
                    stock[atom.index()] += 1;
                }
            }
            kept
        });
    }

    /// Grains of this kind a ribosome notices.
    fn heard(&self, atom: Atom, at: Vec2) -> impl Iterator<Item = usize> + '_ {
        self.grains
            .iter()
            .enumerate()
            .filter(move |(_, g)| g.atom == atom && g.at.distance(at) < HEARING)
            .map(|(i, _)| i)
    }

    fn run(&mut self, ribosome: &mut Ribosome, reading: f32, dna: &Dna, rng: &mut Rng) {
        if ribosome.track == Track::Free {
            let least_read = self.messengers.iter().min_by_key(|m| (m.reads, m.id));
            let Some(messenger) = least_read else { return };
            *ribosome = Ribosome {
                at: ribosome.at,
                ..Ribosome::on(Track::Messenger(messenger.id))
            };
        }
        ribosome.progress += reading;
        while ribosome.progress >= 1.0 {
            ribosome.progress -= 1.0;
            self.spend(COST_READ);
            match ribosome.track {
                Track::Strand => {
                    let length = dna.instructions();
                    let whole = self.execute(ribosome, |at| dna.read(at), length, rng);
                    if whole && self.daughter.is_none() {
                        let (model, notes) = dna.model(rng);
                        self.daughter = Some(Daughter {
                            atoms: Vec::with_capacity(model.len()),
                            model,
                            notes,
                            progress: 0.0,
                        });
                    }
                    ribosome.head %= length;
                }
                Track::Messenger(id) => {
                    let Some(messenger) = self.messenger(id) else {
                        ribosome.track = Track::Free;
                        return;
                    };
                    let code = messenger.code.clone();
                    let read = |at: usize| code.get(at).copied();
                    if self.execute(ribosome, read, code.len(), rng) {
                        self.copy(0..code.len(), read, ribosome.at, rng);
                    }
                    if ribosome.head >= code.len() {
                        if let Some(m) = self.messengers.iter_mut().find(|m| m.id == id) {
                            m.reads += 1;
                        }
                        ribosome.track = Track::Free;
                        return;
                    }
                }
                Track::Free => return,
            }
        }
    }

    /// Does what the instruction under the ribosome says, and moves on; the head may end up past
    /// the end of the line. Returns whether the whole line is to be copied.
    fn execute(
        &mut self,
        ribosome: &mut Ribosome,
        read: impl Fn(usize) -> Option<Op>,
        length: usize,
        rng: &mut Rng,
    ) -> bool {
        let head = ribosome.head;
        // Unreadable: it slides over it.
        ribosome.head = head + 1;
        let Some(op) = read(head) else { return false };
        let (atom, number) = (op.atom, op.number());
        let mut unless = |condition: bool| {
            if !condition {
                ribosome.head = head + 2;
            }
        };
        match op.instruction {
            Instruction::Read => {
                let heard = self.heard(atom, ribosome.at).count();
                ribosome.charge = heard.min(usize::from(MAX_CHARGE)) as u8;
            }
            Instruction::Add => ribosome.charge = (ribosome.charge + number).min(MAX_CHARGE),
            Instruction::Subtract => ribosome.charge = ribosome.charge.saturating_sub(number),
            Instruction::Divide => ribosome.charge /= number,
            Instruction::Build => {
                if self.chains[ribosome.aim].atoms.len() < MAX_CHAIN && self.take(atom) {
                    self.chains[ribosome.aim].atoms.push(atom);
                    self.spend(COST_BOND);
                }
                self.chains[ribosome.aim].tune = ribosome.tune;
            }
            Instruction::Release => {
                for _ in 0..=ribosome.charge {
                    self.release(atom, ribosome.at);
                }
                ribosome.charge = 0;
            }
            Instruction::Aim => ribosome.aim = atom.index(),
            Instruction::Tune => ribosome.tune = atom,
            Instruction::IfAtLeast => unless(ribosome.charge >= number),
            Instruction::IfBelow => unless(ribosome.charge < number),
            Instruction::IfPresent => unless(self.heard(atom, ribosome.at).next().is_some()),
            Instruction::IfAbsent => unless(self.heard(atom, ribosome.at).next().is_none()),
            Instruction::Marker => {}
            Instruction::Jump => {
                if let Some(marker) = find_marker(read, length, head + 1, atom) {
                    ribosome.head = marker + 1;
                }
            }
            Instruction::Wait => {
                let heard = self.heard(atom, ribosome.at).next();
                match heard {
                    Some(grain) => {
                        let grain = self.grains.swap_remove(grain);
                        self.put(grain.atom);
                    }
                    None => ribosome.head = head,
                }
            }
            Instruction::Copy => {
                // Only a marker further on the line: a copy never goes round the end. With none
                // there, the line is copied whole.
                let end = find_marker(&read, length, head + 1, atom).filter(|&m| m > head);
                let Some(end) = end else { return true };
                if end > head + 1
                    && end - head - 1 <= MAX_COPY
                    && self.copy(head + 1..end, &read, ribosome.at, rng)
                {
                    ribosome.head = end + 1;
                }
            }
        }
        false
    }

    /// Makes a messenger of these instructions; false when one cannot be read or atoms lack. With
    /// enough messengers already there, does nothing more.
    fn copy(
        &mut self,
        range: std::ops::Range<usize>,
        read: impl Fn(usize) -> Option<Op>,
        at: Vec2,
        rng: &mut Rng,
    ) -> bool {
        let Some(code) = range.map(read).collect::<Option<Vec<Op>>>() else {
            return false;
        };
        if self.messengers.len() >= MAX_MESSENGERS {
            return true;
        }
        let mut need = [0u16; 4];
        for atom in code.iter().flat_map(|op| op.atoms()) {
            need[atom.index()] += 1;
        }
        if need.iter().zip(self.stock).any(|(n, have)| *n > have) {
            return false;
        }
        for (have, n) in self.stock.iter_mut().zip(need) {
            *have -= n;
        }
        self.charged = self.charged.min(self.stock.iter().sum());
        self.spend(COST_BOND * need.iter().sum::<u16>() as f32);
        let beside = Vec2::from_angle(rng.angle()) * 0.1;
        self.messengers.push(Messenger {
            id: self.next_messenger,
            code,
            at: at + beside,
            age: 0.0,
            reads: 0,
        });
        self.next_messenger += 1;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::code::copies_itself;
    use crate::fold::fold;

    const RICH: Stock = [40; 4];

    struct Bench {
        cell: Cell,
        dna: Dna,
        fold: Vec<Vec2>,
        rng: Rng,
    }

    impl Bench {
        fn new(code: &str) -> Self {
            let dna = Dna::parse(code).expect("a strand");
            Self {
                cell: Cell::new(RICH),
                fold: fold(dna.sites()),
                dna,
                rng: Rng::new(1),
            }
        }

        /// This many instructions on each ribosome, in no time at all.
        fn read(&mut self, instructions: usize) -> &mut Cell {
            for _ in 0..instructions {
                self.cell.energy = MAX_ENERGY;
                self.cell
                    .step(0.0, 1.0, 0.0, &self.dna, &self.fold, &mut self.rng);
            }
            &mut self.cell
        }

        fn run(&mut self, seconds: f32) -> &mut Cell {
            for _ in 0..(seconds * 60.0) as u32 {
                self.cell.energy = MAX_ENERGY;
                self.cell
                    .step(1.0 / 60.0, 0.1, 0.0, &self.dna, &self.fold, &mut self.rng);
            }
            &mut self.cell
        }
    }

    #[test]
    fn a_strand_makes_chains_where_it_aims() {
        use Atom::{A, C, T};
        // Aim left, tune to C, attach C then A; aim back, attach T.
        let mut bench = Bench::new("CGC CTC CAC CAA CGT CAT");
        let cell = bench.read(6);
        assert_eq!(cell.chains[1].atoms, [C, A]);
        assert_eq!(cell.chains[3].atoms, [T]);
        assert_eq!(cell.chains[1].tune, C);
        assert!(cell.chains[0].atoms.is_empty());
        bench.read(6 * 20);
        assert_eq!(bench.cell.chains[1].atoms.len(), MAX_CHAIN);
    }

    #[test]
    fn nothing_is_built_without_atoms() {
        let mut bench = Bench::new(&"CAA CCA ".repeat(4));
        bench.cell.stock = [0, 9, 9, 9];
        let cell = bench.read(8);
        assert!(cell.chains[0].atoms.is_empty() && cell.grains.is_empty());
    }

    #[test]
    fn the_charge_counts_and_decides() {
        // Add 4, take 1, divide by 2: 1. At least 2? No: skip aiming right. Below 2? Yes: left.
        let mut bench = Bench::new("ACT AGA ATC GAC CGG GCC CGC TAA");
        bench.read(4);
        assert_eq!(bench.cell.ribosomes[0].charge, 1);
        bench.read(2);
        assert_eq!(bench.cell.ribosomes[0].aim, 1);
    }

    #[test]
    fn a_charge_becomes_grains() {
        let mut bench = Bench::new("ACG CCC TAA TAA TAA TAA");
        let cell = bench.read(2);
        assert_eq!(cell.grains.len(), 4);
        assert!(cell.grains.iter().all(|g| g.atom == Atom::C));
        assert_eq!(cell.ribosomes[0].charge, 0);
    }

    #[test]
    fn a_jump_goes_to_its_marker() {
        let mut bench = Bench::new("TCG CGC CGC TAG CGT TCG");
        bench.read(2);
        assert_eq!(bench.cell.ribosomes[0].aim, 3, "the lefts were jumped over");
        let mut lost = Bench::new("TCG CGC TAA TAA TAA TAA");
        lost.read(2);
        assert_eq!(lost.cell.ribosomes[0].aim, 1, "no marker, no jump");
    }

    #[test]
    fn a_ribosome_waits_for_its_grain() {
        let mut bench = Bench::new("TGC CGT TAA TAA TAA TAA");
        bench.read(50);
        assert_eq!(bench.cell.ribosomes[0].head, 0);
        let at = bench.cell.ribosomes[0].at;
        assert!(bench.cell.release(Atom::C, at));
        bench.read(2);
        assert_eq!(bench.cell.ribosomes[0].aim, 3);
        assert!(bench.cell.grains.is_empty(), "it took the grain");
    }

    #[test]
    fn a_messenger_is_read_by_the_other_ribosome() {
        // Copy up to marker G: aim back, attach A. The strand itself never does it.
        let mut bench = Bench::new("TTG CGT CAA TAG TGT TAA");
        bench.read(1);
        assert_eq!(bench.cell.messengers.len(), 1);
        assert_eq!(bench.cell.messengers[0].code.len(), 2);
        bench.read(2);
        assert_eq!(bench.cell.chains[3].atoms, [Atom::A]);
        bench.read(60);
        assert!(
            bench.cell.messengers.is_empty(),
            "read enough, it is undone"
        );
        assert_eq!(
            bench.cell.chains[3].atoms.len(),
            usize::from(MESSENGER_READS)
        );
    }

    #[test]
    fn a_strand_told_to_copy_itself_whole_lets_the_cell_split() {
        let mut bench = Bench::new("TTC CGT CAA TAG TGT TAA");
        let before = bench.cell.atoms();
        assert!(bench.cell.split(&mut bench.rng).is_none(), "nothing copied");
        bench.run(10.0);
        let daughter = bench.cell.daughter.as_ref().expect("no marker C ahead");
        assert!(daughter.is_whole());
        let (dna, _, child) = bench.cell.split(&mut bench.rng).expect("rich enough");
        assert!(dna.instructions() >= 6);
        assert_eq!(child.plates(), PLATES);
        let mut after = bench.cell.atoms();
        for (k, sum) in after.iter_mut().enumerate() {
            *sum += child.atoms()[k] + dna.composition()[k] as u16;
        }
        assert_eq!(after, before);
        assert!(bench.cell.daughter.is_none());
    }

    #[test]
    fn a_messenger_with_no_marker_copies_itself() {
        let mut bench = Bench::new(&"TAA ".repeat(6));
        let code: Vec<Op> = [[Atom::T, Atom::T, Atom::C], [Atom::C, Atom::A, Atom::A]]
            .into_iter()
            .map(Op::read)
            .collect();
        assert!(bench.cell.receive(&code, Vec2::X));
        let cell = bench.read(2);
        assert_eq!(cell.messengers.len(), 2);
        assert!(cell.messengers.iter().all(|m| m.code == code));
        assert!(copies_itself(&code));
    }

    #[test]
    fn a_grain_plugs_a_hole_and_a_messenger_gets_out_of_it() {
        let mut bench = Bench::new(&"TAA ".repeat(6));
        bench.cell.wall[0] = None;
        let edge = Vec2::from_angle(plate_angle(0)) * INNER;
        bench.cell.receive(&[Op::read([Atom::T; 3])], Vec2::ZERO);
        bench.cell.messengers[0].at = edge;
        let before = bench.cell.atoms();
        bench.read(1);
        assert_eq!(
            (bench.cell.messengers.len(), bench.cell.leaving.len()),
            (0, 1)
        );
        bench.cell.release(Atom::G, edge);
        bench.read(1);
        assert_eq!(bench.cell.wall[0], Some(Atom::G));
        assert_eq!(bench.cell.atoms(), before);
    }

    #[test]
    fn a_chain_that_feels_and_pushes_needs_no_ribosome() {
        let mut bench = Bench::new(&"TAA ".repeat(6));
        bench.cell.chains[1] = Chain {
            atoms: vec![Atom::C, Atom::A],
            tune: Atom::C,
            excitement: 0.0,
            signal: 0.0,
        };
        assert_eq!(bench.run(5.0).chains[1].push(), 0.0);
        bench.cell.chains[1].signal = 1.0;
        assert!((0..300).any(|_| bench.run(1.0 / 60.0).chains[1].push() > 0.0));
    }

    #[test]
    fn grains_reach_the_nearest_chain_first() {
        let mut near = 0;
        for seed in 0..60 {
            let mut bench = Bench::new(&"TAA ".repeat(6));
            bench.rng = Rng::new(seed);
            for side in [1, 2] {
                bench.cell.chains[side].atoms = vec![Atom::A];
                bench.cell.chains[side].tune = Atom::G;
            }
            bench.cell.release(Atom::G, Vec2::new(0.0, 0.45));
            for _ in 0..240 {
                bench.run(1.0 / 60.0);
                if bench.cell.chains[1].excitement > 0.0 {
                    near += 1;
                }
                if bench.cell.grains.is_empty() {
                    break;
                }
            }
        }
        assert!(near > 25, "{near} of 60");
    }

    #[test]
    fn burning_gives_energy_and_g_burns_faster() {
        let burnt = |burners: usize| {
            let mut cell = Cell::new(RICH);
            cell.chains[0].atoms = vec![Atom::G; burners];
            let mut rng = Rng::new(3);
            let mut count = 0;
            for _ in 0..6_000 {
                cell.energy = 0.0;
                if cell.burn(1.0 / 60.0, &mut rng).is_some() {
                    count += 1;
                    assert_eq!(cell.energy, ATOM_ENERGY);
                }
            }
            assert_eq!(cell.stock.iter().sum::<u16>(), 160 - count);
            count
        };
        assert!(burnt(6) > burnt(0) * 3);
        let mut full = Cell::new(RICH);
        full.energy = MAX_ENERGY;
        assert_eq!(full.burn(1e9, &mut Rng::new(1)), None);
        let mut spent = Cell::new(RICH);
        (spent.charged, spent.energy) = (0, 0.0);
        assert_eq!(
            spent.burn(1e9, &mut Rng::new(1)),
            None,
            "nothing left to burn"
        );
    }

    #[test]
    fn without_energy_no_ribosome_reads() {
        let mut bench = Bench::new(&"CGT CAA ".repeat(4));
        bench.cell.energy = 0.0;
        for _ in 0..50 {
            bench
                .cell
                .step(0.0, 1.0, 0.0, &bench.dna, &bench.fold, &mut bench.rng);
        }
        assert!(bench.cell.chains[3].atoms.is_empty());
        assert_eq!(bench.cell.ribosomes[0].head, 0);
    }

    #[test]
    fn atoms_are_neither_made_nor_lost() {
        let mut rng = Rng::new(77);
        for _ in 0..60 {
            let dna = Dna::random(&mut rng);
            let mut bench = Bench::new(&dna.to_string());
            for chain in &mut bench.cell.chains {
                chain.signal = 0.7;
            }
            let before = bench.cell.atoms();
            bench.run(20.0);
            assert_eq!(bench.cell.atoms(), before, "{dna}");
        }
    }
}
