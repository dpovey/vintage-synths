use super::*;

const RATE: f64 = 96_000.0;
const HEAD: Head = Head { spacing: 7.82e-6, gap: 9.03e-6, edges: 0.21, apart: 2.57e-3, edge_blur: 460e-6 };
const PATH: Path = Path { farthest: 0.0853, slowest: 0.1185, fastest: 0.4063 };
const MOTOR: Motor = Motor { lag_s: 0.15, up: 0.085, down: 0.070 };
const PLACES: [f64; 3] = [0.016, 0.032, 0.0853];

fn machine(rate: f64) -> (Tape, Heads<3>) {
    (Tape::new(&PATH, MOTOR, &[&HEAD], rate), Heads::new(&HEAD, &PATH, PLACES, rate))
}
/// Plays `sound` at speeds that `goal` gives for each second.
fn played(rate: f64, heads: [f32; 3], seconds: f64, goal: impl Fn(f64) -> f64, sound: impl Fn(f64) -> f64) -> Vec<f64> {
    let (mut tape, mut it) = machine(rate);
    tape.start(goal(0.0));
    (0..(seconds * rate) as usize).map(|i| {
        let t = i as f64 / rate;
        if tape.due() { tape.drive(goal(t), 0.0) }
        let y = it.next(&tape, heads);
        tape.record(sound(t) as f32);
        y as f64
    }).collect()
}
/// How loud `hz` is in the last half second, and where in its turn.
fn tone(y: &[f64], hz: f64, rate: f64) -> (f64, f64) {
    let n = (0.5 * rate) as usize;
    let from = y.len() - n;
    let (a, b) = y[from..].iter().enumerate().fold((0.0, 0.0), |(a, b), (i, y)| {
        let (s, c) = (TAU * (hz * (from + i) as f64 / rate).fract()).sin_cos();
        (a + y * s, b + y * c)
    });
    (2.0 * a.hypot(b) / n as f64, b.atan2(a))
}
fn db(x: f64) -> f64 { 20.0 * x.log10() }

