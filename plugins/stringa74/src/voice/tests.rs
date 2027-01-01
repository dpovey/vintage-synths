use super::*;
use std::time::Instant;
use synth_dsp::unit::Cents;

const SR: f32 = 48000.0;

/// The viola alone, straight from the filters.
fn plain() -> Patch {
    Patch {
        contrabass: false, cello: false, viola: true, violin: false, trumpet: false, horn: false, bass: 1.0, crescendo: 0.0, sustain: 0.0,
        volume: 1.0, modulation: false, output: false, tune: Cents(0.0),
    }
}
fn all() -> Patch {
    Patch { contrabass: true, cello: true, violin: true, trumpet: true, horn: true, modulation: true, ..plain() }
}
fn render(s: &mut Strings, p: &Patch, secs: f32) -> [Vec<f32>; 2] {
    let n = (s.sr * secs) as usize;
    let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
    l.chunks_mut(BLOCK).zip(r.chunks_mut(BLOCK)).for_each(|(l, r)| s.render(p, l, r));
    [l, r]
}
fn play(p: &Patch, keys: &[u8], secs: f32) -> Vec<f32> { play_at(SR, p, keys, secs) }
fn play_at(sr: f32, p: &Patch, keys: &[u8], secs: f32) -> Vec<f32> {
    let mut s = Strings::new(sr);
    for k in keys { s.note_on(*k, 1.0, p) }
    render(&mut s, p, secs)[0].clone()
}
/// Level of one frequency by a Hann-windowed single-bin transform. 1.0 for a full-scale sine.
fn level(x: &[f32], hz: f64) -> f64 { level_at(SR, x, hz) }
fn level_at(sr: f32, x: &[f32], hz: f64) -> f64 {
    let n = x.len() as f64;
    let (mut re, mut im) = (0.0, 0.0);
    for (i, &v) in x.iter().enumerate() {
        let w = 1.0 - (std::f64::consts::TAU * i as f64 / n).cos();
        let (s, c) = (std::f64::consts::TAU * hz * i as f64 / sr as f64).sin_cos();
        re += v as f64 * w * c;
        im -= v as f64 * w * s;
    }
    2.0 * (re * re + im * im).sqrt() / n
}
fn hz(note: u8) -> f64 {
    440.0 * 2f64.powf((note as f64 - 69.0) / 12.0)
}
fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
}
fn db(ratio: f64) -> f64 {
    20.0 * ratio.log10()
}
fn brass(horn: bool) -> Patch {
    Patch { viola: false, trumpet: true, horn, ..plain() }
}

#[test]
fn every_key_sounds_at_once_and_in_tune() {
    let keys: Vec<u8> = (LOWEST..LOWEST + 49).collect();
    let x = play(&plain(), &keys, 4.5);
    let x = &x[24000..];
    for k in LOWEST..LOWEST + 49 {
        // alone, and in the crowd
        let alone = level(&play(&plain(), &[k], 1.5)[24000..], hz(k));
        let here = level(x, hz(k));
        assert!(alone > 1e-4 && here > 0.25 * alone, "key {k}: {alone} alone, {here} among all");
    }
    // the bass has the lowest key, not one more voice for each
    let bass = Patch { viola: false, cello: true, ..plain() };
    let two = play(&bass, &[43, 40], 2.0);
    assert!(level(&two[48000..], hz(40)) > 50.0 * level(&two[48000..], hz(43)));
    assert!(rms(&play(&bass, &[BASS_END], 1.0)) == 0.0, "no bass above its keys");
}

