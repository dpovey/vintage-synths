use super::*;
use crate::kit::Knob;
use Channel::*;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::f64::consts::TAU;
use synth_dsp::rhythm::Vary;

const SR: f32 = 48000.0;

thread_local!(static COUNT: Cell<usize> = const { Cell::new(0) });
struct Counting;
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let _ = COUNT.try_with(|c| c.set(c.get() + 1));
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        let _ = COUNT.try_with(|c| c.set(c.get() + 1));
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static A: Counting = Counting;

/// Every knob in the middle but the levels, which are up; nothing in the patterns, and an output for each channel.
fn patch() -> Patch {
    let half = Knob::new(0.5);
    Patch {
        sound: Sound {
            level: [Knob::new(1.0); CHANNELS], bass_tone: Knob::reversed(0.5), bass_decay: half, snare_tone: half, snappy: half, tuning: [half; 3],
            cymbal_tone: half, cymbal_decay: half, open_decay: half, ..Default::default()
        },
        accent: 1.0, volume: 1.0, tempo: 120.0, run: false, with_song: false, fill: false,
        rhythm: Rhythm { len: 16, beats: 0.25, vary: Vary::A, every: 0 },
        rows: [[0; ROWS]; PARTS], apart: true, fine: false,
    }
}
fn set(p: &mut Patch, part: Part, c: Channel, steps: &[usize]) {
    p.rows[part as usize][1 + c as usize] = steps.iter().fold(0, |r, s| r | 1 << s);
}
struct Heard {
    mix: Vec<f32>,
    /// In volts at the channel's own output.
    parts: Vec<Vec<f32>>,
}
/// Renders in blocks as the wrapper does, telling it before each where the song is.
fn render(v: &mut Voice, p: &Patch, samples: usize, block: usize, beat: impl Fn(usize) -> Option<f64>) -> Heard {
    let mut h = Heard { mix: vec![0.0; samples], parts: vec![vec![0.0; samples]; CHANNELS] };
    let mut r = vec![0.0; block];
    let mut from = 0;
    while from < samples {
        let n = block.min(samples - from);
        v.transport(&Transport { tempo: 120.0, beat: beat(from) });
        v.render(p, &mut h.mix[from..from + n], &mut r[..n]);
        for (c, to) in h.parts.iter_mut().enumerate() {
            for (to, x) in to[from..from + n].iter_mut().zip(&v.part(c)[..n]) { *to = x * RAIL / MIX[c] }
        }
        from += n;
    }
    assert!(h.mix.iter().chain(h.parts.iter().flatten()).all(|x| x.is_finite()));
    h
}
fn run(v: &mut Voice, p: &Patch, secs: f32) -> Heard {
    render(v, p, (secs * SR) as usize, 32, |_| None)
}
fn song(from: f64) -> impl Fn(usize) -> Option<f64> { move |i| Some(from + i as f64 / 24000.0) }
/// One stroke of a key, as its channel gives it.
fn stroke(key: u8, velocity: f32, p: &Patch, secs: f32) -> Vec<f32> {
    let mut v = Voice::new(SR);
    v.note_on(key, velocity, p);
    run(&mut v, p, secs).parts.swap_remove(struck(key).unwrap().0 as usize)
}
fn peak(x: &[f32]) -> f32 { x.iter().fold(0.0, |a, x| a.max(x.abs())) }
fn ms(x: &[f32], from: f32, to: f32) -> &[f32] { &x[(from * 48.0) as usize..(to * 48.0) as usize] }
/// Milliseconds until it stays under a tenth of its peak.
fn decay(x: &[f32]) -> f32 {
    let p = peak(x);
    x.iter().rposition(|x| x.abs() > 0.1 * p).unwrap() as f32 / 48.0
}
/// By its zero crossings, which are taken between samples.
fn pitch(x: &[f32]) -> f32 {
    let z: Vec<f32> = (1..x.len()).filter(|i| x[i - 1] < 0.0 && x[*i] >= 0.0).map(|i| i as f32 - x[i] / (x[i] - x[i - 1])).collect();
    (z.len() - 1) as f32 * SR / (z[z.len() - 1] - z[0])
}
fn level(x: &[f32], hz: f64) -> f64 {
    let n = x.len() as f64;
    let (re, im) = x.iter().enumerate().fold((0.0, 0.0), |(re, im), (i, v)| {
        let a = TAU * hz * i as f64 / SR as f64;
        let w = *v as f64 * (1.0 - (TAU * i as f64 / n).cos());
        (re + w * a.cos(), im + w * a.sin())
    });
    2.0 * re.hypot(im) / n
}
const PLAIN_STEP: f32 = MIDDLE;

/// Where a bridged T rings: `r` across it, `leg` to ground, and its capacitors in microfarads.
fn rings(r: f64, leg: f64, a: f64, b: f64) -> f32 {
    (1e6 / (TAU * (r * leg * a * b).sqrt())) as f32
}

