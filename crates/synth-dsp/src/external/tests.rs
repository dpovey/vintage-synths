use super::*;
use crate::Noise;

const SR: f32 = 96000.0;
const KNOBS: Knobs = Knobs { level: 0.6, low_cut: 0.0, high_cut: 0.5, trim: 1.0, threshold: 0.75, follow: Follow::Count };
const HOLD: Knobs = Knobs { follow: Follow::Hold, ..KNOBS };

fn run(k: &Knobs, secs: f32, sound: impl Fn(f32) -> f32) -> Vec<Jacks> {
    let mut e = External::new(SR);
    let s = e.set(k);
    (0..(secs * SR) as usize).map(|i| e.next(sound(i as f32 / SR), &s)).collect()
}
fn sine(hz: f32, level: f32) -> impl Fn(f32) -> f32 {
    move |t| level * (std::f64::consts::TAU * hz as f64 * t as f64).sin() as f32
}
/// The pitch it hears, as the mean of the last 0.2 s.
fn heard(x: &[Jacks]) -> f32 {
    let end = &x[x.len() - (0.2 * SR) as usize..];
    end.iter().map(|j| j.pitch).sum::<f32>() / end.len() as f32 / VOLTS_PER_HZ
}
fn cents(a: f32, b: f32) -> f32 {
    1200.0 * (a / b).log2()
}
fn note(n: i32) -> f32 {
    440.0 * ((n - 69) as f32 / 12.0).exp2()
}

#[test]
fn the_knobs_reach_what_the_manual_says() {
    for (got, want) in [(low_cut_hz(0.0), 50.0), (low_cut_hz(1.0), 2500.0), (high_cut_hz(0.0), 100.0), (high_cut_hz(1.0), 5000.0)] {
        assert!((got / want - 1.0).abs() < 0.1, "{got} for {want}");
    }
    assert!((smoothing_hz(0.0) - 25.8).abs() < 0.5 && (smoothing_hz(1.0) - 284.0).abs() < 3.0);
    assert!((first_stage(1.0).0 * SECOND - 5000.0).abs() < 5.0 && first_stage(0.0).0 == 0.0);
    // the threshold: never at 0, at about 0.8 V of the jack at 10, and it lets go lower than it takes hold
    assert!(thresholds(0.0).0 > RAIL);
    assert!((0.5 * thresholds(1.0).0 - 0.78).abs() < 0.03);
    assert!((0..=10).map(|k| thresholds(k as f32 / 10.0)).all(|(on, off)| on > off + 0.7 && off > 0.0));
}

#[test]
fn a_steady_note_gives_the_volts_of_its_key() {
    for n in (36..=84).step_by(3) {
        for k in [KNOBS, HOLD] {
            let c = cents(heard(&run(&k, 0.6, sine(note(n), 0.2))), note(n));
            assert!(c.abs() < 5.0, "{:?} note {n}: {c} cents", k.follow);
        }
    }
}

#[test]
fn it_follows_from_very_soft_to_far_too_loud() {
    // under 5 mV at this setting its comparator doesn't stir
    assert_eq!(heard(&run(&KNOBS, 0.6, sine(220.0, 0.004))), 0.0);
    for level in [0.008, 0.03, 0.1, 1.0, 8.0] {
        for k in [KNOBS, HOLD] {
            let c = cents(heard(&run(&k, 0.6, sine(220.0, level))), 220.0);
            assert!(c.abs() < 5.0, "{:?} at {level}: {c} cents", k.follow);
        }
    }
}

#[test]
fn a_lopsided_wave_is_followed_too() {
    // a saw through the coupling capacitors has a tall narrow side and a low wide one
    for n in [28, 40, 45, 57, 69] {
        for sign in [1.0, -1.0] {
            let saw = |t: f32| sign * 0.1 * (2.0 * (t * note(n)).fract() - 1.0);
            for k in [KNOBS, HOLD] {
                let c = cents(heard(&run(&k, 0.6, saw)), note(n));
                assert!(c.abs() < 25.0, "{:?} note {n}: {c} cents", k.follow);
            }
        }
    }
}

#[test]
fn a_strong_overtone_fools_the_counter_and_the_high_cut_puts_it_right() {
    // the third harmonic is the loudest, as it may be on a guitar
    let sound = |t: f32| 0.08 * sine(110.0, 1.0)(t) + 0.2 * sine(330.0, 1.0)(t + 0.0004);
    let wide = heard(&run(&Knobs { high_cut: 1.0, ..KNOBS }, 0.6, sound));
    assert!(cents(wide, 110.0) > 1100.0, "{wide} Hz");
    let narrow = heard(&run(&Knobs { high_cut: 0.0, ..KNOBS }, 0.6, sound));
    assert!(cents(narrow, 110.0).abs() < 10.0, "{narrow} Hz");
}

