use super::*;
use std::f64::consts::TAU;
use synth_dsp::external::{Follow, VOLTS_PER_HZ};

const SR: f32 = 48000.0;

const OPEN: FilterKnobs = FilterKnobs { cutoff: 1.0, peak: 0.0, modulation: [0.0; 2] };
const SHUT: FilterKnobs = FilterKnobs { cutoff: 0.0, ..OPEN };
/// Oscillator 1's saw with both filters out of the way.
fn plain() -> Patch {
    Patch {
        wave1: Wave1::Saw, width: 0.0, octave: [Octaves(0.0); 2], wave2: Wave2::Saw, pitch2: Semis(0.0), portamento: 0.0, tune: Semis(0.0), level: [0.7, 0.0],
        fm: [0.0; 2], high: SHUT, low: OPEN, lean: 0.5, mg: Hz(4.0), eg1: [0.0, 0.001, 0.001].map(Secs), hold: Secs(0.0),
        eg2: Adsr { attack_s: 0.001, decay_s: 0.1, sustain: 1.0, release_s: 0.01 }, volume: 1.0, late: false, button: false,
        external: Knobs { level: 0.6, low_cut: 0.0, high_cut: 0.5, trim: 1.0, threshold: 0.75, follow: Follow::Count },
    }
}
fn render(v: &mut Voice, p: &Patch, secs: f32) -> Vec<f32> {
    let mut out = vec![0.0; (SR * secs) as usize];
    out.chunks_mut(32).for_each(|c| v.render(p, c, &mut [0.0; 32][..c.len()]));
    out
}
fn with(cables: &[(J, J)]) -> Voice {
    let mut v = Voice::new(SR);
    v.cables(&cables.iter().fold(Plugged::default(), |c, (o, i)| c.with(*o as usize, *i as usize)));
    v
}
/// A key held for this long with these cables in.
fn play(p: &Patch, cables: &[(J, J)], note: u8, secs: f32) -> Vec<f32> {
    let mut v = with(cables);
    v.note_on(note, 1.0, p);
    render(&mut v, p, secs)
}
/// Volts at an output, one value for every sample of the host, while a key is held for `held` seconds of `secs`.
fn volts(p: &Patch, cables: &[(J, J)], jack: J, held: f32, secs: f32) -> Vec<f32> {
    let mut v = with(cables);
    v.note_on(72, 1.0, p);
    (0..(SR * secs) as usize).map(|i| {
        if i == (SR * held) as usize { v.note_off(72, p) }
        v.render(p, &mut [0.0], &mut [0.0]);
        v.volts[jack as usize]
    }).collect()
}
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
/// How often it goes up through its mean in a second.
fn ups(x: &[f32]) -> f32 {
    let mean = x.iter().sum::<f32>() / x.len() as f32;
    x.windows(2).filter(|w| w[0] <= mean && w[1] > mean).count() as f32 * SR / x.len() as f32
}
fn rms(x: &[f32]) -> f32 {
    let mean = x.iter().sum::<f32>() / x.len() as f32;
    (x.iter().map(|v| (v - mean) * (v - mean)).sum::<f32>() / x.len() as f32).sqrt()
}
fn ends(x: &[f32]) -> (f32, f32) {
    x.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(*v), b.max(*v)))
}
/// Loudness of the difference between neighbours against the whole: more for a brighter sound.
fn bright(x: &[f32]) -> f32 {
    rms(&x.windows(2).map(|w| w[1] - w[0]).collect::<Vec<_>>()) / rms(x)
}
#[track_caller]
fn near(got: f32, want: f32, slack: f32) {
    assert!((got - want).abs() <= slack, "{got} for {want}");
}

fn outputs() -> impl Iterator<Item = usize> + Clone {
    (0..JACKS.len()).filter(|i| JACKS[*i].out)
}
fn inputs() -> impl Iterator<Item = usize> + Clone {
    (0..JACKS.len()).filter(|i| !JACKS[*i].out)
}

#[test]
fn both_oscillators_play_in_tune() {
    for i in 0..2 {
        for octave in [-2, -1, 0, 1, 2] {
            let mut p = plain();
            p.level = [0.0; 2];
            p.level[i] = 0.7;
            p.octave[i] = Octaves(octave as f32);
            let want = 440.0 * 2f64.powi(octave);
            let x = &play(&p, &[], 69, 1.2)[9600..];
            let at = |c: i32| level(x, want * 2f64.powf(c as f64 / 1200.0));
            let c = (-30..=30).max_by(|a, b| at(*a).total_cmp(&at(*b))).unwrap();
            assert!(c.abs() <= 1, "oscillator {} at {want} Hz: {c} cents", i + 1);
        }
    }
    let up = Patch { level: [0.0, 0.7], pitch2: Semis(7.0), tune: Semis(-1.0), ..plain() };
    near(ups(&play(&up, &[], 69, 1.0)[4800..]), 440.0 * (0.5f32).exp2(), 1.5);
}

#[test]
fn waves_are_what_the_switches_say() {
    // so soft that neither diodes nor transistors bend it, and through the early amplifier, which leaves the treble alone
    let one = |wave1, width| play(&Patch { wave1, width, level: [0.2, 0.0], ..plain() }, &[], 57, 0.6)[9600..].to_vec();
    let harmonic = |x: &[f32], n: f64| level(x, 220.0 * n) / level(x, 220.0);
    let saw = one(Wave1::Saw, 0.0);
    assert!((harmonic(&saw, 2.0) - 0.5).abs() < 0.05);
    let tri = one(Wave1::Triangle, 0.0);
    // as measured: harmonics 2 to 5 of five recordings of two units, in dB (F-271)
    for (n, low, high) in [(2.0, -27.5, -20.5), (3.0, -23.0, -21.0), (4.0, -33.5, -29.5), (5.0, -35.0, -32.0)] {
        let db = 20.0 * harmonic(&tri, n).log10();
        assert!((low..high).contains(&db), "harmonic {n}: {db} dB");
    }
    near((level(&tri, 220.0) / level(&saw, 220.0)) as f32, 1.29, 0.04);
    let square = one(Wave1::Pulse, 0.0);
    assert!(harmonic(&square, 2.0) < 0.02 && (harmonic(&square, 3.0) - 1.0 / 3.0).abs() < 0.04);
    assert!(harmonic(&one(Wave1::Pulse, 0.6), 2.0) > 0.5);
    let gone = rms(&one(Wave1::Pulse, 1.0)) / rms(&square);
    assert!(gone < 0.02, "the narrowest pulse leaves {gone}");   // the hiss
    assert!(bright(&one(Wave1::Noise, 0.0)) > 2.0 * bright(&saw));
}

