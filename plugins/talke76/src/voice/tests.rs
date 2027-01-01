use super::*;
use synth_dsp::door::MOST;
use synth_dsp::vocoder::bands::{Bank, Shelf};
use synth_dsp::vocoder::{BANDS as EARS, Use};

const SR: f32 = 48000.0;
/// 13 s of a public-domain reading; where it is from is in notes/vocoder.md.
const VOICE: &[u8] = include_bytes!("../../../../demo/talke77-voice.wav");

fn voice() -> Vec<f32> {
    VOICE[44..].chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0).collect()
}
const SILENT: OscPatch = OscPatch { pitch: Hz(261.625_58), follow: 0.0, wheel: false, keys: true, square: false, gate: Gate::Off, level: 0.7 };
fn plain() -> Patch {
    Patch {
        speech: 0.7, squelch: true, equalised: false, loose: false, quality: Hz(150.0), zero: Hz(261.625_58), slew: 1.0, run: true, slew_wheel: 0.0,
        osc: [OscPatch { gate: Gate::On, ..SILENT }, SILENT], outside: [(0.7, Gate::On), (0.0, Gate::On)],
        noise: 0.7, noise_gate: Gate::Unvoiced, colour: Hz(1400.0), mix: [0.0, 0.0, 0.7], volume: 0.7,
        shift: ShiftPatch { on: false, by: Hz(0.0), follow: 0.0, wheel: false, pan: 1.0, up: 1.0, down: 1.0, squelch: 0.0, at: 2 },
        spread: 1.0, glide: Secs(0.0), levels: [0.7; BANDS], pins: std::array::from_fn(|b| 1 << b),
    }
}
fn hiss() -> Patch { Patch { osc: [SILENT; 2], noise_gate: Gate::On, ..plain() } }
/// Only what comes in at the side speaks.
fn outside() -> Patch { Patch { osc: [SILENT; 2], noise_gate: Gate::Off, ..plain() } }
/// The oscillator straight to the output.
fn bare() -> Patch { Patch { noise_gate: Gate::Off, mix: [0.0, 0.7, 0.0], ..plain() } }
fn feed(v: &mut Vocoder, p: &Patch, main: &[f32], side: &[f32], block: usize) -> Vec<f32> {
    let mut out = Vec::with_capacity(main.len());
    for (i, m) in main.chunks(block).enumerate() {
        let at = i * block;
        let (mut l, mut r) = (vec![0.0; m.len()], vec![0.0; m.len()]);
        v.hear(m, side.get(at..at + m.len()).unwrap_or(&[]));
        v.render(p, &mut l, &mut r);
        assert_eq!(l, r);
        out.extend(l);
    }
    out
}
fn speak(p: &Patch, keys: &[u8], main: &[f32]) -> Vec<f32> {
    let mut v = Vocoder::new(SR);
    for k in keys { v.note_on(*k, 1.0, p) }
    feed(&mut v, p, main, &[], BLOCK)
}
fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
}
fn peak(x: &[f32]) -> f32 {
    x.iter().fold(0.0, |m, v| m.max(v.abs()))
}
fn db(x: f32) -> f32 {
    20.0 * x.log10()
}
const CHORD: [u8; 4] = [48, 55, 60, 64];

const SECOND: usize = SR as usize;
/// Each band's envelope, 100 times a second, in dB with a floor 45 dB below that band's peak.
fn envelopes(x: &[f32]) -> Vec<Vec<f32>> {
    let mut lift = Shelf::new(0.97, 264.0, 2680.0, SR);
    let mut bank = Bank::new(Use::Listen, SR);
    let mut held = [0.0; EARS];
    let mut out = vec![Vec::new(); EARS];
    for (i, x) in x.iter().enumerate() {
        for (h, y) in held.iter_mut().zip(bank.split(lift.next(*x))) { *h += (y.abs() - *h) / (0.012 * SR) }
        if i % 480 == 0 { for (o, h) in out.iter_mut().zip(held) { o.push(h) } }
    }
    for o in &mut out {
        let top = peak(o);
        for v in o.iter_mut() { *v = db((*v / top).max(0.0056)) }
    }
    out
}
fn correlation(a: &[f32], b: &[f32]) -> f32 {
    let mean = |x: &[f32]| x.iter().sum::<f32>() / x.len() as f32;
    let (ma, mb) = (mean(a), mean(b));
    let (mut ab, mut aa, mut bb) = (0.0, 0.0, 0.0);
    for (a, b) in a.iter().zip(b) {
        ab += (a - ma) * (b - mb);
        aa += (a - ma) * (a - ma);
        bb += (b - mb) * (b - mb);
    }
    ab / (aa * bb).sqrt().max(1e-9)
}
/// The best over a lag of up to 40 ms, for each band.
fn likeness(voice: &[f32], out: &[f32]) -> Vec<f32> {
    let (a, b) = (envelopes(voice), envelopes(out));
    a.iter().zip(&b).map(|(a, b)| (0..5).map(|lag| correlation(&a[..a.len() - lag], &b[lag..])).fold(-1.0, f32::max)).collect()
}


