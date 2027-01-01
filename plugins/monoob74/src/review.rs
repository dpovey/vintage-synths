//! What every plug-in has to stand, played through CLAP: rates, blocks, odd input, the host's reset, its state, and all its patches.
use super::MonoOb74;
use review_host::{Counting, Rig, checks::*, taken};
use synth_plugin::Synth;

#[global_allocator]
static COUNTING: Counting = Counting;
fn make() -> Rig { Rig::new::<Synth<MonoOb74>>(taken) }
/// The wheels begin and end at rest, as the host's reset leaves them where the player has them.
const NOTES: &[(f32, [u8; 3])] = &[(0.0, [0xB0, 1, 0]), (0.0, [0xE0, 0, 64]), (0.0, [0x90, 48, 100]), (0.0113, [0x90, 55, 90]), (0.3, [0xB0, 1, 60]), (0.40007, [0xE0, 0, 90]), (0.7, [0x80, 48, 0]), (0.70011, [0x90, 60, 90]), (0.97, [0xB0, 1, 0]), (0.97, [0xE0, 0, 64])];
const CASES: &[(&str, Setup)] = &[
    ("as it opens", |_| {}),
    ("resonant, a long release, glide", |r| r.set(&[("VCF Resonance", "10"), ("Env 1 Decay", "7"), ("Env 2 Decay", "7"), ("Glide", "0.3"), ("Drift", "10"), ("Sync", "On"), ("VCO 2 Level", "-10")])),
    ("four, the filter moved by noise", |r| r.set(&[("Voices", "4"), ("EXT Input", "Noise"), ("VCF Mod Source", "EXT"), ("VCF Modulation", "5"), ("VCA", "On")])),
];
const KEYS: Unit = Unit { name: "Mono-Ob74", make, cases: CASES, notes: NOTES, side: false };
// not all of `checks!`: a synth has no inputs to leave out
#[test] fn rates() { KEYS.rates() }
#[test] fn abuse_1() { KEYS.abuse(0x1234567) }
#[test] fn abuse_2() { KEYS.abuse(0x7654321) }
#[test] fn bad_input() { KEYS.bad_input() }
#[test] fn reset() { KEYS.reset() }
#[test] fn rate_and_back() { KEYS.rate_and_back() }
#[test] fn state() { KEYS.state() }
/// The oscillators wander by chance, once a run; without that, how long the host's blocks are changes nothing but the noise's trace.
#[test]
fn blocks() {
    let play = |b: &[usize]| {
        let mut r = make();
        r.set(&[("Drift", "0")]);
        r.activate(48000.0);
        both(&r.play(&KEYS.take(48000.0, 1.5).blocks(b)))
    };
    let a = play(&[1024]);
    for b in [vec![1], vec![37], vec![333], vec![4096], vec![5, 700, 64, 1]] {
        let d = off(&a, &play(&b)).0 / peak(&a);
        println!("BLOCKS {b:?}: off by {d:.1e} of the peak");
        assert!(d < 0.01);
    }
}
#[test] fn patches() { KEYS.patches("monoob74") }
