use super::*;
use std::f64::consts::TAU;
use synth_dsp::{env::Adsr, fm::pair::IndexEnvelope};

pub(super) const SR: f32 = 48000.0;

pub(super) fn oscillating(part: usize) -> Oscillating {
    let env = IndexEnvelope { attack_s: 0.001, decay_s: 0.5, sustain: 0.9 };
    Oscillating {
        part, tune: Semis(0.0), wave: Wave::Saw, width: 0.0, width_lfo: 0.0, pitch_lfo: 0.0, sub: 0.0, sub_kind: Sub::Oct1,
        pair: PairSet { ratio: 1.0, index: 0.7, feedback: 0.0, env }, sync: false,
    }
}
pub(super) fn env(part: usize) -> (usize, EnvelopeSet) {
    (part, EnvelopeSet { adsr: Adsr { attack_s: 0.003, decay_s: 0.3, sustain: 0.7, release_s: 0.1 }, tail: true })
}
/// One saw through an open filter.
pub(super) fn plain() -> Patch {
    Patch {
        volume: 1.0, tune: Cents(0.0), mode: Mode::Poly, glide: Secs(0.0), detune: 0.0, spread: 0.0, drift: 0.0, bend: Semis(2.0),
        osc: [oscillating(0), oscillating(0)], level: [0.8, 0.0], ring: 0.0, noise: 0.0, pink: false, drive_db: 0.0,
        high_pass: 0, high: Hz(100.0), high_step: 1, high_peak: 0.0, filter: 1, cutoff: Hz(12000.0), resonance: 0.0, pair_high: Hz(30.0), pair_resonance: 0.0, filter_env: 0.0, filter_lfo: 0.0, filter_key: 0.0,
        env: [env(0), env(0)], lfo: 0, lfo_hz: 5.0, lfo_wave: LfoWave::Triangle, lfo_delay: 0.0,
        sampler: 0, sample_hz: 8.0, sample_source: Source::Noise, sample_by_key: false, sample_lag_s: 0.0005,
        ring_part: 0, ring_set: RingSet { mix: 0.5, log_hz: 6.0, depth: 0.0, attack_s: 0.01, decay_s: 0.3 }, amp: 0, amp_drive: 0.5, velocity: 0.0, chorus: 0, chorus_setting: 0, rows: [(Origin::Off, Target::Off, 0.0); ROWS],
    }
}
pub(super) const PAIR: usize = 6;
pub(super) const FILTER_PAIR: usize = 8;
pub(super) fn render(s: &mut Frankensynth, p: &Patch, secs: f32) -> [Vec<f32>; 2] {
    let n = (s.rate.hz() * secs) as usize;
    let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
    l.chunks_mut(32).zip(r.chunks_mut(32)).for_each(|(l, r)| s.render(p, l, r));
    [l, r]
}
pub(super) fn play(p: &Patch, note: u8, secs: f32) -> Vec<f32> {
    let mut s = Frankensynth::new(SR);
    s.note_on(note, 1.0, p);
    let [l, _] = render(&mut s, p, secs);
    l
}
pub(super) fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
}
pub(super) fn db(x: f32) -> f32 {
    20.0 * x.log10()
}
/// Level of one frequency by a Hann-windowed single-bin transform. 1.0 for a full-scale sine.
pub(super) fn level(x: &[f32], hz: f64) -> f64 {
    let n = x.len() as f64;
    let (re, im) = x.iter().enumerate().fold((0.0, 0.0), |(re, im), (i, v)| {
        let (w, a) = (1.0 - (TAU * i as f64 / n).cos(), TAU * hz * i as f64 / SR as f64);
        (re + *v as f64 * w * a.cos(), im - *v as f64 * w * a.sin())
    });
    2.0 * (re * re + im * im).sqrt() / n
}
/// The strongest frequency within so many cents.
pub(super) fn peak_hz(x: &[f32], around: f64, cents: i32) -> f64 {
    let f = |c: i32| around * 2f64.powf(c as f64 / 1200.0);
    f((-cents..=cents).max_by(|a, b| level(x, f(*a)).total_cmp(&level(x, f(*b)))).unwrap())
}
/// The largest jump from one sample to the next, above 5 kHz or so: what a click is made of.
pub(super) fn jerk(x: &[f32]) -> f32 {
    x.windows(3).map(|w| (w[2] - 2.0 * w[1] + w[0]).abs()).fold(0.0, f32::max)
}
/// Every slot with every part, the others as they are in `p`.
pub(super) fn every_part(p: Patch) -> Vec<(String, Patch)> {
    let mut all = Vec::new();
    let mut add = |slot: &str, n: usize, set: &dyn Fn(&mut Patch, usize)| {
        for i in 0..n {
            let mut q = p;
            set(&mut q, i);
            all.push((format!("{slot} {i}"), q));
        }
    };
    add("osc 1", OSCILLATORS.len(), &|p, i| p.osc[0].part = i);
    add("osc 2", OSCILLATORS.len(), &|p, i| p.osc[1].part = i);
    add("high-pass", HIGH_PASSES.len(), &|p, i| p.high_pass = i);
    add("filter", FILTERS.len(), &|p, i| p.filter = i);
    add("env 1", ENVELOPES.len(), &|p, i| p.env[0].0 = i);
    add("env 2", ENVELOPES.len(), &|p, i| p.env[1].0 = i);
    add("lfo", LFOS.len(), &|p, i| p.lfo = i);
    add("sampler", SAMPLERS.len(), &|p, i| p.sampler = i);
    add("ring mod", RING_MODS.len(), &|p, i| p.ring_part = i);
    add("amp", AMPS.len(), &|p, i| p.amp = i);
    add("chorus", CHORUSES.len(), &|p, i| p.chorus = i);
    all
}
/// The same, each patch once: in every slot there is one part that `p` has already, which makes the same patch again.
pub(super) fn each_part(p: Patch) -> Vec<(String, Patch)> {
    let mut seen = std::collections::HashSet::new();
    every_part(p).into_iter().filter(|(_, p)| seen.insert(format!("{p:?}"))).collect()
}
/// Everything at work, a little.
pub(super) fn busy() -> Patch {
    let p = plain();
    Patch {
        osc: [Oscillating { sub: 0.4, width: 0.4, width_lfo: 0.3, pitch_lfo: 0.1, wave: Wave::Pulse, ..p.osc[0] }, Oscillating { tune: Semis(7.05), sync: true, ..p.osc[1] }],
        level: [0.6, 0.6], ring: 0.3, noise: 0.1, filter: 0, cutoff: Hz(900.0), resonance: 0.4, filter_env: 0.3, filter_lfo: 0.3, filter_key: 0.5, spread: 0.5, drift: 0.5,
        rows: [
            (Origin::LfoWheel, Target::Pitch, 0.1), (Origin::Held, Target::Cutoff, 0.3), (Origin::Env1, Target::Pitch2, 0.4),
            (Origin::Osc2, Target::Cutoff, 0.3), (Origin::Velocity, Target::Resonance, 0.2), (Origin::Noise, Target::Pitch1, 0.05),
        ],
        ..p
    }
}

