use super::*;
use crate::{Noise, Pink, multimode::{Svf, Tuned}};
use std::f32::consts::TAU;

const SR: f32 = 48000.0;

/// An effect and its knobs, from (name, value) pairs; the others at their defaults.
pub(super) fn set(info: &Info, knobs: &[(&str, f32)]) -> Vec<f32> {
    assert!(knobs.iter().all(|(id, _)| info.knobs.iter().any(|k| k.id == *id)));
    info.knobs.iter().map(|k| knobs.iter().find(|x| x.0 == k.id).map_or(k.default, |x| x.1)).collect()
}
/// A mono sound through a slot, in blocks as a host would send them.
pub(super) fn run(s: &mut Slot, on: bool, v: &[f32], x: &[f32]) -> [Vec<f32>; 2] {
    let (mut l, mut r) = (x.to_vec(), x.to_vec());
    l.chunks_mut(100).zip(r.chunks_mut(100)).for_each(|(l, r)| s.process(on, v, l, r));
    [l, r]
}
pub(super) fn sine(hz: f32, secs: f32) -> Vec<f32> {
    (0..(secs * SR) as usize).map(|i| (TAU * ((hz as f64 * i as f64 / SR as f64) % 1.0) as f32).sin()).collect()
}
/// Pink noise and a low saw chord: the first is what the levels are set for, the second what a synth sends.
pub(super) fn sounds(secs: f32) -> [Vec<f32>; 2] {
    let (mut n, mut p) = (Noise::new(7), Pink::default());
    let count = (secs * SR) as usize;
    let mut phase = [0.0f32; 4];
    let chord = (0..count).map(|_| phase.iter_mut().zip([110.0, 164.8, 220.5, 277.2]).map(|(p, hz)| {
        *p = (*p + hz / SR).fract();
        0.4 * *p - 0.2
    }).sum()).collect();
    [(0..count).map(|_| p.next(n.next())).collect(), chord]
}
pub(super) fn db(x: &[f32]) -> f32 {
    10.0 * (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).max(1e-20).log10()
}
fn sum(o: &[Vec<f32>; 2]) -> Vec<f32> {
    o[0].iter().zip(&o[1]).map(|(l, r)| 0.5 * (l + r)).collect()
}

#[test]
fn off_is_the_input_to_the_bit_before_and_after_being_on() {
    let x = &sounds(0.5)[0];
    for info in every() {
        let (mut s, v) = (Slot::new(info, SR), set(info, &[]));
        let same = |o: [Vec<f32>; 2]| assert!(o[0] == *x && o[1] == *x && !s.sounding(), "{}", info.name);
        same(run(&mut Slot::new(info, SR), false, &v, x));
        run(&mut s, true, &v, x);
        run(&mut s, false, &v, x);
        let o = run(&mut s, false, &v, x);
        assert!(o[0] == *x && o[1] == *x && !s.sounding(), "{} after it was on", info.name);
    }
}

/// Those that lead the sound of one side to the other, as what they are made after does.
const ACROSS: [&str; 6] = ["reverb", "ensemble", "dimension", "crossed", "plate", "rotor"];
/// A tone at one side only: it stays there, unless the effect is one that spreads it, and the two sides are as loud.
#[test]
fn a_sound_at_one_side_stays_there() {
    let tone: Vec<f32> = sine(440.0, 1.0).iter().map(|x| 0.3 * x).collect();
    for info in every() {
        let v = set(info, &[]);
        let [left, right] = [0, 1].map(|side| {
            let mut x = [vec![0.0; tone.len()], vec![0.0; tone.len()]];
            x[side].copy_from_slice(&tone);
            let mut s = Slot::new(info, SR);
            let [l, r] = &mut x;
            l.chunks_mut(100).zip(r.chunks_mut(100)).for_each(|(l, r)| s.process(true, &v, l, r));
            [db(&x[side]), db(&x[1 - side])]
        });
        println!("{}: {left:.1?} from the left, {right:.1?} from the right", info.id);
        if ACROSS.contains(&info.id) {
            assert!(left[1].min(right[1]) > -40.0, "{} spreads nothing", info.id);
        } else {
            // the sides of some drift against each other by themselves, which is heard in a chorus and not in its level
            assert!((left[0] - right[0]).abs() < 1.0 && [left, right].iter().all(|x| x[0] > -40.0 && x[1] < x[0] - 45.0), "{}: {left:.1?}, {right:.1?}", info.id);
        }
    }
}

/// Whatever was played, and however the knobs were: reset in the middle of a sound, and while it rests, when a sweep may still go on.
#[test]
fn after_a_reset_it_is_as_a_new_one() {
    let x = &sounds(0.25)[0];
    for info in every() {
        let v = set(info, &[]);
        let moved: Vec<f32> = info.knobs.iter().zip(&v).map(|(k, v)| if v - k.min < 0.5 * (k.max - k.min) { k.max } else { k.min }).collect();
        let first = run(&mut Slot::new(info, SR), true, &v, x);
        for rests in [false, true] {
            let mut s = Slot::new(info, SR);
            run(&mut s, true, &moved, &x[..7001]);
            run(&mut s, true, &v, &x[..3001]);
            if rests {
                // as long as it may be silent within a sound, after up to 20 s in which the sound dies away
                let gap = (info.make)(SR).gap_s(&v);
                let mut waited = 0.0;
                while s.sounding() && waited < gap + 20.0 { run(&mut s, true, &v, &[0.0; 4_800]); waited += 4_800.0 / SR; }
                assert!(!s.sounding(), "{} doesn't rest", info.name);
                println!("{} rests after {waited:.1} s, its gap is {gap:.1} s", info.name);
                run(&mut s, true, &v, &[0.0; 11_111]);
            }
            s.clear();
            let again = run(&mut s, true, &v, x);
            let off = (0..2).flat_map(|i| first[i].iter().zip(&again[i])).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
            println!("{}, {}: {off:e}", info.name, if rests { "resting" } else { "playing" });
            // what is solved in steps comes back to its rest only as near as it was to begin with
            assert!(off < 1e-6, "{}: {off:e} off a new one's, resting: {rests}", info.name);
        }
    }
}

