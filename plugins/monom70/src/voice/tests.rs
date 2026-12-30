use super::*;
use synth_dsp::vco::VcoOut;
use std::f64::consts::TAU;

const SR: f32 = 48000.0;

fn env(a: f32, d: f32, s: f32, r: f32) -> Adsr {
    Adsr { attack_s: a, decay_s: d, sustain: s, release_s: r }
}
/// Oscillator 1's saw through an open filter, everything else off.
fn plain() -> Patch {
    Patch {
        tune: Semis(0.0), glide: Secs(0.0), mod_mix: 0.0, mod_osc: false, mod_filter: false, octave: [Octaves(0.0); 3], shape: [Shape::Saw; 3],
        freq: [Semis(0.0); 2], three_follows: true, level: [0.5, 0.0, 0.0], noise: 0.0, pink: false, cutoff: 1.0, emphasis: 0.0,
        contour: 0.0, track: 0.0, filter_env: env(0.001, 0.3, 1.0, SHORT_S), amp_env: env(0.001, 0.3, 1.0, SHORT_S),
        volume: 0.8, a440: false, drift: 0.0,
    }
}
fn render(v: &mut Voice, p: &Patch, secs: f32) -> Vec<f32> {
    let mut out = vec![0.0; (v.rate.hz() * secs) as usize];
    out.chunks_mut(32).for_each(|c| v.render(p, c, &mut [0.0; 32][..c.len()]));
    out
}
fn play(p: &Patch, note: u8, secs: f32) -> Vec<f32> {
    let mut v = Voice::new(SR);
    v.note_on(note, 1.0, p);
    render(&mut v, p, secs)
}
/// Level of one frequency by a Hann-windowed single-bin transform. 1.0 for a full-scale sine.
fn level(x: &[f32], hz: f64) -> f64 {
    let n = x.len() as f64;
    let (mut re, mut im) = (0.0, 0.0);
    for (i, &v) in x.iter().enumerate() {
        let w = 1.0 - (TAU * i as f64 / n).cos();
        let a = TAU * hz * i as f64 / SR as f64;
        re += v as f64 * w * a.cos();
        im -= v as f64 * w * a.sin();
    }
    2.0 * (re * re + im * im).sqrt() / n
}
fn peak_hz(x: &[f32], around: f64, cents: i32) -> f64 {
    let f = |c: i32| around * 2f64.powf(c as f64 / 1200.0);
    (-cents..=cents).map(f).max_by(|a, b| level(x, *a).total_cmp(&level(x, *b))).unwrap()
}
fn cents(got: f64, want: f64) -> f64 {
    1200.0 * (got / want).log2()
}
fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
}
fn only(i: usize) -> [f32; 3] {
    std::array::from_fn(|k| if k == i { 0.5 } else { 0.0 })
}

#[test]
fn every_oscillator_plays_in_tune_in_every_range() {
    for i in 0..3 {
        // 32' to 2'
        for octave in -2..=2 {
            let mut p = Patch { level: only(i), ..plain() };
            p.octave[i] = Octaves(octave as f32);
            let want = 440.0 * 2f64.powi(octave);
            let c = cents(peak_hz(&play(&p, 69, 1.2)[9600..], want, 30), want);
            assert!(c.abs() <= 1.0, "oscillator {} at {want} Hz: {c} cents", i + 1);
        }
    }
    let up = Patch { level: only(1), freq: [Semis(7.0), Semis(0.0)], ..plain() };
    let want = 440.0 * 2f64.powf(7.0 / 12.0);
    assert!(cents(peak_hz(&play(&up, 69, 1.2)[9600..], want, 30), want).abs() <= 1.0, "a fifth up");
}

#[test]
fn oscillator_3_let_go_spans_the_specified_range() {
    assert!((free_hz(LO, Semis(-7.0)).0 - 0.1).abs() < 0.01);
    assert!((free_hz(Octaves(2.0), Semis(7.0)).0 / 20000.0 - 1.0).abs() < 0.02);
    // and it ignores the keys
    let p = Patch { level: only(2), three_follows: false, ..plain() };
    let want = free_hz(Octaves(0.0), Semis(0.0)).0 as f64;
    for key in [40, 64] {
        let got = peak_hz(&play(&p, key, 1.2)[9600..], want, 30);
        assert!(cents(got, want).abs() <= 2.0, "{got}");
    }
}

