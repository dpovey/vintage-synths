use super::*;
use synth_dsp::phase_distortion::PitchBy;

const SR: f32 = 48000.0;

fn steps(rates: [u8; 8], levels: [u8; 8], sustain: u8, end: u8) -> Steps { Steps { rates, levels, sustain, end } }
/// Up at once, held, and gone in some milliseconds.
fn gate() -> Steps { steps([99, 90, 50, 50, 50, 50, 50, 50], [99, 0, 0, 0, 0, 0, 0, 0], 1, 2) }
fn flat() -> Steps { steps([99; 8], [0; 8], 1, 2) }
/// A sine: a saw without any warp.
fn line() -> LineSet {
    LineSet { waves: [Wave::Saw; 2], window: Window::None, pitch: flat(), warp: flat(), amp: gate(), warp_follow: 0, amp_follow: 0 }
}
fn sine() -> Patch {
    Patch {
        lines: [line(); 2], select: Select::One, detune: 0, modulation: Modulation::default(), octave: 0, transpose: 0,
        vibrato: Vibrato { on: false, wave: 0, delay: 0, rate: 50, depth: 50 }, solo: false, porta: false, porta_time: 0, bend_range: 2, tune: Cents(0.0), volume: 0.635, clean: false,
    }
}
fn bright() -> Patch {
    let mut p = sine();
    p.lines.iter_mut().for_each(|l| l.warp = gate());
    p
}
fn run(s: &mut Distorted, p: &Patch, seconds: f32) -> Vec<f32> {
    let mut out = Vec::new();
    let (mut l, mut r) = ([0.0; 32], [0.0; 32]);
    for _ in 0..(seconds * SR / 32.0) as usize {
        s.render(p, &mut l, &mut r);
        out.extend(l);
    }
    out
}
fn note(p: &Patch, key: u8, seconds: f32) -> Vec<f32> {
    let mut s = Distorted::new(SR);
    s.note_on(key, 0.8, p);
    run(&mut s, p, seconds)
}
fn rms(x: &[f32]) -> f32 { (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt() }
fn db(x: f32) -> f32 { 20.0 * x.max(1e-9).log10() }
fn hertz(x: &[f32]) -> f32 {
    let at: Vec<f32> = x.windows(2).enumerate().filter(|(_, w)| w[0] < 0.0 && w[1] >= 0.0).map(|(i, w)| i as f32 - w[0] / (w[1] - w[0])).collect();
    (at.len() - 1) as f32 * SR / (at[at.len() - 1] - at[0])
}
/// The level at one frequency, with a window that keeps the rest out.
fn level(x: &[f32], hz: f64) -> f32 {
    let n = x.len() as f64;
    let (a, b) = x.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, y)| {
        let w = 1.0 - (std::f64::consts::TAU * i as f64 / n).cos();
        let (s, k) = (std::f64::consts::TAU * hz * i as f64 / SR as f64).sin_cos();
        (a + *y as f64 * w * s, b + *y as f64 * w * k)
    });
    db((2.0 * a.hypot(b) / n) as f32)
}
fn both(mut f: impl FnMut(Patch)) {
    f(sine());
    f(Patch { clean: true, ..sine() });
}
fn on(s: &Distorted) -> usize { s.chip.lines.iter().filter(|l| l.on).count() }

#[test]
fn keys_are_in_tune_in_both_modes() {
    both(|p| for key in [36u8, 45, 60, 69, 81, 96] {
        let off = 1200.0 * (hertz(&note(&p, key, 0.6)[4800..]) / synth_dsp::note_hz(key as f32)).log2();
        assert!(off.abs() < 1.8, "key {key}: {off} cents");
    });
}

#[test]
fn both_modes_are_equally_loud() {
    for p in [sine(), bright()] {
        let (a, b) = (note(&p, 60, 0.5), note(&Patch { clean: true, ..p }, 60, 0.5));
        assert!((db(rms(&a[2400..])) - db(rms(&b[2400..]))).abs() < 0.4, "{} {}", db(rms(&a)), db(rms(&b)));
    }
}