#[test]
fn speech_keeps_the_movement_of_its_bands() {
    let x = voice();
    let print = |name: &str, r: &[f32]| {
        let mean = r.iter().sum::<f32>() / r.len() as f32;
        println!("{name}: mean {mean:.3}  {}", r.iter().map(|r| format!("{r:.2}")).collect::<Vec<_>>().join(" "));
        mean
    };
    let square = |p: Patch| { let mut p = p; p.osc[0].square = true; p };
    for (name, p, keys, least) in [
        // a single low note leaves some of the narrow bands without a harmonic
        ("chord, ramp", plain(), &CHORD[..], 0.9), ("chord, square", square(plain()), &CHORD[..], 0.9), ("one low note", plain(), &[45][..], 0.75), ("noise", hiss(), &[], 0.9),
        ("chord, loose bands", Patch { loose: true, ..plain() }, &CHORD[..], 0.88),
    ] {
        let out = speak(&p, keys, &x);
        println!("  {:.1} dB in, {:.1} dB out, peak {:.2}", db(rms(&x)), db(rms(&out)), peak(&out));
        assert!(print(name, &likeness(&x, &out)) > least, "{name}");
        assert!((db(rms(&out)) - db(rms(&x))).abs() < 7.0, "{name}: level");
        assert!(peak(&out) < 1.0, "{name}: {}", peak(&out));
    }
    // what the measure says of a carrier that doesn't speak, and of the wrong words
    assert!(print("carrier alone", &likeness(&x, &speak(&Patch { noise_gate: Gate::Unvoiced, ..bare() }, &CHORD, &x))) < 0.3);
    let mut other = x.clone();
    other.rotate_left(4 * SR as usize);
    assert!(print("other words", &likeness(&other, &speak(&plain(), &CHORD, &x))) < 0.4);
}

#[test]
fn the_output_is_as_bright_as_speech() {
    let x = voice();
    let spectrum = |x: &[f32]| {
        let mut bank = Bank::new(Use::Listen, SR);
        let mut sum = [0.0f32; EARS];
        for x in x { for (s, y) in sum.iter_mut().zip(bank.split(*x)) { *s += y * y } }
        sum.map(|s| 10.0 * s.log10())
    };
    let a = spectrum(&x);
    for (name, p, keys) in [("ramp", plain(), &CHORD[..]), ("noise", hiss(), &[])] {
        let out = speak(&p, keys, &x);
        let d: Vec<f32> = spectrum(&out).iter().zip(&a).map(|(b, a)| b - a).collect();
        let mean = d.iter().sum::<f32>() / d.len() as f32;
        println!("{name}: {:.1} dB, {:.1} dB peak: {}", db(rms(&out)), db(peak(&out)), d.iter().map(|d| format!("{:.0}", d - mean)).collect::<Vec<_>>().join(" "));
        assert!(d[1..15].iter().all(|d| (d - mean).abs() < 8.0), "{name}");
    }
    // as loud whatever its colour
    for hz in [100.0, 1400.0, 16000.0] {
        let out = speak(&Patch { colour: Hz(hz), mix: [0.0, 0.7, 0.0], ..hiss() }, &[], &vec![0.0; SECOND]);
        println!("noise at {hz} Hz: {:.1} dB, peak {:.1}", db(rms(&out)), db(peak(&out)));
        assert!((-24.0..-12.0).contains(&db(rms(&out))) && peak(&out) < 1.0);
    }
}

