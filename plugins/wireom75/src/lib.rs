//! Wire-Om75, one voice played with a ring on a wire or with keys, and with a hand on its volume, based on the ondes Martenot: parameters and
//! the panel's layout.

mod hands;
mod voice;
mod waves;

use nih_plug::prelude::*;
use std::sync::Arc;
use synth_dsp::unit::{Cents, Hz, Secs, Semis};
use synth_panel::{Color32, Control, Kind, Panel, Section, TABLE, TABLE_RING};
use synth_plugin::{Instrument, settings::*};
use voice::{Ondes, PLAYERS, Patch, RANGE, Touch};
use waves::Mix;

const NAMES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
/// A place on the wire, as a note and hundredths of a semitone.
fn place_text(v: f32) -> String {
    // in whole hundredths, with half way always counted from the note below: "C1 +50", never "C#1 -50"
    let all = (v * 100.0).round() as i32;
    let n = (all + 49).div_euclid(100);
    let cents = all - 100 * n;
    let name = format!("{}{}", NAMES[n as usize % 12], n / 12 - 1);
    if cents == 0 { name } else { format!("{name} {cents:+}") }
}
fn place_of(s: &str) -> Option<f32> {
    let s = s.trim();
    if let Ok(v) = s.parse::<f32>() { return Some(v) }
    let (name, cents) = s.split_once(' ').unwrap_or((s, "0"));
    let at = name.find(|c: char| c.is_ascii_digit() || c == '-')?;
    let i = NAMES.iter().position(|n| n.eq_ignore_ascii_case(&name[..at]))?;
    Some((12 * (name[at..].parse::<i32>().ok()? + 1)) as f32 + i as f32 + cents.trim().parse::<f32>().ok()? / 100.0)
}

/// How far a tone's own knob is up, of five steps.
fn level(name: &str) -> Setting<usize> {
    pick(name, 4, &["1", "2", "3", "4", "5"])
}

impl Position for Touch {
    const ALL: &'static [Self] = &[Self::Height, Self::Force, Self::Key];
}

synth_plugin::settings! {
    struct Controls {
        onde: bool = button("Onde", true),
        creux: bool = button("Creux", false),
        petit: bool = button("Petit Gambe", false),
        gambe: bool = button("Gambe", false),
        nasillard: bool = button("Nasillard", false),
        octaviant: bool = button("Octaviant", false),
        tutti: bool = button("Tutti", false),
        petit_level: usize = level("Petit Gambe Level"),
        octaviant_level: usize = level("Octaviant Level"),
        breath: f32 = amount("Breath", 0.0),
        mute: f32 = amount("Mute", 0.0),
        quarter_down: bool = button("Quarter Down", false),
        quarter_up: bool = button("Quarter Up", false),
        half_up: bool = button("Semitone Up", false),
        tone_up: bool = button("Tone Up", false),
        third_up: bool = button("Third Up", false),
        fifth_up: bool = button("Fifth Up", false),
        octave: bool = either("Octave", false, &["Low", "High"]),
        tune: Cents = cents("Tuning", 100.0),
        play: bool = either("Keys Play", false, &["Steps", "Glides"]),
        hand: Secs = time("Hand Time", 0.3, 0.02, 3.0, 3.0),
        priority: bool = either("Key Priority", false, &["Last", "Lowest"]),
        release: bool = either("Without A Key", false, &["Silent", "Holds"]),
        sideways: Semis = FloatParam::new("Key Travel", 1.0, FloatRange::Linear { min: 0.0, max: 2.0 }).with_unit(" st").with_value_to_string(formatters::v2s_f32_rounded(2)).into(),
        mode: bool = either("Mode", false, &["Easy", "Hand"]),
        intensity: f32 = amount("Intensity", 0.0),
        feel: f32 = amount("Feel", 0.7),
        touch: Touch = choice("Ring Volume", Touch::Height, &["Height", "Force", "Key"]),
        press_to: bool = either("Pressure", false, &["Volume", "Vibrato"]),
        attack: Secs = time("Attack", 0.07, 0.005, 3.0, 3.0),
        fall: Secs = time("Fall", 0.12, 0.005, 3.0, 3.0),
        vibrato: Cents = FloatParam::new("Vibrato", 0.0, FloatRange::Skewed { min: 0.0, max: 100.0, factor: 0.5 }).with_unit(" ct").with_value_to_string(formatters::v2s_f32_rounded(0)).into(),
        vibrato_rate: Hz = hertz("Vibrato Rate", 5.2, 2.0, 9.0, 1.0),
        plain: bool = button("Plain Speaker", true),
        springs: bool = button("Springs", false),
        gong: bool = button("Gong", false),
        palme: bool = button("Palme", false),
        balance: f32 = amount("Speaker Balance", 0.5),
        power: f32 = amount("Power", 0.5),
        apart: f32 = amount("Speakers Apart", 0.6),
        valves: f32 = amount("Valves", 0.0),
        players: usize = IntParam::new("Players", 1, IntRange::Linear { min: 1, max: PLAYERS as i32 }).into(),
        loose: f32 = amount("Looseness", 0.5),
        volume: f32 = amount("Volume", 0.7),
        ring: f32 = FloatParam::new("Ring", 60.0, FloatRange::Linear { min: RANGE.0, max: RANGE.1 })
            .with_value_to_string(Arc::new(place_text)).with_string_to_value(Arc::new(place_of)).into(),
    }
}


