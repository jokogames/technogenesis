//! The lab's simulation, without any rendering: atoms that are never made nor lost, strands of
//! them that are read as instructions, the life forms that build themselves by them and move by
//! what they built, how two of them make a child, and the water and rays that harm and change it
//! all. Deterministic: the same seed and settings always grow the same lab.

pub mod ancestors;
pub mod basin;
pub mod cell;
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

pub use basin::{Basin, Current, Shape};
pub use cell::{
    Cell, Chain, Grain, MAX_ENERGY, Messenger, PLATES, Ribosome, SIDES, Stock, Track, plate_angle,
};
pub use code::{ATOMS_PER_INSTRUCTION, INSTRUCTION_COUNT, Instruction, Op};
pub use dna::{Atom, Dna, FusionNotes, MAX_INSTRUCTIONS, MIN_INSTRUCTIONS, Site};
pub use life::{Fate, LifeForm, LifeId};
pub use params::{Knob, Params};
pub use rays::Ray;
pub use rng::Rng;
pub use traits::Traits;
pub use water::{LooseAtom, Piece, Water};
pub use world::{Census, Event, STEP, Totals, World};