#[test]
fn it_slides_to_a_new_pitch_and_the_low_cut_knob_makes_it_quicker() {
    let settle = |k: &Knobs| {
        let mut e = External::new(SR);
        let s = e.set(k);
        let mut phase = 0.0f32;
        let mut step = |e: &mut External, hz: f32| {
            phase = (phase + hz / SR).fract();
            e.next(0.2 * (TAU * phase).sin(), &s).pitch / VOLTS_PER_HZ
        };
        for _ in 0..(0.4 * SR) as usize { step(&mut e, 330.0); }
        // the last time it is off by a semitone
        (0..(0.4 * SR) as usize).filter(|_| cents(step(&mut e, 660.0), 660.0).abs() > 100.0).count() as f32 / SR
    };
    let (slow, quick, hold) = (settle(&KNOBS), settle(&Knobs { low_cut: 0.3, ..KNOBS }), settle(&HOLD));
    assert!((0.012..0.045).contains(&slow) && quick < 0.7 * slow && hold < 0.03, "{slow} {quick} {hold}");
}

#[test]
fn with_no_sound_the_counter_falls_to_nothing_and_the_other_holds() {
    let plucked = |t: f32| if t < 0.4 { sine(220.0, 0.2)(t) } else { 0.0 };
    let count = run(&KNOBS, 0.9, plucked);
    assert!(count[count.len() - 1].pitch < 0.005);
    let hold = run(&HOLD, 0.9, plucked);
    assert!(cents(heard(&hold), 220.0).abs() < 5.0);
    let silent = run(&KNOBS, 0.5, |_| 0.0);
    assert!(silent.iter().all(|j| *j == Jacks::REST), "{:?}", silent.last());
}

#[test]
fn noise_makes_it_wander_but_stay_in_range() {
    for k in [KNOBS, HOLD] {
        let mut dice = Noise::new(5);
        let mut e = External::new(SR);
        let s = e.set(&Knobs { high_cut: 1.0, ..k });
        let v: Vec<f32> = (0..96000).map(|_| e.next(dice.next(), &s).pitch).collect();
        assert!(v.iter().all(|v| (0.0..=RAIL).contains(v)));
        let (lo, hi) = v[48000..].iter().fold((99.0f32, 0.0f32), |(a, b), v| (a.min(*v), b.max(*v)));
        assert!(hi > 1.1 * lo && hi > 2.0, "{:?} {lo} {hi}", k.follow);
    }
}

#[test]
fn above_the_pulses_length_the_voltage_stands_at_its_ceiling() {
    let v = |hz: f32| heard(&run(&Knobs { high_cut: 1.0, ..KNOBS }, 0.4, sine(hz, 0.2)));
    assert!((v(2000.0) - v(3000.0)).abs() < 1.0 && (1600.0..1800.0).contains(&v(3000.0)), "{}", v(3000.0));
}

#[test]
fn the_envelope_rises_in_milliseconds_and_falls_in_tens() {
    let x = run(&KNOBS, 0.6, |t| if (0.1..0.4).contains(&t) { sine(1000.0, 0.25)(t) } else { 0.0 });
    let at = |s: f32| x[(s * SR) as usize].envelope;
    let top = x.iter().map(|j| j.envelope).fold(0.0, f32::max);
    assert!((3.0..6.75).contains(&top), "{top}");
    assert!(at(0.099) == 0.0 && at(0.11) > 0.85 * top);
    let fall = at(0.4 + RELEASE_S) / at(0.4);
    assert!((fall - (-1.0f32).exp()).abs() < 0.03, "{fall}");
}

#[test]
fn the_trigger_turns_on_over_the_threshold_and_off_under_a_lower_one() {
    // up in a second and down in the next
    let x = run(&KNOBS, 2.0, |t| 0.4 * (1.0 - (t - 1.0).abs()) * sine(2000.0, 1.0)(t));
    let change = |from: usize, on: bool| (from..x.len()).find(|&i| (x[i].trigger == 0.0) == on).unwrap();
    let up = change(0, true);
    let down = change(up, false);
    assert!(x[down..].iter().all(|j| j.trigger > 4.9) && x[up..down].iter().all(|j| j.trigger == 0.0), "one trigger");
    assert!(x[up].envelope > x[down].envelope + 0.3, "{} {}", x[up].envelope, x[down].envelope);
    // the knob at 0 never lets it, whatever comes in
    assert!(run(&Knobs { threshold: 0.0, ..KNOBS }, 0.3, sine(200.0, 9.0)).iter().all(|j| j.trigger > 4.9));
}

