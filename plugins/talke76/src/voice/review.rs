//! The adversarial review of 1 January 2027: Talk-E76 and its Insert, played through CLAP.
use crate::{TalkE76, TalkE76Insert};
use review_host::{Rig, checks::*};
use synth_plugin::Synth;

fn count() -> usize { super::tests::ALLOCATED.get() }
fn keys() -> Rig { Rig::new::<Synth<TalkE76>>(count) }
fn insert() -> Rig { Rig::new::<Synth<TalkE76Insert>>(count) }
/// The wheels begin and end at rest, as the host's reset leaves them where the player has them.
const NOTES: &[(f32, [u8; 3])] = &[(0.0, [0xB0, 1, 0]), (0.0, [0xE0, 0, 64]), (0.0, [0x90, 48, 100]), (0.0113, [0x90, 55, 90]), (0.3, [0xB0, 1, 60]), (0.40007, [0xE0, 0, 90]), (0.7, [0x80, 48, 0]), (0.70011, [0x90, 60, 90]), (0.97, [0xB0, 1, 0]), (0.97, [0xE0, 0, 64])];
const CASES: &[(&str, Setup)] = &[
    ("as it opens", |_| {}),
    ("equaliser, shifter after the mixer, loose, squares", |r| r.set(&[("Speech Path", "Equaliser"), ("Mix Speech", "7"), ("Bands", "Within 3 %"), ("Shifter", "On"), ("Shifter Position", "D Mix"), ("Shift", "30"), ("Osc 1 Wave", "Square"), ("Osc 2 Level", "7"), ("Osc 1 Pitch Reader", "Calibrated"), ("Wheel To Slew", "10")])),
    ("drone, frozen, equaliser", |r| r.set(&[("Osc 1 Plays", "Drone"), ("Freeze", "Frozen"), ("Speech Path", "Equaliser"), ("Mix Speech", "7")])),
];
const KEYS: Unit = Unit { name: "Talk-E76", make: keys, cases: CASES, notes: NOTES, side: false };
const INSERT: Unit = Unit { name: "Talk-E76 Insert", make: insert, cases: CASES, notes: NOTES, side: true };
mod played { use super::*; review_host::checks!(KEYS); }
mod on_a_track { use super::*; review_host::checks!(INSERT); }

use review_host::Take;
const SR: f64 = 48000.0;
#[test] fn patches_played() { KEYS.patches("talke76") }
#[test] fn patches_on_a_track() { INSERT.patches("talke76") }