#[test]
fn drums_ring_where_their_parts_say() {
    let p = patch();
    let near = |got: f32, want: f32, name: &str| assert!((got / want - 1.0).abs() < 0.04, "{name}: {got} Hz for {want}");
    let beside = |a: f64, b: f64| a * b / (a + b);
    near(pitch(ms(&stroke(36, PLAIN_STEP, &p, 1.0), 150.0, 500.0)), rings(1e6, beside(53.8e3, beside(470e3, 1e6)), 0.015, 0.015), "bass drum");
    for t in [0.0, 0.5, 1.0] {
        let mut p = p;
        p.sound.tuning = [Knob::new(t); 3];
        let leg = 1000.0 + 500.0 * (1.0 - t as f64);
        // the toms with both of their pairs of capacitors, the congas with the smaller ones alone
        for (key, name, a, b) in [
            (43, "low tom", 0.056, 0.059), (45, "mid tom", 0.0352, 0.039), (48, "hi tom", 0.027, 0.0276),
            (64, "low conga", 0.056, 0.012), (63, "mid conga", 0.027, 0.012), (62, "hi conga", 0.027, 0.0056),
        ] {
            let late = if key < 50 { (100.0, 200.0) } else { (40.0, 90.0) };
            near(pitch(ms(&stroke(key, PLAIN_STEP, &p, 0.3), late.0, late.1)), rings(820e3, leg, a, b), name);
        }
    }
    near(pitch(ms(&stroke(75, PLAIN_STEP, &p, 0.1), 5.0, 20.0)), rings(820e3, 1e3, 0.00227, 0.00227), "claves");
    // the two of the cowbell and of the snare drum, by their share of the sound
    let bell = stroke(56, PLAIN_STEP, &p, 0.2);
    let beside_it = |hz: f64| level(ms(&bell, 0.0, 80.0), hz);
    for hz in [540.0, 800.0] { assert!(beside_it(hz) > 5.0 * beside_it(hz + 70.0).max(beside_it(hz - 70.0)), "{hz}") }
    let mut dry = p;
    dry.sound.snappy = Knob::new(0.0);
    let two = [rings(820e3, 680.0, 0.056, 0.027), rings(1e6, 2.2e3, 0.0068, 0.015)];
    let shares = [0.0, 1.0].map(|tone| {
        dry.sound.snare_tone = Knob::new(tone);
        let x = stroke(38, PLAIN_STEP, &dry, 0.2);
        two.map(|hz| {
            let at = |hz: i32| level(ms(&x, 0.0, 80.0), hz as f64);
            let top = ((hz * 0.8) as i32..(hz * 1.2) as i32).step_by(2).max_by(|a, b| at(*a).total_cmp(&at(*b))).unwrap();
            near(top as f32, hz, "snare drum");
            at(top)
        })
    });
    assert!(shares[1][1] / shares[1][0] > 3.0 * shares[0][1] / shares[0][0], "TONE leans to the higher: {shares:?}");
}

/// The service notes give the time to a tenth and the volts from peak to peak at each output, for a typical unit read off a scope.
#[test]
fn sounds_last_as_long_as_the_service_notes_say_and_are_as_loud() {
    let table = [
        (36, 300.0, 3.5), (38, 60.0, 3.0), (43, 200.0, 3.5), (45, 130.0, 3.0), (48, 100.0, 3.5), (64, 180.0, 3.5), (63, 100.0, 3.0), (62, 80.0, 3.5),
        (37, 10.0, 3.0), (75, 25.0, 2.5), (39, 100.0, 6.0), (70, 30.0, 3.0), (46, 450.0, 3.5), (42, 50.0, 3.0), (49, 800.0, 3.5), (56, 50.0, 3.5),
    ];
    for (key, long, volts) in table {
        let x = stroke(key, PLAIN_STEP, &patch(), 3.0);
        let (lo, hi) = x.iter().fold((0.0f32, 0.0f32), |(a, b), x| (a.min(*x), b.max(*x)));
        // the cymbal fades in two parts and the cowbell in two, so a tenth is met far apart for a small difference in level
        let slack = if key == 49 || key == 56 { 2.8 } else { 1.8 };
        let d = decay(&x);
        println!("key {key}: {d:.0} ms for {long}, {:.2} V for {volts}", hi - lo);
        assert!(d < slack * long && d > long / slack, "key {key}: {d} ms for {long}");
        assert!((0.6..2.0).contains(&((hi - lo) / volts)), "key {key}: {} V for {volts}", hi - lo);
    }
    // the ends of the knobs that set it
    let ends = |key, set: fn(&mut Sound, Knob)| [0.0, 1.0].map(|k| { let mut p = patch(); set(&mut p.sound, Knob::new(k)); decay(&stroke(key, PLAIN_STEP, &p, 3.0)) });
    let [short, long] = ends(36, |s, k| s.bass_decay = k);
    println!("bass drum's knob: {short:.0} to {long:.0} ms");
    assert!((30.0..75.0).contains(&short) && (700.0..1400.0).contains(&long), "bass drum {short} {long}");
    let [short, long] = ends(46, |s, k| s.open_decay = k);
    println!("open hi-hat's knob: {short:.0} to {long:.0} ms");
    assert!((70.0..120.0).contains(&short) && (500.0..750.0).contains(&long), "open hi-hat {short} {long}");
    let [short, long] = ends(49, |s, k| s.cymbal_decay = k);
    println!("cymbal's knob: {short:.0} to {long:.0} ms");
    assert!(short < 400.0 && long > 2.0 * short, "cymbal {short} {long}");
}

/// Milliseconds until 20 of them hold a tenth of what the loudest 20 do, as scripts/against_recording.py measures recordings.
fn faded(x: &[f32]) -> f32 {
    let loud: Vec<f32> = x.windows(960).step_by(24).map(|w| w.iter().map(|x| x * x).sum::<f32>().sqrt()).collect();
    let (top, most) = loud.iter().enumerate().fold((0, 0.0), |a, (i, l)| if *l > a.1 { (i, *l) } else { a });
    loud[top..].iter().position(|l| *l < 0.1 * most).unwrap() as f32 * 0.5
}

