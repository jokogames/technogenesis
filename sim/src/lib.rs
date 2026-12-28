//! The lab's simulation, without any rendering: strands of DNA that are lines of instructions,
//! the life forms that live by them, how two of them fuse into a child, and the water and rays
//! that harm and change the strands. Deterministic: the same seed and settings always grow the
//! same lab.

pub mod code;
pub mod dna;
pub mod fold;
pub mod life;
pub mod params;
pub mod rays;
pub mod rng;
pub mod traits;
pub mod water;
pub mod world;

pub use code::{ATOMS_PER_INSTRUCTION, INSTRUCTION_COUNT, Instruction, Op};
pub use dna::{Atom, Dna, FusionNotes, MAX_INSTRUCTIONS, MIN_INSTRUCTIONS, Site};
pub use life::{Fate, LifeForm, LifeId};
pub use params::{Knob, Params};
pub use rays::Ray;
pub use rng::Rng;
pub use traits::Traits;
pub use water::{LooseAtom, Water};
pub use world::{Census, Event, STEP, Totals, World};
