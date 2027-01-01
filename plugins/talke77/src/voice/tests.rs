use super::*;
use synth_dsp::door::MOST;
use synth_dsp::vocoder::bands::{Bank, Shelf};
use synth_dsp::vocoder::Use;

const SR: f32 = 48000.0;
/// 13 s of a public-domain reading; where it is from is in notes/vocoder.md.
const VOICE: &[u8] = include_bytes!("../../../../demo/talke77-voice.wav");

fn voice() -> Vec<f32> {
    VOICE[44..].chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0).collect()
}
pub fn plain() -> Patch {
    Patch {
        speech: 0.7, meter_excitation: false, excitation: 0.7, s_generator: false, noise: 0.7, noise_gate: Gate::Voice, osc: 0.7, osc_gate: Gate::On,
        pitch: Hz(261.6256), vary: false, motion: Motion { speed: 1.0, quick_rise: false, freeze: false }, stuff: false, stuff_speech: false, stuff_fast: true,
        output: Select::Vocoder, swell_speech: true, drone: false, saw: false, detune: Cents(0.0), glide: Secs(0.0), volume: 0.7,
        levels: [0.7; BANDS], pins: std::array::from_fn(|b| b as u8 + 1),
    }
}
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

/// Each band's envelope, 100 times a second, in dB with a floor 45 dB below that band's peak.
fn envelopes(x: &[f32]) -> Vec<Vec<f32>> {
    let mut lift = Shelf::new(0.97, 264.0, 2680.0, SR);
    let mut bank = Bank::new(Use::Listen, SR);
    let mut held = [0.0; BANDS];
    let mut out = vec![Vec::new(); BANDS];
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
        println!("{name}: mean {mean:.2}  {}", r.iter().map(|r| format!("{r:.2}")).collect::<Vec<_>>().join(" "));
        mean
    };
    for (name, p, keys) in [
        ("chord, pulse", plain(), &CHORD[..]),
        ("chord, saw", Patch { saw: true, ..plain() }, &CHORD[..]),
        ("one low note", plain(), &[45][..]),
        ("noise", Patch { osc_gate: Gate::Off, noise_gate: Gate::On, ..plain() }, &[]),
    ] {
        let out = speak(&p, keys, &x);
        println!("  {:.1} dB in, {:.1} dB out, peak {:.2}", db(rms(&x)), db(rms(&out)), peak(&out));
        assert!(print(name, &likeness(&x, &out)) > 0.8, "{name}");
        assert!((db(rms(&out)) - db(rms(&x))).abs() < 7.0, "{name}: level");
        assert!(peak(&out) < 1.0, "{name}: {}", peak(&out));
    }
    // what the measure says of a carrier that doesn't speak, and of the wrong words
    let p = Patch { output: Select::Excitation, ..plain() };
    assert!(print("carrier alone", &likeness(&x, &speak(&p, &CHORD, &x))) < 0.3);
    let mut other = x.clone();
    other.rotate_left(4 * SR as usize);
    assert!(print("other words", &likeness(&other, &speak(&plain(), &CHORD, &x))) < 0.4);
}

#[test]
fn the_output_is_as_bright_as_speech() {
    // the long-term balance of the bands against the voice's own
    let x = voice();
    let spectrum = |x: &[f32]| {
        let mut bank = Bank::new(Use::Listen, SR);
        let mut sum = [0.0f32; BANDS];
        for x in x { for (s, y) in sum.iter_mut().zip(bank.split(*x)) { *s += y * y } }
        sum.map(|s| 10.0 * s.log10())
    };
    let a = spectrum(&x);
    let noise = Patch { osc_gate: Gate::Off, noise_gate: Gate::On, ..plain() };
    for (name, p, keys) in [("pulse", plain(), &CHORD[..]), ("saw", Patch { saw: true, ..plain() }, &CHORD[..]), ("noise", noise, &[])] {
        let out = speak(&p, keys, &x);
        let d: Vec<f32> = spectrum(&out).iter().zip(&a).map(|(b, a)| b - a).collect();
        let mean = d.iter().sum::<f32>() / d.len() as f32;
        println!("{name}: {:.1} dB, {:.1} dB peak: {}", db(rms(&out)), db(peak(&out)), d.iter().map(|d| format!("{:.0}", d - mean)).collect::<Vec<_>>().join(" "));
        // the lowest two hold rumble and the hum of whoever reads; the top one is open upwards
        if name != "noise" { assert!(d[2..15].iter().all(|d| (d - mean).abs() < 8.0), "{name}") }
    }
}

