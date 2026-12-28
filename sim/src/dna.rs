//! The DNA of a life form: a line of atoms (A, C, G, T), read three by three as the instructions
//! of `code`. Its length varies from one life form to another, and what surrounds it can swap an
//! atom or tear one out: the hole it leaves makes its instruction unreadable until another atom,
//! not always the same one, takes the place.

use crate::code::{ATOMS_PER_INSTRUCTION, INSTRUCTION_COUNT, Op};
use crate::rng::Rng;
use std::fmt;

/// A strand holds between this many instructions...
pub const MIN_INSTRUCTIONS: usize = 6;
/// ...and this many.
pub const MAX_INSTRUCTIONS: usize = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Atom {
    A,
    C,
    G,
    T,
}

impl Atom {
    pub const ALL: [Atom; 4] = [Atom::A, Atom::C, Atom::G, Atom::T];

    pub fn from_index(index: usize) -> Self {
        Self::ALL[index % 4]
    }

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn letter(self) -> char {
        match self {
            Atom::A => 'A',
            Atom::C => 'C',
            Atom::G => 'G',
            Atom::T => 'T',
        }
    }

    pub fn from_letter(letter: char) -> Option<Self> {
        Self::ALL.into_iter().find(|a| a.letter() == letter)
    }

    pub fn random(rng: &mut Rng) -> Self {
        Self::from_index(rng.below(4))
    }

    /// Any atom but this one.
    pub fn other(self, rng: &mut Rng) -> Self {
        Self::from_index(self.index() + 1 + rng.below(3))
    }
}

/// A place on the strand: an atom, or the hole one left.
pub type Site = Option<Atom>;

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Dna {
    /// Always whole instructions, `MIN_INSTRUCTIONS` to `MAX_INSTRUCTIONS` of them.
    sites: Vec<Site>,
}

impl Dna {
    /// A strand of the first life forms: 12 to 24 instructions drawn at random.
    pub fn random(rng: &mut Rng) -> Self {
        let instructions = 12 + rng.below(13);
        Self {
            sites: (0..instructions * ATOMS_PER_INSTRUCTION)
                .map(|_| Some(Atom::random(rng)))
                .collect(),
        }
    }

    /// Reads a strand as `Display` writes it: letters, `-` for a hole, spaces ignored. `None` for
    /// anything else, or a length no strand has.
    pub fn parse(text: &str) -> Option<Self> {
        let sites = text
            .chars()
            .filter(|c| !c.is_whitespace())
            .map(|c| match c {
                '-' => Some(None),
                _ => Atom::from_letter(c).map(Some),
            })
            .collect::<Option<Vec<Site>>>()?;
        let whole = sites.len().is_multiple_of(ATOMS_PER_INSTRUCTION);
        let instructions = sites.len() / ATOMS_PER_INSTRUCTION;
        (whole && (MIN_INSTRUCTIONS..=MAX_INSTRUCTIONS).contains(&instructions))
            .then_some(Self { sites })
    }

    pub fn from_atoms(atoms: &[Atom]) -> Self {
        Self {
            sites: atoms.iter().copied().map(Some).collect(),
        }
    }

    /// What a daughter strand is copied from: this one, on which rarely a few instructions come
    /// twice, are skipped, or one is reversed.
    pub fn model(&self, rng: &mut Rng) -> (Vec<Site>, FusionNotes) {
        let mut sites = self.sites.clone();
        let mut notes = FusionNotes::default();
        rearrange(&mut sites, &mut notes, rng);
        (sites, notes)
    }

    pub fn sites(&self) -> &[Site] {
        &self.sites
    }

    /// How many instructions long the strand is.
    pub fn instructions(&self) -> usize {
        self.sites.len() / ATOMS_PER_INSTRUCTION
    }

    /// The three places of an instruction.
    pub fn triplet(&self, at: usize) -> &[Site] {
        &self.sites[at * ATOMS_PER_INSTRUCTION..(at + 1) * ATOMS_PER_INSTRUCTION]
    }

    /// The instruction at this place, `None` when a hole makes it unreadable.
    pub fn read(&self, at: usize) -> Option<Op> {
        match self.triplet(at) {
            &[Some(a), Some(b), Some(c)] => Some(Op::read([a, b, c])),
            _ => None,
        }
    }

