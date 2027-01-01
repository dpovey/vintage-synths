//! Mono-Ob74, a synth plug-in based on the Oberheim SEM 1A: parameters, a panel arranged as the original's face, and the glue between host, hardware and voice.

mod voice;

use synth_dsp::unit::{Cents, Hz, Secs, Semis};
use synth_panel::{Color32, Control, IVORY, Kind, Panel, Rocker, Section};
use synth_plugin::{Instrument, settings::*};
use voice::{Contour, Ext, Source, Keys, Patch, TOP, Voice, curve};

const FROM: &[&str] = &["LFO", "EXT", "ENV"];
const EXTS: &[&str] = &["Wheel", "Velocity", "Pressure", "VCO 2", "Noise"];
const KEYS: &[&str] = &["Last", "Low", "High"];

impl Position for Source {
    const ALL: &'static [Self] = &[Self::Lfo, Self::Ext, Self::Env];
}
impl Position for Ext {
    const ALL: &'static [Self] = &[Self::Wheel, Self::Velocity, Self::Pressure, Self::Two, Self::Noise];
}
impl Position for Keys {
    const ALL: &'static [Self] = &[Self::Newest, Self::Lowest, Self::Highest];
}

/// A knob whose middle is off, shown as -10 to 10.
fn sides(name: &str, default: f32) -> Setting<f32> {
    use nih_plug::prelude::*;
    FloatParam::new(name, default, FloatRange::Linear { min: -1.0, max: 1.0 })
        .with_value_to_string(std::sync::Arc::new(|v| synth_plugin::controls::rounded(1)(v * 10.0)))
        .with_string_to_value(std::sync::Arc::new(|s| s.trim().parse::<f32>().ok().map(|v| v / 10.0)))
        .into()
}
/// The filter's frequency for its knob alone.
fn opened(knob: f32) -> f32 {
    curve(TOP - 10.0 * (1.0 - knob)).0
}

synth_plugin::settings! {
    /// Every control as the panel has it.
    struct Controls {
        freq1: Semis = semitones("VCO 1 Frequency", 0, -24, 24),
        fine1: Cents = cents("VCO 1 Fine", 100.0),
        mod1: f32 = sides("VCO 1 Modulation", 0.0),
        from1: Source = choice("VCO 1 Mod Source", Source::Lfo, FROM),
        width1: f32 = amount("VCO 1 Pulse Width", 0.5),
        freq2: Semis = semitones("VCO 2 Frequency", 0, -24, 24),
        fine2: Cents = cents("VCO 2 Fine", 100.0),
        mod2: f32 = sides("VCO 2 Modulation", 0.0),
        from2: Source = choice("VCO 2 Mod Source", Source::Lfo, FROM),
        width2: f32 = amount("VCO 2 Pulse Width", 0.5),
        sync: bool = button("Sync", false),
        a1: f32 = law("Env 1 Attack", 0.0, 1.0, Contour::attack_s, "s"),
        d1: f32 = law("Env 1 Decay", 0.4, 1.0, Contour::fall_s, "s"),
        s1: f32 = amount("Env 1 Sustain", 0.8),
        a2: f32 = law("Env 2 Attack", 0.0, 1.0, Contour::attack_s, "s"),
        d2: f32 = law("Env 2 Decay", 0.45, 1.0, Contour::fall_s, "s"),
        s2: f32 = amount("Env 2 Sustain", 0.3),
        lfo: Hz = hertz("LFO Rate", 5.0, 0.066, 14.2, 3.0),
        restart: bool = button("LFO Restart", false),
        cutoff: f32 = law("VCF Frequency", 0.6, 1.0, opened, "Hz"),
        resonance: f32 = amount("VCF Resonance", 0.2),
        filter_mod: f32 = sides("VCF Modulation", 0.3),
        filter_from: Source = choice("VCF Mod Source", Source::Env, FROM),
        mode: f32 = amount("VCF Mode", 0.0),
        band: bool = button("Band-Pass", false),
        mix1: f32 = sides("VCO 1 Level", -1.0),
        mix2: f32 = sides("VCO 2 Level", 0.0),
        mix3: f32 = sides("Noise / Sub Level", 0.0),
        open: bool = either("VCA", false, &["Env 1", "On"]),
        ext: Ext = choice("EXT Input", Ext::Wheel, EXTS),
        follow: f32 = amount("Key Follow", 0.5),
        glide: Secs = time("Glide", 0.0, 0.0, 3.0, 3.0),
        keys: Keys = choice("Key Priority", Keys::Newest, KEYS),
        every: bool = either("Trigger", true, &["First", "Every"]),
        bend: Semis = semitones("Bend Range", 2, 0, 12),
        vibrato: f32 = amount("Wheel Vibrato", 0.5),
        velocity: f32 = amount("Velocity", 0.3),
        tune: Cents = cents("Tune", 100.0),
        drift: f32 = amount("Drift", 0.1),
        volume: f32 = amount("Volume", 0.5),
        many: bool = either("Voices", false, &["1", "4"]),
    }
}

