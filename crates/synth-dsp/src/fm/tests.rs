use super::*;

/// The hardware's own algorithm table, as Ken Shirriff read it from the chip (righto.com, "Yamaha DX7 chip
/// reverse-engineering, part 4: how algorithms are implemented"). For operators 6 to 1: where the
/// *next* operator's modulation comes from; whether the feedback register, the sum register and the sum take part; and how
/// many carriers beside itself the next operator has.
const ROM: [&str; 32] = [
    "1/100/0 1/000/0 1/000/1 0/001/0 1/010/1 5/011/0",
    "1/000/0 1/000/0 1/000/1 5/001/0 1/110/1 0/011/0",
    "1/100/0 1/000/1 0/001/0 1/010/0 1/010/1 5/011/0",
    "1/000/0 1/000/1 0/101/0 1/010/0 1/010/1 5/011/0",
    "1/100/2 0/001/0 1/010/2 0/011/0 1/010/2 5/011/0",
    "1/000/2 0/101/0 1/010/2 0/011/0 1/010/2 5/011/0",
    "1/100/0 0/001/0 2/011/1 0/001/0 1/010/1 5/011/0",
    "1/000/0 5/001/0 2/111/1 0/001/0 1/010/1 0/011/0",
    "1/000/0 0/001/0 2/011/1 5/001/0 1/110/1 0/011/0",
    "0/001/0 2/011/1 5/001/0 1/110/0 1/010/1 0/011/0",
    "0/101/0 2/011/1 0/001/0 1/010/0 1/010/1 5/011/0",
    "0/001/0 0/011/0 2/011/1 5/001/0 1/110/1 0/011/0",
    "0/101/0 0/011/0 2/011/1 0/001/0 1/010/1 5/011/0",
    "0/101/0 2/011/0 1/000/1 0/001/0 1/010/1 5/011/0",
    "0/001/0 2/011/0 1/000/1 5/001/0 1/110/1 0/011/0",
    "1/100/0 0/001/0 1/010/0 0/011/0 2/011/0 5/001/0",
    "1/000/0 0/001/0 1/010/0 5/011/0 2/111/0 0/001/0",
    "1/000/0 1/000/0 5/001/0 0/111/0 2/011/0 0/001/0",
    "1/100/2 4/001/2 0/011/0 1/010/0 1/010/2 5/011/0",
    "0/001/0 2/011/2 5/001/0 1/110/2 4/011/2 0/011/0",
    "1/001/3 3/001/3 5/011/0 1/110/3 4/011/3 0/011/0",
    "1/100/3 4/001/3 4/011/3 0/011/0 1/010/3 5/011/0",
    "1/100/3 4/001/3 0/011/0 1/010/3 0/011/3 5/011/0",
    "1/100/4 4/001/4 4/011/4 0/011/4 0/011/4 5/011/0",
    "1/100/4 4/001/4 0/011/4 0/011/4 0/011/4 5/011/0",
    "0/101/0 2/011/2 0/001/0 1/010/2 0/011/2 5/011/0",
    "0/001/0 2/011/2 5/001/0 1/110/2 0/011/2 0/011/0",
    "5/001/0 1/110/0 1/010/2 0/011/0 1/010/2 0/011/2",
    "1/100/3 0/001/0 1/010/3 0/011/3 0/011/3 5/011/0",
    "5/001/0 1/110/0 1/010/3 0/011/3 0/011/3 0/011/3",
    "1/100/4 0/001/4 0/011/4 0/011/4 0/011/4 5/011/0",
    "0/101/5 0/011/5 0/011/5 0/011/5 0/011/5 5/011/5",
];

#[test]
fn algorithms_do_what_the_hardwares_table_does() {
    for (n, (row, ours)) in ROM.iter().zip(&ALGORITHMS).enumerate() {
        let (mut sum, mut fed) = (0u8, 0);
        let mut inputs = [0u8; 6];
        let mut to = None;
        let mut mates = [0; 6];
        for (k, col) in row.split(' ').enumerate() {
            let (op, b) = (5 - k, col.as_bytes());
            let (me, old) = (1u8 << op, sum);
            if b[2] == b'1' { fed = op }
            sum = if b[3] == b'1' { old } else { 0 } | if b[4] == b'1' { me } else { 0 };
            let next = (op + 5) % 6;
            inputs[next] = match b[0] { b'1' => me, b'2' => old | me, b'3' => old, b'4' => 1 << fed, _ => 0 };
            if b[0] == b'5' { to = Some(next) }
            mates[next] = (b[6] - b'0') as u32;
        }
        assert_eq!(*ours, Algorithm { inputs, carriers: sum, feedback: (fed, to.unwrap()) }, "algorithm {}", n + 1);
        for op in 0..6 {
            assert_eq!(mates[op], if sum >> op & 1 == 1 { sum.count_ones() - 1 } else { 0 }, "algorithm {}", n + 1);
        }
    }
}

#[test]
fn run_passes_modulation_along_the_paths() {
    // algorithm 16: 6 > 5 > 1, 4 > 3 > 1, 2 > 1
    let mut seen = [0; 6];
    let (sum, back) = ALGORITHMS[15].run(1000, |n, m| { seen[n] = m; 1 << n });
    assert_eq!(seen, [0b010110, 0, 0b001000, 0, 0b100000, 1000]);
    assert_eq!((sum, back), (1, 1 << 5));
    // algorithm 4: the feedback comes from operator 4 and goes to operator 6
    let (sum, back) = ALGORITHMS[3].run(7, |n, m| if n == 5 { m } else { 1 << n });
    assert_eq!((sum, back), (0b001001, 1 << 3));
}

