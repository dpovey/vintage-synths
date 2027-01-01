use super::*;
use crate::bench;

const RATE: f64 = 96_000.0;

fn harmonics(hz: f64, volts: f64, cutoff: f32, resonance: f32) -> [[f64; 5]; 2] {
    let of = |take: fn(Volts) -> f32| {
        let mut f = StateFilter::new(RATE as f32);
        let h = bench::harmonics::<5>(RATE, hz, volts, 0.5, |x| take(f.next(x as f32, cutoff, resonance)) as f64);
        assert_eq!(f.missed(), 0);
        h
    };
    [of(|v| v.low), of(|v| v.band)]
}

#[test]
fn the_code_is_that_of_the_circuit() {
    bench::code_is_current(concat!(env!("CARGO_MANIFEST_DIR"), "/src/state_filter_code.rs"), "state_filter.rs", StateFilter::made);
}

/// Volts and hertz of a sine, the frequency, RES; then what ngspice makes of it, low-pass and band-pass: dB of a volt, and harmonics 2 to 5 below it. From
/// `scripts/sem_circuit.py loud`; the frequencies are where its resonance peaks.
type Row = (f64, f64, f32, f32, [f64; 5], [f64; 5]);
const LOUD: [Row; 11] = [
    (5.0, 200.0, 1050.6, 0.00, [6.3, -62.4, -82.4, -86.3, -88.6], [-8.1, -57.2, -90.5, -108.7, -114.0]),
    (5.0, 200.0, 1050.6, 1.00, [7.4, -74.8, -81.8, -106.3, -96.3], [-7.0, -51.8, -69.9, -90.1, -82.3]),
    (5.0, 1000.0, 1050.6, 0.00, [-2.1, -69.6, -79.7, -101.8, -106.3], [-2.5, -70.8, -72.3, -105.0, -99.0]),
    (5.0, 1000.0, 1050.6, 0.80, [12.3, -52.0, -53.4, -89.4, -74.3], [11.9, -51.3, -44.6, -84.9, -60.7]),
    (5.0, 1000.0, 1050.6, 1.00, [22.0, -36.0, -47.2, -58.7, -57.9], [22.3, -34.1, -43.6, -45.9, -48.1]),
    (0.5, 1000.0, 1050.6, 1.00, [7.0, -56.4, -56.5, -102.2, -90.6], [6.6, -56.3, -47.0, -96.2, -77.0]),
    (10.0, 200.0, 1050.6, 0.80, [13.5, -63.3, -68.9, -96.7, -81.7], [-0.9, -45.7, -57.4, -74.5, -72.6]),
    (10.0, 1000.0, 1050.6, 1.00, [22.3, -34.9, -49.2, -46.7, -41.7], [22.6, -30.0, -37.9, -41.9, -32.0]),
    (5.0, 5000.0, 5212.8, 1.00, [21.8, -37.6, -49.3, -58.1, -62.3], [22.1, -36.6, -45.3, -53.3, -57.3]),
    (3.0, 438.0, 438.3, 0.90, [11.8, -52.1, -53.9, -90.9, -74.9], [11.9, -51.6, -45.1, -87.0, -61.2]),
    (3.0, 438.0, 438.3, 1.00, [18.8, -43.6, -51.9, -71.2, -73.9], [19.1, -43.2, -47.0, -70.0, -61.0]),
];

#[test]
fn loud_sounds() {
    let db = |x: f64| 20.0 * x.log10();
    std::thread::scope(|s| for (volts, hz, cutoff, r, low, band) in LOUD { s.spawn(move || {
        for ((h, n), them) in harmonics(hz, volts, cutoff, r).iter().zip(["L", "B"]).zip([low, band]) {
            println!("{volts} {hz} {r} {n} {:.2} dBV | {} || {them:?}", db(h[0]), h[1..].iter().map(|x| format!("{:.1} ", db(x / h[0]))).collect::<String>());
            // where a small sound rings most, a little of the frequency is a lot of the level
            assert!((db(h[0]) - them[0]).abs() < if r == 1.0 { 0.25 } else { 0.1 }, "{volts} V, {hz} Hz, RES {r}, {n}: {}", db(h[0]));
            // the second and the third; the higher ones are fainter than what ngspice's steps leave
            for (i, want) in them[1..3].iter().enumerate().filter(|x| *x.1 > -60.0) {
                let got = db(h[i + 1] / h[0]);
                // driven far past its end at the peak, the third of ours is higher
                let most = if volts == 10.0 && r == 1.0 { 5.5 } else { 2.0 };
                assert!((got - want).abs() < most, "{volts} V, {hz} Hz, RES {r}, {n}, harmonic {}: {got} for {want}", i + 2);
            }
        }
    }); });
}

