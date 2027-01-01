//! Digi-C84, a phase distortion synth plug-in based on the Casio CZ-101: parameters, the panel's layout, and its sound files.

mod figures;
mod output;
mod sysex;
mod voice;

use nih_plug::prelude::*;
use synth_dsp::phase_distortion::{Modulation, PitchBy, Wave, Window};
use synth_dsp::unit::{Cents, Semis};
use synth_panel::{COMPACT, Color32, Control, Files, Kind, Loaded, Panel, Section, Sound};
use synth_plugin::{Instrument, settings::*};
use voice::{Distorted, LineSet, Patch, Select, Steps, Vibrato};

const WAVES: &[&str] = &["Saw", "Square", "Pulse", "Dbl Sine", "Saw Pulse", "Reso I", "Reso II", "Reso III", "Silent", "Dbl Pulse"];
const SECONDS: &[&str] = &["None", "Saw", "Square", "Pulse", "Dbl Sine", "Saw Pulse", "Reso I", "Reso II", "Reso III", "Silent", "Dbl Pulse"];
const WINDOWS: &[&str] = &["Auto", "None", "Saw", "Triangle", "Trapezoid", "Pulse", "Dbl Saw"];
const SELECTS: &[&str] = &["1", "2", "1+2'", "1+1'"];
const OCTAVES: &[&str] = &["-1", "0", "+1"];
const MODULATIONS: &[&str] = &["Off", "Ring", "Noise", "Pitch", "Ring+Pitch", "Ring+Noise"];
const VIBRATOS: &[&str] = &["Triangle", "Saw Up", "Saw Down", "Square"];

/// One of the original's numbers.
fn number<T: Value>(name: &str, default: i32, min: i32, max: i32) -> Setting<T> {
    IntParam::new(name, default, IntRange::Linear { min, max }).into()
}
fn to_99(name: &str, default: i32) -> Setting<u8> {
    number(name, default, 0, 99)
}
/// The step that holds.
fn holds(name: &str) -> Setting<u8> {
    IntParam::new(name, 1, IntRange::Linear { min: 0, max: 8 })
        .with_value_to_string(std::sync::Arc::new(|v| if v == 0 { "Off".into() } else { v.to_string() }))
        .with_string_to_value(std::sync::Arc::new(|s| if s.trim().eq_ignore_ascii_case("off") { Some(0) } else { s.trim().parse().ok() }))
        .into()
}
/// A new sound's first step: the pitch stays, the other two are up at once.
fn first(e: &str) -> (i32, i32) { if e.starts_with("DCO") { (50, 0) } else { (99, 99) } }

