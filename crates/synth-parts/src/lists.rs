//! Every part there is. To add one, add its line at the end of its list, and its id to the test that holds them: patches save a part
//! by its place here. Frankensynth-26 is released with these lists, and one more line moves the others for its hosts' automation: see "To add a part" in notes/modular.md.
use super::*;
use synth_dsp::osc::Sub::{Oct1, Oct2, Oct2Pulse};

pub const OSCILLATORS: &[Info<dyn Oscillator, OscillatorHas>] = {
    use Wave::*;
    &[
        Info { id: "monor82", from: "Mono-R82", make: osc::monor82, has: OscillatorHas { waves: &[Saw, Pulse, SawPulse], width: true, subs: &[Oct1, Oct2, Oct2Pulse], syncs: false, pair: false } },
        Info { id: "polys78", from: "Poly-S78", make: osc::polys78, has: OscillatorHas { waves: &[Saw, Triangle, Pulse, SawPulse], width: true, subs: &[], syncs: true, pair: false } },
        Info { id: "monom70", from: "Mono-M70", make: osc::monom70, has: OscillatorHas { waves: &[Triangle, Shark, Saw, Square, Wide, Narrow], width: false, subs: &[], syncs: false, pair: false } },
        Info { id: "polyr82", from: "Poly-R82", make: osc::polyr82, has: OscillatorHas { waves: &[Saw, Pulse, SawPulse], width: true, subs: &[Oct1], syncs: false, pair: false } },
        Info { id: "duoa78", from: "Duo-A78", make: osc::duoa78, has: OscillatorHas { waves: &[Saw, Pulse], width: true, subs: &[], syncs: true, pair: false } },
        Info { id: "quadr78", from: "Quad-R78", make: osc::quadr78, has: OscillatorHas { waves: &[Saw, Square, Pulse], width: true, subs: &[Oct1], syncs: false, pair: false } },
        Info { id: "digiy83", from: "Digi-Y83", make: osc::digiy83, has: OscillatorHas { waves: &[Sine], width: false, subs: &[], syncs: false, pair: true } },
        Info { id: "stringa74", from: "String-A74", make: osc::stringa74, has: OscillatorHas { waves: &[Eight, Four, EightFour], width: true, subs: &[Oct1], syncs: false, pair: false } },
        Info { id: "tablep82", from: "Table-P82", make: osc::tablep82, has: OscillatorHas { waves: &[Opens, Synced, Folds, Vowels, Choir, Bells], width: true, subs: &[], syncs: false, pair: false } },
        Info { id: "gride71", from: "Grid-E71", make: osc::gride71, has: OscillatorHas { waves: &[Sine, Triangle, Saw, Pulse], width: true, subs: &[], syncs: false, pair: false } },
    ]
};

pub struct HighPassHas {
    /// The only cutoffs it can be set to, in Hz; empty for any.
    pub steps: &'static [f32],
    pub resonance: bool,
    /// It comes after the filter.
    pub after: bool,
}
pub const HIGH_PASSES: &[Info<HighPassPart, HighPassHas>] = &[
    Info { id: "off", from: "", make: filter::no_high_pass, has: HighPassHas { steps: &[], resonance: false, after: false } },
    Info { id: "polyr82", from: "Poly-R82", make: filter::high_pass_after, has: HighPassHas { steps: &[5.0, 235.0, 516.0, 1098.0], resonance: false, after: true } },
    Info { id: "duoa78", from: "Duo-A78", make: filter::high_pass_after, has: HighPassHas { steps: &[], resonance: false, after: true } },
    Info { id: "quadr78", from: "Quad-R78", make: filter::high_pass_before, has: HighPassHas { steps: &[], resonance: false, after: false } },
    Info { id: "monok78", from: "Mono-K78", make: filter::monok78_high_pass, has: HighPassHas { steps: &[], resonance: true, after: false } },
    Info { id: "monok78late", from: "Mono-K78 Late", make: filter::monok78_late_high_pass, has: HighPassHas { steps: &[], resonance: true, after: false } },
];

