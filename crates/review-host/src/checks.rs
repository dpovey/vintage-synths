//! What every plug-in gets. Each prints its figures and stops the test only for what no plug-in may do.

use super::*;

/// How a plug-in is set up for one case, after it was made and before it is activated.
pub type Setup = fn(&mut Rig);
/// What it is played: the notes, if it takes any, over whatever the case has at its inputs.
pub struct Unit {
    pub name: &'static str,
    pub make: fn() -> Rig,
    pub cases: &'static [(&'static str, Setup)],
    pub notes: &'static [(f32, [u8; 3])],
    pub side: bool,
}

pub const RATES: [f64; 5] = [44100.0, 48000.0, 88200.0, 96000.0, 192000.0];

/// 13 s of a public-domain reading; where it is from is in notes/vocoder.md.
pub fn voice(rate: f64, seconds: f32) -> Vec<f32> {
    let file = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../demo/talke77-voice.wav")).unwrap();
    let x: Vec<f32> = file[44..].chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0).collect();
    (0..(seconds as f64 * rate) as usize).map(|i| {
        let at = i as f64 * 48000.0 / rate;
        let (a, t) = (at as usize, at.fract() as f32);
        let get = |i: usize| x[i % x.len()];
        get(a) + (get(a + 1) - get(a)) * t
    }).collect()
}
pub fn saw(rate: f64, seconds: f32, hz: f64, level: f32) -> Vec<f32> {
    (0..(seconds as f64 * rate) as usize).map(|i| level * (2.0 * (hz * i as f64 / rate).fract() as f32 - 1.0)).collect()
}
pub fn sine(rate: f64, seconds: f32, hz: f64, level: f32) -> Vec<f32> {
    (0..(seconds as f64 * rate) as usize).map(|i| level * (std::f64::consts::TAU * (hz * i as f64 / rate).fract()).sin() as f32).collect()
}
pub fn peak(x: &[f32]) -> f32 { x.iter().filter(|x| x.is_finite()).fold(0.0, |m, x| m.max(x.abs())) }
pub fn rms(x: &[f32]) -> f32 { (x.iter().map(|x| (*x as f64).powi(2)).sum::<f64>() / x.len().max(1) as f64).sqrt() as f32 }
pub fn bad(x: &[f32]) -> usize { x.iter().filter(|x| !x.is_finite()).count() }
pub fn off(a: &[f32], b: &[f32]) -> (f32, usize) { a.iter().zip(b).enumerate().fold((0.0, 0), |m, (i, (a, b))| { let d = (a - b).abs(); if d > m.0 || !d.is_finite() { (d, i) } else { m } }) }
/// The first sample that differs at all.
pub fn first(a: &[f32], b: &[f32]) -> Option<usize> { a.iter().zip(b).position(|(a, b)| a.to_bits() != b.to_bits()) }
pub fn both(y: &[Vec<f32>; 2]) -> Vec<f32> { y.concat() }

impl Unit {
    pub fn rig(&self, case: usize, rate: f64) -> Rig {
        let mut r = (self.make)();
        (self.cases[case].1)(&mut r);
        r.activate(rate);
        r
    }
    pub fn take(&self, rate: f64, seconds: f32) -> Take {
        let t = Take::new(&voice(rate, seconds)).midi(&self.notes.iter().map(|(s, m)| ((*s as f64 * rate) as usize, *m)).collect::<Vec<_>>());
        if self.side { t.side(&saw(rate, seconds, 110.0, 0.2)) } else { t }
    }

