use super::*;

#[test]
fn the_parts_agree_with_the_circuit() {
    let near = |x: f32, y: f32, by: f32| assert!((x - y).abs() <= by, "{x} for {y}");
    // the sustain knob, the envelope's peak and times
    for (knob, volts) in [(0.0, 0.0), (0.25, 2.082), (0.5, 3.854), (0.8, 6.897), (1.0, 10.943)] { near(Contour::new(0.0, 0.0, knob).sustain, volts, 0.03) }
    let rate = Rate::host(48_000.0);
    let mut e = Envelope::default();
    e.trigger();
    let s = Contour::new(0.0, 0.5, 0.5).shares(rate);
    let rise = (0..48_000).take_while(|_| e.next(&s) < Envelope::PEAK).count() as f32 / 48.0;
    near(rise, 3.4, 0.05);
    // the amplifier's gain for the envelope's volts
    let a = Amplifier::new();
    for (volts, gain) in [(0.3, 0.0), (0.5, 0.0032), (0.7, 0.0172), (1.0, 0.0418), (2.0, 0.128), (5.0, 0.391), (8.0, 0.654), (11.0, 0.917)] {
        near(a.gain(volts), gain, 0.0008 + 0.008 * gain);
    }
    // the LFO's rate over its knob
    for (knob, hz) in [(1.0, 14.20), (0.5, 4.345), (0.1, 1.194)] { near(parts::lfo_hz(knob), hz, 0.03 * hz) }
    // the filter's control
    for (volts, octaves) in [(-3.0, -3.0), (0.0, 0.0), (1.043, 1.015), (4.172, 3.773), (9.0, 4.013)] { near((curve(volts).0 / 1282.0).log2(), octaves, 0.02) }
    // the modulation knobs right at their ends
    near(sent(1.0, 1e6) * parts::PITCH, 0.0525, 0.0003);
    near(sent(1.0, 47e3) * parts::WIDTH, 0.905, 0.005);
    near(parts::filter_depth(1.0, false) * Envelope::PEAK, 7.37, 0.02);
    near(parts::filter_depth(1.0, true) * parts::LFO, 2.24, 0.03);
    assert_eq!((sent(0.0, 1e6), taken(0.0), taken(1.0)), (0.0, 0.0, 1.0));
    // the pulse, thin with its knob to the left and wide to the right; a volt at A5's 47 k makes it thinner, and so does a high note
    for (knob, volts, hz, share) in [(0.0, 0.0, 265.0, 0.0636), (0.25, 0.0, 265.0, 0.2793), (0.5, 0.0, 265.0, 0.4939), (0.75, 0.0, 265.0, 0.7080), (1.0, 0.0, 265.0, 0.9222), (0.5, 1.0, 265.0, 0.2748), (0.5, -1.0, 265.0, 0.7126)] {
        near(width(knob, volts * parts::WIDTH, Hz(hz)).0, share, 0.005);
    }
    for (knob, share) in [(0.5, 0.4565), (0.75, 0.6755)] { near(width(knob, 0.0, Hz(4939.0)).0, share, 0.01) }
}

/// The first harmonics of a turn of a wave.
fn harmonics<const N: usize>(y: &[f32]) -> [f64; N] {
    std::array::from_fn(|n| {
        let at = |i: usize| std::f64::consts::TAU * ((n + 1) * i) as f64 / y.len() as f64;
        let (re, im) = y.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, y)| (a + *y as f64 * at(i).cos(), b + *y as f64 * at(i).sin()));
        2.0 * re.hypot(im) / y.len() as f64
    })
}
fn decibels(x: f64) -> f64 {
    20.0 * x.log10()
}

#[test]
fn decay_and_release_take_as_long_as_the_circuits() {
    // ngspice with 100 k and 20 k: 0.4706 and 0.0946 s for the decay, 0.4703 and 0.0944 for the release
    for (ohms, decay, release) in [(100e3f32, 0.4706f32, 0.4703f32), (20e3, 0.0946, 0.0944)] {
        let s = Contour::new(0.0, (ohms / 1e6).cbrt(), 0.5).shares(Rate::host(48_000.0));
        let mut e = Envelope::default();
        e.trigger();
        while e.next(&s) < Envelope::PEAK {}
        let constant = |e: &mut Envelope, towards: f32| {
            let from = e.volts() - towards;
            (0..).take_while(|_| e.next(&s) - towards > from / std::f32::consts::E).count() as f32 / 48_000.0
        };
        let took = [constant(&mut e, 3.854), { e.release(); constant(&mut e, -0.077) }];
        for (took, want) in took.into_iter().zip([decay, release]) { assert!((took / want - 1.0).abs() < 0.01, "{ohms} ohms: {took} s for {want}") }
    }
}