/// The band-pass's peak for a small sound, in hertz and dB, from ngspice (`scripts/sem_circuit.py curves`): RES 0, .5, .8, .95 and 1, at five currents. The first number is
/// the frequency asked for, which is where the last one peaks.
const PEAKS: [(f32, [(f64, f64); 5]); 5] = [
    (105.3, [(60.5, -16.16), (98.9, -7.65), (102.4, -0.66), (104.4, 9.78), (105.3, 33.06)]),
    (438.3, [(416.0, -16.48), (433.3, -7.74), (435.9, -0.79), (437.5, 9.56), (438.3, 31.70)]),
    (1050.6, [(1035.8, -16.50), (1047.6, -7.77), (1049.0, -0.85), (1050.0, 9.37), (1050.6, 29.66)]),
    (5212.8, [(5303.3, -16.56), (5245.2, -7.94), (5227.0, -1.22), (5216.7, 8.24), (5212.8, 21.94)]),
    (14958.2, [(15784.8, -16.70), (15217.8, -8.33), (15073.0, -2.04), (14991.6, 6.02), (14958.2, 14.32)]),
];
#[test]
fn small_sounds() {
    std::thread::scope(|s| for (cutoff, rows) in PEAKS { for (r, (hz, db)) in [0.0f32, 0.5, 0.8, 0.95, 1.0].into_iter().zip(rows) { s.spawn(move || {
        const TINY: f32 = 1e-3;
        // one that is knocked beside one that isn't, so that what still settles cancels
        let mut both = [(); 2].map(|_| StateFilter::new(RATE as f32));
        for _ in 0..48_000 { for f in &mut both { f.next(0.0, cutoff, r); } }
        let answer: Vec<f64> = (0..240_000).map(|i| {
            let [knocked, still] = &mut both;
            ((knocked.next(if i == 0 { TINY } else { 0.0 }, cutoff, r).band - still.next(0.0, cutoff, r).band) / TINY) as f64
        }).collect();
        let at = |hz: f64| {
            let (mut re, mut im) = (0.0, 0.0);
            for (i, y) in answer.iter().enumerate() { let p = TAU * hz * i as f64 / RATE; re += y * p.cos(); im += y * p.sin() }
            20.0 * re.hypot(im).log10()
        };
        let (mut middle, mut far) = (hz, 0.1);
        for _ in 0..5 {
            let best = (-8..=8).map(|i| middle * (1.0 + far * i as f64 / 8.0)).map(|f| (at(f), f)).fold((-999.0, 0.0), |a, b| if b.0 > a.0 { b } else { a });
            (middle, far) = (best.1, far / 4.0);
        }
        println!("{cutoff} {r}: {middle:.1} Hz {:.2} dB || {hz} {db}", at(middle));
        // without resonance the peak is so wide that its place says little
        assert!((at(middle) - db).abs() < if r < 1.0 { 0.15 } else { 0.5 }, "{cutoff} {r}: {} dB", at(middle));
        assert!(r < 0.8 || (middle / hz - 1.0).abs() < if cutoff < 10_000.0 { 0.005 } else { 0.012 }, "{cutoff} {r}: {middle} Hz");
    }); } });
}

/// How far the two formulas that Octa-Ob80 and Twin-Y77 play with are from this, set to the same frequency and the same Q for a small sound: a saw whose ninth harmonic lies on the
/// peak, in dB a harmonic, over those within 40 dB of the loudest.
#[test]
fn beside_the_formulas() {
    use crate::{multimode::{Svf, Tuned}, svf::StateVariable, vco::Vco};
    const LEVEL: f32 = 0.47;
    const CUTOFF: f32 = 1050.6;
    const NOTE: f64 = CUTOFF as f64 / 9.0;
    let of = |next: &mut dyn FnMut(f32) -> f32, oscillators: f32| {
        let mut v = Vco::default();
        // whole cycles, once it has settled
        let to = 96_000 + (100.0 * RATE / NOTE).round() as usize;
        let y: Vec<f64> = (0..to).map(|_| next(oscillators * v.next((NOTE / RATE) as f32, 0.5, None).saw) as f64).collect();
        std::array::from_fn::<f64, 60, _>(|n| {
            let (mut re, mut im) = (0.0, 0.0);
            for (i, y) in y[96_000..].iter().enumerate() { let p = TAU * NOTE * (n + 1) as f64 * i as f64 / RATE; re += y * p.cos(); im += y * p.sin() }
            20.0 * (re.hypot(im) / oscillators as f64).log10()
        })
    };
    // RES, and the Q that its peak in `PEAKS` stands for
    std::thread::scope(|s| for (resonance, q) in [(0.0, 0.33f32), (0.8, 2.0), (0.95, 6.4), (1.0, 66.0)] { for oscillators in [0.1f32, 1.0, 3.0] { s.spawn(move || {
        let mut f = StateFilter::new(RATE as f32);
        let ours = of(&mut |x| f.next(4.86 * x, CUTOFF, resonance).low / (4.86 * StateFilter::PASS), oscillators);
        let mut diodes = StateVariable::new(2.7 * LEVEL, 0.19);
        let one = of(&mut |x| diodes.process(LEVEL * x, CUTOFF, 1.0 / q, RATE as f32) / LEVEL, oscillators);
        let (mut plain, tuned) = (Svf::default(), Tuned::new(CUTOFF, q, RATE as f32));
        let two = of(&mut |x| plain.next(x, &tuned).low, oscillators);
        let top = ours.iter().fold(-999.0, |a: f64, x| a.max(*x));
        let [(a, a9), (b, b9)] = [one, two].map(|them| {
            let off: Vec<f64> = ours.iter().zip(&them).enumerate().filter(|(i, (x, _))| *i != 8 && **x > top - 40.0).map(|(_, (x, y))| (x - y).abs()).collect();
            (off.iter().sum::<f64>() / off.len() as f64, them[8] - ours[8])
        });
        println!("RES {resonance}, {oscillators} oscillators: Octa-Ob80's {a:.1} dB off, on the peak {a9:+.1}; Twin-Y77's {b:.1} dB off, on the peak {b9:+.1}");
        // at ordinary settings nobody could tell; loud and resonant, the circuit holds the peak down
        if resonance < 0.9 && oscillators <= 1.0 { assert!(a < 0.5 && b < 0.5 && a9.abs() < 1.0 && b9.abs() < 1.0) }
    }); } });
}