#[test]
fn it_is_in_tune_with_every_oscillator() {
    for part in 0..OSCILLATORS.len() {
        for note in [45, 69, 93] {
            let want = 440.0 * 2f64.powf((note as f64 - 69.0) / 12.0);
            let hz = peak_hz(&play(&Patch { osc: [oscillating(part); 2], ..plain() }, note, 1.0)[9600..], want, 30);
            assert!((1200.0 * (hz / want).log2()).abs() < 5.0, "{} at {note}: {hz}", OSCILLATORS[part].id);
        }
    }
}

#[test]
fn every_part_in_every_slot_sounds_at_a_sensible_level() {
    for (what, p) in each_part(plain()).into_iter().chain(each_part(busy())) {
        for note in [28, 60, 96] {
            let x = play(&p, note, 0.5);
            assert!(x.iter().all(|v| v.is_finite()), "{what}");
            let level = db(rms(&x[4800..]));
            assert!((-34.0..-6.0).contains(&level), "{what}, note {note}: {level:.1} dB");
        }
    }
}

#[test]
fn every_oscillator_with_every_filter_and_wave_is_about_as_loud() {
    for o in 0..OSCILLATORS.len() {
        for filter in 0..FILTERS.len() {
            for &wave in Wave::ALL {
                let x = play(&Patch { osc: [Oscillating { wave, ..oscillating(o) }; 2], filter, ..plain() }, 57, 0.3);
                let level = db(rms(&x[4800..]));
                assert!((-20.0..-4.0).contains(&level), "{} {wave:?} into {}: {level:.1} dB", OSCILLATORS[o].id, FILTERS[filter].id);
            }
        }
    }
}