synth_plugin::settings! {
    for { 1: "DCO1" in "Line 1", 2: "DCW1" in "Line 1", 3: "DCA1" in "Line 1", 4: "DCO2" in "Line 2", 5: "DCW2" in "Line 2", 6: "DCA2" in "Line 2" }
    /// What each envelope has.
    struct Each(e, Env) {
        r1: u8 = to_99(&format!("{e} Rate 1"), first(e).0),
        r2: u8 = to_99(&format!("{e} Rate 2"), 50),
        r3: u8 = to_99(&format!("{e} Rate 3"), 50),
        r4: u8 = to_99(&format!("{e} Rate 4"), 50),
        r5: u8 = to_99(&format!("{e} Rate 5"), 50),
        r6: u8 = to_99(&format!("{e} Rate 6"), 50),
        r7: u8 = to_99(&format!("{e} Rate 7"), 50),
        r8: u8 = to_99(&format!("{e} Rate 8"), 50),
        l1: u8 = to_99(&format!("{e} Level 1"), first(e).1),
        l2: u8 = to_99(&format!("{e} Level 2"), 0),
        l3: u8 = to_99(&format!("{e} Level 3"), 0),
        l4: u8 = to_99(&format!("{e} Level 4"), 0),
        l5: u8 = to_99(&format!("{e} Level 5"), 0),
        l6: u8 = to_99(&format!("{e} Level 6"), 0),
        l7: u8 = to_99(&format!("{e} Level 7"), 0),
        l8: u8 = to_99(&format!("{e} Level 8"), 0),
        sus: u8 = holds(&format!("{e} Sustain")),
        end: u8 = number(&format!("{e} End"), 2, 1, 8),
    }
    struct Controls {
        first1: usize = pick("DCO1 First", 0, WAVES),
        second1: usize = pick("DCO1 Second", 0, SECONDS),
        window1: usize = pick("DCO1 Window", 0, WINDOWS),
        dcw_key1: u8 = number("DCW1 Key Follow", 0, 0, 9),
        dca_key1: u8 = number("DCA1 Key Follow", 0, 0, 9),
        first2: usize = pick("DCO2 First", 0, WAVES),
        second2: usize = pick("DCO2 Second", 0, SECONDS),
        window2: usize = pick("DCO2 Window", 0, WINDOWS),
        dcw_key2: u8 = number("DCW2 Key Follow", 0, 0, 9),
        dca_key2: u8 = number("DCA2 Key Follow", 0, 0, 9),
        select: usize = pick("Line Select", 0, SELECTS),
        octave: usize = pick("Octave", 1, OCTAVES),
        det_down: bool = either("Detune Way", false, &["Up", "Down"]),
        det_oct: u8 = number("Detune Octave", 0, 0, 3),
        det_note: u8 = number("Detune Note", 0, 0, 11),
        det_fine: u8 = number("Detune Fine", 0, 0, 60),
        modulation: usize = pick("Modulation", 0, MODULATIONS),
        mute: bool = button("Mute Line 1", false),
        vib_wave: usize = pick("Vibrato Wave", 0, VIBRATOS),
        vib_delay: u8 = to_99("Vibrato Delay", 0),
        vib_rate: u8 = to_99("Vibrato Rate", 50),
        vib_depth: u8 = to_99("Vibrato Depth", 0),
        vib_on: bool = button("Vibrato", false),
        porta: bool = button("Portamento", false),
        porta_time: u8 = to_99("Porta Time", 30),
        solo: bool = button("Solo", false),
        bend_range: u8 = number("Bend Range", 2, 0, 12),
        transpose: Semis = semitones("Key Transpose", 0, -24, 24),
        tune: Cents = cents("Master Tune", 50.0),
        volume: f32 = amount("Volume", 0.6),
        clean: bool = button("Clean", false),
    }
    with { envelopes: [Each; 6] = envelopes }
}
fn envelopes(read: &mut dyn FnMut(usize) -> f32) -> [Each; 6] {
    std::array::from_fn(|n| Each::of(|i| read(Each::at(n, i))))
}
/// Envelope `n`: pitch, warp and amplitude of line 1, then of line 2.
const fn env(n: usize, i: Env) -> usize { Each::at(n, i as usize) }

/// The chip's numbers for a name on the panel's list: the wave, and the window that a resonance brings along.
fn wave(i: usize) -> (Wave, Window) {
    match i {
        0 => (Wave::Saw, Window::None),
        1 => (Wave::Square, Window::None),
        2 => (Wave::Pulse, Window::None),
        3 => (Wave::DoubleSine, Window::None),
        4 => (Wave::SawPulse, Window::None),
        5 => (Wave::Resonance, Window::Saw),
        6 => (Wave::Resonance, Window::Triangle),
        7 => (Wave::Resonance, Window::Trapezoid),
        8 => (Wave::Silent, Window::None),
        _ => (Wave::DoublePulse, Window::None),
    }
}
/// A line's two waves and its one window, for the three lists on the panel. Of two resonances the first brings the window.
fn waves_of(first: usize, second: usize, window: usize) -> ([Wave; 2], Window) {
    let (a, b) = (wave(first), if second == 0 { wave(first) } else { wave(second - 1) });
    let own = if a.1 == Window::None { b.1 } else { a.1 };
    ([a.0, b.0], if window == 0 { own } else { Window::ALL[(window - 1).min(5)] })
}
/// The other way: a place in `WAVES` and one in `WINDOWS`.
fn listed(l: &sysex::Line) -> [usize; 3] {
    let window = (l.window as usize).min(5);
    let any = l.first == 6 || l.second == Some(6);
    let resonance = any && (1..4).contains(&window);
    let place = |w: u8| match w { 0..=2 => w as usize, 3 => 8, 4 | 5 => w as usize - 1, 6 => if resonance { 4 + window } else { 5 }, _ => 9 };
    [place(l.first), l.second.map_or(0, |s| 1 + place(s)), if resonance || !any && window == 0 { 0 } else { 1 + window }]
}

