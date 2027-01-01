use super::*;
use std::f64::consts::TAU;
use synth_dsp::bench::{self, Job, code_is_current_for};

#[test]
fn the_code_is_that_of_the_circuits() {
    // the same code serves each of a kind, and the slow steps of `Paced`
    macro_rules! current { ($($name:literal $from:literal $make:expr;)*) => { $(code_is_current_for(concat!(env!("CARGO_MANIFEST_DIR"), "/src/kit/code/", $name, ".rs"), $from, $make);)* } }
    use {gates::Kind as G, tones::Kind as T};
    current! {
        "skin" "../struck.rs" [0, 1, 2, 3].map(|i| move |sr| struck::skin(sr, i).steps);
        "body" "../struck.rs" [|sr| struck::body(sr).steps];
        "claves" "../struck.rs" [|sr| struck::claves(sr).steps];
        "rim" "../struck.rs" [|sr| struck::rim(sr).steps];
        "gate" "../gates.rs" [G::Hat, G::Cymbal, G::Maracas, G::Snare, G::Bell, G::Metal].map(|k| move |sr| gates::gate(sr, k).steps);
        "jingles" "../gates.rs" [|sr| gates::jingles(sr).steps];
        "tone" "../tones.rs" [T::Snare, T::Jingles, T::Scrape, T::Metal, T::Bell].map(|k| move |sr| tones::tone(sr, k).steps);
        "hats" "../tones.rs" [|sr| tones::hats(sr).steps];
        "scrape" "../scrape.rs" [|sr| scrape::scrape(16.0 * sr).steps];
        "bell" "../bells.rs" [0, 1].map(|i| move |sr| bells::bell(sr, i).steps);
        "input" "../amp.rs" [|sr| amp::input(sr).steps];
        "output" "../amp.rs" [|sr| amp::output(sr).steps];
        "accent" "../swell.rs" [|sr| swell::accent(sr).steps];
    }
    let mut by_lists = vec![];
    for host in [22050.0, 32e3, 44.1e3, 48e3, 88.2e3, 96e3, 192e3] {
        let mut see = |name: String, steps: &synth_dsp::steps::Steps<1>| if !steps.is_written() { by_lists.push(format!("{name} at {host}")) };
        for sr in [2.0 * host, 4.0 * host] {
            for i in 0..4 { see(format!("skin {i}"), &struck::skin(sr, i).steps) }
            for k in [T::Jingles, T::Scrape, T::Metal, T::Bell] { see(format!("{k:?}"), &tones::tone(sr, k).steps) }
            see("bell".into(), &bells::bell(sr, 1).steps);
            let slow = sr / (sr / 12e3).round();
            for sr in [sr, slow] {
                for k in [G::Hat, G::Cymbal, G::Maracas, G::Snare, G::Bell, G::Metal] { see(format!("gate {k:?} ({sr})"), &gates::gate(sr, k).steps) }
                see(format!("jingles ({sr})"), &gates::jingles(sr).steps);
                see(format!("accent ({sr})"), &swell::accent(sr).steps);
            }
            see("scrape".into(), &scrape::scrape(16.0 * sr).steps);
        }
    }
    assert!(by_lists.is_empty(), "{} go by the slow lists: {by_lists:?}", by_lists.len());
}

/// Everything up, BALANCE in the middle, and the accent as the circuit script has it: at its top.
const ALL_UP: [f32; KNOBS] = [0.5, 1.0, 1.0, 1.0, 1.0, 1.0];
/// Volts at the amplifier's output, before VOLUME: with that up, LOW has half of them.
fn pin34(y: [f32; 2]) -> f64 { 2.0 * y[0] as f64 }