#[test]
fn it_never_blows_up() {
    let mut p = busy();
    (p.resonance, p.drive_db, p.amp_drive, p.level, p.ring, p.noise) = (1.0, 18.0, 1.0, [1.0; 2], 1.0, 1.0);
    (p.pair_resonance, p.pair_high, p.ring_set) = (1.0, p.cutoff, RingSet { mix: 1.0, log_hz: 7.6, depth: 1.0, ..p.ring_set });
    p.rows = [
        (Origin::Osc1, Target::Pitch2, 1.0), (Origin::Osc2, Target::Pitch1, 1.0), (Origin::Noise, Target::Cutoff, 1.0),
        (Origin::Held, Target::HighPass, -1.0), (Origin::Osc2, Target::Resonance, 1.0), (Origin::Osc1, Target::Amp, 1.0),
    ];
    for (what, p) in each_part(p) {
        let mut s = Frankensynth::new(SR);
        for n in 0..9 { s.note_on(24 + 11 * n, 1.0, &p) }
        s.wheel(1.0);
        s.bend(1.0);
        let [l, r] = render(&mut s, &p, 0.3);
        let peak = l.iter().chain(&r).fold(0.0f32, |m, v| if v.is_finite() { m.max(v.abs()) } else { f32::MAX });
        assert!(peak < 30.0, "{what}: {peak}");
    }
}

/// Held notes, and each slot goes through all its parts. No step may be larger than those of the sounds themselves.
#[test]
fn a_part_changes_without_a_click() {
    let mut soft = plain();
    // no edges of its own, so that any other shows
    (soft.cutoff, soft.filter_lfo, soft.high_pass) = (Hz(300.0), 0.3, 2);
    soft.rows[0] = (Origin::Held, Target::Cutoff, 0.2);
    let all = every_part(soft);
    for slot in ["osc 1", "high-pass", "filter", "env 1", "env 2", "lfo", "sampler", "ring mod", "amp", "chorus"] {
        let parts: Vec<_> = all.iter().filter(|a| a.0.starts_with(slot)).map(|a| a.1).collect();
        for a in &parts {
            for b in &parts {
                let mut s = Frankensynth::new(SR);
                for n in [45, 52] { s.note_on(n, 1.0, a) }
                render(&mut s, a, 0.5);
                let still = jerk(&render(&mut s, a, 0.2)[0]);
                let change = jerk(&render(&mut s, b, 0.1)[0]);
                let after = jerk(&render(&mut s, b, 0.2)[0]);
                assert!(change < 3.0 * still.max(after) + 2e-4, "{slot} {:?}: {still} {change} {after}", (a.osc[0].part, b.osc[0].part, a.filter, b.filter, a.high_pass, b.high_pass));
            }
        }
    }
}

#[test]
fn pressure_moves_only_the_key_that_is_pressed_or_all_of_them() {
    let p = Patch { rows: { let mut r = plain().rows; r[1] = (Origin::Pressure, Target::Amp, -0.9); r }, ..plain() };
    let level = |act: &dyn Fn(&mut Frankensynth)| {
        let mut s = Frankensynth::new(SR);
        s.note_on(60, 1.0, &p);
        act(&mut s);
        render(&mut s, &p, 0.2);
        rms(&render(&mut s, &p, 0.2)[0])
    };
    let rest = level(&|_| {});
    assert_eq!(level(&|s| s.press(64, 1.0)), rest);
    let one = level(&|s| s.press(60, 1.0));
    assert!(one < 0.3 * rest, "{one} {rest}");
    assert_eq!(level(&|s| s.express(Expression::Pressure, 1.0)), one);
    assert_eq!(level(&|s| { s.press(60, 1.0); s.note_off(60, &p); s.note_on(60, 1.0, &p) }), rest);
}

