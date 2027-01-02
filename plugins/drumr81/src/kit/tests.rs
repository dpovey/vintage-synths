use super::*;
use std::f64::consts::TAU;
use synth_dsp::bench::{self, Job, code_is_current_for};

#[test]
fn the_code_is_that_of_the_circuits() {
    macro_rules! current { ($($name:literal $from:literal $make:expr;)*) => { $(code_is_current_for(concat!(env!("CARGO_MANIFEST_DIR"), "/src/kit/code/", $name, ".rs"), $from, [$make].map(|m| move |sr| m(sr).steps));)* } }
    current! {
        "trigger" "../voices.rs" voices::trigger;
        "bass" "../voices.rs" voices::bass;
        "snare" "../voices.rs" voices::snare;
        "swell" "../voices.rs" voices::swell;
        "toms" "../voices.rs" voices::toms;
        "level" "../voices.rs" voices::level;
        "cymbal" "../voices.rs" voices::cymbal;
        "hats" "../voices.rs" voices::hats;
        "mixer" "../mixer.rs" mixer::mixer;
    }
}

impl Kit {
    /// Solved as if all sounded, without a stroke.
    fn wake(&mut self) {
        for l in &mut self.copies[0].life { (l.ring.awake, l.quiet) = (true, 0) }
        self.awake = true;
    }
}
/// One stroke for `scripts/drumr81_circuits.py`, after `before` samples. Without the script this does nothing.
#[test]
fn plays_for_a_script() {
    bench::play(|job: &Job| {
        let mut kit = Kit::new(job.rate as f32);
        let (d, before, accent) = (Drum::ALL[job.knob("voice") as usize], job.knob("before") as usize, job.knob("accent"));
        let (own, at) = (job.knob("own") > 0.0, job.knob("at") as f32);
        let every = job.knob("ticks");
        let mut k = [job.knob("up") as f32; KNOBS];
        k[VOICES] = job.knob("volume") as f32;
        let mut i = 0usize;
        kit.tone = (!own).then_some(0.0);
        move |x| {
            if !own { kit.tone = Some(x) }
            if i < before { kit.wake() }
            if i == before {
                let [plain, loud] = kit.trigger(at);
                for l in &mut kit.copies[0].life { *l = STILL }
                kit.hit(d, if accent > 0.0 { loud } else { plain }, 1.0);
            }
            if every > 0.0 && (i as f64 % every) < 1.0 { kit.tick() }
            i += 1;
            kit.next(&k) as f64
        }
    });
}