/// The pitch, from the times of the first and last rising zero crossing.
fn pitch(x: &[f32]) -> f32 {
    let up: Vec<f32> = (1..x.len()).filter(|i| x[i - 1] < 0.0 && x[*i] >= 0.0).map(|i| i as f32 - x[i] / (x[i] - x[i - 1])).collect();
    SR * (up.len() - 1) as f32 / (up[up.len() - 1] - up[0])
}
/// The largest step between two samples.
fn step(x: &[f32]) -> f32 {
    x.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max)
}

fn near(got: f32, want: f32) { assert!((got / want).log2().abs() * 1200.0 < 4.0, "{got} Hz, not {want}") }
fn osc(p: Patch, change: impl Fn(&mut OscPatch)) -> Patch { let mut p = p; change(&mut p.osc[0]); p }
fn sine(hz: f32, level: f32, secs: usize) -> Vec<f32> { (0..secs * SECOND).map(|i| level * (std::f64::consts::TAU * (hz as f64 * i as f64 / SR as f64).fract()).sin() as f32).collect() }
/// How loud `x` is at this frequency, as a sine's peak.
fn tone(x: &[f32], hz: f32) -> f32 {
    let (mut re, mut im) = (0.0f64, 0.0f64);
    let n = x.len() as f64;
    for (i, x) in x.iter().enumerate() {
        let w = 1.0 - (std::f64::consts::TAU * i as f64 / n).cos();
        let a = std::f64::consts::TAU * (hz as f64 * i as f64 / SR as f64).fract();
        re += *x as f64 * w * a.cos();
        im += *x as f64 * w * a.sin();
    }
    (2.0 * re.hypot(im) / n) as f32
}

#[test]
fn keys_and_drone_are_in_tune() {
    let quiet = vec![0.0; SECOND];
    for (key, hz) in [(33, 55.0), (57, 220.0), (81, 880.0)] { near(pitch(&speak(&bare(), &[key], &quiet)[4800..]), hz) }
    // the dial is the pitch of middle C, and of the drone, which keys leave alone
    near(pitch(&speak(&osc(bare(), |o| (o.keys, o.pitch) = (false, Hz(100.0))), &[72], &quiet)[4800..]), 100.0);
    // half the spread, half the distance
    near(pitch(&speak(&Patch { spread: 0.5, ..bare() }, &[84], &quiet)[4800..]), 2.0 * 261.6256);
    let mut v = Vocoder::new(SR);
    v.note_on(57, 1.0, &bare());
    v.bend(1.0);
    near(pitch(&feed(&mut v, &bare(), &quiet, &[], BLOCK)[4800..]), 220.0 * (2.0f32 / 12.0).exp2());
    // the wheel, if it is let in
    v.bend(0.0);
    v.wheel(0.5);
    near(pitch(&feed(&mut v, &bare(), &quiet, &[], BLOCK)[4800..]), 220.0);
    near(pitch(&feed(&mut v, &osc(bare(), |o| o.wheel = true), &quiet, &[], BLOCK)[4800..]), 440.0);
}

#[test]
fn an_oscillator_follows_the_voice() {
    // a vowel at 196 Hz; calibrated and with the zero at its own pitch, the oscillator sings the same note
    let hum: Vec<f32> = (0..2 * SECOND).map(|i| (1..20).map(|n| 0.05 * (std::f32::consts::TAU * (196.0 * n as f32 * i as f32 / SR).fract()).sin() / (n as f32).sqrt()).sum()).collect();
    let follow = |f: f32| osc(bare(), |o| (o.keys, o.follow) = (false, f));
    for (f, hz) in [(1.0, 196.0), (0.0, 261.6256), (2.0, 196.0 * 196.0 / 261.6256), (-1.0, 261.6256 * 261.6256 / 196.0)] {
        near(pitch(&speak(&follow(f), &[], &hum)[SECOND..]), hz);
    }
}

#[test]
fn the_same_whatever_the_block_size() {
    let x = &voice()[..SECOND];
    let p = Patch { glide: Secs(0.1), equalised: true, mix: [0.3, 0.2, 0.7], shift: ShiftPatch { on: true, by: Hz(31.0), follow: 1.0, squelch: 0.2, ..plain().shift }, ..osc(plain(), |o| o.follow = 0.5) };
    let with = |block| {
        let mut v = Vocoder::new(SR);
        for k in CHORD { v.note_on(k, 1.0, &p) }
        feed(&mut v, &p, x, &voice()[SECOND..2 * SECOND], block)
    };
    let whole = with(BLOCK);
    for block in [1, 7, 31] { assert_eq!(whole, with(block), "blocks of {block}") }
}