#[test]
fn the_ring_modulator_takes_both_pulses_and_not_the_first_wave_switch() {
    // 200 and 260 Hz: their pulses' product has 60 and 460, and neither of them
    let p = Patch { level: [0.0, 0.7], wave2: Wave2::Ring, pitch2: Semis(12.0 * 1.3f32.log2()), ..plain() };
    let hz = 220.0;
    let x = &play(&p, &[], 57, 1.2)[9600..];
    assert!(level(x, 0.3 * hz) > 20.0 * level(x, hz) && level(x, 2.3 * hz) > 20.0 * level(x, 1.3 * hz));
    assert_eq!(play(&p, &[], 57, 0.1), play(&Patch { wave1: Wave1::Triangle, ..p }, &[], 57, 0.1));
    assert!(rms(&play(&Patch { width: 0.7, ..p }, &[], 57, 0.4).iter().zip(&play(&p, &[], 57, 0.4)).map(|(a, b)| a - b).collect::<Vec<_>>()) > 0.02, "but the pulse width counts");
}

#[test]
fn cutoffs_are_the_circuits() {
    // the late filter's ends are also a recorded unit's: 27 Hz and 19.2 kHz
    for (late, ends) in [(false, [13.0, 30_450.0]), (true, [27.0, 19_200.0])] {
        for (knob, hz) in [(0.0, ends[0]), (0.5, 524.0), (1.0, ends[1])] { near(500.0 * cutoff_octaves(knob, late).exp2() / hz, 1.0, 0.03) }
        assert!((1..=100).all(|i| cutoff_octaves(i as f32 / 100.0, late) > cutoff_octaves((i - 1) as f32 / 100.0, late)));
    }
    // and the late low-pass whistles there: a recorded unit's goes from 27 Hz to 19.2 kHz
    for (knob, hz) in [(0.0, 27.0), (1.0, 19_200.0)] {
        let sr = 384_000.0;
        let mut f = SallenKey::late().with(FEEDBACK[1].0, FEEDBACK[1].1);
        let k = peak(1.0, true, false);
        let x: Vec<f32> = (0..1_152_000).map(|i| f.low(if i == 0 { 0.1 } else { 0.0 }, 500.0 * cutoff_octaves(knob, true).exp2(), k, sr)).collect();
        near(x[384_000..].windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count() as f32 / 2.0 / hz, 1.0, 0.03);
    }
    // calibrated as it oscillates, with the cutoff in the middle and the peak at 10; both filters, both circuits
    for late in [false, true] {
        let ringing = FilterKnobs { cutoff: 0.5, peak: 1.0, ..OPEN };
        for p in [Patch { low: ringing, ..plain() }, Patch { high: ringing, ..plain() }] {
            let p = Patch { level: [0.0; 2], late, ..p };
            let x = &play(&p, &[], 60, 3.0)[96000..];
            near(ups(x), if late { 524.0 } else { 500.0 }, 15.0);   // the early one whistles a little under its cutoff
            assert!((0.1..1.0).contains(&rms(x)), "{}", rms(x));
        }
    }
}

#[test]
fn changing_the_circuit_while_it_plays_does_not_click() {
    let step = |x: &[f32]| x.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
    // dark low notes, whose own steps are small and most of which the later amplifier holds; at several places in their wave
    for (note, cutoff) in [(24, 0.3), (36, 0.5)] { for late in [true, false] { for i in 0..12 {
        let p = Patch { wave1: Wave1::Triangle, late: !late, low: FilterKnobs { cutoff, ..OPEN }, ..plain() };
        let mut v = with(&[]);
        v.note_on(note, 1.0, &p);
        let before = step(&render(&mut v, &p, 0.5 + 0.0023 * i as f32)[14_400..]);
        let after = render(&mut v, &Patch { late, ..p }, 0.5);
        // one type is brighter than the other, so against the steeper of the two
        let (after, before) = (step(&after), before.max(step(&after[14_400..])));
        assert!(after < 3.0 * before, "{note} {late} {i}: {after} after {before}");
    } } }
}

#[test]
fn the_highest_key_plays_and_legato_does_not_start_the_envelopes_again() {
    let p = Patch { eg2: Adsr { sustain: 0.0, decay_s: 0.2, ..plain().eg2 }, ..plain() };
    let mut v = with(&[]);
    v.note_on(60, 1.0, &p);
    render(&mut v, &p, 0.4);
    v.note_on(64, 1.0, &p);
    assert_eq!(v.sounding(), 1 << 64);
    assert!(rms(&render(&mut v, &p, 0.1)) < 1e-3, "tied");
    v.note_on(62, 1.0, &p);
    assert_eq!(v.sounding(), 1 << 64, "a lower key waits");
    for n in [60, 62, 64] { v.note_off(n, &p) }
    // let go of and pressed again within the same sample
    v.note_on(64, 1.0, &p);
    assert!(rms(&render(&mut v, &p, 0.1)) > 0.05, "a new trigger");
}

#[test]
fn portamento_glides_in_volts_as_measured_and_falls_evenly_at_first() {
    let p = Patch { portamento: 1.0, ..plain() };
    let glide = |from: u8, to: u8, secs: f32| {
        let mut v = with(&[]);
        v.note_on(from, 1.0, &p);
        render(&mut v, &p, 0.01);
        near(v.key as f32, key_volts(from), 1e-3);
        v.note_off(from, &p);
        v.note_on(to, 1.0, &p);
        render(&mut v, &p, secs);
        v.key as f32
    };
    // up, from 1 V to 8, it is 1/e short of the key after its time constant
    near(glide(48, 84, GLIDE_S), 8.0 - 7.0 / std::f32::consts::E, 0.02);
    // down, it loses as much in the second time constant as in the first, and later settles on the key
    near(glide(84, 48, GLIDE_S), 8.0 - FALL, 0.02);
    near(glide(84, 48, 2.0 * GLIDE_S), 8.0 - 2.0 * FALL, 0.02);
    assert_eq!(glide(84, 48, 18.0 * GLIDE_S), 1.0);
    // from two octaves above the original's keys it takes little longer
    near(glide(108, 84, 8.0 * GLIDE_S), 8.0, 0.1);
    let p = Patch { portamento: 0.0, ..p };
    let mut v = with(&[]);
    v.note_on(108, 1.0, &p);
    render(&mut v, &p, 0.01);
    v.note_off(108, &p);
    v.note_on(48, 1.0, &p);
    render(&mut v, &p, 1.5 / SR);
    assert_eq!(v.key, 1.0, "at once without portamento");
}

// --- every output