    /// How many times each instruction is on the strand.
    pub fn tally(&self) -> [u32; INSTRUCTION_COUNT] {
        let mut tally = [0; INSTRUCTION_COUNT];
        for op in (0..self.instructions()).filter_map(|i| self.read(i)) {
            tally[op.instruction.index()] += 1;
        }
        tally
    }

    /// How many of each atom, in the order of `Atom::ALL`.
    pub fn composition(&self) -> [u32; 4] {
        let mut count = [0; 4];
        for atom in self.sites.iter().flatten() {
            count[atom.index()] += 1;
        }
        count
    }

    pub fn holes(&self) -> usize {
        self.sites.iter().filter(|s| s.is_none()).count()
    }

    /// Puts another atom at this place; returns the one that was there, `None` on a hole, which
    /// stays one.
    pub fn swap(&mut self, at: usize, atom: Atom) -> Option<Atom> {
        self.sites[at]
            .as_mut()
            .map(|here| std::mem::replace(here, atom))
    }

    /// Tears the atom out of this place, leaving a hole.
    pub fn tear(&mut self, at: usize) -> Option<Atom> {
        self.sites[at].take()
    }

    /// Puts an atom in a hole; false when the place is taken.
    pub fn fill(&mut self, at: usize, atom: Atom) -> bool {
        let empty = self.sites[at].is_none();
        if empty {
            self.sites[at] = Some(atom);
        }
        empty
    }

    /// A copy in which each atom has `error_rate` chances of coming out as another one, and each
    /// hole is filled at random; returns it and how many places changed.
    pub fn copy_with_errors(&self, error_rate: f32, rng: &mut Rng) -> (Dna, u32) {
        let mut copy = self.clone();
        let mut errors = 0;
        for site in &mut copy.sites {
            let copied = match *site {
                Some(atom) if !rng.chance(error_rate) => atom,
                Some(atom) => {
                    errors += 1;
                    atom.other(rng)
                }
                None => {
                    errors += 1;
                    Atom::random(rng)
                }
            };
            *site = Some(copied);
        }
        (copy, errors)
    }

    /// How different two codes are, from 0 (the same instructions, in any order) to 1 (none in
    /// common).
    pub fn difference(&self, other: &Dna) -> f32 {
        let (a, b) = (self.tally(), other.tally());
        let total: u32 = a.iter().chain(&b).sum();
        let apart: u32 = a.iter().zip(&b).map(|(x, y)| x.abs_diff(*y)).sum();
        apart as f32 / total.max(1) as f32
    }

    /// A number that stays the same for the same strand, to seed what a life form draws.
    pub fn fingerprint(&self) -> u64 {
        self.sites.iter().fold(0xcbf2_9ce4_8422_2325, |hash, site| {
            let value = site.map_or(4, |atom| atom.index() as u64);
            (hash ^ value).wrapping_mul(0x0100_0000_01b3)
        })
    }
}

impl fmt::Display for Dna {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, site) in self.sites.iter().enumerate() {
            if i > 0 && i % ATOMS_PER_INSTRUCTION == 0 {
                write!(f, " ")?;
            }
            write!(f, "{}", site.map_or('-', Atom::letter))?;
        }
        Ok(())
    }
}

impl fmt::Debug for Dna {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Dna({self})")
    }
}

/// What happened while a strand was copied, or two were fused, for the lab to tell.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FusionNotes {
    /// Atoms miscopied before the strands met.
    pub copy_errors: u32,
    /// Where the child's strand switches from one parent to the other.
    pub crossovers: u32,
    /// Instructions written twice in a row.
    pub duplicated: u32,
    /// Instructions lost.
    pub deleted: u32,
    /// Instructions whose atoms came out reversed.
    pub inverted: u32,
}

const DUPLICATION_CHANCE: f32 = 0.08;
const DELETION_CHANCE: f32 = 0.08;
const INVERSION_CHANCE: f32 = 0.03;