/// It breaks at a sample of 0.5, for good.
struct Fragile(bool);
impl Effect for Fragile {
    fn run(&mut self, _: &[f32], left: &mut [f32], _: &mut [f32]) {
        self.0 |= left.iter().any(|x| *x > 0.4);
        if self.0 { left[0] = f32::NAN }
    }
    fn levels(&self, _: &[f32]) -> [f32; 2] { [0.0, 1.0] }
    fn gap_s(&self, _: &[f32]) -> f32 { 0.0 }
    fn clear(&mut self) { self.0 = false }
}
#[test]
fn a_bad_sample_is_silence_to_every_effect() {
    let mut x = sounds(0.2)[1].clone();
    for info in every() {
        let mut play = |odd: [f32; 4]| {
            for (i, odd) in odd.into_iter().enumerate() { x[500 + 700 * i] = odd }
            for (x, odd) in x[4000..6000].iter_mut().zip(odd.into_iter().cycle()) { *x = odd }
            run(&mut Slot::new(info, SR), true, &set(info, &[]), &x)
        };
        assert!(play([f32::NAN, f32::INFINITY, -1e30, f32::NEG_INFINITY]) == play([0.0; 4]), "{}", info.name);
    }
    // and one that breaks all the same is heard again after the 32 samples in which it did
    let mut s = Slot::new(&Info { id: "", name: "", knobs: &[], make: |_| Box::new(Fragile(false)) }, SR);
    let mut x = vec![0.1; 9600];
    x[4800] = 0.5;
    let y = &run(&mut s, true, &[], &x)[0];
    assert!(y[..4800] == x[..4800] && y[4800..4832] == [0.0; 32] && y[4832..] == x[4832..]);
}

#[test]
fn switched_off_at_a_mix_of_0_it_forgets_its_sound() {
    let x = &sounds(0.5)[0];
    for info in [&chorus::INFO, &sweeps::INFO, &echo::INFO, &reverb::INFO, &phase::INFO, &pitch::INFO] {
        let (mut s, dry) = (Slot::new(info, SR), set(info, &[("mix", 0.0)]));
        run(&mut s, true, &set(info, &[]), x);
        run(&mut s, true, &dry, x);
        run(&mut s, false, &dry, &x[..64]);
        assert!(!s.sounding(), "{}", info.name);
        let o = run(&mut s, true, &set(info, &[]), &vec![0.0; 96000]);
        assert!(o[0].iter().all(|x| *x == 0.0), "{} kept old sound", info.name);
    }
}

#[test]
fn a_panic_ends_the_tail_without_a_click_and_leaves_it_on() {
    for info in [&echo::INFO, &reverb::INFO, &pitch::INFO] {
        let (mut s, v) = (Slot::new(info, SR), set(info, &[("mix", 0.5)]));
        let mut y = run(&mut s, true, &v, &sine(100.0, 1.0))[0].clone();
        y.extend(run(&mut s, true, &v, &vec![0.0; 9600])[0].iter());
        // from a moment after the note's own end, which is a corner
        let from = y.len() - 2;
        assert!(y[48000..].iter().any(|x| x.abs() > 0.01), "{}", info.name);
        s.cut();
        y.extend(run(&mut s, true, &v, &vec![0.0; 9600])[0].iter());
        assert!(corner(&y[from..]) < 0.006 && y[y.len() - 1000..].iter().all(|x| *x == 0.0), "{}", info.name);
        let x = sine(100.0, 1.0);
        assert!(run(&mut s, true, &v, &x)[0][40000..] != x[40000..], "{} is no longer on", info.name);
    }
}

#[test]
fn a_mix_of_40_percent_is_40_parts_to_60() {
    for power in [1.0, 1.7] {
        let [dry, wet] = blend(0.4, power);
        assert!((wet / dry - 40.0 / 60.0).abs() < 1e-5 && (dry * dry + wet * wet * power - 1.0).abs() < 1e-5);
    }
}

#[test]
fn switching_one_on_keeps_the_loudness_and_mono_keeps_the_sound() {
    for info in [&chorus::INFO, &sweeps::INFO, &echo::INFO, &reverb::INFO, &phase::INFO, &pitch::INFO] {
        for (which, x) in sounds(12.0).iter().enumerate() {
            for mix in [0.15, 0.25, 0.4, 0.5] {
                let o = run(&mut Slot::new(info, SR), true, &set(info, &[("mix", mix)]), x);
                let late = 4 * SR as usize..;
                let rise = [&o[0], &o[1]].map(|o| db(&o[late.clone()]) - db(&x[late.clone()]));
                let mono = db(&sum(&o)[late.clone()]) - db(&x[late]);
                println!("{} {mix} sound {which}: {rise:.1?} dB, mono {mono:.1}", info.name);
                assert!(rise.iter().all(|r| r.abs() < 1.5) && (-3.0..1.5).contains(&mono), "{} at {mix}: {rise:?} dB, mono {mono}", info.name);
            }
        }
    }
}

#[test]
fn the_reverb_is_as_strong_at_any_setting() {
    let x = &sounds(12.0)[0];
    for decay in [0.3, 1.0, 4.0, 12.0] {
        for tone in [0.0, 0.5, 1.0] {
            let o = run(&mut Slot::new(&reverb::INFO, SR), true, &set(&reverb::INFO, &[("decay", decay), ("tone", tone), ("mix", 1.0)]), x);
            let rise = db(&o[0][8 * SR as usize..]) - db(&x[8 * SR as usize..]);
            println!("{decay} s, tone {tone}: {rise:.1} dB");
            // below 0 because pink noise has much below the bass cut and above the treble's
            assert!((-3.5..1.5).contains(&rise), "{decay} s, tone {tone}: {rise} dB");
        }
    }
}

/// The sharpest corner in the sound: what a click has and a low sine has not.
pub(super) fn corner(x: &[f32]) -> f32 {
    assert!(x.iter().all(|x| x.abs() < 4.0), "it blew up");
    x.windows(3).map(|w| (w[2] - 2.0 * w[1] + w[0]).abs()).fold(0.0, f32::max)
}