/// Everything that is not a harmonic of `f0`, relative to the strongest harmonic, below 16 kHz.
fn worst_alias(x: &[f32], f0: f64) -> f64 {
    let top = (1..8).map(|h| level(x, h as f64 * f0)).fold(0.0, f64::max);
    let sr = SR as f64;
    let mut worst = 0.0f64;
    for h in 8..90 {
        let mut f = (h as f64 * f0) % sr;
        if f > sr / 2.0 { f = sr - f }
        let off = (f / f0 - (f / f0).round()).abs() * f0;
        if f < 16000.0 && off > 60.0 { worst = worst.max(level(x, f)) }
    }
    20.0 * (worst / top).log10()
}

#[test]
fn aliases_stay_far_below_the_note() {
    // C7, and the same pushed hard into the ladder
    let f0 = 440.0 * 2f64.powf(27.0 / 12.0);
    for shape in [Shape::Triangle, Shape::Shark, Shape::Saw, Shape::Square, Shape::Wide, Shape::Narrow] {
        for (name, drive, limit) in [("", 0.5, -60.0), (" driven", 1.0, -50.0)] {
            let p = Patch { shape: [shape; 3], level: [drive, 0.0, 0.0], ..plain() };
            let db = worst_alias(&play(&p, 96, 1.0)[9600..], f0);
            println!("{shape:?}{name}: worst alias {db:.1} dB");
            assert!(db < limit, "{shape:?}{name} {db}");
        }
    }
}

/// The pitch at which the filter oscillates by itself, and its level.
fn whistle(p: &Patch, note: u8, around: f64) -> (f64, f64) {
    let q = Patch { level: [0.0; 3], emphasis: 1.0, ..*p };
    let mut v = Voice::new(SR);
    v.note_on(note, 1.0, &q);
    render(&mut v, &Patch { noise: 0.3, ..q }, 0.1);
    let x = render(&mut v, &q, 1.5);
    let hz = peak_hz(&x[24000..], around, 60);
    (hz, level(&x[24000..], hz))
}

#[test]
fn cutoff_covers_the_specified_range_and_follows_the_keys() {
    for (knob, hz) in [(0.5, 40.0 * 500f64.sqrt()), (1.0, 20000.0)] {
        let (got, level) = whistle(&Patch { cutoff: knob, ..plain() }, 60, hz);
        println!("cutoff {knob}: {got:.0} Hz, {level:.3}");
        assert!(level > 0.01 && cents(got, hz).abs() < 40.0, "{knob}: {got} for {hz}");
    }
    // the bottom F leaves it alone; each switch adds its share of an octave per octave
    let base = 40.0 * 500f64.sqrt();
    for (track, octaves) in [(0.0, 0.0), (1.0 / 3.0, 1.0 / 3.0), (2.0 / 3.0, 2.0 / 3.0), (1.0, 1.0)] {
        for (note, up) in [(29, 0.0), (41, 1.0)] {
            let want = base * 2f64.powf(octaves * up);
            let (got, _) = whistle(&Patch { cutoff: 0.5, track, ..plain() }, note, want);
            assert!(cents(got, want).abs() < 25.0, "track {track}, key {note}: {got} for {want}");
        }
    }
    // four octaves of contour, held at the top by the sustain
    let want = 16.0 * 200.0;
    let cutoff = (200.0f32 / 40.0).log2() / CUTOFF.1.0;
    let (got, _) = whistle(&Patch { cutoff, contour: 1.0, ..plain() }, 60, want);
    assert!(cents(got, want).abs() < 25.0, "{got} for {want}");
}

#[test]
fn emphasis_oscillates_from_about_8_and_not_at_the_bottom() {
    let ring = |emphasis: f32, hz: f32| {
        let p = Patch { level: [0.0; 3], emphasis, cutoff: (hz / 40.0).log2() / CUTOFF.1.0, ..plain() };
        let mut v = Voice::new(SR);
        v.note_on(60, 1.0, &p);
        render(&mut v, &Patch { noise: 1.0, ..p }, 0.1);
        rms(&render(&mut v, &p, 4.0)[168000..])
    };
    let start = (70..100).find(|d| ring(*d as f32 / 100.0, 1000.0) > 1e-2).unwrap();
    println!("oscillates from {:.1} on the dial", start as f32 / 10.0);
    assert!((75..=90).contains(&start), "{start}");
    assert!(ring(1.0, 200.0) > 1e-2 && ring(1.0, 45.0) < 1e-3, "{} {}", ring(1.0, 200.0), ring(1.0, 45.0));
}