#[test]
fn the_keyboard_gives_volts_that_double_with_each_octave_and_a_trigger_to_ground() {
    let p = plain();
    for (note, want) in [(84, 8.0), (72, 4.0), (48, 1.0)] {
        let mut v = with(&[]);
        v.note_on(note, 1.0, &p);
        render(&mut v, &p, 0.01);
        near(v.volts[J::kbd_cv as usize], want, 1e-3);
    }
    let t = volts(&p, &[], J::kbd_trig, 0.1, 0.2);
    assert_eq!((t[2400], t[7200]), (0.0, 5.0));
    let cv = volts(&p, &[], J::kbd_cv, 0.1, 0.2);
    near(cv[9000], 4.0, 1e-3); // the pitch stays when the key is let go
}

#[test]
fn the_modulation_generator_gives_a_leaning_triangle_and_its_rectangle() {
    for (lean, high) in [(0.0, 0.99), (0.5, 0.5), (1.0, 0.01)] {
        let p = Patch { lean, ..plain() };
        let (lo, hi) = ends(&volts(&p, &[], J::mg_tri, 9.0, 1.0));
        near(lo, -2.5, 0.05);
        near(hi, 2.5, 0.05);
        let rect = volts(&p, &[], J::mg_rect, 9.0, 1.0);
        assert!(rect.iter().all(|v| *v == 0.0 || *v == 5.0));
        near(rect.iter().sum::<f32>() / 5.0 / SR, high, 0.01);
    }
}

#[test]
fn envelope_1_waits_rises_and_falls_and_its_other_jack_is_the_reverse() {
    let p = Patch { eg1: [0.1, 0.1, 0.1].map(Secs), ..plain() };
    let at = |x: &[f32], s: f32| x[(s * SR) as usize];
    let (up, down) = (volts(&p, &[], J::eg1, 0.4, 0.6), volts(&p, &[], J::eg1_rev, 0.4, 0.6));
    for (s, want) in [(0.09, 0.0), (0.21, 4.95), (0.39, 5.0), (0.51, 0.05)] {
        near(at(&up, s), want, 0.07);
        near(at(&down, s), 5.0 - want, 0.07);
    }
}

#[test]
fn envelope_2_reversed_rests_at_its_sustain_and_dips_as_it_attacks() {
    let p = Patch { eg2: Adsr { attack_s: 0.05, decay_s: 0.1, sustain: 0.6, release_s: 0.05 }, ..plain() };
    let x = volts(&p, &[], J::eg2_rev, 0.4, 0.8);
    near(ends(&x).0, 5.0 * (0.6 - 1.0), 0.02);
    near(x[(0.39 * SR) as usize], 0.0, 0.01);
    near(x[(0.79 * SR) as usize], 3.0, 0.01);
}

#[test]
fn noise_the_wheel_the_switch_and_the_output_have_their_volts() {
    let p = plain();
    for j in [J::white, J::pink] {
        let x = volts(&p, &[], j, 9.0, 1.0);
        let (lo, hi) = ends(&x);
        assert!((-5.0..-1.8).contains(&lo) && (1.8..5.0).contains(&hi), "{j:?}: {lo} to {hi}");
    }
    assert!(bright(&volts(&p, &[], J::pink, 9.0, 0.5)) < 0.6 * bright(&volts(&p, &[], J::white, 9.0, 0.5)));
    let mut v = with(&[]);
    for (bend, want) in [(-1.0, -5.0), (0.0, 0.0), (1.0, 5.0)] {
        v.bend(bend);
        render(&mut v, &p, 0.001);
        assert_eq!(v.volts[J::wheel as usize], want);
    }
    assert_eq!(v.volts[J::button as usize], 5.0);
    render(&mut v, &Patch { button: true, ..p }, 0.001);
    assert_eq!(v.volts[J::button as usize], 0.0);
    // one oscillator at full level: about 2 V from end to end, as specified, and nothing at volume 0
    let (lo, hi) = ends(&volts(&Patch { level: [1.0, 0.0], ..p }, &[], J::signal, 9.0, 0.5)[4800..]);
    assert!((1.8..3.0).contains(&(hi - lo)), "{lo} to {hi}");
    assert_eq!(ends(&volts(&Patch { volume: 0.0, ..p }, &[], J::signal, 9.0, 0.1)), (0.0, 0.0));
}

// --- every input

#[test]
fn total_moves_the_pitch_and_both_filters_in_place_of_the_generator() {
    // the wheel is a steady voltage
    let run = |p: &Patch, volts: f32| {
        let mut v = with(&[(J::wheel, J::total)]);
        v.bend(volts / 5.0);
        v.note_on(69, 1.0, p);
        render(&mut v, p, 1.0)[9600..].to_vec()
    };
    let p = Patch { fm: [1.0, 0.0], ..plain() };
    near(ups(&run(&p, 0.0)), 440.0, 2.0);
    near(ups(&run(&p, 1.0)), 880.0, 3.0);
    let ringing = FilterKnobs { cutoff: 0.5, peak: 1.0, modulation: [1.0, 0.0] };
    for p in [Patch { low: ringing, ..plain() }, Patch { high: ringing, ..plain() }] {
        let p = Patch { level: [0.0; 2], ..p };
        near(ups(&run(&p, 0.5)) / ups(&run(&p, 0.0)), 2.0, 0.05);
    }
    // the generator, when nothing is plugged in
    let p = Patch { fm: [1.0, 0.0], mg: Hz(0.5), ..plain() };
    let x = play(&p, &[], 57, 2.0);
    assert!(ups(&x[..9600]) < 0.5 * ups(&x[43200..52800]));
}

#[test]
fn freq_moves_both_oscillators_in_place_of_envelope_1() {
    let p = Patch { fm: [0.0, 1.0], ..plain() };
    for level in [[0.7, 0.0], [0.0, 0.7]] {
        let p = Patch { level, ..p };
        let mut v = with(&[(J::wheel, J::freq)]);
        v.bend(-0.2);
        v.note_on(69, 1.0, &p);
        near(ups(&render(&mut v, &p, 1.0)[4800..]), 220.0, 2.0);
    }
    // without a plug the pitch starts five octaves down and arrives with the envelope
    let x = play(&Patch { eg1: [0.2, 0.1, 0.1].map(Secs), ..p }, &[], 69, 1.0);
    assert!(ups(&x[..9600]) < 30.0);
    near(ups(&x[24000..]), 440.0, 4.0);
}

#[test]
fn each_filters_own_jack_moves_that_filter_alone() {
    let ringing = FilterKnobs { cutoff: 0.5, peak: 1.0, modulation: [0.0, 1.0] };
    for (jack, other, p) in [(J::lp_freq, J::hp_freq, Patch { low: ringing, ..plain() }), (J::hp_freq, J::lp_freq, Patch { high: ringing, ..plain() })] {
        let p = Patch { level: [0.0; 2], ..p };
        let run = |to: J, volts: f32| {
            let mut v = with(&[(J::wheel, to)]);
            v.bend(volts / 5.0);
            v.note_on(69, 1.0, &p);
            ups(&render(&mut v, &p, 2.0)[48000..])
        };
        near(run(jack, 0.5) / run(jack, 0.0), 2.0, 0.05);
        near(run(other, 0.5), 500.0, 15.0);
    }
}