#[test]
fn both_modes_come_as_late_as_the_host_is_told() {
    let first = |p: &Patch| { let x = note(p, 72, 0.05); (x, Distorted::new(SR).latency(p)) };
    let ((a, la), (b, lb)) = (first(&bright()), first(&Patch { clean: true, ..bright() }));
    assert_eq!(la, lb);
    // one shifted against the other by whole samples: they fit best where they are
    let fit = |by: i32| (200..2000).map(|i| a[i] * b[(i as i32 + by) as usize]).sum::<f32>();
    let best = (-20..=20).max_by(|x, y| fit(*x).total_cmp(&fit(*y))).unwrap();
    assert!(best.abs() <= 1, "{best} samples apart");
}

#[test]
fn octave_transpose_tune_and_detune_move_the_pitch() {
    both(|p| {
        let cents = |p: &Patch| 1200.0 * (hertz(&note(p, 69, 0.6)[4800..]) / 440.0).log2();
        for (p, want) in [
            (Patch { octave: 1, ..p }, 1200.0), (Patch { octave: -1, ..p }, -1200.0), (Patch { transpose: 7, ..p }, 700.0), (Patch { tune: Cents(-50.0), ..p }, -50.0),
        ] { assert!((cents(&p) - want).abs() < 3.0, "{want}: {}", cents(&p)) }
        // the second line alone hears the detune: two tones, 3 semitones apart
        let x = note(&Patch { select: Select::OneTwice, detune: 3 * 256, ..p }, 69, 1.0);
        let (a, b, between) = (level(&x[4800..], 440.0), level(&x[4800..], 440.0 * 2f64.powf(0.25)), level(&x[4800..], 480.0));
        assert!((a - b).abs() < 1.0 && between < a - 40.0, "{a} {b} {between}");
    });
}

#[test]
fn line_select_plays_one_line_or_two() {
    let mut p = sine();
    p.lines[1].pitch = steps([99; 8], [66, 0, 0, 0, 0, 0, 0, 0], 1, 2);
    let at = |p: &Patch| { let x = note(p, 57, 0.6); [220.0, 440.0].map(|hz| level(&x[4800..], hz)) };
    let [low, high] = at(&p);
    assert!(low > high + 40.0);
    let [low, high] = at(&Patch { select: Select::Two, ..p });
    assert!(high > low + 40.0);
    let [low, high] = at(&Patch { select: Select::OneAndTwo, ..p });
    assert!((low - high).abs() < 1.0);
    let [low, high] = at(&Patch { select: Select::OneTwice, ..p });
    assert!(low > high + 40.0);
}

#[test]
fn the_warp_adds_harmonics_and_its_key_follow_takes_them_from_high_notes() {
    both(|q| {
        let mut p = Patch { lines: bright().lines, ..q };
        let third = |p: &Patch, key: u8| { let (x, hz) = (note(p, key, 0.5), synth_dsp::note_hz(key as f32) as f64); level(&x[4800..], 3.0 * hz) - level(&x[4800..], hz) };
        assert!(third(&q, 57) < -45.0, "{}", third(&q, 57));
        // at full warp half a cosine, whose third harmonic is 11.8 dB below its first
        assert!((third(&p, 57) + 11.8).abs() < 0.5, "{}", third(&p, 57));
        let (low, high) = (third(&p, 40), third(&p, 96));
        p.lines[0].warp_follow = 9;
        assert!((third(&p, 40) - low).abs() < 3.0 && third(&p, 96) < high - 15.0, "{low} {high}, {} {}", third(&p, 40), third(&p, 96));
    });
}