/// The levels in the middle and VOLUME at .75, as the script has them.
const USUAL: [f32; KNOBS] = { let mut k = [0.5; KNOBS]; k[VOICES] = 0.75; k };
/// Volts at the jack that ngspice has at every n-th sample of 192 kHz, from the drawing typed on its own (`scripts/drumr81_circuits.py numbers`). Each line begins with the drum's name and number,
/// 1 for an accent, a tone's volts and hertz in place of the noise and the oscillators' sum, and n.
const NGSPICE: &str = include_str!("ngspice.txt");
/// What may differ, and how much louder or softer all of it and its middle third may be, in decibels: just more than what does.
fn most(name: &str) -> (f64, f64, f64) {
    match name {
        "bass" => (-38.0, 0.1, 0.15),
        "snare" => (-30.0, 0.1, 0.15),
        "low" => (-25.0, 0.2, 0.15),
        "high" => (-30.5, 0.1, 0.15),
        "cymbal" => (-21.5, 0.15, 0.15),
        "open" => (-25.5, 0.25, 0.3),
        "closed" => (-23.5, 0.4, 0.6),
        _ => panic!("{name}"),
    }
}
fn sum(x: impl Iterator<Item = f64>) -> f64 { x.map(|x| x * x).sum() }
fn db(a: f64, b: f64) -> f64 { 10.0 * (a / b).log10() }
#[test]
fn every_drum_is_its_drawing_in_ngspice() {
    let (sr, before, mut wrong) = (192e3, 5760, Vec::new());
    for line in NGSPICE.lines() {
        let (head, volts) = line.split_once(": ").unwrap();
        let want: Vec<f64> = volts.split(' ').map(|x| x.parse().unwrap()).collect();
        let (name, rest) = head.split_once(' ').unwrap();
        let k: Vec<f64> = rest.split(' ').map(|w| w.parse().unwrap()).collect();
        let (d, accent, size, hz, each) = (Drum::ALL[k[0] as usize], k[1] as usize, k[2], k[3], k[4] as usize);
        let mut kit = Kit::new(sr as f32);
        let got: Vec<f64> = (0..before + each * want.len()).map(|i| {
            kit.tone = Some(size * (TAU * hz * i as f64 / sr).sin());
            if i < before { kit.wake() }
            if i == before {
                kit.copies[0].life = [STILL; VOICES];
                kit.hit(d, kit.trigger(0.5)[accent], 1.0);
            }
            kit.next(&USUAL) as f64
        }).skip(before).step_by(each).collect();
        let all = sum(want.iter().copied());
        let (far, loud) = (db(sum(got.iter().zip(&want).map(|(a, b)| a - b)), all), db(sum(got.iter().copied()), all));
        // its middle third says how fast it dies away, as far as that is heard: 40 dB below the whole doesn't count
        let middle = |x: &[f64]| sum(x[x.len() / 3..2 * x.len() / 3].iter().copied()) + 1e-4 * all;
        let middle = db(middle(&got), middle(&want));
        println!("NGSPICE {name} {accent}: what differs is {far:.1} dB, louder by {loud:.2} dB, in the middle third by {middle:.2}");
        let (apart, louder, third) = most(name);
        if far > apart || loud.abs() > louder || middle.abs() > third { wrong.push((name, accent)) }
        assert_eq!(kit.missed(), [0; 8], "{name}");
    }
    assert!(NGSPICE.lines().count() == 2 * DRUMS && wrong.is_empty(), "{wrong:?}");
}