#[test]
fn the_filters_envelope_rests_where_the_knob_is_while_a_key_is_held() {
    let low = FilterKnobs { cutoff: 0.5, peak: 1.0, modulation: [0.0, 0.7] };
    let p = Patch { level: [0.0; 2], low, eg2: Adsr { attack_s: 0.001, decay_s: 0.2, sustain: 0.5, release_s: 1.0 }, ..plain() };
    let x = play(&p, &[], 60, 2.0);
    near(ups(&x[48000..]), 500.0, 15.0);
    assert!(ups(&x[480..1920]) > 1100.0, "above it as it attacks");
}

#[test]
fn initial_gain_opens_the_amplifier_beside_the_envelope() {
    let p = plain();
    let mut v = with(&[(J::wheel, J::gain)]);
    v.note_on(60, 1.0, &p);
    render(&mut v, &p, 0.1);
    v.note_off(60, &p);
    render(&mut v, &p, 0.2);
    assert!(rms(&render(&mut v, &p, 0.1)) < 1e-4 && !v.silent(), "the host must go on asking: the wheel may move");
    v.bend(1.0);
    render(&mut v, &p, 0.1);
    let open = rms(&render(&mut v, &p, 0.2));
    v.bend(0.5);
    render(&mut v, &p, 0.1);
    near(rms(&render(&mut v, &p, 0.2)) / open, 0.43, 0.03);
    v.bend(-1.0);
    render(&mut v, &p, 0.1);
    assert!(rms(&render(&mut v, &p, 0.1)) < 1e-4, "below 0 V is shut");
}

#[test]
fn external_signal_in_goes_through_the_filters() {
    let p = Patch { level: [0.0; 2], ..plain() };
    let quiet = rms(&play(&p, &[], 60, 0.5));
    let white = play(&p, &[(J::white, J::ext)], 60, 0.5);
    assert!(rms(&white) > 100.0 * quiet);
    let dark = Patch { low: FilterKnobs { cutoff: 0.4, ..OPEN }, ..p };
    assert!(bright(&play(&dark, &[(J::white, J::ext)], 60, 0.5)) < 0.3 * bright(&white));
}

#[test]
fn a_cv_jack_takes_the_oscillators_from_the_keyboard() {
    let both = |level, cables: &[(J, J)], volts: f32| {
        let p = Patch { level, ..plain() };
        let mut v = with(cables);
        v.bend(volts / 5.0);
        v.note_on(69, 1.0, &p);
        ups(&render(&mut v, &p, 1.0)[4800..])
    };
    let (one, two) = ([0.7, 0.0], [0.0, 0.7]);
    let of = |volts: f32| TOP_HZ * volts / 8.0;
    for level in [one, two] { near(both(level, &[(J::wheel, J::vco_cv)], 2.0), of(2.0), 2.0) }
    near(both(one, &[(J::wheel, J::vco2_cv)], 2.0), 440.0, 2.0);
    near(both(two, &[(J::wheel, J::vco2_cv)], 2.0), of(2.0), 2.0);
    // below 0 V they stand still
    let mut v = with(&[(J::wheel, J::vco_cv)]);
    v.bend(-0.4);
    v.note_on(69, 1.0, &plain());
    render(&mut v, &plain(), 0.5);
    assert!(rms(&render(&mut v, &plain(), 0.5)) < 1e-3);
    near(both(one, &[(J::kbd_cv, J::vco_cv)], 0.0), 440.0, 2.0);
}

#[test]
fn trigger_in_starts_both_envelopes_and_the_other_only_the_first() {
    let starts = |x: &[f32]| x.windows(2).filter(|w| w[0] < 2.5 && w[1] >= 2.5).count();
    let p = Patch { mg: Hz(5.0), eg2: Adsr { decay_s: 0.05, sustain: 0.0, ..plain().eg2 }, ..plain() };
    let sums = |cables: &[(J, J)]| {
        let one = volts(&p, cables, J::eg1, 9.0, 1.05);
        let two: Vec<f32> = volts(&p, cables, J::eg2_rev, 9.0, 1.05).iter().map(|v| -v).collect();
        (starts(&one), starts(&two))
    };
    assert_eq!(sums(&[]), (1, 1), "the keyboard's trigger");
    assert_eq!(sums(&[(J::mg_rect, J::trig)]), (6, 6));
    assert_eq!(sums(&[(J::mg_rect, J::eg1_trig)]), (6, 1));
    assert_eq!(sums(&[(J::mg_rect, J::trig), (J::kbd_trig, J::eg1_trig)]), (1, 6));
}

#[test]
fn sample_and_hold_follows_while_the_clock_is_high_and_keeps_what_it_had() {
    let p = Patch { mg: Hz(10.0), lean: 1.0, ..plain() };
    let cables = [(J::white, J::sh_in), (J::mg_rect, J::clock)];
    let x = volts(&p, &cables, J::sh, 9.0, 1.0);
    let changes = x.windows(2).filter(|w| w[0] != w[1]).count() as f32 / x.len() as f32;
    assert!(changes < 0.02, "it holds almost all the time: {changes}");
    let steps: Vec<f32> = (0..9).map(|i| x[(4800.0 * (i as f32 + 0.5)) as usize]).collect();
    assert!(steps.windows(2).all(|w| w[0] != w[1]), "{steps:?}");
    // a slow clock lets it follow for half of the time; and with no clock it holds
    let x = volts(&Patch { lean: 0.5, ..p }, &cables, J::sh, 9.0, 1.0);
    near(x.windows(2).filter(|w| w[0] != w[1]).count() as f32 / x.len() as f32, 0.5, 0.02);
    assert!(volts(&p, &cables[..1], J::sh, 9.0, 0.1).iter().all(|v| *v == 0.0));
}

#[test]
fn the_modulation_amplifier_follows_envelope_1_or_its_control_jack() {
    let p = Patch { mg: Hz(10.0), eg1: [0.3, 0.1, 0.1].map(Secs), ..plain() };
    let x = volts(&p, &[(J::mg_tri, J::vca_in)], J::vca, 9.0, 1.0);
    assert!(rms(&x[..14000]) < 1e-3, "delayed vibrato: nothing at first");
    near(ends(&x[24000..]).1, 2.5, 0.05);
    let mut v = with(&[(J::mg_tri, J::vca_in), (J::wheel, J::control)]);
    let mut top = |bend: f32| {
        v.bend(bend);
        (0..9600).map(|_| { v.render(&p, &mut [0.0], &mut [0.0]); v.volts[J::vca as usize] }).fold(0.0, f32::max)
    };
    near(top(0.4), 1.0, 0.02);
    assert_eq!(top(-0.4), 0.0);
}