fn saw() -> Patch {
    Patch { saw: true, output: Select::Excitation, noise_gate: Gate::Off, ..plain() }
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
const SECOND: usize = SR as usize;

#[test]
fn keys_and_drone_are_in_tune() {
    let quiet = vec![0.0; SECOND];
    let near = |got: f32, want: f32| assert!((got / want).log2().abs() * 1200.0 < 2.0, "{got} Hz, not {want}");
    for (key, hz) in [(33, 55.0), (57, 220.0), (81, 880.0)] { near(pitch(&speak(&saw(), &[key], &quiet)[4800..]), hz) }
    // the knob is the pitch of middle C, and of the drone until a key moves it
    let p = Patch { drone: true, pitch: Hz(100.0), ..saw() };
    near(pitch(&speak(&p, &[], &quiet)[4800..]), 100.0);
    near(pitch(&speak(&p, &[72], &quiet)[4800..]), 200.0);
    // bent up a whole tone
    let mut v = Vocoder::new(SR);
    v.note_on(57, 1.0, &saw());
    v.bend(1.0);
    near(pitch(&feed(&mut v, &saw(), &quiet, &[], BLOCK)[4800..]), 220.0 * (2.0f32 / 12.0).exp2());
    // the lowest band pushes the pitch up
    let hum: Vec<f32> = (0..SECOND).map(|i| 0.3 * (std::f32::consts::TAU * 110.0 * i as f32 / SR).sin()).collect();
    assert!(pitch(&speak(&Patch { vary: true, ..saw() }, &[57], &hum)[9600..]) > 230.0);
}

#[test]
fn the_sources_are_centred_and_as_loud_as_a_track() {
    for saw_on in [false, true] {
        let out = speak(&Patch { saw: saw_on, ..saw() }, &CHORD, &vec![0.0; SECOND]);
        let mean = out.iter().sum::<f32>() / out.len() as f32;
        println!("excitation: {:.1} dB, peak {:.1}, offset {mean}", db(rms(&out)), db(peak(&out)));
        assert!(mean.abs() < 1e-3, "{mean}");
        assert!((-32.0..-16.0).contains(&db(rms(&out))) && peak(&out) < 0.7);
    }
}

#[test]
fn the_same_whatever_the_block_size() {
    let x = &voice()[..SECOND];
    let p = Patch { detune: Cents(9.0), glide: Secs(0.1), stuff: true, vary: true, ..plain() };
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
    for i in 0..64 {
        let top = |b: u32| (i >> b & 1) as f32;
        let p = Patch {
            speech: 1.0, excitation: 1.0, noise: 1.0, noise_gate: Gate::On, osc: 1.0, volume: 1.0, levels: [1.0; BANDS], pins: [16; BANDS],
            s_generator: true, pitch: Hz(30.0 + 910.0 * top(0)), detune: Cents(40.0 * top(1)), saw: top(2) > 0.5, vary: top(3) > 0.5, stuff: top(4) > 0.5,
            motion: Motion { speed: top(5), quick_rise: top(1) > 0.5, freeze: false }, ..plain()
        };
        for sr in [22050.0, 44100.0, 192000.0] {
            let mut v = Vocoder::new(sr);
            for k in [0, 60, 127] { v.note_on(k, 1.0, &p) }
            v.wheel(0.5);
            let out = feed(&mut v, &p, &bad[..4800], &bad[..4800], BLOCK);
            assert!(out.iter().all(|x| x.is_finite()) && peak(&out) < 1e6, "{i} at {sr}: {}", peak(&out));
            // and it recovers
            v.all_off();
            v.wheel(0.0);
            let p = Patch { stuff: false, ..plain() };
            for _ in 0..8 { feed(&mut v, &p, &vec![0.0; sr as usize / 2], &[], BLOCK); }
            assert!(v.silent(), "{i} at {sr} goes on sounding");
        }
    }
}

#[test]
fn no_clicks() {
    // a steady vowel, so that whatever jumps is ours
    let hum: Vec<f32> = (0..2 * SECOND).map(|i| (1..20).map(|n| 0.05 * (std::f32::consts::TAU * (120.0 * n as f32 * i as f32 / SR).fract()).sin() / (n as f32).sqrt()).sum()).collect();
    let base = Patch { osc: 0.0, noise: 0.0, s_generator: false, ..plain() };
    // a sine at the side is what speaks: smooth, so a click stands out
    let side: Vec<f32> = (0..2 * SECOND).map(|i| 0.3 * (std::f32::consts::TAU * (400.0 * i as f32 / SR).fract()).sin()).collect();
    // the sources' switches: a low note, and noise, heard directly
    let direct = Patch { osc_gate: Gate::On, noise_gate: Gate::Off, output: Select::Excitation, pitch: Hz(60.0), drone: true, ..plain() };
    let mut v = Vocoder::new(SR);
    let quiet = vec![0.0; SECOND];
    feed(&mut v, &direct, &quiet, &[], BLOCK);
    let cut = feed(&mut v, &Patch { osc_gate: Gate::Off, ..direct }, &quiet, &[], BLOCK);
    assert!(rms(&cut[..48]) > 1e-3 && rms(&cut[4800..]) < 1e-3, "the oscillator fades: {} {}", rms(&cut[..48]), rms(&cut[4800..]));
    let mut turned = base;
    turned.pins.rotate_left(1);
    let mut low = base;
    low.levels = [0.1; BANDS];
    for (name, to) in [
        ("output", Patch { output: Select::Speech, ..base }), ("volume", Patch { volume: 0.0, ..base }), ("excitation", Patch { excitation: 0.0, ..base }), ("pins", turned),
        ("levels", low), ("frozen", Patch { motion: Motion { freeze: true, ..base.motion }, ..base }), ("stuffing", Patch { stuff: true, ..base }), ("s generator", Patch { s_generator: true, ..base }),
    ] {
        let mut v = Vocoder::new(SR);
        let before = feed(&mut v, &base, &hum[..SECOND], &side[..SECOND], BLOCK);
        let after = feed(&mut v, &to, &hum[SECOND..], &side[SECOND..], BLOCK);
        let settled = |x: &[f32]| step(&x[SECOND / 2..]);
        let (jump, plain) = (step(&after[..4800]), settled(&before).max(settled(&after)));
        assert!(jump < 1.5 * plain + 0.002, "{name}: {jump} against {plain}");
    }
    // a key's own start and end, with the saw taken down to its lowest harmonics by the bands it opens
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
fn frozen_it_holds_the_sound_and_pins_move_it() {
    let x = voice();
    let p = Patch { osc_gate: Gate::Off, noise_gate: Gate::On, ..plain() };
    let ice = Patch { motion: Motion { freeze: true, ..p.motion }, ..p };
    let mut v = Vocoder::new(SR);
    feed(&mut v, &p, &x[..SECOND], &[], BLOCK);
    let held = feed(&mut v, &ice, &vec![0.0; SECOND], &[], BLOCK);
    assert!(rms(&held[SECOND / 2..]) > 1e-3, "frozen");
    assert_eq!(v.readings()[0] as u8 & 4, 4);
    let gone = feed(&mut v, &p, &vec![0.0; SECOND], &[], BLOCK);
    assert!(rms(&gone[SECOND / 2..]) < 0.02 * rms(&held), "{}", rms(&gone[SECOND / 2..]) / rms(&held));

    // a tone in band 6 opens band 6 only, unless the pins say otherwise
    let tone: Vec<f32> = (0..SECOND).map(|i| 0.2 * (std::f32::consts::TAU * (512.0 * i as f32 / SR).fract()).sin()).collect();
    let loudest = |p: &Patch| {
        let out = speak(p, &[], &tone);
        let mut bank = Bank::new(Use::Listen, SR);
        let mut sum = [0.0f32; BANDS];
        for x in &out[SECOND / 2..] { for (s, y) in sum.iter_mut().zip(bank.split(*x)) { *s += y * y } }
        (0..BANDS).max_by(|a, b| sum[*a].total_cmp(&sum[*b])).unwrap()
    };
    assert_eq!(loudest(&p), 5);
    let mut crossed = p;
    (crossed.pins[5], crossed.pins[10]) = (0, 6);
    assert_eq!(loudest(&crossed), 10);
}

#[test]
fn it_speaks_with_the_sound_at_the_side() {
    // a saw chord from outside, no oscillator of its own
    let x = voice();
    let chord = speak(&saw(), &CHORD, &x);
    let p = Patch { osc_gate: Gate::Off, noise_gate: Gate::Off, ..plain() };
    let mut v = Vocoder::new(SR);
    let out = feed(&mut v, &p, &x, &chord, BLOCK);
    let r = likeness(&x, &out);
    assert!(r.iter().sum::<f32>() / 16.0 > 0.9, "{r:?}");
    // nothing at the side: nothing comes out
    assert!(peak(&speak(&p, &[], &x)) < 1e-6);
}

#[test]
fn the_stuffer_fills_the_pauses() {
    let mut x = voice()[..SECOND].to_vec();
    x.extend(vec![0.0; SECOND]);
    let p = Patch { stuff: true, ..plain() };
    let (with, without) = (speak(&p, &CHORD, &x), speak(&plain(), &CHORD, &x));
    let pause = SECOND * 3 / 2..2 * SECOND;
    assert!(rms(&without[pause.clone()]) < 1e-3);
    assert!(rms(&with[pause]) > 0.02);
}

#[test]
fn glide_starts_from_the_key_before() {
    let p = Patch { glide: Secs(0.4), ..saw() };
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
    let p = Patch { drone: true, motion: Motion { speed: 0.3, ..plain().motion }, ..plain() };
    let mut v = Vocoder::new(SR);
    feed(&mut v, &p, x, &[], BLOCK);
    v.reset();
    assert!(peak(&feed(&mut v, &p, &vec![0.0; SECOND], &[], BLOCK)) < 1e-5);
}

#[test]
fn the_wheel_swells_the_speech_in() {
    let x = &voice()[..SECOND];
    let mut v = Vocoder::new(SR);
    v.wheel(1.0);
    feed(&mut v, &plain(), &vec![0.0; 9600], &[], BLOCK);
    let out = feed(&mut v, &plain(), x, &[], BLOCK);
    assert!(out.iter().zip(x).all(|(o, x)| (o - x).abs() < 1e-3));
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
        let mut p = Patch { saw: i / 50 % 2 == 0, drone: i / 200 % 2 == 0, stuff: i / 100 % 2 == 0, ..plain() };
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
