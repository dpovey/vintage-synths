use super::*;
use std::f64::consts::TAU;
use synth_dsp::bench::{self, Job, code_is_current_for};

#[test]
fn the_code_is_that_of_the_circuits() {
    // the same code serves each of a kind, and the slow steps of `Paced`
    macro_rules! current { ($($name:literal $from:literal $make:expr;)*) => { $(code_is_current_for(concat!(env!("CARGO_MANIFEST_DIR"), "/src/kit/code/", $name, ".rs"), $from, $make.map(|m| move |sr| m(sr).steps));)* } }
    use gates::{Gate as G, gate, trimmed};
    current! {
        "bass" "../struck.rs" [struck::bass];
        "conga" "../struck.rs" [struck::conga];
        "small_bongo" "../struck.rs" [struck::small_bongo];
        "large_bongo" "../struck.rs" [struck::large_bongo];
        "claves" "../struck.rs" [struck::claves];
        "rim" "../struck.rs" [struck::rim];
        "cow_bell" "../struck.rs" [struck::cow_bell];
        "gate" "../gates.rs" [G::Cymbal2, G::Quijada].map(|k| move |sr| gate(sr, k));
        "gate_cymbal" "../gates.rs" [|sr| gate(sr, G::Cymbal1)];
        "gate_hat" "../gates.rs" [|sr| trimmed(sr, G::Hat)];
        "gate_snare" "../gates.rs" [G::Snare1, G::Snare2].map(|k| move |sr| trimmed(sr, k));
        "gate_tambourine" "../gates.rs" [|sr| trimmed(sr, G::Tambourine)];
        "quijada" "../scrapes.rs" [scrapes::quijada];
        "guiro" "../scrapes.rs" [scrapes::guiro];
        "amplifier" "../amp.rs" [amp::amplifier];
        "hiss" "../amp.rs" [amp::hiss];
        "noises" "../noises.rs" [noises::noises];
    }
}

/// Everything up, BALANCE and the trimmers in the middle and PRE GAIN at a tenth, as the script has it.
const ALL_UP: [f32; KNOBS] = { let mut k = [1.0; KNOBS]; k[0] = 0.5; let mut i = 5; while i < 15 { k[i] = 0.5; i += 1 } k[15] = 0.1; k };
/// Volts at the preamplifier's output, before VOLUME.
fn out(y: f32) -> f64 { y as f64 / amp::volume(1.0)[1] }
impl Kit {
    /// Solved as if it sounded, without a stroke.
    fn wake(&mut self, d: Drum) {
        (self.copies[0].life[d as usize], self.copies[0].sounds[own(d)].awake) = (Life { awake: true, quiet: 0, top: 0.0, age: 0, moved: false }, true);
        self.awake = true;
    }
    /// The quijada swings until its stroke comes `since` samples after its right collector fell.
    fn swings(&mut self, since: usize) {
        for _ in 0..2 {
            let mut was = 0.0;
            loop {
                self.wake(Drum::Quijada);
                self.next(&ALL_UP);
                if self.edges < 1.0 && was >= 1.0 { break }
                was = self.edges;
            }
        }
        for _ in 1..since { self.wake(Drum::Quijada); self.next(&ALL_UP); }
    }
}
/// One stroke for `scripts/drumk66_circuits.py`, after `before` samples. Without the script this does nothing.
#[test]
fn plays_for_a_script() {
    bench::play(|job: &Job| {
        let mut kit = Kit::new(job.rate as f32);
        let (d, before, length, since) = (Drum::ALL[job.knob("voice") as usize], job.knob("before") as usize, job.knob("length"), job.knob("since") as usize);
        // with its own noise if that is asked for, which is then what is heard
        let own = job.knob("hiss") > 0.0;
        let knobs = { let mut k = ALL_UP; k[14] = job.knob("speed") as f32; k };
        kit.tone = (!own).then_some(0.0);
        if since > 0 { kit.swings(since) }
        let mut i = 0;
        move |x| {
            // the swings have been counted up to the stroke
            if since > 0 && i < before { i += 1; return 0.0 }
            if !own { kit.tone = Some(x) }
            if i == before { kit.hit(d, length, 1.0) }
            i += 1;
            if i <= before { kit.wake(d) }
            out(kit.next(&knobs))
        }
    });
}

