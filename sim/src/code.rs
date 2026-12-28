//! The lab's own little language, written in atoms: three of them make an instruction. The first
//! two say what to do, the third on what. The first atom alone gives the family: A counts, C
//! makes, G compares, T leads the ribosome that reads.
//!
//! No instruction speaks of swimming or turning: a strand only has chains of atoms made and
//! grains released, and movement is what comes out of them (`cell`). Every triplet means
//! something, so no mutation ever makes an invalid strand.

use crate::dna::Atom;

pub const ATOMS_PER_INSTRUCTION: usize = 3;
pub const INSTRUCTION_COUNT: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Instruction {
    /// The charge becomes the number of grains `x` around the ribosome.
    Read,
    Add,
    Subtract,
    Divide,
    /// Adds an atom `x` at the end of the chain on the side aimed at.
    Build,
    /// Releases a grain `x`, and one more for each unit of charge, which it empties.
    Release,
    /// Chains are now made on side `x`.
    Aim,
    /// Chains made from now on answer to grains `x`.
    Tune,
    IfAtLeast,
    IfBelow,
    IfPresent,
    IfAbsent,
    Marker,
    Jump,
    /// Stays here until a grain `x` comes, and takes it.
    Wait,
    /// Copies what follows, up to the marker `x`, as a messenger, and goes on after it. With no
    /// such marker ahead, copies the whole line: a strand makes a daughter strand.
    Copy,
}

/// What the third atom of an instruction stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operand {
    /// From 1 (A) to 4 (T).
    Number,
    /// A kind of grain, and what a chain tuned to it feels.
    Grain,
    /// The atom itself.
    Atom,
    Side,
    Marker,
}

impl Instruction {
    pub const ALL: [Instruction; INSTRUCTION_COUNT] = [
        Instruction::Read,
        Instruction::Add,
        Instruction::Subtract,
        Instruction::Divide,
        Instruction::Build,
        Instruction::Release,
        Instruction::Aim,
        Instruction::Tune,
        Instruction::IfAtLeast,
        Instruction::IfBelow,
        Instruction::IfPresent,
        Instruction::IfAbsent,
        Instruction::Marker,
        Instruction::Jump,
        Instruction::Wait,
        Instruction::Copy,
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

    pub fn operand(self) -> Operand {
        match self {
            Instruction::Add
            | Instruction::Subtract
            | Instruction::Divide
            | Instruction::IfAtLeast
            | Instruction::IfBelow => Operand::Number,
            Instruction::Read
            | Instruction::Release
            | Instruction::Tune
            | Instruction::IfPresent
            | Instruction::IfAbsent
            | Instruction::Wait => Operand::Grain,
            Instruction::Build => Operand::Atom,
            Instruction::Aim => Operand::Side,
            Instruction::Marker | Instruction::Jump | Instruction::Copy => Operand::Marker,
        }
    }

    /// What it does, in French like the rest of the interface; the operand comes after.
    pub fn label(self) -> &'static str {
        match self {
            Instruction::Read => "compte les grains",
            Instruction::Add => "ajoute",
            Instruction::Subtract => "retire",
            Instruction::Divide => "divise par",
            Instruction::Build => "accroche un atome",
            Instruction::Release => "relâche des grains",
            Instruction::Aim => "vise",
            Instruction::Tune => "accorde sur",
            Instruction::IfAtLeast => "si charge ≥",
            Instruction::IfBelow => "si charge <",
            Instruction::IfPresent => "si un grain",
            Instruction::IfAbsent => "si aucun grain",
            Instruction::Marker => "repère",
            Instruction::Jump => "saute au repère",
            Instruction::Wait => "attend un grain",
            Instruction::Copy => "copie jusqu'au repère",
        }
    }

    /// What it does, in English.
    pub fn label_en(self) -> &'static str {
        match self {
            Instruction::Read => "count grains",
            Instruction::Add => "add",
            Instruction::Subtract => "subtract",
            Instruction::Divide => "divide by",
            Instruction::Build => "attach an atom",
            Instruction::Release => "release grains",
            Instruction::Aim => "aim",
            Instruction::Tune => "tune to",
            Instruction::IfAtLeast => "if charge ≥",
            Instruction::IfBelow => "if charge <",
            Instruction::IfPresent => "if a grain",
            Instruction::IfAbsent => "if no grain",
            Instruction::Marker => "marker",
            Instruction::Jump => "jump to marker",
            Instruction::Wait => "wait for a grain",
            Instruction::Copy => "copy up to marker",
        }
    }
}