#[test]
fn a_new_connection_makes_no_step() {
    let mut p = plain();
    p.cutoff = Hz(300.0);
    let mut q = p;
    q.rows[2] = (Origin::Wheel, Target::Cutoff, 0.5);
    let mut r = p;
    r.rows[2] = (Origin::Velocity, Target::Pan, 1.0);
    let mut s = Frankensynth::new(SR);
    s.wheel(1.0);
    s.note_on(45, 1.0, &p);
    render(&mut s, &p, 0.5);
    let mut still = jerk(&render(&mut s, &p, 0.2)[0]);
    for next in [&q, &r, &p, &q] {
        let change = jerk(&render(&mut s, next, 0.1)[0]);
        let after = jerk(&render(&mut s, next, 0.2)[0]);
        assert!(change < 2.5 * still.max(after), "{still} {change} {after}");
        still = after;
    }
}

#[test]
fn rows_reach_every_destination() {
    let base = Patch { resonance: 0.3, cutoff: Hz(1500.0), high_pass: 2, level: [0.5, 0.5], ring: 0.2, noise: 0.2, osc: [Oscillating { wave: Wave::Pulse, width: 0.3, ..oscillating(0) }; 2], ..plain() };
    for &to in Target::ALL.iter().skip(1) {
        let mut base = base;
        // these belong to one part
        if matches!(to, Target::Index1 | Target::Index2) { base.osc.iter_mut().for_each(|o| o.part = PAIR) }
        if to == Target::FilterHigh { (base.filter, base.pair_high) = (FILTER_PAIR, Hz(200.0)) }
        let straight = play(&base, 57, 0.3);
        for &from in Origin::ALL.iter().skip(1) {
            let mut p = base;
            p.rows[3] = (from, to, 0.7);
            let mut s = Frankensynth::new(SR);
            s.wheel(1.0);
            s.express(Expression::Pressure, 1.0);
            s.note_on(57, 0.8, &p);
            let x = &render(&mut s, &p, 0.3)[0];
            // the key's own height is measured from middle C, so A3 counts
            let differs = x.iter().zip(&straight).any(|(a, b)| (a - b).abs() > 1e-3);
            assert!(differs && x.iter().all(|v| v.is_finite()), "{from:?} to {to:?}");
        }
    }
}

#[test]
fn a_filter_pair_moves_together() {
    // the high-pass alone, low-pass out of the way: what 220 Hz comes to says where it is
    let at = |set: &dyn Fn(&mut Patch)| {
        let mut p = Patch { filter: FILTER_PAIR, cutoff: Hz(16000.0), pair_high: Hz(880.0), osc: [Oscillating { wave: Wave::Triangle, ..oscillating(2) }; 2], ..plain() };
        p.env[0].1.adsr.sustain = 1.0;
        set(&mut p);
        let mut s = Frankensynth::new(SR);
        s.wheel(1.0);
        s.note_on(57, 1.0, &p);
        // 12 dB an octave below it
        (level(&render(&mut s, &p, 1.0)[0][24000..], 220.0).log2() / 2.0) as f32
    };
    let still = at(&|_| {});
    let moved = |set: &dyn Fn(&mut Patch)| still - at(set);
    // four octaves for the low-pass
    let env = moved(&|p| p.filter_env = 0.5);
    assert!((1.6..2.0).contains(&env), "{env}");
    // half of a cutoff row is two octaves
    let row = moved(&|p| p.rows[0] = (Origin::Wheel, Target::Cutoff, 0.5));
    assert!((0.5..0.75).contains(&row), "{row}");
    let own = moved(&|p| p.rows[0] = (Origin::Wheel, Target::FilterHigh, 0.5));
    assert!((1.0..1.35).contains(&own), "{own}");
}

#[test]
fn a_row_moves_pitch_by_what_it_says() {
    let mut p = plain();
    // half the amount is a quarter of 48 semitones
    p.rows[0] = (Origin::Wheel, Target::Pitch, 0.5);
    let mut s = Frankensynth::new(SR);
    s.wheel(1.0);
    s.note_on(57, 1.0, &p);
    let hz = peak_hz(&render(&mut s, &p, 1.0)[0][9600..], 440.0, 40);
    assert!((hz - 440.0).abs() < 1.5, "{hz}");
}