/// Against three recorded units: 172 to 186 and 327 to 340 Hz, and 40 and 48 to 50 ms for the hi-hat (notes/recordings.md).
#[test]
fn snare_drum_and_closed_hi_hat_are_as_in_recorded_units() {
    let [low, high] = [(0.0, 170.0..186.0), (1.0, 327.0..340.0)].map(|(tone, want)| {
        let mut p = patch();
        (p.sound.snappy, p.sound.snare_tone) = (Knob::new(0.0), Knob::new(tone));
        let x = stroke(38, PLAIN_STEP, &p, 0.3);
        let at = |hz: &i32| level(ms(&x, 0.0, 80.0), *hz as f64);
        let hz = (100..700).step_by(2).max_by(|a, b| at(a).total_cmp(&at(b))).unwrap() as f32;
        assert!(want.contains(&hz), "TONE at {tone}: {hz} Hz");
        faded(&x)
    });
    // his unit's take 64 and 29
    assert!((55.0..75.0).contains(&low) && (24.0..36.0).contains(&high), "{low} {high}");
    let hat = faded(&stroke(42, PLAIN_STEP, &patch(), 0.3));
    // 40 in his unit, 48 to 50 in an early one, whose C63 is an electrolytic as well
    assert!((38.0..50.0).contains(&hat), "{hat}");
}

/// From 2 to 8 kHz against the tones, over five settings of TONE, from 5 to 25, 70 to 110 and 120 to 200 ms, beside one unit's (notes/recordings.md).
#[test]
fn the_snare_drums_wires_are_as_loud_and_ring_as_long_as_in_a_recorded_unit() {
    let sum = |x: &[f32], lo: usize, hi: usize, by: usize| (lo..hi).step_by(by).map(|hz| level(x, hz as f64).powi(2)).sum::<f64>();
    for (at, want, slack) in [(0.25, [-17.4, -35.3, -45.1], [2.5, 3.5, 3.5]), (0.5, [4.8, -17.6, -34.0], [2.0, 2.0, 3.5]), (0.75, [10.2, -10.3, -28.4], [2.0, 2.0, 2.5]), (1.0, [13.3, -6.3, -25.8], [2.5, 2.0, 2.5])] {
        let mut got = [0.0; 3];
        for tone in [0.0, 0.25, 0.5, 0.75, 1.0] {
            let mut p = patch();
            (p.sound.snappy, p.sound.snare_tone) = (Knob::new(at), Knob::new(tone));
            // on one voice, as the noise goes on from stroke to stroke
            let mut v = Voice::new(SR);
            for _ in 0..4 {
                v.note_on(38, PLAIN_STEP, &p);
                let x = run(&mut v, &p, 0.4).parts.swap_remove(Snare as usize);
                let tones = sum(ms(&x, 0.0, 80.0), 100, 450, 10);
                let wires = [sum(ms(&x, 5.0, 25.0), 2000, 8000, 50), sum(ms(&x, 70.0, 110.0), 2000, 8000, 25), sum(ms(&x, 120.0, 200.0), 2000, 8000, 12)];
                for (got, y) in got.iter_mut().zip(wires) { *got += y / tones / 20.0 }
            }
        }
        let db = got.map(|x| 10.0 * x.log10());
        println!("SNAPPY at {at}: {db:.1?} dB for {want:?}");
        for i in 0..3 { assert!((db[i] - want[i]).abs() < slack[i], "SNAPPY at {at}: {db:?} for {want:?}") }
    }
}

#[test]
fn the_bass_drum_starts_high_and_strikes_twice() {
    let x = stroke(36, 1.0, &patch(), 0.5);
    let crossing = |from: usize| (from + 1..x.len()).find(|i| (x[i - 1] < 0.0) != (x[*i] < 0.0)).unwrap();
    // a half wave at first is far shorter than one later on, 10 ms
    let first = crossing(20);
    assert!((first as f32 / 48.0) < 6.0, "{}", first as f32 / 48.0);
    let late = crossing(9600);
    assert!(((crossing(late) - late) as f32 / 48.0 - 10.1).abs() < 0.6);
    // and when it is louder it is a little sharp, as Q43 leaks
    assert!(pitch(ms(&x, 20.0, 80.0)) > pitch(ms(&x, 250.0, 450.0)) + 0.5);
}

#[test]
fn an_accent_is_louder_by_as_much_as_its_knob_says() {
    for c in Channel::ALL {
        let mut p = patch();
        set(&mut p, Part::A, c, &[0]);
        p.run = true;
        let mut heard = |accent: f32, on: bool| {
            p.accent = accent;
            p.rows[0][0] = on as u16;
            peak(&run(&mut Voice::new(SR), &p, 0.1).parts[c as usize])
        };
        let plain = heard(1.0, false);
        assert!((heard(0.0, true) / plain - 1.0).abs() < 1e-3, "{c:?}");
        let (half, full) = (heard(0.5, true), heard(1.0, true));
        assert!(half > 1.15 * plain && full > 1.1 * half, "{c:?}: {plain} {half} {full}");
    }
}

#[test]
fn a_key_struck_in_the_middle_is_a_plain_step_and_softer_ones_are_softer() {
    let p = patch();
    for c in Channel::ALL {
        let peaks: Vec<f32> = [8, 24, 48, 64, 80, 104, 127].iter().map(|v| peak(&stroke(key_of(c, false), *v as f32 / 127.0, &p, 0.1))).collect();
        assert!(peaks.windows(2).all(|w| w[1] > 1.02 * w[0]), "{c:?} {peaks:?}");
        assert!(peaks[0] < 0.05 * peaks[3], "{c:?} {peaks:?}");
        let mut step = p;
        set(&mut step, Part::A, c, &[0]);
        step.run = true;
        assert!((peak(&run(&mut Voice::new(SR), &step, 0.1).parts[c as usize]) / peaks[3] - 1.0).abs() < 1e-3);
    }
    // with ACCENT down there is no harder stroke than that, as on the original
    let flat = Patch { accent: 0.0, ..p };
    assert_eq!(stroke(36, 1.0, &flat, 0.1), stroke(36, PLAIN_STEP, &flat, 0.1));
}