#[test]
fn switching_and_jumping_knobs_does_not_click() {
    let full = sine(100.0, 0.29);
    for info in every() {
        // the EQ can add 18 dB: a sine that this brings to full scale
        // the drive 40 and the distortion pedal 47, the fuzz 60, the overdrive 37: square waves have corners of their own; the filter that moves by itself 31; the compressor adds 20, and the leveling amplifier 45; the rotating speaker's valves 34; the passive equalizer 30, and the valve limiter 32.
        // The compressor with a limiter and an expander adds 37, and its limiter takes a peak down within 0.1 ms, which is a corner at any sample rate: a sine that the limiter leaves alone. So does the limiter with one transistor, which adds 45.
        // The flanger with the wide sweep has diodes, which bend a full sine once its feedback is up: one that they leave alone
        let level = match info.id { "eq" => 0.125, "drive" => 0.004, "rat" => 0.001, "muff" => 0.0002, "face" => 0.0002, "octave" => 0.0002, "overdrive" => 0.001, "hold" => 0.028, "touch" => 0.002, "comp" => 0.1, "leveler" => 0.002, "threefold" => 0.004, "shunt" => 0.001, "scoop" => 0.0005, "rotor" => 0.1, "widest" => 0.3, "percolator" => 0.0005, "passive" => 0.03, "variable" => 0.01, _ => 1.0 };
        let x: Vec<f32> = full.iter().map(|x| x * level).collect();
        let mut s = Slot::new(info, SR);
        let low: Vec<f32> = info.knobs.iter().map(|k| k.min).collect();
        let high: Vec<f32> = info.knobs.iter().map(|k| k.max).collect();
        let mid = set(info, &[]);
        let all_wet: Vec<f32> = info.knobs.iter().map(|k| if k.id == "mix" { 1.0 } else { k.default }).collect();
        let mut y = Vec::new();
        let mut at = 0;
        for (on, v) in [(false, &mid), (true, &mid), (true, &high), (true, &low), (true, &all_wet), (false, &low), (true, &all_wet), (true, &high), (false, &mid), (true, &low)] {
            // the sine goes on without a break: 0.29 s is 29 periods
            y.extend(run(&mut s, on, v, &x).into_iter().next().unwrap());
            println!("{} {on} {v:?}: {}", info.name, corner(&y[at..]));
            at = y.len() - 2;
        }
        // a step of 1 % of full scale would be 0.01
        assert!(corner(&y) < 0.006, "{}: {}", info.name, corner(&y));
    }
}

#[test]
fn tails_ring_out_and_then_it_rests_at_any_sample_rate() {
    for sr in [44100.0, 48000.0, 96000.0, 192000.0] {
        for (info, knobs, at_least, at_most) in [
            (&chorus::INFO, &[][..], 0.0, 0.3),
            (&sweeps::INFO, &[][..], 0.0, 0.3),
            (&echo::INFO, &[("time", 1.2), ("repeats", 0.0)][..], 1.2, 2.8),
            (&echo::INFO, &[("time", 0.3), ("repeats", 0.6)][..], 3.0, 12.0),
            (&reverb::INFO, &[("decay", 1.0)][..], 1.0, 3.5),
            (&eq::INFO, &[][..], 0.0, 0.3),
            (&pitch::INFO, &[][..], 0.01, 0.5),
            (&pitch::INFO, &[("delay", 0.12), ("repeats", 0.6)][..], 0.6, 4.0),
            (&drive::INFO, &[][..], 0.0, 0.5),
            (&compressor::INFO, &[][..], 0.0, 1.2),
            (&phase::INFO, &[("delay", phase::FAR_S), ("follow", 0.0)][..], phase::FAR_S, phase::TAIL_S + 0.6),
            (&phase::INFO, &[("delay", phase::FAR_S), ("fault", 1.0), ("follow", 0.0)][..], 0.2, 2.0 * phase::TAIL_S + 0.6),
        ] {
            let (mut s, v) = (Slot::new(info, sr), set(info, knobs));
            let (mut l, mut r) = (vec![0.0; sr as usize / 2], vec![0.0; sr as usize / 2]);
            for (i, (l, r)) in l.iter_mut().zip(&mut r).enumerate() { (*l, *r) = ((i as f32 * 0.03).sin(), (i as f32 * 0.05).sin()) }
            s.process(true, &v, &mut l, &mut r);
            let mut last = 0.0;
            let mut rest = 0.0;
            for i in 0..(13.0 * sr / 64.0) as usize {
                let (mut l, mut r) = ([0.0; 64], [0.0; 64]);
                s.process(true, &v, &mut l, &mut r);
                let t = i as f32 * 64.0 / sr;
                if l.iter().chain(&r).any(|x| x.abs() > 1e-4) { last = t }
                if s.sounding() { rest = t }
            }
            println!("{} at {sr}: heard to {last:.2} s, rests from {rest:.2}", info.name);
            assert!(last >= at_least * 0.95 && rest >= last && rest < at_most, "{} at {sr}: {last} {rest}", info.name);
        }
    }
}

#[test]
fn the_reverb_decays_in_its_time() {
    let mut x = sounds(5.0)[0].clone();
    let on = SR as usize;
    x[on..].fill(0.0); // a burst of noise
    for decay in [0.8, 2.0, 3.5] {
        let o = run(&mut Slot::new(&reverb::INFO, SR), true, &set(&reverb::INFO, &[("decay", decay), ("tone", 1.0), ("mix", 1.0)]), &x);
        let level = |t: f32| { let a = on + (t * SR) as usize; db(&o[0][a..a + 9600]) };
        let (a, b) = (0.1, 0.1 + 0.6 * decay);
        let t = 60.0 * (b - a) / (level(a) - level(b));
        println!("{decay} s: {t:.2}");
        assert!((t / decay - 1.0).abs() < 0.2, "{decay} s: {t}");
    }
}

#[test]
fn echoes_come_at_their_time_and_get_softer() {
    let mut x = vec![0.0; 2 * SR as usize];
    x[..2400].copy_from_slice(&sine(800.0, 0.05));
    let v = set(&echo::INFO, &[("time", 0.4), ("repeats", 0.5), ("mix", 0.5)]);
    let mut s = Slot::new(&echo::INFO, SR);
    run(&mut s, true, &v, &vec![0.0; 9600]);
    let o = run(&mut s, true, &v, &x);
    let at = |t: f32| db(&o[0][(t * SR) as usize..(t * SR) as usize + 2400]);
    assert!((at(0.4) - at(0.0)).abs() < 0.1, "at 50 % the first is as loud as the note");
    assert!((at(0.8) - at(0.4) + 6.3).abs() < 0.5 && at(0.2) < -100.0, "{} {}", at(0.8) - at(0.4), at(0.2));
}