struct WireOm75;

impl Instrument for WireOm75 {
    const NAME: &'static str = "Wire-Om75";
    const CLAP_ID: &'static str = "dev.dpvy.wire75";
    const DESCRIPTION: &'static str = "One voice, slid along a wire, based on the ondes Martenot";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    const FADERS: &'static [usize] = &[
        Ix::intensity as usize, Ix::breath as usize, Ix::mute as usize, Ix::attack as usize, Ix::fall as usize, Ix::hand as usize, Ix::vibrato as usize,
        Ix::balance as usize, Ix::volume as usize,
    ];
    const KNOBS: &'static [usize] = &[
        Ix::vibrato_rate as usize, Ix::valves as usize, Ix::players as usize, Ix::loose as usize, Ix::power as usize, Ix::apart as usize, Ix::feel as usize, Ix::sideways as usize,
    ];
    /// How it is played stays the player's own.
    const KEPT: &'static [usize] = &[
        Ix::mode as usize, Ix::intensity as usize, Ix::feel as usize, Ix::touch as usize, Ix::press_to as usize, Ix::priority as usize, Ix::release as usize, Ix::sideways as usize,
        Ix::ring as usize, Ix::tune as usize,
    ];
    type Params = SynthParams;
    type Engine = Ondes;

    fn panel() -> Panel {
        use Kind::{Button, Cap, Fader, Knob, Ring, Slide};
        let c = |ix: Ix, label, kind| Control { index: ix as usize, label, kind };
        let (red, black, blue) = (Color32::from_rgb(0x9c, 0x2a, 0x22), Color32::from_rgb(0x30, 0x2c, 0x28), Color32::from_rgb(0x2c, 0x5a, 0x78));
        let amber = Cap(Color32::from_rgb(0xff, 0xb0, 0x45));
        let part = |title, accent, x: f32, y: f32| Section::new(title, accent, vec![]).at(x, y, 10.0, 10.0);
        let s = |i: usize| 48.0 + 42.6 * i as f32;
        let k = |i: usize| 50.0 + 49.0 * i as f32;
        let e = |i: usize| 1071.0 + 58.5 * i as f32;
        Panel {
            name: "Wire-Om75",
            tagline: "Ring, keys and one left hand",
            size: (1360, 700),
            style: TABLE,
            rows: vec![vec![
                part("TONES", black, 32.0, 66.0)
                    .place(s(0), 95.0, c(Ix::onde, "O\nonde", Button)).place(s(1), 95.0, c(Ix::creux, "C\ncreux", Button))
                    .place(s(2), 95.0, c(Ix::petit, "g\npetit g.", Button)).place(s(3), 95.0, c(Ix::gambe, "G\ngambe", Button))
                    .place(s(4), 95.0, c(Ix::nasillard, "N\nnasillard", Button)).place(s(5), 95.0, c(Ix::octaviant, "8\noctaviant", Button))
                    .place(s(6), 95.0, c(Ix::tutti, "T\ntutti", Button)),
                part("", black, 32.0, 150.0)
                    .place(66.0, 154.0, c(Ix::petit_level, "g level", Knob)).place(136.0, 154.0, c(Ix::octaviant_level, "8 level", Knob))
                    .place(210.0, 154.0, c(Ix::breath, "Breath", Knob)).place(282.0, 154.0, c(Ix::mute, "Mute", Knob)).rule(32.0, 192.0, 316.0, 192.0),
                part("TRANSPOSE", black, 32.0, 204.0)
                    .place(k(0), 232.0, c(Ix::quarter_down, "-1/4\ntone", Button)).place(k(1), 232.0, c(Ix::quarter_up, "+1/4\ntone", Button))
                    .place(k(2), 232.0, c(Ix::half_up, "+1/2\ntone", Button)).place(k(3), 232.0, c(Ix::tone_up, "+1\ntone", Button))
                    .place(k(4), 232.0, c(Ix::third_up, "+3\nthird", Button)).place(k(5), 232.0, c(Ix::fifth_up, "+5\nfifth", Button))
                    .rule(32.0, 268.0, 316.0, 268.0),
                part("RIGHT HAND", black, 32.0, 280.0)
                    .place(72.0, 304.0, c(Ix::play, "Keys", Slide(&[("STEP", 0), ("GLIDE", 1)]))).place(172.0, 304.0, c(Ix::octave, "Octave", Slide(&[("LOW", 0), ("HIGH", 1)])))
                    .place(270.0, 304.0, c(Ix::priority, "Which key", Slide(&[("LAST", 0), ("LOW", 1)])))
                    .place(72.0, 352.0, c(Ix::hand, "Hand time", Knob)).place(172.0, 352.0, c(Ix::sideways, "Key travel", Knob)).place(270.0, 352.0, c(Ix::tune, "Tuning", Knob))
                    .rule(32.0, 390.0, 316.0, 390.0),
                part("LEFT HAND", red, 32.0, 402.0)
                    .place(76.0, 510.0, c(Ix::intensity, "Intensity", Fader))
                    .place(168.0, 430.0, c(Ix::mode, "Volume by", Slide(&[("EASY", 0), ("HAND", 1)]))).place(262.0, 430.0, c(Ix::press_to, "Pressure", Slide(&[("VOL.", 0), ("VIB.", 1)])))
                    .place(150.0, 486.0, c(Ix::attack, "Attack", Knob)).place(214.0, 486.0, c(Ix::fall, "Fall", Knob)).place(278.0, 486.0, c(Ix::feel, "Feel", Knob))
                    .place(214.0, 550.0, c(Ix::touch, "Volume on the ring", Slide(&[("HEIGHT", 0), ("FORCE", 1), ("KEY", 2)])))
                    .place(214.0, 598.0, c(Ix::release, "Without a key", Slide(&[("SILENT", 0), ("HOLDS", 1)])))
                    .print(174.0, 644.0, "EASY, attack and fall are ours: how hard you strike sets the volume.").print(174.0, 656.0, "HAND: wheel, breath, pedal or pressure is the intensity key.")
                    .print(174.0, 668.0, "On the ring: sideways is pitch, upwards is louder."),
                part("", black, 0.0, 0.0)
                    .place(432.0, 320.0, c(Ix::plain, "PLAIN", amber)).place(592.0, 320.0, c(Ix::springs, "SPRINGS", amber))
                    .place(772.0, 320.0, c(Ix::gong, "GONG", amber)).place(938.0, 320.0, c(Ix::palme, "PALME", amber)),
                part("SPEAKERS", red, 1048.0, 66.0)
                    .place(e(0), 96.0, c(Ix::balance, "Plain - rest", Knob)).place(e(1) + 9.0, 96.0, c(Ix::power, "Power", Knob)).place(e(2) + 9.0, 96.0, c(Ix::apart, "Apart", Knob))
                    .place(e(4), 96.0, c(Ix::volume, "Volume", Knob)).rule(1048.0, 136.0, 1328.0, 136.0),
                part("OURS: VIBRATO BY ITSELF", blue, 1048.0, 150.0)
                    .place(e(0), 182.0, c(Ix::vibrato, "Vibrato", Knob)).place(e(1) + 9.0, 182.0, c(Ix::vibrato_rate, "Rate", Knob)),
                part("OURS: A SECTION, AND OLDER MODELS", blue, 1048.0, 236.0)
                    .place(e(0), 270.0, c(Ix::players, "Players", Knob)).place(e(1) + 9.0, 270.0, c(Ix::loose, "Loose", Knob)).place(e(4), 270.0, c(Ix::valves, "Valves", Knob)),
                part("", black, 0.0, 0.0).place(TABLE_RING.0, TABLE_RING.1, c(Ix::ring, "Ring", Ring(Ix::touch as usize))),
            ]],
        }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        let c = Controls::read(read);
        let one = |on: bool| on as u8 as f32;
        // T puts every tone but the petit gambé on, through resistors of its own, so it adds to those that are on already
        let all = one(c.tutti);
        let part = |step: usize| (step as f32 + 1.0) / 5.0;
        Patch {
            mix: Mix {
                onde: one(c.onde) + all,
                creux: one(c.creux) + all,
                gambe: one(c.gambe) + all,
                petit: one(c.petit) * part(c.petit_level),
                nasillard: one(c.nasillard) + all,
                octaviant: one(c.octaviant) * part(c.octaviant_level) + 0.55 * all,
            },
            breath: c.breath,
            mute: c.mute,
            octave: c.octave,
            shift: 0.5 * (one(c.quarter_up) - one(c.quarter_down)) + one(c.half_up) + 2.0 * one(c.tone_up) + 4.0 * one(c.third_up) + 7.0 * one(c.fifth_up) + c.tune.0 / 100.0,
            glides: c.play,
            hand: c.hand,
            lowest: c.priority,
            hold: c.release,
            sideways: c.sideways.0,
            by_hand: c.mode,
            intensity: c.intensity,
            feel: c.feel,
            touch: c.touch,
            press_shakes: c.press_to,
            attack: c.attack,
            fall: c.fall,
            vibrato: c.vibrato.0 / 100.0,
            vibrato_rate: c.vibrato_rate,
            speakers: [c.plain, c.springs, c.gong, c.palme],
            balance: c.balance,
            power: c.power,
            apart: c.apart,
            valves: c.valves,
            players: c.players,
            loose: c.loose,
            volume: c.volume,
            ring: c.ring,
        }
    }
}

synth_plugin::export!(WireOm75);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_and_presets_name_real_parameters() {
        synth_plugin::Synth::<WireOm75>::check_panel_and_presets();
    }

    #[test]
    fn a_place_on_the_wire_reads_back() {
        for v in [24.0, 60.0, 61.25, 70.6, 95.0] { assert!((place_of(&place_text(v)).unwrap() - v).abs() < 0.006, "{}", place_text(v)) }
        assert_eq!(place_of("a4"), Some(69.0));
    }
}