#[test]
fn nothing_breaks_it() {
    let bad: Vec<f32> = (0..SECOND).map(|i| match i % 97 { 3 => MOST, 5 | 7 => -MOST, _ => 4.0 * (i as f32 * 0.7).sin() }).collect();
    std::thread::scope(|s| for i in 0..32usize {
        let bad = &bad;
        let run = move || {
            let top = |b: usize| (i >> b & 1) as f32;
            let o = OscPatch { pitch: Hz([1.0, 10000.0][i & 1]), follow: 4.4 * top(1) - 2.2, wheel: true, keys: true, square: top(2) > 0.5, gate: Gate::On, level: 1.0 };
            let p = Patch {
                speech: 1.0, squelch: false, equalised: top(2) > 0.5, loose: top(3) > 0.5, slew: top(4), osc: [o; 2], outside: [(1.0, Gate::On); 2], noise: 1.0, noise_gate: Gate::On,
                colour: Hz([100.0, 16000.0][i & 1]), mix: [1.0; 3], volume: 1.0, levels: [1.0; BANDS], pins: [(1 << BANDS) - 1; BANDS], spread: 2.0,
                shift: ShiftPatch { on: true, by: Hz(1000.0), follow: 2.2, wheel: true, pan: 0.5, up: 1.0, down: 0.5, squelch: top(1), at: (i / 8) as u8 }, ..plain()
            };
            for sr in [22050.0, 44100.0, 192000.0] {
                let mut v = Vocoder::new(sr);
                for k in [0, 60, 127] { v.note_on(k, 1.0, &p) }
                v.wheel(0.5);
                let out = feed(&mut v, &p, &bad[..2400], &bad[..2400], BLOCK);
                assert!(out.iter().all(|x| x.is_finite()) && peak(&out) < 3e7, "{i} at {sr}: {}", peak(&out));
                // and it recovers
                v.all_off();
                v.wheel(0.0);
                let quiet = vec![0.0; sr as usize / 2];
                let left: Vec<f32> = (0..5).map(|_| peak(&feed(&mut v, &outside(), &quiet, &quiet, BLOCK))).collect();
                assert!(v.silent(), "{i} at {sr} goes on sounding: {left:?}");
            }
        };
        s.spawn(run);
    });
}

#[test]
fn no_clicks() {
    // a steady vowel, so that whatever jumps is ours; a sine at the side is what speaks: smooth, so a click stands out
    let hum: Vec<f32> = (0..2 * SECOND).map(|i| (1..20).map(|n| 0.05 * (std::f32::consts::TAU * (120.0 * n as f32 * i as f32 / SR).fract()).sin() / (n as f32).sqrt()).sum()).collect();
    let side = sine(400.0, 0.3, 2);
    let base = outside();
    let shifted = |at: u8, on: bool| Patch { shift: ShiftPatch { on, by: Hz(50.0), at, ..base.shift }, ..base };
    let mut turned = base;
    turned.pins.rotate_left(1);
    let many = [
        ("volume", base, Patch { volume: 0.0, ..base }), ("mix", base, Patch { mix: [0.7, 0.0, 0.0], ..base }), ("side", base, Patch { outside: [(0.0, Gate::On); 2], ..base }), ("pins", base, turned),
        ("all pins", base, Patch { pins: [7; BANDS], ..base }), ("levels", base, Patch { levels: [0.1; BANDS], ..base }), ("frozen", base, Patch { run: false, ..base }), ("squelch", base, Patch { squelch: false, ..base }),
        ("equaliser", Patch { mix: [0.7, 0.0, 0.0], ..base }, Patch { mix: [0.7, 0.0, 0.0], equalised: true, ..base }), ("loose", base, Patch { loose: true, ..base }),
        ("shifter on", shifted(2, false), shifted(2, true)), ("shifter off", shifted(2, true), shifted(2, false)), ("shifter moved", shifted(2, true), shifted(1, true)), ("to the end", shifted(1, true), shifted(3, true)),
        ("shift", shifted(2, true), Patch { shift: ShiftPatch { by: Hz(90.0), ..shifted(2, true).shift }, ..base }), ("pan", shifted(2, true), Patch { shift: ShiftPatch { pan: 0.0, ..shifted(2, true).shift }, ..base }),
    ];
    for (name, before, to) in many {
        let mut v = Vocoder::new(SR);
        let before = feed(&mut v, &before, &hum[..SECOND], &side[..SECOND], BLOCK);
        let after = feed(&mut v, &to, &hum[SECOND..], &side[SECOND..], BLOCK);
        let settled = |x: &[f32]| step(&x[SECOND / 2..]);
        let (jump, still) = (step(&after[..4800]), settled(&before).max(settled(&after)));
        println!("{name}: {jump:.4} against {still:.4}");
        assert!(jump < 1.5 * still + 0.002, "{name}: {jump} against {still}");
    }
    // a key's own start and end, with the ramp taken down to its lowest harmonics by the bands it opens
    let mut p = Patch { noise_gate: Gate::Off, ..plain() };
    p.levels[6..].fill(0.0);
    let mut v = Vocoder::new(SR);
    v.note_on(48, 1.0, &p);
    let held = feed(&mut v, &p, &hum[..SECOND], &[], BLOCK);
    v.note_off(48, &p);
    let gone = feed(&mut v, &p, &hum[..SECOND], &[], BLOCK);
    assert!(step(&held[..9600]) < 1.5 * step(&held[SECOND / 2..]), "on");
    assert!(step(&gone) < 1.1 * step(&held[SECOND / 2..]), "off");
    assert!(peak(&gone[SECOND / 2..]) < 1e-3);
}