#[test]
fn a_longer_echo_time_does_not_bring_back_what_was_heard() {
    let v = |t| set(&echo::INFO, &[("time", t), ("repeats", 0.0), ("mix", 1.0)]);
    let mut s = Slot::new(&echo::INFO, SR);
    run(&mut s, true, &v(0.1), &sine(500.0, 0.5));
    run(&mut s, true, &v(0.1), &vec![0.0; 9600]);
    let o = run(&mut s, true, &v(1.0), &vec![0.0; 96000]);
    assert!(db(&o[0]) < -100.0, "{}", db(&o[0]));
}

#[test]
fn the_eq_turns_the_bass_down_and_leaves_the_rest() {
    let v = set(&eq::INFO, &[("bass", -5.0)]);
    let change = |hz| { let x = sine(hz, 1.0); db(&run(&mut Slot::new(&eq::INFO, SR), true, &v, &x)[0][4800..]) - db(&x[4800..]) };
    println!("{:?}", [40.0, 150.0, 300.0, 1000.0, 5000.0].map(change));
    assert!((change(40.0) + 5.0).abs() < 0.3 && change(5000.0).abs() < 0.1);
}

#[test]
fn the_drive_keeps_the_loudness_adds_harmonics_and_folds_little_back() {
    for x in &sounds(6.0) {
        // brought to a synth's level
        let to = 0.12 / 10f32.powf(db(x) / 20.0);
        let x: Vec<f32> = x.iter().map(|v| v * to).collect();
        for amount in [0.0, 0.4, 0.7, 1.0] {
            let v = set(&drive::INFO, &[("amount", amount), ("tone", 1.0)]);
            let rise = db(&run(&mut Slot::new(&drive::INFO, SR), true, &v, &x)[0][4800..]) - db(&x[4800..]);
            println!("{amount}: {rise:.1} dB");
            assert!(rise.abs() < 6.5, "{amount}: {rise} dB");
        }
    }
    // 3100 Hz driven hard: its harmonics fall on multiples of 100 Hz, those that fold back too, at 48000 - 3100 n
    let x: Vec<f32> = sine(3100.0, 1.0).iter().map(|x| 0.3 * x).collect();
    let v = set(&drive::INFO, &[("amount", 0.6), ("tone", 1.0)]);
    let y = &run(&mut Slot::new(&drive::INFO, SR), true, &v, &x)[0][24000..];
    let at = |hz: f32| {
        let (a, b) = y.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, y)| { let t = TAU * ((hz as f64 * i as f64 / SR as f64) % 1.0) as f32; (a + y * t.sin(), b + y * t.cos()) });
        20.0 * (a.hypot(b) * 2.0 / y.len() as f32).max(1e-9).log10()
    };
    let (note, second, third) = (at(3100.0), at(6200.0), at(9300.0));
    let folded = (9..16).map(|n| at((48000.0 - 3100.0 * n as f32).abs())).fold(f32::MIN, f32::max);
    println!("note {note:.1}, second {second:.1}, third {third:.1}, folded {folded:.1}");
    assert!(third > note - 20.0 && second > note - 45.0 && folded < note - 32.0);
}

#[test]
fn the_drive_starts_without_a_click() {
    for amount in [0.0, 1.0] {
        let v = set(&drive::INFO, &[("amount", amount), ("tone", 1.0)]);
        let y = &run(&mut Slot::new(&drive::INFO, SR), true, &v, &[0.0; 480])[0];
        assert!(y.iter().all(|y| y.abs() < 1e-6), "{amount}");
    }
}

#[test]
fn chorus_makes_a_mono_sound_wide() {
    let x = &sounds(6.0)[1];
    let [l, r] = run(&mut Slot::new(&chorus::INFO, SR), true, &set(&chorus::INFO, &[]), x);
    let dot = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f32>();
    let alike = dot(&l, &r) / (dot(&l, &l) * dot(&r, &r)).sqrt();
    assert!(alike < 0.8, "{alike}");
}

/// At its default mix it is the synths' built-in chorus, only held to the loudness of the dry sound.
#[test]
fn the_classic_sweeps_are_the_built_in_chorus() {
    let x = &sounds(3.0)[1];
    for (i, sweep) in sweeps::SWEEPS.iter().enumerate() {
        let v = set(&sweeps::INFO, &[("sweep", i as f32)]);
        let dry = blend(v[1], 1.0)[0];
        let o = run(&mut Slot::new(&sweeps::INFO, SR), true, &v, x);
        let mut built_in = crate::chorus::Chorus::new(SR);
        // both begin at the sweep: one that glides there stops some thousandths of a sample short, where a step is less than the last digit
        built_in.settle(sweep);
        let off = x.iter().zip(o[0].iter().zip(&o[1])).map(|(x, (l, r))| {
            let (a, b) = built_in.process(*x, *x, Some(sweep));
            (l - dry * a).abs().max((r - dry * b).abs())
        }).skip(SR as usize / 2) // `Chorus` fades itself in
        .fold(0.0, f32::max);
        println!("sweep {i}: {off}");
        assert!(off < 1e-4, "sweep {i} differs by {off}");
    }
}

/// Every setting at the default mix, which the test above for all effects stops short of.
#[test]
fn the_classic_sweeps_keep_the_loudness() {
    for x in &sounds(12.0) {
        for i in 0..3 {
            let o = run(&mut Slot::new(&sweeps::INFO, SR), true, &set(&sweeps::INFO, &[("sweep", i as f32)]), x);
            let rise = [&o[0], &o[1], &sum(&o)].map(|o| db(&o[4 * SR as usize..]) - db(&x[4 * SR as usize..]));
            println!("sweep {i}: left, right and mono {rise:.1?} dB");
            assert!(rise[..2].iter().all(|r| r.abs() < 1.5) && rise[2] > -3.0, "sweep {i}: {rise:?} dB");
        }
    }
}