/// Poly-S78's is also in Poly-R82 and Quad-R78, which only mark the resonance differently, and it is Octa-Ob80's four-pole, whose resonance
/// stops just short of ringing. Octa-Ob80's here is its two-pole. Octa-R81's is Poly-R82's chip once more, but played from its circuit, four voices
/// at a time, so it isn't here.
pub const FILTERS: &[Info<dyn Filter>] = &[
    Info { id: "monom70", from: "Mono-M70", make: filter::made::<filter::MonoM70>, has: () },
    Info { id: "monor82", from: "Mono-R82", make: filter::made::<filter::MonoR82>, has: () },
    Info { id: "polys78", from: "Poly-S78", make: filter::made::<filter::PolyS78>, has: () },
    Info { id: "duoa78", from: "Duo-A78", make: filter::made::<filter::DuoA78>, has: () },
    Info { id: "octaob80", from: "Octa-Ob80", make: filter::octaob80, has: () },
    Info { id: "bassr81", from: "Bass-R81", make: filter::made::<filter::BassR81>, has: () },
    Info { id: "monok78", from: "Mono-K78", make: filter::monok78, has: () },
    Info { id: "monok78late", from: "Mono-K78 Late", make: filter::monok78_late, has: () },
    Info { id: "twiny77", from: "Twin-Y77", make: filter::made::<filter::TwinY77>, has: () },
    Info { id: "gride71", from: "Grid-E71", make: filter::made::<filter::GridE71>, has: () },
];

/// Mono-R82's is also in Poly-S78 and Duo-A78; Quad-R78's differs from Poly-R82's by less than 2 % of its level.
pub const ENVELOPES: &[Info<dyn Envelope>] = &[
    Info { id: "monor82", from: "Mono-R82", make: modulation::monor82_env, has: () },
    Info { id: "monom70", from: "Mono-M70", make: modulation::monom70_env, has: () },
    Info { id: "polyr82", from: "Poly-R82", make: modulation::polyr82_env, has: () },
    Info { id: "duoa78", from: "Duo-A78", make: modulation::duoa78_env, has: () },
];

pub const LFOS: &[Info<dyn Lfo, LfoHas>] = {
    use LfoWave::*;
    &[
        Info { id: "monor82", from: "Mono-R82", make: modulation::phase_lfo, has: LfoHas { waves: &[Triangle, Square, Random, Noise], delay: None } },
        Info { id: "polys78", from: "Poly-S78", make: modulation::polys78_lfo, has: LfoHas { waves: &[Triangle, Saw, Square], delay: None } },
        Info { id: "polyr82", from: "Poly-R82", make: modulation::phase_lfo, has: LfoHas { waves: &[Triangle], delay: Some(modulation::polyr82_delay) } },
        Info { id: "duoa78", from: "Duo-A78", make: modulation::duoa78_lfo, has: LfoHas { waves: &[Sine, Square], delay: None } },
        Info { id: "quadr78", from: "Quad-R78", make: modulation::phase_lfo, has: LfoHas { waves: &[Sine, Square, Saw, Fall], delay: Some(modulation::quadr78_delay) } },
    ]
};

pub const SAMPLERS: &[Info<dyn Sampler, SamplerHas>] = &[
    Info { id: "duoa78", from: "Duo-A78", make: modulation::duoa78_sampler, has: SamplerHas { clock: false } },
    Info { id: "quadr78", from: "Quad-R78", make: modulation::quadr78_sampler, has: SamplerHas { clock: true } },
];

/// `has`: a drive.
pub const AMPS: &[Info<dyn Amplifier, bool>] = &[
    Info { id: "polys78", from: "Poly-S78", make: out::clean, has: false },
    Info { id: "quadr78", from: "Quad-R78", make: out::quadr78_amp, has: true },
];

/// `has`: its settings' names, if it has several.
pub const CHORUSES: &[Info<dyn Chorus, &[&str]>] = &[
    Info { id: "off", from: "", make: out::dry, has: &[] },
    Info { id: "polyr82", from: "Poly-R82", make: out::polyr82_chorus, has: &["I", "II", "I+II"] },
    Info { id: "quadr78", from: "Quad-R78", make: out::quadr78_chorus, has: &[] },
    Info { id: "stringa74", from: "String-A74", make: out::stringa74_ensemble, has: &[] },
    Info { id: "twiny77", from: "Twin-Y77", make: out::twiny77_rotor, has: &["Chorus", "Tremolo"] },
];

/// The mixer's own, of the two oscillators' pulses, is not here: it is Duo-A78's and always there.
pub const RING_MODS: &[Info<dyn RingMod>] = &[
    Info { id: "off", from: "", make: ring::none, has: () },
    Info { id: "twiny77", from: "Twin-Y77", make: ring::twiny77, has: () },
];