/// One stroke for `scripts/drumr78_circuits.py`, `before` samples after the sound that it brings begins. Without the script this does nothing.
#[test]
fn plays_for_a_script() {
    bench::play(|job: &Job| {
        let mut kit = Kit::new(job.rate as f32);
        let (d, second, accent, before, length, noise) = (Drum::ALL[job.knob("voice") as usize], job.knob("second") > 0.0, job.knob("accent") > 0.0, job.knob("before") as usize, job.knob("length"), job.knob("noise") > 0.0);
        let mut i = 0;
        kit.wake(d);
        move |x| {
            kit.tone = (!noise).then_some(x);
            if i == before {
                kit.hit(d, second, length, 1.0, false);
                if accent { kit.accent(length, false) }
            }
            i += 1;
            if i <= before { kit.wake(d) }
            pin34(kit.next(&ALL_UP, Fades::default()))
        }
    });
}
impl Kit {
    /// Solved as if it sounded, without a stroke.
    fn wake(&mut self, d: Drum) {
        self.life[group(d)] = Life { awake: true, quiet: 0 };
        self.ways[0].awake = true;
    }
}

/// Volts at the amplifier's output that ngspice has at every n-th sample of 192 kHz, from the drawing typed by others (`scripts/drumr78_circuits.py numbers`). Each line begins with the voice's
/// name and number, whether it is its second stroke, whether accented, a tone's volts and hertz in place of its noise, and n.
const NGSPICE: &str = include_str!("ngspice.txt");
#[test]
fn every_voice_is_its_drawing_in_ngspice() {
    let (sr, before, mut wrong) = (192e3, 3840, Vec::new());
    for line in NGSPICE.lines() {
        let (head, volts) = line.split_once(": ").unwrap();
        let want: Vec<f64> = volts.split(' ').map(|x| x.parse().unwrap()).collect();
        let mut words = head.split(' ');
        let name = words.next().unwrap();
        let k: Vec<f64> = words.map(|w| w.parse().unwrap()).collect();
        let (d, second, accent, size, hz, each) = (Drum::ALL[k[0] as usize], k[1] > 0.0, k[2] > 0.0, k[3], k[4], k[5] as usize);
        let mut kit = Kit::new(sr as f32);
        kit.wake(d);
        let got: Vec<f64> = (0..before + each * want.len()).map(|i| {
            kit.tone = Some(size * (TAU * hz * i as f64 / sr).sin());
            if i == before {
                kit.hit(d, second, 0.02, 1.0, false);
                if accent { kit.accent(0.02, false) }
            }
            if i <= before { kit.wake(d) }
            pin34(kit.next(&ALL_UP, Fades::default()))
        }).skip(before).step_by(each).collect();
        let sum = |x: &mut dyn Iterator<Item = f64>| x.map(|x| x * x).sum::<f64>();
        let all = sum(&mut want.iter().copied());
        let far = 10.0 * (sum(&mut got.iter().zip(&want).map(|(a, b)| a - b)) / all).log10();
        let loud = 10.0 * (sum(&mut got.iter().copied()) / all).log10();
        println!("NGSPICE {name} {}: what differs is {far:.1} dB, louder by {loud:.2} dB", if accent { "accented" } else { "" });
        // how it ends says what the last of its capacitors does
        let ends = |x: &[f64]| sum(&mut x[2 * x.len() / 3..].iter().copied());
        let end = 10.0 * (ends(&got) / ends(&want)).log10();
        if name == "cymbal" && end.abs() > 1.0 { wrong.push(format!("the cymbal's end, {end:.2} dB")) }
        let (apart, louder) = most(name, accent);
        if far > apart || loud.abs() > louder { wrong.push(head.to_string()) }
        assert!(kit.missed().is_empty(), "{name}: {:?}", kit.missed());
    }
    assert!(NGSPICE.lines().count() == 18 && wrong.is_empty(), "{wrong:?}");
}
/// What may differ, and how much louder or softer it may be, in decibels: just more than what does. Half a percent in pitch is the most of it in what rings.
fn most(name: &str, accent: bool) -> (f64, f64) {
    match name {
        "bass" => if accent { (-22.5, 0.6) } else { (-25.5, 0.2) },
        "high" => (-13.0, 0.4),
        "low" => (-16.5, 0.1),
        "scrape" => (-21.0, 0.6),
        "conga" => (-13.5, 0.3),
        "claves" => (-12.5, 0.1),
        "rim" => (-14.0, 0.5),
        "snare" => (-20.0, 0.6),
        "hat" => (-15.5, 0.3),
        "cymbal" | "maracas" => (-12.5, 0.4),
        "tambourine" | "soft" => (-26.0, 0.4),
        "scratch" => (-17.0, 0.9),
        "metal" => (-18.0, 1.0),
        "bell" => (-36.0, 0.1),
        _ => panic!("{name}"),
    }
}