struct MonoOb74;

const TEN: &[(f32, &str)] = &[
    (0.0, "0"), (0.1, ""), (0.2, "2"), (0.3, ""), (0.4, "4"), (0.5, ""), (0.6, "6"), (0.7, ""), (0.8, "8"), (0.9, ""), (1.0, "10"),
];
const OCTAVES: &[(f32, &str)] = &[(0.0, "-2"), (0.125, ""), (0.25, "-1"), (0.375, ""), (0.5, "0"), (0.625, ""), (0.75, "1"), (0.875, ""), (1.0, "2")];
/// Ticks at every fifth, and a word at either end and in the middle.
macro_rules! ends {
    ($low:literal, $middle:literal, $high:literal) => {
        &[(0.0, $low), (0.1, ""), (0.2, ""), (0.3, ""), (0.4, ""), (0.5, $middle), (0.6, ""), (0.7, ""), (0.8, ""), (0.9, ""), (1.0, $high)]
    };
}
const EITHER: &[(f32, &str)] = ends!("-", "0", "+");
const BENDS: &[(f32, &str)] = &[(0.0, "0"), (2.0 / 12.0, "2"), (4.0 / 12.0, ""), (0.5, "6"), (8.0 / 12.0, ""), (10.0 / 12.0, ""), (1.0, "12")];

const BLACK: Color32 = Color32::from_rgb(0x34, 0x34, 0x38);
const RED: Color32 = Color32::from_rgb(0xb4, 0x3a, 0x2c);
const fn lying(colour: Color32) -> Rocker {
    Rocker { colour, upright: false, ends: ["", "ON"], first_is_on: false }
}
const ON: &Rocker = &lying(BLACK);
const VCA: &Rocker = &Rocker { colour: BLACK, upright: false, ends: ["ENV 1", "ON"], first_is_on: false };
const TRIGGER: &Rocker = &Rocker { colour: BLACK, upright: false, ends: ["1ST", "ALL"], first_is_on: false };
const VOICES: &Rocker = &Rocker { colour: RED, upright: false, ends: ["1", "4"], first_is_on: false };