/// As when a host rewinds and renders again: the first hit must not be drier than the rest.
#[test]
fn made_or_cleared_it_starts_at_its_full_mix() {
    // the phase unit's own sound starts with the dry one's first sample
    for info in [&chorus::INFO, &sweeps::INFO, &echo::INFO, &reverb::INFO] {
        let (mut s, v) = (Slot::new(info, SR), set(info, &[("mix", 1.0)]));
        for time in ["new", "cleared"] {
            let o = run(&mut s, true, &v, &[1.0; 4]);
            assert!(o[0].iter().all(|x| x.abs() < 0.1), "{} {time}: {:?}", info.name, o[0]);
            run(&mut s, true, &v, &sine(100.0, 0.3));
            s.clear();
        }
    }
}

#[test]
fn every_effect_is_run_once() {
    let mut order = ORDER.to_vec();
    order.sort();
    assert!(order.into_iter().eq(0..ALL.len()));
}

/// The phase unit's lowest notch at an even mix, with a tone of this level under it that sets it, read from how far a small click's pitches are turned.
/// The delay it stands for is 12 RC, and the notch lies at tan(15 degrees) / (2 pi RC).
fn phase_delay(sr: f32, delay: f32, follow: f32, level: f32) -> f32 {
    let v = set(&phase::INFO, &[("delay", delay), ("follow", follow), ("mix", 1.0)]);
    let n = sr as usize;
    let tone: Vec<f32> = (0..n).map(|i| level * (TAU * 50.0 * i as f32 / sr).sin()).collect();
    let mut clicked = tone.clone();
    clicked[n - n / 4] += 1e-3;
    let [with, without] = [clicked, tone].map(|x| run(&mut Slot::new(&phase::INFO, sr), true, &v, &x)[0].clone());
    let answer: Vec<f32> = with.iter().zip(&without).map(|(a, b)| 1e3 * (a - b)).skip(n - n / 4).collect();
    // how far each pitch is turned: the lowest notch is where it comes to half a turn
    let turned = |hz: f32| {
        let [mut re, mut im] = [0.0f64; 2];
        for (i, y) in answer.iter().enumerate() {
            let a = std::f64::consts::TAU * hz as f64 * i as f64 / sr as f64;
            (re, im) = (re + *y as f64 * a.cos(), im - *y as f64 * a.sin());
        }
        (re, im)
    };
    let notch = (0..2000).map(|i| 5.0 * 1.0045f32.powi(i)).take_while(|hz| *hz < 0.49 * sr).find(|hz| { let (re, im) = turned(*hz); re < 0.0 && im > 0.0 }).unwrap();
    12.0 * (std::f32::consts::PI / 12.0).tan() / (TAU * notch)
}
#[test]
fn the_phase_units_delay_covers_its_range_and_a_louder_sound_shortens_it() {
    for sr in [44100.0, 48000.0, 96000.0] {
        for s in [phase::NEAR_S, 1.0e-3, 5.0e-3, phase::FAR_S] {
            let d = phase_delay(sr, s, 0.0, 0.0);
            assert!((d / s - 1.0).abs() < 0.025, "{s} at {sr}: {d}");
        }
    }
    let d = [0.0, 0.1, 0.2, 0.6].map(|level| phase_delay(SR, phase::FAR_S, 0.4, level));
    println!("{d:?}");
    assert!((d[0] / phase::FAR_S - 1.0).abs() < 0.025 && d.windows(2).all(|w| w[1] < 0.8 * w[0]), "{d:?}");
}

/// Six stages: three notches at an even mix, at 0.268, 1 and 3.73 times a stage's corner, and nothing beyond, where a plain delay has a comb.
#[test]
fn the_phase_unit_cuts_three_notches() {
    let v = set(&phase::INFO, &[("delay", 4.0e-3), ("follow", 0.0)]);
    let corner = 6.0 / (std::f32::consts::PI * 4.0e-3);
    let level = |hz: f32| { let x = sine(hz, 0.5); db(&run(&mut Slot::new(&phase::INFO, SR), true, &v, &x)[0][9600..]) - db(&x[9600..]) };
    let notches = [0.268, 1.0, 3.73].map(|k| level(k * corner));
    let between = [0.02, 0.577, 1.732, 40.0].map(|k| level(k * corner));
    println!("{notches:.1?} {between:.1?}");
    assert!(notches.iter().all(|d| *d < -20.0) && between.iter().all(|d| *d > -0.5), "{notches:?} {between:?}");
    // alone, every pitch is as loud as it was
    let v = set(&phase::INFO, &[("delay", 4.0e-3), ("follow", 0.0), ("mix", 1.0)]);
    for hz in [50.0, 500.0, 5000.0] {
        let x = sine(hz, 0.5);
        assert!((db(&run(&mut Slot::new(&phase::INFO, SR), true, &v, &x)[0][9600..]) - db(&x[9600..])).abs() < 0.05, "{hz}");
    }
}

/// The data sheet: 1 ms of delay goes in 0.5 ms and takes 10 to come back.
#[test]
fn the_phase_units_delay_shortens_fast_and_grows_slowly() {
    let ms = 1e-3 * SR;
    let time = |from: f32, to: f32| {
        let mut sensors = phase::Sensors::at(from * ms);
        (0..48000).find(|_| (sensors.next(to * ms, 0.12) - to * ms).abs() < 0.02 * ms).unwrap() as f32 / ms
    };
    let [down, up] = [time(1.5, 0.5), time(0.5, 1.5)];
    println!("{down} ms, {up} ms");
    assert!((0.5..1.2).contains(&down) && (9.5..10.7).contains(&up));
}

/// Whatever the knobs and the sound do, it stays finite and bounded, and blocks of another size change nothing.
#[test]
fn the_phase_unit_is_the_same_in_any_blocks_and_never_blows_up() {
    let x = &sounds(4.0)[0];
    for knobs in [&[("fault", 1.0), ("follow", 1.0), ("mix", 1.0)][..], &[("fault", 0.6), ("delay", 0.02)], &[("follow", 0.6)]] {
        let v = set(&phase::INFO, knobs);
        let render = |sizes: &[usize]| {
            let (mut s, mut l, mut r) = (Slot::new(&phase::INFO, SR), x.clone(), x.clone());
            let mut at = 0;
            for n in sizes.iter().cycle() {
                if at >= x.len() { break }
                let end = (at + n).min(x.len());
                s.process(true, &v, &mut l[at..end], &mut r[at..end]);
                at = end;
            }
            l
        };
        let y = render(&[512]);
        assert!(y.iter().all(|y| y.is_finite() && y.abs() < 6.0), "{knobs:?}");
        assert!(render(&[1, 7, 64, 33, 1000]) == y, "{knobs:?}: block sizes matter");
    }
}