/// Seconds until the envelope of a high square falls below or rises above a share of its top.
fn crossing(x: &[f32], share: f32, rising: bool) -> f32 {
    let top = x.iter().fold(0.0f32, |a, v| a.max(v.abs()));
    let pk: Vec<f32> = x.chunks(48).map(|c| c.iter().fold(0.0, |a: f32, v| a.max(v.abs())) / top).collect();
    pk.iter().position(|v| if rising { *v >= share } else { *v < share }).unwrap() as f32 * 0.001
}

#[test]
fn contours_keep_their_times_and_the_decay_switch_sets_the_release() {
    let base = Patch { shape: [Shape::Square; 3], ..plain() };
    // 0 to full in the attack time: half way at 0.332 of it, on the way to 1.3
    let half = (1.3f32 / 0.8).ln() / (1.3f32 / 0.3).ln();
    let x = play(&Patch { amp_env: env(0.4, 1.0, 1.0, SHORT_S), ..base }, 84, 0.6);
    let got = crossing(&x, 0.5, true);
    assert!((got - 0.4 * half).abs() < 0.01, "attack: half way after {got}");
    // a decay is within 1 % at its time, so a tenth is left half way
    let x = play(&Patch { amp_env: env(0.001, 1.0, 0.0, SHORT_S), ..base }, 84, 1.2);
    let got = crossing(&x[96..], 0.1, false);
    assert!((got - 0.5).abs() < 0.02, "decay: a tenth left after {got}");
    for (release, want) in [(1.0, 0.5), (SHORT_S, 0.006)] {
        let p = Patch { amp_env: env(0.001, 1.0, 1.0, release), ..base };
        let mut v = Voice::new(SR);
        v.note_on(84, 1.0, &p);
        render(&mut v, &p, 0.2);
        v.note_off(84, &p);
        let got = crossing(&render(&mut v, &p, 1.2), 0.1, false);
        assert!((got - want).abs() < 0.02, "release {release}: a tenth left after {got}");
    }
}

#[test]
fn the_lowest_key_sounds_and_only_a_first_key_starts_the_contours() {
    let p = Patch { amp_env: env(0.001, 0.05, 0.0, SHORT_S), ..plain() };
    let mut v = Voice::new(SR);
    v.note_on(60, 1.0, &p);
    render(&mut v, &p, 0.3);
    v.note_on(64, 1.0, &p);
    assert_eq!(v.sounding(), 1 << 60, "a higher key changes nothing");
    v.note_on(55, 1.0, &p);
    assert_eq!(v.sounding(), 1 << 55);
    assert!(rms(&render(&mut v, &p, 0.1)) < 1e-3, "no new contour while a key is held");
    v.note_off(55, &p);
    assert_eq!(v.sounding(), 1 << 60);
    v.all_off();
    render(&mut v, &p, 0.1);
    assert!(v.silent());
    v.note_on(55, 1.0, &p);
    assert!(rms(&render(&mut v, &p, 0.05)) > 1e-2);
}

#[test]
fn glide_takes_its_time_whatever_the_interval_and_the_first_note_does_not() {
    for to in [48u8, 72] {
        let p = Patch { glide: Secs(0.5), ..plain() };
        let mut v = Voice::new(SR);
        v.note_on(36, 1.0, &p);
        render(&mut v, &p, 0.01);
        assert_eq!(v.pitch.now, Pitch(36.0));
        v.all_off();
        v.note_on(to, 1.0, &p);
        render(&mut v, &p, 0.25);
        let left = (to as f32 - v.pitch.now.0) / (to as f32 - 36.0);
        assert!((left - (-2.0f32).exp()).abs() < 0.02, "{left}");
    }
}

