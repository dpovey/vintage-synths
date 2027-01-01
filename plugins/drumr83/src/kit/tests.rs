use super::*;
use drawn::Bits;
use std::f64::consts::TAU;
use synth_dsp::bench::{self, Job};

/// One analogue drum by itself, with its LEVEL open: volts from its trigger's and the noise's. `accent`: what its converter gives.
fn drum(voice: usize, sr: f64, accent: f64, knob: impl Fn(&str) -> f64) -> Box<dyn FnMut(f64, f64) -> f64> {
    let c = Channel::ALL[voice];
    let accent = lifted(c, accent);
    let k = |n: &str| knob(n) as f32;
    let next: Box<dyn FnMut(f64, f64) -> f64> = match c {
        Channel::Bass => {
            let mut v = bass::Bass::new(sr);
            let k = bass::Knobs { tune: audio_taper(k("tune")), attack: 1.0 - k("attack"), decay: audio_taper(k("decay")) };
            Box::new(move |t, n| v.next(t, accent, n, k))
        }
        Channel::Snare => {
            let mut v = snare::Snare::new(sr);
            let k = snare::Knobs { tune: k("tune"), tone: k("tone"), snappy: k("snappy") };
            Box::new(move |t, n| v.next(t, accent, n, k))
        }
        Channel::Rim => {
            let mut v = rim::Rim::new(sr);
            Box::new(move |t, _| v.next(t, accent, 1.0))
        }
        Channel::Clap => {
            let mut v = clap::Clap::new(sr);
            Box::new(move |t, n| v.next(t, accent, n))
        }
        _ => {
            let (mut v, mut hiss) = (toms::Tom::new(sr, voice - 2), toms::Hiss::new(sr));
            let k = toms::Knobs { tune: k("tune"), decay: k("decay") };
            Box::new(move |t, n| { let h = hiss.next(n, v.gate, t); v.next(t, accent, h, k) })
        }
    };
    next
}
fn trigger(i: usize, sr: f64) -> f64 { if (i as f64) < TRIGGER.1 * sr { TRIGGER.0 } else { 0.0 } }

/// One stroke for `scripts/drumr83_circuits.py`, which asks for a voice, its knobs and an accent. Without it this does nothing.
#[test]
fn plays_for_a_script() {
    bench::play(|job: &Job| {
        let mut next = drum(job.knob("voice") as usize, job.rate, job.knob("accent"), |n| job.knob(n));
        let (sr, mut noise, loud, mut i) = (job.rate, Bits::new(job.rate), job.knob("noise"), 0);
        // `again`: a second stroke so many ms after the first
        let second = (job.knob("again") * sr / 1e3) as usize;
        move |_| {
            i += 1;
            let t = if second > 0 && i > second { i - 1 - second } else { i - 1 };
            next(trigger(t, sr), loud * noise.next())
        }
    });
}

