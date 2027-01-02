use super::*;
use std::sync::atomic::Ordering::Relaxed;
use synth_plugin::composer::Plan;

const SR: f32 = 48000.0;
const SONG: Plays = Plays { run: false, with_host: true, song: true, pattern: 1 };

struct Rig {
    c: Composer,
    p: Player,
    plays: Plays,
    tempo: f64,
    /// The host's position; none while it is stopped.
    beat: Option<f64>,
    /// Samples since the start.
    at: usize,
    block: usize,
    /// What the host's position is rounded to, in parts of a beat.
    parts: f64,
}
impl Rig {
    fn new(text: &str, plays: Plays) -> Self {
        let c = Composer::default();
        c.load(&Plan::parse(text).unwrap());
        Self { c, p: Player::default(), plays, tempo: 120.0, beat: Some(0.0), at: 0, block: 512, parts: 1e6 }
    }
    /// What happens in so many beats, each with its sample.
    fn run(&mut self, beats: f64) -> Vec<(usize, Event)> {
        let end = self.at + (beats * 60.0 / self.tempo * SR as f64).round() as usize;
        let mut all = Vec::new();
        while self.at < end {
            self.p.follow(&Transport { tempo: self.tempo, beat: self.beat.map(|b| (b * self.parts).round() / self.parts) });
            let n = self.block.min(end - self.at);
            if self.p.set(&self.plays, &self.c) { for track in 0..TRACKS { all.push((self.at, Event::Off { track })) } }
            for i in 0..n { self.p.next(&self.c, &self.plays, SR, &mut |e| all.push((self.at + i, e))) }
            self.at += n;
            if let Some(b) = &mut self.beat { *b += n as f64 * self.tempo / 60.0 / SR as f64 }
        }
        all
    }
}
fn ons(all: &[(usize, Event)]) -> Vec<(usize, usize, u8)> {
    all.iter().filter_map(|(at, e)| if let Event::On { track, key, .. } = e { Some((*at, *track, *key)) } else { None }).collect()
}
fn offs(all: &[(usize, Event)]) -> Vec<(usize, usize)> {
    all.iter().filter_map(|(at, e)| if let Event::Off { track } = e { Some((*at, *track)) } else { None }).collect()
}

/// Every slot of a bar sounds on its sample, whatever the tempo, the block and the rounding of the host's position.
#[test]
fn notes_are_on_their_samples() {
    let slots: String = (0..48).map(|s| format!(" {s}:{}:8:1", 36 + s)).collect();
    let mut worst = 0.0f64;
    for (time, size) in [("4/4", 2), ("2/4", 1), ("8/4", 4)] {
        for (tempo, block) in [(60.0, 64), (120.0, 512), (133.7, 480), (300.0, 1024)] {
            let mut r = Rig::new(&format!("1 {time} 3{slots}"), SONG);
            (r.tempo, r.block) = (tempo, block);
            let got = ons(&r.run(48.0 * size as f64 / 24.0));
            assert_eq!(got.len(), 48, "{time} at {tempo}");
            for (s, (at, track, key)) in got.into_iter().enumerate() {
                assert_eq!((track, key as usize), (2, 36 + s));
                worst = worst.max((at as f64 - (s * size) as f64 / 24.0 * 60.0 / tempo * SR as f64).abs());
            }
        }
    }
    println!("at most {worst:.2} samples off");
    assert!(worst <= 1.5);
}

/// Where a note ends right on a sample, it ends on that one with any block, though the host's position may be a hair before it.
#[test]
fn ends_are_on_their_samples() {
    for block in [1, 7, 32, 33, 480, 512] {
        let mut r = Rig::new("1 4/4 1 0:60:8:1 2:62:8:3 8:64:8:0 9:65:8:5", SONG);
        (r.block, r.parts) = (block, 1e9);
        // at 120 a beat is 24,000 samples and a slot 2,000. What happens at a sample is known one before
        let ends: Vec<usize> = offs(&r.run(2.0)).into_iter().map(|o| o.0 + 1).collect();
        assert_eq!(ends, [2_000, 10_000, 17_000, 28_000], "in blocks of {block}");
    }
}

#[test]
fn lengths_and_velocities() {
    // a quarter of the bar, one that the next cuts, the shortest, and one that goes over into the next bar
    let mut r = Rig::new("song 1 2; 1 1 0:60:8:12 24:62:4:24 30:64:1:0 2 47:40:8:12; 2 1 24:50:8:1", SONG);
    let all = r.run(8.0);
    let unit = SR as f64 / 24.0;
    let off = |t| offs(&all).into_iter().filter(|o| o.1 == t).map(|o| (o.0 as f64 / unit * 10.0).round() / 10.0).collect::<Vec<_>>();
    assert_eq!(off(0), [12.0, 30.5, 73.0]);
    assert_eq!(off(1), [59.0]);
    let velocities: Vec<f32> = all.iter().filter_map(|(_, e)| if let Event::On { velocity, .. } = e { Some(*velocity) } else { None }).collect();
    assert_eq!(velocities, [1.0, 0.5, 0.125, 1.0, 1.0]);
    // the shortest ends half a slot on
    let short = offs(&all)[1].0 as f64;
    assert!((short / unit - 30.5).abs() < 0.01, "{}", short / unit);
}