/// What the drawing does to a tab's volts on the way to the plain output, in decibels: the amplifier with its transistor open, and the filter after it.
fn drawn(hz: f64, brass: bool) -> f64 {
    // complex numbers as pairs
    let over = |(a, b): (f64, f64), (c, d): (f64, f64)| ((a * c + b * d) / (c * c + d * d), (b * c - a * d) / (c * c + d * d));
    let (w, open) = (std::f64::consts::TAU * hz, 1.0 / 230.0 + 1.0 / 220e3);
    let path = over((0.0, w * 1e-6 * open), (open, w * 1e-6));
    let gain = (1.0 + 68e3 * (1.0 / 31e3 + path.0), 68e3 * path.1);
    let behind = (1.0 - hz / 3e6 * gain.1, hz / 3e6 * gain.0);
    let (x, q) = (hz / 12_600.0, 1.3);
    let out = over(over(if brass { (68.0 / 22.0, 0.0) } else { gain }, behind), (1.0 - x * x, x / q));
    db(out.0.hypot(out.1))
}

/// A key with one tab: the first harmonic in millivolts where the tabs meet (the brass's behind its preamplifier), and the first eight against it in
/// decibels. From the drawing, solved by the code of the article on the original: `learn/stringa74`.
type Tab = (u8, &'static str, f64, [f64; 8]);
const TABS: &[Tab] = &[
    (36, "viola", 2.3782, [0.0, -2.21, -5.06, -7.55, -9.79, -11.88, -13.77, -15.61]),
    (48, "viola", 2.3841, [0.0, -3.38, -6.52, -9.37, -11.78, -14.19, -16.23, -18.38]),
    (65, "viola", 2.0211, [0.0, -3.92, -7.23, -10.30, -12.79, -15.35, -17.42, -19.68]),
    (84, "viola", 1.4576, [0.0, -4.17, -7.94, -11.23, -14.05, -16.74, -19.17, -21.54]),
    (36, "violin", 2.4295, [0.0, -2.00, -5.40, -8.89, -12.00, -15.06, -17.68, -20.31]),
    (48, "violin", 2.4466, [0.0, -4.17, -8.82, -12.91, -16.42, -19.59, -22.31, -24.88]),
    (65, "violin", 2.0067, [0.0, -4.68, -9.14, -13.05, -16.38, -19.48, -22.17, -24.73]),
    (84, "violin", 1.4044, [0.0, -5.34, -9.89, -13.56, -16.67, -19.45, -21.95, -24.29]),
    (36, "trumpet", 64.6191, [0.0, -0.49, -2.62, -4.54, -6.23, -7.77, -9.13, -10.45]),
    (48, "trumpet", 78.9179, [0.0, -2.10, -4.13, -5.94, -7.40, -8.98, -10.31, -11.83]),
    (65, "trumpet", 83.1581, [0.0, -1.20, -2.62, -4.33, -5.69, -7.18, -8.09, -9.02]),
    (84, "trumpet", 101.6972, [0.0, -0.62, -0.29, 3.57, -5.80, -15.39, -22.27, -27.94]),
    (36, "horn", 64.9752, [0.0, -0.35, -2.32, -4.07, -5.57, -6.90, -8.04, -9.11]),
    (48, "horn", 80.6862, [0.0, -1.77, -3.42, -4.74, -5.58, -6.35, -6.60, -6.68]),
    (65, "horn", 90.7794, [0.0, 0.27, 1.97, 5.41, -2.36, -10.91, -16.93, -22.17]),
    (84, "horn", 188.1700, [0.0, -8.85, -22.00, -30.61, -36.80, -43.06, -46.62, -51.68]),
    (36, "cello", 2.7325, [0.0, 2.89, 3.03, 0.04, -3.83, -7.31, -10.29, -12.87]),
    (48, "cello", 6.9725, [0.0, -2.85, -10.19, -15.75, -20.03, -23.54, -26.55, -29.19]),
    (55, "cello", 9.2812, [0.0, -10.31, -18.11, -23.64, -27.98, -31.66, -34.84, -37.73]),
    (36, "contrabass", 1.0177, [0.0, 3.83, 5.98, 7.42, 7.58, 6.78, 5.83, 4.45]),
    (48, "contrabass", 3.1554, [0.0, 2.46, 2.87, 0.23, -3.95, -8.01, -10.88, -13.07]),
    (55, "contrabass", 5.3535, [0.0, 0.71, -4.00, -9.03, -13.70, -17.98, -21.00, -23.16]),
];
/// Every harmonic of every tab, in volts, not only beside its first. The tones' capacitors and what the bass's simpler filter leaves out are
/// what is allowed for.
fn tabs_are_the_drawings(sr: f32) {
    let none = Patch { viola: false, ..plain() };
    let mut wrong = String::new();
    for &(key, tab, first, want) in TABS {
        let (p, octave, brass, most) = match tab {
            "viola" => (plain(), 1.0, false, 0.8),
            "violin" => (Patch { violin: true, ..none }, 2.0, false, 0.8),
            "trumpet" => (brass(false), 1.0, true, 0.8),
            "horn" => (brass(true), 1.0, true, 1.0),
            "cello" => (Patch { cello: true, ..none }, 1.0, false, 1.7),
            _ => (Patch { contrabass: true, ..none }, 0.5, false, 1.7),
        };
        // the bass takes its time
        let x = play_at(sr, &p, &[key], if most > 1.5 { 2.5 } else { 1.0 });
        let x = &x[x.len() / 2..];
        for (h, want) in (1..).zip(want) {
            let hz = hz(key) * octave * h as f64;
            let is = db(level_at(sr, x, hz) / (OUTPUT * PLAIN) as f64) - drawn(hz, brass);
            let want = db(first * 1e-3) + want;
            if (is - want).abs() > most + if hz > 15e3 { 0.4 } else { 0.0 } { wrong += &format!("{sr} {tab} {key} harmonic {h}: {is:.2}, not {want:.2}\n") }
        }
    }
    assert!(wrong.is_empty(), "\n{wrong}");
}
#[test]
fn tabs_are_the_drawings_at_44() { tabs_are_the_drawings(44_100.0) }
#[test]
fn tabs_are_the_drawings_at_48() { tabs_are_the_drawings(48_000.0) }
#[test]
fn tabs_are_the_drawings_at_96() { tabs_are_the_drawings(96_000.0) }
#[test]
fn tabs_are_the_drawings_at_192() { tabs_are_the_drawings(192_000.0) }

#[test]
fn registers_balance() {
    let of = |p: Patch| db(rms(&play(&Patch { modulation: true, ..p }, &[48, 55, 64], 4.0)[24000..]) as f64);
    let viola = of(plain());
    let none = Patch { viola: false, ..plain() };
    for (name, p) in [("violin", Patch { violin: true, ..none }), ("trumpet", brass(false)), ("horn", brass(true)),
        ("cello", Patch { cello: true, ..none }), ("contrabass", Patch { contrabass: true, ..none })] {
        let d = of(p) - viola;
        println!("{name} {d:.1} dB beside the viola");
        assert!(d.abs() < 12.0, "{name}: {d}");
    }
    let x = play(&all(), &[41, 48, 53, 60, 65, 69, 72, 77], 4.0);
    println!("viola triad {viola:.1} dB, everything {:.1} dB, peak {:.2}", db(rms(&x) as f64), x.iter().fold(0.0f32, |m, v| m.max(v.abs())));
}

#[test]
fn a_new_key_cuts_the_tails_but_not_what_is_held() {
    let p = Patch { sustain: 1.0, ..plain() };
    let mut s = Strings::new(SR);
    s.note_on(60, 1.0, &p);
    s.note_on(65, 1.0, &p);
    render(&mut s, &p, 0.5);
    s.note_off(65, &p);
    let before = &render(&mut s, &p, 0.3)[0][4800..];
    let (tail, kept) = (level(before, hz(65)), level(before, hz(60)));
    s.note_on(72, 1.0, &p);
    render(&mut s, &p, 0.1);
    let after = &render(&mut s, &p, 0.2)[0];
    // the recording's fall by 10 to 12 dB, besides what the tail loses anyway
    let cut = db(level(after, hz(65)) / tail);
    assert!((-19.0..-9.0).contains(&cut), "{cut}");
    assert!(db(level(after, hz(60)) / kept).abs() < 0.5);
}

#[test]
fn crescendo_fades_the_strings_in_but_not_the_brass_or_a_second_key() {
    let start = |p: &Patch| {
        let x = play(p, &[60], 3.0);
        db((rms(&x[2400..4800]) / rms(&x[96000..])) as f64)
    };
    assert!(start(&plain()) > -1.0);
    let half = start(&Patch { crescendo: 0.5, ..plain() });
    assert!((-6.5..-3.0).contains(&half), "{half}");
    assert!(start(&Patch { crescendo: 1.0, ..plain() }) < -12.0);
    assert!(start(&Patch { crescendo: 1.0, ..brass(false) }) > -1.0);
    let p = Patch { crescendo: 1.0, ..plain() };
    let mut s = Strings::new(SR);
    s.note_on(60, 1.0, &p);
    render(&mut s, &p, 3.0);
    let before = rms(&render(&mut s, &p, 0.2)[0]);
    s.note_on(67, 1.0, &p);
    assert!(rms(&render(&mut s, &p, 0.2)[0]) > 0.95 * before);
}

/// Milliseconds until the first and the eighth harmonic of a C are 6 dB below what they become, in the article on the original.
#[test]
fn a_swell_brings_the_low_tones_in_first() {
    let p = Patch { crescendo: 1.0, ..plain() };
    let x = play(&p, &[48], 4.0);
    let size = (3.0 * SR as f64 / hz(48)) as usize;
    for (h, want) in [(1.0, 131.0), (8.0, 424.0)] {
        let end = level(&x[x.len() - 4 * size..], h * hz(48));
        let from = (0.005 * SR) as usize;
        let i = (0..).position(|i| level(&x[from + i * size / 2..][..size], h * hz(48)) > 0.5 * end).unwrap();
        let is = 1e3 * (from + i * size / 2 + size / 2) as f32 / SR;
        assert!((is / want - 1.0).abs() < 0.12, "harmonic {h}: {is} ms, not {want}");
    }
}
/// Seconds until a middle C is a hundredth as loud, in the same article, at three places of SUSTAIN LENGTH.
#[test]
fn a_note_dies_away_as_in_the_drawing() {
    for (sustain, want) in [(0.0, 0.103), (0.5, 0.236), (1.0, 2.154)] {
        let p = Patch { sustain, ..plain() };
        let mut s = Strings::new(SR);
        s.note_on(60, 1.0, &p);
        let size = (4.0 * SR as f64 / hz(60)) as usize;
        let on = rms(&render(&mut s, &p, 1.0)[0][48_000 - size..]);
        s.note_off(60, &p);
        let x = &render(&mut s, &p, 6.0)[0];
        let is = (0..).position(|i| rms(&x[i * size / 4..][..size]) < 0.01 * on).unwrap() as f32 * (size / 4) as f32 / SR;
        assert!((is / want - 1.0).abs() < 0.2, "SUSTAIN LENGTH at {sustain}: {is} s, not {want}");
        assert!((tail_s(sustain) / want - 1.0).abs() < 0.25, "{} shown", tail_s(sustain));
    }
}

#[test]
fn nothing_clicks_when_a_control_moves() {
    // the largest step between samples, against that of the steady sound
    let step = |x: &[f32]| x.windows(2).fold(0.0f32, |m, w| m.max((w[1] - w[0]).abs()));
    let p = Patch { modulation: true, violin: true, cello: true, bass: 0.7, sustain: 0.5, ..plain() };
    for (name, q) in [("viola", Patch { viola: false, ..p }), ("violin", Patch { violin: false, ..p }), ("trumpet", Patch { trumpet: true, ..p }), ("horn", Patch { horn: true, ..p }),
        ("cello", Patch { cello: false, ..p }), ("contrabass", Patch { contrabass: true, ..p }), ("bass volume", Patch { bass: 0.0, ..p }), ("modulation", Patch { modulation: false, ..p }),
        ("volume", Patch { volume: 0.3, ..p }), ("output", Patch { output: true, ..p }), ("crescendo", Patch { crescendo: 1.0, ..p }), ("sustain", Patch { sustain: 1.0, ..p }), ("tuning", Patch { tune: Cents(100.0), ..p })] {
        let mut s = Strings::new(SR);
        s.note_on(52, 1.0, &p);
        let steady = step(&render(&mut s, &p, 1.0)[0][24000..]).max(step(&play(&q, &[52], 1.0)[24000..]));
        let moved = step(&render(&mut s, &q, 0.1)[0]);
        assert!(moved < 1.5 * steady, "{name}: {moved} against {steady}");
    }
}

/// A step in the steady voltage would show in the mean over 20 ms, which no single step between samples would.
#[test]
fn a_tab_switched_on_does_not_thump() {
    let slow = |x: &[f32]| x.windows(960).step_by(48).fold(0.0f32, |m, w| m.max((w.iter().sum::<f32>() / 960.0).abs()));
    let click = |x: &[f32]| x.windows(2).fold(0.0f32, |m, w| m.max((w[1] - w[0]).abs()));
    let (none, keys) = (Patch { viola: false, ..plain() }, [40, 45, 52, 57, 60, 64, 69, 76]);
    let violin = Patch { violin: true, ..none };
    for (name, from, to) in [("nothing to viola", none, plain()), ("nothing to violin", none, violin), ("violin to trumpet", violin, brass(false)), ("violin to horn", violin, brass(true)), ("viola to violin", plain(), violin)] {
        let mut s = Strings::new(SR);
        for k in keys { s.note_on(k, 1.0, &from) }
        render(&mut s, &from, 1.0);
        let new = render(&mut s, &to, 0.5)[0].clone();
        let steady = &render(&mut s, &to, 1.0)[0][24_000..];
        assert!(slow(&new) < 1.5 * slow(steady).max(slow(&play(&from, &keys, 1.0)[24_000..])) + 1e-4, "{name}: {} and then {}", slow(&new), slow(steady));
        assert!(click(&new) < 1.3 * click(steady).max(click(&play(&from, &keys, 1.0)[24_000..])), "{name} clicks");
    }
}

/// A host may ask for very few samples at a time.
#[test]
fn notes_end_in_the_shortest_blocks_too() {
    for (sr, size) in [(48_000.0, 1), (192_000.0, 1), (192_000.0, 4)] {
        for sustain in [0.0, 1.0] {
            let p = Patch { sustain, cello: true, ..plain() };
            let mut s = Strings::new(sr);
            let run = |s: &mut Strings, secs: f32| {
                let (mut l, mut r) = ([0.0; 4], [0.0; 4]);
                (0..(secs * sr) as usize / size).fold(0.0f32, |_, _| { s.render(&p, &mut l[..size], &mut r[..size]); l[0].abs() })
            };
            s.note_on(40, 1.0, &p);
            run(&mut s, 0.2);
            s.note_off(40, &p);
            run(&mut s, 3.0);
            assert!(s.silent(), "{sr}, {size} samples, SUSTAIN LENGTH at {sustain}");
        }
    }
}

/// The bass's envelope: 63 % of the way in 0.166 s, and back in 0.417, by the article on the original. A note after a rest begins as the first did.
#[test]
fn the_bass_comes_and_goes_as_in_the_drawing() {
    let p = Patch { cello: true, sustain: 1.0, ..Patch { viola: false, ..plain() } };
    for sr in [44_100.0, 192_000.0] {
        let mut s = Strings::new(sr);
        let size = (4.0 * sr as f64 / hz(48)) as usize;
        let mut note = |on: f32| {
            s.note_on(48, 1.0, &p);
            let x = render(&mut s, &p, on)[0].clone();
            s.note_off(48, &p);
            (x, render(&mut s, &p, 3.0)[0].clone())
        };
        let (first, end) = note(2.0);
        let full = rms(&first[first.len() - size..]);
        // the gate opens from 0.17 below nothing to 1, and goes back there
        for (x, want, what) in [(&first, 0.166, 1.17 * (1.0 - (-1.0f32).exp()) - 0.17), (&end, 0.417, 1.17 * (-1.0f32).exp() - 0.17)] {
            let i = (0..).position(|i| { let l = rms(&x[i * size / 8..][..size]) / full; if what > 0.5 { l > what } else { l < what } }).unwrap();
            let is = (i * size / 8 + size / 2) as f32 / sr;
            assert!((is / want - 1.0).abs() < 0.12, "{sr}: {is} s, not {want}");
        }
        let (second, _) = note(0.5);
        let start = |x: &[f32]| rms(&x[(0.02 * sr) as usize..(0.05 * sr) as usize]);
        assert!((start(&second) / start(&first) - 1.0).abs() < 0.35, "{sr}: {} after a rest, {} at first", start(&second), start(&first));
    }
}

#[test]
fn aliases_stay_far_below_the_note() {
    let none = Patch { viola: false, sustain: 1.0, ..plain() };
    let violin = Patch { violin: true, ..none };
    // every tab, with the controls at either end
    for (name, key, octave, p) in [("violin", 84u8, 2.0, violin), ("violin", 76, 2.0, violin), ("violin", 90, 2.0, violin), ("violin, tuned up", 84, 2.0, Patch { tune: Cents(100.0), ..violin }),
        ("violin, tuned down", 84, 2.0, Patch { tune: Cents(-100.0), crescendo: 1.0, output: true, ..violin }), ("viola", 84, 1.0, Patch { viola: true, output: true, ..none }),
        ("trumpet", 84, 1.0, Patch { trumpet: true, ..none }), ("trumpet, tuned up", 77, 1.0, Patch { trumpet: true, output: true, tune: Cents(100.0), ..none }), ("horn", 84, 1.0, Patch { horn: true, ..none }),
        ("cello", 55, 1.0, Patch { cello: true, ..none }), ("contrabass", 55, 0.5, Patch { contrabass: true, output: true, ..none })] {
        let x = &play(&p, &[key], 4.0)[144_000..];
        let f0 = hz(key) * octave * 2f64.powf(p.tune.0 as f64 / 1200.0);
        let top = level(x, f0);
        // everything up to 16 kHz that is not a harmonic
        let (mut worst, mut f) = (0.0f64, 60.0);
        while f < 16_000.0 {
            let off = (f / f0 - (f / f0).round()).abs() * f0;
            if off > 12.0 { worst = worst.max(level(x, f)) }
            f += 7.0;
        }
        let d = db(worst / top);
        println!("{name} {key}: worst alias {d:.0} dB");
        assert!(d < -60.0, "{name} {key}: {d}");
    }
}

#[test]
fn it_bends_and_tunes_all_keys_together() {
    let p = Patch { tune: Cents(50.0), ..plain() };
    let x = play(&p, &[69], 1.5);
    assert!(level(&x[24000..], 452.893) > 20.0 * level(&x[24000..], 440.0));
    let mut s = Strings::new(SR);
    s.bend(1.0);
    s.note_on(69, 1.0, &plain());
    let x = render(&mut s, &plain(), 1.5)[0].clone();
    assert!(level(&x[24000..], 493.883) > 20.0 * level(&x[24000..], 440.0));
}

#[test]
fn it_comes_to_rest_and_the_pedal_holds() {
    let p = all();
    let mut s = Strings::new(SR);
    assert!(s.silent());
    s.pedal(true, &p);
    s.note_on(45, 1.0, &p);
    render(&mut s, &p, 0.5);
    s.note_off(45, &p);
    assert_eq!(s.sounding(), 1 << 45);
    assert!(rms(&render(&mut s, &p, 1.0)[0]) > 0.01);
    s.pedal(false, &p);
    assert_eq!(s.sounding(), 0);
    render(&mut s, &p, 1.5);
    assert!(s.silent());
    assert_eq!(rms(&render(&mut s, &p, 0.1)[0]), 0.0);
    // panic ends even the longest tail
    let p = Patch { sustain: 1.0, ..all() };
    s.note_on(45, 1.0, &p);
    render(&mut s, &p, 0.5);
    s.all_off();
    render(&mut s, &p, 0.6);
    assert!(s.silent());
}

#[test]
fn the_brass_fades_out_before_it_rests() {
    for p in [brass(false), brass(true)] {
        let mut s = Strings::new(SR);
        for k in 0..10 { s.note_on(40 + 3 * k, 1.0, &p) }
        let most = render(&mut s, &p, 1.0)[0].iter().fold(0.0f32, |m, x| m.max(x.abs()));
        for k in 0..10 { s.note_off(40 + 3 * k, &p) }
        let tail = &render(&mut s, &p, 1.5)[0];
        let end = tail.iter().rposition(|x| *x != 0.0).unwrap();
        assert!(s.silent() && tail[end].abs() < 1e-5 * most, "ends on {} after {most}", tail[end]);
        // and starts again as new
        let mut new = Strings::new(SR);
        s.note_on(60, 1.0, &p);
        new.note_on(60, 1.0, &p);
        let [a, b] = [&mut s, &mut new].map(|s| rms(&render(s, &p, 0.5)[0]));
        assert!((a / b - 1.0).abs() < 0.02, "{a}, new {b}");
    }
}

#[test]
fn after_a_panic_a_new_key_does_not_bring_the_old_ones_back() {
    let p = Patch { cello: true, sustain: 1.0, ..plain() };
    let mut s = Strings::new(SR);
    s.note_on(60, 1.0, &p);
    s.note_on(40, 1.0, &p);
    render(&mut s, &p, 1.0);
    s.all_off();
    render(&mut s, &p, 0.01);
    s.note_on(65, 1.0, &p);
    render(&mut s, &p, 0.5);
    let x = &render(&mut s, &p, 0.5)[0];
    let (old, new) = (level(x, hz(60)), level(x, hz(65)));
    assert!(db(old / new) < -60.0, "{:.1} dB", db(old / new));
}

#[test]
fn the_contrabass_is_an_octave_below_or_silent() {
    let contrabass = Patch { contrabass: true, viola: false, ..plain() };
    assert_eq!(rms(&play(&contrabass, &[7], 0.5)), 0.0);
    assert!(rms(&play(&contrabass, &[12], 0.5)) > 0.0);
}

#[test]
fn extremes_stay_finite() {
    let mut s = Strings::new(192000.0);
    let p = Patch { sustain: 1.0, crescendo: 1.0, ..all() };
    for k in 0..128 { s.note_on(k, 1.0, &p) }
    s.bend(1.0);
    s.wheel(1.0);
    let x = render(&mut s, &p, 0.3);
    assert!(x.iter().flatten().all(|v| v.is_finite() && v.abs() < 20.0));
    let mut s = Strings::new(44100.0);
    s.note_on(127, 1.0, &p);
    s.bend(-1.0);
    assert!(render(&mut s, &p, 0.3).iter().flatten().all(|v| v.is_finite()));
}

/// Prints what share of one core the sound takes: `cargo test --release -p stringa74 -- --ignored --nocapture cost`.
#[test]
#[ignore]
fn cost() {
    for (name, keys, p) in [("one key, viola", 1, Patch { modulation: true, ..plain() }), ("8 keys, everything on", 8, all()), ("all 49 keys, everything on", 49, all()),
        ("all 128 notes, everything on", 128, all()), ("49 tails, everything on", 49, Patch { sustain: 1.0, ..all() })] {
        let mut s = Strings::new(SR);
        let first = if keys == 128 { 0 } else { LOWEST };
        for k in 0..keys { s.note_on(first + k, 1.0, &p) }
        render(&mut s, &p, 0.5);
        if name.contains("tails") { for k in 0..keys { s.note_off(first + k, &p) } }
        let from = Instant::now();
        render(&mut s, &p, 2.0);
        println!("{name}: {:.2} % of a core", 50.0 * from.elapsed().as_secs_f32());
    }
}