/// Noise far beyond its volts, down to a microvolt, and knobs that jump: the solver has an answer each time.
#[test]
fn nothing_upsets_the_circuits() {
    for sr in [44100.0, 96e3, 192e3] {
        for volts in [None, Some(1e-6), Some(5.0)] {
            let mut kit = Kit::new(sr as f32);
            let (mut k, mut dice) = (USUAL, dice(1));
            for i in 0..(sr * 0.8) as usize {
                if i % 400 == 0 { for k in &mut k { *k = [0.0, 1.0, 0.2, 0.7][dice() % 4] } }
                if dice() % 900 == 0 { kit.hit(Drum::ALL[dice() % DRUMS], 1.0 + dice() as f64 / 65536.0 * 14.0, dice() as f32 / 65535.0) }
                if dice() % 300 == 0 { kit.tick() }
                kit.tone = volts.map(|v| if (i / 7) % 2 == 0 { v } else { -v });
                let y = kit.next(&k);
                assert!(y.is_finite() && y.abs() < 15.0, "{y} at {i}");
            }
            assert_eq!(kit.missed(), [0; 8], "{sr} Hz with {volts:?}");
        }
    }
}
fn dice(seed: u32) -> impl FnMut() -> usize {
    let mut seed = seed;
    move || { seed = seed.wrapping_mul(1664525).wrapping_add(1013904223); (seed >> 16) as usize }
}
/// Strokes of any strength, each after any other and at any moment, at the lowest and the highest rate there is.
#[test]
fn any_stroke_can_follow_any_other() {
    for sr in [16e3f64, 96e3, 768e3] {
        let (mut kit, mut dice, mut wait) = (Kit::new(sr as f32), dice(77), 0);
        for _ in 0..(sr.min(2e5) * 1.5) as usize {
            if wait == 0 {
                wait = 1 + dice() % [300, 1500, 9000][dice() % 3];
                let volts = kit.trigger(dice() as f32 / 65535.0)[dice() % 2];
                kit.hit(Drum::ALL[dice() % DRUMS], volts, if dice() & 3 == 0 { 1.0 } else { dice() as f32 / 65535.0 });
                match dice() % 40 { 0 => kit.silence(), 1 => kit.settle(), 2..20 => kit.tick(), _ => {} }
            }
            wait -= 1;
            kit.next(&USUAL);
        }
        assert_eq!(kit.missed(), [0; 8], "{sr} Hz");
    }
}
#[test]
fn without_a_stroke_there_is_nothing_and_after_one_it_falls_silent() {
    let mut kit = Kit::new(96e3);
    for _ in 0..9600 { assert_eq!(kit.next(&USUAL), 0.0) }
    for d in Drum::ALL {
        for accent in 0..2 {
            kit.hit(d, kit.trigger(1.0)[accent], 1.0);
            // what is heard in the last of it says whether it ends too soon
            let (mut last, mut peak, mut n) = ([0.0f32; 2], 0.0f32, 0);
            while kit.awake() && n < 96000 * 12 {
                let y = kit.next(&USUAL).abs();
                peak = peak.max(y);
                if n % 1920 == 0 { last = [0.0, last[0]] }
                last[0] = last[0].max(y);
                n += 1;
            }
            let end = 20.0 * (last[0].max(last[1]) / peak).log10();
            println!("SILENCE {d:?} {accent}: rests after {:.2} s, {end:.0} dB below its peak of {peak:.2} V", n as f64 / 96e3);
            assert!(!kit.awake() && end < -70.0, "{d:?}");
        }
    }
}
/// One made from another's copy is as one made alone, and each rate has its own.
#[test]
fn copies_are_fresh() {
    bench::copies_are_fresh(&[88.2e3, 96e3, 192e3], Kit::made, Kit::new, |kit| {
        (0..3000 * DRUMS).map(|i| {
            if i % 3000 == 0 { kit.hit(Drum::ALL[i / 3000], 4.0, 1.0) }
            kit.next(&USUAL)
        }).collect()
    });
}
/// What the steps' size and folding do: each drum as the plug-in solves it (96 kHz, 192 with FINE) against four times as fine, in every third of an octave within 25 dB of the loudest.
#[test]
fn finer_steps_come_closer() {
    const LENGTH: usize = 1 << 14;
    let heard = |d: Drum, times: usize| {
        let hz = match d { Drum::Snare => 2500.0, Drum::LowTom | Drum::HighTom => 150.0, Drum::Cymbal => 5000.0, _ => 7000.0 };
        let sr = 96e3 * times as f64;
        let mut kit = Kit::new(sr as f32);
        let (before, mut all) = ((0.02 * sr) as usize, Vec::with_capacity(LENGTH * times));
        for i in 0..before + LENGTH * times {
            kit.tone = Some(0.05 * (TAU * hz * i as f64 / sr).sin());
            if i < before { kit.wake() }
            if i == before {
                kit.copies[0].life = [STILL; VOICES];
                kit.hit(d, kit.trigger(0.5)[1], 1.0);
            }
            let y = kit.next(&USUAL) as f64;
            if i >= before { all.push(y) }
        }
        thirds(&all, sr)
    };
    let mut wrong = vec![];
    for d in Drum::ALL {
        let finest = heard(d, 4);
        let top = finest.iter().fold(0.0f64, |a, x| a.max(*x));
        let [plain, fine] = [1, 2].map(|t| heard(d, t).iter().zip(&finest).filter(|(_, f)| **f > 3e-3 * top).map(|(a, f)| db(*a, *f)).fold(0.0f64, |a, x| if x.abs() > a.abs() { x } else { a }));
        println!("STEPS {d:?}: {plain:.2} dB at most, fine {fine:.2}");
        // the choppers' capacitors follow a step late, which costs the metal its top: above 11 kHz as it plays live, and far less with FINE
        let most = match d { Drum::Cymbal => (2.7, 0.6), Drum::OpenHat | Drum::ClosedHat => (1.3, 0.45), _ => (0.6, 0.2) };
        if plain.abs() > most.0 || fine.abs() > most.1 { wrong.push(d) }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}
/// The power in each bin of a Hann window over all of it.
fn spectrum(y: &[f64]) -> Vec<f64> {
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
    x[..n / 2].iter().map(|(re, im)| (re * re + im * im) / (n as f64 * n as f64)).collect()
}
/// Power from 40 Hz to 20 kHz by thirds of an octave.
fn thirds(y: &[f64], sr: f64) -> Vec<f64> {
    let mut all = vec![1e-30; 28];
    for (k, p) in spectrum(y).into_iter().enumerate().skip(1) {
        let band = (k as f64 * sr / y.len() as f64 / 40.0).log2() * 3.0;
        if (0.0..27.0).contains(&band) { all[band as usize] += p }
    }
    all
}
/// A kit that is new, one that fell asleep and one that was reset play a stroke as one whose circuits have long been running, by its power and its peak.
#[test]
fn a_cold_kit_plays_as_an_awake_one() {
    let (sr, before, mut wrong) = (96e3, 48000, vec![]);
    for d in Drum::ALL {
        let strike = |mut kit: Kit, run: bool| {
            for _ in 0..before { if run { kit.wake(); kit.next(&USUAL); } else { kit.hiss.next(); kit.metal.next(); } }
            kit.copies[0].life = [STILL; VOICES];
            kit.hit(d, kit.trigger(0.5)[0], 1.0);
            (0..9600).map(|_| kit.next(&USUAL) as f64).fold((0.0, 0.0f64), |(s, p), y| (s + y * y, p.max(y.abs())))
        };
        let mut slept = Kit::new(sr);
        slept.hit(d, 4.0, 1.0);
        for _ in 0..1_200_000 { if slept.awake() { slept.next(&USUAL); } }
        assert!(!slept.awake());
        // what never stops is elsewhere by now, which makes each stroke of the machine another
        (slept.hiss.renew(), slept.metal.renew());
        let mut reset = Kit::new(sr);
        reset.hit(d, 4.0, 1.0);
        for _ in 0..5000 { reset.next(&USUAL); }
        reset.settle();
        let warm = strike(Kit::new(sr), true);
        for (name, kit) in [("new", Kit::new(sr)), ("slept", slept), ("reset", reset)] {
            let cold = strike(kit, false);
            let (loud, peak) = (db(cold.0, warm.0), 2.0 * db(cold.1, warm.1));
            println!("COLD {d:?} {name}: louder by {loud:.2} dB, its peak by {peak:.2}");
            if loud.abs() > 0.5 || peak.abs() > 1.0 { wrong.push((d, name)) }
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}
/// Each knob moves its own drums and no other, and VOLUME all.
#[test]
fn every_knob_is_wired_to_its_drums() {
    let play = |d: Drum, knob: usize, at: f32| {
        let (mut kit, mut k) = (Kit::new(96e3), USUAL);
        k[knob] = at;
        kit.hit(d, 4.0, 1.0);
        sum((0..9600).map(|_| kit.next(&k) as f64))
    };
    for knob in 0..KNOBS {
        for d in Drum::ALL {
            let (up, none) = (db(play(d, knob, 0.8), play(d, knob, 0.3)), play(d, knob, 0.0) / play(d, knob, 1.0));
            println!("KNOB {knob} {d:?}: {up:.2} dB from 0.3 to 0.8");
            if knob == VOICES || knob == d.line().0 as usize { assert!(up > 5.0 && none < 1e-5, "{d:?}") } else { assert!(up.abs() < 0.6, "{d:?}") }
        }
    }
}
/// ACCENT goes from hardly more than a plain step to nearly all of the supply, and always up.
#[test]
fn the_trigger_grows_with_accent() {
    let kit = Kit::new(96e3);
    let all: Vec<f64> = (0..=20).map(|i| kit.trigger(i as f32 / 20.0)[1]).collect();
    println!("TRIGGER plain {:.2} V, with an accent {all:.2?}", kit.trigger(0.0)[0]);
    assert!((3.6..3.9).contains(&kit.trigger(0.3)[0]) && all.windows(2).all(|w| w[1] > w[0]) && all[0] > kit.trigger(0.0)[0] && all[20] < 15.0);
}
/// Six tones at the pitches of their parts, and noise as loud as the notes have it set, at any rate.
#[test]
fn what_never_stops_is_as_its_parts_say() {
    for sr in [88.2e3, 96e3, 192e3, 384e3] {
        let mut h = Hiss::new(sr);
        // its amplifier's pole is at 7.2 kHz, so that little is left at the rate's half
        let rms = (sum((0..2 * sr as usize).map(|_| h.next())) / (2.0 * sr)).sqrt();
        let hz = Metal::new(sr).pitches();
        println!("RUNS {sr} Hz: noise {:.1} mV, tones {hz:.1?}", 1e3 * rms);
        assert!((0.124..0.136).contains(&rms));
        for (hz, want) in hz.iter().zip([202.9, 246.4, 308.0, 367.0, 440.4, 627.2]) { assert!((hz / want - 1.0).abs() < 1e-3) }
    }
}
/// The six oscillators' sum, as ngspice has both its bands, from the same square waves into the drawing: how loud they are, and that hardly anything folds back between the squares' own harmonics.
#[test]
fn the_metal_is_as_loud_as_drawn_and_clean() {
    for sr in [88.2e3, 96e3, 192e3] {
        let mut m = Metal::new(sr);
        for _ in 0..sr as usize / 10 { m.next(); }
        let all: Vec<[f64; 2]> = (0..1 << 17).map(|_| m.next()).collect();
        let [high, low] = [0, 1].map(|i| 1e3 * (sum(all.iter().map(|y| y[i])) / all.len() as f64).sqrt());
        // where no harmonic is within 20 Hz, up to 16 kHz
        let (mut between, mut whole) = (0.0, 0.0);
        for (k, p) in spectrum(&all.iter().map(|y| y[0]).collect::<Vec<_>>()).into_iter().enumerate().skip(1) {
            let hz = k as f64 * sr / all.len() as f64;
            if hz > 16e3 { break }
            whole += p;
            if m.pitches().iter().all(|f| (hz / f - (hz / f).round()).abs() * f > 20.0) { between += p }
        }
        let between = db(between, whole);
        println!("METAL {sr} Hz: bands of {high:.1} and {low:.1} mV, between the harmonics {between:.1} dB");
        assert!((42.0..44.5).contains(&high) && (64.5..68.0).contains(&low) && between < -36.0);
    }
}
/// The noise loses its top where its amplifier does, by R116 and C36: 3 dB at 7.2 kHz.
#[test]
fn the_noise_falls_off_where_its_parts_say() {
    for sr in [88.2e3, 96e3, 192e3] {
        let mut h = Hiss::new(sr);
        let n = 1 << 18;
        let p = spectrum(&(0..n).map(|_| h.next()).collect::<Vec<_>>());
        let within = |from: f64, to: f64| { let (a, b) = ((from * n as f64 / sr) as usize, (to * n as f64 / sr) as usize); p[a..b].iter().sum::<f64>() / (b - a) as f64 };
        let (corner, above) = (db(within(6500.0, 8000.0), within(200.0, 2000.0)), db(within(13500.0, 15500.0), within(200.0, 2000.0)));
        println!("NOISE {sr} Hz: {corner:.2} dB at 7.2 kHz and {above:.2} at 14.5");
        assert!((corner + 3.0).abs() < 0.5 && (above + 7.0).abs() < 1.0);
    }
}
/// The tempo's clock fills C41 until Q20 ends the open hi-hat: about a beat after its stroke, so that it is long at a slow tempo and short at a fast one.
#[test]
fn the_clock_ends_an_open_hat_after_a_beat() {
    let sr = 96e3;
    // milliseconds until it stays 30 dB below its loudest 5 ms
    let lasts = |tempo: f64| {
        let mut kit = Kit::new(sr as f32);
        let every = if tempo > 0.0 { 60.0 * sr / tempo / 48.0 } else { f64::MAX };
        let mut due = 0.0;
        kit.hit(Drum::OpenHat, kit.trigger(0.5)[0], 1.0);
        let loud: Vec<f64> = (0..400).map(|i| sum((0..480).map(|j| {
            if (480 * i + j) as f64 >= due { due += every; kit.tick() }
            kit.next(&USUAL) as f64
        }))).collect();
        let most = loud.iter().fold(0.0f64, |a, x| a.max(*x));
        5.0 * loud.iter().rposition(|x| *x > 1e-3 * most).unwrap() as f64
    };
    let [free, slow, usual, fast] = [0.0, 60.0, 120.0, 240.0].map(lasts);
    println!("OPEN HAT: {free} ms without a clock, {slow} at 60, {usual} at 120, {fast} at 240");
    assert!(free > 800.0 && (400.0..650.0).contains(&usual) && (200.0..330.0).contains(&fast) && slow > 1.2 * usual);
}
/// The circuits forget what is a little off: a stroke a billionth harder is the same stroke. Otherwise each kind of computer plays another sound (F-2020).
#[test]
fn a_last_digit_does_not_grow() {
    let mut wrong = vec![];
    for sr in [88.2e3f32, 96e3, 192e3] {
        for d in Drum::ALL {
            for own in [true, false] {
                let play = |more: f64| -> Vec<f64> {
                    let mut kit = Kit::new(sr);
                    let volts = kit.trigger(0.5)[1];
                    kit.hit(d, volts * (1.0 + more), 1.0);
                    (0..(0.3 * sr) as usize).map(|i| {
                        // its own noise and oscillators, or forty tones, which are the same at each rate
                        let t = TAU * i as f64 / sr as f64;
                        kit.tone = (!own).then(|| (0..40).map(|n| 0.03 * ((700.0 + 311.7 * n as f64) * t + (n * n) as f64).sin()).sum());
                        kit.next(&USUAL) as f64
                    }).collect()
                };
                let (a, b) = (play(0.0), play(1e-9));
                let (most, off) = a.iter().zip(&b).fold((0.0f64, 0.0f64), |(m, o), (x, y)| (m.max(x.abs()), o.max((x - y).abs())));
                let off = 20.0 * (off / most).log10();
                println!("DIGIT {sr} {d:?} {}: {off:.0} dB", if own { "own" } else { "tones" });
                if off > -100.0 { wrong.push((sr, d, own)) }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}
/// What gives way when more strokes of different loudness ring than there are copies.
#[test]
fn played_by_hand_nothing_is_missed() {
    use Drum::*;
    let four = bench::Allowed { patterns: [-30.0, 0.95, 0.5], low: [-14.0, 0.95, 1.0], others: [-7.0, 0.95, 5.0] };
    // with FINE in live playing: more goes, but each stroke begins whole
    let two = bench::Allowed { patterns: [0.0, 0.95, 1.0], low: [0.0, 0.95, 2.0], others: [0.0, 0.95, 12.0] };
    for (copies, allowed) in [(COPIES, four), (2, two)] {
        bench::played_by_hand(copies, [ClosedHat, Cymbal], &[LowTom, HighTom, Bass], &[Snare, OpenHat], &allowed, with_copies, |kit, d, loud| { let volts = kit.trigger(0.5)[0]; kit.hit(d, volts, loud) }, |kit| kit.next(&USUAL));
    }
}
/// Two strokes at once, while every copy rings.
#[test]
fn strokes_fall_together_and_all_are_heard() {
    use Drum::*;
    // two: what there are with FINE in live playing
    for copies in [COPIES, 2] { bench::strokes_fall_together(copies, &[[LowTom, HighTom], [ClosedHat, OpenHat]], [0.95, if copies == 2 { 2.0 } else { 0.5 }], with_copies, |kit, d, loud| { let volts = kit.trigger(0.5)[0]; kit.hit(d, volts, loud) }, |kit| kit.next(&USUAL)) }
}
fn with_copies(copies: usize) -> Kit {
    let mut kit = Kit::new(96e3);
    kit.copies = vec![kit.copies[0].clone(); copies].into();
    kit.room(copies);
    kit
}
/// The capacitor that a closed hi-hat fills is one for all copies: a soft one ends the open hi-hat as a plain one does, and holds the next one down as long.
#[test]
fn a_closed_hat_ends_an_open_one_in_any_copy() {
    use Drum::*;
    let play = |strokes: [(f64, Drum, f32); 2]| {
        let mut kit = Kit::new(96e3);
        (0..38400).map(|i| {
            for (at, d, loud) in strokes { if i == (at * 96.0) as usize { let volts = kit.trigger(0.5)[0]; kit.hit(d, volts, loud) } }
            kit.next(&USUAL)
        }).collect::<Vec<_>>()
    };
    // dB of the open one beside a closed one, 20 ms from so many after the second stroke
    let open = |first: (f64, Drum, f32), then: (f64, Drum, f32), ms: f64| {
        let whisper = |s: (f64, Drum, f32)| if s.1 == OpenHat { (s.0, s.1, 1e-5) } else { s };
        let (both, without) = (play([first, then]), play([whisper(first), whisper(then)]));
        let from = ((then.0 + ms) * 96.0) as usize;
        10.0 * (from..from + 1920).map(|i| (both[i] - without[i]) as f64).map(|y| y * y).sum::<f64>().log10()
    };
    assert_eq!(listed("hats").part("R135").number(), CHOKE_R);
    for ms in [20.0, 60.0, 140.0] {
        let [plain, soft] = [1.0, 0.2].map(|loud| open((0.0, OpenHat, 1.0), (100.0, ClosedHat, loud), ms));
        println!("CHOKE: {ms} ms after a closed one the open one is at {plain:.1} dB, after a soft one {soft:.1}");
        // at first a plain one also bends what the other sends through the same transistor
        assert!(ms < 60.0 || (soft - plain).abs() < 3.0, "{ms} ms");
    }
    for ms in [0.0, 20.0, 60.0] {
        let [plain, soft] = [1.0, 0.2].map(|loud| open((0.0, ClosedHat, loud), (30.0, OpenHat, 1.0), ms));
        println!("HELD: {ms} ms into an open one, 30 ms after a closed one, {plain:.1} dB, after a soft one {soft:.1}");
        assert!((soft - plain).abs() < 2.0, "{ms} ms");
    }
}
/// Fewer copies change nothing that rings already.
#[test]
fn fewer_copies_let_what_rings_ring_on() {
    use Drum::*;
    let play = |room: usize| {
        let mut kit = Kit::new(96e3);
        for loud in [0.9, 0.5, 0.25, 0.1] { for d in [LowTom, OpenHat, Cymbal] { let volts = kit.trigger(0.5)[0]; kit.hit(d, volts, loud) } }
        (0..9600).map(|i| { if i == 2000 { kit.room(room) } kit.next(&USUAL) }).collect::<Vec<_>>()
    };
    assert!(play(COPIES) == play(2));
}
