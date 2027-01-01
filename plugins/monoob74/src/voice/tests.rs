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
    near(sent(1.0, 1e6) * parts::PITCH, 0.0557, 0.0006);
    near(sent(1.0, 47e3) * parts::WIDTH, 0.906, 0.02);
    near(parts::filter_depth(1.0, false) * Envelope::PEAK, 7.37, 0.02);
    near(parts::filter_depth(1.0, true) * parts::LFO, 2.24, 0.03);
    assert_eq!((sent(0.0, 1e6), taken(0.0), taken(1.0)), (0.0, 0.0, 1.0));
    // the pulse: a square in the middle, 7.5 and 92.5 % at the ends
    for (knob, share) in [(0.0, 0.931), (0.5, 0.503), (1.0, 0.074)] { near(width(knob, 0.0, Hz(1.0)).0, share, 0.005) }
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
    render(&mut v, &p, 0.3);
    assert!(v.silent() && rms(&render(&mut v, &p, 0.1)) < 1e-5);
    // an open amplifier goes on once it has been played, until everything is stopped
    let open = Patch { open: true, ..p };
    v.note_on(60, 1.0, &open);
    v.note_off(60, &open);
    assert!(rms(&render(&mut v, &open, 0.5)[12_000..]) > 0.02 && !v.silent());
    v.all_off();
    render(&mut v, &open, 0.1);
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
    render(&mut v, &one, 0.3);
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