// --- all of it together

#[test]
fn every_jack_is_an_output_or_an_input_and_numbered_in_place() {
    let ids: Vec<&str> = JACKS.iter().map(|j| j.id).collect();
    assert_eq!(ids.join(" "), "mg_tri mg_rect eg1 eg1_rev eg2_rev kbd_cv kbd_trig sh vca pink white wheel button signal \
        total freq ext hp_freq lp_freq gain vco2_cv vco_cv clock eg1_trig trig sh_in vca_in control \
        esp_in esp_amp esp_filter esp_cv esp_env esp_trig", "new ones go at the end");
    assert!(outputs().eq((0..14).chain(29..34)));
}

#[test]
fn every_output_can_go_into_every_input() {
    let p = Patch { fm: [0.7; 2], level: [1.0; 2], ..plain() };
    let p = Patch { low: FilterKnobs { cutoff: 0.6, peak: 0.9, modulation: [0.7; 2] }, high: FilterKnobs { cutoff: 0.3, peak: 0.9, modulation: [0.7; 2] }, ..p };
    for (o, i) in outputs().flat_map(|o| inputs().map(move |i| (o, i))) {
        let mut v = Voice::new(SR);
        v.cables(&Plugged::default().with(o, i));
        v.bend(0.6);
        v.note_on(60, 1.0, &p);
        let x = render(&mut v, &p, 0.1);
        assert!(x.iter().all(|v| v.abs() < 3.0), "{} into {}", JACKS[o].id, JACKS[i].id);
    }
}

#[test]
fn loops_stay_bounded() {
    // the output back into the filters, the filters by their own sound, the oscillators too, and envelope 1 starting itself
    let loops = [(J::signal, J::ext), (J::signal, J::total), (J::signal, J::hp_freq), (J::vca, J::vca_in), (J::sh, J::sh_in), (J::eg1, J::eg1_trig), (J::signal, J::gain),
        (J::esp_amp, J::esp_in), (J::esp_trig, J::esp_in), (J::esp_cv, J::esp_in)];
    let mut dice = Noise::new(99);
    let mut any = move || dice.next().abs().min(0.999);
    for round in 0..60 {
        let mut plugged = Plugged::default();
        if round < loops.len() {
            plugged = plugged.with(loops[round].0 as usize, loops[round].1 as usize);
        } else {
            let from: Vec<usize> = outputs().collect();
            for i in inputs() { if any() < 0.8 { plugged = plugged.with(from[(any() * from.len() as f32) as usize], i) } }
        }
        let knobs = |a: &mut dyn FnMut() -> f32| FilterKnobs { cutoff: a(), peak: a().sqrt(), modulation: [a(), a()] };
        let p = Patch {
            wave1: [Wave1::Triangle, Wave1::Saw, Wave1::Pulse, Wave1::Noise][round % 4], wave2: [Wave2::Ring, Wave2::Narrow, Wave2::Saw][round % 3],
            width: any(), level: [any(), any()], fm: [any(), any()], high: knobs(&mut any), low: knobs(&mut any), lean: any(), mg: Hz(0.1 + 20.0 * any()),
            late: round % 2 == 1, button: round % 5 == 0,
            external: Knobs { level: any(), low_cut: any(), high_cut: any(), trim: any(), threshold: any(), follow: if round % 2 == 0 { Follow::Count } else { Follow::Hold } },
            ..plain()
        };
        let mut v = Voice::new(SR);
        v.cables(&plugged);
        v.bend(2.0 * any() - 1.0);
        v.note_on(40 + round as u8, 1.0, &p);
        let x = render(&mut v, &p, 1.0);
        assert!(x.iter().all(|v| v.abs() < 2.6), "round {round}: {:?}", ends(&x));
        v.all_off();
        render(&mut v, &p, 0.3);
        let after = rms(&render(&mut v, &p, 0.1));
        assert!(after < 1e-4 && v.silent(), "round {round}: {after} after all off");
    }
}

#[test]
fn a_drone_waits_for_the_first_key_and_ends_with_all_off() {
    let p = plain();
    for cables in [[(J::mg_rect, J::trig)], [(J::eg1_rev, J::gain)]] {
        let mut v = with(&cables);
        assert!(render(&mut v, &p, 0.5).iter().all(|x| x.abs() < 1e-6) && v.silent(), "a project that is only opened");
        v.note_on(60, 1.0, &p);
        render(&mut v, &p, 0.1);
        v.note_off(60, &p);
        render(&mut v, &p, 0.2);
        assert!(rms(&render(&mut v, &p, 0.5)) > 0.05 && !v.silent(), "it goes on without a key");
        v.all_off();
        render(&mut v, &p, 0.2);
        assert!(rms(&render(&mut v, &p, 0.1)) < 1e-4 && v.silent());
    }
}

#[test]
fn a_cable_that_comes_later_waits_for_a_key_too() {
    for (from, to) in [(J::mg_rect, J::trig), (J::button, J::gain)] {
        let p = plain();
        let mut v = with(&[]);
        v.note_on(60, 1.0, &p);
        render(&mut v, &p, 0.2);
        v.note_off(60, &p);
        render(&mut v, &p, 2.0);
        let c = Plugged::default().with(from as usize, to as usize);
        v.cables(&c);
        assert!(rms(&render(&mut v, &p, 1.0)) < 1e-4, "{to:?} drones");
        v.note_on(60, 1.0, &p);
        v.cables(&c);
        v.note_off(60, &p);
        render(&mut v, &p, 2.0);
        assert!(rms(&render(&mut v, &p, 1.0)) > 1e-3, "{to:?} is silent");
    }
}

#[test]
fn hold_goes_on_after_the_key() {
    let p = Patch { hold: Secs(0.3), ..plain() };
    let mut v = with(&[]);
    v.note_on(60, 1.0, &p);
    render(&mut v, &p, 0.05);
    v.note_off(60, &p);
    assert!(rms(&render(&mut v, &p, 0.25)) > 0.05);
    render(&mut v, &p, 0.1);
    assert!(rms(&render(&mut v, &p, 0.05)) < 1e-3);
}

#[test]
fn the_wheel_bends_until_a_cable_takes_it() {
    let p = plain();
    let run = |cables: &[(J, J)]| {
        let mut v = with(cables);
        v.bend(1.0);
        v.note_on(69, 1.0, &p);
        ups(&render(&mut v, &p, 1.0)[4800..])
    };
    near(run(&[]), 440.0 * (2.0f32 / 12.0).exp2(), 2.0);
    near(run(&[(J::wheel, J::lp_freq)]), 440.0, 2.0);
}

