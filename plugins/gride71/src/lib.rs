//! Grid-E71, a synth patched with pins, based on the EMS Synthi A and its case with a keyboard and a sequencer: parameters, a panel arranged like
//! the original's, and the glue between host, hardware and voice. The original's inputs for sound from outside are left out, and the
//! two knobs that set their level set the keyboard's voltages instead, which came in there.

mod voice;

use nih_plug::prelude::*;
use std::sync::Arc;
use synth_dsp::recorder::Mode;
use synth_panel::{Color32, Control, Kind, Panel, SUITCASE, Section};
use synth_plugin::{Instrument, Jack, controls::*};
use voice::{JACKS, Patch, Voice, filter_hz, off_s, oscillator_hz};

synth_plugin::params!(
    osc1_freq, osc1_shape, osc1_sine, osc1_ramp, osc2_freq, osc2_shape, osc2_square, osc2_tri, osc3_freq, osc3_shape, osc3_square, osc3_tri,
    noise_colour, noise_level, tone1, tone2, level1, pan1, pan2, level2, filter_freq, response, filter_level, ring_level,
    attack, on, decay, off, trapezoid, env_level, reverb_mix, reverb_level, key_spread, touch, range_x, range_y, stick_x, stick_y, attack_button,
    meter, sequencer, seq_spread, seq_length, trigger, fifth, third, tone, semitone, random,
);

#[derive(Params)]
struct SynthParams {
    #[id = "osc1_freq"] osc1_freq: FloatParam,
    #[id = "osc1_shape"] osc1_shape: FloatParam,
    #[id = "osc1_sine"] osc1_sine: FloatParam,
    #[id = "osc1_ramp"] osc1_ramp: FloatParam,
    #[id = "osc2_freq"] osc2_freq: FloatParam,
    #[id = "osc2_shape"] osc2_shape: FloatParam,
    #[id = "osc2_square"] osc2_square: FloatParam,
    #[id = "osc2_tri"] osc2_tri: FloatParam,
    #[id = "osc3_freq"] osc3_freq: FloatParam,
    #[id = "osc3_shape"] osc3_shape: FloatParam,
    #[id = "osc3_square"] osc3_square: FloatParam,
    #[id = "osc3_tri"] osc3_tri: FloatParam,
    #[id = "noise_colour"] noise_colour: FloatParam,
    #[id = "noise_level"] noise_level: FloatParam,
    #[id = "tone1"] tone1: FloatParam,
    #[id = "tone2"] tone2: FloatParam,
    #[id = "level1"] level1: FloatParam,
    #[id = "pan1"] pan1: FloatParam,
    #[id = "pan2"] pan2: FloatParam,
    #[id = "level2"] level2: FloatParam,
    #[id = "filter_freq"] filter_freq: FloatParam,
    #[id = "response"] response: FloatParam,
    #[id = "filter_level"] filter_level: FloatParam,
    #[id = "ring_level"] ring_level: FloatParam,
    #[id = "attack"] attack: FloatParam,
    #[id = "on"] on: FloatParam,
    #[id = "decay"] decay: FloatParam,
    #[id = "off"] off: FloatParam,
    #[id = "trapezoid"] trapezoid: FloatParam,
    #[id = "env_level"] env_level: FloatParam,
    #[id = "reverb_mix"] reverb_mix: FloatParam,
    #[id = "reverb_level"] reverb_level: FloatParam,
    #[id = "key_spread"] key_spread: FloatParam,
    #[id = "touch"] touch: FloatParam,
    #[id = "range_x"] range_x: FloatParam,
    #[id = "range_y"] range_y: FloatParam,
    #[id = "stick_x"] stick_x: FloatParam,
    #[id = "stick_y"] stick_y: FloatParam,
    #[id = "attack_button"] attack_button: IntParam,
    #[id = "meter"] meter: IntParam,
    #[id = "sequencer"] sequencer: IntParam,
    #[id = "seq_spread"] seq_spread: FloatParam,
    #[id = "seq_length"] seq_length: FloatParam,
    #[id = "trigger"] trigger: IntParam,
    #[id = "fifth"] fifth: IntParam,
    #[id = "third"] third: IntParam,
    #[id = "tone"] tone: IntParam,
    #[id = "semitone"] semitone: IntParam,
    #[id = "random"] random: IntParam,
}