#[test]
fn the_lfo_and_the_amplifier_bend_as_the_circuits_do() {
    let mut l = Lfo::default();
    let turn: Vec<f32> = (0..1000).map(|_| l.next(Hz(48.0), Rate::host(48_000.0))).collect();
    let h = harmonics::<7>(&turn);
    for (n, want) in [(3, -32.8), (5, -40.9), (7, -47.9)] {
        let got = decibels(h[n - 1] / h[0]);
        assert!((got - want).abs() < 1.0, "the LFO's harmonic {n}: {got} dB for {want}");
    }
    assert!((turn[0] - 4.10).abs() < 0.02, "{} V", turn[0]);
    for (volts, want) in [(3.0, -57.6), (6.0, -45.6), (10.0, -37.0), (13.0, -32.7)] {
        let y: Vec<f32> = (0..1000).map(|i| Amplifier::bent(volts * (std::f32::consts::TAU * i as f32 / 1000.0).sin())).collect();
        let h = harmonics::<3>(&y);
        let got = decibels(h[2] / h[0]);
        assert!((got - want).abs() < 0.5, "the amplifier at {volts} V: {got} dB for {want}");
    }
}

/// The whole way from an oscillator to the output, for a saw of 9.70 V and a pulse of 8.63 V that is high for 0.5007 of a turn, in ngspice; 100 k over 220 k in the filter; and the
/// gain at 10.943 V, where the envelope stays. Quiet enough at the amplifier to bend by less than 0.1 dB.
#[test]
fn an_oscillator_comes_out_as_loud_as_in_the_circuit() {
    let gain = 0.91699 * (10.943f64 - 0.55) / (11.0 - 0.55) * 100.0 / 220.0 * (OUT * 0.8 * 0.8) as f64;
    let pi = std::f64::consts::PI;
    for (knob, first) in [(-1.0, 9.70 / pi), (1.0, 2.0 * 8.63 / pi)] {
        for (note, hz) in [(24u8, 32.703), (60, 261.626)] {
            let y = play(&Patch { level: [knob, 0.0, 0.0], ..plain() }, note, 2.5);
            // ngspice's loss in the capacitors before the filter and before the amplifier, and ours after it, at 5 Hz
            let less = if note == 24 { 0.07 + 0.42 + 0.10 } else { 0.0 };
            let got = decibels(level(&y[24_000..], hz) / (first * gain)) + less;
            println!("knob {knob}, {hz} Hz: {got:+.3} dB");
            assert!(got.abs() < 0.25, "knob {knob}, {hz} Hz: {got} dB off");
        }
    }
}

#[test]
fn sync_holds_the_second_oscillator_to_the_first() {
    for (sync, held) in [(true, true), (false, false)] {
        let p = Patch { sync, level: [0.0, -1.0, 0.0], freq: [Semis(0.0), Semis(7.0)], ..plain() };
        let y = &play(&p, 57, 1.0)[9600..];
        let (first, second) = (220.0, 220.0 * 2f64.powf(7.0 / 12.0));
        // alone, it has nothing at the first one's pitch
        assert_eq!(level(y, first) > 10.0 * level(y, second), held, "{} and {}", level(y, first), level(y, second));
    }
}

