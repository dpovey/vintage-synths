use super::*;
use crate::Noise;

const SR: f32 = 48_000.0;

/// A plate by itself, all wet: decay, plate 0 or 1.
fn wet(decay: f32, which: f32) -> [f32; 5] {
    [decay, 0.0, 0.0, which, 1.0]
}
fn through(p: &mut Plate, v: &[f32], x: &[f32], cut: usize) -> [Vec<f32>; 2] {
    let (mut l, mut r) = (x.to_vec(), x.to_vec());
    l.chunks_mut(cut).zip(r.chunks_mut(cut)).for_each(|(l, r)| p.run(v, l, r));
    [l, r]
}
/// While it lives, results too near zero for an ordinary number become zero, as nih-plug has it while a plug-in plays. A long tail ends in such numbers, and
/// without this Intel's and AMD's processors take up to a hundred times as long over them (F-2050).
struct AsPlayed(usize);
impl AsPlayed {
    #[cfg(target_arch = "x86_64")]
    fn swap(to: impl Fn(usize) -> usize) -> usize {
        let mut was = 0u32;
        unsafe { std::arch::asm!("stmxcsr [{}]", in(reg) &mut was) };
        unsafe { std::arch::asm!("ldmxcsr [{}]", in(reg) &(to(was as usize) as u32)) };
        was as usize
    }
    #[cfg(target_arch = "aarch64")]
    fn swap(to: impl Fn(usize) -> usize) -> usize {
        let was: usize;
        unsafe { std::arch::asm!("mrs {}, fpcr", out(reg) was) };
        unsafe { std::arch::asm!("msr fpcr, {}", in(reg) to(was)) };
        was
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    fn swap(_: impl Fn(usize) -> usize) -> usize { 0 }
    fn on() -> Self {
        Self(Self::swap(|was| was | if cfg!(target_arch = "aarch64") { 1 << 24 } else { 1 << 15 }))
    }
}
impl Drop for AsPlayed {
    fn drop(&mut self) { Self::swap(|_| self.0); }
}
#[test]
fn it_is_as_played() {
    let small = || std::hint::black_box(std::hint::black_box(f32::MIN_POSITIVE) * std::hint::black_box(0.25));
    let before = small().to_bits();
    let played = AsPlayed::on();
    let there = small().to_bits();
    drop(played);
    assert!(before != 0 && there == 0 && small().to_bits() == before);
}
/// The answers to an impulse.
fn answer(sr: f32, v: &[f32], secs: f32) -> [Vec<f32>; 2] {
    let mut x = vec![0.0; (secs * sr) as usize];
    x[0] = 1.0;
    through(&mut Plate::new(sr), v, &x, 32)
}
fn power(x: &[f32]) -> f64 {
    x.iter().map(|x| (*x as f64).powi(2)).sum::<f64>() / x.len() as f64
}
fn db(x: f64) -> f64 {
    10.0 * x.max(1e-30).log10()
}

/// The sum over all modes at every sample in double precision, each with its own loss, is the slow way that the quick one is measured by.
#[test]
fn it_is_the_sum_of_all_its_modes() {
    for (decay, which) in [(1.0, 0.0), (1.7, 0.0), (2.0, 0.0), (3.1, 1.0), (4.4, 0.0)] {
        let rate = SR as f64;
        let gap = steel::gap_for(decay as f64, which as usize);
        let modes = steel::heard(rate);
        let n = (0.25 * rate) as usize;
        let mut exact = [vec![0.0f32; n], vec![0.0f32; n]];
        for some in modes.chunks(8) {
            let mut z = [[1.0f64; 8], [0.0; 8]];
            let poles: [[f64; 2]; 8] = std::array::from_fn(|i| some.get(i).map_or([0.0; 2], |m| {
                let (s, c) = (std::f64::consts::TAU * m.hz / rate).sin_cos();
                let left = (-(steel::bare(m.hz, which as usize) + steel::damped(m.hz, gap)) / rate).exp();
                [left * c, left * s]
            }));
            for k in 0..n {
                for (i, m) in some.iter().enumerate() {
                    let (re, im) = (z[0][i], z[1][i]);
                    for side in 0..2 { exact[side][k] += (re * m.gain[side][0] - im * m.gain[side][1]) as f32 }
                    (z[0][i], z[1][i]) = (re * poles[i][0] - im * poles[i][1], re * poles[i][1] + im * poles[i][0]);
                }
            }
        }
        let y = answer(SR, &wet(decay, which), 0.25);
        for side in 0..2 {
            for part in [0..48, 48..384, 384..4800, 4800..n] {
                let off: Vec<f32> = part.clone().map(|i| y[side][i] - exact[side][i]).collect();
                let off = db(power(&off)) - db(power(&exact[side][part.clone()]));
                println!("{decay} s, plate {which}, side {side}, samples {part:?}: {off:.1} dB");
                assert!(off < -50.0);
            }
        }
    }
}

const PRINTED_HZ: [f64; 25] = [50.0, 63.0, 80.0, 100.0, 125.0, 160.0, 200.0, 250.0, 315.0, 400.0, 500.0, 630.0, 800.0, 1000.0, 1250.0, 1600.0, 2000.0, 2500.0, 3150.0, 4000.0, 5000.0, 6300.0, 8000.0, 10_000.0, 12_500.0];
/// Seconds to fall by 60 dB, read off EMT's printed curves (leaflet of 1971, page 2): without damper from 100 Hz on, "2 s" and "1 s".
const PRINTED: [&[f64]; 3] = [
    &[10.13, 8.9, 7.79, 6.9, 6.21, 5.59, 5.13, 4.77, 4.44, 4.18, 3.92, 3.72, 3.46, 3.21, 2.97, 2.74, 2.49, 2.31, 2.05, 1.72, 1.51, 1.31],
    &[2.18, 2.05, 1.9, 1.77, 1.69, 1.64, 1.62, 1.62, 1.69, 1.79, 1.9, 2.03, 2.1, 2.15, 2.21, 2.21, 2.21, 2.15, 2.1, 2.03, 1.9, 1.77, 1.6, 1.43, 1.25],
    &[0.67, 0.72, 0.74, 0.77, 0.79, 0.82, 0.82, 0.87, 0.87, 0.87, 0.9, 0.95, 1.03, 1.08, 1.13, 1.15, 1.18, 1.23, 1.23, 1.23, 1.18, 1.13, 1.03, 0.92, 0.77],
];
fn decay_s(hz: f64, gap: f64, which: usize) -> f64 {
    1000f64.ln() / (steel::bare(hz, which) + steel::damped(hz, gap))
}

#[test]
fn it_dies_away_as_emt_printed() {
    // at 500 Hz the three curves read 4.77, 1.90 and 0.90 s
    for (printed, knob) in PRINTED.iter().zip([4.77, 1.9, 0.9]) {
        let gap = if knob > LONGEST_S as f64 { steel::FAR_M[0] } else { steel::gap_for(knob, 0) };
        let off: Vec<f64> = PRINTED_HZ[25 - printed.len()..].iter().zip(*printed).map(|(hz, s)| decay_s(*hz, gap, 0) / s - 1.0).collect();
        let (mean, most) = ((off.iter().map(|x| x * x).sum::<f64>() / off.len() as f64).sqrt(), off.iter().fold(0.0f64, |m, x| m.max(x.abs())));
        let at = PRINTED_HZ[25 - printed.len() + off.iter().position(|x| x.abs() == most).unwrap()];
        println!("{knob} s, the sheet at {:.1} mm: off by {:.1} % (rms), at most {:.0} % at {at} Hz", 1e3 * gap, 100.0 * mean, 100.0 * most);
        assert!(mean < 0.08 && most < 0.22);
    }
}

/// Decay times of Greg Hopkins' recordings of a real one (a page that isn't his says CC Attribution), mean of both sides and of two of his three tone settings, at his five settings.
#[test]
fn the_second_plate_dies_away_as_a_recorded_one() {
    const HZ: [f64; 8] = [125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 12_500.0];
    for (recorded, knob) in [
        ([1.45, 1.44, 1.62, 1.62, 1.35, 1.13, 0.87, 0.65], 1.5), ([1.96, 1.98, 2.1, 2.05, 1.64, 1.28, 0.94, 0.71], 2.0), ([3.5, 3.2, 3.05, 2.68, 1.94, 1.4, 0.99, 0.76], 3.1),
        ([8.2, 5.5, 4.15, 3.15, 2.06, 1.43, 1.0, 0.76], 4.2), ([10.1, 5.95, 4.27, 3.15, 2.06, 1.43, 1.0, 0.76], 4.5),
    ] {
        let gap = steel::gap_for(knob, 1);
        let off: Vec<f64> = HZ.iter().zip(recorded).map(|(hz, s)| decay_s(*hz, gap, 1) / s - 1.0).collect();
        let mean = (off.iter().map(|x| x * x).sum::<f64>() / 8.0).sqrt();
        println!("{knob} s: {:.0?} %, rms {:.0} %", off.iter().map(|x| 100.0 * x).collect::<Vec<_>>(), 100.0 * mean);
        assert!(mean < 0.12 && off.iter().all(|x| x.abs() < 0.25));
    }
    // below that, with the sheet far away: between which seconds the two longest settings at his three tone settings lie, extrapolated from 6 and 7 s
    for (hz, least, most) in [(40.0, 19.8, 36.6), (50.0, 13.3, 21.4), (63.0, 10.5, 17.7), (80.0, 8.8, 14.5), (100.0, 8.3, 13.0)] {
        let s = decay_s(hz, steel::FAR_M[1], 1);
        println!("{hz} Hz: {s:.1} s, recorded {least} to {most}");
        assert!((least..most).contains(&s));
    }
}

/// The host stops listening when this is over: a low note must have gone by then.
#[test]
fn a_low_note_has_died_away_when_the_tail_is_said_to_end() {
    let _played = AsPlayed::on();
    const HELD_S: f32 = 4.0;
    let window = (0.5 * SR) as usize;
    for (decay, which, before) in [(4.5, 0.0, 0.0), (4.5, 1.0, 0.25), (2.0, 1.0, 0.0), (1.0, 0.0, 0.0)] {
        for hz in [30.9f32, 41.2] {
            let mut p = Plate::new(SR);
            let v = [decay, before, 0.0, which, 1.0];
            p.run(&v, &mut [0.0], &mut [0.0]);
            let tail = Effect::tail_s(&p).unwrap();
            assert!(tail <= TAIL_S);
            let ends = (HELD_S * SR) as usize;
            let x: Vec<f32> = (0..ends + (tail * SR) as usize + window).map(|i| if i < ends { 0.5 * (std::f32::consts::TAU * (hz * i as f32 / SR).fract()).sin() } else { 0.0 }).collect();
            let y = through(&mut p, &v, &x, 480);
            let fell = [0, 1].map(|side| db(power(&y[side][ends - window..ends])) - db(power(&y[side][x.len() - window..])));
            println!("{decay} s, plate {which}, {hz} Hz: a tail of {tail:.1} s, {:.0} and {:.0} dB down", fell[0], fell[1]);
            assert!(fell.iter().all(|f| *f > 60.0));
        }
    }
}

/// How loud a band a third of an octave wide is in the answer to an impulse, per hertz. `len` samples of it, by a Goertzel sum at each of some places in the band.
fn third(y: &[f32], sr: f32, hz: f64) -> f64 {
    const PLACES: usize = 60;
    (0..PLACES).map(|i| {
        let w = std::f64::consts::TAU * hz * 2f64.powf(((i as f64 + 0.5) / PLACES as f64 - 0.5) / 3.0) / sr as f64;
        let c = 2.0 * w.cos();
        let (mut a, mut b) = (0.0f64, 0.0);
        for x in y { (a, b) = (*x as f64 + c * a - b, a) }
        a * a + b * b - c * a * b
    }).sum::<f64>() / PLACES as f64
}

#[test]
fn the_whole_unit_is_within_emts_tolerances() {
    // the manual's field at 2 s, read off its print: its lower and upper edge in dB
    let field = [(63.0, -13.2, -3.5), (125.0, -9.2, -0.1), (250.0, -6.1, 1.9), (500.0, -3.75, 2.9), (1000.0, -3.1, 3.1), (2000.0, -3.5, 2.7), (4000.0, -5.8, 1.0), (8000.0, -10.0, -2.4), (12_500.0, -14.0, -6.4)];
    let y = answer(SR, &wet(2.0, 0.0), 3.0);
    for (side, y) in y.iter().enumerate() {
        let heard: Vec<f64> = field.iter().map(|(hz, ..)| db(third(y, SR, *hz))).collect();
        // the unit's gain is set by hand: where the field's middle fits best
        let by = field.iter().zip(&heard).map(|((_, a, b), h)| 0.5 * (a + b) - h).sum::<f64>() / field.len() as f64;
        for ((hz, low, high), h) in field.iter().zip(&heard) {
            println!("side {side}, {hz} Hz: {low} < {:.1} < {high}", h + by);
            assert!((*low..*high).contains(&(h + by)));
        }
    }
}

#[test]
fn modes_lie_as_close_at_the_bottom_as_at_the_top() {
    let all = steel::modes(steel::HIGHEST_HZ);
    let between = |a: f64, b: f64| all.iter().filter(|m| (a..b).contains(&m.0)).count() as f64 / (b - a);
    let [low, middle, high] = [between(50.0, 300.0), between(1000.0, 2000.0), between(15_000.0, 19_000.0)];
    println!("{} modes; a hertz has {low:.2}, {middle:.2} and {high:.2}", all.len());
    // the area over twice the stiffness; free edges add some at the bottom
    let all_over = 2.0 / (2.0 * steel::stiffness());
    assert!([low, middle, high].iter().all(|n| (n / all_over - 1.0).abs() < 0.1));
}

/// When a band first has a tenth of its greatest power, in ms.
fn arrives(y: &[f32], hz: f32) -> f32 {
    let mut f = [crate::multimode::Svf::default(); 2];
    let t = crate::multimode::Tuned::new(hz, 3.0, SR);
    let mut mean = 0.0;
    let k = pole(hz / 4.0, SR);
    let p: Vec<f32> = y[..4000].iter().map(|y| { let b = f.iter_mut().fold(*y, |x, f| f.next(x, &t).band); mean += (b * b - mean) * k; mean }).collect();
    let most = p.iter().fold(0.0f32, |m, x| m.max(*x));
    1e3 * p.iter().position(|x| *x > 0.1 * most).unwrap() as f32 / SR
}
#[test]
fn treble_comes_first_and_the_left_pickup_before_the_right() {
    let [l, r] = answer(SR, &wet(2.0, 0.0), 0.1);
    let times = [&l, &r].map(|y| [12_000.0, 6000.0, 3000.0, 1500.0, 750.0].map(|hz| arrives(y, hz)));
    println!("{times:.1?} ms");
    for t in &times { assert!(t.windows(2).all(|t| t[0] < t[1])) }
    assert!(times[0].iter().zip(&times[1]).all(|(l, r)| l < r));
}

#[test]
fn the_two_sides_are_as_loud_and_have_nothing_in_common() {
    let mut n = Noise::new(9);
    let mut pink = crate::Pink::default();
    let x: Vec<f32> = (0..8 * SR as usize).map(|_| pink.next(n.next())).collect();
    let late = 3 * SR as usize..;
    for which in [0.0, 1.0] {
        for decay in [1.0, 2.0, 4.0] {
            let [l, r] = through(&mut Plate::new(SR), &wet(decay, which), &x, 480);
            let [dry, left, right] = [&x, &l, &r].map(|y| db(power(&y[late.clone()])));
            let both = l[late.clone()].iter().zip(&r[late.clone()]).map(|(l, r)| (*l as f64) * *r as f64).sum::<f64>() / (l.len() - late.start) as f64;
            let alike = both / (power(&l[late.clone()]) * power(&r[late.clone()])).sqrt();
            println!("plate {which}, {decay} s: {:.1} and {:.1} dB over pink noise, alike by {alike:.2}", left - dry, right - dry);
            assert!((left - right).abs() < 1.5 && alike.abs() < 0.2);
            if (which, decay) == (0.0, 2.0) { assert!((left - dry).abs() < 1.5) }
        }
    }
}

#[test]
fn it_is_the_same_to_the_bit_in_blocks_of_any_size() {
    let mut n = Noise::new(2);
    let x: Vec<f32> = (0..24_000).map(|i| if i < 9000 { 0.3 * n.next() } else { 0.0 }).collect();
    let v = [1.3, 0.021, 2.0, 1.0, 1.0];
    let whole = |cut: usize| {
        let mut s = Slot::new(&INFO, SR);
        let (mut l, mut r) = (x.clone(), x.clone());
        l.chunks_mut(cut).zip(r.chunks_mut(cut)).for_each(|(l, r)| s.process(true, &v, l, r));
        [l, r]
    };
    let one = whole(24_000);
    for cut in [1, 16, 37, 64, 441, 512] { assert!(whole(cut) == one, "{cut}") }
}

#[test]
fn it_sounds_alike_at_every_sample_rate() {
    let at = [60.0, 250.0, 1000.0, 4000.0, 12_000.0];
    let heard = |sr: f32| answer(sr, &wet(2.0, 0.0), 2.0).map(|y| at.map(|hz| db(third(&y, sr, hz))));
    let one = heard(48_000.0);
    for sr in [44_100.0, 96_000.0, 192_000.0] {
        for (a, b) in heard(sr).iter().flatten().zip(one.iter().flatten()) {
            println!("{sr}: {a:.2} dB, at 48000 {b:.2}");
            assert!((a - b).abs() < 0.1);
        }
    }
}

#[test]
fn a_soft_sound_is_a_loud_one_turned_down() {
    let mut n = Noise::new(4);
    let x: Vec<f32> = (0..20_000).map(|_| n.next()).collect();
    let y = through(&mut Plate::new(SR), &wet(2.0, 0.0), &x, 64);
    for gain in [1e-6, 1e3] {
        let x: Vec<f32> = x.iter().map(|x| gain * x).collect();
        let z = through(&mut Plate::new(SR), &wet(2.0, 0.0), &x, 64);
        let off: Vec<f32> = z[0].iter().zip(&y[0]).map(|(z, y)| z / gain - y).collect();
        assert!(db(power(&off)) - db(power(&y[0])) < -110.0);
    }
}

/// `Slot` stops an effect once it has been silent for its `gap_s`.
#[test]
fn the_tail_is_whole_and_a_soft_note_after_silence_is_as_on_a_new_one() {
    let _played = AsPlayed::on();
    let v = [4.4, 0.25, 0.0, 0.0, 1.0];
    let (mut slot, mut alone) = (Slot::new(&INFO, SR), Plate::new(SR));
    let mut n = Noise::new(6);
    let mut x = vec![0.0f32; 45 * SR as usize];
    for x in &mut x[..4800] { *x = 0.5 * n.next() }
    let y = through(&mut alone, &v, &x, 512);
    let (mut l, mut r) = (x.clone(), x.clone());
    l.chunks_mut(512).zip(r.chunks_mut(512)).for_each(|(l, r)| slot.process(true, &v, l, r));
    let off = l.iter().zip(&y[0]).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
    println!("the slot's tail differs by at most {off}");
    assert!(off < 2e-6 && !slot.sounding());
    let soft: Vec<f32> = (0..36_000).map(|_| 1e-3 * n.next()).collect();
    let play = |s: &mut Slot| { let (mut l, mut r) = (soft.clone(), soft.clone()); l.chunks_mut(64).zip(r.chunks_mut(64)).for_each(|(l, r)| s.process(true, &v, l, r)); l };
    let again = play(&mut slot);
    let fresh = play(&mut Slot::new(&INFO, SR));
    let off: Vec<f32> = again.iter().zip(&fresh).map(|(a, b)| a - b).collect();
    println!("after silence: {:.1} dB off a new one", db(power(&off)) - db(power(&fresh)));
    assert!(db(power(&off)) - db(power(&fresh)) < -100.0);
}

#[test]
fn nothing_in_nothing_out() {
    let y = through(&mut Plate::new(SR), &wet(4.0, 0.0), &[0.0; 9600], 100);
    assert!(y.iter().flatten().all(|y| *y == 0.0));
}

/// Moved while it rings, the sheet changes how fast that dies away, without a jump, and the old sound keeps its level.
#[test]
fn the_damper_moves_while_it_sounds() {
    let mut n = Noise::new(8);
    let mut x = vec![0.0f32; 3 * SR as usize];
    for x in &mut x[..SR as usize] { *x = 0.3 * n.next() }
    let (mut moved, mut left) = (Plate::new(SR), Plate::new(SR));
    let at = (1.2 * SR) as usize;
    let mut y = through(&mut moved, &wet(4.0, 0.0), &x[..at], 64)[0].clone();
    y.extend(through(&mut moved, &wet(1.0, 0.0), &x[at..], 64)[0].iter());
    let still = &through(&mut left, &wet(4.0, 0.0), &x, 64)[0];
    let level = |y: &[f32], s: f32| { let a = (s * SR) as usize; db(power(&y[a..a + 4800])) };
    let fell = |y: &[f32]| (level(y, 1.4) - level(y, 2.0)) / 0.6;
    println!("dB a second: {:.0} moved, {:.0} left; just after the move {:.2} dB apart", fell(&y), fell(still), level(&y, 1.2) - level(still, 1.2));
    assert!((45.0..75.0).contains(&fell(&y)) && (11.0..24.0).contains(&fell(still)));
    // the steps from sample to sample stay as small as the sound's own
    let step = |y: &[f32], a: usize| y[a..a + 2400].windows(2).fold(0.0f32, |m, w| m.max((w[1] - w[0]).abs()));
    assert!(step(&y, at) < 1.1 * step(still, at));
    // and jumping all over while noise plays it stays in bounds
    let mut p = Plate::new(SR);
    for i in 0..300 {
        let mut l: [f32; 100] = std::array::from_fn(|_| n.next());
        let mut r = l;
        p.run(&[if i % 2 == 0 { 0.8 } else { 4.4 }, 0.01 * (i % 20) as f32, (i % 4) as f32, (i / 3 % 2) as f32, 1.0], &mut l, &mut r);
        assert!(l.iter().chain(&r).all(|y| y.abs() < 20.0));
    }
}

#[test]
fn the_delay_before_moves_it_and_changes_nothing_else() {
    let y = answer(SR, &wet(2.0, 0.0), 0.5);
    let z = answer(SR, &[2.0, 0.1, 0.0, 0.0, 1.0], 0.5);
    let off: Vec<f32> = z[1][4800..].iter().zip(&y[1]).map(|(z, y)| z - y).collect();
    assert!(z[1][..4700].iter().all(|z| z.abs() < 1e-5) && db(power(&off)) - db(power(&y[1])) < -70.0);
}

/// The valve amplifier's drawing prints no decibels: 35, 18 and 10 nF into 50 k give these.
#[test]
fn the_bass_switch_cuts_as_its_capacitors_say() {
    let at = |cut: f32| { let y = answer(SR, &[2.0, 0.0, cut, 0.0, 1.0], 3.0); [50.0, 2000.0].map(|hz| db(third(&y[0], SR, hz))) };
    let open = at(0.0);
    for (cut, want) in [(1.0, 6.3), (2.0, 11.3), (3.0, 16.2)] {
        let [low, high] = at(cut);
        println!("{cut}: {:.1} dB at 50 Hz, {:.1} at 2 kHz", low - open[0], high - open[1]);
        assert!((open[0] - low - want).abs() < 0.7 && (open[1] - high).abs() < 0.4);
    }
}

/// The numbers are ngspice's, from the drawing with its valves as plain currents: scripts/plate_circuit.py.
#[test]
fn the_valve_amplifier_is_as_ngspice_has_it() {
    const HZ: [f64; 9] = [50.0, 100.0, 200.0, 500.0, 1000.0, 2000.0, 5000.0, 10_000.0, 15_000.0];
    for (name, ours, theirs) in [
        ("out of the plate", steel::out_of_plate as fn(f64) -> steel::C, [7.62, 9.04, 6.45, 1.83, 0.0, -0.23, 1.48, 3.27, 3.37]),
        ("into the plate", steel::into_plate, [-5.49, -5.29, -4.93, -3.23, 0.0, 4.5, 9.7, 11.65, 12.14]),
    ] {
        for (hz, db) in HZ.iter().zip(theirs) {
            let y = 20.0 * (ours(*hz).abs() / ours(1000.0).abs()).log10();
            println!("{name}, {hz} Hz: {y:.2} dB, ngspice {db}");
            assert!((y - db).abs() < 0.7);
        }
    }
}

/// How much of a sound lies above 2 kHz, in dB, with a Hann window.
fn above_2k(y: &[f32]) -> f64 {
    let n = y.len();
    let y: Vec<f32> = y.iter().enumerate().map(|(i, y)| y * (0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / n as f32).cos())).collect();
    let (mut kept, all) = (y.clone(), power(&y));
    for _ in 0..4 {
        let (mut low, k) = ([0.0f32; 2], pole(2000.0, SR));
        for y in &mut kept { for low in &mut low { *low += (*y - *low) * k; *y -= *low } }
    }
    db(power(&kept)) - db(all)
}
/// A knob that moves the delay crossfades: without that, a low tone crackles.
#[test]
fn drawing_the_delay_before_makes_no_crackle() {
    let n = 2 * SR as usize;
    let tone = |i: usize| 0.3 * (std::f32::consts::TAU * (220.0 * i as f32 / SR).fract()).sin();
    let heard = |before: &dyn Fn(f32) -> f32| {
        let mut p = Plate::new(SR);
        let mut y = Vec::new();
        for b in 0..n / 64 {
            let mut l: [f32; 64] = std::array::from_fn(|i| tone(64 * b + i));
            let mut r = l;
            p.run(&[2.0, before(b as f32 * 64.0 / SR), 0.0, 0.0, 1.0], &mut l, &mut r);
            y.extend(l);
        }
        above_2k(&y[SR as usize / 2..])
    };
    let [still, stepped, drawn] = [heard(&|_| 0.05), heard(&|s| if (4.0 * s) as usize % 2 == 0 { 0.05 } else { 0.12 }), heard(&|s| 0.25 * (s - 0.7).clamp(0.0, 1.0))];
    println!("above 2 kHz: {still:.0} dB still, {stepped:.0} in steps, {drawn:.0} drawn");
    assert!(still < -95.0 && stepped < -80.0 && drawn < -60.0);
}
/// The sheet takes 30 ms for two thirds of its way.
#[test]
fn the_damper_takes_its_time() {
    for block in [32, 480] {
        let mut p = Plate::new(SR);
        through(&mut p, &wet(4.0, 0.0), &[0.0; 960], block);
        let from = p.now[0];
        through(&mut p, &wet(1.0, 0.0), &[0.0; 1440], block);
        let gone = (p.now[0] - from) / (p.goal[0] - from);
        println!("after 30 ms: {gone:.2} of the way");
        assert!((0.58..0.68).contains(&gone));
    }
}

#[test]
fn a_knob_turned_in_silence_changes_the_tail_too() {
    let mut slot = Slot::new(&INFO, SR);
    let mut play = |decay: f32, seconds: f32| {
        let (mut l, mut r) = (vec![0.0; (seconds * SR) as usize], vec![0.0; (seconds * SR) as usize]);
        slot.process(true, &[decay, 0.0, 0.0, 0.0, 1.0], &mut l, &mut r);
        slot.tail_s().unwrap()
    };
    let short = play(2.0, 2.0);
    let long = play(LONGEST_S, 0.01);
    assert!(short < 5.0 && long > 30.0, "{short} and {long}");
}
