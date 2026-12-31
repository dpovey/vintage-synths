use super::*;
use crate::keys::{How, Play};
use std::f64::consts::TAU;
use synth_dsp::arp::Climb;

const SR: f32 = 48000.0;

fn env(a: f32, d: f32, s: f32, r: f32) -> Adsr {
    Adsr { attack_s: a, decay_s: d, sustain: s, release_s: r }
}
/// VCO-1's saw through the open filter, evenly loud.
fn plain() -> Patch {
    Patch {
        lfo_rate: 0.7, lfo_delay: 0.0, lfo_shape: LfoShape::Sine, vco_lfo: 0.0, vco_env: 0.0, vco_mod: Reach::Both, pw: 0.0, pw_by: Mover::Manual, cross: 0.0,
        range: [0.0; 2], wave: Wave::Saw, sync: false, low: false, fine: Cents(0.0), second: Second::Saw, mix: 0.0, hpf: 0.0, cutoff: 1.0, resonance: 0.0,
        four_pole: true, env_amt: 0.0, env_two: false, vcf_lfo: 0.0, follow: 0.0, level: 1.0, tremolo: 0, env: [env(0.001, 0.3, 1.0, 0.05); 2],
        env_follow: [false; 2], inverted: false,
    }
}
/// One patch on all eight voices.
impl From<Patch> for Both {
    fn from(p: Patch) -> Self {
        Both {
            halves: [p; 2],
            buttons: Buttons { play: Play::Whole(LOWER), how: [How::Poly1; 2], hold: [false; 2], arp: None, octaves: 1, ext: false, ext_step: 0.25 },
            volume: 1.0, balance: 0.0, tune: Cents(0.0), arp_rate: 0.5, apart: false, glide: 0.0, glides: Glide::Off, bend: [0.0; 2], bends: [true; 3],
            hand: [0.0; 2], hands: [true; 2], hand_on: false, rise: 0.0, vel_filter: false, vel_level: false,
        }
    }
}
fn render(s: &mut Poly, p: &Both, secs: f32) -> [Vec<f32>; 2] {
    let n = (s.sr * secs) as usize;
    let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
    l.chunks_mut(32).zip(r.chunks_mut(32)).for_each(|(l, r)| s.render(p, l, r));
    [l, r]
}
fn playing(p: &Both, notes: &[u8]) -> Poly {
    let mut s = Poly::new(SR);
    notes.iter().for_each(|n| s.note_on(*n, 1.0, p));
    s
}
/// A note after its start.
fn play(p: impl Into<Both>, note: u8, secs: f32) -> Vec<f32> {
    let p = p.into();
    let [l, _] = render(&mut playing(&p, &[note]), &p, secs + 0.2);
    l[(0.2 * SR) as usize..].to_vec()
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
fn octaves(f: f64, of: f64) -> f64 {
    (f / of).log2()
}
fn rms(x: &[f32]) -> f64 {
    (x.iter().map(|v| (v * v) as f64).sum::<f64>() / x.len() as f64).sqrt()
}
fn db(ratio: f64) -> f64 {
    20.0 * ratio.log10()
}
/// Rising zero crossings a second.
fn pitch(x: &[f32]) -> f64 {
    let up: Vec<f64> = (1..x.len()).filter(|&i| x[i - 1] < 0.0 && x[i] >= 0.0).map(|i| i as f64 - (x[i] / (x[i] - x[i - 1])) as f64).collect();
    if up.len() < 3 { return 0.0 }
    (up.len() - 1) as f64 * SR as f64 / (up[up.len() - 1] - up[0])
}
/// Where the filter has turned a sound over by a quarter for each two stages, by the fall of a sine's level: 12 dB for four stages.
fn cutoff_of(p: Patch, note: u8) -> f64 {
    // noise through it, against noise through an open one, is too rough: a triangle's fundamental at one pitch is enough, as the slope is known
    let sine = Patch { mix: 1.0, second: Second::Sine, ..p };
    let hz = note_hz(note as f32 + p.range[1]) as f64;
    let got = level(&play(sine, note, 0.5), hz) / level(&play(Patch { cutoff: 1.0, env_amt: 0.0, vcf_lfo: 0.0, ..sine }, note, 0.5), hz);
    // (1 + (f / fc)^2)^-2 for four stages; the open one takes a little too
    let open = (1.0 + (hz / cutoff_hz(1.0) as f64).powi(2)).powi(-2);
    hz / ((got * open).powf(-0.5) - 1.0).sqrt()
}

#[test]
fn both_oscillators_play_in_tune_over_their_ranges() {
    let two = Patch { mix: 1.0, second: Second::Sine, ..plain() };
    for (p, note, want) in [
        (plain(), 69, 440.0), (Patch { range: [-12.0, 0.0], ..plain() }, 69, 220.0), (Patch { range: [24.0, 0.0], ..plain() }, 45, 440.0),
        (Patch { range: [0.0, 7.0], ..two }, 62, 440.0), (Patch { fine: Cents(50.0), ..two }, 69, 452.893), (Patch { low: true, ..two }, 105, 440.0),
    ] {
        let f = pitch(&play(p, note, 1.0));
        assert!((1200.0 * octaves(f, want)).abs() < 5.0, "{note}: {f}, {want} wanted");
    }
}

#[test]
fn vco_modulation_reaches_what_the_notes_say() {
    // ENV-1 at 10 V moves both by 3 octaves, VCO-1 alone or VCO-2 alone by its switch, and down when it is inverted
    let up = Patch { vco_env: 1.0, ..plain() };
    for (p, want) in [(up, 3.0), (Patch { inverted: true, ..up }, -3.0), (Patch { vco_mod: Reach::Two, ..up }, 0.0), (Patch { mix: 1.0, vco_mod: Reach::Two, ..up }, 3.0)] {
        let got = octaves(pitch(&play(p, 57, 0.8)), 220.0);
        assert!((got - want).abs() < 0.02, "{got}, {want} wanted");
    }
    // the LFO's square: an octave either way
    let p = Patch { vco_lfo: 1.0, lfo_shape: LfoShape::Square, lfo_rate: 0.0, ..plain() };
    let got = octaves(pitch(&play(p, 57, 0.8)), 220.0);
    assert!((got - 1.0).abs() < 0.02, "{got}");
}

#[test]
fn the_bender_moves_an_octave_either_way() {
    let mut p = Both::from(plain());
    p.bend = [1.0, 0.0];
    for (by, on, want) in [(1.0, true, 1.0), (-1.0, true, -1.0), (1.0, false, 0.0)] {
        p.bends[0] = on;
        let mut s = playing(&p, &[57]);
        s.bend(by);
        let [x, _] = render(&mut s, &p, 1.0);
        let got = octaves(pitch(&x[9600..]), 220.0);
        assert!((got - want).abs() < 0.01, "{got}, {want} wanted");
    }
}

#[test]
fn cross_modulation_is_three_octaves_at_five() {
    // VCO-2 stands still at the top of a pulse
    let p = Patch { cross: 0.5, second: Second::Pulse, low: true, range: [24.0, -12.0], ..plain() };
    let x = play(p, 24, 3.0);
    // it is up for half of its cycle of 2 s, and down, where it does nothing, for the other
    let f: Vec<f64> = x.chunks(4800).map(pitch).collect();
    let (low, high) = (f.iter().copied().filter(|f| *f > 0.0).fold(1e9, f64::min), f.iter().copied().fold(0.0, f64::max));
    println!("{low:.1} and {high:.1} Hz");
    assert!((octaves(high, low) - 3.0).abs() < 0.1, "{} octaves", octaves(high, low));
}

#[test]
fn sync_restarts_the_second_oscillator() {
    let p = Patch { sync: true, mix: 1.0, range: [0.0, 7.0], ..plain() };
    let x = play(p, 57, 0.5);
    // its own pitch is gone, and VCO-1's is there
    assert!(db(level(&x, 329.63) / level(&x, 220.0)) < -40.0);
    // not the other way round
    let x = play(Patch { sync: true, ..p }, 57, 0.5);
    let y = play(Patch { sync: true, mix: 0.0, ..p }, 57, 0.5);
    assert!(level(&x, 440.0) > 0.01 && (1200.0 * octaves(pitch(&y), 220.0)).abs() < 5.0);
}

#[test]
fn the_pulse_goes_from_a_square_to_a_sliver() {
    // the second harmonic is missing in a square, and nearly as strong as the first in a sliver of 3 %
    let ratio = |pw| {
        let x = play(Patch { wave: Wave::Pulse, pw, ..plain() }, 45, 0.5);
        db(level(&x, 220.0) / level(&x, 110.0))
    };
    let (wide, narrow) = (ratio(0.0), ratio(1.0));
    assert!(wide < -35.0 && narrow > -0.3, "{wide} {narrow}");
}

#[test]
fn the_filter_opens_as_the_notes_say() {
    // 442 Hz at 4; 6 octaves for the envelope at 10; key follow 100 % at 7.5
    let at_4 = Patch { cutoff: 0.4, ..plain() };
    for (p, note, want) in [
        (at_4, 69, 442.0), (Patch { cutoff: 0.0, ..plain() }, 33, LOWEST_HZ as f64), (Patch { cutoff: 0.0, env_amt: 1.0, ..plain() }, 93, LOWEST_HZ as f64 * 64.0),
        (Patch { follow: 0.75, ..at_4 }, 72, 884.0), (Patch { cutoff: 0.6, env_amt: 0.3, env_two: true, inverted: true, ..plain() }, 81, 442.0 * 2f64.powf(8.97 * 0.2 + 6.0 * 0.2045)),
    ] {
        let got = cutoff_of(p, note);
        assert!((octaves(got, want)).abs() < 0.04, "{got}, {want} wanted");
    }
}

#[test]
fn a_knock_rings_and_dies_away_at_full_resonance() {
    let p = Patch { resonance: 1.0, cutoff: 0.5, env: [env(0.001, 0.3, 0.0, 0.001), env(0.001, 10.0, 1.0, 10.0)], mix: 0.0, wave: Wave::Square, hpf: 0.3, range: [-12.0, 0.0], ..plain() };
    // a square of 4 Hz: each edge is a knock
    let x = play(p, 0, 1.0);
    let hz = cutoff_hz(0.5) as f64;
    let top = (0..x.len()).max_by(|a, b| x[*a].abs().total_cmp(&x[*b].abs())).unwrap();
    let cycle = SR as f64 / hz;
    let swing = |n: f64| {
        let from = top + ((n + 0.5) * cycle) as usize;
        x[from..from + cycle as usize].iter().fold(0f32, |a, v| a.max(v.abs()))
    };
    println!("{:?}", (0..8).map(|n| swing(n as f64)).collect::<Vec<_>>());
    // it rings on for a while, and it is over long before the next
    assert!(swing(2.0) > 0.1 * x[top].abs() && swing(40.0) < 0.02 * swing(0.0));
    println!("{}", swing(40.0));
    // and by itself it is silent
    assert!(rms(&play(Patch { range: [-12.0, 0.0], low: true, mix: 1.0, second: Second::Sine, ..p }, 0, 1.0)) < 0.02);
}

#[test]
fn tremolo_and_level() {
    let at = |tremolo, level| {
        let x = play(Patch { tremolo, level, lfo_shape: LfoShape::Square, lfo_rate: 0.45, ..plain() }, 69, 1.0);
        let f: Vec<f64> = x.chunks(2400).map(rms).collect();
        (f.iter().copied().fold(1e9, f64::min), f.iter().copied().fold(0.0, f64::max))
    };
    let (_, full) = at(0, 1.0);
    assert!(at(0, 0.0).1 < 1e-4 * full);
    for (n, left) in [(1, 0.766), (2, 0.467), (3, 0.0)] {
        let (low, high) = at(n, 1.0);
        assert!((low / full - left).abs() < 0.01 && (high / full - 1.0).abs() < 0.01, "{n}: {low} {high} of {full}");
    }
}

#[test]
fn envelopes_take_their_time_and_lower_keys_take_longer() {
    let half = |follow, note| {
        let p = Both::from(Patch { env: [env(0.001, 0.3, 1.0, 0.05), env(0.001, 0.4, 0.0, 0.05)], env_follow: [false, follow], wave: Wave::Triangle, ..plain() });
        let [x, _] = render(&mut playing(&p, &[note]), &p, 2.0);
        let f: Vec<f64> = x.chunks(960).map(rms).collect();
        let top = f.iter().copied().fold(0.0, f64::max);
        f.iter().rposition(|v| *v > 0.25 * top).unwrap() as f64
    };
    assert!((half(true, 60) / half(false, 60) - 1.0 / 0.49).abs() < 0.2);
    assert!((half(true, 60) / half(true, 96) - 0.85 / 0.49).abs() < 0.2);
}

#[test]
fn the_lfo_comes_in_late_and_the_wheel_brings_it_at_once() {
    let mut p = Both::from(Patch { vco_lfo: 1.0, lfo_delay: 0.6, lfo_shape: LfoShape::Square, lfo_rate: 0.0, ..plain() });
    let mut s = playing(&p, &[57]);
    let [x, _] = render(&mut s, &p, 5.0);
    let at = |x: &[f32], t: f32| octaves(pitch(&x[(t * SR) as usize..][..4800]), 220.0);
    assert!(at(&x, 0.05).abs() < 0.01 && at(&x, 4.5) > 0.95, "{} {}", at(&x, 0.05), at(&x, 4.5));
    p.hand = [1.0, 0.0];
    let mut s = playing(&p, &[57]);
    s.wheel(1.0);
    let [x, _] = render(&mut s, &p, 0.3);
    assert!((at(&x, 0.1) - 2.2 / 12.0).abs() < 0.01, "{}", at(&x, 0.1));
}

/// How strong each frequency up to 16 kHz is, 5 Hz apart.
fn spectrum(x: &[f32]) -> Vec<f64> {
    let n = x.len();
    let wave: Vec<(f64, f64)> = (0..n).map(|i| (TAU * i as f64 / n as f64).sin_cos()).collect();
    let x: Vec<f64> = x.iter().zip(&wave).map(|(v, w)| *v as f64 * (1.0 - w.1)).collect();
    (1..16_000 * n / SR as usize)
        .map(|k| {
            let (mut re, mut im, mut at) = (0.0, 0.0, 0);
            for v in &x {
                (re, im) = (re + v * wave[at].1, im + v * wave[at].0);
                at += k;
                if at >= n { at -= n }
            }
            re.hypot(im)
        })
        .collect()
}

#[test]
#[ignore = "prints how much folds back"]
fn what_folds_back() {
    // the oscillators alone, at some times the host's rate and brought down again, against 32 times
    for (name, p) in [
        ("saw", plain()),
        ("sync", Patch { sync: true, mix: 1.0, range: [0.0, 7.0], ..plain() }),
        ("cross 3, sine", Patch { cross: 0.3, second: Second::Sine, ..plain() }),
        ("cross 5, sine", Patch { cross: 0.5, second: Second::Sine, ..plain() }),
        ("cross 5, square", Patch { cross: 0.5, second: Second::Pulse, ..plain() }),
        ("cross 10, sine", Patch { cross: 1.0, second: Second::Sine, ..plain() }),
        ("cross 5 and sync", Patch { cross: 0.5, sync: true, range: [0.0, 7.0], ..plain() }),
    ] {
        for note in [45, 69, 81] {
            let at = |over: usize| {
                let rate = over as f32 * SR;
                let [a, b] = p.range.map(|r| note_hz(note as f32 + r) / rate);
                let mut osc = [Vco::at_phase(0.0), Vco::at_phase(0.3)];
                let mut held = 0.0f32;
                let mut y: Vec<f32> = (0..14_400 * over)
                    .map(|_| {
                        let moved = if p.cross > 0.0 { a * cross(through(p.cross), held).exp2() } else { a };
                        let one = osc[0].next(moved, 0.5, None);
                        let two = osc[1].next(b, 0.5, if p.sync { one.wrap } else { None });
                        held = second_volts(p.second, &two, 0.5, 0.0);
                        if p.mix > 0.5 { two.saw } else { one.saw }
                    })
                    .collect();
                for _ in 0..over.ilog2() {
                    let mut d = Decimate2::default();
                    y = y.chunks(2).map(|c| d.process(c[0], c[1])).collect();
                }
                spectrum(&y[4800..])
            };
            // cross-modulation turns a rounding error into a slightly other pitch, so the lines can't be compared one by one: only
            // what fills a gap 60 Hz wide between them
            let gaps = |x: Vec<f64>| -> Vec<f64> { x.windows(12).step_by(12).map(|w| w.iter().copied().fold(f64::MAX, f64::min)).collect() };
            let ideal = at(16);
            let top = ideal.iter().copied().fold(0.0, f64::max);
            let ideal = gaps(ideal);
            let floor = |x: &[f64]| 0.5 * db(x.iter().map(|v| v * v).sum::<f64>() / x.len() as f64 / (top * top));
            let off = [2, 4, 8].map(|over| floor(&gaps(at(over))));
            println!("{name}, note {note}: {:.0} {:.0} {:.0} dB at 2, 4 and 8 times, {:.0} at 16", off[0], off[1], off[2], floor(&ideal));
        }
    }
}

#[test]
fn no_thump_and_no_click_at_a_start() {
    for wave in [Wave::Triangle, Wave::Saw, Wave::Pulse] {
        for cross in [0.0, 0.5] {
            let p = Both::from(Patch { wave, pw: 0.9, cross, env: [env(0.001, 0.3, 1.0, 0.05), env(0.001, 0.4, 1.0, 0.05)], ..plain() });
            let [x, _] = render(&mut playing(&p, &[69]), &p, 0.3);
            // nothing slow below the note
            let slow = x.chunks(480).map(|c| (c.iter().sum::<f32>() / 480.0).abs()).fold(0.0, f32::max);
            assert!(slow < 0.12, "{wave:?} {cross}: {slow}");
        }
    }
}

#[test]
fn eight_loud_voices_stay_finite_whatever_is_set() {
    for i in 0..6 {
        let q = Patch {
            resonance: 1.0, sync: i % 2 == 0, cross: 1.0, mix: 0.5, vco_env: 1.0, vco_lfo: 1.0, pw: 1.0, pw_by: [Mover::Lfo, Mover::Manual, Mover::Env][i % 3], env_amt: 1.0,
            vcf_lfo: 1.0, follow: 1.0, inverted: i > 2, wave: Wave::Pulse, second: [Second::Pulse, Second::Noise][i % 2], range: [24.0; 2], lfo_rate: 1.0, lfo_shape: LfoShape::Random,
            hpf: 0.5 * (i % 3) as f32, ..plain()
        };
        let mut p = Both::from(q);
        (p.bend, p.hand, p.hand_on) = ([1.0; 2], [1.0; 2], true);
        let mut s = playing(&p, &[0, 36, 48, 60, 72, 84, 96, 127]);
        s.bend(1.0);
        let x = render(&mut s, &p, 0.5);
        let top = x.iter().flatten().fold(0f32, |a, v| a.max(v.abs()));
        assert!(top.is_finite() && top < 12.0, "{top}");
        assert!(s.filters.iter().all(|f| f.circuit.missed == 0));
    }
}

#[test]
fn it_falls_silent_and_wakes_the_same() {
    let p = Both::from(plain());
    let mut s = playing(&p, &[60, 64]);
    render(&mut s, &p, 0.3);
    [60, 64].iter().for_each(|n| s.note_off(*n, &p));
    render(&mut s, &p, 0.3);
    assert!(s.silent());
    let [x, _] = render(&mut s, &p, 0.1);
    assert!(x.iter().all(|v| v.abs() < 1e-6));
    s.note_on(60, 1.0, &p);
    assert!(rms(&render(&mut s, &p, 0.3)[0]) > 0.05);
}

#[test]
fn two_patches_their_balance_and_their_sides() {
    let mut p = Both::from(plain());
    p.halves[UPPER] = Patch { wave: Wave::Triangle, ..plain() };
    p.buttons.play = Play::Split(60);
    p.apart = true;
    let sides = |p: &Both, note| render(&mut playing(p, &[note]), p, 0.3).map(|x| rms(&x));
    let ([a, b], [c, d]) = (sides(&p, 45), sides(&p, 72));
    assert!(a > 0.05 && b < 1e-4 && c < 1e-4 && d > 0.05, "{a} {b} {c} {d}");
    p.apart = false;
    let [a, b] = sides(&p, 45);
    assert!((a / b - 1.0).abs() < 1e-3);
    p.balance = 1.0;
    assert!(sides(&p, 45)[0] < 1e-4 && sides(&p, 72)[0] > 0.05);
}

#[test]
fn an_arpeggio_strikes_in_time() {
    let mut p = Both::from(Patch { env: [env(0.001, 0.1, 0.0, 0.02); 2], ..plain() });
    p.buttons.arp = Some(Climb::Up);
    p.buttons.octaves = 2;
    // 20 to the power of a half: 4.47 Hz
    let mut s = playing(&p, &[48, 52]);
    let mut order = vec![s.sounding()];
    for _ in 0..200 {
        render(&mut s, &p, 0.01);
        let now = s.sounding();
        if *order.last().unwrap() != now { order.push(now) }
    }
    let order: Vec<u32> = order.iter().map(|k| k.trailing_zeros()).collect();
    assert_eq!(order[..8], [48, 52, 60, 64, 48, 52, 60, 64]);
    assert_eq!(order.len(), 9);
}

#[test]
#[ignore = "a measurement"]
fn cost() {
    let q = Patch { mix: 0.5, cross: 0.4, sync: true, resonance: 0.6, env_amt: 0.6, vcf_lfo: 0.3, ..plain() };
    for (name, q, notes) in [("one voice", q, 1), ("eight voices", q, 8), ("eight, no cross-modulation", Patch { cross: 0.0, ..q }, 8)] {
        let p = Both::from(q);
        let mut best = f64::MAX;
        for _ in 0..5 {
            let mut s = playing(&p, &[36, 43, 48, 55, 60, 64, 67, 72][..notes]);
            let t = std::time::Instant::now();
            render(&mut s, &p, 2.0);
            best = best.min(t.elapsed().as_secs_f64() / 2.0);
        }
        println!("{name}: {:.1} % of a core", 100.0 * best);
    }
}

/// The largest bend of the wave from one sample to the next, which a click makes.
fn kink(x: &[f32]) -> f32 {
    x.windows(3).map(|w| (w[0] - 2.0 * w[1] + w[2]).abs()).fold(0.0, f32::max)
}

#[test]
fn a_patch_that_plays_alone_is_in_the_middle() {
    let mut p = Both::from(plain());
    p.apart = true;
    for how in [How::Solo, How::Unison, How::Poly1, How::Poly2] {
        p.buttons.how = [how; 2];
        let [l, r] = render(&mut playing(&p, &[48, 55, 64]), &p, 0.2);
        assert!(rms(&l) > 0.05 && l == r, "{how:?}");
    }
}

#[test]
fn balance_moves_without_a_click() {
    let mut p = Both::from(Patch { mix: 1.0, second: Second::Sine, ..plain() });
    p.buttons.play = Play::Split(60);
    let mut s = playing(&p, &[45]);
    render(&mut s, &p, 0.2);
    let still = kink(&render(&mut s, &p, 0.1)[0]);
    p.balance = 0.5;
    let moved = kink(&render(&mut s, &p, 0.1)[0]);
    println!("{still} {moved}");
    assert!(moved < 0.002, "{moved}, and {still} at rest");
}

#[test]
fn a_new_phrase_brings_the_lfo_in_again_without_a_click() {
    let p = Both::from(Patch { wave: Wave::Triangle, tremolo: 3, lfo_delay: 0.5, lfo_shape: LfoShape::Square, lfo_rate: 0.0, env: [env(0.001, 0.3, 1.0, 8.0); 2], ..plain() });
    let mut s = playing(&p, &[45]);
    render(&mut s, &p, 3.0);
    // the LFO is at its low half by now, so the note is shut off
    render(&mut s, &p, 9.0);
    s.note_off(45, &p);
    assert!(rms(&render(&mut s, &p, 0.1)[0]) < 1e-3);
    s.note_on(33, 1.0, &p);
    let [x, _] = render(&mut s, &p, 0.1);
    assert!(kink(&x) < 0.01 && rms(&x[2400..]) > 0.05, "{} {}", kink(&x), rms(&x[2400..]));
    // and a note after silence begins without the LFO at once: nothing slides in
    let q = Both::from(Patch { vco_lfo: 1.0, tremolo: 0, env: plain().env, ..p.halves[0] });
    let mut s = playing(&q, &[69]);
    render(&mut s, &q, 3.0);
    s.note_off(69, &q);
    render(&mut s, &q, 1.0);
    assert!(s.silent());
    s.note_on(69, 1.0, &q);
    let [x, _] = render(&mut s, &q, 0.03);
    let got = pitch(&x[144..]);
    assert!(octaves(got, 440.0).abs() < 0.02, "{got}");
}

#[test]
fn each_half_plays_its_own_patch_and_nothing_of_the_other() {
    let one = Patch {
        lfo_rate: 0.8, vco_lfo: 0.4, vcf_lfo: 0.5, tremolo: 1, cutoff: 0.5, env_amt: 0.3, resonance: 0.5, wave: Wave::Pulse, pw: 0.6, pw_by: Mover::Lfo, mix: 0.4, hpf: 0.3,
        env: [env(0.05, 0.1, 0.5, 0.1), env(0.02, 0.2, 0.7, 0.1)], ..plain()
    };
    let two = Patch {
        lfo_rate: 0.6, lfo_delay: 0.3, lfo_shape: LfoShape::Square, vco_env: 0.5, vco_mod: Reach::Two, cross: 0.4, range: [-12.0, 7.0], sync: true, fine: Cents(20.0), second: Second::Pulse,
        mix: 0.6, cutoff: 0.8, resonance: 0.2, four_pole: false, env_two: true, env_amt: 0.2, follow: 0.5, level: 0.6, env: [env(0.001, 0.3, 0.2, 0.1); 2], env_follow: [true; 2], inverted: true, ..plain()
    };
    let split = |halves| {
        let mut p = Both::from(one);
        (p.halves, p.buttons.play) = (halves, Play::Split(60));
        p
    };
    for note in [48, 72] {
        let play = |halves| { let p = split(halves); render(&mut playing(&p, &[note]), &p, 0.5)[0].clone() };
        let (alike, want) = if note < 60 { ([two; 2], play([one; 2])) } else { ([one; 2], play([two; 2])) };
        assert!(play([one, two]) == want, "{note}");
        assert!(play(alike) != want);
    }
}

#[test]
fn portamento_takes_its_time_and_only_where_it_is_switched_to() {
    // half a second an octave
    let mut p = Both::from(Patch { wave: Wave::Triangle, ..plain() });
    (p.glide, p.buttons.how) = (0.5, [How::Solo; 2]);
    // octaves above the first note a quarter of a second after the second, which is one octave up
    let quarter = |p: &Both, note: u8| {
        let mut s = playing(p, &[note]);
        render(&mut s, p, 0.1);
        s.note_on(note + 12, 1.0, p);
        let [x, _] = render(&mut s, p, 0.3);
        octaves(pitch(&x[10_800..13_200]), note_hz(note as f32) as f64)
    };
    let split = Play::Split(60);
    for (play, glides, note, want) in [
        (Play::Whole(LOWER), Glide::All, 69, 0.5), (Play::Whole(LOWER), Glide::Upper, 69, 0.5), (Play::Whole(LOWER), Glide::Off, 69, 1.0), (split, Glide::All, 45, 0.5),
        (split, Glide::Upper, 45, 1.0), (split, Glide::Upper, 69, 0.5), (split, Glide::Off, 69, 1.0),
    ] {
        (p.buttons.play, p.glides) = (play, glides);
        let got = quarter(&p, note);
        assert!((got - want).abs() < 0.03, "{play:?} {glides:?} {note}: {got}, {want} wanted");
    }
}

/// Octaves that `p` moves the cutoff, with the wheel and the bender where they are.
fn opens(p: &Both, wheel: f32, bend: f32) -> f64 {
    let sine = |q: &Patch| Patch { mix: 1.0, second: Second::Sine, ..*q };
    let hz = note_hz(81.0) as f64;
    let at = |p: &Both, wheel, bend, velocity| {
        let mut s = Poly::new(SR);
        (s.wheel(wheel), s.bend(bend));
        s.note_on(81, velocity, p);
        let cutoff = level(&render(&mut s, p, 0.7)[0][9600..], hz);
        cutoff
    };
    let mut p = *p;
    p.halves = p.halves.map(|q| sine(&q));
    let open = Both::from(Patch { cutoff: 1.0, ..sine(&plain()) });
    let of = |got: f64| {
        let share = got / at(&open, 0.0, 0.0, 1.0) * (1.0 + (hz / cutoff_hz(1.0) as f64).powi(2)).powi(-2);
        hz / (share.powf(-0.5) - 1.0).sqrt()
    };
    octaves(of(at(&p, wheel, bend, 0.5)), cutoff_hz(p.halves[0].cutoff) as f64)
}

#[test]
fn what_else_moves_the_filter() {
    let half = Patch { cutoff: 0.4, ..plain() };
    let near = |what: &str, got: f64, want: f64| assert!((got - want).abs() < 0.06, "{what}: {got} octaves, {want} wanted");
    let p = Both::from(half);
    near("nothing", opens(&p, 1.0, 1.0), 0.0);
    // a slow square is up for its first ten seconds
    near("LFO", opens(&Both::from(Patch { vcf_lfo: 1.0, lfo_shape: LfoShape::Square, lfo_rate: 0.0, ..half }), 0.0, 0.0), 1.8);
    let by_hand = Patch { lfo_shape: LfoShape::Square, lfo_rate: 0.0, ..half };
    let mut p = Both::from(by_hand);
    p.hand = [0.0, 1.0];
    near("wheel", opens(&p, 1.0, 0.0), 3.4);
    p.hand_on = true;
    near("LFO MOD", opens(&p, 0.0, 0.0), 3.4);
    p.hands[1] = false;
    near("LFO MOD off", opens(&p, 0.0, 0.0), 0.0);
    let mut p = Both::from(half);
    p.bend = [0.0, 1.0];
    near("bender", opens(&p, 0.0, 1.0), 1.0);
    p.bends[2] = false;
    near("bender off", opens(&p, 0.0, 1.0), 0.0);
    // played half as hard: 0.15 + 0.85 / 2 of the envelope's
    let mut p = Both::from(Patch { env_amt: 0.5, cutoff: 0.2, ..plain() });
    let full = opens(&p, 0.0, 0.0);
    p.vel_filter = true;
    near("velocity", opens(&p, 0.0, 0.0), 0.575 * full);
    assert!(full > 1.5);
}

#[test]
fn lfo_mod_comes_in_over_rise_time() {
    let mut p = Both::from(Patch { lfo_shape: LfoShape::Square, lfo_rate: 0.0, ..plain() });
    (p.hand, p.hand_on, p.rise) = ([1.0, 0.0], true, 0.5);
    // up over 0.75 s
    let [x, _] = render(&mut playing(&p, &[69]), &p, 1.0);
    for (at, want) in [(0.325, 0.5), (0.9, 1.0)] {
        let got = 12.0 * octaves(pitch(&x[(at * SR) as usize..][..4800]), 440.0);
        assert!((got - 2.2 * want).abs() < 0.1, "{at}: {got}");
    }
}

#[test]
fn the_lfo_and_the_envelope_move_the_pulse_width() {
    // by the second harmonic, which a square has none of
    let even = |pw_by, sustain| {
        let p = Patch { wave: Wave::Pulse, pw: 1.0, pw_by, lfo_shape: LfoShape::Square, lfo_rate: 0.45, env: [env(0.001, 0.01, sustain, 0.05), env(0.001, 0.3, 1.0, 0.05)], ..plain() };
        let x = play(p, 57, 1.0);
        let all: Vec<f64> = x.chunks_exact(2400).map(|c| db(level(c, 440.0) / level(c, 220.0))).collect();
        (all.iter().copied().fold(f64::MAX, f64::min), all.iter().copied().fold(f64::MIN, f64::max))
    };
    let (low, high) = even(Mover::Lfo, 1.0);
    assert!(low < -20.0 && high > -3.0, "{low} {high}");
    assert!(even(Mover::Env, 0.0).1 < -20.0 && even(Mover::Env, 1.0).0 > -3.0);
}

#[test]
fn the_delay_begins_again_with_each_phrase() {
    let p = Both::from(Patch { vco_lfo: 1.0, lfo_delay: 0.4, lfo_shape: LfoShape::Square, lfo_rate: 0.0, ..plain() });
    let mut s = playing(&p, &[57]);
    let up = |s: &mut Poly| { let [x, _] = render(s, &p, 0.11); octaves(pitch(&x[480..]), 220.0) };
    let got = up(&mut s);
    assert!(got < 0.02, "first {got}");
    render(&mut s, &p, 2.5);
    assert!(up(&mut s) > 0.9);
    // a second key under the first goes on with it, a key after all others starts again
    s.note_on(57, 1.0, &p);
    assert!(up(&mut s) > 0.9);
    s.note_off(57, &p);
    render(&mut s, &p, 0.3);
    s.note_on(57, 1.0, &p);
    let got = up(&mut s);
    assert!(got < 0.02, "again {got}");
}

#[test]
fn velocity_sets_the_level_only_when_asked() {
    let mut p = Both::from(plain());
    for (on, want) in [(false, 1.0), (true, 0.1 + 0.9 * 0.25)] {
        p.vel_level = on;
        let at = |velocity| {
            let mut s = Poly::new(SR);
            s.note_on(57, velocity, &p);
            rms(&render(&mut s, &p, 0.3)[0])
        };
        assert!((at(0.5) / at(1.0) - want).abs() < 0.01, "{on}: {}", at(0.5) / at(1.0));
    }
}

#[test]
fn noise_hisses() {
    let x = play(Patch { mix: 1.0, second: Second::Noise, ..plain() }, 57, 0.5);
    // as strong in each part of the range as in the others, and not a tone
    let parts = [1000.0, 3000.0, 6000.0].map(|f| (0..40).map(|i| level(&x, f + 10.0 * i as f64).powi(2)).sum::<f64>().sqrt());
    assert!(rms(&x) > 0.02 && parts.iter().all(|p| (db(p / parts[0])).abs() < 6.0), "{} {parts:?}", rms(&x));
}