/// The child of two life forms that touched: both strands are copied (with errors), then crossed
/// over at one to three places, and rarely a few instructions are written twice, lost, or one is
/// reversed. Past the end of the shorter strand, the child follows the parent it was on.
pub fn fuse(a: &Dna, b: &Dna, copy_error: f32, rng: &mut Rng) -> (Dna, FusionNotes) {
    let mut notes = FusionNotes::default();
    let (copy_a, errors_a) = a.copy_with_errors(copy_error, rng);
    let (copy_b, errors_b) = b.copy_with_errors(copy_error, rng);
    notes.copy_errors = errors_a + errors_b;

    let shared = copy_a.sites.len().min(copy_b.sites.len());
    let mut cuts: Vec<usize> = (0..1 + rng.below(3))
        .map(|_| 1 + rng.below(shared - 1))
        .collect();
    cuts.sort_unstable();
    cuts.dedup();
    notes.crossovers = cuts.len() as u32;

    let (mut from, mut to) = if rng.chance(0.5) {
        (&copy_a, &copy_b)
    } else {
        (&copy_b, &copy_a)
    };
    let mut sites = Vec::with_capacity(copy_a.sites.len().max(copy_b.sites.len()));
    for cut in cuts {
        sites.extend_from_slice(&from.sites[sites.len()..cut]);
        std::mem::swap(&mut from, &mut to);
    }
    sites.extend_from_slice(&from.sites[sites.len()..]);
    rearrange(&mut sites, &mut notes, rng);
    (Dna { sites }, notes)
}

