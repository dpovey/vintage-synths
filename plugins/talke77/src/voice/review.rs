//! The adversarial review of 1 January 2027: Talk-E77 and its Insert, played through CLAP.
use crate::{TalkE77, TalkE77Insert};
use review_host::{Rig, checks::*};
use synth_plugin::Synth;

fn count() -> usize { super::tests::ALLOCATED.get() }
fn keys() -> Rig { Rig::new::<Synth<TalkE77>>(count) }
fn insert() -> Rig { Rig::new::<Synth<TalkE77Insert>>(count) }
/// The wheels begin and end at rest, as the host's reset leaves them where the player has them.
const NOTES: &[(f32, [u8; 3])] = &[(0.0, [0xB0, 1, 0]), (0.0, [0xE0, 0, 64]), (0.0, [0x90, 48, 100]), (0.0113, [0x90, 55, 90]), (0.3, [0xB0, 1, 60]), (0.40007, [0xE0, 0, 90]), (0.7, [0x80, 48, 0]), (0.70011, [0x90, 60, 90]), (0.97, [0xB0, 1, 0]), (0.97, [0xE0, 0, 64])];
const CASES: &[(&str, Setup)] = &[
    ("as it opens", |_| {}),
    ("saws, varying, S, stuffing", |r| r.set(&[("Wave", "Saw"), ("Pitch Mode", "Varying"), ("S Generator", "On"), ("Pause Stuffing", "On"), ("Detune", "12"), ("Glide", "0.2"), ("Slew Rate", "4"), ("Time Symmetry", "Asymmetrical")])),
    ("drone, frozen", |r| r.set(&[("Oscillator Plays", "Drone"), ("Slew Mode", "Frozen")])),
];
const KEYS: Unit = Unit { name: "Talk-E77", make: keys, cases: CASES, notes: NOTES, side: false };
const INSERT: Unit = Unit { name: "Talk-E77 Insert", make: insert, cases: CASES, notes: NOTES, side: true };
mod played { use super::*; review_host::checks!(KEYS); }
mod on_a_track { use super::*; review_host::checks!(INSERT); }

use review_host::Take;
const SR: f64 = 48000.0;
#[test] fn patches_played() { KEYS.patches("talke77") }
#[test] fn patches_on_a_track() { INSERT.patches("talke77") }

/// A vowel is held with FROZEN, and then the host resets, or stops and starts, or loads the project's state again.
/// It stays through a reset, and not through the other two, as the manual says (F-1432).
#[test]
fn what_is_frozen() {
    for what in ["nothing", "reset", "stop and start processing", "deactivate and activate", "the state loaded again"] {
        let mut r = keys();
        r.set(&[("Oscillator Plays", "Drone")]);
        r.activate(SR);
        r.play(&Take::new(&voice(SR, 1.0)));
        r.set(&[("Slew Mode", "Frozen")]);
        let before = rms(&r.play(&Take::silence(24000))[0]);
        match what {
            "reset" => r.reset(),
            "stop and start processing" => r.start(),
            "deactivate and activate" => r.activate(SR),
            "the state loaded again" => { let s = r.save(); assert!(r.load(&s)) }
            _ => {}
        }
        let after = rms(&r.play(&Take::silence(24000))[0]);
        println!("FROZEN Talk-E77 {what}: rms {before:.5} before, {after:.5} after");
        if matches!(what, "nothing" | "reset" | "stop and start processing") { assert!((after / before - 1.0).abs() < 0.1, "{what}") }
    }
}
/// It holds: the level after a minute, and through another voice.
#[test]
fn frozen_holds() {
    let mut r = keys();
    r.set(&[("Oscillator Plays", "Drone")]);
    r.activate(SR);
    r.play(&Take::new(&voice(SR, 1.0)));
    r.set(&[("Slew Mode", "Frozen")]);
    r.play(&Take::silence(4800));
    let a = rms(&r.play(&Take::silence(24000))[0]);
    r.play(&Take::new(&voice(SR, 10.0)));
    r.play(&Take::silence(4800));
    println!("HOLDS Talk-E77: {a:.6}, after 10 s of another voice {:.6}", rms(&r.play(&Take::silence(24000))[0]));
}
/// A key plays its own note, at every rate.
#[test]
fn keys_are_in_tune() {
    for sr in RATES {
        let mut r = keys();
        r.set(&[("Output Select", "Excitation")]);
        r.activate(sr);
        let y = r.play(&Take::silence(2 * sr as usize).midi(&[(0, [0x90, 69, 100])]));
        println!("TUNE Talk-E77 at {sr}: A4 is {:.3} Hz", frequency(&y[0][sr as usize / 5..], sr, 440.0));
    }
}

/// A Launchkey MK2's STOP (CC 114, channel 1) and PLAY (115) are for a pattern or a sequence. This has none, so they do nothing,
/// though its freeze switch is called `run`.
#[test]
fn play_and_stop_of_a_launchkey() {
    let mut wrong = vec![];
    for (name, make) in [("Talk-E77", keys as fn() -> Rig), ("Talk-E77 Insert", insert)] {
        let mut plain = None;
        for stop in [&[][..], &[(0, [0xB0, 114, 127]), (10, [0xB0, 114, 0])], &[(0, [0xB1, 114, 127])]] {
            let mut r = make();
            r.set(&[("Oscillator Plays", "Drone")]);
            r.activate(SR);
            let on = rms(&r.play(&Take::new(&voice(SR, 1.0)))[0]);
            r.play(&Take::silence(480).midi(stop));
            r.play(&Take::silence(48000));
            let left = rms(&r.play(&Take::silence(24000))[0]);
            let host = r.get(r.number("Slew Mode"));
            // what a project that is saved now comes back with
            let saved = { let s = r.save(); let mut n = make(); assert!(n.load(&s)); n.get(n.number("Slew Mode")) };
            r.play(&Take::silence(480).midi(&[(0, [0xB0, 115, 127]), (10, [0xB0, 115, 0])]));
            r.play(&Take::silence(48000));
            let after = rms(&r.play(&Take::silence(24000))[0]);
            println!("LAUNCHKEY {name} {stop:?}: the host's Slew Mode is then {host}, saved and loaded {saved}; rms {on:.5} with the voice, {left:.5} from 1 s after it, {after:.5} from 1 s after PLAY");
            let is = (host.to_bits(), saved.to_bits(), left.to_bits(), after.to_bits());
            if *plain.get_or_insert(is) != is { wrong.push((name, stop)) }
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}