#[test]
fn sounds_the_same_whatever_the_block_size() {
    let p = Patch { level: [0.8; 2], fm: [0.4, 0.3], low: FilterKnobs { cutoff: 0.5, peak: 0.95, modulation: [0.5; 2] }, ..plain() };
    let cables = [(J::sh, J::total), (J::white, J::sh_in), (J::mg_rect, J::clock), (J::signal, J::ext)];
    let run = |size: usize| {
        let mut v = with(&cables);
        v.note_on(50, 1.0, &p);
        let mut out = vec![0.0; 9600];
        out.chunks_mut(size).for_each(|c| v.render(&p, c, &mut [0.0; 32][..c.len()]));
        out
    };
    assert_eq!(run(32), run(7));
    let track = tone(180.0, 0.3, 0.2, 0.05);
    let run = |size: usize| track.chunks(size).flat_map({
        let mut v = with(&[(J::esp_amp, J::ext), (J::esp_cv, J::vco2_cv)]);
        move |x| through(&mut v, &p, x)
    }).collect::<Vec<_>>();
    assert_eq!(run(32), run(7));
}

// --- the external signal processor

/// A sine as from a track, for this long, then silence.
fn tone(hz: f32, level: f32, secs: f32, then: f32) -> Vec<f32> {
    let n = (SR * secs) as usize;
    (0..n + (SR * then) as usize).map(|i| if i < n { level * (TAU * hz as f64 * i as f64 / SR as f64).sin() as f32 } else { 0.0 }).collect()
}
/// The insert with this track through it.
fn through(v: &mut Voice, p: &Patch, track: &[f32]) -> Vec<f32> {
    let mut out = vec![0.0; track.len()];
    for (x, o) in track.chunks(32).zip(out.chunks_mut(32)) {
        v.hear(x, &[0.0; 32][..x.len()]);
        v.render(p, o, &mut [0.0; 32][..x.len()]);
    }
    out
}

#[test]
fn a_track_plays_the_synth_in_unison_without_keys_or_cables() {
    let p = plain();
    for n in [40, 52, 64, 76] {
        let hz = 440.0 * ((n as f32 - 69.0) / 12.0).exp2();
        let mut v = with(&[]);
        let out = through(&mut v, &p, &tone(hz, 0.2, 1.0, 0.5));
        near(1200.0 * (ups(&out[24000..47000]) / hz).log2(), 0.0, 40.0);
        assert!(rms(&out[24000..47000]) > 0.05);
        assert!(rms(&out[60000..]) < 1e-4, "it ends with the track");
        assert_eq!(v.readings()[3], 0.0);
    }
    // a key on the panel takes over while it is down
    let mut v = with(&[]);
    v.note_on(81, 1.0, &p);
    near(ups(&through(&mut v, &p, &tone(220.0, 0.2, 1.0, 0.0))[9600..]), 880.0, 3.0);
}

#[test]
fn a_cable_from_the_amplifier_takes_the_track_through_the_filters() {
    let p = Patch { level: [0.0; 2], ..plain() };
    let track = tone(300.0, 0.2, 1.0, 0.0);
    let run = |cables: &[(J, J)], p: &Patch| rms(&through(&mut with(cables), p, &track)[24000..]);
    let open = run(&[(J::esp_amp, J::ext)], &p);
    let hiss = run(&[], &p) / open;
    assert!(open > 0.05 && hiss < 2e-3, "{open} {hiss}");
    assert!(run(&[(J::esp_filter, J::ext)], &p) > 0.05);
    let dark = Patch { low: FilterKnobs { cutoff: 0.1, ..OPEN }, ..p };
    assert!(run(&[(J::esp_amp, J::ext)], &dark) < 0.3 * open);
}

#[test]
fn a_silent_track_makes_no_sound_and_lets_the_host_rest() {
    // even with cables that would hold the amplifier open, and for a track that isn't a number
    for cables in [&[][..], &[(J::mg_rect, J::trig)], &[(J::button, J::gain), (J::esp_amp, J::ext)]] {
        for silence in [0.0, f32::NAN] {
            let mut v = with(cables);
            assert!(through(&mut v, &plain(), &vec![silence; 48000]).iter().all(|x| x.abs() < 1e-6));
            assert!(v.silent());
        }
    }
    let mut v = with(&[]);
    through(&mut v, &plain(), &tone(220.0, 0.2, 0.2, 0.3));
    assert!(!v.silent());
    through(&mut v, &plain(), &vec![0.0; 24000]);
    assert!(v.silent());
}

#[test]
fn with_nothing_in_its_input_the_processor_rests() {
    let p = plain();
    for (jack, want) in [(J::esp_amp, 0.0), (J::esp_filter, 0.0), (J::esp_cv, 0.0), (J::esp_env, 0.0)] {
        assert!(volts(&p, &[], jack, 0.1, 0.2).iter().all(|v| *v == want));
    }
    assert!(volts(&p, &[], J::esp_trig, 0.1, 0.2).iter().all(|v| *v > 4.9), "off");
    // as a cable that is pulled leaves it
    let mut v = with(&[(J::signal, J::esp_in)]);
    v.note_on(69, 1.0, &p);
    render(&mut v, &p, 0.3);
    assert!(v.volts[J::esp_env as usize] > 1.0);
    v.cables(&Plugged::default());
    render(&mut v, &p, 0.01);
    assert_eq!((v.volts[J::esp_env as usize], v.volts[J::esp_cv as usize]), (0.0, 0.0));
}

#[test]
fn the_instrument_hears_what_a_cable_brings() {
    // its own first oscillator, whose pitch then comes back as volts
    let p = Patch { wave1: Wave1::Triangle, ..plain() };
    let x = volts(&p, &[(J::signal, J::esp_in)], J::esp_cv, 9.0, 1.0);
    let mean = x[24000..].iter().sum::<f32>() / 24000.0;
    near(1200.0 * (mean / VOLTS_PER_HZ / 523.25).log2(), 0.0, 8.0);
}

#[test]
fn the_trigger_and_envelope_jacks_work_at_the_other_inputs() {
    let p = Patch { eg2: Adsr { decay_s: 0.05, sustain: 0.0, ..plain().eg2 }, ..plain() };
    // three strokes, three envelopes
    let track: Vec<f32> = (0..3).flat_map(|_| tone(900.0, 0.25, 0.1, 0.2)).collect();
    let mut v = with(&[(J::esp_trig, J::trig)]);
    let (mut starts, mut was) = (0, false);
    for x in track.chunks(32) {
        through(&mut v, &p, x);
        starts += (v.was_on && !was) as u32;
        was = v.was_on;
    }
    assert_eq!(starts, 3);
    // louder opens the low-pass further
    let bent = |level: f32| {
        let p = Patch { low: FilterKnobs { cutoff: 0.3, peak: 0.2, modulation: [0.0, 0.7] }, eg2: plain().eg2, ..p };
        bright(&through(&mut with(&[(J::esp_env, J::lp_freq), (J::button, J::gain)]), &p, &tone(110.0, level, 0.6, 0.0))[14400..])
    };
    assert!(bent(0.25) > 1.5 * bent(0.05));
}

