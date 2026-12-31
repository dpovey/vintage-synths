//! Grid-E71, a synth patched with pins, based on the EMS Synthi A and its case with a keyboard and a sequencer: parameters, a panel arranged like
//! the original's, and the glue between host, hardware and voice. The original's inputs for sound from outside are left out, and the
//! two knobs that set their level set the keyboard's voltages instead, which came in there.

mod channel;
mod filter;
mod filter_code;
mod oscillators;
mod oscillators_table;
mod ring;
mod ring_code;
mod shaper;
mod voice;

use nih_plug::prelude::*;
use std::sync::Arc;
use synth_dsp::{recorder::Mode, unit::Secs};
use synth_panel::{Color32, Control, Kind, Panel, SUITCASE, Section};
use synth_plugin::{Instrument, Jack, settings::*};
use voice::{JACKS, Patch, Voice, filter_hz, off_s, oscillator_hz};

/// A dial's number as it is shown. What stands beside it is worked out from this, so that typing in the text gives the same text back.
fn shown(v: f32, digits: usize) -> f32 {
    format!("{v:.digits$}").parse().unwrap_or(v)
}
/// A dial of 0 to 10 whose hertz are shown beside its number. It takes either.
fn frequency(name: &str, default: f32, hz: fn(f32) -> f32) -> Setting<f32> {
    FloatParam::new(name, default, FloatRange::Linear { min: 0.0, max: 10.0 })
        .with_value_to_string(Arc::new(move |v| {
            let f = hz(shown(v, 2));
            if f < 10.0 { format!("{v:.2}  {f:.2} Hz") } else { format!("{v:.2}  {f:.0} Hz") }
        }))
        .with_string_to_value(Arc::new(|s| s.split_whitespace().next()?.parse().ok()))
        .into()
}
fn off(name: &str) -> Setting<f32> {
    FloatParam::new(name, 10.0, FloatRange::Linear { min: 0.0, max: 10.0 })
        .with_value_to_string(Arc::new(|v| off_s(shown(v, 1)).map_or(format!("{v:.1}  waits"), |s| format!("{v:.1}  {s:.2} s"))))
        .with_string_to_value(Arc::new(|s| s.split_whitespace().next()?.parse().ok()))
        .into()
}
/// -5 to +5 round a middle.
fn centred(name: &str) -> Setting<f32> {
    FloatParam::new(name, 0.0, FloatRange::Linear { min: -1.0, max: 1.0 })
        .with_value_to_string(Arc::new(|v| synth_plugin::controls::signed(v * 5.0, 1)))
        .with_string_to_value(Arc::new(|s| s.trim().parse::<f32>().ok().map(|v| v / 5.0)))
        .into()
}