#[test]
fn frozen_it_holds_the_sound() {
    let x = voice();
    let p = hiss();
    let mut v = Vocoder::new(SR);
    feed(&mut v, &p, &x[..SECOND], &[], BLOCK);
    let held = feed(&mut v, &Patch { run: false, ..p }, &vec![0.0; SECOND], &[], BLOCK);
    assert!(rms(&held[SECOND / 2..]) > 1e-3, "frozen");
    assert_eq!(v.readings()[0] as u8 & 4, 4);
    let gone = feed(&mut v, &p, &vec![0.0; SECOND], &[], BLOCK);
    assert!(rms(&gone[SECOND / 2..]) < 0.02 * rms(&held), "{}", rms(&gone[SECOND / 2..]) / rms(&held));
    // the wheel can slow it down as far
    let lazy = Patch { slew_wheel: 1.0, ..p };
    let mut v = Vocoder::new(SR);
    feed(&mut v, &lazy, &x[..SECOND], &[], BLOCK);
    v.wheel(1.0);
    let slow = feed(&mut v, &lazy, &vec![0.0; SECOND / 4], &[], BLOCK);
    assert!(rms(&slow[SECOND / 8..]) > 0.1 * rms(&held), "{} {}", rms(&slow[SECOND / 8..]), rms(&held));
    // and at the top it is frozen: no droop in 10 s
    let levels = *v.listener.levels();
    for _ in 0..10 { feed(&mut v, &lazy, &vec![0.0; SECOND], &[], BLOCK); }
    assert_eq!(levels, *v.listener.levels());
}

#[test]
fn pins_say_which_bands_open() {
    use synth_dsp::vocoder::full::{Listener, centre_hz};
    let two: Vec<f32> = sine(centre_hz(5), 0.15, 1).iter().zip(sine(centre_hz(14), 0.15, 1)).map(|(a, b)| a + b).collect();
    // how loud each band of the output is, in dB
    let bands = |pins: [u32; BANDS]| {
        let out = speak(&Patch { pins, ..hiss() }, &[], &two);
        let mut l = Listener::new(SR);
        let mut sum = [0.0f32; BANDS];
        for x in out { l.next(x, &Motion { speed: 1.0, quick_rise: false, freeze: false }); for (s, l) in sum.iter_mut().zip(l.levels()) { *s += l } }
        sum.map(|s| db(s / SR))
    };
    let on = |b: &[usize]| b.iter().fold(0u32, |a, b| a | 1 << b);
    let mut pins = [0; BANDS];
    // one row to two columns, and two rows to one column
    (pins[2], pins[10], pins[18]) = (on(&[5]), on(&[5]), on(&[5, 14]));
    let d = bands(pins);
    println!("{}", d.iter().map(|d| format!("{d:.0}")).collect::<Vec<_>>().join(" "));
    for b in [2, 10, 18] { assert!(d[b] > d[b - 2] + 12.0 && d[b] > d[(b + 2).min(20)] + 12.0, "band {b}") }
    // the two add up: about twice as loud as one alone, where each gives the same
    pins[18] = on(&[14]);
    let one = bands(pins)[18];
    pins[18] = on(&[5]);
    let other = bands(pins)[18];
    let sum = db(10f32.powf(one / 20.0) + 10f32.powf(other / 20.0));
    assert!((d[18] - sum).abs() < 1.0, "{} against {sum}", d[18]);
    // no pins, no sound but what breaks through
    assert!(db(rms(&speak(&Patch { pins: [0; BANDS], ..hiss() }, &[], &two))) < -80.0);
}

