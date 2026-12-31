use super::*;
use crate::tests::MACHINES;
use synth_dsp::rhythm::Vary;

const SR: f32 = 48_000.0;

/// Only the machine it is given counts.
struct Any;
impl Drums for Any { fn machine() -> &'static Machine { unreachable!() } }
type Kit = super::Kit<Any>;
const DMX: usize = 0;
const LINN: usize = 1;
fn kit(m: usize) -> Kit { Kit::of(MACHINES[m], SR) }

fn patch() -> Patch {
    Patch {
        level: [0.75; STRIPS], pan: [0.0; STRIPS], tune: [0.0; TUNES], hat_decay: 0.5, chip: false, volume: 0.85, tempo: 120.0, run: false, with_song: false, fill: false,
        rhythm: Rhythm { len: 16, beats: 0.25, vary: Vary::A, every: 0 }, swing: (0.0, 2), rows: [[0; ROWS]; PARTS], apart: false, rings: false,
    }
}
/// On which its key plays this sound, also when that needs the second chip.
fn that_plays(m: usize, i: usize) -> Patch {
    Patch { chip: MACHINES[m].struck(MACHINES[m].sounds[i].key) != Some(i), ..patch() }
}
/// Left and right for so many samples.
fn run(k: &mut Kit, p: &Patch, samples: usize) -> [Vec<f32>; 2] {
    k.transport(&Transport { tempo: 120.0, beat: None });
    let mut out = [vec![0.0; samples], vec![0.0; samples]];
    let [l, r] = &mut out;
    for (l, r) in l.chunks_mut(BLOCK).zip(r.chunks_mut(BLOCK)) { k.render(p, l, r) }
    out
}
fn hit(m: usize, p: &Patch, key: u8, velocity: f32, s: f32) -> Vec<f32> {
    let mut k = kit(m);
    k.note_on(key, velocity, p);
    let [l, _] = run(&mut k, p, (s * SR) as usize);
    l
}
fn peak(x: &[f32]) -> f32 { x.iter().fold(0.0, |m, x| m.max(x.abs())) }
fn rms(x: &[f32]) -> f32 { (x.iter().map(|x| x * x).sum::<f32>() / x.len().max(1) as f32).sqrt() }
fn db(x: f32) -> f32 { 20.0 * x.max(1e-9).log10() }
fn awake(k: &Kit) -> usize { k.voices.iter().filter(|v| v.awake).count() }

#[test]
fn every_key_of_each_machine_is_heard_and_ends() {
    for (m, machine) in MACHINES.iter().enumerate() {
        for (i, s) in machine.sounds.iter().enumerate() {
            let p = that_plays(m, i);
            let mut k = kit(m);
            k.note_on(s.key, 1.0, &p);
            assert!(k.voices[i].awake, "{}", s.name);
            assert_eq!(k.sounding(), 1 << s.key);
            let [l, r] = run(&mut k, &p, (2.6 * SR) as usize);
            println!("{:14} peak {:6.1} dB, 0.2 s {:6.1} dB", s.name, db(peak(&l)), db(rms(&l[..9600])));
            assert!((0.03..=1.0).contains(&peak(&l)) && l == r, "{}: {}", s.name, peak(&l));
            assert!(peak(&l[l.len() - 4800..]) < 1e-5 && awake(&k) == 0, "{} goes on", s.name);
        }
    }
}

#[test]
fn half_as_hard_is_twelve_decibels_less_and_nothing_else() {
    for m in [DMX, LINN] {
        let (a, b) = (hit(m, &patch(), 38, 1.0, 0.2), hit(m, &patch(), 38, 0.5, 0.2));
        assert!((db(rms(&a)) - db(rms(&b)) - 12.04).abs() < 0.3, "{} {}", db(rms(&a)), db(rms(&b)));
    }
}

/// How often a tom crosses zero upwards, with what is above its tone averaged away over `wide` samples.
fn pitch(x: &[f32], wide: usize) -> f32 {
    let x: Vec<f32> = x.windows(wide).map(|w| w.iter().sum::<f32>()).collect();
    let ups: Vec<f32> = (1..x.len()).filter(|i| x[i - 1] < 0.0 && x[*i] >= 0.0).map(|i| i as f32 - x[i] / (x[i] - x[i - 1])).collect();
    (ups.len() - 1) as f32 * SR / (ups[ups.len() - 1] - ups[0])
}

#[test]
fn tuning_moves_the_clock() {
    // the same values, read half or twice as fast, last twice or half as long
    for (m, tune) in [(DMX, 3), (LINN, 1)] {
        let sound = |semis: f32| {
            let mut p = patch();
            p.tune[tune] = semis;
            hit(m, &p, 50, 1.0, 1.0)
        };
        let (low, mid, high) = (sound(-12.0), sound(0.0), sound(12.0));
        let at = |x: &[f32], slow: f32| pitch(&x[(0.02 * slow * SR) as usize..(0.08 * slow * SR) as usize], (60.0 * slow) as usize);
        let f = [at(&low, 2.0), at(&mid, 1.0), at(&high, 0.5)];
        println!("{f:?}");
        assert!((1200.0 * (f[1] / f[0] / 2.0).log2()).abs() < 12.0 && (1200.0 * (f[2] / f[1] / 2.0).log2()).abs() < 12.0, "{f:?}");
    }
}

#[test]
fn the_clock_is_exact() {
    // counts the values read in a second and a bit of the ride, whose memory is the longest
    for semis in [-12.0f32, 0.0, 12.0] {
        let mut p = patch();
        p.tune[5] = semis;
        let mut k = kit(DMX);
        k.note_on(51, 1.0, &p);
        let n = 16_000;
        run(&mut k, &p, n);
        let v = &k.voices[11];
        let read = v.at as f32 + v.clock - 1.0;
        let want = 24_000.0 * (semis / 12.0).exp2() * n as f32 / SR;
        assert!((1200.0 * (read / want).log2()).abs() < 1.0, "{semis}: {read} for {want}");
    }
}

#[test]
fn a_stroke_stops_what_shares_its_circuit() {
    for (m, machine) in MACHINES.iter().enumerate() {
        for rings in [false, true] {
            for (a, x) in machine.sounds.iter().enumerate() {
                for (b, y) in machine.sounds.iter().enumerate().filter(|(j, _)| *j != a) {
                    let mut k = kit(m);
                    let [p, q] = [a, b].map(|i| Patch { rings, ..that_plays(m, i) });
                    k.note_on(x.key, 1.0, &p);
                    run(&mut k, &p, 480);
                    k.note_on(y.key, 1.0, &q);
                    run(&mut k, &q, 192);
                    let stopped = !k.voices[a].awake;
                    assert_eq!(stopped, x.circuit == y.circuit && (!rings || x.hat() || x.key == y.key), "{} then {}, rings {rings}", x.name, y.name);
                    assert!(k.voices[b].awake);
                }
            }
        }
    }
}

#[test]
fn swing_moves_the_second_note_and_none_moves_nothing() {
    // when each step's hi-hat begins, over a bar of sixteenths at 120: 6000 samples each
    let begins = |swing| {
        let mut p = Patch { run: true, swing, ..patch() };
        p.rows[0][5] = 0xffff;
        p.tune = [12.0; TUNES];
        let mut k = kit(DMX);
        let mut at = Vec::new();
        for i in 0..96000usize / 16 {
            k.transport(&Transport { tempo: 120.0, beat: None });
            let was = k.voices[2].at;
            k.render(&p, &mut [0.0; 16], &mut [0.0; 16]);
            if k.voices[2].at < was || was == 0 && k.voices[2].awake { at.push(16 * i) }
        }
        at
    };
    let straight = begins((0.0, 2));
    assert_eq!(straight, begins((0.0, 4)));
    assert_eq!(straight.len(), 16);
    let late = begins((1.0 / 6.0, 2));
    assert_eq!(late.len(), 16);
    for (i, (a, b)) in straight.iter().zip(&late).enumerate() { assert!((b - a).abs_diff([0usize, 2000][i % 2]) <= 16, "{i}: {a} {b}") }
}

#[test]
fn it_is_stable_at_any_rate_of_a_host() {
    for (m, machine) in MACHINES.iter().enumerate() {
        for sr in [1_000.0, 8_000.0, 11_025.0, 22_050.0, 768_000.0] {
            let (mut k, p) = (Kit::of(machine, sr), patch());
            for s in machine.sounds { k.strike(machine.struck(s.key).unwrap(), 1.0, &p) }
            let [l, r] = run(&mut k, &p, (sr * 0.3) as usize);
            assert!(l.iter().chain(&r).all(|x| x.is_finite()) && peak(&l) <= 1.0, "{m} at {sr}");
        }
    }
}

#[test]
fn everything_sounds_at_once_and_stays_within_full_scale() {
    let p = Patch { run: true, rings: true, rows: [[0xffff; ROWS]; PARTS], ..patch() };
    for m in [DMX, LINN] {
        let mut k = kit(m);
        for _ in 0..200 {
            let [l, r] = run(&mut k, &p, 256);
            assert!(l.iter().chain(&r).all(|x| x.is_finite() && x.abs() <= 1.0) && k.light());
        }
    }
}

#[test]
fn the_pattern_plays_on_the_beat() {
    for m in [DMX, LINN] {
        let mut p = patch();
        p.rows[0][1] = 0x0101;
        p.run = true;
        let mut k = kit(m);
        let [l, _] = run(&mut k, &p, 96_000);
        let late = k.latency(&p) as usize;
        for step in [0usize, 8] {
            let at = step * 6000;
            assert!(peak(&l[at.saturating_sub(200)..at + late - 6]) < 2e-3 && peak(&l[at..at + 1200]) > 0.1, "step {step}");
        }
    }
}

#[test]
fn an_accent_is_louder_and_opens_the_accent_hat() {
    let mut p = patch();
    (p.rows[0][0], p.rows[0][5], p.run) = (0b10, 0b11, true);
    let mut k = kit(DMX);
    run(&mut k, &p, 3000);
    assert!(k.voices[2].awake && !k.voices[3].awake);
    run(&mut k, &p, 4000);
    assert!(!k.voices[2].awake && k.voices[3].awake);
}

#[test]
fn apart_each_drum_has_its_own_output_and_the_mix_is_empty() {
    for (m, machine) in MACHINES.iter().enumerate() {
        for (i, s) in machine.sounds.iter().enumerate() {
            let p = Patch { apart: true, ..that_plays(m, i) };
            let mut k = kit(m);
            k.note_on(s.key, 1.0, &p);
            let mut heard = [0.0f32; OUTPUTS];
            for _ in 0..100 {
                let (mut l, mut r) = ([0.0; BLOCK], [0.0; BLOCK]);
                k.render(&p, &mut l, &mut r);
                assert!(l == [0.0; BLOCK] && r == l);
                for (h, part) in heard.iter_mut().zip(&k.parts) { *h = h.max(peak(part)) }
            }
            assert!(heard.iter().enumerate().all(|(o, h)| (*h > 0.01) == (o == s.out)), "{i} {}: {heard:?}", s.name);
        }
    }
}

#[test]
fn a_snare_keeps_its_chip_until_it_is_struck_again() {
    let one = patch();
    let two = Patch { chip: true, ..one };
    let start = || {
        let mut k = kit(LINN);
        k.note_on(38, 1.0, &one);
        run(&mut k, &one, 960);
        k
    };
    let (mut stays, mut moved) = (start(), start());
    assert_eq!(run(&mut stays, &one, 9_600), run(&mut moved, &two, 9_600), "it changed while it rang");
    let next = |k: &mut Kit, p: &Patch| { k.note_on(38, 1.0, p); run(k, p, 9_600) };
    let (a, b) = (next(&mut start(), &one), next(&mut start(), &two));
    assert!(rms(&a[0].iter().zip(&b[0]).map(|(a, b)| a - b).collect::<Vec<_>>()) > 0.3 * rms(&a[0]), "both chips sound the same");
    // the pattern has it too
    let mut p = Patch { run: true, ..two };
    p.rows[0][2] = 1;
    let mut k = kit(LINN);
    run(&mut k, &p, 480);
    assert_eq!(k.machine.sounds.iter().zip(&k.voices).filter(|(_, v)| v.awake).map(|(s, _)| s.name).collect::<Vec<_>>(), ["Snare, chip 2"]);
}

#[test]
fn hat_decay_closes_only_the_closed_hat() {
    let long = |key: u8, hat_decay: f32| {
        let x = hit(LINN, &Patch { hat_decay, ..patch() }, key, 1.0, 0.4);
        rms(&x[4800..9600])
    };
    assert!(long(42, 1.0) > 8.0 * long(42, 0.0));
    assert_eq!(long(46, 1.0), long(46, 0.0));
}

#[test]
#[ignore = "a measurement"]
fn cost() {
    for m in [DMX, LINN] {
        for (what, rows) in [("nothing", 0), ("every drum on every step", 0xffff)] {
            for apart in [false, true] {
                let mut p = Patch { rings: true, apart, run: true, ..patch() };
                p.rows = [[rows; ROWS]; PARTS];
                let mut k = kit(m);
                // the best of many, as other programs take their turns too
                let best = (0..40).map(|_| {
                    let t = std::time::Instant::now();
                    run(&mut k, &p, SR as usize / 4);
                    t.elapsed().as_secs_f32()
                }).fold(f32::MAX, f32::min);
                println!("{}, {what}, apart {apart}: {:.1} % of one core", ["DMX", "LinnDrum"][m], best * 400.0);
            }
        }
    }
}

#[test]
fn what_is_above_the_hosts_rate_does_not_fold_back() {
    // a tone in the ride's place, where the LinnDrum has no filter: its mirror images stand around every multiple of the clock
    const F: f32 = 0.2127;
    let tone: Vec<f32> = (0..32_768).map(|i| 0.5 * (std::f32::consts::TAU * F * i as f32).sin()).collect();
    let machine = MACHINES[LINN];
    let ride = machine.struck(51).unwrap();
    let mut memory = machine.memory().to_vec();
    memory[ride] = tone.into();
    let memory: &'static [_] = memory.leak();
    for (sr, semis) in [(44_100.0, 0.0f32), (48_000.0, -12.0), (48_000.0, 0.0), (48_000.0, 7.0), (48_000.0, 12.0)] {
        let mut p = patch();
        // quiet, so that the mix does not clip
        (p.volume, p.tune[machine.sounds[ride].tune]) = (0.3, semis);
        let mut k = Kit::of(machine, sr);
        k.memory = memory;
        k.note_on(51, 1.0, &p);
        let [x, _] = run(&mut k, &p, 16_384 + 4096);
        let x = &x[4096..];
        // through a window whose sides are more than 90 dB down
        let level = |f: f32| {
            let (mut re, mut im) = (0.0f64, 0.0f64);
            for (i, x) in x.iter().enumerate() {
                let (t, a) = (std::f64::consts::TAU * i as f64 / x_len(x), std::f64::consts::TAU * f as f64 / sr as f64 * i as f64);
                let w = 0.35875 - 0.48829 * t.cos() + 0.14128 * (2.0 * t).cos() - 0.01168 * (3.0 * t).cos();
                re += *x as f64 * w * a.cos();
                im += *x as f64 * w * a.sin();
            }
            (re * re + im * im).sqrt() as f32
        };
        fn x_len(_: &f32) -> f64 { 16_384.0 }
        let clock = machine.sounds[ride].clock * (semis / 12.0).exp2();
        let top = level(F * clock);
        let mut worst = (-200.0f32, 0.0);
        for m in 1..12 {
            for f in [m as f32 * clock - F * clock, m as f32 * clock + F * clock] {
                // those just above the host's middle are inside the filter's slope, and fold to where nobody hears them
                if f < 0.5 * sr + 2_000.0 || f > 8.0 * sr { continue }
                let folded = (f - (f / sr).round() * sr).abs();
                // not one that lies on a true line
                if (0..3).any(|m| [-F, F].iter().any(|s| ((m as f32 + s) * clock - folded).abs() < 40.0)) { continue }
                let l = db(level(folded) / top);
                if l > worst.0 { worst = (l, f) }
            }
        }
        println!("{sr} Hz, {semis:+} st: the loudest is {:.1} dB, from {:.0} Hz", worst.0, worst.1);
        assert!(worst.0 < -70.0, "{} dB from {} Hz at {semis} semitones", worst.0, worst.1);
    }
}

#[test]
fn a_stroke_is_the_same_whatever_was_cut_off_before_it() {
    for key in [36, 43, 47, 50, 62, 64] {
        let p = patch();
        let stroke = |k: &mut Kit| { k.note_on(key, 1.0, &p); run(k, &p, 9_600)[0].clone() };
        let fresh = stroke(&mut kit(LINN));
        for ms in [1, 100] {
            let mut k = kit(LINN);
            k.note_on(key, 1.0, &p);
            run(&mut k, &p, ms * 48);
            k.all_off();
            run(&mut k, &p, 48_000);
            let off = stroke(&mut k).iter().zip(&fresh).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
            assert!(off < 1e-5, "{key}, cut off after {ms} ms: {off}");
        }
    }
}