#[test]
fn an_envelope_goes_through_its_steps_holds_and_lets_go() {
    both(|mut p| {
        p.lines[0].amp = steps([99, 70, 60, 50, 50, 50, 50, 50], [99, 60, 80, 0, 0, 0, 0, 0], 3, 4);
        let mut s = Distorted::new(SR);
        s.note_on(69, 1.0, &p);
        let line = s.last;
        run(&mut s, &p, 1.5);
        assert_eq!((s.running[line].step[AMP], s.running[line].holds[AMP]), (2, true));
        let held = rms(&run(&mut s, &p, 0.3));
        assert!((db(held) - db(rms(&run(&mut s, &p, 0.3)))).abs() < 0.1);
        s.note_off(69, &p);
        run(&mut s, &p, 3.0);
        assert!(s.silent() && s.running[line].step[AMP] == 3);
        assert!(run(&mut s, &p, 0.1).iter().all(|x| *x == 0.0));
        // let go before it holds, it skips to the end: step 3 never comes
        s.note_on(69, 1.0, &p);
        run(&mut s, &p, 0.004);
        s.note_off(69, &p);
        assert_eq!(s.running[s.last].step[AMP], 3);
    });
}

#[test]
fn without_a_sustain_step_a_held_note_ends_by_itself() {
    let mut p = sine();
    p.lines[0].amp = steps([99, 75, 50, 50, 50, 50, 50, 50], [99, 0, 0, 0, 0, 0, 0, 0], 0, 2);
    let mut s = Distorted::new(SR);
    s.note_on(60, 1.0, &p);
    assert!(rms(&run(&mut s, &p, 0.05)) > 0.01);
    run(&mut s, &p, 2.0);
    assert!(s.silent());
}

#[test]
fn amplitude_key_follow_makes_high_notes_shorter() {
    let mut p = sine();
    p.lines[0].amp = steps([99, 45, 50, 50, 50, 50, 50, 50], [99, 0, 0, 0, 0, 0, 0, 0], 0, 2);
    let lasts = |p: &Patch, key: u8| {
        let mut s = Distorted::new(SR);
        s.note_on(key, 1.0, p);
        (0..2000).find(|_| { run(&mut s, p, 0.01); s.resting() }).unwrap()
    };
    let same = lasts(&p, 84);
    assert_eq!(lasts(&p, 40), same);
    p.lines[0].amp_follow = 9;
    let (low, high) = (lasts(&p, 40), lasts(&p, 84));
    assert!(high * 2 < low, "{low} {high}");
}

#[test]
fn eight_voices_or_four_and_a_ninth_key_takes_the_next_in_turn() {
    both(|p| for (select, most) in [(Select::One, 8), (Select::OneAndTwo, 4)] {
        for porta in [false, true] {
            let p = Patch { select, porta, ..p };
            let mut s = Distorted::new(SR);
            for key in 0..most { s.note_on(50 + key, 1.0, &p) }
            let first = (0..most as usize).find(|v| *v == (s.last + 1) % most as usize).map(|v| s.voices[v].note).unwrap();
            for (n, key) in [90, 92].into_iter().enumerate() {
                s.note_on(key, 1.0, &p);
                run(&mut s, &p, 0.1);
                assert_eq!((on(&s), s.sounding().count_ones(), s.sounding() >> key & 1), (8, most as u32, 1), "{key}");
                assert_eq!(s.sounding() >> (first + n as u8) & 1, 0, "the key struck longest ago makes way");
            }
            // the key that lost its voice changes nothing when it comes up
            s.note_off(first, &p);
            assert_eq!(s.sounding().count_ones(), most as u32);
        }
    });
}

#[test]
fn the_pedal_holds_keys_and_its_notes_make_way() {
    let p = sine();
    let mut s = Distorted::new(SR);
    s.pedal(true, &p);
    for key in 50..58 {
        s.note_on(key, 1.0, &p);
        s.note_off(key, &p);
    }
    run(&mut s, &p, 0.2);
    assert_eq!(on(&s), 8);
    s.note_on(80, 1.0, &p);
    assert_eq!(s.sounding() >> 50 & 3, 2, "the oldest makes way");
    run(&mut s, &p, 0.1);
    s.pedal(false, &p);
    run(&mut s, &p, 1.0);
    assert_eq!((on(&s), s.sounding()), (1, 1 << 80));
}