/// Volts at the preamplifier's output that ngspice has at every n-th sample of 192 kHz, from the drawing typed on its own (`scripts/drumk66_circuits.py numbers`). Each line begins with the voice's
/// name and number, a tone's volts and hertz in place of the noise, where in a swing of the quijada its stroke comes, and n.
const NGSPICE: &str = include_str!("ngspice.txt");
/// What may differ, and how much louder or softer all of it and its middle third may be, in decibels: just more than what does. ngspice's transistors have a little capacitance and ours don't, so
/// all strokes come 16 microseconds earlier here, which is much of a wave for the high ones. Quijada and guiro can't be laid wave on wave: a scrape that comes a quarter of a
/// millisecond off is another wave as loud (notes/drum-k66.md).
fn most(name: &str) -> (f64, f64, f64) {
    match name {
        "bass" => (-28.5, 0.25, 0.75),
        "snare1" | "snare2" => (-18.0, 1.1, 1.3),
        "rim" => (-21.0, 0.1, 1.7),
        "hat" => (-19.5, 0.95, 3.6),
        "cymbal1" | "cymbal2" => (-24.0, 0.15, 0.55),
        "cowbell" => (-9.2, 0.25, 0.25),
        "conga" | "large" => (-26.0, 0.15, 0.2),
        "small" => (-21.0, 0.2, 0.2),
        "claves" => (-11.5, 0.35, 0.55),
        "quijada" => (1.0, 0.55, 0.3),
        "guiro" => (2.5, 0.35, 0.2),
        "tambourine" => (-20.8, 0.4, 0.6),
        _ => panic!("{name}"),
    }
}
#[test]
fn every_voice_is_its_drawing_in_ngspice() {
    let (sr, before, mut wrong) = (192e3, 3840, Vec::new());
    for line in NGSPICE.lines() {
        let (head, volts) = line.split_once(": ").unwrap();
        let want: Vec<f64> = volts.split(' ').map(|x| x.parse().unwrap()).collect();
        let mut words = head.split(' ');
        let name = words.next().unwrap();
        let k: Vec<f64> = words.map(|w| w.parse().unwrap()).collect();
        let (d, size, hz, since, each) = (Drum::ALL[k[0] as usize], k[1], k[2], k[3] as usize, k[4] as usize);
        let mut kit = Kit::new(sr as f32);
        kit.tone = Some(0.0);
        let before = if since > 0 { kit.swings(since); 0 } else { before };
        let got: Vec<f64> = (0..before + each * want.len()).map(|i| {
            kit.tone = Some(size * (TAU * hz * i as f64 / sr).sin());
            if i == before { kit.hit(d, if d == Drum::Guiro { 0.1 } else { 0.005 }, 1.0) }
            if i < before { kit.wake(d) }
            out(kit.next(&ALL_UP))
        }).skip(before).step_by(each).collect();
        let sum = |x: &mut dyn Iterator<Item = f64>| x.map(|x| x * x).sum::<f64>();
        let all = sum(&mut want.iter().copied());
        let far = 10.0 * (sum(&mut got.iter().zip(&want).map(|(a, b)| a - b)) / all).log10();
        let loud = 10.0 * (sum(&mut got.iter().copied()) / all).log10();
        // its middle third says how fast it dies away, as far as that is heard: 40 dB below the whole doesn't count
        let ends = |x: &[f64]| sum(&mut x[x.len() / 3..2 * x.len() / 3].iter().copied()) + 1e-4 * all;
        let end = 10.0 * (ends(&got) / ends(&want)).log10();
        println!("NGSPICE {name}: what differs is {far:.1} dB, louder by {loud:.2} dB, in the middle third by {end:.2}");
        let (apart, louder, middle) = most(name);
        if far > apart || loud.abs() > louder || end.abs() > middle { wrong.push(name.to_string()) }
        assert!(kit.missed().is_empty(), "{name}: {:?}", kit.missed());
    }
    assert!(NGSPICE.lines().count() == DRUMS && wrong.is_empty(), "{wrong:?}");
}
/// What the circuit with the quijada's tone pot sees at rest is what that swings about.
#[test]
fn the_quijada_rests_at_what_its_collector_has_on_average() {
    let sr = 96e3;
    let mut q = Quijada::new(sr);
    for pitch in [0.0, 0.5, 1.0] {
        let all: Vec<f64> = (0..(1.5 * sr) as usize).map(|_| q.next(pitch)).skip(sr as usize / 2).collect();
        let mean = all.iter().sum::<f64>() / all.len() as f64;
        let falls = all.windows(2).filter(|w| w[0] >= 0.3 && w[1] < 0.3).count();
        println!("with its speed at {pitch} it has {mean:.2} V on average and swings {falls} times in a second");
        if pitch == 0.5 { assert!((mean / EDGES - 1.0).abs() < 0.1) }
        assert!((8..120).contains(&falls));
    }
    assert_eq!(q.missed(), 0);
}
/// The noise has the volts that its comment promises, at any rate.
#[test]
fn the_hiss_is_as_loud_at_any_rate() {
    for sr in [88.2e3, 96e3, 192e3, 384e3] {
        let mut h = Hiss::new(sr);
        // one pole at 20 kHz, which passes noise as wide as 31 kHz
        let (mut low, turn, mut sum) = (0.0, 1.0 - (-TAU * 20e3 / sr).exp(), 0.0);
        let n = sr as usize;
        for _ in 0..n { low += (h.next(0.5) - low) * turn; sum += low * low }
        let rms = (sum / n as f64).sqrt();
        println!("HISS {sr} Hz: {:.1} mV", 1e3 * rms);
        assert!((0.040..0.062).contains(&rms) && h.missed() == 0);
    }
}

/// Noise far beyond its volts, down to a microvolt, and knobs that jump: the solver has an answer each time.
#[test]
fn nothing_upsets_the_circuits() {
    for sr in [44100.0, 96e3, 192e3] {
        for volts in [None, Some(1e-6), Some(30.0)] {
            let mut kit = Kit::new(sr as f32);
            let mut k = ALL_UP;
            let mut seed = 1u32;
            let mut dice = move || { seed = seed.wrapping_mul(1664525).wrapping_add(1013904223); seed >> 16 };
            for i in 0..(sr * 0.8) as usize {
                if i % 400 == 0 { for k in &mut k { *k = [0.0, 1.0, 0.2, 0.7][dice() as usize % 4] } }
                if dice() % 900 == 0 { kit.hit(Drum::ALL[dice() as usize % DRUMS], dice() as f64 / 65536.0 * 0.1, dice() as f32 / 65535.0) }
                kit.tone = volts.map(|v| if (i / 7) % 2 == 0 { v } else { -v });
                let y = kit.next(&k);
                assert!(y.is_finite() && y.abs() < 20.0, "{y} at {i}");
            }
            assert!(kit.missed().is_empty(), "{sr} Hz with {volts:?}: {:?}", kit.missed());
        }
    }
}
/// Strokes of any strength and length, each after any other and at any moment, at the lowest and the highest rate there is.
#[test]
fn any_stroke_can_follow_any_other() {
    for sr in [16e3f64, 96e3, 768e3] {
        let mut kit = Kit::new(sr as f32);
        let mut seed = 77u32;
        let mut dice = move || { seed = seed.wrapping_mul(1664525).wrapping_add(1013904223); seed >> 16 };
        let mut wait = 0;
        for _ in 0..(sr.min(2e5) * 1.5) as usize {
            if wait == 0 {
                wait = 1 + dice() as usize % [300, 1500, 9000][dice() as usize % 3];
                kit.hit(Drum::ALL[dice() as usize % DRUMS], dice() as f64 / 65536.0 * [0.001, 0.03, 0.3][dice() as usize % 3], if dice() & 3 == 0 { 1.0 } else { dice() as f32 / 65535.0 });
                match dice() % 40 { 0 => kit.silence(), 1 => kit.settle(), _ => {} }
            }
            wait -= 1;
            kit.next(&ALL_UP);
        }
        assert!(kit.missed().is_empty(), "{sr} Hz: {:?}", kit.missed());
    }
}
#[test]
fn without_a_stroke_there_is_nothing_and_after_one_it_falls_silent() {
    let mut kit = Kit::new(96e3);
    for _ in 0..9600 { assert_eq!(kit.next(&ALL_UP), 0.0) }
    for d in Drum::ALL {
        kit.hit(d, 0.005, 1.0);
        let n = (0..96e3 as usize * 8).take_while(|_| { kit.next(&ALL_UP); kit.awake() }).count();
        println!("{d:?} rests after {:.2} s", n as f64 / 96e3);
        assert!(!kit.awake(), "{d:?}");
    }
}
/// One made from another's copy is as one made alone, and each rate has its own.
#[test]
fn copies_are_fresh() {
    bench::copies_are_fresh(&[88.2e3, 96e3, 192e3], Kit::made, Kit::new, |kit| {
        (0..3000 * DRUMS).map(|i| {
            if i % 3000 == 0 { kit.hit(Drum::ALL[i / 3000], 0.005, 1.0) }
            kit.next(&ALL_UP)
        }).collect()
    });
}