#[test]
fn it_speaks_with_the_sound_at_the_side_or_with_itself() {
    let x = voice();
    let chord = speak(&bare(), &CHORD, &x);
    let mut v = Vocoder::new(SR);
    let out = feed(&mut v, &outside(), &x, &chord, BLOCK);
    let r = likeness(&x, &out);
    assert!(r.iter().sum::<f32>() / 16.0 > 0.85, "{r:?}");
    let own = speak(&Patch { outside: [(0.0, Gate::On), (0.7, Gate::On)], ..outside() }, &[], &x);
    assert!(rms(&own) > 0.01);
    // with nothing to speak with, there is only what the squelch leaves of the voice
    let (shut, open) = (speak(&outside(), &[], &x), speak(&Patch { squelch: false, ..outside() }, &[], &x));
    println!("breakthrough: {:.1} dB with the squelch, {:.1} without", db(rms(&shut) / rms(&x)), db(rms(&open) / rms(&x)));
    assert!((db(rms(&shut) / rms(&x)) + 70.0).abs() < 0.5 && (db(rms(&open) / rms(&x)) + 50.0).abs() < 0.5);
    let excitation = |squelch| {
        let p = Patch { squelch, ..outside() };
        db(rms(&feed(&mut Vocoder::new(SR), &p, &vec![0.0; x.len()], &x, BLOCK)) / rms(&x))
    };
    assert!((excitation(true) + 70.0).abs() < 0.5 && (excitation(false) + 60.0).abs() < 0.5, "{} {}", excitation(true), excitation(false));
}

#[test]
fn the_shifter_is_where_the_switch_says() {
    let (low, high) = (sine(1000.0, 0.2, 2), sine(2000.0, 0.2, 2));
    let shifted = |at: u8, mix: [f32; 3]| {
        let p = Patch { shift: ShiftPatch { on: true, by: Hz(100.0), at, ..plain().shift }, mix, ..outside() };
        let mut v = Vocoder::new(SR);
        feed(&mut v, &p, &low, &high, BLOCK).split_off(SECOND)
    };
    let moved = |x: &[f32], hz: f32| { let (a, b) = (tone(x, hz + 100.0), tone(x, hz)); println!("{hz}: {:.1} dB shifted, {:.1} dB not", db(a), db(b)); a > 300.0 * b };
    let stayed = |x: &[f32], hz: f32| tone(x, hz) > 300.0 * tone(x, hz + 100.0);
    // A: the voice, before the mixer and so before the bands; B: the excitation
    assert!(moved(&shifted(0, [0.7, 0.0, 0.0]), 1000.0) && stayed(&shifted(0, [0.0, 0.7, 0.0]), 2000.0));
    assert!(stayed(&shifted(1, [0.7, 0.0, 0.0]), 1000.0) && moved(&shifted(1, [0.0, 0.7, 0.0]), 2000.0));
    // C: only the bank's output; D: all of it
    assert!(stayed(&shifted(2, [0.7, 0.0, 0.0]), 1000.0) && stayed(&shifted(2, [0.0, 0.7, 0.0]), 2000.0));
    assert!(moved(&shifted(3, [0.7, 0.0, 0.0]), 1000.0) && moved(&shifted(3, [0.0, 0.7, 0.0]), 2000.0));
    let bank = |at: u8| {
        let p = Patch { shift: ShiftPatch { on: true, by: Hz(100.0), at, ..plain().shift }, ..outside() };
        feed(&mut Vocoder::new(SR), &p, &low, &low, BLOCK).split_off(SECOND)
    };
    assert!(moved(&bank(1), 1000.0) && moved(&bank(2), 1000.0));
    // the output knob goes from the down mix to the up mix, and each of those from the pure sound
    let mix = |pan: f32, up: f32, down: f32| {
        let p = Patch { shift: ShiftPatch { on: true, by: Hz(100.0), at: 3, pan, up, down, ..plain().shift }, mix: [0.7, 0.0, 0.0], ..outside() };
        let x = feed(&mut Vocoder::new(SR), &p, &low, &[], BLOCK).split_off(SECOND);
        [900.0, 1000.0, 1100.0].map(|f| (tone(&x, f) / 0.2 * 100.0).round())
    };
    assert_eq!([mix(1.0, 1.0, 1.0), mix(0.0, 1.0, 1.0), mix(0.5, 1.0, 1.0), mix(1.0, 0.0, 1.0), mix(1.0, 0.5, 1.0)], [[0.0, 0.0, 100.0], [100.0, 0.0, 0.0], [50.0, 0.0, 50.0], [0.0, 100.0, 0.0], [0.0, 50.0, 50.0]]);
    // the squelch shuts out a hum 60 dB down and lets speech pass
    let p = Patch { shift: ShiftPatch { on: true, by: Hz(100.0), at: 3, squelch: 0.8, ..plain().shift }, mix: [0.7, 0.0, 0.0], ..outside() };
    assert!(peak(&feed(&mut Vocoder::new(SR), &p, &sine(100.0, 0.001, 1), &[], BLOCK)[SECOND / 2..]) < 1e-5);
    assert!(peak(&feed(&mut Vocoder::new(SR), &p, &low, &[], BLOCK)[SECOND..]) > 0.19);
}