/// A key struck again is damped and started from nothing: it takes under 12 ms, and leaves no jump.
#[test]
fn a_key_struck_again_starts_afresh_without_a_click() {
    both(|p| {
        let mut s = Distorted::new(SR);
        s.note_on(45, 1.0, &p);
        let before = run(&mut s, &p, 0.3);
        let step = |x: &[f32]| x.windows(2).fold(0.0f32, |m, w| m.max((w[1] - w[0]).abs()));
        s.note_off(45, &p);
        s.note_on(45, 1.0, &p);
        assert!(s.running[0].next.is_some() || s.running[1].next.is_some() || on(&s) == 2);
        let after = run(&mut s, &p, 0.3);
        assert!(step(&after) < 5.0 * step(&before[4800..]), "{} {}", step(&after), step(&before[4800..]));
        assert!((db(rms(&after[4800..])) - db(rms(&before[4800..]))).abs() < 0.3);
    });
}

#[test]
fn solo_goes_back_to_the_key_before_and_portamento_glides() {
    both(|p| {
        let p = Patch { solo: true, porta: true, porta_time: 45, ..p };
        let mut s = Distorted::new(SR);
        s.note_on(57, 1.0, &p);
        run(&mut s, &p, 0.2);
        s.note_on(69, 1.0, &p);
        let start = hertz(&run(&mut s, &p, 0.05));
        run(&mut s, &p, 2.0);
        let there = hertz(&run(&mut s, &p, 0.3));
        assert!((220.0..330.0).contains(&start) && (there - 440.0).abs() < 1.5, "{start} {there}");
        assert_eq!(on(&s), 1);
        s.note_off(69, &p);
        run(&mut s, &p, 2.0);
        assert!((hertz(&run(&mut s, &p, 0.3)) - 220.0).abs() < 1.0);
        s.note_off(57, &p);
        run(&mut s, &p, 1.0);
        assert!(s.silent());
    });
}

#[test]
fn bend_and_vibrato_move_the_pitch() {
    both(|p| {
        let mut s = Distorted::new(SR);
        s.note_on(69, 1.0, &p);
        s.bend(1.0);
        run(&mut s, &p, 0.1);
        let up = 12.0 * (hertz(&run(&mut s, &p, 0.4)) / 440.0).log2();
        assert!((up - 2.0).abs() < 0.03, "{up}");
        // the square is up for half of the time
        let p = Patch { vibrato: Vibrato { on: true, wave: 3, delay: 0, rate: 20, depth: 99 }, ..p };
        let mut s = Distorted::new(SR);
        s.note_on(69, 1.0, &p);
        let x: Vec<f32> = run(&mut s, &p, 3.0).chunks(960).map(hertz).collect();
        let (low, high) = x[5..].iter().fold((9e9f32, 0.0f32), |(a, b), x| (a.min(*x), b.max(*x)));
        let wide = 12.0 * (high / low).log2();
        assert!((low - 440.0).abs() < 6.0 && (wide - 11.95).abs() < 0.5, "{low} {high}: {wide}");
        // off, it comes with the wheel
        let p = Patch { vibrato: Vibrato { on: false, ..p.vibrato }, ..p };
        let mut s = Distorted::new(SR);
        s.wheel(1.0);
        s.note_on(69, 1.0, &p);
        assert!(run(&mut s, &p, 3.0).chunks(960).map(hertz).fold(0.0, f32::max) > 800.0);
    });
}

