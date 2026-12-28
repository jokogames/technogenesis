//! What the lab lets one change: everything but the life forms themselves.

use crate::basin::{Basin, Current, Shape};

/// The lab's settings. Changed at any moment, they apply from the next step, except the initial
/// population and atoms, which apply to the next new lab.
#[derive(Clone, Debug, PartialEq)]
pub struct Params {
    pub seed: u64,
    /// Life forms a new lab starts with.
    pub initial_population: u32,
    /// The width of the water, in lab units.
    pub arena: f32,
    pub shape: Shape,
    /// Out on one side, in on the other, where the shape allows it.
    pub endless: bool,
    pub current: Current,
    /// Seconds of a day and a night; 0 for no day at all.
    pub day: f32,
    /// Multiplies how fast warmth and light charge the spent atoms: all the energy of the lab.
    pub power: f32,
    /// How thick the water is: it holds bodies back.
    pub thickness: f32,
    /// Loose atoms in the water when a lab opens.
    pub atoms: u32,
    /// New atoms that come up from the warm spots each second.
    pub springs: f32,
    /// Nothing comes up while the lab holds this many atoms, those of the bodies included.
    pub max_atoms: u32,
    /// No fusion makes a child beyond this many life forms.
    pub max_population: u32,
    /// Chance for each atom to be miscopied when two strands fuse.
    pub copy_error: f32,
    /// Multiplies every life form's rest between fusions.
    pub fusion_rest: f32,
    /// Multiplies how hard every chain pushes.
    pub drift: f32,
    /// Multiplies how fast everything wears out by itself: membranes and chains.
    pub wear: f32,
    /// Multiplies the warmth of the warm spots: strands are read faster there, lose
    /// atoms, and are copied with more errors.
    pub warmth: f32,
    /// Rays per second, on average.
    pub ray_rate: f32,
    /// Mean width of a ray, in lab units.
    pub ray_width: f32,
    /// Mean membrane a ray wears away per second, at its brightest.
    pub ray_strength: f32,
    /// Atoms a ray of strength 100 harms per second on a strand all inside it, before stability.
    pub ray_mutagen: f32,
    /// Mean seconds a ray shines.
    pub ray_duration: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            seed: 1,
            initial_population: 100,
            arena: 900.0,
            shape: Shape::Square,
            endless: false,
            current: Current::Calm,
            day: 120.0,
            power: 1.0,
            thickness: 1.0,
            atoms: 3_000,
            springs: 12.0,
            max_atoms: 15_000,
            max_population: 300,
            copy_error: 0.01,
            fusion_rest: 1.0,
            drift: 1.0,
            wear: 1.0,
            warmth: 1.0,
            ray_rate: 0.1,
            ray_width: 36.0,
            ray_strength: 45.0,
            ray_mutagen: 1.5,
            ray_duration: 1.6,
        }
    }
}

impl Params {
    pub fn basin(&self) -> Basin {
        Basin {
            shape: self.shape,
            endless: self.endless,
            current: self.current,
            half: self.arena * 0.5,
        }
    }

    /// How light the day is at a moment, from 0 (night) to 1; no day, no light but the rays.
    pub fn daylight(&self, time: f64) -> f32 {
        if self.day <= 0.0 {
            return 0.0;
        }
        let turn = (time / f64::from(self.day)).fract() as f32 * std::f32::consts::TAU;
        turn.sin().max(0.0)
    }
}

/// One setting of the lab, as the panel shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Knob {
    Arena,
    Shape,
    Endless,
    Current,
    Day,
    Power,
    Thickness,
    Atoms,
    Springs,
    MaxAtoms,
    InitialPopulation,
    MaxPopulation,
    CopyError,
    FusionRest,
    Drift,
    Wear,
    Warmth,
    RayRate,
    RayWidth,
    RayStrength,
    RayMutagen,
    RayDuration,
}