/// Which parameters a tone in a file sets, and to what. What the file leaves open, like portamento and bend range, isn't named: there it is the player's.
fn sound(t: sysex::Tone) -> Sound {
    let mut v: Vec<(usize, f32)> = Vec::new();
    for (n, l) in t.lines.iter().enumerate() {
        let places = [[Ix::first1, Ix::second1, Ix::window1, Ix::dca_key1, Ix::dcw_key1], [Ix::first2, Ix::second2, Ix::window2, Ix::dca_key2, Ix::dcw_key2]][n];
        let [a, b, c] = listed(l);
        v.extend(places.into_iter().zip([a, b, c, l.follow[0] as usize, l.follow[1] as usize]).map(|(i, x)| (i as usize, x as f32)));
        for (k, e) in l.envelopes.iter().enumerate() {
            let at = |i: Env| env(3 * n + 2 - k, i);
            for s in 0..8 { v.extend([(at(Env::r1) + s, e.rates[s] as f32), (at(Env::l1) + s, e.levels[s] as f32)]) }
            v.extend([(at(Env::sus), e.sustain as f32), (at(Env::end), e.end as f32)]);
        }
    }
    let modulation = match (t.ring, t.pitch, t.noise) { (false, false, _) => 0, (true, false, _) => 1, (false, true, true) => 2, (false, true, false) => 3, (true, true, false) => 4, (true, true, true) => 5 };
    let [wave, delay, rate, depth] = t.vibrato;
    v.extend([
        (Ix::select, [0, 1, 3, 2][t.select as usize & 3] as f32), (Ix::octave, (t.octave + 1) as f32), (Ix::det_down, t.detune.0 as u8 as f32),
        (Ix::det_fine, t.detune.1 as f32), (Ix::det_oct, (t.detune.2 / 12) as f32), (Ix::det_note, (t.detune.2 % 12) as f32), (Ix::modulation, modulation as f32),
        (Ix::mute, t.mute as u8 as f32), (Ix::vib_wave, wave as f32), (Ix::vib_delay, delay as f32), (Ix::vib_rate, rate as f32), (Ix::vib_depth, depth as f32),
        // it is a switch beside the tone there, but one with a depth was made to have it
        (Ix::vib_on, (depth > 0) as u8 as f32),
    ].map(|(i, x)| (i as usize, x)));
    Sound { name: t.name, values: v.into_iter().map(|(i, x)| (IDS[i].to_string(), x)).collect() }
}

fn tone(s: &Sound) -> sysex::Tone {
    let get = |i: usize| s.values.iter().find(|v| v.0 == IDS[i]).map_or(0, |v| v.1.round() as i32);
    let own = |i: Ix| get(i as usize) as u8;
    let line = |n: usize| {
        let [a, b, c, amp, warp] = [[Ix::first1, Ix::second1, Ix::window1, Ix::dca_key1, Ix::dcw_key1], [Ix::first2, Ix::second2, Ix::window2, Ix::dca_key2, Ix::dcw_key2]][n].map(own);
        let (waves, window) = waves_of(a as usize, b as usize, c as usize);
        let number = |w: Wave| Wave::ALL.iter().position(|x| *x == w).unwrap_or(0) as u8;
        sysex::Line {
            first: number(waves[0]), second: (b > 0).then(|| number(waves[1])), window: Window::ALL.iter().position(|x| *x == window).unwrap_or(0) as u8,
            follow: [amp, warp],
            envelopes: std::array::from_fn(|k| {
                let at = |i: Env| env(3 * n + 2 - k, i);
                sysex::Envelope {
                    rates: std::array::from_fn(|s| get(at(Env::r1) + s) as u8), levels: std::array::from_fn(|s| get(at(Env::l1) + s) as u8),
                    sustain: get(at(Env::sus)) as u8, end: get(at(Env::end)) as u8,
                }
            }),
        }
    };
    let modulation = own(Ix::modulation);
    sysex::Tone {
        name: s.name.clone(),
        select: [0, 1, 3, 2][own(Ix::select) as usize & 3],
        octave: get(Ix::octave as usize) as i8 - 1,
        detune: (own(Ix::det_down) > 0, own(Ix::det_fine), 12 * own(Ix::det_oct) + own(Ix::det_note)),
        vibrato: [Ix::vib_wave, Ix::vib_delay, Ix::vib_rate, Ix::vib_depth].map(own),
        ring: matches!(modulation, 1 | 4 | 5), pitch: modulation >= 2, noise: matches!(modulation, 2 | 5), mute: own(Ix::mute) > 0,
        lines: [line(0), line(1)],
    }
}

static FILES: Files = Files {
    extension: "syx",
    slots: 16,
    read: |bytes| {
        let mut sounds: Vec<Sound> = sysex::read(bytes)?.into_iter().map(sound).collect();
        Ok(if sounds.len() == 1 { Loaded::Sound(sounds.remove(0)) } else { Loaded::Cartridge(sounds) })
    },
    write: |sounds| sysex::write(&sounds.iter().map(tone).collect::<Vec<_>>()),
};