#[test]
fn ring_and_noise_modulation_need_two_lines() {
    both(|p| {
        let p = Patch { detune: 7 * 256, select: Select::OneTwice, ..p };
        let at = |p: &Patch| { let x = note(p, 57, 0.8); [220.0, 329.6, 549.6].map(|hz| level(&x[4800..], hz)) };
        let plain = at(&p);
        assert!(plain[2] < plain[0] - 35.0, "{plain:?}");
        // the product of two tones has their sum
        let ring = at(&Patch { modulation: Modulation { ring: true, ..Default::default() }, ..p });
        assert!(ring[2] > plain[2] + 20.0, "{ring:?}");
        let noise = at(&Patch { modulation: Modulation { pitch: PitchBy::Noise, ..Default::default() }, ..p });
        assert!((noise[0] - plain[0]).abs() < 3.0 && noise[1] < plain[1] - 10.0, "{noise:?}");
        let mute = at(&Patch { modulation: Modulation { mute: true, ..Default::default() }, ..p });
        assert!(mute[0] < plain[0] - 40.0 && (mute[1] - plain[1]).abs() < 1.0, "{mute:?}");
        let one = Patch { select: Select::One, modulation: Modulation { ring: true, pitch: PitchBy::Noise, mute: true }, ..p };
        assert_eq!(note(&one, 57, 0.2), note(&Patch { modulation: Modulation::default(), ..one }, 57, 0.2));
    });
}

/// What is not a harmonic of a sine: the chip's steps and the converter's, which the clean mode is without.
#[test]
fn only_the_original_has_its_grain() {
    let grain = |p: &Patch| {
        let x = &note(p, 69, 1.5)[14400..];
        let all = db(rms(x) * std::f32::consts::SQRT_2);
        // the loudest of what lies between the harmonics
        (0..60).map(|i| level(x, 550.0 + 97.0 * i as f64)).filter(|l| l.is_finite()).fold(-200.0, f32::max) - all
    };
    let (original, clean) = (grain(&sine()), grain(&Patch { clean: true, ..sine() }));
    assert!((-105.0..-50.0).contains(&original) && clean < original - 15.0, "{original} {clean}");
}

/// Everything at random, with keys and changes at any time: no value that is not a number, none too loud, and silence at the end.
#[test]
fn nothing_makes_it_go_wild() {
    let mut z = 7u32;
    let mut r = |n: u32| { z = z.wrapping_mul(1664525).wrapping_add(1013904223); (z >> 16) % n };
    for case in 0..60 {
        let mut envelope = |end: bool| {
            let mut e = steps(std::array::from_fn(|_| r(100) as u8), std::array::from_fn(|_| r(100) as u8), r(9) as u8, 1 + r(8) as u8);
            if end { e.rates[e.end as usize - 1] = 80 }
            e
        };
        let e: [Steps; 6] = std::array::from_fn(|i| envelope(i < 2));
        let mut p = sine();
        for (n, l) in p.lines.iter_mut().enumerate() {
            *l = LineSet {
                waves: std::array::from_fn(|_| Wave::ALL[r(8) as usize]), window: Window::ALL[r(6) as usize], amp: e[n], warp: e[2 + n], pitch: e[4 + n],
                warp_follow: r(10) as u8, amp_follow: r(10) as u8,
            };
        }
        p.modulation = Modulation { ring: r(2) == 0, pitch: [PitchBy::Nothing, PitchBy::Line, PitchBy::Noise][r(3) as usize], mute: r(4) == 0 };
        p.vibrato = Vibrato { on: r(2) == 0, wave: r(4) as u8, delay: r(100) as u8, rate: r(100) as u8, depth: r(100) as u8 };
        (p.detune, p.octave, p.transpose) = (r(24_000) as i32 - 12_000, r(3) as i8 - 1, r(49) as i8 - 24);
        (p.solo, p.porta, p.porta_time, p.clean) = (r(3) == 0, r(2) == 0, r(100) as u8, case % 2 == 0);
        let mut s = Distorted::new([44100.0, 48000.0, 96000.0][case % 3]);
        for _ in 0..25 {
            match r(8) {
                0..=3 => s.note_on(r(128) as u8, 1.0, &p),
                4 | 5 => s.note_off(r(128) as u8, &p),
                6 => s.bend(r(3) as f32 - 1.0),
                _ => {
                    p.select = [Select::One, Select::Two, Select::OneAndTwo, Select::OneTwice][r(4) as usize];
                    if r(4) == 0 { (p.solo, p.clean) = (!p.solo, !p.clean) }
                }
            }
            for x in run(&mut s, &p, 0.02) { assert!(x.is_finite() && x.abs() < 6.0, "case {case}: {x}") }
        }
        for key in 0..128 { s.note_off(key, &p) }
        s.all_off();
        assert!(run(&mut s, &p, 0.1).iter().all(|x| *x == 0.0) && s.silent());
    }
}

