//! The adversarial review of 1 January 2027: Mono-K78 Insert, played through CLAP.
use super::MonoK78Insert;
use review_host::{Counting, Rig, checks::*, taken};
use synth_plugin::Synth;

#[global_allocator]
static COUNTING: Counting = Counting;
fn make() -> Rig { Rig::new::<Synth<MonoK78Insert>>(taken) }
const CASES: &[(&str, Setup)] = &[
    ("as it opens", |_| {}),
    ("the track through the late filters, held open", |r| { r.set(&[("Filter Type", "Late"), ("VCO 1 Level", "0"), ("High-Pass Peak", "8")]); r.cables("button > gain, esp_amp > ext, esp_env > lp_freq") }),
    ("whistling, sample and hold", |r| { r.set(&[("Low-Pass Peak", "10"), ("Pitch Follow", "Hold"), ("Portamento", "4")]); r.cables("white > sh_in, mg_rect > clock, sh > freq, signal > ext") }),
];
const INSERT: Unit = Unit { name: "Mono-K78 Insert", make, cases: CASES, notes: &[], side: false };
review_host::checks!(INSERT);

use review_host::Take;
const SR: f64 = 48000.0;
#[test] fn patches_on_a_track() { INSERT.patches("monok78") }

/// The processor's own threshold decides whether a soft track plays it, if nothing before that does: just under and just over -80 dB with all knobs up.
#[test]
fn a_soft_track() {
    for level in [0.9e-4f32, 1.1e-4, 5e-4] {
        let mut r = make();
        r.set(&[("Signal Level", "10"), ("Threshold Level", "10")]);
        r.activate(SR);
        let y = r.play(&Take::new(&sine(SR, 1.5, 220.0, level)))[0].clone();
        println!("SOFT TRACK {level:e}: rms {:.4}", rms(&y[24000..]));
    }
}
/// Its note's end, with a long release, once the track is silent for longer than `REST_S`; and with a delay on EG 1.
#[test]
fn the_end_of_the_track() {
    for release in ["0.1", "10"] {
        let mut r = make();
        r.set(&[("EG 2 Release", release)]);
        r.activate(SR);
        r.play(&Take::new(&sine(SR, 1.0, 220.0, 0.3)));
        let y = r.play(&Take::silence(5 * 48000))[0].clone();
        println!("END release {release}: {:?}", y.chunks(24000).map(|c| (rms(c) * 1e4).round() / 1e4).collect::<Vec<_>>());
    }
}
/// The track plays it at its own pitch, at every rate and with either way of following.
#[test]
fn it_follows_the_track() {
    for follow in ["Count", "Hold"] {
        for sr in RATES {
            let mut row = String::new();
            for hz in [110.0, 220.0, 440.0] {
                let mut r = make();
                r.set(&[("Pitch Follow", follow)]);
                r.activate(sr);
                let y = r.play(&Take::new(&sine(sr, 3.0, hz, 0.2)))[0][sr as usize..].to_vec();
                // it is a fraction of a semitone off by its circuit, so look for the loudest near it
                let near = (-60..=60).map(|c| hz * (c as f64 * 5.0 / 1200.0).exp2()).max_by(|a, b| level_at(&y, sr, *a).total_cmp(&level_at(&y, sr, *b))).unwrap();
                row += &format!(" {hz}: {:+.0} ct", 1200.0 * (near / hz).log2());
            }
            println!("FOLLOWS {follow} at {sr}:{row}");
        }
    }
}

/// The same take twice with the host's reset between, as it opens with one pedal of the effects board on. F-1010's check goes round the board.
#[test]
fn a_reset_with_a_pedal_on() {
    let mut wrong = vec![];
    for pedal in ["none", "FX EQ", "FX Chorus", "FX Echo", "FX Reverb", "FX Phase", "FX Drive", "FX Compressor", "FX Pitch"] {
        let mut r = make();
        if pedal != "none" { r.set(&[(pedal, "On")]) }
        r.activate(SR);
        let t = Take::new(&voice(SR, 1.0));
        let a = both(&r.play(&t));
        r.reset();
        let silent = peak(&both(&r.play(&Take::silence(4800))));
        r.reset();
        let b = both(&r.play(&t));
        println!("PEDAL {pedal}: silent after a reset to {silent:.1e}; the take again off by {:.1e} of {:.2}", off(&a, &b).0, peak(&a));
        if (silent, off(&a, &b).0) != (0.0, 0.0) { wrong.push(pedal) }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}
/// The synth itself, which has no input: whatever the host left in the output buffer isn't heard.
#[test]
fn a_used_output_buffer() {
    let play = |dirt: f32| {
        let mut r = Rig::new::<Synth<super::MonoK78>>(taken);
        r.activate(SR);
        both(&r.play(&Take { main: None, dirt, ..Take::silence(48000) }.midi(&[(4800, [0x90, 48, 100]), (24000, [0x80, 48, 0])])))
    };
    let y = [0.0, 0.5].map(play);
    println!("INPUTS Mono-K78, which has none: peak {:.2}, off by {:.1e} with 0.5 in the output buffer", peak(&y[0]), off(&y[0], &y[1]).0);
    assert!(peak(&y[0]) > 0.01 && y[0] == y[1]);
}
