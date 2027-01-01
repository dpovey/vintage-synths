use super::*;
use crate::{bench, breadboard::{Change, Chip, Kind, List}, steps::Steps};
use std::sync::Mutex;
use std::f64::consts::TAU;

/// The circuit by itself, as the effect plays it: volts at the jack, left and right, and what comes to the live end of the volume pot.
struct Path(Player<2>);
impl Path {
    fn new(sample_rate: f64) -> Self {
        Self::of(parts(), sample_rate)
    }
    fn of(list: List, sample_rate: f64) -> Self {
        Self(Board::new(list, vec![], &[0.15; 2], sample_rate, Some(WRITTEN), false).unwrap().1)
    }
    /// With a chip that is faster or slower.
    fn with(hertz: f64, sample_rate: f64) -> Self {
        let mut list = parts();
        for p in &mut list.parts { if let Kind::Chip(t) = p.kind { p.kind = Kind::Chip(Box::leak(Box::new(Chip { hertz, ..*t }))) } }
        Self::of(list, sample_rate)
    }
    /// How many ohms are left of the pots of distortion and filter.
    fn ohms(&mut self, ohms: [f64; 2]) {
        for (i, x) in ohms.into_iter().enumerate() { self.0.turn(i, x / 100e3) }
    }
    fn process(&mut self, volts: [f64; 2]) -> [f64; 2] {
        self.0.process(volts)
    }
    fn netlist(ohms: [f64; 2]) -> String {
        let mut w = parts().wired(&[]).unwrap();
        for (pot, x) in w.pots.iter().zip(ohms) { w.circuit.resize(pot.1, 1.0 / x) }
        w.circuit.netlist(&w.inputs, &w.outputs, &w.given)
    }
    fn troubles(&mut self) -> [usize; 2] {
        let s = self.0.steps();
        [s.strayed, s.missed]
    }
}

/// `rat_written.rs` is the circuit's list of sums as code. After a change to the circuit or to `steps`: `WRITE=1 cargo test -p synth-dsp rat::tests::the_code_is`.
#[test]
fn the_code_is_that_of_the_circuit() {
    let w = parts().wired(&[]).unwrap();
    bench::code_is_current(concat!(env!("CARGO_MANIFEST_DIR"), "/src/fx/rat_written.rs"), "rat_circuit.rs", |rate| Steps::by(WRITTEN, &w.circuit, &w.inputs, &w.outputs, rate).unwrap());
}
/// `scripts/rat_circuit.py wiring` asks for it, and compares it with its own.
#[test]
fn netlist() {
    bench::hand_over(&Path::netlist([100e3, 15e3]));
}
/// `scripts/fxmatch.py` plays it by this.
#[test]
fn plays() {
    bench::play(|job| {
        let mut path = Path::with(job.knob("hertz"), job.rate);
        path.ohms([job.knob("distortion"), job.knob("filter")]);
        move |volts| path.process([volts; 2])[0]
    });
}