struct DigiC84;

impl Instrument for DigiC84 {
    const NAME: &'static str = "Digi-C84";
    const CLAP_ID: &'static str = "dev.dpvy.digic84";
    const DESCRIPTION: &'static str = "Phase distortion synth, based on the Casio CZ-101";
    const IDS: &'static [&'static str] = IDS;
    const PATCHES: &'static str = include_str!(concat!(env!("OUT_DIR"), "/bank.json"));
    const FILES: Option<&'static Files> = Some(&FILES);
    const FADERS: &'static [usize] = &[
        env(1, Env::l1), env(1, Env::l2), env(1, Env::r2), env(2, Env::r1), env(2, Env::r2), env(4, Env::l1), env(4, Env::l2), env(4, Env::r2), Ix::volume as usize,
    ];
    const KNOBS: &'static [usize] = &[
        Ix::first1 as usize, Ix::second1 as usize, Ix::first2 as usize, Ix::second2 as usize, Ix::det_fine as usize, Ix::vib_rate as usize, Ix::vib_depth as usize, Ix::porta_time as usize,
    ];
    type Params = SynthParams;
    type Engine = Distorted;

    fn panel() -> Panel {
        let grey = Color32::from_rgb(0xb4, 0xb8, 0xbc);
        let lines = [Color32::from_rgb(0x5c, 0xa8, 0xdc), Color32::from_rgb(0xdc, 0x70, 0x64)];
        let own = |i: Ix, label, kind| Control { index: i as usize, label, kind };
        // a row of boxes from this left edge
        let row = |mut s: Section, x: f32, y: f32, boxes: &[(usize, &'static str, f32)]| {
            let mut x = x;
            for (index, label, w) in boxes {
                s = s.place(x + w / 2.0, y, Control { index: *index, label, kind: Kind::Field(*w) });
                x += w;
            }
            s
        };
        let new = |title, colour, x: f32, y: f32, w: f32, h: f32| Section::new(title, colour, vec![]).at(x, y, w, h);
        let mut all = Vec::new();
        const TOP: [f32; 2] = [48.0, 238.0];
        const HIGH: f32 = 182.0;

        let y = TOP[0];
        all.push(new("EFFECT", grey, 14.0, y, 180.0, HIGH)
            .place(40.0, y + 88.0, own(Ix::volume, "Volume", Kind::Fader))
            .place(96.0, y + 42.0, own(Ix::vib_on, "Vibrato", Kind::Button))
            .place(154.0, y + 42.0, own(Ix::solo, "Solo", Kind::Button))
            .place(96.0, y + 88.0, own(Ix::porta, "Portamento", Kind::Button))
            .place(154.0, y + 86.0, own(Ix::porta_time, "Time", Kind::Field(44.0)))
            .place(96.0, y + 130.0, own(Ix::bend_range, "Bend range", Kind::Field(48.0)))
            .place(154.0, y + 132.0, own(Ix::clean, "Clean", Kind::Button)));
        let y = TOP[1];
        all.push(row(row(row(new("MASTER", grey, 14.0, y, 180.0, HIGH), 24.0, y + 38.0, &[(Ix::octave as usize, "Octave", 50.0), (Ix::transpose as usize, "Transpose", 54.0), (Ix::tune as usize, "Tune", 56.0)]),
            24.0, y + 104.0, &[(Ix::vib_wave as usize, "Wave", 80.0), (Ix::vib_delay as usize, "Delay", 80.0)]),
            24.0, y + 140.0, &[(Ix::vib_rate as usize, "Rate", 80.0), (Ix::vib_depth as usize, "Depth", 80.0)]).print(104.0, y + 78.0, "VIBRATO"));
        let (x, w) = (202.0, 316.0);
        all.push(new("PROGRAMMER", grey, x, TOP[0], w, HIGH));
        all.push(new("LINE SELECT", grey, x, y, w, 60.0)
            .place(x + w / 2.0, y + 38.0, own(Ix::select, "", Kind::Choice(&[("1", 0), ("2", 1), ("1+2'", 2), ("1+1'", 3)]))));
        all.push(row(new("DETUNE OF LINE 2, OR 1'", grey, x, y + 64.0, w, 54.0), x + 10.0, y + 96.0, &[
            (Ix::det_down as usize, "+/-", 74.0), (Ix::det_oct as usize, "Octave", 74.0), (Ix::det_note as usize, "Note", 74.0), (Ix::det_fine as usize, "Fine", 74.0),
        ]));
        all.push(row(new("MODULATION BY LINE 1", grey, x, y + 122.0, w, 60.0), x + 10.0, y + 158.0, &[(Ix::modulation as usize, "Kind", 130.0)])
            .place(x + 230.0, y + 158.0, own(Ix::mute, "Mute line 1", Kind::Button)));

        const BLOCK: f32 = 264.0;
        const GAP: f32 = 14.0;
        for (n, colour) in lines.into_iter().enumerate() {
            let y = TOP[n];
            for k in 0..3 {
                let (x, e) = (526.0 + k as f32 * (BLOCK + GAP), 3 * n + k);
                let title = [["DCO 1   WAVE AND PITCH", "DCW 1   WARP", "DCA 1   LOUDNESS"], ["DCO 2   WAVE AND PITCH", "DCW 2   WARP", "DCA 2   LOUDNESS"]][n][k];
                let wide = if k == 0 { 158.0 } else { BLOCK - 12.0 };
                let mut s = new(title, colour, x, y, BLOCK, HIGH).figure(x + 6.0, y + 20.0, wide, 58.0, figures::ENVELOPES[e]);
                if k == 0 { s = s.figure(x + 168.0, y + 20.0, BLOCK - 174.0, 58.0, figures::WAVES[n]) }
                const RATES: [&str; 8] = ["Rate 1", "2", "3", "4", "5", "6", "7", "8"];
                const LEVELS: [&str; 8] = ["Level 1", "2", "3", "4", "5", "6", "7", "8"];
                for (i, names, y) in [(Env::r1, RATES, y + 95.0), (Env::l1, LEVELS, y + 126.0)] {
                    s = row(s, x + 6.0, y, &std::array::from_fn::<_, 8, _>(|j| (env(e, i) + j, names[j], 31.5)));
                }
                let ends = [(env(e, Env::sus), "Sustain", 40.0), (env(e, Env::end), "End", 36.0)];
                let foot = y + 161.0;
                let of = |a: Ix, b: Ix| if n == 0 { a as usize } else { b as usize };
                s = match k {
                    0 => row(row(s, x + 6.0, foot, &ends), x + 84.0, foot, &[
                        (of(Ix::first1, Ix::first2), "First", 58.0), (of(Ix::second1, Ix::second2), "Second", 58.0), (of(Ix::window1, Ix::window2), "Window", 58.0),
                    ]),
                    _ => row(row(s, x + 6.0, foot, &ends), x + 200.0, foot, &[
                        if k == 1 { (of(Ix::dcw_key1, Ix::dcw_key2), "Key follow", 58.0) } else { (of(Ix::dca_key1, Ix::dca_key2), "Key follow", 58.0) },
                    ]),
                };
                if k > 0 { s = s.rule(x - GAP + 1.0, y + HIGH / 2.0, x - 1.0, y + HIGH / 2.0) }
                all.push(s);
            }
        }
        Panel { name: "Digi-C84", tagline: "Phase distortion synthesizer", size: (1360, 600), style: COMPACT, rows: vec![all] }
    }

    fn patch(read: &mut dyn FnMut(usize) -> f32) -> Patch {
        let c = Controls::read(read);
        let steps = |e: Each| Steps {
            rates: [e.r1, e.r2, e.r3, e.r4, e.r5, e.r6, e.r7, e.r8], levels: [e.l1, e.l2, e.l3, e.l4, e.l5, e.l6, e.l7, e.l8], sustain: e.sus, end: e.end,
        };
        let line = |n: usize, (first, second, window): (usize, usize, usize), warp_follow: u8, amp_follow: u8| {
            let (waves, window) = waves_of(first, second, window);
            LineSet { waves, window, pitch: steps(c.envelopes[3 * n]), warp: steps(c.envelopes[3 * n + 1]), amp: steps(c.envelopes[3 * n + 2]), warp_follow, amp_follow }
        };
        let fine = c.det_oct as i32 * 12 * 256 + c.det_note as i32 * 256 + sysex::skipping(c.det_fine) as i32 * 4;
        Patch {
            lines: [line(0, (c.first1, c.second1, c.window1), c.dcw_key1, c.dca_key1), line(1, (c.first2, c.second2, c.window2), c.dcw_key2, c.dca_key2)],
            select: [Select::One, Select::Two, Select::OneAndTwo, Select::OneTwice][c.select.min(3)],
            detune: if c.det_down { -fine } else { fine },
            modulation: Modulation {
                ring: matches!(c.modulation, 1 | 4 | 5),
                pitch: match c.modulation { 2 | 5 => PitchBy::Noise, 3 | 4 => PitchBy::Line, _ => PitchBy::Nothing },
                mute: c.mute,
            },
            octave: c.octave as i8 - 1,
            transpose: c.transpose.0 as i8,
            vibrato: Vibrato { on: c.vib_on, wave: c.vib_wave as u8, delay: c.vib_delay, rate: c.vib_rate, depth: c.vib_depth },
            solo: c.solo,
            porta: c.porta,
            porta_time: c.porta_time,
            bend_range: c.bend_range,
            tune: c.tune,
            volume: c.volume,
            clean: c.clean,
        }
    }
}