#[test]
fn silence_stays_silent_and_a_microvolt_gets_through() {
    let mut f = StateFilter::new(RATE as f32);
    for (hz, r) in [(1000.0, 0.5), (40.0, 1.0), (8000.0, 0.0)] {
        let v = f.next(0.0, hz, r);
        println!("peak of silence: {v:?}");
        assert!([v.high, v.band, v.low].iter().all(|x| x.abs() < 1e-6), "{v:?}");
    }
    let h = bench::harmonics::<1>(RATE, 200.0, 1e-6, 1.0, |x| f.next(x as f32, 4000.0, 0.0).low as f64);
    println!("peak of a microvolt: {:.3} uV", h[0] * 1e6);
    assert!((h[0] * 1e6 / StateFilter::PASS as f64 - 1.0).abs() < 0.1, "{}", h[0]);
}

#[test]
fn nothing_is_missed_under_noise_with_knobs_that_jump() {
    let mut noise = crate::Noise::new(3);
    let mut f = StateFilter::new(RATE as f32);
    let (mut hz, mut r, mut most) = (1000.0, 0.5, 0.0f32);
    for i in 0..192_000 {
        if i % 97 == 0 { (hz, r) = (20.0 * 1000f32.powf(0.5 + 0.5 * noise.next()), 0.5 + 0.5 * noise.next()) }
        let v = f.next(30.0 * noise.next(), hz, r);
        most = most.max(v.high.abs()).max(v.band.abs()).max(v.low.abs());
    }
    assert_eq!(f.missed(), 0);
    assert!(most < 17.0, "{most} V");
    // and it comes back to where it rests
    f.reset();
    let rest = f.next(0.0, 1000.0, 0.5);
    let mut g = StateFilter::new(RATE as f32);
    assert_eq!(rest, g.next(0.0, 1000.0, 0.5));
}

/// How much folds back at 96 kHz: a loud 7 kHz tone, whose harmonics from the seventh on lie above half of that.
#[test]
fn what_folds_back_is_faint() {
    let mut f = StateFilter::new(RATE as f32);
    let y: Vec<f64> = (0..192_000).map(|i| f.next(10.0 * (TAU * 7000.0 * i as f64 / RATE).sin() as f32, 7000.0, 0.8).low as f64).collect();
    let at = |hz: f64| {
        let (mut re, mut im) = (0.0, 0.0);
        for (i, y) in y[96_000..].iter().enumerate() { let p = TAU * hz * i as f64 / RATE; re += y * p.cos(); im += y * p.sin() }
        re.hypot(im)
    };
    let worst = (7..14).map(|n| (RATE - 7000.0 * n as f64).abs()).map(at).fold(0.0, f64::max);
    let db = 20.0 * (worst / at(7000.0)).log10();
    println!("peak of what folds: {db:.1} dB");
    assert!(db < -60.0, "{db}");
}

/// `cargo test --release -p synth-dsp state_filter::tests::cost -- --ignored --nocapture`
#[test]
#[ignore = "measures time"]
fn cost() {
    let mut noise = crate::Noise::new(3);
    for (name, volts, r) in [("rest", 0.0, 0.5), ("a saw", 4.86, 0.5), ("two saws, resonant", 9.72, 1.0), ("loud noise", 15.0, 1.0)] {
        let mut f = StateFilter::new(RATE as f32);
        let from = std::time::Instant::now();
        let mut sum = 0.0;
        for i in 0..960_000 {
            let x = if name == "loud noise" { noise.next() } else { 2.0 * (i as f32 * 110.0 / 96_000.0).fract() - 1.0 };
            // the envelope moves it
            sum += f.next(volts * x, 1000.0 + (i / 2 % 4800) as f32 * (volts > 0.0) as u8 as f32, r).low;
        }
        println!("cost, {name}: {:.1} % of a core {}", from.elapsed().as_secs_f64() * 10.0, if sum == 1.0 { "" } else { " " });
    }
}
