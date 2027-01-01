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
fn through(d: &mut Crossed, v: [f32; 2], x: &[f32]) -> [Vec<f32>; 2] {
    let (mut l, mut r) = (x.to_vec(), x.to_vec());
    d.run(&v, &mut l, &mut r);
    [l, r]
}
/// Each button, two that differ, none, and one in MONO. The buttons 1 to 4 count 1, 2, 4 and 8.
const PLACES: [[f32; 2]; 8] = [[1.0, 0.0], [2.0, 0.0], [4.0, 0.0], [8.0, 0.0], [5.0, 0.0], [10.0, 0.0], [0.0, 0.0], [8.0, 1.0]];

/// What the filters before and after a chip add to its delay: see `the_sound_comes_as_late_as_the_clocks_say`. The printed delays are read off waveforms, which have been through them.
const FILTERS_MS: f64 = 0.2;
/// What `scripts/crossed_circuit.py sweep` prints, and what the service notes do: seconds, the triangle's volts either way, and milliseconds, shortest and longest.
#[test]
fn the_clocks_are_moved_as_printed() {
    for (buttons, seconds, volts, printed) in [(1, 3.7683, 3.3952, Some((4.0, [8.0, 12.0]))), (2, 3.7683, 3.3952, Some((4.0, [5.0, 10.0]))), (4, 1.7980, 2.1348, Some((2.0, [6.0, 9.0]))), (8, 1.7980, 2.1348, Some((2.0, [6.0, 9.0]))), (0, 1.7980, 2.1348, None),
        // several at once: the lowest counts
        (3, 3.7683, 3.3952, None), (5, 3.7683, 3.3952, None), (6, 3.7683, 3.3952, None), (9, 3.7683, 3.3952, None), (10, 3.7683, 3.3952, None), (12, 1.7980, 2.1348, None), (15, 3.7683, 3.3952, None)] {
        let mut m = Modulator::new(48e3);
        m.settle(buttons);
        for _ in 0..240_000 { m.volts(buttons); }
        let v: Vec<f64> = (0..960_000).map(|_| m.volts(buttons)).collect();
        let top = v.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        let ups: Vec<usize> = (1..v.len()).filter(|i| v[i - 1] < 0.0 && v[*i] >= 0.0).collect();
        let turn = (ups[ups.len() - 1] - ups[0]) as f64 / (ups.len() - 1) as f64 / 48e3;
        let ms: Vec<[f64; 2]> = (0..960_000).map(|_| m.step(buttons).map(|s| 1e3 * s + FILTERS_MS)).collect();
        let ends = [0, 1].map(|i| ms.iter().fold([f64::MAX, f64::MIN], |e, x| [e[0].min(x[i]), e[1].max(x[i])]));
        println!("buttons {buttons:04b}: {turn:.3} s, {top:.3} V either way, {:.2?} and {:.2?} ms; ngspice {seconds} s, {volts} V; printed {printed:?}", ends[0], ends[1]);
        assert!((turn / seconds - 1.0).abs() < 0.005 && (top / volts - 1.0).abs() < 0.005);
        // one gets longer while the other gets shorter, always
        assert!(ms.windows(2).all(|w| (w[1][0] - w[0][0]) * (w[1][1] - w[0][1]) <= 0.0));
        if let Some((s, range)) = printed {
            assert!((turn / s - 1.0).abs() < 0.11);
            assert!(ends.iter().all(|e| (0..2).all(|i| (e[i] - range[i]).abs() < 0.8)));
        }
    }
}
/// The circuit with its clocks standing still: the delayed sounds and the outputs, left and right.
fn still(delays: [f64; 2], more: bool) -> impl FnMut([f64; 2]) -> [[f64; 2]; 2] {
    let (mut sides, mut mixer) = (Sides::new(RATE), Mixer::new(RATE));
    let clocks = delays.map(|d| sides.clock_for(d));
    move |volts| {
        let [dry, wet] = sides.process(volts.map(|v| v as f32), clocks);
        [wet, mixer.process(dry, wet, more)].map(|y| y.map(|y| y as f64))
    }
}
/// What `scripts/crossed_circuit.py small` prints: 0.5 V into the right side or both, 6.5 and 8 ms, with and without button 4; volts at the right output and the left.
#[test]
fn it_passes_what_the_circuit_does() {
    let mut good = true;
    for (both, more, hz, theirs) in [
        (false, false, 55.0, [0.40557, 0.04118]), (false, false, 110.0, [0.40947, 0.12949]), (false, false, 410.0, [0.34221, 0.26417]),
        (false, false, 1000.0, [0.30183, 0.27921]), (false, false, 2510.0, [0.38651, 0.28018]), (false, false, 5010.0, [0.43813, 0.30684]),
        (false, true, 55.0, [0.40564, 0.04118]), (false, true, 110.0, [0.41193, 0.12949]), (false, true, 410.0, [0.27105, 0.26417]),
        (false, true, 1000.0, [0.18440, 0.27921]), (false, true, 2510.0, [0.49044, 0.28018]), (false, true, 5010.0, [0.62534, 0.30684]),
        (true, false, 55.0, [0.44272, 0.44691]), (true, false, 110.0, [0.29812, 0.30736]), (true, false, 410.0, [0.20852, 0.50488]),
        (true, false, 1000.0, [0.09788, 0.68586]), (true, false, 2510.0, [0.24459, 0.38261]), (true, false, 5010.0, [0.71083, 0.29094]),
    ] {
        let ours = [1, 0].map(|side| {
            let mut play = still([6.5e-3, 8e-3], more);
            bench::harmonics::<1>(RATE, hz, 0.5, 1.5, |x| play([if both { x } else { 0.0 }, x])[1][side])[0]
        });
        println!("{hz} Hz{}{}: {ours:.5?} V, ngspice {theirs:?}, off by {:+.2?} % of what goes in", if both { ", both sides" } else { "" }, if more { ", button 4" } else { "" }, [0, 1].map(|i| 200.0 * (ours[i] - theirs[i])));
        // the chips' own loss of treble isn't in ngspice's lines, and an expander doubles it
        good &= ours.iter().zip(theirs).all(|(a, b)| 2.0 * (a - b).abs() < if hz <= 1000.0 { 0.01 } else { 0.07 });
    }
    assert!(good);
}
/// And `tones`, into the right side alone: volts of its delayed sound, and how far that's second and third harmonic lie below; then the same of the left output, which has nothing else.
/// The second harmonics hang on which way the cells lean: here all lean as ours do. 1.737 V is the +4 dBm that the unit is made for, and 5.493 the most.
#[test]
fn it_bends_as_the_circuit_does() {
    let mut good = true;
    for (volts, hz, wet, left) in [
        (0.1, 110.0, [0.06792, -31.6, -27.9], [0.02600, -28.6, -24.1]), (0.1, 410.0, [0.08566, -53.9, -50.0], [0.05287, -53.5, -49.6]), (0.1, 1000.0, [0.08633, -61.6, -59.0], [0.05586, -61.6, -58.9]),
        (1.737, 110.0, [1.17287, -42.1, -25.4], [0.44896, -39.1, -21.5]), (1.737, 410.0, [1.48496, -60.2, -49.0], [0.91641, -59.8, -48.5]), (1.737, 1000.0, [1.49521, -58.6, -62.1], [0.96753, -58.6, -62.1]),
        (5.493, 110.0, [3.69789, -46.8, -25.1], [1.41550, -43.8, -21.2]), (5.493, 410.0, [4.66978, -57.4, -49.9], [2.88184, -57.0, -49.4]), (5.493, 1000.0, [4.66565, -53.8, -60.0], [3.01909, -53.7, -59.9]),
    ] {
        for (name, which, side, theirs) in [("delayed", 0, 1, wet), ("left", 1, 0, left)] {
            let mut play = still([6.5e-3, 8e-3], false);
            let h = bench::harmonics::<3>(RATE, hz, volts, 1.5, |x| play([0.0, x])[which][side]);
            let ours = [h[0], db(h[1] / h[0]), db(h[2] / h[0])];
            println!("{volts} V at {hz} Hz, {name}: {:.5} V, {:.1}, {:.1}; ngspice {theirs:?}, level off by {:+.1} %", ours[0], ours[1], ours[2], 100.0 * (ours[0] / theirs[0] - 1.0));
            good &= (ours[0] / theirs[0] - 1.0).abs() < 0.005 && (1..3).all(|i| theirs[i] < -58.0 || (ours[i] - theirs[i]).abs() < 2.0);
        }
    }
    assert!(good);
}
/// What the service notes check with a slow square into both channels: the other side's delayed sound comes the same way up as the dry one, its own upside down, and only button 4 makes that larger.
#[test]
fn its_own_delayed_sound_is_upside_down() {
    let pulse = |more: bool, side: usize| {
        let mut play = still([5e-3, 9e-3], more);
        let y: Vec<f64> = (0..96_000).map(|i| play([0.5 * (TAU * 40.0 * i as f64 / RATE).sin().signum(); 2])[1][side]).collect();
        // the last rising edge, and the highest or lowest just after each delay less just before
        let edge = 96_000 - 2400;
        let jump = |ms: f64| { let at = edge + (ms * 96.0) as usize; let before = y[at - 20]; y[at..at + 60].iter().map(|y| y - before).fold(0.0f64, |m, d| if d.abs() > m.abs() { d } else { m }) };
        [jump(5.0), jump(9.0)]
    };
    // the left side's own comes after 5 ms, the right's after 9
    let (less, much) = (pulse(false, 0), pulse(true, 0));
    println!("left output, its own and the other's: {less:.3?} V, with button 4 {much:.3?}");
    assert!(less[0] < 0.0 && less[1] > 0.0 && much[0] < 2.0 * less[0] && (much[1] / less[1] - 1.0).abs() < 0.1);
}
/// Twenty tones a hundred hertz apart, so that in 10 ms each goes round a whole number of times.
const TONES: std::ops::Range<usize> = 3..23;
/// Every 10 ms, by how many cents the pitch of all tones in these sounds is off, each as much as it is loud: what is heard of the sweep when everything is taken together.
fn off_pitch(sounds: &[&[f32]]) -> Vec<f64> {
    let parts: Vec<Vec<[f64; 2]>> = sounds.iter().flat_map(|y| TONES.map(|k| y.chunks_exact(480).map(|y| y.iter().enumerate().fold([0.0; 2], |s, (i, y)| {
        let (a, b) = (TAU * (k * i % 480) as f64 / 480.0).sin_cos();
        [s[0] + b * *y as f64, s[1] - a * *y as f64]
    })).collect())).collect();
    (1..parts[0].len()).map(|i| {
        let (mut sum, mut loud) = (0.0, 0.0);
        for (n, p) in parts.iter().enumerate() {
            let ([a, b], [c, d]) = (p[i - 1], p[i]);
            let (along, across) = (c * a + d * b, d * a - c * b);
            let size = (along * along + across * across).sqrt();
            sum += size * 1200.0 * (1.0 + across.atan2(along) / TAU / (n % TONES.len() + TONES.start) as f64).log2();
            loud += size;
        }
        sum / loud
    }).collect()
}
fn spread(x: &[f64]) -> f64 {
    let mean = x.iter().sum::<f64>() / x.len() as f64;
    (x.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / x.len() as f64).sqrt()
}
/// What the unit is known for: it widens a sound that is the same at both sides, and neither its pitch nor its place moves much. Beside it a plain chorus from the same parts: the dry sound
/// and one delayed one, as loud as here, the same at both sides.
#[test]
fn it_keeps_the_sound_in_place() {
    let plain = |buttons: u8, x: &[f32]| -> Vec<f32> {
        let (mut sides, mut mixer, mut m) = (Sides::new(RATE), Mixer::new(RATE), Modulator::new(48e3));
        let mut two = Doubled::default();
        x.iter().map(|x| {
            let clocks = m.step(buttons).map(|s| 512.0 / s);
            let y = two.up(FULL_V * x).map(|x| { let [dry, [_, wet]] = sides.process([x; 2], clocks); mixer.process(dry, [0.0, wet], false)[0] });
            two.down(y) / FULL_V
        }).collect()
    };
    let (mut noise, mut pink) = (crate::Noise::new(7), crate::Pink::default());
    // without what lies below 30 Hz: that alone moves the loudness of 50 ms by 0.7 dB, whatever plays it
    let (mut low, by) = ([0.0f32; 2], TAU as f32 * 30.0 / 48e3);
    let noise: Vec<f32> = (0..384_000).map(|_| { let mut x = 0.1 * pink.next(noise.next()); for l in &mut low { *l += (x - *l) * by; x -= *l } x }).collect();
    let chord: Vec<f32> = (0..384_000).map(|i| TONES.map(|k| 0.01 * (TAU * ((k * i % 480) as f64 / 480.0 + 0.37 * (k * k) as f64)).sin()).sum::<f64>() as f32).collect();
    for buttons in [1, 2, 4, 8] {
        let both = |x: &[f32]| { let [l, r] = through(&mut Crossed::new(48e3), [buttons as f32, 0.0], x); let sum: Vec<f32> = l.iter().zip(&r).map(|(l, r)| 0.5 * (l + r)).collect(); [l, r, sum].map(|y| y[9600..].to_vec()) };
        let [l, r, sum] = both(&chord);
        let alone = plain(buttons, &chord)[9600..].to_vec();
        let [side, pair, mono, single] = [&[&l[..]][..], &[&l, &r], &[&sum], &[&alone]].map(|s| spread(&off_pitch(s)));
        // noise: how far one side is louder than the other, in 50 ms at a time, and how much of it differs between them
        let [l, r, sum] = both(&noise);
        let alone = plain(buttons, &noise)[9600..].to_vec();
        let loud = |y: &[f32]| y.chunks(2400).zip(noise[9600..].chunks(2400)).map(|(y, x)| rms(y) - rms(x)).collect::<Vec<_>>();
        let aside: Vec<f64> = loud(&l).iter().zip(loud(&r)).map(|(l, r)| l - r).collect();
        let most_aside = aside.iter().fold(0.0f64, |m, a| m.max(a.abs()));
        let differs: Vec<f32> = l.iter().zip(&r).map(|(l, r)| 0.5 * (l - r)).collect();
        let width = rms(&differs) - rms(&sum);
        println!("button {}: pitch off by {side:.3} cents at one side, {pair:.3} at both together, {mono:.3} in mono, a plain chorus {single:.3}; loudness moves by {:.2} dB in mono, a plain chorus {:.2}; one side louder than the other by at most {most_aside:.1} dB; width {:.1} dB", buttons.trailing_zeros() + 1, spread(&loud(&sum)), spread(&loud(&alone)), width);
        assert!(pair < 0.3 * single && mono < 0.3 * single && most_aside < 1.5 && width > -10.0);
    }
}
/// One tone alone is another matter: what one side's clock does to its pitch the other's can't take back. How far it wavers, in mono and beside the plain chorus.
#[test]
fn a_single_tone_still_wavers() {
    let plain = |buttons: u8, x: &[f32]| -> Vec<f32> {
        let (mut sides, mut mixer, mut m, mut two) = (Sides::new(RATE), Mixer::new(RATE), Modulator::new(48e3), Doubled::default());
        m.settle(buttons);
        x.iter().map(|x| {
            let clocks = m.step(buttons).map(|s| 512.0 / s);
            let y = two.up(FULL_V * x).map(|x| { let [dry, [_, wet]] = sides.process([x; 2], clocks); mixer.process(dry, [0.0, wet], false)[0] });
            two.down(y) / FULL_V
        }).collect()
    };
    let mut shares = vec![];
    for buttons in [1, 2, 4, 8] { for hz in [300.0, 700.0, 1500.0] {
        let x = sine(48e3, hz, 0.1, 8.0);
        let [l, r] = through(&mut Crossed::new(48e3), [buttons as f32, 0.0], &x);
        let sum: Vec<f32> = l.iter().zip(&r).map(|(l, r)| 0.5 * (l + r)).collect();
        let [mono, single] = [&sum[9600..], &plain(buttons, &x)[9600..]].map(|y| spread(&off_pitch(&[y])));
        println!("button {}, {hz} Hz: {mono:.2} cents in mono, a plain chorus {single:.2}, {:+.0} %", buttons.trailing_zeros() + 1, 100.0 * (mono / single - 1.0));
        shares.push(mono / single);
    } }
    shares.sort_by(f64::total_cmp);
    println!("from {:.2} to {:.2} of the plain chorus's, the middle one {:.2}", shares[0], shares[11], shares[6]);
    assert!(shares[11] < 0.85);
}
/// Overtones above half the rate that the circuit is solved at come back somewhere else: a loud, high tone, and all that can be heard and isn't one of its harmonics.
#[test]
fn bending_folds_little_back() {
    for (hz, volts) in [(5010.0, 1.737), (9010.0, 1.737), (9010.0, 5.493)] {
        let mut play = still([6.5e-3, 8e-3], false);
        let y: Vec<f64> = (0..240_000).map(|i| play([0.0, volts * (TAU * (hz * i as f64 / RATE).fract()).sin()])[1][0]).skip(144_000).collect();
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
            through(&mut Crossed::new(48e3), v, &x)
        };
        let (a, b) = (play(0.0), play(1e-6));
        let far = a.iter().flatten().zip(b.iter().flatten()).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
        println!("{v:?}: {far:.1e} V");
        assert!(far < 3e-5);
    }
}
/// Noise far too loud, of which as much gets in as the first amplifiers can give, the buttons jumping, and the loudest samples that are let in: it stays within bounds, and `clear` puts it to rest.
#[test]
fn nothing_throws_it_off() {
    for (sr, loud) in [(22_050.0, 30.0), (48_000.0, 30.0), (48_000.0, 1e6), (192_000.0, 30.0)] {
        let mut d = Crossed::new(sr);
        let mut noise = crate::Noise::new(3);
        let mut top = 0.0f32;
        for i in 0..2000 {
            let mut x: Vec<f32> = (0..64).map(|_| loud * noise.next()).collect();
            // both sides as loud: alike, or nothing to do with each other
            let mut y: Vec<f32> = if i % 200 < 100 { x.clone() } else { (0..64).map(|_| loud * noise.next()).collect() };
            if i % 10 == 0 { (x[7], y[9]) = (1e3, -1e3) }
            d.run(&[7.5 + 7.5 * noise.next(), 0.5 + 0.5 * noise.next()], &mut x, &mut y);
            assert!(x.iter().chain(&y).all(|x| x.is_finite()));
            top = top.max(most(&x)).max(most(&y));
        }
        println!("{sr} Hz, {loud:.0e}: at most {top:.1} times full scale");
        assert!(top < 6.0);
        d.clear();
        assert!(most(&through(&mut d, PLACES[1], &vec![0.0; 48_000])[0]) < 1e-4);
    }
}
/// The buttons by themselves make no sound, and hardly click under a tone: a clock that jumps bends the pitch, and leaves the wave whole.
#[test]
fn the_buttons_do_not_click() {
    let play = |x: &[f32], place: &dyn Fn(usize) -> [f32; 2], side: usize| {
        let mut d = Crossed::new(48e3);
        let mut out = vec![];
        for (i, x) in x.chunks(4800).enumerate() { out.extend(through(&mut d, place(i), x)[side].iter()) }
        out
    };
    let quick = |x: &[f32]| most(&x.windows(3).map(|w| w[0] - 2.0 * w[1] + w[2]).collect::<Vec<_>>());
    let (mode, switch) = (|i: usize| [1.0, 2.0, 4.0, 8.0, 5.0, 10.0, 15.0, 0.0][i % 8], |i: usize| (i / 3 % 2) as f32);
    let silent = most(&play(&[0.0; 96_000], &|i| [mode(i), switch(i)], 0));
    assert!(silent < 1e-4);
    for (hz, button, turn) in [(110.0, 9.0, 3.5), (440.0, 2.0, 1.5), (2000.0, 3.0, 1.5)] { for side in [0, 1] {
        let tone = sine(48e3, hz, 0.1, 2.0);
        // the same with nothing pressed, in either position of the switch
        let steady = [0.0, 1.0].map(|o| quick(&play(&tone, &|_| [1.0, o], side)[9600..]));
        for (name, place) in [("MODE", &(|i| [mode(i), 0.0]) as &dyn Fn(usize) -> [f32; 2]), ("button 4", &|i| [if i % 2 == 0 { 4.0 } else { 8.0 }, 0.0]), ("MODE in MONO", &|i| [mode(i), 1.0]), ("STEREO / MONO", &|i| [1.0, switch(i)]), ("both", &|i| [mode(i), switch(i)])] {
            let pressed = quick(&play(&tone, place, side)[9600..]);
            println!("{hz} Hz, side {side}, {name}: {:.1} times; silence {silent:.1e}, a tone bends {pressed:.5} against {steady:.5?}", pressed / steady[0].max(steady[1]));
            assert!(pressed < if name == "STEREO / MONO" { turn } else { button } * steady[0].max(steady[1]));
        }
    } }
}
/// Button 1 goes in and out as slowly as the original's transistors let it: what of that lies far above a steady tone, its tops against the tone's.
#[test]
fn button_1_hardly_ticks() {
    for (hz, least) in [(220.0, -95.0), (440.0, -82.0)] { for [from, to] in [[1.0, 2.0], [2.0, 1.0], [1.0, 4.0]] {
        let tone = sine(48e3, hz, 0.3, 1.5);
        let mut worst = -200.0f64;
        for at in [48_000, 51_111, 55_555] {
            let mut d = Crossed::new(48e3);
            let mut y = through(&mut d, [from, 0.0], &tone[..at])[0].clone();
            y.extend(&through(&mut d, [to, 0.0], &tone[at..])[0]);
            // the tone itself is some 100 dB down behind these four
            let (mut low, by) = ([0.0f32; 4], 1.0 - (-TAU as f32 * 5000.0 / 48e3).exp());
            let high: Vec<f32> = y.iter().map(|x| { let mut x = *x; for l in &mut low { *l += (x - *l) * by; x -= *l } x }).collect();
            worst = worst.max(db(most(&high[at - 10..at + 4800]) as f64 / 0.3));
        }
        println!("{hz} Hz, {from} to {to}: {worst:.1} dB");
        assert!(worst < least);
    } }
}
/// Button 4 goes on from the capacitors as they are: after the fade it is what a button that always was there gives. 3 and 4 have the same clocks.
#[test]
fn button_4_hands_the_capacitors_over() {
    for (from, to) in [(4.0, 8.0), (8.0, 4.0)] {
        let mut worst = 0.0f32;
        for at in [48_000, 48_300, 48_600, 48_900] {
            let x = sine(48e3, 40.0, 0.5, 1.5);
            let always = through(&mut Crossed::new(48e3), [to, 0.0], &x);
            let mut d = Crossed::new(48e3);
            through(&mut d, [from, 0.0], &x[..at]);
            let moved = through(&mut d, [to, 0.0], &x[at..]);
            for i in 0..2 { worst = moved[i][1000..].iter().zip(&always[i][at + 1000..]).fold(worst, |m, (a, b)| m.max((a - b).abs())) }
        }
        println!("{from} to {to}: {worst:.5} apart after the fade");
        assert!(worst < 2e-3);
    }
}
/// The sound takes as long as the clocks say: noise into the left side alone comes out of the right only delayed, and there it is most like what went in so long ago, and a little more for the filters.
#[test]
fn the_sound_comes_as_late_as_the_clocks_say() {
    let mut noise = crate::Noise::new(7);
    let x: Vec<f32> = (0..120_000).map(|_| 0.1 * noise.next()).collect();
    for buttons in [1, 2, 4, 9] {
        let (mut l, mut r) = (x.clone(), vec![0.0; x.len()]);
        Crossed::new(48e3).run(&[buttons as f32, 0.0], &mut l, &mut r);
        for at in [24_000, 60_000, 72_000, 110_000] {
            let mut m = Modulator::new(48e3);
            for _ in 0..at { m.step(buttons); }
            let alike = |late: usize| (at - 480..at + 480).map(|n| x[n] * r[n + late]).sum::<f32>().abs();
            let back = (50..720).max_by(|a, b| alike(*a).total_cmp(&alike(*b))).unwrap() as f64 / 48.0;
            // the chip holds as many stages whatever its clock does, so its delay is that of the clocks on the way
            let mut gone = 0.0;
            let due = (0..960).position(|_| { gone += 1.0 / 48e3 / m.step(buttons)[0]; gone >= 1.0 }).unwrap() as f64 / 48.0;
            println!("buttons {buttons:04b}, after {:.2} s: {back:.2} ms late, by the clocks {due:.2}", at as f64 / 48e3);
            assert!((-0.05..0.3).contains(&(back - due)));
        }
    }
}
/// At the usual rates it is as loud as at 48 kHz.
#[test]
fn other_rates_agree() {
    for hz in [110.0, 1000.0, 5000.0] {
        // over two whole sweeps, as the delays move
        let play = |sr: f64| { let y = through(&mut Crossed::new(sr as f32), [8.0, 0.0], &sine(sr, hz, 0.1, 3.7)); let n = (1.0 * sr) as usize; [rms(&y[0][n..]), rms(&y[1][n..])] };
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
        let mut d = Crossed::new(48e3);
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
            let [l, r] = through(&mut Crossed::new(48e3), v, &x);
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
    for sr in [48e3, 96e3, 192e3] {
        for (name, x, loud) in [("silence", &noise, 0.0), ("chord", &chord, 0.4), ("noise", &noise, 1.0), ("far too loud", &noise, 30.0)] {
            let mut d = Crossed::new(sr);
            // the Mac does other work too, so each block's own time, sorted
            let mut times: Vec<f64> = x.chunks(256).map(|x| { let (mut l, mut r) = ([0.0; 256], [0.0; 256]); for (i, x) in x.iter().enumerate() { (l[i], r[i]) = (loud * x, loud * x) } let t = std::time::Instant::now(); d.run(&PLACES[3], &mut l, &mut r); std::hint::black_box(l); t.elapsed().as_secs_f64() * sr as f64 / 256.0 }).collect();
            times.sort_by(f64::total_cmp);
            println!("{sr} Hz, {name}: {:.1} % of a core at a quarter of the blocks, {:.1} at half", 100.0 * times[times.len() / 4], 100.0 * times[times.len() / 2]);
        }
    }
}
/// With the switch at MONO from the start, or moved while nothing played, and with button 4 likewise: the first sample is already as it stays.
#[test]
fn it_starts_where_its_switches_are() {
    let (x, still) = (sine(48e3, 440.0, 0.3, 0.2), vec![0.0; 9600]);
    for place in [[1.0, 1.0], [8.0, 1.0]] {
        let play = |d: &mut Crossed| { let (mut l, mut r) = (x.clone(), still.clone()); d.run(&place, &mut l, &mut r); [l, r] };
        // one side alone in, and the other gets the same: the dry sound is in both
        let mut woken = Crossed::new(48e3);
        through(&mut woken, [1.0, 0.0], &x);
        through(&mut woken, [1.0, 0.0], &vec![0.0; 8 * 48_000]);
        woken.wake();
        for y in [play(&mut Crossed::new(48e3)), play(&mut woken)] {
            // the delayed sounds come after 5 ms at the soonest: until then both sides are the dry sound
            let off = y[0][..230].iter().zip(&y[1][..230]).fold(0.0f32, |m, (l, r)| m.max((l - r).abs()));
            println!("{place:?}: {off:.1e} apart before the delayed sounds come, of {:.2}", most(&y[0]));
            assert!(off < 1e-3 && most(&y[0]) > 0.1);
        }
    }
}
/// A track with one channel gives both sides the same: what comes out is still two different sides, and at STEREO and MONO alike.
#[test]
fn a_mono_track_comes_out_wide() {
    let (mut noise, mut pink) = (crate::Noise::new(7), crate::Pink::default());
    let x: Vec<f32> = (0..96_000).map(|_| 0.1 * pink.next(noise.next())).collect();
    for button in [1.0, 2.0, 4.0, 8.0] {
        let [a, b] = [0.0, 1.0].map(|input| through(&mut Crossed::new(48e3), [button, input], &x));
        let apart: Vec<f32> = a[0].iter().zip(&a[1]).map(|(l, r)| 0.5 * (l - r)).collect();
        println!("{button}: sides {:.1} dB, {:.1} in all", rms(&apart) - rms(&a[0]), rms(&a[0]) - rms(&x));
        assert!(rms(&apart) - rms(&a[0]) > -12.0 && a == b);
    }
}