synth_plugin::settings! {
    struct Controls {
        osc1_freq: f32 = frequency("Oscillator 1 Frequency", 6.0, |d| oscillator_hz(0, d)),
        osc1_shape: f32 = amount("Oscillator 1 Shape", 0.5),
        osc1_sine: f32 = amount("Oscillator 1 Sine Level", 0.0),
        osc1_ramp: f32 = amount("Oscillator 1 Ramp Level", 0.8),
        osc2_freq: f32 = frequency("Oscillator 2 Frequency", 6.0, |d| oscillator_hz(1, d)),
        osc2_shape: f32 = amount("Oscillator 2 Shape", 0.5),
        osc2_square: f32 = amount("Oscillator 2 Square Level", 0.0),
        osc2_tri: f32 = amount("Oscillator 2 Ramp Level", 0.0),
        osc3_freq: f32 = frequency("Oscillator 3 Frequency", 5.0, |d| oscillator_hz(2, d)),
        osc3_shape: f32 = amount("Oscillator 3 Shape", 0.5),
        osc3_square: f32 = amount("Oscillator 3 Square Level", 0.0),
        osc3_tri: f32 = amount("Oscillator 3 Ramp Level", 0.0),
        noise_colour: f32 = amount("Noise Colour", 0.5),
        noise_level: f32 = amount("Noise Level", 0.0),
        tone1: f32 = amount("Output Filter 1", 0.5),
        tone2: f32 = amount("Output Filter 2", 0.5),
        level1: f32 = amount("Channel 1 Level", 0.6),
        pan1: f32 = amount("Channel 1 Pan", 0.5),
        pan2: f32 = amount("Channel 2 Pan", 0.5),
        level2: f32 = amount("Channel 2 Level", 0.6),
        filter_freq: f32 = frequency("Filter Frequency", 7.0, filter_hz),
        response: f32 = amount("Filter Response", 0.5),
        filter_level: f32 = amount("Filter Level", 0.5),
        ring_level: f32 = amount("Ring Modulator Level", 0.0),
        attack: Secs = time("Envelope Attack", 0.005, 0.002, 1.0, 3.0),
        on: Secs = time("Envelope On", 0.0, 0.0, 2.5, 2.0),
        decay: Secs = time("Envelope Decay", 0.5, 0.003, 15.0, 3.0),
        off: f32 = off("Envelope Off"),
        trapezoid: f32 = amount("Trapezoid Level", 0.0),
        env_level: f32 = amount("Envelope Signal Level", 0.7),
        reverb_mix: f32 = amount("Reverberation Mix", 0.2),
        reverb_level: f32 = amount("Reverberation Level", 0.7),
        key_spread: f32 = amount("Keyboard Pitch Spread", 0.5),
        touch: f32 = amount("Keyboard Dynamics", 0.5),
        range_x: f32 = amount("Joystick Range Sideways", 0.5),
        range_y: f32 = amount("Joystick Range Up", 0.5),
        stick_x: f32 = centred("Joystick Sideways"),
        stick_y: f32 = centred("Joystick Up"),
        attack_button: bool = button("Attack Button", false),
        meter: bool = either("Meter", false, &["Control Voltages", "Signal Levels"]),
        sequencer: Mode = choice("Sequencer", Mode::Still, &["Off", "Record", "Play"]),
        seq_spread: f32 = amount("Sequencer Pitch Spread", 0.5),
        seq_length: Secs = time("Sequence Length", 25.0, 2.0, 240.0, 3.0),
        trigger: bool = either("Envelope Trigger", false, &["Keys", "Sequencer"]),
        fifth: bool = button("Raise a Fifth", false),
        third: bool = button("Raise a Third", false),
        tone: bool = button("Raise a Tone", false),
        semitone: bool = button("Raise a Semitone", false),
        random: bool = button("Random Key", false),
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
        let c = Controls::read(read);
        let raise = [(c.fifth, 7.0), (c.third, 4.0), (c.tone, 2.0), (c.semitone, 1.0)].iter().map(|(on, by)| if *on { *by } else { 0.0 }).sum();
        Patch {
            freq: [c.osc1_freq, c.osc2_freq, c.osc3_freq],
            shape: [c.osc1_shape, c.osc2_shape, c.osc3_shape],
            levels: [[c.osc1_sine, c.osc1_ramp], [c.osc2_square, c.osc2_tri], [c.osc3_square, c.osc3_tri]],
            colour: c.noise_colour,
            noise: c.noise_level,
            tone: [c.tone1, c.tone2],
            level: [c.level1, c.level2],
            pan: [c.pan1, c.pan2],
            filter_freq: c.filter_freq,
            response: c.response,
            filter: c.filter_level,
            ring: c.ring_level,
            attack: c.attack,
            on: c.on,
            decay: c.decay,
            off: c.off,
            trapezoid: c.trapezoid,
            envelope: c.env_level,
            mix: c.reverb_mix,
            reverb: c.reverb_level,
            // 5 on the dial is in tune
            spread: [2.0 * c.key_spread, 2.0 * c.seq_spread],
            touch: c.touch,
            range: [c.range_x, c.range_y],
            stick: [c.stick_x, c.stick_y],
            attack_button: c.attack_button,
            signal: c.meter,
            sequencer: c.sequencer,
            length: c.seq_length,
            by_sequencer: c.trigger,
            raise,
            random: c.random,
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
