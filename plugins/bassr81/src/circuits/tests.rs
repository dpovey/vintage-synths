use super::{amplifier::Amplifier, control::{Control, Knobs}, oscillator::Oscillator};
use std::f64::consts::TAU;
use synth_dsp::{bass_filter::{Loaded, Parts}, note_hz};

const SR: f64 = 48000.0;
const KNOBS: Knobs = Knobs { cutoff: 0.5, env_mod: 0.6, decay: 0.5, accent: 1.0, resonance: 0.7 };

/// Notes of `step` seconds with the gate up for 7/12 of it: the highest cutoff in each, in octaves over where it rests, and the highest current into the
/// BA662A, in microamperes.
fn peaks(k: &Knobs, accents: &[bool], step: f64) -> Vec<[f64; 2]> {
    let mut c = Control::new(SR);
    let rest = (0..4800).map(|_| c.next(false, false, k)[0]).last().unwrap();
    let n = (step * SR) as usize;
    accents.iter().map(|on| {
        c.strike();
        (0..n).fold([f64::MIN, 0.0], |m, i| {
            let y = c.next(i < n * 7 / 12, *on, k);
            [m[0].max((y[0] / rest).log2()), m[1].max(1e6 * y[1])]
        })
    }).collect()
}

/// The figures that ngspice gives for the same circuit: `scripts/tb303.py`.
#[test]
fn a_note_has_the_original_s_currents() {
    let plain = peaks(&KNOBS, &[false], 0.12)[0];
    assert!((44.5..46.5).contains(&plain[1]), "{plain:?}");
    let mut last = plain;
    for accent in [0.5, 0.75, 1.0] {
        let y = peaks(&Knobs { accent, ..KNOBS }, &[true], 0.12)[0];
        assert!(y[1] > last[1] && y[0] > last[0] - 0.1, "{accent}: {y:?} after {last:?}");
        last = y;
    }
    assert!((115.0..123.0).contains(&last[1]), "{last:?}");
    // turned down, only the shorter decay is left
    let off = peaks(&Knobs { accent: 0.0, ..KNOBS }, &[true], 0.12)[0];
    assert!((off[1] - plain[1]).abs() < 0.5 && (off[0] - plain[0]).abs() < 0.1, "{off:?}");
}
#[test]
fn quick_accents_climb_and_slow_ones_do_not() {
    let quick = peaks(&KNOBS, &[true; 6], 0.11);
    assert!(quick[1][0] > quick[0][0] + 0.1 && quick[2][0] > quick[1][0] + 0.02 && (quick[5][0] - quick[4][0]).abs() < 0.03, "{quick:?}");
    let slow = peaks(&KNOBS, &[true; 3], 1.5);
    assert!((slow[2][0] - slow[1][0]).abs() < 0.01, "{slow:?}");
}
#[test]
fn resonance_makes_an_accent_s_push_later() {
    let peak_at = |resonance| {
        let (mut c, k) = (Control::new(SR), Knobs { env_mod: 0.0, resonance, ..KNOBS });
        let y: Vec<f64> = (0..9600).map(|_| c.next(true, true, &k)[0]).collect();
        (0..y.len()).max_by(|i, j| y[*i].total_cmp(&y[*j])).unwrap() as f64 / SR
    };
    assert!(peak_at(0.0) < 0.012 && peak_at(1.0) > 0.02, "{} {}", peak_at(0.0), peak_at(1.0));
}
#[test]
fn decays_take_the_service_notes_times() {
    let fall = |decay, accented| {
        let (mut c, k) = (Control::new(SR), Knobs { decay, ..KNOBS });
        let mut most = 0.0f64;
        (0..300_000).find(|_| { c.next(true, accented, &k); let e = c.steps.output(2)[0]; most = most.max(e); e < 0.1 * most }).unwrap() as f64 / SR
    };
    let [short, long, accent] = [fall(0.0, false), fall(1.0, false), fall(1.0, true)];
    assert!((0.19..0.21).contains(&short) && (2.0..3.2).contains(&long) && (accent - short).abs() < 0.01, "{short} {long} {accent}");
}
#[test]
fn the_volume_opens_and_shuts_when_the_original_s_does() {
    let mut c = Control::new(SR);
    let y: Vec<f64> = (0..19200).map(|i| c.next(i < 4800, false, &KNOBS)[1] * 1e6).collect();
    let after = |from: usize, is: &dyn Fn(f64) -> bool| (from..19200).find(|i| is(y[*i])).unwrap() as f64 / SR * 1e3 - from as f64 / SR * 1e3;
    // ngspice: half open 16.5 ms after the key, half shut 8 ms after it is let go
    let (open, shut) = (after(0, &|y| y > 22.0), after(4800, &|y| y < 22.0));
    assert!((15.0..18.0).contains(&open) && (7.0..9.0).contains(&shut), "{open} {shut}");
    assert!(y[19199] < 1e-4);
}
#[test]
fn a_key_struck_at_once_after_the_last_still_starts_a_note() {
    let k = Knobs { decay: 0.0, ..KNOBS };
    let mut c = Control::new(SR);
    for _ in 0..9600 { c.next(true, false, &k); }
    let before = c.steps.output(2)[0];
    c.strike();
    for _ in 0..240 { c.next(true, false, &k); }
    assert!(c.steps.output(2)[0] > 5.0 * before.max(0.5), "{before} then {}", c.steps.output(2)[0]);
}
#[test]
fn the_calibration_point_rings_at_500_hz() {
    // the service notes: cutoff in the middle, full resonance, no envelope: 500 Hz, to within 100
    let k = Knobs { cutoff: 0.5, resonance: 1.0, env_mod: 0.0, decay: 0.0, accent: 0.0 };
    let mut c = Control::new(SR);
    let amperes = (0..4800).map(|_| c.next(false, false, &k)[0]).last().unwrap();
    let hz = amperes / Parts::STOCK.amperes(1.0);
    assert!((450.0..550.0).contains(&hz), "{hz}");
}