#[test]
fn modulation_moves_pitch_and_width_by_the_circuits_amounts() {
    // five volts at EXT: 0.0525 octaves each in ngspice, or 0.905 V at A5 over the saw's 9.70
    let of = |modulation: f32, level: f32| {
        let p = Patch { modulation: [modulation, 0.0], from: [Source::Ext; 2], level: [level, 0.0, 0.0], ..plain() };
        let mut v = Voice::new(SR);
        v.wheel(1.0);
        v.note_on(57, 1.0, &p);
        render(&mut v, &p, 1.0).split_off(9600)
    };
    let want = 220.0 * 2f64.powf(5.0 * 0.0525);
    let got = hertz(&of(-1.0, -1.0), want);
    assert!((1200.0 * (got / want).log2()).abs() <= 3.0, "{got} Hz for {want}");
    // with the knob a fifth of the way to the right: a share s has its second harmonic at cos(pi s) of the first
    let y = of(0.2, 1.0);
    let volts = 5.0 * sent(0.2, 47e3) * parts::WIDTH;
    let share = width(0.5, volts, Hz(220.0)).0 as f64;
    assert!(volts > 0.5 && share < 0.46, "{volts} V, {share}");
    let got = (level(&y, 440.0) / level(&y, 220.0)).clamp(0.0, 1.0).acos() / std::f64::consts::PI;
    assert!((got - share).abs() < 0.01, "high for {got} of a turn, not {share}");
}

#[test]
fn a_note_doesnt_begin_with_the_ring_of_one_long_ago() {
    for many in [false, true] {
        // so low, it takes a second to die away by a factor of ten
        let p = Patch { many, resonance: 1.0, cutoff: 0.2, env: [Contour::new(0.0, 0.0, 1.0); 2], ..plain() };
        let none = Patch { level: [0.0; 3], ..p };
        let peak = |x: &[f32]| x.iter().fold(0.0f32, |a, x| a.max(x.abs()));
        let keys: &[u8] = if many { &[41, 48, 53, 57] } else { &[41] };
        let mut v = Voice::new(SR);
        for k in keys { v.note_on(*k, 1.0, &p) }
        assert!(peak(&render(&mut v, &p, 0.5)) > 0.2);
        for k in keys { v.note_off(*k, &p) }
        render(&mut v, &p, 0.3);
        // the filter still rings behind the shut amplifier, and the host has to go on
        assert!(!v.silent());
        render(&mut v, &none, 1.5);
        assert!(v.silent());
        for k in keys { v.note_on(*k, 1.0, &none) }
        let next = peak(&render(&mut v, &none, 0.5));
        assert!(next < 1e-3, "four {many}: {next}");
    }
}

#[test]
fn the_pedal_holds_on_when_the_priority_changes() {
    let p = plain();
    let mut v = Voice::new(SR);
    v.pedal(true, &p);
    let p = Patch { keys: Keys::Lowest, ..p };
    v.note_on(60, 1.0, &p);
    v.note_off(60, &p);
    assert!(v.sounding() != 0);
    v.pedal(false, &p);
    assert!(v.sounding() == 0);
}

#[test]
fn a_reset_leaves_nothing_and_begins_anew() {
    let p = Patch { env: [Contour::new(0.0, 1.0, 1.0); 2], resonance: 1.0, cutoff: 0.5, glide: Secs(0.5), drift: 1.0, ..plain() };
    let mut v = Voice::new(SR);
    let first = { v.note_on(60, 1.0, &p); render(&mut v, &p, 0.5) };
    v.reset();
    assert!(v.silent() && v.sounding() == 0);
    assert!(render(&mut v, &p, 0.5).iter().all(|x| *x == 0.0));
    v.reset();
    v.note_on(60, 1.0, &p);
    assert!(render(&mut v, &p, 0.5) == first);
}

const SR: f32 = 48_000.0;