#[test]
fn extremes_stay_within_the_supply() {
    let mut dice = Noise::new(77);
    for round in 0..40 {
        let mut any = || dice.next().abs();
        let k = Knobs { level: any().round(), low_cut: any(), high_cut: any(), trim: any(), threshold: any(), follow: if round % 2 == 0 { Follow::Count } else { Follow::Hold } };
        let mut e = External::new(if round % 3 == 0 { 88200.0 } else { 384000.0 });
        let s = e.set(&k);
        for i in 0..20000 {
            let j = e.next(if i % 700 < 350 { 14.0 } else { -14.0 } * dice.next(), &s);
            assert!(j.amp.abs() < 1.5 && j.filter.abs() < 3.0 && (0.0..=RAIL).contains(&j.pitch) && (0.0..=6.75).contains(&j.envelope), "{k:?} {j:?}");
        }
    }
}

/// The numbers in notes/findings.md: `cargo test --release -p synth-dsp external -- --ignored --nocapture`.
#[test]
#[ignore]
fn table() {
    let names = ["C1", "E2", "A2", "A3", "C5", "C6"];
    let notes = [24, 40, 45, 57, 72, 84];
    let saw = |hz: f32, level: f32| move |t: f32| { let p = t as f64 * hz as f64; level * (2.0 * (p - p.floor()) - 1.0) as f32 };
    println!("mean error in cents and, after it, how far it swings each way\n{:34}{}", "", names.map(|n| format!("{n:>16}")).concat());
    for (follow, low_cut) in [(Follow::Count, 0.0), (Follow::Count, 0.3), (Follow::Hold, 0.0)] {
        let k = Knobs { follow, low_cut, ..KNOBS };
        for (wave, level) in [("sine", 0.005), ("sine", 0.01), ("sine", 0.1), ("sine", 1.0), ("saw", 0.1), ("saw", 1.0)] {
            let row = notes.map(|n| {
                let x = run(&k, 1.0, |t| if wave == "saw" { saw(note(n), level)(t) } else { sine(note(n), level)(t) });
                let mean = heard(&x);
                if mean <= 0.0 { return format!("{:>16}", "none"); }
                let (lo, hi) = x[(0.8 * SR) as usize..].iter().fold((f32::MAX, 0.0f32), |(a, b), j| (a.min(j.pitch), b.max(j.pitch)));
                format!("{:>9.1} ±{:<5.0}", cents(mean, note(n)), 0.5 * cents(hi, lo.max(1e-3)))
            });
            println!("{:34}{}", format!("{follow:?} LOW CUT {:.0}, {wave} {:.0} dBFS", 10.0 * low_cut, 20.0 * level.log10()), row.concat());
        }
    }
    println!("\nms from the note's start until its mean over a wave stays within 50 cents");
    for (follow, low_cut) in [(Follow::Count, 0.0), (Follow::Count, 0.3), (Follow::Count, 0.6), (Follow::Hold, 0.0)] {
        let row = notes.map(|n| {
            let x = run(&Knobs { follow, low_cut, ..KNOBS }, 1.0, sine(note(n), 0.2));
            let wave = (SR / note(n)) as usize;
            let ok = |i: usize| cents(x[i..i + wave].iter().map(|j| j.pitch).sum::<f32>() / wave as f32 / VOLTS_PER_HZ, heard(&x)).abs() < 50.0;
            let bad = (0..x.len() - wave).rev().step_by(16).find(|&i| !ok(i)).unwrap_or(0);
            format!("{:>16.0}", 1000.0 * (bad + wave) as f32 / SR)
        });
        println!("{:34}{}", format!("{follow:?} LOW CUT {:.0}", 10.0 * low_cut), row.concat());
    }
    for level in [0.05, 0.1, 0.2, 0.5] {
        let k = Knobs { level: 0.7, threshold: 0.8, ..KNOBS };
        let x = run(&k, 0.5, sine(220.0, level));
        println!("{level}: trigger after {:?} ms, envelope {:.2} V", x.iter().position(|j| j.trigger == 0.0).map(|i| 1000 * i / SR as usize), x[x.len() - 1].envelope);
    }
}