#[test]
fn the_closed_hi_hat_stops_the_open_one() {
    // not the peak, which is how the six oscillators happen to stand
    let loud = |x: &[f32]| (x.iter().map(|x| x * x).sum::<f32>() / x.len() as f32).sqrt();
    let mut p = patch();
    p.sound.open_decay = Knob::new(1.0);
    let rings = |key: Option<u8>| {
        let mut v = Voice::new(SR);
        v.note_on(46, 0.5, &p);
        run(&mut v, &p, 0.1);
        if let Some(k) = key { v.note_on(k, 0.5, &p) }
        let x = run(&mut v, &p, 0.3).parts.swap_remove(OpenHat as usize);
        loud(ms(&x, 200.0, 300.0))
    };
    let alone = rings(None);
    assert!(alone > 0.05);
    for k in [22, 42, 44] { assert!(rings(Some(k)) < 0.05 * alone, "key {k}") }
    assert!(rings(Some(36)) > 0.99 * alone);
    // one struck a sixteenth after a closed one rings on
    let mut v = Voice::new(SR);
    v.note_on(42, 0.5, &p);
    run(&mut v, &p, 0.125);
    v.note_on(46, 0.5, &p);
    let late = run(&mut v, &p, 0.4).parts.swap_remove(OpenHat as usize);
    assert!(loud(ms(&late, 300.0, 400.0)) > 0.95 * alone);
    // nor is one that comes long after closed ones that fell while the open channel was at rest or on its way there
    for gap in [0.09, 0.125, 0.16, 0.2] {
        let mut v = Voice::new(SR);
        for key in [46, 42, 42, 42] {
            v.note_on(key, 0.5, &p);
            run(&mut v, &p, gap);
        }
        run(&mut v, &p, 1.0);
        v.note_on(46, 0.5, &p);
        assert!(loud(ms(&run(&mut v, &p, 0.4).parts[OpenHat as usize], 300.0, 400.0)) > 0.95 * alone, "{gap}");
    }
    // a hand on the cymbal's edge stops that one alone
    let mut v = Voice::new(SR);
    (v.note_on(49, 1.0, &p), v.note_on(36, 1.0, &p));
    run(&mut v, &p, 0.05);
    v.press(49, 1.0);
    let h = run(&mut v, &p, 0.3);
    assert!(peak(ms(&h.parts[Cymbal as usize], 100.0, 300.0)) < 1e-3 && peak(ms(&h.parts[Bass as usize], 100.0, 200.0)) > 0.1);
}

/// The circuits go on from where they are: a second stroke adds to what still rings, and depends on when it comes.
#[test]
fn struck_again_while_it_sounds_it_goes_on() {
    let mut p = patch();
    p.sound.bass_decay = Knob::new(1.0);
    let alone = stroke(36, PLAIN_STEP, &p, 0.3);
    let mut peaks = Vec::new();
    for wait in [100, 105, 110, 115] {
        let mut v = Voice::new(SR);
        v.note_on(36, PLAIN_STEP, &p);
        let before = run(&mut v, &p, wait as f32 / 1000.0).parts.swap_remove(0);
        v.note_on(36, PLAIN_STEP, &p);
        let after = run(&mut v, &p, 0.3).parts.swap_remove(0);
        // the wave goes on where it was, to within the first edge of the stroke
        assert!((after[0] - before[before.len() - 1]).abs() < 0.3, "{} {}", before[before.len() - 1], after[0]);
        peaks.push(peak(&after));
    }
    let (lo, hi) = peaks.iter().fold((f32::MAX, 0.0f32), |(a, b), x| (a.min(*x), b.max(*x)));
    // more than twice as loud, as its pitch jumps up while it swings; the circuit of `learn/drumr80` gives 2.15 there
    assert!(hi > 1.1 * lo && hi < 2.4 * peak(&alone) && lo > 0.5 * peak(&alone), "{peaks:?}");
    // a roll on every sound
    for key in [36, 38, 43, 45, 48, 64, 63, 62, 37, 75, 39, 70, 56, 49, 46, 42] {
        let mut v = Voice::new(SR);
        let c = struck(key).unwrap().0 as usize;
        let one = peak(&stroke(key, 1.0, &patch(), 0.1));
        for i in 0..60 {
            v.note_on(key, 1.0, &patch());
            let x = peak(&run(&mut v, &patch(), 0.02).parts[c]);
            assert!(x > 0.2 * one && x <= RAIL, "key {key}, stroke {i}: {x} V for {one}");
        }
    }
}

/// The samples at which a channel begins to sound after silence.
fn starts(x: &[f32]) -> Vec<usize> {
    let mut quiet = 2000;
    let mut out = Vec::new();
    for (i, x) in x.iter().enumerate() {
        if x.abs() > 0.05 { if quiet > 1200 { out.push(i) } quiet = 0 } else { quiet += 1 }
    }
    out
}