/// A dial's number as it is shown. What stands beside it is worked out from this, so that typing in the text gives the same text back.
fn shown(v: f32, digits: usize) -> f32 {
    format!("{v:.digits$}").parse().unwrap_or(v)
}
/// A dial of 0 to 10 whose hertz are shown beside its number. It takes either.
fn frequency(name: &str, default: f32, hz: fn(f32) -> f32) -> FloatParam {
    FloatParam::new(name, default, FloatRange::Linear { min: 0.0, max: 10.0 })
        .with_value_to_string(Arc::new(move |v| {
            let f = hz(shown(v, 2));
            if f < 10.0 { format!("{v:.2}  {f:.2} Hz") } else { format!("{v:.2}  {f:.0} Hz") }
        }))
        .with_string_to_value(Arc::new(|s| s.split_whitespace().next()?.parse().ok()))
}
fn off(name: &str) -> FloatParam {
    FloatParam::new(name, 10.0, FloatRange::Linear { min: 0.0, max: 10.0 })
        .with_value_to_string(Arc::new(|v| off_s(shown(v, 1)).map_or(format!("{v:.1}  waits"), |s| format!("{v:.1}  {s:.2} s"))))
        .with_string_to_value(Arc::new(|s| s.split_whitespace().next()?.parse().ok()))
}
/// -5 to +5 round a middle.
fn centred(name: &str) -> FloatParam {
    FloatParam::new(name, 0.0, FloatRange::Linear { min: -1.0, max: 1.0 })
        .with_value_to_string(Arc::new(|v| signed(v * 5.0, 1)))
        .with_string_to_value(Arc::new(|s| s.trim().parse::<f32>().ok().map(|v| v / 5.0)))
}

impl Default for SynthParams {
    fn default() -> Self {
        Self {
            osc1_freq: frequency("Oscillator 1 Frequency", 6.0, |d| oscillator_hz(0, d)),
            osc1_shape: amount("Oscillator 1 Shape", 0.5),
            osc1_sine: amount("Oscillator 1 Sine Level", 0.0),
            osc1_ramp: amount("Oscillator 1 Ramp Level", 0.8),
            osc2_freq: frequency("Oscillator 2 Frequency", 6.0, |d| oscillator_hz(1, d)),
            osc2_shape: amount("Oscillator 2 Shape", 0.5),
            osc2_square: amount("Oscillator 2 Square Level", 0.0),
            osc2_tri: amount("Oscillator 2 Ramp Level", 0.0),
            osc3_freq: frequency("Oscillator 3 Frequency", 5.0, |d| oscillator_hz(2, d)),
            osc3_shape: amount("Oscillator 3 Shape", 0.5),
            osc3_square: amount("Oscillator 3 Square Level", 0.0),
            osc3_tri: amount("Oscillator 3 Ramp Level", 0.0),
            noise_colour: amount("Noise Colour", 0.5),
            noise_level: amount("Noise Level", 0.0),
            tone1: amount("Output Filter 1", 0.5),
            tone2: amount("Output Filter 2", 0.5),
            level1: amount("Channel 1 Level", 0.8),
            pan1: amount("Channel 1 Pan", 0.5),
            pan2: amount("Channel 2 Pan", 0.5),
            level2: amount("Channel 2 Level", 0.8),
            filter_freq: frequency("Filter Frequency", 7.0, filter_hz),
            response: amount("Filter Response", 0.2),
            filter_level: amount("Filter Level", 0.8),
            ring_level: amount("Ring Modulator Level", 0.0),
            attack: time("Envelope Attack", 0.005, 0.002, 1.0, 3.0),
            on: time("Envelope On", 0.0, 0.0, 2.5, 2.0),
            decay: time("Envelope Decay", 0.5, 0.003, 15.0, 3.0),
            off: off("Envelope Off"),
            trapezoid: amount("Trapezoid Level", 0.0),
            env_level: amount("Envelope Signal Level", 0.7),
            reverb_mix: amount("Reverberation Mix", 0.2),
            reverb_level: amount("Reverberation Level", 0.7),
            key_spread: amount("Keyboard Pitch Spread", 0.5),
            touch: amount("Keyboard Dynamics", 0.5),
            range_x: amount("Joystick Range Sideways", 0.5),
            range_y: amount("Joystick Range Up", 0.5),
            stick_x: centred("Joystick Sideways"),
            stick_y: centred("Joystick Up"),
            attack_button: button("Attack Button", false),
            meter: choice("Meter", 0, &["Control Voltages", "Signal Levels"]),
            sequencer: choice("Sequencer", 0, &["Off", "Record", "Play"]),
            seq_spread: amount("Sequencer Pitch Spread", 0.5),
            seq_length: time("Sequence Length", 25.0, 2.0, 240.0, 3.0),
            trigger: choice("Envelope Trigger", 0, &["Keys", "Sequencer"]),
            fifth: button("Raise a Fifth", false),
            third: button("Raise a Third", false),
            tone: button("Raise a Tone", false),
            semitone: button("Raise a Semitone", false),
            random: button("Random Key", false),
        }
    }
}