fn volts(o: &mut Oscillator, note: f32, square: bool, samples: usize) -> Vec<f64> {
    (0..samples).map(|_| o.next(note, square)).collect()
}
#[test]
fn the_waves_stand_where_the_original_s_do() {
    let mut o = Oscillator::new(96000.0);
    let y = volts(&mut o, 36.0, false, 19200);
    let ends = |y: &[f64]| y.iter().fold([99.0f64, 0.0f64], |m, x| [m[0].min(*x), m[1].max(*x)]);
    // what ngspice finds, and the way down's overshoot
    let [low, high] = ends(&y[9600..]);
    assert!((5.1..5.75).contains(&low) && (10.7..11.3).contains(&high), "{low} {high}");
    for (note, wide) in [(24.0, 0.611), (36.0, 0.536), (45.0, 0.502), (60.0, 0.446)] {
        let y = volts(&mut o, note, true, 48000);
        let y = &y[24000..];
        let high = y.iter().filter(|x| **x > 7.0).count() as f64 / y.len() as f64;
        assert!((high - wide).abs() < 0.015, "{note}: {high}, not {wide}");
    }
}
#[test]
fn a_slide_does_not_jump() {
    let mut o = Oscillator::new(96000.0);
    volts(&mut o, 36.0, false, 1000);
    let note = |i: usize| 36.0 + i as f32 * 0.0025;
    let y: Vec<f64> = (0..9600).map(|i| o.next(note(i), false)).collect();
    // C33 is filled as often as the pitch says, and falls evenly between: never further in a step than at the steepest
    let filled: Vec<usize> = (1..y.len()).filter(|i| y[*i] - y[i - 1] > 0.5).collect();
    let resets = 1 + filled.windows(2).filter(|w| w[1] - w[0] > 20).count();
    let cycles: f64 = (0..9600).map(|i| note_hz(note(i)) as f64 / 96000.0).sum();
    assert!((resets as f64 - cycles).abs() <= 1.0, "{resets} for {cycles}");
    for i in (1..y.len()).filter(|i| filled.iter().all(|f| i.abs_diff(*f) > 24)) {
        let fall = (y[i - 1] - y[i]) / (5.5 * note_hz(note(i)) as f64 / 96000.0);
        assert!((0.5..1.5).contains(&fall), "{fall} at {i}");
    }
}
#[test]
fn aliases_stay_low() {
    // no harmonic of these falls on a multiple of 101 Hz; 1661 Hz is an octave and a half over the original's highest
    for (square, note, most) in [(false, 92.0f32, -60.0), (true, 92.0, -54.0), (true, 74.0, -60.0)] {
        let mut o = Oscillator::new(96000.0);
        volts(&mut o, note, square, 48000);
        let y = volts(&mut o, note, square, 96000);
        // the note's own pitch, by its strongest
        let level = |hz: f64| {
            let (re, im) = y.iter().enumerate().fold((0.0, 0.0), |(re, im), (i, v)| {
                let w = *v * (1.0 - (TAU * i as f64 / y.len() as f64).cos());
                let a = TAU * hz * i as f64 / 96000.0;
                (re + w * a.cos(), im + w * a.sin())
            });
            re.hypot(im)
        };
        let f = (0..80).map(|i| note_hz(note) as f64 - 6.0 + 0.1 * i as f64).max_by(|a, b| level(*a).total_cmp(&level(*b))).unwrap();
        let worst = (1..190).map(|i| 101.0 * i as f64).filter(|hz| (hz - (hz / f).round() * f).abs() > 40.0).map(|hz| level(hz)).fold(0.0, f64::max);
        let db = 20.0 * (worst / level(f)).log10();
        assert!(db < most, "{square} {note}: {db} dB");
    }
}