/// The first oscillator's saw through the filter wide open, held.
fn plain() -> Patch {
    Patch {
        freq: [Semis(0.0); 2], modulation: [0.0; 2], from: [Source::Lfo; 2], width: [0.5; 2], sync: false,
        env: [Contour::new(0.0, 0.0, 1.0); 2], lfo: Hz(5.0), restart: false, cutoff: 1.0, resonance: 0.0, filter_mod: 0.0, filter_from: Source::Env,
        mode: 0.0, band: false, level: [-1.0, 0.0, 0.0], open: false, ext: Ext::Wheel, follow: 0.0, glide: Secs(0.0), keys: Keys::Newest, every: true,
        bend: Semis(2.0), vibrato: 0.0, velocity: 0.0, tune: Semis(0.0), drift: 0.0, volume: 0.8, many: false,
    }
}
fn render(v: &mut Voice, p: &Patch, secs: f32) -> Vec<f32> {
    let mut out = vec![0.0; (SR * secs) as usize];
    out.chunks_mut(32).for_each(|c| v.render(p, c, &mut [0.0; 32][..c.len()]));
    out
}
fn play(p: &Patch, note: u8, secs: f32) -> Vec<f32> {
    let mut v = Voice::new(SR);
    v.note_on(note, 1.0, p);
    let x = render(&mut v, p, secs);
    assert_eq!(v.missed(), 0);
    x
}
/// The height of a sine of so many hertz in the sound.
fn level(x: &[f32], hz: f64) -> f64 {
    let n = x.len() as f64;
    let (mut re, mut im) = (0.0, 0.0);
    for (i, &v) in x.iter().enumerate() {
        let w = 1.0 - (std::f64::consts::TAU * i as f64 / n).cos();
        let a = std::f64::consts::TAU * hz * i as f64 / SR as f64;
        re += v as f64 * w * a.cos();
        im += v as f64 * w * a.sin();
    }
    2.0 * re.hypot(im) / n
}
fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
}
fn hertz(x: &[f32], around: f64) -> f64 {
    (-60..=60).map(|c| around * 2f64.powf(c as f64 / 1200.0)).max_by(|a, b| level(x, *a).total_cmp(&level(x, *b))).unwrap()
}

#[test]
fn both_oscillators_play_in_tune_and_the_sub_an_octave_below() {
    for (level, freq, at) in [([-1.0, 0.0, 0.0], 0.0, 440.0), ([0.0, 1.0, 0.0], 7.0, 659.26), ([0.0, 0.0, 1.0], 0.0, 220.0)] {
        for note in [45, 69, 93] {
            let want = at * 2f64.powf((note as f64 - 69.0) / 12.0);
            let got = hertz(&play(&Patch { level, freq: [Semis(0.0), Semis(freq)], ..plain() }, note, 1.0)[9600..], want);
            assert!((1200.0 * (got / want).log2()).abs() <= 2.0, "{got} for {want}");
        }
    }
}

#[test]
fn what_folds_back_stays_far_below_the_note() {
    // C7: its harmonics from the 12th on lie above half the host's rate
    let f0 = 440.0 * 2f64.powf(27.0 / 12.0);
    for (name, p) in [
        ("saw", plain()),
        ("pulse", Patch { level: [1.0, 0.0, 0.0], ..plain() }),
        ("loud and resonant", Patch { level: [-1.0, -1.0, 0.0], resonance: 1.0, cutoff: 0.86, ..plain() }),
    ] {
        let x = &play(&p, 96, 1.0)[9600..];
        let top = (1..8).map(|h| level(x, h as f64 * f0)).fold(0.0, f64::max);
        let worst = (12..80).map(|h| (h as f64 * f0) % SR as f64).map(|f| f.min(SR as f64 - f))
            .filter(|f| *f < 16e3 && (f / f0 - (f / f0).round()).abs() * f0 > 60.0).map(|f| level(x, f)).fold(0.0, f64::max);
        let db = 20.0 * (worst / top).log10();
        println!("{name}: {db:.1} dB");
        assert!(db < -50.0, "{name}: {db}");
    }
}

#[test]
fn silence_is_silent_and_a_note_ends() {
    let mut v = Voice::new(SR);
    let p = Patch { resonance: 1.0, level: [-1.0, 1.0, -1.0], ..plain() };
    assert_eq!(render(&mut v, &p, 0.5).iter().fold(0.0f32, |a, x| a.max(x.abs())), 0.0);
    assert!(v.silent());
    v.note_on(60, 1.0, &p);
    assert!(rms(&render(&mut v, &p, 0.2)) > 0.02);
    v.note_off(60, &p);
    render(&mut v, &p, 1.5);
    assert!(v.silent() && rms(&render(&mut v, &p, 0.1)) < 1e-5);
    // an open amplifier goes on once it has been played, until everything is stopped
    let open = Patch { open: true, ..p };
    v.note_on(60, 1.0, &open);
    v.note_off(60, &open);
    assert!(rms(&render(&mut v, &open, 0.5)[12_000..]) > 0.02 && !v.silent());
    v.all_off();
    render(&mut v, &open, 1.5);
    assert!(v.silent());
}