/// The song is where the host's is: from any bar, after a jump, round a cycle, and before the start.
#[test]
fn it_follows_the_host() {
    let text = "song A*2 3; A 1 2; 1 3/4 1 0:61:8:48; 2 1 0:62:8:48; 3 1 0:63:8:48";
    let mut r = Rig::new(text, SONG);
    assert_eq!(ons(&r.run(20.0)).iter().map(|n| (n.0 as f64 / 24000.0).round() as usize * 100 + n.2 as usize).collect::<Vec<_>>(), [61, 362, 761, 1062, 1463]);
    assert_eq!((r.p.place(), r.p.running()), (None, true), "the song is over");
    // from the middle of a bar, and a jump, which cuts what sounds
    r.beat = Some(4.0);
    assert!(ons(&r.run(2.0)).is_empty());
    r.beat = Some(10.0);
    let all = r.run(1.0);
    assert_eq!(ons(&all).iter().map(|n| n.2).collect::<Vec<_>>(), [62]);
    r.beat = Some(3.5);
    let all = r.run(0.5);
    assert_eq!((offs(&all).len(), ons(&all).len()), (1, 0));
    // a cycle of a bar
    let mut r = Rig::new("1 1 0:60:8:48 2 12:61:8:6", SONG);
    let mut n = 0;
    for _ in 0..3 { r.beat = Some(4.0); n += ons(&r.run(4.0)).len(); }
    assert_eq!(n, 6);
    // from anywhere to the start of a bar
    for i in 0..50 {
        r.beat = Some(4.0);
        assert_eq!(ons(&r.run(0.05 + i as f64 * 0.0037)).len(), 1, "{i}");
    }
    // count-in
    let mut r = Rig::new("1 1 0:60:8:48", SONG);
    r.beat = Some(-4.0);
    assert!(ons(&r.run(3.99)).is_empty() && ons(&r.run(0.1)).len() == 1);
    // the host stops, and what sounded with it
    r.beat = None;
    assert!(!offs(&r.run(0.1)).is_empty() && !r.p.running());
}

/// While the host is stopped it runs by itself, from the start, at the host's tempo.
#[test]
fn it_runs_alone() {
    let mut r = Rig::new("1 1 0:60:8:6; 2 2/4 1 0:62:8:6", Plays { run: true, with_host: false, song: false, pattern: 2 });
    r.beat = None;
    let got = ons(&r.run(6.0));
    assert_eq!(got.iter().map(|n| (n.0 as f64 / 48000.0).round()).collect::<Vec<_>>(), [0.0, 1.0, 2.0]);
    assert!(got[0].0 == 0 && got.iter().all(|n| n.2 == 62));
    r.plays.run = false;
    assert!(ons(&r.run(4.0)).is_empty());
    r.run(0.3);
    r.plays.run = true;
    let from = r.at;
    assert_eq!(ons(&r.run(1.0))[0].0, from);
    // the button works with the song too, on its grid
    r.plays.run = false;
    r.run(0.1);
    (r.beat, r.plays.run) = (Some(7.0), true);
    let from = r.at;
    let got = ons(&r.run(2.0));
    assert!((got[0].0 as i64 - from as i64 - 24000).abs() < 3);
}

#[test]
fn what_is_played_is_recorded() {
    let mut r = Rig::new("song 1 2; 2 3/4", SONG);
    r.c.record.store(true, Relaxed);
    r.c.grid.store(3, Relaxed);
    // a little late on the second beat, for a beat less a bit
    r.run(1.04);
    r.p.record(&r.c, &r.plays, 4, 60, 0.5);
    r.run(0.94);
    r.p.stop(&r.c, 60);
    assert_eq!(r.c.text(), "song 1 2; 1 5 12:60:4:11; 2 3/4");
    // a little early on the first of the next bar: it goes there, and isn't heard twice
    r.run(1.98);
    r.p.record(&r.c, &r.plays, 4, 62, 1.0);
    assert!(ons(&r.run(0.5)).is_empty());
    r.p.stop(&r.c, 62);
    assert_eq!(r.c.note(2, 4, 0), Some(Note { key: 62, vel: 8, dur: 6 }));
    // on the next pass it is
    r.beat = Some(4.0);
    assert_eq!(ons(&r.run(0.2)).len(), 1);
    // stopped with a key still down
    r.p.record(&r.c, &r.plays, 0, 40, 0.01);
    r.run(0.3);
    r.beat = None;
    r.run(0.1);
    let n = r.c.note(2, 0, 3).unwrap();
    assert!(n.key == 40 && n.vel == 1 && (3..=5).contains(&n.dur), "{n:?}");
    // just before the host cycles over the bar: it isn't heard twice, and is as long as it was played
    let mut one = Rig::new("", Plays { song: false, ..SONG });
    one.c.record.store(true, Relaxed);
    one.c.grid.store(3, Relaxed);
    one.run(3.95);
    one.p.record(&one.c, &one.plays, 0, 60, 1.0);
    one.run(0.05);
    one.beat = Some(0.0);
    assert!(ons(&one.run(1.0)).is_empty());
    one.p.stop(&one.c, 60);
    assert_eq!(one.c.note(1, 0, 0), Some(Note { key: 60, vel: 8, dur: 13 }));
    // nothing is recorded while nothing runs
    r.p.record(&r.c, &r.plays, 1, 40, 1.0);
    assert!((0..48).all(|s| r.c.note(2, 1, s).is_none()));
}