/// Noise and bells far beyond their volts, down to a microvolt, and knobs that jump: the solver has an answer each time.
#[test]
fn nothing_upsets_the_circuits() {
    for sr in [44100.0, 96e3, 192e3] {
        for volts in [None, Some(1e-6), Some(30.0)] {
            let mut kit = Kit::new(sr as f32);
            let (mut k, mut fades) = (ALL_UP, Fades::default());
            let mut seed = 1u32;
            let mut dice = move || { seed = seed.wrapping_mul(1664525).wrapping_add(1013904223); seed >> 16 };
            for i in 0..(sr * 0.8) as usize {
                if i % 400 == 0 {
                    for k in &mut k { *k = [0.0, 1.0, 0.2, 0.7][dice() as usize % 4] }
                    fades = Fades { up: dice() & 3 != 0, each: [dice() as usize % 3, dice() as usize % 3] };
                }
                if dice() % 900 == 0 { kit.hit(Drum::ALL[dice() as usize % DRUMS], dice() & 1 == 0, dice() as f64 / 65536.0 * 0.1, dice() as f32 / 65535.0, false) }
                if dice() % 2000 == 0 { kit.accent(dice() as f64 / 65536.0 * 0.05, false) }
                kit.tone = volts.map(|v| if (i / 7) % 2 == 0 { v } else { -v });
                let y = kit.next(&k, fades);
                assert!(y.iter().all(|y| y.is_finite() && y.abs() < 20.0), "{y:?} at {i}");
            }
            assert!(kit.missed().is_empty(), "{sr} Hz with {volts:?}: {:?}", kit.missed());
        }
    }
}
/// Strokes of any strength and length, each after any other and at any moment, up to the rate that FINE has at 192 kHz.
#[test]
fn any_stroke_can_follow_any_other() {
    for sr in [96e3, 384e3] {
        let mut kit = Kit::new(sr as f32);
        let mut seed = 77u32;
        let mut dice = move || { seed = seed.wrapping_mul(1664525).wrapping_add(1013904223); seed >> 16 };
        let mut wait = 0;
        for _ in 0..(sr * 1.5) as usize {
            if wait == 0 {
                wait = 1 + dice() as usize % [300, 1500, 9000][dice() as usize % 3];
                kit.hit(Drum::ALL[dice() as usize % DRUMS], dice() & 1 == 0, dice() as f64 / 65536.0 * [0.001, 0.03, 0.3][dice() as usize % 3], if dice() & 3 == 0 { 1.0 } else { dice() as f32 / 65535.0 }, dice() & 1 == 0);
                if dice() & 1 == 0 { kit.accent(0.02, dice() & 1 == 0) }
                match dice() % 40 { 0 => kit.shut(), 1 => kit.open(), 2 => kit.silence(), _ => {} }
            }
            wait -= 1;
            kit.next(&ALL_UP, Fades::default());
        }
        assert!(kit.missed().is_empty(), "{sr} Hz: {:?}", kit.missed());
    }
}
#[test]
fn without_a_stroke_there_is_nothing_and_after_one_it_falls_silent() {
    let mut kit = Kit::new(96e3);
    for _ in 0..9600 { assert_eq!(kit.next(&ALL_UP, Fades::default()), [0.0; 2]) }
    for d in Drum::ALL {
        kit.hit(d, false, 0.02, 1.0, false);
        let n = (0..96e3 as usize * 4).take_while(|_| { kit.next(&ALL_UP, Fades::default()); kit.awake() }).count();
        println!("{d:?} rests after {:.2} s", n as f64 / 96e3);
        assert!(!kit.awake(), "{d:?}");
    }
}