    pub fn rates(&self) {
        for (c, (case, _)) in self.cases.iter().enumerate() {
            let mut base = 0.0;
            for rate in RATES {
                let mut r = self.rig(c, rate);
                let y = both(&r.play(&self.take(rate, 1.5).blocks(&[1, 37, 64, 511, 1024, 3, 480, 333])));
                let took = r.took;
                let q = r.play(&Take::silence((rate * 0.2) as usize).midi(&[(0, [0xB0, 123, 0])]));
                drop(q);
                if base == 0.0 { base = rms(&y) }
                println!("RATES {} [{case}] {rate}: peak {:.3}, {:+.2} dB against 44.1, bad {}, took {took}", self.name, peak(&y), 20.0 * (rms(&y) / base).log10(), bad(&y));
                assert_eq!((bad(&y), took), (0, 0));
            }
        }
    }
    pub fn blocks(&self) {
        for (c, (case, _)) in self.cases.iter().enumerate() {
            for layout in 0..3 {
                let play = |b: &[usize]| {
                    let mut r = (self.make)();
                    r.layout(layout);
                    (self.cases[c].1)(&mut r);
                    r.activate(48000.0);
                    let mut t = self.take(48000.0, 1.5);
                    // a second of silence, so that what rests does so, and then more
                    let n = t.frames;
                    for x in [&mut t.main, &mut t.side].into_iter().flatten().flatten() { x.extend(vec![0.0; 48000 + 77]); x.extend_from_within(..12000) }
                    t.frames = n + 48077 + 12000;
                    let y = r.play(&t.blocks(b));
                    if layout == 2 { y[0].clone() } else { both(&y) }
                };
                let a = play(&[1024]);
                let d: Vec<_> = [vec![1], vec![37], vec![333], vec![32], vec![4096], vec![5, 700, 64, 1]].iter().map(|b| { let y = play(b); let (d, at) = off(&a, &y); format!("{b:?}: {d:.1e} at {at} (first {:?})", first(&a, &y)) }).collect();
                println!("BLOCKS {} [{case}] layout {layout}, peak {:.2}: {}", self.name, peak(&a), d.join(", "));
            }
        }
    }
    /// Random MIDI and automation of every parameter, with the host's resets; then as it was, and it has to play as at first.
    pub fn abuse(&self, seed: u32) {
        let mut r = self.rig(0, 48000.0);
        let was: Vec<(usize, f64)> = (0..r.params.len()).map(|i| (i, r.get(i))).collect();
        let t = self.take(48000.0, 1.0);
        let clean = both(&r.play(&t));
        let mut x = seed;
        let mut rnd = move || { x ^= x << 13; x ^= x >> 17; x ^= x << 5; x };
        let source = voice(48000.0, 13.0);
        let (mut worst, mut wrong, mut where_) = (0.0f32, 0, 0);
        for i in 0..3000usize {
            let n = 1 + (rnd() % 700) as usize;
            let from = (rnd() as usize) % (source.len() - n);
            let loud = [0.0, 0.3, 1.0, 30.0][(rnd() % 4) as usize];
            let chunk: Vec<f32> = source[from..from + n].iter().map(|x| x * loud).collect();
            let mut t = Take::new(&chunk).blocks(&[n]);
            if self.side { t = t.side(&chunk) }
            for _ in 0..rnd() % 12 {
                let when = (rnd() as usize) % n;
                let what = if rnd() % 2 == 0 {
                    let k = [0x80, 0x90, 0x90, 0xA0, 0xB0, 0xB0, 0xD0, 0xE0][(rnd() % 8) as usize] as u8 | (rnd() % 16) as u8;
                    What::Midi([k, (rnd() % 128) as u8, (rnd() % 128) as u8])
                } else {
                    let i = (rnd() as usize) % r.params.len();
                    let p = &r.params[i];
                    let v = p.min + (p.max - p.min) * [0.0, 1.0, (rnd() % 1001) as f64 / 1000.0][(rnd() % 3) as usize];
                    What::Set(i, if p.stepped { v.round() } else { v })
                };
                t.events.push((when, what));
            }
            t.events.sort_by_key(|e| e.0);
            t.song = Some(|at, sr| (true, 3.7 + at as f64 / sr * 2.0, 120.0));
            let y = both(&r.play(&t));
            wrong += bad(&y);
            if peak(&y) > worst { (worst, where_) = (peak(&y), i) }
            if i % 500 == 499 { r.start() }
            if i % 700 == 699 { r.reset() }
        }
        // the wheels, pedals and pressure too
        let all: Vec<_> = (0..16).flat_map(|c| [(0, [0xB0 | c, 121, 0]), (0, [0xB0 | c, 123, 0])]).collect();
        r.set_all(&was);
        r.play(&Take::silence(4800).midi(&all));
        r.reset();
        let after = both(&r.play(&t));
        println!("ABUSE {} seed {seed}: bad {wrong}, peak {worst:.2} in block {where_}, took {}; the clean take afterwards is off by {:.1e} of {:.2}", self.name, r.took, off(&after, &clean).0, peak(&clean));
        assert_eq!((wrong, r.took), (0, 0));
    }
    /// A host may leave an input out, and may give an input and the output the same memory. What is left out is silence, and the rest sounds the same, whatever the
    /// output buffer holds before.
    pub fn inputs(&self) {
        let sr = 48000.0;
        let mut wrong = vec![];
        for (c, (case, _)) in self.cases.iter().enumerate() {
            let full = self.take(sr, 1.5);
            let quiet = Some([vec![0.0; full.frames], vec![0.0; full.frames]]);
            let quiet_side = full.side.as_ref().and(quiet.clone());
            let mut row = String::new();
            let play = |main: &Option<[Vec<f32>; 2]>, side: &Option<[Vec<f32>; 2]>, dirt, same| both(&self.rig(c, sr).play(&Take { main: main.clone(), side: side.clone(), dirt, same, ..full.clone() }));
            // what the host gives, and what it should sound like
            for (what, [main, side], [as_main, as_side]) in [
                ("both", [&full.main, &full.side], [&full.main, &full.side]), ("side missing", [&full.main, &None], [&full.main, &quiet_side]),
                ("main missing", [&None, &full.side], [&quiet, &full.side]), ("all missing", [&None, &None], [&quiet, &quiet_side]),
            ] {
                let y = play(as_main, as_side, 0.0, None);
                assert_eq!(bad(&y), 0);
                let mut far = off(&y, &play(main, side, 0.5, None)).0;
                // the same memory for an input and the output; only the main one may be offered that way, but the side chain's has to outlive the silence too
                for place in [Place::Main, Place::Side].into_iter().filter(|p| *p == Place::Main || main.is_none()) { far = far.max(off(&y, &play(main, side, 0.5, Some(place))).0) }
                row += &format!(" | {what}: rms {:.4}, off by {far:.1e}", rms(&y));
                if far != 0.0 { wrong.push((*case, what)) }
            }
            println!("INPUTS {} [{case}]{row}", self.name);
        }
        assert!(wrong.is_empty(), "{wrong:?}");
    }
    pub fn bad_input(&self) {
        let sr = 48000.0;
        for (c, (case, _)) in self.cases.iter().enumerate() {
            let t = self.take(sr, 3.0);
            for place in 0..if self.side { 2 } else { 1 } {
                for (what, x) in [("NaN", f32::NAN), ("inf", f32::INFINITY), ("-inf", f32::NEG_INFINITY), ("1e30", 1e30), ("999", 999.0)] {
                    let with = |x: f32| {
                        let mut t = t.clone();
                        for c in [&mut t.main, &mut t.side][place].as_mut().unwrap() { c[9000] = x; c[24000..25000].fill(x) }
                        let mut r = self.rig(c, sr);
                        both(&r.play(&t))
                    };
                    let (y, z) = (with(x), with(0.0));
                    let n = t.frames;
                    let late = off(&y[73000..n], &z[73000..n]).0;
                    println!("BAD {} [{case}] {what} at {}: bad {}, peak {:.2} (clean {:.2}), off by {:.1e}; from 1 s after by {late:.1e}", self.name, ["the input", "the side"][place], bad(&y), peak(&y), peak(&z), off(&y, &z).0);
                    assert_eq!(bad(&y), 0);
                }
            }
        }
    }
    /// What is heard after the host's reset, with silence at the inputs and no key; and whether the same take then sounds as at first.
    pub fn reset(&self) {
        let sr = 48000.0;
        for (c, (case, _)) in self.cases.iter().enumerate() {
            let t = self.take(sr, 1.0);
            let mut quiet = Take::silence(48000);
            if self.side { quiet = quiet.side(&vec![0.0; 48000]) }
            let mut r = self.rig(c, sr);
            let new = both(&r.play(&t));
            r.reset();
            let y = both(&r.play(&quiet));
            let rest = both(&self.rig(c, sr).play(&quiet));
            r.reset();
            let again = both(&r.play(&t));
            r.start();
            let third = both(&r.play(&t));
            println!("RESET {} [{case}] took {}: heard after it {:.1e} (a new one gives {:.1e}, off by {:.1e}); the take again off by {:.1e} and {:.1e} of {:.2}", self.name, r.took, peak(&y), peak(&rest), off(&y, &rest).0,
                off(&new, &again).0, off(&new, &third).0, peak(&new));
            assert_eq!(r.took, 0);
        }
    }
    pub fn rate_and_back(&self) {
        for (c, (case, _)) in self.cases.iter().enumerate() {
            let mut r = self.rig(c, 48000.0);
            let t = self.take(48000.0, 1.0);
            let first = both(&r.play(&t));
            r.activate(96000.0);
            let q = both(&r.play(&Take::silence(9600)));
            let mid = both(&r.play(&self.take(96000.0, 1.0)));
            r.activate(48000.0);
            let back = both(&r.play(&t));
            println!("RATE {} [{case}] quiet at 96k {:.1e}, there bad {} rms {:.4} (48k {:.4}); back off by {:.1e}", self.name, peak(&q), bad(&mid), rms(&mid), rms(&first), off(&first, &back).0);
        }
    }
    pub fn state(&self) {
        for seed in [7u32, 99, 12345] {
            let mut x = seed;
            let mut rnd = move || { x ^= x << 13; x ^= x >> 17; x ^= x << 5; x };
            let mut a = (self.make)();
            let all: Vec<_> = a.params.iter().enumerate().map(|(i, p)| { let v = p.min + (p.max - p.min) * (rnd() % 1001) as f64 / 1000.0; (i, if p.stepped { v.round() } else { v }) }).collect();
            a.set_all(&all);
            let saved = a.save();
            let mut b = (self.make)();
            assert!(b.load(&saved));
            let wrong: Vec<_> = (0..a.params.len()).filter(|i| (a.get(*i) - b.get(*i)).abs() > 1e-6).map(|i| a.params[i].name.clone()).collect();
            // and once more while it plays
            let mut c = (self.make)();
            c.activate(48000.0);
            c.play(&self.take(48000.0, 0.3));
            assert!(c.load(&saved));
            c.play(&Take::silence(4800));
            c.reset();
            let same = b.save() == saved;
            a.activate(48000.0);
            b.activate(48000.0);
            let t = self.take(48000.0, 1.0);
            let [ya, yb, yc] = [&mut a, &mut b, &mut c].map(|r| both(&r.play(&t)));
            println!("STATE {} seed {seed}: wrong {wrong:?}, saved again the same {same}, sound off by {:.1e} (loaded while it played: {:.1e}) of {:.2}", self.name, off(&ya, &yb).0, off(&ya, &yc).0, peak(&ya));
            assert!(wrong.is_empty());
        }
    }
    /// Every patch of the library: its level, what it takes, and what a reset leaves of it.
    pub fn patches(&self, id: &str) {
        let sr = 48000.0;
        let dir = format!("{}/../../patches/{id}", env!("CARGO_MANIFEST_DIR"));
        let mut all: Vec<_> = ["house", "songs"].iter().filter_map(|d| std::fs::read_dir(format!("{dir}/{d}")).ok()).flatten().map(|x| x.unwrap().path()).filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
        all.sort();
        let t = self.take(sr, 1.0);
        let mut quiet = Take::silence(24000);
        if self.side { quiet = quiet.side(&vec![0.0; 24000]) }
        for f in &all {
            let mut r = (self.make)();
            r.patch(f);
            r.activate(sr);
            let y = both(&r.play(&t));
            r.reset();
            let q = both(&r.play(&quiet));
            r.reset();
            let again = both(&r.play(&t));
            let rest = { let mut n = (self.make)(); n.patch(f); n.activate(sr); both(&n.play(&quiet)) };
            let (o, a) = (off(&q, &rest).0, off(&y, &again).0);
            let odd = if o > 1e-7 || a > 1e-7 || peak(&y) > 1.5 || peak(&y) < 1e-3 { "  <--" } else { "" };
            println!("PATCH {} {}: peak {:.2}, bad {}, took {}, after a reset off a new one by {o:.1e}, the take again by {a:.1e}{odd}", self.name, f.file_stem().unwrap().to_str().unwrap(), peak(&y), bad(&y), r.took);
            assert_eq!((bad(&y), r.took), (0, 0));
        }
    }
    /// A loud sound, exact digital silence, then a soft one: against a unit that never heard the loud one, and against one that got -160 dB of noise instead of silence.
    pub fn soft_after_silence(&self) {
        let sr = 48000.0;
        for (c, (case, _)) in self.cases.iter().enumerate() {
            for level in [0.1f32, 0.001, 0.00005] {
                let play = |loud: f32, floor: f32| {
                    let mut x: Vec<f32> = voice(sr, 1.0).iter().map(|x| x * loud).collect();
                    let mut n = 1u32;
                    x.extend((0..4 * 48000).map(|_| { n = n.wrapping_mul(1664525).wrapping_add(1013904223); floor * (n as i32 as f32 / i32::MAX as f32) }));
                    x.extend(sine(sr, 1.0, 220.0, level));
                    let mut r = self.rig(c, sr);
                    let mut t = Take::new(&x).blocks(&[1024]);
                    if self.side { t = t.side(&x) }
                    let y = r.play(&t);
                    y[0][5 * 48000..].to_vec()
                };
                let y = play(1.0, 0.0);
                let (new, noisy) = (play(0.0, 0.0), play(1.0, 1e-8));
                println!("SOFT {} [{case}] {level}: rms {:.2e}, a new one's {:.2e} (off by {:.1e}), after noise {:.2e} (off by {:.1e}); first 50 ms {:.2e}, {:.2e}, {:.2e}", self.name, rms(&y), rms(&new), off(&y, &new).0, rms(&noisy), off(&y, &noisy).0,
                    rms(&y[..2400]), rms(&new[..2400]), rms(&noisy[..2400]));
            }
        }
    }
}