fn spectrum(x: &[f64], cycles: usize) -> f64 {
    let (mut re, mut im) = (0.0, 0.0);
    for (i, v) in x.iter().enumerate() {
        let a = TAU * cycles as f64 * i as f64 / x.len() as f64;
        re += v * a.cos();
        im += v * a.sin();
    }
    2.0 * (re * re + im * im).sqrt() / x.len() as f64
}

/// J_n(x)
fn bessel(n: i32, x: f64) -> f64 {
    (0..2000).map(|k| { let t = (k as f64 + 0.5) / 2000.0 * TAU / 2.0; (n as f64 * t - x * t.sin()).cos() }).sum::<f64>() / 2000.0
}

#[test]
fn both_operators_make_the_sidebands_the_theory_gives() {
    // a carrier at 64 cycles and a modulator at 64 of 8192 samples with an index of pi
    let (t, s) = (&*TABLES, Pure::default());
    let steps = 2.0 * STEPS as f64;
    let exact: Vec<f64> = (0..8192).map(|i| {
        let m = t.sine(i * 128, steps as i32 * 4) / 2;
        t.sine(i * 32 + m, 0) as f64 / 16384.0
    }).collect();
    let pure: Vec<f64> = (0..8192).map(|i| {
        let m = s.sine(i as f32 / 32.0, steps as f32) * 2.0;
        s.sine(i as f32 / 128.0 + m, 0.0) as f64
    }).collect();
    // the modulator runs at 256 cycles, the carrier at 64
    for (name, x) in [("tables", exact), ("pure", pure)] {
        for n in -3i32..=3 {
            let line = (64 + 256 * n).unsigned_abs() as usize;
            let (got, want) = (spectrum(&x, line), bessel(n, TAU / 2.0).abs());
            assert!((got - want).abs() < 0.004, "{name}, sideband {n}: {got} instead of {want}");
        }
    }
}

#[test]
fn the_tables_are_close_to_a_sine_and_carry_their_own_noise() {
    let t = &*TABLES;
    let worst = |down: i32| (0..4096).map(|p| {
        let want = 16384.0 * ((p as f64 + 0.5) / 4096.0 * TAU).sin() * (-down as f64 / 1024.0).exp2();
        (t.sine(p, down) as f64 - want).abs()
    }).fold(0.0, f64::max);
    assert!(worst(0) < 20.0, "{}", worst(0));
    assert!(worst(3072) < 5.0, "{}", worst(3072));
    assert_eq!(t.sine(1024, 16 * 1024), 0);
    assert!((0..4096).all(|p| t.sine(p + 4096, 100) == t.sine(p, 100) && t.sine(p - 4096, 100) == t.sine(p, 100)), "the phase wraps");
}

#[test]
fn pitch_steps_have_twelve_bits() {
    let t = &*TABLES;
    for pitch in (-6000..6000).step_by(7) {
        let want = (1u32 << 20) as f64 * (pitch as f64 / 1024.0).exp2();
        let cents = 1200.0 * (t.step(pitch, (1u32 << 20) as f64) as f64 / want).log2();
        assert!(cents.abs() < 0.45, "{pitch}: {cents} cents");
    }
}

#[test]
fn the_converter_drops_bits_only_when_loud() {
    assert!((-1024..1024).all(|v| float_convert(v) == v));
    assert!((1024..2048).all(|v| float_convert(v) == v & !1 && float_convert(!v) == !v & !1));
    assert!((4096..16384).all(|v| float_convert(v) == v & !7));
    assert_eq!((float_convert(99999), float_convert(-99999)), (16376, -16384));
}

fn shape(rates: [u8; 4], levels: [i32; 4]) -> Shape {
    Shape { rates, levels }
}

#[test]
fn an_envelope_falls_at_the_stated_rate() {
    for rate in [20, 21, 31, 44, 47, 48, 63] {
        // half a step a tick at 44, and four more is twice as fast
        let per_tick = (4 + rate % 4) as f64 / 8.0 * ((rate / 4) as f64 - 11.0).exp2();
        let s = shape([63, rate as u8, rate as u8, 63], [4000, 16, 16, 16]);
        let mut e = Envelope::new();
        e.key(true);
        while e.stage() == 0 { e.tick(&s); }
        let n = (3000.0 / per_tick) as i32;
        (0..n).for_each(|_| { e.tick(&s); });
        let fell = 4000 - e.level();
        assert!((fell - 3000).abs() < 40, "rate {rate}: fell {fell}");
    }
}

#[test]
fn an_envelope_rises_fast_then_slowly_and_jumps_the_first_part() {
    let s = shape([30, 30, 30, 30], [3840, 3840, 3840, 16]);
    let mut e = Envelope::new();
    e.key(true);
    e.tick(&s);
    assert!(e.level() >= 1716);
    let mut time = |to| { let mut n = 0; while e.level() < to { e.tick(&s); n += 1; } n };
    let (a, b) = (time(2800), time(3840));
    assert!(b > a, "{a} then {b}");
}

#[test]
fn an_envelope_holds_its_third_level_and_follows_it() {
    let mut s = shape([63, 63, 63, 63], [4000, 3000, 3500, 100]);
    let mut e = Envelope::new();
    e.key(true);
    let mut top = 0;
    (0..4000).for_each(|_| top = top.max(e.tick(&s)));
    assert_eq!((top, e.level(), e.stage()), (4000, 3500, 2));
    s.levels[2] = 2000;
    (0..2000).for_each(|_| { e.tick(&s); });
    assert_eq!(e.level(), 2000, "a level changed under a held note is heard");
    e.key(false);
    (0..2000).for_each(|_| { e.tick(&s); });
    assert_eq!((e.level(), e.stage()), (100, 3));
    e.key(true);
    e.tick(&s);
    assert!(e.level() >= 100 && e.stage() == 0);
}
