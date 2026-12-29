//! Every part there is. To add one, add its line at the end of its list, and its id to the test that holds them: patches save a part
//! by its place here.
use super::*;
use synth_dsp::osc::Sub::{Oct1, Oct2, Oct2Pulse};

pub const OSCILLATORS: &[Info<dyn Oscillator, OscillatorHas>] = {
    use Wave::*;
    &[
        Info { id: "mono82", from: "Mono-82", make: osc::mono82, has: OscillatorHas { waves: &[Saw, Pulse, SawPulse], width: true, subs: &[Oct1, Oct2, Oct2Pulse], syncs: false, pair: false } },
        Info { id: "poly78", from: "Poly-78", make: osc::poly78, has: OscillatorHas { waves: &[Saw, Triangle, Pulse, SawPulse], width: true, subs: &[], syncs: true, pair: false } },
        Info { id: "mono70", from: "Mono-70", make: osc::mono70, has: OscillatorHas { waves: &[Triangle, Shark, Saw, Square, Wide, Narrow], width: false, subs: &[], syncs: false, pair: false } },
        Info { id: "poly82", from: "Poly-82", make: osc::poly82, has: OscillatorHas { waves: &[Saw, Pulse, SawPulse], width: true, subs: &[Oct1], syncs: false, pair: false } },
        Info { id: "duo78", from: "Duo-78", make: osc::duo78, has: OscillatorHas { waves: &[Saw, Pulse], width: true, subs: &[], syncs: true, pair: false } },
        Info { id: "quad78", from: "Quad-78", make: osc::quad78, has: OscillatorHas { waves: &[Saw, Square, Pulse], width: true, subs: &[Oct1], syncs: false, pair: false } },
        Info { id: "digi83", from: "Digi-83", make: osc::digi83, has: OscillatorHas { waves: &[Sine], width: false, subs: &[], syncs: false, pair: true } },
        Info { id: "string74", from: "String-74", make: osc::string74, has: OscillatorHas { waves: &[Eight, Four, EightFour], width: true, subs: &[Oct1], syncs: false, pair: false } },
        Info { id: "table82", from: "Table-82", make: osc::table82, has: OscillatorHas { waves: &[Opens, Synced, Folds, Vowels, Choir, Bells], width: true, subs: &[], syncs: false, pair: false } },
        Info { id: "grid71", from: "Grid-71", make: osc::grid71, has: OscillatorHas { waves: &[Sine, Triangle, Saw, Pulse], width: true, subs: &[], syncs: false, pair: false } },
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
    Info { id: "poly82", from: "Poly-82", make: filter::high_pass_after, has: HighPassHas { steps: &[5.0, 235.0, 516.0, 1098.0], resonance: false, after: true } },
    Info { id: "duo78", from: "Duo-78", make: filter::high_pass_after, has: HighPassHas { steps: &[], resonance: false, after: true } },
    Info { id: "quad78", from: "Quad-78", make: filter::high_pass_before, has: HighPassHas { steps: &[], resonance: false, after: false } },
    Info { id: "mono78", from: "Mono-78", make: filter::mono78_high_pass, has: HighPassHas { steps: &[], resonance: true, after: false } },
    Info { id: "mono78late", from: "Mono-78 Late", make: filter::mono78_late_high_pass, has: HighPassHas { steps: &[], resonance: true, after: false } },
];

/// Poly-78's is also in Poly-82 and Quad-78, which only mark the resonance differently, and it is Octa-80's four-pole, whose resonance
/// stops just short of ringing. Octa-80's here is its two-pole.
pub const FILTERS: &[Info<dyn Filter>] = &[
    Info { id: "mono70", from: "Mono-70", make: filter::made::<filter::Mono70>, has: () },
    Info { id: "mono82", from: "Mono-82", make: filter::made::<filter::Mono82>, has: () },
    Info { id: "poly78", from: "Poly-78", make: filter::made::<filter::Poly78>, has: () },
    Info { id: "duo78", from: "Duo-78", make: filter::made::<filter::Duo78>, has: () },
    Info { id: "octa80", from: "Octa-80", make: filter::octa80, has: () },
    Info { id: "bass81", from: "Bass-81", make: filter::made::<filter::Bass81>, has: () },
    Info { id: "mono78", from: "Mono-78", make: filter::mono78, has: () },
    Info { id: "mono78late", from: "Mono-78 Late", make: filter::mono78_late, has: () },
    Info { id: "twin77", from: "Twin-77", make: filter::made::<filter::Twin77>, has: () },
    Info { id: "grid71", from: "Grid-71", make: filter::made::<filter::Grid71>, has: () },
];

/// Mono-82's is also in Poly-78 and Duo-78; Quad-78's differs from Poly-82's by less than 2 % of its level.
pub const ENVELOPES: &[Info<dyn Envelope>] = &[
    Info { id: "mono82", from: "Mono-82", make: modulation::mono82_env, has: () },
    Info { id: "mono70", from: "Mono-70", make: modulation::mono70_env, has: () },
    Info { id: "poly82", from: "Poly-82", make: modulation::poly82_env, has: () },
    Info { id: "duo78", from: "Duo-78", make: modulation::duo78_env, has: () },
];

pub const LFOS: &[Info<dyn Lfo, LfoHas>] = {
    use LfoWave::*;
    &[
        Info { id: "mono82", from: "Mono-82", make: modulation::phase_lfo, has: LfoHas { waves: &[Triangle, Square, Random, Noise], delay: None } },
        Info { id: "poly78", from: "Poly-78", make: modulation::poly78_lfo, has: LfoHas { waves: &[Triangle, Saw, Square], delay: None } },
        Info { id: "poly82", from: "Poly-82", make: modulation::phase_lfo, has: LfoHas { waves: &[Triangle], delay: Some(modulation::poly82_delay) } },
        Info { id: "duo78", from: "Duo-78", make: modulation::duo78_lfo, has: LfoHas { waves: &[Sine, Square], delay: None } },
        Info { id: "quad78", from: "Quad-78", make: modulation::phase_lfo, has: LfoHas { waves: &[Sine, Square, Saw, Fall], delay: Some(modulation::quad78_delay) } },
    ]
};

pub const SAMPLERS: &[Info<dyn Sampler, SamplerHas>] = &[
    Info { id: "duo78", from: "Duo-78", make: modulation::duo78_sampler, has: SamplerHas { clock: false } },
    Info { id: "quad78", from: "Quad-78", make: modulation::quad78_sampler, has: SamplerHas { clock: true } },
];

/// `has`: a drive.
pub const AMPS: &[Info<dyn Amplifier, bool>] = &[
    Info { id: "poly78", from: "Poly-78", make: out::clean, has: false },
    Info { id: "quad78", from: "Quad-78", make: out::quad78_amp, has: true },
];

/// `has`: its settings' names, if it has several.
pub const CHORUSES: &[Info<dyn Chorus, &[&str]>] = &[
    Info { id: "off", from: "", make: out::dry, has: &[] },
    Info { id: "poly82", from: "Poly-82", make: out::poly82_chorus, has: &["I", "II", "I+II"] },
    Info { id: "quad78", from: "Quad-78", make: out::quad78_chorus, has: &[] },
    Info { id: "string74", from: "String-74", make: out::string74_ensemble, has: &[] },
    Info { id: "twin77", from: "Twin-77", make: out::twin77_rotor, has: &["Chorus", "Tremolo"] },
];

/// The mixer's own, of the two oscillators' pulses, is not here: it is Duo-78's and always there.
pub const RING_MODS: &[Info<dyn RingMod>] = &[
    Info { id: "off", from: "", make: ring::none, has: () },
    Info { id: "twin77", from: "Twin-77", make: ring::twin77, has: () },
];