#[test]
fn the_shifter_starts_with_nothing_of_what_it_heard_before() {
    let hum = sine(110.0, 0.3, 1);
    for at in 0..4 {
        let with = |on| Patch { mix: [0.7; 3], shift: ShiftPatch { on, by: Hz(100.0), at, ..plain().shift }, ..outside() };
        let mut v = Vocoder::new(SR);
        feed(&mut v, &with(true), &hum, &hum, BLOCK);
        let quiet = vec![0.0; SECOND];
        for _ in 0..2 { feed(&mut v, &with(false), &quiet, &quiet, BLOCK); }
        let out = feed(&mut v, &with(true), &quiet, &quiet, BLOCK);
        assert!(peak(&out) < 1e-5, "place {at}: {}", peak(&out));
    }
}

#[test]
fn the_reader_follows_a_real_voice_as_the_plug_in_opens() {
    // half of its readings are within this many octaves of 116 Hz, this reader's own middle
    let x = voice();
    let mut r = PitchReader::new(261.6, SR);
    let mut at: Vec<f32> = Vec::new();
    let mut l = Listener::new(SR);
    for x in x { l.next(x, &Motion { speed: 1.0, quick_rise: false, freeze: false }); r.next(x, plain().quality.0, l.voiced()); if l.voiced() { at.push(r.octaves()) } }
    at.sort_by(f32::total_cmp);
    let middle = at[at.len() / 2];
    let far = at.iter().filter(|o| (*o - middle).abs() > 0.7).count() as f32 / at.len() as f32;
    println!("middle {:.0} Hz, {:.0} % far from it", middle.exp2(), 100.0 * far);
    assert!((100.0..135.0).contains(&middle.exp2()) && far < 0.08);
}

#[test]
fn the_equaliser_is_level_and_cuts() {
    let at = |hz: f32, levels: Levels| {
        let p = Patch { equalised: true, mix: [0.7, 0.0, 0.0], levels, ..outside() };
        db(peak(&speak(&p, &[], &sine(hz, 0.2, 1))[SECOND / 2..]) / 0.2)
    };
    let flat: Vec<f32> = [120.0, 300.0, 500.0, 1000.0, 2000.0, 4000.0, 7000.0].iter().map(|f| at(*f, [0.7; BANDS])).collect();
    println!("{flat:.1?}");
    assert!(flat.iter().all(|d| d.abs() < 3.0), "{flat:?}");
    let mut dip = [0.7; BANDS];
    dip[7..12].fill(0.0);
    assert!(at(1000.0, dip) < -25.0 && at(3000.0, dip).abs() < 3.0);
}