struct GridE71;

const BLUE: Color32 = Color32::from_rgb(0x1f, 0x4f, 0xb0);
const GREEN: Color32 = Color32::from_rgb(0x18, 0x8a, 0x3c);
const WHITE: Color32 = Color32::from_rgb(0xe4, 0xe4, 0xe0);
const YELLOW: Color32 = Color32::from_rgb(0xe0, 0xc0, 0x28);
const RED: Color32 = Color32::from_rgb(0xc8, 0x20, 0x24);

/// Edges of the panel's columns, and of its rows.
const L: f32 = 24.0;
const M: f32 = 424.0;
const R: f32 = 960.0;
const E: f32 = 1256.0;
const fn y(row: usize) -> f32 {
    26.0 + 92.0 * row as f32
}
/// The middles of the knobs in a row, and of the strip above the keys.
const DOWN: f32 = 56.0;
const STRIP: f32 = 617.0;

impl Instrument for GridE71 {
    const NAME: &'static str = "Grid-E71";
    const CLAP_ID: &'static str = "dev.dpvy.grid71";
    const DESCRIPTION: &'static str = "Synth with a pin matrix, based on the EMS Synthi A";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    const FADERS: &'static [usize] = &[
        Ix::osc1_ramp as usize, Ix::osc2_square as usize, Ix::osc3_tri as usize, Ix::noise_level as usize,
        Ix::ring_level as usize, Ix::trapezoid as usize, Ix::env_level as usize, Ix::reverb_level as usize, Ix::level1 as usize,
    ];
    const KNOBS: &'static [usize] = &[
        Ix::osc1_freq as usize, Ix::osc2_freq as usize, Ix::osc3_freq as usize, Ix::filter_freq as usize,
        Ix::response as usize, Ix::attack as usize, Ix::decay as usize, Ix::reverb_mix as usize,
    ];
    const JACKS: &'static [Jack] = JACKS;
    const MATRIX: bool = true;
    const PLUGGED: &'static str = "osc1 > filter_in, filter > env_in, envelope > ch1, key_pitch > osc1_freq red";
    type Params = SynthParams;
    type Engine = Voice;

    fn panel() -> Panel {
        use Kind::{Knob, Pad, Silver, Slide};
        // a control, and a heading over a box, each a section of its own: a section has one colour
        let c = |ix: Ix, label, kind, colour, x: f32, y: f32| {
            Section::new("", colour, Vec::new()).at(x, y, 0.0, 0.0).place(x, y, Control { index: ix as usize, label, kind })
        };
        let title = |t, x: f32, y: f32, w: f32| Section::new(t, WHITE, Vec::new()).at(x, y, w, 0.0);
        let at = |k: usize| L + 50.0 + 100.0 * k as f32;
        let mut all = vec![
            title("OSCILLATOR 1", L, y(1), M - L), title("OSCILLATOR 2", L, y(2), M - L), title("OSCILLATOR 3", L, y(3), M - L),
            title("NOISE GENERATOR", L, y(4), 200.0), title("OUTPUT FILTER", 224.0, y(4), 200.0),
            title("CHANNEL 1", L, y(5), 200.0), title("CHANNEL 2", 224.0, y(5), 200.0),
            title("FILTER / OSCILLATOR", 334.0, y(0), 356.0), title("RING MOD.", 690.0, y(0), 130.0), title("ENVELOPE SHAPER", M, y(1), E - M),
            title("REVERBERATION", R, y(2), E - R), title("KEYBOARD", R, y(3), E - R), title("RANGE", R, y(4), E - R),
        ];
        for (row, freq, shape, first, signs, second) in [
            (1, Ix::osc1_freq, Ix::osc1_shape, Ix::osc1_sine, ["level ~sine", "level ~saw"], Ix::osc1_ramp),
            (2, Ix::osc2_freq, Ix::osc2_shape, Ix::osc2_square, ["level ~square", "level ~tri"], Ix::osc2_tri),
            (3, Ix::osc3_freq, Ix::osc3_shape, Ix::osc3_square, ["level ~square", "level ~tri"], Ix::osc3_tri),
        ] {
            let y = y(row) + DOWN;
            all.push(c(freq, "", Silver(false), BLUE, at(0), y - 4.0).print(at(0), y + 30.0, "frequency"));
            all.extend([c(shape, "shape", Knob, GREEN, at(1), y), c(first, signs[0], Knob, WHITE, at(2), y), c(second, signs[1], Knob, WHITE, at(3), y)]);
        }
        let (noise, out) = (y(4) + DOWN, y(5) + DOWN);
        all.extend([
            c(Ix::noise_colour, "colour", Knob, BLUE, at(0), noise), c(Ix::noise_level, "level", Knob, WHITE, at(1), noise),
            c(Ix::tone1, "channel 1", Knob, YELLOW, at(2), noise), c(Ix::tone2, "channel 2", Knob, YELLOW, at(3), noise),
            c(Ix::level1, "level", Knob, WHITE, at(0), out), c(Ix::pan1, "pan", Knob, GREEN, at(1), out),
            c(Ix::pan2, "pan", Knob, GREEN, at(2), out), c(Ix::level2, "level", Knob, WHITE, at(3), out),
        ]);
        let top = y(0) + DOWN;
        all.extend([
            c(Ix::meter, "", Slide(&[("control\nvoltages", 0), ("signal\nlevels", 1)]), WHITE, 294.0, y(0) + 46.0),
            c(Ix::filter_freq, "frequency", Knob, BLUE, 394.0, top), c(Ix::response, "response", Knob, YELLOW, 512.0, top),
            c(Ix::filter_level, "level", Knob, WHITE, 630.0, top), c(Ix::ring_level, "level", Knob, WHITE, 755.0, top),
        ]);
        let shaper = y(1) + DOWN;
        for (k, (ix, label, colour)) in [
            (Ix::attack, "attack", RED), (Ix::on, "on", RED), (Ix::decay, "decay", RED), (Ix::off, "off", RED), (Ix::trapezoid, "trapezoid", WHITE),
            (Ix::env_level, "signal", WHITE),
        ].into_iter().enumerate() {
            all.push(c(ix, label, Knob, colour, M + (E - M) / 6.0 * (k as f32 + 0.5), shaper));
        }
        let (near, far) = (1034.0, 1182.0);
        all.extend([
            c(Ix::reverb_mix, "mix", Knob, GREEN, near, y(2) + DOWN), c(Ix::reverb_level, "level", Knob, WHITE, far, y(2) + DOWN),
            c(Ix::key_spread, "pitch spread", Knob, WHITE, near, y(3) + DOWN), c(Ix::touch, "dynamics", Knob, WHITE, far, y(3) + DOWN),
            c(Ix::range_x, "sideways", Knob, GREEN, near, y(4) + DOWN), c(Ix::range_y, "up", Knob, GREEN, far, y(4) + DOWN),
            c(Ix::stick_x, "", Kind::Stick(Ix::stick_y as usize), WHITE, 1084.0, 531.0),
            c(Ix::attack_button, "attack", Pad(RED), RED, 1196.0, 528.0),
        ]);
        for (ix, label, x) in [(Ix::fifth, "Fifth", 60.0), (Ix::third, "Third", 112.0), (Ix::tone, "Tone", 164.0), (Ix::semitone, "Semitone", 216.0), (Ix::random, "Random", 1166.0)] {
            all.push(c(ix, label, Pad(BLUE), BLUE, x, STRIP));
        }
        all.extend([
            c(Ix::sequencer, "", Kind::Choice(&[("Record", 1), ("Play", 2)]), BLUE, 322.0, STRIP),
            c(Ix::seq_length, "length", Knob, WHITE, 430.0, STRIP + 4.0), c(Ix::seq_spread, "pitch spread", Knob, WHITE, 502.0, STRIP + 4.0),
            c(Ix::trigger, "", Slide(&[("envelope by\nkeys", 0), ("sequencer", 1)]), WHITE, 590.0, STRIP + 4.0),
        ]);
        // the lines between the boxes, and the envelope's lamp
        let mut lines = Section::new("", WHITE, Vec::new()).at(0.0, 0.0, 0.0, 0.0).light(M + (E - M) / 6.0, y(1) + 34.0);
        for row in 1..6 { lines = lines.rule(L, y(row), if row < 3 { E } else { M }, y(row)) }
        for (x0, y0, x1, y1) in [
            (M, y(1), M, y(6)), (R, y(2), R, y(6)), (R, y(3), E, y(3)), (R, y(4), E, y(4)), (224.0, y(4), 224.0, y(5)),
            (138.0, y(0), 138.0, y(1)), (334.0, y(0), 334.0, y(1)), (690.0, y(0), 690.0, y(1)), (820.0, y(0), 820.0, y(1)), (R, y(0), R, y(1)),
        ] {
            lines = lines.rule(x0, y0, x1, y1);
        }
        all.push(lines);
        Panel { name: "Grid-E71", tagline: "SYNTHESISER  SEQUENCER", size: (1280, 764), style: SUITCASE, rows: vec![all] }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        let mut v = |i: Ix| read(i as usize);
        let mut raise = 0.0;
        for (ix, by) in [(Ix::fifth, 7.0), (Ix::third, 4.0), (Ix::tone, 2.0), (Ix::semitone, 1.0)] {
            if v(ix) > 0.5 { raise += by }
        }
        Patch {
            freq: [v(Ix::osc1_freq), v(Ix::osc2_freq), v(Ix::osc3_freq)],
            shape: [v(Ix::osc1_shape), v(Ix::osc2_shape), v(Ix::osc3_shape)],
            levels: [[v(Ix::osc1_sine), v(Ix::osc1_ramp)], [v(Ix::osc2_square), v(Ix::osc2_tri)], [v(Ix::osc3_square), v(Ix::osc3_tri)]],
            colour: v(Ix::noise_colour),
            noise: v(Ix::noise_level),
            tone: [v(Ix::tone1), v(Ix::tone2)],
            level: [v(Ix::level1), v(Ix::level2)],
            pan: [v(Ix::pan1), v(Ix::pan2)],
            filter_freq: v(Ix::filter_freq),
            response: v(Ix::response),
            filter: v(Ix::filter_level),
            ring: v(Ix::ring_level),
            attack_s: v(Ix::attack),
            on_s: v(Ix::on),
            decay_s: v(Ix::decay),
            off: v(Ix::off),
            trapezoid: v(Ix::trapezoid),
            envelope: v(Ix::env_level),
            mix: v(Ix::reverb_mix),
            reverb: v(Ix::reverb_level),
            // 5 on the dial is in tune
            spread: [2.0 * v(Ix::key_spread), 2.0 * v(Ix::seq_spread)],
            touch: v(Ix::touch),
            range: [v(Ix::range_x), v(Ix::range_y)],
            stick: [v(Ix::stick_x), v(Ix::stick_y)],
            attack: v(Ix::attack_button) > 0.5,
            signal: v(Ix::meter) > 0.5,
            sequencer: [Mode::Still, Mode::Record, Mode::Play][(v(Ix::sequencer) as usize).min(2)],
            length_s: v(Ix::seq_length),
            by_sequencer: v(Ix::trigger) > 0.5,
            raise,
            random: v(Ix::random) > 0.5,
        }
    }
}

synth_plugin::export!(GridE71);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_and_presets_name_real_parameters() {
        synth_plugin::Synth::<GridE71>::check_panel_and_presets();
        assert_eq!((off_s(voice::OFF_WAITS), off_s(0.0)), (None, Some(0.01)));
    }
}