/// A vowel is held with FROZEN, and then the host resets, or stops and starts, or loads the project's state again.
/// It stays through a reset, and not through the other two, as the manual says (F-1432).
#[test]
fn what_is_frozen() {
    for what in ["nothing", "reset", "stop and start processing", "deactivate and activate", "the state loaded again"] {
        let mut r = keys();
        r.set(&[("Osc 1 Plays", "Drone")]);
        r.activate(SR);
        r.play(&Take::new(&voice(SR, 1.0)));
        r.set(&[("Freeze", "Frozen")]);
        let before = rms(&r.play(&Take::silence(24000))[0]);
        match what {
            "reset" => r.reset(),
            "stop and start processing" => r.start(),
            "deactivate and activate" => r.activate(SR),
            "the state loaded again" => { let s = r.save(); assert!(r.load(&s)) }
            _ => {}
        }
        let after = rms(&r.play(&Take::silence(24000))[0]);
        println!("FROZEN Talk-E76 {what}: rms {before:.5} before, {after:.5} after");
        if matches!(what, "nothing" | "reset" | "stop and start processing") { assert!((after / before - 1.0).abs() < 0.1, "{what}") }
    }
}
/// While it is frozen, the voice still goes through the listener's bands to the mixer with SPEECH PATH at EQUALISER. Nothing of it is heard after a reset.
#[test]
fn the_voice_after_a_reset_while_frozen() {
    let mut wrong = false;
    for freeze in ["Run", "Frozen"] {
        for x in [voice(SR, 1.0), sine(SR, 1.0, 205.0, 0.5)] {
            let make = || {
                let mut r = keys();
                r.set(&[("Freeze", freeze), ("Speech Path", "Equaliser"), ("Mix Speech", "7"), ("Mix Vocoder", "0"), ("Osc 1 Gate", "Off"), ("Noise Gate", "Off")]);
                r.activate(SR);
                r
            };
            let mut r = make();
            let on = peak(&r.play(&Take::new(&x))[0]);
            r.reset();
            let y = r.play(&Take::silence(24000))[0].clone();
            let new = peak(&make().play(&Take::silence(24000))[0]);
            println!("RINGS Talk-E76 {freeze}: peak {on:.3} before; after a reset {:.1e} ({:.0} dB), above -60 dB for {:.1} ms; a new one {new:.1e}", peak(&y), db((peak(&y) / on) as f64), y.iter().rposition(|v| v.abs() > 1e-3 * on).map_or(0.0, |i| i as f64 / 48.0));
            wrong |= peak(&y) > new;
        }
    }
    assert!(!wrong);
}
#[test]
fn claims() {
    // the oscillator, and a key, at every rate
    for sr in RATES {
        let mut r = keys();
        r.set(&[("Mix Vocoder", "0"), ("Mix Excitation", "7"), ("Noise Gate", "Off")]);
        r.activate(sr);
        let y = r.play(&Take::silence(2 * sr as usize).midi(&[(0, [0x90, 69, 100])]));
        println!("TUNE Talk-E76 at {sr}: A4 is {:.3} Hz", frequency(&y[0][sr as usize / 5..], sr, 440.0));
    }
    // the leaks beside the bands: speech -50 dB, the excitation -60, both -70 with the squelch. No pins, so nothing else comes through
    for squelch in ["Off", "On"] {
        let run = |main: &[f32], side: &[f32], more: &[(&str, &str)]| {
            let mut r = insert();
            r.set(&[("Squelch", squelch), ("Osc 1 Gate", "Off"), ("Noise Gate", "Off")]);
            r.set(more);
            let none: Vec<_> = (1..=22).map(|b| (r.number(&format!("Pins {b}")), 0.0)).collect();
            r.set_all(&none);
            r.activate(SR);
            level_at(&r.play(&Take::new(main).side(side))[0][24000..], SR, 1000.0)
        };
        let (tone, no) = (sine(SR, 1.5, 1000.0, 0.5), vec![0.0; 72000]);
        let speech = db(run(&tone, &no, &[]) / run(&tone, &no, &[("Mix Speech", "7"), ("Mix Vocoder", "0")]));
        let excitation = db(run(&no, &tone, &[]) / run(&no, &tone, &[("Mix Excitation", "7"), ("Mix Vocoder", "0")]));
        println!("LEAKS Talk-E76 squelch {squelch}: speech {speech:.1} dB, excitation {excitation:.1} dB");
    }
    // the shifter on the voice alone
    for (sr, by) in [(44100.0, 100.0), (48000.0, 7.0), (96000.0, 1000.0)] {
        for (out, dir) in [("10", 1.0), ("0", -1.0)] {
            let mut r = keys();
            r.set(&[("Mix Speech", "7"), ("Mix Vocoder", "0"), ("Osc 1 Gate", "Off"), ("Noise Gate", "Off"), ("Shifter", "On"), ("Shifter Position", "D Mix"), ("Shift", &by.to_string()), ("Shift Output", out), ("Up Mix", "10"), ("Down Mix", "10")]);
            r.activate(sr);
            let y = r.play(&Take::new(&sine(sr, 3.0, 2000.0, 0.5)))[0][sr as usize..].to_vec();
            let at = |hz| db(level_at(&y, sr, hz) / 0.5);
            println!("SHIFT Talk-E76 at {sr} by {by}, output {out}: wanted side {:.1} dB, the other {:.1}, not shifted {:.1}, carrier {:.1}", at(2000.0 + dir * by), at(2000.0 - dir * by), at(2000.0), at(by));
        }
    }
    // full PITCH: 2.2 octaves for each octave of the voice; CAL.: one
    for (how, knob, want) in [("Variable", "5", 2.2), ("Variable", "-5", -2.2), ("Calibrated", "0", 1.0)] {
        let hz = |sung: f64| {
            let mut r = keys();
            r.set(&[("Mix Vocoder", "0"), ("Mix Excitation", "7"), ("Noise Gate", "Off"), ("Osc 1 Plays", "Drone"), ("Osc 1 Frequency", "300"), ("Pitch Zero", "150"), ("Pitch Quality", "250"), ("Osc 1 Pitch", knob), ("Osc 1 Pitch Reader", how)]);
            r.activate(SR);
            let y = r.play(&Take::new(&saw(SR, 3.0, sung, 0.3)))[0][96000..].to_vec();
            frequency(&y, SR, 300.0 * (sung / 150.0f64).powf(want))
        };
        println!("FOLLOW Talk-E76 {how} {knob}: {:.3} octaves for one", (hz(200.0) / hz(120.0)).log2() / (200.0f64 / 120.0).log2());
    }
}

