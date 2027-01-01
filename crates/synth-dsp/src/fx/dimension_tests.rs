use super::*;
use crate::bench;
use std::f64::consts::TAU;

/// What the effect runs the circuit at, from a host at 48 kHz.
const RATE: f64 = 96_000.0;
fn db(x: f64) -> f64 { 20.0 * x.max(1e-12).log10() }
fn rms(x: &[f32]) -> f64 { db((x.iter().map(|x| (x * x) as f64).sum::<f64>() / x.len() as f64).sqrt()) }
fn most(x: &[f32]) -> f32 { x.iter().fold(0.0f32, |m, x| m.max(x.abs())) }
fn sine(sr: f64, hz: f64, loud: f64, seconds: f64) -> Vec<f32> {
    (0..(sr * seconds) as usize).map(|i| (loud * (TAU * (hz * i as f64 / sr).fract()).sin()) as f32).collect()
}
/// The same sound at both sides, with the knobs at `v`; both sides of what comes out.
fn through(d: &mut Dimension, v: [f32; 2], x: &[f32]) -> [Vec<f32>; 2] {
    let (mut l, mut r) = (x.to_vec(), x.to_vec());
    d.run(&v, &mut l, &mut r);
    [l, r]
}
const PLACES: [[f32; 2]; 5] = [[0.0, 0.0], [1.0, 0.0], [2.0, 0.0], [3.0, 0.0], [1.0, 1.0]];