/// A struck noise that dies away, as the film's explosions do.
fn hit(sr: f32, seconds: f32) -> Vec<f32> {
    let mut noise = Noise::new(5);
    (0..(seconds * sr) as usize).map(|i| 0.4 * noise.next() * (-(i as f32) / (0.25 * sr)).exp()).collect()
}
/// What the fault adds to a sound: the whistles alone.
fn whistles(sr: f32, fault: f32, x: &[f32]) -> Vec<f32> {
    let of = |fault| run(&mut Slot::new(&phase::INFO, sr), true, &set(&phase::INFO, &[("fault", fault), ("follow", 1.0)]), x)[0].clone();
    of(fault).iter().zip(of(0.0)).map(|(a, b)| a - b).collect()
}
/// How many times it starts after 5 ms or more of nothing.
fn starts(x: &[f32], sr: f32) -> usize {
    let (mut quiet, mut count) = (sr as usize, 0);
    for x in x { if x.abs() > 1e-3 { count += (quiet > (0.005 * sr) as usize) as usize; quiet = 0 } else { quiet += 1 } }
    count
}
#[test]
fn the_phase_units_fault_whistles_as_a_sound_dies_and_not_before() {
    let w = whistles(SR, 1.0, &hit(SR, 1.5));
    let from = w.iter().position(|x| x.abs() > 1e-4).unwrap() as f32 / SR;
    let counts = [0.2, 0.4, 0.7, 1.0].map(|f| starts(&whistles(SR, f, &hit(SR, 1.5)), SR));
    println!("from {from} s; {counts:?} in 1.5 s");
    assert!((0.05..0.3).contains(&from) && counts.windows(2).all(|c| c[0] < c[1]) && (1..6).contains(&counts[0]) && (20..50).contains(&counts[3]));
    // a sound that goes on as loud as it began has none
    assert!(whistles(SR, 1.0, &sine(100.0, 3.0)).iter().all(|x| *x == 0.0));
}

/// The whistles reach 18 kHz. At 96 kHz there is hardly anything above 26, which is what would fold to below 18 at 44.1; and the other rates have the same whistles.
#[test]
fn the_phase_units_whistles_do_not_fold() {
    let all = [44100.0, 48000.0, 96000.0].map(|sr| {
        // a low sine, so that the follower hears nearly the same at every rate
        let x: Vec<f32> = (0..(1.2 * sr) as usize).map(|i| 0.4 * (TAU * 70.0 * i as f32 / sr).sin() * (-(i as f32) / (0.25 * sr)).exp()).collect();
        let w = whistles(sr, 1.0, &x);
        let mut high = w.clone();
        for _ in 0..3 {
            let (mut f, tuned) = (Svf::default(), Tuned::new(26e3f32.min(0.45 * sr), 0.8, sr));
            high.iter_mut().for_each(|x| *x = f.next(*x, &tuned).high);
        }
        (starts(&w, sr), db(&w), db(&high))
    });
    println!("{all:.1?}");
    assert!(all[2].2 < all[2].1 - 33.0 && all.iter().all(|a| a.0.abs_diff(all[0].0) <= 1 && (a.1 - all[0].1).abs() < 0.5), "{all:?}");
}

/// The last whistle is still loud when the sound is gone, 80 dB down. It is closed, not cut, wherever in it that happens. Reported by a review.
#[test]
fn the_phase_units_last_whistle_ends_without_a_step() {
    let last = (0..120).map(|i| {
        let level = 0.1 * 1.02f32.powi(i);
        let mut x: Vec<f32> = sine(200.0, 0.3).iter().map(|x| x * level).collect();
        x.resize(2 * SR as usize, 0.0);
        let w = whistles(SR, 1.0, &x);
        let end = w.iter().rposition(|x| x.abs() > 1e-6 * level).unwrap();
        w[end - 9..=end].iter().fold(0.0f32, |m, x| m.max(x.abs())) / level
    }).fold(0.0, f32::max);
    println!("last 0.2 ms: {last}");
    assert!(last < 1e-4, "{last}");
}

/// The whistles are random, but start over after silence.
#[test]
fn the_phase_units_fault_repeats_itself() {
    let x = &hit(SR, 1.0);
    let v = set(&phase::INFO, &[("fault", 0.8)]);
    let mut s = Slot::new(&phase::INFO, SR);
    let a = run(&mut s, true, &v, x)[0].clone();
    run(&mut s, true, &v, &vec![0.0; 4 * SR as usize]);
    let b = run(&mut s, true, &v, x)[0].clone();
    let most = a.iter().zip(&b).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
    println!("again {most}");
    assert!(most < 1e-4 && whistles(SR, 0.8, x).iter().any(|x| x.abs() > 0.01));
    s.clear();
    assert!(run(&mut s, true, &v, x)[0] == a);
}

fn comp(threshold: f32, share: f32) -> Vec<f32> {
    set(&compressor::INFO, &[("threshold", threshold), ("ratio", share)])
}
/// A sine of so many dB below full scale, long enough for the compressor to settle, and what comes out of it.
fn settled(v: &[f32], below: f32) -> f32 {
    let x: Vec<f32> = sine(1000.0, 1.0).iter().map(|x| x * 10f32.powf(below / 20.0)).collect();
    db(&run(&mut Slot::new(&compressor::INFO, SR), true, v, &x)[0][24000..]) + 3.01
}

#[test]
fn the_compressors_curve_is_straight_with_a_sharp_knee() {
    for (name, share, ratio) in [("1:1", 0.0, 1.0), ("2:1", 0.5, 2.0), ("4:1", 0.75, 4.0), ("10:1", 0.9, 10.0), ("inf:1", 1.0, f32::INFINITY)] {
        let v = comp(-20.0, share);
        let out = [-60.0, -30.0, -21.0, -20.0, -18.0, -10.0, 0.0].map(|x| (x, settled(&v, x)));
        println!("{name}: {out:.2?}");
        for (x, y) in out {
            let want = if x > -20.0 { -20.0 + (x + 20.0) / ratio } else { x };
            assert!((y - want).abs() < 0.15, "{name}: {x} dB came out as {y}, not {want}");
        }
    }
}