#[test]
fn a_loop_through_the_processor_stays_bounded_on_a_track() {
    let mut dice = Noise::new(3);
    let track: Vec<f32> = (0..48000).map(|_| dice.next()).collect();
    for cables in [vec![(J::signal, J::esp_in), (J::esp_amp, J::ext)], vec![(J::esp_amp, J::ext), (J::esp_cv, J::vco_cv), (J::signal, J::total), (J::esp_env, J::gain)],
        vec![(J::esp_cv, J::total), (J::signal, J::esp_in), (J::esp_trig, J::trig), (J::esp_filter, J::ext)]] {
        let p = Patch { level: [1.0; 2], fm: [1.0; 2], low: FilterKnobs { cutoff: 0.6, peak: 1.0, modulation: [1.0; 2] }, external: Knobs { level: 1.0, ..plain().external }, ..plain() };
        let out = through(&mut with(&cables), &p, &track);
        assert!(out.iter().all(|x| x.abs() < 2.6), "{cables:?} {:?}", ends(&out));
    }
}

#[test]
fn a_key_of_the_insert_keeps_its_pitch_until_its_note_has_died_away() {
    let p = Patch { eg2: Adsr { release_s: 1.5, ..plain().eg2 }, ..plain() };
    let mut v = with(&[]);
    let quiet = vec![0.0; SR as usize / 2];
    through(&mut v, &p, &quiet);
    v.note_on(69, 1.0, &p);
    through(&mut v, &p, &quiet);
    v.note_off(69, &p);
    let tail = through(&mut v, &p, &quiet);
    near(1200.0 * (ups(&tail[2400..]) / 440.0).log2(), 0.0, 10.0);
    // the track's next note takes over
    let next = through(&mut v, &p, &tone(220.0, 0.2, 0.6, 0.0));
    near(1200.0 * (ups(&next[14400..]) / 220.0).log2(), 0.0, 40.0);
}

#[test]
fn the_keyboards_jacks_of_the_insert_follow_the_track() {
    let p = plain();
    let mut v = with(&[(J::kbd_cv, J::vco_cv), (J::kbd_trig, J::trig)]);
    let out = through(&mut v, &p, &tone(220.0, 0.2, 0.8, 0.0));
    near(1200.0 * (ups(&out[14400..]) / 220.0).log2(), 0.0, 40.0);
    assert_eq!(v.sounding(), 1 << 57, "the panel shows the key it hears");
}

#[test]
fn no_cable_keeps_the_insert_going_after_its_track() {
    let p = Patch { mg: Hz(8.0), ..plain() };
    for cable in [(J::mg_rect, J::trig), (J::button, J::gain)] {
        let mut v = with(&[cable]);
        let out = through(&mut v, &p, &tone(220.0, 0.2, 0.5, 2.5));
        let end = &out[out.len() - SR as usize..];
        assert!(end.iter().all(|x| x.abs() < 1e-4) && v.silent(), "{}", JACKS[cable.1 as usize].name);
        // and without a click
        let jump = out[SR as usize / 2 + 480..].windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
        assert!(jump < 0.3, "{jump}");
    }
}

#[test]
fn after_a_reset_nothing_is_left_of_the_track() {
    let p = Patch { external: Knobs { follow: Follow::Hold, ..plain().external }, ..plain() };
    let mut used = with(&[]);
    through(&mut used, &p, &tone(440.0, 0.3, 0.5, 0.0));
    used.reset();
    assert!(used.volts[J::esp_cv as usize] == 0.0 && used.volts[J::esp_trig as usize] > GROUND);
    let out = through(&mut used, &p, &vec![0.0; 24000]);
    assert!(out[4800..].iter().all(|x| x.abs() < 1e-3), "it stays quiet on a silent track");
}

// Against the article's circuits (learn/monok78), which are calculated from Korg's drawings.

#[test]
fn each_filter_begins_to_whistle_where_its_circuit_does() {
    for (late, high, onset) in [(false, false, 0.73), (false, true, 0.73), (true, false, 0.90), (true, true, 0.93)] {
        let whistles = |knob| {
            let set = FilterKnobs { cutoff: 0.5, peak: knob, ..OPEN };
            let p = Patch { level: [0.0; 2], late, ..plain() };
            rms(&play(&if high { Patch { high: set, ..p } } else { Patch { low: set, ..p } }, &[], 60, 3.0)[96000..]) > 0.02
        };
        assert!(!whistles(onset - 0.03) && whistles(onset + 0.03), "late {late}, high {high}");
    }
}

#[test]
fn the_early_filters_squeeze_a_sine_as_their_circuit_does_and_the_late_hardly() {
    // decibels lost at 240 Hz behind the high-pass and behind both, for 1.05, 2.1 and 4.2 V at the mixer
    let sr = 96000.0;
    for (oscillators, [one, both]) in [(1.0f32, [-0.4f32, -1.1]), (2.0, [-1.9, -3.8]), (4.0, [-5.2, -8.3])] {
        let [mut h, mut l] = [(); 2].map(|_| SallenKey::early().with(FEEDBACK[0].0, FEEDBACK[0].1));
        let k = peak(0.0, false, true);
        let (a, b): (Vec<f32>, Vec<f32>) = (0..19200).map(|i| {
            let x = oscillators * (std::f32::consts::TAU * 240.0 * i as f32 / sr).sin();
            let y = h.high(x / LIMIT[0][0], 13.0, k, sr) * LIMIT[0][0];
            (y, l.low(y / LIMIT[0][1], 19000.0, k, sr) * LIMIT[0][1])
        }).unzip();
        for (x, want) in [(a, one), (b, both)] {
            let (re, im) = x[9600..].iter().enumerate().fold((0.0, 0.0), |(re, im), (i, v)| {
                let w = std::f32::consts::TAU * 240.0 * i as f32 / sr;
                (re + v * w.cos(), im + v * w.sin())
            });
            near(20.0 * (re.hypot(im) / 4800.0 / oscillators).log10(), want, 0.8);
        }
        let mut late = SallenKey::late().with(FEEDBACK[1].0, FEEDBACK[1].1);
        let y: Vec<f32> = (0..19200).map(|i| {
            let x = oscillators * (std::f32::consts::TAU * 240.0 * i as f32 / sr).sin();
            late.low(x / LIMIT[1][1], 19000.0, peak(0.0, true, false), sr) * LIMIT[1][1]
        }).collect();
        near(rms(&y[9600..]) * std::f32::consts::SQRT_2 / oscillators, 1.0, 0.02);
    }
}