/// What a grain, or a chain tuned to it, is about: name in English, in French.
pub fn sense_name(atom: Atom) -> (&'static str, &'static str) {
    match atom {
        Atom::A => ("food", "nourriture"),
        Atom::C => ("light", "lumière"),
        Atom::G => ("heat", "chaleur"),
        Atom::T => ("touch", "contact"),
    }
}

/// An instruction as read on the strand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Op {
    pub instruction: Instruction,
    pub atom: Atom,
}

impl Op {
    pub fn read(atoms: [Atom; ATOMS_PER_INSTRUCTION]) -> Self {
        let [family, which, atom] = atoms;
        Self {
            instruction: Instruction::ALL[family.index() * 4 + which.index()],
            atom,
        }
    }

    pub fn atoms(self) -> [Atom; ATOMS_PER_INSTRUCTION] {
        let [family, which] = self.instruction.atoms();
        [family, which, self.atom]
    }

    /// The third atom as a number, from 1 (A) to 4 (T).
    pub fn number(self) -> u8 {
        self.atom.index() as u8 + 1
    }

    /// The instruction and its operand in words.
    pub fn describe(self, french: bool) -> String {
        let pick = |(en, fr): (&'static str, &'static str)| if french { fr } else { en };
        let label = pick((self.instruction.label_en(), self.instruction.label()));
        let letter = self.atom.letter();
        match self.instruction.operand() {
            Operand::Number => format!("{label} {}", self.number()),
            Operand::Grain if self.instruction == Instruction::Tune => {
                format!("{label} {letter}, {}", pick(sense_name(self.atom)))
            }
            Operand::Grain | Operand::Marker => format!("{label} {letter}"),
            Operand::Atom => {
                let role = match self.atom {
                    Atom::A => ("pushes", "pousse"),
                    Atom::C => ("senses", "sent"),
                    Atom::G => ("burns", "brûle"),
                    Atom::T => ("grips", "attrape"),
                };
                format!("{label} {letter}, {}", pick(role))
            }
            Operand::Side => {
                let side = match self.atom {
                    Atom::A => ("the front", "l'avant"),
                    Atom::C => ("the left", "la gauche"),
                    Atom::G => ("the right", "la droite"),
                    Atom::T => ("the back", "l'arrière"),
                };
                format!("{label} {}", pick(side))
            }
        }
    }
}

/// The place just after the next marker `atom` on a line of `length` instructions, looking
/// forward from `from` and round the end.
pub fn find_marker(
    read: impl Fn(usize) -> Option<Op>,
    length: usize,
    from: usize,
    atom: Atom,
) -> Option<usize> {
    let marker = Op {
        instruction: Instruction::Marker,
        atom,
    };
    (0..length)
        .map(|k| (from + k) % length)
        .find(|&at| read(at) == Some(marker))
}

/// Whether a piece of code makes copies of itself when read: it has a copy to a marker it does not
/// hold further on.
pub fn copies_itself(code: &[Op]) -> bool {
    code.iter().enumerate().any(|(at, op)| {
        let marker = Op {
            instruction: Instruction::Marker,
            atom: op.atom,
        };
        op.instruction == Instruction::Copy && !code[at + 1..].contains(&marker)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_triplet_is_an_instruction_of_its_own() {
        let mut seen = std::collections::HashSet::new();
        for a in Atom::ALL {
            for b in Atom::ALL {
                for c in Atom::ALL {
                    let op = Op::read([a, b, c]);
                    assert_eq!(op.atoms(), [a, b, c]);
                    assert!(seen.insert(op.describe(true)), "{}", op.describe(true));
                    assert!(!op.describe(false).is_empty());
                }
            }
        }
        assert_eq!(seen.len(), 64);
    }

    #[test]
    fn markers_are_found_ahead_then_round_the_end() {
        let line: Vec<Op> = ["TAC", "ACA", "TAC", "TAG"]
            .iter()
            .map(|t| {
                let atoms: Vec<Atom> = t.chars().map(|c| Atom::from_letter(c).unwrap()).collect();
                Op::read([atoms[0], atoms[1], atoms[2]])
            })
            .collect();
        let find = |from, atom| find_marker(|i| line.get(i).copied(), line.len(), from, atom);
        assert_eq!(find(1, Atom::C), Some(2));
        assert_eq!(find(3, Atom::C), Some(0));
        assert_eq!(find(0, Atom::T), None);
    }
}