/// What the steps' size and folding do: each voice as the plug-in solves it (96 kHz, 192 with FINE) against eight times as fine, all up to 20 kHz. What folds about half the rate comes back into
/// that and so is in the difference too.
#[test]
fn finer_steps_come_closer() {
    const LENGTH: usize = 1 << 13;
    let heard = |d: Drum, times: usize| {
        let sr = 96e3 * times as f64;
        let mut kit = Kit::new(sr as f32);
        let (before, mut out) = ((0.005 * sr) as usize, Vec::with_capacity(LENGTH * times));
        kit.wake(d);
        for i in 0..before + LENGTH * times {
            kit.tone = Some(0.3 * (TAU * 3000.0 * i as f64 / sr).sin());
            if i == before { kit.hit(d, false, 0.02, 1.0, false) }
            if i <= before { kit.wake(d) }
            let y = pin34(kit.next(&ALL_UP, Fades::default()));
            if i >= before { out.push(y) }
        }
        let all = out.len() as f64;
        // straight sums at 40 Hz to 20 kHz: bins of 11.7 Hz, every 13th
        (3..1700).step_by(13).map(|k| {
            let ((mut re, mut im), (mut c, mut s), (sin, cos)) = ((0.0, 0.0), (1.0, 0.0), (TAU * k as f64 / all).sin_cos());
            for (i, y) in out.iter().enumerate() {
                let w = 0.5 - 0.5 * (TAU * i as f64 / all).cos();
                re += w * y * c;
                im += w * y * s;
                (c, s) = (c * cos - s * sin, c * sin + s * cos);
            }
            [re / times as f64, im / times as f64]
        }).collect::<Vec<_>>()
    };
    let mut wrong = vec![];
    for d in Drum::ALL {
        let finest = heard(d, 8);
        let all: f64 = finest.iter().flatten().map(|x| x * x).sum();
        let [plain, fine] = [1, 2].map(|t| 10.0 * (heard(d, t).iter().flatten().zip(finest.iter().flatten()).map(|(a, b)| (a - b).powi(2)).sum::<f64>() / all).log10());
        println!("STEPS {d:?}: {plain:.1} dB, fine {fine:.1}");
        if plain > -20.0 || fine > plain.max(-40.0) { wrong.push(d) }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// Struck from rest, as the plug-in does, a voice is as one whose circuits have long been running.
#[test]
fn from_rest_a_stroke_is_as_from_an_awake_voice() {
    let (sr, mut wrong) = (96e3, vec![]);
    for (d, second) in Drum::ALL.map(|d| (d, false)).into_iter().chain([(Drum::Guiro, true), (Drum::Tambourine, true)]) {
        let strike = |before: usize| -> Vec<f64> {
            let mut kit = Kit::new(sr as f32);
            (0..before + 9600).map(|i| {
                kit.tone = Some(0.02 * (TAU * 5000.0 * (i as f64 - before as f64) / sr).sin());
                if i < before { kit.wake(d) }
                if i == before { kit.hit(d, second, 0.2, 1.0, false) }
                pin34(kit.next(&ALL_UP, Fades::default()))
            }).skip(before).collect()
        };
        let (cold, warm) = (strike(0), strike(48000));
        let all: f64 = warm.iter().map(|x| x * x).sum();
        let far: Vec<f64> = [0..960, 960..1920, 1920..9600].map(|r| 10.0 * (cold[r.clone()].iter().zip(&warm[r]).map(|(a, b)| (a - b).powi(2)).sum::<f64>() / all).log10()).to_vec();
        let loud: Vec<f64> = [0..960, 960..1920].map(|r| { let e = |y: &[f64]| y[r.clone()].iter().map(|x| x * x).sum::<f64>(); 10.0 * (e(&cold) / e(&warm)).log10() }).to_vec();
        println!("REST {d:?}{}: what differs is {far:.1?} dB of the whole; in the first two hundredths of a second louder by {loud:.2?} dB", if second { " (second)" } else { "" });
        if loud.iter().any(|x| x.abs() > 0.3) { wrong.push((d, second)) }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}
/// C700 leads the treble round the 220 k in front of HIGH.
#[test]
fn high_has_more_treble_than_low() {
    let sr = 192e3;
    let heard = |hz: f64| {
        let mut amp = Amp::new(sr);
        let mut sums = [0.0; 2];
        for i in 0..38400 {
            let y = amp.next(0.0, 1e-8 * (TAU * hz * i as f64 / sr).sin(), 1e-4, 1.0 / 25e3, amp::volume(1.0));
            if i >= 19200 { for (s, y) in sums.iter_mut().zip(y) { *s += y * y } }
        }
        10.0 * (sums[1] / sums[0]).log10()
    };
    let behind = 6.875e3;
    let drawn = |hz: f64| { // 220 k beside 250 pF, between 6.875 k and the 220 k of what follows
        let (g, b) = (1.0 / 220e3, TAU * hz * 250e-12);
        let (re, im) = (behind + 220e3 + g / (g * g + b * b), -b / (g * g + b * b));
        20.0 * (220e3 / re.hypot(im)).log10()
    };
    for hz in [500.0, 3000.0, 8000.0] {
        let (got, want) = (heard(hz) - heard(100.0), drawn(hz) - drawn(100.0));
        println!("HIGH at {hz} Hz: {got:+.2} dB, drawn {want:+.2}");
        assert!((got - want).abs() < 0.2, "{hz}");
    }
}
/// A soft stroke of one of those that share a circuit leaves what its neighbour still sounds, as loud as without it.
#[test]
fn a_soft_stroke_spares_its_neighbour() {
    use Drum::*;
    const STEP: usize = 480;
    let sr = 96e3;
    let mut wrong = vec![];
    for (rings, soft) in [(Hat, Cymbal), (Hat, Maracas), (Cymbal, Hat), (Cymbal, Maracas), (Maracas, Hat), (Maracas, Cymbal)] {
        let play = |strokes: &[(Drum, usize, f32)]| -> Vec<f64> {
            let mut kit = Kit::new(sr as f32);
            (0..13 * STEP).map(|i| {
                for (d, at, loud) in strokes { if i == *at { kit.hit(*d, false, 0.02, *loud, false) } }
                pin34(kit.next(&ALL_UP, Fades::default()))
            }).collect()
        };
        // the fortieth part of a plain stroke, 5 ms into the other's
        let (alone, both, full) = (play(&[(rings, 0, 1.0)]), play(&[(rings, 0, 1.0), (soft, STEP, 0.025)]), play(&[(rings, 0, 1.0), (soft, STEP, 1.0)]));
        let level = |y: &[f64], i: usize| 10.0 * y[STEP * (1 + i)..][..STEP].iter().map(|y| y * y).sum::<f64>().log10();
        // for as long as the other still sounds
        let line: Vec<[f64; 3]> = (0..12).map(|i| [level(&both, i) - level(&alone, i), level(&alone, i) - level(&alone, 0), level(&full, i) - level(&alone, i)]).take_while(|x| x[1] > -12.0).collect();
        println!("{soft:?}, soft, while {rings:?} sounds: {line:.1?} dB beside it alone in each 5 ms, and how far that has fallen, and both in full");
        if line.iter().any(|x| x[0] < -1.0 || x[0] > 2.5) { wrong.push((rings, soft)) }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}
/// A stroke that comes while the last is being ended begins as loud as any.
#[test]
fn a_stroke_after_a_stop_begins_whole() {
    for d in Drum::ALL {
        for wait in [1, 96, 300, 600] {
            let mut kit = Kit::new(96e3);
            kit.hit(d, false, 0.02, 1.0, false);
            for _ in 0..4800 { kit.next(&ALL_UP, Fades::default()); }
            kit.silence();
            for _ in 0..wait { kit.next(&ALL_UP, Fades::default()); }
            kit.hit(d, false, 0.02, 1.0, false);
            kit.next(&ALL_UP, Fades::default());
            assert_eq!(kit.loud[d as usize], 1.0, "{d:?} after {wait} samples");
        }
    }
}