/// Volts that ngspice has at each half millisecond, from the drawing typed by itself (`scripts/drumr83_circuits.py numbers`), with a tone of 1100 Hz in place of the noise.
const NGSPICE: &str = include_str!("ngspice.txt");
#[test]
fn every_drum_is_its_drawing_in_ngspice() {
    let (sr, mut wrong) = (192e3, Vec::new());
    for line in NGSPICE.lines() {
        let (head, volts) = line.split_once(": ").unwrap();
        let mut want: Vec<f64> = volts.split(' ').map(|x| x.parse().unwrap()).collect();
        let mut words = head.split(' ');
        let name = words.next().unwrap();
        let knobs: Vec<(&str, f64)> = words.map(|w| w.split_once('=').unwrap()).map(|(n, x)| (n, x.parse().unwrap())).collect();
        let knob = |n: &str| knobs.iter().find(|k| k.0 == n).unwrap().1;
        let voice = ["bass", "snare", "low", "mid", "high", "rim", "clap"].iter().position(|n| *n == name).unwrap();
        let mut next = drum(voice, sr, knob("accent"), knob);
        // the tone has been there for a millisecond when the trigger comes, as in ngspice
        let tone = |i: i32| 7.5 + 7.5 * (TAU * 1100.0 * i as f64 / sr).sin();
        for i in -192..0 { next(0.0, tone(i)); }
        let mut got: Vec<f64> = (0..120 * 96).map(|i| next(trigger(i, sr), tone(i as i32))).step_by(96).collect();
        // at the trigger and where the clap's window shuts, 31.48 ms, it jumps by 10 V within microseconds: what is read there says only which of the two came first
        if name == "clap" { for i in [0, 63] { (got[i], want[i]) = (0.0, 0.0) } }
        let sum = |x: &mut dyn Iterator<Item = f64>| x.map(|x| x * x).sum::<f64>();
        let far = 10.0 * (sum(&mut got.iter().zip(&want).map(|(a, b)| a - b)) / sum(&mut want.iter().copied())).log10();
        let loud = 10.0 * (sum(&mut got.iter().copied()) / sum(&mut want.iter().copied())).log10();
        println!("{head}: what differs is {far:.1} dB, louder by {loud:.2} dB");
        if far > MOST[voice] || loud.abs() > 0.5 { wrong.push(head) }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}
/// What may differ, in decibels below the sound, for each drum: just more than what does.
const MOST: [f64; 7] = [-15.0, -14.0, -17.0, -15.0, -14.0, -19.0, -15.0];

/// The trigger and the noise far beyond their volts, down to a microvolt, and knobs that jump: the solver has an answer each time.
#[test]
fn nothing_upsets_the_circuits() {
    for sr in [44100.0, 96e3, 192e3] {
        let mut kit = Kit::new(sr as f32);
        let mut k = [0.5; KNOBS];
        let mut seed = 1u32;
        let mut dice = move || { seed = seed.wrapping_mul(1664525).wrapping_add(1013904223); seed >> 16 };
        for i in 0..(sr * 1.5) as usize {
            if i % 400 == 0 { for k in &mut k { *k = [0.0, 1.0, 0.2, 0.7][dice() as usize % 4] } }
            if dice() % 900 == 0 { kit.hit(Channel::ALL[dice() as usize % CHANNELS], dice() as f32 / 65535.0, dice() & 1 == 0) }
            let y = kit.next(&k, &[true; CHANNELS]);
            assert!(y.iter().all(|y| y.is_finite() && y.abs() < 40.0), "{y:?} at {i}");
        }
        assert_eq!(kit.missed(), 0, "{sr} Hz: {:?}", [kit.bass.missed(), kit.snare.missed(), kit.toms[0].missed(), kit.toms[1].missed(), kit.toms[2].missed(), kit.hiss.missed(), kit.rim.missed(), kit.clap.missed()]);
        for volts in [1e-6, 30.0] {
            for voice in 0..7 {
                let mut next = drum(voice, sr, 5.0, |_| 0.5);
                let top = (0..(0.1 * sr) as usize).map(|i| next(volts * ((i / 7) % 2) as f64, 7.5 + volts * ((i / 3) % 2) as f64).abs()).fold(0.0, f64::max);
                assert!(top.is_finite() && (volts > 1.0 || top < 1e-3), "drum {voice} with {volts} V: {top} V");
            }
        }
    }
}
/// Strokes of any strength, each after any other and at any moment, up to the rate that FINE has at 192 kHz: a soft one after a loud one finds the envelopes above its accent.
#[test]
fn any_stroke_can_follow_any_other() {
    for sr in [96e3, 384e3] {
        let mut kit = Kit::new(sr as f32);
        let mut k = [0.5; KNOBS];
        let mut seed = 77u32;
        let mut dice = move || { seed = seed.wrapping_mul(1664525).wrapping_add(1013904223); seed >> 16 };
        let mut wait = 0;
        for _ in 0..(sr * 2.0) as usize {
            if wait == 0 {
                wait = 1 + dice() as usize % [300, 1500, 9000][dice() as usize % 3];
                for k in &mut k { *k = dice() as f32 / 65535.0 }
                let (hard, c) = (dice() as f32 / 65535.0, dice() as usize % 7);
                kit.hit(Channel::ALL[c], if dice() & 3 == 0 { (hard > 0.5) as u8 as f32 } else { hard }, false);
            }
            wait -= 1;
            kit.next(&k, &[true; CHANNELS]);
        }
        assert_eq!(kit.missed(), 0, "{sr} Hz");
    }
}

/// What the steps' size and folding do: each drum as the plug-in solves it (96 kHz, 192 with FINE) against eight times as fine, both up to 20 kHz. Its harmonics fold about half the rate,
/// so what comes back into hearing is in the difference too.
#[test]
fn finer_steps_come_closer() {
    const LENGTH: usize = 1 << 13;
    // spectrum up to 20 kHz of the first 85 ms, from every `each`th of the finest samples' mean
    let heard = |voice: usize, times: usize| {
        let sr = 96e3 * times as f64;
        let mut next = drum(voice, sr, 5.0, |n| if n == "attack" { 1.0 } else { 0.5 });
        let tone = |i: i32| 7.5 + 7.5 * (TAU * 1100.0 * i as f64 / sr).sin();
        for i in -(sr as i32 / 1000)..0 { next(0.0, tone(i)); }
        let y: Vec<f64> = (0..LENGTH * times).map(|i| next(trigger(i, sr), tone(i as i32))).collect();
        // straight sums at 40 Hz to 20 kHz: bins of 11.7 Hz, every 13th
        (3..1700).step_by(13).map(|k| {
            let (mut re, mut im) = (0.0, 0.0);
            let (sin, cos) = (TAU * k as f64 / y.len() as f64).sin_cos();
            let (mut c, mut s) = (1.0, 0.0);
            for (i, y) in y.iter().enumerate() {
                let w = 0.5 - 0.5 * (TAU * i as f64 / y_len(times) as f64).cos();
                re += w * y * c;
                im += w * y * s;
                (c, s) = (c * cos - s * sin, c * sin + s * cos);
            }
            [re / times as f64, im / times as f64]
        }).collect::<Vec<_>>()
    };
    fn y_len(times: usize) -> usize { (1 << 13) * times }
    let mut wrong = vec![];
    for (voice, name) in ["bass", "snare", "low", "mid", "high", "rim", "clap"].iter().enumerate() {
        let finest = heard(voice, 8);
        let all: f64 = finest.iter().flatten().map(|x| x * x).sum();
        let [plain, fine] = [1, 2].map(|t| 10.0 * (heard(voice, t).iter().flatten().zip(finest.iter().flatten()).map(|(a, b)| (a - b).powi(2)).sum::<f64>() / all).log10());
        println!("STEPS {name}: {plain:.1} dB, fine {fine:.1}");
        // below that it is the moment at which the trigger ends that differs
        if plain > -20.0 || fine > plain.max(-45.0) { wrong.push(name) }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}