#[test]
fn the_pattern_keeps_to_the_song_through_loops_and_changes_of_tempo() {
    let mut p = Patch { with_song: true, ..patch() };
    set(&mut p, Part::A, Rim, &[0, 3, 8, 14]);
    set(&mut p, Part::B, Rim, &[4]);
    set(&mut p, Part::Fill, Rim, &[0, 2, 4, 6]);
    let near = |got: Vec<usize>, want: &[usize]| {
        assert!(got.len() == want.len() && got.iter().zip(want).all(|(g, w)| (0..40).contains(&(*g as i64 - *w as i64))), "{got:?} for {want:?}");
    };
    // sixteenths of 6000 samples; blocks of any length give the same sound
    let h = render(&mut Voice::new(SR), &p, 100_000, 32, song(0.0));
    near(starts(&h.parts[Rim as usize]), &[0, 18000, 48000, 84000, 96000]);
    for block in [1, 7, 31] {
        let other = render(&mut Voice::new(SR), &p, 30_000, block, song(0.0));
        assert!(other.parts[Rim as usize].iter().zip(&h.parts[Rim as usize]).all(|(a, b)| (a - b).abs() < 1e-3), "{block}");
    }
    // both in turn, and a fill in the last bar of two
    p.rhythm.vary = Vary::Turns;
    near(starts(&render(&mut Voice::new(SR), &p, 150_000, 32, song(0.0)).parts[Rim as usize]), &[0, 18000, 48000, 84000, 120000]);
    p.rhythm.every = 2;
    near(starts(&render(&mut Voice::new(SR), &p, 140_000, 32, song(0.0)).parts[Rim as usize]), &[0, 18000, 48000, 84000, 96000, 108000, 120000, 132000]);
    // one beat round and round from the third
    p.rhythm = Rhythm { vary: Vary::A, every: 0, ..p.rhythm };
    let around = |i: usize| Some(2.0 + (i % 24000) as f64 / 24000.0);
    near(starts(&render(&mut Voice::new(SR), &p, 90_000, 32, around).parts[Rim as usize]), &[0, 24000, 48000, 72000]);
    // from the second beat on at half the tempo
    let slower = |i: usize| Some(if i < 24000 { i as f64 / 24000.0 } else { 1.0 + (i - 24000) as f64 / 48000.0 });
    let mut v = Voice::new(SR);
    let mut got = Vec::new();
    for from in (0..80_000).step_by(32) {
        v.transport(&Transport { tempo: if from < 24000 { 120.0 } else { 60.0 }, beat: slower(from) });
        v.render(&p, &mut [0.0; 32], &mut [0.0; 32]);
        got.extend(v.part(Rim as usize).iter().map(|x| x * RAIL));
    }
    near(starts(&got), &[0, 18000, 72000]);
    // and with the song stopped nothing plays
    assert_eq!(peak(&run(&mut Voice::new(SR), &p, 0.5).mix), 0.0);
}

#[test]
fn it_runs_by_itself_from_the_button_or_a_key_and_fills_when_told() {
    let mut p = patch();
    p.rhythm.len = 4;
    set(&mut p, Part::A, Rim, &[0]);
    set(&mut p, Part::Fill, Rim, &[2]);
    let mut v = Voice::new(SR);
    assert!(!v.light() && v.step().is_none());
    v.note_on(RUN_KEY, 0.8, &p);
    let mut got = run(&mut v, &p, 0.2).parts.swap_remove(Rim as usize);
    assert!(v.light() && v.tempo(&p) == Some(120.0));
    v.note_on(FILL_KEY, 0.8, &p);
    v.note_off(FILL_KEY, &p);
    got.extend(run(&mut v, &p, 1.55).parts.swap_remove(Rim as usize));
    // bars of 24000 samples: A, the fill, A and A
    let at = starts(&got);
    assert!(at.len() == 4 && at.iter().zip([0, 36000, 48000, 72000]).all(|(g, w)| g.abs_diff(w) < 40), "{at:?}");
    v.note_off(RUN_KEY, &p);
    run(&mut v, &p, 0.1);
    assert!(!v.light() && v.step().is_none());
    // the button does the same, and a held TAP asks once
    p.run = true;
    p.fill = true;
    let at = starts(&run(&mut Voice::new(SR), &p, 1.4).parts[Rim as usize]);
    assert!(at.len() == 3 && at[0].abs_diff(12000) < 40 && at[1].abs_diff(24000) < 40, "{at:?}");
}

#[test]
fn every_drum_note_plays_its_own_channel_and_sound() {
    let p = patch();
    for key in 0..128 {
        let mut v = Voice::new(SR);
        v.note_on(key, 0.8, &p);
        let h = run(&mut v, &p, 0.02);
        let on: Vec<usize> = (0..CHANNELS).filter(|c| peak(&h.parts[*c]) > 0.0).collect();
        match struck(key) {
            Some((c, upper)) => {
                assert_eq!(on, [c as usize], "key {key}");
                assert_eq!(v.sounding(), 1 << key_of(c, upper));
                assert_eq!(struck(key_of(c, upper)), Some((c, upper)));
            }
            None => assert!(on.is_empty(), "key {key}"),
        }
    }
    // a key chooses between a channel's sounds by itself; the pattern goes by the switch
    let mut conga = p;
    conga.sound.conga = [true; 3];
    assert_eq!(stroke(43, 0.8, &conga, 0.2), stroke(43, 0.8, &p, 0.2));
    set(&mut conga, Part::A, LowTom, &[0]);
    conga.run = true;
    let x = run(&mut Voice::new(SR), &conga, 0.2).parts.swap_remove(LowTom as usize);
    assert!((pitch(ms(&x, 40.0, 150.0)) - pitch(ms(&stroke(64, 0.5, &p, 0.2), 40.0, 150.0))).abs() < 1.0);
}

#[test]
fn the_separate_outputs_add_up_to_the_mix() {
    let p = patch();
    let play = |p: &Patch| {
        let mut v = Voice::new(SR);
        // soft enough that the mixer stays clean
        for key in [36, 39, 56, 46] { v.note_on(key, 0.12, p) }
        run(&mut v, p, 0.3)
    };
    let (apart, mixed) = (play(&p), play(&Patch { apart: false, ..p }));
    assert_eq!((peak(&apart.mix), peak(&mixed.parts.concat())), (0.0, 0.0));
    for i in 0..mixed.mix.len() {
        let sum: f32 = (0..CHANNELS).map(|c| apart.parts[c][i] * MIX[c] / RAIL).sum();
        assert!((sum * MAKE_UP - mixed.mix[i]).abs() < 1e-4, "{i}: {sum} {}", mixed.mix[i]);
    }
}

