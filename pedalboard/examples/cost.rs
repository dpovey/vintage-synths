//! What boards cost: every block's time as a share of the time it has, with a guitar at full strength, on devices that don't exist.
//!   cargo run --release -p synth-pedalboard --example cost [SAMPLES IN A BLOCK [TIMES [BOARDS WITH THIS IN THEIR NAME]]]
//! Every board is played several times over. A block calculates the same each time, so its quickest time is its own, and the rest was another program's.
//! The slowest block is what crackles.

use synth_pedalboard::made_up::{MadeUp, Nature};
use synth_pedalboard::{levels::Level, pedals, rig::Rig, store::Store};

const USUAL: &[&str] = &["wahdu82", "drivepc79", "phasemx74", "chorusr82"];

/// The guitar of the demos, 16-bit mono at 48 kHz, with its loudest at 0.85 V.
fn guitar(name: &str) -> Vec<f32> {
    let b = std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../demo").join(name)).unwrap();
    let data = b.windows(4).position(|w| w == b"data").unwrap() + 8;
    let x: Vec<f32> = b[data..].as_chunks().0.iter().map(|s| i16::from_le_bytes(*s) as f32).collect();
    let top = x.iter().fold(0.0_f32, |m, x| m.max(x.abs()));
    x.iter().map(|x| x * 0.85 / top).collect()
}

fn main() {
    let frames: u32 = std::env::args().nth(1).map_or(64, |a| a.parse().unwrap());
    let times: usize = std::env::args().nth(2).map_or(7, |a| a.parse().unwrap());
    let only = std::env::args().nth(3).unwrap_or_default();
    let dir = std::env::temp_dir().join(format!("pedalboard-cost-{}", std::process::id()));
    println!("percent of one core, blocks of {frames} at 48 kHz          mean   1 in 100   1 in 1000   slowest");
    let hot: &[(&str, f32)] = &[("distortion", 1.0), ("sustain", 1.0), ("drive", 1.0), ("fuzz", 1.0), ("volume", 1.0)];
    let all: Vec<&str> = pedals::ALL.iter().map(|k| k.id).collect();
    let alone: Vec<(String, [&str; 1])> = pedals::ALL.iter().map(|k| (format!("{} alone", k.name()), [k.id])).collect();
    let off: Vec<(String, [&str; 1])> = pedals::ALL.iter().map(|k| (format!("{}, off", k.name()), [k.id])).collect();
    let boards = [
        ("nothing on the board", &[][..], &[][..], ""),
        ("wah, distortion, phaser, chorus", USUAL, &[], ""),
        ("the same, the distortion all the way up", USUAL, hot, ""),
        ("Drive-Pc79 into Phase-Se68", &["drivepc79", "phasese68"], &[], ""),
        ("the same, all the way up", &["drivepc79", "phasese68"], hot, ""),
        ("Phase-Se68 into Drive-Pc79, all the way up", &["phasese68", "drivepc79"], hot, ""),
        ("Fuzz-Eh70 into Phase-Se68, all the way up", &["fuzzeh70", "phasese68"], hot, ""),
        ("all of them", &all, &[], ""),
        ("all of them, all the way up", &all, hot, ""),
        ("all of them, off", &all, &[], "off"),
        ("all of them, hidden", &all, &[], "hidden"),
    ];
    for (name, board, set, state) in boards.into_iter().chain(alone.iter().map(|(n, k)| (n.as_str(), &k[..], &[][..], ""))).chain(off.iter().map(|(n, k)| (n.as_str(), &k[..], &[][..], "off"))) {
        if !name.contains(&only) { continue }
        let mut shares: Vec<f32> = Vec::new();
        for _ in 0..times {
            let world = MadeUp::new(vec![Nature::new("Box", 1, 2, 48000.0)]);
            let mut rig = Rig::new(Store::new(dir.clone()), Box::new(world.clone()));
            rig.hears_midi = false;
            rig.settings.frames = frames;
            rig.new_board();
            rig.choose(Some("box".into()), Some("box".into()));
            rig.sound(true);
            rig.choose_level(Level::Own(0.0));
            for id in board {
                let k = pedals::ALL.iter().find(|k| k.id == *id).expect("it is on the list");
                let id = rig.add(k, usize::MAX).unwrap();
                let i = rig.item(id).unwrap();
                if !i.is_on() { rig.step_on(id) }
                let i = rig.item(id).unwrap();
                for (knob, v) in set { if i.drawn.get(knob).is_some() { i.drawn.set(knob, *v) } }
                match state { "off" => rig.step_on(id), "hidden" => rig.hide(id), _ => {} }
            }
            let mut n = 0;
            for file in ["guitar-chords.wav", "guitar-lead.wav"] {
                let x = guitar(file);
                for (b, block) in x.as_chunks::<64>().0.chunks((frames / 64).max(1) as usize).enumerate() {
                    let block = block.as_flattened();
                    world.play(frames as usize, &mut |_, k| block.get(k).copied().unwrap_or(0.0));
                    let share = rig.link.load.take();
                    if b % 16 == 0 { rig.tick() }
                    // the first second has the changes in it
                    if b as u32 * frames <= 48000 { continue }
                    if n == shares.len() { shares.push(f32::MAX) }
                    shares[n] = shares[n].min(share * 100.0);
                    n += 1;
                }
            }
        }
        shares.sort_by(f32::total_cmp);
        let at = |part: f32| shares[((shares.len() - 1) as f32 * part) as usize];
        println!("{name:52} {:7.1} {:10.1} {:11.1} {:9.1}", shares.iter().sum::<f32>() / shares.len() as f32, at(0.99), at(0.999), at(1.0));
    }
    let _ = std::fs::remove_dir_all(&dir);
}