/// How long until it has done 63 % of the change, for a sound that jumps this far over the threshold; the model's data sheet gives
/// 15, 5 and 3 ms for 10, 20 and 30 dB.
#[test]
fn the_compressors_attack_is_faster_for_a_bigger_step_and_it_lets_go_at_120_db_a_second() {
    let v = comp(-34.0, 1.0);
    let steps = [10.0, 20.0, 30.0f32].map(|step| {
        let mut c = (compressor::INFO.make)(SR);
        // both sides equal and constant: the level without a wave's ripple
        let mut go = |level: f32, until: &dyn Fn(f32) -> bool| {
            let x = 10f32.powf(level / 20.0) * 0.5f32.sqrt();
            (0..96000).find(|_| { c.run(&v, &mut [x], &mut [x]); until(c.reduction()) }).unwrap() as f32 / SR * 1e3
        };
        go(-34.0, &|cut| cut >= 0.0);
        for _ in 0..48000 { go(-34.0, &|_| true); }
        let attack = go(step - 34.0, &|cut| cut > 0.63 * step);
        for _ in 0..48000 { go(step - 34.0, &|_| true); }
        let release = go(-200.0, &|cut| cut < 1.0);
        (attack, (step - 1.0) / release * 1e3)
    });
    println!("63 % after (ms), and dB a second down: {steps:.1?}");
    for ((attack, release), (low, high)) in steps.into_iter().zip([(14.0, 18.0), (5.0, 8.0), (2.4, 3.6)]) {
        assert!((low..high).contains(&attack) && (release - 120.0).abs() < 3.0, "{steps:?}");
    }
}

#[test]
fn the_compressor_turns_both_sides_down_alike() {
    let loud: Vec<f32> = sine(300.0, 0.5);
    let soft: Vec<f32> = sine(700.0, 0.5).iter().map(|x| 0.01 * x).collect();
    let (mut l, mut r) = (loud.clone(), soft.clone());
    Slot::new(&compressor::INFO, SR).process(true, &comp(-20.0, 0.75), &mut l, &mut r);
    let change = [(&l, &loud), (&r, &soft)].map(|(y, x)| db(&y[12000..]) - db(&x[12000..]));
    println!("{change:.2?}");
    // one side alone has half the power of both: 3 dB less over the threshold
    assert!((change[0] - change[1]).abs() < 0.1 && (change[0] + 0.75 * 16.99).abs() < 0.15, "{change:?}");
}

#[test]
fn the_compressor_is_the_same_in_any_blocks_and_stays_finite() {
    let x = &sounds(1.0)[0];
    for v in [[-40.0, 1.0, 20.0], [0.0, 0.0, -20.0], [-40.0, 0.5, 0.0]] {
        let render = |size: usize| {
            let (mut s, mut l, mut r) = (Slot::new(&compressor::INFO, SR), x.clone(), x.clone());
            l.chunks_mut(size).zip(r.chunks_mut(size)).for_each(|(l, r)| s.process(true, &v, l, r));
            l
        };
        let y = render(512);
        assert!(y.iter().all(|y| y.is_finite()) && y == render(1) && y == render(37), "{v:?}");
        // silence, sound far over full scale, and silence again
        let mut s = Slot::new(&compressor::INFO, SR);
        assert!(run(&mut s, true, &v, &[0.0; 4800])[0].iter().all(|y| *y == 0.0) && s.reduction() == 0.0);
        let huge = run(&mut s, true, &v, &vec![1e4; 4800]);
        assert!(huge[0].iter().all(|y| y.is_finite()), "{v:?}");
        assert!(run(&mut s, true, &v, &vec![0.0; 96000])[0].iter().all(|y| *y == 0.0) && !s.sounding() && s.reduction() == 0.0);
    }
}

#[test]
fn notes_last_as_long_as_the_tempo_says_and_are_halved_until_they_fit() {
    let beats = |name| echo::NOTES.iter().find(|n| n.0 == name).unwrap().1;
    for (note, tempo, s) in [
        ("1/4", 120.0, 0.5), ("1/8D", 120.0, 0.375), ("1/8T", 120.0, 1.0 / 6.0), ("1/1", 60.0, 4.0), ("1/32", 300.0, 0.025),
        // a whole note at 40 lasts 6 s, one at 10 lasts 24 s
        ("1/1", 59.9, 240.0 / 59.9), ("1/1", 40.0, 3.0), ("1/1", 10.0, 3.0), ("1/4", 0.0, 3.75), ("1/4", 1e9, 0.06),
    ] {
        let got = echo::note_s(beats(note), tempo);
        assert!((got - s).abs() < 1e-5, "{note} at {tempo}: {got}, not {s}");
    }
    // projects and patches keep a note by its place: new ones go at the end
    let first = ["1/32", "1/16T", "1/16", "1/8T", "1/16D", "1/8", "1/4T", "1/8D", "1/4", "1/2T", "1/4D", "1/2", "1/2D", "1/1"];
    assert!(echo::NOTES.iter().map(|n| n.0).take(first.len()).eq(first));
}

#[test]
fn a_tempo_that_changes_does_not_click_or_flutter() {
    let x = sine(100.0, 8.0);
    let v = |tempo: f64| set(&echo::INFO, &[("time", echo::note_s(1.0, tempo)), ("repeats", 0.3), ("mix", 1.0)]);
    for (name, tempo) in [
        ("slower bit by bit", &(|t: f64| 120.0 - 7.0 * t) as &dyn Fn(f64) -> f64), ("faster bit by bit", &|t| 120.0 + 7.0 * t),
        ("a jump down", &|t| if t < 4.0 { 120.0 } else { 70.0 }), ("a jump up", &|t| if t < 4.0 { 70.0 } else { 160.0 }),
        ("to and fro", &|t| if (t * 40.0) as i32 % 2 == 0 { 120.0 } else { 121.0 }), ("a stop", &|t| if t < 4.0 { 120.0 } else { 0.0 }),
    ] {
        let mut s = Slot::new(&echo::INFO, SR);
        s.follow(true);
        let (mut l, mut r) = (x.clone(), x.clone());
        for (i, (l, r)) in l.chunks_mut(32).zip(r.chunks_mut(32)).enumerate() { s.process(true, &v(tempo(i as f64 * 32.0 / SR as f64)), l, r) }
        // from past the first echo, whose start is a corner of the sine's own
        let sharp = corner(&l[60000..]);
        println!("{name}: {sharp}");
        assert!(sharp < 0.002, "{name}: {sharp}");
    }
}

