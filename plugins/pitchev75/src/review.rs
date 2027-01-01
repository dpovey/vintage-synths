//! The adversarial review of 1 January 2027: Pitch-Ev75, played through CLAP.
use super::PitchEv75;
use review_host::{Counting, Rig, checks::*, taken};
use synth_plugin::outboard::Outboard;

#[global_allocator]
static COUNTING: Counting = Counting;
fn make() -> Rig { Rig::new::<Outboard<PitchEv75>>(taken) }
const CASES: &[(&str, Setup)] = &[
    ("as it opens", |_| {}),
    ("1975, 98 %, anti-feedback", |r| r.set(&[("Left Feedback", "98"), ("Right Feedback", "98"), ("Left Pitch Select", "Anti-Feedback"), ("Right Pitch Select", "+7 st"), ("Left Added Delay", "60")])),
    ("clean, 110 %, linked", |r| r.set(&[("Sound", "Clean"), ("Link", "On"), ("Left Feedback", "110"), ("Left Added Delay", "112.5"), ("Left Fine Delay", "5")])),
    ("clean, shimmer", |r| r.set(&[("Sound", "Clean"), ("Left Feedback", "84"), ("Right Feedback", "88"), ("Left Manual Pitch", "-3"), ("Right Manual Pitch", "14"), ("Left Added Delay", "90"), ("Right Added Delay", "60")])),
];
const PITCH: Unit = Unit { name: "Pitch-Ev75", make, cases: CASES, notes: &[], side: false };
review_host::checks!(PITCH);

use review_host::{Take, What};
const SR: f64 = 48000.0;

/// F-515: one pass is true within 0.1 cent.
#[test]
fn the_pitch_is_true() {
    for sound in ["1975", "Clean"] {
        for sr in RATES {
            let mut row = String::new();
            for cents in [-1200.0f64, -9.0, 3.0, 702.0] {
                let mut r = make();
                r.set(&[("Sound", sound), ("Dry", "0"), ("Wet", "100"), ("Left Manual Pitch", &cents.to_string())]);
                r.activate(sr);
                let want = 440.0 * (cents / 1200.0).exp2();
                let y = r.play(&Take::new(&sine(sr, 6.0, 440.0, 0.3)))[0][sr as usize / 2..].to_vec();
                row += &format!(" {cents:+}: {:+.3}", 1200.0 * (frequency(&y, sr, want) / want).log2());
            }
            println!("PITCH {sound} at {sr}, cents off:{row}");
        }
    }
}
/// What the host is told of the tail against what is left then.
#[test]
fn the_tail_it_tells() {
    for sound in ["1975", "Clean"] {
        for (fb, delay) in [("60", "0"), ("84", "60"), ("98", "112.5")] {
            let mut r = make();
            r.set(&[("Sound", sound), ("Dry", "0"), ("Wet", "100"), ("Left Feedback", fb), ("Right Feedback", fb), ("Left Added Delay", delay), ("Right Added Delay", delay)]);
            r.activate(SR);
            let on = rms(&r.play(&Take::new(&voice(SR, 2.0)))[0][48000..]);
            let f: f32 = fb.parse::<f32>().unwrap() / 100.0;
            let told = (1.0 + 0.001f32.ln() / f.ln()) * (delay.parse::<f32>().unwrap() / 1e3 + 2.0 * 1024.0 / 33500.0);
            r.play(&Take::silence((told as f64 * SR) as usize));
            let y = r.play(&Take::silence(9600))[0].clone();
            println!("TAIL {sound}, {fb} %, {delay} ms: {:.1} dB after the {told:.2} s it tells", db((rms(&y) / on) as f64));
        }
    }
}
/// Automation in the middle of a sine: the steepest step against the sine's own, for every switch and knob.
#[test]
fn nothing_clicks() {
    for sound in ["1975", "Clean"] {
        let mut worst = vec![];
        let n = make().params.len();
        for i in 0..n {
            let mut r = make();
            r.set(&[("Sound", sound), ("Left Feedback", "50"), ("Right Feedback", "50")]);
            r.activate(SR);
            let p = r.params[i].clone();
            let mut t = Take::new(&sine(SR, 2.0, 220.0, 0.3)).blocks(&[512]);
            t.events = (1..8).map(|k| (k * 11000, What::Set(i, if k % 2 == 1 { p.max } else { p.min }))).collect();
            let y = both(&r.play(&t));
            // a second difference shows a jump that a loud low sound hides
            let bend = |y: &[f32]| y.windows(3).fold(0.0f32, |m, w| m.max((w[2] - 2.0 * w[1] + w[0]).abs()));
            worst.push((bend(&y[..96000]).max(bend(&y[96000..])), p.name));
        }
        worst.sort_by(|a, b| b.0.total_cmp(&a.0));
        println!("CLICKS {sound}: {:?}", worst);
    }
}

/// The strongest partial of a steady sine, against what the pitch is set to. F-515 is measured with sines that turn a whole number of times in a splice; here one that does and two that don't,
/// whose strongest partial is some other one (F-1437).
#[test]
fn the_strongest_partial() {
    for (sound, fits) in [("1975", 12.0 * 33500.0 / 1024.0), ("Clean", 400.0)] {
        for hz in [fits, 440.0, 220.0] {
            let mut row = String::new();
            for cents in [-1200.0f64, -9.0, 702.0] {
                let mut r = make();
                r.set(&[("Sound", sound), ("Dry", "0"), ("Wet", "100"), ("Left Manual Pitch", &cents.to_string())]);
                r.activate(SR);
                let want = hz * (cents / 1200.0).exp2();
                let y = r.play(&Take::new(&sine(SR, 3.0, hz, 0.3)))[0][24000..].to_vec();
                let (mut best, mut at) = (0.0, 0.0);
                for c in -300..=300 {
                    let l = level_at(&y, SR, want * (c as f64 / 1200.0).exp2());
                    if l > best { (best, at) = (l, c as f64) }
                }
                if hz == fits { assert!(at.abs() <= 1.0, "{sound} {cents}") }
                row += &format!(" {cents:+}: {at:+} ct at {:.1} dB,", db(best / 0.3));
            }
            println!("PARTIAL {sound}, {hz:.1} Hz:{row}");
        }
    }
}
/// Small moves of the pitch, as one shimmers it, without feedback: there is no partial far above the sine to hide behind.
#[test]
fn small_moves_of_the_pitch() {
    for sound in ["1975", "Clean"] {
        let run = |moves: &[(usize, f64)]| {
            let mut r = make();
            r.set(&[("Sound", sound), ("Dry", "0"), ("Wet", "100"), ("Left Feedback", "0"), ("Right Feedback", "0")]);
            r.activate(SR);
            let i = r.number("Left Manual Pitch");
            let mut t = Take::new(&sine(SR, 2.0, 220.0, 0.3)).blocks(&[512]);
            t.events = moves.iter().map(|(at, v)| (*at, What::Set(i, *v))).collect();
            let y = r.play(&t)[0][4800..].to_vec();
            y.windows(3).fold(0.0f32, |m, w| m.max((w[2] - 2.0 * w[1] + w[0]).abs()))
        };
        let moves = |by: f64| (1..8).map(|k| (k * 11000, if k % 2 == 1 { by } else { -by })).collect::<Vec<_>>();
        println!("MOVES {sound}: still {:.5}, by 18 cents {:.5}, by 200 {:.5}, by two octaves {:.5}", run(&[]), run(&moves(9.0)), run(&moves(100.0)), run(&moves(1200.0)));
    }
}