synth_plugin::export!(DigiC84);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_and_presets_name_real_parameters() {
        synth_plugin::Synth::<DigiC84>::check_panel_and_presets();
    }

    #[test]
    fn every_setting_is_on_the_panel() {
        let mut on: Vec<usize> = DigiC84::panel().controls(&|_| 0);
        on.sort();
        assert_eq!(on, (0..IDS.len()).collect::<Vec<_>>());
    }

    /// A sound with every value at random goes into a file and comes back.
    #[test]
    fn a_file_keeps_all_that_a_tone_has() {
        let mut z = 1u32;
        let mut r = |n: u32| { z = z.wrapping_mul(1664525).wrapping_add(1013904223); ((z >> 16) % n) as f32 };
        for _ in 0..200 {
            let mut v: Vec<(String, f32)> = Vec::new();
            for n in 0..6 {
                for k in 0..16 { v.push((IDS[env(n, Env::r1) + k].into(), r(100))) }
                v.extend([(IDS[env(n, Env::sus)].into(), r(9)), (IDS[env(n, Env::end)].into(), 1.0 + r(8))]);
            }
            for (i, n) in [
                (Ix::first1, 10), (Ix::second1, 11), (Ix::window1, 7), (Ix::dcw_key1, 10), (Ix::dca_key1, 10), (Ix::first2, 10), (Ix::second2, 11), (Ix::window2, 7),
                (Ix::dcw_key2, 10), (Ix::dca_key2, 10), (Ix::select, 4), (Ix::octave, 3), (Ix::det_down, 2), (Ix::det_oct, 4), (Ix::det_note, 12), (Ix::det_fine, 61),
                (Ix::modulation, 6), (Ix::mute, 2), (Ix::vib_wave, 4), (Ix::vib_delay, 100), (Ix::vib_rate, 100), (Ix::vib_depth, 100),
            ] { v.push((IDS[i as usize].into(), r(n))) }
            let s = Sound { name: "A".into(), values: v };
            let Ok(Loaded::Sound(b)) = (FILES.read)(&(FILES.write)(std::slice::from_ref(&s))) else { panic!() };
            let get = |s: &Sound, id: &str| s.values.iter().find(|v| v.0 == id).map(|v| v.1 as usize);
            for (id, x) in &s.values {
                // the same waves and window may have another name
                if ["first", "second", "window"].iter().any(|n| id.starts_with(n)) { continue }
                assert_eq!(get(&b, id), Some(*x as usize), "{id}");
            }
            for n in ["1", "2"] {
                let of = |s: &Sound| { let g = |i: &str| get(s, &format!("{i}{n}")).unwrap(); waves_of(g("first"), g("second"), g("window")) };
                assert_eq!(of(&s), of(&b));
            }
        }
    }

    #[test]
    fn the_resonances_keep_their_names_in_a_file() {
        for (first, second, window) in [(5, 0, 0), (6, 0, 0), (7, 0, 0), (0, 7, 0), (5, 2, 0), (0, 0, 0), (0, 0, 2), (5, 0, 5), (9, 9, 0)] {
            let (waves, w) = waves_of(first, second, window);
            let number = |w: Wave| Wave::ALL.iter().position(|x| *x == w).unwrap() as u8;
            let blank = sysex::Envelope { rates: [0; 8], levels: [0; 8], sustain: 0, end: 1 };
            let l = sysex::Line { first: number(waves[0]), second: (second > 0).then(|| number(waves[1])), window: Window::ALL.iter().position(|x| *x == w).unwrap() as u8, follow: [0; 2], envelopes: [blank; 3] };
            assert_eq!(listed(&l), [first, second, window]);
        }
    }
}