/// `tb303.py`: plays what `cases.txt` in the folder OUT says, one case a line, and writes what the circuits do beside it, in volts and amperes, for ngspice to check.
/// cutoff resonance env_mod decay accent volume, accented, the gate's start and end, note, square, seconds, C62, steps a sample
#[test]
#[ignore = "writes files"]
fn cases() {
    let c62 = synth_dsp::parts::Parts::read(include_str!("../../../../circuits/bassr81/control.txt")).part("C62").number();
    let out = std::path::PathBuf::from(std::env::var("OUT").expect("OUT, a folder"));
    for (n, line) in std::fs::read_to_string(out.join("cases.txt")).unwrap().lines().enumerate() {
        let x: Vec<f64> = line.split_whitespace().map(|x| x.parse().unwrap()).collect();
        let k = Knobs { cutoff: x[0] as f32, resonance: x[1] as f32, env_mod: x[2] as f32, decay: x[3] as f32, accent: x[4] as f32 };
        let steps = x[13] as usize;
        let (sr, over) = (48000.0, steps as f64 * 48000.0);
        assert!((x[12] / c62 - 1.0).abs() < 1e-9, "tb303.py has {} for C62, and the list {c62}", x[12]);
        let mut control = Control::new(sr);
        let mut osc = Oscillator::new(over);
        let mut filter = Loaded::new(Parts::STOCK, over).unwrap();
        let mut amplifier = Amplifier::new(over);
        // the mean of the last of five cycles
        let cycle = (over / synth_dsp::note_hz(x[9] as f32) as f64) as usize;
        let mean = (0..5 * cycle).map(|_| osc.next(x[9] as f32, x[10] > 0.0)).skip(4 * cycle).sum::<f64>() / cycle as f64;
        filter.rest(mean);
        osc.rest(mean);
        osc.from_the_top();
        let mut y: Vec<f32> = vec![];
        let mut last = [None; 2];
        for i in 0..(x[11] * sr) as usize {
            let t = i as f64 / sr;
            let now = control.next(t >= x[7] && t < x[8], x[6] > 0.0, &k);
            let was = last.map(|l| l.unwrap_or(0.0));
            let was = if last[0].is_none() { now } else { was };
            for s in 1..=steps {
                let at = s as f64 / steps as f64;
                let [ladder, gain] = [0, 1].map(|c| was[c] + (now[c] - was[c]) * at);
                let wave = osc.next(x[9] as f32, x[10] > 0.0);
                let into = filter.process(wave, ladder, x[1]);
                let line = amplifier.next(into, gain, x[5] as f32);
                y.extend([wave, filter.circuit.output(1)[0], line, 1e6 * ladder, 1e6 * gain].map(|v| v as f32));
            }
            last = now.map(Some);
        }
        println!("{n}: missed {} {} {}, the slow way {} {} {}", control.steps.missed, filter.circuit.missed, amplifier.steps.missed, control.steps.strayed, filter.circuit.strayed, amplifier.steps.strayed);
        std::fs::write(out.join(format!("{n}.f32")), y.iter().flat_map(|y| y.to_le_bytes()).collect::<Vec<_>>()).unwrap();
    }
}

/// `WRITE=1` writes it anew.
#[test]
fn the_code_is_that_of_the_circuits() {
    let all = |sr: f64| [("control", Control::new(sr).steps), ("oscillator", Oscillator::new(2.0 * sr).steps), ("amplifier", Amplifier::new(2.0 * sr).steps)];
    for (name, steps) in all(48e3) {
        let code = format!("//! Made by `the_code_is_that_of_the_circuits` in `tests.rs`: change `{name}.rs` instead.\nuse synth_dsp::steps::{{Shape, Side, Written, sums::*}};\n\n{}", steps.write());
        let path = format!("{}/src/circuits/{name}_code.rs", env!("CARGO_MANIFEST_DIR"));
        if std::env::var_os("WRITE").is_some() { std::fs::write(path, code).unwrap(); continue }
        assert!(code == std::fs::read_to_string(path).unwrap().replace('\r', ""), "run this test with WRITE=1");
    }
    if std::env::var_os("WRITE").is_some() { return }
    for sr in [44.1e3, 48e3, 88.2e3, 96e3, 176.4e3, 192e3] { for (name, steps) in all(sr) { assert!(steps.is_written(), "{name}, {sr} Hz") } }
}

/// 100 kΩ and 0.22 µF.
#[test]
fn a_slide_takes_the_converter_s_resistance_and_c35() {
    let s = super::pitch::slide_s();
    assert!((s / 0.022 - 1.0).abs() < 1e-12, "{s}");
}