impl Instrument for MonoOb74 {
    const NAME: &'static str = "Mono-Ob74";
    const CLAP_ID: &'static str = "dev.dpvy.monoob74";
    const DESCRIPTION: &'static str = "Synth based on the Oberheim SEM 1A";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    const FADERS: &'static [usize] = &[
        Ix::a1 as usize, Ix::d1 as usize, Ix::s1 as usize, Ix::a2 as usize, Ix::d2 as usize, Ix::s2 as usize, Ix::mix1 as usize, Ix::mix2 as usize,
        Ix::volume as usize,
    ];
    const KNOBS: &'static [usize] = &[
        Ix::cutoff as usize, Ix::resonance as usize, Ix::filter_mod as usize, Ix::mode as usize, Ix::lfo as usize, Ix::mod1 as usize, Ix::mod2 as usize,
        Ix::fine2 as usize,
    ];
    type Params = SynthParams;
    type Engine = Voice;

    fn panel() -> Panel {
        use Kind::{BigDial, Dial, Rotary};
        let c = |ix: Ix, label, kind| Control { index: ix as usize, label, kind };
        let on = |ix: Ix, label, r| c(ix, label, Kind::Rocker(r));
        let s = |title, x0: f32, x1: f32, y0: f32, y1: f32| Section::new(title, BLACK, Vec::new()).at(x0, y0, x1 - x0, y1 - y0);
        // the face from top to bottom: four rows in the boxes of the oscillators and the filter, and the envelopes under them
        const A: f32 = 131.0;
        const B: f32 = 220.0;
        const C: f32 = 287.0;
        const D: f32 = 352.0;
        const E: f32 = 484.0;
        const MIDDLE: f32 = 398.0;
        const FOOT: f32 = 528.0;
        const ONE: Kind = Kind::Slide(&[("ENV1", 2), ("EXT", 1), ("LFO", 0)]);
        const TWO: Kind = Kind::Slide(&[("ENV2", 2), ("EXT", 1), ("LFO", 0)]);
        const DETUNE: &[(f32, &str)] = &[(0.0, "-1"), (0.25, ""), (0.5, "0"), (0.75, ""), (1.0, "1")];
        const PITCH: Kind = Dial(ends!("FREQ", "0", "PW"));
        const WIDTH: Kind = Dial(ends!("10%", "50", "90%"));
        const WAVE: Kind = Dial(ends!("SAW", "0", "PUL"));
        Panel {
            name: "Mono-Ob74",
            tagline: "synthesizer module",
            size: (1304, 762),
            style: IVORY,
            rows: vec![vec![
                s("PLAY", 30.0, 200.0, 44.0, FOOT)
                    .place(76.0, A, c(Ix::tune, "TUNE", Dial(DETUNE)))
                    .place(152.0, A, c(Ix::glide, "GLIDE", Dial(TEN)))
                    .place(76.0, B, c(Ix::bend, "BEND", Dial(BENDS)))
                    .place(152.0, B, c(Ix::vibrato, "VIBRATO", Dial(TEN)))
                    .place(115.0, 325.0, c(Ix::keys, "KEY PRIORITY", Rotary(&["LAST", "LOW", "HIGH"])))
                    .place(75.0, 410.0, on(Ix::every, "TRIGGER", TRIGGER))
                    .place(155.0, 410.0, on(Ix::many, "VOICES", VOICES))
                    .place(115.0, E, c(Ix::velocity, "VELOCITY", Dial(TEN))),
                s("VCO 1", 206.0, 372.0, 44.0, MIDDLE)
                    .place(258.0, A, c(Ix::freq1, "FREQUENCY", BigDial(OCTAVES)))
                    .place(333.0, A, c(Ix::fine1, "FINE", Dial(DETUNE)))
                    .place(289.0, B, c(Ix::mod1, "MODULATION", PITCH))
                    .place(289.0, C, c(Ix::from1, "", ONE))
                    .place(289.0, D, c(Ix::width1, "PULSE WIDTH", WIDTH)),
                // between the two, as on the original
                s("", 372.0, 432.0, 44.0, MIDDLE)
                    .place(402.0, 176.0, on(Ix::sync, "SYNC", ON)),
                s("VCO 2", 432.0, 598.0, 44.0, MIDDLE)
                    .place(484.0, A, c(Ix::freq2, "FREQUENCY", BigDial(OCTAVES)))
                    .place(559.0, A, c(Ix::fine2, "FINE", Dial(DETUNE)))
                    .place(515.0, B, c(Ix::mod2, "MODULATION", PITCH))
                    .place(515.0, C, c(Ix::from2, "", TWO))
                    .place(515.0, D, c(Ix::width2, "PULSE WIDTH", WIDTH)),
                s("VCF", 604.0, 990.0, 44.0, MIDDLE)
                    .place(672.0, A, c(Ix::cutoff, "FREQUENCY", BigDial(TEN)))
                    .place(922.0, A, c(Ix::resonance, "RESONANCE", BigDial(TEN)))
                    .place(672.0, B, c(Ix::filter_mod, "MODULATION", Dial(EITHER)))
                    .place(922.0, B, c(Ix::mode, "MODE", Dial(ends!("LP", "NOTCH", "HP"))))
                    .place(672.0, C, c(Ix::filter_from, "", TWO))
                    .place(797.0, B, on(Ix::band, "BAND-PASS", ON))
                    .place(672.0, D, c(Ix::mix1, "VCO 1", WAVE))
                    .place(797.0, D, c(Ix::mix2, "VCO 2", WAVE))
                    .place(922.0, D, c(Ix::mix3, "EXT", Dial(ends!("NOISE", "0", "SUB")))),
                s("ENV 1", 206.0, 512.0, MIDDLE, FOOT)
                    .place(259.0, E, c(Ix::a1, "ATTACK", Dial(TEN)))
                    .place(359.0, E, c(Ix::d1, "DECAY", Dial(TEN)))
                    .place(459.0, E, c(Ix::s1, "SUSTAIN", Dial(TEN))),
                s("", 512.0, 684.0, MIDDLE, FOOT)
                    .place(561.0, E, c(Ix::lfo, "LFO", Dial(TEN)))
                    .place(641.0, E, on(Ix::open, "VCA", VCA)),
                s("ENV 2", 684.0, 990.0, MIDDLE, FOOT)
                    .place(737.0, E, c(Ix::a2, "ATTACK", Dial(TEN)))
                    .place(837.0, E, c(Ix::d2, "DECAY", Dial(TEN)))
                    .place(937.0, E, c(Ix::s2, "SUSTAIN", Dial(TEN))),
                s("SOURCES", 996.0, 1274.0, 44.0, MIDDLE)
                    .place(1135.0, 145.0, c(Ix::ext, "EXT", Rotary(&["WHEEL", "VEL", "AT", "VCO 2", "NOISE"])))
                    .place(1065.0, 250.0, c(Ix::follow, "KEY FOLLOW", Dial(TEN)))
                    .place(1205.0, 250.0, c(Ix::drift, "DRIFT", Dial(TEN)))
                    .place(1135.0, 345.0, on(Ix::restart, "LFO RESTART", ON)),
                s("OUTPUT", 996.0, 1274.0, MIDDLE, FOOT)
                    .place(1135.0, E, c(Ix::volume, "VOLUME", BigDial(TEN))),
            ]],
        }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        let c = Controls::read(read);
        Patch {
            freq: [c.freq1 + c.fine1.into(), c.freq2 + c.fine2.into()],
            modulation: [c.mod1, c.mod2],
            from: [c.from1, c.from2],
            width: [c.width1, c.width2],
            sync: c.sync,
            env: [Contour::new(c.a1, c.d1, c.s1), Contour::new(c.a2, c.d2, c.s2)],
            lfo: c.lfo,
            restart: c.restart,
            cutoff: c.cutoff,
            resonance: c.resonance,
            filter_mod: c.filter_mod,
            filter_from: c.filter_from,
            mode: c.mode,
            band: c.band,
            level: [c.mix1, c.mix2, c.mix3],
            open: c.open,
            ext: c.ext,
            follow: c.follow,
            glide: c.glide,
            keys: c.keys,
            every: c.every,
            bend: c.bend,
            vibrato: c.vibrato,
            velocity: c.velocity,
            tune: c.tune.into(),
            drift: c.drift,
            volume: c.volume,
            many: c.many,
        }
    }
}

synth_plugin::export!(MonoOb74);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_and_presets_name_real_parameters() {
        synth_plugin::Synth::<MonoOb74>::check_panel_and_presets();
    }
}
#[cfg(test)]
mod review;
