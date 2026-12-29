use super::*;
use crate::Noise;
use std::f64::consts::TAU;

const SR: f32 = 48000.0;
const PLAIN: Side = Side { level: 1.0, feedback: 0.0, cents: 0.0, wander: 0.0, delay_s: 0.0 };
/// A pair that shimmers: the left side sinks by 3 cents each time round, the right one climbs by 14.
const PAIR: [Side; 2] = [Side { feedback: 0.84, cents: -3.0, delay_s: 0.09, ..PLAIN }, Side { feedback: 0.88, cents: 14.0, delay_s: 0.065, ..PLAIN }];

fn wet(sides: [Side; 2], clean: bool) -> Settings {
    Settings { on: true, clean, link: false, sides, dry: 0.0, wet: 1.0 }
}
fn run_at(sr: f32, s: &Settings, x: &[f32]) -> [Vec<f32>; 2] {
    let (mut l, mut r) = (x.to_vec(), x.to_vec());
    Shifter::new(sr).process(s, &mut l, &mut r);
    [l, r]
}
fn sine(sr: f32, hz: f64, level: f32, n: usize) -> Vec<f32> {
    (0..n).map(|i| level * (TAU * (hz * i as f64 / sr as f64).fract()).sin() as f32).collect()
}
/// A note 60 ms long, with soft ends. At 400 Hz half a window is a whole number of turns, so both places it is read from agree.
fn note(sr: f32, secs: f32) -> Vec<f32> {
    let (n, long) = ((secs * sr) as usize, (0.06 * sr) as usize);
    (0..n).map(|i| if i < long { 0.2 * ((TAU * 400.0 * i as f64 / sr as f64).sin() * (TAU / 2.0 * i as f64 / long as f64).sin().powi(2)) as f32 } else { 0.0 }).collect()
}
fn db(x: &[f32]) -> f32 {
    10.0 * (x.iter().map(|v| (v * v) as f64).sum::<f64>() / x.len() as f64).max(1e-20).log10() as f32
}
/// The strength of one frequency through a Hann window.
fn at(x: &[f32], hz: f64, sr: f32) -> f64 {
    let n = x.len() as f64;
    let (a, b) = x.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, x)| {
        let (t, w) = (TAU * hz * i as f64 / sr as f64, 1.0 - (TAU * i as f64 / n).cos());
        (a + *x as f64 * w * t.cos(), b + *x as f64 * w * t.sin())
    });
    2.0 * (a * a + b * b).sqrt() / n
}
/// The pitch of a sound with one partial near `near` Hz, in cents from there: how fast its phase turns, on average over its energy.
fn cents(x: &[f32], near: f64, sr: f32) -> f64 {
    let k = 1.0 - (-TAU * near / 6.0 / sr as f64).exp();
    let (mut z, mut sum) = ([[0.0; 2]; 4], [0.0; 2]);
    for (i, x) in x.iter().enumerate() {
        let (s, c) = (TAU * (near * i as f64 / sr as f64).fract()).sin_cos();
        let last = z[3];
        let mut v = [*x as f64 * c, -*x as f64 * s];
        for z in &mut z {
            for (z, v) in z.iter_mut().zip(&mut v) { *z += (*v - *z) * k; *v = *z }
        }
        let now = z[3];
        sum = [sum[0] + now[0] * last[0] + now[1] * last[1], sum[1] + now[1] * last[0] - now[0] * last[1]];
    }
    1200.0 * (1.0 + sum[1].atan2(sum[0]) / TAU * sr as f64 / near).log2()
}

/// The same shimmer calculated pass by pass, as it can be offline: shift the whole sound, delay it, and shift that again.
fn offline(x: &[f32], s: &Side, sr: f64) -> Vec<f32> {
    let window = WINDOW_S as f64 * sr;
    let (r, delay) = ((s.cents as f64 / 1200.0).exp2() - 1.0, (s.delay_s as f64 * sr).round() as usize);
    let sinc = Sinc::new(16, 9.0);
    let mut pass = x.to_vec();
    let mut out = vec![0.0; x.len()];
    let mut gain = 1.0;
    while gain > 1e-3 {
        let y: Vec<f32> = (0..x.len()).map(|n| {
            let p = (-r * (n + delay) as f64 / window).rem_euclid(1.0);
            [p, (p + 0.5) % 1.0].iter().map(|q| {
                let from = n as f64 - q * window;
                let whole = from.floor();
                let [v] = sinc.read((from - whole) as f32, 1.0, |i| [pass.get((whole as isize + i) as usize).copied().unwrap_or(0.0)]);
                v * (TAU / 2.0 * q).sin().powi(2) as f32
            }).sum()
        }).collect();
        for n in 0..x.len() {
            let v = if n >= delay { y[n - delay] } else { 0.0 };
            out[n] += v;
            pass[n] = v * s.feedback;
        }
        gain *= s.feedback;
    }
    out
}