/// A Launchkey MK2's STOP (CC 114, channel 1) and PLAY (115) are for a pattern or a sequence. This has none, so they do nothing,
/// though its freeze switch is called `run`.
#[test]
fn play_and_stop_of_a_launchkey() {
    let mut wrong = vec![];
    for (name, make) in [("Talk-E76", keys as fn() -> Rig), ("Talk-E76 Insert", insert)] {
        let mut plain = None;
        for stop in [&[][..], &[(0, [0xB0, 114, 127]), (10, [0xB0, 114, 0])], &[(0, [0xB1, 114, 127])]] {
            let mut r = make();
            r.set(&[("Osc 1 Plays", "Drone")]);
            r.activate(SR);
            let on = rms(&r.play(&Take::new(&voice(SR, 1.0)))[0]);
            r.play(&Take::silence(480).midi(stop));
            r.play(&Take::silence(48000));
            let left = rms(&r.play(&Take::silence(24000))[0]);
            let host = r.get(r.number("Freeze"));
            // what a project that is saved now comes back with
            let saved = { let s = r.save(); let mut n = make(); assert!(n.load(&s)); n.get(n.number("Freeze")) };
            r.play(&Take::silence(480).midi(&[(0, [0xB0, 115, 127]), (10, [0xB0, 115, 0])]));
            r.play(&Take::silence(48000));
            let after = rms(&r.play(&Take::silence(24000))[0]);
            println!("LAUNCHKEY {name} {stop:?}: the host's Freeze is then {host}, saved and loaded {saved}; rms {on:.5} with the voice, {left:.5} from 1 s after it, {after:.5} from 1 s after PLAY");
            let is = (host.to_bits(), saved.to_bits(), left.to_bits(), after.to_bits());
            if *plain.get_or_insert(is) != is { wrong.push((name, stop)) }
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// How loud it gets with a voice at a track's level: every control at random, a hundred times.
#[test]
fn how_loud_it_gets() {
    let mut x = 77u32;
    let mut rnd = move || { x ^= x << 13; x ^= x >> 17; x ^= x << 5; x };
    let mut all = vec![];
    for _ in 0..100 {
        let mut r = keys();
        let to: Vec<_> = r.params.iter().enumerate().map(|(i, p)| { let v = p.min + (p.max - p.min) * (rnd() % 1001) as f64 / 1000.0; (i, if p.stepped { v.round() } else { v }) }).collect();
        r.set_all(&to);
        r.activate(SR);
        all.push(peak(&r.play(&Take::new(&voice(SR, 0.4)).midi(&[(0, [0x90, 48, 100])]))[0]));
    }
    all.sort_by(f32::total_cmp);
    println!("LOUD Talk-E76 with a voice that peaks at {:.2}: middle {:.2}, ninth of ten {:.2}, loudest {:.2}", peak(&voice(SR, 0.4)), all[50], all[90], all[99]);
}