/// The frequency nearest to `guess`, from how fast the phase turns against it, over all of `y`.
pub fn frequency(y: &[f32], rate: f64, guess: f64) -> f64 {
    let part = |r: std::ops::Range<usize>| {
        let n = r.len() as f64;
        let (mut c, mut s) = (0.0, 0.0);
        for (k, i) in r.enumerate() {
            let w = 0.5 - 0.5 * (std::f64::consts::TAU * k as f64 / n).cos();
            let p = std::f64::consts::TAU * (guess * i as f64 / rate).fract();
            c += w * y[i] as f64 * p.cos();
            s -= w * y[i] as f64 * p.sin();
        }
        s.atan2(c)
    };
    let n = y.len();
    let (len, steps) = (n / 4, 24);
    let hop = (n - len) / steps;
    let phases: Vec<f64> = (0..=steps).map(|i| part(i * hop..i * hop + len)).collect();
    let turned: f64 = phases.windows(2).map(|w| { let d = w[1] - w[0]; d - std::f64::consts::TAU * (d / std::f64::consts::TAU).round() }).sum();
    guess + turned / std::f64::consts::TAU * rate / (hop * steps) as f64
}
/// How much of `y` is at this frequency, as a sine's peak.
pub fn level_at(y: &[f32], rate: f64, hz: f64) -> f64 {
    let n = y.len() as f64;
    let (mut c, mut s) = (0.0, 0.0);
    for (i, y) in y.iter().enumerate() {
        let u = std::f64::consts::TAU * i as f64 / n;
        let w = 0.35875 - 0.48829 * u.cos() + 0.14128 * (2.0 * u).cos() - 0.01168 * (3.0 * u).cos();
        let p = std::f64::consts::TAU * (hz * i as f64 / rate).fract();
        c += w * *y as f64 * p.cos();
        s += w * *y as f64 * p.sin();
    }
    2.0 * c.hypot(s) / (0.35875 * n)
}
pub fn db(x: f64) -> f64 { 20.0 * x.max(1e-12).log10() }

/// Defines the tests of a unit.
#[macro_export]
macro_rules! checks {
    ($unit:expr) => {
        #[test] fn rates() { $unit.rates() }
        #[test] fn blocks() { $unit.blocks() }
        #[test] fn abuse_1() { $unit.abuse(0x1234567) }
        #[test] fn abuse_2() { $unit.abuse(0x7654321) }
        #[test] fn inputs() { $unit.inputs() }
        #[test] fn bad_input() { $unit.bad_input() }
        #[test] fn reset() { $unit.reset() }
        #[test] fn rate_and_back() { $unit.rate_and_back() }
        #[test] fn state() { $unit.state() }
        #[test] fn soft_after_silence() { $unit.soft_after_silence() }
    };
}