impl Knob {
    pub const ALL: [Knob; 22] = [
        Knob::Arena,
        Knob::Shape,
        Knob::Endless,
        Knob::Current,
        Knob::Day,
        Knob::Power,
        Knob::Thickness,
        Knob::Atoms,
        Knob::Springs,
        Knob::MaxAtoms,
        Knob::InitialPopulation,
        Knob::MaxPopulation,
        Knob::CopyError,
        Knob::FusionRest,
        Knob::Drift,
        Knob::Wear,
        Knob::Warmth,
        Knob::RayRate,
        Knob::RayWidth,
        Knob::RayStrength,
        Knob::RayMutagen,
        Knob::RayDuration,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Knob::Arena => "Taille du milieu",
            Knob::Shape => "Forme du milieu",
            Knob::Endless => "Bords",
            Knob::Current => "Courant",
            Knob::Day => "Durée du jour",
            Knob::Power => "Énergie de l'eau",
            Knob::Thickness => "Épaisseur de l'eau",
            Knob::Atoms => "Atomes dans l'eau",
            Knob::Springs => "Atomes neufs par seconde",
            Knob::MaxAtoms => "Atomes max",
            Knob::InitialPopulation => "Population de départ",
            Knob::MaxPopulation => "Population max",
            Knob::CopyError => "Erreurs de copie",
            Knob::FusionRest => "Repos entre fusions",
            Knob::Drift => "Force des chaînes",
            Knob::Wear => "Usure",
            Knob::Warmth => "Chaleur de l'eau",
            Knob::RayRate => "Rayons par seconde",
            Knob::RayWidth => "Largeur des rayons",
            Knob::RayStrength => "Force des rayons",
            Knob::RayMutagen => "Pouvoir mutagène",
            Knob::RayDuration => "Durée des rayons",
        }
    }

    /// The setting's name in English.
    pub fn label_en(self) -> &'static str {
        match self {
            Knob::Arena => "Size of the water",
            Knob::Shape => "Shape of the water",
            Knob::Endless => "Edges",
            Knob::Current => "Current",
            Knob::Day => "Length of a day",
            Knob::Power => "Energy in the water",
            Knob::Thickness => "Thickness of the water",
            Knob::Atoms => "Atoms in the water",
            Knob::Springs => "New atoms per second",
            Knob::MaxAtoms => "Max atoms",
            Knob::InitialPopulation => "Starting population",
            Knob::MaxPopulation => "Max population",
            Knob::CopyError => "Copy errors",
            Knob::FusionRest => "Rest between fusions",
            Knob::Drift => "Chain strength",
            Knob::Wear => "Wear",
            Knob::Warmth => "Water warmth",
            Knob::RayRate => "Rays per second",
            Knob::RayWidth => "Ray width",
            Knob::RayStrength => "Ray strength",
            Knob::RayMutagen => "Mutagenic power",
            Knob::RayDuration => "Ray duration",
        }
    }

    /// Lowest value, highest value, and how much one press changes it.
    pub fn range(self) -> (f32, f32, f32) {
        match self {
            Knob::Arena => (300.0, 3000.0, 100.0),
            Knob::Shape => (0.0, Shape::ALL.len() as f32 - 1.0, 1.0),
            Knob::Endless => (0.0, 1.0, 1.0),
            Knob::Current => (0.0, Current::ALL.len() as f32 - 1.0, 1.0),
            Knob::Day => (0.0, 600.0, 30.0),
            Knob::Power => (0.0, 5.0, 0.1),
            Knob::Thickness => (0.2, 5.0, 0.1),
            Knob::Atoms => (0.0, 12_000.0, 500.0),
            Knob::Springs => (0.0, 60.0, 2.0),
            Knob::MaxAtoms => (1_000.0, 40_000.0, 1_000.0),
            Knob::InitialPopulation => (2.0, 400.0, 10.0),
            Knob::MaxPopulation => (10.0, 800.0, 25.0),
            Knob::CopyError => (0.0, 0.2, 0.005),
            Knob::FusionRest => (0.1, 5.0, 0.1),
            Knob::Drift => (0.0, 4.0, 0.1),
            Knob::Wear => (0.2, 5.0, 0.1),
            Knob::Warmth => (0.0, 4.0, 0.1),
            Knob::RayRate => (0.0, 10.0, 0.1),
            Knob::RayWidth => (4.0, 300.0, 4.0),
            Knob::RayStrength => (0.0, 500.0, 10.0),
            Knob::RayMutagen => (0.0, 10.0, 0.1),
            Knob::RayDuration => (0.1, 5.0, 0.1),
        }
    }

    /// Whether the setting only applies to the next new lab.
    pub fn on_next_lab(self) -> bool {
        matches!(self, Knob::InitialPopulation | Knob::Atoms)
    }

    pub fn get(self, params: &Params) -> f32 {
        match self {
            Knob::Arena => params.arena,
            Knob::Shape => params.shape as usize as f32,
            Knob::Endless => f32::from(u8::from(params.endless)),
            Knob::Current => params.current as usize as f32,
            Knob::Day => params.day,
            Knob::Power => params.power,
            Knob::Thickness => params.thickness,
            Knob::Atoms => params.atoms as f32,
            Knob::Springs => params.springs,
            Knob::MaxAtoms => params.max_atoms as f32,
            Knob::InitialPopulation => params.initial_population as f32,
            Knob::MaxPopulation => params.max_population as f32,
            Knob::CopyError => params.copy_error,
            Knob::FusionRest => params.fusion_rest,
            Knob::Drift => params.drift,
            Knob::Wear => params.wear,
            Knob::Warmth => params.warmth,
            Knob::RayRate => params.ray_rate,
            Knob::RayWidth => params.ray_width,
            Knob::RayStrength => params.ray_strength,
            Knob::RayMutagen => params.ray_mutagen,
            Knob::RayDuration => params.ray_duration,
        }
    }

    /// Sets the value, kept within the setting's range.
    pub fn set(self, params: &mut Params, value: f32) {
        let (low, high, _) = self.range();
        let value = value.clamp(low, high);
        match self {
            Knob::Arena => params.arena = value,
            Knob::Shape => params.shape = Shape::ALL[value.round() as usize],
            Knob::Endless => params.endless = value >= 0.5,
            Knob::Current => params.current = Current::ALL[value.round() as usize],
            Knob::Day => params.day = value,
            Knob::Power => params.power = value,
            Knob::Thickness => params.thickness = value,
            Knob::Atoms => params.atoms = value.round() as u32,
            Knob::Springs => params.springs = value,
            Knob::MaxAtoms => params.max_atoms = value.round() as u32,
            Knob::InitialPopulation => params.initial_population = value.round() as u32,
            Knob::MaxPopulation => params.max_population = value.round() as u32,
            Knob::CopyError => params.copy_error = value,
            Knob::FusionRest => params.fusion_rest = value,
            Knob::Drift => params.drift = value,
            Knob::Wear => params.wear = value,
            Knob::Warmth => params.warmth = value,
            Knob::RayRate => params.ray_rate = value,
            Knob::RayWidth => params.ray_width = value,
            Knob::RayStrength => params.ray_strength = value,
            Knob::RayMutagen => params.ray_mutagen = value,
            Knob::RayDuration => params.ray_duration = value,
        }
    }

    /// One press up (`steps` > 0) or down, rounded to the step so repeated presses stay tidy.
    pub fn nudge(self, params: &mut Params, steps: i32) {
        let (_, _, step) = self.range();
        let value = ((self.get(params) / step).round() + steps as f32) * step;
        self.set(params, value);
    }

    /// The value as the panel shows it.
    pub fn format(self, value: f32, french: bool) -> String {
        let pick = |en: &str, fr: &str| if french { fr } else { en }.to_string();
        match self {
            Knob::Shape => {
                let shape = Shape::ALL[value as usize];
                pick(shape.label_en(), shape.label())
            }
            Knob::Endless if value >= 0.5 => pick("endless", "sans fin"),
            Knob::Endless => pick("walls", "murs"),
            Knob::Current => {
                let current = Current::ALL[value as usize];
                pick(current.label_en(), current.label())
            }
            Knob::Day if value == 0.0 => pick("none", "aucun"),
            Knob::Day => format!("{value:.0} s"),
            Knob::Atoms
            | Knob::Springs
            | Knob::MaxAtoms
            | Knob::Arena
            | Knob::InitialPopulation
            | Knob::MaxPopulation
            | Knob::RayWidth
            | Knob::RayStrength => {
                format!("{value:.0}")
            }
            Knob::CopyError => format!("{:.1} %", value * 100.0),
            Knob::FusionRest
            | Knob::Drift
            | Knob::Wear
            | Knob::Warmth
            | Knob::Power
            | Knob::Thickness => {
                format!("×{value:.1}")
            }
            Knob::RayRate | Knob::RayMutagen => format!("{value:.1}"),
            Knob::RayDuration => format!("{value:.1} s"),
        }
    }

    /// The name used on the headless program's command line.
    pub fn flag(self) -> &'static str {
        match self {
            Knob::Arena => "size",
            Knob::Shape => "shape",
            Knob::Endless => "endless",
            Knob::Current => "current",
            Knob::Day => "day",
            Knob::Power => "power",
            Knob::Thickness => "thickness",
            Knob::Atoms => "atoms",
            Knob::Springs => "springs",
            Knob::MaxAtoms => "max-atoms",
            Knob::InitialPopulation => "population",
            Knob::MaxPopulation => "max-population",
            Knob::CopyError => "copy-error",
            Knob::FusionRest => "fusion-rest",
            Knob::Drift => "drift",
            Knob::Wear => "wear",
            Knob::Warmth => "warmth",
            Knob::RayRate => "ray-rate",
            Knob::RayWidth => "ray-width",
            Knob::RayStrength => "ray-strength",
            Knob::RayMutagen => "ray-mutagen",
            Knob::RayDuration => "ray-duration",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_within_ranges() {
        let params = Params::default();
        for knob in Knob::ALL {
            let (low, high, step) = knob.range();
            let value = knob.get(&params);
            assert!(low <= value && value <= high, "{knob:?} = {value}");
            assert!(step > 0.0);
        }
    }

    #[test]
    fn set_clamps() {
        let mut params = Params::default();
        Knob::RayRate.set(&mut params, 99.0);
        assert_eq!(params.ray_rate, 10.0);
        Knob::InitialPopulation.set(&mut params, -4.0);
        assert_eq!(params.initial_population, 2);
    }

    #[test]
    fn nudge_moves_by_steps() {
        let mut params = Params::default();
        Knob::MaxPopulation.nudge(&mut params, 2);
        assert_eq!(params.max_population, 350);
        Knob::CopyError.nudge(&mut params, -1);
        assert!((params.copy_error - 0.005).abs() < 1e-6);
        Knob::CopyError.nudge(&mut params, -5);
        assert_eq!(params.copy_error, 0.0);
    }

    #[test]
    fn flags_are_unique() {
        let mut flags: Vec<_> = Knob::ALL.iter().map(|k| k.flag()).collect();
        flags.sort_unstable();
        flags.dedup();
        assert_eq!(flags.len(), Knob::ALL.len());
    }
}