/// The softest 10 ms of the echoes of a sound at 0 dB in a song that slows down, told of its tempo every so many samples.
fn softest(x: &[f32], beats: f64, tempo: impl Fn(f64) -> f64, every: usize) -> f32 {
    let mut s = Slot::new(&echo::INFO, SR);
    s.follow(true);
    let (mut l, mut r) = (x.to_vec(), x.to_vec());
    for (i, (l, r)) in l.chunks_mut(every).zip(r.chunks_mut(every)).enumerate() {
        let time = echo::note_s(beats, tempo((i * every) as f64 / SR as f64));
        s.process(true, &set(&echo::INFO, &[("time", time), ("repeats", 0.0), ("mix", 1.0)]), l, r);
    }
    l[144000..].chunks_exact(480).map(db).fold(0.0, f32::min)
}
#[test]
fn echoes_do_not_flutter_while_a_song_slows_down() {
    let gentle = softest(&sine(100.0, 8.0), 1.0, |t| 120.0 - 2.0 * t, 32) + 3.01;
    // a host that tells the tempo only every 85 ms moves a whole note by up to 30 ms at a time. In noise the fade between two such
    // delays dips by 3 dB; echoes dropped as already heard would go silent
    let mut n = Noise::new(3);
    let noise: Vec<f32> = (0..6 * SR as usize).map(|_| n.next()).collect();
    let coarse = softest(&noise, 4.0, |t| 110.0 - 7.0 * t, 4096) - db(&noise);
    println!("softest {gentle:.2} and {coarse:.2} dB");
    assert!(gentle > -0.5 && coarse > -4.5, "{gentle} {coarse}");
}

/// Short notes with rests between them, and the same with a hiss at -109 dB that keeps the effect awake: what turns in it is as far on at every note.
#[test]
fn sweeps_go_on_through_rests() {
    // the pitch shifter has no sweep: where it splices depends on when it last woke, and that is no standard to hold it to
    // The sample-and-hold filter is tried with its usual knobs, where no clock runs; the one it has for the other mode still stops
    for info in every().filter(|i| i.id != "pitch") {
        for gap in [0.4, 3.1] {
            let v = set(info, &[]);
            let note: Vec<f32> = sine(330.0, 0.2).iter().zip(sine(1210.0, 0.2)).map(|(a, b)| 0.1 * (a + b)).collect();
            let rest = (gap * SR) as usize;
            let (mut slot, mut awake, mut hiss) = (Slot::new(info, SR), Slot::new(info, SR), Noise::new(5));
            let (mut off, mut all, mut rested) = (0.0f64, 0.0f64, 0);
            for i in 0..8 {
                let [a, b] = [(&mut slot, 0.0), (&mut awake, 1.0)].map(|(s, loud)| {
                    let y = run(s, true, &v, &note);
                    if loud == 0.0 {
                        run(s, true, &v, &vec![0.0; rest]);
                        rested += !s.sounding() as usize;
                    } else {
                        let x: Vec<f32> = (0..rest).map(|_| 5e-6 * hiss.next()).collect();
                        run(s, true, &v, &x);
                    }
                    y
                });
                // the first note comes before any rest
                if i > 0 {
                    for (a, b) in a.iter().flatten().zip(b.iter().flatten()) { (off, all) = (off + (a - b).powi(2) as f64, all + b.powi(2) as f64) }
                }
            }
            let off = 10.0 * (off / all).max(1e-20).log10();
            println!("{}, {gap} s between notes: {off:.0} dB, rested {rested} times of 8", info.id);
            assert!(off < -30.0, "{}: {off}", info.name);
        }
    }
}

#[test]
#[ignore = "prints how long it takes"]
fn what_resting_costs() {
    for info in every() {
        let (mut s, v) = (Slot::new(info, SR), set(info, &[]));
        let (mut l, mut r) = ([0.0; 256], [0.0; 256]);
        // to rest, for which a compressor wants half a minute
        for i in 0..(60.0 * SR) as usize / 256 { if i == 0 || s.sounding() { s.process(true, &v, &mut l, &mut r); (l, r) = ([0.0; 256], [0.0; 256]) } }
        assert!(!s.sounding(), "{}", info.name);
        let best = (0..20).map(|_| {
            let from = std::time::Instant::now();
            for _ in 0..188 { s.process(true, &v, &mut l, &mut r) }
            from.elapsed().as_secs_f64() / (188.0 * 256.0 / SR as f64)
        }).fold(1.0, f64::min);
        println!("{}: {:.3} % of a core at rest", info.id, 100.0 * best);
    }
}
/// What the manuals of the three say: the sound comes some samples late at 44.1 and 48 kHz and hardly at 96, so half of it with half of the dry sound, as loud, loses treble.
#[test]
fn a_dry_half_takes_treble_off_what_comes_late() {
    for info in [&shunt::INFO, &threefold::INFO, &variable::INFO] {
        for rate in [44.1e3, 48e3, 96e3_f64] {
            let lost = [1e3, 5e3, 10e3].map(|hz| {
                // too soft to be turned down
                let x: Vec<f32> = (0..rate as usize / 2).map(|i| (0.003 * (std::f64::consts::TAU * hz * i as f64 / rate).sin()) as f32).collect();
                let y = { let (mut l, mut r) = (x.clone(), x.clone()); let (mut s, v) = (Slot::new(info, rate as f32), set(info, &[])); l.chunks_mut(100).zip(r.chunks_mut(100)).for_each(|(l, r)| s.process(true, &v, l, r)); l };
                let (mut re, mut im) = (0.0, 0.0);
                for i in x.len() / 2..x.len() { let w = std::f64::consts::TAU * hz * i as f64 / rate; re += y[i] as f64 * w.sin(); im += y[i] as f64 * w.cos() }
                let angle = f64::atan2(im, re);
                (-angle.to_degrees(), 20.0 * (angle / 2.0).cos().abs().log10())
            });
            println!("{} at {rate}: late by {:.2} samples at 1 kHz; the angle and the dB lost at 1, 5 and 10 kHz {lost:.1?}", info.name, lost[0].0 / 360.0 * rate / 1e3);
        }
    }
}