#[test]
fn modulation_reaches_pitch_and_filter_as_far_as_specified() {
    // oscillator 3 as a very slow square: up by 1 1/4 octaves half the time, down the other half
    let p = Patch {
        shape: [Shape::Saw, Shape::Saw, Shape::Square], octave: [Octaves(0.0), Octaves(0.0), LO], freq: [Semis(0.0), Semis(-5.0)], three_follows: false,
        mod_osc: true, ..plain()
    };
    let mut v = Voice::new(SR);
    v.wheel(1.0);
    v.note_on(57, 1.0, &p);
    let x = render(&mut v, &p, 3.0);
    let up = 220.0 * 2f64.powf(1.25);
    let best = (4800..x.len() - 9600).step_by(4800).map(|i| level(&x[i..i + 9600], up)).fold(0.0, f64::max);
    let down = 220.0 * 2f64.powf(-1.25);
    let low = (4800..x.len() - 9600).step_by(4800).map(|i| level(&x[i..i + 9600], down)).fold(0.0, f64::max);
    let still = level(&play(&p, 57, 0.5)[4800..14400], up);
    println!("modulated up {best:.3}, down {low:.3}, wheel down {still:.5}");
    assert!(best > 0.05 && low > 0.05 && still < 1e-3);
    // a triangle modulates without a step, whatever its trace of saw
    let o = |saw| VcoOut { tri: 0.0, saw, ..Default::default() };
    assert_eq!(Shape::Triangle.modulation(&o(1.0)), Shape::Triangle.modulation(&o(-1.0)));
    // noise through the filter modulation makes a steady tone rough
    let q = Patch { mod_mix: 1.0, mod_filter: true, cutoff: 0.4, ..plain() };
    let side = |wheel: f32| {
        let mut v = Voice::new(SR);
        v.wheel(wheel);
        v.note_on(69, 1.0, &q);
        level(&render(&mut v, &q, 1.2)[9600..], 500.0)
    };
    assert!(side(1.0) > 10.0 * side(0.0), "{} {}", side(1.0), side(0.0));
}

#[test]
fn the_reference_tone_is_440() {
    let p = Patch { a440: true, ..plain() };
    let mut v = Voice::new(SR);
    let x = render(&mut v, &p, 1.2);
    assert!(cents(peak_hz(&x[9600..], 440.0, 20), 440.0).abs() <= 1.0 && level(&x[9600..], 440.0) > 0.05);
    assert!(!v.silent());
}

#[test]
fn drift_stays_small() {
    let p = Patch { drift: 1.0, ..plain() };
    let mut v = Voice::new(SR);
    v.note_on(69, 1.0, &p);
    let far = (0..2000).map(|_| {
        v.render(&p, &mut [0.0; 32], &mut [0.0; 32]);
        v.wander.0.iter().fold(0.0f32, |a, w| a.max(w.abs()))
    }).fold(0.0, f32::max);
    assert!((0.1..10.0).contains(&far), "{far}");
}

#[test]
fn extremes_stay_finite() {
    const SHAPES: [Shape; 7] = [Shape::Triangle, Shape::Shark, Shape::Fall, Shape::Saw, Shape::Square, Shape::Wide, Shape::Narrow];
    for seed in 0..24u32 {
        let mut n = Noise::new(seed * 91 + 7);
        let mut r = || 0.5 + 0.5 * n.next();
        let mut p = plain();
        for i in 0..3 {
            p.octave[i] = Octaves([LO.0, -2.0, -1.0, 0.0, 1.0, 2.0][(r() * 5.99) as usize]);
            p.shape[i] = SHAPES[(r() * 6.99) as usize];
        }
        (p.freq, p.level, p.noise) = ([Semis(r() * 14.0 - 7.0), Semis(r() * 14.0 - 7.0)], [1.0; 3], 1.0);
        (p.cutoff, p.emphasis, p.contour, p.track) = (r(), r().sqrt(), r(), 1.0);
        (p.mod_mix, p.mod_osc, p.mod_filter) = (r(), r() > 0.3, r() > 0.3);
        (p.three_follows, p.pink, p.volume, p.drift) = (r() > 0.5, r() > 0.5, 1.0, 1.0);
        let mut v = Voice::new(44100.0);
        v.wheel(1.0);
        v.bend(-1.0);
        for key in [127, 60, 0] {
            v.note_on(key, 1.0, &p);
            let x = render(&mut v, &p, 0.4);
            let pk = x.iter().fold(0.0f32, |a, v| a.max(v.abs()));
            assert!(x.iter().all(|v| v.is_finite()) && pk < 4.0, "{seed}: {pk}");
        }
    }
}

#[test]
fn a_key_after_a_note_only_the_pedal_holds_starts_the_contours() {
    let p = Patch { amp_env: env(0.001, 0.05, 0.0, 0.05), ..plain() };
    let mut v = Voice::new(SR);
    v.note_on(48, 1.0, &p);
    v.pedal(true, &p);
    v.note_off(48, &p);
    render(&mut v, &p, 0.5);
    for note in [48, 60] {
        v.note_on(note, 1.0, &p);
        assert!(rms(&render(&mut v, &p, 0.05)) > 0.02, "{note}");
        v.note_off(note, &p);
        render(&mut v, &p, 0.5);
    }
}