#[test]
fn sync_makes_the_second_follow_the_first() {
    let p = Patch { osc: [oscillating(5), Oscillating { tune: Semis(6.4), sync: true, ..oscillating(4) }], level: [0.0, 0.8], ..plain() };
    let on = play(&p, 57, 1.0);
    assert!(level(&on[9600..], 220.0) > 0.03, "a synced oscillator has its master's pitch");
    let mut free = p;
    free.osc[1].sync = false;
    assert!(level(&play(&free, 57, 1.0)[9600..], 220.0) < 0.003);
    // a part that can't be synced ignores the switch
    free.osc[1] = Oscillating { part: 0, sync: true, ..free.osc[1] };
    assert!(level(&play(&free, 57, 1.0)[9600..], 220.0) < 0.003);
}

#[test]
fn a_struck_pair_plucks_each_time_and_an_index_can_follow_the_velocity() {
    let mut p = Patch { osc: [oscillating(PAIR); 2], ..plain() };
    p.osc[0].pair = PairSet { ratio: 3.5, index: 0.75, feedback: 0.3, env: IndexEnvelope { attack_s: 0.001, decay_s: 0.2, sustain: 0.0 } };
    let bright = |x: &[f32]| rms(&x.windows(2).map(|w| w[1] - w[0]).collect::<Vec<_>>()) / rms(x);
    let mut s = Frankensynth::new(SR);
    let mut heard = Vec::new();
    for _ in 0..3 {
        s.note_on(57, 1.0, &p);
        let x = &render(&mut s, &p, 0.6)[0];
        assert!(bright(&x[480..2880]) > 2.0 * bright(&x[24000..]), "{} {}", bright(&x[480..2880]), bright(&x[24000..]));
        heard.push(bright(&x[480..2880]));
        s.note_off(57, &p);
        render(&mut s, &p, 1.0);
    }
    assert!(heard.iter().all(|h| (h / heard[0] - 1.0).abs() < 0.05), "{heard:?}");
    // the key is let go and struck again while the voice still sounds
    s.note_on(57, 1.0, &p);
    render(&mut s, &p, 0.6);
    s.note_on(57, 1.0, &p);
    assert!(bright(&render(&mut s, &p, 0.05)[0][480..]) > 0.8 * heard[0]);
    p.osc[0].pair.index = 0.4;
    p.rows[0] = (Origin::Velocity, Target::Index1, 0.4);
    let struck = |v| { let mut s = Frankensynth::new(SR); s.note_on(57, v, &p); bright(&render(&mut s, &p, 0.06)[0][480..]) };
    assert!(struck(1.0) > 1.5 * struck(0.2), "{} {}", struck(1.0), struck(0.2));
}

#[test]
fn a_ratio_that_was_moved_ends_exact() {
    let mut p = Patch { osc: [oscillating(PAIR); 2], cutoff: Hz(5000.0), ..plain() };
    p.osc[0].pair.env.sustain = 1.0;
    let mut s = Frankensynth::new(SR);
    s.note_on(69, 1.0, &p);
    render(&mut s, &p, 0.5);
    p.osc[0].pair.ratio = 14.0;
    let x = &render(&mut s, &p, 3.5)[0][48000..];
    // 440 cycles a second later it is the same wave
    let change: Vec<f32> = x.iter().zip(&x[96000..]).map(|(a, b)| a - b).collect();
    assert!(db(rms(&change) / rms(x)) < -30.0, "{}", db(rms(&change) / rms(x)));
}