#[test]
fn a_panel_change_reaches_a_note_that_sounds() {
    both(|p| {
        let mut s = Distorted::new(SR);
        s.note_on(57, 1.0, &p);
        run(&mut s, &p, 0.3);
        let mut q = p;
        q.lines[0].warp = gate();
        run(&mut s, &q, 0.2);
        let x = run(&mut s, &q, 0.4);
        assert!(level(&x, 660.0) > level(&x, 220.0) - 12.0, "{} {}", level(&x, 660.0), level(&x, 220.0));
        q.transpose = 12;
        run(&mut s, &q, 0.1);
        assert!((hertz(&run(&mut s, &q, 0.3)) - 440.0).abs() < 1.5);
    });
}

/// The largest step from one sample to the next.
fn step(x: &[f32]) -> f32 { x.windows(2).fold(0.0f32, |m, w| m.max((w[1] - w[0]).abs())) }

#[test]
fn nothing_of_an_old_note_is_left_after_all_off() {
    both(|p| for wait in 0..4 {
        let mut slow = p;
        slow.lines[0].amp.rates[0] = 20;
        let mut s = Distorted::new(SR);
        s.note_on(57, 1.0, &p);
        run(&mut s, &p, 0.3 + 0.0007 * wait as f32);
        s.all_off();
        s.note_on(57, 1.0, &slow);
        let most = run(&mut s, &slow, 0.0092)[..400].iter().fold(0.0f32, |m, x| m.max(x.abs()));
        assert!(most < 1e-4, "{most}");
    });
}

/// These share the lines out anew, or change what the sound goes through. The sound goes down first, as in the original.
#[test]
fn a_switch_while_a_note_sounds_makes_no_click() {
    both(|p| {
        let paired = Patch { select: Select::OneAndTwo, ..p };
        // LINE SELECT between two choices with as many voices lets go too
        let (two, twice) = (Patch { select: Select::Two, ..p }, Patch { select: Select::OneTwice, ..p });
        for (from, to, goes_on) in [
            (p, paired, false), (paired, p, false), (p, two, false), (two, p, false), (paired, twice, false), (twice, paired, false), (p, Patch { solo: true, ..p }, false), (p, Patch { clean: !p.clean, ..p }, true), (p, Patch { clean: !p.clean, ..paired }, false),
        ] {
            let mut s = Distorted::new(SR);
            s.note_on(57, 1.0, &from);
            let before = run(&mut s, &from, 0.3051);
            let after = run(&mut s, &to, 0.3);
            assert!(step(&after) < 1.5 * step(&before[4800..]), "{} {}", step(&after), step(&before[4800..]));
            let all: Vec<f32> = before[before.len() - 9..].iter().chain(&after[..9]).copied().collect();
            assert!(step(&all) < 1.5 * step(&before[4800..]));
            let (was, is) = (rms(&before[4800..]), rms(&after[4800..]));
            assert!(if goes_on { (db(is) - db(was)).abs() < 0.5 } else { is == 0.0 }, "{was} {is}");
            s.note_off(57, &to);
            s.note_on(69, 1.0, &to);
            let x = run(&mut s, &to, 0.4);
            assert!((hertz(&x[9600..]) - 440.0).abs() < 1.0);
        }
    });
}