#[test]
fn anything_goes_without_blowing_up_allocating_or_going_on_for_ever() {
    let mut rng = synth_dsp::Noise::new(80);
    let mut dice = |n: usize| ((rng.next() * 0.5 + 0.5) * n as f32) as usize % n;
    for sr in [44100.0, 48000.0, 96000.0, 192000.0] {
        let mut v = Voice::new(sr);
        let mut p = Patch { apart: false, ..patch() };
        let before = COUNT.get();
        let mut loudest = 0.0f32;
        for i in 0..(if sr < 90000.0 { 6000 } else { 2000 }) {
            // ends and middles, changed all the time
            let mut k = || Knob::new([0.0, 1.0, 0.3, 0.8][dice(4)]);
            if i % 7 == 0 {
                p.sound = Sound {
                    level: std::array::from_fn(|_| k()), bass_tone: k(), bass_decay: k(), snare_tone: k(), snappy: k(), tuning: [k(), k(), k()], cymbal_tone: k(),
                    cymbal_decay: k(), open_decay: k(), conga: std::array::from_fn(|_| k().at > 0.5), claves: k().at > 0.5, maracas: k().at > 0.5,
                };
                p.accent = k().at;
                p.apart = k().at > 0.5;
                p.run = k().at > 0.5;
                for row in p.rows.iter_mut().flatten() { *row = dice(65536) as u16 }
                p.rhythm = Rhythm { len: 1 + dice(16), beats: [0.25, 0.125][dice(2)], vary: Vary::Turns, every: 2 };
                p.tempo = 40.0 + dice(260) as f32;
            }
            for _ in 0..dice(4) { v.note_on(dice(128) as u8, dice(128) as f32 / 127.0, &p) }
            match dice(60) { 0 => v.all_off(), 1 => v.reset(), 2 => v.press(49, 1.0), 3 => v.note_off(RUN_KEY, &p), _ => {} }
            let (mut l, mut r) = ([0.0; 32], [0.0; 32]);
            v.render(&p, &mut l, &mut r);
            assert_eq!(v.kit.machine().kit.missed(), 0, "samples without an answer at {i}, {sr} Hz");
            for x in l.iter().chain((0..CHANNELS).flat_map(|c| v.part(c))) {
                assert!(x.is_finite() && x.abs() <= MAKE_UP, "{x} at {i}, {sr} Hz");
                loudest = loudest.max(x.abs());
            }
        }
        assert_eq!(COUNT.get(), before, "it allocates at {sr} Hz");
        assert!(loudest > 0.5);
        // all of it ends by itself, also with every knob at the long end
        (p.run, p.apart) = (false, false);
        p.sound.bass_decay = Knob::new(1.0);
        p.sound.cymbal_decay = Knob::new(1.0);
        v.note_off(RUN_KEY, &p);
        let mut l = vec![0.0; 32];
        for _ in 0..(14.0 * sr / 32.0) as usize { v.render(&p, &mut l, &mut [0.0; 32]) }
        let up: Vec<_> = v.strips.iter().enumerate().filter(|(_, s)| s.awake).map(|(c, s)| (Channel::ALL[c], s.upper, s.quiet, s.gain)).collect();
        assert!(up.is_empty() && peak(&l) == 0.0, "still sounding at {sr} Hz: {up:?}, {}", peak(&l));
    }
}

#[test]
fn after_a_reset_it_is_silent_and_starts_afresh() {
    let p = Patch { apart: false, ..patch() };
    let mut v = Voice::new(SR);
    for key in [36, 38, 43, 39, 75, 49, 46, 56] { v.note_on(key, 1.0, &p) }
    run(&mut v, &p, 0.05);
    v.reset();
    assert_eq!(peak(&run(&mut v, &p, 0.1).mix), 0.0);
    // what has no noise in it is as from a new one
    for (key, velocity) in [(36, 0.8), (36, 1.0), (75, 0.8)] {
        v.reset();
        v.note_on(key, velocity, &patch());
        let c = struck(key).unwrap().0 as usize;
        assert_eq!(run(&mut v, &patch(), 0.3).parts[c], stroke(key, velocity, &patch(), 0.3));
    }
}

/// How loud the knobs' own steps are: a tuning turned while a tom rings adds nothing far above its tone.
#[test]
fn knobs_turn_without_steps() {
    let mut p = patch();
    let mut v = Voice::new(SR);
    v.note_on(64, 0.5, &p);
    let mut x = Vec::new();
    for i in 0..300 {
        p.sound.tuning[0] = Knob::new(i as f32 / 300.0);
        x.extend(render(&mut v, &p, 32, 32, |_| None).parts.swap_remove(LowTom as usize));
    }
    // a second difference shows a step in the wave, which a tone of 200 Hz has almost nothing of
    let rough = |x: &[f32]| x.windows(3).map(|w| (w[2] - 2.0 * w[1] + w[0]).abs()).fold(0.0, f32::max);
    let still = stroke(64, 0.5, &patch(), 0.2);
    assert!(rough(&x[2000..]) < 3.0 * rough(&still[2000..]), "{} {}", rough(&x[2000..]), rough(&still[2000..]));
}

/// `cargo test --release -p drumr80 cost -- --ignored --nocapture`
#[test]
#[ignore]
fn cost() {
    let mut p = Patch { apart: false, run: true, ..patch() };
    let time = |name: &str, p: &Patch, secs: f32| {
        let mut v = Voice::new(SR);
        let t = std::time::Instant::now();
        run(&mut v, p, secs);
        println!("{name}: {:.2} % of one core", t.elapsed().as_secs_f32() / secs * 100.0);
    };
    time("nothing sounds", &p, 10.0);
    for c in Channel::ALL {
        let mut p = p;
        set(&mut p, Part::A, c, &(0..16).collect::<Vec<_>>());
        time(&format!("{c:?}"), &p, 10.0);
    }
    let mut beat = p;
    for (c, steps) in [(Bass, &[0, 6, 8][..]), (Snare, &[4, 12]), (ClosedHat, &[0, 2, 4, 6, 8, 10, 12]), (OpenHat, &[14])] { set(&mut beat, Part::A, c, steps) }
    time("bass, snare and hats in a usual beat", &beat, 10.0);
    p.rows = [[0xffff; ROWS]; PARTS];
    time("everything on every step", &p, 20.0);
    time("the usual beat in fine steps", &Patch { fine: true, ..beat }, 10.0);
    time("everything in fine steps", &Patch { fine: true, ..p }, 10.0);
}