#[test]
fn nothing_is_missed_while_every_knob_jumps() {
    let mut noise = Noise::new(7);
    let mut v = Voice::new(SR);
    let mut some = |low: f32, high: f32| low + (high - low) * (0.5 + 0.5 * noise.next());
    let mut peak = 0.0f32;
    for i in 0..400 {
        let p = Patch {
            freq: [Semis(some(-24.0, 24.0)), Semis(some(-24.0, 24.0))], modulation: [some(-1.0, 1.0), some(-1.0, 1.0)], sync: i % 3 == 0,
            cutoff: some(0.0, 1.0), resonance: some(0.0, 1.2).min(1.0), filter_mod: some(-1.0, 1.0), mode: some(0.0, 1.0), band: i % 5 == 0,
            level: [some(-1.0, 1.0), some(-1.0, 1.0), some(-1.0, 1.0)], ext: [Ext::Wheel, Ext::Velocity, Ext::Two, Ext::Noise][i % 4],
            filter_from: [Source::Lfo, Source::Ext, Source::Env][i % 3], from: [[Source::Lfo, Source::Ext, Source::Env][i % 3]; 2], many: i / 100 % 2 == 1, ..plain()
        };
        v.wheel(some(0.0, 1.0));
        v.note_on(some(24.0, 100.0) as u8, some(0.1, 1.0), &p);
        let x = render(&mut v, &p, 0.02);
        assert!(x.iter().all(|x| x.is_finite()));
        peak = x.iter().fold(peak, |a, x| a.max(x.abs()));
        if i % 7 == 0 { v.all_off() }
    }
    println!("peak {peak}");
    assert_eq!(v.missed(), 0);
}

#[test]
fn a_new_key_starts_the_envelopes_or_leaves_them() {
    for every in [true, false] {
        let p = Patch { every, env: [Contour::new(0.0, 0.25, 0.2); 2], ..plain() };
        let mut v = Voice::new(SR);
        v.note_on(60, 1.0, &p);
        render(&mut v, &p, 0.5);
        let low = v.modules[0].env[0].volts();
        v.note_on(64, 1.0, &p);
        render(&mut v, &p, 0.01);
        assert_eq!(v.modules[0].env[0].volts() > 2.0 * low, every);
        assert_eq!(v.sounding(), 1 << 64);
        v.note_off(64, &p);
        assert_eq!(v.sounding(), 1 << 60);
    }
}

#[test]
fn four_modules_play_four_keys() {
    let p = Patch { many: true, ..plain() };
    let mut v = Voice::new(SR);
    let keys = [48, 55, 64, 71];
    for k in keys { v.note_on(k, 1.0, &p) }
    assert_eq!(v.sounding(), keys.iter().fold(0, |a, k| a | 1 << k));
    let x = render(&mut v, &p, 1.0);
    for k in keys { assert!(level(&x[9600..], 440.0 * 2f64.powf((k as f64 - 69.0) / 12.0)) > 0.02) }
    // back to one: all of them are let go
    let one = Patch { many: false, ..p };
    render(&mut v, &one, 1.5);
    assert_eq!((v.sounding(), v.silent()), (0, true));
}

/// `cargo test --release -p monoob74 cost -- --ignored --nocapture`
#[test]
#[ignore = "measures time"]
fn cost() {
    let rich = Patch { level: [-1.0, -1.0, 0.0], cutoff: 0.5, resonance: 1.0, sync: true, filter_mod: 0.5, drift: 0.3, modulation: [0.1; 2], ..plain() };
    for (name, keys, p) in [("at rest", 0, plain()), ("one key", 1, plain()), ("one key, all in use", 1, rich), ("four keys, all in use", 4, Patch { many: true, ..rich }), ("four modules at rest", 0, Patch { many: true, ..rich })] {
        let mut v = Voice::new(SR);
        render(&mut v, &p, 0.1);
        for k in 0..keys { v.note_on(40 + 7 * k, 1.0, &p) }
        let from = std::time::Instant::now();
        render(&mut v, &p, 10.0);
        println!("cost, {name}: {:.1} % of a core", from.elapsed().as_secs_f64() * 10.0);
    }
}