#[test]
fn a_head_loses_what_its_laws_say_at_every_speed() {
    const TONES: [f64; 12] = [40.0, 72.0, 100.0, 146.0, 222.0, 400.0, 1000.0, 2000.0, 4000.0, 6000.0, 8000.0, 11_000.0];
    for (rate, speed) in [(RATE, 0.1185), (RATE, 0.25), (RATE, 0.4063), (88_200.0, 0.25), (192_000.0, 0.1185)] {
        let y = played(rate, [0.0, 0.0, 1.0], 1.5, |_| speed, |t| TONES.iter().map(|f| 0.1 * (TAU * f * t).sin()).sum());
        for hz in TONES {
            let (got, want) = (db(tone(&y, hz, rate).0 / 0.1), db(HEAD.left(hz, speed)));
            println!("{speed} m/s, {rate} Hz: {hz} Hz {got:.2} dB, by the laws {want:.2}");
            // what is 50 dB down is no longer heard beside the rest
            assert!((got - want).abs() < if want > -25.0 { 0.25 } else if want > -45.0 { 1.0 } else { 10.0 });
        }
    }
}
#[test]
fn every_head_plays_when_the_tape_gets_there() {
    for rate in [44_100.0, 88_200.0, RATE, 192_000.0] {
        for speed in [0.1185, 0.25, 0.4063] {
            for h in 0..3 {
                let mut gains = [0.0; 3];
                gains[h] = 1.0;
                let hz = 500.0;
                // by the turn of a tone, as no sample need be there at that moment
                let y = played(rate, gains, 1.4, |_| speed, |t| (TAU * hz * t).sin());
                let late = (-tone(&y, hz, rate).1 / TAU).rem_euclid(1.0) / hz;
                let want = (PLACES[h] / speed).rem_euclid(1.0 / hz);
                let off = (late - want + 0.5 / hz).rem_euclid(1.0 / hz) - 0.5 / hz;
                println!("{rate} Hz, {speed} m/s, head {h}: {:.2} us off", off * 1e6);
                // the filter for the edges turns low tones a little
                assert!(off.abs() < 30e-6);
                let quiet = ((PLACES[h] - 4e-3) / speed * rate) as usize;
                assert!(y[..quiet].iter().all(|y| y.abs() < 1e-3), "nothing comes before");
            }
        }
    }
}
/// From one end to the other an RE-201 takes 2 times 1.89 s to the longer delay and 2 times 1.07 s to the shorter, each time to the moment at which 86 % is done.
#[test]
fn the_motor_takes_its_time() {
    for (from, to, seconds) in [(0.4063, 0.1185, 3.78), (0.1185, 0.4063, 2.14)] {
        let (mut tape, _) = machine(RATE);
        tape.start(from);
        let (long, mut knots) = (|v: f64| PLACES[2] / v, 0);
        while ((long(tape.speed()) - long(from)) / (long(to) - long(from))) < 0.86 {
            tape.drive(to, 0.0);
            knots += 1;
        }
        let took = knots as f64 * KNOT as f64 / RATE;
        println!("{from} to {to} m/s: {took:.2} s, measured {seconds}");
        assert!((took / seconds - 1.0).abs() < 0.1);
    }
}
#[test]
fn what_was_recorded_at_one_speed_plays_wrongly_at_another() {
    // it slows down from 0.3 s on, so that what was recorded at 0.25 is played at less
    let y = played(RATE, [0.0, 0.0, 1.0], 0.62, |t| if t < 0.3 { 0.25 } else { 0.12 }, |t| (TAU * 1000.0 * t).sin());
    let (mut tape, _) = machine(RATE);
    tape.start(0.25);
    // the motor as it is at 0.6 s, which is what the heads' place ahead leaves of it, and when what it plays was recorded
    let mut speeds = vec![];
    for i in 0..(0.7 * RATE) as usize / KNOT { tape.drive(if i as f64 * (KNOT as f64) < 0.3 * RATE { 0.25 } else { 0.12 }, 0.0); speeds.push(tape.speed()) }
    let ahead = machine(RATE).0.ahead;
    let at = |t: f64| speeds[(t * RATE) as usize / KNOT - ahead];
    let mut place = PLACES[2];
    let mut then = 0.6;
    while place > 0.0 { then -= 1e-4; place -= at(then) * 1e-4 }
    let crossings: Vec<f64> = (0..y.len() - 1).filter(|i| y[*i] < 0.0 && y[i + 1] >= 0.0).map(|i| i as f64 + y[i] / (y[i] - y[i + 1])).collect();
    let near = crossings.iter().position(|x| *x > 0.6 * RATE).unwrap();
    let hz = 10.0 * RATE / (crossings[near + 5] - crossings[near - 5]);
    println!("{hz:.1} Hz, by the speeds {:.1}", 1000.0 * at(0.6) / at(then));
    assert!(hz < 950.0 && (hz / 1000.0 / (at(0.6) / at(then)) - 1.0).abs() < 0.002);
}
#[test]
fn it_starts_again_alike_and_a_head_may_join_later() {
    let (mut tape, mut it) = machine(RATE);
    let mut noise = crate::Noise::new(5);
    let sound: Vec<f32> = (0..60_000).map(|_| noise.next()).collect();
    let mut pass = |late: usize| {
        tape.start(0.3);
        it.clear();
        sound.iter().enumerate().map(|(i, x)| {
            if tape.due() { tape.drive(0.3 + 0.1 * (i as f64 / 9000.0).sin(), 0.0) }
            let y = if i >= late { it.next(&tape, [0.3, 0.5, 1.0]) } else { 0.0 };
            tape.record(*x);
            y
        }).collect::<Vec<f32>>()
    };
    let (one, two, late) = (pass(0), pass(0), pass(30_007));
    assert!(one == two && one.iter().any(|y| y.abs() > 0.1));
    // once it has read what it needs on both sides
    for (i, (a, b)) in one.iter().zip(&late).enumerate().skip(42_000) { assert!((a - b).abs() < 2e-4, "{i}: {a} and {b}") }
}
#[test]
fn a_sine_as_high_as_said_gets_one_percent() {
    let [first, _, third] = crate::bench::harmonics(RATE, 1000.0, 0.775, 0.0, |x| magnetised(x as f32) as f64);
    assert!((third / first - 0.01).abs() < 0.001, "{}", third / first);
    // beside Langevin's own curve
    for x in [0.1f32, 0.5, 1.0, 1.5] { assert!((magnetised(x) / (3.0 / x.tanh() - 3.0 / x) - 1.0).abs() < 0.02, "{x}") }
}