#[test]
fn the_panel_hears_of_every_stroke_and_how_hard_a_step_was() {
    let mut p = Patch { run: true, tempo: 300.0, ..patch() };
    set(&mut p, Part::A, Channel::ClosedHat, &[0, 1, 2, 3]);
    p.rows[Part::A as usize][0] = 0b0010;
    let key = key_of(Channel::ClosedHat, false);
    let mut v = Voice::new(48000.0);
    let (mut strokes, mut dark) = (Vec::new(), 0);
    // sixteenths of 2400 samples, quicker than its light goes out
    for _ in 0..4 * 2400 / BLOCK {
        v.transport(&Transport::default());
        v.render(&p, &mut [0.0; BLOCK], &mut [0.0; BLOCK]);
        dark += (v.sounding() >> key & 1 == 0) as usize;
        if v.struck() >> key & 1 == 1 { strokes.push((v.strength(key).unwrap() * 10.0).round()) }
    }
    assert_eq!((strokes, dark), (vec![5.0, 10.0, 5.0, 5.0], 0));
    // by a key that isn't on the panel
    v.note_on(35, 1.0, &p);
    assert_eq!(v.struck(), 1 << 36);
}

/// What a stroke is with these steps, by its own output.
fn stepped(c: Channel, second: bool, fine: bool, ahead: bool) -> Vec<f32> {
    let p = Patch { fine, ..patch() };
    let mut v = Voice::new(SR);
    v.ahead(ahead);
    v.note_on(key_of(c, second), 1.0, &p);
    render(&mut v, &p, 24_000, BLOCK, |_| None).parts.swap_remove(c as usize)
}
#[test]
fn finer_steps_come_closer_and_are_as_loud() {
    let treble = |x: &[f32]| x.windows(2).map(|w| w[1] - w[0]).collect::<Vec<_>>();
    let power = |x: &[f32]| x.iter().map(|x| (*x as f64).powi(2)).sum::<f64>();
    for (c, second) in Channel::ALL.into_iter().flat_map(|c| [(c, false), (c, true)]).filter(|(c, second)| !second || matches!(c, LowTom | MidTom | HighTom | Rim | Clap)) {
        let best = stepped(c, second, false, true);
        let far = |y: &[f32]| {
            // with longer steps a circuit answers a stroke a little earlier: by how much, in samples, and what differs besides
            let slope: Vec<f32> = (0..best.len()).map(|i| 0.5 * (best[(i + 1).min(best.len() - 1)] - best[i.saturating_sub(1)])).collect();
            let off: Vec<f32> = y.iter().zip(&best).map(|(a, b)| a - b).collect();
            let late = -off.iter().zip(&slope).map(|(o, s)| (o * s) as f64).sum::<f64>() / power(&slope);
            let off: Vec<f32> = off.iter().zip(&slope).map(|(o, s)| o + late as f32 * s).collect();
            let [a, b, c] = [(&off[..], &best[..]), (y, &best), (&treble(y), &treble(&best))].map(|(a, b)| 10.0 * (power(a) / power(b)).log10());
            [a, b, c, late]
        };
        let (plain, fine) = (far(&stepped(c, second, false, false)), far(&stepped(c, second, true, false)));
        println!("{c:?} {second}: from eight steps, two are {:.1} dB and four {:.1}; louder by {:.2} and {:.2}, in the treble by {:.2} and {:.2}; earlier by {:.2} and {:.2} of a sample", plain[0], fine[0], plain[1], fine[1], plain[2], fine[2], -plain[3], -fine[3]);
        assert!(plain[1].abs() < 1.2 && fine[1].abs() < 0.25 && plain[2].abs() < 1.2 && fine[2].abs() < 0.5, "{c:?} {second}");
        // noise and what never stops are never twice the same
        let chance = matches!(c, Snare | Clap | Bell | Cymbal | OpenHat | ClosedHat);
        assert!(chance || fine[0] < plain[0] - 6.0 && fine[0] < -20.0 && plain[3].abs() < 1.0, "{c:?} {second}");
    }
}
#[test]
fn quality_can_change_while_it_plays() {
    let mut p = Patch { run: true, tempo: 300.0, ..patch() };
    p.rows = [[0xffff; ROWS]; PARTS];
    let mut v = Voice::new(SR);
    let (mut l, mut r) = ([0.0; BLOCK], [0.0; BLOCK]);
    let mut go = |v: &mut Voice, p: &Patch, blocks: usize| {
        let mut top = 0.0f32;
        for _ in 0..blocks {
            v.transport(&Transport::default());
            v.render(p, &mut l, &mut r);
            for i in 0..CHANNELS { top = v.part(i).iter().fold(top, |m, x| m.max(x.abs())) }
        }
        top
    };
    let usual = go(&mut v, &p, 1500);
    COUNT.with(|c| c.set(0));
    for i in 0..60 {
        p.fine = !p.fine;
        // so that it changes at another place in the sounds each time
        let top = go(&mut v, &p, 7 + i % 5);
        assert!(top < 1.5 * usual, "{top} for {usual}");
    }
    assert_eq!(COUNT.with(Cell::get), 0, "memory taken or given back while it plays");
    v.ahead(true);
    go(&mut v, &p, 1);
    assert_eq!(v.kit.steps(), 8);
    v.ahead(false);
    p.fine = false;
    COUNT.with(|c| c.set(0));
    let after = go(&mut v, &p, 1500);
    assert!(v.kit.steps() == 2 && COUNT.with(Cell::get) == 0 && (0.8..1.25).contains(&(after / usual)), "{after} for {usual}");
}