#[test]
fn a_divider_keeps_octaves_in_step_between_voices() {
    let of = |id| OSCILLATORS.iter().position(|i| i.id == id).unwrap();
    // the lower key's 4' and the higher key's 8' add up in the same way however late the second comes; free oscillators don't
    let spread = |part, vibrato, stolen: bool| {
        let p = Patch { osc: [Oscillating { wave: Wave::EightFour, pitch_lfo: vibrato, ..oscillating(part) }; 2], ..plain() };
        let all = [0.1f32, 0.1007, 0.1013, 0.1021].map(|gap| {
            let mut s = Frankensynth::new(SR);
            s.note_on(45, 1.0, &p);
            render(&mut s, &p, gap);
            if stolen {
                // the higher key takes a voice that still sounds
                for n in 0..VOICES as u8 { s.note_on(70 + n, 1.0, &p) }
                s.note_on(45, 1.0, &p);
                render(&mut s, &p, gap);
                (0..VOICES as u8).for_each(|n| s.note_off(70 + n, &p));
            }
            s.note_on(57, 1.0, &p);
            render(&mut s, &p, 0.5);
            rms(&render(&mut s, &p, 0.5)[0])
        });
        all.iter().fold(0.0f32, |m, v| m.max(*v)) / all.iter().fold(1.0f32, |m, v| m.min(*v))
    };
    assert!(spread(of("stringa74"), 0.0, false) < 1.01 && spread(of("stringa74"), 0.2, false) < 1.01);
    assert!(spread(of("stringa74"), 0.0, true) < 1.01, "{}", spread(of("stringa74"), 0.0, true));
    assert!(spread(of("monor82"), 0.0, false) > 1.02 && spread(of("monor82"), 0.0, true) > 1.02, "the test would notice");
    // at every pitch, also one that puts the clock where it started
    for tune in [-12.0, 0.0, 12.0, 24.0].map(Semis) {
        let p = Patch { osc: [Oscillating { tune, ..oscillating(of("stringa74")) }; 2], ..plain() };
        assert!(rms(&play(&p, 57, 0.3)[4800..]) > 0.05, "{tune:?}");
    }
    // the second one taken up later adds up with the first as if it had been there from the start
    let one = oscillating(of("stringa74"));
    let (both, single) = (Patch { osc: [one; 2], level: [0.8; 2], ..plain() }, Patch { osc: [one, oscillating(0)], level: [0.8; 2], ..plain() });
    let mut s = Frankensynth::new(SR);
    s.note_on(57, 1.0, &single);
    render(&mut s, &single, 0.313);
    render(&mut s, &both, 0.1);
    let late = rms(&render(&mut s, &both, 0.4)[0]);
    assert!((late / rms(&play(&both, 57, 0.9)[24000..]) - 1.0).abs() < 0.03);
}

#[test]
fn each_phrase_sweeps_the_second_ring_modulator() {
    for mode in [Mode::Poly, Mode::Mono, Mode::Unison] {
        // a sine at 880 Hz in the ring modulator: while the envelope is up there is nothing at 880 + 100
        let sine = Oscillating { part: PAIR, pair: PairSet { index: 0.0, ..oscillating(PAIR).pair }, ..oscillating(PAIR) };
        let ring_set = RingSet { mix: 1.0, log_hz: 100f32.log2(), depth: 0.6, attack_s: 0.001, decay_s: 1.5 };
        let p = Patch { mode, osc: [sine; 2], ring_part: 1, ring_set, ..plain() };
        let still = |s: &mut Frankensynth| { let x = &render(s, &p, 0.2)[0]; level(x, 980.0) / rms(x) as f64 };
        // the part is taken up in the same block as the key
        let mut s = Frankensynth::new(SR);
        s.note_on(81, 1.0, &p);
        assert!(still(&mut s) < 0.3, "{mode:?}");
        render(&mut s, &p, 8.0);
        assert!(still(&mut s) > 0.7, "{mode:?}: the sweep ends");
        s.note_on(81, 1.0, &p);
        assert!(still(&mut s) > 0.7, "{mode:?}: a key is still down");
        if mode != Mode::Poly {
            s.pedal(true, &p);
            s.note_off(81, &p);
        } else {
            s.all_off();
        }
        s.note_on(81, 1.0, &p);
        assert!(still(&mut s) < 0.3, "{mode:?}: a new phrase");
    }
}

#[test]
fn the_ring_modulator_gives_sum_and_difference() {
    let square = |tune| Oscillating { wave: Wave::Square, tune, ..oscillating(5) };
    let p = Patch { osc: [square(Semis(0.0)), square(Semis(5.3))], level: [0.0; 2], ring: 0.8, ..plain() };
    let x = &play(&p, 69, 1.0)[9600..];
    let (a, b) = (440.0, 440.0 * 2f64.powf(5.3 / 12.0));
    assert!(level(x, b - a) > 0.05 && level(x, a + b) > 0.05);
    assert!(level(x, a) < 0.004 && level(x, b) < 0.004, "{} {} {}", level(x, a), level(x, b), level(x, a + b));
}

