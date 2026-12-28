//! The lab's own little language, written in atoms: three of them make an instruction. The first
//! two say which one, the third how strong. The first atom alone gives the family: A moves,
//! C acts on the body, G turns towards something around, T decides what is read next.
//!
//! So every triplet means something, and where a mutation lands matters: on the third atom it
//! nudges a strength, on the first it can turn a swimmer into a thinker.

use crate::dna::Atom;

pub const ATOMS_PER_INSTRUCTION: usize = 3;
pub const INSTRUCTION_COUNT: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Instruction {
    Swim,
    TurnLeft,
    TurnRight,
    Brake,
    Mend,
    Open,
    Attract,
    Curl,
    FaceOther,
    FleeLight,
    FaceWarm,
    FaceCold,
    IfLight,
    IfNear,
    IfHurt,
    Repeat,
}

impl Instruction {
    pub const ALL: [Instruction; INSTRUCTION_COUNT] = [
        Instruction::Swim,
        Instruction::TurnLeft,
        Instruction::TurnRight,
        Instruction::Brake,
        Instruction::Mend,
        Instruction::Open,
        Instruction::Attract,
        Instruction::Curl,
        Instruction::FaceOther,
        Instruction::FleeLight,
        Instruction::FaceWarm,
        Instruction::FaceCold,
        Instruction::IfLight,
        Instruction::IfNear,
        Instruction::IfHurt,
        Instruction::Repeat,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    /// The first two atoms of its triplet.
    pub fn atoms(self) -> [Atom; 2] {
        [
            Atom::from_index(self.index() / 4),
            Atom::from_index(self.index() % 4),
        ]
    }

    /// Whether it looks at what surrounds the life form.
    pub fn senses(self) -> bool {
        matches!(
            self,
            Instruction::FaceOther
                | Instruction::FleeLight
                | Instruction::FaceWarm
                | Instruction::FaceCold
        )
    }

    /// What it does, in French like the rest of the interface.
    pub fn label(self) -> &'static str {
        match self {
            Instruction::Swim => "nage",
            Instruction::TurnLeft => "tourne à gauche",
            Instruction::TurnRight => "tourne à droite",
            Instruction::Brake => "freine",
            Instruction::Mend => "répare la membrane",
            Instruction::Open => "s'ouvre à la fusion",
            Instruction::Attract => "attire des atomes",
            Instruction::Curl => "replie son brin",
            Instruction::FaceOther => "vers une autre forme",
            Instruction::FleeLight => "dos à la lumière",
            Instruction::FaceWarm => "vers le chaud",
            Instruction::FaceCold => "vers le froid",
            Instruction::IfLight => "si lumière",
            Instruction::IfNear => "si voisine",
            Instruction::IfHurt => "si abîmée",
            Instruction::Repeat => "répète",
        }
    }

    /// What it does, in English.
    pub fn label_en(self) -> &'static str {
        match self {
            Instruction::Swim => "swim",
            Instruction::TurnLeft => "turn left",
            Instruction::TurnRight => "turn right",
            Instruction::Brake => "brake",
            Instruction::Mend => "mend membrane",
            Instruction::Open => "open to fusion",
            Instruction::Attract => "attract atoms",
            Instruction::Curl => "curl its strand",
            Instruction::FaceOther => "face another form",
            Instruction::FleeLight => "back to the light",
            Instruction::FaceWarm => "face the warm",
            Instruction::FaceCold => "face the cold",
            Instruction::IfLight => "if light",
            Instruction::IfNear => "if a neighbor",
            Instruction::IfHurt => "if hurt",
            Instruction::Repeat => "repeat",
        }
    }
}

/// An instruction as read on the strand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Op {
    pub instruction: Instruction,
    /// From 1 (A) to 4 (T). For a condition, how many instructions it skips when false; for a
    /// repeat, how many it goes back.
    pub strength: u8,
}

impl Op {
    pub fn read(atoms: [Atom; ATOMS_PER_INSTRUCTION]) -> Self {
        let [family, which, strength] = atoms.map(Atom::index);
        Self {
            instruction: Instruction::ALL[family * 4 + which],
            strength: strength as u8 + 1,
        }
    }
}

/// Where a life form is in the reading of its own code. It reads one instruction after another,
/// and starts again at the end.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Reader {
    /// The next instruction to read.
    pub head: usize,
    /// Part of the next reading already done, from 0 to 1.
    pub progress: f32,
    /// The repeats already done in this pass, one bit per place on the strand: each goes back
    /// only once, so that the end of the strand is always reached.
    repeated: u64,
}

impl Reader {
    /// Moves on to the next instruction, `skip` further, on a strand of `length` instructions.
    pub fn advance(&mut self, skip: usize, length: usize) {
        self.head += 1 + skip;
        if self.head >= length {
            self.head = 0;
            self.repeated = 0;
        }
    }

    /// Goes back `by` instructions from a repeat, unless it already did in this pass.
    pub fn go_back(&mut self, by: usize, length: usize) {
        let bit = 1u64 << (self.head % 64);
        if self.repeated & bit == 0 {
            self.repeated |= bit;
            self.head = self.head.saturating_sub(by);
        } else {
            self.advance(0, length);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_triplet_is_an_instruction() {
        for (i, instruction) in Instruction::ALL.into_iter().enumerate() {
            assert_eq!(instruction.index(), i);
            let [a, b] = instruction.atoms();
            for (k, c) in Atom::ALL.into_iter().enumerate() {
                let op = Op::read([a, b, c]);
                assert_eq!(op.instruction, instruction);
                assert_eq!(op.strength as usize, k + 1);
            }
        }
    }

    #[test]
    fn the_first_atom_gives_the_family() {
        assert_eq!(Instruction::Swim.atoms(), [Atom::A, Atom::A]);
        assert_eq!(Instruction::Curl.atoms(), [Atom::C, Atom::T]);
        assert_eq!(Instruction::FaceOther.atoms(), [Atom::G, Atom::A]);
        assert_eq!(Instruction::Repeat.atoms(), [Atom::T, Atom::T]);
    }

    #[test]
    fn repeats_never_trap_the_reader() {
        // The worst strand: nothing but repeats going back as far as they can.
        let length = 40;
        let mut reader = Reader::default();
        let mut reads = 0;
        loop {
            reader.go_back(4, length);
            reads += 1;
            if reader == Reader::default() {
                break;
            }
            assert!(reads < 1_000, "the end is never reached");
        }
    }

    #[test]
    fn the_reader_starts_again_at_the_end() {
        let mut reader = Reader {
            head: 7,
            ..Reader::default()
        };
        reader.advance(4, 9);
        assert_eq!(reader.head, 0);
    }
}