#[test]
fn needles_and_lamps() {
    let p = Patch { mix: [0.7, 0.0, 0.0], ..outside() };
    let mut v = Vocoder::new(SR);
    // 18 dB below full scale is 4 on the scale of 1 to 7
    feed(&mut v, &p, &sine(1000.0, 0.126, 1), &[], BLOCK);
    let needle = |v: &Vocoder, i: usize| (v.readings()[1] as u32 >> (7 * i) & 127) as f32 / 127.0 * 8.0;
    assert!((needle(&v, 0) - 4.0).abs() < 0.2 && needle(&v, 1) < 0.1 && (needle(&v, 2) - 4.0).abs() < 0.2, "{} {} {}", needle(&v, 0), needle(&v, 1), needle(&v, 2));
    // it falls 24 dB in 2.5 s
    feed(&mut v, &p, &vec![0.0; SECOND], &[], BLOCK);
    assert!((needle(&v, 0) - 1.6).abs() < 0.2, "{}", needle(&v, 0));
    let mut v = Vocoder::new(SR);
    feed(&mut v, &p, &sine(synth_dsp::vocoder::full::centre_hz(14), 0.3, 1), &[], BLOCK);
    let [_, _, low, high] = v.readings();
    let lit: Vec<u32> = (0..BANDS).map(|b| if b < 11 { low as u32 >> (2 * b) } else { high as u32 >> (2 * (b - 11)) } & 3).collect();
    assert!(lit[14] == 3 && lit[..9].iter().all(|l| *l == 0), "{lit:?}");
}

#[test]
fn glide_starts_from_the_key_before() {
    let p = Patch { glide: Secs(0.4), ..bare() };
    let quiet = vec![0.0; SECOND];
    let mut v = Vocoder::new(SR);
    v.note_on(45, 1.0, &p);
    let first = pitch(&feed(&mut v, &p, &quiet[..12000], &[], BLOCK)[2400..]);
    assert!((first / 110.0 - 1.0).abs() < 0.01, "the first key starts on its note: {first}");
    v.note_off(45, &p);
    feed(&mut v, &p, &quiet, &[], BLOCK);
    v.note_on(57, 1.0, &p);
    let out = feed(&mut v, &p, &quiet, &[], BLOCK);
    let (start, end) = (pitch(&out[..4800]), pitch(&out[SECOND * 3 / 4..]));
    assert!((112.0..175.0).contains(&start) && (end / 220.0 - 1.0).abs() < 0.01, "{start} to {end}");
}

#[test]
fn a_reset_leaves_nothing_of_what_was_said() {
    let x = &voice()[..SECOND];
    let p = Patch { slew: 0.3, equalised: true, mix: [0.7, 0.0, 0.7], shift: ShiftPatch { on: true, by: Hz(20.0), ..plain().shift }, ..osc(plain(), |o| o.keys = false) };
    let mut v = Vocoder::new(SR);
    feed(&mut v, &p, x, &[], BLOCK);
    v.reset();
    assert!(peak(&feed(&mut v, &Patch { osc: [SILENT; 2], ..p }, &vec![0.0; SECOND], &[], BLOCK)[960..]) < 1e-4);
}

thread_local!(pub(super) static ALLOCATED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) });
/// Counts what each thread allocates and frees.
struct Counting;
unsafe impl std::alloc::GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: std::alloc::Layout) -> *mut u8 {
        let _ = ALLOCATED.try_with(|c| c.set(c.get() + 1));
        unsafe { std::alloc::System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: std::alloc::Layout) {
        let _ = ALLOCATED.try_with(|c| c.set(c.get() + 1));
        unsafe { std::alloc::System.dealloc(p, l) }
    }
}
#[global_allocator]
static COUNTING: Counting = Counting;

#[test]
fn nothing_allocates_while_it_plays() {
    let x = voice();
    let mut v = Vocoder::new(SR);
    let (mut l, mut r) = ([0.0; BLOCK], [0.0; BLOCK]);
    let before = ALLOCATED.get();
    for (i, x) in x.chunks_exact(BLOCK).take(2000).enumerate() {
        let mut p = Patch { loose: i / 50 % 2 == 0, equalised: i / 200 % 2 == 0, shift: ShiftPatch { on: true, by: Hz(i as f32), at: (i / 60 % 4) as u8, ..plain().shift }, ..plain() };
        p.pins.rotate_left(i / 40 % BANDS);
        if i % 30 == 0 { v.note_on(30 + (i / 30) as u8 % 60, 1.0, &p) }
        if i % 70 == 0 { v.note_off(30 + (i / 70) as u8 % 60, &p) }
        v.pedal(i % 500 < 100, &p);
        v.hear(x, x);
        v.render(&p, &mut l, &mut r);
        std::hint::black_box((v.readings(), v.silent()));
    }
    v.all_off();
    assert_eq!(ALLOCATED.get(), before);
}