#[test]
fn eight_notes_then_the_oldest_gives_way() {
    let p = plain();
    let mut s = Frankensynth::new(SR);
    for n in 0..9 { s.note_on(40 + n, 1.0, &p) }
    assert_eq!(s.sounding(), 0b1_1111_1110 << 40);
    s.pedal(true, &p);
    for n in 0..9 { s.note_off(40 + n, &p) }
    assert_ne!(s.sounding(), 0);
    s.pedal(false, &p);
    assert_eq!(s.sounding(), 0);
    render(&mut s, &p, 1.0);
    assert!(s.silent());
}

#[test]
fn mono_and_unison_play_the_newest_key_and_go_back() {
    for mode in [Mode::Mono, Mode::Unison] {
        let p = Patch { mode, detune: 0.3, ..plain() };
        let mut s = Frankensynth::new(SR);
        s.note_on(45, 1.0, &p);
        s.note_on(57, 1.0, &p);
        assert_eq!(s.sounding(), 1 << 57);
        let one = rms(&render(&mut s, &p, 0.5)[0][4800..]);
        s.note_off(57, &p);
        assert_eq!(s.sounding(), 1 << 45);
        let hz = peak_hz(&render(&mut s, &p, 1.0)[0][9600..], 110.0, 40);
        assert!((hz - 110.0).abs() < 1.0, "{mode:?}: {hz}");
        assert!((-24.0..-6.0).contains(&db(one)), "{mode:?}: {} dB", db(one));
        s.note_off(45, &p);
        // a change of mode lets go
        s.note_on(50, 1.0, &p);
        s.note_off(50, &plain());
        assert_eq!(s.sounding(), 0);
    }
}

#[test]
fn a_glide_starts_at_the_last_note() {
    for mode in [Mode::Poly, Mode::Mono, Mode::Unison] {
        let p = Patch { mode, glide: Secs(0.5), ..plain() };
        let mut s = Frankensynth::new(SR);
        s.note_on(45, 1.0, &p);
        assert!((s.voices[0].note - 45.0).abs() < 1e-6, "the first note has nothing to glide from");
        render(&mut s, &p, 0.2);
        s.note_off(45, &p);
        s.note_on(57, 1.0, &p);
        render(&mut s, &p, 0.05);
        let now = s.voices.iter().find(|v| v.gate).unwrap().note;
        assert!((46.0..56.0).contains(&now), "{mode:?}: {now}");
        render(&mut s, &p, 0.6);
        assert!((s.voices.iter().find(|v| v.gate).unwrap().note - 57.0).abs() < 0.1);
    }
}

#[test]
fn a_silent_synth_stays_silent() {
    let mut p = busy();
    p.resonance = 1.0;
    let mut s = Frankensynth::new(SR);
    assert!(render(&mut s, &p, 0.2).iter().flatten().all(|v| *v == 0.0));
    s.note_on(60, 1.0, &p);
    render(&mut s, &p, 0.2);
    s.all_off();
    render(&mut s, &p, 3.0);
    assert!(s.silent());
    assert!(rms(&render(&mut s, &p, 0.1)[0]) < 1e-5);
}

#[test]
fn a_note_after_one_that_the_pedal_holds_has_its_own_attack() {
    for mode in [Mode::Mono, Mode::Unison] {
        let mut p = Patch { mode, ..plain() };
        p.env[1].1.adsr = Adsr { attack_s: 0.001, decay_s: 0.2, sustain: 0.0, release_s: 0.1 };
        let mut s = Frankensynth::new(SR);
        s.pedal(true, &p);
        s.note_on(45, 1.0, &p);
        s.note_off(45, &p);
        render(&mut s, &p, 2.0);
        s.note_on(52, 1.0, &p);
        assert!(rms(&render(&mut s, &p, 0.1)[0]) > 0.02, "{mode:?}");
        // but a key played while another is down is still legato
        render(&mut s, &p, 2.0);
        s.note_on(57, 1.0, &p);
        assert!(rms(&render(&mut s, &p, 0.1)[0]) < 0.002, "{mode:?}");
    }
}

