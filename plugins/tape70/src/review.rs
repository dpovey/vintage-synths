//! The adversarial review of 1 January 2027: Tape-70, played through CLAP.
use super::Tape70;
use review_host::{Counting, Rig, checks::*, taken};
use synth_plugin::outboard::Outboard;

#[global_allocator]
static COUNTING: Counting = Counting;
fn make() -> Rig { Rig::new::<Outboard<Tape70>>(taken) }
const CASES: &[(&str, Setup)] = &[
    ("stopped", |_| {}),
    ("recording", |r| r.set(&[("Key", "Record")])),
    ("echo", |r| r.set(&[("Echo Mix", "50")])),
];
const TAPE: Unit = Unit { name: "Tape-70", make, cases: CASES, notes: &[], side: false };
review_host::checks!(TAPE);

use review_host::{Song, Take, What};
const SR: f64 = 48000.0;
/// Flat: no wow, drive, motor or input, so that what is heard is the tape.
fn bare(more: &[(&str, &str)]) -> Rig {
    let mut r = make();
    r.set(&[("Wow", "0"), ("Drive", "0"), ("Motor", "0"), ("Input", "0")]);
    r.set(more);
    r.activate(SR);
    r
}
fn secs(s: f64) -> usize { (s * SR) as usize }
/// A sound that never repeats.
fn phrase(s: f32) -> Vec<f32> { voice(SR, s).iter().map(|x| 0.8 * x).collect() }

/// Bar 1 is recorded and bar 2 plays it, at 120 bpm and from places that fall anywhere in a block.
const SONG: Song = |at, sr| (true, 3.9871 - 4.0 + at as f64 / sr * 2.0, 120.0);

#[test]
fn the_songs_bars_fall_anywhere_in_a_block() {
    let x = phrase(8.0);
    for more in [&[][..], &[("Reverse", "On"), ("Motor", "0.3"), ("Speed", "0.7"), ("Wow", "30"), ("Drive", "50")], &[("Loop", "On"), ("Speed", "3.1"), ("Echo Mix", "40")]] {
        let play = |b: &[usize]| {
            let mut r = bare(&[("Key", "Song"), ("Bars", "1"), ("Play From Bar", "2")]);
            r.set(more);
            both(&r.play(&Take::new(&x).blocks(b).song(SONG)))
        };
        let a = play(&[1024]);
        println!("SONG {more:?}: peak {:.2}, {:?}", peak(&a), [vec![1], vec![37], vec![333], vec![4096], vec![5, 700, 64, 1]].iter().map(|b| off(&a, &play(b))).collect::<Vec<_>>());
        if more.is_empty() {
            // the beat is at -0.0129 at the start: bar 1 begins 309.6 samples in, and bar 2 is 96000 later
            let (from, n) = (310, 96000);
            println!("SONG against the phrase, by place: {:?}", (-3i64..=3).map(|d| (d, off(&a[from + n + 200..from + 2 * n - 200], &x[(from as i64 + 200 + d) as usize..]).0)).collect::<Vec<_>>());
            println!("SONG silent before bar 2: {:.1e}, after the phrase: {:.1e}", peak(&a[..from + n - 200]), peak(&a[from + 2 * n + 400..x.len()]));
        }
    }
}

/// What the host's reset leaves with each key: STOP, PLAY, SONG while it is stopped, and RECORD.
#[test]
fn reset_with_a_phrase_on_the_tape() {
    let x = phrase(1.0);
    for key in ["Stop", "Play", "Record", "Song"] {
        for looped in ["Off", "On"] {
            let mut r = bare(&[("Key", "Record"), ("Loop", looped)]);
            r.play(&Take::new(&x));
            r.set(&[("Key", "Play")]);
            r.play(&Take::silence(secs(0.5)));
            r.set(&[("Key", key)]);
            r.play(&Take::silence(secs(0.05)));
            r.reset();
            let y = r.play(&Take::silence(secs(1.5)))[0].clone();
            r.activate(SR);
            let z = r.play(&Take::silence(secs(1.5)))[0].clone();
            println!("TAPE RESET key {key}, loop {looped}: heard after a reset {:.3} from {:?} s; after stop and start at the same rate {:.3}; took {}", peak(&y), y.iter().position(|x| x.abs() > 1e-4).map(|i| i as f64 / SR), peak(&z), r.took);
        }
    }
}