/// What the effect runs the circuit at, from a host at 48 kHz.
const RATE: f64 = 384_000.0;
/// The filter at half.
const HALF: f64 = 15e3;
fn db(x: f64) -> f64 {
    20.0 * x.log10()
}
fn rms(x: &[f32]) -> f64 {
    db((x.iter().map(|x| (x * x) as f64).sum::<f64>() / x.len() as f64).sqrt().max(1e-12))
}
fn most(x: &[f32]) -> f32 {
    x.iter().fold(0.0f32, |m, x| m.max(x.abs()))
}
fn sine(sr: f64, hz: f64, loud: f64, seconds: f64) -> Vec<f32> {
    (0..(sr * seconds) as usize).map(|i| (loud * (TAU * hz * i as f64 / sr).sin()) as f32).collect()
}
/// The same sound at both sides, with the knobs at `v`; what comes out at the left.
fn through(r: &mut Rat, v: [f32; 3], x: &[f32]) -> Vec<f32> {
    let (mut l, mut right) = (x.to_vec(), x.to_vec());
    r.run(&v, &mut l, &mut right);
    l
}
/// The numbers are those that `scripts/rat_circuit.py tested` prints.
#[test]
fn it_is_the_circuit_that_ngspice_has() {
    for (ohms, theirs) in [
        (1.0, [-2.14, -1.7, -1.69, -2.09, -4.76, -11.04]), (15e3, [23.0, 30.23, 36.29, 46.51, 38.19, 22.65]), (100e3, [39.41, 47.0, 55.3, 51.78, 37.62, 22.59]),
    ] {
        let (mut path, tones) = (Path::new(RATE), [30.0, 100.0, 300.0, 1000.0, 3000.0, 8000.0]);
        path.ohms([ohms, HALF]);
        let all = bench::answers(RATE, tones, 1e-6, 1.0, |x| path.process([x; 2])[0]);
        for ((hz, first), theirs) in tones.into_iter().zip(all).zip(theirs) {
            let ours = db(first * 1e6);
            println!("{ohms} ohms, {hz} Hz: {ours:.2} dB, ngspice {theirs}");
            assert!((ours - theirs).abs() < 0.05);
        }
    }
    // ohms, hertz and volts in; volts of the first harmonic, and the second to the fifth below it
    for (ohms, hz, volts, theirs) in [
        (1.0, 110.0, 0.3, [0.2461, -51.8, -56.3, -103.6, -68.2]), (1.0, 1000.0, 0.1, [0.0786, -61.7, -90.5, -139.2, -120.5]), (1.0, 1000.0, 1.0, [0.3939, -46.0, -22.0, -59.8, -30.7]),
        (1.0, 2500.0, 0.3, [0.1894, -55.0, -41.1, -81.9, -47.3]), (15e3, 110.0, 0.01, [0.3355, -49.2, -39.9, -81.6, -49.7]), (15e3, 110.0, 0.3, [0.6789, -18.0, -10.2, -18.3, -16.0]),
        (15e3, 1000.0, 0.003, [0.4844, -46.1, -20.2, -58.6, -47.4]), (15e3, 1000.0, 0.1, [0.6473, -19.4, -12.8, -22.8, -21.5]), (15e3, 1000.0, 1.0, [0.6531, -31.2, -12.2, -34.3, -19.5]),
        (15e3, 2500.0, 0.3, [0.5231, -22.3, -16.6, -28.1, -26.3]), (100e3, 110.0, 0.01, [0.6513, -50.9, -11.4, -55.6, -17.6]), (100e3, 110.0, 0.3, [0.6794, -18.1, -10.1, -18.5, -15.9]),
        (100e3, 1000.0, 0.003, [0.5598, -47.4, -15.7, -55.5, -27.8]), (100e3, 1000.0, 0.1, [0.6477, -19.3, -12.8, -22.6, -21.5]), (100e3, 1000.0, 1.0, [0.6534, -31.3, -12.2, -34.5, -19.5]),
        (100e3, 2500.0, 0.3, [0.5234, -22.3, -16.6, -28.1, -26.3]),
    ] {
        let mut path = Path::new(RATE);
        path.ohms([ohms, HALF]);
        let y: [f64; 5] = bench::harmonics(RATE, hz, volts, 1.0, |x| path.process([x; 2])[0]);
        let ours: Vec<f64> = y[1..].iter().map(|x| db(x / y[0])).collect();
        println!("{ohms} ohms, {hz} Hz, {volts} V: {:.4} {ours:.1?}, ngspice {theirs:?}, {:?}", y[0], path.troubles());
        assert!((y[0] / theirs[0] - 1.0).abs() < 0.003 && path.troubles()[1] == 0);
        for (ours, theirs) in ours.iter().zip(&theirs[1..]) { if *theirs > -60.0 { assert!((ours - theirs).abs() < 0.5) } }
    }
}
/// The code and the lists say the same to the last bit, and opening a diode at once changes no more than the rounds leave open.
#[test]
fn code_lists_and_short_cuts_agree() {
    let play = |loud: f64, change: fn(&mut Steps<2>)| {
        let mut path = Path::new(RATE);
        change(path.0.steps());
        let mut noise = crate::Noise::new(5);
        let y: Vec<_> = (0..96_000).map(|i| {
            if i % 4800 == 0 { path.ohms([100e3 * (i as f64 / 96e3), 50e3 - 0.5 * i as f64]) }
            path.process([loud * (TAU * 147.0 * i as f64 / RATE).sin(), 0.3 * loud * noise.next() as f64])
        }).collect();
        (y, path.troubles()[1])
    };
    let far = |a: &[[f64; 2]], b: &[[f64; 2]]| a.iter().flatten().zip(b.iter().flatten()).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
    let (code, missed) = play(1.0, |_| ());
    assert!(missed == 0 && code == play(1.0, |s| s.by_lists()).0);
    let other = far(&code, &play(1.0, |s| s.opens_at(1e-6)).0);
    println!("opened elsewhere {other:.1e} V");
    assert!(other < 1e-3);
}
/// It amplifies 1300 times at most, and a clipper gives none of that on.
#[test]
fn a_microvolt_is_not_heard() {
    for ohms in [1.0, 15e3, 100e3] {
        let play = |nudge: f64| {
            let mut path = Path::new(RATE);
            path.ohms([ohms, HALF]);
            (0..192_000).map(|i| path.process([0.3 * (TAU * 110.0 * i as f64 / RATE).sin() + if i % 2 == 0 { nudge } else { 0.0 }; 2])[0]).collect::<Vec<f64>>()
        };
        let most = play(0.0).iter().zip(play(1e-6)).fold(0.0f64, |m, (a, b)| m.max((a - b).abs()));
        println!("{ohms} ohms: {most:.1e} V");
        assert!(most < 1e-3);
    }
}
/// Noise far too loud, of which the effect lets ten times full scale in, the knobs jumping, and what is no number: it always finds an answer, and is at rest again after `clear`.
#[test]
fn nothing_throws_it_off() {
    let mut r = Rat::new(48_000.0);
    let mut noise = crate::Noise::new(3);
    for i in 0..150 {
        let mut x: Vec<f32> = (0..480).map(|_| 30.0 * noise.next()).collect();
        let mut y: Vec<f32> = x.iter().map(|x| 0.01 * x).collect();
        if i % 10 == 0 { (x[7], y[9]) = (crate::door::MOST, -crate::door::MOST) }
        r.hands = None;
        r.run(&std::array::from_fn::<_, 3, _>(|_| 0.5 + 0.5 * noise.next()), &mut x, &mut y);
        assert!(x.iter().chain(&y).all(|x| x.abs() < 5.0));
    }
    let s = r.player.steps();
    println!("strayed and missed: {}, {}", s.strayed, s.missed);
    assert_eq!(s.missed, 0);
    r.clear();
    // with the knobs where it was made: a chip's input takes a little current through DISTORTION, which is worth 35 µV elsewhere
    let rest = most(&through(&mut r, [0.5, 0.5, 1.0], &[0.0; 4800]));
    println!("at rest {rest:.1e}");
    assert!(rest < 1e-6);
}
/// A knob by itself makes no sound, and a host's coarse steps add little to what a smooth hand does.
#[test]
fn the_knobs_neither_click_nor_zip() {
    let turn = |x: &[f32], which: usize, block: usize| {
        let mut r = Rat::new(48e3);
        let mut out = vec![];
        for (i, x) in x.chunks(block).enumerate() {
            let mut v = [0.5, 0.5, 0.5];
            v[which] = 0.5 - 0.5 * (TAU as f32 * 2.0 * (i * block) as f32 / 48e3).cos();
            out.extend(through(&mut r, v, x));
        }
        out
    };
    for which in 0..3 {
        let silent = most(&turn(&[0.0; 48_000], which, 480));
        let tone = sine(48e3, 440.0, 0.1, 1.0);
        let (stepped, smooth) = (turn(&tone, which, 512), turn(&tone, which, 1));
        let off: Vec<f32> = stepped[4800..].iter().zip(&smooth[4800..]).map(|(a, b)| a - b).collect();
        // the steps come later than the hand by up to a block; what clicks would be are the quickest changes
        let quick = |x: &[f32]| most(&x.windows(3).map(|w| w[0] - 2.0 * w[1] + w[2]).collect::<Vec<_>>());
        println!("knob {which}: silence {silent:.1e}; a tone {:.1} dB off a smooth hand's, bends {:.3} against {:.3}", rms(&off) - rms(&smooth[4800..]), quick(&stepped[4800..]), quick(&smooth[4800..]));
        assert!(silent < 1e-5 && quick(&stepped[4800..]) < 1.1 * quick(&smooth[4800..]));
    }
}
/// A knob that moves while nothing plays is there when the next note comes.
#[test]
fn it_moves_in_silence() {
    let first = |before: [f32; 3]| {
        let mut slot = Slot::new(&INFO, 48e3);
        let mut play = |v: [f32; 3], mut x: Vec<f32>| { let mut r = x.clone(); slot.process(true, &v, &mut x, &mut r); x };
        play(before, sine(48e3, 440.0, 0.1, 0.5));
        play(before, vec![0.0; 240_000]);
        play([0.2, 0.9, 0.5], vec![0.0; 24_000]);
        rms(&play([0.2, 0.9, 0.5], sine(48e3, 440.0, 0.1, 0.02)))
    };
    let (moved, there) = (first([1.0, 0.0, 1.0]), first([0.2, 0.9, 0.5]));
    println!("moved in silence {moved:.3} dB, there all the time {there:.3}");
    // the clipper's capacitor keeps some of its charge for 20 seconds, so what was played before is still there by a tenth of a dB
    assert!((moved - there).abs() < 0.2);
}
/// At the usual rates it is as loud as at 48 kHz.
#[test]
fn other_rates_agree() {
    for (hz, loud, v) in [(110.0, 0.1, [1.0, 0.0, 1.0]), (1000.0, 0.1, [0.5, 0.5, 1.0]), (5000.0, 0.3, [1.0, 0.0, 1.0]), (3000.0, 0.01, [0.0, 0.0, 1.0])] {
        let play = |sr: f64| { let y = through(&mut Rat::new(sr as f32), v, &sine(sr, hz, loud, 1.0)); rms(&y[y.len() / 2..]) };
        let at_48 = play(48e3);
        for sr in [44.1e3, 88.2e3, 96e3, 192e3] {
            let level = play(sr);
            println!("{hz} Hz, {v:?} at {sr}: {level:.2} dB, {at_48:.2} at 48 kHz");
            assert!((level - at_48).abs() < 0.1);
        }
    }
}
/// The worst that it can be asked for: DISTORTION up, FILTER open.
#[test]
fn clipping_folds_little_back() {
    let sr = 48e3;
    for (hz, limit) in [(441.7, -70.0), (1102.0, -65.0), (3110.0, -60.0), (5002.0, -55.0)] {
        for loud in [0.1, 0.3, 1.0] {
            let y = through(&mut Rat::new(sr as f32), [1.0, 0.0, 1.0], &sine(sr, hz, loud, 1.5));
            let y = &y[24_000..72_000];
            // where the harmonics up to the second image of the circuit's own rate would land
            let folded = (1..(800e3 / hz) as usize).map(|n| hz * n as f64).filter(|x| *x > 0.5 * sr).map(|x| (x - sr * (x / sr).round()).abs()).filter(|x| *x > 20.0 && *x < 20e3 && (x % hz).min(hz - x % hz) > 20.0);
            let tones: Vec<f64> = std::iter::once(hz).chain(folded).collect();
            let heard: Vec<f64> = bench::heard(y, sr, &tones).into_iter().map(|x| db(x.max(1e-9))).collect();
            let (first, folded) = (heard[0], heard.into_iter().zip(tones).skip(1).fold((f64::MIN, 0.0), |a, b| if b.0 > a.0 { b } else { a }));
            println!("{hz} Hz at {loud}: folded {:.1} dB at {:.0} Hz", folded.0 - first, folded.1);
            assert!(folded.0 - first < limit);
        }
    }
}
/// The host is told when it has nothing more to say.
#[test]
fn it_is_at_rest_when_its_tail_ends() {
    for (loud, distortion) in [(1.0, 0.0), (1.0, 1.0), (3.0, 1.0)] {
        let mut r = Rat::new(48e3);
        let v = [distortion, 0.5, 1.0];
        through(&mut r, v, &sine(48e3, 110.0, loud, 1.0));
        let y = through(&mut r, v, &vec![0.0; (TAIL_S * 48e3) as usize]);
        let left = |s: f32| most(&y[(s * 48e3) as usize - 480..(s * 48e3) as usize]);
        println!("{loud}, distortion {distortion}: {}", (1..=TAIL_S as usize).map(|s| format!("{:.1e} ", left(s as f32))).collect::<String>());
        assert!(left(TAIL_S) < 1e-4);
    }
}
/// What a host's meters show, at a few settings.
#[test]
fn how_loud_it_is() {
    let (mut noise, mut pink) = (crate::Noise::new(7), crate::Pink::default());
    let x: Vec<f32> = (0..96_000).map(|_| 0.3 * pink.next(noise.next())).collect();
    for distortion in [0.0, 0.25, 0.5, 0.75, 1.0] {
        for loud in [0.1, 1.0] {
            let x: Vec<f32> = x.iter().map(|x| loud * x).collect();
            let y = through(&mut Rat::new(48e3), [distortion, 0.5, INFO.knobs[2].default], &x);
            println!("pink noise at {:.1} dB, distortion {distortion}: {:+.1} dB, peak {:.2}", rms(&x), rms(&y) - rms(&x), most(&y));
            assert!(most(&y) < 1.0);
            // VOLUME starts where music at an ordinary level stays about as loud
            if (distortion, loud) == (0.5, 1.0) { assert!((rms(&y) - rms(&x)).abs() < 1.5) }
        }
    }
}
/// The pedal with another circuit, as a project opens with its knobs there.
fn changed(text: &str, v: [f32; 3]) -> (Arc<Workbench>, Box<dyn Effect>) {
    let bench = Workbench::new(parts());
    bench.read(text);
    let pedal = live(&bench, 48e3, &v);
    assert_eq!(bench.look().changes.len(), text.lines().count(), "{:?}", bench.look().said);
    (bench, pedal)
}
/// What it does alone for so many seconds, at its loudest.
fn alone(pedal: &mut dyn Effect, v: [f32; 3], seconds: f64) -> f32 {
    most(&(0..(48e3 * seconds / 64.0) as usize).flat_map(|_| { let (mut l, mut r) = ([0.0; 64], [0.0; 64]); pedal.run(&v, &mut l, &mut r); l }).collect::<Vec<f32>>())
}
/// Twenty volts at most, whatever the circuit. The filter back to the host's rate would swing past that.
#[test]
fn nothing_louder_than_it_says_leaves() {
    for text in ["D1 out\nD2 out\nsupply = 50\nhalf-supply = 25", "D1 out\nD2 out\nsupply = 50\nhalf-supply = 25\nR5 bridged\nR6 bridged\nC8 out"] {
        let v = [1.0, 0.0, 1.0];
        let (bench, mut pedal) = changed(text, v);
        let (mut x, mut noise) = (sine(48e3, 997.0, 1.0, 0.5), crate::Noise::new(9));
        x.extend((0..24_000).map(|_| noise.next()));
        let mut r = x.clone();
        pedal.run(&v, &mut x, &mut r);
        bench.stop();
        println!("{text:?}: {:.2} V", most(&x));
        assert!((15.0..=20.0).contains(&most(&x)));
    }
}
/// A project's circuit begins at rest with the knobs where they are, each with its own pot.
#[test]
fn a_changed_circuit_begins_in_silence() {
    for v in [[0.1, 1.0, 1.0], [1.0, 0.1, 1.0]] {
        let (bench, mut pedal) = changed("C5 bridged", v);
        let loud = alone(&mut *pedal, v, 0.5);
        bench.stop();
        println!("{v:?}: {loud:.1e}");
        assert!(loud < 1e-4);
    }
}
/// The thread is done.
fn made(bench: &Workbench) {
    while bench.look().busy { std::thread::sleep(std::time::Duration::from_millis(1)) }
}
/// The balance of these moves with DISTORTION. A reset just after it was turned, before anybody has worked out where it rests there, is no louder than the turn: in a project's circuit, and in one
/// that was made while it played.
#[test]
fn a_reset_after_a_turn_is_no_louder_than_the_turn() {
    let mut louder = vec![];
    for text in ["C5 bridged", "C5 bridged\nD1 out\nD2 out", "C6 bridged"] { for (from, to) in [(0.1, 1.0), (1.0, 0.1), (0.5, 0.6), (0.5, 0.45)] {
        let [turned, reset, edited] = ["", "reset", "edit, reset"].map(|what| {
            let v = [from, 0.0, 1.0];
            let (bench, mut pedal) = changed(text, v);
            if what == "edit, reset" { for step in [Workbench::original, Workbench::undo] { step(&bench); made(&bench); alone(&mut *pedal, v, 0.1); } }
            alone(&mut *pedal, v, 0.1);
            if !what.is_empty() { pedal.clear() }
            let loud = alone(&mut *pedal, [to, 0.0, 1.0], 1.0);
            bench.stop();
            db(loud as f64)
        });
        println!("{text:?}, {from} to {to}: {turned:.1} dB, after a reset {reset:.1}, and when it was edited {edited:.1}");
        if reset.max(edited) > turned { louder.push((text, from, to)) }
    } }
    assert!(louder.is_empty(), "{louder:?}");
}
/// Nor is an edit beside that turn: with no reset, made before the first block after one, and while the knobs are on their way.
#[test]
fn an_edit_beside_a_turn_is_no_louder_than_the_turn() {
    let mut louder = vec![];
    for text in ["C5 bridged", "C5 bridged\nD1 out\nD2 out", "C6 bridged"] { for (from, to) in [(0.1, 1.0), (1.0, 0.1)] { for stock in [true, false] {
        // how long after the turn, and whether that came with a reset
        let all = [None, Some((0.0, false)), Some((0.0, true)), Some((0.01, true)), Some((0.027, true))].map(|edit| {
            let (bench, mut pedal) = changed(text, [from, 0.0, 1.0]);
            let hand = Arc::new(Mutex::new([from, 0.0, 1.0]));
            let asked = hand.clone();
            bench.follow(Some(Box::new(move || turns(&*asked.lock().unwrap()))));
            alone(&mut *pedal, [from, 0.0, 1.0], 0.1);
            let to = [to, 0.0, 1.0];
            *hand.lock().unwrap() = to;
            let mut loud = 0.0f32;
            if let Some((after, reset)) = edit {
                if reset { pedal.clear() }
                loud = alone(&mut *pedal, to, after);
                if stock { bench.original() } else { bench.change("R2", Change::Be(Kind::Resistor(2e3)), true); }
                made(&bench);
            }
            loud = loud.max(alone(&mut *pedal, to, 0.6));
            bench.stop();
            db(loud as f64)
        });
        println!("{text:?}, {from} to {to}, {}: the turn {:.1} dB; with the edit {:.1}; after a reset at once, 10 and 27 ms later {:.1?}", if stock { "STOCK" } else { "R2 = 2k" }, all[0], all[1], &all[2..]);
        if all[1..].iter().any(|loud| *loud > all[0] + 0.1) { louder.push((text, from, to, stock)) }
    } } }
    assert!(louder.is_empty(), "{louder:?}");
}
#[test]
#[ignore = "prints how long it takes"]
fn what_it_costs() {
    let chord = |i: usize| [110.0, 164.8, 220.0, 277.2].iter().enumerate().map(|(k, hz)| ((hz * (1.0 + 0.001 * k as f64) * i as f64 / 48000.0).fract() as f32 - 0.5) * 0.5).sum::<f32>();
    let mut noise = crate::Noise::new(3);
    let noise: Vec<f32> = (0..96_000).map(|_| noise.next()).collect();
    for (name, loud) in [("chord", 0.0), ("chord", 0.1), ("chord", 0.4), ("chord", 1.0), ("noise", 0.1), ("noise", 1.0)] {
        for (distortion, moving) in [(0.0, false), (0.5, false), (1.0, false), (0.5, true)] {
            let mut r = Rat::new(48e3);
            let mut turn = 0.0f32;
            let x: Vec<f32> = (0..96_000).map(|i| loud * if name == "chord" { chord(i) } else { noise[i] }).collect();
            // the Mac does other work too, so each block's own time, sorted
            let mut times: Vec<f64> = x.chunks(256).map(|x| { let t = std::time::Instant::now(); turn += if moving { 0.05 } else { 0.0 }; std::hint::black_box(through(&mut r, [distortion + 0.4 * turn.sin(), 0.5, 0.7], x)); t.elapsed().as_secs_f64() * 48e3 / 256.0 }).collect();
            times.sort_by(f64::total_cmp);
            println!("{name} {loud}, distortion {distortion}, moving {moving}: {:.1} % of a core at a quarter of the blocks, {:.1} at half", 100.0 * times[times.len() / 4], 100.0 * times[times.len() / 2]);
        }
    }
    let start = std::time::Instant::now();
    Rat::new(48e3);
    println!("made in {:?}", start.elapsed());
}