/// A key that comes with the switch sounds, one let go meanwhile doesn't stay, and turning the switch back at once loses nothing.
#[test]
fn keys_struck_during_a_switch_are_played_after_it() {
    both(|p| {
        let q = Patch { select: Select::OneAndTwo, ..p };
        let mut s = Distorted::new(SR);
        s.note_on(50, 1.0, &p);
        run(&mut s, &p, 0.1);
        s.note_on(69, 1.0, &q);
        s.note_on(72, 1.0, &q);
        run(&mut s, &q, 0.002);
        s.note_off(72, &q);
        run(&mut s, &q, 1.0);
        assert_eq!((s.sounding(), on(&s)), (1 << 69, 2));
        let mut s = Distorted::new(SR);
        s.note_on(50, 1.0, &p);
        run(&mut s, &p, 0.1);
        run(&mut s, &q, 0.002);
        s.note_on(69, 1.0, &p);
        run(&mut s, &p, 0.1);
        assert_eq!(s.sounding(), 1 << 69 | 1 << 50);
    });
}

#[test]
fn each_vibrato_starts_where_the_original_does() {
    let cycle = |wave: u8| {
        let v = Vibrato { on: true, wave, delay: 0, rate: 20, depth: 99 };
        let mut s = Swing::default();
        s.start(&v);
        let mut x = vec![s.tick(&v)];
        while s.phase != 0 { x.push(s.tick(&v)) }
        x
    };
    let most = 3000;
    let (triangle, up, down, square) = (cycle(0), cycle(1), cycle(2), cycle(3));
    let half = up.len() / 2;
    assert!(triangle[half / 2] > most * 9 / 10 && triangle[half * 3 / 2] < -most * 9 / 10);
    assert!(up[0] < most / 10 && up[half - 2] > most * 9 / 10 && up[half + 1] < -most * 9 / 10 && up[2 * half - 2] > -most / 10, "{up:?}");
    assert!(down[0] > most * 9 / 10 && down[half - 2] < most / 10 && down[half + 1] > -most / 10 && down[2 * half - 2] < -most * 9 / 10, "{down:?}");
    assert!(square[0] == 0 && square[half + 1] > most * 9 / 10);
    assert!(down[..half - 1].is_sorted_by(|a, b| a >= b) && down[half + 1..2 * half - 1].is_sorted_by(|a, b| a >= b), "{down:?}");
}

#[test]
fn a_bend_made_in_silence_is_there_from_the_first_sample() {
    both(|p| {
        let p = Patch { bend_range: 12, ..p };
        let start = |s: &mut Distorted| { s.note_on(93, 1.0, &p); hertz(&run(s, &p, 0.0072)[60..]) };
        let mut s = Distorted::new(SR);
        s.bend(-1.0);
        let hz = start(&mut s);
        assert!((hz / 880.0 - 1.0).abs() < 0.02, "{hz}");
        s.note_off(93, &p);
        run(&mut s, &p, 3.0);
        assert!(s.silent());
        s.bend(0.0);
        run(&mut s, &p, 0.1);
        let hz = start(&mut s);
        assert!((hz / 1760.0 - 1.0).abs() < 0.02, "{hz}");
    });
}

/// The pitch envelope has less and less room above high notes, and from MIDI's 120 none.
#[test]
fn the_pitch_envelope_stays_under_the_chip_s_highest() {
    let mut p = sine();
    p.lines[0].pitch = steps([99; 8], [99, 0, 0, 0, 0, 0, 0, 0], 1, 2);
    for (key, room) in [(60, 94), (100, 74), (112, 68), (113, 56), (116, 32), (119, 8), (120, 0), (127, 0)] {
        let mut s = Distorted::new(SR);
        s.note_on(key, 1.0, &p);
        run(&mut s, &p, 0.5);
        assert_eq!(s.chip.lines[s.last].glide.now(), pitch_level(room), "{key}");
    }
}