#[test]
fn the_amplifier_opens_as_its_transistor_does() {
    for (volts, want) in [(0.0, 0.0), (0.5, 0.008), (1.0, 0.119), (2.0, 0.359), (3.0, 0.586), (4.0, 0.800), (5.0, 1.0)] { near(opening(volts), want, 0.01) }
    for (volts, want) in [(1.0, 0.054), (2.0, 0.338), (3.0, 0.615), (4.0, 0.873), (5.0, 1.112)] { near(opening(as_envelope(volts)) / want, 1.0, 0.1) }
}

#[test]
fn the_late_amplifier_takes_the_treble_and_limits_loud_sounds() {
    // a sine's level after the amplifier, and its 2nd and 3rd overtones against it, dB
    let at = |sr: usize, hz: f32, level: f32, open: f32| {
        let mut a = LateAmplifier::new(sr as f32);
        let x: Vec<f32> = (0..sr).map(|i| a.next(level * (TAU * hz as f64 * i as f64 / sr as f64).sin() as f32, open)).collect();
        let [one, two, three] = [1.0, 2.0, 3.0].map(|m| {
            let (re, im) = x[sr / 2..].iter().enumerate().fold((0.0f64, 0.0f64), |(re, im), (i, v)| {
                let w = TAU * m * hz as f64 * i as f64 / sr as f64;
                (re + *v as f64 * w.cos(), im + *v as f64 * w.sin())
            });
            (20.0 * (re.hypot(im) / (sr / 4) as f64).log10()) as f32
        });
        [one - 20.0 * (level * open).log10(), two - one, three - one]
    };
    let play = |hz, level, open| at(96000, hz, level, open);
    let gain = |hz, level| play(hz, level, 1.0)[0];
    let low = gain(20.0, 0.05);
    for (hz, want) in [(1000.0, -5.6), (3000.0, -5.9)] { near(gain(hz, 0.05) - low, want, 0.4) }
    // at 240 Hz, against a faint sound; the circuit's, but set to bend a little sooner, as a recorded unit does
    for (volts, want) in [(0.5, -0.4), (1.0, -1.4), (2.0, -4.5), (3.0, -7.2)] { near(gain(240.0, volts / UNIT) - gain(240.0, 0.02), want - 0.3, 0.6) }
    // it bends sooner when less open, and more unevenly the higher the sound
    let third = |open| play(1100.0, 0.55, open)[2];
    assert!((1.2..3.0).contains(&(third(0.3) - third(1.0))), "{} {}", third(0.3), third(1.0));
    let second = |hz| play(hz, 0.55, 0.6)[1];
    assert!(second(6000.0) > second(1000.0) + 5.0, "{} {}", second(6000.0), second(1000.0));
    // and the same at every sample rate
    for hz in [1000.0, 3000.0, 6000.0] { near(at(384_000, hz, 0.55, 0.6)[1], second(hz), 0.5) }
}

#[test]
fn the_early_amplifier_leans_as_its_transistor_does() {
    // a sine's 2nd overtone against it, dB: in proportion to its level while that is low
    let second = |level: f64| {
        let x: Vec<f64> = (0..4800).map(|i| lean_on((level * (TAU * i as f64 / 480.0).sin()) as f32) as f64).collect();
        let of = |m: f64| {
            let (re, im) = x.iter().enumerate().fold((0.0, 0.0), |(re, im), (i, v)| (re + v * (TAU * m * i as f64 / 480.0).cos(), im + v * (TAU * m * i as f64 / 480.0).sin()));
            f64::hypot(re, im)
        };
        (20.0 * (of(2.0) / of(1.0)).log10()) as f32
    };
    near(second(0.5) - second(0.25), 6.0, 0.3);
    near(second(1.0), -27.9, 0.2);
}

#[test]
fn the_late_whistles_second_overtone_rises_with_pitch() {
    // the whole voice, so at the rate it runs at
    let second = |cutoff| {
        let p = Patch { level: [0.0; 2], late: true, low: FilterKnobs { cutoff, peak: 1.0, ..OPEN }, ..plain() };
        let x = &play(&p, &[], 60, 3.0)[96000..];
        // no window: whole cycles of the pitch it is found to have
        let hz = (0..400).map(|i| ups(x) as f64 + 0.05 * (i as f64 - 200.0)).max_by(|a, b| level(x, *a).total_cmp(&level(x, *b))).unwrap();
        (20.0 * (level(x, 2.0 * hz) / level(x, hz)).log10()) as f32
    };
    let (low, high) = (second(0.6), second(0.82));
    assert!(high > low + 5.0 && (-27.0..-19.0).contains(&high), "{low} {high}");
}

#[test]
fn the_modulation_generators_wave_changes_its_slowest_speed() {
    for (lean, hz) in [(1.0, 0.0995), (0.5, 0.1156), (0.0, 0.1377)] { near(leaning_speed(0.1156, lean), hz, 0.002) }
    near(leaning_speed(10.0, 0.0) / leaning_speed(10.0, 1.0), 1.0, 0.01);
}

#[test]
fn a_whistle_too_high_to_be_heard_is_silent_and_leaves_no_tone_below() {
    for sr in [44_100.0f32, 48_000.0] { for late in [false, true] {
        let loudest = |cutoff| {
            let up = FilterKnobs { cutoff, peak: 1.0, ..OPEN };
            let p = Patch { level: [0.0; 2], late, low: up, high: up, ..plain() };
            let mut v = Voice::new(sr);
            v.note_on(60, 1.0, &p);
            let mut x = vec![0.0; 14_000];
            // in blocks, as FILTER TYPE takes a few milliseconds to change
            x.chunks_mut(32).for_each(|c| v.render(&p, c, &mut [0.0; 32][..c.len()]));
            // every 20 Hz, which the window's width of 24 leaves no gaps in
            (1..700).map(|i| level(&x[6000..], 20.0 * i as f64 * (SR / sr) as f64)).fold(0.0, f64::max)
        };
        // it still whistles where it can be heard, and above that nothing folds down
        assert!(loudest(0.85) > 0.05, "{sr} {late}: {}", loudest(0.85));
        for cutoff in if late { [0.98, 0.99, 1.0] } else { [0.94, 0.97, 1.0] } { assert!(loudest(cutoff) < 1e-4, "{sr} {late} {cutoff}: {}", loudest(cutoff)) }
    } }
}