/// Rarely, a few instructions are written twice, lost, or one is reversed.
fn rearrange(sites: &mut Vec<Site>, notes: &mut FusionNotes, rng: &mut Rng) {
    let length = |sites: &[Site]| sites.len() / ATOMS_PER_INSTRUCTION;
    if rng.chance(DUPLICATION_CHANCE) {
        let count = (1 + rng.below(4)).min(MAX_INSTRUCTIONS - length(sites));
        let start = rng.below(length(sites) - count + 1) * ATOMS_PER_INSTRUCTION;
        let end = start + count * ATOMS_PER_INSTRUCTION;
        let run = sites[start..end].to_vec();
        sites.splice(end..end, run);
        notes.duplicated = count as u32;
    }
    if rng.chance(DELETION_CHANCE) {
        let count = (1 + rng.below(4)).min(length(sites) - MIN_INSTRUCTIONS);
        let start = rng.below(length(sites) - count + 1) * ATOMS_PER_INSTRUCTION;
        sites.drain(start..start + count * ATOMS_PER_INSTRUCTION);
        notes.deleted = count as u32;
    }
    if rng.chance(INVERSION_CHANCE) {
        let start = rng.below(length(sites)) * ATOMS_PER_INSTRUCTION;
        sites[start..start + ATOMS_PER_INSTRUCTION].reverse();
        notes.inverted = 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::code::Instruction;

    fn strand(text: &str) -> Dna {
        Dna::parse(text).expect("a strand")
    }

    fn places_apart(a: &Dna, b: &Dna) -> usize {
        a.sites.iter().zip(&b.sites).filter(|(x, y)| x != y).count()
    }

    #[test]
    fn a_strand_reads_as_instructions() {
        let dna = strand("TAG GGA AAT CTC TGA CAG GAA CCC AAA");
        let first = dna.read(1).expect("readable");
        assert_eq!(
            (first.instruction, first.atom),
            (Instruction::IfPresent, Atom::A)
        );
        for at in 0..dna.instructions() {
            let triplet = dna.read(at).expect("readable").atoms().map(Some);
            assert_eq!(dna.triplet(at), triplet);
        }
    }

    #[test]
    fn text_goes_both_ways() {
        let text = "TAG G-A AAT CTC TGA CAG";
        assert_eq!(strand(text).to_string(), text);
        assert_eq!(Dna::parse("AAA AAA"), None, "too short");
        assert_eq!(Dna::parse(&"A".repeat(19)), None, "not whole");
        assert_eq!(Dna::parse(&"AAX".repeat(8)), None);
    }

    #[test]
    fn a_hole_hides_its_instruction_until_filled() {
        let mut dna = strand(&"AAA".repeat(8));
        assert_eq!(dna.tear(4), Some(Atom::A));
        assert_eq!(dna.tear(4), None);
        assert_eq!(dna.holes(), 1);
        assert_eq!(dna.read(1), None);
        assert!(dna.read(0).is_some() && dna.read(2).is_some());
        assert!(dna.fill(4, Atom::T));
        assert!(!dna.fill(4, Atom::C));
        assert_eq!(
            dna.read(1).map(|op| op.instruction),
            Some(Instruction::Divide),
            "another atom, another instruction"
        );
    }

    #[test]
    fn a_swap_gives_the_old_atom_back() {
        let mut dna = strand(&"AAA".repeat(8));
        let before = dna.clone();
        assert_eq!(dna.swap(5, Atom::G), Some(Atom::A));
        assert_eq!(dna.sites()[5], Some(Atom::G));
        assert_eq!(places_apart(&before, &dna), 1);
        dna.tear(5);
        assert_eq!(dna.swap(5, Atom::G), None);
    }

    #[test]
    fn copy_errors_follow_the_rate() {
        let mut rng = Rng::new(4);
        let dna = Dna::random(&mut rng);
        let (exact, errors) = dna.copy_with_errors(0.0, &mut rng);
        assert_eq!((places_apart(&exact, &dna), errors), (0, 0));
        let (changed, errors) = dna.copy_with_errors(1.0, &mut rng);
        assert_eq!(places_apart(&changed, &dna), dna.sites().len());
        assert_eq!(errors as usize, dna.sites().len());
    }

    #[test]
    fn a_copy_has_no_hole() {
        let mut rng = Rng::new(9);
        let mut dna = Dna::random(&mut rng);
        dna.tear(3);
        dna.tear(10);
        let (copy, errors) = dna.copy_with_errors(0.0, &mut rng);
        assert_eq!((copy.holes(), errors), (0, 2));
    }

    #[test]
    fn fusion_takes_each_atom_from_a_parent() {
        let mut rng = Rng::new(5);
        let mut checked = 0;
        for _ in 0..300 {
            let a = Dna::random(&mut rng);
            let b = Dna::random(&mut rng);
            let (child, notes) = fuse(&a, &b, 0.0, &mut rng);
            assert!((1..=3).contains(&notes.crossovers));
            assert_eq!(notes.copy_errors, 0);
            if notes.duplicated + notes.deleted + notes.inverted == 0 {
                checked += 1;
                let length = child.sites().len();
                assert!(length == a.sites().len() || length == b.sites().len());
                for (i, site) in child.sites().iter().enumerate() {
                    assert!(Some(site) == a.sites().get(i) || Some(site) == b.sites().get(i));
                }
            }
        }
        assert!(checked > 200);
    }

    #[test]
    fn fusion_mixes_both_parents() {
        let mut rng = Rng::new(6);
        let a = strand(&"AAA".repeat(16));
        let b = strand(&"TTT".repeat(16));
        for _ in 0..100 {
            let [from_a, _, _, from_b] = fuse(&a, &b, 0.0, &mut rng).0.composition();
            // A deletion can take one parent's few atoms away, never both parents'.
            assert!(from_a + from_b >= 36);
        }
    }

    #[test]
    fn lengths_vary_within_bounds() {
        let mut rng = Rng::new(7);
        let mut dna = Dna::random(&mut rng);
        let mut lengths = std::collections::HashSet::new();
        for _ in 0..5_000 {
            dna = fuse(&dna, &dna, 0.0, &mut rng).0;
            assert!(dna.sites().len().is_multiple_of(ATOMS_PER_INSTRUCTION));
            assert!((MIN_INSTRUCTIONS..=MAX_INSTRUCTIONS).contains(&dna.instructions()));
            lengths.insert(dna.instructions());
        }
        assert!(lengths.len() > 10);
    }

    #[test]
    fn difference_compares_the_codes() {
        let a = strand(&"AAA".repeat(8));
        let b = strand(&"TTT".repeat(12));
        assert_eq!(a.difference(&a), 0.0);
        assert_eq!(a.difference(&b), 1.0);
    }

    #[test]
    fn fingerprint_follows_the_strand() {
        let mut rng = Rng::new(8);
        let a = Dna::random(&mut rng);
        let mut b = a.clone();
        assert_eq!(a.fingerprint(), b.fingerprint());
        b.tear(0);
        assert_ne!(a.fingerprint(), b.fingerprint());
    }
}