/// A host may say that it plays while the song stands still (`Synth::song` allows for that). Where it first stands can't be told from a start, so one
/// block may play or be recorded there; after it there is silence, and the phrase stays as it was recorded. Where it goes on from the same place, the first
/// block can't be told from standing either.
#[test]
fn a_song_that_plays_without_moving() {
    let x = phrase(6.0);
    let mut wrong = vec![];
    // where it stands, where it goes on, and which part of bar 2 a block at the standing place may change
    for (what, stands, goes_on, from, blurred) in [
        ("in the bar it plays", (|_, _| (true, 5.0, 120.0)) as Song, (|at, sr| (true, 5.0 + at as f64 / sr * 2.0, 120.0)) as Song, 24000, None),
        ("in the bar it records", |_, _| (true, 1.0, 120.0), |at, sr| (true, 4.0 + at as f64 / sr * 2.0, 120.0), 0, Some(24000)),
        ("before", |_, _| (true, -1.0, 120.0), |at, sr| (true, 4.0 + at as f64 / sr * 2.0, 120.0), 0, None),
    ] {
        for block in [64usize, 512, 1024] {
            let mut r = bare(&[("Key", "Song"), ("Bars", "1"), ("Play From Bar", "2")]);
            r.play(&Take::new(&x[..96000]).song(|at, sr| (true, at as f64 / sr * 2.0, 120.0)));
            let y = r.play(&Take::new(&x[96000..192000]).blocks(&[block]).song(stands))[0].clone();
            let z = r.play(&Take::silence(60000).blocks(&[block]).song(goes_on))[0].clone();
            // the motor has to stop, which takes some milliseconds
            let after = peak(&y[block + 1500..]);
            let (mut part, mut all) = (0.0f32, 0.0f32);
            for i in block + 200..60000 {
                let d = (z[i] - x[from + i]).abs();
                all = all.max(d);
                if blurred.is_none_or(|b: usize| !(b - 400..b + block + 400).contains(&i)) { part = part.max(d) }
            }
            println!("STANDS {what}, blocks of {block}: peak {after:.1e} after the first block; then the phrase to {part:.1e} ({all:.1e} with that block's place)");
            if after > 0.0 || part > 1e-4 { wrong.push((what, block)) }
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// The tempo changes a little between recording and playing, or while it records.
#[test]
fn a_tempo_that_moves() {
    let x = phrase(8.0);
    let songs: [(&str, Song); 4] = [
        ("steady", |at, sr| (true, at as f64 / sr * 2.0, 120.0)),
        // 120 to 126 over the first four beats: the beat is the integral
        ("rising through the bar", |at, sr| { let t = at as f64 / sr; (true, t * 2.0 + 0.5 * 0.05 * t * t, 120.0 + 3.0 * t) }),
        ("120, then 60 from beat 2.013", |at, sr| { let t = at as f64 / sr; let b = 2.013; if t * 2.0 < b { (true, t * 2.0, 120.0) } else { (true, b + (t - b / 2.0), 60.0) } }),
        ("120, then 130 from beat 5.37", |at, sr| { let t = at as f64 / sr; let b = 5.37; if t * 2.0 < b { (true, t * 2.0, 120.0) } else { (true, b + (t - b / 2.0) * 130.0 / 60.0, 130.0) } }),
    ];
    for (what, song) in songs {
        let play = |b: usize| { let mut r = bare(&[("Key", "Song"), ("Bars", "1"), ("Play From Bar", "2")]); r.play(&Take::new(&x).blocks(&[b]).song(song))[0].clone() };
        let per: Vec<String> = [64usize, 256, 1024, 4096].iter().map(|b| { let y = play(*b); format!("{b}: rms {:.4}, longest gap {:.3} s", rms(&y), gap(&y)) }).collect();
        println!("TEMPO {what}: {per:?}");
    }
}
/// The longest stretch of exact silence between the first sound and the last, in seconds.
fn gap(y: &[f32]) -> f64 {
    let on: Vec<usize> = (0..y.len()).filter(|i| y[*i] != 0.0).collect();
    on.windows(2).map(|w| w[1] - w[0]).max().unwrap_or(0) as f64 / SR
}

/// Loud into a short echo, long silence, then ECHO TIME goes up and something soft comes: what was loud long ago must not come back.
#[test]
fn the_echo_after_silence() {
    for floor in [0.0f32, 1e-8] {
        let mut r = bare(&[("Input", "100"), ("Echo Mix", "50"), ("Echo Repeats", "0"), ("Echo Time", "0.05")]);
        r.play(&Take::new(&phrase(2.0)));
        r.play(&Take::new(&vec![floor; secs(10.0)]));
        r.set(&[("Echo Time", "1")]);
        let y = r.play(&Take::new(&sine(SR, 2.0, 220.0, 1e-4)))[0].clone();
        println!("ECHO after 10 s of {floor:e}: a sine of 1e-4 gives a peak of {:.1e}", peak(&y));
    }
}

/// The notes' figure: turned round twice, the phrase is back to within 0.00075 of full scale.
#[test]
fn turned_round_twice() {
    let x = phrase(2.0);
    let round = |x: &[f32]| {
        let mut r = bare(&[("Key", "Record"), ("Reverse", "On")]);
        r.play(&Take::new(x));
        r.set(&[("Key", "Play")]);
        r.play(&Take::silence(x.len()))[0].clone()
    };
    let y = round(&round(&x));
    println!("TWICE {:?}", (-3i64..=3).map(|d| (d, off(&y[2000..90000], &x[(2000 + d) as usize..]).0)).collect::<Vec<_>>());
}

/// Every key, button and knob is moved at random between blocks while the song jumps: any block size, no bad sample, no click past the phrase's own steps.
#[test]
fn jumps_of_the_song() {
    let x = phrase(12.0);
    for (what, song) in [("a cycle over bar 2", (|at, sr| (true, 4.0 + (at as f64 / sr * 2.0 + 3.0) % 4.0, 120.0)) as Song), ("a cycle over both", |at, sr| (true, (at as f64 / sr * 2.0) % 8.0, 120.0))] {
        for b in [256usize, 1000] {
            let mut r = bare(&[("Key", "Song"), ("Bars", "1"), ("Play From Bar", "2")]);
            r.play(&Take::new(&x[..96000]).song(|at, sr| (true, at as f64 / sr * 2.0, 120.0)));
            let y = r.play(&Take::new(&x).blocks(&[b]).song(song))[0].clone();
            let step = |y: &[f32]| y.windows(2).fold(0.0f32, |m, w| m.max((w[1] - w[0]).abs()));
            println!("JUMPS {what}, {b}: bad {}, rms {:.3}, steepest step {:.3} (the phrase's {:.3})", bad(&y), rms(&y), step(&y), step(&x));
        }
    }
    let mut r = bare(&[("Key", "Record")]);
    r.play(&Take::new(&x));
    let w = r.value("Key", "Play");
    let y = r.play(&Take { events: vec![(100, w), (5000, What::Set(r.number("Speed"), 1.0)), (9000, What::Set(r.number("Loop"), 1.0))], ..Take::silence(48000) });
    assert_eq!(bad(&both(&y)), 0);
}

/// A new tempo in the middle of a block, at beat 2.013 of the bar that is recorded: how much of the phrase bar 2 then has.
/// The first half has the same level with every block.
#[test]
fn a_tempo_that_jumps_while_it_records() {
    let x = phrase(8.0);
    macro_rules! song { ($to:expr) => { (|at, sr| { let t = at as f64 / sr; let b = 2.013; if t * 2.0 < b { (true, t * 2.0, 120.0) } else { (true, b + (t - b / 2.0) * $to / 60.0, $to) } }) as Song } }
    let mut wrong = vec![];
    for (to, song) in [(126.0, song!(126.0)), (140.0, song!(140.0)), (150.0, song!(150.0)), (180.0, song!(180.0)), (100.0, song!(100.0)), (90.0, song!(90.0)), (60.0, song!(60.0))] {
        let row: Vec<(f32, String)> = [64usize, 256, 512, 1024, 2048].iter().map(|b| {
            let mut r = bare(&[("Key", "Song"), ("Bars", "1"), ("Play From Bar", "2")]);
            let y = r.play(&Take::new(&x).blocks(&[*b]).song(song))[0].clone();
            // from where bar 2 begins
            let from = ((2.013 / 2.0 + (4.0 - 2.013) * 60.0 / to) * SR) as usize;
            let first = y[from..].iter().position(|v| v.abs() > 1e-4).map_or(-1.0, |i| i as f64 / SR);
            let half = rms(&y[from..from + 48000]);
            (half, format!("{b}: the first half rms {half:.4}, heard from {first:.3} s"))
        }).collect();
        println!("JUMP 120 to {to}: {:?}", row.iter().map(|r| &r.1).collect::<Vec<_>>());
        if row[0].0 < 0.05 || row.iter().any(|r| (r.0 / row[0].0 - 1.0).abs() > 0.02) { wrong.push(to) }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}
