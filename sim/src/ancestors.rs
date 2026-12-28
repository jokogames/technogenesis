//! The strands written by hand a new lab opens with, among strands drawn at random. They are
//! programs like any other: rays, errors and fusions rewrite them from the first minute.
//! Each builds a G somewhere: that is where it burns what it eats. Each
//! releases grains that plug its membrane, and copies itself whole: no marker T, so `TTT` copies
//! everything.

use crate::dna::Dna;

/// A strand, what it is known for in English, in French.
pub struct Ancestor {
    pub code: &'static str,
    pub name: &'static str,
    pub name_fr: &'static str,
}

pub const ANCESTORS: [Ancestor; 4] = [
    // Feels light on both sides, each side with its own push: the side lit pushes, the body turns
    // away. When the grains reach the ribosome it releases more, and both sides push.
    Ancestor {
        code: "TAA CGC CTC CAC CAA CGG CAC CAA CGT CAG CCG TTT GTC TCA ACT CCC",
        name: "flees the light",
        name_fr: "fuit la lumière",
    },
    // A tail, and grains released again and again to keep it beating.
    Ancestor {
        code: "CGT CTA CAA CAG CAT CAA ACT CCA CCG TTT",
        name: "swims",
        name_fr: "nage",
    },
    // Feels food on its left, pushes on its right: it turns towards what it feels, and its tail
    // grips what comes near.
    Ancestor {
        code: "CTA CGC CAC CGG CAA CGT CAA CAG CAT ACA CCA CCG TTT",
        name: "seeks food",
        name_fr: "cherche à manger",
    },
    // Has its tail made by messengers, and draws back from what it touches.
    Ancestor {
        code: "TTG CTA CGT CAA CAG CAT ACC CCA TAG CTT CGA CAC CAA CCG TTT",
        name: "sends messengers",
        name_fr: "envoie des messagers",
    },
];

/// The ancestor at this place in the list, round and round.
pub fn ancestor(at: usize) -> Dna {
    let code = ANCESTORS[at % ANCESTORS.len()].code;
    Dna::parse(code).expect("every ancestor is a valid strand")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_ancestor_is_a_strand() {
        for (i, a) in ANCESTORS.iter().enumerate() {
            assert_eq!(ancestor(i).to_string(), a.code);
        }
    }
}