#[test]
fn the_clean_sound_is_what_was_calculated_offline() {
    let x = note(SR, 2.5);
    let got = run_at(SR, &wet(PAIR, true), &x);
    for (got, s) in got.iter().zip(&PAIR) {
        let want = offline(&x, s, SR as f64);
        let off: Vec<f32> = got.iter().zip(&want).map(|(a, b)| a - b).collect();
        println!("{} cents: off by {:.1} dB of it", s.cents, db(&off) - db(&want));
        assert!(db(&off) - db(&want) < -40.0);
    }
}

#[test]
fn what_rings_on_sinks_on_one_side_and_climbs_on_the_other() {
    for clean in [true, false] {
        let got = run_at(SR, &wet(PAIR, clean), &note(SR, 2.5));
        for (y, s) in got.iter().zip(&PAIR) {
            // once round takes the delay and, on average, what shifting takes
            let pass = s.delay_s + if clean { WINDOW_S / 2.0 } else { 1024.0 / RATE as f32 };
            let window = (0.25 * SR) as usize;
            let pitch = [0.2, 1.4].map(|t| { let a = (t * SR) as usize; cents(&y[a..a + window], 400.0, SR) });
            let climb = (pitch[1] - pitch[0]) / 1.2;
            println!("clean {clean}, {}: {pitch:.1?}, {climb:.1} cents a second for {:.1}", s.cents, s.cents / pass);
            // the splices pull it a little towards the pitches that fit the window
            assert!((0.5..1.5).contains(&(climb / (s.cents / pass) as f64)));
        }
    }
}

#[test]
fn it_shifts_by_the_cents_it_is_set_to_at_any_sample_rate() {
    for sr in [22050.0, 44100.0, 48000.0, 96000.0, 192000.0] {
        for clean in [true, false] {
            // a jump by a whole number of turns, so that the splices add nothing of their own
            let hz = if clean { 400.0 } else { 12.0 * RATE / SPAN as f64 };
            for c in [-1200.0f32, -700.0, -14.0, 3.0, 400.0, 1200.0] {
                let y = &run_at(sr, &wet([Side { cents: c, ..PLAIN }; 2], clean), &sine(sr, hz, 0.2, (0.7 * sr) as usize))[0][(0.2 * sr) as usize..];
                let off = cents(y, hz * (c as f64 / 1200.0).exp2(), sr);
                println!("{sr} clean {clean} {c}: {off:.2}, {:.1} dB", db(y));
                assert!(off.abs() < 0.1 && (db(y) + 17.0).abs() < 0.3);
            }
        }
    }
}

#[test]
fn the_old_sound_is_flat_to_12_khz_and_its_loop_loses_nothing() {
    for sr in [44100.0, 48000.0, 96000.0, 192000.0] {
        let gain = |hz: f64| 20.0 * (at(&run_at(sr, &wet([PLAIN; 2], false), &sine(sr, hz, 0.2, sr as usize / 2))[0][sr as usize / 4..], hz, sr) / 0.2).log10();
        let all = [30.0, 100.0, 1000.0, 3000.0, 5000.0, 8000.0, 10000.0, 12000.0].map(gain);
        println!("{sr}: {all:.2?} dB");
        assert!(all.iter().all(|g| (-0.85..0.02).contains(g)));
    }
}

#[test]
fn the_wander_goes_as_far_up_as_down() {
    for clean in [true, false] {
        let y = &run_at(SR, &wet([Side { wander: 15.0, ..PLAIN }; 2], clean), &sine(SR, 440.0, 0.2, 96000))[0][4800..];
        let parts: Vec<f64> = y.chunks_exact(480).map(|y| cents(y, 440.0, SR)).collect();
        let (low, high) = parts.iter().fold((0.0f64, 0.0f64), |(a, b), c| (a.min(*c), b.max(*c)));
        println!("clean {clean}: {low:.1} to {high:.1} cents, {:.2} on average", cents(y, 440.0, SR));
        assert!(low < -10.0 && high > 10.0 && low > -25.0 && high < 25.0 && cents(y, 440.0, SR).abs() < 0.5);
    }
}