#[test]
fn a_level_turned_off_or_a_new_mode_makes_no_step() {
    // a triangle has no edges to hide a step
    let dull = Patch { osc: [Oscillating { wave: Wave::Triangle, ..oscillating(1) }; 2], cutoff: Hz(4000.0), ..plain() };
    // a new mode lets the notes go, which must not be what is heard
    let mut slow = dull;
    slow.env[1].1.adsr = Adsr { attack_s: 0.1, decay_s: 1.0, sustain: 1.0, release_s: 3.0 };
    let silent = |p: Patch| Patch { level: [0.0; 2], ring: 0.0, noise: 0.0, ..p };
    let cases = [
        (dull, silent(dull)), (Patch { level: [0.0, 0.8], ..dull }, silent(dull)),
        (slow, Patch { mode: Mode::Unison, ..slow }),
    ];
    for (i, (p, q)) in cases.into_iter().enumerate() {
        let mut s = Frankensynth::new(SR);
        for n in [45, 52] { s.note_on(n, 1.0, &p) }
        let still = jerk(&render(&mut s, &p, 0.5)[0][4800..]);
        // the step comes at another place in the cycle each time
        for _ in 0..8 {
            let change = jerk(&render(&mut s, &q, 0.02)[0]);
            assert!(change < 1.5 * still + 1e-3, "{i}: {still} {change}");
            if p.mode != q.mode { break }
            s.note_on(45, 1.0, &p);
            render(&mut s, &p, 0.513);
        }
    }
}

#[test]
fn after_a_change_of_mode_every_voice_glides_from_the_last_key() {
    let mut s = Frankensynth::new(SR);
    for n in 0..8 { s.note_on(40 + 3 * n, 1.0, &plain()) }
    render(&mut s, &plain(), 0.1);
    let p = Patch { mode: Mode::Unison, glide: Secs(0.5), ..plain() };
    render(&mut s, &p, 0.01);
    s.note_on(50, 1.0, &p);
    assert!(s.voices.iter().all(|v| v.note == 61.0));
}

#[test]
fn the_sampler_with_a_clock_is_the_same_in_every_voice() {
    let mut s = Frankensynth::new(SR);
    let p = Patch { sampler: 1, rows: [(Origin::Held, Target::Pan, 1.0); ROWS], ..plain() };
    s.note_on(50, 1.0, &p);
    render(&mut s, &p, 0.1);
    // to the other part and back while one voice sounds
    render(&mut s, &Patch { sampler: 0, ..p }, 0.1);
    render(&mut s, &p, 0.1);
    for n in 1..4 { s.note_on(50 + n, 1.0, &p) }
    render(&mut s, &p, 0.5);
    let probe = Sample { source: Source::Noise, osc: [0.0; 2], cycle: false, key: false, by_key: false, rate_hz: 0.0, lag_s: 0.0 };
    let held: Vec<f32> = s.voices.iter_mut().map(|v| v.sampler.run(|_, h| h.next(&probe, SR))).collect();
    assert!(held.iter().all(|h| *h == held[0]) && held[0] != 0.0, "{held:?}");
}

thread_local!(pub(super) static ALLOCATED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) });
/// Counts what each thread allocates and frees.
struct Counting;
unsafe impl std::alloc::GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: std::alloc::Layout) -> *mut u8 {
        let _ = ALLOCATED.try_with(|c| c.set(c.get() + 1));
        unsafe { std::alloc::System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: std::alloc::Layout) {
        let _ = ALLOCATED.try_with(|c| c.set(c.get() + 1));
        unsafe { std::alloc::System.dealloc(p, l) }
    }
}
#[global_allocator]
static COUNTING: Counting = Counting;

#[test]
fn nothing_allocates_while_parts_change_and_notes_play() {
    let all = every_part(busy());
    let mut s = Frankensynth::new(SR);
    let (mut l, mut r) = ([0.0; 32], [0.0; 32]);
    let before = ALLOCATED.get();
    for (i, (_, p)) in all.iter().enumerate() {
        let p = Patch { mode: [Mode::Poly, Mode::Mono, Mode::Unison][i / 9 % 3], ..*p };
        s.note_on(30 + i as u8, 1.0, &p);
        for _ in 0..20 { s.render(&p, &mut l, &mut r) }
        if i % 2 == 0 { s.note_off(30 + i as u8, &p) }
        s.pedal(i % 5 == 0, &p);
    }
    s.all_off();
    s.render(&all[0].1, &mut l, &mut r);
    assert_eq!(ALLOCATED.get(), before);
}