/// The figures in notes/drum-machine.md and notes/recordings.md: the middle of nine plain strokes at other moments, as no two of the metal's are alike.
/// `cargo test --release -p drumr80 figures -- --ignored --nocapture`
#[test]
#[ignore = "a tool"]
fn figures() {
    let of = |name: &str, key: u8, velocity: f32, set: &dyn Fn(&mut Sound)| {
        let mut p = patch();
        set(&mut p.sound);
        let mut all: [Vec<f32>; 3] = Default::default();
        for i in 0..9 {
            let mut v = Voice::new(SR);
            // the oscillators run while something sounds, and a reset leaves them where they are
            v.note_on(56, PLAIN_STEP, &p);
            run(&mut v, &p, 0.01 + 0.0137 * i as f32);
            v.reset();
            run(&mut v, &p, 0.3);
            v.note_on(key, velocity, &p);
            let x = run(&mut v, &p, 2.5).parts.swap_remove(struck(key).unwrap().0 as usize);
            let (lo, hi) = x.iter().fold((0.0f32, 0.0f32), |(a, b), x| (a.min(*x), b.max(*x)));
            for (to, x) in all.iter_mut().zip([decay(&x), faded(&x), hi - lo]) { to.push(x) }
        }
        for a in &mut all { a.sort_by(f32::total_cmp) }
        let [scope, energy, volts] = all;
        println!("{name}: scope {:.0} ms ({:.0} to {:.0}), energy {:.0} ms ({:.0} to {:.0}), {:.2} V ({:.2} to {:.2})", scope[4], scope[0], scope[8], energy[4], energy[0], energy[8], volts[4], volts[0], volts[8]);
    };
    for (name, key) in [("bass", 36), ("claves", 75), ("bell", 56), ("cymbal", 49), ("open", 46), ("closed", 42)] {
        of(name, key, PLAIN_STEP, &|_| ());
        of(&format!("{name}, accented"), key, 1.0, &|_| ());
    }
    for k in [0.0, 0.75, 1.0] {
        let k = Knob::new(k);
        of(&format!("bass, DECAY {k:?}"), 36, PLAIN_STEP, &|s| s.bass_decay = k);
        of(&format!("open, DECAY {k:?}"), 46, PLAIN_STEP, &|s| s.open_decay = k);
        of(&format!("cymbal, DECAY {k:?}"), 49, PLAIN_STEP, &|s| s.cymbal_decay = k);
        of(&format!("cymbal, both {k:?}"), 49, PLAIN_STEP, &|s| (s.cymbal_tone, s.cymbal_decay) = (k, k));
    }
    of("cymbal, TONE 0", 49, PLAIN_STEP, &|s| s.cymbal_tone = Knob::new(0.0));
}

/// A copy of a kit that was made before is as a new one, whose circuits came to rest by themselves: at the rates of two, four and eight steps.
#[test]
fn copies_of_a_kit_are_fresh() {
    let sound = patch().sound;
    synth_dsp::bench::copies_are_fresh(&[88.2e3, 96e3, 192e3, 384e3], Kit::new, |sr| Rested::new(sr).kit, |kit| {
        for d in Channel::ALL { kit.hit(d, 8.0, &sound) }
        (0..4000).flat_map(|_| kit.next(&sound, &[true; CHANNELS])).collect()
    });
}
/// A knob gives a part of its circuit another value, as an edit would. That stays in the kit whose knob it is, and the next one has the drawing's parts again.
#[test]
fn a_changed_circuit_is_not_kept() {
    let sound = patch().sound;
    let ends = |x: f32| Sound { bass_tone: Knob::reversed(x), bass_decay: Knob::new(x), snare_tone: Knob::new(x), tuning: [Knob::new(x); 3], cymbal_tone: Knob::new(x), ..sound };
    let play = |kit: &mut Kit, sound: &Sound| -> Vec<f32> {
        for d in Channel::ALL { kit.hit(d, 8.0, sound) }
        (0..4000).flat_map(|_| kit.next(sound, &[true; CHANNELS])).collect()
    };
    let want = play(&mut Kit::new(2.0 * SR), &sound);
    for x in [0.0, 1.0] {
        assert!(play(&mut Rested::new(2.0 * SR).kit, &ends(x)) != want, "the knobs change nothing");
        assert!(play(&mut Rested::new(2.0 * SR).kit, &sound) == want, "a kit after one with its knobs at {x}");
    }
}
/// Kits are made with the engine, and not as it plays, whatever is switched, nor for a reset.
#[test]
fn no_kit_is_made_on_the_audio_thread() {
    let (mut v, mut p) = (Voice::new(SR), patch());
    let made = synth_dsp::made::asked();
    for i in 0..6 {
        (p.fine, p.run) = (i % 2 == 1, i % 3 == 1);
        v.note_on(36, 1.0, &p);
        run(&mut v, &p, 0.05);
        if i > 2 { v.reset() }
    }
    assert_eq!(synth_dsp::made::asked(), made);
}
/// A copy has no room to spare, as what was made anew may have: it takes no memory as it plays either, nor for a reset.
#[test]
fn a_copy_takes_no_memory_as_it_plays() {
    drop(Voice::new(SR));
    let (mut v, mut p) = (Voice::new(SR), patch());
    let (mut l, mut r) = ([0.0; BLOCK], [0.0; BLOCK]);
    COUNT.with(|c| c.set(0));
    for i in 0..6 {
        p.fine = i % 2 == 1;
        for key in 0..128 {
            v.note_on(key, 1.0, &p);
            for _ in 0..3 { v.render(&p, &mut l, &mut r) }
        }
        if i > 2 { v.reset() }
    }
    assert_eq!(COUNT.with(Cell::get), 0);
}