/// Power from 40 Hz to 20 kHz by thirds of an octave.
fn thirds(y: &[f64], sr: f64) -> Vec<f64> {
    fn fft(x: &mut Vec<(f64, f64)>) {
        let n = x.len();
        if n == 1 { return }
        let [mut a, mut b] = [0, 1].map(|i| x.iter().skip(i).step_by(2).copied().collect::<Vec<_>>());
        fft(&mut a);
        fft(&mut b);
        for k in 0..n / 2 {
            let (sin, cos) = (-TAU * k as f64 / n as f64).sin_cos();
            let t = (b[k].0 * cos - b[k].1 * sin, b[k].0 * sin + b[k].1 * cos);
            (x[k], x[k + n / 2]) = ((a[k].0 + t.0, a[k].1 + t.1), (a[k].0 - t.0, a[k].1 - t.1));
        }
    }
    let n = y.len();
    assert!(n.is_power_of_two());
    let mut x: Vec<_> = y.iter().enumerate().map(|(i, y)| (y * (0.5 - 0.5 * (TAU * i as f64 / n as f64).cos()), 0.0)).collect();
    fft(&mut x);
    let mut all = vec![1e-30; 28];
    for (k, (re, im)) in x[1..n / 2].iter().enumerate() {
        let band = ((k + 1) as f64 * sr / n as f64 / 40.0).log2() * 3.0;
        if (0.0..27.0).contains(&band) { all[band as usize] += (re * re + im * im) / (n as f64 * n as f64) }
    }
    all
}
/// What the steps' size and folding do: each voice as the plug-in solves it (96 kHz, 192 with FINE) against four times as fine, in every third of an octave within 25 dB of the loudest. What
/// folds about half the rate comes back into one of those and so is in the difference too. The noise is a tone that the voice lets through.
#[test]
fn finer_steps_come_closer() {
    const LENGTH: usize = 1 << 14;
    let heard = |d: Drum, times: usize| {
        let hz = match d { Drum::Snare1 | Drum::Snare2 => 3000.0, Drum::Hat => 8000.0, Drum::Tambourine => 4600.0, _ => 6000.0 };
        let sr = 96e3 * times as f64;
        let mut kit = Kit::new(sr as f32);
        let (before, mut all) = ((0.005 * sr) as usize, Vec::with_capacity(LENGTH * times));
        for i in 0..before + LENGTH * times {
            kit.tone = Some(0.1 * (TAU * hz * i as f64 / sr).sin());
            if i == before { kit.hit(d, 0.02, 1.0) }
            if i < before { kit.wake(d) }
            let y = out(kit.next(&ALL_UP));
            if i >= before { all.push(y) }
        }
        thirds(&all, sr)
    };
    let mut wrong = vec![];
    for d in Drum::ALL {
        let finest = heard(d, 4);
        let top = finest.iter().fold(0.0f64, |a, x| a.max(*x));
        let [plain, fine] = [1, 2].map(|t| heard(d, t).iter().zip(&finest).filter(|(_, f)| **f > 3e-3 * top).map(|(a, f)| 10.0 * (a / f).log10()).fold(0.0f64, |a, x| if x.abs() > a.abs() { x } else { a }));
        println!("STEPS {d:?}: {plain:.2} dB at most, fine {fine:.2}");
        if plain.abs() > 1.0 || fine.abs() > 0.25 { wrong.push(d) }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}
/// Struck from rest, as the plug-in does, a voice is as one whose circuits have long been running.
#[test]
fn from_rest_a_stroke_is_as_from_an_awake_voice() {
    let (sr, mut wrong) = (96e3, vec![]);
    // where in its swing the quijada is struck is another thing each time
    for d in Drum::ALL.into_iter().filter(|d| *d != Drum::Quijada) {
        let strike = |before: usize| -> Vec<f64> {
            let mut kit = Kit::new(sr as f32);
            (0..before + 9600).map(|i| {
                kit.tone = Some(0.02 * (TAU * 5000.0 * (i as f64 - before as f64) / sr).sin());
                if i < before { kit.wake(d) }
                if i == before { kit.hit(d, 0.05, 1.0) }
                out(kit.next(&ALL_UP))
            }).skip(before).collect()
        };
        let (cold, warm) = (strike(0), strike(48000));
        let all: f64 = warm.iter().map(|x| x * x).sum();
        let far = 10.0 * (cold.iter().zip(&warm).map(|(a, b)| (a - b).powi(2)).sum::<f64>() / all).log10();
        let loud = 10.0 * (cold.iter().map(|x| x * x).sum::<f64>() / all).log10();
        println!("REST {d:?}: what differs is {far:.1} dB of the whole, louder by {loud:.2} dB");
        if loud.abs() > 0.3 { wrong.push(d) }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}
/// The same with the noise itself, which has other volts standing beside it at each place of its trimmer.
#[test]
fn from_rest_the_noise_is_as_from_an_awake_voice() {
    let (sr, before, mut wrong) = (96e3, 48000, vec![]);
    for noise in [0.0, 0.25, 0.6, 0.75, 1.0] {
        let mut k = ALL_UP;
        k[11] = noise;
        for d in GATED.into_iter().filter(|d| *d != Drum::Quijada) {
            let strike = |awake: bool| -> Vec<f64> {
                let mut kit = Kit::new(sr);
                for _ in 0..before {
                    // the same noise comes after it either way
                    if awake { kit.wake(d); kit.next(&k); } else { kit.hiss.next(noise as f64); }
                }
                kit.hit(d, 0.005, 1.0);
                (0..9600).map(|_| out(kit.next(&k))).collect()
            };
            let (cold, warm) = (strike(false), strike(true));
            let sum = |y: &[f64]| y.iter().map(|x| x * x).sum::<f64>();
            let peak = |y: &[f64]| y.iter().fold(0.0f64, |a, x| a.max(x.abs()));
            let loud = 10.0 * (sum(&cold) / sum(&warm)).log10();
            println!("REST NOISE {noise} {d:?}: louder by {loud:.2} dB, peaks {:.3} and {:.3} V", peak(&cold), peak(&warm));
            if loud.abs() > 0.5 || (20.0 * (peak(&cold) / peak(&warm)).log10()).abs() > 2.0 { wrong.push((noise, d)) }
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}
/// A kit whose noise has never run at the trimmer's place: a new one, one that fell asleep with NOISE elsewhere, and one that was reset. Each has the same noise in its stroke.
#[test]
fn a_cold_kit_has_the_same_noise() {
    let (sr, mut wrong) = (96e3, vec![]);
    for noise in [0.0f32, 0.1, 0.25, 0.75, 1.0] {
        let (mut here, mut elsewhere) = (ALL_UP, ALL_UP);
        (here[11], elsewhere[11]) = (noise, 1.0 - noise);
        for d in GATED.into_iter().filter(|d| *d != Drum::Quijada) {
            let before = 30000;
            // its power and its peak
            let strike = |mut kit: Kit| {
                kit.hiss.skip(before);
                kit.hit(d, 0.005, 1.0);
                (0..9600).map(|_| out(kit.next(&here))).fold((0.0, 0.0f64), |(s, p), y| (s + y * y, p.max(y.abs())))
            };
            let mut awake = Kit::new(sr);
            for _ in 0..before { awake.wake(d); awake.next(&here); }
            let mut slept = Kit::new(sr);
            slept.hit(d, 0.005, 1.0);
            for _ in 0..400_000 { if slept.awake() { slept.next(&elsewhere); } }
            assert!(!slept.awake(), "{d:?} still sounds");
            let mut reset = Kit::new(sr);
            reset.hit(d, 0.005, 1.0);
            for _ in 0..5000 { reset.next(&elsewhere); }
            reset.settle();
            let warm = strike(awake);
            for (name, kit) in [("new", Kit::new(sr)), ("slept", slept), ("reset", reset)] {
                let cold = strike(kit);
                let (loud, peak) = (10.0 * (cold.0 / warm.0).log10(), 20.0 * (cold.1 / warm.1).log10());
                println!("COLD {noise} {d:?} {name}: louder by {loud:.2} dB, its peak by {peak:.2}");
                if loud.abs() > 0.5 || peak.abs() > 2.0 { wrong.push((noise, d, name)) }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}
/// Nothing but noise comes out of its amplifier, wherever its trimmer is and while that moves.
#[test]
fn the_hiss_stands_at_nothing() {
    let sr = 96e3;
    let mut h = Hiss::new(sr);
    let mut most = 0.0f64;
    for (from, to) in [(0.5, 0.5), (0.0, 0.0), (0.01, 0.01), (0.37, 0.37), (1.0, 1.0), (1.0, 0.0), (0.0, 1.0)] {
        // a jump of the trimmer moves the charge before the amplifier too, which takes its time
        for _ in 0..(0.5 * sr) as usize { h.next(from); }
        let n = (0.2 * sr) as usize;
        let mean = (0..n).map(|i| h.next(from + (to - from) * i as f64 / n as f64)).sum::<f64>() / n as f64;
        println!("HISS from {from} to {to}: {:.2} mV stand there", 1e3 * mean);
        most = most.max(mean.abs());
    }
    assert!(most < 5e-3 && h.missed() == 0, "{most}");
}
/// Each trimmer moves its own voice, the right way, and no other; and VOLUME has its taper.
#[test]
fn every_trimmer_is_wired_to_its_voice() {
    let sr = 96e3;
    let play = |d: Drum, knob: usize, at: f32| -> Vec<f64> {
        let (mut kit, mut k) = (Kit::new(sr), ALL_UP);
        k[knob] = at;
        kit.hit(d, 0.3, 1.0);
        (0..28800).map(|_| out(kit.next(&k))).collect()
    };
    let sum = |y: &[f64]| y.iter().map(|x| x * x).sum::<f64>();
    let up = |d: Drum, knob: usize| 10.0 * (sum(&play(d, knob, 0.8)) / sum(&play(d, knob, 0.2))).log10();
    let own = [(5, Drum::Cymbal1), (6, Drum::Cymbal2), (7, Drum::Hat), (8, Drum::Snare1), (9, Drum::Snare2), (10, Drum::Tambourine)];
    for (knob, of) in own {
        let all = GATED.map(|d| (d, up(d, knob)));
        println!("TRIMMER of {of:?} from 0.2 to 0.8: {all:.1?} dB");
        assert!(all.iter().all(|(d, x)| if *d == of { *x > 1.0 } else { x.abs() < 0.1 }), "{of:?}: {all:?}");
    }
    let noise = GATED.map(|d| up(d, 11));
    println!("NOISE: {noise:.1?} dB");
    assert!(noise[..6].iter().all(|x| *x > 1.5));
    println!("QUIJADA TONE: {:.1} dB, PREAMP: {:.1} dB", up(Drum::Quijada, 13), up(Drum::Bass, 15));
    assert!(up(Drum::Quijada, 13) > 1.0 && up(Drum::Bass, 15) > 3.0);
    // scrapes: how often its loudness goes up through a third of its most
    let scrapes = |d: Drum, knob: usize, at: f32| {
        let y = play(d, knob, at);
        let e: Vec<f64> = y.chunks(96).map(|c| c.iter().fold(0.0f64, |a, x| a.max(x.abs()))).collect();
        let most = e.iter().fold(0.0f64, |a, x| a.max(*x));
        e.windows(3).filter(|w| w[0] < 0.2 * most && w[2] > 0.2 * most && w[1] <= w[2]).count()
    };
    let swings = |at: f64| {
        let mut q = Quijada::new(sr as f64);
        let all: Vec<f64> = (0..2 * sr as usize).map(|_| q.next(at)).collect();
        all.windows(2).filter(|w| w[0] >= 0.3 && w[1] < 0.3).count()
    };
    let guiro = [0.2, 0.8].map(|at| scrapes(Drum::Guiro, 14, at));
    let quijada = [0.2, 0.8].map(|at| scrapes(Drum::Quijada, 12, at));
    println!("SPEED: the guiro scrapes {guiro:?} times, the quijada {quijada:?}, and swings {:?}", [0.2, 0.8].map(swings));
    assert!(guiro[1] > guiro[0] && quijada[1] > quijada[0]);
    let volume = [0.25, 0.5, 0.75, 1.0].map(|at| amp::volume(at)[1]);
    println!("VOLUME: {volume:.3?}");
    assert!(volume[1] < 0.3 && volume[3] > 0.9);
}
/// What ngspice has for the next test, from the same drawing (`scripts/drumk66_circuits.py bus`).
const NGSPICE_BUS: [[f64; 6]; 3] = [[71.33, 49.72, 42.56, 35.48, 33.79, 32.23], [79.93, 53.25, 43.29, 29.35, 21.7, 19.19], [109.37, 76.73, 66.53, 56.53, 54.0, 50.62]];
/// How much comes out for a small current into CT, BT and the bus, in kilohms, with everything as the other tests have it.
#[test]
fn the_bus_and_its_amplifier_are_as_loud_at_each_pitch() {
    let sr = 192e3;
    for (way, name) in ["CT", "BT", "bus"].into_iter().enumerate() {
        let all = [63.0, 200.0, 400.0, 1000.0, 3000.0, 8000.0].map(|hz: f64| {
            let (mut amp, s) = (Amp::new(sr), Set::new(&ALL_UP));
            let (mut c, mut i) = (0.0, 0.0);
            let n = (sr / hz * (hz / 20.0).ceil()).round() as usize;
            for k in 0..5 * n {
                let (sin, cos) = (TAU * hz * k as f64 / sr).sin_cos();
                let mut x = [0.0; 3];
                x[way] = 1e-7 * sin;
                let y = amp.next(x, s.balance, s.gain, s.volume, &s.sliders) / s.volume[1];
                if k >= 4 * n { c += y * cos; i += y * sin }
            }
            2.0 * c.hypot(i) / n as f64 / 1e-7 / 1e3
        });
        println!("BUS {name}: {all:.2?}");
        let apart = all.iter().zip(NGSPICE_BUS[way]).map(|(a, b)| 20.0 * (a / b).log10().abs()).fold(0.0, f64::max);
        assert!(apart < 0.4, "{name}: {apart:.2} dB");
    }
}
/// The circuits forget what is a little off, as Korg's do: with the noise a billionth louder, a stroke stays the same, alone and with others, wherever the trimmers are. Otherwise each kind of
/// computer plays another sound.
#[test]
fn a_last_digit_does_not_grow() {
    use Drum::*;
    let mut dice = { let mut s = 777u64; move || { s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (s >> 33) as f64 / (1u64 << 31) as f64 } };
    // sixty tones, which are the same noise at each rate
    let tones: Vec<(f64, f64)> = (0..60).map(|_| (200.0 + 19800.0 * dice(), TAU * dice())).collect();
    let all: Vec<Vec<Drum>> = GATED.iter().map(|d| vec![*d]).chain([vec![Cymbal1, Quijada], vec![Cymbal2, Quijada], vec![Snare1, Snare2, Tambourine], GATED.to_vec()]).collect();
    let wrong: Vec<String> = std::thread::scope(|s| {
        let each: Vec<_> = [88.2e3f32, 96e3, 192e3].into_iter().map(|sr| {
            let (tones, all) = (&tones, &all);
            s.spawn(move || {
                let n = (0.1 * sr) as usize;
                let noise: Vec<f64> = (0..n).map(|i| tones.iter().map(|(f, p)| (TAU * f * i as f64 / sr as f64 + p).sin()).sum::<f64>() / 30f64.sqrt()).collect();
                let mut wrong = vec![];
                for who in all {
                    let mut worst = (-999.0f64, String::new());
                    for (trims, tone, loud) in [(0.5, 0.5, 0.045), (1.0, 0.0, 0.045), (0.5, 0.0, 0.15), (0.0, 0.0, 0.045), (1.0, 1.0, 0.15), (0.5, 0.5, 0.008)] {
                        let mut k = ALL_UP;
                        for i in 5..11 { k[i] = trims }
                        k[13] = tone;
                        let play = |more: f64| -> Vec<f64> {
                            let mut kit = Kit::new(sr);
                            (0..n).map(|i| {
                                if i == 0 || i == n / 3 { for d in who { kit.hit(*d, 0.005, 1.0) } }
                                // no noise reaches the quijada alone: with others it does, by the diodes that all stand on
                                kit.tone = Some(noise[i] * loud * (1.0 + more));
                                out(kit.next(&k))
                            }).collect()
                        };
                        let (a, b) = (play(0.0), play(1e-9));
                        let (most, off) = a.iter().zip(&b).fold((0.0f64, 0.0f64), |(m, o), (x, y)| (m.max(x.abs()), o.max((x - y).abs())));
                        let off = 20.0 * (off / most + 1e-30).log10();
                        if off > worst.0 { worst = (off, format!("{sr} {who:?}, trimmers {trims}, tone {tone}, noise {loud}: {off:.0} dB")) }
                    }
                    println!("DIGIT {}", worst.1);
                    if worst.0 > -100.0 { wrong.push(worst.1) }
                }
                wrong
            })
        }).collect();
        each.into_iter().flat_map(|t| t.join().unwrap()).collect()
    });
    assert!(wrong.is_empty(), "{wrong:#?}");
}
/// Without noise the tambourine's coil rings on alone, some 25 ms, and its steps don't end that.
#[test]
fn the_tambourines_coil_rings_on_without_noise() {
    let parts = [88.2e3f32, 96e3, 192e3, 768e3].map(|sr| {
        let mut kit = Kit::new(sr);
        kit.hit(Drum::Tambourine, 0.005, 1.0);
        let y: Vec<f64> = (0..(0.03 * sr) as usize).map(|_| { kit.tone = Some(0.0); out(kit.next(&ALL_UP)) }).collect();
        let parts: Vec<f64> = y.chunks_exact((0.005 * sr) as usize).map(|c| 10.0 * (c.iter().map(|x| x * x).sum::<f64>() / c.len() as f64).log10()).collect();
        println!("RINGS {sr}: {parts:.1?} dB in each 5 ms");
        parts
    });
    // in the first 5 ms is the stroke itself
    for p in &parts[..3] { for i in 1..6 { assert!((p[i] - parts[3][i]).abs() < 3.0, "{p:?}") } }
}
/// What gives way when more strokes of different loudness ring than there are copies.
#[test]
fn played_by_hand_nothing_is_missed() {
    use Drum::*;
    let allowed = bench::Allowed { patterns: [-30.0, 0.95, 0.5], low: [-14.0, 0.95, 1.0], others: [-7.0, 0.95, 5.0] };
    bench::played_by_hand(COPIES, [Hat, Cymbal1], &[Conga, LargeBongo, Bass, SmallBongo], &[Snare1, Snare2, Cymbal2, Tambourine, Guiro, CowBell], &allowed, with_copies, |kit, d, loud| kit.hit(d, 0.005, loud), |kit| kit.next(&ALL_UP));
    // it rattles for two seconds, so four copies soon all ring, and between two teeth of the others the one that gave way is all there was (F-2076)
    let rattles = bench::Allowed { others: [0.1, 0.95, 5.0], ..allowed };
    bench::played_by_hand(COPIES, [Hat, Cymbal1], &[Conga], &[Quijada], &rattles, with_copies, |kit, d, loud| kit.hit(d, 0.005, loud), |kit| kit.next(&ALL_UP));
}
/// Two strokes at once, while every copy rings.
#[test]
fn strokes_fall_together_and_all_are_heard() {
    use Drum::*;
    bench::strokes_fall_together(COPIES, &[[Cymbal1, Cymbal2]], [0.9, 1.0], with_copies, |kit, d, loud| kit.hit(d, 0.005, loud), |kit| kit.next(&ALL_UP));
}
fn with_copies(copies: usize) -> Kit {
    let mut kit = Kit::new(96e3);
    kit.copies = vec![kit.copies[0].clone(); copies].into();
    kit
}
/// A sound that is cut off beside a loud one goes without a step and gets no louder. What is left after 20 ms is the preamplifier's capacitors, which settle slowly.
#[test]
fn what_gives_way_goes_without_a_click() {
    use Drum::*;
    let mut wrong = vec![];
    for d in Drum::ALL { for (loud, after) in [(0.1, 0.03), (1.0, 0.015)] {
        let beside = if matches!(d, Hat | Cymbal1 | Cymbal2) { Snare1 } else { Hat };
        let play = |with: bool| {
            let mut kit = Kit::new(96e3);
            kit.hit(beside, 0.005, 1.0);
            if with { kit.hit(d, 0.005, loud) }
            let mut y: Vec<f32> = (0..(after * 96e3) as usize).map(|_| kit.next(&ALL_UP)).collect();
            if with {
                assert!(kit.copies[0].sounds[own(d)].awake);
                kit.cut(0, own(d));
            }
            y.extend((0..2880).map(|_| kit.next(&ALL_UP)));
            y
        };
        let own: Vec<f32> = play(true).iter().zip(play(false)).map(|(a, b)| a - b).collect();
        let (was, is) = own.split_at(own.len() - 2880);
        let peak = |y: &[f32]| y.iter().fold(0.0f32, |m, y| m.max(y.abs()));
        let step = |y: &[f32]| y.windows(2).fold(0.0f32, |m, y| m.max((y[1] - y[0]).abs()));
        let (louder, steeper, left) = (peak(is) / peak(was), step(is) / step(was), peak(&is[1920..]) / peak(was));
        println!("CUT {d:?} at {loud} after {after} s: {louder:.2} of its peak, {steeper:.2} of its steps, {left:.4} left after 20 ms");
        if louder > 1.05 || steeper > 1.05 || left > 0.2 { wrong.push((d, loud, after)) }
    } }
    assert!(wrong.is_empty(), "{wrong:?}");
}
/// How loud a passage is, in dB, from and to these seconds. Strokes: when, which, how loud; and when all that sounds is told to end.
fn passage(strokes: &[(f64, Drum, f32)], ends: Option<f64>, from: f64, to: f64) -> f64 {
    let (mut kit, at) = (Kit::new(96e3), |s: f64| (s * 96e3) as usize);
    let y: Vec<f64> = (0..at(to)).map(|i| {
        if ends.is_some_and(|s| at(s) == i) { kit.silence() }
        for (s, d, loud) in strokes { if at(*s) == i { kit.hit(*d, 0.005, *loud) } }
        kit.next(&ALL_UP) as f64
    }).collect();
    10.0 * (y[at(from)..].iter().map(|y| y * y).sum::<f64>() / (at(to) - at(from)) as f64 + 1e-20).log10()
}
/// The quijada rattles on beside other voices, and beside a second one of another loudness, as it does in a circuit that never rests: nothing of it is missing, and nothing comes back. One
/// oscillator rattles for all its copies and stands still once the last of them rests, which isn't heard either.
#[test]
fn a_quijada_rattles_on_to_its_end() {
    use Drum::*;
    let hats: Vec<(f64, Drum, f32)> = (0..30).map(|i| (0.1 * i as f64, Hat, 1.0)).collect();
    let mut passages = vec![];
    for speed in [0.4, 0.5, 0.6] { for beside in [Snare1, Cymbal1] { passages.push((speed, vec![(0.0, beside, 1.0), (0.0, Quijada, 1.0)])) } }
    for (loud, soft) in [(1.0, 0.3), (1.0, 0.1), (0.9, 0.3)] { passages.push((0.5, [&hats[..], &[(0.0, Quijada, loud), (0.2, Quijada, soft)]].concat())) }
    for (speed, strokes) in passages {
        let knobs = { let mut k = ALL_UP; k[12] = speed; k };
        let [mut kit, mut never] = [Kit::new(96e3), Kit::new(96e3)];
        never.settled = u32::MAX;
        let (mut top, mut off, mut rests) = (0.0f32, 0.0f32, None);
        for i in 0..288_000 {
            for (s, d, loud) in &strokes { if (s * 96e3) as usize == i { for kit in [&mut kit, &mut never] { kit.hit(*d, 0.005, *loud) } } }
            let (y, full) = (kit.next(&knobs), never.next(&knobs));
            (top, off) = (top.max(full.abs()), off.max((y - full).abs()));
            if rests.is_none() && !kit.copies.iter().any(|c| c.awake(Quijada)) { rests = Some(i as f32 / 96e3) }
        }
        let off = 20.0 * (off / top).log10();
        println!("QUIJADA at {speed}, {:?}: rests after {rests:.2?} s, {off:.0} dB from a circuit that never rests", &strokes[strokes.len() - 2..]);
        assert!(off < -60.0 && rests.is_some_and(|s| s > 1.0), "{speed} {strokes:?}: {rests:?} {off}");
    }
}
/// The knobs that open the gates, turned down and up again while a voice rings or swinging all the time: it goes on as in a circuit that never rests.
#[test]
fn a_knob_turned_down_and_up_again_ends_no_voice() {
    use Drum::*;
    // knobs, and how each goes in time
    type Goes<'a> = (&'a [usize], &'a (dyn Fn(f64) -> f32 + Sync));
    let down = |from: f64, to: f64| move |t: f64| if (from..to).contains(&t) { 0.0 } else { 1.0 };
    let swings = |hertz: f64| move |t: f64| (0.5 + 0.5 * (std::f64::consts::TAU * hertz * t).cos()) as f32;
    let (a, b, c, e, f, g, h) = (down(0.3, 0.6), down(0.3, 1.5), down(0.3, 0.5), down(0.15, 0.3), down(0.5, 1.2), down(0.6, 0.9), down(0.45, 0.75));
    let (slow, fast) = (swings(0.7), swings(3.0));
    let all: Vec<(Drum, f32, Goes)> = vec![
        (Quijada, 0.5, (&[13], &a)), (Quijada, 0.5, (&[13], &b)), (Quijada, 0.5, (&[12], &a)), (Quijada, 0.0, (&[13], &g)), (Quijada, 0.0, (&[13], &h)), (Quijada, 0.2, (&[13], &g)),
        (Snare2, 0.5, (&[11], &c)), (Tambourine, 0.5, (&[11], &e)), (Cymbal1, 0.5, (&[11], &f)), (Cymbal2, 0.5, (&[6], &a)),
        (Quijada, 0.0, (&[13], &slow)), (Quijada, 0.0, (&[13], &fast)), (Quijada, 0.5, (&[12, 13], &slow)), (Quijada, 0.5, (&[12, 13], &fast)),
        (Cymbal1, 0.5, (&[5, 11], &slow)), (Cymbal1, 0.5, (&[5, 11], &fast)), (Cymbal2, 0.5, (&[6, 11], &fast)), (Snare1, 0.5, (&[11], &slow)), (Snare1, 0.5, (&[11], &fast)),
        (Snare2, 0.5, (&[11], &fast)), (Tambourine, 0.5, (&[11], &fast)), (Hat, 0.5, (&[11], &fast)),
    ];
    let next = std::sync::atomic::AtomicUsize::new(0);
    let wrong: Vec<String> = std::thread::scope(|s| {
        let each: Vec<_> = (0..4).map(|_| s.spawn(|| {
            let mut wrong = vec![];
            while let Some((i, (d, speed, (turned, goes)))) = { let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed); all.get(i).map(|x| (i, x)) } {
                let [mut kit, mut never] = [Kit::new(96e3), Kit::new(96e3)];
                never.settled = u32::MAX;
                for kit in [&mut kit, &mut never] { kit.hit(*d, 0.005, 1.0) }
                // tone and noise are up but where they are turned
                let mut k = ALL_UP;
                (k[11], k[12], k[13]) = (1.0, *speed, if *speed < 0.5 { 1.0 } else { 0.5 });
                let (mut top, mut off, mut rests) = (0.0f32, 0.0f32, None);
                for i in 0..528_000 {
                    // as often as a host's blocks
                    if i % 64 == 0 { for n in *turned { k[*n] = goes(i as f64 / 96e3) } }
                    let (y, full) = (kit.next(&k), never.next(&k));
                    (top, off) = (top.max(full.abs()), off.max((y - full).abs()));
                    if rests.is_none() && !kit.copies[0].awake(*d) { rests = Some(i as f64 / 96e3) }
                }
                let off = 20.0 * (off / top).log10();
                let line = format!("TURNED {i:2} {d:?} at speed {speed}, knobs {turned:?}: rests after {rests:.2?} s, {off:.0} dB from a circuit that never rests");
                println!("{line}");
                if off > -60.0 || rests.is_none_or(|s| s > 5.2) { wrong.push(line) }
            }
            wrong
        })).collect();
        each.into_iter().flat_map(|t| t.join().unwrap()).collect()
    });
    assert!(wrong.is_empty(), "{wrong:#?}");
}
/// What has been told to end goes on ending when another voice is struck beside it.
#[test]
fn a_stroke_after_all_notes_off_brings_nothing_back() {
    for (ended, struck) in [(Drum::Tambourine, Drum::Hat), (Drum::Snare1, Drum::Hat), (Drum::Cymbal1, Drum::Snare2)] { for after in [0.0, 0.003, 0.006, 0.009] {
        // what is told to end takes some milliseconds
        let (at, from) = (0.03 + after, 0.036 + after);
        let of = |first: &[(f64, Drum, f32)]| passage(&[first, &[(at, struck, 1.0)]].concat(), Some(0.03), from, from + 0.03);
        let (both, second) = (of(&[(0.0, ended, 0.44)]), of(&[(0.0, struck, 1e-6)]));
        println!("ENDED {ended:?}, and {struck:?} {after} s later: {both:.1} dB, and {second:.1} without the first");
        assert!(both - second < 3.0, "{ended:?} {struck:?} {after}: {both} {second}");
    } }
}
/// A voice comes to rest without a click beside a loud one that sounds on: what it gave last is far below the loudest of a plain stroke.
#[test]
fn a_voice_rests_without_a_click() {
    let mut wrong = vec![];
    for d in Drum::ALL { for loud in [1.0, 0.3, 0.05] {
        let (mut kit, beside) = (Kit::new(96e3), if matches!(d, Drum::Hat | Drum::Cymbal1 | Drum::Cymbal2) { Drum::Snare1 } else { Drum::Hat });
        kit.hit(d, 0.005, loud);
        let gives = |kit: &Kit| { let r = kit.ring(d); r.split("last: ").nth(1).and_then(|r| r.split(',').next()?.parse::<f64>().ok()) };
        let (mut top, mut last, mut i) = (0.0f64, [0.0f64; 96], 0);
        while let Some(y) = gives(&kit) {
            if i % 4800 == 0 { kit.hit(beside, 0.005, 1.0) }
            top = top.max(y.abs());
            last[i % 96] = y.abs();
            kit.next(&ALL_UP);
            i += 1;
        }
        let rests = 20.0 * (last.iter().fold(0.0f64, |m, y| m.max(*y)).max(1e-30) / top).log10() + 20.0 * (loud as f64).log10();
        println!("RESTS {d:?} at {loud} after {:.2} s: {rests:.0} dB in its last millisecond, beside the loudest of a plain stroke", i as f64 / 96e3);
        if rests > -60.0 { wrong.push((d, loud, rests)) }
    } }
    assert!(wrong.is_empty(), "{wrong:?}");
}
/// No voice comes to rest while it can still be heard: beside the same circuit that never rests, all that is missing is 60 dB and more below its loudest, over the whole tail, wherever the knobs
/// stand that open a gate for longer.
#[test]
fn a_voice_rests_once_it_is_silent() {
    let with = |set: &[(usize, f32)]| { let mut k = ALL_UP; for (i, v) in set { k[*i] = *v } k };
    let mut all: Vec<(Drum, [f32; KNOBS], f32, f32)> = vec![];
    for speed in [0.0, 0.25, 0.5, 0.75, 1.0] { for tone in [0.0, 0.2, 0.5, 0.8, 1.0] { for loud in [1.0, 0.1] { all.push((Drum::Quijada, with(&[(12, speed), (13, tone)]), loud, 96e3)) } } }
    for sr in [44.1e3, 192e3] { all.push((Drum::Quijada, ALL_UP, 1.0, sr)) }
    for d in Drum::ALL { if d != Drum::Quijada { for noise in [0.0, 0.5, 1.0] { for trim in [0.3, 1.0] { if d.gate().is_some() || (noise, trim) == (0.5, 1.0) {
        for loud in [1.0, 0.1] { all.push((d, with(&[(5, trim), (6, trim), (7, trim), (8, trim), (9, trim), (10, trim), (11, noise), (14, trim)]), loud, 96e3)) }
    } } } } }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let wrong: Vec<String> = std::thread::scope(|s| {
        let each: Vec<_> = (0..4).map(|_| s.spawn(|| {
            let mut wrong = vec![];
            while let Some((d, k, loud, sr)) = all.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                let [mut kit, mut never] = [Kit::new(*sr), Kit::new(*sr)];
                never.settled = u32::MAX;
                for kit in [&mut kit, &mut never] { kit.hit(*d, 0.005, *loud) }
                let (mut top, mut off, mut rests) = (0.0f32, 0.0f32, None);
                for i in 0..(3.2 * sr) as usize {
                    let (y, full) = (kit.next(k), never.next(k));
                    (top, off) = (top.max(full.abs()), off.max((y - full).abs()));
                    if rests.is_none() && !kit.copies[0].awake(*d) { rests = Some(i as f32 / sr) }
                }
                let off = 20.0 * (off / top).log10();
                let line = format!("TAIL {d:?} at {loud}, knobs {:?}, {sr} Hz: rests after {rests:.2?} s, and then {off:.0} dB is missing", &k[5..15]);
                println!("{line}");
                if off > -60.0 || rests.is_none() { wrong.push(line) }
            }
            wrong
        })).collect();
        each.into_iter().flat_map(|t| t.join().unwrap()).collect()
    });
    assert!(wrong.is_empty(), "{wrong:#?}");
}