/// What `scripts/dimension_circuit.py sweep` prints: hertz, and the lowest and highest volts for the first and the second chip's clock.
#[test]
fn the_clocks_are_moved_as_in_ngspice() {
    for (mode, hertz, theirs) in [(0, 0.2739, [2.7762, 4.3049, 2.3951, 3.9238]), (1, 0.2739, [2.3937, 4.9415, 1.7585, 4.3063]), (2, 0.5605, [2.7587, 4.3339, 2.3661, 3.9413]), (3, 0.7584, [2.7429, 4.3600, 2.3400, 3.9571])] {
        let mut m = Modulator::new(48e3);
        for _ in 0..240_000 { m.volts(mode); }
        let v: Vec<[f64; 2]> = (0..960_000).map(|_| m.volts(mode)).collect();
        let mut ours = [f64::MAX, f64::MIN, f64::MAX, f64::MIN];
        for v in &v { ours = [ours[0].min(v[0]), ours[1].max(v[0]), ours[2].min(v[1]), ours[3].max(v[1])] }
        let middle = 0.5 * (ours[0] + ours[1]);
        let ups: Vec<usize> = (1..v.len()).filter(|i| v[i - 1][0] < middle && v[*i][0] >= middle).collect();
        let turns = (ups.len() - 1) as f64 * 48e3 / (ups[ups.len() - 1] - ups[0]) as f64;
        println!("mode {}: {turns:.4} Hz {ours:.3?}, ngspice {hertz} {theirs:?}", mode + 1);
        assert!((turns / hertz - 1.0).abs() < 0.01 && ours.iter().zip(theirs).all(|(a, b)| (a - b).abs() < 0.01));
        // one goes up while the other goes down, always
        assert!(v.windows(2).all(|w| (w[1][0] - w[0][0]) * (w[1][1] - w[0][1]) <= 0.0));
        let ms: Vec<[f64; 2]> = (0..960_000).map(|_| m.step(mode).map(|s| 1e3 * s)).collect();
        let ends = [0, 1].map(|i| ms.iter().fold([f64::MAX, f64::MIN], |e, x| [e[0].min(x[i]), e[1].max(x[i])]));
        println!("  first chip {:.2?} ms, second {:.2?}", ends[0], ends[1]);
    }
}
/// What `scripts/fxmatch.py` and `scripts/dimension_circuit.py` need: one output, with the clocks standing still.
fn still(delays: [f64; 2], stereo: bool) -> impl FnMut(f64) -> [f64; 2] {
    let mut sound = Sound::new(RATE);
    let clocks = delays.map(|d| sound.clock_for(d));
    move |volts| sound.jacks(volts as f32, clocks, stereo).map(|y| y as f64)
}
/// What `scripts/dimension_circuit.py small` prints: 0.1 V in, 5 and 7 ms, volts at both outputs with a plug in both and in one.
#[test]
fn it_passes_what_the_circuit_does() {
    for (hz, apart, together) in [
        (110.0, [0.07342, 0.04646], [0.04584, 0.04826]), (220.0, [0.11439, 0.05088], [0.08033, 0.04567]), (410.0, [0.12237, 0.08331], [0.14653, 0.08115]),
        (1000.0, [0.11420, 0.11420], [0.18713, 0.10205]), (2510.0, [0.03421, 0.04394], [0.08677, 0.04928]), (5010.0, [0.09897, 0.09402], [0.17423, 0.07492]),
    ] {
        for (stereo, theirs) in [(true, apart), (false, together)] {
            let ours = [0, 1].map(|side| { let mut play = still([5e-3, 7e-3], stereo); bench::harmonics::<1>(RATE, hz, 0.1, 1.5, |x| play(x)[side])[0] });
            println!("{hz} Hz, {}: {ours:.5?} V, ngspice {theirs:?}, off by {:+.1?} % of what goes in", if stereo { "stereo" } else { "mono" }, [0, 1].map(|i| 1e3 * (ours[i] - theirs[i])));
            // the chips' own loss of treble isn't in ngspice's lines, and an expander doubles it; at four times the rate it is the same
            assert!(ours.iter().zip(theirs).all(|(a, b)| (a - b).abs() < if hz <= 1000.0 { 1e-3 } else { 7e-3 }));
        }
    }
}
/// And `tones`: volts at the first output, and how far its second and third harmonic lie below; then the same of the first delayed sound. The second
/// harmonics hang on which way the cells lean, as the chips and the three cells partly undo each other: here all lean as ours do.
#[test]
fn it_bends_as_the_circuit_does() {
    let mut good = true;
    for (volts, hz, out, wet) in [
        (0.01, 110.0, [0.00797, -49.0, -42.8], [0.00534, -43.2, -38.2]), (0.01, 410.0, [0.01219, -64.4, -66.8], [0.00736, -56.7, -57.2]), (0.01, 1000.0, [0.01142, -70.1, -78.7], [0.01160, -58.9, -65.3]),
        (0.30, 110.0, [0.21602, -47.9, -35.0], [0.17424, -43.7, -32.1]), (0.30, 410.0, [0.36679, -56.0, -68.0], [0.22105, -48.4, -58.4]), (0.30, 1000.0, [0.34157, -58.1, -69.0], [0.34536, -47.0, -55.7]),
        (1.00, 110.0, [0.71126, -46.2, -36.3], [0.56977, -41.9, -33.3]), (1.00, 410.0, [1.20481, -51.4, -52.3], [0.71361, -43.7, -42.5]), (1.00, 1000.0, [1.09966, -53.6, -46.1], [1.06315, -42.1, -32.4]),
    ] {
        let mut play = still([5e-3, 7e-3], true);
        let whole = bench::harmonics::<3>(RATE, hz, volts, 1.5, |x| play(x)[0]);
        let mut sound = Sound::new(RATE);
        let clocks = [5e-3, 7e-3].map(|d| sound.clock_for(d));
        let delayed = bench::harmonics::<3>(RATE, hz, volts, 1.5, |x| sound.apart(x as f32, clocks)[1][0] as f64);
        for (name, h, theirs) in [("output", whole, out), ("delayed", delayed, wet)] {
            let ours = [h[0], db(h[1] / h[0]), db(h[2] / h[0])];
            println!("{volts} V at {hz} Hz, {name}: {:.5} V, {:.1}, {:.1}; ngspice {theirs:?}, level off by {:+.1} %", ours[0], ours[1], ours[2], 100.0 * (ours[0] / theirs[0] - 1.0));
            good &= (ours[0] / theirs[0] - 1.0).abs() < 0.005 && (1..3).all(|i| theirs[i] < -60.0 || (ours[i] - theirs[i]).abs() < if theirs[i] > -50.0 { 1.0 } else { 3.5 });
        }
    }
    assert!(good);
}
/// Overtones above half the rate that the circuit is solved at come back somewhere else: a loud, high tone, and all that can be heard and isn't one of its harmonics.
#[test]
fn bending_folds_little_back() {
    for (hz, volts) in [(5010.0, 0.3), (9010.0, 0.3), (9010.0, 1.0)] {
        let mut play = still([5e-3, 7e-3], true);
        let y: Vec<f64> = (0..240_000).map(|i| play(volts * (TAU * (hz * i as f64 / RATE).fract()).sin())[0]).skip(144_000).collect();
        // a second of it, so each whole hertz stands for itself
        let at = |f: f64| { let s = y.iter().enumerate().fold([0.0; 2], |s, (i, y)| { let (a, b) = (TAU * (f * i as f64 / RATE).fract()).sin_cos(); [s[0] + y * a, s[1] + y * b] }); 2.0 * s[0].hypot(s[1]) / RATE };
        let folds: Vec<(f64, f64)> = (2..24).map(|n| { let f = (n as f64 * hz) % RATE; (f.min(RATE - f), n) }).filter(|(f, n)| *f < 20e3 && *n as f64 * hz > 0.5 * RATE).map(|(f, _)| (f, db(at(f) / at(hz)))).collect();
        let worst = folds.iter().fold((0.0, -999.0), |m, x| if x.1 > m.1 { *x } else { m });
        println!("{hz} Hz at {volts} V: the loudest is {:.0} Hz, {:.1} dB below the tone", worst.0, -worst.1);
        assert!(worst.1 < -60.0);
    }
}
#[test]
fn a_microvolt_is_not_heard() {
    for v in PLACES {
        let play = |nudge: f32| {
            let x: Vec<f32> = sine(48e3, 110.0, 0.3, 2.0).iter().enumerate().map(|(i, x)| x + if i % 2 == 0 { nudge } else { 0.0 }).collect();
            through(&mut Dimension::new(48e3), v, &x)
        };
        let (a, b) = (play(0.0), play(1e-6));
        let far = a.iter().flatten().zip(b.iter().flatten()).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
        println!("{v:?}: {far:.1e} V");
        assert!(far < 3e-5);
    }
}
/// Noise far too loud, of which the effect lets ten times full scale in, the buttons jumping, and what is no number: it stays within bounds, and `clear` puts it to rest.
#[test]
fn nothing_throws_it_off() {
    for sr in [22_050.0, 48_000.0, 192_000.0] {
        let mut d = Dimension::new(sr);
        let mut noise = crate::Noise::new(3);
        let mut top = 0.0f32;
        for i in 0..2000 {
            let mut x: Vec<f32> = (0..64).map(|_| 30.0 * noise.next()).collect();
            let mut y: Vec<f32> = x.iter().map(|x| 0.01 * x).collect();
            if i % 10 == 0 { (x[7], y[9]) = (f32::NAN, f32::INFINITY) }
            d.run(&[1.5 + 1.5 * noise.next(), 0.5 + 0.5 * noise.next()], &mut x, &mut y);
            assert!(x.iter().chain(&y).all(|x| x.is_finite()));
            top = top.max(most(&x)).max(most(&y));
        }
        println!("{sr} Hz: at most {top:.1} V");
        assert!(top < 30.0);
        d.clear();
        assert!(most(&through(&mut d, PLACES[1], &vec![0.0; 48_000])[0]) < 1e-4);
    }
}
/// The buttons by themselves make no sound, and hardly click under a tone: a clock that jumps bends the pitch, and leaves the wave whole.
#[test]
fn the_buttons_do_not_click() {
    let play = |x: &[f32], place: &dyn Fn(usize) -> [f32; 2], side: usize| {
        let mut d = Dimension::new(48e3);
        let mut out = vec![];
        for (i, x) in x.chunks(4800).enumerate() { out.extend(through(&mut d, place(i), x)[side].iter()) }
        out
    };
    let tone = sine(48e3, 440.0, 0.1, 2.0);
    let quick = |x: &[f32]| most(&x.windows(3).map(|w| w[0] - 2.0 * w[1] + w[2]).collect::<Vec<_>>());
    let (mode, switch) = (|i: usize| (i % 4) as f32, |i: usize| (i / 3 % 2) as f32);
    let silent = most(&play(&[0.0; 96_000], &|i| [mode(i), switch(i)], 0));
    assert!(silent < 1e-4);
    for side in [0, 1] {
        // the same with nothing pressed, in either position of the switch
        let steady = [0.0, 1.0].map(|o| quick(&play(&tone, &|_| [0.0, o], side)[9600..]));
        for (name, place) in [("MODE", &(|i| [mode(i), 0.0]) as &dyn Fn(usize) -> [f32; 2]), ("MODE in MONO", &|i| [mode(i), 1.0]), ("STEREO / MONO", &|i| [0.0, switch(i)]), ("both", &|i| [mode(i), switch(i)])] {
            let pressed = quick(&play(&tone, place, side)[9600..]);
            println!("side {side}, {name}: silence {silent:.1e}, a tone bends {pressed:.5} against {steady:.5?}");
            assert!(pressed < 2.0 * steady[0].max(steady[1]));
        }
    }
}
/// At the usual rates it is as loud as at 48 kHz.
#[test]
fn other_rates_agree() {
    for hz in [110.0, 1000.0, 5000.0] {
        // over two whole sweeps, as the delays move
        let play = |sr: f64| { let y = through(&mut Dimension::new(sr as f32), [3.0, 0.0], &sine(sr, hz, 0.1, 3.7)); let n = (1.0 * sr) as usize; [rms(&y[0][n..]), rms(&y[1][n..])] };
        let at_48 = play(48e3);
        for sr in [44.1e3, 88.2e3, 96e3, 192e3] {
            let level = play(sr);
            println!("{hz} Hz at {sr}: {level:.2?} dB, {at_48:.2?} at 48 kHz");
            assert!(level.iter().zip(at_48).all(|(a, b)| (a - b).abs() < 0.25));
        }
    }
}
/// The host is told when it has nothing more to say.
#[test]
fn it_is_at_rest_when_its_tail_ends() {
    for v in PLACES {
        let mut d = Dimension::new(48e3);
        through(&mut d, v, &sine(48e3, 110.0, 1.0, 1.0));
        let [y, _] = through(&mut d, v, &vec![0.0; (4.0 * TAIL_S * 48e3) as usize]);
        let left = |s: f32| most(&y[(s * 48e3) as usize - 480..(s * 48e3) as usize]);
        println!("{v:?}: {}", (1..=4 * TAIL_S as usize).map(|s| format!("{:.1e} ", left(s as f32))).collect::<String>());
        assert!(left(TAIL_S) < 1e-4 && left(4.0 * TAIL_S) < HUSH);
    }
}
/// What a host's meters show, and how much the two sides differ.
#[test]
fn how_loud_it_is() {
    let (mut noise, mut pink) = (crate::Noise::new(7), crate::Pink::default());
    let x: Vec<f32> = (0..480_000).map(|_| pink.next(noise.next())).collect();
    for loud in [0.03, 0.3] {
        let x: Vec<f32> = x.iter().map(|x| loud * x).collect();
        for v in PLACES {
            let [l, r] = through(&mut Dimension::new(48e3), v, &x);
            let side: Vec<f32> = l.iter().zip(&r).map(|(l, r)| 0.5 * (l - r)).collect();
            println!("{v:?} at {:.1} dB: {:+.1} and {:+.1} dB, sides {:+.1}, peak {:.2} from {:.2}", rms(&x), rms(&l) - rms(&x), rms(&r) - rms(&x), rms(&side) - rms(&l), most(&l), most(&x));
            assert!((rms(&l) - rms(&x)).abs() < 6.0 && (rms(&l) - rms(&r)).abs() < 1.5);
        }
    }
}
#[test]
#[ignore = "prints how long it takes"]
fn what_it_costs() {
    let mut noise = crate::Noise::new(3);
    let noise: Vec<f32> = (0..96_000).map(|_| noise.next()).collect();
    let chord: Vec<f32> = (0..96_000).map(|i| [110.0, 164.8, 220.0, 277.2].iter().map(|hz| (hz * i as f32 / 48e3).fract() * 0.5 - 0.25).sum::<f32>()).collect();
    for sr in [48e3, 96e3] {
        for (name, x, loud) in [("silence", &noise, 0.0), ("chord", &chord, 0.4), ("noise", &noise, 1.0), ("far too loud", &noise, 30.0)] {
            let mut d = Dimension::new(sr);
            // the Mac does other work too, so each block's own time, sorted
            let mut times: Vec<f64> = x.chunks(256).map(|x| { let (mut l, mut r) = ([0.0; 256], [0.0; 256]); for (i, x) in x.iter().enumerate() { (l[i], r[i]) = (loud * x, loud * x) } let t = std::time::Instant::now(); d.run(&PLACES[1], &mut l, &mut r); std::hint::black_box(l); t.elapsed().as_secs_f64() * sr as f64 / 256.0 }).collect();
            times.sort_by(f64::total_cmp);
            println!("{sr} Hz, {name}: {:.1} % of a core at a quarter of the blocks, {:.1} at half", 100.0 * times[times.len() / 4], 100.0 * times[times.len() / 2]);
        }
    }
}