/// The converter's grain, at a level a track has and at a soft one, where the compressor keeps it as far below the sound.
#[test]
fn ten_bits_and_a_compressor() {
    for level in [1.0f32, 0.1, 0.01, 0.001] {
        let y = &run_at(SR, &wet([PLAIN; 2], false), &sine(SR, 1000.0, level, 48000))[0][24000..];
        let a = at(y, 1000.0, SR);
        let rest = 10.0 * ((10f64.powf(db(y) as f64 / 10.0) - a * a / 2.0).max(1e-12) / (a * a / 2.0)).log10();
        println!("{level}: {:.2} dB, the rest at {rest:.1} dB of it", 20.0 * (a / level as f64).log10());
        assert!((-62.0..-22.0).contains(&rest));
    }
}

#[test]
fn a_loop_past_100_percent_is_held_and_one_below_ends() {
    let mut n = Noise::new(3);
    let noise: Vec<f32> = (0..SR as usize).map(|_| 0.5 * n.next()).collect();
    for clean in [true, false] {
        for (cents, wander) in [(0.0, 0.0), (0.0, 15.0), (-3.0, 0.0), (14.0, 0.0), (1200.0, 0.0), (-1200.0, 0.0)] {
            let side = |feedback| Side { level: 4.0, feedback, cents, wander, delay_s: 0.03 };
            let mut s = Shifter::new(SR);
            let (mut l, mut r) = (noise.clone(), noise.clone());
            s.process(&wet([side(1.1), side(0.88)], clean), &mut l, &mut r);
            let mut top = [0.0f32; 2];
            for _ in 0..12 {
                (l, r) = (vec![0.0; SR as usize], vec![0.0; SR as usize]);
                s.process(&wet([side(1.1), side(0.88)], clean), &mut l, &mut r);
                top = [&l, &r].map(|x| x.iter().fold(0.0f32, |m, x| m.max(x.abs())));
                assert!(top[0] < 2.0 * FULL, "{top:?}");
            }
            println!("clean {clean}, {cents} cents, wander {wander}: {top:?} after 12 s");
            assert!(top[1] < 1e-4, "{}", top[1]);
        }
    }
}

#[test]
fn it_sounds_the_same_in_blocks_of_any_size() {
    let x = note(SR, 0.7);
    for clean in [true, false] {
        for link in [true, false] {
            let s = Settings { link, dry: 0.5, ..wet(PAIR, clean) };
            let whole = run_at(SR, &s, &x);
            for size in [1, 7, 64, 1000] {
                let (mut l, mut r) = (x.clone(), x.clone());
                let mut p = Shifter::new(SR);
                for (l, r) in l.chunks_mut(size).zip(r.chunks_mut(size)) { p.process(&s, l, r) }
                assert!(l == whole[0] && r == whole[1], "clean {clean}, blocks of {size}");
            }
        }
    }
}

#[test]
fn out_it_passes_the_sound_to_the_bit_and_forgets_its_own() {
    let x = note(SR, 0.2);
    for clean in [true, false] {
        let on = Settings { dry: 0.3, ..wet(PAIR, clean) };
        let mut p = Shifter::new(SR);
        let mut run = |on: Settings, x: &[f32]| { let (mut l, mut r) = (x.to_vec(), x.to_vec()); p.process(&on, &mut l, &mut r); [l, r] };
        run(on, &x);
        run(Settings { on: false, ..on }, &x);
        assert!(run(Settings { on: false, ..on }, &x) == [x.clone(), x.clone()]);
        assert!(run(on, &vec![0.0; 48000]).iter().flatten().all(|y| *y == 0.0));
    }
}

#[test]
fn linked_the_right_does_as_the_left_from_any_start() {
    let x = sine(SR, 200.0, 0.2, 24000);
    for clean in [true, false] {
        let mut p = Shifter::new(SR);
        let (free, linked) = (wet(PAIR, clean), Settings { link: true, ..wet([PAIR[1], PAIR[0]], clean) });
        let mut run = |s: Settings, x: &[f32]| { let (mut l, mut r) = (x.to_vec(), x.to_vec()); p.process(&s, &mut l, &mut r); [l, r] };
        let apart = run(free, &x);
        assert!(apart[0] != apart[1]);
        // what the right still has of its own dies away
        for _ in 0..8 { run(linked, &x); }
        let [l, r] = run(linked, &x);
        let off: Vec<f32> = l.iter().zip(&r).map(|(l, r)| l - r).collect();
        println!("clean {clean}: {:.1} dB apart", db(&off) - db(&l));
        assert!(db(&off) - db(&l) < -25.0);
    }
}