#[test]
fn waveforms_have_the_harmonics_measured_on_an_original() {
    // second, third and fourth harmonics below the first in dB, as recorded: a sub bass at 33 Hz, a lead at 129 Hz, a bass
    // at 65 Hz and a lead at 132 Hz. The recordings went through a filter, which ours do not, hence the tolerance.
    for (shape, want) in [
        (Shape::Triangle, [-38.6, -19.4, -45.8]),
        (Shape::Shark, [-21.8, -19.4, -28.4]),
        (Shape::Square, [-25.0, -9.6, -25.2]),
        (Shape::Narrow, [-2.1, -5.1, -9.2]),
    ] {
        let x = play(&Patch { shape: [shape; 3], level: [0.2, 0.0, 0.0], ..plain() }, 48, 1.5);
        let x = &x[24000..];
        let h = |n: f64| 20.0 * level(x, n * Pitch(48.0).hz().0 as f64).log10();
        let got = [2.0, 3.0, 4.0].map(|n| h(n) - h(1.0));
        println!("{shape:?}: {got:.1?}");
        assert!(got.iter().zip(want).all(|(g, w)| (g - w).abs() < 2.2), "{shape:?} {got:.1?}");
    }
}

/// What it played before some of its formulas moved to `synth-dsp`: every 1111th sample of each of these patches.
#[test]
fn it_sounds_as_it_did() {
    const WAS: &[[f32; 12]] = &[
        [0.02832, 0.04065, -0.05637, 0.08494, -0.04493, -0.03766, 0.06791, -0.07929, 0.01655, 0.04700, -0.05857, 0.09111],
        [0.02241, 0.04204, -0.04567, 0.06545, -0.04192, -0.04221, 0.05360, -0.06452, 0.04648, 0.01970, -0.03822, 0.06269],
        [0.05799, -0.08302, 0.01800, 0.01436, -0.12358, -0.01607, -0.03040, 0.07312, 0.07606, -0.07408, 0.02332, 0.02308],
        [-0.05492, 0.06888, -0.00578, -0.01781, 0.11501, -0.12418, 0.02208, -0.08896, -0.05741, 0.06398, -0.01349, -0.02247],
        [0.17176, -0.03640, -0.10217, 0.05430, -0.03994, -0.16958, 0.05883, 0.19238, -0.20400, 0.08506, 0.05830, -0.02924],
        [0.00321, -0.12657, 0.10040, 0.01150, -0.12415, 0.09999, 0.01377, -0.12457, 0.10207, -0.08623, 0.06148, -0.02948],
        [-0.06447, -0.05954, -0.08473, -0.05865, 0.19625, 0.07132, -0.05732, 0.16957, -0.05217, -0.05814, -0.05164, -0.05628],
    ];
    let now: Vec<[f32; 12]> = [Shape::Triangle, Shape::Shark, Shape::Fall, Shape::Saw, Shape::Square, Shape::Wide, Shape::Narrow].map(|shape| {
        let p = Patch { shape: [shape, Shape::Saw, shape], level: [0.5, 0.0, 0.3], mod_osc: true, mod_filter: true, cutoff: 0.6, emphasis: 0.4, contour: 0.3, ..plain() };
        let mut v = Voice::new(SR);
        v.wheel(0.5);
        v.note_on(50, 1.0, &p);
        let x = render(&mut v, &p, 0.3);
        std::array::from_fn(|k| x[1111 * (k + 1)])
    }).to_vec();
    for (i, now) in now.iter().enumerate() {
        for (a, b) in now.iter().zip(&WAS[i]) { assert!((a - b).abs() < 1e-4, "patch {i}: {now:?}") }
    }
}

/// With every source off, on a synth that has made no sound yet. What starts it is too faint to hear by itself.
#[test]
fn the_filter_starts_to_ring_from_silence() {
    let last = |cutoff: f32, resonance: f32| {
        let p = Patch { level: [0.0; 3], cutoff, emphasis: resonance, ..plain() };
        let x = play(&p, 60, 2.5);
        let end = &x[72000..];
        let rms = (end.iter().map(|v| v * v).sum::<f32>() / end.len() as f32).sqrt();
        (rms, x.iter().position(|v| v.abs() > 0.7 * rms).unwrap() as f32 / 48.0)
    };
    for cutoff in [0.3, 0.5, 0.7] {
        let ((rings, ms), (hiss, _)) = (last(cutoff, 1.0), last(cutoff, 0.0));
        println!("{cutoff}: {:.1} dB, half of it after {ms:.0} ms, without resonance {:.1}", 20.0 * rings.log10(), 20.0 * hiss.log10());
        assert!(rings > 0.05 && hiss < 1e-4 && ms < 1000.0, "{cutoff}: {rings} {hiss} {ms}");
    }
}