/// The sharpest corner, which a click has and a low sine has not.
fn corner(x: &[f32]) -> f32 {
    x.windows(3).map(|w| (w[2] - 2.0 * w[1] + w[0]).abs()).fold(0.0, f32::max)
}
#[test]
fn nothing_that_is_moved_clicks() {
    // 0.5 s are 20 turns
    let x = sine(SR, 40.0, 0.3, 24000);
    let with = |f: &dyn Fn(&mut Settings)| { let mut s = Settings { dry: 0.7, ..wet([Side { feedback: 0.5, delay_s: 0.0375, ..PLAIN }; 2], false) }; f(&mut s); s };
    let steps: Vec<(&str, Settings)> = vec![
        ("as it was", with(&|_| ())), ("pitch", with(&|s| s.sides = s.sides.map(|x| Side { cents: 700.0, ..x }))), ("pitch back", with(&|s| s.sides = s.sides.map(|x| Side { cents: -900.0, ..x }))),
        ("delay", with(&|s| s.sides[0].delay_s = 0.1)), ("shorter", with(&|s| s.sides[0].delay_s = 0.0)), ("link", with(&|s| s.link = true)), ("free", with(&|s| s.link = false)),
        ("wander", with(&|s| s.sides[0].wander = 15.0)), ("level", with(&|s| s.sides[0].level = 0.1)), ("feedback", with(&|s| s.sides[0].feedback = 0.0)),
        ("clean", with(&|s| s.clean = true)), ("clean pitch", with(&|s| { s.clean = true; s.sides[0] = Side { cents: 1200.0, feedback: 0.0, ..s.sides[0] } })), ("clean delay", with(&|s| { s.clean = true; s.sides[0].delay_s = 0.12 })),
        ("clean link", with(&|s| { s.clean = true; s.link = true })), ("old", with(&|_| ())), ("out", with(&|s| s.on = false)), ("in", with(&|_| ())), ("no dry", with(&|s| s.dry = 0.0)),
    ];
    let mut p = Shifter::new(SR);
    let mut last = [0.0; 2];
    for (what, s) in steps {
        let (mut l, mut r) = (x.clone(), x.clone());
        p.process(&s, &mut l, &mut r);
        let both = [&l, &r].iter().zip(last).map(|(x, last)| corner(&[&[last], &x[..]].concat())).fold(0.0, f32::max);
        println!("{what}: {both:.4}");
        last = [l[23999], r[23999]];
        // the converter's own steps are up to 0.004
        assert!(both < if s.clean { 0.006 } else { 0.02 }, "{what}: {both}");
    }
}

#[test]
fn a_loop_just_below_100_percent_ends_when_it_says_at_any_sample_rate() {
    std::thread::scope(|t| for sr in [22050.0f32, 32000.0, 44100.0, 48000.0, 96000.0, 192000.0] {
        // the longest tails only where it came closest to going on: at exactly 0 cents
        let close = if sr < 48000.0 { 0.989 } else { 0.985 };
        for (clean, feedback, cents, delay_s) in [(false, close, 0.0, 0.03), (false, close, 0.0, 0.06), (false, 0.97, 0.0, 0.09), (false, 0.98, 3.0, 0.03), (true, 0.985, 0.0, 0.03)] {
            t.spawn(move || {
                let mut n = Noise::new(3);
                let s = wet([Side { feedback, cents, delay_s, ..PLAIN }; 2], clean);
                // noise, and on the right a click, which the old sound's compressor doesn't see coming
                let (mut l, mut r): (Vec<f32>, Vec<f32>) = (0..sr as usize).map(|i| (n.next(), if i < 40 { 0.9 } else { 0.0 })).unzip();
                let mut shifter = Shifter::new(sr);
                shifter.process(&s, &mut l, &mut r);
                let first = [db(&l), db(&r)];
                for _ in 0..s.tail_s().unwrap().ceil() as usize {
                    (l, r) = (vec![0.0; sr as usize], vec![0.0; sr as usize]);
                    shifter.process(&s, &mut l, &mut r);
                }
                let fell = [first[0] - db(&l), first[1] - db(&r)];
                println!("{sr} clean {clean} {feedback} {cents}: {fell:.0?} dB");
                assert!(fell.iter().all(|f| *f > 55.0), "{sr} clean {clean} {feedback} {cents}: {fell:?}");
            });
        }
    });
}

#[test]
fn a_sample_that_is_not_a_number_does_not_stay() {
    for clean in [true, false] {
        let mut x = note(SR, 0.5);
        (x[1000], x[2000]) = (f32::NAN, f32::INFINITY);
        assert!(run_at(SR, &wet(PAIR, clean), &x).iter().flatten().all(|y| y.is_finite()));
    }
}
